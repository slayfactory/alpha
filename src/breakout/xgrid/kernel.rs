//! TK-1108: the exit kernel — one lot over its compressed tape, for one exit config. It is the engine's `Pos` state machine (`tick/pos.rs`, `tick/sim.rs::sim_tail`) written for the
//! supported key set, run on the stored ticks only (`table.rs`); omitted ticks provably change nothing. Integer prices; `f64` only in the settlement (the same operations as
//! `settle_tick`, in the same order, so the money equals the engine's).

use super::index::{LotIdx, NO_ORD};
use super::table::{
    Fnd, Lot, Sig, Table, XTick, K_R, NONE_SEQ, X_BE, X_FORCED, X_RETURN, X_RULE, X_STOP, X_TAKES,
    X_TRAIL,
};
use crate::breakout::costs::leg_fee_bps;
use crate::breakout::data::SCALE;
use crate::breakout::params::ExitCfg;
use crate::breakout::tick::{tp_lots_n, tp_mult_m};
use crate::breakout::trade::NOTIONAL_U;
use anyhow::{bail, Result};
use std::cell::{Cell, RefCell};

pub const MAXTP: usize = 24;

/// The `xseq` of a rule exit whose fill is a moment (`fill_ms`), not a stored tick: the takes keep filling on the ticks before it.
const RULE_MS_SEQ: u32 = NONE_SEQ - 1;

/// An exit config compiled once per variant: everything that does not depend on the signal.
#[derive(Clone, Debug)]
pub struct ExitC {
    /// The rule column of the variant (an index into the views' `RuleTab`): the exit is the earlier of the position's own exit and the rule's fire.
    pub rule: Option<usize>,
    pub s: i64,
    pub n_tp: usize,
    pub mults: [i64; MAXTP],
    pub s_pm: i64,
    pub a_m: i64,
    pub r_m: i64,
    pub tr: bool,
    pub be: bool,
    pub be_mode: u8,
    pub rt_f_pm: i64,
    pub rt_k: bool,
    pub slip_bps: i64,
    pub n1: i64,
    pub n2: i64,
    pub lots1: [i64; MAXTP],
    pub lots2: [i64; MAXTP],
    pub split: bool,
    pub lat_ms: i64,
    pub fee_m: f64,
    pub fee_t: f64,
    /// A 64-bit fingerprint of everything that decides a lot's outcome once its exit trigger is known: the ladder (`n_tp`, take multiples), both lots' sizes, the notionals, the slippage, the side.
    /// The decomposed kernel keeps results by it (`Memo`).
    pub fp: u64,
    /// The same for the take ladder alone (`n_tp`, take multiples): the key of the lot's ladder cache.
    pub lfp: u64,
}

fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

impl ExitC {
    /// The inputs `fp` stands for are equal: the ladder, both lots' sizes, the notionals, the slippage, the side.
    pub fn same_inputs(&self, o: &ExitC) -> bool {
        let n = self.n_tp;
        self.same_ladder(o)
            && self.lots1[..n] == o.lots1[..n]
            && self.lots2[..n] == o.lots2[..n]
            && (self.n1, self.n2, self.slip_bps, self.s) == (o.n1, o.n2, o.slip_bps, o.s)
    }

    /// The take ladder (`lfp` stands for it) is equal.
    pub fn same_ladder(&self, o: &ExitC) -> bool {
        self.n_tp == o.n_tp && self.mults[..self.n_tp] == o.mults[..o.n_tp]
    }

    pub fn new(ex: &ExitCfg, s: i64, lat_ms: i64) -> Result<ExitC> {
        if ex.n_tp == 0 || ex.n_tp > MAXTP {
            bail!("n_tp {} outside 1..={MAXTP}", ex.n_tp);
        }
        if ex.rt_s != 0 {
            bail!("rs (return hold) is not representable");
        }
        if ex.be_mode == 3 {
            bail!("bm 3 (breakeven beyond the level) is not representable");
        }
        let mut mults = [0i64; MAXTP];
        for (i, m) in mults.iter_mut().enumerate().take(ex.n_tp) {
            *m = tp_mult_m(ex, i as i64, ex.n_tp as i64);
        }
        let (n1, n2) = ex.lots(NOTIONAL_U);
        let mut lots1 = [0i64; MAXTP];
        let mut lots2 = [0i64; MAXTP];
        for (d, v) in lots1.iter_mut().zip(tp_lots_n(ex, n1)) {
            *d = v;
        }
        if n2 > 0 {
            for (d, v) in lots2.iter_mut().zip(tp_lots_n(ex, n2)) {
                *d = v;
            }
        }
        let mut lfp = mix64(ex.n_tp as u64);
        for &v in &mults[..ex.n_tp] {
            lfp = mix64(lfp ^ v as u64);
        }
        let mut fp = lfp;
        for &v in lots1[..ex.n_tp].iter().chain(&lots2[..ex.n_tp]) {
            fp = mix64(fp ^ v as u64);
        }
        for v in [n1, n2, ex.slip_bps, s] {
            fp = mix64(fp ^ v as u64);
        }
        Ok(ExitC {
            rule: None,
            s,
            n_tp: ex.n_tp,
            mults,
            s_pm: ex.s_pm,
            a_m: ex.a_m,
            r_m: ex.r_m,
            tr: ex.tr,
            be: ex.be,
            be_mode: ex.be_mode,
            rt_f_pm: ex.rt_f_pm,
            rt_k: ex.rt_k,
            slip_bps: ex.slip_bps,
            n1,
            n2,
            lots1,
            lots2,
            split: ex.split(),
            lat_ms,
            fee_m: leg_fee_bps(false),
            fee_t: leg_fee_bps(true),
            fp,
            lfp,
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    pub ms: i64,
    pub px: i64,
    pub u: i64,
    pub maker: bool,
}

#[derive(Clone, Debug)]
pub struct LotRes {
    pub exit_ms: i64,
    pub kind: u8,
    pub takes: u32,
    pub n_legs: usize,
    pub legs: [Leg; MAXTP + 1],
    pub unres: bool,
}

/// A rule exit of a signal (`xcols.rs` fire column): the rule fires at `fire_ms` and its exit order fills at `(fill_ms, fill_p)` (frame price). The position's own exit wins when its trigger tick
/// is at or before `fire_ms`; otherwise the exit is pending from the first tick after `fire_ms` and takes keep filling on the ticks before `fill_ms`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rule {
    pub fire_ms: i64,
    pub fill_ms: i64,
    pub fill_p: i64,
}

/// The fire columns of a window (`xcols.rs`) as plain arrays by rule index: `fire` (the moment the rule fires), `fill_ms`, `fill_p` (the exit fill, frame price); `i64::MAX` = never.
#[derive(Clone, Debug, Default)]
pub struct RuleTab {
    pub names: Vec<String>,
    pub fire: Vec<Vec<i64>>,
    pub fill_ms: Vec<Vec<i64>>,
    pub fill_p: Vec<Vec<i64>>,
}

impl RuleTab {
    /// The rule of signal row `i` under rule column `col`: `None` when the variant has no rule, the rule never fires or its fill is not inside the horizon.
    #[inline]
    pub fn at(&self, col: Option<usize>, i: usize) -> Option<Rule> {
        let k = col?;
        let f = *self.fire.get(k)?.get(i)?;
        let m = *self.fill_ms.get(k)?.get(i)?;
        (f != i64::MAX && m != i64::MAX).then(|| Rule {
            fire_ms: f,
            fill_ms: m,
            fill_p: self.fill_p[k][i],
        })
    }

    /// The fire columns of a read `xcols` directory, rows checked against the table.
    pub fn from_xcols(x: &super::xcols::Xcols) -> RuleTab {
        let mut t = RuleTab::default();
        for n in x.fire_cols() {
            if let Some(f) = x.fire(n) {
                t.names.push(n.to_string());
                t.fire.push(f.ms.to_vec());
                t.fill_ms.push(f.fill_ms.to_vec());
                t.fill_p.push(f.fill_p.to_vec());
            }
        }
        t
    }
}

const MEMO_N: usize = 256;
/// A take level and the first R head above it (key: the take multiple).
const M_TP: u8 = 1;
/// The first R head at the arm distance (key: the distance).
const M_ARM: u8 = 2;
/// `first_after(k, level)`: the first tick after head `k` at or below `level` (keys: `k`, `level`).
const M_G: u8 = 3;
/// `trail_after(k, r)`: the first tick after head `k` that falls `r` below the running maximum in force (keys: `k`, `r`).
const M_TR: u8 = 4;
/// Take ladders kept per lot (the take levels and their first R heads, keyed by the multiples).
const LADN: usize = 32;
/// Results kept per lot (`LotOut` by the config's fingerprint and the trigger).
const RESN: usize = 256;

#[derive(Clone, Copy, Debug, Default)]
struct Ent {
    gen: u32,
    kind: u8,
    key: i64,
    key2: i64,
    a: i64,
    b: i64,
}

/// What a lot's walk comes to under one exit config: the exit, the kind, the takes filled, the money of the lot.
#[derive(Clone, Copy, Debug, Default)]
pub struct LotOut {
    pub exit_ms: i64,
    pub kind: u8,
    pub takes: u32,
    pub unres: bool,
    pub gross: f64,
    pub fees: f64,
    pub funding: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct ResEnt {
    gen: u32,
    kind: u8,
    fp: u64,
    it: u64,
    out: LotOut,
}

/// A take ladder of one lot: the fingerprint of the multiples it was computed for, the levels `e + nat(..)` and the first R head ordinal above each level (-1: none).
#[derive(Clone, Debug)]
struct Lad {
    gen: u32,
    lfp: u64,
    lvl: [i64; MAXTP],
    ord: [i32; MAXTP],
}

impl Default for Lad {
    fn default() -> Lad {
        Lad {
            gen: 0,
            lfp: 0,
            lvl: [0; MAXTP],
            ord: [-1; MAXTP],
        }
    }
}

/// Per-lot results of pure functions of (lot, key), kept while the evaluator runs many exit configs over the same lot (rung 7): a take level and the first R head above it (key: the take
/// multiple), the first R head at the arm distance, the first tick after a head at or below a level, the first trail trigger after a head, whole take ladders. A direct-mapped table of
/// `MEMO_N` entries; an entry is valid for the generation of the lot it was computed for (`bind` starts a new generation when the lot changes). Single-threaded by construction (`Cell`), one
/// per worker thread.
#[derive(Debug)]
pub struct Memo {
    lot: Cell<usize>,
    gen: Cell<u32>,
    ent: Box<[Cell<Ent>]>,
    lad: RefCell<Vec<Lad>>,
    res: Box<[Cell<ResEnt>]>,
    /// Lots whose result was found in `res`.
    pub(super) rhit: Cell<u64>,
    /// Lots run by the decomposed kernel / handed to the event kernel (counters of the thread).
    pub(super) fast: Cell<u64>,
    fell: Cell<u64>,
    /// Lookups and misses of the search memo (the misses are the searches actually run).
    looks: Cell<u64>,
    miss: Cell<u64>,
    flip: Cell<bool>,
    /// The reasons of `fell`: a rule exit, a degenerate trail or no head.
    why: [Cell<u64>; 2],
}

impl Default for Memo {
    fn default() -> Memo {
        Memo {
            lot: Cell::new(0),
            gen: Cell::new(1),
            ent: vec![Cell::new(Ent::default()); MEMO_N].into_boxed_slice(),
            lad: RefCell::new(vec![Lad::default(); LADN]),
            res: vec![Cell::new(ResEnt::default()); RESN].into_boxed_slice(),
            rhit: Cell::new(0),
            fast: Cell::new(0),
            fell: Cell::new(0),
            looks: Cell::new(0),
            miss: Cell::new(0),
            flip: Cell::new(false),
            why: Default::default(),
        }
    }
}

impl Memo {
    /// Lots whose result came from the result cache.
    pub fn res_hits(&self) -> u64 {
        self.rhit.get()
    }

    #[inline(always)]
    fn res_slot(fp: u64, it: usize, kind: u8) -> usize {
        let h = (fp ^ (it as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ u64::from(kind))
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (h >> (64 - 8)) as usize
    }

    #[inline(always)]
    fn res_get(&self, fp: u64, it: usize, kind: u8) -> Option<LotOut> {
        let i = Self::res_slot(fp, it, kind);
        let g = self.gen.get();
        for w in [i, i ^ 1] {
            let e = self.res[w].get();
            if e.gen == g && e.fp == fp && e.it == it as u64 && e.kind == kind {
                return Some(e.out);
            }
        }
        None
    }

    #[inline(always)]
    fn res_put(&self, fp: u64, it: usize, kind: u8, out: LotOut) {
        let i = Self::res_slot(fp, it, kind);
        let g = self.gen.get();
        let w = if self.res[i].get().gen != g {
            i
        } else if self.res[i ^ 1].get().gen != g {
            i ^ 1
        } else {
            self.flip.set(!self.flip.get());
            i ^ usize::from(self.flip.get())
        };
        self.res[w].set(ResEnt {
            gen: g,
            kind,
            fp,
            it: it as u64,
            out,
        });
    }

    /// (lots run by the decomposed kernel, lots it handed to the event kernel) with this memo.
    pub fn counts(&self) -> (u64, u64) {
        (self.fast.get(), self.fell.get())
    }

    /// The entries computed for another lot are void from here on.
    #[inline]
    pub fn bind(&self, lot: &Lot) {
        let k = std::ptr::from_ref(lot) as usize;
        if self.lot.get() != k {
            self.lot.set(k);
            let g = self.gen.get().wrapping_add(1);
            if g == 0 {
                for e in self.ent.iter() {
                    e.set(Ent::default());
                }
                for l in self.lad.borrow_mut().iter_mut() {
                    l.gen = 0;
                }
                for r in self.res.iter() {
                    r.set(ResEnt::default());
                }
                self.gen.set(1);
            } else {
                self.gen.set(g);
            }
        }
    }

    #[inline(always)]
    fn slot(kind: u8, key: i64, key2: i64) -> usize {
        let h = ((key as u64)
            ^ (key2 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ (u64::from(kind) << 58))
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (h >> (64 - 8)) as usize
    }

    #[inline(always)]
    fn get(&self, kind: u8, key: i64, key2: i64) -> Option<(i64, i64)> {
        self.looks.set(self.looks.get() + 1);
        let i = Self::slot(kind, key, key2);
        let g = self.gen.get();
        for w in [i, i ^ 1] {
            let e = self.ent[w].get();
            if e.gen == g && e.kind == kind && e.key == key && e.key2 == key2 {
                return Some((e.a, e.b));
            }
        }
        None
    }

    /// Two ways per set: a way of the current generation is replaced only when both are in use (then the one not replaced last time).
    #[inline(always)]
    fn put(&self, kind: u8, key: i64, key2: i64, a: i64, b: i64) {
        self.miss.set(self.miss.get() + 1);
        let i = Self::slot(kind, key, key2);
        let g = self.gen.get();
        let w = if self.ent[i].get().gen != g {
            i
        } else if self.ent[i ^ 1].get().gen != g {
            i ^ 1
        } else {
            self.flip.set(!self.flip.get());
            i ^ usize::from(self.flip.get())
        };
        self.ent[w].set(Ent {
            gen: g,
            kind,
            key,
            key2,
            a,
            b,
        });
    }
}

/// The memos of one signal's two lots (lot 1 and the second lot of a split config).
#[derive(Debug, Default)]
pub struct Memo2 {
    pub m: [Memo; 2],
}

/// Makes the fingerprints of a set of exit configs exact: two configs with the same `fp` (`lfp`) must have the same inputs, and a pair that does not (a 64-bit collision, odds ~1e-10 a run) gets a
/// deterministic salt on its later member, so a result cache hit is exact, not a bet on the hash. Returns the number of salted fingerprints. Called once when a block of configs is built.
pub fn resolve_fingerprints(cs: &mut [Option<ExitC>]) -> usize {
    let mut salted = 0;
    for i in 1..cs.len() {
        let (a, b) = cs.split_at_mut(i);
        let Some(ci) = b[0].as_mut() else { continue };
        loop {
            let mut changed = false;
            for cj in a.iter().flatten() {
                if cj.fp == ci.fp && !cj.same_inputs(ci) {
                    ci.fp = mix64(ci.fp ^ 0x5A17_ED00_F00D_0001);
                    changed = true;
                    salted += 1;
                }
                if cj.lfp == ci.lfp && !cj.same_ladder(ci) {
                    ci.lfp = mix64(ci.lfp ^ 0x5A17_ED00_F00D_0002);
                    changed = true;
                    salted += 1;
                }
            }
            if !changed {
                break;
            }
        }
    }
    salted
}

impl Memo2 {
    /// Everything kept for the lot it was bound to is void: the exit configs of the next block have their own fingerprints (checked per block), nothing may carry over.
    pub fn reset(&self) {
        for m in &self.m {
            m.lot.set(0);
        }
    }

    /// Lookups and misses of the memos.
    pub fn memo_counts(&self) -> (u64, u64) {
        (
            self.m[0].looks.get() + self.m[1].looks.get(),
            self.m[0].miss.get() + self.m[1].miss.get(),
        )
    }

    /// The reasons the decomposed kernel handed lots to the event kernel (a rule exit; a degenerate trail or no head).
    pub fn why(&self) -> [u64; 2] {
        std::array::from_fn(|i| self.m[0].why[i].get() + self.m[1].why[i].get())
    }

    /// (lots run by the decomposed kernel, lots it handed to the event kernel) so far.
    pub fn res_hits(&self) -> u64 {
        self.m[0].res_hits() + self.m[1].res_hits()
    }

    pub fn counts(&self) -> (u64, u64) {
        (
            self.m[0].fast.get() + self.m[1].fast.get(),
            self.m[0].fell.get() + self.m[1].fell.get(),
        )
    }
}

pub struct LotIn<'a> {
    /// The rule exit of this signal, if the variant has one and it fires and fills inside the horizon.
    pub rule: Option<Rule>,
    pub lot: &'a Lot,
    pub ticks: &'a [XTick],
    pub lp: i64,
    pub unit_tp: i64,
    pub unit_tr: i64,
    pub notional: i64,
    pub lots: &'a [i64; MAXTP],
    /// The index of the lot's ticks (`index.rs`): the segment kernel visits only the segment heads, the event kernel jumps by the index.
    pub ix: &'a LotIdx,
    /// Results shared by the exit configs of a block over this lot (`Memo`); the event kernel binds it to the lot.
    pub memo: &'a Memo,
}

/// `a · b · c / den` as the engine writes it (`i128` product, truncating division) without a 128-bit division or a 128-bit conversion call:
/// an `f64` estimate from the three `i64` factors (each exact in `f64` below 2^53, the quotient within ±1 below 4e15), then the exact
/// correction with 128-bit products (inline multiplies). Outside that range — or for a negative product — the engine's own division.
#[inline(always)]
pub(super) fn mdiv(a: i64, b: i64, c: i64, den: i64) -> i64 {
    // the common case: the product fits in 64 bits, and the division by a constant is a multiply and a shift
    if let Some(n) = a.checked_mul(b).and_then(|x| x.checked_mul(c)) {
        if n >= 0 {
            return n / den;
        }
    }
    // multiplied by the reciprocal (a constant after inlining): the estimate only has to be within a few units, the correction below is exact
    let est = a as f64 * b as f64 * c as f64 * (1.0 / den as f64);
    let num = i128::from(a) * i128::from(b) * i128::from(c);
    let d = i128::from(den);
    if !(0.0..4.0e15).contains(&est) {
        return (num / d) as i64;
    }
    let mut q = est as i64 as i128;
    while q * d > num {
        q -= 1;
    }
    while (q + 1) * d <= num {
        q += 1;
    }
    q as i64
}

/// The engine's `nat(unit, x_m) = ea · unit · x_m / (SCALE · 1000)`.
#[inline(always)]
pub(super) fn nat(ea: i64, unit: i64, x_m: i64) -> i64 {
    mdiv(ea, unit, x_m, SCALE * 1000)
}

struct St {
    e: i64,
    s: i64,
    tps: [i64; MAXTP],
    /// Take levels `tps[..tps_known]` are computed (the segment kernel computes a level when the take before it has filled).
    tps_known: usize,
    ea: i64,
    unit_tp: i64,
    n: usize,
    lots: [i64; MAXTP],
    next_tp: usize,
    rem: i64,
    stop_base: i64,
    be_on: bool,
    armed: bool,
    trail: i64,
    maxp: i64,
    a_dist: i64,
    r_dist: i64,
    touched: bool,
    legs: [Leg; MAXTP + 1],
    n_legs: usize,
}

impl St {
    #[inline]
    fn fill_takes(&mut self, c: &ExitC, ms: i64, p: i64) {
        while self.next_tp < self.n {
            if self.next_tp >= self.tps_known {
                self.tps[self.next_tp] = self.e + nat(self.ea, self.unit_tp, c.mults[self.next_tp]);
                self.tps_known = self.next_tp + 1;
            }
            if p <= self.tps[self.next_tp] {
                break;
            }
            let lot = self.lots[self.next_tp];
            self.legs[self.n_legs] = Leg {
                ms,
                px: self.s * self.tps[self.next_tp],
                u: lot,
                maker: true,
            };
            self.n_legs += 1;
            self.rem -= lot;
            if c.be && matches!((c.be_mode, self.next_tp), (0, 0) | (2, 1)) {
                self.be_on = true;
                self.stop_base = self.stop_base.max(self.e);
            }
            self.next_tp += 1;
        }
    }

    /// `Pos::on_trade_inner` for the supported keys: `Some(kind)` — an exit triggered on this trade.
    #[inline]
    fn on_trade(&mut self, c: &ExitC, lp: i64, rt_d: i64, ms: i64, p: i64) -> Option<u8> {
        self.on_trade_x(c, lp, rt_d, ms, p, false)
    }

    /// `on_trade`; `rule_due` — a rule exit (the engine's external exit, `tz_due`) is due at this trade: the engine checks it after the stops and the takes and BEFORE the return rule, so the
    /// return rule does not fire on this trade.
    #[inline]
    fn on_trade_x(
        &mut self,
        c: &ExitC,
        lp: i64,
        rt_d: i64,
        ms: i64,
        p: i64,
        rule_due: bool,
    ) -> Option<u8> {
        let trail_lvl = if self.armed { self.trail } else { i64::MIN };
        let sp = self.stop_base.max(trail_lvl);
        if p <= sp {
            return Some(if trail_lvl > self.stop_base {
                X_TRAIL
            } else if self.be_on {
                X_BE
            } else {
                X_STOP
            });
        }
        self.fill_takes(c, ms, p);
        if self.rem <= 0 {
            return Some(X_TAKES);
        }
        self.maxp = self.maxp.max(p);
        if !self.armed && c.tr && self.maxp - self.e >= self.a_dist {
            self.armed = true;
        }
        if self.armed {
            self.trail = self.trail.max(self.maxp - self.r_dist);
        }
        if c.rt_f_pm > 0 {
            if !self.touched && p >= lp {
                self.touched = true;
            }
            if self.touched && rt_d > 0 && !rule_due {
                let dist = if c.rt_k && self.next_tp > 0 { 0 } else { rt_d };
                if p <= lp - dist {
                    return Some(X_RETURN);
                }
            }
        }
        None
    }
}

fn init(c: &ExitC, li: &LotIn, lazy: bool) -> (St, i64, i64) {
    let e = li.lot.e;
    let ea = e.abs();
    let mut st = St {
        e,
        s: c.s,
        tps: [0; MAXTP],
        tps_known: 0,
        ea,
        unit_tp: li.unit_tp,
        n: c.n_tp,
        lots: *li.lots,
        next_tp: 0,
        rem: li.notional,
        stop_base: e - mdiv(ea, c.s_pm, 1, 100_000),
        be_on: false,
        armed: false,
        trail: i64::MIN,
        maxp: li.lot.p0,
        a_dist: if c.tr { nat(ea, li.unit_tr, c.a_m) } else { 0 },
        r_dist: if c.tr { nat(ea, li.unit_tr, c.r_m) } else { 0 },
        touched: li.lot.pre != 0,
        legs: [Leg::default(); MAXTP + 1],
        n_legs: 0,
    };
    if !lazy {
        for i in 0..c.n_tp {
            st.tps[i] = e + nat(ea, li.unit_tp, c.mults[i]);
        }
        st.tps_known = c.n_tp;
    }
    let lp = li.lp;
    let rt_d = if c.rt_f_pm > 0 {
        mdiv(lp.abs(), c.rt_f_pm, 1, 100_000)
    } else {
        0
    };
    (st, lp, rt_d)
}

/// The end of a lot's walk: the exit (or the forced close at the last tick), the closing leg, the result.
fn finish(
    c: &ExitC,
    li: &LotIn,
    st: &mut St,
    exit: Option<(i64, i64, u8)>,
    pending: Option<(u32, i64, i64, u8)>,
) -> LotRes {
    let mut exit = exit;
    // a trail distance that rounds to 0 makes the trail fire on any tick: the compressed tape does not hold those ticks — never silent
    let mut unres = c.tr && st.r_dist <= 0;
    if exit.is_none() {
        match pending {
            Some((xseq, xms, xp, kind)) if xseq != NONE_SEQ => exit = Some((xms, xp, kind)),
            _ => {
                // no trigger, or a trigger whose exit fill lies beyond the stored tape: the engine's `Forced` at the last tick when the tape ended, otherwise unresolved
                unres |= li.lot.eod == 0;
                exit = Some((li.lot.last_ms, li.lot.last_p, X_FORCED));
            }
        }
    }
    let (xm, xp, kind) = exit.unwrap_or((li.lot.last_ms, li.lot.last_p, X_FORCED));
    if kind != X_TAKES {
        let px_frame = xp - mdiv(xp.abs(), c.slip_bps, 1, 10_000);
        st.legs[st.n_legs] = Leg {
            ms: xm,
            px: c.s * px_frame,
            u: st.rem,
            maker: false,
        };
        st.n_legs += 1;
    }
    LotRes {
        exit_ms: xm,
        kind,
        takes: st.next_tp as u32,
        n_legs: st.n_legs,
        legs: st.legs,
        unres,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    Reference,
    Segment,
    Event,
    /// The decomposed event kernel (`replay_fast`): the exit tick as the earliest of the independent triggers, each searched once per lot and kept in the lot's `Memo`.
    Fast,
}

/// One lot over its stored ticks (the reference kernel: every stored tick, exactly the engine's state machine). The exit is the engine's: a trigger tick makes the exit pending until its
/// exit-fill tick (stored with the trigger); takes keep filling in between.
pub fn replay(c: &ExitC, li: &LotIn) -> LotRes {
    let (mut st, lp, rt_d) = init(c, li, false);
    let mut exit: Option<(i64, i64, u8)> = None;
    let mut pending: Option<(u32, i64, i64, u8)> = None;
    for (k, t) in li.ticks.iter().enumerate() {
        // the rule is due at the first trade at or after its moment: the lot's first trade when the moment is not later, else a stored trade at exactly that ms
        let due = li
            .rule
            .is_some_and(|r| (k == 0 && r.fire_ms <= t.ms) || t.ms == r.fire_ms);
        if let (None, Some(r), true) = (pending, li.rule, k > 0) {
            if t.ms > r.fire_ms {
                // the rule fired before this tick and no own exit was triggered: the rule's exit order is pending, the fill is the column's (the first trade at or after the moment is not stored)
                pending = Some((RULE_MS_SEQ, r.fill_ms, r.fill_p, X_RULE));
            }
        }
        if let Some((xseq, xms, _, _)) = pending {
            if xseq == RULE_MS_SEQ {
                if t.ms >= xms {
                    break;
                }
            } else if xseq != NONE_SEQ && t.seq >= xseq {
                break;
            }
            st.fill_takes(c, t.ms, t.p);
            continue;
        }
        if let Some(kind) = st.on_trade_x(c, lp, rt_d, t.ms, t.p, due) {
            if kind == X_TAKES {
                exit = Some((t.ms, t.p, kind));
                break;
            }
            if t.xseq == t.seq {
                exit = Some((t.xms, t.xp, kind));
                break;
            }
            pending = Some((t.xseq, t.xms, t.xp, kind));
        } else if let (true, Some(r)) = (due, li.rule) {
            if k == 0 {
                // the rule is already in force at the lot's first trade (a second lot that fills after the moment): that trade is the trigger, its stored exit fill is the order's fill
                if t.xseq == t.seq {
                    exit = Some((t.xms, t.xp, X_RULE));
                    break;
                }
                pending = Some((t.xseq, t.xms, t.xp, X_RULE));
            } else {
                pending = Some((RULE_MS_SEQ, r.fill_ms, r.fill_p, X_RULE));
            }
        }
    }
    if let (None, None, Some(r)) = (exit, pending, li.rule) {
        // no stored tick after the moment, but the raw tape reached it (the compression drops trailing ticks that change nothing): the rule fires on the way out
        if r.fire_ms <= li.lot.last_ms {
            pending = Some((RULE_MS_SEQ, r.fill_ms, r.fill_p, X_RULE));
        }
    }
    finish(c, li, &mut st, exit, pending)
}

/// The segment kernel: the same state machine as `replay`, visiting only the segment heads (the R and T ticks and the first tick of the lot). Inside a segment every threshold of the state
/// is constant after its head, so the first trigger is the first stored A tick (a strictly falling run of prices) at or below the tightest threshold: found by one comparison against the
/// segment's last price and a binary search. Exact by the proof in `map.md` (omitted ticks change nothing); checked against `replay` and the engine on random tapes (`tests.rs`).
pub fn replay_seg(c: &ExitC, li: &LotIn) -> LotRes {
    if li.rule.is_some() {
        // a rule fires between stored ticks: the reference kernel is the specification of that case
        return replay(c, li);
    }
    let (mut st, lp, rt_d) = init(c, li, true);
    let ticks = li.ticks;
    let heads = &li.ix.hd[..];
    let mut exit: Option<(i64, i64, u8)> = None;
    let mut pending: Option<(u32, i64, i64, u8)> = None;
    for (k, &h) in heads.iter().enumerate() {
        let h = h as usize;
        let t = &ticks[h];
        if let Some((xseq, ..)) = pending {
            if xseq != NONE_SEQ && t.seq >= xseq {
                break;
            }
            st.fill_takes(c, t.ms, t.p);
            continue;
        }
        let mut trig: Option<(&XTick, u8)> = None;
        if let Some(kind) = st.on_trade(c, lp, rt_d, t.ms, t.p) {
            trig = Some((t, kind));
        } else {
            let end = heads.get(k + 1).map_or(ticks.len(), |&x| x as usize);
            if end > h + 1 {
                // thresholds of the rest of the segment
                let trail_lvl = if st.armed { st.trail } else { i64::MIN };
                let sp = st.stop_base.max(trail_lvl);
                let rl = if c.rt_f_pm > 0 && st.touched && rt_d > 0 {
                    lp - if c.rt_k && st.next_tp > 0 { 0 } else { rt_d }
                } else {
                    i64::MIN
                };
                let thr = sp.max(rl);
                if ticks[end - 1].p <= thr {
                    let rel = ticks[h + 1..end].partition_point(|x| x.p > thr);
                    let t2 = &ticks[h + 1 + rel];
                    let kind = if t2.p <= sp {
                        if trail_lvl > st.stop_base {
                            X_TRAIL
                        } else if st.be_on {
                            X_BE
                        } else {
                            X_STOP
                        }
                    } else {
                        X_RETURN
                    };
                    trig = Some((t2, kind));
                }
            }
        }
        if let Some((t, kind)) = trig {
            if kind == X_TAKES {
                exit = Some((t.ms, t.p, kind));
                break;
            }
            if t.xseq == t.seq {
                exit = Some((t.xms, t.xp, kind));
                break;
            }
            pending = Some((t.xseq, t.xms, t.xp, kind));
        }
    }
    finish(c, li, &mut st, exit, pending)
}

/// The tick index of the first tick of segment `k` (head included when `head`) whose price is at or below `x`; the A ticks of a segment fall strictly, so it is a binary search.
#[inline]
fn first_in_seg(ticks: &[XTick], ix: &LotIdx, k: usize, x: i64, head: bool) -> Option<usize> {
    let h = ix.hd[k] as usize;
    if head && ticks[h].p <= x {
        return Some(h);
    }
    let end = ix
        .hd
        .get(k + 1)
        .map_or(ticks.len(), |&e| (e as usize).min(ticks.len()));
    let a = &ticks[h + 1..end];
    let i = a.partition_point(|t| t.p > x);
    (i < a.len()).then_some(h + 1 + i)
}

/// The ordinal of the first R head above the next take level (-1: none), the level computed when first needed; both come from the lot's memo when an exit config over this lot already asked
/// for the same take multiple.
#[inline]
fn tp_ord(st: &mut St, c: &ExitC, ix: &LotIdx, memo: &Memo) -> i64 {
    let j = st.next_tp;
    let mult = c.mults[j];
    let (tp, o) = memo.get(M_TP, mult, 0).unwrap_or_else(|| {
        let tp = st.e + nat(st.ea, st.unit_tp, mult);
        let i = ix.rp.partition_point(|&p| p <= tp);
        let o = ix.rord.get(i).map_or(-1, |&o| i64::from(o));
        memo.put(M_TP, mult, 0, tp, o);
        (tp, o)
    });
    if j >= st.tps_known {
        st.tps[j] = tp;
        st.tps_known = j + 1;
    }
    o
}

/// The event kernel: the same state machine, but it does not walk the ticks at all. Between two events — a take fill (the first R head above the next take level), the arming of the trail
/// (the first R head at `e + a_dist`), the first touch of the level (the T head) — the thresholds are fixed, the trail follows the running maximum, and the first trigger is found by
/// queries on the lot's index: the first tick at or below the stop / return level (block minima) and the first segment whose depth reaches the trail distance (block minima of the depths),
/// then a binary search inside the segment. The state is caught up (running maximum, trail) just before an event tick, which `St::on_trade` then processes as the engine does. Exact by the
/// argument in `map.md`; checked against `replay`, `replay_seg` and the engine on random tapes (`tests.rs`). Degenerate trail distances (≤ 0) fall back to the segment kernel.
pub fn replay_ev(c: &ExitC, li: &LotIn) -> LotRes {
    if let (Some(r), Some(t0)) = (li.rule, li.ticks.first()) {
        if r.fire_ms <= t0.ms {
            // the rule is already in force at the lot's first trade: the reference kernel ends within a few ticks
            return replay(c, li);
        }
    }
    let ix = li.ix;
    let memo = li.memo;
    memo.bind(li.lot);
    // a rule exit: the own exit is searched only on the ticks at or before `fire_ms` (a truncated view of the same tape and index), the rule decides the rest
    let tk_full = li.ticks;
    let (kcut, rule) = match li.rule {
        // the raw tape must have reached the moment (`last_ms`), else no trade at or after it exists and the rule never fires
        Some(r) if r.fire_ms <= li.lot.last_ms => {
            (tk_full.partition_point(|t| t.ms < r.fire_ms), Some(r))
        }
        _ => (tk_full.len(), None),
    };
    let nh = if rule.is_some() {
        ix.hd.partition_point(|&h| (h as usize) < kcut)
    } else {
        ix.hd.len()
    };
    let (mut st, lp, rt_d) = init(c, li, true);
    if nh == 0 || (c.tr && (st.a_dist <= 0 || st.r_dist <= 0)) {
        return replay_seg(c, li);
    }
    let tk = &tk_full[..kcut];
    // the first tick: always an event
    let mut ko = 0usize;
    let mut trig: Option<(usize, u8)> = None;
    {
        let t = &tk[ix.hd[0] as usize];
        if let Some(kind) = st.on_trade(c, lp, rt_d, t.ms, t.p) {
            trig = Some((ix.hd[0] as usize, kind));
        }
    }
    while trig.is_none() {
        let rl_on = c.rt_f_pm > 0 && rt_d > 0;
        let rl = if rl_on && st.touched {
            lp - if c.rt_k && st.next_tp > 0 { 0 } else { rt_d }
        } else {
            i64::MIN
        };
        let l0 = st.stop_base.max(rl);
        // the next event (a head ordinal after `ko`)
        let mut ev = nh;
        if st.next_tp < st.n {
            let o = tp_ord(&mut st, c, ix, memo);
            if o >= 0 {
                ev = ev.min(o as usize);
            }
        }
        if c.tr && !st.armed {
            let (o, _) = memo.get(M_ARM, st.a_dist, 0).unwrap_or_else(|| {
                let x = st.e + st.a_dist;
                let i = ix.rp.partition_point(|&p| p < x);
                let o = ix.rord.get(i).map_or(-1, |&o| i64::from(o));
                memo.put(M_ARM, st.a_dist, 0, o, 0);
                (o, 0)
            });
            if o >= 0 {
                ev = ev.min(o as usize);
            }
        }
        if rl_on && !st.touched && ix.t_ord != NO_ORD {
            ev = ev.min(ix.t_ord as usize);
        }
        let ev = ev.max(ko + 1);
        // the first trigger before the event: the stop / return level …
        // (without a rule the first tick after the first at or below the level is the same for every start `ko` before it: the memo holds it per level)
        let cached = if rule.is_none() {
            let f = first_after(tk, ix, memo, 0, l0).0;
            // a stale hit (a level that rose since: the breakeven, the return rule) may point at or before the start: search locally then
            (f < 0 || f as usize > ix.hd[ko] as usize).then_some(f)
        } else {
            None
        };
        let mut best: Option<usize> = match cached {
            Some(f) => (f >= 0).then_some(f as usize),
            None => {
                let mut b = first_in_seg(tk, ix, ko, l0, false);
                if b.is_none() {
                    if let Some(k) = ix.h_smin.first_le(&ix.smin, ko + 1, ev, l0) {
                        b = first_in_seg(tk, ix, k, l0, true);
                    }
                }
                b
            }
        };
        // … and the trail
        if st.armed {
            let mut tb = first_in_seg(tk, ix, ko, ix.rb[ko] - st.r_dist, false);
            if tb.is_none() {
                if let Some(k) = ix.h_nd.first_le(&ix.nd, ko + 1, ev, -st.r_dist) {
                    tb = first_in_seg(tk, ix, k, ix.rb[k] - st.r_dist, true);
                }
            }
            best = match (best, tb) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
        if let Some(it) = best.filter(|&i| ev >= nh || i < ix.hd[ev] as usize) {
            // the segment of the trigger tick, the running maximum before it, the kind
            let k = ix.hd.partition_point(|&h| h as usize <= it) - 1;
            let is_head = ix.hd[k] as usize == it;
            let mx = if is_head && tk[it].kind & K_R != 0 {
                if k == 0 {
                    li.lot.p0
                } else {
                    ix.rb[k - 1]
                }
            } else {
                ix.rb[k]
            };
            let trail_lvl = if st.armed {
                st.trail.max(mx - st.r_dist)
            } else {
                i64::MIN
            };
            let sp = st.stop_base.max(trail_lvl);
            let kind = if tk[it].p <= sp {
                if trail_lvl > st.stop_base {
                    X_TRAIL
                } else if st.be_on {
                    X_BE
                } else {
                    X_STOP
                }
            } else {
                X_RETURN
            };
            trig = Some((it, kind));
            break;
        }
        if ev >= nh {
            break;
        }
        // the event tick: catch the state up to just before it, then the engine's step
        let t = &tk[ix.hd[ev] as usize];
        let mx = if t.kind & K_R != 0 {
            ix.rb[ev - 1]
        } else {
            ix.rb[ev]
        };
        st.maxp = st.maxp.max(mx);
        if st.armed {
            st.trail = st.trail.max(mx - st.r_dist);
        }
        ko = ev;
        if let Some(kind) = st.on_trade(c, lp, rt_d, t.ms, t.p) {
            trig = Some((ix.hd[ev] as usize, kind));
        }
    }
    ev_tail(c, li, &mut st, trig, (rule, kcut, nh), (lp, rt_d), None)
}

/// What follows a trigger found by the event kernel or by `replay_fast` (the state `st` holds the takes filled before it): the rule's cut, the exit fill, the takes that keep filling while the
/// exit is pending, the closing leg.
fn ev_tail(
    c: &ExitC,
    li: &LotIn,
    st: &mut St,
    mut trig: Option<(usize, u8)>,
    (rule, kcut, nh): (Option<Rule>, usize, usize),
    (lp, rt_d): (i64, i64),
    ord: Option<&[i32]>,
) -> LotRes {
    let ix = li.ix;
    let memo = li.memo;
    // the head ordinal above the next take level: the caller's ladder has it when every level is known (the same search `tp_ord` makes), else `tp_ord`
    let next_ord = |st: &mut St| -> i64 {
        match ord {
            Some(o) if st.tps_known >= st.n => i64::from(o[st.next_tp]),
            _ => tp_ord(st, c, ix, memo),
        }
    };
    let tk_full = li.ticks;
    let mut exit: Option<(i64, i64, u8)> = None;
    let mut pending: Option<(u32, i64, i64, u8)> = None;
    // the stored ticks at exactly the rule's ms are the first trades at or after it: the engine checks the stops and the takes on them, then the rule (before the return rule); the state is
    // caught up to the cut first
    if let (None, Some(r)) = (trig, rule) {
        let kc2 = tk_full.partition_point(|t| t.ms <= r.fire_ms);
        if kc2 > kcut {
            let mx = ix.rb[nh - 1];
            st.maxp = st.maxp.max(mx);
            if st.armed {
                st.trail = st.trail.max(mx - st.r_dist);
            }
            for (k, t) in tk_full.iter().enumerate().take(kc2).skip(kcut) {
                if let Some(kind) = st.on_trade_x(c, lp, rt_d, t.ms, t.p, true) {
                    trig = Some((k, kind));
                    break;
                }
            }
        }
    }
    if let Some((it, kind)) = trig {
        let t = &tk_full[it];
        if kind == X_TAKES {
            exit = Some((t.ms, t.p, kind));
        } else if t.xseq == t.seq {
            exit = Some((t.xms, t.xp, kind));
        } else {
            pending = Some((t.xseq, t.xms, t.xp, kind));
            // takes keep filling on the R heads before the exit-fill tick
            let xseq = t.xseq;
            while st.next_tp < st.n {
                let o = next_ord(st);
                if o < 0 {
                    break;
                }
                let hi = ix.hd[o as usize] as usize;
                let tt = &tk_full[hi];
                if hi <= it || (xseq != NONE_SEQ && tt.seq >= xseq) {
                    break;
                }
                st.fill_takes(c, tt.ms, tt.p);
            }
        }
    } else if let Some(r) = rule {
        // the rule's exit order is pending, takes keep filling on the R heads before its fill
        pending = Some((RULE_MS_SEQ, r.fill_ms, r.fill_p, X_RULE));
        while st.next_tp < st.n {
            let o = next_ord(st);
            if o < 0 {
                break;
            }
            let hi = ix.hd[o as usize] as usize;
            let tt = &tk_full[hi];
            if hi < kcut || tt.ms >= r.fill_ms {
                break;
            }
            st.fill_takes(c, tt.ms, tt.p);
        }
    }
    finish(c, li, st, exit, pending)
}

/// The first tick after head `k` at or below `x` (`-1`: none) and the segment it lies in, kept in the lot's memo: the stop / return level searches of the exit configs of a block repeat their levels.
#[inline]
pub(super) fn first_after(
    tk: &[XTick],
    ix: &LotIdx,
    memo: &Memo,
    k: usize,
    x: i64,
) -> (i64, usize) {
    if let Some((f, sg)) = memo.get(M_G, k as i64, x) {
        return (f, sg as usize);
    }
    let mut b = first_in_seg(tk, ix, k, x, false);
    let mut sg = k;
    if b.is_none() {
        if let Some(kk) = ix.h_smin.first_le(&ix.smin, k + 1, ix.hd.len(), x) {
            b = first_in_seg(tk, ix, kk, x, true);
            sg = kk;
        }
    }
    let f = b.map_or(-1, |i| i as i64);
    memo.put(M_G, k as i64, x, f, sg as i64);
    (f, sg)
}

/// The first tick after head `k` at which the trail (the running maximum in force minus `r`) is hit (`-1`: none) and its segment, kept in the lot's memo.
#[inline]
pub(super) fn trail_after(
    tk: &[XTick],
    ix: &LotIdx,
    memo: &Memo,
    k: usize,
    r: i64,
) -> (i64, usize) {
    if let Some((f, sg)) = memo.get(M_TR, k as i64, r) {
        return (f, sg as usize);
    }
    let mut b = first_in_seg(tk, ix, k, ix.rb[k] - r, false);
    let mut sg = k;
    if b.is_none() {
        if let Some(kk) = ix.h_nd.first_le(&ix.nd, k + 1, ix.hd.len(), -r) {
            b = first_in_seg(tk, ix, kk, ix.rb[kk] - r, true);
            sg = kk;
        }
    }
    let f = b.map_or(-1, |i| i as i64);
    memo.put(M_TR, k as i64, r, f, sg as i64);
    (f, sg)
}

/// The slot of the lot's take ladder for this config's multiples (two ways per set), computed (levels and first R heads above them) on a miss.
fn ladder_slot(c: &ExitC, lot: (i64, i64, i64), ix: &LotIdx, memo: &Memo) -> usize {
    let (e, ea, unit_tp) = lot;
    let n = c.n_tp;
    let set = (c.lfp >> 59) as usize % LADN;
    memo.looks.set(memo.looks.get() + 1);
    let gen = memo.gen.get();
    let mut slot = set;
    {
        let l = memo.lad.borrow();
        for w in [set, set ^ 1] {
            let x = &l[w];
            if x.gen == gen && x.lfp == c.lfp {
                return w;
            }
        }
        // a miss: a way not in use, else the one not replaced last time
        if l[set].gen == gen {
            slot = if l[set ^ 1].gen != gen {
                set ^ 1
            } else {
                memo.flip.set(!memo.flip.get());
                set ^ usize::from(memo.flip.get())
            };
        }
    }
    memo.miss.set(memo.miss.get() + 1);
    let mut l = memo.lad.borrow_mut();
    let x = &mut l[slot];
    x.gen = gen;
    x.lfp = c.lfp;
    for (j, &m) in c.mults[..n].iter().enumerate() {
        let tp = e + nat(ea, unit_tp, m);
        x.lvl[j] = tp;
        let i = ix.rp.partition_point(|&p| p <= tp);
        x.ord[j] = ix.rord.get(i).map_or(-1, |&o| o as i32);
    }
    slot
}

pub(super) const NONE: usize = usize::MAX;

/// A lot's state after its first tick, as far as the trigger searches need it.
struct Sc {
    e: i64,
    stop_base: i64,
    be_on: bool,
    armed: bool,
    touched: bool,
    /// Takes filled on the first tick.
    j0: usize,
    rem: i64,
    a_dist: i64,
    r_dist: i64,
    lp: i64,
    rt_d: i64,
}

/// The earliest trigger after the first tick and its kind (`(NONE, 0)`: none on the stored tape). The triggers are independent searches, each a function of one or two keys of the config; ties
/// go as the engine's order of checks within a trade: the stop group, then the takes, then the return rule.
fn search(c: &ExitC, li: &LotIn, sc: &Sc, lad: &Lad) -> (usize, u8) {
    let ix = li.ix;
    let tk = li.ticks;
    let memo = li.memo;
    let hd = &ix.hd;
    let n = c.n_tp;
    let j0 = sc.j0;
    // the tick of the take that completes the position
    let mut kt = NONE;
    let mut rem = sc.rem;
    for j in j0..n {
        rem -= li.lots[j];
        if rem <= 0 {
            if lad.ord[j] >= 0 {
                kt = hd[lad.ord[j] as usize] as usize;
            }
            break;
        }
    }
    // the head of the take that moves the stop to the entry (the breakeven), when it has not filled yet
    let be_k = match (c.be, c.be_mode) {
        (true, 0) => Some(0usize),
        (true, 2) => Some(1),
        _ => None,
    };
    let be_ord = be_k
        .filter(|&k| !sc.be_on && k >= j0 && k < n && lad.ord[k] >= 0)
        .map(|k| lad.ord[k] as usize);
    // the stop group
    let sb = sc.stop_base;
    let (s1, s1g) = first_after(tk, ix, memo, 0, sb);
    let (stop, stop_seg) = match be_ord {
        Some(bo) if !(s1 >= 0 && s1 as usize <= hd[bo] as usize) => {
            first_after(tk, ix, memo, bo, sb.max(sc.e))
        }
        _ => (s1, s1g),
    };
    let mut arm_ord: Option<usize> = None;
    let (mut trail, mut trail_seg) = (-1, 0);
    if c.tr {
        arm_ord = if sc.armed {
            Some(0)
        } else {
            let (o, _) = memo.get(M_ARM, sc.a_dist, 0).unwrap_or_else(|| {
                let x = sc.e + sc.a_dist;
                let i = ix.rp.partition_point(|&p| p < x);
                let o = ix.rord.get(i).map_or(-1, |&o| i64::from(o));
                memo.put(M_ARM, sc.a_dist, 0, o, 0);
                (o, 0)
            });
            (o > 0).then_some(o as usize)
        };
        if let Some(k) = arm_ord {
            (trail, trail_seg) = trail_after(tk, ix, memo, k, sc.r_dist);
        }
    }
    // the return rule: from the touch on, a tick at or below `lp - rt_d` (with `rk`: at or below `lp` once a take has filled, the take of the tick itself included)
    let (lp, rt_d) = (sc.lp, sc.rt_d);
    let mut ret = -1;
    if c.rt_f_pm > 0 && rt_d > 0 {
        let touch = if sc.touched {
            Some(0)
        } else if ix.t_ord != NO_ORD {
            Some(ix.t_ord as usize)
        } else {
            None
        };
        if let Some(kt0) = touch {
            let l1 = lp - rt_d;
            if !c.rt_k {
                ret = first_after(tk, ix, memo, kt0, l1).0;
            } else {
                // the tick (and head ordinal) of the first take fill: the hold distance is 0 from there on
                let (h1, o1) = if j0 > 0 {
                    (hd[0] as usize, 0)
                } else if lad.ord[0] >= 0 {
                    (hd[lad.ord[0] as usize] as usize, lad.ord[0] as usize)
                } else {
                    (NONE, 0)
                };
                let t0 = hd[kt0] as usize;
                if t0 < h1 {
                    // touched before the first take: the distance `rt_d` up to it, then the level itself
                    let ra = first_after(tk, ix, memo, kt0, l1).0;
                    if ra >= 0 && ra as usize <= h1 {
                        ret = ra;
                    } else if h1 != NONE {
                        ret = if tk[h1].p <= lp {
                            h1 as i64
                        } else {
                            first_after(tk, ix, memo, o1, lp).0
                        };
                    }
                } else if kt0 > 0 && tk[t0].p <= lp {
                    // touched on or after the take: the touch tick itself can return (a price exactly at the level)
                    ret = t0 as i64;
                } else {
                    ret = first_after(tk, ix, memo, kt0, lp).0;
                }
            }
        }
    }
    let at = |v: i64| if v < 0 { NONE } else { v as usize };
    let (sg, sg_seg) = if at(stop) <= at(trail) {
        (at(stop), stop_seg)
    } else {
        (at(trail), trail_seg)
    };
    let rt = at(ret);
    let (it, grp) = if sg <= kt && sg <= rt {
        (sg, 0u8)
    } else if kt <= rt {
        (kt, 1)
    } else {
        (rt, 2)
    };
    if it == NONE {
        return (NONE, 0);
    }
    let kind = match grp {
        1 => X_TAKES,
        2 => X_RETURN,
        _ => {
            let k = sg_seg;
            let is_head = hd[k] as usize == it;
            let mx = if is_head && tk[it].kind & K_R != 0 {
                if k == 0 {
                    li.lot.p0
                } else {
                    ix.rb[k - 1]
                }
            } else {
                ix.rb[k]
            };
            let armed_at = sc.armed || arm_ord.is_some_and(|ko| it > hd[ko] as usize);
            let trail_lvl = if armed_at { mx - sc.r_dist } else { i64::MIN };
            let (sb_at, be_at) = match be_ord {
                Some(bo) if it > hd[bo] as usize => (sb.max(sc.e), true),
                _ => (sb, sc.be_on),
            };
            if trail_lvl > sb_at {
                X_TRAIL
            } else if be_at {
                X_BE
            } else {
                X_STOP
            }
        }
    };
    (it, kind)
}

/// The decomposed event kernel (rung 7). For the configs without a rule exit and with a usable trail, the exit is the earliest of independent triggers, each
/// a search that depends on one or two keys of the config and not on the others: the stop (the stop level, raised to the entry once the breakeven take has filled), the trail (the arm
/// head, the trail distance), the return level (the touch head, the return distance) and the take that completes the ladder (the ladder). Ties go as the engine's order of checks within a
/// trade: the stop group, then the takes, then the return rule. Every search is kept in the lot's `Memo` by its keys, so the exit configs of a block over one lot pay each distinct search once
/// and the rest of a config is a few lookups; the takes filled before the exit are replayed from the ladder (`fill_takes`, the engine's own step), the tail is the event kernel's. Equal to
/// `replay_ev` and the reference kernel on the random tapes (`tests.rs`); a config outside the class runs `replay_ev` (counted in `Memo`).
pub fn replay_fast(c: &ExitC, li: &LotIn) -> LotRes {
    match try_fast(c, li, None, None) {
        Ok(r) => {
            li.memo.fast.set(li.memo.fast.get() + 1);
            r
        }
        Err(w) => {
            li.memo.fell.set(li.memo.fell.get() + 1);
            let k = &li.memo.why[usize::from(w)];
            k.set(k.get() + 1);
            replay_ev(c, li)
        }
    }
}

/// A lot's take levels and the head ordinals above them for one ladder.
pub(super) type Ladder<'a> = (&'a [i64], &'a [i32]);

/// Rung 10: a lot whose exit is the rule's. `kcut` is the number of stored ticks before the rule's moment; the caller (`blk.rs`) has shown that no own trigger lies in those ticks and that no
/// stored tick carries the moment's own ms. The takes filled before the cut come from the lot's ladder (`lad`: levels and head ordinals of this config's ladder), the rest is the event kernel's
/// tail (`ev_tail`): the rule's exit order is pending and takes keep filling on the R heads before its fill. `Err`: the lot is outside the decomposed kernel's class.
///
/// `lad_ord`: the event kernel's tail takes the head ordinals above the take levels from `lad` (rung 11) in place of searching for them.
pub(super) fn rule_lot(
    c: &ExitC,
    li: &LotIn,
    lad: Ladder,
    kcut: usize,
    lad_ord: bool,
) -> Result<LotRes, u8> {
    let Some(r) = li.rule else { return Err(0) };
    let ix = li.ix;
    let tk = li.ticks;
    li.memo.bind(li.lot);
    let (mut st, lp, rt_d) = init(c, li, true);
    let nh = ix.hd.partition_point(|&h| (h as usize) < kcut);
    if nh == 0 || (c.tr && (st.a_dist <= 0 || st.r_dist <= 0)) {
        return Err(1);
    }
    // the first tick is always processed as the engine does; a trigger on it is not this path's case
    let t0 = &tk[ix.hd[0] as usize];
    if st.on_trade(c, lp, rt_d, t0.ms, t0.p).is_some() {
        return Err(1);
    }
    let n = c.n_tp;
    st.tps[..n].copy_from_slice(&lad.0[..n]);
    st.tps_known = n;
    // the takes on the R heads before the cut (the event kernel fills them as events); the strict kind stops at the cut itself
    fill_before(c, li, &mut st, lad.1, (kcut, X_STOP));
    Ok(ev_tail(
        c,
        li,
        &mut st,
        None,
        (Some(r), kcut, nh),
        (lp, rt_d),
        lad_ord.then_some(lad.1),
    ))
}

/// `pre`: the trigger found by `quick_search` (the same search on the state a calm first tick leaves), else searched here after the engine's own first-tick step. `ext`: the lot's take levels and
/// head ordinals for this config's ladder when the caller already has them (rung 8; used with `pre`), else taken from the lot's ladder memo.
pub(super) fn try_fast(
    c: &ExitC,
    li: &LotIn,
    pre: Option<(usize, u8)>,
    ext: Option<Ladder>,
) -> Result<LotRes, u8> {
    try_fast_x(c, li, pre, ext, false)
}

/// `try_fast`; `lad_ord` — with `pre` and `ext`, the event kernel's tail takes the head ordinals above the take levels from the ladder (rung 11) in place of searching for them.
pub(super) fn try_fast_x(
    c: &ExitC,
    li: &LotIn,
    pre: Option<(usize, u8)>,
    ext: Option<Ladder>,
    lad_ord: bool,
) -> Result<LotRes, u8> {
    if li.rule.is_some() {
        return Err(0);
    }
    let ix = li.ix;
    let tk = li.ticks;
    li.memo.bind(li.lot);
    let nh = ix.hd.len();
    let (mut st, lp, rt_d) = init(c, li, true);
    if nh == 0 || (c.tr && (st.a_dist <= 0 || st.r_dist <= 0)) {
        return Err(1);
    }
    // the first tick is always processed as the engine does
    let h0 = ix.hd[0] as usize;
    let t0 = &tk[h0];
    let trig = match st.on_trade(c, lp, rt_d, t0.ms, t0.p) {
        Some(kind) => Some((h0, kind)),
        None => fast_search(c, li, &mut st, (lp, rt_d), pre, ext),
    };
    Ok(ev_tail(
        c,
        li,
        &mut st,
        trig,
        (None, tk.len(), nh),
        (lp, rt_d),
        ext.filter(|_| lad_ord && pre.is_some()).map(|l| l.1),
    ))
}

/// The earliest trigger after the first tick; `st` gets the takes filled before it. `None`: no trigger on the stored tape (the takes that fill are in `st`).
fn fast_search(
    c: &ExitC,
    li: &LotIn,
    st: &mut St,
    (lp, rt_d): (i64, i64),
    pre: Option<(usize, u8)>,
    ext: Option<Ladder>,
) -> Option<(usize, u8)> {
    let n = c.n_tp;
    if let (Some((lvl, ord)), Some((it, kind))) = (ext, pre) {
        st.tps[..n].copy_from_slice(&lvl[..n]);
        st.tps_known = n;
        fill_before(c, li, st, ord, (it, kind));
        return (it != NONE).then_some((it, kind));
    }
    let ix = li.ix;
    let memo = li.memo;
    let slot = ladder_slot(c, (st.e, st.ea, st.unit_tp), ix, memo);
    let lads = memo.lad.borrow();
    let lad = &lads[slot];
    st.tps[..n].copy_from_slice(&lad.lvl[..n]);
    st.tps_known = n;
    let (it, kind) = pre.unwrap_or_else(|| {
        let sc = Sc {
            e: st.e,
            stop_base: st.stop_base,
            be_on: st.be_on,
            armed: st.armed,
            touched: st.touched,
            j0: st.next_tp,
            rem: st.rem,
            a_dist: st.a_dist,
            r_dist: st.r_dist,
            lp,
            rt_d,
        };
        search(c, li, &sc, lad)
    });
    fill_before(c, li, st, &lad.ord, (it, kind));
    (it != NONE).then_some((it, kind))
}

/// The takes filled before the trigger tick (on it too for the takes and the return rule: the engine fills the takes before it checks them).
fn fill_before(c: &ExitC, li: &LotIn, st: &mut St, ord: &[i32], (it, kind): (usize, u8)) {
    let (tk, hd) = (li.ticks, &li.ix.hd);
    let strict = kind != X_TAKES && kind != X_RETURN;
    while st.next_tp < c.n_tp {
        let o = ord[st.next_tp];
        if o < 0 {
            break;
        }
        let hi = hd[o as usize] as usize;
        if hi > it || (hi == it && strict) {
            break;
        }
        let t = &tk[hi];
        st.fill_takes(c, t.ms, t.p);
    }
}

/// The trigger of a lot whose first tick changes nothing but the running maximum, the arming and the touch (no stop, no take, no return on it), computed without building the walk state:
/// `None` when the lot is outside the decomposed kernel's class or its first tick does something else.
fn quick_search(c: &ExitC, li: &LotIn) -> Option<(usize, u8)> {
    let ix = li.ix;
    if li.rule.is_some() || ix.hd.is_empty() {
        return None;
    }
    let lot = li.lot;
    let e = lot.e;
    let ea = e.abs();
    let stop_base = e - mdiv(ea, c.s_pm, 1, 100_000);
    let (a_dist, r_dist) = if c.tr {
        (nat(ea, li.unit_tr, c.a_m), nat(ea, li.unit_tr, c.r_m))
    } else {
        (0, 0)
    };
    if c.tr && (a_dist <= 0 || r_dist <= 0) {
        return None;
    }
    let lp = li.lp;
    let rt_d = if c.rt_f_pm > 0 {
        mdiv(lp.abs(), c.rt_f_pm, 1, 100_000)
    } else {
        0
    };
    let p = li.ticks[ix.hd[0] as usize].p;
    if p <= stop_base {
        return None;
    }
    let slot = ladder_slot(c, (e, ea, li.unit_tp), ix, li.memo);
    let lads = li.memo.lad.borrow();
    let lad = &lads[slot];
    if p > lad.lvl[0] {
        return None;
    }
    let armed = c.tr && lot.p0.max(p) - e >= a_dist;
    let touched = lot.pre != 0 || (c.rt_f_pm > 0 && p >= lp);
    if c.rt_f_pm > 0 && touched && rt_d > 0 && p <= lp - rt_d {
        return None;
    }
    let sc = Sc {
        e,
        stop_base,
        be_on: false,
        armed,
        touched,
        j0: 0,
        rem: li.notional,
        a_dist,
        r_dist,
        lp,
        rt_d,
    };
    Some(search(c, li, &sc, lad))
}

pub(super) fn out_of(c: &ExitC, li: &LotIn, r: &LotRes, funds: &[Fnd]) -> LotOut {
    let (gross, fees, funding) = settle(c, li.lot, r, funds, li.notional, true);
    LotOut {
        exit_ms: r.exit_ms,
        kind: r.kind,
        takes: r.takes,
        unres: r.unres,
        gross,
        fees,
        funding,
    }
}

/// A lot's outcome under the decomposed kernel: the trigger from `quick_search`, the result from the lot's result cache (same ladder, lots, slippage and trigger → the same exit, legs and money)
/// or computed once by the full walk and kept; lots outside the quick class take the full walk.
fn fast_lot_out(c: &ExitC, li: &LotIn, funds: &[Fnd]) -> LotOut {
    let memo = li.memo;
    memo.bind(li.lot);
    if let Some((it, kind)) = quick_search(c, li) {
        if let Some(o) = memo.res_get(c.fp, it, kind) {
            memo.rhit.set(memo.rhit.get() + 1);
            memo.fast.set(memo.fast.get() + 1);
            return o;
        }
        if let Ok(r) = try_fast(c, li, Some((it, kind)), None) {
            memo.fast.set(memo.fast.get() + 1);
            let o = out_of(c, li, &r, funds);
            memo.res_put(c.fp, it, kind, o);
            return o;
        }
    }
    let r = replay_fast(c, li);
    out_of(c, li, &r, funds)
}

/// One lot's outcome under `kernel`: the walk and its settlement.
pub fn lot_out(c: &ExitC, kernel: Kernel, li: &LotIn, funds: &[Fnd]) -> LotOut {
    let run = match kernel {
        Kernel::Reference => replay,
        Kernel::Segment => replay_seg,
        Kernel::Event => replay_ev,
        Kernel::Fast => return fast_lot_out(c, li, funds),
    };
    let r = run(c, li);
    out_of(c, li, &r, funds)
}

/// `settle_tick`: (gross, fees, funding) of one lot in the engine's order of operations.
pub fn settle(
    c: &ExitC,
    lot: &Lot,
    res: &LotRes,
    funds: &[Fnd],
    notional: i64,
    entry_taker: bool,
) -> (f64, f64, f64) {
    let s = c.s as f64;
    let entry_px = c.s * lot.e;
    let e = entry_px as f64;
    let n0 = notional as f64 / 1e6;
    let entry_fee = n0 * (if entry_taker { c.fee_t } else { c.fee_m }) / 1e4;
    let mut gross = 0.0;
    let mut fees = entry_fee;
    for leg in &res.legs[..res.n_legs] {
        let u = leg.u as f64 / 1e6;
        let g = u * s * (leg.px - entry_px) as f64 / e;
        let fee = u * (leg.px as f64 / e) * (if leg.maker { c.fee_m } else { c.fee_t }) / 1e4;
        gross += g;
        fees += fee;
    }
    let mut funding = 0.0;
    for f in funds {
        if !(f.ms > lot.entry_ms && f.ms < res.exit_ms) {
            continue;
        }
        let closed: i64 = res.legs[..res.n_legs]
            .iter()
            .filter(|l| l.ms < f.ms)
            .map(|l| l.u)
            .sum();
        let rem = (notional - closed) as f64 / 1e6;
        funding += -s * (f.rate_e8 as f64 / 1e8) * rem * (f.mark as f64 / e);
    }
    (gross, fees, funding)
}

/// The outcome of one signal (both lots) under one exit config.
#[derive(Clone, Copy, Debug, Default)]
pub struct SigOut {
    pub exit_all: i64,
    pub stop: bool,
    pub net: f64,
    pub kind: u8,
    pub lot2: bool,
    pub unres: bool,
    pub takes: u32,
    pub gross: f64,
    pub fees: f64,
    pub funding: f64,
    pub entry_px: i64,
}

pub fn kind_name(k: u8) -> &'static str {
    match k {
        X_STOP => "stop",
        X_BE => "be",
        X_TRAIL => "trail",
        X_FORCED => "forced",
        X_RETURN => "rt",
        X_TAKES => "takes",
        X_RULE => "tx",
        _ => "other",
    }
}

/// `run_tick`'s position: lot 1, lot 2 (cancelled when its trigger comes at or after lot 1's exit), the whole-position exit and kind, the money.
pub fn sig_out(
    c: &ExitC,
    tb: &Table,
    sg: &Sig,
    kernel: Kernel,
    rule: Option<Rule>,
    memo: &Memo2,
) -> SigOut {
    let l1 = &tb.lots[sg.lot_lo as usize];
    let (h1, h2) = tb.idx_of(sg.lot_lo as usize);
    let r1 = lot_out(
        c,
        kernel,
        &LotIn {
            lot: l1,
            ticks: &tb.ticks[l1.tick_lo as usize..l1.tick_hi as usize],
            lp: sg.lp,
            unit_tp: sg.unit_tp,
            unit_tr: sg.unit_tr,
            notional: c.n1,
            lots: &c.lots1,
            ix: h1,
            rule,
            memo: &memo.m[0],
        },
        &tb.fund[l1.fund_lo as usize..l1.fund_hi as usize],
    );
    let r2 = if c.split {
        let l2 = &tb.lots[sg.lot_lo as usize + 1];
        if l2.present != 0 && (l2.imm != 0 || l2.trig_ms + c.lat_ms < r1.exit_ms) {
            Some(lot_out(
                c,
                kernel,
                &LotIn {
                    lot: l2,
                    ticks: &tb.ticks[l2.tick_lo as usize..l2.tick_hi as usize],
                    lp: sg.lp,
                    unit_tp: sg.unit_tp,
                    unit_tr: sg.unit_tr,
                    notional: c.n2,
                    lots: &c.lots2,
                    ix: h2,
                    rule,
                    memo: &memo.m[1],
                },
                &tb.fund[l2.fund_lo as usize..l2.fund_hi as usize],
            ))
        } else {
            None
        }
    } else {
        None
    };
    combine(c.s * l1.e, &r1, r2.as_ref())
}

/// The outcome of a signal from the outcomes of its lots: lot 1, and lot 2 when it was run (the money added in the order lot 1, lot 2; the whole-position exit and kind).
pub(super) fn combine(entry_px: i64, r1: &LotOut, r2: Option<&LotOut>) -> SigOut {
    let (mut gross, mut fees, mut funding) = (r1.gross, r1.fees, r1.funding);
    let mut out = SigOut {
        exit_all: r1.exit_ms,
        stop: r1.kind == X_STOP,
        net: 0.0,
        kind: r1.kind,
        lot2: false,
        unres: r1.unres,
        takes: r1.takes,
        gross: 0.0,
        fees: 0.0,
        funding: 0.0,
        entry_px,
    };
    if let Some(r2) = r2 {
        let (g2, f2, u2) = (r2.gross, r2.fees, r2.funding);
        gross += g2;
        fees += f2;
        funding += u2;
        out.kind = if r1.kind == X_STOP || r2.kind == X_STOP {
            X_STOP
        } else if r2.exit_ms > r1.exit_ms {
            r2.kind
        } else {
            r1.kind
        };
        out.stop = out.kind == X_STOP;
        out.exit_all = r1.exit_ms.max(r2.exit_ms);
        out.unres |= r2.unres;
        out.lot2 = true;
        out.takes += r2.takes;
    }
    out.net = gross - fees + funding;
    out.gross = gross;
    out.fees = fees;
    out.funding = funding;
    out
}
