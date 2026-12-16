//! TK-825: ключ `breakout tick --ext-entries <csv>` — внешние входы вместо фазы 1 (нули N1–N3 аудита «палач», PS-1115 §2, PS-1117 Т6).
//!
//! Форма данных: файл `id,sym,sig_ms,side,lp_e8` → `Vec<ExtRow>` → по строке стороны задания один `TSig` (`tick::ext_sig`; `zone` ставит `compute` тем же `zone_at`, что и после фазы 1)
//! → тот же `run_tick` (вход `entry_decision`, единицы выхода, лот 2, портфель, расчёт) и те же файлы результата. Без ключа ничего не меняется.

use crate::breakout::data::{Sym, COUNT_DAYS, START_DAY};
use crate::breakout::params::SigCfg;
use crate::breakout::rowcache::{self, Kind, RowCache};
use crate::breakout::tick::{ext_sig, ext_tsig, sort_tsigs, TSig, Tick, TickCtr, TradeSrc, DAY_MS};
use crate::breakout::{par_map, Side};
use anyhow::{bail, Context, Result};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Заголовок файла внешних входов.
pub const EXT_HEADER: &str = "id,sym,sig_ms,side,lp_e8";

/// Строка файла: `id` — номер уровня (колонка `level` результата, ключ уровня портфеля), `sig_ms` — мс от `P42_T0`, `lp_e8` — настоящая цена уровня ×1e8.
/// TK-1115 (part X): `id` is the level number of the coin, as in phase 1 (`TSig::level`): the same level fires again with the same `id`, and the same number
/// is used by other coins, so a list exported from a stored table or from the `P42_SIGSX` dump enters unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtRow {
    pub id: u32,
    pub sym: String,
    pub sig_ms: i64,
    pub side: Side,
    pub lp_e8: i64,
}

/// Счётчики строк стороны: всего, ставших сигналом, без файла суток, без сделки ≤ `sig_ms` в сутках.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ExtStat {
    pub rows: u64,
    pub used: u64,
    pub no_day: u64,
    pub no_trade: u64,
}

/// Разбор файла: заголовок `EXT_HEADER`, пять полей, `side` — `short` | `long`, время и цена > 0. Ошибка называет номер строки.
/// TK-1115 (part X): an `id` may repeat (the level of a coin fires again; other coins use the same numbers); one signal — `(side, sym, id, sig_ms)` — is one row: its repeat is a
/// duplicated row and is refused (it would enter the same trade twice). The price of a repeated `id` is not compared: the level key of the walk is `(sym, level)` in phase 1 too.
pub fn parse_ext_entries(text: &str) -> Result<Vec<ExtRow>> {
    let mut lines = text.lines();
    let head = lines.next().unwrap_or("").trim();
    if head != EXT_HEADER {
        bail!("ext-entries: заголовок «{head}», нужен «{EXT_HEADER}»");
    }
    let mut rows = Vec::new();
    let mut seen: HashSet<(Side, String, u32, i64)> = HashSet::new();
    for (i, line) in lines.enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let n = i + 2;
        let f: Vec<&str> = line.split(',').map(str::trim).collect();
        if f.len() != 5 {
            bail!("ext-entries: строка {n}: полей {}, нужно 5", f.len());
        }
        let side = match f[3] {
            "short" => Side::Short,
            "long" => Side::Long,
            s => bail!("ext-entries: строка {n}: side «{s}», нужно short | long"),
        };
        let row = ExtRow {
            id: f[0]
                .parse()
                .with_context(|| format!("ext-entries: строка {n}: id «{}»", f[0]))?,
            sym: f[1].to_string(),
            sig_ms: f[2]
                .parse()
                .with_context(|| format!("ext-entries: строка {n}: sig_ms «{}»", f[2]))?,
            side,
            lp_e8: f[4]
                .parse()
                .with_context(|| format!("ext-entries: строка {n}: lp_e8 «{}»", f[4]))?,
        };
        if row.sig_ms < 0 || row.lp_e8 <= 0 {
            bail!("ext-entries: строка {n}: sig_ms и lp_e8 должны быть положительными");
        }
        if !seen.insert((row.side, row.sym.clone(), row.id, row.sig_ms)) {
            bail!(
                "ext-entries: строка {n}: сигнал (монета {}, id {}, sig_ms {}) повторён",
                row.sym,
                row.id,
                row.sig_ms
            );
        }
        rows.push(row);
    }
    if rows.is_empty() {
        bail!("ext-entries: нет строк");
    }
    Ok(rows)
}

/// Монеты файла — из набора `syms` (`--symbols`); иначе ошибка до фазы 1.
pub fn check_ext_syms(rows: &[ExtRow], syms: &[Sym]) -> Result<()> {
    let known: HashSet<&str> = syms.iter().map(|s| s.name.as_str()).collect();
    if let Some(r) = rows.iter().find(|r| !known.contains(r.sym.as_str())) {
        bail!(
            "ext-entries: монета {} (id {}) не в наборе --symbols",
            r.sym,
            r.id
        );
    }
    Ok(())
}

/// TK-1115 (list lane): the portfolio books days `[START_DAY, START_DAY + COUNT_DAYS)` of the grid (`res.daily`, `settle_tick`: day − `START_DAY`); phase 1 makes signals there only. A row of a side of the jobs outside
/// them was an unsigned underflow / out-of-bounds panic deep in the portfolio run (found with a list that covered the grid from day 0): now an error before phase 1 that names the row and the days.
pub fn check_ext_days(rows: &[ExtRow], sides: &[Side]) -> Result<()> {
    let (lo, hi) = (
        START_DAY as i64 * DAY_MS,
        (START_DAY + COUNT_DAYS) as i64 * DAY_MS,
    );
    if let Some(r) = rows
        .iter()
        .find(|r| sides.contains(&r.side) && (r.sig_ms < lo || r.sig_ms >= hi))
    {
        bail!(
            "ext-entries: монета {} (id {}): sig_ms {} — сутки {} от P42_T0, сигналы только в сутках [{START_DAY}, {}) сетки",
            r.sym,
            r.id,
            r.sig_ms,
            r.sig_ms.div_euclid(DAY_MS),
            START_DAY + COUNT_DAYS
        );
    }
    Ok(())
}

/// Сигналы стороны `side` по строкам файла: порядок фазы 1 `(ms, lx == 0, dist, sym, level)` (`sort_tsigs`). Монеты — параллельно; сутки монеты читаются один раз на подряд идущие строки одних суток.
pub fn ext_sigs(
    rows: &[ExtRow],
    syms: &[Sym],
    side: Side,
    src: &dyn TradeSrc,
    threads: usize,
) -> (Vec<TSig>, ExtStat) {
    ext_sigs_with(rowcache::get(), rows, syms, side, src, threads)
}

/// The key of the entry-step record of a row: its values and the stamp of the day file (`None`: the source has no stamp, not cached).
pub fn ext_key(name: &str, r: &ExtRow, day: i64, src: &dyn TradeSrc) -> Option<String> {
    let st = src.day_stamp(name, usize::try_from(day).ok()?)?;
    Some(format!(
        "ext|{name}|{}|{}|{}|{}|{st}",
        r.id,
        r.sig_ms,
        r.lp_e8,
        r.side.name()
    ))
}

/// `ext_sigs` with a row cache (TK-1115 part LS): a row whose record exists is built from it, the day of ticks is not read; every N-th record is checked against the ticks.
pub fn ext_sigs_with(
    rc: Option<&RowCache>,
    rows: &[ExtRow],
    syms: &[Sym],
    side: Side,
    src: &dyn TradeSrc,
    threads: usize,
) -> (Vec<TSig>, ExtStat) {
    let idx: HashMap<&str, u16> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.as_str(), i as u16))
        .collect();
    let mut by_sym: Vec<(u16, Vec<&ExtRow>)> = Vec::new();
    let mut slot: HashMap<u16, usize> = HashMap::new();
    for r in rows.iter().filter(|r| r.side == side) {
        let Some(&si) = idx.get(r.sym.as_str()) else {
            continue;
        };
        let k = *slot.entry(si).or_insert_with(|| {
            by_sym.push((si, Vec::new()));
            by_sym.len() - 1
        });
        by_sym[k].1.push(r);
    }
    let parts = par_map(&by_sym, threads, |(si, rs)| {
        let name = &syms[usize::from(*si)].name;
        let mut rs = rs.clone();
        rs.sort_by_key(|r| (r.sig_ms, r.id));
        let (mut out, mut st) = (Vec::new(), ExtStat::default());
        let mut cur: Option<(i64, Option<Arc<Vec<Tick>>>)> = None;
        for r in rs {
            st.rows += 1;
            let day = r.sig_ms / DAY_MS;
            let key = rc.and_then(|_| ext_key(name, r, day, src));
            let cached = rc.zip(key.as_deref()).and_then(|(c, k)| {
                let b = c.lookup(Kind::Ext, k)?;
                let (i, d) = (b.get(0..4)?, b.get(4..8)?);
                Some((
                    u32::from_le_bytes(i.try_into().ok()?),
                    u32::from_le_bytes(d.try_into().ok()?),
                ))
            });
            if let (Some((i, d)), Some(c), Some(k)) = (cached, rc, key.as_deref()) {
                let sg = ext_tsig(*si, r.id, (r.sig_ms, side.s() * r.lp_e8), (i, d));
                if c.verify_due() {
                    let fresh = src
                        .day(name, day as usize)
                        .and_then(|t| ext_sig(*si, r.id, (r.sig_ms, r.lp_e8), side, &t));
                    if fresh.map(|f| format!("{f:?}")) != Some(format!("{sg:?}")) {
                        c.mismatch(k);
                    } else {
                        c.verified_ok();
                    }
                }
                st.used += 1;
                out.push(sg);
                continue;
            }
            if cur.as_ref().map(|c| c.0) != Some(day) {
                cur = Some((day, src.day(name, day as usize)));
            }
            let Some(ticks) = cur.as_ref().and_then(|c| c.1.as_ref()) else {
                st.no_day += 1;
                continue;
            };
            match ext_sig(*si, r.id, (r.sig_ms, r.lp_e8), side, ticks) {
                Some(sg) => {
                    if let (Some(c), Some(k)) = (rc, key.as_deref()) {
                        let mut b = sg.idx.to_le_bytes().to_vec();
                        b.extend_from_slice(&sg.dist.to_le_bytes());
                        c.store(Kind::Ext, k, &b);
                    }
                    st.used += 1;
                    out.push(sg);
                }
                None => st.no_trade += 1,
            }
        }
        (out, st)
    });
    let mut sigs = Vec::new();
    let mut st = ExtStat::default();
    for (v, s) in parts {
        sigs.extend(v);
        st.rows += s.rows;
        st.used += s.used;
        st.no_day += s.no_day;
        st.no_trade += s.no_trade;
    }
    // TK-1115 (list lane): phase 1's own order — ties of one ms across coins and levels fall as in phase 1, the order the portfolio meets them in (one function, no copy of the key)
    sort_tsigs(&mut sigs);
    (sigs, st)
}

/// Результат замены фазы 1: сигналы по заданиям и счётчики по сторонам.
pub(super) struct ExtPhase1 {
    pub sigs: Vec<Vec<TSig>>,
    pub ctr: Vec<TickCtr>,
    pub stats: Vec<(Side, ExtStat)>,
}

/// Фаза 1 вместо прежней: сигналы каждого задания — строки файла его стороны (кэш и память сигналов не используются и не пишутся).
pub(super) fn ext_phase1(
    rows: &[ExtRow],
    syms: &[Sym],
    src: &dyn TradeSrc,
    jobs: &[(SigCfg, Side)],
    threads: usize,
) -> Result<ExtPhase1> {
    check_ext_syms(rows, syms)?;
    let sides: Vec<Side> = jobs.iter().map(|(_, side)| *side).collect();
    check_ext_days(rows, &sides)?;
    let mut stats: Vec<(Side, ExtStat)> = Vec::new();
    let mut sigs: Vec<Vec<TSig>> = Vec::with_capacity(jobs.len());
    for (_, side) in jobs {
        let (v, st) = ext_sigs(rows, syms, *side, src, threads);
        if !stats.iter().any(|(s, _)| s == side) {
            stats.push((*side, st));
        }
        sigs.push(v);
    }
    for (side, st) in &stats {
        eprintln!(
            "ext-entries {}: строк {}, сигналов {}, без суток {}, без сделки ≤ sig_ms {}",
            side.name(),
            st.rows,
            st.used,
            st.no_day,
            st.no_trade
        );
    }
    Ok(ExtPhase1 {
        sigs,
        ctr: vec![TickCtr::default(); jobs.len()],
        stats,
    })
}
