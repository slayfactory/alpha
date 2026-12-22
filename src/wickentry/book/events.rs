//! `alpha-wickentry book events` (TK-1125, protocol `kb/task/TK-1125/macd-exit/event-bars-prereg.md` § 3): each event row of a run against its base over the grids, from `fills.tsv` and `macd-shape.tsv`
//! (`book risk --pair` reads the risk tables, which a ladder cell does not write).
//!
//! * A pair = the lot both rows have in a grid, by `(job, coin, side, rung, fill print, window)`; a lot the row had no warm series for (`mx_kind` = `KIND_COLD`) is out of the pair and counted. More than a
//!   fifth of the shared lots out: the row is not counted (`counted` = no) and does not enter the level.
//! * $ are sums over the grids divided by their number; the whole sums of both rows stand beside. The band: 2.5 % and 97.5 % of the difference over 3-day blocks (by the fill's time) drawn with replacement.
//! * The level of the largest difference: a random sign per block, the same for every row, the largest of the signed sums over the counted rows; `level95` its 95 % point, `p_max` the share of draws at or above a row's difference.
//! * `pair.tsv`: a line per row and side (both, long, short); `level.tsv`: a line per row. Nothing of the money is printed.

use super::read::{boot, DAY_MS};
use super::tsv;
use crate::wickentry::macd::KIND_COLD;
use crate::wickentry::riskexit::HOW_RR_MOVED;
use crate::wickentry::walk::HOW_STOP;
use crate::wickwalk::num::f64_from_usize;
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub struct Args {
    /// one run directory a grid
    pub runs: Vec<PathBuf>,
    /// `base:row,row,first-last`
    pub groups: Vec<String>,
    /// a cell file with the columns `cell` and `name`
    pub names: Option<PathBuf>,
    pub out: PathBuf,
    pub draws: usize,
    pub sign_draws: usize,
    pub seed: u64,
    /// where the 3-day blocks begin, ms
    pub origin_ms: i64,
}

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
    /// $ a trade of the pairs
    pub per_trade: [f64; 2],
    pub wins: [f64; 2],
    pub win_loss: [f64; 2],
    pub secs: [f64; 2],
    pub stop: [f64; 2],
    pub mfe: [f64; 2],
    pub mae: [f64; 2],
    /// the difference of each block of `blocks`, over the grids
    pub by_block: Vec<f64>,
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

pub(super) fn block_of(t: i64, origin: i64) -> i64 {
    (t - origin).div_euclid(3 * DAY_MS)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match (v.get(n.saturating_sub(1) / 2), v.get(n / 2)) {
        (Some(&a), Some(&b)) => (a + b) / 2.0,
        _ => f64::NAN,
    }
}

/// `(share of wins, mean win / mean loss, median seconds, share by the stop, median MFE, median MAE)`.
fn shape(lots: &[Lot]) -> [f64; 6] {
    let n = f64_from_usize(lots.len());
    let wins: Vec<f64> = lots.iter().map(|l| l.usd).filter(|&x| x > 0.0).collect();
    let losses: Vec<f64> = lots.iter().map(|l| -l.usd).filter(|&x| x > 0.0).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / f64_from_usize(v.len());
    let stopped = lots
        .iter()
        .filter(|l| l.how == HOW_STOP || l.how == HOW_RR_MOVED)
        .count();
    let secs = |l: &Lot| crate::wickwalk::num::f64_from_i64(l.t_out - l.t_in) / 1000.0;
    [
        f64_from_usize(wins.len()) / n,
        mean(&wins) / mean(&losses),
        median(lots.iter().map(secs).collect()),
        f64_from_usize(stopped) / n,
        median(lots.iter().map(|l| l.mfe).collect()),
        median(lots.iter().map(|l| l.mae).collect()),
    ]
}

/// `row` against `base` over the lots of `side` (0 = both). `grids` divides the sums.
pub(super) fn pair(
    base: &Lots,
    row: &Lots,
    side: i8,
    grids: usize,
    blocks: &[i64],
    origin: i64,
) -> Pair {
    let g = f64_from_usize(grids.max(1));
    let on = |k: &Key| side == 0 || k.3 == side;
    let mut out = Pair {
        by_block: vec![0.0; blocks.len()],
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
        if let Ok(i) = blocks.binary_search(&block_of(y.t_in, origin)) {
            if let Some(d) = out.by_block.get_mut(i) {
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
    let n = f64_from_usize(b.len());
    out.per_trade = [sum(&b) / n, sum(&r) / n];
    for (i, lots) in [&b, &r].into_iter().enumerate() {
        let [w, wl, s, st, mfe, mae] = shape(lots);
        for (slot, v) in [
            (&mut out.wins, w),
            (&mut out.win_loss, wl),
            (&mut out.secs, s),
            (&mut out.stop, st),
            (&mut out.mfe, mfe),
            (&mut out.mae, mae),
        ] {
            if let Some(x) = slot.get_mut(i) {
                *x = v;
            }
        }
    }
    out
}

/// `splitmix64`.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The sorted largest signed sum of the rows in each draw of block signs.
pub(super) fn largest(rows: &[&[f64]], draws: usize, seed: u64) -> Vec<f64> {
    let n = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut state = seed;
    let mut signs = vec![1.0f64; n];
    let mut out: Vec<f64> = (0..draws)
        .map(|_| {
            for s in &mut signs {
                *s = if next(&mut state) >> 63 == 0 {
                    1.0
                } else {
                    -1.0
                };
            }
            rows.iter()
                .map(|r| r.iter().zip(&signs).map(|(d, s)| d * s).sum::<f64>())
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

/// The share of draws at or above `x`, the observed one counted as a draw.
pub(super) fn p_of(sorted: &[f64], x: f64) -> f64 {
    let at_or_above = sorted.len() - sorted.partition_point(|&v| v < x);
    f64_from_usize(at_or_above + 1) / f64_from_usize(sorted.len() + 1)
}

/// The lots of the wanted cells of one grid's run.
fn read_run(dir: &Path, grid: usize, cells: &mut BTreeMap<u32, Lots>) -> Result<()> {
    let (head, lines) = tsv::open(&dir.join("macd-shape.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "cell", "job", "coin", "pos", "lot", "sd", "t_in_ms", "mx_kind",
        ],
    )?;
    let cold_kind = KIND_COLD.to_string();
    let mut cold = HashSet::new();
    for line in lines {
        let line = line?;
        let [cell, job, coin, pos, lot, sd, t_in, kind] = tsv::fields(&line, &at)?;
        if kind == cold_kind {
            cold.insert([cell, job, coin, pos, lot, sd, t_in].join("\t"));
        }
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
        let x = Lot {
            t_in: tsv::parse(t_in)?,
            t_out: tsv::parse(t_out)?,
            how: tsv::parse(how)?,
            usd: tsv::parse(usd)?,
            mfe: tsv::parse(mfe)?,
            mae: tsv::parse(mae)?,
            cold: cold.contains(&[cell, job, coin, pos, lot, sd, t_in].join("\t")),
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

/// `base:a,b,first-last` -> `(base, rows)`.
pub(super) fn group(s: &str) -> Result<(u32, Vec<u32>)> {
    let (base, list) = s
        .split_once(':')
        .with_context(|| format!("--group {s}: base:row,row,first-last"))?;
    let mut rows = Vec::new();
    for part in list.split(',') {
        match part.split_once('-') {
            Some((a, b)) => rows.extend(tsv::parse::<u32>(a)?..=tsv::parse::<u32>(b)?),
            None => rows.push(tsv::parse(part)?),
        }
    }
    Ok((tsv::parse(base)?, rows))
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

pub fn run(args: &Args) -> Result<()> {
    let groups = args
        .groups
        .iter()
        .map(|g| group(g))
        .collect::<Result<Vec<_>>>()?;
    let mut cells: BTreeMap<u32, Lots> = BTreeMap::new();
    for (base, rows) in &groups {
        for &id in std::iter::once(base).chain(rows) {
            cells.entry(id).or_default();
        }
    }
    for (grid, dir) in args.runs.iter().enumerate() {
        read_run(dir, grid, &mut cells)?;
    }
    if let Some((id, _)) = cells.iter().find(|(_, l)| l.is_empty()) {
        bail!("cell {id} has no lot in these runs");
    }
    let blocks: Vec<i64> = cells
        .values()
        .flat_map(|l| l.values().map(|x| block_of(x.t_in, args.origin_ms)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let names = names(args.names.as_deref())?;
    let name = |id: u32| names.get(&id).cloned().unwrap_or_default();
    let grids = args.runs.len();
    let mut text = String::from("cell\tname\tbase\tside\tshared\tcold\tcounted\tusd_base\tusd_row\tusd_diff\tdiff_lo\tdiff_hi\tusd_all_base\tusd_all_row\tusd_trade_base\tusd_trade_row\tusd_trade_diff\twins_base\twins_row\twin_loss_base\twin_loss_row\tsecs_base\tsecs_row\tstop_base\tstop_row\tmfe_base\tmfe_row\tmae_base\tmae_row\n");
    let mut both: Vec<(u32, Pair)> = Vec::new();
    for (base, rows) in &groups {
        let b = cells.get(base).context("no base")?;
        for &id in rows {
            let r = cells.get(&id).context("no row")?;
            for (side, word) in [(0i8, "both"), (1, "long"), (-1, "short")] {
                let x = pair(b, r, side, grids, &blocks, args.origin_ms);
                let (lo, hi, _) = boot(&x.by_block, args.draws, args.seed);
                let _ = write!(
                    text,
                    "{id}\t{}\t{base}\t{word}\t{}\t{}\t{}\t{}\t{}\t{}\t{lo}\t{hi}\t{}\t{}\t{}\t{}\t{}",
                    name(id),
                    f64_from_usize(x.shared) / f64_from_usize(grids),
                    f64_from_usize(x.cold) / f64_from_usize(grids),
                    if x.counted() { "yes" } else { "no" },
                    x.usd[0],
                    x.usd[1],
                    x.diff(),
                    x.all[0],
                    x.all[1],
                    x.per_trade[0],
                    x.per_trade[1],
                    x.per_trade[1] - x.per_trade[0],
                );
                for v in [x.wins, x.win_loss, x.secs, x.stop, x.mfe, x.mae] {
                    let _ = write!(text, "\t{}\t{}", v[0], v[1]);
                }
                text.push('\n');
                if side == 0 {
                    both.push((id, x));
                }
            }
        }
    }
    let counted: Vec<&[f64]> = both
        .iter()
        .filter(|(_, x)| x.counted())
        .map(|(_, x)| x.by_block.as_slice())
        .collect();
    let max = largest(&counted, args.sign_draws, args.seed);
    let level95 = max
        .get(max.len().saturating_mul(95) / 100)
        .copied()
        .unwrap_or(f64::NAN);
    let mut level = String::from("cell\tname\tcounted\tusd_diff\tlevel95\tp_max\n");
    for (id, x) in &both {
        let p = if x.counted() {
            p_of(&max, x.diff()).to_string()
        } else {
            String::new()
        };
        let _ = writeln!(
            level,
            "{id}\t{}\t{}\t{}\t{level95}\t{p}",
            name(*id),
            if x.counted() { "yes" } else { "no" },
            x.diff(),
        );
    }
    std::fs::create_dir_all(&args.out)?;
    std::fs::write(args.out.join("pair.tsv"), text)?;
    std::fs::write(args.out.join("level.tsv"), level)?;
    println!(
        "book events: {} rows, {} grids, {} blocks of 3 days -> {}",
        both.len(),
        grids,
        blocks.len(),
        args.out.display()
    );
    Ok(())
}
