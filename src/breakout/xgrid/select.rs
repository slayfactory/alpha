//! TK-1108 xgrid, walk-forward selection over the month columns of a finished grid.
//!
//! The question it answers: if a variant had been chosen on months 1…k by a stated rule, what did it do in month k+1?
//! Per fold: the chosen variant, its in-sample sum, its out-of-sample month, the trial count N, how many of the N
//! variants did better in that month, and a null of the same selection: the months of the panel are put in a random
//! order (the variants and their dependence on each other stay as they are, only the order of time is broken), the
//! same rule picks the best of the same N variants on the first k months of the shuffled order and reads the next
//! one. The null is a model (`модель`): it says what best-of-N selection gives when the order of months carries no
//! information. Draws are seeded and numbered, so the report does not depend on the thread count.
//!
//! The panel is read column by column (`out::DumpReader` is one, [`MemPanel`] holds small sets in memory).
//! A panel made of survivors that were picked on the whole window (a top-K of the full sum) leaks the months it is
//! then asked to predict: build it from the full dump, or from survivors picked without the months read out of sample.
//!
//! Counts are printed, not rates of trades: no mean, median or average appears in a header.

use anyhow::{bail, ensure, Result};

use super::out::{DumpReader, VarOut, DECIMALS, FX_SCALE};

#[cfg(test)]
#[path = "select_tests.rs"]
mod select_tests;

const _: () = assert!(
    FX_SCALE == 10_i64.pow(DECIMALS as u32),
    "fmt_fx prints DECIMALS decimals"
);

/// A grid of month nets: `n` records (rows) by `months` columns. A record may stand for several variants of the grid
/// (`cells`): counts of trials and of variants above or below a value count each record that many times.
pub trait Panel: Sync {
    /// Number of records (rows).
    fn n(&self) -> usize;
    /// Number of month columns.
    fn months(&self) -> usize;
    /// Month column `m`: `n` little-endian `i32` values, one per row.
    fn col(&self, m: usize) -> &[u8];
    /// Trial id of a row (the first variant the record stands for).
    fn trial(&self, row: usize) -> u64;
    /// Variants a row stands for (at least 1).
    fn cells(&self, _row: usize) -> u64 {
        1
    }
    /// Variants of the whole panel.
    fn total_cells(&self) -> u64 {
        (0..self.n()).map(|r| self.cells(r)).sum()
    }
}

/// A complete dump as a panel: row = trial id. An incomplete dump is refused.
pub struct DumpPanel<'a> {
    r: &'a DumpReader,
}

impl<'a> DumpPanel<'a> {
    pub fn new(r: &'a DumpReader) -> Result<Self> {
        ensure!(
            r.complete(),
            "the dump holds {} of {} trials: a selection over a part of the grid is refused",
            r.n_written(),
            r.n_trials()
        );
        ensure!(
            r.cells_col()
                .chunks_exact(8)
                .all(|c| u64::from_le_bytes(c.try_into().unwrap_or([0; 8])) >= 1),
            "a record of the dump stands for 0 variants (the `cells` column is unset)"
        );
        Ok(DumpPanel { r })
    }
}

impl Panel for DumpPanel<'_> {
    fn n(&self) -> usize {
        self.r.n_trials() as usize
    }
    fn months(&self) -> usize {
        super::out::NM
    }
    fn col(&self, m: usize) -> &[u8] {
        self.r.net_col(m)
    }
    fn trial(&self, row: usize) -> u64 {
        row as u64
    }
    fn cells(&self, row: usize) -> u64 {
        let c = self.r.cells_col();
        u64::from_le_bytes(c[row * 8..row * 8 + 8].try_into().unwrap_or([0; 8]))
    }
}

/// Records held in memory, column by column.
pub struct MemPanel {
    n: usize,
    cols: Vec<Vec<u8>>,
    trials: Vec<u64>,
    cells: Vec<u64>,
}

impl MemPanel {
    /// From records (rows in the given order; ties of the selection go to the first row). A record with `cells == 0`
    /// is a bug of the caller and panics.
    pub fn from_recs(recs: &[VarOut]) -> MemPanel {
        assert!(
            recs.iter().all(|r| r.cells >= 1),
            "a record stands for 0 variants"
        );
        let cols = (0..super::out::NM)
            .map(|m| recs.iter().flat_map(|r| r.net[m].to_le_bytes()).collect())
            .collect();
        MemPanel {
            n: recs.len(),
            cols,
            trials: recs.iter().map(|r| r.trial).collect(),
            cells: recs.iter().map(|r| r.cells).collect(),
        }
    }

    /// From a row-major matrix of month nets (`rows[v][m]`), trial id = row index.
    pub fn from_rows(rows: &[Vec<i32>]) -> MemPanel {
        let months = rows.first().map_or(0, Vec::len);
        let cols = (0..months)
            .map(|m| rows.iter().flat_map(|r| r[m].to_le_bytes()).collect())
            .collect();
        MemPanel {
            n: rows.len(),
            cols,
            trials: (0..rows.len() as u64).collect(),
            cells: vec![1; rows.len()],
        }
    }
}

impl Panel for MemPanel {
    fn n(&self) -> usize {
        self.n
    }
    fn months(&self) -> usize {
        self.cols.len()
    }
    fn col(&self, m: usize) -> &[u8] {
        &self.cols[m]
    }
    fn trial(&self, row: usize) -> u64 {
        self.trials[row]
    }
    fn cells(&self, row: usize) -> u64 {
        self.cells[row]
    }
}

#[inline]
fn at(col: &[u8], row: usize) -> i32 {
    i32::from_le_bytes([
        col[row * 4],
        col[row * 4 + 1],
        col[row * 4 + 2],
        col[row * 4 + 3],
    ])
}

/// The training window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// Months 1…k.
    Expanding,
    /// The last `w` months up to k.
    Rolling(usize),
}

/// What "best on the training months" means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The largest sum of the month nets.
    Total,
    /// The most months at or above 0, then the largest sum.
    MonthsUpThenTotal,
}

impl Rule {
    fn name(self) -> &'static str {
        match self {
            Rule::Total => "largest sum of the training months",
            Rule::MonthsUpThenTotal => "most training months at or above 0, then the largest sum",
        }
    }
}

const UP: i64 = 1 << 40;

#[derive(Clone, Debug)]
pub struct WfCfg {
    /// Month columns used, from the first (≤ the panel's).
    pub months: usize,
    pub window: Window,
    pub rule: Rule,
    /// No fold with fewer training months than this.
    pub min_train: usize,
    /// Null draws (0 = no null line).
    pub null_draws: u32,
    pub seed: u64,
    pub threads: usize,
}

impl WfCfg {
    pub fn new(months: usize) -> WfCfg {
        WfCfg {
            months,
            window: Window::Expanding,
            rule: Rule::Total,
            min_train: 3,
            null_draws: 200,
            seed: 1,
            threads: 1,
        }
    }
}

/// The null of one fold: `draws` shuffled orders of the months, same N, same rule, same window size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NullLine {
    pub draws: u32,
    /// 5th and 95th of the null best-of-N training sum (nearest rank over the draws).
    pub train_lo5: i64,
    pub train_hi95: i64,
    /// Draws whose null training sum is at or above the observed one.
    pub train_ge: u32,
    /// 5th and 95th of the null out-of-sample month of the chosen variant.
    pub test_lo5: i32,
    pub test_hi95: i32,
    /// Draws whose null out-of-sample month is at or above the observed one.
    pub test_ge: u32,
}

/// One fold of the walk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fold {
    pub fold: usize,
    /// Training months, first and last (0-based), and the month read out of sample.
    pub train_lo: usize,
    pub train_hi: usize,
    pub test_month: usize,
    pub n_trials: u64,
    pub trial: u64,
    /// Variants the chosen record stands for (they share its metrics).
    pub cells: u64,
    pub train_sum: i64,
    pub test_net: i32,
    /// Variants (cells) with a strictly higher net in the test month.
    pub test_above: u64,
    pub null: Option<NullLine>,
}

/// One month over all variants, in counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthLine {
    pub month: usize,
    pub n: u64,
    pub pos: u64,
    pub neg: u64,
    pub zero: u64,
    pub best: i32,
    pub worst: i32,
}

#[derive(Clone, Debug)]
pub struct Report {
    /// Variants of the panel (the sum of `cells`).
    pub n_trials: u64,
    /// Records of the panel.
    pub rows: u64,
    pub cfg: WfCfg,
    pub folds: Vec<Fold>,
    pub by_month: Vec<MonthLine>,
}

impl Report {
    /// (folds, folds with a test month above 0, below 0, at 0, sum of the test months).
    pub fn oos_counts(&self) -> (usize, usize, usize, usize, i64) {
        let pos = self.folds.iter().filter(|f| f.test_net > 0).count();
        let neg = self.folds.iter().filter(|f| f.test_net < 0).count();
        let sum = self.folds.iter().map(|f| i64::from(f.test_net)).sum();
        (
            self.folds.len(),
            pos,
            neg,
            self.folds.len() - pos - neg,
            sum,
        )
    }
}

fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A random order of `0..months` for null draw `d`.
fn perm(months: usize, seed: u64, d: u32) -> Vec<usize> {
    let mut st = seed ^ u64::from(d).wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut p: Vec<usize> = (0..months).collect();
    for i in (1..months).rev() {
        let j = (splitmix(&mut st) % (i as u64 + 1)) as usize;
        p.swap(i, j);
    }
    p
}

fn accumulate(scores: &mut [i64], col: &[u8], rule: Rule, sign: i64) {
    match rule {
        Rule::Total => {
            for (s, c) in scores.iter_mut().zip(col.chunks_exact(4)) {
                *s += sign * i64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            }
        }
        Rule::MonthsUpThenTotal => {
            for (s, c) in scores.iter_mut().zip(col.chunks_exact(4)) {
                let x = i64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                *s += sign * (x + if x >= 0 { UP } else { 0 });
            }
        }
    }
}

/// The first row with the largest score.
fn argmax(scores: &[i64]) -> usize {
    let mx = scores.iter().copied().max().unwrap_or(0);
    scores.iter().position(|&x| x == mx).unwrap_or(0)
}

struct Step {
    j: usize,
    lo: usize,
    row: usize,
    train_sum: i64,
    test: i32,
}

/// Walks the months in the order `ord`: at position j the window ends at j, the month at j+1 is read.
fn walk<P: Panel, F: FnMut(&Step)>(
    p: &P,
    ord: &[usize],
    cfg: &WfCfg,
    scores: &mut [i64],
    mut on: F,
) {
    scores.fill(0);
    let w = match cfg.window {
        Window::Rolling(w) => w,
        Window::Expanding => usize::MAX,
    };
    for j in 0..ord.len().saturating_sub(1) {
        accumulate(scores, p.col(ord[j]), cfg.rule, 1);
        if j >= w {
            accumulate(scores, p.col(ord[j - w]), cfg.rule, -1);
        }
        let lo = (j + 1).saturating_sub(w);
        if j + 1 - lo < cfg.min_train {
            continue;
        }
        let row = argmax(scores);
        let train_sum = (lo..=j).map(|i| i64::from(at(p.col(ord[i]), row))).sum();
        let test = at(p.col(ord[j + 1]), row);
        on(&Step {
            j,
            lo,
            row,
            train_sum,
            test,
        });
    }
}

fn pctl<T: Copy>(sorted: &[T], pct: usize) -> T {
    sorted[(pct * (sorted.len() - 1) + 50) / 100]
}

/// The month lines: for each month, counts of variants above, below and at 0 and the extremes.
fn month_lines<P: Panel>(p: &P, months: usize) -> Vec<MonthLine> {
    (0..months)
        .map(|m| {
            let (mut pos, mut neg, mut zero) = (0u64, 0u64, 0u64);
            let (mut best, mut worst) = (i32::MIN, i32::MAX);
            for (row, c) in p.col(m).chunks_exact(4).enumerate() {
                let x = i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                let w = p.cells(row);
                match x.cmp(&0) {
                    std::cmp::Ordering::Greater => pos += w,
                    std::cmp::Ordering::Less => neg += w,
                    std::cmp::Ordering::Equal => zero += w,
                }
                best = best.max(x);
                worst = worst.min(x);
            }
            MonthLine {
                month: m,
                n: pos + neg + zero,
                pos,
                neg,
                zero,
                best,
                worst,
            }
        })
        .collect()
}

/// One fold of one null draw: the training sum and the test month of the chosen variant.
type NullRow = (i64, i32);
/// The folds of one null draw.
type DrawRows = Vec<NullRow>;

/// The null draws, spread over threads; draw `d` is the same whatever the thread count.
fn null_draws<P: Panel>(p: &P, cfg: &WfCfg, folds: usize) -> Vec<DrawRows> {
    let draws = cfg.null_draws as usize;
    let threads = cfg.threads.clamp(1, draws.max(1));
    let mut out: Vec<DrawRows> = vec![Vec::new(); draws];
    let parts: Vec<Vec<(usize, DrawRows)>> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut scores = vec![0i64; p.n()];
                    let mut mine = Vec::new();
                    for d in (t..draws).step_by(threads) {
                        let ord = perm(cfg.months, cfg.seed, d as u32);
                        let mut rows = Vec::with_capacity(folds);
                        walk(p, &ord, cfg, &mut scores, |st| {
                            rows.push((st.train_sum, st.test))
                        });
                        mine.push((d, rows));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    for part in parts {
        for (d, rows) in part {
            out[d] = rows;
        }
    }
    out
}

/// The walk-forward selection of the panel by `cfg`.
pub fn walk_forward<P: Panel>(p: &P, cfg: &WfCfg) -> Result<Report> {
    ensure!(p.n() > 0, "the panel has no variants");
    ensure!(
        cfg.months >= 2 && cfg.months <= p.months(),
        "months {} outside 2..={}",
        cfg.months,
        p.months()
    );
    ensure!(cfg.min_train >= 1, "min_train must be at least 1");
    if let Window::Rolling(w) = cfg.window {
        ensure!(
            w >= cfg.min_train,
            "rolling window {w} is shorter than min_train {}",
            cfg.min_train
        );
    }
    if cfg.months <= cfg.min_train {
        bail!(
            "{} months leave no fold after {} training months",
            cfg.months,
            cfg.min_train
        );
    }
    let ord: Vec<usize> = (0..cfg.months).collect();
    let mut scores = vec![0i64; p.n()];
    let n_trials = p.total_cells();
    let mut folds = Vec::new();
    walk(p, &ord, cfg, &mut scores, |st| {
        let test_col = p.col(st.j + 1);
        let above: u64 = test_col
            .chunks_exact(4)
            .enumerate()
            .filter(|(_, c)| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) > st.test)
            .map(|(row, _)| p.cells(row))
            .sum();
        folds.push(Fold {
            fold: folds.len() + 1,
            train_lo: st.lo,
            train_hi: st.j,
            test_month: st.j + 1,
            n_trials,
            trial: p.trial(st.row),
            cells: p.cells(st.row),
            train_sum: st.train_sum,
            test_net: st.test,
            test_above: above,
            null: None,
        });
    });
    if cfg.null_draws > 0 {
        let draws = null_draws(p, cfg, folds.len());
        for (i, f) in folds.iter_mut().enumerate() {
            let mut tr: Vec<i64> = draws.iter().map(|d| d[i].0).collect();
            let mut te: Vec<i32> = draws.iter().map(|d| d[i].1).collect();
            let train_ge = tr.iter().filter(|&&x| x >= f.train_sum).count() as u32;
            let test_ge = te.iter().filter(|&&x| x >= f.test_net).count() as u32;
            tr.sort_unstable();
            te.sort_unstable();
            f.null = Some(NullLine {
                draws: cfg.null_draws,
                train_lo5: pctl(&tr, 5),
                train_hi95: pctl(&tr, 95),
                train_ge,
                test_lo5: pctl(&te, 5),
                test_hi95: pctl(&te, 95),
                test_ge,
            });
        }
    }
    Ok(Report {
        n_trials,
        rows: p.n() as u64,
        cfg: cfg.clone(),
        folds,
        by_month: month_lines(p, cfg.months),
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// Printing: counts and sums, no mean / median / average word in a header.

/// A fixed-point value with `DECIMALS` decimals.
pub fn fmt_fx(v: i64) -> String {
    let a = v.unsigned_abs();
    let s = FX_SCALE as u64;
    format!(
        "{}{}.{:0w$}",
        if v < 0 { "-" } else { "" },
        a / s,
        a % s,
        w = DECIMALS
    )
}

/// Default month labels `b01`, `b02`, …
pub fn month_labels(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("b{i:02}")).collect()
}

pub const FOLD_HEAD: [&str; 11] = [
    "fold",
    "training months",
    "test month",
    "trials",
    "chosen trial",
    "training sum",
    "test net",
    "variants above it in the test month",
    "null best-of-N training sum 5th..95th",
    "draws with null training sum at or above",
    "draws with null test net at or above",
];

pub const MONTH_HEAD: [&str; 7] = [
    "month",
    "trials",
    "net above 0",
    "net below 0",
    "net at 0",
    "best net",
    "worst net",
];

fn table(head: &[&str], rows: &[Vec<String>]) -> String {
    let mut w: Vec<usize> = head.iter().map(|h| h.chars().count()).collect();
    for r in rows {
        for (i, c) in r.iter().enumerate() {
            w[i] = w[i].max(c.chars().count());
        }
    }
    let line = |cells: Vec<&str>| {
        let parts: Vec<String> = cells
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{c:>width$}", width = w[i]))
            .collect();
        format!("| {} |\n", parts.join(" | "))
    };
    let mut s = line(head.to_vec());
    for r in rows {
        s += &line(r.iter().map(String::as_str).collect());
    }
    s
}

/// The report as text. `labels` name the months (see [`month_labels`]); `unit` names the money unit of the fixed point.
pub fn render(r: &Report, labels: &[String], unit: &str) -> String {
    let lab = |m: usize| {
        labels
            .get(m)
            .cloned()
            .unwrap_or_else(|| format!("b{:02}", m + 1))
    };
    let win = match r.cfg.window {
        Window::Expanding => "expanding (months 1..k)".to_string(),
        Window::Rolling(w) => format!("rolling, last {w} months"),
    };
    let mut s = format!(
        "walk-forward selection: {} trials in {} records, rule: {}, window: {}, first fold after {} training months, money in {}\n",
        r.n_trials,
        r.rows,
        r.cfg.rule.name(),
        win,
        r.cfg.min_train,
        unit
    );
    let rows: Vec<Vec<String>> = r
        .folds
        .iter()
        .map(|f| {
            let nl = |g: &dyn Fn(&NullLine) -> String| {
                f.null.as_ref().map_or("not counted".to_string(), g)
            };
            vec![
                f.fold.to_string(),
                format!("{}..{}", lab(f.train_lo), lab(f.train_hi)),
                lab(f.test_month),
                f.n_trials.to_string(),
                if f.cells > 1 {
                    format!("{} (x{})", f.trial, f.cells)
                } else {
                    f.trial.to_string()
                },
                fmt_fx(f.train_sum),
                fmt_fx(i64::from(f.test_net)),
                format!("{} of {}", f.test_above, f.n_trials),
                nl(&|n| format!("{}..{}", fmt_fx(n.train_lo5), fmt_fx(n.train_hi95))),
                nl(&|n| format!("{} of {}", n.train_ge, n.draws)),
                nl(&|n| {
                    format!(
                        "{} of {} (null {}..{})",
                        n.test_ge,
                        n.draws,
                        fmt_fx(i64::from(n.test_lo5)),
                        fmt_fx(i64::from(n.test_hi95))
                    )
                }),
            ]
        })
        .collect();
    s += &table(&FOLD_HEAD, &rows);
    let (n, pos, neg, zero, sum) = r.oos_counts();
    s += &format!(
        "test months read: {n}; above 0: {pos}; below 0: {neg}; at 0: {zero}; sum of the test months: {}\n",
        fmt_fx(sum)
    );
    if r.cfg.null_draws > 0 {
        s += &format!(
            "null (модель): months of the panel in a random order, {} draws, seed {}, same trials, same rule and window size\n",
            r.cfg.null_draws, r.cfg.seed
        );
    } else {
        s += "null: not counted (0 draws)\n";
    }
    let mrows: Vec<Vec<String>> = r
        .by_month
        .iter()
        .map(|m| {
            vec![
                lab(m.month),
                m.n.to_string(),
                m.pos.to_string(),
                m.neg.to_string(),
                m.zero.to_string(),
                fmt_fx(i64::from(m.best)),
                fmt_fx(i64::from(m.worst)),
            ]
        })
        .collect();
    s += &table(&MONTH_HEAD, &mrows);
    s
}
