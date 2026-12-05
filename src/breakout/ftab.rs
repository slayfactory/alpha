//! §13.21: таблица признаков кандидатов (`breakout tick --ftab <csv>`) и фильтр кандидатов (`fa=<имя> fo=lo|hi fv=<число>`).
//!
//! Таблица — CSV с заголовком `sym,sig_ms,<признак>,<признак>,…`: одна строка на ключ кандидата (`sym`, `sig_ms` — как в дампе `P42_SIGSX`:
//! имя монеты и время сигнала, мс от начала сетки). Пустое значение или `nan` — «нет значения». Читаются только столбцы, названные в
//! вариантах (`fa`); остальные пропускаются без разбора. Фильтр работает над списком сигналов фазы 1, ДО портфеля: порядок сигналов не
//! меняется, отброшенный кандидат не занимает слот, не расходует уровень и не запускает паузы.

use super::data::Sym;
use super::tick::{TSig, Tick, TradeSrc, DAY_MS};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;

/// TK-883: the special value of `--ftab` — the column `h3` (hot last hour, TK-874 / TK-878) is computed by the engine itself from its trade source for every signal of phase 1 instead of being read from a CSV.
pub const LIVE_HOT: &str = "@hot";
/// TK-878 (H3, threshold fixed by TK-874): skip a candidate if the prints of the last 60 min >= `HOT_N` x (prints of the last 24 h / 24).
pub const HOT_N: f64 = 1.25;
const HOUR_MS: u32 = 3_600_000;
/// TK-886 (В-256): the night skip frozen into the P-42 base — a signal whose hour GMT+4 (UTC + 4 h) is 00..03 is skipped (04:00 is not). Column `s0004` of the live table.
pub const NIGHT_HOURS: i64 = 4;
const GMT4_MS: i64 = 4 * 3_600_000;

/// TK-886: the column `s0004` — 1 for a signal in 00:00–03:59 GMT+4 (skip), else 0; defined for every candidate (never NaN). `ms` is the engine's signal millisecond counted from a UTC-midnight T0 (the key of the
/// candidate tables), so the UTC time of day is `ms mod 1 day`. Same rule as `tools/p42/tk879/ftab_x.py` (`((sig + 4 h) // 1 h) % 24 < 4`).
pub fn night_s0004(ms: i64) -> f64 {
    let local = (ms.rem_euclid(DAY_MS) + GMT4_MS) % DAY_MS;
    f64::from(u8::from(local / i64::from(HOUR_MS) < NIGHT_HOURS))
}

/// TK-886: the column `h3n` — the skip of `h3` OR the night skip: 1 when the signal is at night, else `h3` (NaN stays NaN: the candidate passes). The line K5 + N in one filter (a variant has one `fa`).
pub fn hot_or_night(h3: f64, s0004: f64) -> f64 {
    if s0004 >= 0.5 {
        1.0
    } else {
        h3
    }
}

/// TK-883: prints of a coin strictly before the millisecond `off` of the day `cur` (`prev` — the previous day, `None` — no file: only the current day is counted), as the TK-874 tape feature
/// (`tools/p42/tk874/ftab_h.py::feats`: prints with `t < sig`, windows `[sig − 60 min, sig)` and `[sig − 24 h, sig)`): `(n60, nc24)`. Both days are sorted by time.
pub fn hot_counts(prev: Option<&[Tick]>, cur: &[Tick], off: u32) -> (u64, u64) {
    let day = DAY_MS as u32;
    let e = cur.partition_point(|x| x.off() < off);
    let tail = |from: u32| prev.map_or(0, |p| p.len() - p.partition_point(|x| x.off() < from));
    let n60 = if off >= HOUR_MS {
        e - cur.partition_point(|x| x.off() < off - HOUR_MS)
    } else {
        e + tail(day - (HOUR_MS - off))
    };
    (n60 as u64, (e + tail(off)) as u64)
}

/// TK-885 (size-up S1, TK-881 `ftab_ctx.py`, band of TK-807 L-589, fixed): the 3-day rise `m3` of the coin in % between the closes of the last minute closed before the signal minute and 4320 minutes earlier.
pub const S1_LO: f64 = 13.5;
pub const S1_HI: f64 = 33.8;
/// TK-885: the size factor of a flagged trade (TK-884 line, TK-881 `×1,5`); the engine has no size key — the bot multiplies the net of S1 trades by it (`ftab-live.csv`, column `zm`).
pub const S1_SIZE: f64 = 1.5;
const W3: usize = 4320;

/// Close ×1e-8 of the last minute with data (`o != 0`) at or before the minute `i` (`ffill` of `ftab_ctx.py`); `None` — no bar at or before `i`.
fn close_ffill(s: &Sym, i: usize) -> Option<f64> {
    (0..=i.min(s.o.len().saturating_sub(1)))
        .rev()
        .find(|&k| s.o[k] != 0)
        .map(|k| s.c[k] as f64 / 1e8)
}

/// TK-885: `m3 = 100 · (c[e] / c[e − 4320] − 1)`, `e` = the last minute closed before the signal minute `sig_ms / 60000` (causal: no bar from the signal minute on is read), % — NaN when `e < 4320` or a close is missing.
pub fn rise3(s: &Sym, sig_ms: i64) -> f64 {
    let e = sig_ms / 60_000 - 1;
    if e < W3 as i64 || e as usize >= s.o.len() {
        return f64::NAN;
    }
    let e = e as usize;
    match (close_ffill(s, e), close_ffill(s, e - W3)) {
        (Some(c1), Some(c0)) => 100.0 * (c1 / c0 - 1.0),
        _ => f64::NAN,
    }
}

/// TK-885: the column `s1`: 1 — size ×`S1_SIZE`, 0 — not; NaN (no size-up) — `m3` undefined.
pub fn rise3_s1(m3: f64) -> f64 {
    if m3.is_nan() {
        return f64::NAN;
    }
    f64::from(u8::from((S1_LO..=S1_HI).contains(&m3)))
}

/// TK-883: the value of the column `h3`: 1 — hot (skip), 0 — not; NaN (the candidate passes) — no print in the 24 h before the signal. The same float operations as `ftab_h.py` (`n60 / (n24 / 24)`).
pub fn hot_h3(n60: u64, nc24: u64) -> f64 {
    if nc24 == 0 {
        return f64::NAN;
    }
    f64::from(u8::from(n60 as f64 / (nc24 as f64 / 24.0) >= HOT_N))
}

/// Значения выбранных признаков по ключам кандидатов: хеш строится один раз, поиск на сигнал — один запрос без аллокаций.
pub struct FeatTab {
    keys: HashMap<(u16, i64), u32>,
    cols: Vec<(String, Vec<f64>)>,
}

/// Счётчики одного применения фильтра (диагностика, `meta.json`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FilterStat {
    pub cands: u64,
    pub dropped: u64,
    /// Кандидатов без строки в таблице (проходят).
    pub no_key: u64,
    /// Кандидатов со строкой, но без значения признака (пусто / NaN; проходят).
    pub no_value: u64,
}

fn parse_val(raw: &str) -> Option<f64> {
    let t = raw.trim();
    if t.is_empty() || ["na", "none", "null"].contains(&t.to_ascii_lowercase().as_str()) {
        return Some(f64::NAN);
    }
    t.parse::<f64>().ok()
}

impl FeatTab {
    /// `text` — CSV таблицы; `sym_idx` — монета → её номер в `syms` (строки чужих монет пропускаются); `want` — нужные столбцы-признаки.
    pub fn parse(text: &str, sym_idx: &HashMap<&str, u16>, want: &[&str]) -> Result<FeatTab> {
        let mut lines = text.lines().enumerate();
        let Some((_, head)) = lines.next() else {
            bail!("таблица признаков пуста");
        };
        let head: Vec<&str> = head.trim_end_matches('\r').split(',').collect();
        if head.len() < 2 || head[0] != "sym" || head[1] != "sig_ms" {
            bail!("заголовок таблицы признаков должен начинаться с `sym,sig_ms`");
        }
        let mut pos: Vec<usize> = Vec::new();
        for w in want {
            let Some(i) = head.iter().skip(2).position(|h| h == w) else {
                bail!("в таблице признаков нет столбца {w}");
            };
            pos.push(i + 2);
        }
        let mut cols: Vec<(String, Vec<f64>)> = want
            .iter()
            .map(|w| ((*w).to_string(), Vec::new()))
            .collect();
        let mut keys: HashMap<(u16, i64), u32> = HashMap::new();
        let need = pos.iter().max().map_or(2, |m| m + 1);
        for (n, line) in lines {
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split(',').collect();
            if f.len() < need {
                bail!(
                    "таблица признаков, строка {}: полей {} < {need}",
                    n + 1,
                    f.len()
                );
            }
            let Some(&si) = sym_idx.get(f[0]) else {
                continue;
            };
            let ms: i64 = f[1]
                .trim()
                .parse()
                .with_context(|| format!("таблица признаков, строка {}: sig_ms={}", n + 1, f[1]))?;
            let row = u32::try_from(cols.first().map_or(0, |c| c.1.len()))
                .context("таблица признаков: больше 2^32 строк")?;
            for (c, &p) in cols.iter_mut().zip(&pos) {
                let Some(v) = parse_val(f[p]) else {
                    bail!(
                        "таблица признаков, строка {}: {}={} — не число",
                        n + 1,
                        c.0,
                        f[p]
                    );
                };
                c.1.push(v);
            }
            keys.insert((si, ms), row);
        }
        Ok(FeatTab { keys, cols })
    }

    /// TK-883 (`--ftab @hot`): the table of the live columns `h3`, `n60`, `nc24` over the signals of phase 1 (every key `(sym, ms)` once) — from the engine's own trade source, the same days the signals were found on.
    /// A coin-day without a file gives NaN (the candidate passes, `no_value`). TK-886: + `s0004` (night 00–03 GMT+4) and `h3n` (hot OR night); TK-885: + `m3`, `s1` (3-day rise from the coin's own 1-minute bars, independent of the tape). Phase 1 is done, not the hot path.
    pub fn live_hot(sigs: &[Vec<TSig>], syms: &[Sym], src: &dyn TradeSrc) -> FeatTab {
        Self::live_cols(sigs, syms, src, true)
    }

    /// TK-886: `live_hot` with the tape optional — `tape = false` (variants use only `s0004`) reads no trade day: `h3` / `n60` / `nc24` / `h3n` are then NaN / NaN / NaN / night-only.
    pub fn live_cols(sigs: &[Vec<TSig>], syms: &[Sym], src: &dyn TradeSrc, tape: bool) -> FeatTab {
        let mut keys: HashMap<(u16, i64), u32> = HashMap::new();
        let mut cols: Vec<(String, Vec<f64>)> = ["h3", "n60", "nc24", "s0004", "h3n", "m3", "s1"]
            .iter()
            .map(|c| ((*c).to_string(), Vec::new()))
            .collect();
        for sg in sigs.iter().flatten() {
            if keys.contains_key(&(sg.sym, sg.ms)) {
                continue;
            }
            let (name, day) = (&syms[usize::from(sg.sym)].name, usize::from(sg.day));
            let off = (sg.ms - i64::from(sg.day) * DAY_MS) as u32;
            let v = if tape {
                src.day(name, day).map(|cur| {
                    let prev = day.checked_sub(1).and_then(|d| src.day(name, d));
                    hot_counts(prev.as_ref().map(|p| p.as_slice()), &cur, off)
                })
            } else {
                None
            };
            let (h3, n60, nc24) = match v {
                Some((a, b)) => (hot_h3(a, b), a as f64, b as f64),
                None => (f64::NAN, f64::NAN, f64::NAN),
            };
            let night = night_s0004(sg.ms);
            keys.insert((sg.sym, sg.ms), cols[0].1.len() as u32);
            cols[0].1.push(h3);
            cols[1].1.push(n60);
            cols[2].1.push(nc24);
            cols[3].1.push(night);
            cols[4].1.push(hot_or_night(h3, night));
            // TK-885: the S1 columns come from the coin's own 1-minute bars (causal), independent of the tape
            let m3 = rise3(&syms[usize::from(sg.sym)], sg.ms);
            cols[5].1.push(m3);
            cols[6].1.push(rise3_s1(m3));
        }
        FeatTab { keys, cols }
    }

    /// Номер столбца-признака.
    pub fn col(&self, name: &str) -> Option<usize> {
        self.cols.iter().position(|c| c.0 == name)
    }

    /// Значение признака `c` кандидата (`sym`, `ms`); `None` — строки с таким ключом нет.
    pub fn value(&self, c: usize, sym: u16, ms: i64) -> Option<f64> {
        let r = *self.keys.get(&(sym, ms))?;
        Some(self.cols[c].1[r as usize])
    }

    pub fn rows(&self) -> usize {
        self.keys.len()
    }
}

/// Кандидат проходит: нет значения (нет строки / NaN) — проходит; `lo` отбрасывает `value < fv`, `hi` — `value > fv`.
pub fn passes(value: Option<f64>, hi: bool, fv: f64) -> bool {
    match value {
        None => true,
        Some(x) if x.is_nan() => true,
        Some(x) => !(if hi { x > fv } else { x < fv }),
    }
}

/// TK-870 (`fu`): the same decision as `filter_sigs`, but the dropped candidates are not removed from the stream — their keys `(sym, sig_ms)` go to the set, `run_tick` takes them out of the
/// portfolio itself and uses up their level when the candidate would have been traded. The counters are those of `filter_sigs`.
pub fn skip_set(
    sigs: &[TSig],
    tab: &FeatTab,
    c: usize,
    hi: bool,
    fv: f64,
) -> (std::collections::HashSet<(u16, i64)>, FilterStat) {
    let mut st = FilterStat::default();
    let mut skip = std::collections::HashSet::new();
    for sg in sigs {
        st.cands += 1;
        let v = tab.value(c, sg.sym, sg.ms);
        match v {
            None => st.no_key += 1,
            Some(x) if x.is_nan() => st.no_value += 1,
            _ => {}
        }
        if !passes(v, hi, fv) {
            st.dropped += 1;
            skip.insert((sg.sym, sg.ms));
        }
    }
    (skip, st)
}

/// Список сигналов без отброшенных кандидатов (порядок сохраняется) и счётчики. `c` — столбец признака, `hi` — `fo=hi`, `fv` — порог.
pub fn filter_sigs(
    sigs: &[TSig],
    tab: &FeatTab,
    c: usize,
    hi: bool,
    fv: f64,
) -> (Vec<TSig>, FilterStat) {
    let mut st = FilterStat::default();
    let mut out = Vec::with_capacity(sigs.len());
    for sg in sigs {
        st.cands += 1;
        let v = tab.value(c, sg.sym, sg.ms);
        match v {
            None => st.no_key += 1,
            Some(x) if x.is_nan() => st.no_value += 1,
            _ => {}
        }
        if passes(v, hi, fv) {
            out.push(*sg);
        } else {
            st.dropped += 1;
        }
    }
    (out, st)
}
