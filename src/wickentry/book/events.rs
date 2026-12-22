//! `alpha-wickentry book events` (TK-1125, protocol `kb/task/TK-1125/macd-exit/event-bars-prereg.md` § 3): each event or control row of a run against its base over the grids, from `fills.tsv` and `macd-shape.tsv`
//! (`book risk --pair` reads the risk tables, which a ladder cell does not write).
//!
//! * A pair = the lot both rows have in a grid, by `(job, coin, side, rung, fill print, window)`; a lot the row had no warm series for (`mx_kind` = `KIND_COLD`) is out of the pair and counted. More than a
//!   fifth of the shared lots out: the row is not counted (`counted` = no) and does not enter the level.
//! * $ are sums over the grids divided by their number; the whole sums of both rows and the base lots without a pair stand beside. The band: 2.5 % and 97.5 % of the difference over days (by the fill's time) drawn with replacement.
//! * The level of the largest difference: a row's difference in units of its own error, `t = sum(d) / sqrt(sum(d^2))` over the days; a sign per day, the same for every row; the largest `t` over the counted rows.
//!   All `2^days` patterns up to 20 days, else random draws. `level95` its 95 % point, `p_max` the share of patterns at or above a row's `t`.
//! * Cuts beside the whole pair: `warm_all` = the lots warm in every row of one clock (`--sizes`), `dense` = the quarter of lots with most bars of the `@` row in the first 5 s after the fill.
//! * `pair.tsv`: a line per row, cut and side; `level.tsv`: a line per row; `counts.tsv`: lots, cold lots, bars a second, no money. Nothing of the money is printed.

use super::read::{boot, DAY_MS};
use super::tsv;
use crate::wickentry::macd::KIND_COLD;
use crate::wickentry::riskexit::HOW_RR_MOVED;
use crate::wickentry::walk::HOW_STOP;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub struct Args {
    /// one run directory a grid
    pub runs: Vec<PathBuf>,
    /// `base:row,row,first-last[@flow row]`
    pub groups: Vec<String>,
    /// the rows of one clock, `first-last` or a list: the `warm_all` cut
    pub sizes: Vec<String>,
    /// a cell file with the columns `cell` and `name`
    pub names: Option<PathBuf>,
    pub out: PathBuf,
    pub draws: usize,
    pub sign_draws: usize,
    pub seed: u64,
    /// where the days begin, ms (00:00 UTC of any day)
    pub origin_ms: i64,
}

/// Days up to which every pattern of signs is read.
const EXACT_DAYS: usize = 20;

/// A cut of the pairs: its name, whether this row has it, the lots it takes.
type Cut<'a> = (&'a str, bool, &'a dyn Fn(&Key) -> bool);

/// `(grid, job, coin, side, rung, fill print, window)`: one fill, the same in two cells.
pub(super) type Key = (usize, String, String, i8, String, String, String);

#[derive(Clone, Copy, Debug)]
pub(super) struct Lot {
    pub t_in: i64,
    pub t_out: i64,
    pub how: u8,
    pub usd: f64,
    pub mfe: f64,
    pub mae: f64,
    pub cold: bool,
    /// seconds in a loss (`mx_ev_loss_s`)
    pub loss_s: f64,
    /// event bars closed in the 5 s after the fill; `None` = a lot of time bars
    pub bars5: Option<u32>,
    /// seconds from the fill to the signal; `None` = no signal
    pub sig_s: Option<f64>,
}

pub(super) type Lots = BTreeMap<Key, Lot>;

/// One row against its base on one side.
#[derive(Clone, Debug, Default)]
pub(super) struct Pair {
    pub shared: usize,
    pub cold: usize,
    /// base, row: $ of the pairs and of every lot, both over the grids
    pub usd: [f64; 2],
    pub all: [f64; 2],
    /// the base lots the row has no lot for: their number and $, both over the grids
    pub unpaired: [f64; 2],
    /// $ a trade of the pairs
    pub per_trade: [f64; 2],
    pub wins: [f64; 2],
    pub win_loss: [f64; 2],
    /// quarters (25, 50, 75 %) of the seconds in the trade and in a loss: `[base, row]` of each
    pub secs: [[f64; 2]; 3],
    pub loss_s: [[f64; 2]; 3],
    pub stop: [f64; 2],
    /// medians
    pub mfe: [f64; 2],
    pub mae: [f64; 2],
    /// the mean losing lot and the worst lot, $
    pub mean_loss: [f64; 2],
    pub worst: [f64; 2],
    /// the difference of each day of `days`, over the grids
    pub by_day: Vec<f64>,
}

impl Pair {
    pub(super) fn diff(&self) -> f64 {
        self.usd[1] - self.usd[0]
    }
    /// At most a fifth of the shared lots is cold.
    pub(super) fn counted(&self) -> bool {
        self.shared > 0 && self.cold * 5 <= self.shared
    }
}

pub(super) fn day_of(t: i64, origin: i64) -> i64 {
    (t - origin).div_euclid(DAY_MS)
}

/// The `q` quantile of `v` (linear between the two neighbours).
pub(super) fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    let Some(last) = v.len().checked_sub(1) else {
        return f64::NAN;
    };
    let at = q * f64_from_usize(last);
    let i = (0..=last).rfind(|&i| f64_from_usize(i) <= at).unwrap_or(0);
    let a = v.get(i).copied().unwrap_or(f64::NAN);
    let b = v.get(i + 1).copied().unwrap_or(a);
    a + (b - a) * (at - f64_from_usize(i))
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / f64_from_usize(v.len())
}

/// `row` against `base` over the lots of `side` (0 = both) that `keep` takes. `grids` divides the sums.
pub(super) fn pair(
    base: &Lots,
    row: &Lots,
    side: i8,
    keep: &dyn Fn(&Key) -> bool,
    grids: usize,
    days: &[i64],
    origin: i64,
) -> Pair {
    let g = f64_from_usize(grids.max(1));
    let on = |k: &Key| (side == 0 || k.3 == side) && keep(k);
    let mut out = Pair {
        by_day: vec![0.0; days.len()],
        ..Pair::default()
    };
    let (mut b, mut r) = (Vec::new(), Vec::new());
    for (k, x) in row.iter().filter(|(k, _)| on(k)) {
        let Some(y) = base.get(k) else {
            continue;
        };
        out.shared += 1;
        if x.cold {
            out.cold += 1;
            continue;
        }
        if let Ok(i) = days.binary_search(&day_of(y.t_in, origin)) {
            if let Some(d) = out.by_day.get_mut(i) {
                *d += (x.usd - y.usd) / g;
            }
        }
        b.push(*y);
        r.push(*x);
    }
    let sum = |v: &[Lot]| v.iter().map(|l| l.usd).sum::<f64>();
    let whole = |m: &Lots| {
        m.iter()
            .filter(|(k, _)| on(k))
            .map(|(_, l)| l.usd)
            .sum::<f64>()
            / g
    };
    out.usd = [sum(&b) / g, sum(&r) / g];
    out.all = [whole(base), whole(row)];
    let alone: Vec<f64> = base
        .iter()
        .filter(|(k, _)| on(k) && !row.contains_key(*k))
        .map(|(_, l)| l.usd)
        .collect();
    out.unpaired = [
        f64_from_usize(alone.len()) / g,
        alone.iter().sum::<f64>() / g,
    ];
    for (i, lots) in [&b, &r].into_iter().enumerate() {
        fill(&mut out, i, lots);
    }
    out
}

/// The measures of one row's lots of the pairs, into the column `i` (0 base, 1 row).
fn fill(out: &mut Pair, i: usize, lots: &[Lot]) {
    let n = f64_from_usize(lots.len());
    let wins: Vec<f64> = lots.iter().map(|l| l.usd).filter(|&x| x > 0.0).collect();
    let losses: Vec<f64> = lots.iter().map(|l| l.usd).filter(|&x| x < 0.0).collect();
    let stopped = lots
        .iter()
        .filter(|l| l.how == HOW_STOP || l.how == HOW_RR_MOVED)
        .count();
    let secs: Vec<f64> = lots
        .iter()
        .map(|l| f64_from_i64(l.t_out - l.t_in) / 1000.0)
        .collect();
    let loss: Vec<f64> = lots.iter().map(|l| l.loss_s).collect();
    let set = |slot: &mut [f64; 2], v: f64| {
        if let Some(x) = slot.get_mut(i) {
            *x = v;
        }
    };
    set(
        &mut out.per_trade,
        lots.iter().map(|l| l.usd).sum::<f64>() / n,
    );
    set(&mut out.wins, f64_from_usize(wins.len()) / n);
    set(&mut out.win_loss, mean(&wins) / -mean(&losses));
    set(&mut out.mean_loss, mean(&losses));
    set(
        &mut out.worst,
        lots.iter().map(|l| l.usd).fold(f64::NAN, f64::min),
    );
    set(&mut out.stop, f64_from_usize(stopped) / n);
    set(
        &mut out.mfe,
        quantile(lots.iter().map(|l| l.mfe).collect(), 0.5),
    );
    set(
        &mut out.mae,
        quantile(lots.iter().map(|l| l.mae).collect(), 0.5),
    );
    for (q, (s, l)) in [0.25, 0.5, 0.75]
        .into_iter()
        .zip(out.secs.iter_mut().zip(out.loss_s.iter_mut()))
    {
        set(s, quantile(secs.clone(), q));
        set(l, quantile(loss.clone(), q));
    }
}

/// The lots of the densest quarter: those of `flow` also in `base` with at least as many bars in the first 5 s as the lot a quarter of the way down.
pub(super) fn dense(base: &Lots, flow: &Lots) -> BTreeSet<Key> {
    let lots: Vec<(&Key, u32)> = flow
        .iter()
        .filter(|(k, _)| base.contains_key(*k))
        .filter_map(|(k, l)| l.bars5.map(|n| (k, n)))
        .collect();
    let mut n: Vec<u32> = lots.iter().map(|x| x.1).collect();
    n.sort_unstable_by(|a, b| b.cmp(a));
    let Some(&edge) = n.get(n.len().div_ceil(4).saturating_sub(1)) else {
        return BTreeSet::new();
    };
    lots.into_iter()
        .filter(|x| x.1 >= edge)
        .map(|x| x.0.clone())
        .collect()
}

/// `splitmix64`.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A row's days in units of its own error, `d / sqrt(sum(d^2))` (all zero for a row equal to its base).
pub(super) fn scaled(by_day: &[f64]) -> Vec<f64> {
    let err = by_day.iter().map(|d| d * d).sum::<f64>().sqrt();
    by_day
        .iter()
        .map(|d| if err > 0.0 { d / err } else { 0.0 })
        .collect()
}

fn signed(row: &[f64], minus: &[bool]) -> f64 {
    row.iter()
        .zip(minus)
        .map(|(d, &m)| if m { -d } else { *d })
        .sum()
}

/// The sorted largest signed sum of the rows in each pattern of day signs: every pattern up to `EXACT_DAYS` days, else `draws` random ones.
pub(super) fn largest(rows: &[Vec<f64>], draws: usize, seed: u64) -> Vec<f64> {
    let n = rows.iter().map(Vec::len).max().unwrap_or(0);
    let exact = n <= EXACT_DAYS;
    let count = if exact { 1usize << n } else { draws };
    let mut state = seed;
    let mut minus = vec![false; n];
    let mut out: Vec<f64> = (0..count)
        .map(|pattern| {
            for (i, m) in minus.iter_mut().enumerate() {
                *m = if exact {
                    pattern >> i & 1 == 1
                } else {
                    next(&mut state) >> 63 == 1
                };
            }
            rows.iter()
                .map(|r| signed(r, &minus))
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

/// The share of patterns at or above `x`; with random draws (`exact` = false) the observed one is counted as a draw.
pub(super) fn p_of(sorted: &[f64], x: f64, exact: bool) -> f64 {
    let at_or_above = sorted.len() - sorted.partition_point(|&v| v < x);
    let own = usize::from(!exact);
    f64_from_usize(at_or_above + own) / f64_from_usize(sorted.len() + own)
}

/// The lots of the wanted cells of one grid's run.
fn read_run(dir: &Path, grid: usize, cells: &mut BTreeMap<u32, Lots>) -> Result<()> {
    let (head, lines) = tsv::open(&dir.join("macd-shape.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "job",
            "coin",
            "pos",
            "lot",
            "sd",
            "t_in_ms",
            "mx_kind",
            "mx_t_sig_ms",
            "mx_ev_bars5",
            "mx_ev_loss_s",
        ],
    )?;
    let cold_kind = KIND_COLD.to_string();
    let mut shape = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [cell, job, coin, pos, lot, sd, t_in, kind, t_sig, bars5, loss] =
            tsv::fields(&line, &at)?;
        let opt = |v: &str| -> Result<Option<i64>> {
            Ok(if v.is_empty() {
                None
            } else {
                Some(tsv::parse(v)?)
            })
        };
        let n5 = opt(bars5)?.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
        let loss: f64 = if loss.is_empty() {
            bail!("{}: a lot without mx_ev_loss_s: {line}", dir.display())
        } else {
            tsv::parse(loss)?
        };
        let t_in_ms: i64 = tsv::parse(t_in)?;
        let sig = opt(t_sig)?
            .filter(|&t| t > 0)
            .map(|t| f64_from_i64(t - t_in_ms) / 1000.0);
        shape.insert(
            [cell, job, coin, pos, lot, sd, t_in].join("\t"),
            (kind == cold_kind, n5, loss, sig),
        );
    }
    let (head, lines) = tsv::open(&dir.join("fills.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "cell", "job", "coin", "pos", "lot", "sd", "t_in_ms", "rung", "ie", "win_d_ms",
            "t_out_ms", "how", "net_usd", "mfe_bps", "mae_bps",
        ],
    )?;
    for line in lines {
        let line = line?;
        let [cell, job, coin, pos, lot, sd, t_in, rung, ie, win, t_out, how, usd, mfe, mae] =
            tsv::fields(&line, &at)?;
        let Some(lots) = cells.get_mut(&tsv::parse::<u32>(cell)?) else {
            continue;
        };
        let side: i8 = if tsv::parse::<f64>(sd)? > 0.0 { 1 } else { -1 };
        let key: Key = (
            grid,
            job.to_string(),
            coin.to_string(),
            side,
            rung.to_string(),
            ie.to_string(),
            win.to_string(),
        );
        let id = [cell, job, coin, pos, lot, sd, t_in].join("\t");
        let Some(&(cold, bars5, loss_s, sig_s)) = shape.get(&id) else {
            bail!("{}: no macd-shape row of: {line}", dir.display());
        };
        let x = Lot {
            t_in: tsv::parse(t_in)?,
            t_out: tsv::parse(t_out)?,
            how: tsv::parse(how)?,
            usd: tsv::parse(usd)?,
            mfe: tsv::parse(mfe)?,
            mae: tsv::parse(mae)?,
            cold,
            loss_s,
            bars5,
            sig_s,
        };
        if lots.insert(key, x).is_some() {
            bail!(
                "{}: two lots of cell {cell} under one key: {line}",
                dir.display()
            );
        }
    }
    Ok(())
}

/// `a,b,first-last` -> the cell ids.
pub(super) fn list(s: &str) -> Result<Vec<u32>> {
    let mut out = Vec::new();
    for part in s.split(',') {
        match part.split_once('-') {
            Some((a, b)) => out.extend(tsv::parse::<u32>(a)?..=tsv::parse::<u32>(b)?),
            None => out.push(tsv::parse(part)?),
        }
    }
    Ok(out)
}

/// `base:rows[@flow row]` -> `(base, rows, flow)`.
pub(super) fn group(s: &str) -> Result<(u32, Vec<u32>, Option<u32>)> {
    let (base, rest) = s
        .split_once(':')
        .with_context(|| format!("--group {s}: base:row,row,first-last[@flow]"))?;
    let (rows, flow) = match rest.split_once('@') {
        Some((rows, flow)) => (rows, Some(tsv::parse(flow)?)),
        None => (rest, None),
    };
    Ok((tsv::parse(base)?, list(rows)?, flow))
}

fn names(path: Option<&Path>) -> Result<BTreeMap<u32, String>> {
    let mut out = BTreeMap::new();
    if let Some(path) = path {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["cell", "name"])?;
        for line in lines {
            let line = line?;
            let [cell, name] = tsv::fields(&line, &at)?;
            out.insert(tsv::parse(cell)?, name.to_string());
        }
    }
    Ok(out)
}

/// The line of `counts.tsv` of one row: lots, shared and cold lots a grid, bars a second in the first 5 s, signals. No money.
fn counts(row: &Lots, p: &Pair, grids: usize) -> String {
    let g = f64_from_usize(grids.max(1));
    let bars: Vec<f64> = row
        .values()
        .filter_map(|l| l.bars5.map(|n| f64::from(n) / 5.0))
        .collect();
    let sig: Vec<f64> = row.values().filter_map(|l| l.sig_s).collect();
    let (rate, speed) = if bars.is_empty() {
        (String::new(), "time")
    } else {
        let m = quantile(bars, 0.5);
        let word = if m < 1.0 {
            "too slow"
        } else if m > 16.0 {
            "too fast"
        } else {
            "ok"
        };
        (m.to_string(), word)
    };
    format!(
        "{}\t{}\t{}\t{}\t{rate}\t{speed}\t{}\t{}",
        f64_from_usize(row.len()) / g,
        f64_from_usize(p.shared) / g,
        f64_from_usize(p.cold) / g,
        if p.counted() { "yes" } else { "no" },
        f64_from_usize(sig.len()) / g,
        quantile(sig, 0.5),
    )
}

/// The line of `pair.tsv` after the row's key.
fn line(x: &Pair, grids: usize, draws: usize, seed: u64) -> String {
    let g = f64_from_usize(grids.max(1));
    let (lo, hi, _) = boot(&x.by_day, draws, seed);
    let mut out = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{lo}\t{hi}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        f64_from_usize(x.shared) / g,
        f64_from_usize(x.cold) / g,
        if x.counted() { "yes" } else { "no" },
        x.usd[0],
        x.usd[1],
        x.diff(),
        x.unpaired[0],
        x.unpaired[1],
        x.all[0],
        x.all[1],
        x.per_trade[0],
        x.per_trade[1],
        x.per_trade[1] - x.per_trade[0],
    );
    let both = [x.wins, x.win_loss]
        .into_iter()
        .chain(x.secs)
        .chain(x.loss_s)
        .chain([x.stop, x.mfe, x.mae, x.mean_loss, x.worst]);
    for v in both {
        let _ = write!(out, "\t{}\t{}", v[0], v[1]);
    }
    out
}

const PAIR_HEAD: &str = "cell\tname\tbase\tcut\tside\tshared\tcold\tcounted\tusd_base\tusd_row\tusd_diff\tdiff_lo\tdiff_hi\tunpaired_base_n\tunpaired_base_usd\tusd_all_base\tusd_all_row\tusd_trade_base\tusd_trade_row\tusd_trade_diff\twins_base\twins_row\twin_loss_base\twin_loss_row\tsecs25_base\tsecs25_row\tsecs50_base\tsecs50_row\tsecs75_base\tsecs75_row\tloss_s25_base\tloss_s25_row\tloss_s50_base\tloss_s50_row\tloss_s75_base\tloss_s75_row\tstop_base\tstop_row\tmfe_base\tmfe_row\tmae_base\tmae_row\tmean_loss_base\tmean_loss_row\tworst_base\tworst_row\n";

pub fn run(args: &Args) -> Result<()> {
    let groups = args
        .groups
        .iter()
        .map(|g| group(g))
        .collect::<Result<Vec<_>>>()?;
    let sizes = args
        .sizes
        .iter()
        .map(|s| list(s))
        .collect::<Result<Vec<_>>>()?;
    let mut cells: BTreeMap<u32, Lots> = BTreeMap::new();
    for (base, rows, flow) in &groups {
        for &id in std::iter::once(base).chain(rows).chain(flow) {
            cells.entry(id).or_default();
        }
    }
    if let Some(id) = sizes.iter().flatten().find(|id| !cells.contains_key(id)) {
        bail!("--sizes: cell {id} is in no --group");
    }
    for (grid, dir) in args.runs.iter().enumerate() {
        read_run(dir, grid, &mut cells)?;
    }
    if let Some((id, _)) = cells.iter().find(|(_, l)| l.is_empty()) {
        bail!("cell {id} has no lot in these runs");
    }
    let seen: BTreeSet<i64> = cells
        .values()
        .flat_map(|l| l.values().map(|x| day_of(x.t_in, args.origin_ms)))
        .collect();
    let days: Vec<i64> = match (seen.first(), seen.last()) {
        (Some(&a), Some(&b)) => (a..=b).collect(),
        _ => Vec::new(),
    };
    let names = names(args.names.as_deref())?;
    let name = |id: u32| names.get(&id).cloned().unwrap_or_default();
    let grids = args.runs.len();
    let origin = args.origin_ms;
    let mut text = String::from(PAIR_HEAD);
    let mut count = String::from(
        "cell\tname\tbase\tlots\tshared\tcold\tcounted\tbars_s\tspeed\tsignals\tfill_signal_s\n",
    );
    let mut all: Vec<(u32, Pair)> = Vec::new();
    for (base, rows, flow) in &groups {
        let b = cells.get(base).context("no base")?;
        let thick = flow.and_then(|id| cells.get(&id)).map(|f| dense(b, f));
        for &id in rows {
            let r = cells.get(&id).context("no row")?;
            // the lots warm in every size of the row's clock: there and not cold in all of them
            let warm: Option<HashSet<&Key>> = sizes.iter().find(|s| s.contains(&id)).map(|s| {
                b.keys()
                    .filter(|k| {
                        s.iter().all(|c| {
                            cells
                                .get(c)
                                .and_then(|l| l.get(*k))
                                .is_some_and(|l| !l.cold)
                        })
                    })
                    .collect()
            });
            let every = |_: &Key| true;
            let in_warm = |k: &Key| warm.as_ref().is_some_and(|w| w.contains(k));
            let in_dense = |k: &Key| thick.as_ref().is_some_and(|d| d.contains(k));
            let cuts: [Cut<'_>; 3] = [
                ("all", true, &every),
                ("warm_all", warm.is_some(), &in_warm),
                ("dense", thick.is_some(), &in_dense),
            ];
            for (cut, has, keep) in cuts {
                if !has {
                    continue;
                }
                let sides: &[(i8, &str)] = if cut == "dense" {
                    &[(0, "both")]
                } else {
                    &[(0, "both"), (1, "long"), (-1, "short")]
                };
                for &(side, word) in sides {
                    let x = pair(b, r, side, keep, grids, &days, origin);
                    let _ = writeln!(
                        text,
                        "{id}\t{}\t{base}\t{cut}\t{word}\t{}",
                        name(id),
                        line(&x, grids, args.draws, args.seed)
                    );
                    if cut == "all" && side == 0 {
                        let _ = writeln!(
                            count,
                            "{id}\t{}\t{base}\t{}",
                            name(id),
                            counts(r, &x, grids)
                        );
                        all.push((id, x));
                    }
                }
            }
        }
    }
    let counted: Vec<Vec<f64>> = all
        .iter()
        .filter(|(_, x)| x.counted())
        .map(|(_, x)| scaled(&x.by_day))
        .collect();
    let exact = days.len() <= EXACT_DAYS;
    let max = largest(&counted, args.sign_draws, args.seed);
    let level95 = max
        .get(max.len().saturating_mul(95) / 100)
        .copied()
        .unwrap_or(f64::NAN);
    let mut level = String::from("cell\tname\tcounted\tusd_diff\tt\tlevel95_t\tp_max\n");
    for (id, x) in &all {
        let row = scaled(&x.by_day);
        let t = signed(&row, &vec![false; row.len()]);
        let p = if x.counted() {
            p_of(&max, t, exact).to_string()
        } else {
            String::new()
        };
        let _ = writeln!(
            level,
            "{id}\t{}\t{}\t{}\t{t}\t{level95}\t{p}",
            name(*id),
            if x.counted() { "yes" } else { "no" },
            x.diff(),
        );
    }
    std::fs::create_dir_all(&args.out)?;
    std::fs::write(args.out.join("pair.tsv"), text)?;
    std::fs::write(args.out.join("level.tsv"), level)?;
    std::fs::write(args.out.join("counts.tsv"), count)?;
    println!(
        "book events: {} rows, {} grids, {} days, {} sign patterns -> {}",
        all.len(),
        grids,
        days.len(),
        max.len(),
        args.out.display()
    );
    Ok(())
}
