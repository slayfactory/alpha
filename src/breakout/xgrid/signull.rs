//! TK-1112 part D, the critic's null on the mask and rule axes (`docs/research/reviews/tk1108-turbo-critic-plugin-2026-12-15.md` §3 row D and §4), built on RULEBOOK §3's same-count null (`tools/p42/affected.py`,
//! В-267): an action is judged against a null of the SAME COUNT of signals per stratum, drawn at random. Part N (TK-1114, `docs/research/reviews/tk1112-turbo-critic-next-2026-12-15.md` F1–F4) repairs it.
//!
//! * a mask action (an entry line `from=<config> fa=… fo=… fv=…`, TK-1112 part B) drops `d` signals in a stratum; a draw drops `d` signals drawn at random among the rows the filter could have dropped (the rows
//!   of the entry's list that were in no dropped form before the filter), as one more mask column (`View::masks`) — the walk then reads it as it reads the real filter, `fu` included;
//! * a rule action (an exit with a fire column `xr=<name>`) AFFECTS `c` signals in a stratum — the signals whose outcome under the cell's exit config differs with the rule and without it (the house null's
//!   «affected» setups, `affected.py`); a draw affects `c` signals drawn at random among the rows the timer column of the same age (`timer_ent_<T>s`, the nearest to the median age of the rule's fires, 8 of them
//!   are made by `xcols`) affects under the same exit config, as one more rule column (`View::rules`) holding the timer's fire and fill on the drawn rows and «never» elsewhere. A rule that fires on every signal
//!   but changes the outcome of a part of them is drawn by that part.
//!
//! A stratum is a month bucket of a window (`View::bucket`, 255 and the 17th bucket included): the count per window and month is reproduced exactly, so the count per month is.
//!
//! **The generator (F2).** One uniform 64-bit number per (seed, draw, window, table row): `number(draw_seed(seed, d, window), row)`, the `row`-th output of splitmix64 started at the draw's base (counter based,
//! nothing stored). A draw takes, in every stratum of a pool, the `min(need, pool)` pool rows with the smallest numbers (ties by item id) — uniform without replacement, the same subset on any machine, any thread
//! count, any chunking, and the same SIGNALS in every cell wherever the pools of two cells overlap (a pool is by cell, the numbers are by row): the best of K neighbour cells is then the best of K correlated
//! trials, not of K independent ones (part D drew a key per cell: per-cell p 0.33–0.47, best of 8 p 0.985 ≈ 1 − 0.6⁸). A reference implementation of 25 lines (`tools/p42/tk1112/signull_reference.py`, a sort
//! instead of a selection) draws the same subsets.
//!
//! **Labels (F1).** A cell whose pool is shorter than `need` in a stratum is drawn with fewer signals than the real action changes (`short N`); a cell whose draw has no freedom (in every stratum it takes none
//! or all of the pool: the timer judged against itself) has the same draw every time (`degenerate`: its p is 1 or 1 / (draws + 1) by construction). Both are printed beside p, never a bare «done».
//!
//! **Sample (F3).** `Cfg::sample = K` judges K cells drawn by the seed from the cells of the sweep that have an action, stratified by (rule column, entry) in proportion to the stratum sizes, blind to the
//! score; the statistic is the real best of the sample against the draws' best of the same sample (exact for that sub-sweep at any K). Without it the K best rows are judged (a best-of-K chosen by the real
//! score: a lean to a false plus).
//!
//! Scoring is the sweep's own: the draw cell is the real cell (same exit config, same portfolio keys) with the real column replaced by the drawn one, walked by the evaluator on the same views, and scored by
//! the sweep's rank (`Rank`, `sum16` by default). The statistic of a cell is its p value `(1 + #{draws ≥ real}) / (draws + 1)`; over the judged cells the place of the best real row among the best rows of the
//! draws (`best`). The whole sweep per draw is not made (≈ 40 s of the sweep of TK-1110 R1 each): the judged cells are walked per draw, each draw costs walks only (the kernels' work of the real run is the same
//! rows). The cells are taken in blocks when their columns do not fit `Cfg::mem_bytes` (the results do not depend on the blocks).

use super::eval::{self, EvalOpts};
use super::kernel::{sig_out, ExitC, Kernel, Memo2};
use super::mask::Entry;
use super::select::{pctl, splitmix};
use super::spec::Source;
use super::walk::{PortC, VarOut, View, Wo, MR_DROP, MR_WOULD};
use anyhow::{bail, Context, Result};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

#[cfg(test)]
#[path = "signull_tests.rs"]
mod signull_tests;

/// Strata of a window: the month bucket byte of `View::bucket` (0..15, 16 = the 17th bucket, 255 = not owned).
pub const STRATA: usize = 256;

#[derive(Clone, Debug)]
pub struct Cfg {
    /// Draws of the null; 0 — off.
    pub draws: usize,
    pub seed: u64,
    /// Cells of the sweep's top list (the best applicable ones) the null judges, at least 1. Not used with `sample`.
    pub cells: usize,
    /// The first `verify` draws are walked a second time on the reference kernel (rung 1) and compared bit for bit.
    pub verify: usize,
    /// Memory the pools and the drawn columns of the cells of a block may take, bytes.
    pub mem_bytes: u64,
    /// The first `panel_draws` draws (the subsets drawn) are written to `<out>/signull-panel.json`, with the pools they come from: the stored panel of the reference implementation.
    pub panel_draws: usize,
    /// How many rows of the top list are looked at for applicable cells.
    pub scan: usize,
    /// Keep the walked results of every draw (`SigNull::outs`), for the tests.
    pub keep: bool,
    /// F3: when > 0 the null judges this many cells drawn by the seed from the cells of the sweep that have an action, stratified by (rule column, entry), blind to the score (`cells` and `scan` are not
    /// used); 0 — the `cells` best rows of the top list.
    pub sample: usize,
    /// F4: write the identity (window, symbol, level, signal ms) of the rows each action changes (`need`) and of its pool to `SigNull::ident` (`signull-ident.csv`), for the check against the engine's trades.
    pub ident: bool,
    /// TK-1117 (the family null): the identity of the feature code (its hash, as a number; 0 — none). It is mixed with the column name of an entry into the base seed of the entry's draw stream (`stream_seed`),
    /// so two features — two columns of one run, or the same column of two different codes — never draw the same numbers, and a rerun of the same feature draws the same bits.
    pub stream: u64,
}

impl Default for Cfg {
    fn default() -> Cfg {
        Cfg {
            draws: 400,
            seed: 1112,
            cells: 1,
            verify: 2,
            mem_bytes: 2 << 30,
            panel_draws: 0,
            scan: 1000,
            keep: false,
            sample: 0,
            ident: false,
            stream: 0,
        }
    }
}

/// What an action of a cell is: the filter of an entry (`Mask`), or the rule of its exit (`Rule`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    /// The `from=` entry (an index into the run's entries and `View::masks`).
    Mask { entry: usize },
    /// The rule column `rule`, the timer column `donor` it is replaced by, the entry list (`View::masks`) the rows are taken from (`None`: every row of the table), and the exit shape (the index of the first
    /// cell with the same exit config but the rule: the affected rows depend on the cell's exit config, so cells that differ in the exit config have a pool each, and cells that differ in the
    /// portfolio keys alone share one).
    Rule {
        rule: usize,
        donor: usize,
        list: Option<usize>,
        shape: usize,
    },
}

/// A row a draw can take: the id `take` is given (a table row for a rule, a position in the entry's list for a mask), the table row (the number of a draw is the row's) and the stratum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: u32,
    pub row: u32,
    pub s: u8,
}

/// The rows a draw takes from in one window, by stratum: the pool (in table order), how many the real action takes per stratum (`need`) and how many rows the pool has (`pool`); `need_rows` are the table
/// rows the real action takes (the identity check of F4).
#[derive(Clone, Debug)]
pub struct Pool {
    pub items: Vec<Item>,
    pub need: [u32; STRATA],
    pub pool: [u32; STRATA],
    pub need_rows: Vec<u32>,
    /// The draw takes the rows with the LARGEST numbers of the stream (the complement of every number): the entries that drop the low end of a column (`fo=lo`) draw from the other end of the numbers than the
    /// entries that drop the high end, as their real sets lie at the two ends of the column (TK-1117: the same smallest numbers for both made the null's two ends one set).
    pub rev: bool,
}

impl Default for Pool {
    fn default() -> Pool {
        Pool {
            items: Vec::new(),
            need: [0; STRATA],
            pool: [0; STRATA],
            need_rows: Vec::new(),
            rev: false,
        }
    }
}

impl Pool {
    /// The signals the real action takes and the pool has not room for (a rule that fires where its timer does not): the draw takes the whole stratum.
    pub fn short(&self) -> u64 {
        self.need
            .iter()
            .zip(&self.pool)
            .map(|(&n, &p)| u64::from(n.saturating_sub(p)))
            .sum()
    }

    /// The draw has no freedom: in every stratum it takes none or the whole pool, so it is the same subset every time.
    pub fn degenerate(&self) -> bool {
        self.need
            .iter()
            .zip(&self.pool)
            .all(|(&n, &p)| n.min(p) == 0 || n >= p)
    }

    /// One draw: in every stratum the `min(need, pool)` items with the smallest numbers of the stream `base` (`number(base, row)`, ties by id), `take(id)` for each, in pool order.
    pub fn draw(&self, base: u64, take: impl FnMut(u32)) {
        self.draw_by(|r| number(base, r), &mut Vec::new(), take);
    }

    /// The same draw with the numbers of the rows given by `num` (a lookup into the numbers of the draw and window, made once for all the cells: `numbers`) and a scratch buffer to keep between calls.
    pub fn draw_by(
        &self,
        num: impl Fn(u32) -> u64,
        scratch: &mut Vec<(u64, u32)>,
        mut take: impl FnMut(u32),
    ) {
        let rev = self.rev;
        let num = move |r: u32| if rev { !num(r) } else { num(r) };
        let want = |s: usize| self.need[s].min(self.pool[s]);
        // the strata that need a choice (0 < want < pool) get a slice of one buffer of (number, id)
        let mut at = [usize::MAX; STRATA];
        let mut total = 0usize;
        for (s, a) in at.iter_mut().enumerate() {
            if want(s) > 0 && want(s) < self.pool[s] {
                *a = total;
                total += self.pool[s] as usize;
            }
        }
        let mut thr = [(0u64, 0u32); STRATA];
        if total > 0 {
            scratch.clear();
            scratch.resize(total, (0, 0));
            let mut fill = [0usize; STRATA];
            for it in &self.items {
                let s = usize::from(it.s);
                if at[s] != usize::MAX {
                    scratch[at[s] + fill[s]] = (num(it.row), it.id);
                    fill[s] += 1;
                }
            }
            for s in 0..STRATA {
                if at[s] != usize::MAX {
                    let sl = &mut scratch[at[s]..at[s] + self.pool[s] as usize];
                    let k = want(s) as usize - 1;
                    sl.select_nth_unstable(k);
                    thr[s] = sl[k];
                }
            }
        }
        for it in &self.items {
            let s = usize::from(it.s);
            let n = want(s);
            let taken = if n == 0 {
                false
            } else if n >= self.pool[s] {
                true
            } else {
                (num(it.row), it.id) <= thr[s]
            };
            if taken {
                take(it.id);
            }
        }
    }
}

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// The base of the stream of draw `d` in window `v`: every action of the draw takes its numbers from it, so two cells that look at the same row see the same number.
pub fn draw_seed(seed: u64, d: u64, v: usize) -> u64 {
    let mut x =
        seed ^ (d + 1).wrapping_mul(0xA24B_AED4_963E_E407) ^ (v as u64 + 1).wrapping_mul(GOLDEN);
    splitmix(&mut x)
}

/// The base seed of the stream of one feature (TK-1117): the run's seed mixed with the identity of the feature code (`code`, 0 — none) and the column name (`col`, empty — none). With neither it is `seed` itself
/// (the rule axis of a run without a code identity draws as before); otherwise every (code, column) has its own stream, the same bits on every rerun (a fixed FNV-1a of the name, no process state).
pub fn stream_seed(seed: u64, code: u64, col: &str) -> u64 {
    if code == 0 && col.is_empty() {
        return seed;
    }
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in col.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3);
    }
    let mut x = seed ^ code.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ h.wrapping_mul(GOLDEN);
    let _ = splitmix(&mut x);
    splitmix(&mut x)
}

/// The stream of an entry's draws: the base seed of its column under the run's code identity, and whether it draws from the high end of the numbers (`fo=lo`: the entry drops the low end of the column).
pub fn mask_stream(e: &Entry, cfg: &Cfg) -> (u64, bool) {
    (
        stream_seed(cfg.seed, cfg.stream, &e.p.filt.name),
        e.p.filt.hi == Some(false),
    )
}

/// The distinct base seeds of the actions of a block and, per action, the index of its seed: the numbers of a (draw, window) are made once per distinct seed, the cells of one column share them.
struct Streams {
    seeds: Vec<u64>,
    slot: Vec<usize>,
}

impl Streams {
    fn of(bkeys: &[usize], per_key: &[(u64, bool)]) -> Streams {
        let mut seeds: Vec<u64> = Vec::new();
        let mut slot = vec![0usize; per_key.len()];
        for &kid in bkeys {
            let sd = per_key[kid].0;
            slot[kid] = match seeds.iter().position(|&x| x == sd) {
                Some(i) => i,
                None => {
                    seeds.push(sd);
                    seeds.len() - 1
                }
            };
        }
        Streams { seeds, slot }
    }
}

/// The numbers of the rows `0..n` of the stream `base` — made once per (draw, window) for every cell that looks at them.
pub fn numbers(base: u64, n: usize, out: &mut Vec<u64>) {
    out.clear();
    out.extend((0..n as u32).map(|r| number(base, r)));
}

/// The number of table row `row` in the stream `base`: the `row`-th output of splitmix64 started at `base` (counter based: no state, any order).
pub fn number(base: u64, row: u32) -> u64 {
    let mut st = base.wrapping_add(u64::from(row).wrapping_mul(GOLDEN));
    splitmix(&mut st)
}

fn bit(w: &[u64], r: usize) -> bool {
    w.get(r / 64).is_some_and(|x| x >> (r % 64) & 1 != 0)
}

/// The pool of a mask action in window `v`: the rows of the entry's list (items are positions in the list) that carry neither state bit, or that the filter dropped; `need` = the rows the filter dropped.
pub fn mask_pool(v: &View, entry: usize) -> Pool {
    let mut p = Pool::default();
    let (Some(list), Some(filt)) = (v.masks.get(entry), v.filt.get(entry)) else {
        return p;
    };
    for (k, &x) in list.iter().enumerate() {
        let r = (x >> 2) as usize;
        let dropped = bit(filt, r);
        if x & (MR_DROP | MR_WOULD) == 0 || dropped {
            let s = v.bucket.get(r).copied().unwrap_or(255);
            p.items.push(Item {
                id: k as u32,
                row: r as u32,
                s,
            });
            p.pool[usize::from(s)] += 1;
            p.need[usize::from(s)] += u32::from(dropped);
            if dropped {
                p.need_rows.push(r as u32);
            }
        }
    }
    p
}

/// The list of the entry with one draw of the filter: the filter's own drops are taken back (their rows are as the batch config has them) and `need` rows of the pool carry the dropped form.
pub fn draw_list(v: &View, entry: usize, pool: &Pool, base: u64, out: &mut Vec<u32>) {
    draw_list_by(v, entry, pool, |r| number(base, r), &mut Vec::new(), out);
}

/// `draw_list` with the numbers of the rows given by `num` and a scratch buffer.
pub fn draw_list_by(
    v: &View,
    entry: usize,
    pool: &Pool,
    num: impl Fn(u32) -> u64,
    scratch: &mut Vec<(u64, u32)>,
    out: &mut Vec<u32>,
) {
    out.clear();
    let filt = &v.filt[entry];
    out.extend(v.masks[entry].iter().map(|&x| {
        if bit(filt, (x >> 2) as usize) {
            x & !(MR_DROP | MR_WOULD)
        } else {
            x
        }
    }));
    pool.draw_by(num, scratch, |k| out[k as usize] |= MR_DROP | MR_WOULD);
}

/// The rows a rule action looks at in window `v`: the rows of the entry list (every row of the table without one) that have a lot, as the evaluator takes them.
fn eligible(v: &View, list: Option<usize>) -> Vec<usize> {
    use super::table::F_DROPPED;
    let ok = |r: usize| {
        v.tb.sigs
            .get(r)
            .is_some_and(|g| g.lot_lo != u32::MAX && g.flags & F_DROPPED == 0)
    };
    match list.and_then(|l| v.masks.get(l)) {
        Some(m) => m
            .iter()
            .map(|&x| (x >> 2) as usize)
            .filter(|&r| ok(r))
            .collect(),
        None => (0..v.tb.sigs.len()).filter(|&r| ok(r)).collect(),
    }
}

/// The pool of a rule action in window `v` from `f(row) = (the real rule changes the row's outcome, the donor timer does)` over the eligible rows: the items are the rows the timer changes, `need` counts
/// the rows the real rule changes (by stratum; `need_rows` lists them), `pool` the rows the timer changes.
pub fn rule_pool_by(
    v: &View,
    list: Option<usize>,
    mut f: impl FnMut(usize) -> (bool, bool),
) -> Pool {
    let mut p = Pool::default();
    for r in eligible(v, list) {
        let s = v.bucket.get(r).copied().unwrap_or(255);
        let (real, timer) = f(r);
        p.need[usize::from(s)] += u32::from(real);
        if real {
            p.need_rows.push(r as u32);
        }
        if timer {
            p.items.push(Item {
                id: r as u32,
                row: r as u32,
                s,
            });
            p.pool[usize::from(s)] += 1;
        }
    }
    p
}

fn same_wo(a: &Wo, b: &Wo) -> bool {
    a.exit_all() == b.exit_all()
        && a.net.to_bits() == b.net.to_bits()
        && a.stop() == b.stop()
        && a.unres() == b.unres()
}

/// The pool of a rule action of the cell with exit config `exit` in window `v`: a row is changed by a rule when the signal's outcome under `exit` with that rule's fire (`View::rules`) is not the outcome
/// without it (the exit time, the money, the stop and unresolved flags, bit for bit).
pub fn rule_pool(
    v: &View,
    (rule, donor): (usize, usize),
    list: Option<usize>,
    exit: &ExitC,
    kernel: Kernel,
) -> Pool {
    let memo = Memo2::default();
    let plain = ExitC {
        rule: None,
        ..exit.clone()
    };
    let out = |r: usize, rule: Option<usize>| {
        memo.reset();
        Wo::of(&sig_out(
            &plain,
            &v.tb,
            &v.tb.sigs[r],
            kernel,
            v.rules.at(rule, r),
            &memo,
        ))
    };
    rule_pool_by(v, list, |r| {
        let base = out(r, None);
        (
            !same_wo(&base, &out(r, Some(rule))),
            !same_wo(&base, &out(r, Some(donor))),
        )
    })
}

/// The three arrays of a rule column drawn: the timer's `(fire, fill_ms, fill_p)` on the drawn rows (all pool rows when `base` is `None`: the twin), «never» elsewhere.
pub fn draw_rule(
    v: &View,
    donor: usize,
    pool: &Pool,
    base: Option<u64>,
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    match base {
        Some(b) => draw_rule_by(v, donor, pool, |r| number(b, r), &mut Vec::new()),
        None => rule_arrays(v, donor, |put| pool.items.iter().for_each(|it| put(it.id))),
    }
}

/// `draw_rule` of a draw, with the numbers of the rows given by `num` and a scratch buffer.
pub fn draw_rule_by(
    v: &View,
    donor: usize,
    pool: &Pool,
    num: impl Fn(u32) -> u64,
    scratch: &mut Vec<(u64, u32)>,
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    rule_arrays(v, donor, |put| pool.draw_by(num, scratch, put))
}

fn rule_arrays(
    v: &View,
    donor: usize,
    rows: impl FnOnce(&mut dyn FnMut(u32)),
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let n = v.tb.sigs.len();
    let (mut f, mut m, mut pr) = (vec![i64::MAX; n], vec![i64::MAX; n], vec![0i64; n]);
    rows(&mut |r: u32| {
        let r = r as usize;
        f[r] = v.rules.fire[donor][r];
        m[r] = v.rules.fill_ms[donor][r];
        pr[r] = v.rules.fill_p[donor][r];
    });
    (f, m, pr)
}

/// The timer column (`timer_ent_<T>s`) nearest in age to the median age of the rule's fires (fire − entry, the entry read off a timer column: fire − T); `None` when the tables have no timer column or
/// the rule fires nowhere. Returns the column and its age in ms.
pub fn donor_of(views: &[View], rule: usize, list: Option<usize>) -> Option<(usize, i64)> {
    let names = &views.first()?.rules.names;
    let timers: Vec<(usize, i64)> = names
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let t = n.strip_prefix("timer_ent_")?.strip_suffix('s')?;
            Some((i, t.parse::<i64>().ok()? * 1000))
        })
        .collect();
    let &(t0, t0_ms) = timers.first()?;
    let mut ages: Vec<i64> = Vec::new();
    for v in views {
        for r in eligible(v, list) {
            if let (Some(a), Some(b)) = (v.rules.at(Some(rule), r), v.rules.at(Some(t0), r)) {
                ages.push(a.fire_ms - (b.fire_ms - t0_ms));
            }
        }
    }
    if ages.is_empty() {
        return None;
    }
    ages.sort_unstable();
    let med = ages[ages.len() / 2];
    timers
        .into_iter()
        .min_by_key(|&(_, t)| ((t - med).abs(), t))
}

/// A cell the null judges: a cell of the sweep with an action.
struct Cell {
    /// Place in the sweep's top list, 1-based; 0 — not in the list (a sampled cell).
    rank: usize,
    id: u64,
    real: VarOut,
    exit: ExitC,
    port: PortC,
    act: Act,
}

/// What the null found for one cell.
#[derive(Clone, Debug)]
pub struct CellRes {
    /// Place in the sweep's top list, 1-based; 0 — the cell is not in the list (a sampled cell).
    pub rank: usize,
    pub id: u64,
    pub describe: String,
    pub action: String,
    /// The action key: cells with the same key share their pools and their drawn columns.
    pub key: usize,
    pub real: f64,
    /// The draws' scores, ascending.
    pub null: Vec<f64>,
    /// TK-1117: the same scores in draw order (`by_draw[d]` is draw `d` of the seed, whose numbers every cell and every run of the same tables shares), the order the family null reads.
    pub by_draw: Vec<f64>,
    pub ge: usize,
    /// Signals the real action takes that the pool has no room for, per draw (the draws take the whole stratum there).
    pub short: u64,
    /// The draw has no freedom (the same subset every time).
    pub degenerate: bool,
    /// The signals the real action drops (a filter) or changes (a rule) / the pool a draw takes them from, over the windows.
    pub need: u64,
    pub pool: u64,
    /// A rule: the score of the timer on every signal it fires on (the twin of the draws).
    pub twin: Option<f64>,
}

impl CellRes {
    pub fn p(&self) -> f64 {
        (1 + self.ge) as f64 / (self.null.len() + 1) as f64
    }

    /// F1: what the p of this cell stands on — `ok` (the same count per stratum as the real action, a draw with freedom), `short N` (N signals per draw fewer than the real action changes), `degenerate` (the
    /// same subset every draw: p is 1 or 1 / (draws + 1) by construction), or both.
    pub fn label(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        if self.short > 0 {
            v.push(format!("short {}", self.short));
        }
        if self.degenerate {
            v.push("degenerate".to_string());
        }
        if v.is_empty() {
            "ok".to_string()
        } else {
            v.join(", ")
        }
    }
}

/// F3: what the blind sample was drawn from.
#[derive(Clone, Debug, Default)]
pub struct SampleInfo {
    /// Cells asked for, cells taken.
    pub asked: usize,
    pub taken: usize,
    /// The cells of the sweep that have an action (the population), the strata (rule column × entry) they fall in.
    pub population: u64,
    pub strata: usize,
    /// The cells (and strata) of the sweep left out because they have no action.
    pub cells_without_action: u64,
    pub strata_without_action: usize,
}

/// Where the wall of a run went, seconds (the pools of the actions, the twins, the drawn columns, the walks of the draws, the second walks on the reference kernel).
#[derive(Clone, Copy, Debug, Default)]
pub struct Split {
    pub pools: f64,
    pub twin: f64,
    pub draw: f64,
    pub walk: f64,
    pub verify: f64,
}

#[derive(Clone, Debug, Default)]
pub struct SigNull {
    pub draws: usize,
    pub seed: u64,
    /// TK-1117: the code identity mixed into every entry's stream (`Cfg::stream`).
    pub stream: u64,
    pub cells: Vec<CellRes>,
    /// Rows of the top list looked at and the ones among them without an action.
    pub scanned: usize,
    pub no_action: usize,
    /// Whether the best row of the sweep is among the cells.
    pub leader: bool,
    /// F3: the sample the cells were drawn as (`None`: the best rows).
    pub sample: Option<SampleInfo>,
    /// The best real score among the cells, and for each draw the best score among the cells (ascending).
    pub best_real: f64,
    pub best_null: Vec<f64>,
    /// TK-1117: the best score among the cells of each draw, in draw order (`best_null` before the sort).
    pub best_by_draw: Vec<f64>,
    pub best_ge: usize,
    pub verified: usize,
    pub status: String,
    pub wall_s: f64,
    pub chunks: usize,
    pub blocks: usize,
    pub split: Split,
    pub panel: Option<serde_json::Value>,
    /// F4 (`Cfg::ident`): `key,window,kind,sym,level,sig_ms` — the rows each action changes (`need`) and its pool.
    pub ident: Option<String>,
    /// With `Cfg::keep`: the walked result of every cell of every draw, draw by draw, the cells of a draw in order.
    pub outs: Vec<VarOut>,
}

impl SigNull {
    fn off(status: String) -> SigNull {
        SigNull {
            status,
            ..SigNull::default()
        }
    }

    pub fn applicable(&self) -> bool {
        !self.cells.is_empty()
    }

    pub fn best_p(&self) -> f64 {
        (1 + self.best_ge) as f64 / (self.best_null.len() + 1) as f64
    }

    /// F1: how many of the cells are short, how many degenerate.
    pub fn n_short(&self) -> usize {
        self.cells.iter().filter(|c| c.short > 0).count()
    }

    pub fn n_degenerate(&self) -> usize {
        self.cells.iter().filter(|c| c.degenerate).count()
    }

    pub fn to_json(&self) -> serde_json::Value {
        let cells: Vec<_> = self
            .cells
            .iter()
            .map(|c| {
                json!({
                    "rank_in_sweep": (c.rank > 0).then_some(c.rank),
                    "variant_id": c.id,
                    "describe": c.describe,
                    "action": c.action,
                    "action_key": c.key,
                    "real_score": c.real,
                    "null_p50": pctl(&c.null, 50),
                    "null_p95": pctl(&c.null, 95),
                    "null_max": c.null.last(),
                    "draws_ge_real": c.ge,
                    "p": c.p(),
                    "label": c.label(),
                    "real_minus_null_p50": c.real - pctl(&c.null, 50),
                    "signals_the_action_changes": c.need,
                    "signals_in_the_pool": c.pool,
                    "short_signals_per_draw": c.short,
                    "degenerate": c.degenerate,
                    "twin_timer_on_all": c.twin,
                })
            })
            .collect();
        let mut j = json!({
            "status": self.status,
            "kind": "same-count month-stratified signal-level null (RULEBOOK §3, record tk1108-turbo-critic-plugin §3 row D / §4; TK-1114 part N: one number per (draw, window, row) shared by the cells, labels, blind sample)",
            "draws": self.draws,
            "seed": self.seed,
            "stream": self.stream,
            "strata": "window × month bucket",
            "rows_scanned_in_top_list": self.scanned,
            "rows_without_action": self.no_action,
            "best_row_of_the_sweep_is_judged": self.leader,
            "cells_short": self.n_short(),
            "cells_degenerate": self.n_degenerate(),
            "cells": cells,
            "verified_draws_on_reference_kernel": self.verified,
            "chunks": self.chunks,
            "blocks": self.blocks,
            "wall_s": self.wall_s,
            "wall_split_s": {
                "pools": self.split.pools,
                "twin": self.split.twin,
                "drawn_columns": self.split.draw,
                "walks": self.split.walk,
                "verify_on_reference_kernel": self.split.verify,
            },
        });
        if let Some(s) = &self.sample {
            j["sample"] = json!({
                "asked": s.asked,
                "taken": s.taken,
                "cells_of_the_sweep_with_an_action": s.population,
                "strata_rule_column_x_entry": s.strata,
                "cells_without_action_left_out": s.cells_without_action,
                "strata_without_action_left_out": s.strata_without_action,
                "blind_to_the_score": true,
            });
        }
        if self.applicable() {
            j["best_of_cells"] = json!({
                "cells": self.cells.len(),
                "cells_short": self.n_short(),
                "cells_degenerate": self.n_degenerate(),
                "real_best": self.best_real,
                "null_best_p50": pctl(&self.best_null, 50),
                "null_best_p95": pctl(&self.best_null, 95),
                "draws_ge_real": self.best_ge,
                "p": self.best_p(),
            });
        }
        j
    }

    /// TK-1117: the draws of every cell in draw order, for the family null (`signull-draws.json`, written beside `run.json`): `draw_scores[d]` is the score of the cell under draw `d` of `seed`, so two runs of the same
    /// tables with the same seed are compared draw by draw (the numbers of a draw are by window and row, not by cell). Compact JSON; the same bits give the same bytes.
    pub fn draws_json(&self) -> serde_json::Value {
        json!({
            "kind": "signal-null draws in draw order (TK-1117)",
            "seed": self.seed,
            "stream": self.stream,
            "draws": self.draws,
            "sample": self.sample.as_ref().map(|s| json!({"asked": s.asked, "taken": s.taken, "population": s.population})),
            "cells": self.cells.iter().map(|c| json!({
                "variant_id": c.id,
                "action": c.action,
                "action_key": c.key,
                "real_score": c.real,
                "label": c.label(),
                "need": c.need,
                "pool": c.pool,
                "draw_scores": c.by_draw,
            })).collect::<Vec<_>>(),
            "best_real": self.best_real,
            "best_draw_scores": self.best_by_draw,
        })
    }

    pub fn text(&self) -> String {
        let mut s = format!(
            "signal-level null (same count per window × month, {} draws, seed {}): {}\n",
            self.draws, self.seed, self.status
        );
        if let Some(i) = &self.sample {
            s.push_str(&format!(
                "  blind sample: {} of the {} cells of the sweep that have an action ({} asked; {} strata of rule column × entry; {} cells in {} strata have no action and are left out); the best of the sample is judged, not the best row of the sweep\n",
                i.taken, i.population, i.asked, i.strata, i.cells_without_action, i.strata_without_action
            ));
        } else if self.applicable() && !self.leader {
            s.push_str(&format!(
                "  the best row of the sweep has no filter entry and no rule: not judged; the first row with an action is rank {} ({} of the {} rows looked at have none)\n",
                self.cells[0].rank, self.no_action, self.scanned
            ));
        }
        for c in &self.cells {
            s.push_str(&format!(
                "  rank {} id {} [{}] {}: real {:.3}, draws p50 {:.3} p95 {:.3} max {:.3}, {} of {} draws ≥ real, p {:.4} [{}]; the action changes {} signals, the pool holds {}{}\n",
                if c.rank > 0 { c.rank.to_string() } else { "n/a".to_string() },
                c.id,
                c.action,
                c.describe,
                c.real,
                pctl(&c.null, 50),
                pctl(&c.null, 95),
                c.null.last().copied().unwrap_or(f64::NAN),
                c.ge,
                c.null.len(),
                c.p(),
                c.label(),
                c.need,
                c.pool,
                c.twin.map_or(String::new(), |t| format!("; the timer on every signal it changes: {t:.3}")),
            ));
        }
        if self.applicable() && self.cells.len() > 1 {
            s.push_str(&format!(
                "  best of {} cells ({} short, {} degenerate): real {:.3}, best of the draws p50 {:.3} p95 {:.3}, {} of {} ≥ real, p {:.4}\n",
                self.cells.len(),
                self.n_short(),
                self.n_degenerate(),
                self.best_real,
                pctl(&self.best_null, 50),
                pctl(&self.best_null, 95),
                self.best_ge,
                self.best_null.len(),
                self.best_p()
            ));
        }
        s
    }
}

fn same_vec(a: &VarOut, b: &VarOut) -> bool {
    a.ntr == b.ntr
        && a.unres == b.unres
        && a.n == b.n
        && a.net
            .iter()
            .zip(&b.net)
            .all(|(x, y)| x.to_bits() == y.to_bits())
        && a.sum
            .iter()
            .zip(&b.sum)
            .all(|(x, y)| x.to_bits() == y.to_bits())
}

/// The variants of a list walked by the evaluator on `views`, by their place in the list.
fn walk_list(
    views: &[View],
    cells: &[(ExitC, PortC)],
    eo: &EvalOpts,
    rung: u8,
) -> Result<Vec<VarOut>> {
    let n = cells.len();
    let (exits, ports): (Vec<ExitC>, Vec<PortC>) = cells.iter().cloned().unzip();
    let src = Source::List {
        names: (0..n).map(|i| format!("c{i}")).collect(),
        exits,
        ports,
    };
    let o = EvalOpts {
        topk: n,
        dump: None,
        verify: 0,
        panel_rows: None,
        distinct_cap: None,
        rung,
        ..eo.clone()
    };
    let res = eval::run(views, &src, &o)?;
    let mut out: Vec<Option<VarOut>> = vec![None; n];
    for v in res.top {
        let i = v.id as usize;
        out[i] = Some(v);
    }
    out.into_iter()
        .enumerate()
        .map(|(i, v)| v.with_context(|| format!("cell {i} of the list was not scored")))
        .collect()
}

/// What a cell's action is before it has a shape.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Mask(usize),
    Rule {
        rule: usize,
        donor: usize,
        list: Option<usize>,
    },
}

/// The distinct exit shapes of the judged cells (the exit config but the rule): the pool of a rule action depends on them.
#[derive(Default)]
struct Shapes {
    by_text: HashMap<String, usize>,
    exits: Vec<ExitC>,
}

impl Shapes {
    fn index(&mut self, e: &ExitC) -> usize {
        let text = format!(
            "{:?}",
            ExitC {
                rule: None,
                ..e.clone()
            }
        );
        let next = self.exits.len();
        let at = *self.by_text.entry(text).or_insert(next);
        if at == next {
            self.exits.push(e.clone());
        }
        at
    }

    fn act(&mut self, kind: Kind, exit: &ExitC) -> Act {
        match kind {
            Kind::Mask(entry) => Act::Mask { entry },
            Kind::Rule { rule, donor, list } => Act::Rule {
                rule,
                donor,
                list,
                shape: self.index(exit),
            },
        }
    }
}

type Donors = HashMap<(usize, Option<usize>), Option<usize>>;

/// The action of a cell with rule column `rule` and entry config `mask`: the filter of the entry when it has one (every window has its drops), else the rule with the timer it is drawn from; `None` — nothing to draw.
fn kind_of(
    views: &[View],
    entries: &[Entry],
    rule: Option<usize>,
    mask: usize,
    donors: &mut Donors,
) -> Option<Kind> {
    let filtered = entries.get(mask).is_some_and(|e| e.from.is_some())
        && views.iter().all(|w| w.filt.get(mask).is_some());
    if filtered {
        return Some(Kind::Mask(mask));
    }
    let rule = rule?;
    let list = (!views[0].masks.is_empty()).then_some(mask);
    let donor = *donors
        .entry((rule, list))
        .or_insert_with(|| donor_of(views, rule, list).map(|d| d.0));
    donor.map(|donor| Kind::Rule { rule, donor, list })
}

/// The cells the null judges: the first `cfg.cells` rows (of the first `cfg.scan`) of the sweep's top list with a mask or a rule action.
struct Picked {
    cells: Vec<Cell>,
    shapes: Vec<ExitC>,
    scanned: usize,
    no_action: usize,
    sample: Option<SampleInfo>,
}

fn pick_cells(
    views: &[View],
    src: &Source,
    top: &[VarOut],
    entries: &[Entry],
    eo: &EvalOpts,
    cfg: &Cfg,
) -> Result<Picked> {
    let (mut cells, mut scanned, mut none) = (Vec::new(), 0, 0);
    let (mut shapes, mut donors) = (Shapes::default(), Donors::new());
    for (rank, v) in top.iter().enumerate().take(cfg.scan) {
        if cells.len() >= cfg.cells.max(1) {
            break;
        }
        scanned += 1;
        let (exit, port) = src.cell_of(v.id, eo.side, eo.lat_ms)?;
        match kind_of(
            views,
            entries,
            exit.rule,
            usize::from(port.mask),
            &mut donors,
        ) {
            Some(kind) => {
                let act = shapes.act(kind, &exit);
                cells.push(Cell {
                    rank: rank + 1,
                    id: v.id,
                    real: v.clone(),
                    exit,
                    port,
                    act,
                });
            }
            None => none += 1,
        }
    }
    Ok(Picked {
        cells,
        shapes: shapes.exits,
        scanned,
        no_action: none,
        sample: None,
    })
}

/// The cells of one stratum (rule column × entry) of the sweep: a product of exit configs and portfolio configs, or the cells of a list.
enum Members {
    Product {
        es: std::rc::Rc<Vec<u64>>,
        ps: std::rc::Rc<Vec<u64>>,
        np_all: u64,
    },
    Ids(Vec<u64>),
}

impl Members {
    fn len(&self) -> u64 {
        match self {
            Members::Product { es, ps, .. } => es.len() as u64 * ps.len() as u64,
            Members::Ids(v) => v.len() as u64,
        }
    }

    fn id_at(&self, j: u64) -> u64 {
        match self {
            Members::Product { es, ps, np_all } => {
                let n = ps.len() as u64;
                es[(j / n) as usize] * np_all + ps[(j % n) as usize]
            }
            Members::Ids(v) => v[j as usize],
        }
    }
}

struct Stratum {
    kind: Kind,
    members: Members,
}

/// The strata of the sweep with an action, and what was left out: (strata, cells without an action, strata without).
fn strata_of(
    views: &[View],
    src: &Source,
    entries: &[Entry],
    eo: &EvalOpts,
) -> (Vec<Stratum>, u64, usize) {
    use std::collections::BTreeMap;
    use std::rc::Rc;
    let mut donors = Donors::new();
    let (mut out, mut lost, mut lost_strata) = (Vec::new(), 0u64, 0usize);
    let mut put = |rule: Option<usize>, mask: u16, members: Members| match kind_of(
        views,
        entries,
        rule,
        usize::from(mask),
        &mut donors,
    ) {
        Some(kind) => out.push(Stratum { kind, members }),
        None => {
            lost += members.len();
            lost_strata += 1;
        }
    };
    match src {
        Source::Grid { pgrid, .. } => {
            let mut es: BTreeMap<Option<usize>, Vec<u64>> = BTreeMap::new();
            for e in 0..src.e_count() {
                if let Ok(c) = src.exit_at(e, eo.side, eo.lat_ms) {
                    es.entry(c.rule).or_default().push(e);
                }
            }
            let mut ps: BTreeMap<u16, Vec<u64>> = BTreeMap::new();
            for p in 0..pgrid.np_all {
                if let Some(pc) = pgrid.portc_of_id(p).filter(|pc| pgrid.valid(pc)) {
                    ps.entry(pc.mask).or_default().push(p);
                }
            }
            let es: Vec<(Option<usize>, Rc<Vec<u64>>)> =
                es.into_iter().map(|(r, v)| (r, Rc::new(v))).collect();
            for (mask, p) in ps {
                let p = Rc::new(p);
                for (rule, e) in &es {
                    put(
                        *rule,
                        mask,
                        Members::Product {
                            es: e.clone(),
                            ps: p.clone(),
                            np_all: pgrid.np_all,
                        },
                    );
                }
            }
        }
        Source::List { exits, ports, .. } => {
            let mut by: BTreeMap<(u16, Option<usize>), Vec<u64>> = BTreeMap::new();
            for (i, (e, p)) in exits.iter().zip(ports).enumerate() {
                by.entry((p.mask, e.rule)).or_default().push(i as u64);
            }
            for ((mask, rule), ids) in by {
                put(rule, mask, Members::Ids(ids));
            }
        }
    }
    (out, lost, lost_strata)
}

/// How many cells of each stratum a sample of `k` takes: in proportion to the sizes (largest remainders, ties to the earlier stratum); everything when `k` reaches the population.
fn allocate(sizes: &[u64], k: u64) -> Vec<u64> {
    let total: u64 = sizes.iter().sum();
    if k >= total {
        return sizes.to_vec();
    }
    let quota = |s: u64| u128::from(k) * u128::from(s);
    let mut n: Vec<u64> = sizes
        .iter()
        .map(|&s| (quota(s) / u128::from(total)) as u64)
        .collect();
    let mut rem: Vec<(u128, usize)> = sizes
        .iter()
        .enumerate()
        .map(|(i, &s)| (quota(s) % u128::from(total), i))
        .collect();
    let left = (k - n.iter().sum::<u64>()) as usize;
    rem.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, i) in rem.iter().take(left) {
        n[i] += 1;
    }
    n
}

/// `n` distinct numbers of `0..total` (Floyd's algorithm), ascending.
fn floyd(total: u64, n: u64, st: &mut u64) -> Vec<u64> {
    let mut chosen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for j in (total - n)..total {
        let t = ((u128::from(splitmix(st)) * u128::from(j + 1)) >> 64) as u64;
        if !chosen.insert(t) {
            chosen.insert(j);
        }
    }
    let mut v: Vec<u64> = chosen.into_iter().collect();
    v.sort_unstable();
    v
}

/// F3: `cfg.sample` cells of the sweep that have an action, drawn by the seed and blind to the score: the strata (rule column × entry) get cells in proportion to their sizes, inside a stratum the cells are
/// uniform without replacement.
fn sample_cells(
    views: &[View],
    src: &Source,
    entries: &[Entry],
    eo: &EvalOpts,
    cfg: &Cfg,
) -> Result<Picked> {
    let (strata, lost, lost_strata) = strata_of(views, src, entries, eo);
    let sizes: Vec<u64> = strata.iter().map(|s| s.members.len()).collect();
    let population: u64 = sizes.iter().sum();
    let take = allocate(&sizes, cfg.sample as u64);
    let (mut cells, mut shapes) = (Vec::new(), Shapes::default());
    for (i, (st, &n)) in strata.iter().zip(&take).enumerate() {
        if n == 0 {
            continue;
        }
        let mut rng = cfg.seed ^ 0x5A3C_91E7_D2B4_6F08 ^ (i as u64 + 1).wrapping_mul(GOLDEN);
        for j in floyd(st.members.len(), n, &mut rng) {
            let id = st.members.id_at(j);
            let (exit, port) = src.cell_of(id, eo.side, eo.lat_ms)?;
            let act = shapes.act(st.kind, &exit);
            cells.push(Cell {
                rank: 0,
                id,
                real: VarOut::default(),
                exit,
                port,
                act,
            });
        }
    }
    cells.sort_by_key(|c| c.id);
    let taken = cells.len();
    Ok(Picked {
        cells,
        shapes: shapes.exits,
        scanned: 0,
        no_action: 0,
        sample: Some(SampleInfo {
            asked: cfg.sample,
            taken,
            population,
            strata: strata.len(),
            cells_without_action: lost,
            strata_without_action: lost_strata,
        }),
    })
}

fn check_aligned(views: &[View]) -> Result<(usize, usize)> {
    let (m, r) = (views[0].masks.len(), views[0].rules.names.len());
    if views
        .iter()
        .any(|v| v.masks.len() != m || v.rules.names.len() != r)
    {
        bail!("the windows have different numbers of entry lists or rule columns");
    }
    Ok((m, r))
}

/// What the pools of one action say, over the windows.
#[derive(Clone, Copy, Debug, Default)]
struct KeyStat {
    short: u64,
    need: u64,
    pool: u64,
    degenerate: bool,
}

fn stat_of(ps: &[Pool]) -> KeyStat {
    let sum = |f: &dyn Fn(&Pool) -> u64| ps.iter().map(f).sum::<u64>();
    KeyStat {
        short: sum(&Pool::short),
        need: sum(&|p| p.need.iter().map(|&x| u64::from(x)).sum()),
        pool: sum(&|p| p.pool.iter().map(|&x| u64::from(x)).sum()),
        degenerate: ps.iter().all(Pool::degenerate),
    }
}

/// The pools of the actions `ids` (one per window each), the actions spread over `threads` workers.
fn build_pools(
    ids: &[usize],
    keys: &[Act],
    views: &[View],
    shapes: &[ExitC],
    kernel: Kernel,
    threads: usize,
) -> Vec<Vec<Pool>> {
    let work = |kid: usize| -> Vec<Pool> {
        views
            .iter()
            .map(|v| match keys[kid] {
                Act::Mask { entry } => mask_pool(v, entry),
                Act::Rule {
                    rule,
                    donor,
                    list,
                    shape,
                } => rule_pool(v, (rule, donor), list, &shapes[shape], kernel),
            })
            .collect()
    };
    let n = threads.clamp(1, ids.len().max(1));
    if n == 1 {
        return ids.iter().map(|&k| work(k)).collect();
    }
    let parts: Vec<Vec<(usize, Vec<Pool>)>> = std::thread::scope(|s| {
        let work = &work;
        let hs: Vec<_> = (0..n)
            .map(|t| {
                s.spawn(move || {
                    ids.iter()
                        .enumerate()
                        .filter(|(i, _)| i % n == t)
                        .map(|(i, &k)| (i, work(k)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut out: Vec<Option<Vec<Pool>>> = vec![None; ids.len()];
    for (i, p) in parts.into_iter().flatten() {
        out[i] = Some(p);
    }
    out.into_iter().map(Option::unwrap_or_default).collect()
}

/// F4: the identity of the rows an action changes and of its pool: `key,window,kind,sym,level,sig_ms`.
fn push_ident(out: &mut String, kid: usize, views: &[View], ps: &[Pool]) {
    use std::fmt::Write;
    for (v, p) in views.iter().zip(ps) {
        let at = |r: u32| {
            let sg = &v.tb.sigs[r as usize];
            let sym =
                v.tb.meta
                    .syms
                    .get(usize::from(sg.sym))
                    .map_or("?", |x| x.as_str());
            (sym, sg.level, sg.sig_ms)
        };
        for &r in &p.need_rows {
            let (sym, level, ms) = at(r);
            let _ = writeln!(out, "{kid},{},need,{sym},{level},{ms}", v.tb.meta.window);
        }
        for it in &p.items {
            let (sym, level, ms) = at(it.row);
            let _ = writeln!(out, "{kid},{},pool,{sym},{level},{ms}", v.tb.meta.window);
        }
    }
}

/// The actions in blocks that fit `mem` bytes (the pools of the block and `draws` columns of each of its actions): `cost[k] = (bytes of the pools, bytes of one draw's columns and cells)`. A block is a run of
/// consecutive actions; its chunk is how many draws are made at once.
fn plan_blocks(cost: &[(u64, u64)], draws: usize, mem: u64) -> Vec<(Vec<usize>, usize)> {
    let d = draws as u64;
    let fits = |pool: u64, per: u64| pool.saturating_add(per.saturating_mul(d)) <= mem;
    let close = |keys: Vec<usize>, pool: u64, per: u64| {
        let chunk = (mem.saturating_sub(pool) / per.max(1)).clamp(1, d.max(1)) as usize;
        (keys, chunk)
    };
    let (mut out, mut cur) = (Vec::new(), Vec::new());
    let (mut pool, mut per) = (0u64, 0u64);
    for (k, &(p, c)) in cost.iter().enumerate() {
        if !cur.is_empty() && !fits(pool + p, per + c) {
            out.push(close(std::mem::take(&mut cur), pool, per));
            (pool, per) = (0, 0);
        }
        cur.push(k);
        pool += p;
        per += c;
    }
    if !cur.is_empty() {
        out.push(close(cur, pool, per));
    }
    out
}

/// One drawn column of an action in one window.
enum Col {
    Mask(Vec<u32>),
    Rule(Vec<i64>, Vec<i64>, Vec<i64>),
}

/// The columns of one draw, `[window][action of the block]`, and (for the panel) the subsets taken, `(action, window, ids)`.
struct Drawn {
    cols: Vec<Vec<Col>>,
    picks: Vec<(usize, usize, Vec<u32>)>,
}

fn make_draw(
    d: usize,
    views: &[View],
    pools: &[Vec<Pool>],
    (bkeys, keys): (&[usize], &[Act]),
    (st, n_panel): (&Streams, usize),
    (nums, scratch): (&mut Vec<Vec<u64>>, &mut Vec<(u64, u32)>),
) -> Drawn {
    let (mut cols, mut picks) = (Vec::with_capacity(views.len()), Vec::new());
    nums.resize_with(st.seeds.len(), Vec::new);
    for (vi, v) in views.iter().enumerate() {
        for (si, &sd) in st.seeds.iter().enumerate() {
            numbers(draw_seed(sd, d as u64, vi), v.tb.sigs.len(), &mut nums[si]);
        }
        let mut row = Vec::with_capacity(bkeys.len());
        for (bi, &kid) in bkeys.iter().enumerate() {
            let pool = &pools[bi][vi];
            let nm = &nums[st.slot[kid]];
            let num = |r: u32| nm[r as usize];
            if d < n_panel {
                let mut ids: Vec<u32> = Vec::new();
                pool.draw_by(num, scratch, |i| ids.push(i));
                picks.push((kid, vi, ids));
            }
            row.push(match keys[kid] {
                Act::Mask { entry } => {
                    let mut out = Vec::new();
                    draw_list_by(v, entry, pool, num, scratch, &mut out);
                    Col::Mask(out)
                }
                Act::Rule { donor, .. } => {
                    let (f, m, p) = draw_rule_by(v, donor, pool, num, scratch);
                    Col::Rule(f, m, p)
                }
            });
        }
        cols.push(row);
    }
    Drawn { cols, picks }
}

/// The columns of the draws `d0..d1`, the draws spread over `threads` workers (the draws are independent: a number is by (seed, draw, window, row)).
fn make_draws(
    (d0, d1): (usize, usize),
    views: &[View],
    pools: &[Vec<Pool>],
    ks: (&[usize], &[Act]),
    sp: (&Streams, usize),
    threads: usize,
) -> Vec<Drawn> {
    let n = threads.clamp(1, (d1 - d0).max(1));
    let work = |t: usize| -> Vec<(usize, Drawn)> {
        let (mut nums, mut scratch) = (Vec::new(), Vec::new());
        (d0..d1)
            .filter(|d| (d - d0) % n == t)
            .map(|d| {
                (
                    d,
                    make_draw(d, views, pools, ks, sp, (&mut nums, &mut scratch)),
                )
            })
            .collect()
    };
    let parts: Vec<Vec<(usize, Drawn)>> = if n == 1 {
        vec![work(0)]
    } else {
        std::thread::scope(|s| {
            let work = &work;
            let hs: Vec<_> = (0..n).map(|t| s.spawn(move || work(t))).collect();
            hs.into_iter()
                .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        })
    };
    let mut out: Vec<Option<Drawn>> = (d0..d1).map(|_| None).collect();
    for (d, dd) in parts.into_iter().flatten() {
        out[d - d0] = Some(dd);
    }
    out.into_iter()
        .map(|x| {
            x.unwrap_or(Drawn {
                cols: Vec::new(),
                picks: Vec::new(),
            })
        })
        .collect()
}

fn truncate_rules(v: &mut View, n: usize) {
    v.rules.names.truncate(n);
    v.rules.fire.truncate(n);
    v.rules.fill_ms.truncate(n);
    v.rules.fill_p.truncate(n);
}

/// Where the panel of the reference implementation goes.
pub fn panel_path(out: &std::path::Path) -> PathBuf {
    out.join("signull-panel.json")
}

/// Where the draws of the cells in draw order go (TK-1117, the input of the family null).
pub fn draws_path(out: &std::path::Path) -> PathBuf {
    out.join("signull-draws.json")
}

/// Where the identity of the rows of the pools goes.
pub fn ident_path(out: &std::path::Path) -> PathBuf {
    out.join("signull-ident.csv")
}

/// The null of the cells of the sweep's top list `top` (best first, `VarOut` of the sweep), or of a blind sample of its cells (`cfg.sample`). `views` get drawn mask lists and rule columns for the time of a
/// chunk of draws and are given back as they were.
pub fn run(
    views: &mut [View],
    src: &Source,
    top: &[VarOut],
    entries: &[Entry],
    eo: &EvalOpts,
    cfg: &Cfg,
) -> Result<SigNull> {
    let t0 = Instant::now();
    if cfg.draws == 0 {
        return Ok(SigNull::off("off (--signal-null-draws 0)".to_string()));
    }
    if views.is_empty() {
        bail!("no windows");
    }
    let (m_base, r_base) = check_aligned(views)?;
    let picked = if cfg.sample > 0 {
        sample_cells(views, src, entries, eo, cfg)?
    } else {
        pick_cells(views, src, top, entries, eo, cfg)?
    };
    let Picked {
        mut cells,
        shapes,
        scanned,
        no_action,
        sample,
    } = picked;
    if cells.is_empty() {
        return Ok(SigNull {
            scanned,
            no_action,
            draws: cfg.draws,
            seed: cfg.seed,
            stream: cfg.stream,
            sample,
            status: if cfg.sample > 0 {
                "не применимо: no cell of the sweep has a filter entry (`from=` line) or a rule exit with a timer column to draw from".to_string()
            } else {
                format!("не применимо: none of the {scanned} best rows of the sweep has a filter entry (`from=` line) or a rule exit with a timer column to draw from")
            },
            wall_s: t0.elapsed().as_secs_f64(),
            ..SigNull::default()
        });
    }
    // the real cells walked as a list: the cells that are in the sweep's top list must be the sweep's own results, bit for bit (the decoding of the cell and the list path are right); a sampled cell
    // outside the list has no sweep result to compare with, its walk is its real score
    let pairs: Vec<(ExitC, PortC)> = cells.iter().map(|c| (c.exit.clone(), c.port)).collect();
    let again = walk_list(views, &pairs, eo, eo.rung)?;
    let in_top: HashMap<u64, (usize, &VarOut)> = top
        .iter()
        .enumerate()
        .map(|(i, v)| (v.id, (i + 1, v)))
        .collect();
    for (c, a) in cells.iter_mut().zip(again) {
        if let Some(&(rank, t)) = in_top.get(&c.id) {
            if !same_vec(t, &a) {
                bail!(
                    "self-check: cell {} (rank {}) walked as a list differs from the sweep's result",
                    c.id,
                    rank
                );
            }
            c.rank = rank;
        }
        c.real = a;
    }
    // the actions of the cells, once each
    let kernel = eval::kernel_of(eo.rung);
    let mut keys: Vec<Act> = Vec::new();
    let mut key_of: HashMap<Act, usize> = HashMap::new();
    for c in &cells {
        key_of.entry(c.act).or_insert_with(|| {
            keys.push(c.act);
            keys.len() - 1
        });
    }
    let cell_key: Vec<usize> = cells.iter().map(|c| key_of[&c.act]).collect();
    // the stream of every action (TK-1117): its base seed under the code identity of the run and its column, and the end of the numbers it draws from; the rule axis has no column
    let streams: Vec<(u64, bool)> = keys
        .iter()
        .map(|a| match *a {
            Act::Mask { entry } => mask_stream(&entries[entry], cfg),
            Act::Rule { .. } => (stream_seed(cfg.seed, cfg.stream, ""), false),
        })
        .collect();
    let mut cells_of = vec![0u64; keys.len()];
    for &k in &cell_key {
        cells_of[k] += 1;
    }
    // memory of an action: its pools (an item and a row id per pool row) and, per draw, its column in every window and the draw's list entries of its cells
    let list_b = 3 * (std::mem::size_of::<ExitC>() + std::mem::size_of::<PortC>()) as u64 + 64;
    let cost: Vec<(u64, u64)> = keys
        .iter()
        .zip(&cells_of)
        .map(|(a, &n)| {
            let (rows, col) = views.iter().fold((0u64, 0u64), |(r, c), v| match a {
                Act::Mask { entry } => {
                    let n = v.masks[*entry].len() as u64;
                    (r + n, c + 4 * n)
                }
                Act::Rule { .. } => {
                    let n = v.tb.sigs.len() as u64;
                    (r + n, c + 24 * n)
                }
            });
            (16 * rows, col + n * list_b)
        })
        .collect();
    let blocks = plan_blocks(&cost, cfg.draws, cfg.mem_bytes);
    let k_all = cells.len();
    let mut res: Vec<CellRes> = cells
        .iter()
        .zip(&cell_key)
        .map(|(c, &kid)| CellRes {
            rank: c.rank,
            id: c.id,
            describe: src.describe(c.id),
            action: match c.act {
                Act::Mask { entry } => format!("mask en={}", entries[entry].id),
                Act::Rule { rule, donor, .. } => format!(
                    "rule {} ← timer {}",
                    views[0].rules.names[rule], views[0].rules.names[donor]
                ),
            },
            key: kid,
            real: eo.rank.score(&c.real),
            null: Vec::with_capacity(cfg.draws),
            by_draw: Vec::new(),
            ge: 0,
            short: 0,
            degenerate: false,
            need: 0,
            pool: 0,
            twin: None,
        })
        .collect();
    let mut best_null: Vec<f64> = vec![f64::NEG_INFINITY; cfg.draws];
    let mut outs: Vec<VarOut> = if cfg.keep {
        vec![VarOut::default(); cfg.draws * k_all]
    } else {
        Vec::new()
    };
    let mut ident = cfg
        .ident
        .then(|| String::from("key,window,kind,sym,level,sig_ms\n"));
    let n_panel = cfg.panel_draws.min(cfg.draws);
    let mut panel_keys: Vec<serde_json::Value> = Vec::new();
    let mut panel_recs: Vec<Vec<serde_json::Value>> = vec![Vec::new(); n_panel];
    let (mut chunks, mut verified) = (0usize, 0usize);
    let mut split = Split::default();
    for (bkeys, chunk) in &blocks {
        // the pools of the block's actions in every window (parallel over the actions)
        let t = Instant::now();
        let mut pools = build_pools(bkeys, &keys, views, &shapes, kernel, eo.threads);
        for (bi, &kid) in bkeys.iter().enumerate() {
            pools[bi].iter_mut().for_each(|p| p.rev = streams[kid].1);
        }
        let block_streams = Streams::of(bkeys, &streams);
        split.pools += t.elapsed().as_secs_f64();
        let mut bpos = vec![usize::MAX; keys.len()];
        for (bi, &kid) in bkeys.iter().enumerate() {
            bpos[kid] = bi;
            let st = stat_of(&pools[bi]);
            for (ci, r) in res.iter_mut().enumerate() {
                if cell_key[ci] == kid {
                    (r.short, r.need, r.pool, r.degenerate) =
                        (st.short, st.need, st.pool, st.degenerate);
                }
            }
            if let Some(out) = ident.as_mut() {
                push_ident(out, kid, views, &pools[bi]);
            }
            if n_panel > 0 {
                panel_keys.push(json!({
                    "key": kid,
                    "action": format!("{:?}", keys[kid]),
                    "seed": streams[kid].0,
                    "rev": streams[kid].1,
                    "windows": pools[bi].iter().map(|p| json!({
                        "items": p.items.iter().map(|it| json!([it.id, it.row, it.s])).collect::<Vec<_>>(),
                        "need": p.need.iter().enumerate().filter(|x| *x.1 > 0).map(|(s, &n)| json!([s, n])).collect::<Vec<_>>(),
                        "pool": p.pool.iter().enumerate().filter(|x| *x.1 > 0).map(|(s, &n)| json!([s, n])).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                }));
            }
        }
        let bcells: Vec<usize> = (0..k_all)
            .filter(|&ci| bpos[cell_key[ci]] != usize::MAX)
            .collect();
        let kb = bcells.len();
        // the twin of a rule: the timer on every signal it changes
        if bcells
            .iter()
            .any(|&ci| matches!(cells[ci].act, Act::Rule { .. }))
        {
            let t = Instant::now();
            let mut col_of = vec![usize::MAX; keys.len()];
            for (bi, &kid) in bkeys.iter().enumerate() {
                if let Act::Rule { donor, .. } = keys[kid] {
                    col_of[kid] = views[0].rules.names.len();
                    for (vi, v) in views.iter_mut().enumerate() {
                        let (f, m, p) = draw_rule(v, donor, &pools[bi][vi], None);
                        v.rules.names.push(format!("twin{kid}"));
                        v.rules.fire.push(f);
                        v.rules.fill_ms.push(m);
                        v.rules.fill_p.push(p);
                    }
                }
            }
            let ruled: Vec<usize> = bcells
                .iter()
                .copied()
                .filter(|&ci| matches!(cells[ci].act, Act::Rule { .. }))
                .collect();
            let list: Vec<(ExitC, PortC)> = ruled
                .iter()
                .map(|&ci| {
                    let mut e = cells[ci].exit.clone();
                    e.rule = Some(col_of[cell_key[ci]]);
                    (e, cells[ci].port)
                })
                .collect();
            let tw = walk_list(views, &list, eo, eo.rung);
            for v in views.iter_mut() {
                truncate_rules(v, r_base);
            }
            for (&ci, w) in ruled.iter().zip(tw?) {
                res[ci].twin = Some(eo.rank.score(&w));
            }
            split.twin += t.elapsed().as_secs_f64();
        }
        let (mut d0, mut verified_b) = (0usize, 0usize);
        while d0 < cfg.draws {
            let d1 = (d0 + chunk).min(cfg.draws);
            // the drawn columns of this chunk, in every window, in the same order; the numbers of the rows are made once per (draw, window) for every action, the draws on all the threads
            let t = Instant::now();
            let (mut n_m, mut n_r) = (0usize, 0usize);
            let mut col = vec![vec![0usize; d1 - d0]; bkeys.len()];
            let drawn = make_draws(
                (d0, d1),
                views,
                &pools,
                (bkeys, &keys),
                (&block_streams, n_panel),
                eo.threads,
            );
            for (i, dd) in drawn.into_iter().enumerate() {
                let d = d0 + i;
                for (vi, row) in dd.cols.into_iter().enumerate() {
                    for (bi, c) in row.into_iter().enumerate() {
                        let v = &mut views[vi];
                        match c {
                            Col::Mask(out) => v.masks.push(out),
                            Col::Rule(f, m, p) => {
                                v.rules.names.push(format!("null{}_{d}", bkeys[bi]));
                                v.rules.fire.push(f);
                                v.rules.fill_ms.push(m);
                                v.rules.fill_p.push(p);
                            }
                        }
                    }
                }
                for (kid, vi, picks) in dd.picks {
                    panel_recs[d].push(json!({"key": kid, "window": vi, "picks": picks}));
                }
                for (bi, &kid) in bkeys.iter().enumerate() {
                    col[bi][d - d0] = match keys[kid] {
                        Act::Mask { .. } => {
                            n_m += 1;
                            m_base + n_m - 1
                        }
                        Act::Rule { .. } => {
                            n_r += 1;
                            r_base + n_r - 1
                        }
                    };
                }
            }
            split.draw += t.elapsed().as_secs_f64();
            // the cells of every draw: the real cell with its column replaced by the drawn one
            let mut list: Vec<(ExitC, PortC)> = Vec::with_capacity((d1 - d0) * kb);
            for d in d0..d1 {
                for &ci in &bcells {
                    let c = &cells[ci];
                    let at = col[bpos[cell_key[ci]]][d - d0];
                    let (mut e, mut p) = (c.exit.clone(), c.port);
                    match c.act {
                        Act::Mask { .. } => p.mask = at as u16,
                        Act::Rule { .. } => e.rule = Some(at),
                    }
                    list.push((e, p));
                }
            }
            let t = Instant::now();
            let walked = walk_list(views, &list, eo, eo.rung);
            split.walk += t.elapsed().as_secs_f64();
            // the first draws of the block once more on the reference kernel
            let t = Instant::now();
            let check = match &walked {
                Ok(_) if verified_b < cfg.verify => {
                    let nv = (cfg.verify - verified_b).min(d1 - d0) * kb;
                    Some(walk_list(views, &list[..nv], eo, 1).map(|r| (r, nv)))
                }
                _ => None,
            };
            split.verify += t.elapsed().as_secs_f64();
            for v in views.iter_mut() {
                v.masks.truncate(m_base);
                truncate_rules(v, r_base);
            }
            let walked = walked?;
            if let Some(r) = check {
                let (r, nv) = r?;
                for (i, (a, b)) in walked.iter().zip(&r).enumerate() {
                    if !same_vec(a, b) {
                        bail!(
                            "verify: draw {} cell {} differs between rung {} and the reference kernel",
                            d0 + i / kb,
                            bcells[i % kb],
                            eo.rung
                        );
                    }
                }
                verified_b += nv / kb;
            }
            for (i, w) in walked.iter().enumerate() {
                let (d, ci) = (d0 + i / kb, bcells[i % kb]);
                let sc = eo.rank.score(w);
                res[ci].null.push(sc);
                if sc > best_null[d] {
                    best_null[d] = sc;
                }
                if cfg.keep {
                    outs[d * k_all + ci] = w.clone();
                }
            }
            d0 = d1;
            chunks += 1;
        }
        verified = verified.max(verified_b);
    }
    for r in res.iter_mut() {
        r.ge = r.null.iter().filter(|&&x| x >= r.real).count();
        r.by_draw = r.null.clone();
        r.null.sort_by(f64::total_cmp);
    }
    let best_real = res.iter().map(|r| r.real).fold(f64::NEG_INFINITY, f64::max);
    let best_ge = best_null.iter().filter(|&&x| x >= best_real).count();
    let best_by_draw = best_null.clone();
    best_null.sort_by(f64::total_cmp);
    let panel = (n_panel > 0).then(|| {
        json!({
            "seed": cfg.seed,
            "keys": panel_keys,
            "draws": panel_recs.iter().enumerate().map(|(d, rec)| json!({"draw": d, "picks": rec})).collect::<Vec<_>>(),
        })
    });
    let (n_short, n_deg) = (
        res.iter().filter(|r| r.short > 0).count(),
        res.iter().filter(|r| r.degenerate).count(),
    );
    Ok(SigNull {
        draws: cfg.draws,
        seed: cfg.seed,
        stream: cfg.stream,
        leader: res.first().is_some_and(|r| r.rank == 1) && sample.is_none(),
        status: format!(
            "done, {n_short} of {} cells short, {n_deg} degenerate",
            res.len()
        ),
        cells: res,
        scanned,
        no_action,
        sample,
        best_real,
        best_null,
        best_by_draw,
        best_ge,
        verified,
        wall_s: t0.elapsed().as_secs_f64(),
        chunks,
        blocks: blocks.len(),
        split,
        panel,
        ident,
        outs,
    })
}
