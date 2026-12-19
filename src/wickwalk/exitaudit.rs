//! TK-1125 exit and coin audit (`alpha-wick exitaudit`, decision В-345): descriptive counts over the STORED positions of the one-position walk, no walk, no rule chosen.
//!
//! Owner: «а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал. и не за час два, а за пару минут!» · «также отрыв от калмана значительный. ужно проверять» ·
//! «+характер монеты надо смотреть. на истории же видно что монета даёт не шпили а палки с выносом стопов без резкого возврата». The rules (bands, the coin-character rule) were fixed and committed BEFORE this code ran:
//! `kb/task/TK-1125/exit-and-coin/RULES-fixed-before-run.md`.
//!
//! Input per part (a month): the fills file of the walk (the coin → symbol map), the walker cache (prints from the first fill of a window, the 1-s grid `c`), and the equity rows of the `onepos` cell (`episodes-<cell>.tsv`,
//! `fills-<cell>.tsv`: a position = an episode, its fills carry `ep`). Per position: the exit against the average entry, the fall from the first fill (1 / 2 / 5 min), the distance of the first fill from the Kalman centre,
//! the character of the coin from its EARLIER fills (outcome known before the first fill, `N` = 120 s). Output: `positions-<part>.tsv`, `bands.csv`, `by-coin.csv`, `summary.md`.

use super::cache::{read_all, WinCache};
use super::exitarith::{
    removal, t1_cell, trigger_time, Arith, T1Res, LAT, T1_M, T1_RET_EDGES, T2_MINS, T2_X, T3_D,
};
use super::exitwin::{build_windows, emit_windows};
use super::io::read_fills;
use super::kernel::{grid_at, MK, STEP};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The two maker fees of a round trip, bps: a clean exit must clear them.
pub const FEES_BPS: f64 = 2.0 * MK;
/// Coin character: the horizon `N` of a «return», ms.
pub const N_RET_MS: i64 = 120_000;
/// Coin character: the share of the way back to the decision centre that counts as a return.
pub const X_RET: f64 = 0.5;
/// Coin character: a coin whose share of returned earlier fills is below this is a «stick».
pub const R_STICK: f64 = 0.5;
/// Coin character: fewer earlier fills than this → «unknown».
pub const MIN_PAST: usize = 5;
/// Fall bands, % of the first fill's price (edges fixed in `RULES-fixed-before-run.md`).
pub const FALL_EDGES: [f64; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];
/// Kalman distance bands, bps.
pub const DIST_EDGES: [f64; 4] = [100.0, 200.0, 400.0, 800.0];
/// Hold bands, s.
pub const HOLD_EDGES: [f64; 5] = [60.0, 120.0, 300.0, 900.0, 3600.0];
/// Centre-crossing time bands, s (a descriptive column added after the first run, not in the rules file).
pub const CROSS_EDGES: [f64; 4] = [30.0, 60.0, 120.0, 300.0];
/// The fall windows, min.
const MINS: [i64; 3] = [1, 2, 5];
const CATS: [&str; 3] = [
    "exit below entry",
    "above entry, under fees",
    "clear of fees",
];

/// A tab-separated file with a header line.
pub struct Tsv {
    cols: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Tsv {
    pub fn parse(text: &str) -> Result<Tsv> {
        let mut lines = text.lines().filter(|l| !l.is_empty());
        let head = lines.next().ok_or_else(|| anyhow!("empty table"))?;
        let cols: Vec<String> = head.split('\t').map(str::to_string).collect();
        let mut rows = Vec::new();
        for (n, l) in lines.enumerate() {
            let r: Vec<String> = l.split('\t').map(str::to_string).collect();
            if r.len() != cols.len() {
                bail!(
                    "row {} has {} fields, expected {}",
                    n + 2,
                    r.len(),
                    cols.len()
                );
            }
            rows.push(r);
        }
        Ok(Tsv { cols, rows })
    }
    fn ix(&self, name: &str) -> Result<usize> {
        self.cols
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| anyhow!("no column {name}"))
    }
}

fn cell_f(r: &[String], i: usize, what: &str) -> Result<f64> {
    r.get(i)
        .ok_or_else(|| anyhow!("no field {what}"))?
        .parse::<f64>()
        .with_context(|| format!("field {what}"))
}

fn cell_s(r: &[String], i: usize) -> String {
    r.get(i).cloned().unwrap_or_default()
}

/// One episode of the equity rows = one position of the engine.
#[derive(Clone, Debug)]
pub struct EpRow {
    pub ep: i64,
    pub sym: String,
    pub sd: f64,
    pub t_open: i64,
    pub t_close: i64,
    pub n_fills: usize,
    pub avg_in: f64,
    pub avg_out: f64,
    pub usd: f64,
}

/// One fill of the equity rows.
#[derive(Clone, Debug)]
pub struct FlRow {
    pub sym: String,
    pub d: i64,
    pub ie: usize,
    pub t_in: i64,
    pub sd: f64,
    pub centre: f64,
    pub p_in: f64,
    pub how: i64,
    pub ep: i64,
    pub usd: f64,
}

pub fn parse_eps(t: &Tsv) -> Result<Vec<EpRow>> {
    let (iep, isym, isd, io, ic, inf, ia, ib, iu) = (
        t.ix("ep")?,
        t.ix("sym")?,
        t.ix("sd")?,
        t.ix("t_open")?,
        t.ix("t_close")?,
        t.ix("n_fills")?,
        t.ix("avg_in")?,
        t.ix("avg_out")?,
        t.ix("usd")?,
    );
    t.rows
        .iter()
        .map(|r| {
            Ok(EpRow {
                ep: i64_from_f64(cell_f(r, iep, "ep")?),
                sym: cell_s(r, isym),
                sd: cell_f(r, isd, "sd")?,
                t_open: i64_from_f64(cell_f(r, io, "t_open")?),
                t_close: i64_from_f64(cell_f(r, ic, "t_close")?),
                n_fills: usize_from_f64(cell_f(r, inf, "n_fills")?),
                avg_in: cell_f(r, ia, "avg_in")?,
                avg_out: cell_f(r, ib, "avg_out")?,
                usd: cell_f(r, iu, "usd")?,
            })
        })
        .collect()
}

pub fn parse_fills(t: &Tsv) -> Result<Vec<FlRow>> {
    let (isym, id, iie, iti, isd, ice, ip, ih, iep, iusd) = (
        t.ix("sym")?,
        t.ix("D")?,
        t.ix("ie")?,
        t.ix("t_in")?,
        t.ix("sd")?,
        t.ix("centre")?,
        t.ix("p_in")?,
        t.ix("how")?,
        t.ix("ep")?,
        t.ix("usd")?,
    );
    t.rows
        .iter()
        .map(|r| {
            Ok(FlRow {
                sym: cell_s(r, isym),
                d: i64_from_f64(cell_f(r, id, "D")?),
                ie: usize_from_f64(cell_f(r, iie, "ie")?),
                t_in: i64_from_f64(cell_f(r, iti, "t_in")?),
                sd: cell_f(r, isd, "sd")?,
                centre: cell_f(r, ice, "centre")?,
                p_in: cell_f(r, ip, "p_in")?,
                how: i64_from_f64(cell_f(r, ih, "how")?),
                ep: i64_from_f64(cell_f(r, iep, "ep")?),
                usd: cell_f(r, iusd, "usd")?,
            })
        })
        .collect()
}

/// Gap of the exit from the average entry in bps, positive = on the winning side: `sd · (out − in) / in · 1e4`.
pub fn gap_bps(sd: f64, avg_in: f64, avg_out: f64) -> f64 {
    sd * (avg_out - avg_in) / avg_in * 1e4
}

/// 0 below the entry, 1 above it but under the two fees, 2 clear of the fees.
pub fn category(gap: f64) -> usize {
    if gap < 0.0 {
        0
    } else if gap < FEES_BPS {
        1
    } else {
        2
    }
}

/// The band of `v` under ascending `edges`: 0 below the first edge … `edges.len()` at or above the last; NaN → `edges.len() + 1` (no value).
pub fn band_of(v: f64, edges: &[f64]) -> usize {
    if v.is_nan() {
        return edges.len() + 1;
    }
    edges.iter().take_while(|&&e| v >= e).count()
}

/// The worst adverse excursion of the prints with `t0 <= t <= t_end` from `p0`, in % of `p0`, with the time and price where it first occurs (`(0, t0, p0)` when the tape never goes against the side).
pub fn adverse(sd: f64, p0: f64, t: &[i64], p: &[f64], t0: i64, t_end: i64) -> (f64, i64, f64) {
    let j = t.partition_point(|&x| x < t0);
    let mut best = (0.0f64, t0, p0);
    for (&tt, &pp) in t.iter().zip(p).skip(j).take_while(|(&tt, _)| tt <= t_end) {
        let a = sd * (p0 - pp) / p0 * 100.0;
        if a > best.0 {
            best = (a, tt, pp);
        }
    }
    best
}

/// Did the tape return `X_RET` of the way from `p_in` back to the decision `centre` within `n_ms` after `t_in`? `None` = the tape ends before `t_in + n_ms` (not eligible). Prints at `t_in` itself are not read.
pub fn returned(
    sd: f64,
    p_in: f64,
    centre: f64,
    t: &[i64],
    p: &[f64],
    t_in: i64,
    n_ms: i64,
) -> Option<bool> {
    let last = *t.last()?;
    if last < t_in + n_ms {
        return None;
    }
    let target = p_in + X_RET * (centre - p_in);
    let j = t.partition_point(|&x| x <= t_in);
    Some(
        t.iter()
            .zip(p)
            .skip(j)
            .take_while(|(&tt, _)| tt <= t_in + n_ms)
            .any(|(_, &pp)| sd * (pp - target) >= 0.0),
    )
}

/// The character of a coin at a time `t0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Spike,
    Stick,
    Unknown,
}

impl Class {
    fn name(self) -> &'static str {
        match self {
            Class::Spike => "spike",
            Class::Stick => "stick",
            Class::Unknown => "unknown",
        }
    }
}

/// An earlier fill of a coin with its outcome (`None` = the tape did not reach the horizon).
#[derive(Clone, Copy, Debug)]
pub struct FillRet {
    pub t_in: i64,
    pub ret: Option<bool>,
}

/// The fills of a coin in time order with the running counts of eligible and returned ones: the history at `t0` is the prefix with `t_in + N < t0` (the outcome of every counted fill is known strictly before `t0`).
pub struct History {
    t: Vec<i64>,
    elig: Vec<usize>,
    ret: Vec<usize>,
}

impl History {
    pub fn new(mut fills: Vec<FillRet>) -> History {
        fills.sort_by_key(|f| f.t_in);
        let (mut e, mut r) = (0usize, 0usize);
        let mut t = Vec::with_capacity(fills.len());
        let mut elig = Vec::with_capacity(fills.len());
        let mut ret = Vec::with_capacity(fills.len());
        for f in &fills {
            if let Some(x) = f.ret {
                e += 1;
                r += usize::from(x);
            }
            t.push(f.t_in);
            elig.push(e);
            ret.push(r);
        }
        History { t, elig, ret }
    }
    /// (eligible earlier fills, how many returned) at `t0`.
    pub fn at(&self, t0: i64) -> (usize, usize) {
        let k = self.t.partition_point(|&x| x + N_RET_MS < t0);
        match k.checked_sub(1) {
            Some(i) => (
                self.elig.get(i).copied().unwrap_or(0),
                self.ret.get(i).copied().unwrap_or(0),
            ),
            None => (0, 0),
        }
    }
}

/// The class from the counts at `t0`: `R` = returned / eligible; unknown below `MIN_PAST`.
pub fn class_of(elig: usize, ret: usize) -> (Class, f64) {
    if elig < MIN_PAST {
        return (Class::Unknown, f64::NAN);
    }
    let r = f64_from_usize(ret) / f64_from_usize(elig);
    (
        if r < R_STICK {
            Class::Stick
        } else {
            Class::Spike
        },
        r,
    )
}

/// One position with everything the audit reads.
#[derive(Clone, Debug)]
pub struct Pos {
    pub part: String,
    pub ep: i64,
    pub sym: String,
    /// the window's date key `D` of the fills file (the window = coin × D)
    pub d: i64,
    pub sd: f64,
    pub t_open: i64,
    pub t_close: i64,
    pub n_fills: usize,
    pub avg_in: f64,
    pub avg_out: f64,
    pub usd: f64,
    /// every fill closed at the live centre (`how` 0)
    pub all_target: bool,
    pub gap: f64,
    pub p0: f64,
    pub fall: [f64; 3],
    pub fall_full: f64,
    pub t_low_s: f64,
    pub p_low: f64,
    pub dk_fill: f64,
    pub dk_dec: f64,
    pub c_first: f64,
    pub c_exit: f64,
    pub c_drop: f64,
    /// seconds from the first fill until the live centre first sits on the losing side of the average entry (NaN: never before the exit)
    pub t_cross_s: f64,
    pub past_n: usize,
    pub past_ret: usize,
    pub r: f64,
    pub class: Class,
    pub tercile: usize,
    /// T1 (floor) per margin, T2 per (window, threshold), T3 per distance: the arithmetic of `exitarith.rs`
    pub t1: [T1Res; 3],
    pub t2: [Arith; 9],
    pub t3: [Arith; 4],
}

fn centre_at(win: &WinCache, t_ms: i64) -> f64 {
    grid_at(&win.c, (t_ms - LAT - win.w0).div_euclid(STEP))
}

/// What one part gives before the classes: its positions (class unknown) and every fill with its outcome, per coin.
pub struct PartOut {
    pub pos: Vec<Pos>,
    pub fills: Vec<(String, FillRet)>,
    pub n_fills: usize,
    pub t_open_eq: usize,
}

/// Join the equity rows with the walker cache of one part.
pub fn build_part(
    label: &str,
    eps: &[EpRow],
    fl: &[FlRow],
    wins: &[WinCache],
    coin_of: &HashMap<String, u32>,
) -> Result<PartOut> {
    let mut wix: HashMap<(u32, i64), usize> = HashMap::with_capacity(wins.len());
    for (i, w) in wins.iter().enumerate() {
        wix.insert((w.coin, i64_from_f64(w.d)), i);
    }
    let win_of = |f: &FlRow| -> Result<&WinCache> {
        let coin = coin_of
            .get(&f.sym)
            .ok_or_else(|| anyhow!("{label}: {} is not in the fills file", f.sym))?;
        let i = wix
            .get(&(*coin, f.d))
            .ok_or_else(|| anyhow!("{label}: no cache window for {} D {}", f.sym, f.d))?;
        wins.get(*i)
            .ok_or_else(|| anyhow!("{label}: window index {i}"))
    };
    let mut fills_out = Vec::with_capacity(fl.len());
    let mut by_ep: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, f) in fl.iter().enumerate() {
        let w = win_of(f)?;
        let ret = returned(f.sd, f.p_in, f.centre, &w.t, &w.p, f.t_in, N_RET_MS);
        fills_out.push((f.sym.clone(), FillRet { t_in: f.t_in, ret }));
        by_ep.entry(f.ep).or_default().push(i);
    }
    // the fills of one window: (time, side, episode, stored $)
    let mut by_win: HashMap<(String, i64), Vec<(i64, f64, i64, f64)>> = HashMap::new();
    for f in fl {
        by_win
            .entry((f.sym.clone(), f.d))
            .or_default()
            .push((f.t_in, f.sd, f.ep, f.usd));
    }
    let mut pos = Vec::with_capacity(eps.len());
    let mut t_open_eq = 0usize;
    let mut n_in_eps = 0usize;
    for e in eps {
        let idx = by_ep
            .get(&e.ep)
            .ok_or_else(|| anyhow!("{label}: episode {} has no fill", e.ep))?;
        if idx.len() != e.n_fills {
            bail!(
                "{label}: episode {} has {} fills, the row says {}",
                e.ep,
                idx.len(),
                e.n_fills
            );
        }
        n_in_eps += idx.len();
        let first = idx
            .iter()
            .filter_map(|&i| fl.get(i))
            .min_by_key(|f| (f.t_in, f.ie))
            .ok_or_else(|| anyhow!("{label}: episode {} empty", e.ep))?;
        t_open_eq += usize::from(first.t_in == e.t_open);
        let all_target = idx.iter().filter_map(|&i| fl.get(i)).all(|f| f.how == 0);
        let w = win_of(first)?;
        let p0 = first.p_in;
        let mut fall = [0.0f64; 3];
        for (k, m) in MINS.iter().enumerate() {
            let end = (e.t_open + m * 60_000).min(e.t_close);
            if let Some(slot) = fall.get_mut(k) {
                *slot = adverse(e.sd, p0, &w.t, &w.p, e.t_open, end).0;
            }
        }
        let (fall_full, t_low, p_low) = adverse(e.sd, p0, &w.t, &w.p, e.t_open, e.t_close);
        let c_first = centre_at(w, first.t_in);
        let c_exit = centre_at(w, e.t_close);
        let s0 = (e.t_open - LAT - w.w0).div_euclid(STEP);
        let s1 = (e.t_close - LAT - w.w0).div_euclid(STEP);
        let t_cross_s = (s0..=s1)
            .find(|&s| e.sd * (grid_at(&w.c, s) - e.avg_in) < 0.0)
            .map_or(f64::NAN, |s| f64_from_i64(s - s0));
        let gap = gap_bps(e.sd, e.avg_in, e.avg_out);
        let dk_fill = e.sd * (c_first - first.p_in) / first.p_in * 1e4;
        let mut lots: Vec<(i64, f64)> = idx
            .iter()
            .filter_map(|&i| fl.get(i))
            .map(|f| (f.t_in, f.usd))
            .collect();
        lots.sort_by_key(|l| l.0);
        let mut t1 = [T1Res::default(); 3];
        let others: Vec<(i64, f64, f64)> = by_win
            .get(&(first.sym.clone(), first.d))
            .map(|v| {
                v.iter()
                    .filter(|o| o.2 != e.ep)
                    .map(|o| (o.0, o.1, o.3))
                    .collect()
            })
            .unwrap_or_default();
        for (k, m) in T1_M.iter().enumerate() {
            if gap < FEES_BPS + m {
                if let Some(slot) = t1.get_mut(k) {
                    *slot = t1_cell(
                        e.sd, e.avg_in, e.n_fills, *m, FEES_BPS, w.tick, &w.t, &w.p, e.t_close,
                        &others,
                    );
                }
            }
        }
        let mut t2 = [Arith::default(); 9];
        for (a, m) in T2_MINS.iter().enumerate() {
            for (b, x) in T2_X.iter().enumerate() {
                let end = (e.t_open + m * 60_000).min(e.t_close);
                let trig = trigger_time(e.sd, p0, *x, &w.t, &w.p, e.t_open, end);
                if let Some(slot) = t2.get_mut(3 * a + b) {
                    *slot = removal(&lots, trig);
                }
            }
        }
        let mut t3 = [Arith::default(); 4];
        for (k, d) in T3_D.iter().enumerate() {
            if let Some(slot) = t3.get_mut(k) {
                *slot = removal(&lots, (dk_fill >= *d).then_some(e.t_open));
            }
        }
        pos.push(Pos {
            part: label.to_string(),
            ep: e.ep,
            sym: e.sym.clone(),
            d: first.d,
            sd: e.sd,
            t_open: e.t_open,
            t_close: e.t_close,
            n_fills: e.n_fills,
            avg_in: e.avg_in,
            avg_out: e.avg_out,
            usd: e.usd,
            all_target,
            gap,
            p0,
            fall,
            fall_full,
            t_low_s: f64_from_i64(t_low - e.t_open) / 1000.0,
            p_low,
            dk_fill,
            dk_dec: e.sd * (first.centre - first.p_in) / first.p_in * 1e4,
            c_first,
            c_exit,
            c_drop: e.sd * (c_first - e.avg_out) / e.avg_in * 1e4,
            t_cross_s,
            past_n: 0,
            past_ret: 0,
            r: f64::NAN,
            class: Class::Unknown,
            tercile: 3,
            t1,
            t2,
            t3,
        });
    }
    if n_in_eps != fl.len() {
        bail!(
            "{label}: {} fills in the episodes, {} fills in the file",
            n_in_eps,
            fl.len()
        );
    }
    Ok(PartOut {
        pos,
        fills: fills_out,
        n_fills: fl.len(),
        t_open_eq,
    })
}

/// Set the class of every position from the pooled fills of all parts (a coin's history is read across months, causally), then the terciles of R (edges from the counts alone).
pub fn classify(pos: &mut [Pos], fills: Vec<(String, FillRet)>) -> (f64, f64) {
    let mut per: HashMap<String, Vec<FillRet>> = HashMap::new();
    for (s, f) in fills {
        per.entry(s).or_default().push(f);
    }
    let hist: HashMap<String, History> =
        per.into_iter().map(|(s, v)| (s, History::new(v))).collect();
    for p in pos.iter_mut() {
        let (n, r) = hist.get(&p.sym).map_or((0, 0), |h| h.at(p.t_open));
        let (c, rr) = class_of(n, r);
        p.past_n = n;
        p.past_ret = r;
        p.r = rr;
        p.class = c;
    }
    let mut rs: Vec<f64> = pos.iter().filter(|p| !p.r.is_nan()).map(|p| p.r).collect();
    rs.sort_by(f64::total_cmp);
    let (e1, e2) = (
        rs.get(rs.len() / 3).copied().unwrap_or(f64::NAN),
        rs.get(2 * rs.len() / 3).copied().unwrap_or(f64::NAN),
    );
    for p in pos.iter_mut() {
        p.tercile = if p.r.is_nan() {
            3
        } else if p.r < e1 {
            0
        } else if p.r < e2 {
            1
        } else {
            2
        };
    }
    (e1, e2)
}

/// Count and net $.
#[derive(Clone, Copy, Default, Debug)]
pub struct Cell {
    pub n: usize,
    pub usd: f64,
}

impl Cell {
    fn add(&mut self, usd: f64) {
        self.n += 1;
        self.usd += usd;
    }
}

/// One row of a band table: all positions, then the three categories.
pub type Row = [Cell; 4];

/// Rows per label index for the positions of one part.
fn tab(pos: &[&Pos], nlab: usize, key: impl Fn(&Pos) -> usize) -> Vec<Row> {
    let mut rows = vec![[Cell::default(); 4]; nlab];
    for p in pos {
        let k = key(p).min(nlab.saturating_sub(1));
        if let Some(r) = rows.get_mut(k) {
            if let Some(c) = r.first_mut() {
                c.add(p.usd);
            }
            if let Some(c) = r.get_mut(1 + category(p.gap)) {
                c.add(p.usd);
            }
        }
    }
    rows
}

fn band_labels(edges: &[f64], unit: &str) -> Vec<String> {
    let mut v = Vec::new();
    for i in 0..=edges.len() {
        let lo = i.checked_sub(1).and_then(|j| edges.get(j));
        let hi = edges.get(i);
        v.push(match (lo, hi) {
            (None, Some(h)) => format!("< {h} {unit}"),
            (Some(l), Some(h)) => format!("{l} – {h} {unit}"),
            (Some(l), None) => format!("≥ {l} {unit}"),
            (None, None) => "all".to_string(),
        });
    }
    v.push("no value".to_string());
    v
}

fn md_header(first: &str) -> String {
    format!("| {first} | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
}

fn md_row(label: &str, r: &Row) -> String {
    let mut s = format!("| {label} ");
    for c in r {
        let _ = write!(s, "| {} | {:.2} ", c.n, c.usd);
    }
    for c in r.iter().take(2) {
        let _ = write!(s, "| {} ", per_pos(c));
    }
    s.push_str("|\n");
    s
}

fn csv_row(table: &str, month: &str, label: &str, r: &Row) -> String {
    let mut s = format!("{table},{month},\"{label}\"");
    for c in r {
        let _ = write!(s, ",{},{:.4}", c.n, c.usd);
    }
    for c in r.iter().take(2) {
        let _ = write!(s, ",{}", per_pos(c));
    }
    s.push('\n');
    s
}

/// `$` per position of a cell (a ratio of two counted parts), «–» for an empty cell.
fn per_pos(c: &Cell) -> String {
    if c.n == 0 {
        "–".to_string()
    } else {
        format!("{:.2}", c.usd / f64_from_usize(c.n))
    }
}

const T1_GROUPS: [&str; 6] = [
    "back through the floor within 60 s of the base exit",
    "60 – 300 s",
    "300 – 900 s",
    "900 – 3600 s",
    "≥ 3600 s",
    "never inside the window (forced taker close at the window's last print)",
];

#[derive(Default, Clone, Copy)]
struct G1 {
    n: usize,
    base: f64,
    t1: f64,
    adds_n: usize,
    adds_usd: f64,
    lots: usize,
    max_s: f64,
}

/// T1 return count of one month: per margin, the touched positions by return time (critic F1).
fn emit_t1(md: &mut String, csv: &mut String, month: &str, ps: &[&Pos]) {
    for (k, m) in T1_M.iter().enumerate() {
        let mut g = [G1::default(); 6];
        for p in ps {
            let Some(r) = p.t1.get(k).filter(|r| r.touched) else {
                continue;
            };
            let (b, s) = match r.ret_ms {
                Some(ms) => {
                    let s = f64_from_i64(ms) / 1000.0;
                    (band_of(s, &T1_RET_EDGES), s)
                }
                None => (5, f64_from_i64(r.forced_ms) / 1000.0),
            };
            if let Some(x) = g.get_mut(b) {
                x.n += 1;
                x.base += p.usd;
                x.t1 += r.t1_usd;
                x.adds_n += r.adds_n;
                x.adds_usd += r.adds_usd;
                x.lots += p.n_fills + r.adds_n;
                x.max_s = x.max_s.max(s);
            }
        }
        let _ = writeln!(md, "**T1 return count, floor = average entry + 2.8 + {m} bps (part {month}); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**\n");
        md.push_str("| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |\n|---|---|---|---|---|---|---|---|\n");
        let mut tot = G1::default();
        for (l, x) in T1_GROUPS.iter().zip(&g) {
            if x.n > 0 {
                let _ = writeln!(
                    md,
                    "| {l} | {} | {:.2} | {:.2} | {} | {:.2} | {} | {:.0} |",
                    x.n, x.base, x.t1, x.adds_n, x.adds_usd, x.lots, x.max_s
                );
                let _ = writeln!(
                    csv,
                    "t1-return,{month},{m},\"{l}\",{},{:.4},{:.4},{},{:.4},{},{:.0}",
                    x.n, x.base, x.t1, x.adds_n, x.adds_usd, x.lots, x.max_s
                );
            }
            tot.n += x.n;
            tot.base += x.base;
            tot.t1 += x.t1;
            tot.adds_n += x.adds_n;
            tot.adds_usd += x.adds_usd;
            tot.lots += x.lots;
        }
        let _ = writeln!(
            md,
            "| **touched, all** | {} | {:.2} | {:.2} | {} | {:.2} | {} | |\n",
            tot.n, tot.base, tot.t1, tot.adds_n, tot.adds_usd, tot.lots
        );
    }
}

/// T2 / T3 lot arithmetic of one month: «no more adds until the position closes» (critic F3).
fn emit_t23(md: &mut String, csv: &mut String, month: &str, ps: &[&Pos]) {
    let _ = writeln!(md, "**T2 / T3 lot arithmetic, action «no more adds until the position closes» (part {month}); trigger fired = the condition met before the base exit; lots removed = filled more than {LAT} ms after the trigger; money change = − removed lots' stored `$`; the exit (the centre) does not change**\n");
    md.push_str("| cell | fired | fired with ≥ 2 fills | positions with a lot removed | lots removed | removed lots' base $ (money change = −this) | of those positions: below entry | their removed lots' base $ | base $ of the fired positions |\n|---|---|---|---|---|---|---|---|---|\n");
    let mut cells: Vec<(String, usize, bool)> = Vec::new();
    for (a, m) in T2_MINS.iter().enumerate() {
        for (b, x) in T2_X.iter().enumerate() {
            cells.push((format!("T2 fall ≥ {x} % in {m} min"), 3 * a + b, false));
        }
    }
    for (k, d) in T3_D.iter().enumerate() {
        cells.push((format!("T3 Dk ≥ {d} bps at the first fill"), k, true));
    }
    for (name, i, t3) in &cells {
        let (mut fired, mut f2, mut eff, mut lots, mut rm) =
            (0usize, 0usize, 0usize, 0usize, 0.0f64);
        let (mut eb, mut ebu, mut fb) = (0usize, 0.0f64, 0.0f64);
        for p in ps {
            let a = if *t3 { p.t3.get(*i) } else { p.t2.get(*i) };
            let Some(a) = a.filter(|a| a.fired) else {
                continue;
            };
            fired += 1;
            f2 += usize::from(p.n_fills >= 2);
            fb += p.usd;
            if a.n_rm > 0 {
                eff += 1;
                lots += a.n_rm;
                rm += a.usd_rm;
                if category(p.gap) == 0 {
                    eb += 1;
                    ebu += a.usd_rm;
                }
            }
        }
        let _ = writeln!(
            md,
            "| {name} | {fired} | {f2} | {eff} | {lots} | {rm:.2} | {eb} | {ebu:.2} | {fb:.2} |"
        );
        let _ = writeln!(
            csv,
            "t23-lots,{month},\"{name}\",{fired},{f2},{eff},{lots},{rm:.4},{eb},{ebu:.4},{fb:.4}"
        );
    }
    md.push('\n');
}

/// A band table written to the markdown and the CSV text.
fn emit(
    md: &mut String,
    csv: &mut String,
    title: &str,
    table: &str,
    month: &str,
    labels: &[String],
    rows: &[Row],
) {
    let _ = writeln!(md, "**{title}** (part {month})\n");
    md.push_str(&md_header("band"));
    for (l, r) in labels.iter().zip(rows) {
        if r.first().is_some_and(|c| c.n > 0) {
            md.push_str(&md_row(l, r));
            csv.push_str(&csv_row(table, month, l, r));
        }
    }
    md.push('\n');
}

fn position_tsv(pos: &[&Pos]) -> String {
    let mut s = String::from("ep\tsym\tsd\tt_open\tt_close\tn_fills\tavg_in\tavg_out\tusd\tall_target\tgap_bps\tp0\tfall1\tfall2\tfall5\tfall_full\tt_low_s\tp_low\tdk_fill_bps\tdk_dec_bps\tc_first\tc_exit\tc_drop_bps\tt_cross_s\tpast_n\tpast_ret\tR\tclass\ttercile\n");
    for p in pos {
        let f = |i: usize| p.fall.get(i).copied().unwrap_or(f64::NAN);
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{:.3}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.0}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{:.2}\t{:.0}\t{}\t{}\t{:.4}\t{}\t{}",
            p.ep, p.sym, p.sd, p.t_open, p.t_close, p.n_fills, p.avg_in, p.avg_out, p.usd,
            u8::from(p.all_target), p.gap, p.p0, f(0), f(1), f(2), p.fall_full, p.t_low_s,
            p.p_low, p.dk_fill, p.dk_dec, p.c_first, p.c_exit, p.c_drop, p.t_cross_s, p.past_n, p.past_ret, p.r,
            p.class.name(), p.tercile
        );
    }
    s
}

/// `alpha-wick exitaudit`: `parts` = (label, fills file, cache file, equity directory), `cell` = the equity cell name.
pub fn run_exitaudit(
    parts: &[(String, String, String, String)],
    cell: &str,
    out: &Path,
) -> Result<()> {
    fs::create_dir_all(out)?;
    let mut all_pos: Vec<Pos> = Vec::new();
    let mut all_fills: Vec<(String, FillRet)> = Vec::new();
    let mut all_fl: Vec<(String, Vec<FlRow>)> = Vec::new();
    let mut recon = String::from("| part | episodes | fills | first fill = t_open | positions with every fill at the centre |\n|---|---|---|---|---|\n");
    for (label, fills, cache, eq) in parts {
        let ff = read_fills(Path::new(fills))?;
        let coin_of: HashMap<String, u32> = ff.syms.iter().map(|(c, s)| (s.clone(), *c)).collect();
        let eqd = Path::new(eq);
        let eps = parse_eps(&Tsv::parse(&fs::read_to_string(
            eqd.join(format!("episodes-{cell}.tsv")),
        )?)?)?;
        let fl = parse_fills(&Tsv::parse(&fs::read_to_string(
            eqd.join(format!("fills-{cell}.tsv")),
        )?)?)?;
        let mut f = fs::File::open(cache).with_context(|| format!("open {cache}"))?;
        let wins = read_all(&mut f)?;
        let part = build_part(label, &eps, &fl, &wins, &coin_of)?;
        let n_tgt = part.pos.iter().filter(|p| p.all_target).count();
        let _ = writeln!(
            recon,
            "| {label} | {} | {} | {} | {} |",
            part.pos.len(),
            part.n_fills,
            part.t_open_eq,
            n_tgt
        );
        all_pos.extend(part.pos);
        all_fills.extend(part.fills);
        all_fl.push((label.clone(), fl));
    }
    let (e1, e2) = classify(&mut all_pos, all_fills);
    let labels: Vec<&str> = {
        let mut v: Vec<&str> = parts.iter().map(|p| p.0.as_str()).collect();
        v.sort_unstable();
        v
    };
    let mut md = String::from("# TK-1125 exit and coin audit: counts over the stored one-position walks (descriptive; no rule chosen)\n\n");
    let _ = writeln!(md, "Rules: `kb/task/TK-1125/exit-and-coin/RULES-fixed-before-run.md` (committed before this run). Categories by the gap of the average exit from the average entry: {}; fees = {FEES_BPS} bps. `$` = the position's net after fees. Tercile edges of R (counts only, pooled positions with ≥ {MIN_PAST} earlier fills): {e1:.4} / {e2:.4}.\n", CATS.join(" / "));
    md.push_str("Reconciliation (every episode's fills found, the count equals the row, every fill has a cache window; else the run stops):\n\n");
    md.push_str(&recon);
    md.push('\n');
    let mut csv = String::from(
        "table,month,band,n_all,usd_all,n_below,usd_below,n_fee,usd_fee,n_clear,usd_clear,usdpp_all,usdpp_below\n",
    );
    let mut csv_t1 = String::from("table,month,m_bps,group,n,base_usd,t1_usd,adds_n,adds_base_usd,lots_at_close,longest_hold_s\n");
    let mut csv_win = String::from("table,month,cell,windows_fired,positions_in_fired,lots_removed,lots_stay,positions_gone,removed_usd,fired_base_usd,r1_mean_p5,r4_mean_p5,z_r1_bar,z_r4_bar,above_both\n");
    let mut csv_t23 = String::from("table,month,cell,fired,fired_ge2,effective,lots_removed,removed_usd,eff_below_n,eff_below_removed_usd,fired_base_usd\n");
    let mut by_coin: BTreeMap<(String, String), (Row, [Cell; 3])> = BTreeMap::new();
    for &month in &labels {
        let ps: Vec<&Pos> = all_pos.iter().filter(|p| p.part == month).collect();
        // (a) the exit against the entry
        let cat_labels: Vec<String> = CATS.iter().map(|s| (*s).to_string()).collect();
        let rows = tab(&ps, 3, |p| category(p.gap));
        let _ = writeln!(md, "## Part {month}\n");
        let n_other = ps.iter().filter(|p| !p.all_target).count();
        let _ = writeln!(md, "Positions {}; every fill at the centre «на цели» in {}; with a fill closed otherwise (taker at arrival, end of tape, reduced by an opposite fill): {n_other}.\n", ps.len(), ps.len() - n_other);
        emit(
            &mut md,
            &mut csv,
            "(a) the exit price against the average entry",
            "a-exit",
            month,
            &cat_labels,
            &rows,
        );
        let nf_labels: Vec<String> = ["1 fill", "2 fills", "3 fills", "4 fills", "5+ fills"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let rows = tab(&ps, 5, |p| p.n_fills.saturating_sub(1));
        emit(
            &mut md,
            &mut csv,
            "(a) by the number of fills of the position",
            "a-nfills",
            month,
            &nf_labels,
            &rows,
        );
        let hl = band_labels(&HOLD_EDGES, "s");
        let rows = tab(&ps, hl.len(), |p| {
            band_of(f64_from_i64(p.t_close - p.t_open) / 1000.0, &HOLD_EDGES)
        });
        emit(
            &mut md,
            &mut csv,
            "(a) hold from the first fill to the exit",
            "a-hold",
            month,
            &hl,
            &rows,
        );
        let xl = band_labels(&CROSS_EDGES, "s");
        let rows = tab(&ps, xl.len(), |p| band_of(p.t_cross_s, &CROSS_EDGES));
        emit(
            &mut md,
            &mut csv,
            "(a) mechanism: seconds from the first fill until the live Kalman centre sits on the losing side of the average entry (no value = never before the exit)",
            "a-centre-cross",
            month,
            &xl,
            &rows,
        );
        // (b) the fall from the first fill
        let fl_labels = band_labels(&FALL_EDGES, "%");
        for (k, m) in MINS.iter().enumerate() {
            let rows = tab(&ps, fl_labels.len(), |p| {
                band_of(p.fall.get(k).copied().unwrap_or(f64::NAN), &FALL_EDGES)
            });
            emit(&mut md, &mut csv, &format!("(b) worst adverse move from the first fill's price within the first {m} min (capped at the exit)"), &format!("b-fall{m}"), month, &fl_labels, &rows);
        }
        let rows = tab(&ps, fl_labels.len(), |p| band_of(p.fall_full, &FALL_EDGES));
        emit(
            &mut md,
            &mut csv,
            "(b) the low before the exit, the whole hold",
            "b-fall-full",
            month,
            &fl_labels,
            &rows,
        );
        // (c) the distance from the Kalman centre
        let dl = band_labels(&DIST_EDGES, "bps");
        let rows = tab(&ps, dl.len(), |p| band_of(p.dk_fill, &DIST_EDGES));
        emit(&mut md, &mut csv, "(c) distance of the first fill from the live Kalman centre (the exit rule's reading second)", "c-dk-fill", month, &dl, &rows);
        let n_dec = ps
            .iter()
            .filter(|p| (p.dk_dec - p.dk_fill).abs() > 0.01)
            .count();
        let _ = writeln!(md, "The stored `centre` of the first fill (its decision second) differs from the live centre at the fill's reading second by more than 0.01 bps in {n_dec} of {} positions.\n", ps.len());
        let cd: Vec<f64> = vec![-1e18, 0.0, 100.0, 200.0, 400.0, 800.0];
        let cdl: Vec<String> = [
            "exit above the first-fill centre",
            "0 – 100 bps",
            "100 – 200 bps",
            "200 – 400 bps",
            "400 – 800 bps",
            "≥ 800 bps",
            "no value",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let rows = tab(&ps, cdl.len(), |p| {
            if p.c_drop.is_nan() {
                6
            } else {
                band_of(p.c_drop, &cd).saturating_sub(1)
            }
        });
        emit(&mut md, &mut csv, "(c) mechanism: how far the exit price sits under the centre of the FIRST fill (centre at the first fill − average exit, on the position's side)", "c-centre-drop", month, &cdl, &rows);
        // (d) the coin character
        let ccl: Vec<String> = [
            "spike (R ≥ 0.5)",
            "stick (R < 0.5)",
            "unknown (< 5 earlier fills)",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let rows = tab(&ps, 3, |p| match p.class {
            Class::Spike => 0,
            Class::Stick => 1,
            Class::Unknown => 2,
        });
        emit(&mut md, &mut csv, "(d) coin character from the coin's own earlier fills (N = 120 s, half way back to the decision centre)", "d-class", month, &ccl, &rows);
        let tl: Vec<String> = [
            format!("R tercile low (< {e1:.3})"),
            format!("R tercile mid ({e1:.3} – {e2:.3})"),
            format!("R tercile high (≥ {e2:.3})"),
            "unknown".to_string(),
        ]
        .to_vec();
        let rows = tab(&ps, 4, |p| p.tercile);
        emit(
            &mut md,
            &mut csv,
            "(d) the same by terciles of R",
            "d-tercile",
            month,
            &tl,
            &rows,
        );
        for p in &ps {
            let e = by_coin
                .entry((month.to_string(), p.sym.clone()))
                .or_default();
            if let Some(c) = e.0.first_mut() {
                c.add(p.usd);
            }
            if let Some(c) = e.0.get_mut(1 + category(p.gap)) {
                c.add(p.usd);
            }
            let ci = match p.class {
                Class::Spike => 0,
                Class::Stick => 1,
                Class::Unknown => 2,
            };
            if let Some(c) = e.1.get_mut(ci) {
                c.add(p.usd);
            }
        }
        emit_t1(&mut md, &mut csv_t1, month, &ps);
        emit_t23(&mut md, &mut csv_t23, month, &ps);
        let owned: Vec<Pos> = ps.iter().map(|p| (*p).clone()).collect();
        if let Some((_, fl)) = all_fl.iter().find(|(l, _)| l == month) {
            let wins = build_windows(&owned, fl);
            emit_windows(&mut md, &mut csv_win, month, &wins);
        }
        fs::write(
            out.join(format!("positions-{month}.tsv")),
            position_tsv(&ps),
        )?;
    }
    let mut bc = String::from("month,sym,n,usd,n_below,usd_below,n_fee,usd_fee,n_clear,usd_clear,n_spike,usd_spike,n_stick,usd_stick,n_unknown,usd_unknown\n");
    let mut worst: BTreeMap<String, Vec<(f64, String, usize)>> = BTreeMap::new();
    for ((m, s), (r, c)) in &by_coin {
        let _ = write!(bc, "{m},{s}");
        for x in r.iter().chain(c.iter()) {
            let _ = write!(bc, ",{},{:.4}", x.n, x.usd);
        }
        bc.push('\n');
        if let Some(b) = r.get(1) {
            if b.n > 0 {
                worst
                    .entry(m.clone())
                    .or_default()
                    .push((b.usd, s.clone(), b.n));
            }
        }
    }
    for (m, v) in &mut worst {
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let _ = writeln!(md, "**Coins with the most `$` lost on positions closed below the entry (part {m}; all coins in `by-coin.csv`)**\n\n| coin | positions below entry | $ |\n|---|---|---|");
        for (usd, s, n) in v.iter().take(15) {
            let _ = writeln!(md, "| {s} | {n} | {usd:.2} |");
        }
        let _ = writeln!(
            md,
            "\nCoins with at least one such position: {}.\n",
            v.len()
        );
    }
    fs::write(out.join("bands.csv"), csv)?;
    fs::write(out.join("t1-return.csv"), csv_t1)?;
    fs::write(out.join("t23-lots.csv"), csv_t23)?;
    fs::write(out.join("window-arith.csv"), csv_win)?;
    fs::write(out.join("by-coin.csv"), bc)?;
    fs::write(out.join("summary.md"), md)?;
    Ok(())
}
