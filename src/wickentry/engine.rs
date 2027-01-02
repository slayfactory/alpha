//! The entry engine of one window: the first fill of every rung of the two-sided ladder, the fills taken in the order of their entry print, each one walked once with the base exit (`walk::walk_centre`) and entered in the
//! one-price ledger of the coin (carried across the coin's windows). It is `wick_r3_kernel.gen_r3` (R0's gate cell: the approach-share gate refuses at the fill and drops the rung) and `wick_r2_kernel.gen_candidates_r2`
//! (W10s10: the gate is a mask on the armed seconds, so the engine itself has no gate) in ONE function: with `share_min = 0`, `cap_n = 0`, `reentry = false` the control flow of `gen_r3` is that of `gen_candidates_r2`.
//!
//! Order of the refusals of one fill, at its entry print: target guard (`dist <= 0`, re-armed) -> gate (`share < share_min`, dropped, not re-armed) -> one order per price (a same-side open position of the coin at the same
//! price within half a tick, re-armed at the next decision second) -> cap (`cap_n` same-side positions open; `cap_mode` 1 re-armed, 0 dropped). Re-entry (a): after a centre exit the same rung is re-armed at the next print.
//! Time comes from the event timestamps only; the per-window buffers are `Vec`s of the research pass, not the live decision path.

use super::blow::{
    blow_fills, move_at_fill, next_order, second_fill, state_fill, BlowCfg, BlowCtx, BlowFill,
    BlowOrder, Gone, Side, BLOW_RUNG, BLOW_RUNG2, BLOW_RUNG_NEXT,
};
use super::drops::Drops;
use super::fillcap::{e8, matching_usd, ms_has_match, CapBook, FillView, LIFE_MS};
use super::filter::tick_round;
use super::keep::{Keep, KeepBuf};
use super::macd::{
    bar_end, bar_of, is_signal_how, macd_exit, macd_exit_ctx, macd_exit_from, macd_exit_memo,
    BookAt, ExitCtx, HsState, MacdCfg, MacdMemo, MacdMode, PosIn, Shape, RULE_P,
};
use super::macd_events::EventMemo;
use super::retune::book::LOT_USD;
use super::riskexit::{self, Carried, RrLot, BOOK_MS, HOW_RR_MOVED, HOW_RR_TGT};
use super::scan::{sec_of, Entry, RungDelta, Scan};
use super::walk::{
    stop_hit, taker_fill_at_bm, walk_centre_stop_fill_bm, walk_centre_stop_secs_fill_bm, Exit,
    SecIdx, StopCfg, StopRef, TakerFill, HOW_STOP, MK, TK,
};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// The ledger of the coin's open positions (exit time, price, side), the Python's three arrays of 4096.
pub const LEDGER: usize = 4096;

/// One open position of the ledger: its exit time, its entry price and its side (`sell` = a short leg).
#[derive(Clone, Copy)]
struct Pos {
    /// the fill's time (`i64::MIN` when the caller does not say); only the state handover (`book_at`) reads it
    t_in: i64,
    t: i64,
    p: f64,
    sell: bool,
    /// the share of a lot the entry was filled with (1 = whole; `fc`)
    w: f64,
    /// the `R` of the lot's position (`riskexit`; 0 = the exits tied to the risk are off)
    r: f64,
}

pub struct Ledger {
    pos: Vec<Pos>,
    /// the time of the last prune: a lot gone by then is not open to `same_side` / `deepest`, even when `prune_keeping` still holds it for the state handover's reads of the past
    now: i64,
    /// TK-1125 fill cap: the resting fills of the coin that share prints (`fillcap::CapBook`); empty and never read unless the cell has the fill rules
    pub cap: CapBook,
    /// TK-1125 the blow entry's own positions and quiet time (`blow.rs`); `None` until a cell with `be` runs on the ledger
    blow: Option<Box<BlowState>>,
    /// TK-1125 keys `kd` / `kw`: the ladder's limit that keeps its distance (`keep.rs`), its setting and its counters; off unless the cell's driver sets it
    pub keep: Keep,
    /// the message replay of the window just run (`keep::Keep::window_messages`), drained by the driver
    pub keep_buf: KeepBuf,
    /// the lots of the window just run that left in more than one part
    pub parts: Vec<LotPart>,
    /// TK-1125 `ma`: the coin's mark rows, set by the cell's driver
    pub marks: Option<std::sync::Arc<[super::markgate::Row]>>,
    /// TK-1125 `bx=4`: the coin's sends the best quote crosses (`crossed.rs`), set by the cell's driver
    pub crossed: Option<std::sync::Arc<[super::crossed::Send]>>,
}

/// The blow entry's state over the windows of a (cell, phase): its lots are positions of their own, apart from the ladder's.
struct BlowState {
    led: Ledger,
    last: [Option<i64>; 2],
    /// `bh=1`: each side's state, carried from window to window
    sides: [Side; 2],
    fills: [Vec<BlowFill>; 2],
    /// every order of the last window, filled or not
    log: Vec<BlowOrder>,
    /// `wx=12`: the second lots, a set of their own (positions, average stop, cap)
    next: Ledger,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

impl Ledger {
    /// Every order of the last window `gen_blow` ran on this ledger, filled or not.
    #[must_use]
    pub fn blow_orders(&self) -> &[BlowOrder] {
        self.blow.as_deref().map_or(&[], |b| b.log.as_slice())
    }

    pub fn new() -> Ledger {
        Ledger {
            pos: Vec::with_capacity(LEDGER),
            now: i64::MIN,
            cap: CapBook::default(),
            blow: None,
            keep: Keep::OFF,
            keep_buf: KeepBuf::default(),
            parts: Vec::new(),
            marks: None,
            crossed: None,
        }
    }
    /// A ledger that grows on demand (no 4096-slot reservation): the retune driver holds one per (cell, phase) of a coin, tens of thousands of them. The rules and the limit `LEDGER` are those of `new`.
    pub fn lazy() -> Ledger {
        Ledger {
            pos: Vec::new(),
            now: i64::MIN,
            cap: CapBook::default(),
            blow: None,
            keep: Keep::OFF,
            keep_buf: KeepBuf::default(),
            parts: Vec::new(),
            marks: None,
            crossed: None,
        }
    }
    pub fn len(&self) -> usize {
        self.pos.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pos.is_empty()
    }
    /// Drop the positions closed at or before `te` (an exit time `<= te` is closed); the ledger is pruned as it is read.
    pub fn prune(&mut self, te: i64) {
        self.prune_keeping(te, te);
    }
    /// `prune` at `te` that holds the lots closed after `floor` as well: `book_at` reads them at earlier times (`hs`).
    pub fn prune_keeping(&mut self, te: i64, floor: i64) {
        let cut = floor.min(te);
        self.pos.retain(|x| x.t > cut);
        self.now = te;
    }
    pub fn push(&mut self, t_out: i64, price: f64, sell: bool) {
        self.push_in(i64::MIN, t_out, price, sell, 1.0);
    }
    /// `push` with the fill's time and its filled share.
    pub fn push_in(&mut self, t_in: i64, t_out: i64, price: f64, sell: bool, w: f64) {
        if self.pos.len() < LEDGER {
            self.pos.push(Pos {
                t_in,
                w,
                t: t_out,
                p: price,
                sell,
                r: 0.0,
            });
        }
    }
    /// The `R` of the open position of a side (its first lot's), `None` when none is open.
    fn risk(&self, sell: bool) -> Option<f64> {
        self.pos
            .iter()
            .find(|x| x.sell == sell && x.t > self.now && x.r > 0.0)
            .map(|x| x.r)
    }
    /// The `R` of the lot just pushed.
    fn set_last_risk(&mut self, r: f64) {
        if let Some(x) = self.pos.last_mut() {
            x.r = r;
        }
    }
    /// The lots of one side that are in the position at the bar end `at` (filled before it, leaving after it). `skip` = the lot that asks, by its `(exit time, entry price bits)`.
    #[must_use]
    pub fn book_at(&self, at: i64, sell: bool, skip: Option<(i64, u64)>) -> BookAt {
        let mut skip = skip;
        let mut b = BookAt::EMPTY;
        for x in self.pos.iter().filter(|x| x.sell == sell) {
            if skip == Some((x.t, x.p.to_bits())) {
                skip = None;
                continue;
            }
            if x.t_in < at && x.t > at {
                b.sum_inv += x.w / x.p;
                b.weight += x.w;
                b.first = b.first.min(x.t_in);
                b.newest = b.newest.max(x.t_in);
            }
        }
        b
    }
    /// The open legs of one side: how many there are, and whether one of them sits within `half_tick` of `price` (the one-price rule).
    /// The side is a flag, not a float compared with `==` (`clippy::float_cmp`): the old ledger kept `sd = +-1.0` and compared it exactly.
    pub fn same_side(&self, sell: bool, price: f64, half_tick: f64) -> (u32, bool) {
        let mut n = 0u32;
        let mut one_price = false;
        for x in self.pos.iter().filter(|x| x.sell == sell && x.t > self.now) {
            n += 1;
            if (x.p - price).abs() < half_tick {
                one_price = true;
            }
        }
        (n, one_price)
    }
    /// The leg (`price`, side) that was to close at `t_old` now closes at `t_new` (a lot whose stop was disarmed by a later fill, `gen_core`); a leg the capacity left out of the ledger is not there to move.
    pub fn move_exit(&mut self, t_old: i64, price: f64, sell: bool, t_new: i64) {
        if let Some(x) = self
            .pos
            .iter_mut()
            .find(|x| x.sell == sell && x.t == t_old && x.p.to_bits() == price.to_bits())
        {
            x.t = t_new;
        }
    }
    /// The size-weighted average entry of the open lots of one side and of the fill being walked (`own`, weight `w`): total $ over total quantity (the weights are the shares of a lot filled).
    #[must_use]
    pub fn average(&self, sell: bool, own: f64, w: f64) -> f64 {
        let (inv, weight) = self
            .pos
            .iter()
            .filter(|x| x.sell == sell && x.t > self.now)
            .fold((w / own, w), |(i, s), x| (i + x.w / x.p, s + x.w));
        weight / inv
    }
    /// The deepest open fill price of one side, `own` (the fill being walked) included: the lowest for a buy, the highest for a sell.
    pub fn deepest(&self, sell: bool, own: f64) -> f64 {
        self.pos
            .iter()
            .filter(|x| x.sell == sell && x.t > self.now)
            .fold(own, |a, x| if sell { a.max(x.p) } else { a.min(x.p) })
    }
}

/// The stop of a lot with a grace window (`StopCfg`): the price and the time before which it is disarmed. `base` = the extreme the rung was measured from, `te` the fill's time, `deep` the deepest open fill of the side (own included).
/// A wick reference with a window takes the extreme of the tape from the fill to the end of the window as well (static from there). `(0.0, i64::MIN)` = no stop.
#[must_use]
pub fn grace_stop(
    cfg: &StopCfg,
    sd: f64,
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    base: f64,
    deep: f64,
) -> (f64, i64) {
    if !cfg.on() {
        return (0.0, i64::MIN);
    }
    let te = t.get(ie).copied().unwrap_or(0);
    let arm_t = te.saturating_add(cfg.grace_ms);
    (
        grace_level(cfg, sd, t, p, ie, entry_p, base, deep, arm_t),
        arm_t,
    )
}

/// The level of `grace_stop` for a window that ends at `arm_t` (the position's window moves when a later fill of the side restarts it): the wick reference is the extreme of the tape from the fill to `arm_t`, the fill's price and
/// the deepest open fill do not depend on the window.
#[must_use]
#[allow(clippy::too_many_arguments)]
fn grace_level(
    cfg: &StopCfg,
    sd: f64,
    t: &[i64],
    p: &[f64],
    ie: usize,
    entry_p: f64,
    base: f64,
    deep: f64,
    arm_t: i64,
) -> f64 {
    let r = match cfg.refr {
        StopRef::Fill => entry_p,
        // `deep` is the average entry for `sr=a` (the caller's `Ledger::average`)
        StopRef::Deep | StopRef::Average => deep,
        StopRef::Wick => {
            let mut ext = base;
            if cfg.grace_ms > 0 {
                for (&tk, &pk) in t.iter().zip(p).skip(ie) {
                    if tk > arm_t {
                        break;
                    }
                    if sd * (pk - ext) < 0.0 {
                        ext = pk;
                    }
                }
            }
            ext
        }
    };
    r * (1.0 - sd * cfg.x)
}

/// The engine's own arguments beyond the window arrays.
pub struct Params<'a> {
    /// R0's gate: refuse a fill whose approach share `r10[sf] / r60[sf]` is below this (0 = no gate)
    pub share_min: f64,
    /// the share arrays (R of the 10-s and the 60-s window); only read when `share_min > 0` or for the `share` column
    pub r10: &'a [f64],
    pub r60: &'a [f64],
    pub cap_n: i64,
    pub cap_mode: i64,
    pub reentry: bool,
    /// the ladder multiples of the burst unit
    pub lad: &'a [f64],
    /// the MACD exit (`macd.rs`); `MacdCfg::OFF` = the stored exits
    pub macd: MacdCfg,
}

/// One accepted fill with its base exit (the columns of `gen_r3`'s `out` row, plus the exit price).
#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub rung: usize,
    pub sd: f64,
    pub ie: usize,
    pub t_in: i64,
    pub p_in: f64,
    pub level: f64,
    pub centre: f64,
    pub sigma: f64,
    pub unit: f64,
    pub target: f64,
    pub sec: i64,
    pub kx: usize,
    pub t_out: i64,
    pub p_out: f64,
    pub how: u8,
    pub net: f64,
    pub mfe: f64,
    pub mae: f64,
    pub nth: u32,
    pub share: f64,
    pub nsame: u32,
    /// the histogram's shape over the lot's life (`Shape::NONE` unless the MACD exit is on and the exit is the lot's own)
    pub shape: Shape,
    /// TK-1125 fill cap: the share of the lot's $ the entry was granted (1 = the whole lot, the stored books; 0 < w <= 1 under `fc`); the lot's net $ is `net x LOT_USD x w`
    pub w: f64,
    /// the matching $ of the entry's window (`fillcap::matching_usd`; NaN when the fill rules are off)
    pub m_in: f64,
    /// the maker exit's parts: 0 = none (a whole exit), n = the lot left in n + 1 pieces (`net`, `p_out`, `t_out` are the blend / the last piece)
    pub parts: u32,
    /// the `R` of the position (a fraction of the price, `riskexit`); 0 = the exits tied to the risk are off
    pub r: f64,
}

/// One part of a lot that left in more than one (`fills-parts.tsv`): the lot is `(ie, rung, long)` of its window, `frac` its share of the lot's size, `net` the part's bps with both fees.
#[derive(Clone, Copy, Debug)]
pub struct LotPart {
    pub ie: usize,
    pub rung: usize,
    pub long: bool,
    pub frac: f64,
    pub t_out: i64,
    pub p_out: f64,
    pub how: u8,
    pub net: f64,
}

/// The parts of one walked exit that carries the share `frac` of its lot: two when a share left at the take level (`Halves`), else the exit itself.
pub(crate) fn push_exit(
    parts: &mut Vec<LotPart>,
    t: &[i64],
    (ie, rung, long): (usize, usize, bool),
    frac: f64,
    x: &Exit,
    sh: &Shape,
) {
    let mut part = |frac: f64, at: Option<i64>, p_out: f64, how: u8, net: f64| {
        if let Some(t_out) = at.filter(|_| frac > 0.0) {
            parts.push(LotPart {
                ie,
                rung,
                long,
                frac,
                t_out,
                p_out,
                how,
                net,
            });
        }
    };
    match sh.halves {
        Some(h) => {
            part(frac * h.w, t.get(h.k).copied(), h.px, h.how, h.net);
            part(frac * (1.0 - h.w), x.when(t), h.rest_px, x.how, h.rest_net);
        }
        None => part(frac, x.when(t), x.xp, x.how, x.net),
    }
}

/// A lot walked again: the parts of its first walk give way to those of the new one.
fn replace_parts(parts: &mut Vec<LotPart>, t: &[i64], f: &Fill, x: &Exit, sh: &Shape) {
    let key = (f.ie, f.rung, f.sd > 0.0);
    parts.retain(|p| (p.ie, p.rung, p.long) != key);
    if sh.halves.is_some() {
        push_exit(parts, t, key, 1.0, x, sh);
    }
}

/// Refusal counters (target guard, gate, one price, cap).
#[derive(Default, Clone, Copy, Debug)]
pub struct Rej {
    pub target: u64,
    pub gate: u64,
    pub price: u64,
    pub cap: u64,
}

/// How one scan of a rung ended (`Seg::end`): `Fill` an accepted fill (the order is consumed), `Refused` a fill refused by the target guard or the one-price rule (the rung is re-armed at the next second), `Dropped` refused by the
/// gate or the cap and not re-armed, `NoExit` the fill could not be walked (the rung is closed), `Open` no fill until the end of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegEnd {
    Fill,
    Refused,
    Dropped,
    NoExit,
    Open,
}

/// One scan of one rung over the prints `from..to` (`to` = the entry print, or the end of the window for `Open`): the stretch in which the rung's order rests. The order trace of `wickentry::msgs` reads these.
#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub sdi: usize,
    pub rung: usize,
    pub from: usize,
    pub to: usize,
    pub end: SegEnd,
}

/// An open lot whose exit is the grace stop (`how` 4) with the inputs of its walk: a later fill of the side that lands before the stop print disarms the stop for its window, so the lot is walked again with the new arming time
/// (`StopCfg::restart`). `fi` is the lot's place in `out`, `slot` its rung's slot (spent while the exit is a stop), `sdi` the side.
#[derive(Clone, Copy)]
struct StopLot {
    slot: usize,
    fi: usize,
    sdi: usize,
    ie: usize,
    entry_p: f64,
    sd: f64,
    level: f64,
    tgt_x: f64,
    stop: f64,
    base: f64,
    t_out: i64,
    /// the time the stop order was sent (= `t_out` unless the stop has a delay, `ml`): a later fill never disarms an order already sent
    t_trig: i64,
    /// the arming time of the walk
    arm_t: i64,
    /// the state handover of the lot's last walk (`hs`), and the fill bar end it joined a handed position at (0 = none)
    hs: HsState,
    join: i64,
    /// the lot's filled share
    w: f64,
}

/// When a lot's exit order was sent: the stop's trigger, the signal's decision (the stop's trigger when its delayed order left before that, `sl`), else (the end of the tape) its print.
fn order_sent(f: &Fill, t_trig: i64) -> i64 {
    if f.how == HOW_STOP || f.how == HOW_RR_MOVED {
        t_trig
    } else if f.shape.t_sig > 0 {
        match f.shape.stop_sent {
            0 => f.shape.t_sig,
            sent => sent.min(f.shape.t_sig),
        }
    } else {
        f.t_out
    }
}

/// When the exit order of a fill was sent, read from the fill alone (`order_sent` without the walk's trigger).
fn sent_at(f: &Fill) -> i64 {
    let gap = f.shape.stop_gap_ms;
    let trig = if gap.is_finite() {
        f.t_out - i64_from_f64(gap)
    } else {
        f.t_out
    };
    order_sent(f, trig)
}

/// A slot's next scan after the exit of one of its lots moved (`was` / `now` = the print it was re-armed from before and after).
#[allow(clippy::too_many_arguments)]
fn reslot(
    sl: &mut Slot,
    was: Option<usize>,
    now: Option<usize>,
    ents: &mut Option<(&mut EntryMemo, ScanClass)>,
    keep: &mut Keep,
    sc: &Scan,
    i1: usize,
    cnt: &mut Drops,
) {
    if was == now {
        return;
    }
    if was.is_none() {
        sl.nth += 1;
        cnt.spent = cnt.spent.saturating_sub(1);
    } else if now.is_none() {
        sl.nth = sl.nth.saturating_sub(1);
        cnt.spent += 1;
    }
    sl.entry = now.and_then(|from| {
        sl.from = from;
        rung_entry(ents, keep, sc, from, i1, sl.sdi, sl.rung, sl.sd, sl.d, cnt)
    });
}

/// The entry of a blow fill as the loop reads one: the centre and the sigma of the fill's second, the take target at that centre, `base` = the extreme the order was measured from.
fn blow_entry(sc: &Scan, sdi: usize, f: BlowFill) -> Option<Entry> {
    let sd = if sdi == 0 { 1.0 } else { -1.0 };
    let last = sc.gc.len().checked_sub(1)?;
    let s = usize::try_from(sec_of(*sc.t.get(f.i)?, sc.lat, sc.w0).max(0))
        .ok()?
        .min(last);
    let centre = *sc.gc.get(s)?;
    Some(Entry {
        i: f.i,
        price: f.price,
        centre,
        target: tick_round(centre, sd, sc.tick),
        sigma: sc.gs.get(s).copied().unwrap_or(f64::NAN),
        unit: sc
            .lunit
            .get(sdi)
            .and_then(|a| a.get(s))
            .copied()
            .unwrap_or(f64::NAN),
        base: f.base,
    })
}

/// `bh=1`: write the end of the side into the order that filled at print `ie`.
fn note_end(log: &mut [BlowOrder], ie: usize, rung: usize, sd: f64, end: i64) {
    if let Some(o) = log
        .iter_mut()
        .find(|o| o.i_fill == ie && o.rung == rung && o.sd * sd > 0.0)
    {
        o.t_end = end;
    }
}

/// `bh=1`: a lot with no exit on the tape keeps its side to the tape's last print.
fn tape_end(sides: Option<&mut [Side; 2]>, sdi: usize, t: &[i64]) {
    if let (Some(side), Some(&last)) = (sides.and_then(|s| s.get_mut(sdi)), t.last()) {
        side.free = last;
    }
}

/// `bh=2`: the end of the bar at which the exit MACD (`prm.macd`, from the bar of the fill, no stop) takes a lot of side `sd` filled at print `ie` out; `None` when it gives no exit on this tape.
fn exit_turn(
    sc: &Scan,
    prm: &Params,
    memo: Option<&mut MacdMemo>,
    ie: usize,
    entry_p: f64,
    sd: f64,
) -> Option<i64> {
    let last = sc.t.len().checked_sub(1)?;
    let pos = PosIn {
        t: sc.t,
        p: sc.p,
        ie,
        entry_p,
        sd,
        lat: sc.lat,
        tick: sc.tick,
        stop: 0.0,
        arm_t: 0,
        bm: None,
    };
    let held = Exit {
        standing: None,
        kx: last,
        kt: last,
        xp: *sc.p.get(last)?,
        how: 3,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    };
    macd_exit_memo(&pos, &prm.macd, Some(held), memo)
        .map(|(_, sh)| sh.t_sig)
        .filter(|&t| t > 0)
}

/// `bl=w`: the close of the bar at which a position of side `sd` opened at print `k` would leave by rule P on the wave's periods over the cell's bars; `i64::MAX` when it never does on this tape.
fn wave_end(sc: &Scan, prm: &Params, cfg: &BlowCfg, k: usize, sd: f64) -> i64 {
    let tape = WaveTape {
        t: sc.t,
        p: sc.p,
        lat: sc.lat,
        tick: sc.tick,
    };
    wave_end_on(&tape, cfg, (prm.macd.off_ms, prm.macd.bar_ms), k, sd)
}

/// The tape `wave_end_on` reads (the engine's window, or the coin-days of `newhighs`).
pub(crate) struct WaveTape<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub lat: i64,
    pub tick: f64,
}

/// `wave_end` over a tape, `exit` = the cell's `(mo, mw)`.
pub(crate) fn wave_end_on(
    sc: &WaveTape,
    cfg: &BlowCfg,
    exit: (i64, i64),
    k: usize,
    sd: f64,
) -> i64 {
    let (Some((fast, slow, sig)), Some(last)) = (cfg.wave, sc.t.len().checked_sub(1)) else {
        return i64::MAX;
    };
    let (Some(&entry_p), Some(&xp)) = (sc.p.get(k), sc.p.get(last)) else {
        return i64::MAX;
    };
    let wc = MacdCfg {
        mode: MacdMode::Only,
        rule: RULE_P,
        fast,
        slow,
        sig,
        bar_ms: cfg.wave_bars(exit).1,
        off_ms: cfg.wave_bars(exit).0,
        ..MacdCfg::OFF
    };
    let pos = PosIn {
        t: sc.t,
        p: sc.p,
        ie: k,
        entry_p,
        sd,
        lat: sc.lat,
        tick: sc.tick,
        stop: 0.0,
        arm_t: 0,
        bm: None,
    };
    let walked = Exit {
        standing: None,
        kx: last,
        kt: last,
        xp,
        how: 3,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    };
    macd_exit(&pos, &wc, Some(walked))
        .map(|(_, sh)| sh.t_sig)
        .filter(|&t| t > 0)
        .unwrap_or(i64::MAX)
}

/// What the blow pass hands the engine's loop: the fills by side and the list the orders are written in.
struct BlowPass<'a, 'b> {
    cfg: &'a BlowCfg,
    lists: &'a [Vec<BlowFill>; 2],
    ctx: BlowCtx<'b>,
    log: &'a mut Vec<BlowOrder>,
    /// the rung the lists' lots carry
    rung: usize,
    /// `wx=12`, the second lots: (the print of the fill, the $ of the first lot), a lot is never above it
    most: &'a [(usize, f64)],
    /// `bh=1`: each side's state; the lists then hold its first fill alone, the next is made when the lot's exit is known
    sides: Option<&'a mut [Side; 2]>,
}

/// The blow entry of one window (`cfg.on()`): the orders of `blow.rs` filled, taken by the engine's loop with their own ledger, their exits and stops those of a ladder lot of the cell. `armed` = the coin choice at a print's time.
/// The fills are appended to `out` with `rung` `BLOW_RUNG` / `BLOW_RUNG2`.
#[allow(clippy::too_many_arguments)]
pub fn gen_blow(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    cfg: &BlowCfg,
    armed: &dyn Fn(i64) -> bool,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    memo: Option<&mut WalkMemo>,
    cnt: &mut Drops,
) -> Rej {
    let mut st = led.blow.take().unwrap_or_else(|| {
        Box::new(BlowState {
            led: Ledger::lazy(),
            last: [None; 2],
            sides: [Side::NEW; 2],
            fills: [Vec::new(), Vec::new()],
            log: Vec::new(),
            next: Ledger::lazy(),
        })
    });
    let BlowState {
        led: own,
        last,
        sides,
        fills,
        log,
        next,
    } = &mut *st;
    let mut memo = memo;
    // under `fc` / `fs` a resting order is filled by a matching print, as a ladder rung is; a taker order (`bs=f`) by a print of its own aggressor, as a taker exit is
    let maker = !cfg.follows();
    let accept = |k: usize, sd: f64, price: f64| {
        sc.fill.is_none_or(|fv| {
            sc.t.get(k)
                .is_some_and(|&te| ms_has_match(&fv, sc.t, sc.p, te, sd > 0.0, maker, price))
        })
    };
    let wave = |k: usize, sd: f64| wave_end(sc, prm, cfg, k, sd);
    let marks = led.marks.clone();
    let listed = led.crossed.clone();
    let crossed = |t: i64, sd: f64, price: f64| {
        listed
            .as_deref()
            .is_some_and(|l| super::crossed::has(l, t, sd, price))
    };
    let ctx = BlowCtx {
        marks: marks.as_deref().unwrap_or(&[]),
        crossed: &crossed,
        armed,
        accept: &accept,
        wave: &wave,
        bars: cfg.wave_bars((prm.macd.off_ms, prm.macd.bar_ms)),
        slip: f64::from(prm.macd.slip) * sc.tick,
    };
    log.clear();
    if cfg.state {
        for ((sd, side), list) in [1.0, -1.0]
            .into_iter()
            .zip(sides.iter_mut())
            .zip(fills.iter_mut())
        {
            side.window(i0);
            list.clear();
            list.extend(state_fill(
                sc.t, sc.p, sc.tick, i1, cfg, &ctx, sd, side, log,
            ));
        }
    } else {
        blow_fills(sc.t, sc.p, sc.tick, i0, i1, cfg, &ctx, last, fills, log);
    }
    let start = out.len();
    let mut rej = if fills.iter().any(|f| !f.is_empty()) {
        let rej = gen_core(
            sc,
            i0,
            i1,
            prm,
            own,
            out,
            memo.as_deref_mut(),
            None,
            cnt,
            None,
            Some(BlowPass {
                cfg,
                lists: fills,
                ctx,
                log,
                rung: BLOW_RUNG,
                most: &[],
                sides: cfg.state.then_some(sides),
            }),
        );
        led.parts.append(&mut own.parts);
        rej
    } else {
        Rej::default()
    };
    // `wx=12`: the exits of the first lots are final now; a stopped one opens the way for the wave's second order, whose lots are then taken apart from the first ones
    if cfg.wx == 12 {
        let mut lists = [Vec::new(), Vec::new()];
        let mut most: Vec<(usize, f64)> = Vec::new();
        for k in start..out.len() {
            let Some(f) = out
                .get(k)
                .filter(|f| f.rung == BLOW_RUNG && f.how == HOW_STOP)
            else {
                continue;
            };
            let first = log
                .iter()
                .find(|o| o.i_fill == f.ie && o.rung == f.rung && o.sd * f.sd > 0.0)
                .copied();
            let Some((fill, o)) =
                first.and_then(|o| next_order(sc.t, sc.p, sc.tick, cfg, &ctx, &o, f.kx))
            else {
                continue;
            };
            log.push(o);
            if let (Some(fill), Some(list)) = (fill, lists.get_mut(usize::from(o.sd < 0.0))) {
                list.push(fill);
                most.push((fill.i, f.w * LOT_USD));
            }
        }
        if lists.iter().any(|l| !l.is_empty()) {
            for l in &mut lists {
                l.sort_by_key(|f: &BlowFill| f.i);
            }
            let r2 = gen_core(
                sc,
                i0,
                i1,
                prm,
                next,
                out,
                memo,
                None,
                cnt,
                None,
                Some(BlowPass {
                    cfg,
                    lists: &lists,
                    ctx,
                    log,
                    rung: BLOW_RUNG_NEXT,
                    most: &most,
                    sides: None,
                }),
            );
            led.parts.append(&mut next.parts);
            rej.target += r2.target;
            rej.gate += r2.gate;
            rej.price += r2.price;
            rej.cap += r2.cap;
        }
    }
    led.blow = Some(st);
    rej
}

/// The other lots of a position as `walk_lot` reads them for the state handover (`hs`).
#[derive(Clone, Copy)]
struct Book<'a> {
    led: &'a Ledger,
    sell: bool,
    skip: Option<(i64, u64)>,
    join: i64,
    own: f64,
}

/// The walk of one lot with the stop disarmed before `arm_t`, and the MACD exit over it when it is on: the one place both the fill and its later re-walk read.
#[allow(clippy::too_many_arguments)]
fn walk_lot(
    sc: &Scan,
    prm: &Params,
    mut memo: Option<&mut WalkMemo>,
    ie: usize,
    entry_p: f64,
    sd: f64,
    level: f64,
    tgt_x: f64,
    stop: f64,
    arm_t: i64,
    start: Option<usize>,
    book: Option<Book<'_>>,
    rr: Option<RrLot>,
) -> (Option<Exit>, Shape) {
    // the exits tied to the risk replace the take, the signal exit and the stop walk (`riskexit`); `arm_t` = the position's last fill
    if let Some(lot) = rr.filter(|_| prm.macd.rr.on()) {
        let memo = memo.map(|m| &mut m.macd);
        return match riskexit::walk(sc, prm, memo, &lot, ie, entry_p, sd, stop, arm_t, start) {
            Some((x, sh)) => (Some(x), sh),
            None => (None, Shape::NONE),
        };
    }
    // the stop's order and a target already through at the arrival are taker orders: they pay the delay `ml` and the slippage `mt` the signal exits pay (the defaults, `ml` -1 / `mt` 0, are the stored zero cost)
    let tf = TakerFill::new(prm.macd.lat_ms, prm.macd.slip, sc.tick)
        .delayed(prm.macd.stop_lat_ms)
        .standing(prm.macd.stop_standing);
    // the fill rules (`fillcap`): a taker exit fills at a print of its own aggressor side; `start` = the walk of the rest of a part-filled maker exit (never memoised)
    let bm = sc.fill.map(|f| f.bm);
    // `sr=a` with no window after the fill (`sg=0`): the print that filled the last lot may already be beyond the average's level, and the walks read only from the exit order's arrival
    let early = (start.is_none() && prm.macd.stop.refr == StopRef::Average && stop > 0.0)
        .then(|| {
            let arrive = sc.t.get(ie)?.saturating_add(sc.lat.max(prm.macd.lat_ms));
            (ie..sc.t.len())
                .take_while(|&k| sc.t.get(k).is_some_and(|&v| k == ie || v < arrive))
                .find(|&k| {
                    sc.t.get(k).is_some_and(|&v| v >= arm_t)
                        && sc.p.get(k).is_some_and(|&v| stop_hit(sd, stop, v))
                })
        })
        .flatten();
    let walked = match (memo.as_deref_mut(), start) {
        (Some(m), None) => m.walk_fill(sc, ie, entry_p, sd, level, tgt_x, stop, arm_t, tf),
        _ => walk_centre_stop_fill_bm(
            sc.t, sc.p, ie, entry_p, sd, sc.tick, sc.lat, sc.gx, sc.w0, level, tgt_x, stop, arm_t,
            tf, bm, start,
        ),
    };
    let pos = PosIn {
        t: sc.t,
        p: sc.p,
        ie,
        entry_p,
        sd,
        lat: sc.lat,
        tick: sc.tick,
        stop,
        arm_t,
        bm,
    };
    let at = book.map(|b| move |t: i64| b.led.book_at(t, b.sell, b.skip));
    let ctx = ExitCtx {
        flow: sc.flow,
        book: at.as_ref().map(|f| f as &dyn Fn(i64) -> BookAt),
        join: book.map_or(0, |b| b.join),
        own: book.map_or(1.0, |b| b.own),
    };
    // the order sent first wins: the trigger before the exit order is even in the book, unless a resting take was filled by then
    if let (Some(k), Some(x)) = (early, walked) {
        if k <= x.kx && !(x.how == 0 && x.kx == k) {
            // `sl`: the stop's order waits, and a signal that fills before its fill wins
            if prm.macd.stop_lat_ms > 0 && prm.macd.on() {
                let only = MacdCfg {
                    mode: MacdMode::Only,
                    ..prm.macd
                };
                let m = memo.as_deref_mut().map(|m| &mut m.macd);
                if let Some((x2, mut sh)) = macd_exit_from(&pos, &only, walked, m, &ctx, Some(k)) {
                    if x2.how != HOW_STOP {
                        sh.stop_gap_ms = f64::NAN;
                        return (Some(x2), sh);
                    }
                }
            }
            if let Some((m, px)) = taker_fill_at_bm(sc.t, sc.p, k, sd, &tf, bm) {
                let (mfe, mae) = excursion(sc.t, sc.p, 0, ie, sd, entry_p, m, None);
                let mut sh = Shape::NONE;
                sh.stop_gap_ms = f64_from_i64(
                    sc.t.get(m).copied().unwrap_or(0) - sc.t.get(k).copied().unwrap_or(0),
                );
                let net = sd * (px - entry_p) / entry_p * 1e4 - MK - TK;
                return (
                    Some(Exit {
                        standing: None,
                        kx: m,
                        kt: k,
                        xp: px,
                        how: HOW_STOP,
                        net,
                        mfe,
                        mae,
                    }),
                    sh,
                );
            }
        }
    }
    // the stop's order gap: from the print that sent it to the print that filled it (NaN for any other exit)
    let gap = |x: &Exit| match (x.how == HOW_STOP, x.sent(sc.t), x.when(sc.t)) {
        (true, Some(a), Some(b)) => f64_from_i64(b - a),
        _ => f64::NAN,
    };
    if !prm.macd.on() {
        let mut sh = Shape::NONE;
        if let Some(x) = &walked {
            sh.stop_gap_ms = gap(x);
        }
        return (walked, sh);
    }
    match macd_exit_ctx(&pos, &prm.macd, walked, memo.map(|m| &mut m.macd), &ctx) {
        Some((x, mut sh)) => {
            sh.stop_gap_ms = gap(&x);
            (Some(x), sh)
        }
        None => (None, Shape::NONE),
    }
}

/// The print a rung is re-armed from after its lot's exit at print `kx`: the next print, or, with `rn` (В-361: a repeated entry only on a new impulse), the print after the first one at or through the live centre (the exit's, `gx`)
/// that follows the exit. An exit at the centre itself (`how` 0 / 1) is that return. `None`: the price does not come back in this window. Causal: the scan starts after a print already seen, whatever comes later.
pub(crate) fn rearm_from(sc: &Scan, prm: &Params, kx: usize, how: u8, sd: f64) -> Option<usize> {
    if !prm.macd.renew || how <= 1 {
        return Some(kx + 1);
    }
    let last = i64::try_from(sc.gx.len()).ok()? - 1;
    (kx + 1..sc.t.len().min(sc.p.len())).find_map(|k| {
        let s = sec_of(*sc.t.get(k)?, sc.lat, sc.w0).clamp(0, last);
        let c = *sc.gx.get(usize::try_from(s).ok()?)?;
        (sd * (*sc.p.get(k)? - c) >= 0.0).then_some(k + 1)
    })
}

/// One rung of one side: its multiple, the pending entry (`None`: dropped or none left), where its current scan started and how many fills it has taken.
struct Slot {
    sdi: usize,
    sd: f64,
    rung: usize,
    d: f64,
    entry: Option<Entry>,
    from: usize,
    nth: u32,
    /// the fill (index in `out`) a second blow order belongs to
    parent: usize,
}

/// A multiply-rotate hasher for the memos' keys (a handful of integers): std's SipHash was 4 % of a retune run. The maps are probed, never iterated, so the hash reaches no result.
#[derive(Default, Clone, Copy)]
pub struct FxHasher {
    h: u64,
}

impl FxHasher {
    #[inline]
    fn add(&mut self, x: u64) {
        self.h = (self.h.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.h
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(u64::from(b));
        }
    }
    #[inline]
    fn write_u8(&mut self, x: u8) {
        self.add(u64::from(x));
    }
    #[inline]
    fn write_u32(&mut self, x: u32) {
        self.add(u64::from(x));
    }
    #[inline]
    fn write_u64(&mut self, x: u64) {
        self.add(x);
    }
    #[inline]
    fn write_usize(&mut self, x: usize) {
        self.add(u64::try_from(x).unwrap_or(u64::MAX));
    }
}

type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;

/// What `walk_centre_stop` reads: the entry print, the side, the entry price, the level, the target and the stop price (the floats as bit patterns; 0 = no stop). The other inputs (the tape, the live centre per second, the window start, the latency, the tick) are
/// the scan's own, the same for every call on one scan.
type WalkKey = (usize, u64, u64, u64, u64, u64, i64, i64, u64, bool, bool);

/// The identity of the scan arrays a memo was filled on: the addresses and lengths of the tape and the centre grid, the window start, the latency and the tick.
type ScanId = (usize, usize, usize, usize, usize, usize, i64, i64, u64);

/// The base exits of one (window, phase), by their full key: the passes of the grid enter the same prints at the same levels with the same targets, and each distinct fill is walked once. A hit returns the stored `Exit`
/// (`None` included), so the output is that of the plain walk bit for bit. The memo belongs to one tape and one centre grid: it is dropped with them, and a scan whose arrays differ clears it.
#[derive(Default)]
pub struct WalkMemo {
    /// the histogram series of the signal exit over the same tape (`macd::MacdMemo`)
    macd: MacdMemo,
    id: Option<ScanId>,
    map: FxMap<WalkKey, Option<Exit>>,
    /// walks asked for / walks served from the memo
    pub asked: u64,
    pub hits: u64,
}

impl WalkMemo {
    pub fn new() -> WalkMemo {
        WalkMemo::default()
    }
    /// The event bars of the window (`ck` cells).
    pub fn set_events(&mut self, events: EventMemo) {
        self.macd.set_events(events);
    }
    /// The anchor of the lot filled at print `ie`.
    pub fn set_anchor(&mut self, ie: usize, anchor: i64) {
        self.macd.set_anchor(ie, anchor);
    }
    /// The base exit of one position, from the memo when its key was walked before.
    pub fn walk(
        &mut self,
        sc: &Scan,
        ie: usize,
        entry_p: f64,
        sd: f64,
        lref: f64,
        tgt: f64,
        stop: f64,
    ) -> Option<Exit> {
        self.walk_fill(
            sc,
            ie,
            entry_p,
            sd,
            lref,
            tgt,
            stop,
            i64::MIN,
            TakerFill::NONE,
        )
    }
    /// `walk` whose stop is disarmed before `arm_t` (the grace window after the fill), and whose taker exit orders fill as `tf` says (the cost is part of the key: the cells of one memo may differ in it).
    pub fn walk_fill(
        &mut self,
        sc: &Scan,
        ie: usize,
        entry_p: f64,
        sd: f64,
        lref: f64,
        tgt: f64,
        stop: f64,
        arm_t: i64,
        tf: TakerFill,
    ) -> Option<Exit> {
        let id: ScanId = (
            sc.t.as_ptr().addr(),
            sc.t.len(),
            sc.p.as_ptr().addr(),
            sc.p.len(),
            sc.gx.as_ptr().addr(),
            sc.gx.len(),
            sc.w0,
            sc.lat,
            sc.tick.to_bits(),
        );
        if self.id != Some(id) {
            self.map.clear();
            self.id = Some(id);
        }
        self.asked += 1;
        let key: WalkKey = (
            ie,
            sd.to_bits(),
            entry_p.to_bits(),
            lref.to_bits(),
            tgt.to_bits(),
            stop.to_bits(),
            arm_t,
            tf.delay_ms,
            tf.slip.to_bits(),
            sc.fill.is_some(),
            tf.standing,
        );
        if let Some(&x) = self.map.get(&key) {
            self.hits += 1;
            return x;
        }
        // a scan whose per-second arrays match the grid lets the walk cross the seconds that cannot end it at once (`walk_centre_stop_secs`: the same exit bit for bit); any other walks print by print
        let bm = sc.fill.map(|f| f.bm);
        let x = if sc.lens_match() {
            walk_centre_stop_secs_fill_bm(
                sc.t,
                sc.p,
                ie,
                entry_p,
                sd,
                sc.tick,
                sc.lat,
                sc.gx,
                sc.w0,
                lref,
                tgt,
                stop,
                arm_t,
                tf,
                SecIdx {
                    send: sc.send,
                    smin: sc.smin,
                    smax: sc.smax,
                },
                bm,
                None,
            )
        } else {
            walk_centre_stop_fill_bm(
                sc.t, sc.p, ie, entry_p, sd, sc.tick, sc.lat, sc.gx, sc.w0, lref, tgt, stop, arm_t,
                tf, bm, None,
            )
        };
        self.map.insert(key, x);
        x
    }
}

/// What a plain rung scan reads besides the window's tape and its start: the cell-level choices that pick the arrays and numbers of the `Scan` (the arming mask, the burst window of the rung base, the floor array, the floor,
/// the depth gate and the impulse-extreme stop as bit patterns). The driver builds it from the cell; two cells with the same class and the same window run the same scan.
pub type ScanClass = (u32, u32, u32, u64, u64, u64);

/// The most entries of a memo table kept between two groups (`EntryMemo::reset`).
const MEMO_KEEP: usize = 1 << 16;

/// A rung scan by its full key: the scan class, the first print, the end, the side and the rung multiple (bits).
type EntryKey = (ScanClass, usize, usize, usize, u64);

/// The first entries of the rungs of one (window, phase, filter setting), by their full key (TK-1125 engine speed-up): cells that differ only in what the scan does not read (the cap, the rung count, the inner start of
/// a ladder whose rungs coincide, the exit memory) scan the same rung at the same prints, and each distinct scan is walked once. A hit returns the stored `Option<Entry>` and adds the stored refusal counters of
/// that scan (`RungDelta`) to `cnt`, so the entry and the counters are those of the scan walked, bit for bit. The memo belongs to one window and one filter setting and is dropped with them.
#[derive(Default)]
pub struct EntryMemo {
    map: FxMap<EntryKey, (Option<Entry>, RungDelta)>,
    /// scratch of `first_scans`: the multiples not in the memo, where each rung of the ladder reads its answer, the answers of the walked ones, the answers in rung order, the live rungs of the pass
    miss: Vec<f64>,
    pend: Vec<(usize, usize)>,
    res: Vec<(Option<Entry>, RungDelta)>,
    tmp: Vec<(Option<Entry>, RungDelta)>,
    live: Vec<usize>,
    /// scans asked for / scans served from the memo
    pub asked: u64,
    pub hits: u64,
}

impl EntryMemo {
    pub fn new() -> EntryMemo {
        EntryMemo::default()
    }

    /// Empty the memo for the next window / phase / filter setting and keep its table: the allocation and the growth steps of the next group's scans are not paid again (a table above `MEMO_KEEP` entries is dropped so that one
    /// busy group does not keep its memory for the whole coin job). The counters restart.
    pub fn reset(&mut self) {
        if self.map.capacity() > MEMO_KEEP {
            self.map = FxMap::default();
        } else {
            self.map.clear();
        }
        self.asked = 0;
        self.hits = 0;
    }

    /// The first entries of all the rungs `ds` of one side, scanning from `i` to `i1`, into `out` (rung order): each rung already in the memo is read, the rest are walked together in ONE pass over the seconds (`Scan::first_entries`,
    /// each distinct multiple once) and stored. The entries and the refusal counters added to `cnt` are those of `scan` rung by rung, bit for bit; `false` (nothing changed) when the arrays do not allow the pass: the caller
    /// asks `scan` for each rung (`sc.cands` must be `None`).
    #[allow(clippy::too_many_arguments)]
    pub fn first_scans(
        &mut self,
        class: ScanClass,
        sc: &Scan,
        i: usize,
        i1: usize,
        sdi: usize,
        sd: f64,
        ds: &[f64],
        cnt: &mut Drops,
        out: &mut Vec<Option<Entry>>,
    ) -> bool {
        self.miss.clear();
        self.pend.clear();
        self.tmp.clear();
        let mut hits = 0u64;
        for (k, &d) in ds.iter().enumerate() {
            match self.map.get(&(class, i, i1, sdi, d.to_bits())) {
                Some(&v) => {
                    hits += 1;
                    self.tmp.push(v);
                }
                None => {
                    self.tmp.push((None, RungDelta::default()));
                    let m = match self.miss.iter().position(|x| x.to_bits() == d.to_bits()) {
                        Some(m) => {
                            hits += 1;
                            m
                        }
                        None => {
                            self.miss.push(d);
                            self.miss.len() - 1
                        }
                    };
                    self.pend.push((k, m));
                }
            }
        }
        if !self.miss.is_empty() {
            if !sc.first_entries(i, i1, sdi, sd, &self.miss, &mut self.res, &mut self.live) {
                return false;
            }
            for (&d, &v) in self.miss.iter().zip(self.res.iter()) {
                self.map.insert((class, i, i1, sdi, d.to_bits()), v);
            }
            for &(k, m) in &self.pend {
                if let (Some(t), Some(&v)) = (self.tmp.get_mut(k), self.res.get(m)) {
                    *t = v;
                }
            }
        }
        self.asked += u64::try_from(ds.len()).unwrap_or(0);
        self.hits += hits;
        out.clear();
        for &(e, dl) in &self.tmp {
            cnt.add_rung(&dl);
            out.push(e);
        }
        true
    }

    /// `sc.next_entry_cnt(i, i1, sdi, sd, d, cnt)` from the memo when this scan was walked before (`sc.cands` must be `None`: the plain scan).
    #[allow(clippy::too_many_arguments)]
    fn scan(
        &mut self,
        class: ScanClass,
        sc: &Scan,
        i: usize,
        i1: usize,
        sdi: usize,
        sd: f64,
        d: f64,
        cnt: &mut Drops,
    ) -> Option<Entry> {
        self.asked += 1;
        let key: EntryKey = (class, i, i1, sdi, d.to_bits());
        if let Some(&(e, dl)) = self.map.get(&key) {
            self.hits += 1;
            cnt.add_rung(&dl);
            return e;
        }
        let mut dl = RungDelta::default();
        let e = sc.next_entry_cnt(i, i1, sdi, sd, d, &mut dl);
        cnt.add_rung(&dl);
        self.map.insert(key, (e, dl));
        e
    }
}

/// `how` of a lot closed by an opposite fill (`wickwalk::position::HOW_NET`).
pub const HOW_NET: u8 = 21;

/// Prints per block of `RangeMm` (a power of two).
const MM_SHIFT: u32 = 6;
const MM_BLK: usize = 1 << MM_SHIFT;

/// The least and the greatest print of a slice, by comparison (the slice must hold no NaN: `RangeMm` serves only such a tape).
fn min_max(s: &[f64]) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &x in s {
        if x < lo {
            lo = x;
        }
        if x > hi {
            hi = x;
        }
    }
    (lo, hi)
}

/// Range minimum / maximum of the prints of a window's tape (TK-1125 engine speed-up 3): blocks of 64 prints with their least / greatest print, and a sparse table over the blocks, so that a span costs the two partial blocks at its
/// ends plus two table reads, not one pass over its prints. A result is one of the prints itself (a selection, no arithmetic), so what a caller derives from it is the value derived from that print. Built once per window
/// (`TapeWin::mm`, on the first long span) and shared by every cell, phase and filter group of the window.
pub struct RangeMm {
    /// `mn[k][i]` = the least print of the blocks `i .. i + 2^k` (level 0: one block)
    mn: Vec<Vec<f64>>,
    /// `mx[k][i]` = the greatest print of the same blocks
    mx: Vec<Vec<f64>>,
    /// every print is finite: a NaN print is skipped by the comparisons of the plain scan in a way a selection cannot reproduce, so such a tape is not served (the callers scan)
    finite: bool,
}

impl RangeMm {
    pub fn build(p: &[f64]) -> RangeMm {
        let finite = p.iter().all(|x| x.is_finite());
        let (mut l0, mut h0) = (
            Vec::with_capacity(p.len() / MM_BLK + 1),
            Vec::with_capacity(p.len() / MM_BLK + 1),
        );
        for c in p.chunks(MM_BLK) {
            let (lo, hi) = min_max(c);
            l0.push(lo);
            h0.push(hi);
        }
        let (mut mn, mut mx) = (vec![l0], vec![h0]);
        let mut half = 1usize;
        loop {
            let (Some(pl), Some(ph)) = (mn.last(), mx.last()) else {
                break;
            };
            // level k holds `blocks - 2^k + 1` entries: the least print of the blocks `i .. i + 2^k`, from the two halves of `2^(k-1)` blocks of the level below
            if pl.len() <= half {
                break;
            }
            let l: Vec<f64> = pl
                .iter()
                .zip(pl.iter().skip(half))
                .map(|(&a, &b)| if b < a { b } else { a })
                .collect();
            let h: Vec<f64> = ph
                .iter()
                .zip(ph.iter().skip(half))
                .map(|(&a, &b)| if b > a { b } else { a })
                .collect();
            mn.push(l);
            mx.push(h);
            half *= 2;
        }
        RangeMm { mn, mx, finite }
    }

    /// `(least, greatest)` print of `p[lo..=hi]` (`p` is the array the table was built from); `None` when the span is empty or out of range or the tape holds a non-finite print: the caller scans.
    pub fn query(&self, p: &[f64], lo: usize, hi: usize) -> Option<(f64, f64)> {
        if !self.finite {
            return None;
        }
        let (bl, bh) = (lo >> MM_SHIFT, hi >> MM_SHIFT);
        if bh < bl + 2 {
            return Some(min_max(p.get(lo..=hi)?));
        }
        let (hl, hh) = min_max(p.get(lo..(bl + 1) << MM_SHIFT)?);
        let (tl, th) = min_max(p.get(bh << MM_SHIFT..=hi)?);
        // the whole blocks bl + 1 ..= bh - 1: two overlapping table reads of 2^k blocks each
        let (a, b) = (bl + 1, bh - 1);
        let k = usize::try_from((b - a + 1).ilog2()).ok()?;
        let c = b + 1 - (1usize << k);
        let (ml, mh) = (self.mn.get(k)?, self.mx.get(k)?);
        let (m1, m2) = (*ml.get(a)?, *ml.get(c)?);
        let (h1, h2) = (*mh.get(a)?, *mh.get(c)?);
        let mut least = if tl < hl { tl } else { hl };
        let mut most = if th > hh { th } else { hh };
        for (l, h) in [(m1, h1), (m2, h2)] {
            if l < least {
                least = l;
            }
            if h > most {
                most = h;
            }
        }
        Some((least, most))
    }
}

/// `t.partition_point(|&x| x < thr)` for a sorted `t` when `t[from] < thr` is known: the answer is found by doubling steps from `from`, so a lot that asks for the print just after its own reads a cache line or two instead of a
/// binary search across the whole tape (the same index: the search of a sorted array has one answer).
pub fn first_from(t: &[i64], from: usize, thr: i64) -> usize {
    let (mut lo, mut step) = (from, 1usize);
    let hi = loop {
        let probe = lo.saturating_add(step);
        match t.get(probe) {
            Some(&x) if x < thr => {
                lo = probe;
                step = step.saturating_mul(2);
            }
            Some(_) => break probe,
            None => break t.len(),
        }
    };
    lo + 1
        + t.get(lo + 1..hi)
            .map_or(0, |s| s.partition_point(|&x| x < thr))
}

/// The return (bps) of a lot of side `sd` entered at `ep` at the print `pm`, as `wickwalk::position` writes it.
fn lot_return(sd: f64, pm: f64, ep: f64) -> f64 {
    sd * (pm - ep) / ep * 1e4
}

/// mfe / mae (bps, running extremes from 0) of a lot over the prints from the arrival of its order to its exit print, as `wickwalk::position` writes them. With `mm` a span longer than `MM_LONG` prints takes the least and the
/// greatest print of its prints from the table: `lot_return` is monotone in the print (every step is a rounded monotone map, the price is positive), so its extremes over the span are its values at the span's least and greatest
/// print, the same bits as the running extremes of the plain pass; a tape the table does not serve, or an entry price that is not positive and finite, is scanned.
#[allow(clippy::too_many_arguments)]
pub(crate) fn excursion(
    t: &[i64],
    p: &[f64],
    lat: i64,
    ie: usize,
    sd: f64,
    ep: f64,
    kx: usize,
    mm: Option<&OnceCell<RangeMm>>,
) -> (f64, f64) {
    let (mut mfe, mut mae) = (0.0f64, 0.0f64);
    let Some(&tie) = t.get(ie) else {
        return (mfe, mae);
    };
    let thr = tie + lat;
    // the order arrives `lat` ms after the entry print: with `lat > 0` the first print at or after it lies after the entry print itself (`t` is sorted)
    let j0 = if lat > 0 {
        first_from(t, ie, thr)
    } else {
        t.partition_point(|&x| x < thr)
    };
    let span = p.get(j0..=kx).unwrap_or(&[]);
    if let Some(mm) = mm {
        if span.len() > MM_LONG && ep > 0.0 && ep.is_finite() && sd.is_finite() {
            let tab = mm.get_or_init(|| RangeMm::build(p));
            if let Some((lo, hi)) = tab.query(p, j0, kx) {
                let (a, b) = (lot_return(sd, lo, ep), lot_return(sd, hi, ep));
                let (top, bot) = if a > b { (a, b) } else { (b, a) };
                if top > mfe {
                    mfe = top;
                }
                if bot < mae {
                    mae = bot;
                }
                return (mfe, mae);
            }
        }
    }
    for &pm in span {
        let r = lot_return(sd, pm, ep);
        if r > mfe {
            mfe = r;
        }
        if r < mae {
            mae = r;
        }
    }
    (mfe, mae)
}

/// A span of at most this many prints is scanned, not read from the table (the table is built only when a longer span is asked for).
const MM_LONG: usize = 4 * MM_BLK;

/// The one-position accounting of the `onepos` walker (`wickwalk::position::position_walk`) applied to the fills of ONE window (sorted by entry print) that already carry their own exits: while a position is open
/// (a lot with an exit print at or after this print), a same-side fill adds a lot, and an OPPOSITE fill reduces the position by its oldest open lot, at the opposite fill's own price, both fees maker; the lot leaves at that
/// print with `how` 21 and the opposite fill is the zero-money pair of that lot. The other lots keep their exits (the exit order of the walker is the same for every lot), so the netting is a pass over the exits, not a new walk.
/// Windows are not joined, as in the walker.
pub fn net_one_position(t: &[i64], p: &[f64], lat: i64, fills: &mut [Fill]) {
    net_one_position_mm(t, p, lat, fills, None);
}

/// The fee of the taker entry of `bs=f` blow lots, after the netting: every exit and netting formula charges the entry as a maker (`MK`), these lots paid `TK`. A netted lot closed by the opposite taker entry pays it twice (its own
/// entry and the closing order); the lot the netting consumed (entry = exit print, net 0) is no trade.
pub fn taker_entry_fee(fills: &mut [Fill]) {
    for f in fills.iter_mut().filter(|f| f.rung >= BLOW_RUNG) {
        if f.how != HOW_NET {
            f.net -= TK - MK;
        } else if f.t_out != f.t_in {
            f.net -= 2.0 * (TK - MK);
        }
    }
}

/// The fee of the entries of `bx=1` that crossed, after the netting (as `taker_entry_fee`, but only the lots of `orders` that crossed paid `TK`): `f.net` of such a lot drops by `TK - MK`, and so does that of a netted lot the
/// crossed order closed.
pub fn crossed_entry_fee(fills: &mut [Fill], orders: &[BlowOrder]) {
    let takers: Vec<(i64, u64)> = fills
        .iter()
        .filter(|f| {
            f.rung >= BLOW_RUNG
                && orders.iter().any(|o| {
                    o.taker
                        && o.i_fill == f.ie
                        && o.rung == f.rung
                        && o.sd.to_bits() == f.sd.to_bits()
                })
        })
        .map(|f| (f.t_in, f.sd.to_bits()))
        .collect();
    if takers.is_empty() {
        return;
    }
    for f in fills.iter_mut().filter(|f| f.rung >= BLOW_RUNG) {
        if f.how == HOW_NET && f.t_out == f.t_in {
            continue; // the lot the netting consumed is no trade
        }
        let own = takers.contains(&(f.t_in, f.sd.to_bits()));
        let closed_by = f.how == HOW_NET && takers.contains(&(f.t_out, (-f.sd).to_bits()));
        f.net -= (TK - MK) * f64::from(u8::from(own) + u8::from(closed_by));
    }
}

/// The netting of `np=1` over a window's fills and the fee of the entry. The blow's lots are positions of their own, so beside a ladder (`be` without `ba=1`) the netting runs over each set alone and the fills come back in the order
/// of the entry print; with `bs=f` the lots of the blow then pay the taker entry (`taker_entry_fee`).
pub fn net_sets(
    t: &[i64],
    p: &[f64],
    lat: i64,
    out: &mut [Fill],
    blow: &BlowCfg,
    mm: Option<&OnceCell<RangeMm>>,
) {
    if blow.on() && !blow.alone {
        out.sort_by_key(|f| (f.rung >= BLOW_RUNG, f.ie));
        let k = out.partition_point(|f| f.rung < BLOW_RUNG);
        let (ladder, blows) = out.split_at_mut(k);
        net_one_position_mm(t, p, lat, ladder, mm);
        net_one_position_mm(t, p, lat, blows, mm);
        out.sort_by_key(|f| f.ie);
    } else {
        net_one_position_mm(t, p, lat, out, mm);
    }
    if blow.follows() {
        taker_entry_fee(out);
    }
}

/// `net_one_position` with the excursions of the long lots read from the window's range table (`RangeMm`, built from `p` on the first long span and kept in `mm`): every field of every fill is that of `net_one_position` bit for bit.
pub fn net_one_position_mm(
    t: &[i64],
    p: &[f64],
    lat: i64,
    fills: &mut [Fill],
    mm: Option<&OnceCell<RangeMm>>,
) {
    let mut open: Vec<usize> = Vec::new();
    let mut side = 0.0f64;
    for i in 0..fills.len() {
        let Some(&f) = fills.get(i) else {
            continue;
        };
        let k = f.ie;
        open.retain(|&l| fills.get(l).is_some_and(|g| g.kx >= k));
        if open.is_empty() {
            side = f.sd;
            open.push(i);
            continue;
        }
        if f.sd.to_bits() == side.to_bits() {
            open.push(i);
            continue;
        }
        let o = open.remove(0);
        let (Some(&tk), Some(&g)) = (t.get(k), fills.get(o)) else {
            continue;
        };
        let xp = f.p_in;
        let (mfe, mae) = excursion(t, p, lat, g.ie, g.sd, g.p_in, k, mm);
        if let Some(g) = fills.get_mut(o) {
            g.kx = k;
            g.t_out = tk;
            g.p_out = xp;
            g.how = HOW_NET;
            g.net = side * (xp - g.p_in) / g.p_in * 1e4 - MK - MK;
            g.mfe = mfe;
            g.mae = mae;
            g.shape = g.shape.netted(); // the exit is the opposite fill's now, the shape was measured to another one
        }
        let (mfe, mae) = excursion(t, p, lat, f.ie, f.sd, f.p_in, k, mm);
        if let Some(g) = fills.get_mut(i) {
            g.kx = k;
            g.t_out = tk;
            g.p_out = xp;
            g.how = HOW_NET;
            g.net = 0.0;
            g.mfe = mfe;
            g.mae = mae;
            g.shape = g.shape.netted();
        }
    }
}

/// The fills of one window, in the order they are accepted; the entries are scanned over the prints `i0..i1` (the window `[D, wend]`). `led` is updated in place.
pub fn gen(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
) -> Rej {
    gen_with(sc, i0, i1, prm, led, out, None)
}

/// `gen` with the base exits read from `memo` when it is given (the output is the same as without it). The refusal counters of this entry point and of `gen_traced` go to a throwaway `Drops` on the stack (plain adds, no
/// allocation): their callers (`run`, `gridrun`, `msgs`) read only the fills, and `gen_core` is one body for the three. Only `gen_counted`, called by the retune driver, hands the counters on.
pub fn gen_with(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    memo: Option<&mut WalkMemo>,
) -> Rej {
    gen_core(
        sc,
        i0,
        i1,
        prm,
        led,
        out,
        memo,
        None,
        &mut Drops::default(),
        None,
        None,
    )
}

/// `gen_with` that also adds the fill-chain and rung-scan counters of the window to `cnt` (`drops.rs`: attempts, refusals, dead and spent rungs, no-exit, the refused rung-seconds); the fills are those of `gen_with` bit for bit.
pub fn gen_counted(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    memo: Option<&mut WalkMemo>,
    cnt: &mut Drops,
) -> Rej {
    gen_core(sc, i0, i1, prm, led, out, memo, None, cnt, None, None)
}

/// `gen_counted` with the first entries of the rungs read from `ents` (`EntryMemo`, with the scan class of the cell) when it is given: the fills, the counters and the memo-free output are those of `gen_counted` bit for bit.
#[allow(clippy::too_many_arguments)]
pub fn gen_counted_memo(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    memo: Option<&mut WalkMemo>,
    cnt: &mut Drops,
    ents: Option<(&mut EntryMemo, ScanClass)>,
) -> Rej {
    gen_core(sc, i0, i1, prm, led, out, memo, None, cnt, ents, None)
}

/// `gen_counted_memo` that also records the scans of the rungs in `segs`.
#[allow(clippy::too_many_arguments)]
pub fn gen_counted_traced_memo(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    memo: Option<&mut WalkMemo>,
    cnt: &mut Drops,
    segs: &mut Vec<Seg>,
    ents: Option<(&mut EntryMemo, ScanClass)>,
) -> Rej {
    gen_core(sc, i0, i1, prm, led, out, memo, Some(segs), cnt, ents, None)
}

/// The first entry of a rung from `from` to `to`: from the memo when there is one and the scan is the plain one, else walked.
#[inline]
#[allow(clippy::too_many_arguments)]
fn rung_entry(
    ents: &mut Option<(&mut EntryMemo, ScanClass)>,
    keep: &mut Keep,
    sc: &Scan,
    from: usize,
    to: usize,
    sdi: usize,
    rung: usize,
    sd: f64,
    d: f64,
    cnt: &mut Drops,
) -> Option<Entry> {
    let e = match ents {
        Some((m, class)) if sc.cands.is_none() => m.scan(*class, sc, from, to, sdi, sd, d, cnt),
        _ => sc.entry_cnt(from, to, sdi, rung, sd, d, cnt),
    };
    keep_entry(keep, sc, e, to, sdi, rung, sd, d, cnt)
}

/// `kd` / `kw` over the scan's entry: an entry that finds the limit out of the book is refused and the rung stays armed, so the scan goes on after it (the memo holds the plain scans, which every cell shares).
#[inline]
#[allow(clippy::too_many_arguments)]
fn keep_entry(
    keep: &mut Keep,
    sc: &Scan,
    mut e: Option<Entry>,
    to: usize,
    sdi: usize,
    rung: usize,
    sd: f64,
    d: f64,
    cnt: &mut Drops,
) -> Option<Entry> {
    if !keep.on() {
        return e;
    }
    let mut counted = None;
    while let Some(x) = e {
        if keep.in_book(sc, sd, x.price, x.i) {
            break;
        }
        let s = sc.t.get(x.i).map(|&t| sec_of(t, sc.lat, sc.w0));
        if s != counted {
            keep.refused += 1;
            counted = s;
        }
        let from = keep.past_run(sc, sd, &x, to);
        e = sc.entry_cnt(from, to, sdi, rung, sd, d, cnt);
    }
    e
}

/// `gen` that also records the scans of the rungs (`Seg`) for the order-message trace; the fills are those of `gen` bit for bit (the record only reads the loop's own decisions). Its counters go to a throwaway `Drops`
/// (see `gen_with`).
pub fn gen_traced(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    segs: &mut Vec<Seg>,
) -> Rej {
    gen_core(
        sc,
        i0,
        i1,
        prm,
        led,
        out,
        None,
        Some(segs),
        &mut Drops::default(),
        None,
        None,
    )
}

/// The most pieces a lot's exit is split into (every piece is a later second, so the loop ends by itself; this only bounds a degenerate tape: a rest that the prints fill a few dollars a second can take minutes, and the tape after a
/// window's end is 600 s).
const MAX_PARTS: u32 = 1_000;

/// The exit of a lot under the fill cap (`fillcap`, design § 4): the exit order (the other side of the position, a limit at the live centre) is granted the $ that traded against it in the second after its print, shared with the
/// resting fills of the same side that only the same prints can fill; the share granted leaves at that print and the rest stays in the position and is walked on from the first print of the next second (the centre limit is re-placed
/// every second). The rest is capped every following second until it is filled (critic F1, `docs/research/reviews/tk1125-critic-2026-12-21-fill-cap-reading.md`): as a maker piece (`how` 0) by the prints that traded against a resting
/// order at its price, and, when the live centre is already through at the re-placement (`how` 1: the order is marketable and leaves as a taker at the first print of its own aggressor side), by the $ those prints traded at its price or better
/// in that second (`fillreal`'s reading of a taker exit), shared only with the other taker pieces of the same side. What is not capped: the exit of the FIRST walk when it is a taker (a target already through at the arrival, the signal,
/// the stop: no depth in the prints), the stop and the end of the tape inside a rest. The lot stays ONE row: `net` and `p_out` are the blend of the pieces by their shares (each piece's `net` carries the entry fee and its own exit fee),
/// `kx` / `t_out` / `how` are the last piece's, `mfe` / `mae` the widest. Returns the exit, its shape and the number of splits.
#[allow(clippy::too_many_arguments)]
fn cap_exit(
    sc: &Scan,
    prm: &Params,
    led: &mut Ledger,
    fv: &FillView,
    ie: usize,
    entry_p: f64,
    sd: f64,
    level: f64,
    tgt_x: f64,
    stop: f64,
    arm_t: i64,
    w_in: f64,
    x0: Exit,
    sh0: Shape,
    rr: Option<RrLot>,
    rung: usize,
) -> (Exit, Shape, u32) {
    let key = (ie, rung, sd > 0.0);
    let (mut rem, mut net, mut xp) = (1.0f64, 0.0f64, 0.0f64);
    let (mut cur, mut sh) = (x0, sh0);
    let (mut mfe, mut mae) = (x0.mfe, x0.mae);
    let mut parts = 0u32;
    let last = sc.t.len().saturating_sub(1);
    loop {
        mfe = mfe.max(cur.mfe);
        mae = mae.min(cur.mae);
        let mut done = 1.0f64;
        let tx = sc.t.get(cur.kx).copied();
        // the piece's role: a maker piece rests at its limit; a rest piece that met the centre already through left as a taker (`how` 1, only after a split: the first walk's taker exit is the stored kind, uncapped)
        let role = match cur.how {
            0 | HOW_RR_TGT => Some(true),
            1 if parts > 0 => Some(false),
            _ => None,
        };
        if let (Some(maker), Some(tx), true) = (role, tx, parts < MAX_PARTS) {
            let buy_x = sd < 0.0;
            let want = rem * w_in * fv.lot_usd * cur.xp / entry_p;
            let m = matching_usd(fv, sc.t, sc.p, tx, LIFE_MS, buy_x, maker, cur.xp);
            let g = led
                .cap
                .grant(tx, e8(cur.xp), buy_x, maker, want, fv.cap * m);
            done = if want > 0.0 { (g / want).min(1.0) } else { 1.0 };
        }
        if done >= 1.0 - 1e-12 {
            if parts > 0 || sh.halves.is_some() {
                push_exit(&mut led.parts, sc.t, key, rem, &cur, &sh);
            }
            net += rem * cur.net;
            xp += rem * cur.xp;
            break;
        }
        push_exit(&mut led.parts, sc.t, key, rem * done, &cur, &sh);
        net += rem * done * cur.net;
        xp += rem * done * cur.xp;
        rem *= 1.0 - done;
        parts += 1;
        // the rest is walked from the first print of the next second
        let next = tx.and_then(|tx| {
            let s = sec_of(tx, sc.lat, sc.w0).max(0);
            sc.send.get(usize::try_from(s).ok()?).copied()
        });
        let (w, shn) = match next {
            Some(j2) if j2 < sc.t.len() => walk_lot(
                sc,
                prm,
                None,
                ie,
                entry_p,
                sd,
                level,
                tgt_x,
                stop,
                arm_t,
                Some(j2),
                None,
                rr,
            ),
            _ => (None, Shape::NONE),
        };
        match w {
            Some(x2) => {
                cur = x2;
                sh = shn;
            }
            None => {
                // the tape ends: the rest is marked at the last print (a taker, as the stored end of the tape)
                let pl = sc.p.get(last).copied().unwrap_or(entry_p);
                cur = Exit {
                    standing: None,
                    kx: last,
                    kt: last,
                    xp: pl,
                    how: 3,
                    net: sd * (pl - entry_p) / entry_p * 1e4 - MK - TK,
                    mfe: 0.0,
                    mae: 0.0,
                };
                push_exit(&mut led.parts, sc.t, key, rem, &cur, &Shape::NONE);
                net += rem * cur.net;
                xp += rem * cur.xp;
                break;
            }
        }
    }
    (
        Exit {
            standing: cur.standing,
            kx: cur.kx,
            kt: cur.kt,
            xp,
            how: cur.how,
            net,
            mfe,
            mae,
        },
        sh,
        parts,
    )
}

#[allow(clippy::too_many_arguments)]
fn gen_core(
    sc: &Scan,
    i0: usize,
    i1: usize,
    prm: &Params,
    led: &mut Ledger,
    out: &mut Vec<Fill>,
    mut memo: Option<&mut WalkMemo>,
    mut trace: Option<&mut Vec<Seg>>,
    cnt: &mut Drops,
    mut ents: Option<(&mut EntryMemo, ScanClass)>,
    blow: Option<BlowPass>,
) -> Rej {
    let n = sc.t.len();
    let ns = i64::try_from(sc.gc.len()).unwrap_or(i64::MAX);
    led.parts.clear();
    // `kl=1`: the rungs are scanned on the grid shifted by the delay (a new level stands that late); the memo holds scans of the unshifted grid, so it is not used
    let late = led.keep.late_arrays(sc);
    let late_sc = late.as_ref().map(|a| led.keep.late_scan(sc, a));
    let esc: &Scan = late_sc.as_ref().unwrap_or(sc);
    if late.is_some() {
        ents = None;
    }
    let mut slots: Vec<Slot> = Vec::with_capacity(2 * prm.lad.len());
    let mut firsts: Vec<Option<Entry>> = Vec::new();
    // the blow pass (`gen_blow`) takes the blow's orders in place of the rungs: one slot per side walks its list, a second order (`b2`) adds a slot when its first lot fills
    let (blow_rung, most) = blow
        .as_ref()
        .map_or((BLOW_RUNG, &[][..]), |b| (b.rung, b.most));
    let (blow, blow_ctx, mut blow_log, mut sides) = match blow {
        Some(b) => (Some((b.cfg, b.lists)), Some(b.ctx), Some(b.log), b.sides),
        None => (None, None, None, None),
    };
    if let Some((_, lists)) = blow {
        for (sdi, list) in lists.iter().enumerate() {
            slots.push(Slot {
                sdi,
                sd: if sdi == 0 { 1.0 } else { -1.0 },
                rung: blow_rung,
                d: f64::NAN,
                entry: list.first().and_then(|&f| blow_entry(sc, sdi, f)),
                from: i0,
                nth: 0,
                parent: 0,
            });
        }
    }
    for sdi in 0..if blow.is_some() { 0 } else { 2usize } {
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        // the first scans of the rungs of the side from the window start: the ones the memo lacks are walked in one pass (`EntryMemo::first_scans`)
        let batched = match &mut ents {
            Some((m, class)) if sc.cands.is_none() => {
                m.first_scans(*class, sc, i0, i1, sdi, sd, prm.lad, cnt, &mut firsts)
            }
            _ => false,
        };
        for (rung, &d) in prm.lad.iter().enumerate() {
            let entry = if batched {
                let first = firsts.get(rung).copied().flatten();
                keep_entry(&mut led.keep, esc, first, i1, sdi, rung, sd, d, cnt)
            } else {
                rung_entry(&mut ents, &mut led.keep, esc, i0, i1, sdi, rung, sd, d, cnt)
            };
            if entry.is_none() {
                if let Some(tr) = trace.as_deref_mut() {
                    tr.push(Seg {
                        sdi,
                        rung,
                        from: i0,
                        to: i1,
                        end: SegEnd::Open,
                    });
                }
            }
            slots.push(Slot {
                sdi,
                sd,
                rung,
                d,
                entry,
                from: i0,
                nth: 0,
                parent: 0,
            });
        }
    }
    let mut rej = Rej::default();
    // the open lots whose exit is the grace stop, while the stop's window is the position's (`StopCfg::restart`)
    let mut stop_lots: Vec<StopLot> = Vec::new();
    let mut hs_lots: Vec<StopLot> = Vec::new();
    // `ck`: the anchor of the position of each side, its first order's blow or fill (`macd_events`)
    let mut anchors = [0i64; 2];
    // the open lots of the stop from the average entry (`sr=a`): every one, whatever its exit
    let mut avg_lots: Vec<StopLot> = Vec::new();
    let rr = prm.macd.rr;
    let avg = rr.on() || (prm.macd.stop.on() && prm.macd.stop.refr == StopRef::Average);
    // the blow's next order of a side after the one a slot holds
    let next_blow = |sdi: usize, nth: u32| {
        blow.and_then(|(_, lists)| lists.get(sdi))
            .and_then(|l| l.get(usize::try_from(nth).unwrap_or(usize::MAX)))
            .and_then(|&f| blow_entry(sc, sdi, f))
    };
    loop {
        let mut best = usize::MAX;
        let mut bi = n + 5;
        for (key, sl) in slots.iter().enumerate() {
            if let Some(e) = sl.entry {
                if e.i < bi {
                    bi = e.i;
                    best = key;
                }
            }
        }
        let Some(slot) = slots.get_mut(best) else {
            break;
        };
        let Some(e) = slot.entry else {
            break;
        };
        let (sdi, sd, r, d) = (slot.sdi, slot.sd, slot.rung, slot.d);
        let is_blow = r >= BLOW_RUNG;
        let ie = bi;
        // a second order lives only while its first lot is in the position: the first's exit order, once sent, takes it back
        if r == BLOW_RUNG2
            && out
                .get(slot.parent)
                .zip(sc.t.get(ie))
                .zip(blow)
                .is_none_or(|((f, &te), (c, _))| sent_at(f).saturating_add(c.flight_ms) < te)
        {
            slot.entry = None;
            continue;
        }
        cnt.att += 1;
        let Some(&te) = sc.t.get(ie) else {
            cnt.noexit += 1;
            slot.entry = None;
            if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                tr.push(Seg {
                    sdi,
                    rung: r,
                    from: slot.from,
                    to: ie,
                    end: SegEnd::NoExit,
                });
            }
            continue;
        };
        let entry_p = e.price;
        let dist = sd * (e.centre - entry_p);
        let mut sf = sec_of(te, sc.lat, sc.w0);
        if sf < 0 {
            sf = 0;
        }
        if sf >= ns {
            sf = ns - 1;
        }
        let sfu = usize::try_from(sf).unwrap_or(0);
        let mut share = f64::NAN;
        if let (Some(&a60), Some(&a10)) = (prm.r60.get(sfu), prm.r10.get(sfu)) {
            if a60 > 0.0 {
                share = a10 / a60;
            }
        }
        // 1 target guard, 2 one price, 3 cap, 4 gate
        let mut refuse = 0u8;
        let mut nsame = 0u32;
        if dist <= 0.0 && !is_blow {
            refuse = 1;
            rej.target += 1;
        } else if prm.share_min > 0.0 && share < prm.share_min && !is_blow {
            refuse = 4;
            rej.gate += 1;
        } else {
            // the state handover reads the past of the lots it may walk again: what closed after the oldest of their fills stays in the ledger
            let floor = hs_lots
                .iter()
                .filter(|l| l.t_out > te || l.hs.t > te)
                .filter_map(|l| sc.t.get(l.ie).copied())
                .min()
                .unwrap_or(te);
            led.prune_keeping(te, floor);
            let (cnt, one_price) = led.same_side(sdi == 1, entry_p, 0.5 * sc.tick);
            nsame = cnt;
            if one_price {
                refuse = 2;
            }
            if refuse == 2 {
                rej.price += 1;
            } else if prm.cap_n > 0 && i64::from(nsame) >= prm.cap_n {
                refuse = 3;
                rej.cap += 1;
            }
        }
        // TK-1125 fill rules (`fillcap`), after the engine's own refusals: 5 = the touch's millisecond holds no print that could trade against the resting order (the scan goes on after it), 6 = the prints granted it nothing
        // (the other lots of its window hold them all); otherwise the entry is granted `w_in` of its lot: the $ that traded against it in its second, shared with the orders of the same side that only the same prints can fill
        // the lot's own `R` and, under `rq`, its $: the move that made the entry = the blow's (reference price to extreme), or the rung's (centre to rung)
        let r_own = if rr.on() {
            let moved = if is_blow {
                blow_log
                    .as_deref()
                    .and_then(|l| {
                        l.iter()
                            .find(|o| o.i_fill == ie && o.rung == r && o.sd * sd > 0.0)
                    })
                    .map_or(0.0, |o| {
                        if o.blow_move.is_finite() {
                            o.blow_move.max(o.way_move)
                        } else {
                            ((o.ext - o.ref_p) / o.ref_p).abs()
                        }
                    })
            } else {
                (dist / e.centre).abs()
            };
            rr.risk_of(prm.macd.stop.x, moved)
        } else {
            0.0
        };
        let planned = if is_blow {
            1.0 + f64::from(u8::from(blow.is_some_and(|(c, _)| c.second > 0.0)))
        } else {
            f64_from_usize(prm.lad.len())
        };
        let lot_usd = rr.lot_usd(r_own, planned).map(|u| {
            most.iter()
                .find(|m| r == BLOW_RUNG_NEXT && m.0 == ie)
                .map_or(u, |m| u.min(m.1))
        });
        let mut w_in = lot_usd.map_or(1.0, |u| u / LOT_USD);
        let crossed = is_blow
            && blow_log.as_deref().is_some_and(|l| {
                l.iter()
                    .any(|o| o.taker && o.i_fill == ie && o.rung == r && o.sd * sd > 0.0)
            });
        let mut m_in = f64::NAN;
        // a `bx=1` order that crossed took the book at our limit: no print has to match it
        if let (0, Some(fv)) = (refuse, sc.fill.filter(|_| !crossed)) {
            let buy = sd > 0.0;
            // a `bs=f` blow lot came in by a taker order
            let maker = !(is_blow && blow.is_some_and(|(c, _)| c.follows()));
            if !ms_has_match(&fv, sc.t, sc.p, te, buy, maker, entry_p) {
                refuse = 5;
            } else if fv.cap > 0.0 {
                led.cap.prune(te);
                m_in = matching_usd(&fv, sc.t, sc.p, te, LIFE_MS, buy, maker, entry_p);
                let g = led.cap.grant(
                    te,
                    e8(entry_p),
                    buy,
                    maker,
                    lot_usd.unwrap_or(fv.lot_usd),
                    fv.cap * m_in,
                );
                if g > 0.0 {
                    w_in = g / fv.lot_usd;
                } else {
                    refuse = 6;
                }
            }
        }
        // a refused blow order is gone; the side's next one stands
        if refuse != 0 && is_blow {
            if let Some(o) = blow_log.as_deref_mut().and_then(|l| {
                l.iter_mut()
                    .find(|o| o.i_fill == ie && o.rung == r && o.sd * sd > 0.0)
            }) {
                o.why = Gone::Refused;
            }
            slot.nth += 1;
            slot.entry = match sides.as_deref_mut().and_then(|s| s.get_mut(sdi)) {
                Some(side) => {
                    side.free = te;
                    if let Some(l) = blow_log.as_deref_mut() {
                        note_end(l, ie, r, sd, te);
                    }
                    blow.zip(blow_ctx.as_ref())
                        .zip(blow_log.as_deref_mut())
                        .and_then(|(((c, _), ctx), log)| {
                            state_fill(sc.t, sc.p, sc.tick, i1, c, ctx, sd, side, log)
                        })
                        .and_then(|f| blow_entry(sc, sdi, f))
                }
                None => (r != BLOW_RUNG2)
                    .then(|| next_blow(sdi, slot.nth))
                    .flatten(),
            };
            continue;
        }
        if refuse == 4 || (refuse == 3 && prm.cap_mode == 0) {
            slot.entry = None; // dropped, not re-armed
            if refuse == 4 {
                cnt.dead_gate += 1;
            } else {
                cnt.dead_cap += 1;
            }
            // the grid seconds the dead rung stays closed: from this decision second to the second of the window's last print
            let s_end = i1
                .checked_sub(1)
                .and_then(|k| sc.t.get(k))
                .map_or(sf, |&tl| sec_of(tl, sc.lat, sc.w0));
            cnt.dead_s += u64::try_from((s_end - sf).max(0)).unwrap_or(0);
            if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                tr.push(Seg {
                    sdi,
                    rung: r,
                    from: slot.from,
                    to: ie,
                    end: SegEnd::Dropped,
                });
            }
            continue;
        }
        if refuse != 0 {
            let mut jn = sc.send.get(sfu).copied().unwrap_or(0);
            if jn <= ie {
                jn = ie + 1;
            }
            if refuse == 5 {
                // the scan goes on at the first print after the touch's millisecond
                jn = sc.t.partition_point(|&x| x <= te).max(ie + 1);
            }
            if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                tr.push(Seg {
                    sdi,
                    rung: r,
                    from: slot.from,
                    to: ie,
                    end: SegEnd::Refused,
                });
            }
            slot.entry = rung_entry(&mut ents, &mut led.keep, esc, jn, i1, sdi, r, sd, d, cnt);
            slot.from = jn;
            if slot.entry.is_none() {
                if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                    tr.push(Seg {
                        sdi,
                        rung: r,
                        from: jn,
                        to: i1,
                        end: SegEnd::Open,
                    });
                }
            }
            continue;
        }
        // the first exit order sits at the exit centre of the decision second: the entry's own target when the exit centre is the entry's (`gx` is `gc`), else rounded from `gx` as the walker does (`own_gc` false)
        let tgt_x = if std::ptr::eq(sc.gx, sc.gc) {
            e.target
        } else {
            let gk = sc.gx.get(sfu).copied().unwrap_or(f64::NAN);
            tick_round(e.price + 1.0 * (gk - e.price), sd, sc.tick)
        };
        // the impulse-extreme stop (run K `ihs`): beyond the extreme the rung was measured from, on the side the position loses on; 0 = off (the stored engines)
        // the stop with a grace window (TK-1125 combos, keys `ihs` + `sr` / `sg`): another reference than the rung's extreme, or a disarmed time after the fill; run K's own (`Wick`, no window) stays here with the rung gate
        // the position's `R` is its first lot's; the stop sits `R` from the average, awake at once
        // H-653 `xf=1`: the stop's share from the extreme known at the news of the fill; `r_own` above has sized the lot
        let r_stop = if rr.on() && is_blow && blow.is_some_and(|(c, _)| c.stop_at_fill) {
            blow_log
                .as_deref()
                .and_then(|l| {
                    l.iter()
                        .find(|o| o.i_fill == ie && o.rung == r && o.sd * sd > 0.0)
                })
                .map_or(r_own, |o| {
                    let sent = (o.t_blow, o.sd, o.ref_p, o.ext);
                    rr.risk_of(prm.macd.stop.x, move_at_fill(sc.t, sc.p, sent, ie))
                })
        } else {
            r_own
        };
        let r_pos = led.risk(sdi == 1).unwrap_or(r_stop);
        let (stop, arm_t) = if rr.on() {
            (
                led.average(sdi == 1, entry_p, w_in) * (1.0 - sd * r_pos),
                te,
            )
        } else if prm.macd.stop.on() {
            let deep = if avg {
                led.average(sdi == 1, entry_p, w_in)
            } else {
                led.deepest(sdi == 1, entry_p)
            };
            grace_stop(&prm.macd.stop, sd, sc.t, sc.p, ie, entry_p, e.base, deep)
        } else if sc.ihs > 0.0 {
            (e.base * (1.0 - sd * sc.ihs), i64::MIN)
        } else {
            (0.0, i64::MIN)
        };
        // the state handover: the lot fills a position already handed over when a lot of the side is held past the end of this fill's bar by its second exit
        let join = if prm.macd.handover && !prm.macd.own_state {
            let e_in = bar_end(
                bar_of(te, prm.macd.off_ms, prm.macd.bar_ms),
                prm.macd.off_ms,
                prm.macd.bar_ms,
            );
            // handed before this fill's bar ended (a lot filled in the handover's own bar was filled before it: it keeps its own rule P), and still there at that end
            let restart = prm.macd.stop.on() && prm.macd.stop.restart && prm.macd.stop.grace_ms > 0;
            let held = hs_lots.iter().any(|h| {
                h.sdi == sdi
                    && h.hs.hand != 0
                    && h.hs.hand < e_in
                    // a stop not yet triggered is taken back by this fill's restart of the window
                    && (h.t_out > e_in
                        || (restart
                            && h.t_trig > te
                            && out.get(h.fi).is_some_and(|f| f.how == HOW_STOP)))
                    && (h.hs.dec == 0 || (h.hs.dec >= e_in && h.hs.dec > h.hs.hand))
            });
            if held {
                e_in
            } else {
                0
            }
        } else {
            0
        };
        // event bars: the calibration hour ends before the position's first order (the blow's, or a ladder's first fill)
        if prm.macd.ev.on() {
            let blow_t = blow_log.as_deref().and_then(|l| {
                l.iter()
                    .find(|o| o.i_fill == ie && o.rung == r && o.sd * sd > 0.0)
                    .map(|o| o.t_blow)
            });
            if let Some(a) = anchors.get_mut(sdi) {
                if led.same_side(sdi == 1, 0.0, 0.0).0 == 0 {
                    *a = blow_t.unwrap_or(te);
                }
                if let Some(m) = memo.as_deref_mut() {
                    m.set_anchor(ie, *a);
                }
            }
        }
        // TK-1125 MACD exit: replaces the take or races it (`macd.rs`); an unwalkable position stays unwalkable
        let (walked, shape) = walk_lot(
            sc,
            prm,
            memo.as_deref_mut(),
            ie,
            entry_p,
            sd,
            e.price,
            tgt_x,
            stop,
            arm_t,
            None,
            (prm.macd.handover && !prm.macd.own_state).then_some(Book {
                led,
                sell: sdi == 1,
                skip: None,
                join,
                own: w_in,
            }),
            Some(RrLot {
                r: r_pos,
                carried: Carried::default(),
            }),
        );
        let Some(x) = walked else {
            cnt.noexit += 1;
            slot.entry = None;
            tape_end(sides.as_deref_mut(), sdi, sc.t);
            if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                tr.push(Seg {
                    sdi,
                    rung: r,
                    from: slot.from,
                    to: ie,
                    end: SegEnd::NoExit,
                });
            }
            continue;
        };
        // a maker exit under the cap: the part the prints of its second could fill leaves, the rest is walked on from the next second (`cap_exit`)
        let (x, shape, parts) = match sc.fill {
            Some(fv) if fv.cap > 0.0 && matches!(x.how, 0 | HOW_RR_TGT) => cap_exit(
                sc,
                prm,
                led,
                &fv,
                ie,
                entry_p,
                sd,
                e.price,
                tgt_x,
                stop,
                arm_t,
                w_in,
                x,
                shape,
                Some(RrLot {
                    r: r_pos,
                    carried: Carried::default(),
                }),
                r,
            ),
            _ => {
                if shape.halves.is_some() {
                    let key = (ie, r, sd > 0.0);
                    push_exit(&mut led.parts, sc.t, key, 1.0, &x, &shape);
                }
                (x, shape, 0)
            }
        };
        let Some(t_out) = x.when(sc.t) else {
            cnt.noexit += 1;
            slot.entry = None;
            tape_end(sides.as_deref_mut(), sdi, sc.t);
            if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                tr.push(Seg {
                    sdi,
                    rung: r,
                    from: slot.from,
                    to: ie,
                    end: SegEnd::NoExit,
                });
            }
            continue;
        };
        let shape_hs = shape.hs;
        out.push(Fill {
            rung: r,
            sd,
            ie,
            t_in: te,
            p_in: entry_p,
            level: e.price,
            centre: e.centre,
            sigma: e.sigma,
            unit: e.unit,
            target: e.target,
            sec: sf,
            kx: x.kx,
            t_out,
            p_out: x.xp,
            how: x.how,
            net: x.net,
            mfe: x.mfe,
            mae: x.mae,
            nth: slot.nth,
            share,
            nsame,
            shape,
            w: w_in,
            m_in,
            parts,
            r: if rr.on() { r_pos } else { 0.0 },
        });
        cnt.acc += 1;
        led.push_in(te, t_out, entry_p, sdi == 1, w_in);
        if rr.on() {
            led.set_last_risk(r_pos);
        }
        if prm.macd.handover {
            hs_lots.push(StopLot {
                slot: best,
                fi: out.len().saturating_sub(1),
                sdi,
                ie,
                entry_p,
                sd,
                level: e.price,
                tgt_x,
                stop,
                base: e.base,
                t_out,
                t_trig: sc.t.get(x.kt).copied().unwrap_or(t_out),
                arm_t,
                hs: shape_hs,
                join,
                w: w_in,
            });
        }
        // TK-1125 combos, the position's window (owner: «после каждой лимитки … короткий промежуток без стопа, чтобы дышал импульс»): this fill disarms, until `te` + the window, the stop of every lot of the side still open. A lot whose
        // stop print falls inside the new window is walked again with that arming time (its exit moves on, or the stop is the later print); a lot whose exit is not a stop, or whose stop print is past the window, is unchanged. The
        // earlier fills of the chain are untouched: the lot stays open through them either way, so nothing they read has changed. The rung of a lot that no longer ends on its stop is re-armed below, after this fill's own rung.
        let mut rearm: Vec<(usize, usize)> = Vec::new();
        let scfg = prm.macd.stop;
        // the rungs `sr=a` re-walks move: applied once the filling slot is done with
        let mut moves: Vec<(usize, Option<usize>, Option<usize>)> = Vec::new();
        if avg {
            // `sr=a`: this fill moves the average, so every lot of the side whose exit order is not sent yet gets the new level and is walked again; the window (`sg`, restarted with `sp=1`) runs from this fill
            avg_lots.retain(|l| out.get(l.fi).is_some_and(|f| sent_at(f) > te));
            for l in avg_lots.iter_mut().filter(|l| l.sdi == sdi) {
                let was_stop = l.stop;
                // a resting target that filled before the new average's order is in the book stays filled
                if rr.on()
                    && out.get(l.fi).is_some_and(|f| {
                        f.how == HOW_RR_TGT && f.t_out <= te.saturating_add(BOOK_MS)
                    })
                {
                    continue;
                }
                l.stop = stop;
                l.arm_t = if scfg.restart && scfg.grace_ms > 0 {
                    te.saturating_add(scfg.grace_ms)
                } else {
                    l.arm_t.max(te)
                };
                if let Some(h) = hs_lots.iter_mut().find(|h| h.fi == l.fi) {
                    (h.stop, h.arm_t) = (l.stop, l.arm_t);
                }
                let Some((old_how, old_kx, old_t)) = out.get(l.fi).map(|f| (f.how, f.kx, f.t_out))
                else {
                    continue;
                };
                let (w, sh) = walk_lot(
                    sc,
                    prm,
                    memo.as_deref_mut(),
                    l.ie,
                    l.entry_p,
                    l.sd,
                    l.level,
                    l.tgt_x,
                    l.stop,
                    l.arm_t,
                    None,
                    (prm.macd.handover && !prm.macd.own_state).then_some(Book {
                        led,
                        sell: l.sdi == 1,
                        skip: Some((old_t, l.entry_p.to_bits())),
                        join: l.join,
                        own: l.w,
                    }),
                    rr.on().then(|| RrLot {
                        r: r_pos,
                        carried: riskexit::carried(
                            sc,
                            &rr,
                            l.ie,
                            l.sd,
                            r_pos,
                            was_stop,
                            te,
                            out.get(l.fi)
                                .map_or(Carried::default().touch, |f| f.shape.touch),
                        ),
                    }),
                );
                let Some((x2, t2)) = w.and_then(|x2| x2.when(sc.t).map(|t2| (x2, t2))) else {
                    continue;
                };
                if let Some(f) = out.get_mut(l.fi) {
                    f.kx = x2.kx;
                    f.t_out = t2;
                    f.p_out = x2.xp;
                    f.how = x2.how;
                    f.net = x2.net;
                    f.mfe = x2.mfe;
                    f.mae = x2.mae;
                    f.shape = sh;
                    replace_parts(&mut led.parts, sc.t, f, &x2, &sh);
                }
                led.move_exit(old_t, l.entry_p, l.sdi == 1, t2);
                if let Some(h) = hs_lots.iter_mut().find(|h| h.fi == l.fi) {
                    h.t_out = t2;
                    h.t_trig = x2.sent(sc.t).unwrap_or(t2);
                    h.hs = sh.hs;
                }
                let after = |how: u8, kx: usize| {
                    (prm.reentry && (how == 0 || is_signal_how(how)))
                        .then(|| rearm_from(sc, prm, kx, how, l.sd))
                        .flatten()
                };
                moves.push((l.slot, after(old_how, old_kx), after(x2.how, x2.kx)));
            }
            avg_lots.push(StopLot {
                slot: best,
                fi: out.len().saturating_sub(1),
                sdi,
                ie,
                entry_p,
                sd,
                level: e.price,
                tgt_x,
                stop,
                base: e.base,
                t_out,
                t_trig: sc.t.get(x.kt).copied().unwrap_or(t_out),
                arm_t,
                hs: shape_hs,
                join,
                w: w_in,
            });
        }
        if !avg && scfg.on() && scfg.restart && scfg.grace_ms > 0 {
            let arm_new = te.saturating_add(scfg.grace_ms);
            stop_lots.retain(|l| l.t_trig > te);
            // the handover's lots are walked again below with the same arming and wick level as the stop's
            for h in hs_lots.iter_mut().filter(|h| {
                // an order already sent is not taken back
                h.sdi == sdi && out.get(h.fi).is_some_and(|f| order_sent(f, h.t_trig) > te)
            }) {
                h.arm_t = arm_new;
                if scfg.refr == StopRef::Wick {
                    h.stop = grace_level(
                        &scfg, h.sd, sc.t, sc.p, h.ie, h.entry_p, h.base, h.entry_p, arm_new,
                    );
                }
            }
            let mut k = 0usize;
            while let Some(l) = stop_lots.get_mut(k) {
                if l.sdi != sdi {
                    k += 1;
                    continue;
                }
                // the wick reference reads the tape to the end of the window, so a longer window can move the level (only further away); a lot whose stop print is past the window and whose level did not move stays
                let lvl = if scfg.refr == StopRef::Wick {
                    grace_level(
                        &scfg, l.sd, sc.t, sc.p, l.ie, l.entry_p, l.base, l.entry_p, arm_new,
                    )
                } else {
                    l.stop
                };
                if l.t_trig >= arm_new && lvl.to_bits() == l.stop.to_bits() {
                    k += 1;
                    continue;
                }
                l.stop = lvl;
                let (w, sh) = walk_lot(
                    sc,
                    prm,
                    memo.as_deref_mut(),
                    l.ie,
                    l.entry_p,
                    l.sd,
                    l.level,
                    l.tgt_x,
                    l.stop,
                    arm_new,
                    None,
                    (prm.macd.handover && !prm.macd.own_state).then_some(Book {
                        led,
                        sell: l.sdi == 1,
                        skip: Some((l.t_out, l.entry_p.to_bits())),
                        join: l.join,
                        own: l.w,
                    }),
                    None,
                );
                let Some((x2, t2)) = w.and_then(|x2| x2.when(sc.t).map(|t2| (x2, t2))) else {
                    k += 1;
                    continue;
                };
                if let Some(f) = out.get_mut(l.fi) {
                    f.kx = x2.kx;
                    f.t_out = t2;
                    f.p_out = x2.xp;
                    f.how = x2.how;
                    f.net = x2.net;
                    f.mfe = x2.mfe;
                    f.mae = x2.mae;
                    f.shape = sh;
                    replace_parts(&mut led.parts, sc.t, f, &x2, &sh);
                }
                led.move_exit(l.t_out, l.entry_p, l.sdi == 1, t2);
                if let Some(h) = hs_lots.iter_mut().find(|h| h.fi == l.fi) {
                    h.t_out = t2;
                    h.t_trig = x2.sent(sc.t).unwrap_or(t2);
                    h.hs = sh.hs;
                }
                if x2.how == HOW_STOP {
                    l.t_out = t2;
                    l.t_trig = x2.sent(sc.t).unwrap_or(t2);
                    k += 1;
                } else {
                    if prm.reentry && (x2.how == 0 || is_signal_how(x2.how)) {
                        if let Some(from) = rearm_from(sc, prm, x2.kx, x2.how, l.sd) {
                            rearm.push((l.slot, from));
                            cnt.spent = cnt.spent.saturating_sub(1);
                        }
                    }
                    stop_lots.swap_remove(k);
                }
            }
            if x.how == HOW_STOP {
                stop_lots.push(StopLot {
                    slot: best,
                    fi: out.len().saturating_sub(1),
                    sdi,
                    ie,
                    entry_p,
                    sd,
                    level: e.price,
                    tgt_x,
                    stop,
                    base: e.base,
                    t_out,
                    t_trig: sc.t.get(x.kt).copied().unwrap_or(t_out),
                    arm_t,
                    hs: shape_hs,
                    join,
                    w: w_in,
                });
            }
        }
        if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
            tr.push(Seg {
                sdi,
                rung: r,
                from: slot.from,
                to: ie,
                end: SegEnd::Fill,
            });
        }
        let mut second_slot: Option<Slot> = None;
        if is_blow {
            // the blow's orders do not depend on exits: the side's list goes on; the first lot's second order gets its own slot
            let second = blow
                .zip(blow_ctx.as_ref())
                .filter(|((c, _), _)| r == BLOW_RUNG && c.second > 0.0)
                .and_then(|((c, _), ctx)| second_fill(sc.t, sc.p, sc.tick, ie, entry_p, sd, c, ctx))
                .and_then(|(f, o)| {
                    if let Some(l) = blow_log.as_deref_mut() {
                        l.push(o);
                    }
                    f.and_then(|f| blow_entry(sc, sdi, f))
                });
            slot.nth += 1;
            slot.entry = match sides.as_deref_mut().and_then(|s| s.get_mut(sdi)) {
                // `bh=1`: the next order is made only now, from the exit of this lot (the only one open on the side: no later fill moves it)
                Some(side) => {
                    // the end of the lot: its exit; `bh=2`, after a stop: the later of that and the turn of the exit MACD
                    let end = if blow.is_some_and(|(c, _)| c.turn) && x.how == HOW_STOP {
                        let memo = memo.as_deref_mut().map(|m| &mut m.macd);
                        exit_turn(sc, prm, memo, ie, entry_p, sd).map(|t| t.max(t_out))
                    } else {
                        Some(t_out)
                    };
                    // the robot learns of it `bf` later; a turn that never comes holds the side to the tape's last print
                    side.free = end.map_or_else(
                        || sc.t.last().copied().unwrap_or(t_out),
                        |e| e.saturating_add(blow.map_or(0, |(c, _)| c.flight_ms)),
                    );
                    if let Some(l) = blow_log.as_deref_mut() {
                        note_end(l, ie, r, sd, side.free);
                    }
                    blow.zip(blow_ctx.as_ref())
                        .zip(blow_log.as_deref_mut())
                        .and_then(|(((c, _), ctx), log)| {
                            state_fill(sc.t, sc.p, sc.tick, i1, c, ctx, sd, side, log)
                        })
                        .and_then(|f| blow_entry(sc, sdi, f))
                }
                None => (r != BLOW_RUNG2)
                    .then(|| next_blow(sdi, slot.nth))
                    .flatten(),
            };
            if let Some(entry) = second {
                second_slot = Some(Slot {
                    sdi,
                    sd,
                    rung: BLOW_RUNG2,
                    d: f64::NAN,
                    entry: Some(entry),
                    from: ie,
                    nth: 0,
                    parent: out.len().saturating_sub(1),
                });
            }
        }
        let again = (!is_blow && prm.reentry && (x.how == 0 || is_signal_how(x.how)))
            .then(|| rearm_from(sc, prm, x.kx, x.how, sd))
            .flatten();
        if let Some(from) = again {
            slot.nth += 1;
            slot.entry = rung_entry(&mut ents, &mut led.keep, esc, from, i1, sdi, r, sd, d, cnt);
            slot.from = from;
            if slot.entry.is_none() {
                if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                    tr.push(Seg {
                        sdi,
                        rung: r,
                        from,
                        to: i1,
                        end: SegEnd::Open,
                    });
                }
            }
        } else if !is_blow {
            cnt.spent += 1;
            slot.entry = None;
        }
        if let Some(sl) = second_slot {
            slots.push(sl);
        }
        for (key, was, now) in moves {
            if let Some(sl) = slots.get_mut(key).filter(|s| s.rung < BLOW_RUNG) {
                reslot(sl, was, now, &mut ents, &mut led.keep, esc, i1, cnt);
            }
        }
        // the rungs whose lot no longer ends on its stop: as after a take, the same rung is re-armed at the print after the lot's new exit (the lot's slot is spent while its exit is a stop, so it is never the slot above)
        for (key, from) in rearm {
            if let Some(sl) = slots.get_mut(key).filter(|s| s.rung < BLOW_RUNG) {
                sl.nth += 1;
                sl.entry = rung_entry(
                    &mut ents,
                    &mut led.keep,
                    esc,
                    from,
                    i1,
                    sl.sdi,
                    sl.rung,
                    sl.sd,
                    sl.d,
                    cnt,
                );
                sl.from = from;
                if sl.entry.is_none() {
                    if let Some(tr) = trace.as_deref_mut().filter(|_| !is_blow) {
                        tr.push(Seg {
                            sdi: sl.sdi,
                            rung: sl.rung,
                            from,
                            to: i1,
                            end: SegEnd::Open,
                        });
                    }
                }
            }
        }
        // the state handover (`hs`): this fill is in the position of every lot of the side that is still open, so those whose break is still ahead read a new average and the handed ones read the state again. They are walked again
        // in the order of their breaks (what is open at a bar is settled by the decisions before it) and the rung follows the lot's new exit. A new decision comes after this fill, so nothing the loop has done yet read the old one.
        if prm.macd.handover && !prm.macd.own_state {
            hs_lots.retain(|l| l.t_out > te || l.hs.t > te);
            hs_lots.sort_by_key(|l| (l.hs.t, l.fi));
            // a lot walked early in a pass can have read a sibling's exit that the pass moves afterwards: passes until no exit moves (each move is after this fill, and they settle in the order of time)
            let mut passes = hs_lots.len() + 1;
            let mut moved = true;
            while moved && passes > 0 {
                (moved, passes) = (false, passes - 1);
                for l in hs_lots
                    .iter_mut()
                    .filter(|l| l.sdi == sdi && (l.hs.t > te || (l.hs.hand != 0 && l.t_out > te)))
                {
                    let Some(f) = out.get(l.fi) else {
                        continue;
                    };
                    // an order already sent is not taken back
                    if order_sent(f, l.t_trig) <= te {
                        continue;
                    }
                    let (old_how, old_kx) = (f.how, f.kx);
                    let (w, sh) = walk_lot(
                        sc,
                        prm,
                        memo.as_deref_mut(),
                        l.ie,
                        l.entry_p,
                        l.sd,
                        l.level,
                        l.tgt_x,
                        l.stop,
                        l.arm_t,
                        None,
                        Some(Book {
                            led,
                            sell: l.sdi == 1,
                            skip: Some((l.t_out, l.entry_p.to_bits())),
                            join: l.join,
                            own: l.w,
                        }),
                        None,
                    );
                    let Some((x2, t2)) = w.and_then(|x2| x2.when(sc.t).map(|t2| (x2, t2))) else {
                        continue;
                    };
                    if let Some(f) = out.get_mut(l.fi) {
                        f.kx = x2.kx;
                        f.t_out = t2;
                        f.p_out = x2.xp;
                        f.how = x2.how;
                        f.net = x2.net;
                        f.mfe = x2.mfe;
                        f.mae = x2.mae;
                        f.shape = sh;
                        replace_parts(&mut led.parts, sc.t, f, &x2, &sh);
                    }
                    led.move_exit(l.t_out, l.entry_p, l.sdi == 1, t2);
                    l.t_out = t2;
                    l.t_trig = x2.sent(sc.t).unwrap_or(t2);
                    l.hs = sh.hs;
                    if (x2.how, x2.kx) == (old_how, old_kx) {
                        continue;
                    }
                    moved = true;
                    stop_lots.retain(|s| s.fi != l.fi);
                    if x2.how == HOW_STOP {
                        stop_lots.push(*l);
                    }
                    let after = |how: u8, kx: usize| {
                        (prm.reentry && (how == 0 || is_signal_how(how)))
                            .then(|| rearm_from(sc, prm, kx, how, l.sd))
                            .flatten()
                    };
                    let (was, now) = (after(old_how, old_kx), after(x2.how, x2.kx));
                    if let Some(sl) = slots.get_mut(l.slot).filter(|s| s.rung < BLOW_RUNG) {
                        reslot(sl, was, now, &mut ents, &mut led.keep, esc, i1, cnt);
                    }
                }
            }
        }
    }
    cnt.rej_target += rej.target;
    cnt.rej_gate += rej.gate;
    cnt.rej_price += rej.price;
    cnt.rej_cap += rej.cap;
    // a second order ends at its fill, else with its first lot: the flight after that lot's exit order was sent
    if let (Some(log), Some((cfg, _))) = (blow_log, blow) {
        for o in log
            .iter_mut()
            .filter(|o| o.rung == BLOW_RUNG2 && o.t_gone == 0)
        {
            let lot = |ie: usize, rung: usize| {
                out.iter()
                    .find(|f| f.ie == ie && f.rung == rung && f.sd * o.sd > 0.0)
            };
            if let Some(f) = lot(o.i_fill, BLOW_RUNG2) {
                (o.why, o.t_gone) = (Gone::Filled, f.t_in);
            } else if let Some(f) = lot(o.parent, BLOW_RUNG) {
                o.t_gone = sent_at(f).saturating_add(cfg.flight_ms);
            }
        }
    }
    rej
}
