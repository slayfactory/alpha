//! TK-1111: the sign-flip null with re-selection ([`super::select::flip_null`]) for many readings in one pass over the panel.
//!
//! `flip_null` redoes the whole selection of one reading per draw: it copies the flipped month columns of the panel,
//! then per fold passes over every record and (for the «worst month first» rules) allocates three vectors of the panel's
//! size. A reading of `xnull` is a rule × a walk direction × a stratum of the loss of one stop; a panel has 14 of them.
//! This module reads all of them in ONE pass per draw:
//!  - the panel is kept as rows of 16 `i32` (one cache line per record), equal rows of the same stratum are kept once
//!    (a later copy never beats the first one: the pick is the first row with the largest score);
//!  - the sign flip is applied on the fly to the row (`2·base − x`, clamped as `FlipPanel` does), no flipped copy is made;
//!  - per row the running sum, worst month and months at or above 0 of the training window are updated month by month,
//!    and the four rules' scores of every fold are compared with the best of that fold;
//!  - the strata are nested (a row of the loss per stop at most 1.6 % is also in the stratum at most 2.5 %, …): every
//!    row updates the trackers of the strata that hold it, in the order of the panel, so the first row with the largest
//!    score wins exactly as in the stratum's own panel.
//!
//! The draws are the seeded draws of `flip_null` (the same `splitmix` stream per draw number), so the result of every
//! reading equals `flip_null` on that reading's own panel to the last bit (`fastnull_tests.rs`); the thread count changes
//! nothing. Counts and sums only; no typical-value figure.

use std::collections::HashSet;

use anyhow::{ensure, Result};

use super::select::{
    pctl, splitmix, FlipNull, Panel, Rule, WfCfg, Window, UP, UPCNT_W, WORST_W,
};

#[cfg(test)]
#[path = "fastnull_tests.rs"]
mod fastnull_tests;

/// Months a row carries (16 `i32` = 64 bytes).
pub const MAXM: usize = 16;
/// Folds at most (16 months leave at most 15 test months).
const MAXF: usize = 16;

/// One reading: a rule, a walk direction and a stratum. A row is in stratum `k` when its level is at most `k`
/// (level = the index of the tightest cap its loss of one stop fits, the number of caps when it fits none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub rule: Rule,
    pub reverse: bool,
    pub stratum: usize,
}

/// The fast null of a set of readings.
#[derive(Clone, Debug)]
pub struct FastNull {
    /// One per reading, in the order of the readings.
    pub nulls: Vec<FlipNull>,
    /// Records of the panel and rows kept after the equal rows of one level are merged.
    pub records: usize,
    pub distinct: usize,
}

/// The best row of one fold of one (rule, direction, stratum): its score and its test month in the drawn panel.
#[derive(Clone)]
struct Group {
    rule: Rule,
    reverse: bool,
    stratum: usize,
    best: [i64; MAXF],
    test: [i32; MAXF],
}

impl Group {
    fn reset(&mut self) {
        self.best = [i64::MIN; MAXF];
        self.test = [0; MAXF];
    }
}

/// What a scan needs of the panel.
struct Frame<'a> {
    rows: &'a [[i32; MAXM]],
    level: &'a [u8],
    /// The base cell's months (the centre of the flip).
    base: [i64; MAXM],
    months: usize,
    min_train: usize,
    folds: usize,
}

#[inline]
fn score(rule: Rule, s: i64, w: i64, u: i64) -> i64 {
    match rule {
        Rule::Total => s,
        Rule::MonthsUpThenTotal => s + u * UP,
        Rule::WorstThenTotal => w * WORST_W + s,
        Rule::UpWorstTotal => u * UPCNT_W + w * WORST_W + s,
    }
}

/// One pass over the rows of the panel drawn with the sign pattern `flip`: fills the trackers of the groups.
fn scan(fr: &Frame<'_>, flip: &[bool; MAXM], groups: &mut [Group]) {
    for g in groups.iter_mut() {
        g.reset();
    }
    let dirs = [
        groups.iter().any(|g| !g.reverse),
        groups.iter().any(|g| g.reverse),
    ];
    let last = fr.months - 1;
    for (row, &level) in fr.rows.iter().zip(fr.level) {
        let mut v = [0i64; MAXM];
        for m in 0..fr.months {
            let x = i64::from(row[m]);
            v[m] = if flip[m] {
                (2 * fr.base[m] - x).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
            } else {
                x
            };
        }
        for (d, &used) in dirs.iter().enumerate() {
            if !used {
                continue;
            }
            let rev = d == 1;
            // the window of fold f is the first `min_train + f` months of the walk order; its test month is the next one
            let (mut s, mut w, mut u) = (0i64, i64::MAX, 0i64);
            let (mut fs, mut fw, mut fu, mut ft) =
                ([0i64; MAXF], [0i64; MAXF], [0i64; MAXF], [0i64; MAXF]);
            for j in 0..last {
                let x = if rev { v[last - j] } else { v[j] };
                s += x;
                w = w.min(x);
                u += i64::from(x >= 0);
                if j + 1 >= fr.min_train {
                    let f = j + 1 - fr.min_train;
                    fs[f] = s;
                    fw[f] = w;
                    fu[f] = u;
                    ft[f] = if rev { v[last - 1 - j] } else { v[j + 1] };
                }
            }
            for g in groups
                .iter_mut()
                .filter(|g| g.reverse == rev && usize::from(level) <= g.stratum)
            {
                for f in 0..fr.folds {
                    let sc = score(g.rule, fs[f], fw[f], fu[f]);
                    if sc > g.best[f] {
                        g.best[f] = sc;
                        g.test[f] = ft[f] as i32;
                    }
                }
            }
        }
    }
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
        let d = i64::from(t) - fr.base[tm];
        sum += d;
        pos += usize::from(d > 0);
    }
    (sum, pos)
}

/// The sign pattern of draw `d` (the stream of `flip_null`).
fn signs(seed: u64, d: usize, months: usize) -> [bool; MAXM] {
    let mut st = seed ^ (d as u64).wrapping_mul(0xA24B_AED4_963E_E407);
    let mut flip = [false; MAXM];
    for f in flip.iter_mut().take(months) {
        *f = splitmix(&mut st) & 1 == 1;
    }
    flip
}

/// The panel as rows of 16 months with the equal rows of one level merged (the first stays).
fn pack<P: Panel>(p: &P, level: &[u8], months: usize) -> (Vec<[i32; MAXM]>, Vec<u8>) {
    let mut rows = vec![[0i32; MAXM]; p.n()];
    for m in 0..months {
        for (row, c) in rows.iter_mut().zip(p.col(m).chunks_exact(4)) {
            row[m] = i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        }
    }
    let mut seen: HashSet<([i32; MAXM], u8)> = HashSet::with_capacity(rows.len());
    let (mut out, mut lv) = (Vec::new(), Vec::new());
    for (row, &l) in rows.iter().zip(level) {
        if seen.insert((*row, l)) {
            out.push(*row);
            lv.push(l);
        }
    }
    (out, lv)
}

/// The sign-flip null with re-selection of every reading of `readings` on the panel `p` (all records, the base cell at
/// row `base` with level 0). `level[r]` is the tightest stratum of record `r`; the reading's stratum `k` holds the rows
/// with `level ≤ k`, in the order of the panel. `cfg.window` must be expanding and `cfg.months` at most 16; `cfg.rule`,
/// `cfg.reverse` and `cfg.null_draws` are not used (each reading carries its rule and direction).
pub fn flip_null_many<P: Panel>(
    p: &P,
    level: &[u8],
    readings: &[Reading],
    cfg: &WfCfg,
    base: usize,
    draws: u32,
) -> Result<FastNull> {
    ensure!(!readings.is_empty(), "no reading");
    ensure!(
        cfg.window == Window::Expanding,
        "the fast null reads the expanding window only"
    );
    ensure!(
        level.len() == p.n(),
        "{} levels for {} records",
        level.len(),
        p.n()
    );
    ensure!(
        base < p.n(),
        "base row {base} outside the panel of {} records",
        p.n()
    );
    ensure!(level[base] == 0, "the base cell is in every stratum");
    ensure!(
        cfg.months >= 2
            && cfg.months <= p.months()
            && cfg.months <= MAXM
            && cfg.min_train >= 1
            && cfg.months > cfg.min_train,
        "months {} leave no fold or exceed {MAXM} (panel {}, min_train {})",
        cfg.months,
        p.months(),
        cfg.min_train
    );
    let months = cfg.months;
    let folds = months - cfg.min_train;
    let mut base_m = [0i64; MAXM];
    for (m, b) in base_m.iter_mut().enumerate().take(months) {
        let c = p.col(m);
        *b = i64::from(i32::from_le_bytes([
            c[base * 4],
            c[base * 4 + 1],
            c[base * 4 + 2],
            c[base * 4 + 3],
        ]));
    }
    let (rows, lv) = pack(p, level, months);
    let fr = Frame {
        rows: &rows,
        level: &lv,
        base: base_m,
        months,
        min_train: cfg.min_train,
        folds,
    };
    // one group per distinct (rule, direction, stratum); a reading points at its group
    let mut groups: Vec<Group> = Vec::new();
    let mut of: Vec<usize> = Vec::new();
    for r in readings {
        let k = groups
            .iter()
            .position(|g| g.rule == r.rule && g.reverse == r.reverse && g.stratum == r.stratum)
            .unwrap_or_else(|| {
                groups.push(Group {
                    rule: r.rule,
                    reverse: r.reverse,
                    stratum: r.stratum,
                    best: [i64::MIN; MAXF],
                    test: [0; MAXF],
                });
                groups.len() - 1
            });
        of.push(k);
    }
    // the real walk (no flip)
    let mut work = groups.clone();
    scan(&fr, &[false; MAXM], &mut work);
    let real: Vec<(i64, usize)> = work.iter().map(|g| fold_result(&fr, g)).collect();
    let threads = cfg.threads.clamp(1, (draws as usize).max(1));
    let parts: Vec<Vec<(usize, Vec<(i64, usize)>)>> = std::thread::scope(|s| {
        let (fr, groups) = (&fr, &groups);
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut work = groups.clone();
                    let mut mine = Vec::new();
                    for d in (t..draws as usize).step_by(threads) {
                        scan(fr, &signs(cfg.seed, d, months), &mut work);
                        mine.push((d, work.iter().map(|g| fold_result(fr, g)).collect()));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut per: Vec<Vec<(i64, usize)>> = vec![vec![(0, 0); draws as usize]; groups.len()];
    for (d, rs) in parts.into_iter().flatten() {
        for (g, r) in rs.into_iter().enumerate() {
            per[g][d] = r;
        }
    }
    let nulls = of
        .iter()
        .map(|&k| {
            let (real_sum, real_pos) = real[k];
            let ge_sum = per[k].iter().filter(|r| r.0 >= real_sum).count() as u32;
            let ge_pos = per[k].iter().filter(|r| r.1 >= real_pos).count() as u32;
            let mut sums: Vec<i64> = per[k].iter().map(|r| r.0).collect();
            sums.sort_unstable();
            let (lo5, hi95) = if sums.is_empty() {
                (0, 0)
            } else {
                (pctl(&sums, 5), pctl(&sums, 95))
            };
            FlipNull {
                draws,
                folds,
                real_sum,
                real_pos,
                ge_sum,
                ge_pos,
                lo5,
                hi95,
            }
        })
        .collect();
    Ok(FastNull {
        nulls,
        records: p.n(),
        distinct: rows.len(),
    })
}
