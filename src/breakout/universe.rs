//! TK-754 (`P42_UNIVERSE=<от>:<до>`, даты ISO, сутки UTC включительно): вселенная кандидатов для интерактивной «Воронки» (:8090). Движок один раз считает для каждого сетапа (уровня) каждую минуту
//! в зоне входа с ослабленными пороговыми правилами и по каждой — независимый исход сделки (без `busy`, без лимитов портфеля, без паузы монеты); браузер выбирает минуту входа и считает итог по любому набору порогов
//! на сетке, не запуская движок. Без `P42_UNIVERSE` движок не меняется ни на байт (все хуки — только при включённом режиме).
//!
//! Модель (критик `crit-754.md`, решения 1–2):
//! - пороговые правила односторонние («значение не меньше порога»), минута входа сетапа — первая минута зоны, где сданы все; значения правил на минуте квантуются на сетку (`q[ось]` — сколько ступеней сдано);
//! - зона входа — не минутное, а ленточное правило: сигнал — первая сделка минуты с расстоянием до уровня ≤ зоны (`tick::first_signal`), поэтому от зоны зависит и тик входа, и исход.
//!   Зона — свои задания (ступени сетки `ZONES`), у каждого свой сигнал; строка вселенной — один сигнал (сетап, минута, тик) с набором ступеней зоны `zmask`, где он первый;
//! - «минуту входа» выбирает только строка с исходом (сигнал есть, вход принят, ряд NATR выхода есть): минута без исхода порог не сдаёт и не закрывает следующие;
//! - граница Парето: строка отбрасывается на ступени зоны `k`, если более ранняя строка сетапа на той же ступени сдаёт по всем осям не меньше (она при любых порогах входит раньше); `kmask` — ступени, где строка нужна.

use super::data::Sym;
use super::funnel::{self, FunLocal};
use super::levels::Level;
use super::params::{Params, PortCfg, SigCfg};
use super::tick::{
    mul_div, run_tick_xb, signals_for_coin, TSig, TickCtr, TickResult, TickTrade, TradeSrc,
};
use super::{par_map, Side};
use anyhow::{bail, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

/// Ступени зоны входа, % от уровня (ключ `e`): по заданию на ступень; предел — `track` (2 %).
pub const ZONES: [&str; 12] = [
    "0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.4", "0.5", "0.75", "1", "1.5", "2",
];
/// Ступени фильтра монеты NATR, % (ключ `natr_min`).
pub const NATR: [&str; 20] = [
    "0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.35", "0.4", "0.45", "0.5", "0.55", "0.6",
    "0.65", "0.7", "0.75", "0.8", "0.85", "0.9", "0.95", "1",
];
/// Ступени оборота за час, млн $ (ключ `t1h`).
pub const T1H: [&str; 7] = ["0.1", "0.2", "0.3", "0.5", "0.75", "1", "2"];
/// Ступени оборота за сутки, млн $ (ключ `t24`).
pub const T24: [&str; 5] = ["3", "6", "12", "24", "48"];
/// Ступени ожидания после постановки, минуты (ключ `fw`); во вселенной `fw = 1`, ожидание 1 минута — «выкл.».
pub const WAIT: [usize; 6] = [5, 10, 15, 30, 60, 120];
/// Ступени доли проторговки, % (ключ `fm`); окно `fk = 30` минут, допуск `fb = 1 %`.
pub const SHARE: [usize; 3] = [10, 25, 50];
/// Окно проторговки, касания и закрытия у уровня вселенной (ключи `fk`, `fb`).
pub const FK: usize = 30;
pub const FB: &str = "1";
/// Оси вектора: NATR, оборот час, оборот сутки, ожидание, доля, касание за `FK` минут (`ft=1`), нет закрытия на уровне или за ним за `FK` минут (`fc=1`).
pub const NAX: usize = 7;
pub const AX_NAMES: [&str; NAX] = ["natr", "t1h", "t24", "wait", "share", "touch", "close"];

static ON: AtomicBool = AtomicBool::new(false);
static ROWS: Mutex<Vec<(String, Vec<UniRec>)>> = Mutex::new(Vec::new());

/// Кандидат-минута уровня во вселенной: `mask` — задания (ступени зоны), давшие кандидата на этой минуте; `q` — квантованный вектор значений правил.
#[derive(Clone, Debug)]
pub struct UniRec {
    pub li: u32,
    pub t: u32,
    pub mask: u16,
    pub q: [u8; NAX],
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

fn pm(x: f64) -> i64 {
    (x * 1000.0).round() as i64
}

fn parse(s: &str) -> f64 {
    s.parse().unwrap_or(0.0)
}

/// Пороги сетки в единицах движка — тем же разбором, что у ключей (`Params::set`): NATR ×1e8 (`natr_min_pm × 1000`), оборот — ×1e5 $ (`млн × 1e6 × 1e5`).
pub struct Grids {
    pub natr: Vec<i64>,
    pub t1h: Vec<i64>,
    pub t24: Vec<i64>,
}

impl Grids {
    pub fn new() -> Grids {
        let u = |f: f64| (f * 1e6 * 1e5).round() as i64;
        Grids {
            natr: NATR.iter().map(|s| pm(parse(s)) * 1000).collect(),
            t1h: T1H.iter().map(|s| u(parse(s))).collect(),
            t24: T24.iter().map(|s| u(parse(s))).collect(),
        }
    }
}

impl Default for Grids {
    fn default() -> Self {
        Grids::new()
    }
}

/// Пороги сетки, посчитанные один раз на процесс.
pub fn grids() -> &'static Grids {
    static G: std::sync::OnceLock<Grids> = std::sync::OnceLock::new();
    G.get_or_init(Grids::new)
}

/// Квантованный вектор значений правил кандидат-минуты `t` уровня `lv` (версия цены `seg`, цена в длинной раме `lp`, сторона `s`, NATR закрытой минуты `nv` ×1e8, последнее касание).
/// Значения те же, что считает `tick::gate_stage`; ось — число ступеней сетки, которые минута сдаёт (0 — ни одной).
#[allow(clippy::too_many_arguments)]
pub fn quant(
    g: &Grids,
    sym: &Sym,
    cfg: &SigCfg,
    (lv, seg): (&Level, usize),
    (s, t, lp, nv): (i64, usize, i64, i64),
    last_touch: Option<usize>,
) -> [u8; NAX] {
    let n = |th: &[i64], v: i64| th.iter().filter(|&&x| v >= x).count() as u8;
    if lv.src != 0 {
        // уровни источника свежесть не проверяют — сданы все ступени
        return [
            NATR.len() as u8,
            T1H.len() as u8,
            T24.len() as u8,
            WAIT.len() as u8,
            SHARE.len() as u8,
            1,
            1,
        ];
    }
    let lim = mul_div(lp.abs(), cfg.fr_b_pm, 100_000) as i64;
    let (mut n_in, mut n_data, mut beyond) = (0usize, 0usize, false);
    for m in t.saturating_sub(cfg.fr_k)..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if c >= lp {
            beyond = true;
        } else if lp - c <= lim {
            n_in += 1;
        }
    }
    let wait = t as i64 - lv.fresh_at(seg) as i64;
    [
        n(&g.natr, nv),
        n(&g.t1h, sym.pq[t] - sym.pq[t - 60]),
        n(&g.t24, sym.pq[t] - sym.pq[t - 1440]),
        WAIT.iter().filter(|&&w| wait >= w as i64).count() as u8,
        SHARE
            .iter()
            .filter(|&&sh| n_data > 0 && n_in * 100 >= n_data * sh)
            .count() as u8,
        u8::from(last_touch.is_some_and(|m| m + cfg.fr_k >= t)),
        u8::from(!beyond),
    ]
}

/// Запись кандидат-минуты `(li, t)` для задания-ступени зоны `k` (вектор считается один раз на минуту: он от зоны не зависит).
pub fn note(f: &mut FunLocal, li: u32, t: u32, k: usize, q: impl FnOnce() -> [u8; NAX]) {
    let Some(v) = f.uni.as_mut() else {
        return;
    };
    match v.last_mut() {
        Some(r) if r.li == li && r.t == t => r.mask |= 1 << k,
        _ => v.push(UniRec {
            li,
            t,
            mask: 1 << k,
            q: q(),
        }),
    }
}

/// Локальные записи монеты — в общие одним взносом.
pub fn flush(name: &str, l: &FunLocal) {
    if let (Some(v), Ok(mut r)) = (l.uni.as_ref(), ROWS.lock()) {
        if !v.is_empty() {
            r.push((name.to_string(), v.clone()));
        }
    }
}

/// Локальные записи прохода монеты (режим `P42_UNIVERSE` включён).
pub fn local() -> FunLocal {
    FunLocal::new_uni(LO.load(Relaxed), HI.load(Relaxed))
}

static LO: AtomicUsize = AtomicUsize::new(0);
static HI: AtomicUsize = AtomicUsize::new(0);

/// Строка вселенной: один сигнал сетапа (минута, тик) с исходом.
#[derive(Clone, Debug)]
pub struct Row {
    pub sym: u16,
    pub level: u32,
    pub t: u32,
    pub sig_ms: i64,
    pub zmask: u16,
    pub q: [u8; NAX],
    pub tr: Option<TickTrade>,
    /// Ступени зоны, на которых строка — граница Парето.
    pub kmask: u16,
}

/// Граница Парето: строки одного сетапа в порядке минут; для каждой ступени зоны `k` строка нужна, если нет более ранней строки той же ступени, сдающей все оси не меньше.
/// Возвращает `kmask` по строкам (строки без исхода в `rows` быть не должны — вызывающий отбирает).
pub fn pareto(rows: &[(u16, [u8; NAX])]) -> Vec<u16> {
    let mut out = vec![0u16; rows.len()];
    for k in 0..ZONES.len() {
        let mut kept: Vec<usize> = Vec::new();
        for (i, (zm, q)) in rows.iter().enumerate() {
            if zm >> k & 1 == 0 {
                continue;
            }
            let dominated = kept
                .iter()
                .any(|&j| rows[j].1.iter().zip(q).all(|(a, b)| a >= b));
            if !dominated {
                kept.push(i);
                out[i] |= 1 << k;
            }
        }
    }
    out
}

/// Портфель без ограничений: каждый сигнал — независимая сделка (нет `busy`, паузы, потолка, расхода уровня).
pub fn free_port(base: &PortCfg) -> PortCfg {
    PortCfg {
        cool_min: 0,
        m_stops: usize::MAX,
        mm_min: 0,
        s_glob: usize::MAX,
        ww_min: 0,
        p: usize::MAX,
        reentry: 2,
        busy: false,
        pr: 0,
        pw_ms: 0,
        ..base.clone()
    }
}

/// Задания вселенной: база `base` (структурные ключи — как в варианте), пороговые правила ослаблены до предела сетки, по заданию на ступень зоны.
pub fn jobs(base: &SigCfg, side: Side) -> Result<Vec<(SigCfg, Side)>> {
    if base.ev != 0 || base.vx_pm != 0 || base.hw_min != 0 {
        bail!("P42_UNIVERSE: ключи ev / vx / hw не поддерживаются (зона фиксированная, окна часа нет)");
    }
    Ok(ZONES
        .iter()
        .map(|z| {
            let mut c = base.clone();
            c.natr_min_pm = 0;
            c.t1h_u = 0;
            c.t24_u = 0;
            c.fw_min = 1;
            c.fr_k = FK;
            c.fr_b_pm = pm(parse(FB));
            c.fr_share = 0;
            c.ft = 0;
            c.fc = 0;
            c.track_pm = pm(2.0);
            c.e_pm = pm(parse(z));
            (c, side)
        })
        .collect())
}

/// Строка вселенной: `sym,level,t,sig_ms,zmask,kmask,q0..q6,entry_ms,exit_ms,entry_px,kind,takes,net,dist`.
pub const ROW_HEADER: &str = "sym,level,t,sig_ms,zmask,kmask,natr,t1h,t24,wait,share,touch,close,entry_ms,exit_ms,entry_px,kind,takes,net,dist\n";
/// Сетап: `sym,level,first_t,n_cand,n_sig,n_out,n_front,q0..q6` — вектор на первой минуте в зоне (самая широкая ступень).
pub const SETUP_HEADER: &str =
    "sym,level,first_t,n_cand,n_sig,n_out,n_front,natr,t1h,t24,wait,share,touch,close\n";

/// Вселенная: фаза 1 (кандидаты и сигналы всех ступеней зоны), независимые исходы, граница Парето, файлы `<out>/<id>/short-universe.csv`, `short-universe-setups.csv`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    spec: &str,
    syms: &[Sym],
    vs: &[(String, Params)],
    side: Side,
    src: &dyn TradeSrc,
    threads: usize,
    out: &Path,
    stat_only: bool,
) -> Result<()> {
    let t0 = std::time::Instant::now();
    if vs.len() != 1 {
        bail!("P42_UNIVERSE: один вариант");
    }
    let (id, p) = &vs[0];
    let (lo, hi) = funnel::period(spec, "P42_UNIVERSE")?;
    LO.store(lo, Relaxed);
    HI.store(hi, Relaxed);
    ON.store(true, Relaxed);
    let jobs = jobs(&p.sig, side)?;
    let idx: Vec<usize> = (0..syms.len()).collect();
    let parts = par_map(&idx, threads, |&i| {
        let mut outs: Vec<Vec<TSig>> = vec![Vec::new(); jobs.len()];
        let mut ctrs: Vec<TickCtr> = vec![TickCtr::default(); jobs.len()];
        signals_for_coin(&syms[i], i as u16, &jobs, src, &mut outs, &mut ctrs);
        outs
    });
    eprintln!("вселенная: фаза 1 за {:.1} с", t0.elapsed().as_secs_f64());
    let dir = out.join(id);
    fs::create_dir_all(&dir)?;
    let mut stat = format!(
        "key,value
phase1_s,{:.1}
",
        t0.elapsed().as_secs_f64()
    );
    let mut recs: HashMap<String, Vec<UniRec>> = HashMap::new();
    if let Ok(mut r) = ROWS.lock() {
        for (n, v) in r.drain(..) {
            recs.entry(n).or_default().extend(v);
        }
    }
    // сигналы монеты: ключ (уровень, мс) → (сигнал, ступени зоны)
    let mut per_coin: Vec<Vec<(TSig, u16)>> = Vec::with_capacity(syms.len());
    let (mut n_cand, mut n_sigs) = (0usize, 0usize);
    for (i, outs) in parts.iter().enumerate() {
        let mut m: HashMap<(u32, i64), (TSig, u16)> = HashMap::new();
        for (k, v) in outs.iter().enumerate() {
            for sg in v {
                m.entry((sg.level, sg.ms)).or_insert((*sg, 0)).1 |= 1 << k;
            }
        }
        let mut v: Vec<(TSig, u16)> = m.into_values().collect();
        v.sort_unstable_by_key(|(s, _)| (s.ms, s.dist, s.sym, s.level));
        n_sigs += v.len();
        n_cand += recs.get(&syms[i].name).map_or(0, Vec::len);
        per_coin.push(v);
    }
    let n_setups: usize = recs
        .values()
        .map(|v| {
            let mut l: Vec<u32> = v.iter().map(|r| r.li).collect();
            l.sort_unstable();
            l.dedup();
            l.len()
        })
        .sum();
    eprintln!(
        "вселенная: кандидат-минут {n_cand}, различных сигналов {n_sigs}, сетапов с кандидатами {n_setups}"
    );
    let _ = writeln!(
        stat,
        "cand_minutes,{n_cand}
signals,{n_sigs}
setups,{n_setups}"
    );
    // замер размера: граница Парето по сигналам без исходов (оценка сверху для строк с исходом)
    if stat_only {
        let mut front = 0usize;
        for (i, v) in per_coin.iter().enumerate() {
            let r: HashMap<(u32, u32), [u8; NAX]> = recs
                .get(&syms[i].name)
                .map(|x| x.iter().map(|r| ((r.li, r.t), r.q)).collect())
                .unwrap_or_default();
            let mut by_level: HashMap<u32, Vec<(u16, [u8; NAX])>> = HashMap::new();
            for (sg, zm) in v {
                if let Some(q) = r.get(&(sg.level, sg.t)) {
                    by_level.entry(sg.level).or_default().push((*zm, *q));
                }
            }
            for rows in by_level.values() {
                front += pareto(rows).iter().filter(|&&m| m != 0).count();
            }
        }
        eprintln!("вселенная (замер): строк на границе Парето (без исходов) {front}");
        let _ = writeln!(stat, "front_without_outcomes,{front}");
        super::tick_cli::write_outputs(&dir, syms, side, &TickResult::empty())?;
        fs::write(dir.join(format!("{}-universe-stat.csv", side.name())), stat)?;
        return Ok(());
    }
    // независимые исходы: портфель без ограничений, по монетам параллельно
    let free = free_port(&p.port);
    let t1 = std::time::Instant::now();
    let results = par_map(&idx, threads, |&i| {
        if per_coin[i].is_empty() {
            return Vec::new();
        }
        let sigs: Vec<TSig> = per_coin[i].iter().map(|x| x.0).collect();
        run_tick_xb(syms, &sigs, side, &p.exit, &free, src, p.mk, p.ek, p.xb).trades
    });
    eprintln!("вселенная: исходы за {:.1} с", t1.elapsed().as_secs_f64());
    let mut text = String::from(ROW_HEADER);
    let mut stext = String::from(SETUP_HEADER);
    let (mut n_out, mut n_front) = (0usize, 0usize);
    for i in 0..syms.len() {
        let name = &syms[i].name;
        let r: HashMap<(u32, u32), &UniRec> = recs
            .get(name)
            .map(|x| x.iter().map(|r| ((r.li, r.t), r)).collect())
            .unwrap_or_default();
        let trades: HashMap<(u32, i64), &TickTrade> = results[i]
            .iter()
            .map(|t| ((t.level, t.sig_ms), t))
            .collect();
        // сетапы монеты: уровень → строки с исходом по минутам
        let mut by_level: HashMap<u32, Vec<Row>> = HashMap::new();
        for (sg, zm) in &per_coin[i] {
            let (Some(rec), Some(tr)) = (r.get(&(sg.level, sg.t)), trades.get(&(sg.level, sg.ms)))
            else {
                continue;
            };
            by_level.entry(sg.level).or_default().push(Row {
                sym: i as u16,
                level: sg.level,
                t: sg.t,
                sig_ms: sg.ms,
                zmask: *zm,
                q: rec.q,
                tr: Some((*tr).clone()),
                kmask: 0,
            });
        }
        let mut levels: Vec<u32> = r.keys().map(|k| k.0).collect();
        levels.sort_unstable();
        levels.dedup();
        for lv in levels {
            let mut first: Option<&UniRec> = None;
            let mut n_c = 0usize;
            for rec in r.values().filter(|x| x.li == lv) {
                n_c += 1;
                if first.is_none_or(|f| rec.t < f.t) {
                    first = Some(rec);
                }
            }
            let n_s = per_coin[i].iter().filter(|(s, _)| s.level == lv).count();
            let mut rows = by_level.remove(&lv).unwrap_or_default();
            rows.sort_unstable_by_key(|x| (x.t, x.sig_ms));
            let pm_in: Vec<(u16, [u8; NAX])> = rows.iter().map(|x| (x.zmask, x.q)).collect();
            let km = pareto(&pm_in);
            let mut nf = 0usize;
            for (row, k) in rows.iter_mut().zip(km) {
                row.kmask = k;
                if k == 0 {
                    continue;
                }
                nf += 1;
                let Some(tr) = &row.tr else { continue };
                let q = row.q;
                let _ = writeln!(
                    text,
                    "{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{}",
                    row.level,
                    row.t,
                    row.sig_ms,
                    row.zmask,
                    row.kmask,
                    q[0],
                    q[1],
                    q[2],
                    q[3],
                    q[4],
                    q[5],
                    q[6],
                    tr.entry_ms,
                    tr.exit_ms,
                    tr.entry_px,
                    tr.kind.name(),
                    tr.takes,
                    tr.net,
                    tr.dist
                );
            }
            n_out += rows.len();
            n_front += nf;
            if let Some(f) = first {
                let q = f.q;
                let _ = writeln!(
                    stext,
                    "{name},{lv},{},{n_c},{n_s},{},{nf},{},{},{},{},{},{},{}",
                    f.t,
                    rows.len(),
                    q[0],
                    q[1],
                    q[2],
                    q[3],
                    q[4],
                    q[5],
                    q[6]
                );
            }
        }
    }
    // стандартные файлы прогона (пустые): обвязка `tk700_mass.py` читает `<сторона>-trades.csv` и `-daily.csv`
    super::tick_cli::write_outputs(&dir, syms, side, &TickResult::empty())?;
    fs::write(dir.join(format!("{}-universe.csv", side.name())), text)?;
    fs::write(
        dir.join(format!("{}-universe-setups.csv", side.name())),
        stext,
    )?;
    let _ = writeln!(
        stat,
        "rows_with_outcome,{n_out}
rows_on_front,{n_front}
total_s,{:.1}",
        t0.elapsed().as_secs_f64()
    );
    fs::write(dir.join(format!("{}-universe-stat.csv", side.name())), stat)?;
    eprintln!(
        "вселенная: строк с исходом {n_out}, на границе Парето {n_front}; всего {:.1} с",
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
