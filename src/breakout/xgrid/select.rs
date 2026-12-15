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

    /// From parts: the tag of each row, the variants it stands for and its month nets (the join of `xselect`).
    pub fn from_parts(
        trials: Vec<u64>,
        cells: Vec<u64>,
        nets: &[[i32; super::out::NM]],
    ) -> MemPanel {
        let cols = (0..super::out::NM)
            .map(|m| {
                nets.iter()
                    .flat_map(|r| r.get(m).copied().unwrap_or(0).to_le_bytes())
                    .collect()
            })
            .collect();
        MemPanel {
            n: nets.len(),
            cols,
            trials,
            cells,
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
    /// TK-1111: the largest worst training month first (owner 28.09: «not minus in each month»), then the largest sum.
    WorstThenTotal,
    /// TK-1111: the most months at or above 0, then the largest worst month, then the largest sum.
    UpWorstTotal,
}

impl Rule {
    fn name(self) -> &'static str {
        match self {
            Rule::Total => "largest sum of the training months",
            Rule::MonthsUpThenTotal => "most training months at or above 0, then the largest sum",
            Rule::WorstThenTotal => "largest worst training month, then the largest sum",
            Rule::UpWorstTotal => {
                "most training months at or above 0, then the largest worst month, then the largest sum"
            }
        }
    }

    /// The score is a sum over the months of the window (so a step adds and drops one month). The two TK-1111 rules
    /// read the whole window of every record and are computed again at each fold.
    fn additive(self) -> bool {
        matches!(self, Rule::Total | Rule::MonthsUpThenTotal)
    }
}

pub(super) const UP: i64 = 1 << 40;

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
    /// Row of the base cell in the panel (the record whose box holds the base variant). With it every fold also reads
    /// the pick against the base in the SAME month, and the null is scored on that difference (TK-1110, the month
    /// effect common to all variants is not a choice); `None` — no difference lines, the absolute-month null only.
    pub base_row: Option<usize>,
    /// The months are walked backwards: the training window starts at the last month and the test month steps back
    /// (RULEBOOK §3, «both ways»). Folds name the real month indices.
    pub reverse: bool,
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
            base_row: None,
            reverse: false,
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
    /// Draws whose null out-of-sample month is at or above the observed one. SIDE ROW (the old null): it compares the
    /// pick's absolute net with its net in another, random calendar month, so a strong month of the whole grid passes.
    pub test_ge: u32,
    /// Draws whose chosen variant has at most as many variants strictly above it in its drawn month as the real pick
    /// has in the real test month (the within-month rank, free of the month effect).
    pub rank_le: u32,
    /// The null on the difference to the base in the same month (only with `WfCfg::base_row`).
    pub delta: Option<DeltaNull>,
}

/// The null of the difference «pick − base cell, same month».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeltaNull {
    /// 5th and 95th of the null difference (nearest rank over the draws).
    pub lo5: i32,
    pub hi95: i32,
    /// Draws whose null difference is at or above the observed one.
    pub ge: u32,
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
    /// Records tied at the best training score (the pick is the first of them in panel order).
    pub ties: u64,
    /// The best single training month of the pick (its share of `train_sum` says how much one month carries).
    pub train_best: i32,
    /// The base cell's net in the test month and the difference pick − base (only with `WfCfg::base_row`).
    pub base_test: Option<i32>,
    pub delta: Option<i32>,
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
    /// Null draws that meet the core of the lead row (see [`lead_core`]); `None` without a base row or without draws.
    pub null_leads: Option<NullLeads>,
}

/// Bars of the lead row of TK-1110 (written for 11 test folds): folds with a difference above 0 (ties apart).
pub const LEAD_POS_MIN: usize = 6;
/// Months below 0 among the picks, at most (the base has 1 on the same months, base + 1).
pub const LEAD_BELOW_MAX: usize = 2;
/// Folds at or above the null's 90th, at least.
pub const LEAD_NULL_FOLDS: usize = 4;

/// The part of the lead row a null draw can be scored on: the sum of the differences above 0, also without the best
/// fold, at least [`LEAD_POS_MIN`] folds strictly above 0, at most [`LEAD_BELOW_MAX`] test months below 0. The null
/// clause itself and the trade-level clause (the 10 best changed trades, stage 2) are not part of it.
pub fn lead_core(deltas: &[i32], tests: &[i32]) -> bool {
    if deltas.is_empty() || deltas.len() != tests.len() {
        return false;
    }
    let sum: i64 = deltas.iter().map(|&d| i64::from(d)).sum();
    let best = deltas.iter().copied().max().map_or(0, i64::from);
    sum > 0
        && sum - best > 0
        && deltas.iter().filter(|&&d| d > 0).count() >= LEAD_POS_MIN
        && tests.iter().filter(|&&x| x < 0).count() <= LEAD_BELOW_MAX
}

/// Null draws (shuffled month orders) that meet [`lead_core`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NullLeads {
    pub draws: u32,
    pub hits: u32,
}

impl Report {
    /// Test months below 0 among the picks.
    pub fn months_below_zero(&self) -> usize {
        self.folds.iter().filter(|f| f.test_net < 0).count()
    }

    /// The core of the lead row on the real picks (`None` without a base row).
    pub fn lead_core(&self) -> Option<bool> {
        let ds: Vec<i32> = self.folds.iter().filter_map(|f| f.delta).collect();
        if ds.len() != self.folds.len() {
            return None;
        }
        let ts: Vec<i32> = self.folds.iter().map(|f| f.test_net).collect();
        Some(lead_core(&ds, &ts))
    }

    /// The lead row without its trade-level clause: the core and the null clause (at least [`LEAD_NULL_FOLDS`] folds
    /// at or above the null's 90th, `ge` at most 20 of 200). `None` without a base row or without a null.
    pub fn lead_row_without_trades(&self) -> Option<bool> {
        let core = self.lead_core()?;
        let hits = self.delta_counts(10)?.null_hits?;
        Some(core && hits >= LEAD_NULL_FOLDS)
    }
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

    /// The differences to the base in the same month, in counts: folds above 0 (only these count as a success),
    /// at 0 (ties with the base, printed apart), below 0, the sum, the sum without the best fold, and the folds whose
    /// difference is at or above the 90th of its null (`null_pct` = 10: at most a tenth of the draws reach it).
    /// `None` without `WfCfg::base_row`.
    pub fn delta_counts(&self, null_pct: u32) -> Option<DeltaCounts> {
        let ds: Vec<i32> = self.folds.iter().filter_map(|f| f.delta).collect();
        if ds.is_empty() || ds.len() != self.folds.len() {
            return None;
        }
        let sum: i64 = ds.iter().map(|&d| i64::from(d)).sum();
        let best = ds.iter().copied().max().map_or(0, i64::from);
        let hits = self
            .folds
            .iter()
            .filter(|f| {
                f.null
                    .as_ref()
                    .and_then(|n| n.delta.as_ref().map(|d| (n.draws, d.ge)))
                    .is_some_and(|(draws, ge)| {
                        u64::from(ge) * 100 <= u64::from(null_pct) * u64::from(draws)
                    })
            })
            .count();
        Some(DeltaCounts {
            folds: ds.len(),
            pos: ds.iter().filter(|&&d| d > 0).count(),
            zero: ds.iter().filter(|&&d| d == 0).count(),
            neg: ds.iter().filter(|&&d| d < 0).count(),
            sum,
            sum_without_best: sum - best,
            null_hits: if self.cfg.null_draws > 0 {
                Some(hits)
            } else {
                None
            },
        })
    }
}

/// Counts of the fold differences «pick − base, same month» (see [`Report::delta_counts`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeltaCounts {
    pub folds: usize,
    pub pos: usize,
    pub zero: usize,
    pub neg: usize,
    pub sum: i64,
    pub sum_without_best: i64,
    pub null_hits: Option<usize>,
}

pub(super) fn splitmix(x: &mut u64) -> u64 {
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
        // not additive: `window_scores` computes them from the whole window
        Rule::WorstThenTotal | Rule::UpWorstTotal => {}
    }
}

/// Weight of the worst month in the composite score of the TK-1111 rules (the sum stays below 2^29 fixed-point units,
/// i.e. 54 000 % of the deposit) and of the count of months at or above 0 (at most 16).
pub(super) const WORST_W: i64 = 1 << 30;
pub(super) const UPCNT_W: i64 = 1 << 52;

/// Scores of the non-additive rules over the window `ord[lo..=hi]`, one pass per month column.
fn window_scores<P: Panel>(
    p: &P,
    ord: &[usize],
    lo: usize,
    hi: usize,
    rule: Rule,
    scores: &mut [i64],
) {
    let n = scores.len();
    let mut sum = vec![0i64; n];
    let mut worst = vec![i64::MAX; n];
    let mut up = vec![0i64; n];
    for &m in ord.get(lo..=hi).unwrap_or(&[]) {
        for (r, c) in p.col(m).chunks_exact(4).enumerate() {
            let x = i64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            sum[r] += x;
            worst[r] = worst[r].min(x);
            up[r] += i64::from(x >= 0);
        }
    }
    for (r, s) in scores.iter_mut().enumerate() {
        *s = match rule {
            Rule::WorstThenTotal => worst[r] * WORST_W + sum[r],
            Rule::UpWorstTotal => up[r] * UPCNT_W + worst[r] * WORST_W + sum[r],
            _ => sum[r],
        };
    }
}

/// The first row with the largest score.
fn argmax(scores: &[i64]) -> usize {
    let mx = scores.iter().copied().max().unwrap_or(0);
    scores.iter().position(|&x| x == mx).unwrap_or(0)
}

struct Step<'a> {
    j: usize,
    lo: usize,
    row: usize,
    train_sum: i64,
    /// The best single month of the pick inside the training window.
    train_best: i32,
    /// The month column read as the test month (`ord[j + 1]`).
    month: usize,
    test: i32,
    /// The scores of the training window (the pick is the first row of the largest).
    scores: &'a [i64],
}

/// Walks the months in the order `ord`: at position j the window ends at j, the month at j+1 is read.
fn walk<P: Panel, F: FnMut(&Step<'_>)>(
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
    let additive = cfg.rule.additive();
    for j in 0..ord.len().saturating_sub(1) {
        if additive {
            accumulate(scores, p.col(ord[j]), cfg.rule, 1);
            if j >= w {
                accumulate(scores, p.col(ord[j - w]), cfg.rule, -1);
            }
        }
        let lo = (j + 1).saturating_sub(w);
        if j + 1 - lo < cfg.min_train {
            continue;
        }
        if !additive {
            window_scores(p, ord, lo, j, cfg.rule, scores);
        }
        let row = argmax(scores);
        let (train_sum, train_best) = (lo..=j).fold((0i64, i32::MIN), |(s, b), i| {
            let x = at(p.col(ord[i]), row);
            (s + i64::from(x), b.max(x))
        });
        let month = ord[j + 1];
        let test = at(p.col(month), row);
        on(&Step {
            j,
            lo,
            row,
            train_sum,
            train_best,
            month,
            test,
            scores,
        });
    }
}

pub(super) fn pctl<T: Copy>(sorted: &[T], pct: usize) -> T {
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

/// One fold of one null draw: the training sum, the test month of the chosen variant, its difference to the base cell in
/// that drawn month (0 without a base row) and the variants (cells) strictly above it in that month.
type NullRow = (i64, i32, i32, u64);
/// The folds of one null draw.
type DrawRows = Vec<NullRow>;

/// Variants (cells) strictly above `test` in month column `month`.
fn above_cells<P: Panel>(p: &P, month: usize, test: i32) -> u64 {
    p.col(month)
        .chunks_exact(4)
        .enumerate()
        .filter(|(_, c)| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) > test)
        .map(|(row, _)| p.cells(row))
        .sum()
}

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
                            let delta =
                                cfg.base_row.map_or(0, |b| st.test - at(p.col(st.month), b));
                            rows.push((
                                st.train_sum,
                                st.test,
                                delta,
                                above_cells(p, st.month, st.test),
                            ));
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

/// Variants (cells) strictly above `test` and equal to it in month column `month` (the pick's own cells are among the equal ones).
pub fn rank_counts<P: Panel>(p: &P, month: usize, test: i32) -> (u64, u64) {
    let (mut above, mut equal) = (0u64, 0u64);
    for (row, c) in p.col(month).chunks_exact(4).enumerate() {
        let x = i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        if x > test {
            above += p.cells(row);
        } else if x == test {
            equal += p.cells(row);
        }
    }
    (above, equal)
}

/// A panel read with the sign of some months turned around the base row: x becomes 2·base − x in those months, so the
/// difference of every record to the base cell changes sign there and the base cell itself stays (TK-1111).
struct FlipPanel<'a, P: Panel> {
    inner: &'a P,
    neg: Vec<bool>,
    cols: Vec<Vec<u8>>,
}

impl<'a, P: Panel> FlipPanel<'a, P> {
    fn new(inner: &'a P) -> Self {
        FlipPanel {
            inner,
            neg: vec![false; inner.months()],
            cols: vec![Vec::new(); inner.months()],
        }
    }

    fn set(&mut self, signs: &[bool], base: usize) {
        for (m, &flip) in signs.iter().enumerate().take(self.neg.len()) {
            self.neg[m] = flip;
            if !flip {
                continue;
            }
            let src = self.inner.col(m);
            let b = i64::from(at(src, base));
            let dst = &mut self.cols[m];
            dst.clear();
            dst.reserve(src.len());
            for c in src.chunks_exact(4) {
                let x = i64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                let y = (2 * b - x).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
                dst.extend_from_slice(&(y as i32).to_le_bytes());
            }
        }
    }
}

impl<P: Panel> Panel for FlipPanel<'_, P> {
    fn n(&self) -> usize {
        self.inner.n()
    }
    fn months(&self) -> usize {
        self.inner.months()
    }
    fn col(&self, m: usize) -> &[u8] {
        if self.neg[m] {
            &self.cols[m]
        } else {
            self.inner.col(m)
        }
    }
    fn trial(&self, row: usize) -> u64 {
        self.inner.trial(row)
    }
    fn cells(&self, row: usize) -> u64 {
        self.inner.cells(row)
    }
}

/// The differences «pick − base cell, same month» of the folds of one walk.
fn fold_deltas<P: Panel>(p: &P, cfg: &WfCfg, base: usize, scores: &mut [i64]) -> Vec<i32> {
    let mut ord: Vec<usize> = (0..cfg.months).collect();
    if cfg.reverse {
        ord.reverse();
    }
    let mut ds = Vec::new();
    walk(p, &ord, cfg, scores, |st| {
        ds.push(st.test - at(p.col(st.month), base));
    });
    ds
}

/// TK-1111: the sign-flip null WITH re-selection. Under «no variant differs from the base cell» the difference of a
/// variant to the base in a month is as likely above as below 0, and the months carry one sign each for all variants
/// (the dependence between variants stays). Per draw every month's differences are multiplied by one common random sign,
/// the same rule picks on the training months of the flipped panel and the fold differences are read in the test months:
/// the selection on noise of the same N and the same correlation between variants. The statistic is the sum of the
/// fold differences and the number of folds above 0; the draw is seeded and numbered, so the thread count changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlipNull {
    pub draws: u32,
    pub folds: usize,
    /// The real sum of the fold differences (fixed point) and the folds above 0.
    pub real_sum: i64,
    pub real_pos: usize,
    /// Draws whose sum is at or above the real one; draws whose folds above 0 are at or above the real count.
    pub ge_sum: u32,
    pub ge_pos: u32,
    /// 5th and 95th of the draws' sums.
    pub lo5: i64,
    pub hi95: i64,
}

/// The null of [`FlipNull`] for the walk `cfg` of `p` against the base row `base` (`cfg.null_draws` is not used).
pub fn flip_null<P: Panel>(p: &P, cfg: &WfCfg, base: usize, draws: u32) -> Result<FlipNull> {
    ensure!(
        base < p.n(),
        "base row {base} outside the panel of {} records",
        p.n()
    );
    ensure!(
        cfg.months >= 2 && cfg.months <= p.months() && cfg.months > cfg.min_train,
        "months {} leave no fold (panel {}, min_train {})",
        cfg.months,
        p.months(),
        cfg.min_train
    );
    let mut scores = vec![0i64; p.n()];
    let real = fold_deltas(p, cfg, base, &mut scores);
    ensure!(!real.is_empty(), "the walk has no fold");
    let real_sum: i64 = real.iter().map(|&d| i64::from(d)).sum();
    let real_pos = real.iter().filter(|&&d| d > 0).count();
    let threads = cfg.threads.clamp(1, (draws as usize).max(1));
    let parts: Vec<Vec<(usize, i64, usize)>> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut scores = vec![0i64; p.n()];
                    let mut fp = FlipPanel::new(p);
                    let mut mine = Vec::new();
                    for d in (t..draws as usize).step_by(threads) {
                        let mut st = cfg.seed ^ (d as u64).wrapping_mul(0xA24B_AED4_963E_E407);
                        let signs: Vec<bool> = (0..p.months())
                            .map(|_| splitmix(&mut st) & 1 == 1)
                            .collect();
                        fp.set(&signs, base);
                        let ds = fold_deltas(&fp, cfg, base, &mut scores);
                        mine.push((
                            d,
                            ds.iter().map(|&x| i64::from(x)).sum::<i64>(),
                            ds.iter().filter(|&&x| x > 0).count(),
                        ));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut all: Vec<(usize, i64, usize)> = parts.into_iter().flatten().collect();
    all.sort_unstable_by_key(|r| r.0);
    let mut sums: Vec<i64> = all.iter().map(|r| r.1).collect();
    let ge_sum = sums.iter().filter(|&&x| x >= real_sum).count() as u32;
    let ge_pos = all.iter().filter(|r| r.2 >= real_pos).count() as u32;
    sums.sort_unstable();
    let (lo5, hi95) = if sums.is_empty() {
        (0, 0)
    } else {
        (pctl(&sums, 5), pctl(&sums, 95))
    };
    Ok(FlipNull {
        draws,
        folds: real.len(),
        real_sum,
        real_pos,
        ge_sum,
        ge_pos,
        lo5,
        hi95,
    })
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
    if let Some(b) = cfg.base_row {
        ensure!(
            b < p.n(),
            "base row {b} outside the panel of {} records",
            p.n()
        );
    }
    let mut ord: Vec<usize> = (0..cfg.months).collect();
    if cfg.reverse {
        ord.reverse();
    }
    let mut scores = vec![0i64; p.n()];
    let n_trials = p.total_cells();
    let mut folds = Vec::new();
    walk(p, &ord, cfg, &mut scores, |st| {
        let mx = st.scores[st.row];
        let (a, b) = (ord[st.lo], ord[st.j]);
        let base_test = cfg.base_row.map(|r| at(p.col(st.month), r));
        folds.push(Fold {
            fold: folds.len() + 1,
            train_lo: a.min(b),
            train_hi: a.max(b),
            test_month: st.month,
            n_trials,
            trial: p.trial(st.row),
            cells: p.cells(st.row),
            train_sum: st.train_sum,
            test_net: st.test,
            test_above: above_cells(p, st.month, st.test),
            ties: st.scores.iter().filter(|&&x| x == mx).count() as u64,
            train_best: st.train_best,
            base_test,
            delta: base_test.map(|x| st.test - x),
            null: None,
        });
    });
    let mut null_leads = None;
    if cfg.null_draws > 0 {
        let draws = null_draws(p, cfg, folds.len());
        if cfg.base_row.is_some() {
            let hits = draws
                .iter()
                .filter(|d| {
                    let ds: Vec<i32> = d.iter().map(|r| r.2).collect();
                    let ts: Vec<i32> = d.iter().map(|r| r.1).collect();
                    lead_core(&ds, &ts)
                })
                .count() as u32;
            null_leads = Some(NullLeads {
                draws: cfg.null_draws,
                hits,
            });
        }
        for (i, f) in folds.iter_mut().enumerate() {
            let mut tr: Vec<i64> = draws.iter().map(|d| d[i].0).collect();
            let mut te: Vec<i32> = draws.iter().map(|d| d[i].1).collect();
            let mut de: Vec<i32> = draws.iter().map(|d| d[i].2).collect();
            let train_ge = tr.iter().filter(|&&x| x >= f.train_sum).count() as u32;
            let test_ge = te.iter().filter(|&&x| x >= f.test_net).count() as u32;
            let rank_le = draws.iter().filter(|d| d[i].3 <= f.test_above).count() as u32;
            let delta = f.delta.map(|obs| {
                let ge = de.iter().filter(|&&x| x >= obs).count() as u32;
                de.sort_unstable();
                DeltaNull {
                    lo5: pctl(&de, 5),
                    hi95: pctl(&de, 95),
                    ge,
                }
            });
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
                rank_le,
                delta,
            });
        }
    }
    Ok(Report {
        n_trials,
        rows: p.n() as u64,
        cfg: cfg.clone(),
        folds,
        by_month: month_lines(p, cfg.months),
        null_leads,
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
    "draws with null test net at or above (side row: absolute net, other month)",
];

/// The table of the differences to the base in the same month (printed with `WfCfg::base_row`).
pub const DELTA_HEAD: [&str; 9] = [
    "fold",
    "test month",
    "base net in the test month",
    "pick minus base",
    "records tied at the best training score",
    "best training month of the pick",
    "null pick minus base, same month, 5th..95th",
    "draws with null difference at or above",
    "draws with a within-month rank at or above",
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
        "walk-forward selection{}: {} trials in {} records, rule: {}, window: {}, first fold after {} training months, money in {}\n",
        if r.cfg.reverse {
            " (REVERSED: training from the last month back, side row)"
        } else {
            ""
        },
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
    if r.cfg.base_row.is_some() {
        let drows: Vec<Vec<String>> = r
            .folds
            .iter()
            .map(|f| {
                let dn = f
                    .null
                    .as_ref()
                    .and_then(|n| n.delta.as_ref().map(|d| (n, d)));
                vec![
                    f.fold.to_string(),
                    lab(f.test_month),
                    f.base_test
                        .map_or("not counted".to_string(), |x| fmt_fx(i64::from(x))),
                    f.delta
                        .map_or("not counted".to_string(), |x| fmt_fx(i64::from(x))),
                    f.ties.to_string(),
                    fmt_fx(i64::from(f.train_best)),
                    dn.map_or("not counted".to_string(), |(_, d)| {
                        format!(
                            "{}..{}",
                            fmt_fx(i64::from(d.lo5)),
                            fmt_fx(i64::from(d.hi95))
                        )
                    }),
                    dn.map_or("not counted".to_string(), |(n, d)| {
                        format!("{} of {}", d.ge, n.draws)
                    }),
                    dn.map_or("not counted".to_string(), |(n, _)| {
                        format!("{} of {}", n.rank_le, n.draws)
                    }),
                ]
            })
            .collect();
        s += &table(&DELTA_HEAD, &drows);
        if let Some(c) = r.delta_counts(10) {
            s += &format!(
                "pick minus base in the same month: folds above 0: {}; at 0 (ties with the base, apart): {}; below 0: {}; sum: {}; sum without the best fold: {}; folds at or above the null's 90th: {}\n",
                c.pos,
                c.zero,
                c.neg,
                fmt_fx(c.sum),
                fmt_fx(c.sum_without_best),
                c.null_hits.map_or("not counted".to_string(), |h| h.to_string())
            );
            let flag = |b: Option<bool>| match b {
                Some(true) => "yes",
                Some(false) => "no",
                None => "not counted",
            };
            s += &format!(
                "lead row without the trade-level clause: core (sum above 0, also without the best fold, folds above 0 at least {LEAD_POS_MIN}, test months below 0 at most {LEAD_BELOW_MAX}): {}; with the null clause (at least {LEAD_NULL_FOLDS} folds at or above the null's 90th): {}; test months below 0: {}; flag, not minus in each month (owner 28.09): {}; null draws meeting the same core: {}\n",
                flag(r.lead_core()),
                flag(r.lead_row_without_trades()),
                r.months_below_zero(),
                if r.months_below_zero() == 0 { "yes" } else { "no" },
                r.null_leads.as_ref().map_or("not counted".to_string(), |n| format!(
                    "{} of {}",
                    n.hits, n.draws
                ))
            );
        }
    }
    let (n, pos, neg, zero, sum) = r.oos_counts();
    s += &format!(
        "test months read: {n}; above 0: {pos}; below 0: {neg}; at 0: {zero}; sum of the test months: {}\n",
        fmt_fx(sum)
    );
    if r.cfg.null_draws > 0 {
        s += &format!(
            "null (модель): months of the panel in a random order, {} draws, seed {}, same trials, same rule and window size; the headline null scores pick minus base in the drawn month, the absolute-month column is a side row\n",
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
