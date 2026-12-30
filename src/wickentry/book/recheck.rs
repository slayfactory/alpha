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

#[path = "newdays.rs"]
pub mod newdays;

use super::tsv;

const DAY_MS: i64 = 86_400_000;
/// 1 Oct 2026
const FIRST_DAY: i64 = 20_727;
const DAYS: usize = 79;
/// 1 Nov and 1 Dec 2026, ms
const NOV_MS: i64 = 1_793_491_200_000;
const DEC_MS: i64 = 1_796_083_200_000;
const DEPOSIT: f64 = 500.0;
const R_USD: f64 = 5.0;
const FINE: f64 = 0.0001;
/// two lots of a coin and side this close are one episode
const MATCH_MS: i64 = 60_000;
const DROPPED: &str = "LYNUSDT";
const BASE: u32 = 1700;
const BANDS: [f64; 4] = [5e6, 20e6, 70e6, 850e6];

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

fn in_set<'a>(lots: &[&'a Lot], s: Set) -> Vec<&'a Lot> {
    lots.iter().copied().filter(|l| l.in_set(s)).collect()
}

/// Mean over the standard deviation (n - 1) of the daily $.
pub fn msd(d: &[f64]) -> f64 {
    let m = mean(d);
    let v = d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / float(d.len().saturating_sub(1));
    m / v.sqrt()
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

#[cfg(test)]
#[path = "recheck_tests.rs"]
mod tests;
