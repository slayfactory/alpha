//! TK-790 (`breakout grid`): совместная сетка входов П-42 §13.84 одним проходом, в памяти, без файлов на клетку.
//!
//! Что общее и считается один раз на набор уровней (tf, k, d, n_bounce, tau):
//! - уровни и кандидат-минуты — движком (`candidates_group`) одним «широким» заданием (самые мягкие пороги сетки: natr_min, t1h, t24, зона e = максимум, окна нет);
//!   фильтры сетки (natr_min, t1h, t24, окно fw/fx, зона e) в `candidates_group` — условия выдачи, состояние уровня от них не зависит
//!   (`level_state_key` их обнуляет), поэтому клетка = фильтр по таблице кандидат-минут с теми же предикатами;
//! - сигнал кандидат-минуты (`first_signal`) для каждой ступени зоны e — по одному разу;
//! - исход сигнала (вход, лоты, выходы, P&L) — настоящим `run_tick` на одном сигнале (портфель пуст — сделка принимается), по одному разу на (сигнал, e2).
//!
//! На клетку остаётся: отбор записей таблицы по порогам (целочисленные ранги) и проход портфеля по готовым исходам (те же правила, что в `run_tick`:
//! уровень израсходован, монета занята, пауза монеты, общая пауза, потолок позиций P), без выделений памяти на клетку. Результат — компактная запись на клетку
//! (по отрезкам суток: N, N целевых = сделки с хотя бы одним тейком, Σ P&L, пик/дно/просадка кривой закрытий).
//! Гейт: `--dump` пишет `trades.csv` клетки в формате `breakout tick` — байт в байт против обычного прогона (`tools/p42/archive/tk790_gate.py`).
//!
//! TK-1116 (экран на базе K0N + e): три входа, которых не было.
//! - `--ftab <csv|@hot>` и ключи `fa / fo / fv / fu` строки набора уровней — фильтр признаков движка (`ftab::skip_set`): признак — функция `(монета, сигнал мс)`, поэтому отброшенность — свойство записи таблицы,
//!   а не клетки. `fu = 0` — отброшенная запись выпадает из потока (`filter_sigs`); `fu = 1` — остаётся и, пройдя проверки портфеля и имея вход (`would`: единицы выхода + решение о входе, как в `run_tick_skip`),
//!   расходует уровень, не занимая места.
//! - `nc24` (TK-847) — условие кандидата в `coin_rows` (число сделок монеты за 24 ч до минуты кандидата), как в `signals_for_coin`: состояние уровня от него не зависит.
//! - ось e — параметр (`--e-axis 0.05,0.1,…`, не более `MAXE` возрастающих значений; по умолчанию `E`): K0N + e живёт на e = 0,25, которого в `E` нет. Файл `axes.json` рядом с `cells.bin` хранит оси.
//!
//! TK-1116: список клеток (`--cells`, формат `--dump`: `[метка] <id набора> e e2 natr t1h t24 win`, индексы осей). Считаются только перечисленные клетки перечисленных наборов (наборы без клеток пропущены):
//! «широкое» задание берёт пороги natr_min / t1h / t24 и зону e по самым мягким ИЗ ПЕРЕЧИСЛЕННЫХ клеток, ступени e вне списка не считаются (сигнал на ступень), исходы — лениво, только те, что входят в проход клетки;
//! клетка списка — отдельное задание (потоки делят клетки, а не 19 200 клеток набора). Без `--cells` — все клетки, как прежде. Запись клетки и `short-trades.csv` совпадают с полным проходом байт в байт (гейт `cells_gate.py`).
//! TK-1116: оси порогов клетки — параметры (`--natr-axis / --t1h-axis / --t24-axis`, по возрастанию, не более `MAXAX` значений, по умолчанию `NATR / T1H / T24`; `Axes`): значения вне стандартных осей
//! (`natr_min` 0.6 / 0.8 / 1.0, `t1h` 0.1 … 10, `t24` 200 … 2000) — те же ранги порогов, то же правило `v >= порог`, что у движка; индексы `--cells` / `--dump` читаются по осям запуска, `axes.json` хранит их.
//! Сторона — параметр (`--side short|long`, `GridOpts::side`; по умолчанию short): код сигналов, уровней и исходов от стороны зависит только через `Side` (знак `s` длинной системы координат), дамп — `<сторона>-trades.csv`;
//! гейт против `breakout tick` с `P42_SIDES=<сторона>` — `axes_gate.py`.
//! `--cells` отказывает набору с ключом `sw` (`list_mode_refusal`): сигнал сметания расходует уровень отдельно от родителя, таблица сетки этого не хранит.

use super::data::{self, Sym, MIN_MS, SCALE};
use super::ftab::{skip_set, FeatTab, LIVE_HOT};
use super::levels::{build_levels_far, next_px};
use super::memo::MoveMemo;
use super::params::{parse_variant_on, Params, SigCfg};
use super::run_env::RunEnv;
use super::store::{StoreOpts, TickStore};
use super::tick::{
    candidates_group, entry_decision, exit_units, first_signal, gate_unit, minute_range, mul_div,
    nc24_count, run_tick, CandOpts, EntryDec, RunOpts, TSig, TradeSrc, ZipSrc, DAY_MS,
};
use super::{par_map, Side};
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

/// Оси сетки (протокол §13.84, этап 1). Порядок значений — по возрастанию (ранги порогов).
pub const E: [f64; 5] = [0.05, 0.1, 0.15, 0.2, 0.3];
/// Наибольшее число значений оси e (размер массивов по ступеням зоны; бит `zmask` — `u8`).
pub const MAXE: usize = 5;
pub const E2: [f64; 4] = [0.0, 0.03, 0.05, 0.1];
pub const NATR: [f64; 4] = [0.1, 0.2, 0.3, 0.4];
pub const T1H: [f64; 5] = [0.3, 0.4, 0.5, 0.6, 0.7];
pub const T24: [f64; 3] = [20.0, 50.0, 100.0];
pub const FW: [usize; 3] = [30, 60, 120];
pub const FX: [usize; 5] = [240, 300, 400, 600, 900];
/// Варианты окна от пивота: 0 — правило выключено (`fw = 0`, `fx` не определён), далее `fw × fx`.
pub const NW: usize = 16;
/// Наибольшее число значений оси порога (`natr_min`, `t1h`, `t24`): индекс оси — байт ключа клетки, ранг порога — `u8`.
pub const MAXAX: usize = 16;

fn pm(x: f64) -> i64 {
    (x * 1000.0).round() as i64
}

/// Порог `t1h` / `t24` в единицах движка (`params`: `(f · 1e6 · 1e5).round()`).
fn pu(x: f64) -> i64 {
    (x * 1e6 * 1e5).round() as i64
}

/// TK-1116: оси порогов клетки — `natr_min`, `t1h`, `t24` (по умолчанию `NATR`, `T1H`, `T24`). Значения строго по возрастанию (ранг порога = число порогов ≤ значения; клетка — `ранг > индекс`),
/// после перевода в единицы движка тоже строго по возрастанию; `t24 > 0` (в движке `t24 = 0` — правило выключено, а ранг его бы применил).
#[derive(Clone, Debug, PartialEq)]
pub struct Axes {
    pub natr: Vec<f64>,
    pub t1h: Vec<f64>,
    pub t24: Vec<f64>,
}

impl Default for Axes {
    fn default() -> Axes {
        Axes {
            natr: NATR.to_vec(),
            t1h: T1H.to_vec(),
            t24: T24.to_vec(),
        }
    }
}

impl Axes {
    /// Пустая ось — по умолчанию; иначе от 1 до `MAXAX` значений строго по возрастанию, положительных и конечных.
    pub fn of(natr: &[f64], t1h: &[f64], t24: &[f64]) -> Result<Axes> {
        let d = Axes::default();
        let pick = |given: &[f64], dflt: Vec<f64>| {
            if given.is_empty() {
                dflt
            } else {
                given.to_vec()
            }
        };
        let ax = Axes {
            natr: pick(natr, d.natr),
            t1h: pick(t1h, d.t1h),
            t24: pick(t24, d.t24),
        };
        let check = |name: &str, v: &[f64], to_u: &dyn Fn(f64) -> i64| -> Result<()> {
            let u: Vec<i64> = v.iter().map(|&x| to_u(x)).collect();
            if v.len() > MAXAX
                || v.iter().any(|&x| !(x.is_finite() && x > 0.0))
                || u.windows(2).any(|w| w[0] >= w[1])
            {
                bail!(
                    "grid: --{name}-axis — от 1 до {MAXAX} положительных значений строго по возрастанию (после перевода в единицы движка тоже), получено {v:?}"
                );
            }
            Ok(())
        };
        check("natr", &ax.natr, &pm)?;
        check("t1h", &ax.t1h, &pu)?;
        check("t24", &ax.t24, &pu)?;
        Ok(ax)
    }
}

fn win_of(wi: usize) -> (usize, usize) {
    if wi == 0 {
        (0, 0)
    } else {
        (FW[(wi - 1) / 5], FX[(wi - 1) % 5])
    }
}

/// Ключи клетки в строке варианта `breakout tick` (для гейта), ось e по умолчанию.
pub fn cell_keys(ei: usize, e2i: usize, ni: usize, ti: usize, t24i: usize, wi: usize) -> String {
    cell_keys_on(&E, ei, e2i, ni, ti, t24i, wi)
}

/// То же на заданной оси e.
pub fn cell_keys_on(
    e: &[f64],
    ei: usize,
    e2i: usize,
    ni: usize,
    ti: usize,
    t24i: usize,
    wi: usize,
) -> String {
    cell_keys_ax(e, &Axes::default(), [ei, e2i, ni, ti, t24i, wi])
}

/// То же на заданных осях e и порогов; `ix` — `[e, e2, natr_min, t1h, t24, окно]`.
pub fn cell_keys_ax(e: &[f64], ax: &Axes, ix: CellIx) -> String {
    let [ei, e2i, ni, ti, t24i, wi] = ix;
    let mut s = format!(
        "e={} e2={} natr_min={} t1h={} t24={}",
        e[ei], E2[e2i], ax.natr[ni], ax.t1h[ti], ax.t24[t24i]
    );
    let (fw, fx) = win_of(wi);
    if fw == 0 {
        s.push_str(" fw=0 fx=0 ft=1 fc=1");
    } else {
        let _ = write!(s, " fw={fw} fx={fx}");
    }
    s
}

pub struct GridOpts {
    pub cache: PathBuf,
    pub trades: PathBuf,
    pub symbols: Option<String>,
    pub out: PathBuf,
    pub threads: usize,
    pub cap_gb: usize,
    pub store: Option<StoreOpts>,
    pub graph: PathBuf,
    /// Файл наборов уровней: строка `<id> ключ=значение …`.
    pub levels: PathBuf,
    /// Отрезки суток входа (сутки от T0 окна, включительно): метрики считаются по каждому отдельно.
    pub segs: Vec<(i64, i64)>,
    /// Файл клеток для выгрузки сделок: строка `<метка> <id набора> e e2 natr t1h t24 win` (индексы осей).
    pub dump: Option<PathBuf>,
    /// TK-1116: таблица признаков для `fa / fo / fv` (csv движка или `@hot` — живые столбцы `h3`, `s0004`, `h3n`, `s1`).
    pub ftab: Option<PathBuf>,
    /// TK-1116: значения оси e, по возрастанию, не более `MAXE`; пусто — `E`.
    pub e_axis: Vec<f64>,
    /// TK-1116: список клеток (строка `[метка] <id набора> e e2 natr t1h t24 win`); `None` — все клетки всех наборов.
    pub cells: Option<PathBuf>,
    /// TK-1116: значения осей порогов `natr_min` / `t1h` / `t24`, по возрастанию, не более `MAXAX`; пусто — `NATR` / `T1H` / `T24`.
    pub natr_axis: Vec<f64>,
    pub t1h_axis: Vec<f64>,
    pub t24_axis: Vec<f64>,
    /// TK-1116: сторона сделок — `Side::Short` (по умолчанию) или `Side::Long`; одна сторона на запуск, как `P42_SIDES`.
    pub side: Side,
}

/// Строка таблицы кандидат-минут «широкого» задания.
struct Row {
    level: u32,
    t: u32,
    nv: i64,
    t1h: i64,
    t24: i64,
    set: u32,
    ext: u32,
    /// Бит `i` — минута проходит зону ступени `i` оси e.
    zmask: u8,
    sig: [Option<TSig>; MAXE],
}

/// Запись отсортированного списка сигналов ступени e: признаки отбора клетки — целые.
#[derive(Clone, Copy)]
struct Ent {
    ms: i64,
    slot: u32,
    lid: u32,
    /// Минут от экстремума пивота до минуты сигнала.
    w: i32,
    sym: u16,
    rn: u8,
    r1: u8,
    r24: u8,
    setok: bool,
    /// TK-1116: запись отброшена фильтром признаков (`fa`); при `fu = 0` её нет в `pass`, при `fu = 1` она расходует уровень, если `would`.
    drop: bool,
}

struct Outcome {
    ok: bool,
    /// Только для отброшенных записей: сделка состоялась бы (единицы выхода есть и вход не отвергнут) — тогда уровень израсходован.
    would: bool,
    hard: bool,
    kind: &'static str,
    sym: u16,
    level: u32,
    sig_min: u32,
    sig_ms: i64,
    entry_ms: i64,
    exit_ms: i64,
    entry_px: i64,
    takes: u32,
    gross: f64,
    fees: f64,
    funding: f64,
    net: f64,
}

struct Open {
    exit_ms: i64,
    sym: usize,
    hard: bool,
}

struct Scratch {
    busy: Vec<bool>,
    cool: Vec<i64>,
    cpause: Vec<i64>,
    streak: Vec<usize>,
    cons: Vec<u32>,
    epoch: u32,
    gstops: VecDeque<i64>,
    open: Vec<Open>,
    pass: Vec<u32>,
    acc: Vec<u32>,
    seg_tr: Vec<Vec<(i64, f64)>>,
}

impl Scratch {
    fn new(nsym: usize, nlid: usize, nseg: usize) -> Scratch {
        Scratch {
            busy: vec![false; nsym],
            cool: vec![0; nsym],
            cpause: vec![0; nsym],
            streak: vec![0; nsym],
            cons: vec![0; nlid],
            epoch: 0,
            gstops: VecDeque::new(),
            open: Vec::new(),
            pass: Vec::new(),
            acc: Vec::new(),
            seg_tr: vec![Vec::new(); nseg],
        }
    }
}

/// Метрики отрезка суток по одной клетке.
#[derive(Clone, Copy, Default)]
struct SegM {
    n: u32,
    nt: u32,
    sum: f64,
    peak: f64,
    trough: f64,
    dd: f64,
    /// Σ net² (Шарп по сделкам: PS-1096).
    sq: f64,
}

/// Байт на отрезок в `cells.bin`: u16 n, u16 nt, f64 × 5 (Σ, пик, дно, просадка, Σ net²).
const SEG_BYTES: usize = 44;

struct Ctx<'a> {
    syms: &'a [Sym],
    src: &'a ZipSrc,
    side: Side,
    base: Params,
}

fn no_outcome() -> Outcome {
    Outcome {
        ok: false,
        would: false,
        hard: false,
        kind: "",
        sym: 0,
        level: 0,
        sig_min: 0,
        sig_ms: 0,
        entry_ms: 0,
        exit_ms: 0,
        entry_px: 0,
        takes: 0,
        gross: 0.0,
        fees: 0.0,
        funding: 0.0,
        net: 0.0,
    }
}

/// Исход сигнала: настоящий `run_tick` на одном сигнале (портфель пуст — сделка принимается; нет исхода — сделки нет).
/// Отброшенный фильтром признаков (`dropped`) не торгуется: считается только `would` — те же два условия, что `run_tick_skip` ставит перед расходом уровня (TK-870).
fn compute_outcome(cx: &Ctx, p: &Params, sg: &TSig, dropped: bool) -> Outcome {
    if dropped {
        let sym = &cx.syms[sg.sym as usize];
        let would = exit_units(sym, &p.exit, sg.t as usize).ok(&p.exit, false)
            && !matches!(
                entry_decision(cx.src, sym, cx.side, sg, &p.exit),
                EntryDec::Reject(_)
            );
        return Outcome {
            would,
            ..no_outcome()
        };
    }
    let r = run_tick(
        cx.syms,
        std::slice::from_ref(sg),
        cx.side,
        &p.exit,
        &p.port,
        cx.src,
        RunOpts::of(p),
    );
    match r.trades.first() {
        Some(t) => Outcome {
            ok: true,
            would: false,
            hard: t.kind == super::trade::ExitKind::HardStop,
            kind: t.kind.name(),
            sym: t.sym,
            level: t.level,
            sig_min: t.sig_min,
            sig_ms: t.sig_ms,
            entry_ms: t.entry_ms,
            exit_ms: t.exit_ms,
            entry_px: t.entry_px,
            takes: t.takes,
            gross: t.gross,
            fees: t.fees,
            funding: t.funding,
            net: t.net,
        },
        None => no_outcome(),
    }
}

fn zone_lo_of(lp: i64, dmax: i64) -> i64 {
    lp - mul_div(lp.abs(), dmax + 1, SCALE) as i64 - 1
}

/// Таблица кандидат-минут монеты для «широкого» задания: значения правил и сигнал на каждой ступени зоны.
fn coin_rows(
    sym: &Sym,
    si: u16,
    cfg: &SigCfg,
    side: Side,
    src: &dyn TradeSrc,
    dmax: &[i64],
    emask: u8,
) -> Vec<Row> {
    let levels = build_levels_far(sym, &cfg.lv, side);
    let mut outs = vec![Vec::new()];
    let mut fg = vec![[0u64; 4]];
    candidates_group(
        sym,
        &levels,
        &[cfg],
        side,
        &mut outs,
        &mut fg,
        CandOpts::default(),
    );
    let cands = outs.pop().unwrap_or_default();
    if cands.is_empty() {
        return Vec::new();
    }
    let Some(live) = gate_unit(sym, cfg) else {
        return Vec::new();
    };
    let s = side.s();
    let mut rows: Vec<Row> = cands
        .iter()
        .map(|c| {
            let t = c.t as usize;
            let lv = &levels[c.level as usize];
            let seg = lv
                .segs
                .partition_point(|x| x.0 as usize <= t)
                .saturating_sub(1);
            let hi = if s > 0 { sym.h[t] } else { -sym.l[t] };
            let mut zmask = 0u8;
            for (i, d) in dmax.iter().enumerate() {
                if emask >> i & 1 == 1 && hi >= zone_lo_of(c.lp, *d) {
                    zmask |= 1 << i;
                }
            }
            Row {
                level: c.level,
                t: c.t,
                nv: i64::from(live[t - 1]),
                t1h: sym.pq[t] - sym.pq[t - 60],
                t24: sym.pq[t] - sym.pq[t - 1440],
                set: lv.fresh_at(seg) as u32,
                ext: lv.ext_at(seg) as u32,
                zmask,
                sig: [None; MAXE],
            }
        })
        .collect();
    let mut by_day: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, c) in cands.iter().enumerate() {
        by_day.entry(c.t as usize / 1440).or_default().push(i);
    }
    for (day, idxs) in by_day {
        let Some(ticks) = src.day(&sym.name, day) else {
            continue;
        };
        // TK-847 (`nc24`): сделки предыдущих суток — один раз на сутки и только при включённом фильтре
        let mut prev = None;
        for i in idxs {
            let c = cands[i];
            if cfg.nc24 > 0 {
                let p = prev
                    .get_or_insert_with(|| day.checked_sub(1).and_then(|d| src.day(&sym.name, d)));
                let pv = p.as_ref().map(|a| a.as_slice());
                if nc24_count(pv, &ticks, c.t as usize).0 < cfg.nc24 {
                    rows[i].zmask = 0;
                    continue;
                }
            }
            let (from, to) = minute_range(&ticks, c.t as usize);
            let nxt = next_px(&levels, s, c.lp, c.t as usize);
            for (e, d) in dmax.iter().enumerate() {
                if rows[i].zmask >> e & 1 == 0 {
                    continue;
                }
                if let Some((k, dist)) = first_signal(&ticks, from, to, s, c.lp, *d, cfg.color) {
                    rows[i].sig[e] = Some(TSig {
                        ms: day as i64 * DAY_MS + i64::from(ticks[k].off()),
                        sym: si,
                        level: c.level,
                        dist,
                        t: c.t,
                        day: day as u16,
                        idx: k as u32,
                        lp: c.lp,
                        far: c.far,
                        ws: false,
                        nxt,
                        lx: 0,
                        zone: *d,
                        pa: 0,
                        lv: [0; 8],
                        lv_n: 0,
                        sw: Default::default(),
                        deep: 0,
                    });
                }
            }
        }
    }
    rows
}

fn rank(v: i64, thr: &[i64]) -> u8 {
    thr.iter().filter(|&&x| v >= x).count() as u8
}

/// Таблица набора уровней: списки сигналов по ступеням зоны (в порядке движка) и слоты исходов.
struct Table {
    ent: [Vec<Ent>; MAXE],
    slot_sig: Vec<TSig>,
    nlid: usize,
    rows: usize,
}

/// Запись списка до сортировки: (время, расстояние, монета, уровень) — порядок движка — и запись признаков.
type SortRec = (i64, u32, u16, u32, Ent);

/// `zone_blind` — исход сигнала не зависит от ширины зоны (`ez = 0` и `sk = 0` у всех выходов набора): запись разных ступеней e с одним тиком делит слот.
/// Иначе слот делят только записи с одним тиком И одной зоной: вход (`zone_top`, `ez`) и правило застрявшей позиции (`sk`) читают `TSig::zone`, а запись ступени e
/// с общим слотом несла бы зону меньшей ступени (TK-1116: на окне n1 один вход CYBERUSDT отличался от движка на 1,1 с).
fn build_table(rows_by_coin: Vec<Vec<Row>>, thr: &Thr, ne: usize, zone_blind: bool) -> Table {
    let mut slot_sig: Vec<TSig> = Vec::new();
    let mut tmp: [Vec<SortRec>; MAXE] = Default::default();
    let mut lid = 0u32;
    let mut last: Option<(u16, u32)> = None;
    let mut nrows = 0usize;
    for rows in &rows_by_coin {
        for r in rows {
            nrows += 1;
            let sym = r.sig.iter().flatten().next().map(|s| s.sym);
            let Some(sym) = sym else { continue };
            if last != Some((sym, r.level)) {
                if last.is_some() {
                    lid += 1;
                }
                last = Some((sym, r.level));
            }
            let (rn, r1, r24) = (
                if r.nv >= 0 { rank(r.nv, &thr.natr) } else { 0 },
                rank(r.t1h, &thr.t1h),
                rank(r.t24, &thr.t24),
            );
            let mut slots: [Option<(u32, i64, u32)>; MAXE] = [None; MAXE];
            for e in 0..ne {
                let Some(sg) = r.sig[e] else { continue };
                let same = |x: &&(u32, i64, u32)| x.0 == sg.idx && (zone_blind || x.1 == sg.zone);
                let slot = match slots[..e].iter().flatten().find(same) {
                    Some(x) => x.2,
                    None => {
                        slot_sig.push(sg);
                        (slot_sig.len() - 1) as u32
                    }
                };
                slots[e] = Some((sg.idx, sg.zone, slot));
                tmp[e].push((
                    sg.ms,
                    sg.dist,
                    sg.sym,
                    sg.level,
                    Ent {
                        ms: sg.ms,
                        slot,
                        lid,
                        w: (i64::from(r.t) - i64::from(r.ext)) as i32,
                        sym: sg.sym,
                        rn,
                        r1,
                        r24,
                        setok: r.t >= r.set,
                        drop: false,
                    },
                ));
            }
        }
    }
    let nlid = if last.is_some() { lid as usize + 1 } else { 0 };
    let mut ent: [Vec<Ent>; MAXE] = Default::default();
    for e in 0..ne {
        // порядок движка: `sort_tsigs` — (время, расстояние, монета, уровень)
        tmp[e].sort_unstable_by_key(|x| (x.0, x.1, x.2, x.3));
        ent[e] = tmp[e].iter().map(|x| x.4).collect();
    }
    Table {
        ent,
        slot_sig,
        nlid,
        rows: nrows,
    }
}

struct Thr {
    natr: Vec<i64>,
    t1h: Vec<i64>,
    t24: Vec<i64>,
}

impl Thr {
    fn new() -> Thr {
        Thr::on(&Axes::default())
    }

    /// Пороги на заданных осях, в единицах движка (`natr_min_pm · 1000`, `t1h_u`, `t24_u`).
    fn on(ax: &Axes) -> Thr {
        Thr {
            natr: ax.natr.iter().map(|&x| pm(x) * 1000).collect(),
            t1h: ax.t1h.iter().map(|&x| pu(x)).collect(),
            t24: ax.t24.iter().map(|&x| pu(x)).collect(),
        }
    }
}

/// Проход портфеля по списку `sc.pass` (номера записей `ents`): правила `run_tick` при `reentry = 0`, `zn = 0`, `pr = 0`, `pw = 0`.
fn run_pass<'a>(
    sc: &mut Scratch,
    ents: &[Ent],
    pc: &super::params::PortCfg,
    out: &dyn Fn(u32) -> &'a Outcome,
) {
    sc.epoch += 1;
    sc.busy.fill(false);
    sc.cool.fill(0);
    sc.cpause.fill(0);
    sc.streak.fill(0);
    sc.gstops.clear();
    sc.open.clear();
    sc.acc.clear();
    let mut gpause = 0i64;
    let mn = |m: usize| m as i64 * MIN_MS;
    for pi in 0..sc.pass.len() {
        let en = ents[sc.pass[pi] as usize];
        let t = en.ms;
        while !sc.open.is_empty() && sc.open[0].exit_ms <= t {
            let o = sc.open.remove(0);
            sc.busy[o.sym] = false;
            sc.cool[o.sym] = o.exit_ms + mn(pc.cool_min);
            if o.hard {
                sc.streak[o.sym] += 1;
                if sc.streak[o.sym] >= pc.m_stops {
                    sc.cpause[o.sym] = o.exit_ms + mn(pc.mm_min);
                    sc.streak[o.sym] = 0;
                }
                sc.gstops.push_back(o.exit_ms);
                while let Some(&f) = sc.gstops.front() {
                    if o.exit_ms >= f + mn(pc.w_min) {
                        sc.gstops.pop_front();
                    } else {
                        break;
                    }
                }
                if sc.gstops.len() >= pc.s_glob {
                    if pc.ww_min > 0 {
                        gpause = o.exit_ms + mn(pc.ww_min);
                    }
                    sc.gstops.clear();
                }
            } else {
                sc.streak[o.sym] = 0;
            }
        }
        let si = en.sym as usize;
        if sc.cons[en.lid as usize] == sc.epoch {
            continue;
        }
        if pc.busy && sc.busy[si] {
            continue;
        }
        if t < sc.cool[si] || t < sc.cpause[si] {
            continue;
        }
        if t < gpause {
            continue;
        }
        if sc.open.len() >= pc.p {
            continue;
        }
        let o = out(en.slot);
        if en.drop {
            // TK-870 (`fu`): отброшенная запись, прошедшая проверки, расходует уровень, если сделка состоялась бы; места, монеты и пауз не трогает
            if o.would {
                sc.cons[en.lid as usize] = sc.epoch;
            }
            continue;
        }
        if !o.ok {
            continue;
        }
        sc.cons[en.lid as usize] = sc.epoch;
        sc.busy[si] = true;
        // `open.sort_by_key(exit_ms)` стабильна: новая запись — после равных
        let at = sc.open.partition_point(|x| x.exit_ms <= o.exit_ms);
        sc.open.insert(
            at,
            Open {
                exit_ms: o.exit_ms,
                sym: si,
                hard: o.hard,
            },
        );
        sc.acc.push(en.slot);
    }
}

/// Метрики отрезков по принятым сделкам прохода.
fn seg_metrics<'a>(
    sc: &mut Scratch,
    segs: &[(i64, i64)],
    out: &dyn Fn(u32) -> &'a Outcome,
    res: &mut [SegM],
) {
    for r in res.iter_mut() {
        *r = SegM::default();
    }
    for v in sc.seg_tr.iter_mut() {
        v.clear();
    }
    for &slot in &sc.acc {
        let o = out(slot);
        let d = o.entry_ms / DAY_MS;
        for (k, &(lo, hi)) in segs.iter().enumerate() {
            if d >= lo && d <= hi {
                res[k].n += 1;
                res[k].nt += u32::from(o.takes >= 1);
                res[k].sum += o.net;
                res[k].sq += o.net * o.net;
                sc.seg_tr[k].push((o.exit_ms, o.net));
            }
        }
    }
    for (k, v) in sc.seg_tr.iter_mut().enumerate() {
        v.sort_by_key(|x| x.0);
        let (mut cum, mut peak, mut trough, mut run, mut dd) =
            (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for &(_, net) in v.iter() {
            cum += net;
            run = run.max(cum);
            peak = peak.max(cum);
            trough = trough.min(cum);
            dd = dd.max(run - cum);
        }
        res[k].peak = peak;
        res[k].trough = trough;
        res[k].dd = dd;
    }
}

fn push_cell(buf: &mut Vec<u8>, ls: u16, key: [u8; 6], res: &[SegM]) {
    buf.extend_from_slice(&ls.to_le_bytes());
    buf.extend_from_slice(&key);
    for r in res {
        buf.extend_from_slice(&(r.n as u16).to_le_bytes());
        buf.extend_from_slice(&(r.nt as u16).to_le_bytes());
        for v in [r.sum, r.peak, r.trough, r.dd, r.sq] {
            buf.extend_from_slice(&v.to_le_bytes());
        }
    }
}

/// Строки сделок клетки — как `breakout tick` (`write_outputs`), для гейта «байт в байт».
fn trades_csv<'a>(syms: &[Sym], acc: &[u32], out: &dyn Fn(u32) -> &'a Outcome) -> String {
    use super::data::START_DAY;
    let mut t = String::from(
        "sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms\n",
    );
    for &slot in acc {
        let x = out(slot);
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{},{},{},{}",
            syms[x.sym as usize].name,
            x.level,
            x.sig_min,
            x.entry_ms / MIN_MS,
            x.exit_ms / MIN_MS,
            x.entry_px,
            x.kind,
            x.takes,
            x.gross,
            x.fees,
            x.funding,
            x.net,
            x.entry_ms / DAY_MS - data::START_DAY as i64,
            x.sig_ms,
            x.entry_ms,
            x.exit_ms
        );
    }
    let _ = START_DAY;
    t
}

type DumpKey = (String, [usize; 6]);

fn load_dump(path: &Path) -> Result<HashMap<DumpKey, String>> {
    let mut m = HashMap::new();
    for line in fs::read_to_string(path)?.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() != 8 {
            continue;
        }
        let mut k = [0usize; 6];
        for (i, v) in f[2..].iter().enumerate() {
            k[i] = v.parse()?;
        }
        m.insert((f[1].to_string(), k), f[0].to_string());
    }
    Ok(m)
}

/// Ось e запуска: пусто — `E`; иначе от 1 до `MAXE` значений строго по возрастанию в (0; 1) (ранги зон и бит `zmask` читают порядок).
fn e_axis_of(given: &[f64]) -> Result<Vec<f64>> {
    if given.is_empty() {
        return Ok(E.to_vec());
    }
    if given.len() > MAXE
        || given.windows(2).any(|w| w[0] >= w[1])
        || given.iter().any(|&e| !(e > 0.0 && e < 1.0))
    {
        bail!(
            "grid: --e-axis — от 1 до {MAXE} значений по возрастанию в (0; 1), получено {given:?}"
        );
    }
    Ok(given.to_vec())
}

/// Индексы осей клетки: `[e, e2, natr_min, t1h, t24, окно]`.
type CellIx = [usize; 6];

/// `--cells`: строка `[метка] <id набора> e e2 natr t1h t24 win` (формат `--dump`, 7 или 8 полей); пустые строки и `#` пропускаются, повтор клетки — одна клетка.
/// Индексы проверяются по осям запуска (ось e — `ne` значений, оси порогов — `ax`): неверный индекс — ошибка, не пропуск.
fn load_cells(path: &Path, ne: usize, ax: &Axes) -> Result<BTreeMap<String, Vec<CellIx>>> {
    let lim = [ne, E2.len(), ax.natr.len(), ax.t1h.len(), ax.t24.len(), NW];
    let mut m: BTreeMap<String, Vec<CellIx>> = BTreeMap::new();
    let mut seen: HashSet<(String, CellIx)> = HashSet::new();
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    for (ln, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() != 7 && f.len() != 8 {
            bail!(
                "grid: --cells, строка {}: нужно `[метка] <id набора> e e2 natr t1h t24 win`, получено «{line}»",
                ln + 1
            );
        }
        let mut ix: CellIx = [0; 6];
        for (i, v) in f[f.len() - 6..].iter().enumerate() {
            let x: usize = v
                .parse()
                .with_context(|| format!("--cells, строка {}: «{v}»", ln + 1))?;
            if x >= lim[i] {
                bail!(
                    "grid: --cells, строка {}: индекс {x} вне оси {i} (размер {})",
                    ln + 1,
                    lim[i]
                );
            }
            ix[i] = x;
        }
        let id = f[f.len() - 7].to_string();
        if seen.insert((id.clone(), ix)) {
            m.entry(id).or_default().push(ix);
        }
    }
    if m.is_empty() {
        bail!("grid: --cells — ни одной клетки в {}", path.display());
    }
    Ok(m)
}

/// Запись входит в проход клетки с рангами порогов `(ni, ti, t24i)` и окном `wi` (`fw / fx` — окно варианта `wi`); отброшенная фильтром признаков — только при `fu = 1`.
fn in_pass(en: &Ent, ni: usize, ti: usize, t24i: usize, wi: usize, keep_dropped: bool) -> bool {
    let (fw, fx) = win_of(wi);
    usize::from(en.rn) > ni
        && usize::from(en.r1) > ti
        && usize::from(en.r24) > t24i
        && (wi == 0 || (en.setok && en.w >= fw as i32 && en.w <= fx as i32))
        && (!en.drop || keep_dropped)
}

/// TK-1116: `--side short|long` — одна сторона на запуск (как `P42_SIDES` у `breakout tick`).
pub fn side_of(s: &str) -> Result<Side> {
    match s {
        "short" => Ok(Side::Short),
        "long" => Ok(Side::Long),
        other => bail!("grid: --side short|long, получено «{other}»"),
    }
}

/// Файл сделок клетки в `--dump`: как у `breakout tick` (`write_outputs`), `<сторона>-trades.csv`.
fn dump_file(side: Side) -> String {
    format!("{}-trades.csv", side.name())
}

/// TK-1116 (`--cells`): ключи набора, которых список клеток не поддерживает. `sw` (правило «сметания», `TSig::sw`): сигнал, рождённый им, несёт `sw.own` и в движке расходует уровень отдельно от родителя
/// (`run.rs`: ключ уровня `… | sw.own << 31`), а таблица сетки `sw` не хранит и держит одну отметку «уровень израсходован» на `(монета, уровень)` — родитель и сметание делили бы её (verifier TK-1116). Отказ до тяжёлой работы.
fn list_mode_refusal(id: &str, p: &Params) -> Result<()> {
    if p.sig.sw != 0 {
        bail!(
            "grid: --cells — набор «{id}»: ключ sw={} не поддержан (уровень сметания делит отметку «израсходован» с родителем)",
            p.sig.sw
        );
    }
    Ok(())
}

/// Задание прохода: пороги `n, t, t24, w` и по ступени e — маска e2 (бит `i` — клетка `(e, e2 = i)`).
#[derive(Clone, Copy)]
struct Job {
    n: usize,
    t: usize,
    t24: usize,
    w: usize,
    em: [u8; MAXE],
}

/// Фильтр признаков движка для набора уровней: таблица значений по `(монета, сигнал мс)`, столбец и порог.
/// `@hot` — живые столбцы по сигналам набора (`FeatTab::live_cols`), иначе csv файла (читается один раз на имя столбца).
struct FiltSrc<'a> {
    ftab: Option<&'a Path>,
    syms: &'a [Sym],
    src: &'a ZipSrc,
    csv: Option<(String, FeatTab)>,
}

impl FiltSrc<'_> {
    /// Множество отброшенных `(монета, сигнал мс)` по сигналам слотов набора.
    fn dropped(
        &mut self,
        filt: &super::params::FilterCfg,
        sigs: &[TSig],
    ) -> Result<HashSet<(u16, i64)>> {
        let (hi, fv) = (filt.hi == Some(true), filt.v.unwrap_or(0.0));
        let Some(path) = self.ftab else {
            bail!("grid: варианты с фильтром признаков (fa/fo/fv) требуют --ftab <csv|@hot>");
        };
        let live;
        let tab: &FeatTab = if path.as_os_str() == LIVE_HOT {
            if !["h3", "s0004", "h3n", "s1"].contains(&filt.name.as_str()) {
                bail!(
                    "grid: --ftab {LIVE_HOT} считает только столбцы h3, s0004, h3n, s1, в строке fa={}",
                    filt.name
                );
            }
            let tape = filt.name != "s0004" && filt.name != "s1";
            live = FeatTab::live_cols(
                std::slice::from_ref(&sigs.to_vec()),
                self.syms,
                self.src,
                tape,
            );
            &live
        } else {
            if self.csv.as_ref().map(|c| c.0.as_str()) != Some(filt.name.as_str()) {
                let idx: HashMap<&str, u16> = self
                    .syms
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.name.as_str(), i as u16))
                    .collect();
                let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
                let t = FeatTab::parse(&text, &idx, &[filt.name.as_str()])
                    .with_context(|| path.display().to_string())?;
                self.csv = Some((filt.name.clone(), t));
            }
            self.csv
                .as_ref()
                .map(|c| &c.1)
                .context("таблица признаков")?
        };
        let c = tab.col(&filt.name).context("нет столбца признака")?;
        let (set, st) = skip_set(sigs, tab, c, hi, fv);
        eprintln!(
            "фильтр {} {} {fv}: сигналов {}, отброшено {}, без ключа {}, без значения {}",
            filt.name,
            if hi { "hi" } else { "lo" },
            st.cands,
            st.dropped,
            st.no_key,
            st.no_value
        );
        Ok(set)
    }
}

pub fn run(o: GridOpts) -> Result<()> {
    let t0 = Instant::now();
    let e_axis = e_axis_of(&o.e_axis)?;
    let ne = e_axis.len();
    let ax = Axes::of(&o.natr_axis, &o.t1h_axis, &o.t24_axis)?;
    // наборы и список клеток читаются и проверяются до загрузки окна: опечатка в списке — отказ за секунду, не после минуты загрузки
    let levels_text = fs::read_to_string(&o.levels)?;
    let cells_sel = match &o.cells {
        Some(p) => Some(load_cells(p, ne, &ax)?),
        None => None,
    };
    if let Some(m) = &cells_sel {
        // идентификатор набора в списке клеток, которого нет в файле наборов, — опечатка: громко, до тяжёлой работы
        let known: HashSet<&str> = levels_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        for id in m.keys() {
            if !known.contains(id.as_str()) {
                bail!("grid: --cells — набора «{id}» нет в {}", o.levels.display());
            }
        }
    }
    let base = super::tick_cli::base_of(Some(&o.graph))?;
    if base.port.reentry != 0
        || base.port.zn != 0
        || base.port.sre != 0
        || base.port.pr != 0
        || base.port.pw_ms != 0
    {
        bail!("grid: портфель с reentry / zn / sre / pr / pw не поддержан");
    }
    if base.exit.keep_orders {
        bail!("grid: keep_orders не поддержан");
    }
    let only: Option<Vec<String>> = o
        .symbols
        .as_ref()
        .map(|s| s.split(',').map(str::to_string).collect());
    let files = data::cache_files(&o.cache, only.as_deref())?;
    let syms = data::load_files(&files, o.threads);
    let mut syms = syms?;
    let n_ex = data::attach_ex_ticks(&mut syms, &o.cache)?;
    let _ = n_ex;
    let store = o
        .store
        .as_ref()
        .map(|so| TickStore::open(so).map(Arc::new))
        .transpose()
        .context("склад сделок")?;
    let mut src =
        ZipSrc::new(o.trades.clone(), o.cap_gb << 30).with_memo(MoveMemo::of(&RunEnv::from_env()?));
    if let Some(st) = &store {
        src = src.with_store(Arc::clone(st));
    }
    eprintln!(
        "загружено символов {} за {:.1} с",
        syms.len(),
        t0.elapsed().as_secs_f64()
    );
    let side = o.side;
    let cx = Ctx {
        syms: &syms,
        src: &src,
        side,
        base: base.clone(),
    };
    fs::create_dir_all(&o.out)?;
    let dump = match &o.dump {
        Some(p) => load_dump(p)?,
        None => HashMap::new(),
    };
    let mut cells_f = fs::File::create(o.out.join("cells.bin"))?;
    let thr = Thr::on(&ax);
    let nseg = o.segs.len();
    let mut fsrc = FiltSrc {
        ftab: o.ftab.as_deref(),
        syms: &syms,
        src: &src,
        csv: None,
    };
    let mut ls_ids: Vec<String> = Vec::new();
    let mut ls_n = 0u16;
    let mut total_cells = 0u64;
    for line in levels_text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tl = Instant::now();
        let ls_id = line.split_whitespace().next().unwrap_or("").to_string();
        // TK-1116 (`--cells`): набор без перечисленных клеток не считается и в `cells.bin` / `axes.json` не попадает
        let sel: Option<&Vec<CellIx>> = match &cells_sel {
            Some(m) => match m.get(&ls_id) {
                Some(v) => Some(v),
                None => {
                    eprintln!("набор {ls_id}: клеток в списке нет — пропущен");
                    continue;
                }
            },
            None => None,
        };
        // самые мягкие пороги и самая широкая зона ИЗ ПЕРЕЧИСЛЕННЫХ клеток (без списка — все оси, как прежде)
        let (n_lo, t_lo, t24_lo, e_hi, emask) = match sel {
            Some(v) => (
                v.iter().map(|c| c[2]).min().unwrap_or(0),
                v.iter().map(|c| c[3]).min().unwrap_or(0),
                v.iter().map(|c| c[4]).min().unwrap_or(0),
                v.iter().map(|c| c[0]).max().unwrap_or(ne - 1),
                v.iter().fold(0u8, |m, c| m | 1 << c[0]),
            ),
            None => (0, 0, 0, ne - 1, ((1u16 << ne) - 1) as u8),
        };
        let keys: String = line
            .split_whitespace()
            .skip(1)
            .collect::<Vec<_>>()
            .join(" ");
        // широкое задание: самые мягкие пороги сетки, зона e — максимум, окна нет
        let sup_line = format!(
            "{ls_id} {keys} natr_min={} t1h={} t24={} e={} fw=0 fx=0 ft=1 fc=1",
            ax.natr[n_lo], ax.t1h[t_lo], ax.t24[t24_lo], e_axis[e_hi]
        );
        let (_, p_sup) = parse_variant_on(&sup_line, &cx.base).with_context(|| sup_line.clone())?;
        if sel.is_some() {
            list_mode_refusal(&ls_id, &p_sup)?;
        }
        let cfg = p_sup.sig.clone();
        let filt = p_sup.filt.clone();
        let track = cfg.track_pm * 1000;
        let mut dmax = vec![0i64; ne];
        for (i, e) in e_axis.iter().enumerate() {
            let mut p_e = cfg.clone();
            p_e.e_pm = pm(*e);
            dmax[i] = p_e.zone_e8(-1).unwrap_or((pm(*e) * 1000).min(track));
        }
        // параметры выхода по e2 (портфель и выходы не зависят от остальных осей)
        let mut p_e2: Vec<Params> = Vec::new();
        for e2 in E2 {
            // выход и портфель от окна не зависят; строка с `fw = 0` разбирается и при ключах «свежего уровня» (`fh` требует `fw = 0`), как «широкое» задание
            let l = format!("{ls_id} {keys} fw=0 fx=0 ft=1 fc=1 e2={e2}");
            p_e2.push(parse_variant_on(&l, &cx.base).with_context(|| l.clone())?.1);
        }
        let idx: Vec<usize> = (0..syms.len()).collect();
        let rows_by_coin = par_map(&idx, o.threads, |&i| {
            coin_rows(&syms[i], i as u16, &cfg, side, &src, &dmax, emask)
        });
        let t_rows = tl.elapsed().as_secs_f64();
        let zone_blind = p_e2.iter().all(|p| p.exit.ez == 0 && p.exit.sk == 0);
        let mut tab = build_table(rows_by_coin, &thr, ne, zone_blind);
        eprintln!(
            "набор {ls_id}: ez {} sk {} → слот делят ступени e {}",
            p_e2[0].exit.ez,
            p_e2[0].exit.sk,
            if zone_blind {
                "с одним тиком"
            } else {
                "с одним тиком и зоной"
            }
        );
        // TK-1116 (`fa`): отброшенность — свойство слота (признак — функция `(монета, сигнал мс)`); `fu = 0` — запись выпадает из потока
        let slot_drop: Vec<bool> = if filt.on() {
            let set = fsrc.dropped(&filt, &tab.slot_sig)?;
            tab.slot_sig
                .iter()
                .map(|sg| set.contains(&(sg.sym, sg.ms)))
                .collect()
        } else {
            Vec::new()
        };
        if filt.on() {
            for v in tab.ent.iter_mut() {
                for en in v.iter_mut() {
                    en.drop = slot_drop[en.slot as usize];
                }
            }
        }
        let keep_dropped = filt.fu;
        let nslots = tab.slot_sig.len();
        let outs: Vec<Vec<OnceLock<Outcome>>> = (0..E2.len())
            .map(|_| (0..nslots).map(|_| OnceLock::new()).collect())
            .collect();
        let t_tab = tl.elapsed().as_secs_f64();
        let pc = p_e2[0].port.clone();
        let mut jobs: Vec<Job> = match sel {
            // без списка: задание — пороги, внутри все e и e2
            None => {
                let mut full = [0u8; MAXE];
                full[..ne].fill((1u8 << E2.len()) - 1);
                let (nn, nt, nt24) = (ax.natr.len(), ax.t1h.len(), ax.t24.len());
                (0..nn)
                    .flat_map(|n| {
                        (0..nt).flat_map(move |t| {
                            (0..nt24).flat_map(move |t24| {
                                (0..NW).map(move |w| Job {
                                    n,
                                    t,
                                    t24,
                                    w,
                                    em: full,
                                })
                            })
                        })
                    })
                    .collect()
            }
            // со списком: задание — одна клетка (потоки делят клетки списка)
            Some(v) => v
                .iter()
                .map(|c| {
                    let mut em = [0u8; MAXE];
                    em[c[0]] = 1 << c[1];
                    Job {
                        n: c[2],
                        t: c[3],
                        t24: c[4],
                        w: c[5],
                        em,
                    }
                })
                .collect(),
        };
        // порядок заданий — перемешан (фиксированное зерно): соседние клетки нужны одни и те же исходы, и в прямом порядке потоки идут
        // шеренгой по одним и тем же слотам, ожидая друг друга на `OnceLock` (загрузка потоков ≈ 3,6 из 7)
        let mut rng = 0x9E37_79B9_7F4A_7C15u64;
        for i in (1..jobs.len()).rev() {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            jobs.swap(i, (rng % (i as u64 + 1)) as usize);
        }
        let out_at = |e2i: usize, slot: u32| -> &Outcome {
            outs[e2i][slot as usize].get_or_init(|| {
                compute_outcome(
                    &cx,
                    &p_e2[e2i],
                    &tab.slot_sig[slot as usize],
                    slot_drop.get(slot as usize).copied().unwrap_or(false),
                )
            })
        };
        // TK-1116 (`--cells`): клетка — одно задание, почти всё её время — исходы по одному (`run_tick` на сигнал, ≈ 20 мс на тяжёлых наборах), по порядку записей в одном потоке.
        // Исход записи от прохода не зависит, поэтому первая запись каждого уровня в списке клетки считается заранее всеми потоками; остальные — лениво, как прежде (тот же `get_or_init`, те же значения).
        if sel.is_some() && o.threads > 1 {
            let mut need: Vec<(u8, u32)> = Vec::new();
            let mut seen: HashSet<(u8, u32)> = HashSet::new();
            let mut stamp = vec![0u32; tab.nlid];
            let mut epoch = 0u32;
            for job in &jobs {
                for ei in 0..ne {
                    if job.em[ei] == 0 {
                        continue;
                    }
                    epoch += 1;
                    for en in &tab.ent[ei] {
                        if stamp[en.lid as usize] == epoch
                            || !in_pass(en, job.n, job.t, job.t24, job.w, keep_dropped)
                        {
                            continue;
                        }
                        stamp[en.lid as usize] = epoch;
                        for e2i in 0..E2.len() {
                            if job.em[ei] >> e2i & 1 == 1 && seen.insert((e2i as u8, en.slot)) {
                                need.push((e2i as u8, en.slot));
                            }
                        }
                    }
                }
            }
            par_map(&need, o.threads, |&(e2i, slot)| {
                let _ = out_at(e2i as usize, slot);
            });
        }
        let chunks = par_map(&jobs, o.threads, |job| {
            let (ni, ti, t24i, wi) = (job.n, job.t, job.t24, job.w);
            let mut sc = Scratch::new(syms.len(), tab.nlid, nseg);
            let ncells: usize = job.em.iter().map(|m| m.count_ones() as usize).sum();
            let mut buf: Vec<u8> = Vec::with_capacity(ncells * (8 + nseg * SEG_BYTES));
            let mut res = vec![SegM::default(); nseg];
            for ei in 0..ne {
                if job.em[ei] == 0 {
                    continue;
                }
                let ents = &tab.ent[ei];
                sc.pass.clear();
                for (k, en) in ents.iter().enumerate() {
                    if in_pass(en, ni, ti, t24i, wi, keep_dropped) {
                        sc.pass.push(k as u32);
                    }
                }
                for e2i in 0..E2.len() {
                    if job.em[ei] >> e2i & 1 == 0 {
                        continue;
                    }
                    let outf = |slot: u32| -> &Outcome { out_at(e2i, slot) };
                    run_pass(&mut sc, ents, &pc, &outf);
                    seg_metrics(&mut sc, &o.segs, &outf, &mut res);
                    push_cell(
                        &mut buf,
                        ls_n,
                        [
                            ei as u8, e2i as u8, ni as u8, ti as u8, t24i as u8, wi as u8,
                        ],
                        &res,
                    );
                    if let Some(label) = dump.get(&(ls_id.clone(), [ei, e2i, ni, ti, t24i, wi])) {
                        let d = o.out.join("dump").join(label);
                        let _ = fs::create_dir_all(&d);
                        let _ =
                            fs::write(d.join(dump_file(side)), trades_csv(&syms, &sc.acc, &outf));
                    }
                }
            }
            buf
        });
        let t_jobs = tl.elapsed().as_secs_f64();
        let mut ncell = 0u64;
        for c in &chunks {
            cells_f.write_all(c)?;
            ncell += (c.len() / (8 + nseg * SEG_BYTES)) as u64;
        }
        total_cells += ncell;
        let n_out: usize = outs
            .iter()
            .map(|v| v.iter().filter(|x| x.get().is_some()).count())
            .sum();
        eprintln!(
            "набор {ls_id} (№{ls_n}): записей {} → слотов {nslots}, исходов посчитано {n_out}, клеток {ncell}; строки {t_rows:.1} с, таблица {:.1} с, клетки {:.1} с, итого {:.1} с (с начала {:.0} с)",
            tab.rows,
            t_tab - t_rows,
            t_jobs - t_tab,
            tl.elapsed().as_secs_f64(),
            t0.elapsed().as_secs_f64()
        );
        ls_n += 1;
        ls_ids.push(ls_id);
    }
    cells_f.flush()?;
    // оси и наборы — для читателя `cells.bin` (индекс оси e не равен значению, когда ось задана)
    let axes = serde_json::json!({
        "e": e_axis, "e2": E2, "natr_min": ax.natr, "t1h": ax.t1h, "t24": ax.t24, "side": side.name(),
        "win": (0..NW).map(|w| { let (a, b) = win_of(w); [a, b] }).collect::<Vec<_>>(),
        "segs": o.segs.iter().map(|s| [s.0, s.1]).collect::<Vec<_>>(),
        "seg_bytes": SEG_BYTES,
        "levels": ls_ids,
    });
    fs::write(
        o.out.join("axes.json"),
        serde_json::to_string_pretty(&axes)?,
    )?;
    if let Some(m) = src.move_memo() {
        eprintln!("{}", m.summary());
    }
    eprintln!(
        "готово: наборов {ls_n}, клеток {total_cells}, {:.1} с",
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests;
