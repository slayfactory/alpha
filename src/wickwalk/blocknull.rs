//! TK-1125: the BLOCK null of the coin levers (critic record `tk1125-critic-2026-12-18-coin-levers.md`, F1), in the walker's crate.
//!
//! Owner: «ты тестил стоп торговлю, шортлист, стоп лист …» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».
//! A coin lever refuses whole coin-periods (a pause, the rest of the month after a bar, the runs of coin-hours a floor refuses). The scattered nulls (`wicknull`, `selnull`) thin fills one by one over all coins and all time, so their p5 sits close to the
//! base: they credit a lever with what ANY block of the same shape on the same coin would do. This null refuses RANDOM coin-periods of the same shape instead: per draw, every block the lever cell fired on a coin (its pauses with their lengths,
//! the bar with its remaining-month length, the runs of consecutive refused coin-hours of a floor) is re-placed at a uniform random start in the coin's ACTIVE time of the part (the union of its windows' tape spans: a coin trades only
//! there, and the lever's own blocks start where the coin trades; critic G1), wrapping at the month's end, and the fills of the BASE cell that enter inside a re-placed block are refused. The report prints the refused fills of the lever cell
//! (`gate.f64`) next to the null's p5 / p50 / p95 of refused fills; a part where the null's p50 is below half of the cell's is «size unmatched» and does not count toward below-null.
//!
//! * One pattern per draw for ALL parts: the start of the j-th block of a coin is a function of (draw, coin symbol, j) alone (a fraction of the coin's active time, mapped into each part's own active spans), so the parts (2 bases x 4 grid phases of the same month) see the same random pattern, as a real lever does;
//! * a pass over the STORED rows of the base cell: the base cell is walked once per part, the marks of every fill are made once, a draw adds the marks of the kept fills of the coins that lose a fill (the others keep the base's drawdown) and
//!   scans only the seconds some fill touches (the walker's own dense scan over the whole month is the same sum with the zero seconds left out: the base drawdown of every coin is checked equal to `m.f64` of the walk);
//! * the lever cell re-walks (a refused rung moves the rung stop) and the null thins stored rows: the two are not the same mechanics (the prereg says so).
//!
//! The statistics per draw are those of the thesis (`Eval`): the parts that pass (the worst coin's MTM drawdown ex-UAI below the base's, money >= 90 % of the base's ex-UAI and all coins; a base with money <= 0 asks only money >= the base's), the
//! coins that carry (in the passing parts) or raise (in any part) the drawdown, the coin count whose mean change over the parts is a fall / a rise of >= 1 pp with a sign test, the count again without PTBUSDT. `q` = the share of draws that pass the thesis counts: the chance a random block pattern does what the cell did.
//!
//! `alpha-wick blocknull --runs RUNS.tsv --cells CELLS.tsv --base S --test CELL[,CELL…] --out DIR [--seeds 1000] [--seed 7] [--threads N] [--synthetic N,H]`: the caches and fills of a part are read, and the base walked, ONCE for all the test cells; the result of a cell is in `DIR/<cell>/`;
//! RUNS.tsv = `label <TAB> fills <TAB> cache [<TAB> walk dir with m.f64 / rows.f64 / blocks.f64 / cells.txt]`. `--synthetic N,H` = N pauses of H hours per coin at fixed pseudo-random starts instead of the cell's blocks (timing runs: no lever result is read).

use super::cache::{self, WinCache};
use super::io::{read_cells, read_fills, Cell, FillRow, FillsFile};
use super::kernel::{centre_tau, stack_walk_off, Window, POS, P_OFFD};
use super::mtm::{window_closes, MK_BPS};
use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use super::run::{group, natr_k, prepare, Prep, LAT};
use super::selnull::{dims, par_map};
use super::tables::UAI;
use crate::wicknull::stats::percentile;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const PTB: &str = "PTBUSDT";
/// A coin's drawdown must fall by this many percentage points of its capital to count as a fall (a carrier).
const PP: f64 = 1.0;

/// What to run.
#[derive(Clone, Debug)]
pub struct Params {
    /// the cell whose stored fills are thinned
    pub base: String,
    /// the lever cells whose blocks are re-placed (and, with a walk dir, the observed ones)
    pub tests: Vec<String>,
    pub seeds: usize,
    pub seed0: u32,
    pub threads: usize,
    /// `Some((n, hours))`: n pauses of that length per coin instead of the cell's blocks
    pub synth: Option<(usize, f64)>,
    /// lever cells of the family that were not run (a cell is charged to the family sum at the per-cell bar 0.05)
    pub unrun: usize,
}

/// One refusal block of a coin: kind 1 a pause, 2 the bar (it runs to the end of the month), 3 a coin-hour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blk {
    pub(super) kind: u8,
    pub(super) start: i64,
    pub(super) len: i64,
}

/// One kept-able fill of a coin: its entry time, its marks (the `mtm_add` ones) and where they land in the coin's 1-s series.
pub(super) struct FillM {
    pub(super) t_in: i64,
    pub(super) ia: usize,
    pub(super) io: usize,
    pub(super) marks: Vec<f64>,
    pub(super) net_bps: f64,
}

pub(super) struct CoinM {
    pub(super) sym: String,
    pub(super) key: u64,
    pub(super) uai: bool,
    pub(super) cap_pct: f64,
    pub(super) fills: Vec<FillM>,
    /// the spans of the coin's windows' tapes of the part, merged: where the coin can trade
    pub(super) active: Vec<(i64, i64)>,
}

/// The MTM drawdown (largest fall of the marked equity, $), the money ($, `POS x net bps / 1e4` of the fills) and the series index of the trough of one coin.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct CoinOut {
    pub(super) dd: f64,
    pub(super) money: f64,
    pub(super) trough: usize,
}

/// One cell of one part, per coin of the PART (drawdown in % of the coin's capital, NaN = no capital) and the money $ ex-UAI / all coins.
#[derive(Clone, Debug)]
pub struct Side {
    pub dd: Vec<f64>,
    pub money: [f64; 2],
}

/// One part (base x phase).
pub struct PartOut {
    pub label: String,
    pub syms: Vec<String>,
    pub base: Side,
    pub obs: Option<Side>,
    pub draws: Vec<Side>,
    /// the blocks of the part (the lever cell's, or the synthetic ones)
    pub n_blocks: usize,
    /// per draw: coins that lost a fill
    pub hit: Vec<usize>,
    /// per draw: the base's stored fills the re-placed blocks refused
    pub refused: Vec<usize>,
    /// the fills the lever cell refused in the part (the sum of the pause / bar / A2 / NATR columns of its `gate.f64`), None without it
    pub cell_refused: Option<usize>,
    /// the fills of the base cell in the part: the pool the cell's refusals are counted against
    pub base_fills: usize,
    /// the cell's refusals by reason (pause, bar, A2, NATR) and per coin symbol (its `gate.f64`)
    pub cell_reasons: [usize; 4],
    pub cell_by_sym: Vec<(String, usize)>,
    /// the cell's refusals on the base's worst coin (ex-UAI) of the part
    pub worst_refused: Option<usize>,
    /// the median over the coins of the share of the month that is the coin's active time
    pub active_share: f64,
    /// the largest |dd| difference ($) between the walker's `m.f64` and the base series rebuilt here, over the coins (None without a walk dir)
    pub eq_max_diff: Option<f64>,
    /// the worst coin of the base ex-UAI, the time of its trough (ms), the lever cell's pause / bar starts on it before / after the trough
    pub worst: Option<(String, i64, usize, usize)>,
    pub setup_s: f64,
    pub null_s: f64,
}

/// splitmix64.
pub(super) fn sm(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// FNV-1a of a symbol.
pub(super) fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub(super) fn read_f64(path: &Path, cols: usize) -> Result<Vec<Vec<f64>>> {
    let b = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    if cols == 0 || b.len() % (8 * cols) != 0 {
        bail!(
            "{}: {} bytes is not a whole number of {cols}-column rows",
            path.display(),
            b.len()
        );
    }
    let mut vals = Vec::with_capacity(b.len() / 8);
    for ch in b.chunks_exact(8) {
        let a = <[u8; 8]>::try_from(ch).map_err(|_| anyhow!("short chunk"))?;
        vals.push(f64::from_le_bytes(a));
    }
    Ok(vals.chunks_exact(cols).map(<[f64]>::to_vec).collect())
}

/// The stored X rows of one coin's windows for the base cell (the same calls as `run::walk_coin_gate` makes, no gate): a fill the ladder-off time drops has a row starting with -1.
fn base_rows(preps: &[Prep], cell: &Cell, cap: f64) -> Vec<Vec<[f64; 8]>> {
    let offd = cell.par[P_OFFD];
    let mut prev_off: Vec<f64> = Vec::new();
    let mut out = Vec::with_capacity(preps.len());
    for pr in preps {
        let w = pr.w;
        let nc = pr.fills.len();
        let gcx_tau: Vec<f64>;
        let (gcx, own): (&[f64], bool) = if cell.tau > 0.0 {
            gcx_tau = centre_tau(&w.y, &w.sg, 1.0 / cell.tau);
            (gcx_tau.as_slice(), false)
        } else {
            (w.c.as_slice(), true)
        };
        let win = Window {
            t: &w.t,
            p: &w.p,
            tick: w.tick,
            lat: LAT,
            gcx,
            own_gc: own,
            w0: w.w0,
        };
        let nat: Vec<f64>;
        let natf: &[f64] = if cell.use_natf {
            &pr.natf
        } else {
            nat = vec![f64::NAN; nc];
            &nat
        };
        let mut x = vec![[0.0f64; 8]; nc];
        let tin: Vec<f64> = if offd > 0.0 {
            prev_off
                .iter()
                .copied()
                .filter(|&o| o + offd > w.d)
                .collect()
        } else {
            Vec::new()
        };
        let mut new_off = Vec::new();
        stack_walk_off(
            &win,
            &pr.fills,
            natf,
            cap,
            &cell.par,
            Some(&pr.rg),
            &tin,
            &mut new_off,
            &mut x,
        );
        if offd > 0.0 {
            prev_off = tin;
            prev_off.extend(new_off);
        }
        out.push(x);
    }
    out
}

/// The fills of a coin with their marks, made as `mtm_add` makes them (the same arithmetic, the same order), dropped fills left out.
fn coin_fills(preps: &[Prep], xs: &[Vec<[f64; 8]>], ms0: f64, off: i64) -> Vec<FillM> {
    let fee = MK_BPS * 1e-4 * POS;
    let mut out = Vec::new();
    for (pr, x) in preps.iter().zip(xs) {
        let w = pr.w;
        let (sa, cl) = window_closes(&w.t, &w.p, ms0);
        let sec_of = |i: usize| {
            w.t.get(i)
                .map(|&v| i64_from_f64(((f64_from_i64(v) - ms0) / 1000.0).floor()))
        };
        for (f, r) in pr.fills.iter().zip(x) {
            if r[0] < 0.0 {
                continue;
            }
            let (Some(s_in), Some(s_out)) = (sec_of(f.ie), sec_of(usize_from_f64(r[0]))) else {
                continue;
            };
            let first = usize::try_from(s_in - sa).unwrap_or(0);
            let n_s = usize::try_from(s_out - s_in).unwrap_or(0);
            let ia = usize::try_from(s_in + off).unwrap_or(0);
            let io = usize::try_from(s_out + off).unwrap_or(0);
            let marks: Vec<f64> = cl
                .iter()
                .skip(first)
                .take(n_s)
                .map(|c| {
                    let q = f.sd * (c - f.ep) / f.ep;
                    q * POS - fee
                })
                .collect();
            out.push(FillM {
                t_in: w.t.get(f.ie).copied().unwrap_or(0),
                ia,
                io,
                marks,
                net_bps: r[4],
            });
        }
    }
    out
}

/// One coin's MTM drawdown over the fills `keep` accepts: the marks and the realised nets go into the buffers, only the seconds some fill touches are scanned (the zero seconds between change nothing), the buffers are zeroed again.
pub(super) fn coin_dd(
    fills: &[FillM],
    keep: impl Fn(&FillM) -> bool,
    su: &mut [f64],
    ss: &mut [f64],
) -> CoinOut {
    coin_dd_ix(fills, |_, f| keep(f), su, ss)
}

/// `coin_dd` with the fill's index in the coin's list given to `keep` (a draw that names fills by position: `regimenull`).
pub(super) fn coin_dd_ix(
    fills: &[FillM],
    keep: impl Fn(usize, &FillM) -> bool,
    su: &mut [f64],
    ss: &mut [f64],
) -> CoinOut {
    let mut iv: Vec<(usize, usize)> = Vec::new();
    let mut money = 0.0;
    for f in fills
        .iter()
        .enumerate()
        .filter(|(i, f)| keep(*i, f))
        .map(|(_, f)| f)
    {
        let n = f.marks.len();
        if let Some(dst) = su.get_mut(f.ia..f.ia + n) {
            for (d, m) in dst.iter_mut().zip(&f.marks) {
                *d += *m;
            }
        }
        if let Some(a) = ss.get_mut(f.io) {
            *a += f.net_bps * 1e-4 * POS;
        }
        money += POS * f.net_bps / 1e4;
        iv.push((f.ia.min(f.io), f.io.max(f.ia + n.saturating_sub(1))));
    }
    iv.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (lo, hi) in iv {
        match merged.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    let (mut cs, mut peak, mut best) = (0.0f64, 0.0f64, 0.0f64);
    let mut best_i = 0usize;
    for (lo, hi) in merged {
        let span = lo..=hi + 1;
        if let (Some(a), Some(b)) = (ss.get(span.clone()), su.get(span.clone())) {
            for (k, (&s_i, &u_i)) in a.iter().zip(b).enumerate() {
                cs += s_i;
                let v = cs + u_i;
                if v > peak {
                    peak = v;
                }
                if peak - v > best {
                    best = peak - v;
                    best_i = lo + k;
                }
            }
        }
        if let Some(z) = su.get_mut(span.clone()) {
            z.fill(0.0);
        }
        if let Some(z) = ss.get_mut(span) {
            z.fill(0.0);
        }
    }
    CoinOut {
        dd: best,
        money,
        trough: best_i,
    }
}

/// Sort and merge half-open intervals `[a, b)` (overlapping and touching ones become one).
pub(super) fn merge_iv(mut iv: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    iv.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(iv.len());
    for (a, b) in iv {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// Is `t` inside one of the merged intervals (binary search)?
pub(super) fn in_iv(iv: &[(i64, i64)], t: i64) -> bool {
    let k = iv.partition_point(|&(a, _)| a <= t);
    k > 0 && iv.get(k - 1).is_some_and(|&(_, b)| t < b)
}

/// The spans of a coin's windows' tapes, merged.
fn active_of(preps: &[Prep]) -> Vec<(i64, i64)> {
    merge_iv(
        preps
            .iter()
            .filter_map(|pr| Some((*pr.w.t.first()?, *pr.w.t.last()?)))
            .collect(),
    )
}

/// The time `u` ms into the coin's active time (the spans laid one after the other).
fn at_active(active: &[(i64, i64)], mut u: i64) -> i64 {
    for &(a, b) in active {
        let l = (b - a).max(0);
        if u < l {
            return a + u;
        }
        u -= l;
    }
    active.last().map_or(0, |&(_, b)| b)
}

/// The floor's coin-hours of a coin become runs: consecutive (touching) hours are one block (a low-volume stretch is contiguous). Pauses and the bar pass unchanged; the result is sorted by start.
pub(super) fn merge_floors(v: &[Blk]) -> Vec<Blk> {
    let mut sorted = v.to_vec();
    sorted.sort_by_key(|b| (b.start, b.kind));
    let mut out: Vec<Blk> = Vec::with_capacity(sorted.len());
    let mut open: Option<Blk> = None;
    for b in sorted {
        if b.kind != 3 {
            out.push(b);
            continue;
        }
        match open.as_mut() {
            Some(o) if b.start <= o.start + o.len => o.len = o.len.max(b.start + b.len - o.start),
            _ => {
                if let Some(o) = open.take() {
                    out.push(o);
                }
                open = Some(b);
            }
        }
    }
    if let Some(o) = open {
        out.push(o);
    }
    out.sort_by_key(|b| (b.start, b.kind));
    out
}

/// The re-placed blocks of one coin for one draw as intervals `[a, b)` of the month `[ms0, ms1)`: block j starts at a uniform random time of the coin's ACTIVE time (a function of the draw seed, the coin and j only; the whole month when the coin has no active span); the length is the block's (the bar: what was left of the month at its own start); wraps at the end.
pub(super) fn placed(
    blks: &[Blk],
    draw: u64,
    key: u64,
    ms0: i64,
    ms1: i64,
    active: &[(i64, i64)],
) -> Vec<(i64, i64)> {
    let month = ms1 - ms0;
    let m = u64::try_from(month).unwrap_or(1).max(1);
    let tot: i64 = active.iter().map(|&(a, b)| (b - a).max(0)).sum();
    let tot_u = u64::try_from(tot).unwrap_or(0);
    let mut out = Vec::with_capacity(blks.len() + 1);
    for (j, b) in blks.iter().enumerate() {
        let h = sm(sm(sm(draw) ^ key) ^ u64::try_from(j).unwrap_or(0));
        let start = if tot_u > 0 {
            at_active(active, i64::try_from(h % tot_u).unwrap_or(0))
        } else {
            ms0 + i64::try_from(h % m).unwrap_or(0)
        }
        .clamp(ms0, (ms1 - 1).max(ms0));
        let len = if b.kind == 2 {
            (ms1 - b.start).max(0)
        } else {
            b.len
        };
        let end = start + len;
        out.push((start, end.min(ms1)));
        if end > ms1 {
            out.push((ms0, ms0 + (end - ms1).min(month)));
        }
    }
    out
}

fn money_ok(x: f64, s: f64) -> bool {
    if s > 0.0 {
        x >= 0.9 * s
    } else {
        x >= s
    }
}

/// The worst coin's drawdown of a side: all coins, ex-UAI, ex-UAI and PTBUSDT.
fn worst3(dd: &[f64], uai: &[bool], ptb: &[bool]) -> [f64; 3] {
    let mut w = [0.0f64; 3];
    for ((&d, &u), &p) in dd.iter().zip(uai).zip(ptb) {
        if !d.is_finite() {
            continue;
        }
        w[0] = w[0].max(d);
        if !u {
            w[1] = w[1].max(d);
            if !p {
                w[2] = w[2].max(d);
            }
        }
    }
    w
}

/// Two-sided exact sign test of `n_fall` vs `n_rise` (ties out).
pub(super) fn sign_p(n_fall: usize, n_rise: usize) -> f64 {
    let n = n_fall + n_rise;
    if n == 0 {
        return 1.0;
    }
    let k = n_fall.min(n_rise);
    let mut term = 0.5f64.powi(i32::try_from(n).unwrap_or(i32::MAX));
    let mut tail = 0.0;
    for i in 0..=k {
        tail += term;
        term *= f64_from_usize(n - i) / f64_from_usize(i + 1);
    }
    (2.0 * tail).min(1.0)
}

/// The thesis counts of one cell (or one draw) over the parts, against the base. `s` and `x` are the parts' sides on the GLOBAL coin list.
#[derive(Clone, Debug, Default)]
pub struct Eval {
    /// parts that pass: ex-UAI drawdown below the base's, money >= 90 % of the base's ex-UAI and all coins
    pub a: usize,
    /// the same with the all-coins drawdown
    pub a_all: usize,
    /// the same with PTBUSDT out of both drawdowns
    pub a_xp: usize,
    /// coins whose drawdown falls >= 1 pp in >= 3 passing parts
    pub carriers: usize,
    /// the indices (on the global coin list) of the carriers
    pub carrier_idx: Vec<usize>,
    /// coins whose drawdown rises >= 1 pp in >= 3 parts (any part)
    pub risers: usize,
    /// coins whose mean drawdown change over the parts is a fall / a rise of >= 1 pp, and the sign test of the two
    pub n_fall: usize,
    pub n_rise: usize,
    pub sign_p: f64,
}

impl Eval {
    /// The thesis counts: >= 5 of the parts, >= 3 carriers, >= 5 parts again without PTBUSDT.
    pub fn pass(&self) -> bool {
        self.a >= 5 && self.carriers >= 3 && self.a_xp >= 5
    }
}

pub fn eval(s: &[Side], x: &[Side], uai: &[bool], ptb: &[bool]) -> Eval {
    let mut e = Eval::default();
    let ncoin = uai.len();
    let mut fall_cnt = vec![0usize; ncoin];
    let mut rise_cnt = vec![0usize; ncoin];
    let mut sum = vec![0.0f64; ncoin];
    let mut cnt = vec![0usize; ncoin];
    for (sp, xp) in s.iter().zip(x) {
        let (ws, wx) = (worst3(&sp.dd, uai, ptb), worst3(&xp.dd, uai, ptb));
        let money = money_ok(xp.money[0], sp.money[0]) && money_ok(xp.money[1], sp.money[1]);
        let pass = wx[1] < ws[1] && money;
        e.a += usize::from(pass);
        e.a_all += usize::from(wx[0] < ws[0] && money);
        e.a_xp += usize::from(wx[2] < ws[2] && money);
        for (g, (&ds, &dx)) in sp.dd.iter().zip(&xp.dd).enumerate() {
            if !(ds.is_finite() && dx.is_finite()) {
                continue;
            }
            if let (Some(sm_), Some(c)) = (sum.get_mut(g), cnt.get_mut(g)) {
                *sm_ += ds - dx;
                *c += 1;
            }
            if pass && ds - dx >= PP {
                if let Some(c) = fall_cnt.get_mut(g) {
                    *c += 1;
                }
            }
            if dx - ds >= PP {
                if let Some(c) = rise_cnt.get_mut(g) {
                    *c += 1;
                }
            }
        }
    }
    e.carrier_idx = fall_cnt
        .iter()
        .enumerate()
        .filter(|(_, &c)| c >= 3)
        .map(|(i, _)| i)
        .collect();
    e.carriers = e.carrier_idx.len();
    e.risers = rise_cnt.iter().filter(|&&c| c >= 3).count();
    for (&sm_, &c) in sum.iter().zip(&cnt) {
        if c == 0 {
            continue;
        }
        let m = sm_ / f64_from_usize(c);
        if m >= PP {
            e.n_fall += 1;
        } else if m <= -PP {
            e.n_rise += 1;
        }
    }
    e.sign_p = sign_p(e.n_fall, e.n_rise);
    e
}

/// The blocks of the lever cell per coin id from a walk dir (`blocks.f64`: cell, coin, kind, start, length), the floor's consecutive coin-hours merged into runs, sorted by start.
fn read_blocks(dir: &Path, cell: usize) -> Result<HashMap<u32, Vec<Blk>>> {
    let mut out: HashMap<u32, Vec<Blk>> = HashMap::new();
    for r in read_f64(&dir.join("blocks.f64"), 5)? {
        if let [c, coin, kind, start, len] = r.as_slice() {
            if usize_from_f64(*c) == cell {
                out.entry(super::num::u32_from_f64(*coin))
                    .or_default()
                    .push(Blk {
                        kind: u8::try_from(usize_from_f64(*kind)).unwrap_or(0),
                        start: i64_from_f64(*start),
                        len: i64_from_f64(*len),
                    });
            }
        }
    }
    for v in out.values_mut() {
        *v = merge_floors(v);
    }
    Ok(out)
}

pub(super) struct Work<'a> {
    pub(super) coin: u32,
    pub(super) sym: String,
    pub(super) cap: f64,
    pub(super) cap_pct: f64,
    pub(super) preps: Vec<Prep<'a>>,
}

fn cell_index(names: &str, name: &str) -> Result<usize> {
    names
        .lines()
        .position(|l| l == name)
        .ok_or_else(|| anyhow!("cell {name} is not in cells.txt of the walk dir"))
}

/// The files of a part's walk dir that the null reads once for all the test cells.
struct WalkFiles {
    dir: PathBuf,
    names: String,
    m: Vec<Vec<f64>>,
    /// rows.f64 and gate.f64 (only for a run with the cell's own blocks)
    rows: Vec<Vec<f64>>,
    gate: Vec<Vec<f64>>,
}

/// What every null over the stored rows of a base cell needs of one part: the coins' work (preps), their fills with the marks, the base's own money and drawdown, the month and the series dims.
pub(super) struct PartBase<'a> {
    pub(super) works: Vec<Work<'a>>,
    pub(super) built: Vec<(CoinM, CoinOut)>,
    pub(super) off: i64,
    pub(super) ns_series: usize,
    pub(super) ms0: i64,
    pub(super) ms1: i64,
}

/// The base cell of a part walked once over the stored rows (shared by `part_null` and `regimenull`).
pub(super) fn part_base<'a>(
    ff: &FillsFile,
    cw: &'a [WinCache],
    base_cell: &Cell,
    threads: usize,
) -> Result<PartBase<'a>> {
    let lad = ff.lad()?;
    let maxm = lad.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let knat = natr_k(ff); // the NATR size constant of the file: the coin cells have no size lever, `prepare` only stores it
    let (ms0f, off, ns_series) = dims(ff)?;
    let ms1f = ff.meta_f64("ms1")?;
    let (ms0, ms1) = (i64_from_f64(ms0f), i64_from_f64(ms1f));
    let mut by_key: HashMap<(u32, i64, i64), &WinCache> = HashMap::with_capacity(cw.len());
    for w in cw {
        by_key.insert((w.coin, i64_from_f64(w.d), i64_from_f64(w.src)), w);
    }
    let mut cap_first: HashMap<u32, f64> = HashMap::new();
    for r in &ff.rows {
        cap_first.entry(r.coin).or_insert(r.cap);
    }
    let g = group(ff);
    let mut works: Vec<Work> = Vec::with_capacity(g.len());
    for (&coin, wins) in &g {
        let mut preps = Vec::with_capacity(wins.len());
        for (&(d, src), rows) in wins {
            let w = by_key.get(&(coin, d, src)).ok_or_else(|| {
                anyhow!("coin {coin}: window D {d} src {src} is not in the cache")
            })?;
            let rr: Vec<&FillRow> = rows.iter().filter_map(|&i| ff.rows.get(i)).collect();
            preps.push(prepare(w, &rr, &lad, maxm, knat)?);
        }
        let cap = wins
            .values()
            .next()
            .and_then(|v| v.first())
            .and_then(|&i| ff.rows.get(i))
            .map_or(0.0, |r| r.cap);
        works.push(Work {
            coin,
            sym: ff.syms.get(&coin).cloned().unwrap_or_default(),
            cap,
            cap_pct: cap_first.get(&coin).copied().unwrap_or(0.0),
            preps,
        });
    }
    // the base cell once: its stored rows, the marks of its fills and its drawdown with nothing refused
    let built: Vec<(CoinM, CoinOut)> = par_map(works.len(), threads, ns_series, |i, su, ss| {
        let Some(wk) = works.get(i) else {
            return (
                CoinM {
                    sym: String::new(),
                    key: 0,
                    uai: false,
                    cap_pct: 0.0,
                    fills: Vec::new(),
                    active: Vec::new(),
                },
                CoinOut::default(),
            );
        };
        let xs = base_rows(&wk.preps, base_cell, wk.cap);
        let fills = coin_fills(&wk.preps, &xs, ms0f, off);
        let out = coin_dd(&fills, |_| true, su, ss);
        (
            CoinM {
                key: fnv(&wk.sym),
                uai: wk.sym == UAI,
                sym: wk.sym.clone(),
                cap_pct: wk.cap_pct,
                fills,
                active: active_of(&wk.preps),
            },
            out,
        )
    });
    Ok(PartBase {
        works,
        built,
        off,
        ns_series,
        ms0,
        ms1,
    })
}

/// The block null of one part for every test cell: the base is walked once, the result of cell k is item k.
pub fn part_null(
    label: &str,
    ff: &FillsFile,
    cw: &[WinCache],
    walk_dir: Option<&Path>,
    cells: &[Cell],
    p: &Params,
) -> Result<Vec<PartOut>> {
    let t0 = Instant::now();
    let base_cell = cells
        .iter()
        .find(|c| c.name == p.base)
        .ok_or_else(|| anyhow!("cell {} is not in the cells file", p.base))?;
    let PartBase {
        works,
        built,
        off,
        ns_series,
        ms0,
        ms1,
    } = part_base(ff, cw, base_cell, p.threads)?;
    let pct = |cm: &CoinM, dd_usd: f64| {
        if cm.cap_pct > 0.0 {
            dd_usd / cm.cap_pct * 100.0
        } else {
            f64::NAN
        }
    };
    let side_of = |cms: &[&CoinM], dd_usd: &[f64], money: &[f64]| -> Side {
        let (mut ex, mut all) = (0.0, 0.0);
        for (cm, &m) in cms.iter().zip(money) {
            all += m;
            if !cm.uai {
                ex += m;
            }
        }
        Side {
            dd: cms.iter().zip(dd_usd).map(|(cm, &d)| pct(cm, d)).collect(),
            money: [ex, all],
        }
    };
    let cms: Vec<&CoinM> = built.iter().map(|b| &b.0).collect();
    let base_dd: Vec<f64> = built.iter().map(|b| b.1.dd).collect();
    let base_money: Vec<f64> = built.iter().map(|b| b.1.money).collect();
    let base_side = side_of(&cms, &base_dd, &base_money);
    // the walk dir: the equality of the base series with `m.f64`; read once for all the test cells
    let mut eq_max_diff = None;
    let mut wf: Option<WalkFiles> = None;
    if let Some(dir) = walk_dir {
        let names = fs::read_to_string(dir.join("cells.txt"))
            .with_context(|| format!("read {}/cells.txt", dir.display()))?;
        let bi = cell_index(&names, &p.base)?;
        let m = read_f64(&dir.join("m.f64"), 7)?;
        let mut diff = 0.0f64;
        for r in &m {
            if let [c, coin, dd, ..] = r.as_slice() {
                if usize_from_f64(*c) != bi {
                    continue;
                }
                if let Some(i) = works
                    .iter()
                    .position(|w| w.coin == super::num::u32_from_f64(*coin))
                {
                    diff = diff.max((dd - base_dd.get(i).copied().unwrap_or(f64::NAN)).abs());
                }
            }
        }
        eq_max_diff = Some(diff);
        let (rows, gate) = if p.synth.is_none() {
            let g = dir.join("gate.f64");
            (
                read_f64(&dir.join("rows.f64"), 13)?,
                if g.exists() {
                    read_f64(&g, 12)?
                } else {
                    Vec::new()
                },
            )
        } else {
            (Vec::new(), Vec::new())
        };
        wf = Some(WalkFiles {
            dir: dir.to_path_buf(),
            names,
            m,
            rows,
            gate,
        });
    }
    let mut act: Vec<f64> = built
        .iter()
        .map(|(cm, _)| {
            let l: i64 = cm.active.iter().map(|&(a, b)| (b - a).max(0)).sum();
            f64_from_i64(l) / f64_from_i64((ms1 - ms0).max(1))
        })
        .collect();
    act.sort_by(f64::total_cmp);
    let active_share = act.get(act.len() / 2).copied().unwrap_or(f64::NAN);
    let setup_s = t0.elapsed().as_secs_f64();
    let mut results = Vec::with_capacity(p.tests.len());
    for test in &p.tests {
        let mut obs = None;
        let mut cell_refused = None;
        let mut cell_reasons = [0usize; 4];
        let mut cell_by_sym: HashMap<String, usize> = HashMap::new();
        let mut blocks: HashMap<u32, Vec<Blk>> = HashMap::new();
        if let (Some(w), None) = (wf.as_ref(), p.synth) {
            let ti = cell_index(&w.names, test)?;
            blocks = read_blocks(&w.dir, ti)?;
            let mut xdd = vec![0.0f64; works.len()];
            let mut xmoney = vec![0.0f64; works.len()];
            for r in &w.m {
                if let [c, coin, dd, ..] = r.as_slice() {
                    if usize_from_f64(*c) == ti {
                        if let Some(i) = works
                            .iter()
                            .position(|w| w.coin == super::num::u32_from_f64(*coin))
                        {
                            if let Some(x) = xdd.get_mut(i) {
                                *x = *dd;
                            }
                        }
                    }
                }
            }
            for r in &w.rows {
                if usize_from_f64(r.first().copied().unwrap_or(-1.0)) == ti
                    && r.first().is_some_and(|c| *c >= 0.0)
                {
                    let coin = super::num::u32_from_f64(r.get(1).copied().unwrap_or(0.0));
                    if let (Some(i), Some(net)) =
                        (works.iter().position(|w| w.coin == coin), r.get(9).copied())
                    {
                        if let Some(x) = xmoney.get_mut(i) {
                            *x += POS * net / 1e4;
                        }
                    }
                }
            }
            obs = Some(side_of(&cms, &xdd, &xmoney));
            if !w.gate.is_empty() {
                for r in w
                    .gate
                    .iter()
                    .filter(|r| r.first().is_some_and(|c| usize_from_f64(*c) == ti))
                {
                    let coin = super::num::u32_from_f64(r.get(1).copied().unwrap_or(0.0));
                    let mut tot = 0usize;
                    for (k, slot) in cell_reasons.iter_mut().enumerate() {
                        let v = usize_from_f64(r.get(2 + k).copied().unwrap_or(0.0));
                        *slot += v;
                        tot += v;
                    }
                    if let Some(wk) = works.iter().find(|x| x.coin == coin) {
                        *cell_by_sym.entry(wk.sym.clone()).or_default() += tot;
                    }
                }
                cell_refused = Some(cell_reasons.iter().sum());
            }
        }
        if let Some((n, hours)) = p.synth {
            let len = i64_from_f64(hours * 3_600_000.0);
            let month = u64::try_from(ms1 - ms0).unwrap_or(1).max(1);
            for w in &works {
                let key = fnv(&w.sym);
                let mut v: Vec<Blk> = (0..n)
                    .map(|j| Blk {
                        kind: 1,
                        start: ms0
                            + i64::try_from(
                                sm(sm(0xB10C ^ key) ^ u64::try_from(j).unwrap_or(0)) % month,
                            )
                            .unwrap_or(0),
                        len,
                    })
                    .collect();
                v.sort_by_key(|b| b.start);
                blocks.insert(w.coin, v);
            }
        }
        let blks: Vec<&[Blk]> = works
            .iter()
            .map(|w| blocks.get(&w.coin).map_or(&[][..], Vec::as_slice))
            .collect();
        let n_blocks: usize = blks.iter().map(|b| b.len()).sum();
        // F8: the worst coin of the base (ex-UAI), where its trough lies, and the lever cell's pause / bar starts on it
        let worst = built
            .iter()
            .zip(&works)
            .filter(|((cm, _), _)| !cm.uai && cm.cap_pct > 0.0)
            .max_by(|a, b| pct(&a.0 .0, a.0 .1.dd).total_cmp(&pct(&b.0 .0, b.0 .1.dd)))
            .map(|((cm, o), w)| {
                let t = ms0 + (i64::try_from(o.trough).unwrap_or(0) - off) * 1000;
                let on: Vec<&Blk> = blocks
                    .get(&w.coin)
                    .map(|v| v.iter().filter(|b| b.kind == 1 || b.kind == 2).collect())
                    .unwrap_or_default();
                let before = on.iter().filter(|b| b.start <= t).count();
                (cm.sym.clone(), t, before, on.len() - before)
            });
        let worst_refused = cell_refused
            .and(worst.as_ref())
            .map(|wv| cell_by_sym.get(&wv.0).copied().unwrap_or(0));
        // the draws: the unit of work is a draw (all coins); the pattern is a function of (draw seed, coin, block j)
        let t1 = Instant::now();
        let outs: Vec<(Vec<f64>, Vec<f64>, usize, usize)> =
            par_map(p.seeds, p.threads, ns_series, |d, su, ss| {
                let seed = u64::from(p.seed0.wrapping_add(u32::try_from(d).unwrap_or(0)));
                let mut dd = Vec::with_capacity(built.len());
                let mut money = Vec::with_capacity(built.len());
                let (mut hit, mut nref) = (0usize, 0usize);
                for ((cm, base), bl) in built.iter().zip(&blks) {
                    if bl.is_empty() {
                        dd.push(base.dd);
                        money.push(base.money);
                        continue;
                    }
                    let iv = merge_iv(placed(bl, seed, cm.key, ms0, ms1, &cm.active));
                    let refused = |f: &FillM| in_iv(&iv, f.t_in);
                    let n = cm.fills.iter().filter(|f| refused(f)).count();
                    if n > 0 {
                        let o = coin_dd(&cm.fills, |f| !refused(f), su, ss);
                        dd.push(o.dd);
                        money.push(o.money);
                        hit += 1;
                        nref += n;
                    } else {
                        dd.push(base.dd);
                        money.push(base.money);
                    }
                }
                (dd, money, hit, nref)
            });
        let mut draws = Vec::with_capacity(outs.len());
        let mut hits = Vec::with_capacity(outs.len());
        let mut refs = Vec::with_capacity(outs.len());
        for (dd, money, hit, nref) in &outs {
            draws.push(side_of(&cms, dd, money));
            hits.push(*hit);
            refs.push(*nref);
        }
        results.push(PartOut {
            label: label.to_string(),
            syms: cms.iter().map(|c| c.sym.clone()).collect(),
            base: base_side.clone(),
            obs,
            draws,
            n_blocks,
            hit: hits,
            refused: refs,
            cell_refused,
            base_fills: built.iter().map(|(cm, _)| cm.fills.len()).sum(),
            cell_reasons,
            cell_by_sym: cell_by_sym.into_iter().collect(),
            worst_refused,
            active_share,
            eq_max_diff,
            worst,
            setup_s,
            null_s: t1.elapsed().as_secs_f64(),
        });
    }
    Ok(results)
}

/// A part's side on the global coin list (NaN where the part has no such coin).
fn align(syms: &[String], side: &Side, global: &[String]) -> Side {
    let idx: HashMap<&str, usize> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i))
        .collect();
    Side {
        dd: global
            .iter()
            .map(|g| {
                idx.get(g.as_str())
                    .and_then(|&i| side.dd.get(i))
                    .copied()
                    .unwrap_or(f64::NAN)
            })
            .collect(),
        money: side.money,
    }
}

fn pctl(v: &[f64], q: f64) -> f64 {
    percentile(v, q)
}

pub const PARTS_HEADER: &str = "label,blocks,coins_hit_p50,eq_max_diff_usd,base_dd_ex,obs_dd_ex,null_dd_ex_p5,null_dd_ex_p50,null_dd_ex_p95,obs_below_p5,\
base_dd_all,obs_dd_all,null_dd_all_p5,null_dd_all_p50,null_dd_all_p95,money_ex_base,money_ex_obs,null_money_ex_p5,null_money_ex_p50,null_money_ex_p95,\
worst_coin,trough_ms,fires_before_trough,fires_after_trough,cell_refused,null_refused_p5,null_refused_p50,null_refused_p95,size_unmatched,active_share_p50,setup_s,null_s";

/// The block null of a list of parts: for every test cell the three csv files in `out/<cell>/`.
pub fn run(runs: &Path, cells_path: &Path, out: &Path, p: &Params) -> Result<()> {
    let t0 = Instant::now();
    if p.tests.is_empty() {
        bail!("no test cell");
    }
    let text = fs::read_to_string(runs).with_context(|| format!("read {}", runs.display()))?;
    let cells = read_cells(cells_path)?;
    fs::create_dir_all(out)?;
    let mut parts_all: Vec<Vec<PartOut>> = Vec::new();
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = ln.split('\t').collect();
        let (label, fills, cache_path, wd) = match f.as_slice() {
            [a, b, c] => (*a, *b, *c, None),
            [a, b, c, d] if *d == "-" => (*a, *b, *c, None),
            [a, b, c, d] => (*a, *b, *c, Some(PathBuf::from(*d))),
            _ => {
                bail!("runs line {ln:?}: expected label, fills, cache [, walk dir] (tab separated)")
            }
        };
        let ff = read_fills(Path::new(fills))?;
        let cw = cache::read_all(
            &mut fs::File::open(cache_path).with_context(|| format!("open {cache_path}"))?,
        )?;
        let r = part_null(label, &ff, &cw, wd.as_deref(), &cells, p)?;
        if let Some(first) = r.first() {
            println!(
                "{{\"stage\":\"blocknull-part\",\"label\":\"{}\",\"coins\":{},\"cells\":{},\"draws\":{},\"threads\":{},\"setup_s\":{:.2},\"null_s\":{:.3}}}",
                first.label,
                first.syms.len(),
                r.len(),
                first.draws.len(),
                p.threads,
                first.setup_s,
                r.iter().map(|q| q.null_s).sum::<f64>()
            );
        }
        parts_all.push(r);
    }
    if parts_all.is_empty() {
        bail!("no parts in {}", runs.display());
    }
    let mut its: Vec<std::vec::IntoIter<PartOut>> =
        parts_all.into_iter().map(Vec::into_iter).collect();
    let mut sums: Vec<CellSummary> = Vec::with_capacity(p.tests.len());
    for test in &p.tests {
        let ps: Vec<PartOut> = its.iter_mut().filter_map(Iterator::next).collect();
        sums.push(write_cell(&out.join(test), test, &ps)?);
    }
    write_labels(out, &sums, p.unrun)?;
    println!(
        "{{\"stage\":\"blocknull-run\",\"cells\":{},\"parts\":{},\"draws_per_part\":{},\"threads\":{},\"wall_s\":{:.2}}}",
        p.tests.len(),
        its.len(),
        p.seeds,
        p.threads,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The three csv files of one test cell over its parts.
fn write_cell(out: &Path, test: &str, parts: &[PartOut]) -> Result<CellSummary> {
    fs::create_dir_all(out)?;
    // the global coin list and its flags
    let mut global: Vec<String> = parts
        .iter()
        .flat_map(|q| q.syms.iter().cloned())
        .filter(|s| !s.is_empty())
        .collect();
    global.sort();
    global.dedup();
    let uai: Vec<bool> = global.iter().map(|s| s == UAI).collect();
    let ptb: Vec<bool> = global.iter().map(|s| s == PTB).collect();
    let s_al: Vec<Side> = parts
        .iter()
        .map(|q| align(&q.syms, &q.base, &global))
        .collect();
    let nd = parts.iter().map(|q| q.draws.len()).min().unwrap_or(0);
    // per draw the thesis counts over the parts
    let mut draw_ev: Vec<Eval> = Vec::with_capacity(nd);
    for d in 0..nd {
        let xs: Vec<Side> = parts
            .iter()
            .filter_map(|q| q.draws.get(d).map(|x| align(&q.syms, x, &global)))
            .collect();
        draw_ev.push(eval(&s_al, &xs, &uai, &ptb));
    }
    let obs_al: Option<Vec<Side>> = parts
        .iter()
        .map(|q| q.obs.as_ref().map(|o| align(&q.syms, o, &global)))
        .collect();
    let obs_ev = obs_al.as_ref().map(|o| eval(&s_al, o, &uai, &ptb));
    // the part rows
    let mut parts_csv = String::from(PARTS_HEADER);
    parts_csv.push('\n');
    let mut below_parts = 0usize;
    let mut unmatched_parts = 0usize;
    for q in parts {
        let w = |side: &Side| worst3(&side.dd, &uai_of(q), &ptb_of(q));
        let wb = w(&q.base);
        let wo = q.obs.as_ref().map(&w);
        let ex: Vec<f64> = q.draws.iter().map(|d| w(d)[1]).collect();
        let all: Vec<f64> = q.draws.iter().map(|d| w(d)[0]).collect();
        let mex: Vec<f64> = q.draws.iter().map(|d| d.money[0]).collect();
        let refs: Vec<f64> = q.refused.iter().map(|&h| f64_from_usize(h)).collect();
        let (p5, p50, p95) = (pctl(&ex, 5.0), pctl(&ex, 50.0), pctl(&ex, 95.0));
        let (r5, r50, r95) = (pctl(&refs, 5.0), pctl(&refs, 50.0), pctl(&refs, 95.0));
        // a part where the null refuses less than half of the cell's fills does not count toward below-null
        let size_unmatched = q
            .cell_refused
            .is_some_and(|c| r50 < 0.5 * f64_from_usize(c));
        let below = wo.is_some_and(|o| o[1] < p5) && !size_unmatched;
        below_parts += usize::from(below);
        unmatched_parts += usize::from(size_unmatched);
        let hits: Vec<f64> = q.hit.iter().map(|&h| f64_from_usize(h)).collect();
        let nan = f64::NAN;
        let (wc, wt, fb, fa) = q
            .worst
            .clone()
            .map_or((String::new(), 0, 0, 0), |(a, b, c, d)| (a, b, c, d));
        parts_csv.push_str(&format!(
            "{},{},{:.1},{},{:.4},{:.4},{:.4},{:.4},{:.4},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{},{},{},{:.1},{:.1},{:.1},{},{:.3},{:.2},{:.3}\n",
            q.label,
            q.n_blocks,
            pctl(&hits, 50.0),
            q.eq_max_diff.map_or("NA".to_string(), |d| format!("{d:.6}")),
            wb[1],
            wo.map_or(nan, |o| o[1]),
            p5,
            p50,
            p95,
            u8::from(below),
            wb[0],
            wo.map_or(nan, |o| o[0]),
            pctl(&all, 5.0),
            pctl(&all, 50.0),
            pctl(&all, 95.0),
            q.base.money[0],
            q.obs.as_ref().map_or(nan, |o| o.money[0]),
            pctl(&mex, 5.0),
            pctl(&mex, 50.0),
            pctl(&mex, 95.0),
            wc,
            wt,
            fb,
            fa,
            q.cell_refused.map_or("NA".to_string(), |c| c.to_string()),
            r5,
            r50,
            r95,
            if q.cell_refused.is_some() { u8::from(size_unmatched).to_string() } else { "NA".to_string() },
            q.active_share,
            q.setup_s,
            q.null_s
        ));
    }
    // the draws csv and the cell row
    let mut draws_csv =
        String::from("draw,a,a_all,a_xp,carriers,risers,n_fall,n_rise,sign_p,pass\n");
    for (d, e) in draw_ev.iter().enumerate() {
        draws_csv.push_str(&format!(
            "{d},{},{},{},{},{},{},{},{:.4},{}\n",
            e.a,
            e.a_all,
            e.a_xp,
            e.carriers,
            e.risers,
            e.n_fall,
            e.n_rise,
            e.sign_p,
            u8::from(e.pass())
        ));
    }
    let share = |f: &dyn Fn(&Eval) -> bool| -> f64 {
        f64_from_usize(draw_ev.iter().filter(|e| f(e)).count()) / f64_from_usize(nd.max(1))
    };
    let a_v: Vec<f64> = draw_ev.iter().map(|e| f64_from_usize(e.a)).collect();
    let mut cell_csv = String::from(
        "cell,parts,draws,blocks,obs_a,obs_a_all,obs_a_xp,obs_carriers,obs_risers,obs_n_fall,obs_n_rise,obs_sign_p,obs_pass,obs_parts_below_null_p5,parts_size_unmatched,null_q_pass,null_q_a5,null_a_p50,null_a_p95\n",
    );
    let na = || "NA".to_string();
    let (oa, oaa, oax, oc, orr, onf, onr, osp, opass) = obs_ev.as_ref().map_or(
        (na(), na(), na(), na(), na(), na(), na(), na(), na()),
        |e| {
            (
                e.a.to_string(),
                e.a_all.to_string(),
                e.a_xp.to_string(),
                e.carriers.to_string(),
                e.risers.to_string(),
                e.n_fall.to_string(),
                e.n_rise.to_string(),
                format!("{:.4}", e.sign_p),
                u8::from(e.pass()).to_string(),
            )
        },
    );
    let has_cell = parts.iter().any(|q| q.cell_refused.is_some());
    cell_csv.push_str(&format!(
        "{},{},{},{},{oa},{oaa},{oax},{oc},{orr},{onf},{onr},{osp},{opass},{},{},{:.4},{:.4},{:.1},{:.1}\n",
        test,
        parts.len(),
        nd,
        parts.iter().map(|q| q.n_blocks).sum::<usize>(),
        if obs_ev.is_some() { below_parts.to_string() } else { na() },
        if has_cell { unmatched_parts.to_string() } else { na() },
        share(&|e| e.pass()),
        share(&|e| e.a >= 5),
        pctl(&a_v, 50.0),
        pctl(&a_v, 95.0)
    ));
    fs::write(out.join("block-null-parts.csv"), parts_csv)?;
    fs::write(out.join("block-null-draws.csv"), draws_csv)?;
    fs::write(out.join("block-null.csv"), cell_csv)?;
    let null_s: f64 = parts.iter().map(|q| q.null_s).sum();
    let ndraw: usize = parts.iter().map(|q| q.draws.len()).sum();
    println!(
        "{{\"stage\":\"blocknull-cell\",\"cell\":\"{}\",\"parts\":{},\"draws_per_part\":{},\"part_draws\":{},\"null_s\":{:.3},\"part_draws_per_s\":{:.1},\"draws_per_s_8parts\":{:.2}}}",
        test,
        parts.len(),
        nd,
        ndraw,
        null_s,
        f64_from_usize(ndraw) / null_s.max(1e-9),
        f64_from_usize(nd) / null_s.max(1e-9)
    );
    // the inputs of the label rule (prereg § 5)
    let (mut dd_below, mut dd_above, mut no_reach) = (0usize, 0usize, 0usize);
    let mut mex = (f64::INFINITY, f64::NEG_INFINITY);
    let mut mall = (f64::INFINITY, f64::NEG_INFINITY);
    let mut by_sym: HashMap<String, usize> = HashMap::new();
    let mut reasons = [0usize; 4];
    let (mut base_fills, mut null_ref50) = (0usize, 0.0f64);
    for q in parts {
        if let Some(o) = q.obs.as_ref() {
            let (wb, wo) = (
                worst3(&q.base.dd, &uai_of(q), &ptb_of(q)),
                worst3(&o.dd, &uai_of(q), &ptb_of(q)),
            );
            if wo[1] < wb[1] {
                dd_below += 1;
            } else if wo[1] > wb[1] {
                dd_above += 1;
            }
            for (k, m) in [(0usize, &mut mex), (1, &mut mall)] {
                let (b, x) = (
                    q.base.money.get(k).copied().unwrap_or(0.0),
                    o.money.get(k).copied().unwrap_or(0.0),
                );
                if b > 0.0 {
                    m.0 = m.0.min(100.0 * x / b);
                    m.1 = m.1.max(100.0 * x / b);
                }
            }
        }
        no_reach += usize::from(q.worst_refused == Some(0));
        for (slot, v) in reasons.iter_mut().zip(&q.cell_reasons) {
            *slot += v;
        }
        for (sym, n) in &q.cell_by_sym {
            *by_sym.entry(sym.clone()).or_default() += n;
        }
        base_fills += q.base_fills;
        let refs: Vec<f64> = q.refused.iter().map(|&h| f64_from_usize(h)).collect();
        null_ref50 += pctl(&refs, 50.0);
    }
    let total: usize = by_sym.values().sum();
    let top = by_sym
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        .map(|(s, n)| (s.clone(), *n));
    Ok(CellSummary {
        test: test.to_string(),
        parts: parts.len(),
        carrier_syms: obs_ev
            .as_ref()
            .map(|e| {
                e.carrier_idx
                    .iter()
                    .filter_map(|&i| global.get(i).cloned())
                    .collect()
            })
            .unwrap_or_default(),
        obs: obs_ev,
        q_pass: share(&|e| e.pass()),
        unmatched: has_cell.then_some(unmatched_parts),
        below_null: below_parts,
        dd_below,
        dd_above,
        no_reach,
        top_coin: top.as_ref().map(|t| t.0.clone()).unwrap_or_default(),
        top_share: top.map_or(0.0, |t| f64_from_usize(t.1) / f64_from_usize(total.max(1))),
        reasons,
        base_fills,
        null_refused_p50: null_ref50,
        money_ex: mex,
        money_all: mall,
    })
}

/// What the label rule reads of one lever cell.
pub struct CellSummary {
    pub test: String,
    pub parts: usize,
    pub obs: Option<Eval>,
    pub carrier_syms: Vec<String>,
    /// the share of the draws that pass the thesis counts
    pub q_pass: f64,
    /// parts where the null's p50 of refused fills is below half of the cell's (None without `gate.f64`)
    pub unmatched: Option<usize>,
    pub below_null: usize,
    pub dd_below: usize,
    pub dd_above: usize,
    pub no_reach: usize,
    pub top_coin: String,
    pub top_share: f64,
    pub reasons: [usize; 4],
    pub base_fills: usize,
    pub null_refused_p50: f64,
    pub money_ex: (f64, f64),
    pub money_all: (f64, f64),
}

impl CellSummary {
    /// A cell with 4 or more size-unmatched parts has its `q_c` «not read» (prereg § 4, critic G7).
    pub fn q_read(&self) -> bool {
        self.unmatched.is_none_or(|u| u < 4)
    }
}

/// The label of a cell by the pre-registered order (prereg § 5); `sigma` = the family sum.
pub fn label_of(c: &CellSummary, sigma: f64) -> &'static str {
    let Some(e) = c.obs.as_ref() else {
        return "no walk dir";
    };
    let cut = e.a >= 5 && e.carriers >= 3 && e.a_xp >= 5 && c.top_share <= 0.5;
    let selective = c.q_read() && c.q_pass < 0.05 && sigma < 0.20 && c.below_null >= 5;
    if cut && selective {
        "carried and selective"
    } else if cut {
        "cuts, within luck"
    } else if e.a >= 5 {
        "one coin"
    } else if c.dd_below >= 5 {
        "cuts by cost"
    } else if c.dd_above >= 5 {
        "worse"
    } else if c.no_reach >= 5 {
        "does not reach"
    } else {
        "not shown"
    }
}

/// `labels.csv`: one row per lever cell with the label and the counts it reads, the family sum (Bonferroni: a «not read» cell and each not-run cell enter at 0.05).
fn write_labels(out: &Path, sums: &[CellSummary], unrun: usize) -> Result<()> {
    let charged = |c: &CellSummary| if c.q_read() { c.q_pass } else { 0.05 };
    let sigma_run: f64 = sums.iter().map(charged).sum();
    let sigma = sigma_run + 0.05 * f64_from_usize(unrun);
    let mut csv = String::from(
        "cell,label,A,A_all,A_xp,carriers,carrier_coins,risers,n_fall,n_rise,sign_p,dd_below,dd_above,no_reach_parts,top_coin,top_share,below_null_parts,size_unmatched_parts,q_c,q_status,family_sum,money_ex_min_pct,money_ex_max_pct,money_all_min_pct,money_all_max_pct,refused_pause,refused_bar,refused_a2,refused_natr,s_fills,null_refused_p50_sum\n",
    );
    for c in sums {
        let na = || "NA".to_string();
        let (a, aa, ax, nc, ri, nf, nr, sp) =
            c.obs
                .as_ref()
                .map_or((na(), na(), na(), na(), na(), na(), na(), na()), |e| {
                    (
                        e.a.to_string(),
                        e.a_all.to_string(),
                        e.a_xp.to_string(),
                        e.carriers.to_string(),
                        e.risers.to_string(),
                        e.n_fall.to_string(),
                        e.n_rise.to_string(),
                        format!("{:.4}", e.sign_p),
                    )
                });
        let status = match c.unmatched {
            None => "no gate",
            Some(0) => "read",
            Some(u) if u < 4 => "read; lower bound",
            Some(_) => "not read (charged 0.05)",
        };
        csv.push_str(&format!(
            "{},{},{a},{aa},{ax},{nc},{},{ri},{nf},{nr},{sp},{},{},{},{},{:.3},{},{},{:.4},{status},{:.4},{:.1},{:.1},{:.1},{:.1},{},{},{},{},{},{:.0}\n",
            c.test,
            label_of(c, sigma),
            c.carrier_syms.join("+"),
            c.dd_below,
            c.dd_above,
            c.no_reach,
            c.top_coin,
            c.top_share,
            c.below_null,
            c.unmatched.map_or(na(), |u| u.to_string()),
            c.q_pass,
            sigma,
            c.money_ex.0,
            c.money_ex.1,
            c.money_all.0,
            c.money_all.1,
            c.reasons.first().copied().unwrap_or(0),
            c.reasons.get(1).copied().unwrap_or(0),
            c.reasons.get(2).copied().unwrap_or(0),
            c.reasons.get(3).copied().unwrap_or(0),
            c.base_fills,
            c.null_refused_p50
        ));
    }
    fs::write(out.join("labels.csv"), csv)?;
    println!(
        "{{\"stage\":\"blocknull-family\",\"cells\":{},\"unrun\":{},\"family_sum_run\":{:.4},\"family_sum\":{:.4}}}",
        sums.len(),
        unrun,
        sigma_run,
        sigma
    );
    Ok(())
}

fn uai_of(q: &PartOut) -> Vec<bool> {
    q.syms.iter().map(|s| s == UAI).collect()
}

fn ptb_of(q: &PartOut) -> Vec<bool> {
    q.syms.iter().map(|s| s == PTB).collect()
}
