//! `book recheck` (TK-1125, PS-1508): the tables of the re-check map, one-change cells around the live entry. Reads `walk.tsv`, the runs'
//! `rr-lots.tsv`, `blow-orders.tsv` and `cells.tsv`, the day file (price step and volume) and the listing dates; the tape only for the two
//! labels of the base that no stored table holds. Computes no order and reads nothing after 18.12.2026.
//!
//! Every lot: `$ = net at our own side's price x size`, `R = $ / 5` (the planned stop). A lot without a book is charged the mean of the
//! worst quarter of model-minus-walk of its day-volume band, over the base cell's walked lots. A grid = the sum of the four / 4; bands are
//! 3-day blocks drawn with replacement. `fine` = the price step of the day under 0.01 % of the entry price.
//!
//! Owner: «перепроверить заново весь пул чем у нас есть по этой страте» · «проверь еще с ебаным шагом цены монеты» · «в анализе
//! используй мпп и мпу тоже».

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[path = "backinside.rs"]
pub mod backinside;
#[path = "delay.rs"]
pub mod delay;
#[path = "hold.rs"]
pub mod hold;
#[path = "markgate_read.rs"]
pub mod markgate_read;
#[path = "newdays.rs"]
pub mod newdays;
#[path = "noliq.rs"]
pub mod noliq;
#[path = "passport.rs"]
pub mod passport;
#[path = "quiet.rs"]
pub mod quiet;
#[path = "short.rs"]
pub mod short;
#[path = "stickshare.rs"]
pub mod stickshare;
#[path = "stillflying.rs"]
pub mod stillflying;
#[path = "thin.rs"]
mod thin;
#[path = "turn.rs"]
pub mod turn;
#[path = "volumeburst.rs"]
pub mod volumeburst;

use super::read::{drawdown_of, quantile, resample};
use super::tsv;
use crate::wickentry::tape::CoinTape;

const DAY_MS: i64 = 86_400_000;
/// 1 Oct 2026
const FIRST_DAY: i64 = 20_727;
/// 18 Dec 2026
const LAST_DAY: i64 = 20_805;
const DAYS: usize = 79;
const BLOCKS: usize = 27;
/// 1 Nov and 1 Dec 2026, ms
const NOV_MS: i64 = 1_793_491_200_000;
const DEC_MS: i64 = 1_796_083_200_000;
const DEPOSIT: f64 = 500.0;
const R_USD: f64 = 5.0;
const FINE: f64 = 0.0001;
const WIDE: f64 = 0.0005;
/// two lots of a coin and side this close are one episode
const MATCH_MS: i64 = 60_000;
const DROPPED: &str = "LYNUSDT";
const BASE: u32 = 1700;
const GRIDS: f64 = 4.0;
const BANDS: [f64; 4] = [5e6, 20e6, 70e6, 850e6];
/// The cells that take a rule out or weaken it (ours, not the protocol's: it names no list): a smaller blow, a wider window, a smaller
/// bounce, a shorter quiet, a longer life of the order, a wider or a fixed stop, the MACD exit taken out.
const WEAKENS: [u32; 11] = [
    1701, 1702, 1706, 1707, 1709, 1713, 1720, 1721, 1722, 1723, 1724,
];
/// (name, cell, the two neighbours) of the peak rows
const PEAKS: [(&str, u32, u32); 4] = [
    ("blow 5 % (4, 6)", 1702, 1703),
    ("bounce 2 % (1, 3)", 1707, 1708),
    ("stop 0.25 (0.15, 0.35)", 1719, 1720),
    ("exit 12/104/42 (8/70/28, 18/156/63)", 1716, 1717),
];
const WAITS: [(&str, i64); 7] = [
    ("1", 1),
    ("2", 2),
    ("3", 3),
    ("4", 4),
    ("5-20", 20),
    ("21-1000", 1000),
    ("later", i64::MAX),
];
const SETS: [(&str, Set); 3] = [("fine", Set::Fine), ("all", Set::All), ("rest", Set::Rest)];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    /// `{"SYM": onboard ms}`, one public request
    pub ages: PathBuf,
    /// the walk of the run with the list's cell
    pub list_walk: PathBuf,
    pub list_cell: u32,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
    /// PS-1510 A: write the list of the thin book's moments and stop
    pub thin_moments: Option<PathBuf>,
    /// PS-1510 A: the answers of `book quotes` to that list; only `thin.tsv` is written
    pub thin_books: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Set {
    All,
    Fine,
    Rest,
}

/// One lot of one cell at one grid.
#[derive(Clone, Debug, Default)]
pub struct Lot {
    pub cell: u32,
    pub phase: u32,
    pub coin: String,
    pub sd: i8,
    pub t_in: i64,
    pub t_out: i64,
    pub t_blow: i64,
    pub t_order: i64,
    pub p_in: f64,
    pub size: f64,
    pub ref_price: f64,
    pub extreme: f64,
    pub blow_pct: f64,
    /// net, bps: at our own side's price, at the worst of the three readings, at the model
    pub own_bps: f64,
    pub worst_bps: f64,
    pub model_bps: f64,
    /// at the first book after the exit's moment
    pub after_bps: f64,
    pub unknown: bool,
    pub mfe_r: f64,
    pub mae_r: f64,
    /// the price step of the day over the entry price; `None` = no step known
    pub step: Option<f64>,
    pub step_e8: Option<i64>,
    /// $ of the day before
    pub vol: Option<f64>,
}

impl Lot {
    fn usd(&self) -> f64 {
        self.own_bps * self.size * 1e-4
    }
    fn worst_usd(&self) -> f64 {
        self.worst_bps * self.size * 1e-4
    }
    fn r(&self) -> f64 {
        self.usd() / R_USD
    }
    fn fine(&self) -> bool {
        self.step.is_some_and(|s| s < FINE)
    }
    fn in_set(&self, s: Set) -> bool {
        match s {
            Set::All => true,
            Set::Fine => self.fine(),
            Set::Rest => !self.fine(),
        }
    }
    fn day(&self) -> usize {
        let d = self.t_in.div_euclid(DAY_MS) - FIRST_DAY;
        usize::try_from(d).unwrap_or(0).min(DAYS - 1)
    }
    fn block(&self) -> usize {
        self.day() / 3
    }
    fn month(&self) -> usize {
        usize::from(self.t_in >= NOV_MS) + usize::from(self.t_in >= DEC_MS)
    }
}

fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / float(v.len())
}

fn num(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.4}")
    } else {
        "-".to_string()
    }
}

/// (sum, 2.5 %, 97.5 %, 2.8 SE, share of the draws at or below zero) of block values.
fn band(blocks: &[f64], draws: usize, seed: u64) -> (f64, f64, f64, f64, f64) {
    let mut sums = resample(blocks, draws, seed);
    sums.sort_by(f64::total_cmp);
    let n = float(sums.len());
    let m = sums.iter().sum::<f64>() / n;
    let se = (sums.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n).sqrt();
    let low = sums.partition_point(|&v| v <= 0.0);
    (
        blocks.iter().sum(),
        quantile(&sums, 25),
        quantile(&sums, 975),
        2.8 * se,
        (float(low) + 1.0) / (n + 1.0),
    )
}

/// A grid's sum of `f` by 3-day block.
fn blocks_of<'a>(lots: impl IntoIterator<Item = &'a Lot>, f: impl Fn(&Lot) -> f64) -> Vec<f64> {
    let mut out = vec![0.0; BLOCKS];
    for l in lots {
        if let Some(x) = out.get_mut(l.block()) {
            *x += f(l) / GRIDS;
        }
    }
    out
}

fn minus(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(a, b)| a - b).collect()
}

/// Holm at `alpha`: which of the p values pass.
pub fn holm(p: &[f64], alpha: f64) -> Vec<bool> {
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|&a, &b| {
        p.get(a)
            .copied()
            .unwrap_or(1.0)
            .total_cmp(&p.get(b).copied().unwrap_or(1.0))
    });
    let mut out = vec![false; p.len()];
    for (k, &i) in order.iter().enumerate() {
        if p.get(i).copied().unwrap_or(1.0) > alpha / float(p.len() - k) {
            break;
        }
        if let Some(x) = out.get_mut(i) {
            *x = true;
        }
    }
    out
}

/// One 500 $ deposit a grid, first come first served: the lots that find room, in the order of their fills.
pub fn grant<'a>(lots: &[&'a Lot]) -> Vec<&'a Lot> {
    let mut by: Vec<&Lot> = lots.to_vec();
    by.sort_by(|a, b| (a.phase, a.t_in, &a.coin).cmp(&(b.phase, b.t_in, &b.coin)));
    let mut out = Vec::new();
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut phase = None;
    for l in by {
        if phase != Some(l.phase) {
            held.clear();
            phase = Some(l.phase);
        }
        held.retain(|h| h.0 > l.t_in);
        if held.iter().map(|h| h.1).sum::<f64>() + l.size <= DEPOSIT + 1e-9 {
            held.push((l.t_out, l.size));
            out.push(l);
        }
    }
    out
}

/// (lot of `base`, lot of `cell`) of one episode: the same grid, coin and side, fills within `MATCH_MS`, the nearest first.
pub fn matched(base: &[&Lot], cell: &[&Lot]) -> Vec<(usize, usize)> {
    let mut near: HashMap<(u32, &str, i8), Vec<usize>> = HashMap::new();
    for (i, l) in cell.iter().enumerate() {
        near.entry((l.phase, l.coin.as_str(), l.sd))
            .or_default()
            .push(i);
    }
    let mut pairs = Vec::new();
    for (i, b) in base.iter().enumerate() {
        for &j in near
            .get(&(b.phase, b.coin.as_str(), b.sd))
            .into_iter()
            .flatten()
        {
            let Some(c) = cell.get(j) else { continue };
            let d = (c.t_in - b.t_in).abs();
            if d <= MATCH_MS {
                pairs.push((d, i, j));
            }
        }
    }
    pairs.sort_unstable();
    let (mut used_b, mut used_c) = (BTreeSet::new(), BTreeSet::new());
    pairs
        .into_iter()
        .filter_map(|(_, i, j)| {
            if used_b.contains(&i) || used_c.contains(&j) {
                return None;
            }
            used_b.insert(i);
            used_c.insert(j);
            Some((i, j))
        })
        .collect()
}

struct Raw {
    lot: Lot,
    job: String,
    pos: u32,
    /// model net, walked net (bps); the walked price and the other two readings
    model: f64,
    walked: Option<f64>,
    real_px: Option<f64>,
    own_px: Option<f64>,
    after_px: Option<f64>,
}

type Key = (u32, u32, String, String, i8, i64);
/// A position: its lot's key and the number of the position (the parts of one lot share it).
type Position = (Key, u32);

fn read_walk(path: &Path, cells: &BTreeMap<u32, String>) -> Result<Vec<Raw>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "t_in_ms",
            "p_in",
            "t_out_ms",
            "notional_usd",
            "status",
            "pos",
        ],
    )?;
    let px = tsv::places(
        &head,
        ["real_px", "real_net_bps", "net_bps", "own_px", "after_px"],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, t_in, p_in, t_out, size, status, pos] =
            tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if !cells.contains_key(&cell) || coin == DROPPED {
            continue;
        }
        let [real_px, real, model, own, after] = tsv::fields(&line, &px)?;
        let of = |s: &str| s.parse::<f64>().ok();
        let model: f64 = tsv::parse(model)?;
        let walked = match status {
            "walked" => of(real),
            // a resting exit: the model price is the price
            "maker" | "zero_leg" => Some(model),
            _ => None,
        };
        out.push(Raw {
            lot: Lot {
                cell,
                phase: tsv::parse(phase)?,
                coin: coin.into(),
                sd: tsv::parse(sd)?,
                t_in: tsv::parse(t_in)?,
                t_out: tsv::parse(t_out)?,
                p_in: tsv::parse(p_in)?,
                size: tsv::parse(size)?,
                ..Lot::default()
            },
            job: job.into(),
            pos: tsv::parse(pos)?,
            model,
            walked,
            real_px: of(real_px),
            own_px: of(own),
            after_px: of(after),
        });
    }
    Ok(out)
}

fn key(r: &Raw) -> Key {
    let l = &r.lot;
    (l.cell, l.phase, r.job.clone(), l.coin.clone(), l.sd, l.t_in)
}

/// The orders' side of the lots and the engine's excursions in R.
fn read_runs(runs: &[PathBuf], raw: &mut [Raw]) -> Result<()> {
    // a lot that left in parts has a row a part
    let mut at_of: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, r) in raw.iter().enumerate() {
        at_of.entry(key(r)).or_default().push(i);
    }
    let (mut orders, mut risks) = (0usize, 0usize);
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "sd",
                "t_gone_ms",
                "gone",
                "t_blow_ms",
                "t_order_ms",
                "blow_pct",
            ],
        )?;
        let px = tsv::places(&head, ["ref_price", "extreme"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_gone, gone, t_blow, t_order, blow] =
                tsv::fields(&line, &at)?;
            if gone != "filled" {
                continue;
            }
            let k = (
                tsv::parse(cell)?,
                tsv::parse(phase)?,
                job.to_string(),
                coin.to_string(),
                tsv::parse(sd)?,
                tsv::parse(t_gone)?,
            );
            let [ref_price, extreme] = tsv::fields(&line, &px)?;
            for &i in at_of.get(&k).into_iter().flatten() {
                let Some(r) = raw.get_mut(i) else { continue };
                orders += usize::from(r.lot.t_blow == 0);
                r.lot.t_blow = tsv::parse(t_blow)?;
                r.lot.t_order = tsv::parse(t_order)?;
                r.lot.blow_pct = tsv::parse(blow)?;
                r.lot.ref_price = tsv::parse(ref_price)?;
                r.lot.extreme = tsv::parse(extreme)?;
            }
        }
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell", "phase", "job", "coin", "sd", "t_in_ms", "mfe_r", "mae_r", "pos",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_in, mfe, mae, pos] = tsv::fields(&line, &at)?;
            let pos: u32 = tsv::parse(pos)?;
            let k = (
                tsv::parse(cell)?,
                tsv::parse(phase)?,
                job.to_string(),
                coin.to_string(),
                tsv::parse(sd)?,
                tsv::parse(t_in)?,
            );
            for &i in at_of.get(&k).into_iter().flatten() {
                let Some(r) = raw.get_mut(i).filter(|r| r.pos == pos) else {
                    continue;
                };
                r.lot.mfe_r = tsv::parse(mfe)?;
                r.lot.mae_r = tsv::parse(mae)?;
                risks += 1;
            }
        }
    }
    ensure!(
        orders == raw.len() && risks == raw.len(),
        "{} lots, {orders} with an order, {risks} with a risk row",
        raw.len()
    );
    Ok(())
}

/// (coin, day) -> ($ of the day, price step x 1e8)
pub type Days = HashMap<(String, i64), (f64, i64)>;

fn read_days(path: &Path) -> Result<Days> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "day", "usd", "step_e8"])?;
    let mut out = Days::new();
    for line in lines {
        let line = line?;
        let [sym, day, usd, step] = tsv::fields(&line, &at)?;
        out.entry((sym.to_string(), tsv::parse(day)?))
            .or_insert((tsv::parse(usd)?, tsv::parse(step)?));
    }
    Ok(out)
}

fn band_of(usd: Option<f64>) -> usize {
    usd.map_or(BANDS.len() + 1, |v| {
        BANDS.iter().take_while(|&&hi| v >= hi).count()
    })
}

fn worst_quarter(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len().div_ceil(4);
    if n == 0 {
        0.0
    } else {
        mean(v.get(v.len() - n..).unwrap_or(&[]))
    }
}

/// A volume band with fewer walked lots than this has no charge of its own.
const BAND_MIN_LOTS: usize = 20;

/// The step, the volume and the three prices of every lot.
fn price(raw: Vec<Raw>, days: &Days, base: u32, extra: Vec<Raw>) -> Vec<(Position, Lot)> {
    let day_of = |l: &Lot| l.t_blow.div_euclid(DAY_MS);
    let with: Vec<Raw> = raw
        .into_iter()
        .map(|mut r| {
            let d = day_of(&r.lot);
            let step = days
                .get(&(r.lot.coin.clone(), d))
                .or_else(|| days.get(&(r.lot.coin.clone(), d - 1)))
                .map(|x| x.1);
            r.lot.step_e8 = step;
            r.lot.step =
                step.map(|s| f64::from(u32::try_from(s).unwrap_or(u32::MAX)) / 1e8 / r.lot.p_in);
            r.lot.vol = days.get(&(r.lot.coin.clone(), d - 1)).map(|x| x.0);
            r
        })
        .collect();
    let mut gaps: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut every = Vec::new();
    let extra: Vec<Raw> = extra
        .into_iter()
        .map(|mut r| {
            r.lot.vol = days
                .get(&(r.lot.coin.clone(), day_of(&r.lot) - 1))
                .map(|x| x.0);
            r
        })
        .collect();
    for r in with.iter().filter(|r| r.lot.cell == base).chain(&extra) {
        if let Some(w) = r.walked {
            gaps.entry(band_of(r.lot.vol))
                .or_default()
                .push(r.model - w);
            every.push(r.model - w);
        }
    }
    let any = worst_quarter(every);
    // an unknown volume of the day before is no band (R5): such a lot, and one of a thin band, takes the charge of all bands
    let gaps: HashMap<usize, f64> = gaps
        .into_iter()
        .filter(|(b, v)| *b <= BANDS.len() && v.len() >= BAND_MIN_LOTS)
        .map(|(b, v)| (b, worst_quarter(v)))
        .collect();
    with.into_iter()
        .map(|r| {
            let at = (key(&r), r.pos);
            let mut l = r.lot;
            l.unknown = r.walked.is_none();
            l.model_bps = r.model;
            let charged = r.model - gaps.get(&band_of(l.vol)).copied().unwrap_or(any);
            let last = r.walked.unwrap_or(charged);
            let shift = |px: Option<f64>| match (px, r.real_px, r.walked) {
                (Some(x), Some(used), Some(_)) => f64::from(l.sd) * (x - used) / l.p_in * 1e4,
                _ => 0.0,
            };
            l.own_bps = last + shift(r.own_px);
            l.after_bps = last + shift(r.after_px);
            l.worst_bps = l.own_bps.min(last).min(l.after_bps);
            (at, l)
        })
        .collect()
}

/// The parts of one position as one lot: the sizes add up, the nets are weighted by them, it is gone when the last part is.
pub fn merged<K: Ord>(parts: impl IntoIterator<Item = (K, Lot)>) -> Vec<Lot> {
    let mut by: BTreeMap<K, Lot> = BTreeMap::new();
    for (k, l) in parts {
        match by.entry(k) {
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(l);
            }
            std::collections::btree_map::Entry::Occupied(mut e) => {
                let a = e.get_mut();
                let size = a.size + l.size;
                a.own_bps = (a.own_bps * a.size + l.own_bps * l.size) / size;
                a.worst_bps = (a.worst_bps * a.size + l.worst_bps * l.size) / size;
                a.model_bps = (a.model_bps * a.size + l.model_bps * l.size) / size;
                a.after_bps = (a.after_bps * a.size + l.after_bps * l.size) / size;
                a.size = size;
                a.t_out = a.t_out.max(l.t_out);
                a.unknown |= l.unknown;
            }
        }
    }
    by.into_values().collect()
}

/// The lots whose place in the slice is kept.
fn pick<'a>(from: &[&'a Lot], keep: impl Fn(usize) -> bool) -> Vec<&'a Lot> {
    from.iter()
        .enumerate()
        .filter(|(i, _)| keep(*i))
        .map(|(_, l)| *l)
        .collect()
}

/// Sum R a grid of the lots.
fn sum_r(lots: &[&Lot]) -> f64 {
    lots.iter().map(|l| l.r()).sum::<f64>() / GRIDS
}

fn in_set<'a>(lots: &[&'a Lot], s: Set) -> Vec<&'a Lot> {
    lots.iter().copied().filter(|l| l.in_set(s)).collect()
}

/// (coin that gives the most of `a` less `b`, the difference without it)
fn without_best(a: &[&Lot], b: &[&Lot]) -> (String, f64) {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for l in a {
        *by.entry(&l.coin).or_default() += l.r() / GRIDS;
    }
    for l in b {
        *by.entry(&l.coin).or_default() -= l.r() / GRIDS;
    }
    let all: f64 = by.values().sum();
    by.into_iter()
        .max_by(|x, y| x.1.total_cmp(&y.1))
        .map_or_else(|| ("-".to_string(), all), |(c, v)| (c.to_string(), all - v))
}

struct Table {
    name: &'static str,
    head: &'static str,
    rows: Vec<String>,
}

impl Table {
    fn new(name: &'static str, head: &'static str) -> Table {
        Table {
            name,
            head,
            rows: Vec::new(),
        }
    }
    fn push(&mut self, fields: &[String]) {
        self.rows.push(fields.join("\t"));
    }
    fn write(&self, dir: &Path) -> Result<()> {
        let path = dir.join(self.name);
        let text = format!(
            "{}\n{}\n",
            self.head.replace(' ', "\t"),
            self.rows.join("\n")
        );
        std::fs::write(&path, text).with_context(|| format!("write {}", path.display()))
    }
}

struct Read<'a> {
    names: &'a BTreeMap<u32, String>,
    cells: BTreeMap<u32, Vec<&'a Lot>>,
    /// the cell the books stand against: 1700, `short.rs`: 1504
    base: u32,
    /// the cells of the tables; empty = the rule of `map` by the base
    only: Vec<u32>,
    draws: usize,
    seed: u64,
}

impl<'a> Read<'a> {
    fn lots(&self, cell: u32) -> &[&'a Lot] {
        self.cells.get(&cell).map_or(&[], Vec::as_slice)
    }
    fn name(&self, cell: u32) -> String {
        self.names.get(&cell).cloned().unwrap_or_default()
    }
    fn band(&self, blocks: &[f64]) -> (f64, f64, f64, f64, f64) {
        band(blocks, self.draws, self.seed)
    }
    /// the cells of the map: the base and the 29 changes; `short.rs`: its base and its four cells
    fn map(&self) -> impl Iterator<Item = u32> + '_ {
        let own = self.base;
        self.names.keys().copied().filter(move |&c| {
            if !self.only.is_empty() {
                self.only.contains(&c)
            } else if own == BASE {
                (BASE..1730).contains(&c)
            } else {
                c == own || (1731..=1734).contains(&c)
            }
        })
    }

    fn cells_table(&self) -> Table {
        let mut t = Table::new("recheck-cells.tsv", "cell name set lots mean_r sum_r sum_lo sum_hi won win_over_loss mfe_r mae_r long_r short_r oct_r nov_r dec_r worst_price_r top_coin without_top_r unknown_lots unknown_usd");
        for c in self.map() {
            for (set, s) in SETS {
                let v = in_set(self.lots(c), s);
                let r: Vec<f64> = v.iter().map(|l| l.r()).collect();
                let wins: Vec<f64> = r.iter().copied().filter(|&x| x > 0.0).collect();
                let losses: Vec<f64> = r.iter().copied().filter(|&x| x <= 0.0).collect();
                let part = |keep: &dyn Fn(&Lot) -> bool| {
                    v.iter().filter(|l| keep(l)).map(|l| l.r()).sum::<f64>() / GRIDS
                };
                let (_, lo, hi, _, _) = self.band(&blocks_of(v.iter().copied(), Lot::r));
                let (coin, without) = without_best(&v, &[]);
                t.push(&[
                    c.to_string(),
                    self.name(c),
                    set.into(),
                    num(float(v.len()) / GRIDS),
                    num(mean(&r)),
                    num(sum_r(&v)),
                    num(lo),
                    num(hi),
                    num(float(wins.len()) / float(v.len())),
                    num(mean(&wins) / -mean(&losses)),
                    num(mean(&v.iter().map(|l| l.mfe_r).collect::<Vec<_>>())),
                    num(mean(&v.iter().map(|l| l.mae_r).collect::<Vec<_>>())),
                    num(part(&|l| l.sd > 0)),
                    num(part(&|l| l.sd < 0)),
                    num(part(&|l| l.month() == 0)),
                    num(part(&|l| l.month() == 1)),
                    num(part(&|l| l.month() == 2)),
                    num(v.iter().map(|l| l.worst_usd() / R_USD).sum::<f64>() / GRIDS),
                    coin,
                    num(without),
                    num(float(v.iter().filter(|l| l.unknown).count()) / GRIDS),
                    num(v.iter().filter(|l| l.unknown).map(|l| l.usd()).sum::<f64>() / GRIDS),
                ]);
            }
        }
        t
    }

    /// MAIN 1: D = sum R of the cell less the base, a word on the fine step only.
    fn main_table(&self) -> Table {
        struct D {
            cell: u32,
            d: f64,
            lo: f64,
            hi: f64,
            se28: f64,
            p: f64,
            base: f64,
            oct: f64,
            late: f64,
            coin: String,
            without: f64,
        }
        let mut by_set = Vec::new();
        for (set, s) in SETS {
            let base = in_set(self.lots(BASE), s);
            let base_blocks = blocks_of(base.iter().copied(), Lot::r);
            let v: Vec<D> = self
                .map()
                .filter(|&c| c != BASE)
                .map(|cell| {
                    let v = in_set(self.lots(cell), s);
                    let diff = minus(&blocks_of(v.iter().copied(), Lot::r), &base_blocks);
                    let (d, lo, hi, se28, p) = self.band(&diff);
                    let month = |first: bool| {
                        let f = |x: &&&Lot| (x.month() == 0) == first;
                        (v.iter().filter(f).map(|l| l.r()).sum::<f64>()
                            - base.iter().filter(f).map(|l| l.r()).sum::<f64>())
                            / GRIDS
                    };
                    let (coin, without) = without_best(&v, &base);
                    D {
                        cell,
                        d,
                        lo,
                        hi,
                        se28,
                        p,
                        base: sum_r(&base),
                        oct: month(true),
                        late: month(false),
                        coin,
                        without,
                    }
                })
                .collect();
            by_set.push((set, v));
        }
        let mut t = Table::new("recheck-main1.tsv", "set cell name se28_r se28_of_base d_r lo hi p holm base_r oct_r nov_dec_r best_coin without_best_r weakens word");
        for (set, v) in &by_set {
            let passed = holm(&v.iter().map(|x| x.p).collect::<Vec<_>>(), 0.025);
            let rest = by_set.iter().find(|x| x.0 == "rest");
            for (x, &pass) in v.iter().zip(&passed) {
                let weakens = WEAKENS.contains(&x.cell);
                let candidate =
                    pass && x.lo > 0.0 && x.oct > 0.0 && x.late > 0.0 && x.without > 0.0;
                let mut word = if *set != "fine" {
                    "-".to_string()
                } else if candidate {
                    "candidate".to_string()
                } else if weakens && x.hi < 0.0 {
                    "carries".to_string()
                } else if weakens && x.lo > -0.1 * x.base {
                    "can go".to_string()
                } else {
                    format!("not told apart (sees from {:.0} R)", x.se28)
                };
                let other = rest.and_then(|r| r.1.iter().find(|y| y.cell == x.cell));
                if let Some(o) = other.filter(|_| *set == "fine") {
                    let (same, opposite) = match word.as_str() {
                        "candidate" => (o.lo > 0.0, o.hi < 0.0),
                        "carries" => (o.hi < 0.0, o.lo > 0.0),
                        "can go" => (o.lo > -0.1 * o.base, o.hi < 0.0),
                        _ => (true, false),
                    };
                    if opposite {
                        word = format!("withdrawn ({word}: the rest shows the other sign)");
                    } else if !same {
                        word.push_str(", only there");
                    }
                }
                t.push(&[
                    (*set).to_string(),
                    x.cell.to_string(),
                    self.name(x.cell),
                    num(x.se28),
                    num(x.se28 / x.base),
                    num(x.d),
                    num(x.lo),
                    num(x.hi),
                    num(x.p),
                    u8::from(pass).to_string(),
                    num(x.base),
                    num(x.oct),
                    num(x.late),
                    x.coin.clone(),
                    num(x.without),
                    u8::from(weakens).to_string(),
                    word,
                ]);
            }
        }
        t
    }

    fn peaks(&self) -> Table {
        let mut t = Table::new(
            "recheck-peaks.tsv",
            "set rule peak_r lo hi se28 above_zero base_r neighbour1_r neighbour2_r",
        );
        for (set, s) in SETS {
            for (name, a, b) in PEAKS {
                let of = |c: u32| {
                    let v = in_set(self.lots(c), s);
                    (blocks_of(v.iter().copied(), Lot::r), sum_r(&v))
                };
                let (base, x, y) = (of(BASE), of(a), of(b));
                let peak: Vec<f64> = base
                    .0
                    .iter()
                    .zip(x.0.iter().zip(&y.0))
                    .map(|(b, (x, y))| b - (x + y) / 2.0)
                    .collect();
                let (d, lo, hi, se28, _) = self.band(&peak);
                t.push(&[
                    set.into(),
                    name.into(),
                    num(d),
                    num(lo),
                    num(hi),
                    num(se28),
                    u8::from(lo > 0.0).to_string(),
                    num(base.1),
                    num(x.1),
                    num(y.1),
                ]);
            }
        }
        t
    }

    /// P01 - P06: the lots of the base kept and lost and the new ones; P09: with and without the lots that open over an open one.
    fn episodes(&self) -> Table {
        let mut t = Table::new(
            "recheck-kept.tsv",
            "set cell name row lots sum_r mean_r base_r_of_the_same",
        );
        for (set, s) in SETS {
            let base = in_set(self.lots(BASE), s);
            for c in 1701..=1706 {
                let v = in_set(self.lots(c), s);
                let pairs = matched(&base, &v);
                let in_b: BTreeSet<usize> = pairs.iter().map(|p| p.0).collect();
                let in_c: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
                for (row, lots, was) in [
                    (
                        "kept",
                        pick(&v, |i| in_c.contains(&i)),
                        sum_r(&pick(&base, |i| in_b.contains(&i))),
                    ),
                    ("lost", pick(&base, |i| !in_b.contains(&i)), f64::NAN),
                    ("new", pick(&v, |i| !in_c.contains(&i)), f64::NAN),
                ] {
                    let r: Vec<f64> = lots.iter().map(|l| l.r()).collect();
                    t.push(&[
                        set.into(),
                        c.to_string(),
                        self.name(c),
                        row.into(),
                        num(float(lots.len()) / GRIDS),
                        num(sum_r(&lots)),
                        num(mean(&r)),
                        num(was),
                    ]);
                }
            }
            let v = in_set(self.lots(1709), s);
            let over = |l: &&Lot| {
                v.iter().any(|o| {
                    o.phase == l.phase
                        && o.sd == l.sd
                        && o.coin == l.coin
                        && o.t_in < l.t_in
                        && o.t_out > l.t_in
                })
            };
            let (with, without): (Vec<&Lot>, Vec<&Lot>) = v.iter().copied().partition(over);
            for (row, lots) in [("over_an_open_one", with), ("without_them", without)] {
                let r: Vec<f64> = lots.iter().map(|l| l.r()).collect();
                t.push(&[
                    set.into(),
                    "1709".into(),
                    self.name(1709),
                    row.into(),
                    num(float(lots.len()) / GRIDS),
                    num(sum_r(&lots)),
                    num(mean(&r)),
                    num(f64::NAN),
                ]);
            }
        }
        t
    }

    /// By the wait from the arrival of the order to its fill.
    fn waits(&self) -> Table {
        let mut t = Table::new(
            "recheck-wait.tsv",
            "set cell name wait_ms lots sum_r mean_r",
        );
        for (set, s) in SETS {
            for c in self.map() {
                let v = in_set(self.lots(c), s);
                let mut from = i64::MIN;
                let mut rows: Vec<(&str, Vec<&Lot>)> = Vec::new();
                for (label, to) in WAITS {
                    let of = v
                        .iter()
                        .copied()
                        .filter(|l| {
                            let w = l.t_in - l.t_order;
                            w > from && w <= to
                        })
                        .collect();
                    rows.push((label, of));
                    from = to;
                }
                rows.push((
                    "over_20",
                    v.iter()
                        .copied()
                        .filter(|l| l.t_in - l.t_order > 20)
                        .collect(),
                ));
                for (label, lots) in rows {
                    let r: Vec<f64> = lots.iter().map(|l| l.r()).collect();
                    t.push(&[
                        set.into(),
                        c.to_string(),
                        self.name(c),
                        label.into(),
                        num(float(lots.len()) / GRIDS),
                        num(sum_r(&lots)),
                        num(mean(&r)),
                    ]);
                }
            }
        }
        t
    }

    /// One 500 $ deposit: the fine step and every contract, each cell, against the base at an equal SD of the day.
    fn books(&self) -> Table {
        let mut t = Table::new("recheck-books.tsv", "set cell name usd pct dd_usd mean_over_sd sharpe msd_less_base msd_lo msd_hi trades won win_over_loss worst_usd mfe_r mae_r oct_usd nov_usd dec_usd long_usd short_usd top_coin without_top_usd worst_price_usd worst_price_dd");
        for (set, s) in [("fine", Set::Fine), ("all", Set::All)] {
            let daily = |v: &[&Lot]| {
                let mut d = vec![0.0; DAYS];
                for l in v {
                    if let Some(x) = d.get_mut(l.day()) {
                        *x += l.usd() / GRIDS;
                    }
                }
                d
            };
            let base = daily(&grant(&in_set(self.lots(self.base), s)));
            for c in self.map() {
                let v = grant(&in_set(self.lots(c), s));
                let d = daily(&v);
                let (diff, lo, hi) = msd_diff(&d, &base, self.draws, self.seed);
                let usd: Vec<f64> = v.iter().map(|l| l.usd()).collect();
                let wins: Vec<f64> = usd.iter().copied().filter(|&x| x > 0.0).collect();
                let losses: Vec<f64> = usd.iter().copied().filter(|&x| x <= 0.0).collect();
                let part = |keep: &dyn Fn(&Lot) -> bool| {
                    v.iter().filter(|l| keep(l)).map(|l| l.usd()).sum::<f64>() / GRIDS
                };
                let dd = |f: &dyn Fn(&Lot) -> f64| {
                    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
                    for l in &v {
                        by.entry(l.phase).or_default().push((l.t_out, f(l)));
                    }
                    mean(
                        &by.values_mut()
                            .map(|x| drawdown_of(x).0)
                            .collect::<Vec<_>>(),
                    )
                };
                let (coin, without) = without_best(&v, &[]);
                let total: f64 = usd.iter().sum::<f64>() / GRIDS;
                t.push(&[
                    set.into(),
                    c.to_string(),
                    self.name(c),
                    num(total),
                    num(total / DEPOSIT * 100.0),
                    num(dd(&Lot::usd)),
                    num(msd(&d)),
                    num(msd(&d) * 365f64.sqrt()),
                    num(diff),
                    num(lo),
                    num(hi),
                    num(float(v.len()) / GRIDS),
                    num(float(wins.len()) / float(v.len())),
                    num(mean(&wins) / -mean(&losses)),
                    num(usd.iter().copied().fold(f64::NAN, f64::min)),
                    num(mean(&v.iter().map(|l| l.mfe_r).collect::<Vec<_>>())),
                    num(mean(&v.iter().map(|l| l.mae_r).collect::<Vec<_>>())),
                    num(part(&|l| l.month() == 0)),
                    num(part(&|l| l.month() == 1)),
                    num(part(&|l| l.month() == 2)),
                    num(part(&|l| l.sd > 0)),
                    num(part(&|l| l.sd < 0)),
                    coin,
                    num(without * R_USD),
                    num(v.iter().map(|l| l.worst_usd()).sum::<f64>() / GRIDS),
                    num(dd(&Lot::worst_usd)),
                ]);
            }
        }
        t
    }
}

/// Mean over the standard deviation (n - 1) of the daily $.
pub fn msd(d: &[f64]) -> f64 {
    let m = mean(d);
    let v = d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / float(d.len().saturating_sub(1));
    m / v.sqrt()
}

/// (`msd(a) - msd(b)`, 2.5 %, 97.5 %): the same 3-day blocks drawn for both.
fn msd_diff(a: &[f64], b: &[f64], draws: usize, seed: u64) -> (f64, f64, f64) {
    // the drawn block numbers, one draw at a time: a block's daily values go in whole
    let mut rng = crate::wickentry::retune::natr::Rng(seed);
    let mut out: Vec<f64> = (0..draws)
        .map(|_| {
            let (mut x, mut y) = (Vec::new(), Vec::new());
            for _ in 0..BLOCKS {
                let k = rng.below(BLOCKS);
                let range = k * 3..(k * 3 + 3).min(DAYS);
                x.extend_from_slice(a.get(range.clone()).unwrap_or(&[]));
                y.extend_from_slice(b.get(range).unwrap_or(&[]));
            }
            msd(&x) - msd(&y)
        })
        .collect();
    out.sort_by(f64::total_cmp);
    (msd(a) - msd(b), quantile(&out, 25), quantile(&out, 975))
}

/// One row of a regression: the block, the regressors (the constant first) and R.
pub type Obs = (usize, Vec<f64>, f64);
/// A lot with its step, day volume and listing age, each as log10.
type Known<'a> = (&'a Lot, f64, f64, f64);

fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| {
            let at = |i: usize| a.get(i).and_then(|r| r.get(c)).map_or(0.0, |v| v.abs());
            at(i).total_cmp(&at(j))
        })?;
        a.swap(c, p);
        b.swap(c, p);
        let row = a.get(c)?.clone();
        let (lead, top) = (*row.get(c)?, *b.get(c)?);
        if lead.abs() < 1e-12 {
            return None;
        }
        for (i, (r, y)) in a.iter_mut().zip(b.iter_mut()).enumerate() {
            if i == c {
                continue;
            }
            let f = r.get(c)? / lead;
            for (x, t) in r.iter_mut().zip(&row) {
                *x -= f * t;
            }
            *y -= f * top;
        }
    }
    b.iter()
        .enumerate()
        .map(|(i, y)| Some(y / a.get(i)?.get(i)?))
        .collect()
}

/// Least squares over the blocks drawn `weight[b]` times.
fn ols(obs: &[Obs], weight: &[f64]) -> Option<Vec<f64>> {
    let k = obs.first()?.1.len();
    let mut xx = vec![vec![0.0; k]; k];
    let mut xy = vec![0.0; k];
    for (block, x, y) in obs {
        let w = weight.get(*block).copied().unwrap_or(0.0);
        for ((row, s), &xi) in xx.iter_mut().zip(xy.iter_mut()).zip(x) {
            for (c, &xj) in row.iter_mut().zip(x) {
                *c += w * xi * xj;
            }
            *s += w * xi * y;
        }
    }
    solve(xx, xy)
}

/// The slope of the second regressor: (slope, 2.5 %, 97.5 %, 2.8 SE, the draws' slopes in draw order).
pub fn slope(obs: &[Obs], draws: usize, seed: u64) -> (f64, f64, f64, f64, Vec<f64>) {
    let at = |w: &[f64]| {
        ols(obs, w)
            .and_then(|b| b.get(1).copied())
            .unwrap_or(f64::NAN)
    };
    let point = at(&[1.0; BLOCKS]);
    let mut rng = crate::wickentry::retune::natr::Rng(seed);
    let all: Vec<f64> = (0..draws)
        .map(|_| {
            let mut w = [0.0; BLOCKS];
            for _ in 0..BLOCKS {
                if let Some(x) = w.get_mut(rng.below(BLOCKS)) {
                    *x += 1.0;
                }
            }
            at(&w)
        })
        .collect();
    let mut sorted: Vec<f64> = all.iter().copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    let m = mean(&sorted);
    let se = (sorted.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / float(sorted.len())).sqrt();
    (
        point,
        quantile(&sorted, 25),
        quantile(&sorted, 975),
        2.8 * se,
        all,
    )
}

/// The coins whose price step changed inside the period, by the day file: (coin, its first step).
pub fn changed_steps(days: &Days) -> BTreeMap<&str, i64> {
    let mut by: BTreeMap<&str, BTreeMap<i64, i64>> = BTreeMap::new();
    for ((coin, day), x) in days {
        if (FIRST_DAY..=LAST_DAY).contains(day) && coin != DROPPED {
            by.entry(coin).or_default().insert(*day, x.1);
        }
    }
    by.into_iter()
        .filter_map(|(coin, v)| {
            let first = *v.values().next()?;
            v.values().any(|&s| s != first).then_some((coin, first))
        })
        .collect()
}

/// Does another lot of the coin and side, filled at `other`, take the lot filled at `t_in` out of the set? `past`: only one filled at
/// or before it (known at the fill); else one on either side, which looks ahead: a blow that grows takes itself out.
pub fn opened_near(t_in: i64, other: i64, past: bool) -> bool {
    let d = t_in - other;
    if past {
        (0..=MATCH_MS).contains(&d)
    } else {
        d.abs() <= MATCH_MS
    }
}

/// The blows of 3 - 4 % of P01 that no lot of the base or the 4 % cell of the coin and side had opened (`opened_near`).
fn fresh_3_4<'a>(read: &Read<'a>, past: bool) -> Vec<&'a Lot> {
    let mut seen: HashMap<(u32, &str, i8), Vec<i64>> = HashMap::new();
    for l in read.lots(BASE).iter().chain(read.lots(1702)) {
        seen.entry((l.phase, l.coin.as_str(), l.sd))
            .or_default()
            .push(l.t_in);
    }
    read.lots(1701)
        .iter()
        .copied()
        .filter(|l| (3.0..4.0).contains(&l.blow_pct))
        .filter(|l| {
            !seen
                .get(&(l.phase, l.coin.as_str(), l.sd))
                .is_some_and(|v| v.iter().any(|&x| opened_near(l.t_in, x, past)))
        })
        .collect()
}

/// The price step of the day before over the entry price (the day's own where the day before is not on file).
fn step_before(l: &Lot, days: &Days) -> Option<f64> {
    let day = l.t_blow.div_euclid(DAY_MS);
    days.get(&(l.coin.clone(), day - 1))
        .or_else(|| days.get(&(l.coin.clone(), day)))
        .map(|x| f64::from(u32::try_from(x.1).unwrap_or(u32::MAX)) / 1e8 / l.p_in)
}

/// The names of the two 3 - 4 % sets: the one that is read and the old one.
const FRESH: &str = "fresh_3_4";
const AHEAD: &str = "no grown blow (looks ahead)";

/// The old set, the lots the past-only filter adds and the new set; and the lots it still takes out by a fill after their send.
fn fresh_table(read: &Read<'_>) -> Table {
    let mut t = Table::new(
        "recheck-fresh.tsv",
        "set part lots sum_r mean_r mean_lo mean_hi",
    );
    let (new, old) = (fresh_3_4(read, true), fresh_3_4(read, false));
    let key = |l: &&Lot| (l.phase, l.coin.clone(), l.sd, l.t_in);
    let had: BTreeSet<_> = old.iter().map(key).collect();
    let added: Vec<&Lot> = new
        .iter()
        .copied()
        .filter(|l| !had.contains(&key(l)))
        .collect();
    let kept: BTreeSet<_> = new.iter().map(key).collect();
    let late: Vec<&Lot> = read
        .lots(1701)
        .iter()
        .copied()
        .filter(|l| (3.0..4.0).contains(&l.blow_pct) && !kept.contains(&key(l)))
        .filter(|l| {
            !read.lots(BASE).iter().chain(read.lots(1702)).any(|o| {
                o.phase == l.phase
                    && o.sd == l.sd
                    && o.coin == l.coin
                    && o.t_in <= l.t_order
                    && opened_near(l.t_in, o.t_in, true)
            })
        })
        .collect();
    for (set, s) in SETS {
        for (part, lots) in [
            (AHEAD, &old),
            ("added", &added),
            (FRESH, &new),
            ("out, the other lot filled after our send", &late),
        ] {
            let v = in_set(lots, s);
            let n = float(v.len()) / GRIDS;
            let (sum, lo, hi, _, _) = read.band(&blocks_of(v.iter().copied(), Lot::r));
            t.push(&[
                set.into(),
                part.into(),
                num(n),
                num(sum),
                num(sum / n),
                num(lo / n),
                num(hi / n),
            ]);
        }
    }
    t
}

/// MAIN 3: does R fall as the price step grows (3a), and is it the age of the listing or the price (3c)?
fn step_table(read: &Read<'_>, ages: &HashMap<String, i64>, days: &Days) -> Table {
    let changed = changed_steps(days);
    let mut t = Table::new(
        "recheck-step.tsv",
        "part lots value lo hi se28 share_lost share_lo share_hi word",
    );
    let (fresh, ahead) = (fresh_3_4(read, true), fresh_3_4(read, false));
    let age = |l: &Lot| {
        ages.get(&l.coin).map(|&on| {
            let days = i32::try_from((l.t_blow - on) / DAY_MS).unwrap_or(0).max(1);
            f64::from(days).log10()
        })
    };
    for (who, lots) in [
        (FRESH, &fresh[..]),
        (AHEAD, &ahead[..]),
        ("base", read.lots(BASE)),
    ] {
        // 3a again with the step that is known before the blow
        let early: Vec<Obs> = lots
            .iter()
            .filter_map(|&l| {
                let x = vec![1.0, step_before(l, days)?.log10(), l.vol?.log10()];
                age(l)?;
                Some((l.block(), x, l.r()))
            })
            .collect();
        let s = slope(&early, read.draws, read.seed);
        let word = if who != FRESH {
            "label".to_string()
        } else if s.2 < 0.0 {
            "the step carries".to_string()
        } else {
            format!("not told apart (sees from {:.2} R a tenfold)", s.3)
        };
        t.push(&[
            format!("{who}: 3a with the step of the day before"),
            num(float(early.len()) / GRIDS),
            num(s.0),
            num(s.1),
            num(s.2),
            num(s.3),
            "-".into(),
            "-".into(),
            "-".into(),
            word,
        ]);
        let known: Vec<Known<'_>> = lots
            .iter()
            .filter_map(|&l| Some((l, l.step?.log10(), l.vol?.log10(), age(l)?)))
            .collect();
        let obs = |extra: &dyn Fn(&Known<'_>) -> Option<f64>| -> Vec<Obs> {
            known
                .iter()
                .map(|k| {
                    let mut x = vec![1.0, k.1, k.2];
                    x.extend(extra(k));
                    (k.0.block(), x, k.0.r())
                })
                .collect()
        };
        let n = num(float(known.len()) / GRIDS);
        let base = slope(&obs(&|_| None), read.draws, read.seed);
        let carries = base.2 < 0.0;
        let word = if who != FRESH {
            "label".to_string()
        } else if carries {
            "the step carries".to_string()
        } else {
            format!("not told apart (sees from {:.2} R a tenfold)", base.3)
        };
        t.push(&[
            format!("{who}: 3a slope of R a tenfold of the step, beside the volume"),
            n.clone(),
            num(base.0),
            num(base.1),
            num(base.2),
            num(base.3),
            "-".into(),
            "-".into(),
            "-".into(),
            word,
        ]);
        for (name, third) in [
            ("age of the listing", obs(&|k| Some(k.3))),
            ("price", obs(&|k| Some(k.0.p_in.log10()))),
        ] {
            let with = slope(&third, read.draws, read.seed);
            let mut lost: Vec<f64> = base
                .4
                .iter()
                .zip(&with.4)
                .map(|(a, b)| 1.0 - b / a)
                .filter(|v| v.is_finite())
                .collect();
            lost.sort_by(f64::total_cmp);
            let share = 1.0 - with.0 / base.0;
            let word = if who != FRESH {
                "label"
            } else if !carries {
                "not read: 3a does not carry"
            } else if share >= 0.5 {
                "this one is the reason"
            } else {
                "not this one"
            };
            t.push(&[
                format!("{who}: 3c with the {name}"),
                n.clone(),
                num(with.0),
                num(with.1),
                num(with.2),
                num(with.3),
                num(share),
                num(quantile(&lost, 25)),
                num(quantile(&lost, 975)),
                word.into(),
            ]);
        }
        // inside one coin: both sides less the coin's mean
        let mut by: BTreeMap<&str, Vec<(usize, f64, f64)>> = BTreeMap::new();
        for k in &known {
            by.entry(&k.0.coin)
                .or_default()
                .push((k.0.block(), k.1, k.0.r()));
        }
        let inside: Vec<Obs> = by
            .values()
            .flat_map(|v| {
                let mx = mean(&v.iter().map(|a| a.1).collect::<Vec<_>>());
                let my = mean(&v.iter().map(|a| a.2).collect::<Vec<_>>());
                v.iter().map(move |a| (a.0, vec![1.0, a.1 - mx], a.2 - my))
            })
            .collect();
        let s = slope(&inside, read.draws, read.seed);
        t.push(&[
            format!("{who}: label, the slope inside one coin"),
            n.clone(),
            num(s.0),
            num(s.1),
            num(s.2),
            num(s.3),
            "-".into(),
            "-".into(),
            "-".into(),
            "label".into(),
        ]);
        for (name, lo, hi) in [
            ("step under 0.01 %", 0.0, FINE),
            ("step 0.01 - 0.05 %", FINE, WIDE),
            ("step 0.05 % and up", WIDE, f64::INFINITY),
        ] {
            let v: Vec<&Lot> = lots
                .iter()
                .copied()
                .filter(|l| l.step.is_some_and(|x| x >= lo && x < hi))
                .collect();
            push_mean(&mut t, &format!("{who}: mean R, {name}"), &v, read);
        }
        for (name, before) in [("before", true), ("after", false)] {
            let v: Vec<&Lot> = lots
                .iter()
                .copied()
                .filter(|l| {
                    changed
                        .get(l.coin.as_str())
                        .is_some_and(|&f| l.step_e8.is_some_and(|s| (s == f) == before))
                })
                .collect();
            push_mean(
                &mut t,
                &format!(
                    "{who}: mean R {name} the step change, {} coins changed",
                    changed.len()
                ),
                &v,
                read,
            );
        }
    }
    t
}

/// A label row: lots, mean R and its band over 3-day blocks.
fn push_mean(t: &mut Table, name: &str, v: &[&Lot], read: &Read<'_>) {
    let n = float(v.len()) / GRIDS;
    let (sum, lo, hi, se28, _) = read.band(&blocks_of(v.iter().copied(), Lot::r));
    t.push(&[
        name.into(),
        num(n),
        num(sum / n),
        num(lo / n),
        num(hi / n),
        num(se28 / n),
        "-".into(),
        "-".into(),
        "-".into(),
        "label".into(),
    ]);
}

/// What the tape says before a base lot: had a smaller run of the same side bounced before the extreme was taken (H-500), and how far
/// the price came back from the extreme before the fill, a share of the blow (H-502).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Before {
    /// the tape of the lot's span was readable
    pub read: bool,
    pub bounced: bool,
    pub back: Option<f64>,
}

/// `t`, `p`: the prints from 61 s before the blow up to the fill (not with it). A blow of 2.5 % in 1 s of the lot's side in the minute
/// before, then a pullback of 2 % from its running extreme, then the order's extreme taken beyond it = after a bounce; else one run.
pub fn before(t: &[i64], p: &[f64], l: &Lot) -> Before {
    // `u` rises with the blow
    let dir = -f64::from(l.sd);
    let (top, from) = (dir * l.extreme, dir * l.ref_price);
    let tol = l.extreme.abs() * 1e-9;
    let mut j = 0usize;
    let mut start = None;
    for (i, (&ti, &pi)) in t.iter().zip(p).enumerate() {
        while t.get(j).is_some_and(|&x| x <= ti - 1000) {
            j += 1;
        }
        if ti >= l.t_blow {
            break;
        }
        if ti < l.t_blow - 60_000 {
            continue;
        }
        let Some(&was) = j.checked_sub(1).and_then(|k| p.get(k)) else {
            continue;
        };
        if dir * (pi - was) / was >= 0.025 {
            start = Some(i);
            break;
        }
    }
    let mut out = Before {
        read: true,
        ..Before::default()
    };
    if let Some(i) = start {
        let mut peak = f64::NEG_INFINITY;
        let mut back = false;
        for &px in p.iter().skip(i) {
            let u = dir * px;
            if u >= top - tol {
                out.bounced = back && peak < top - tol;
                break;
            }
            peak = peak.max(u);
            back |= (peak - u) / peak.abs() >= 0.02;
        }
    }
    let blow = top - from;
    let reached = t
        .iter()
        .zip(p)
        .position(|(&ti, &px)| ti >= l.t_blow && dir * px >= top - tol);
    if let (Some(i), true) = (reached, blow > 0.0) {
        let far = p
            .iter()
            .skip(i)
            .map(|&px| top - dir * px)
            .fold(0.0, f64::max);
        out.back = Some(far / blow);
    }
    out
}

fn read_before(root: &Path, lots: &[&Lot], threads: usize) -> Vec<Before> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(&l.coin).or_default().push(i);
    }
    let mut coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    for c in &mut coins {
        c.1.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_blow));
    }
    let n = threads.max(1);
    let mut out = vec![Before::default(); lots.len()];
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..n)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (coin, list) in coins.iter().skip(w).step_by(n) {
                        let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
                        for &i in list {
                            let Some(l) = lots.get(i) else { continue };
                            let s = tape.slice(l.t_blow - 62_000, l.t_in, l.t_blow - 62_000);
                            if !s.ok {
                                continue;
                            }
                            let p: Vec<f64> = s
                                .pe8
                                .iter()
                                .map(|&x| crate::wickwalk::num::f64_from_i64(x) / 1e8)
                                .collect();
                            got.push((i, before(&s.t, &p, l)));
                        }
                    }
                    got
                })
            })
            .collect();
        for job in jobs {
            for (i, b) in job.join().unwrap_or_default() {
                if let Some(x) = out.get_mut(i) {
                    *x = b;
                }
            }
        }
    });
    out
}

/// The labels of the base's lots, without words.
fn labels(read: &Read<'_>, tape: &[Before], list: &BTreeSet<(u32, String, i8, i64)>) -> Table {
    let mut t = Table::new(
        "recheck-labels.tsv",
        "set label lots sum_r mean_r mean_lo mean_hi",
    );
    let base = read.lots(BASE);
    let mut rows: BTreeMap<String, Vec<&Lot>> = BTreeMap::new();
    for (l, b) in base.iter().zip(tape) {
        let side = if l.sd < 0 { "rise" } else { "fall" };
        let mut put = |k: String| rows.entry(k).or_default().push(*l);
        put(format!(
            "{side}, {}",
            if b.bounced {
                "after a bounce"
            } else {
                "in one run"
            }
        ));
        put(format!(
            "largest return before the fill {}",
            match b.back {
                None if !b.read => "not read: the tape of its span is incomplete",
                None => "not counted: no print at the price before the fill",
                Some(x) if x < 0.25 => "under 25 % of the blow",
                Some(x) if x < 0.5 => "25 - 50 % of the blow",
                Some(x) if x < 0.75 => "50 - 75 % of the blow",
                Some(_) => "75 % of the blow and more",
            }
        ));
        put(if list.contains(&(l.phase, l.coin.clone(), l.sd, l.t_in)) {
            "list".into()
        } else {
            "outside the list".into()
        });
        put(format!(
            "day volume {}",
            [
                "under 5 M$",
                "5 - 20 M$",
                "20 - 70 M$",
                "70 - 850 M$",
                "850 M$ and more",
                "unknown"
            ]
            .get(band_of(l.vol))
            .unwrap_or(&"unknown")
        ));
        put(if l.t_blow.rem_euclid(900_000) < 180_000 {
            "first 3 min of a quarter hour".into()
        } else {
            "later in a quarter hour".into()
        });
        if l.step.is_none() {
            put("price step unknown".into());
        }
    }
    for (set, s) in SETS {
        for (label, lots) in &rows {
            let v = in_set(lots, s);
            let n = float(v.len()) / GRIDS;
            let (sum, lo, hi, _, _) = read.band(&blocks_of(v.iter().copied(), Lot::r));
            t.push(&[
                set.into(),
                label.clone(),
                num(n),
                num(sum),
                num(sum / n),
                num(lo / n),
                num(hi / n),
            ]);
        }
    }
    t
}

fn read_names(path: &Path) -> Result<BTreeMap<u32, String>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "name"])?;
    let mut out = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [cell, name] = tsv::fields(&line, &at)?;
        out.insert(tsv::parse(cell)?, name.to_string());
    }
    Ok(out)
}

/// The cells' names, the day file and every lot of every cell of the runs, priced as the tables price it.
pub fn load(
    runs: &[PathBuf],
    walk: &Path,
    days: &Path,
) -> Result<(BTreeMap<u32, String>, Days, Vec<Lot>)> {
    load_based(runs, walk, days, BASE)
}

/// `load` with the base cell named: its walked lots say what a lot without a book is charged.
pub fn load_based(
    runs: &[PathBuf],
    walk: &Path,
    days: &Path,
    base: u32,
) -> Result<(BTreeMap<u32, String>, Days, Vec<Lot>)> {
    let days = read_days(days)?;
    load_priced(runs, walk, days, base)
}

/// `load_based` with the day file already read.
fn load_priced(
    runs: &[PathBuf],
    walk: &Path,
    days: Days,
    base: u32,
) -> Result<(BTreeMap<u32, String>, Days, Vec<Lot>)> {
    let first = runs.first().context("no run directory")?;
    let names = read_names(&first.join("cells.tsv"))?;
    ensure!(names.contains_key(&base), "no cell {base}");
    let mut raw = read_walk(walk, &names)?;
    read_runs(runs, &mut raw)?;
    let lots = merged(price(raw, &days, base, Vec::new()));
    Ok((names, days, lots))
}

/// The lots of `runs` with the charge of an exit without a book taken from the walked lots of `pool` alone, or with no charge (the
/// model's price) without one.
pub fn load_charged(
    runs: &[PathBuf],
    walk: &Path,
    days: &Path,
    pool: Option<&Pool>,
) -> Result<Vec<Lot>> {
    let days = read_days(days)?;
    let first = runs.first().context("no run directory")?;
    let names = read_names(&first.join("cells.tsv"))?;
    let mut extra = Vec::new();
    if let Some(pool) = pool {
        let theirs = pool.runs.first().context("no pooled run directory")?;
        let theirs = read_names(&theirs.join("cells.tsv"))?;
        extra = read_walk(&pool.walk, &theirs)?;
        extra.retain(|r| r.lot.cell == pool.cell);
        ensure!(!extra.is_empty(), "no walked lot of cell {}", pool.cell);
        read_runs(&pool.runs, &mut extra)?;
    }
    let mut raw = read_walk(walk, &names)?;
    read_runs(runs, &mut raw)?;
    // no lot is of the cell u32::MAX: the run's own lots join no charge
    Ok(merged(price(raw, &days, u32::MAX, extra)))
}

/// Another run's cell whose walked lots join the base cell's in the charge of a lot without a book, as a stored reading pooled them.
pub struct Pool {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub cell: u32,
}

/// `load_priced` with the pooled cell's walked lots in the charge; its lots are not returned.
fn load_pooled(
    runs: &[PathBuf],
    walk: &Path,
    days: Days,
    base: u32,
    pool: &Pool,
) -> Result<(BTreeMap<u32, String>, Days, Vec<Lot>)> {
    let first = runs.first().context("no run directory")?;
    let names = read_names(&first.join("cells.tsv"))?;
    ensure!(names.contains_key(&base), "no cell {base}");
    let theirs = pool.runs.first().context("no pooled run directory")?;
    let theirs = read_names(&theirs.join("cells.tsv"))?;
    let mut extra = read_walk(&pool.walk, &theirs)?;
    extra.retain(|r| r.lot.cell == pool.cell);
    ensure!(!extra.is_empty(), "no walked lot of cell {}", pool.cell);
    read_runs(&pool.runs, &mut extra)?;
    let mut raw = read_walk(walk, &names)?;
    read_runs(runs, &mut raw)?;
    let lots = merged(price(raw, &days, base, extra));
    Ok((names, days, lots))
}

/// The lots `book new-days` reads: every cell of the runs, an exit without a book charged from the walked lots of `base` (and
/// of `pool`'s cell). For the study readers of `looks/`.
pub fn load_on_base(
    runs: &[PathBuf],
    walk: &Path,
    days: &Path,
    base: u32,
    pool: Option<&Pool>,
) -> Result<Vec<Lot>> {
    let days = read_days(days)?;
    let (_, _, lots) = match pool {
        Some(p) => load_pooled(runs, walk, days, base, p)?,
        None => load_priced(runs, walk, days, base)?,
    };
    Ok(lots)
}

pub fn run(args: &Args) -> Result<()> {
    let (names, days, lots) = load(&args.runs, &args.walk, &args.days)?;
    let mut cells: BTreeMap<u32, Vec<&Lot>> = BTreeMap::new();
    for l in &lots {
        cells.entry(l.cell).or_default().push(l);
    }
    for v in cells.values_mut() {
        v.sort_by(|a, b| (a.phase, a.t_in, &a.coin, a.sd).cmp(&(b.phase, b.t_in, &b.coin, b.sd)));
    }
    let read = Read {
        names: &names,
        cells,
        base: BASE,
        only: Vec::new(),
        draws: args.draws,
        seed: args.seed,
    };
    std::fs::create_dir_all(&args.out)?;
    let ages = || -> Result<HashMap<String, i64>> {
        let text = std::fs::read_to_string(&args.ages)
            .with_context(|| format!("read {}", args.ages.display()))?;
        Ok(serde_json::from_str(&text)?)
    };
    if let Some(path) = &args.thin_moments {
        return thin::write_moments(&read, path);
    }
    if let Some(path) = &args.thin_books {
        let books = thin::read_books(path)?;
        return thin::table(&read, &books, &days, &ages()?, &args.out);
    }
    // MAIN 1 and the books first: they are committed before the rest is read
    read.main_table().write(&args.out)?;
    read.books().write(&args.out)?;
    read.cells_table().write(&args.out)?;
    read.peaks().write(&args.out)?;
    read.episodes().write(&args.out)?;
    read.waits().write(&args.out)?;
    let listed = ages()?;
    step_table(&read, &listed, &days).write(&args.out)?;
    fresh_table(&read).write(&args.out)?;
    let mut list = BTreeSet::new();
    let only: BTreeMap<u32, String> = [(args.list_cell, String::new())].into();
    for r in read_walk(&args.list_walk, &only)? {
        list.insert((r.lot.phase, r.lot.coin, r.lot.sd, r.lot.t_in));
    }
    let tape = read_before(&args.tape, read.lots(BASE), args.threads);
    labels(&read, &tape, &list).write(&args.out)?;
    let no_age: BTreeSet<&str> = lots
        .iter()
        .filter(|l| !listed.contains_key(&l.coin))
        .map(|l| l.coin.as_str())
        .collect();
    println!(
        "book recheck: {} lots of {} cells, {} without a book, {} without a price step, {} coins without a listing date, list lots {}",
        lots.len(),
        names.len(),
        lots.iter().filter(|l| l.unknown).count(),
        lots.iter().filter(|l| l.step.is_none()).count(),
        no_age.len(),
        list.len()
    );
    Ok(())
}

#[cfg(test)]
#[path = "recheck_tests.rs"]
mod tests;
