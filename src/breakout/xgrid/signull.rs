//! TK-1112 part D, the critic's null on the mask and rule axes (`docs/research/reviews/tk1108-turbo-critic-plugin-2026-12-15.md` §3 row D and §4), built on RULEBOOK §3's same-count null (`tools/p42/affected.py`,
//! В-267): an action is judged against a null of the SAME COUNT of signals per stratum, drawn at random.
//!
//! * a mask action (an entry line `from=<config> fa=… fo=… fv=…`, TK-1112 part B) drops `d` signals in a stratum; a draw drops `d` signals drawn at random among the rows the filter could have dropped (the rows
//!   of the entry's list that were in no dropped form before the filter), as one more mask column (`View::masks`) — the walk then reads it as it reads the real filter, `fu` included;
//! * a rule action (an exit with a fire column `xr=<name>`) AFFECTS `c` signals in a stratum — the signals whose outcome under the cell's exit config differs with the rule and without it (the house null's
//!   «affected» setups, `affected.py`); a draw affects `c` signals drawn at random among the rows the timer column of the same age (`timer_ent_<T>s`, the nearest to the median age of the rule's fires, 8 of them
//!   are made by `xcols`) affects under the same exit config, as one more rule column (`View::rules`) holding the timer's fire and fill on the drawn rows and «never» elsewhere. A rule that fires on every signal
//!   but changes the outcome of a part of them is drawn by that part.
//!
//! A stratum is a month bucket of a window (`View::bucket`, 255 and the 17th bucket included): the count per window and month is reproduced exactly, so the count per month is. A draw is exact Algorithm S
//! (selection sampling: item `j` of a pool of `P` with `n` still to take is taken with probability `n / (P − j)`) over the pool rows in table order, one splitmix64 number per pool row, seeded by (seed, draw,
//! window, action): the same subset on any machine, any thread count, any chunking, and a reference implementation of 20 lines (`tools/p42/tk1112/signull_reference.py`) draws the same subsets.
//!
//! Scoring is the sweep's own: the draw cell is the real cell (same exit config, same portfolio keys) with the real column replaced by the drawn one, walked by the evaluator on the same views, and scored by
//! the sweep's rank (`Rank`, `sum16` by default). The statistic of a cell is its p value `(1 + #{draws ≥ real}) / (draws + 1)`; over the `K` best applicable cells of the sweep the place of the best real
//! row among the best rows of the draws (`best`) — the cell-level reading of the record's «place of the sweep's best row among the best rows of the draws». The whole sweep per draw is not made (it costs
//! one sweep a draw, ≈ 40 s of the sweep of TK-1110 R1 each): `K` cells are walked per draw, each draw costs walks only (the kernels' work of the real run is the same rows).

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
    /// Cells of the sweep's top list (the best applicable ones) the null judges, at least 1.
    pub cells: usize,
    /// The first `verify` draws are walked a second time on the reference kernel (rung 1) and compared bit for bit.
    pub verify: usize,
    /// Memory the drawn columns of a chunk of draws may take, bytes.
    pub mem_bytes: u64,
    /// The first `panel_draws` draws (the subsets drawn) are written to `<out>/signull-panel.json`, with the pools they come from: the stored panel of the reference implementation.
    pub panel_draws: usize,
    /// How many rows of the top list are looked at for applicable cells.
    pub scan: usize,
    /// Keep the walked results of every draw (`SigNull::outs`), for the tests.
    pub keep: bool,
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
        }
    }
}

/// What an action of a cell is: the filter of an entry (`Mask`), or the rule of its exit (`Rule`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    /// The `from=` entry (an index into the run's entries and `View::masks`).
    Mask { entry: usize },
    /// The rule column `rule`, the timer column `donor` it is replaced by, the entry list (`View::masks`) the rows are taken from (`None`: every row of the table), and the cell it belongs to (the affected
    /// rows depend on the cell's exit config, so every rule cell has a pool of its own).
    Rule {
        rule: usize,
        donor: usize,
        list: Option<usize>,
        cell: usize,
    },
}

/// The rows a draw takes from in one window, by stratum: the pool (item id, stratum) in table order, how many the real action takes per stratum (`need`) and how many rows the pool has (`pool`).
#[derive(Clone, Debug)]
pub struct Pool {
    pub items: Vec<(u32, u8)>,
    pub need: [u32; STRATA],
    pub pool: [u32; STRATA],
}

impl Default for Pool {
    fn default() -> Pool {
        Pool {
            items: Vec::new(),
            need: [0; STRATA],
            pool: [0; STRATA],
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

    /// One draw: `need` rows of every stratum (`min(need, pool)`), uniformly without replacement, `take(item)` for each, in pool order. Algorithm S with one splitmix64 number per pool row (`below`
    /// without rejection: `⌊x · left / 2⁶⁴⌋`).
    pub fn draw(&self, seed: u64, mut take: impl FnMut(u32)) {
        let mut left = self.pool;
        let mut need = self.need;
        for (n, &p) in need.iter_mut().zip(&self.pool) {
            *n = (*n).min(p);
        }
        let mut st = seed;
        for &(item, s) in &self.items {
            let s = usize::from(s);
            let x = splitmix(&mut st);
            let k = ((u128::from(x) * u128::from(left[s])) >> 64) as u32;
            if k < need[s] {
                need[s] -= 1;
                take(item);
            }
            left[s] -= 1;
        }
    }
}

/// The seed of the stream of draw `d` in window `v` for action `key`.
pub fn draw_seed(seed: u64, d: u64, v: usize, key: usize) -> u64 {
    seed ^ (d + 1).wrapping_mul(0xA24B_AED4_963E_E407)
        ^ (v as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (key as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93)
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
            p.items.push((k as u32, s));
            p.pool[usize::from(s)] += 1;
            p.need[usize::from(s)] += u32::from(dropped);
        }
    }
    p
}

/// The list of the entry with one draw of the filter: the filter's own drops are taken back (their rows are as the batch config has them) and `need` rows of the pool carry the dropped form.
pub fn draw_list(v: &View, entry: usize, pool: &Pool, seed: u64, out: &mut Vec<u32>) {
    out.clear();
    let filt = &v.filt[entry];
    out.extend(v.masks[entry].iter().map(|&x| {
        if bit(filt, (x >> 2) as usize) {
            x & !(MR_DROP | MR_WOULD)
        } else {
            x
        }
    }));
    pool.draw(seed, |k| out[k as usize] |= MR_DROP | MR_WOULD);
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
/// the rows the real rule changes (by stratum), `pool` the rows the timer changes.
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
        if timer {
            p.items.push((r as u32, s));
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

/// The three arrays of a rule column drawn: the timer's `(fire, fill_ms, fill_p)` on the drawn rows (all pool rows when `all`: the twin), «never» elsewhere.
pub fn draw_rule(
    v: &View,
    donor: usize,
    pool: &Pool,
    seed: Option<u64>,
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let n = v.tb.sigs.len();
    let (mut f, mut m, mut pr) = (vec![i64::MAX; n], vec![i64::MAX; n], vec![0i64; n]);
    let mut put = |r: u32| {
        let r = r as usize;
        f[r] = v.rules.fire[donor][r];
        m[r] = v.rules.fill_ms[donor][r];
        pr[r] = v.rules.fill_p[donor][r];
    };
    match seed {
        Some(s) => pool.draw(s, &mut put),
        None => pool.items.iter().for_each(|&(r, _)| put(r)),
    }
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

/// A cell the null judges: a row of the sweep's top list with an action.
struct Cell {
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
    pub rank: usize,
    pub id: u64,
    pub describe: String,
    pub action: String,
    pub real: f64,
    /// The draws' scores, ascending.
    pub null: Vec<f64>,
    pub ge: usize,
    /// Signals the real action takes that the pool has no room for, per draw (the draws take the whole stratum there).
    pub short: u64,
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
}

#[derive(Clone, Debug, Default)]
pub struct SigNull {
    pub draws: usize,
    pub seed: u64,
    pub cells: Vec<CellRes>,
    /// Rows of the top list looked at and the ones among them without an action.
    pub scanned: usize,
    pub no_action: usize,
    /// Whether the best row of the sweep is among the cells.
    pub leader: bool,
    /// The best real score among the cells, and for each draw the best score among the cells (ascending).
    pub best_real: f64,
    pub best_null: Vec<f64>,
    pub best_ge: usize,
    pub verified: usize,
    pub status: String,
    pub wall_s: f64,
    pub chunks: usize,
    pub panel: Option<serde_json::Value>,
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

    pub fn to_json(&self) -> serde_json::Value {
        let cells: Vec<_> = self
            .cells
            .iter()
            .map(|c| {
                json!({
                    "rank_in_sweep": c.rank,
                    "variant_id": c.id,
                    "describe": c.describe,
                    "action": c.action,
                    "real_score": c.real,
                    "null_p50": pctl(&c.null, 50),
                    "null_p95": pctl(&c.null, 95),
                    "null_max": c.null.last(),
                    "draws_ge_real": c.ge,
                    "p": c.p(),
                    "real_minus_null_p50": c.real - pctl(&c.null, 50),
                    "signals_the_action_changes": c.need,
                    "signals_in_the_pool": c.pool,
                    "short_signals_per_draw": c.short,
                    "twin_timer_on_all": c.twin,
                })
            })
            .collect();
        let mut j = json!({
            "status": self.status,
            "kind": "same-count month-stratified signal-level null (RULEBOOK §3, record tk1108-turbo-critic-plugin §3 row D / §4)",
            "draws": self.draws,
            "seed": self.seed,
            "strata": "window × month bucket",
            "rows_scanned_in_top_list": self.scanned,
            "rows_without_action": self.no_action,
            "best_row_of_the_sweep_is_judged": self.leader,
            "cells": cells,
            "verified_draws_on_reference_kernel": self.verified,
            "chunks": self.chunks,
            "wall_s": self.wall_s,
        });
        if self.applicable() {
            j["best_of_cells"] = json!({
                "real_best": self.best_real,
                "null_best_p50": pctl(&self.best_null, 50),
                "null_best_p95": pctl(&self.best_null, 95),
                "draws_ge_real": self.best_ge,
                "p": self.best_p(),
            });
        }
        j
    }

    pub fn text(&self) -> String {
        let mut s = format!(
            "signal-level null (same count per window × month, {} draws, seed {}): {}\n",
            self.draws, self.seed, self.status
        );
        if self.applicable() && !self.leader {
            s.push_str(&format!(
                "  the best row of the sweep has no filter entry and no rule: not judged; the first row with an action is rank {} ({} of the {} rows looked at have none)\n",
                self.cells[0].rank, self.no_action, self.scanned
            ));
        }
        for c in &self.cells {
            s.push_str(&format!(
                "  rank {} id {} [{}] {}: real {:.3}, draws p50 {:.3} p95 {:.3} max {:.3}, {} of {} draws ≥ real, p {:.4}; the action changes {} signals, the pool holds {} (short {}){}\n",
                c.rank,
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
                c.need,
                c.pool,
                c.short,
                c.twin.map_or(String::new(), |t| format!("; the timer on every signal it changes: {t:.3}")),
            ));
        }
        if self.applicable() && self.cells.len() > 1 {
            s.push_str(&format!(
                "  best of {} cells: real {:.3}, best of the draws p50 {:.3} p95 {:.3}, {} of {} ≥ real, p {:.4}\n",
                self.cells.len(),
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
    cells: Vec<(ExitC, PortC)>,
    eo: &EvalOpts,
    rung: u8,
) -> Result<Vec<VarOut>> {
    let n = cells.len();
    let (exits, ports): (Vec<ExitC>, Vec<PortC>) = cells.into_iter().unzip();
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

/// The cells of the top list the null can judge: the first `cfg.cells` rows (of the first `cfg.scan`) with a mask or a rule action.
fn pick_cells(
    views: &[View],
    src: &Source,
    top: &[VarOut],
    entries: &[Entry],
    eo: &EvalOpts,
    cfg: &Cfg,
) -> Result<(Vec<Cell>, usize, usize)> {
    let (mut cells, mut scanned, mut none) = (Vec::new(), 0, 0);
    for (rank, v) in top.iter().enumerate().take(cfg.scan) {
        if cells.len() >= cfg.cells.max(1) {
            break;
        }
        scanned += 1;
        let (exit, port) = src.cell_of(v.id, eo.side, eo.lat_ms)?;
        let filtered = entries
            .get(usize::from(port.mask))
            .is_some_and(|e| e.from.is_some())
            && views
                .iter()
                .all(|w| w.filt.get(usize::from(port.mask)).is_some());
        let act = if filtered {
            Some(Act::Mask {
                entry: usize::from(port.mask),
            })
        } else if let Some(rule) = exit.rule {
            let list = (!views[0].masks.is_empty()).then_some(usize::from(port.mask));
            donor_of(views, rule, list).map(|(donor, _)| Act::Rule {
                rule,
                donor,
                list,
                cell: cells.len(),
            })
        } else {
            None
        };
        match act {
            Some(act) => cells.push(Cell {
                rank: rank + 1,
                id: v.id,
                real: v.clone(),
                exit,
                port,
                act,
            }),
            None => none += 1,
        }
    }
    Ok((cells, scanned, none))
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

/// The null of the cells of the sweep's top list `top` (best first, `VarOut` of the sweep). `views` get drawn mask lists and rule columns for the time of a chunk of draws and are given back as they were.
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
    let (cells, scanned, no_action) = pick_cells(views, src, top, entries, eo, cfg)?;
    if cells.is_empty() {
        return Ok(SigNull {
            scanned,
            no_action,
            draws: cfg.draws,
            seed: cfg.seed,
            status: format!(
                "не применимо: none of the {scanned} best rows of the sweep has a filter entry (`from=` line) or a rule exit with a timer column to draw from"
            ),
            wall_s: t0.elapsed().as_secs_f64(),
            ..SigNull::default()
        });
    }
    // the real cells walked again as a list must be the sweep's own results, bit for bit: the decoding of the cell and the list path are right
    let again = walk_list(
        views,
        cells.iter().map(|c| (c.exit.clone(), c.port)).collect(),
        eo,
        eo.rung,
    )?;
    for (c, a) in cells.iter().zip(&again) {
        if !same_vec(&c.real, a) {
            bail!(
                "self-check: cell {} (rank {}) walked as a list differs from the sweep's result",
                c.id,
                c.rank
            );
        }
    }
    // the actions of the cells, once each, and their pools by window
    let kernel = eval::kernel_of(eo.rung);
    let mut keys: Vec<Act> = Vec::new();
    for c in &cells {
        if !keys.contains(&c.act) {
            keys.push(c.act);
        }
    }
    let key_of: HashMap<Act, usize> = keys.iter().enumerate().map(|(i, a)| (*a, i)).collect();
    let pools: Vec<Vec<Pool>> = keys
        .iter()
        .map(|a| {
            views
                .iter()
                .map(|v| match *a {
                    Act::Mask { entry } => mask_pool(v, entry),
                    Act::Rule {
                        rule,
                        donor,
                        list,
                        cell,
                    } => rule_pool(v, (rule, donor), list, &cells[cell].exit, kernel),
                })
                .collect()
        })
        .collect();
    // memory of one draw: its column of every action in every window
    let per_draw: u64 = keys
        .iter()
        .map(|a| {
            views
                .iter()
                .map(|v| match a {
                    Act::Mask { entry } => 4 * v.masks[*entry].len() as u64,
                    Act::Rule { .. } => 24 * v.tb.sigs.len() as u64,
                })
                .sum::<u64>()
        })
        .sum::<u64>()
        .max(1);
    let chunk = ((cfg.mem_bytes / per_draw).max(1) as usize).min(cfg.draws);
    let k = cells.len();
    let mut res: Vec<CellRes> = cells
        .iter()
        .map(|c| {
            let ps = &pools[key_of[&c.act]];
            CellRes {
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
                real: eo.rank.score(&c.real),
                null: Vec::with_capacity(cfg.draws),
                ge: 0,
                short: ps.iter().map(Pool::short).sum(),
                need: ps
                    .iter()
                    .map(|p| p.need.iter().map(|&x| u64::from(x)).sum::<u64>())
                    .sum(),
                pool: ps
                    .iter()
                    .map(|p| p.pool.iter().map(|&x| u64::from(x)).sum::<u64>())
                    .sum(),
                twin: None,
            }
        })
        .collect();
    let mut best_null: Vec<f64> = Vec::with_capacity(cfg.draws);
    let mut outs: Vec<VarOut> = Vec::new();
    let mut panel_draws: Vec<serde_json::Value> = Vec::new();
    // the twin of a rule: the timer on every signal it fires on
    if keys.iter().any(|a| matches!(a, Act::Rule { .. })) {
        let mut col_of = vec![usize::MAX; keys.len()];
        for (kid, a) in keys.iter().enumerate() {
            if let Act::Rule { donor, .. } = *a {
                col_of[kid] = views[0].rules.names.len();
                for (vi, v) in views.iter_mut().enumerate() {
                    let (f, m, p) = draw_rule(v, donor, &pools[kid][vi], None);
                    v.rules.names.push(format!("twin{kid}"));
                    v.rules.fire.push(f);
                    v.rules.fill_ms.push(m);
                    v.rules.fill_p.push(p);
                }
            }
        }
        let tw = walk_list(
            views,
            cells
                .iter()
                .filter(|c| matches!(c.act, Act::Rule { .. }))
                .map(|c| {
                    let mut e = c.exit.clone();
                    e.rule = Some(col_of[key_of[&c.act]]);
                    (e, c.port)
                })
                .collect(),
            eo,
            eo.rung,
        );
        for v in views.iter_mut() {
            truncate_rules(v, r_base);
        }
        let tw = tw?;
        let mut it = tw.iter();
        for (c, r) in cells.iter().zip(res.iter_mut()) {
            if matches!(c.act, Act::Rule { .. }) {
                r.twin = it.next().map(|v| eo.rank.score(v));
            }
        }
    }
    let (mut d0, mut chunks, mut verified) = (0usize, 0usize, 0usize);
    while d0 < cfg.draws {
        let d1 = (d0 + chunk).min(cfg.draws);
        // the drawn columns of this chunk, in every window, in the same order
        let (mut n_m, mut n_r) = (0usize, 0usize);
        let mut col = vec![vec![0usize; d1 - d0]; keys.len()];
        for d in d0..d1 {
            let mut rec: Vec<serde_json::Value> = Vec::new();
            for (kid, a) in keys.iter().enumerate() {
                for (vi, v) in views.iter_mut().enumerate() {
                    let seed = draw_seed(cfg.seed, d as u64, vi, kid);
                    let pool = &pools[kid][vi];
                    if d < cfg.panel_draws {
                        let mut picks: Vec<u32> = Vec::new();
                        pool.draw(seed, |i| picks.push(i));
                        rec.push(json!({"key": kid, "window": vi, "picks": picks}));
                    }
                    match *a {
                        Act::Mask { entry } => {
                            let mut out = Vec::new();
                            draw_list(v, entry, pool, seed, &mut out);
                            v.masks.push(out);
                        }
                        Act::Rule { donor, .. } => {
                            let (f, m, p) = draw_rule(v, donor, pool, Some(seed));
                            v.rules.names.push(format!("null{kid}_{d}"));
                            v.rules.fire.push(f);
                            v.rules.fill_ms.push(m);
                            v.rules.fill_p.push(p);
                        }
                    }
                }
                col[kid][d - d0] = match a {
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
            if d < cfg.panel_draws {
                panel_draws.push(json!({"draw": d, "picks": rec}));
            }
        }
        // the cells of every draw: the real cell with its column replaced by the drawn one
        let mut list: Vec<(ExitC, PortC)> = Vec::with_capacity((d1 - d0) * k);
        for d in d0..d1 {
            for c in &cells {
                let at = col[key_of[&c.act]][d - d0];
                let (mut e, mut p) = (c.exit.clone(), c.port);
                match c.act {
                    Act::Mask { .. } => p.mask = at as u16,
                    Act::Rule { .. } => e.rule = Some(at),
                }
                list.push((e, p));
            }
        }
        let walked = walk_list(views, list.clone(), eo, eo.rung);
        // the first draws once more on the reference kernel
        let check = match &walked {
            Ok(w) if verified < cfg.verify => {
                let nv = (cfg.verify - verified).min(d1 - d0) * k;
                Some(walk_list(views, list[..nv].to_vec(), eo, 1).map(|r| (r, nv)))
            }
            _ => None,
        };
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
                        d0 + i / k,
                        i % k,
                        eo.rung
                    );
                }
            }
            verified += nv / k;
        }
        for (i, w) in walked.iter().enumerate() {
            res[i % k].null.push(eo.rank.score(w));
        }
        if cfg.keep {
            outs.extend(walked.iter().cloned());
        }
        for dd in 0..d1 - d0 {
            let b = (0..k)
                .map(|ci| eo.rank.score(&walked[dd * k + ci]))
                .fold(f64::NEG_INFINITY, f64::max);
            best_null.push(b);
        }
        d0 = d1;
        chunks += 1;
    }
    for r in res.iter_mut() {
        r.ge = r.null.iter().filter(|&&x| x >= r.real).count();
        r.null.sort_by(f64::total_cmp);
    }
    let best_real = res.iter().map(|r| r.real).fold(f64::NEG_INFINITY, f64::max);
    let best_ge = best_null.iter().filter(|&&x| x >= best_real).count();
    best_null.sort_by(f64::total_cmp);
    let panel = (cfg.panel_draws > 0).then(|| {
        json!({
            "seed": cfg.seed,
            "keys": keys.iter().enumerate().map(|(kid, a)| json!({
                "key": kid,
                "action": format!("{a:?}"),
                "windows": pools[kid].iter().map(|p| json!({
                    "items": p.items,
                    "need": p.need.iter().enumerate().filter(|x| *x.1 > 0).map(|(s, &n)| json!([s, n])).collect::<Vec<_>>(),
                    "pool": p.pool.iter().enumerate().filter(|x| *x.1 > 0).map(|(s, &n)| json!([s, n])).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "draws": panel_draws,
        })
    });
    Ok(SigNull {
        draws: cfg.draws,
        seed: cfg.seed,
        leader: res.first().is_some_and(|r| r.rank == 1),
        cells: res,
        scanned,
        no_action,
        best_real,
        best_null,
        best_ge,
        verified,
        status: "done".to_string(),
        wall_s: t0.elapsed().as_secs_f64(),
        chunks,
        panel,
        outs,
    })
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
