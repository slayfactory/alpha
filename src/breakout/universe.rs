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
use super::tick::squeeze_of;
use super::tick::{
    mul_div, run_tick, signals_for_coin, RunOpts, TSig, TickCtr, TickResult, TickTrade, TradeSrc,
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
/// TK-756: ступени сжатия NATR `R ×1000` (правило `r ≤ R`) — от мягкой к жёсткой (1,0 … 0,5): минута сдаёт ступень `j`, если `r ≤ RS[j]`, значит сданные ступени — префикс (как у осей «не меньше»).
pub const RS: [i64; 6] = [1000, 900, 800, 700, 600, 500];
/// Оси вектора: NATR, оборот час, оборот сутки, ожидание, доля, касание за `FK` минут (`ft=1`), нет закрытия на уровне или за ним за `FK` минут (`fc=1`);
/// TK-756: сжатие NATR к базе суток `r24`, трёх суток `r72` и к постановке уровня `rlife` (правило «не больше»: ступени `RS`).
pub const NAX: usize = 10;
pub const AX_NAMES: [&str; NAX] = [
    "natr", "t1h", "t24", "wait", "share", "touch", "close", "r24", "r72", "rlife",
];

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
            RS.len() as u8,
            RS.len() as u8,
            RS.len() as u8,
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
    let set = lv.fresh_at(seg);
    // TK-787: окно `fw` / `fx` — от экстремума последнего присоединившегося пивота; `set` (подтверждение) — только для сжатия `nq = 2`
    let wait = t as i64 - lv.ext_at(seg) as i64;
    // TK-756: сжатие NATR — число ступеней `RS`, которые сдаёт `r`; нет значения — ни одной
    let rq = |r: i64| {
        if r < 0 {
            0
        } else {
            RS.iter().filter(|&&x| r <= x).count() as u8
        }
    };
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
        rq(squeeze_of(sym, 1, 1440, set, t)),
        rq(squeeze_of(sym, 1, 4320, set, t)),
        rq(squeeze_of(sym, 2, 1440, set, t)),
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
        zn: 0,
        busy: false,
        pr: 0,
        pw_ms: 0,
        upr: None,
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
            c.nq = 0; // TK-756: сжатие NATR — оси вектора, не правило задания
            c.nr_m = 0;
            c.nb = 1440;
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

/// Строка вселенной: `sym,level,t,sig_ms,zmask,kmask,q0..q9,entry_ms,exit_ms,entry_px,kind,takes,net,dist`.
pub const ROW_HEADER: &str = "sym,level,t,sig_ms,zmask,kmask,natr,t1h,t24,wait,share,touch,close,r24,r72,rlife,entry_ms,exit_ms,entry_px,kind,takes,net,dist\n";
/// Сетап: `sym,level,first_t,n_cand,n_sig,n_sim,n_front,q0..q9` — вектор на первой минуте в зоне (самая широкая ступень); `n_sim` — сигналов, по которым моделировалась сделка.
pub const SETUP_HEADER: &str =
    "sym,level,first_t,n_cand,n_sig,n_sim,n_front,natr,t1h,t24,wait,share,touch,close,r24,r72,rlife\n";

/// Строка уровня для границы Парето: ступени зоны и квантованный вектор.
pub type PRow = (u16, [u8; NAX]);

/// Граница Парето с исходами: `levels[l]` — строки уровня по минутам; `sim` получает пачку `(уровень, строка)` и говорит, у каких из них есть исход (вход принят).
/// Минута без исхода порог не сдаёт и следующих не закрывает: строки без исхода выбывают, граница считается заново, пока на границе не останется несмоделированных строк.
/// Возвращает `kmask` по строкам и состояние (`1` — исход есть, `2` — входа не было, `0` — не моделировалась: закрыта более ранней строкой с исходом).
pub fn settle(
    levels: &[Vec<PRow>],
    mut sim: impl FnMut(&[(usize, usize)]) -> Vec<bool>,
) -> (Vec<Vec<u16>>, Vec<Vec<u8>>) {
    let mut state: Vec<Vec<u8>> = levels.iter().map(|v| vec![0u8; v.len()]).collect();
    loop {
        let mut batch: Vec<(usize, usize)> = Vec::new();
        for (l, rows) in levels.iter().enumerate() {
            let (alive, idx) = alive_rows(rows, &state[l]);
            for (j, m) in pareto(&alive).into_iter().enumerate() {
                if m != 0 && state[l][idx[j]] == 0 {
                    batch.push((l, idx[j]));
                }
            }
        }
        if batch.is_empty() {
            break;
        }
        let ok = sim(&batch);
        for (&(l, i), o) in batch.iter().zip(ok) {
            state[l][i] = if o { 1 } else { 2 };
        }
    }
    let km = levels
        .iter()
        .enumerate()
        .map(|(l, rows)| {
            let (alive, idx) = alive_rows(rows, &state[l]);
            let mut out = vec![0u16; rows.len()];
            for (j, m) in pareto(&alive).into_iter().enumerate() {
                out[idx[j]] = m;
            }
            out
        })
        .collect();
    (km, state)
}

/// Строки уровня, не отвергнутые входом (состояние ≠ 2), и их номера.
fn alive_rows(rows: &[PRow], st: &[u8]) -> (Vec<PRow>, Vec<usize>) {
    let idx: Vec<usize> = (0..rows.len()).filter(|&i| st[i] != 2).collect();
    (idx.iter().map(|&i| rows[i]).collect(), idx)
}

/// Результат монеты: строки файлов и счётчики.
#[derive(Default)]
struct CoinOut {
    text: String,
    stext: String,
    n_cand: usize,
    n_sigs: usize,
    n_setups: usize,
    n_sim: usize,
    n_front: usize,
    n_rounds: usize,
}

/// Записи кандидат-минут монеты, накопленные хуками при расчёте её сигналов.
fn take_recs(name: &str) -> Vec<UniRec> {
    let mut out = Vec::new();
    if let Ok(mut r) = ROWS.lock() {
        let mut keep = Vec::with_capacity(r.len());
        for (n, v) in r.drain(..) {
            if n == name {
                out.extend(v);
            } else {
                keep.push((n, v));
            }
        }
        *r = keep;
    }
    out
}

type Sig = (TSig, u16, [u8; NAX]);

/// Одна монета: сигналы всех ступеней зоны → сетапы → граница Парето с исходами (сделки моделируются только на границе, портфель без ограничений) → строки файлов.
#[allow(clippy::too_many_arguments)]
fn coin(
    i: usize,
    syms: &[Sym],
    jobs: &[(SigCfg, Side)],
    p: &Params,
    free: &PortCfg,
    side: Side,
    src: &dyn TradeSrc,
    stat_only: bool,
) -> CoinOut {
    let name = &syms[i].name;
    let mut outs: Vec<Vec<TSig>> = vec![Vec::new(); jobs.len()];
    let mut ctrs: Vec<TickCtr> = vec![TickCtr::default(); jobs.len()];
    signals_for_coin(&syms[i], i as u16, jobs, src, &mut outs, &mut ctrs);
    let recs = take_recs(name);
    let mut co = CoinOut {
        n_cand: recs.len(),
        ..CoinOut::default()
    };
    // сигналы: ключ (уровень, мс) → (сигнал, ступени зоны)
    let mut m: HashMap<(u32, i64), (TSig, u16)> = HashMap::new();
    for (k, v) in outs.iter().enumerate() {
        for sg in v {
            m.entry((sg.level, sg.ms)).or_insert((*sg, 0)).1 |= 1 << k;
        }
    }
    drop(outs);
    let r: HashMap<(u32, u32), &UniRec> = recs.iter().map(|r| ((r.li, r.t), r)).collect();
    let mut by_level: HashMap<u32, Vec<Sig>> = HashMap::new();
    for (sg, zm) in m.into_values() {
        co.n_sigs += 1;
        if let Some(rec) = r.get(&(sg.level, sg.t)) {
            by_level.entry(sg.level).or_default().push((sg, zm, rec.q));
        }
    }
    let mut lvs: Vec<u32> = by_level.keys().copied().collect();
    lvs.sort_unstable();
    // сетап: первая минута в зоне и вектор на ней
    let mut firsts: HashMap<u32, (u32, [u8; NAX], usize)> = HashMap::new();
    for rec in &recs {
        let e = firsts.entry(rec.li).or_insert((rec.t, rec.q, 0));
        e.2 += 1;
        if rec.t < e.0 {
            e.0 = rec.t;
            e.1 = rec.q;
        }
    }
    co.n_setups = firsts.len();
    let rows: Vec<Vec<Sig>> = lvs
        .iter()
        .map(|l| {
            let mut v = by_level.remove(l).unwrap_or_default();
            v.sort_unstable_by_key(|x| (x.0.t, x.0.ms));
            v
        })
        .collect();
    let inp: Vec<Vec<PRow>> = rows
        .iter()
        .map(|v| v.iter().map(|x| (x.1, x.2)).collect())
        .collect();
    let mut trades: HashMap<(u32, i64), TickTrade> = HashMap::new();
    let (km, state) = if stat_only {
        // замер: граница без исходов (оценка сверху)
        let km = inp.iter().map(|v| pareto(v)).collect::<Vec<_>>();
        let st = inp.iter().map(|v| vec![0u8; v.len()]).collect::<Vec<_>>();
        (km, st)
    } else {
        settle(&inp, |batch| {
            co.n_rounds += 1;
            let mut sigs: Vec<TSig> = batch.iter().map(|&(l, j)| rows[l][j].0).collect();
            sigs.sort_unstable_by_key(|s| (s.ms, s.dist, s.sym, s.level));
            co.n_sim += sigs.len();
            for t in run_tick(syms, &sigs, side, &p.exit, free, src, RunOpts::of(p)).trades {
                trades.insert((t.level, t.sig_ms), t);
            }
            batch
                .iter()
                .map(|&(l, j)| trades.contains_key(&(rows[l][j].0.level, rows[l][j].0.ms)))
                .collect()
        })
    };
    for (l, lv) in lvs.iter().enumerate() {
        let mut nf = 0usize;
        for (j, (sg, zm, q)) in rows[l].iter().enumerate() {
            let k = km[l][j];
            if k == 0 {
                continue;
            }
            nf += 1;
            let Some(tr) = trades.get(&(sg.level, sg.ms)) else {
                continue;
            };
            let _ = writeln!(
                co.text,
                "{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{}",
                sg.level,
                sg.t,
                sg.ms,
                zm,
                k,
                q[0],
                q[1],
                q[2],
                q[3],
                q[4],
                q[5],
                q[6],
                q[7],
                q[8],
                q[9],
                tr.entry_ms,
                tr.exit_ms,
                tr.entry_px,
                tr.kind.name(),
                tr.takes,
                tr.net,
                tr.dist
            );
        }
        let n_sim = state[l].iter().filter(|&&s| s != 0).count();
        if let Some((ft, fq, nc)) = firsts.get(lv) {
            let _ = writeln!(
                co.stext,
                "{name},{lv},{ft},{nc},{},{n_sim},{nf},{},{},{},{},{},{},{},{},{},{}",
                rows[l].len(),
                fq[0],
                fq[1],
                fq[2],
                fq[3],
                fq[4],
                fq[5],
                fq[6],
                fq[7],
                fq[8],
                fq[9]
            );
        }
        co.n_front += nf;
    }
    co
}

/// Вселенная: по монетам параллельно — сигналы всех ступеней зоны, граница Парето с независимыми исходами; файлы `<out>/<id>/short-universe.csv`, `short-universe-setups.csv`, `short-universe-stat.csv`.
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
    let free = free_port(&p.port);
    let idx: Vec<usize> = (0..syms.len()).collect();
    let parts = par_map(&idx, threads, |&i| {
        coin(i, syms, &jobs, p, &free, side, src, stat_only)
    });
    let dir = out.join(id);
    fs::create_dir_all(&dir)?;
    let mut text = String::from(ROW_HEADER);
    let mut stext = String::from(SETUP_HEADER);
    let mut tot = CoinOut::default();
    let mut max_rounds = 0usize;
    for c in &parts {
        text.push_str(&c.text);
        stext.push_str(&c.stext);
        tot.n_cand += c.n_cand;
        tot.n_sigs += c.n_sigs;
        tot.n_setups += c.n_setups;
        tot.n_sim += c.n_sim;
        tot.n_front += c.n_front;
        max_rounds = max_rounds.max(c.n_rounds);
    }
    eprintln!(
        "вселенная: кандидат-минут {}, различных сигналов {}, сетапов {}, смоделировано сделок {} (раундов не больше {max_rounds}), строк на границе Парето {}; {:.1} с",
        tot.n_cand,
        tot.n_sigs,
        tot.n_setups,
        tot.n_sim,
        tot.n_front,
        t0.elapsed().as_secs_f64()
    );
    let stat = format!(
        "key,value\ncand_minutes,{}\nsignals,{}\nsetups,{}\nsimulated,{}\nfront_rows,{}\nmax_rounds,{max_rounds}\ntotal_s,{:.1}\n",
        tot.n_cand,
        tot.n_sigs,
        tot.n_setups,
        tot.n_sim,
        tot.n_front,
        t0.elapsed().as_secs_f64()
    );
    // стандартные файлы прогона (пустые): обвязка `tk700_mass.py` читает `<сторона>-trades.csv` и `-daily.csv`
    super::tick_cli::write_outputs(&dir, syms, side, &TickResult::empty())?;
    fs::write(dir.join(format!("{}-universe-stat.csv", side.name())), stat)?;
    if !stat_only {
        fs::write(dir.join(format!("{}-universe.csv", side.name())), text)?;
        fs::write(
            dir.join(format!("{}-universe-setups.csv", side.name())),
            stext,
        )?;
    }
    Ok(())
}
