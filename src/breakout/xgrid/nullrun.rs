//! TK-1112 part D: the null of a sweep, built into `breakout xgrid`, and the count of distinct result vectors of the ledger.
//!
//! The evaluator hands every finished box (`walk::VarOut`: the first variant, the variants it stands for, the 17 month nets, the
//! counts and sums) to a [`Collector`] of its thread. The collector
//!  - counts the distinct result vectors (a 64-bit hash of the record as the dump holds it, without the id and the variants it
//!    stands for: [`result_hash`]; the count is exact up to a 64-bit collision, 1 in 3 000 sweeps of 10^8 vectors);
//!  - keeps the per-month panel of the sweep in memory, the 16 selection months of every box as fixed point `i32` (the 17th
//!    bucket, the read days, is not part of a selection), equal rows merged: [`Rows`] (the first variant, the variants they stand for).
//!
//! The null then redraws from that panel, the sign flip with re-selection of `select::flip_null` (TK-1111): under «no variant
//! differs from the base cell» the difference of a variant to the base in a month is as likely above as below 0, and the
//! months carry one sign each for all variants (the dependence between the variants stays). A draw multiplies the differences
//! of every month by one common random sign (`x → 2·base − x`, clamped to `i32` as `FlipPanel` does), reads the pick of each
//! procedure on the flipped panel and scores it on the difference to the base cell in the same drawn month. Per draw ONE pass
//! over the rows (no flipped copy of the panel, every fold of every reading from the running sums of the row), the draws spread
//! over threads, draw `d` is the same whatever the thread count (the seeded stream of `flip_null`). Two things are read:
//!  - the walk-forward picks of the four registered procedures (the rule × the walk direction), scored exactly as
//!    `flip_null` scores them: the result equals `flip_null` on the panel of all boxes to the last bit (`nullrun_tests.rs`);
//!  - the best row of the whole window under the sweep's `--rank`: the place of the sweep's best row among the best rows of
//!    the draws (the critic's record `tk1108-turbo-critic-plugin-2026-12-15.md` §4).
//!
//! The base cell is the last row of the panel (as in `xselect`: one variant, a candidate like the others); the flip is
//! centred on it. The null is a model («модель»): it says what best-of-N gives on noise of the same N and the same
//! dependence between variants; it orders what to develop first and cuts nothing.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

use anyhow::{ensure, Result};

use super::eval::Rank;
use super::out::{fx64, FX_SCALE, NM};
use super::select::{pctl, splitmix, FlipNull, Rule, UP};
use super::walk::VarOut;

#[cfg(test)]
#[path = "nullrun_tests.rs"]
mod nullrun_tests;

/// Months of a row: the 16 buckets of the selection (`WfCfg::new(16)` of `xselect`); the 17th bucket is left out.
pub const MONTHS: usize = 16;
const _: () = assert!(MONTHS < NM);
/// Folds at most (16 months leave at most 15 test months).
const MAXF: usize = 16;

/// The 16 selection months of a box, fixed point (the dump's precision).
pub type Row = [i32; MONTHS];

#[inline]
fn mum(a: u64, b: u64) -> u64 {
    let m = u128::from(a) * u128::from(b);
    (m as u64) ^ ((m >> 64) as u64)
}

const K0: u64 = 0xA076_1D64_78BD_642F;
const K1: u64 = 0xE703_7ED1_A0B4_28DB;

/// A multiply-fold hasher for keys that are already numbers (rows of nets, hashes): no DoS concern, a few ns a key.
#[derive(Default, Clone, Copy)]
pub struct Fold(u64);

impl Hasher for Fold {
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut w = [0u8; 8];
            w[..c.len()].copy_from_slice(c);
            self.0 = mum(self.0 ^ K0 ^ u64::from_le_bytes(w), K1);
        }
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = mum(self.0 ^ K0 ^ x, K1);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

type FoldBuild = BuildHasherDefault<Fold>;

/// A month net of the walk (`f64`) as the panel of `xselect` reads it from the dump: `f32` in the file, then fixed point.
#[inline]
pub fn dump_net(x: f64) -> i32 {
    i32::try_from(fx64(f64::from(x as f32))).unwrap_or(i32::MAX)
}

/// The 64-bit hash of a result vector: the 17 month nets, the three counts, the three sums and the unresolved lots, as the
/// dump holds them (`f32` bits for the money), without the id and the variants the box stands for.
pub fn result_hash(v: &VarOut) -> u64 {
    let mut h = 0x243F_6A88_85A3_08D3u64;
    let mut put = |w: u64| h = mum(h ^ K0 ^ w, K1);
    let f = |x: f64| u64::from((x as f32).to_bits());
    for c in v.net.chunks(2) {
        put(f(c[0]) | (c.get(1).map_or(0, |&x| f(x)) << 32));
    }
    put(u64::from(v.n[0]) | (u64::from(v.n[1]) << 32));
    put(u64::from(v.n[2]) | (u64::from(v.unres) << 32));
    put(f(v.sum[0]) | (f(v.sum[1]) << 32));
    put(f(v.sum[2]));
    h
}

/// Equal rows merged: row → (the smallest first variant, the variants the boxes stand for).
type RowMap = HashMap<Row, (u64, u64), FoldBuild>;

/// The panel of a sweep, rows in the order of their first variant (the order of `xselect`: ties of a selection go to the first).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rows {
    pub nets: Vec<Row>,
    /// The first variant of each row (the smallest id of the boxes with these nets).
    pub id: Vec<u64>,
    /// The variants each row stands for.
    pub cells: Vec<u64>,
}

/// The memory budget of a run, shared by its threads: new rows and new hashes (a row or a hash two threads saw counts twice).
#[derive(Default)]
pub struct Budget {
    rows: AtomicU64,
    hashes: AtomicU64,
}

/// What one thread (and then the run) knows of the boxes it saw.
pub struct Collector {
    /// `None`: the distinct result vectors are not counted (the null asks for the rows only).
    seen: Option<HashSet<u64, FoldBuild>>,
    rows: Option<RowMap>,
    /// The budget: past `rows_cap` new rows the rows are dropped, past `hash_cap` new hashes the count of distinct vectors is dropped («не посчитано»); nothing else of the run changes.
    budget: Arc<Budget>,
    rows_cap: u64,
    hash_cap: u64,
    pub records: u64,
    pub cells: u64,
}

/// The result of a collection.
pub struct Collected {
    /// Distinct result vectors (exact up to a 64-bit collision); `None` when they were not asked for or went past the budget.
    pub distinct: Option<u64>,
    /// Boxes seen and the variants they stand for.
    pub records: u64,
    pub cells: u64,
    /// `None` when the rows were not kept (not asked) or went past the cap.
    pub rows: Option<Rows>,
    pub overflow: bool,
}

impl Collector {
    /// `hashes`: count the distinct result vectors, at most that many hashes; `rows`: keep the panel (the null is on), at most that many rows; `budget`: shared by the threads of a run.
    pub fn new(hashes: Option<u64>, rows: Option<u64>, budget: Arc<Budget>) -> Collector {
        Collector {
            seen: hashes.map(|_| HashSet::default()),
            rows: rows.map(|_| RowMap::default()),
            budget,
            rows_cap: rows.unwrap_or(0),
            hash_cap: hashes.unwrap_or(0),
            records: 0,
            cells: 0,
        }
    }

    /// One finished box.
    pub fn push(&mut self, v: &VarOut) {
        self.records += 1;
        self.cells += v.cells;
        if let Some(seen) = self.seen.as_mut() {
            if seen.insert(result_hash(v))
                && self.budget.hashes.fetch_add(1, Relaxed) >= self.hash_cap
            {
                self.seen = None;
            }
        }
        if self.rows.is_some() {
            let mut r = [0i32; MONTHS];
            for (d, &x) in r.iter_mut().zip(&v.net) {
                *d = dump_net(x);
            }
            self.push_row(v.id, v.cells, r);
        }
    }

    fn push_row(&mut self, id: u64, cells: u64, r: Row) {
        let Some(m) = self.rows.as_mut() else { return };
        match m.entry(r) {
            Entry::Occupied(mut e) => {
                let (i, c) = e.get_mut();
                *i = (*i).min(id);
                *c += cells;
            }
            Entry::Vacant(e) => {
                e.insert((id, cells));
                if self.budget.rows.fetch_add(1, Relaxed) >= self.rows_cap {
                    self.rows = None;
                }
            }
        }
    }

    /// The other thread's boxes into this one (what the union holds does not depend on the order of merging).
    pub fn merge(&mut self, o: Collector) {
        self.records += o.records;
        self.cells += o.cells;
        match (self.seen.as_mut(), o.seen) {
            (Some(mine), Some(theirs)) => mine.extend(theirs),
            _ => self.seen = None,
        }
        match (self.rows.is_some(), o.rows) {
            (true, Some(m)) => {
                // the rows were counted against the budget where they were first seen: no second count here
                if let Some(mine) = self.rows.as_mut() {
                    for (r, (id, c)) in m {
                        let e = mine.entry(r).or_insert((id, 0));
                        e.0 = e.0.min(id);
                        e.1 += c;
                    }
                }
            }
            _ => self.rows = None,
        }
    }

    pub fn finish(self, wanted: bool) -> Collected {
        let rows = self.rows.map(|m| {
            let mut v: Vec<(Row, (u64, u64))> = m.into_iter().collect();
            v.sort_unstable_by_key(|x| x.1 .0);
            Rows {
                nets: v.iter().map(|x| x.0).collect(),
                id: v.iter().map(|x| x.1 .0).collect(),
                cells: v.iter().map(|x| x.1 .1).collect(),
            }
        });
        Collected {
            distinct: self.seen.map(|s| s.len() as u64),
            records: self.records,
            cells: self.cells,
            overflow: wanted && rows.is_none(),
            rows,
        }
    }
}

/// Rows from the boxes of stored dumps (tag, variants, nets) in the order given; equal rows merged, the first stays.
pub fn rows_of_boxes(boxes: impl IntoIterator<Item = (u64, u64, Row)>) -> Rows {
    let mut m = RowMap::default();
    for (id, cells, r) in boxes {
        let e = m.entry(r).or_insert((id, 0));
        e.0 = e.0.min(id);
        e.1 += cells;
    }
    let mut v: Vec<(Row, (u64, u64))> = m.into_iter().collect();
    v.sort_unstable_by_key(|x| x.1 .0);
    Rows {
        nets: v.iter().map(|x| x.0).collect(),
        id: v.iter().map(|x| x.1 .0).collect(),
        cells: v.iter().map(|x| x.1 .1).collect(),
    }
}

/// One walk-forward procedure of the null: the selection rule and the direction of the walk (expanding window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub rule: Rule,
    pub reverse: bool,
}

impl Reading {
    pub fn name(&self) -> String {
        format!(
            "{}-{}",
            match self.rule {
                Rule::Total => "total",
                Rule::MonthsUpThenTotal => "monthsup",
            },
            if self.reverse {
                "reversed"
            } else {
                "expanding"
            }
        )
    }
}

/// The four registered procedures (RULEBOOK §3: the rule × both ways).
pub const READINGS: [Reading; 4] = [
    Reading {
        rule: Rule::Total,
        reverse: false,
    },
    Reading {
        rule: Rule::MonthsUpThenTotal,
        reverse: false,
    },
    Reading {
        rule: Rule::Total,
        reverse: true,
    },
    Reading {
        rule: Rule::MonthsUpThenTotal,
        reverse: true,
    },
];

#[derive(Clone, Debug)]
pub struct NullCfg {
    pub draws: u32,
    pub seed: u64,
    pub threads: usize,
    /// No fold with fewer training months than this.
    pub min_train: usize,
    /// Months read, at most [`MONTHS`].
    pub months: usize,
    /// The key of the best-row null (the sweep's `--rank`).
    pub rank: Rank,
}

impl NullCfg {
    pub fn new(draws: u32, seed: u64, threads: usize, rank: Rank) -> NullCfg {
        NullCfg {
            draws,
            seed,
            threads,
            min_train: 5,
            months: MONTHS,
            rank,
        }
    }
}

/// The best row of the whole window: the key of `Rank` on the 16 months, its real value and where it stands among the draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BestNull {
    /// The real best key (fixed point) and the row that holds it (`None`: the base cell is the best).
    pub real: i64,
    pub real_row: Option<usize>,
    /// Draws whose best key is at or above the real one.
    pub ge: u32,
    /// 5th and 95th of the draws' best keys.
    pub lo5: i64,
    pub hi95: i64,
}

#[derive(Clone, Debug)]
pub struct SweepNull {
    pub draws: u32,
    pub seed: u64,
    /// Rows of the panel without the base cell and the variants they stand for.
    pub rows: usize,
    pub cells: u64,
    pub rank: Rank,
    pub best: BestNull,
    pub walks: Vec<(Reading, FlipNull)>,
}

/// The best fold row of one (rule, direction): its score and its test month in the drawn panel.
#[derive(Clone)]
struct Group {
    rule: Rule,
    reverse: bool,
    best: [i64; MAXF],
    test: [i32; MAXF],
}

impl Group {
    fn reset(&mut self) {
        self.best = [i64::MIN; MAXF];
        self.test = [0; MAXF];
    }
}

struct Frame<'a> {
    rows: &'a [Row],
    /// The base cell: the last row of the panel.
    base: Row,
    months: usize,
    min_train: usize,
    folds: usize,
    rank: Rank,
}

/// The key of the sweep's rank on a (drawn) row of the first `v.len()` months.
#[inline]
fn key(rank: Rank, v: &[i64]) -> i64 {
    match rank {
        Rank::Sum16 => v.iter().sum(),
        Rank::Worst => v.iter().copied().min().unwrap_or(0),
        Rank::Robust => {
            let (mut a, mut b) = (i64::MIN, i64::MIN);
            for &x in v {
                if x > a {
                    b = a;
                    a = x;
                } else if x > b {
                    b = x;
                }
            }
            v.iter().sum::<i64>() - a - b
        }
    }
}

/// One pass over the rows of the panel drawn with the signs `flip`: fills the trackers of the groups, returns the best key
/// of the whole window and the first row that holds it (`rows.len()` is the base cell).
fn scan(fr: &Frame<'_>, flip: &[bool; MONTHS], groups: &mut [Group]) -> (i64, usize) {
    for g in groups.iter_mut() {
        g.reset();
    }
    let (mut mul, mut add) = ([1i64; MONTHS], [0i64; MONTHS]);
    for m in 0..MONTHS {
        if flip[m] {
            mul[m] = -1;
            add[m] = 2 * i64::from(fr.base[m]);
        }
    }
    let dirs = [
        groups.iter().any(|g| !g.reverse),
        groups.iter().any(|g| g.reverse),
    ];
    let last = fr.months - 1;
    let (lo, hi) = (i64::from(i32::MIN), i64::from(i32::MAX));
    let (mut best, mut at) = (i64::MIN, 0usize);
    for (ri, row) in fr.rows.iter().chain(std::iter::once(&fr.base)).enumerate() {
        let mut v = [0i64; MONTHS];
        for m in 0..fr.months {
            v[m] = (mul[m] * i64::from(row[m]) + add[m]).clamp(lo, hi);
        }
        let k = key(fr.rank, &v[..fr.months]);
        if k > best {
            best = k;
            at = ri;
        }
        for (d, &used) in dirs.iter().enumerate() {
            if !used {
                continue;
            }
            let rev = d == 1;
            // the window of fold f is the first `min_train + f` months of the walk order; its test month is the next one
            let (mut s, mut u) = (0i64, 0i64);
            let (mut fs, mut fu, mut ft) = ([0i64; MAXF], [0i64; MAXF], [0i64; MAXF]);
            for j in 0..last {
                let x = if rev { v[last - j] } else { v[j] };
                s += x;
                u += i64::from(x >= 0);
                if j + 1 >= fr.min_train {
                    let f = j + 1 - fr.min_train;
                    fs[f] = s;
                    fu[f] = u;
                    ft[f] = if rev { v[last - 1 - j] } else { v[j + 1] };
                }
            }
            for g in groups.iter_mut().filter(|g| g.reverse == rev) {
                for f in 0..fr.folds {
                    let sc = match g.rule {
                        Rule::Total => fs[f],
                        Rule::MonthsUpThenTotal => fs[f] + fu[f] * UP,
                    };
                    if sc > g.best[f] {
                        g.best[f] = sc;
                        g.test[f] = ft[f] as i32;
                    }
                }
            }
        }
    }
    (best, at)
}

/// Sum of the fold differences «pick − base cell, same month» of a group and the folds above 0.
fn fold_result(fr: &Frame<'_>, g: &Group) -> (i64, usize) {
    let (mut sum, mut pos) = (0i64, 0usize);
    for (f, &t) in g.test.iter().take(fr.folds).enumerate() {
        let tm = if g.reverse {
            fr.months - 1 - fr.min_train - f
        } else {
            fr.min_train + f
        };
        let d = i64::from(t) - i64::from(fr.base[tm]);
        sum += d;
        pos += usize::from(d > 0);
    }
    (sum, pos)
}

/// The sign pattern of draw `d` (the stream of `flip_null`: the first `MONTHS` outputs of the seeded splitmix).
fn signs(seed: u64, d: usize) -> [bool; MONTHS] {
    let mut st = seed ^ (d as u64).wrapping_mul(0xA24B_AED4_963E_E407);
    let mut flip = [false; MONTHS];
    for f in &mut flip {
        *f = splitmix(&mut st) & 1 == 1;
    }
    flip
}

/// The null of a sweep: the four registered walk-forward readings and the best row, on the panel `rows` + the base cell.
pub fn sweep_null(rows: &Rows, base: &Row, cfg: &NullCfg) -> Result<SweepNull> {
    ensure!(
        cfg.months >= 2 && cfg.months <= MONTHS && cfg.min_train >= 1 && cfg.months > cfg.min_train,
        "months {} leave no fold or exceed {MONTHS} (min_train {})",
        cfg.months,
        cfg.min_train
    );
    ensure!(cfg.draws >= 1, "the null needs at least one draw");
    let fr = Frame {
        rows: &rows.nets,
        base: *base,
        months: cfg.months,
        min_train: cfg.min_train,
        folds: cfg.months - cfg.min_train,
        rank: cfg.rank,
    };
    let groups: Vec<Group> = READINGS
        .iter()
        .map(|r| Group {
            rule: r.rule,
            reverse: r.reverse,
            best: [i64::MIN; MAXF],
            test: [0; MAXF],
        })
        .collect();
    // the real walk (no flip)
    let mut work = groups.clone();
    let (real_best, real_at) = scan(&fr, &[false; MONTHS], &mut work);
    let real: Vec<(i64, usize)> = work.iter().map(|g| fold_result(&fr, g)).collect();
    let draws = cfg.draws as usize;
    let threads = cfg.threads.clamp(1, draws);
    type Draw = (usize, i64, Vec<(i64, usize)>);
    let parts: Vec<Vec<Draw>> = std::thread::scope(|s| {
        let (fr, groups) = (&fr, &groups);
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut work = groups.clone();
                    let mut mine = Vec::new();
                    for d in (t..draws).step_by(threads) {
                        let (b, _) = scan(fr, &signs(cfg.seed, d), &mut work);
                        mine.push((d, b, work.iter().map(|g| fold_result(fr, g)).collect()));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut per: Vec<Vec<(i64, usize)>> = vec![vec![(0, 0); draws]; groups.len()];
    let mut bests = vec![0i64; draws];
    for (d, b, rs) in parts.into_iter().flatten() {
        bests[d] = b;
        for (g, r) in rs.into_iter().enumerate() {
            per[g][d] = r;
        }
    }
    let ge_best = bests.iter().filter(|&&b| b >= real_best).count() as u32;
    bests.sort_unstable();
    let walks = READINGS
        .iter()
        .zip(&per)
        .zip(&real)
        .map(|((r, p), &(real_sum, real_pos))| {
            let mut sums: Vec<i64> = p.iter().map(|x| x.0).collect();
            sums.sort_unstable();
            let f = FlipNull {
                draws: cfg.draws,
                folds: fr.folds,
                real_sum,
                real_pos,
                ge_sum: p.iter().filter(|x| x.0 >= real_sum).count() as u32,
                ge_pos: p.iter().filter(|x| x.1 >= real_pos).count() as u32,
                lo5: pctl(&sums, 5),
                hi95: pctl(&sums, 95),
            };
            (*r, f)
        })
        .collect();
    Ok(SweepNull {
        draws: cfg.draws,
        seed: cfg.seed,
        rows: rows.nets.len(),
        cells: rows.cells.iter().sum(),
        rank: cfg.rank,
        best: BestNull {
            real: real_best,
            real_row: (real_at < rows.nets.len()).then_some(real_at),
            ge: ge_best,
            lo5: pctl(&bests, 5),
            hi95: pctl(&bests, 95),
        },
        walks,
    })
}

/// The Monte Carlo p of a count: `(1 + ge) / (draws + 1)` (a draw is never «impossible»).
pub fn p_of(ge: u32, draws: u32) -> f64 {
    (1.0 + f64::from(ge)) / (f64::from(draws) + 1.0)
}

fn rank_name(r: Rank) -> &'static str {
    match r {
        Rank::Sum16 => "sum16",
        Rank::Worst => "worst",
        Rank::Robust => "robust",
    }
}

impl SweepNull {
    /// The block of `run.json`: counts and fixed-point sums (`FX_SCALE` units to one % of the deposit), no mean.
    pub fn to_json(&self, ids: &Rows, base_label: &str) -> serde_json::Value {
        let walks: Vec<serde_json::Value> = self
            .walks
            .iter()
            .map(|(r, f)| {
                serde_json::json!({
                    "procedure": r.name(),
                    "folds": f.folds,
                    "real_sum_of_differences_fx": f.real_sum,
                    "real_folds_above_0": f.real_pos,
                    "draws_with_sum_at_or_above": f.ge_sum,
                    "p_sum": p_of(f.ge_sum, f.draws),
                    "draws_with_folds_above_0_at_or_above": f.ge_pos,
                    "p_folds_above_0": p_of(f.ge_pos, f.draws),
                    "null_sum_lo5_fx": f.lo5,
                    "null_sum_hi95_fx": f.hi95,
                })
            })
            .collect();
        serde_json::json!({
            "label": "модель",
            "kind": "sign flip with re-selection (select::flip_null): one random sign per month for all variants, centred on the base cell; the picks are re-made on the drawn panel and scored on pick − base in the same drawn month",
            "draws": self.draws,
            "seed": self.seed,
            "p": "(1 + draws at or above the real value) / (draws + 1)",
            "fx_scale": FX_SCALE,
            "panel_rows": self.rows,
            "panel_cells": self.cells,
            "base": base_label,
            "best_row": {
                "rank": rank_name(self.rank),
                "real_best_key_fx": self.best.real,
                "real_best_row_first_variant": self.best.real_row.and_then(|r| ids.id.get(r)),
                "real_best_row_is_the_base_cell": self.best.real_row.is_none(),
                "draws_with_best_key_at_or_above": self.best.ge,
                "p_best_row": p_of(self.best.ge, self.draws),
                "null_best_key_lo5_fx": self.best.lo5,
                "null_best_key_hi95_fx": self.best.hi95,
            },
            "walk_forward": walks,
        })
    }

    /// The same as text (counts, fixed point shown as % of the deposit, four decimals).
    pub fn text(&self) -> String {
        use super::select::fmt_fx;
        let mut s = format!(
            "null (модель): {} draws, seed {}, {} rows ({} variants) + the base cell\nbest row ({}): real {} | draws at or above {} | p {:.4} | null best 5th {} 95th {}\n",
            self.draws,
            self.seed,
            self.rows,
            self.cells,
            rank_name(self.rank),
            fmt_fx(self.best.real),
            self.best.ge,
            p_of(self.best.ge, self.draws),
            fmt_fx(self.best.lo5),
            fmt_fx(self.best.hi95)
        );
        for (r, f) in &self.walks {
            s += &format!(
                "walk-forward {}: sum of the differences {} over {} folds ({} above 0) | draws at or above {} p {:.4} | folds above 0 at or above {} | null sum 5th {} 95th {}\n",
                r.name(),
                fmt_fx(f.real_sum),
                f.folds,
                f.real_pos,
                f.ge_sum,
                p_of(f.ge_sum, f.draws),
                f.ge_pos,
                fmt_fx(f.lo5),
                fmt_fx(f.hi95)
            );
        }
        s
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The null of a run that is already on disk: `breakout xsweepnull` reads the box dumps of stored runs (`xgrid --dump`) into the
// same panel and runs the same null. It is the way to give an old sweep its null line, and the check that the null built into
// a sweep sees the panel the dump holds.

/// Options of [`run_stored`].
pub struct StoredOpts {
    /// Run directories (each with `dump/`), panel rows in this order and then by variant id, as `xselect` reads them.
    pub runs: Vec<std::path::PathBuf>,
    /// `<run dir>:<variant id>` — the base cell: the box of that first variant is the last row of the panel.
    pub base: String,
    pub draws: u32,
    pub seed: u64,
    pub threads: usize,
    pub min_train: usize,
    pub rank: String,
    /// Also run `select::flip_null` on the panel of all boxes (equal rows not merged) and compare it with the fast null.
    pub reference: bool,
    pub out: std::path::PathBuf,
}

/// `xselect`'s tag of a row: the run in the high bits, the variant id in the low 40.
fn tag_of(run: usize, id: u64) -> u64 {
    (u64::try_from(run).unwrap_or(0) << 40) | id
}

fn row_of(net: &[i32; NM]) -> Row {
    let mut r = [0i32; MONTHS];
    r.copy_from_slice(&net[..MONTHS]);
    r
}

pub fn run_stored(o: StoredOpts) -> Result<()> {
    use anyhow::Context as _;
    use std::time::Instant;
    let t0 = Instant::now();
    let rank = Rank::parse(&o.rank).context("--rank sum16 | worst | robust")?;
    let mut recs: Vec<(u64, super::xselect::Rec)> = Vec::new();
    for (ri, d) in o.runs.iter().enumerate() {
        for r in super::xselect::read_dump_dir(&d.join("dump"))? {
            recs.push((tag_of(ri, r.id), r));
        }
    }
    ensure!(!recs.is_empty(), "no boxes in the runs");
    let (bd, bid) = o.base.rsplit_once(':').context("--base <run dir>:<id>")?;
    let bid: u64 = bid.parse().context("the base id")?;
    let base = super::xselect::read_dump_dir(&std::path::Path::new(bd).join("dump"))?
        .into_iter()
        .find(|r| r.id == bid)
        .with_context(|| format!("{bd}: no box whose first variant is {bid}"))?;
    let base_row = row_of(&base.net);
    let read_s = t0.elapsed().as_secs_f64();
    let rows = rows_of_boxes(recs.iter().map(|(t, r)| (*t, r.cells, row_of(&r.net))));
    let mut cfg = NullCfg::new(o.draws, o.seed, o.threads, rank);
    cfg.min_train = o.min_train;
    let t1 = Instant::now();
    let sn = sweep_null(&rows, &base_row, &cfg)?;
    let null_s = t1.elapsed().as_secs_f64();
    let mut js = sn.to_json(&rows, &o.base);
    js["boxes"] = serde_json::json!(recs.len());
    js["wall_read_s"] = serde_json::json!(read_s);
    js["wall_null_s"] = serde_json::json!(null_s);
    let mut text = sn.text();
    if o.reference {
        use super::select::{flip_null, MemPanel, WfCfg};
        let t2 = Instant::now();
        let mut trials: Vec<u64> = recs.iter().map(|x| x.0).collect();
        let mut cells: Vec<u64> = recs.iter().map(|x| x.1.cells).collect();
        let mut nets: Vec<[i32; NM]> = recs.iter().map(|x| x.1.net).collect();
        trials.push(bid);
        cells.push(1);
        nets.push(base.net);
        let panel = MemPanel::from_parts(trials, cells, &nets);
        let mut checks = Vec::new();
        for (r, got) in &sn.walks {
            let mut c = WfCfg::new(MONTHS);
            c.rule = r.rule;
            c.reverse = r.reverse;
            c.min_train = o.min_train;
            c.seed = o.seed;
            c.threads = o.threads;
            let want = flip_null(&panel, &c, nets.len() - 1, o.draws)?;
            let eq = want == *got;
            text += &format!(
                "reference flip_null {}: {}\n",
                r.name(),
                if eq {
                    "EQUAL to the fast null".to_string()
                } else {
                    format!("DIFFERENT: {want:?} vs {got:?}")
                }
            );
            checks.push(serde_json::json!({"procedure": r.name(), "equal_to_flip_null": eq}));
        }
        js["reference"] = serde_json::json!({
            "panel_records": nets.len() - 1,
            "wall_s": t2.elapsed().as_secs_f64(),
            "checks": checks,
        });
    }
    std::fs::create_dir_all(&o.out)?;
    std::fs::write(
        o.out.join("sweepnull.json"),
        serde_json::to_vec_pretty(&js)?,
    )?;
    std::fs::write(o.out.join("sweepnull.txt"), &text)?;
    eprint!("{text}");
    eprintln!(
        "xsweepnull: {} boxes -> {} rows read in {read_s:.1} s, null of {} draws in {null_s:.2} s",
        recs.len(),
        rows.nets.len(),
        o.draws
    );
    if let Some(r) = js
        .get("reference")
        .and_then(|r| r.get("checks"))
        .and_then(|c| c.as_array())
    {
        ensure!(
            r.iter().all(|c| c["equal_to_flip_null"] == true),
            "the fast null differs from flip_null"
        );
    }
    Ok(())
}
