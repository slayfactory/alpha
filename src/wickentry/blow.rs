//! TK-1125 entry on a blow (keys `be` / `bw` / `bd` / `bl` / `bo` / `b2` / `bq` / `bb` / `ba`): one resting order at the extreme of a fast move, no ladder. The definition is the reference scan
//! (`kb/task/TK-1125/macd-exit/bank/scripts/react5.py` / `react7.py`; the bounce form `critic-bank/q6.py` on srv), owner «таймер мне совсем не нравится». Everything is read from event times, never a clock.
//!
//! * Blow (side `sd` = +1 buy): the print is `be` % or more below the last print at or before its time - `bw` (sell: above); the first one in `bq` ms of quiet of that coin and side (counted from the last blow, armed or not).
//! * The state in place of the quiet time (`bh=1`, PS-1521, owner «таймер мне совсем не нравится»; no `bq`): from the print that makes a blow to its end the side is held (waiting for the bounce, in flight, in the book, between a
//!   post-only refusal and the next send, the lot open) and no other blow is taken. After the end the move is measured from the last print `bw` back or, if that print is before the end, from the first print at or after it: no dead time.
//!   The end of an order that did not fill = the time the engine gives it up (the wave's close and `bf`), with no such bar on the tape the window's last print; of a lot = its exit and `bf`, in which the robot learns of it; of a fill the
//!   fill rules refuse = the fill's print. The state is the engine's, before the deposit. An unarmed blow sends nothing and leaves the side as it was. One order at a time, so the orders of a side are made one by one (`state_fill`), each
//!   after the exit of the one before.
//! * After a stop the wave has to end first (`bh=2`, PS-1524; `bh=1` in everything else): a lot that left by the stop holds its side until the exit the lot would have had without it: the exit MACD on its closed bars, counted from the
//!   bar of the fill, crosses to the lot's side and has its first weaker bar. The side is free at the later of that bar's end and the exit print, and `bf`; a turn that never comes holds it to the tape's last print.
//! * Coin choice: the engine's own selector (the `k` wicks of the arm window and the hour rank `topn`) at the decision second of the blow print; the range gate `rg` and the approach-share gate are rung filters and are not applied.
//! * Delay form (`bb` = 0): the order rests at the extreme of the prints from the reference print to 50 ms before it is live (`bd` ms after the blow), `bo` % beyond it (under zero: short of it, PS-1515; not with `bs=f`); it is not sent when the last print before it is live is
//!   already beyond the price; it lives `bl` ms from the moment it is live.
//! * Bounce form (`bb` > 0): from the blow on the running extreme `L` is followed; once a print is `bb` % or more back from `L`, the order is live at `L` (+ `bo`) 50 ms after that print; a print beyond `L` before then moves `L`
//!   and asks for a new bounce; it lives `bl` ms from the blow.
//! * Wave life (`bl=w`): no clock; the order is taken away at the close of the bar at which a position opened at the last extreme would leave by rule P on the periods `wf` / `ws` / `wg` (6 / 52 / 21) over the cell's own bars
//!   (`react9.py` `sim` mode 2). A new extreme before the order is live starts the wave again.
//! * Flight `bf` (50 ms): an order reaches the book that long after the print that sends it, and stays fillable that long after the decision that takes it away (clock, wave, the first lot's exit).
//! * Fill: the first print strictly beyond the price while the order is live (never a touch); under `fc` / `fs` one that matches the side, as a ladder rung's.
//! * Second order (`b2` > 0): `b2` % beyond the first, live 100 ms after the first fill, until the first lot's exit order is sent.
//! * Next extreme (`wx`, PS-1495, `bx=2` only). The first order is followed as in the cell; the print that would fill it is the first new extreme and fills nothing (`Gone::Passed`); E' is the furthest print from that one on, and at the first later
//!   print `bb` back from E' the order goes to E' under the same rules, its life counted from E', the waiting included. `wx=2`: this order alone, one fill a wave. `wx=12`: the first order as in `wx=1`, and only after its lot left by the stop
//!   (`next_order`) the second, sent at a print after that exit; its lots are a set of their own (ledger, average, cap), never above the first lot's size. A new counted blow of the coin and side takes the second order away (`bf` later).
//!   Its stop: the larger of the blow (reference price to the first order's extreme) and the way from the low (the furthest print back between the first extreme and E') to E', as fractions; `rs` takes the quarter.
//! * Every order is written down (`BlowOrder`, `blow-orders.tsv`), filled or not.
//! * With the blow (`bs=f`): the same blows, the order on the other side, a taker: it fills at the first print from the time it is in the book (`bf` after the print that sends it) whose aggressor is its own, `mt` ticks worse.
//!   It lives `bt` (1 000 ms) from then: no such print in that time = `no print`. Under `bk` a break sooner after the extreme than that only moves the extreme; under `bo` the break is at that far beyond it. `bg=n` sends it at the blow print; `bg=x` waits for a print `bb` % back from the running extreme and then sends it at the first print beyond that extreme (the life, clock or wave, ends the waiting; nothing is in the book, so no flight is added).
//!
//! Both forms give a list of fills the engine takes like rungs (`engine::gen_blow`): the same exits, stops and ledger rules as a ladder lot, with its own ledger (separate positions from the ladder).

use super::filter::tick_round;
use super::macd::{bar_end, bar_of, BUCKET_MS};
use super::markgate::{self, Gate, Verdict};

/// The rung number of a blow lot in `Fill::rung` / `fills.tsv`: a ladder rung is below 100 (at most `LN_MAX_GEO`).
pub const BLOW_RUNG: usize = 100;
/// The second order of a blow (`b2`).
pub const BLOW_RUNG2: usize = 101;
/// The order of the next extreme after the stop of the wave's first lot (`wx=12`).
pub const BLOW_RUNG_NEXT: usize = 102;
/// `bf` when the cell does not say: the scan's 50 ms.
pub const FLIGHT_MS: i64 = 50;
/// `bt` when the cell does not say: how long a taker order of `bs=f` looks for its print.
pub const TAKE_MS: i64 = 1_000;
/// `bm`: the mark reads the way back as it stood this long before the send.
const MARK_LAG_MS: i64 = 4;
/// `bm`: the mark reads the prints from this long before the print of the blow.
const MARK_BEFORE_MS: i64 = 1_000;
/// The second order is live this long after the first fill.
pub const SECOND_DELAY_MS: i64 = 100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowCfg {
    /// the move that makes a blow, a fraction (`be` / 100); 0 = off
    pub x: f64,
    /// `bw`, ms
    pub win_ms: i64,
    /// `bd`, ms
    pub delay_ms: i64,
    /// `bl`, ms
    pub life_ms: i64,
    /// `bo`, a fraction beyond the extreme; under zero = short of it
    pub off: f64,
    /// `b2`, a fraction beyond the first order; 0 = no second order
    pub second: f64,
    /// `bq`, ms
    pub quiet_ms: i64,
    /// `bb`, a fraction; 0 = the delay form
    pub bounce: f64,
    /// `ba=1`: the blow entry alone (no ladder)
    pub alone: bool,
    /// `bf`, ms
    pub flight_ms: i64,
    /// `bk`, ms (`bg=x`): the break counts only when at least this long after the print of the extreme; 0 = at once
    pub break_ms: i64,
    /// `bt`, ms: the life of the taker order of `bs=f` from the time it is in the book
    pub take_ms: i64,
    /// `bl=w`: the MACD periods (`wf`, `ws`, `wg`) of the wave the order lives by; `None` = the clock `life_ms`
    pub wave: Option<(u32, u32, u32)>,
    /// `wo`: the wave of `bl=w` reads 250-ms bars shifted by this many ms, whatever the exit's bars are (`mo` / `mw` / `ck`); `None` = the exit's time bars
    pub wave_off: Option<i64>,
    /// `bs` / `bg`: the side and the trigger of the order
    pub with: With,
    /// `bx`: how the bounce entry's order behaves in flight (`flight_fill`); 0 = the stored form (a new extreme before it is live takes it back), 1 = a limit that crosses as a taker, 2 = post-only, rejected, 3 = post-only with the robot's own cancel on a new extreme, 4 = post-only refused by the quote alone (`BlowCtx::crossed`), never by a print
    pub bx: u8,
    /// `br=w`: the robot of `bx` reads the whole ms of a bounce before it sends
    pub whole: bool,
    /// `hd`, ms: the order of `flight_fill` leaves this long after the print of the bounce, at the extreme known then, if its life is not
    /// over; a new extreme inside the hold voids the bounce. 0 = at once. The flight (`bf`) is not this: a cancel is not held
    pub hold_ms: i64,
    /// `nr`: the robot learns that the exchange refused its send this many ms after the arrival; `None` = `bf`, the stored form. The taking
    /// back, a fill and the exit keep `bf`.
    pub news_ms: Option<i64>,
    /// `bn`: the robot of `bx=2` sends at the first print at which the bounce has been seen since the last new extreme and that extreme
    /// is this many ms old, whatever its price; 0 = at the first bounce print (PS-1491)
    pub wait_ms: i64,
    /// `bm`: a send of the bounce whose mark is under this is held (`Mark`); it leaves at the first later print at which the bounce is
    /// there and the mark is this or more (with `bn`: the extreme is `bn` ms old, whatever the mark). 0 = off
    pub mark: f64,
    /// `bi=1`: the prints of the ms of the arrival stand after the order (they may fill it; the print before that ms says whether it
    /// crosses); without it they stand before it
    pub arrival_first: bool,
    /// `wx`: which extreme of the wave gets the order; 1 = the first (the stored form), 2 = the next one, 12 = both in turn
    pub wx: u8,
    /// `xf=1` (H-653): the lot's stop share reads the extreme known at the news of the fill (`move_at_fill`), not the one the order was sent
    /// at; the lot's size stays that of the send
    pub stop_at_fill: bool,
    /// `bh=1`: our own order or lot, not the quiet time, keeps a side from the next blow
    pub state: bool,
    /// `bh=2` (with `state`): after a stop the side also waits for the turn of the lot's exit MACD
    pub turn: bool,
    /// `ma`: what stands at a send of `flight_fill` (`markgate.rs`); `Gate::Off` = the stored form
    pub gate: Gate,
}

/// Which side of the blow the order takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum With {
    /// a resting order against the move (the stored form)
    Against,
    /// `bs=f;bg=x`: with the move, a taker at the break of the extreme after a bounce
    Break,
    /// `bs=f;bg=n`: with the move, a taker at once
    Now,
}

impl BlowCfg {
    pub const OFF: BlowCfg = BlowCfg {
        x: 0.0,
        win_ms: 1_000,
        delay_ms: 300,
        life_ms: 5_000,
        off: 0.0,
        second: 0.0,
        quiet_ms: 60_000,
        bounce: 0.0,
        alone: false,
        flight_ms: FLIGHT_MS,
        break_ms: 0,
        take_ms: TAKE_MS,
        wave: None,
        wave_off: None,
        with: With::Against,
        bx: 0,
        whole: false,
        hold_ms: 0,
        news_ms: None,
        stop_at_fill: false,
        wait_ms: 0,
        mark: 0.0,
        arrival_first: false,
        wx: 1,
        state: false,
        turn: false,
        gate: Gate::Off,
    };

    /// `bs=f`: the order is on the side of the move.
    #[must_use]
    pub fn follows(&self) -> bool {
        self.with != With::Against
    }

    /// `wf` / `ws` / `wg` when `bl=w` does not say them.
    pub const WAVE: (u32, u32, u32) = (6, 52, 21);

    #[must_use]
    pub fn on(&self) -> bool {
        self.x > 0.0
    }

    /// The bars of the order's life, `(off_ms, bar_ms)`, given the exit's `(mo, mw)`.
    #[must_use]
    pub fn wave_bars(&self, exit: (i64, i64)) -> (i64, i64) {
        self.wave_off.map_or(exit, |off| (off, BUCKET_MS))
    }
}

/// One filled blow order: the print that filled it, its price and the extreme it was measured from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowFill {
    pub i: usize,
    pub price: f64,
    pub base: f64,
}

/// How an order ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone {
    Filled,
    /// taken away by the wave (`bl=w`)
    Wave,
    /// taken away by the clock (`bl`)
    Clock,
    /// never reached the book: no bounce in the order's life, or the price was beyond it already
    NotSent,
    /// a fill the engine did not take (the cap granted nothing, a lot at the same price)
    Refused,
    /// a second order taken back with its first lot
    Left,
    /// a taker order that found no print of its aggressor within `bt`
    NoPrint,
    /// `wx`: the print that would have filled the order of the first extreme
    Passed,
    /// `wx`: a second order taken away by the next counted blow
    NewBlow,
}

impl Gone {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Gone::Filled => "filled",
            Gone::Wave => "wave",
            Gone::Clock => "clock",
            Gone::NotSent => "not sent",
            Gone::Refused => "refused",
            Gone::Left => "position left",
            Gone::NoPrint => "no print",
            Gone::Passed => "passed",
            Gone::NewBlow => "new blow",
        }
    }
}

/// One order of the blow entry, filled or not. Times are event ms (0 = never happened); `ext` / `ref_p` = the extreme and the reference price the blow is measured between; `max1s` = the largest move against the side within
/// 1 s (a fraction) at any print from the reference print until the order was in the book; `i_fill` = the print of the fill (`usize::MAX` = none); `parent` = the fill print of a second order's first lot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowOrder {
    pub sd: f64,
    pub rung: usize,
    pub t_blow: i64,
    pub t_bounce: i64,
    /// `bg=x`: the print that broke the extreme and sent the order
    pub t_break: i64,
    pub t_order: i64,
    pub t_gone: i64,
    pub why: Gone,
    pub price: f64,
    pub ref_p: f64,
    pub ext: f64,
    pub max1s: f64,
    pub i_fill: usize,
    pub parent: usize,
    /// `bx=1`: the order crossed at its arrival and paid the taker fee
    pub taker: bool,
    /// `bx=2`: the sends the exchange rejected before this one
    pub rejected: u32,
    /// `bx`: a new extreme was printed while the order was in flight and it rests at the old one
    pub old_ext: bool,
    /// the print of the blow and its reference print
    pub i_blow: usize,
    pub i_ref: usize,
    /// `wx`, the order of a next extreme: the blow (reference price to the first order's extreme) and the way from the low to E', fractions; the stop is a share of the larger. NaN = from `ref_p` to `ext`
    pub blow_move: f64,
    pub way_move: f64,
    /// `bx`: the sends before this one that came to nothing
    pub drops: Drops,
    /// the time of the reference print
    pub t_ref: i64,
    /// `bh=1`: the end of the side this order held, as the engine used it; 0 = no state
    pub t_end: i64,
}

/// `bx`: one send that came to nothing: when it was sent, when it reached the exchange and left it, its price and its extreme; `cancel` = by the robot's own cancel, else rejected on arrival.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dropped {
    pub sent: i64,
    pub arrive: i64,
    pub gone: i64,
    pub price: f64,
    pub ext: f64,
    pub cancel: bool,
}

/// The dropped sends of one order kept for the chart; more are counted and the oldest forgotten.
pub const DROPS_KEPT: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drops {
    pub n: usize,
    last: [Dropped; DROPS_KEPT],
}

impl Drops {
    pub(crate) fn push(&mut self, d: Dropped) {
        if let Some(x) = self.last.get_mut(self.n % DROPS_KEPT) {
            *x = d;
        }
        self.n = self.n.saturating_add(1);
    }

    /// The kept ones, the oldest first.
    pub fn kept(&self) -> impl Iterator<Item = &Dropped> {
        let from = self.n.saturating_sub(DROPS_KEPT);
        (from..self.n).filter_map(|i| self.last.get(i % DROPS_KEPT))
    }
}

impl Sent {
    fn dropped(self, gone: i64, cancel: bool) -> Dropped {
        Dropped {
            sent: self.at,
            arrive: self.arrive,
            gone,
            price: self.price,
            ext: self.ext,
            cancel,
        }
    }
}

/// What the orders read beside the tape.
#[derive(Clone, Copy)]
pub struct BlowCtx<'a> {
    /// the coin choice at a print's time
    pub armed: &'a dyn Fn(i64) -> bool,
    /// may the print `k` fill a resting order of side `sd` at `price` (`fc` / `fs`: a matching print)
    pub accept: &'a dyn Fn(usize, f64, f64) -> bool,
    /// `bl=w`: the bar close at which a position of side `sd` opened at print `k` leaves by rule P (`i64::MAX` = never on this tape)
    pub wave: &'a dyn Fn(usize, f64) -> i64,
    /// the cell's bars, `(off_ms, bar_ms)`: the wave cannot end before the close of its anchor's bar
    pub bars: (i64, i64),
    /// what a taker entry (`bs=f`) pays beyond its print: `mt` ticks, a price
    pub slip: f64,
    /// the coin's mark rows (`ma=a` / `ma=b`), empty = none
    pub marks: &'a [markgate::Row],
    /// `bx=4`: does the other side's best quote cross a send of side `sd` at `price` arriving at this ms
    pub crossed: &'a dyn Fn(i64, f64, f64) -> bool,
}

/// When an order is taken away (the flight of the cancel included).
struct Life<'a, 'b> {
    t: &'a [i64],
    ctx: &'a BlowCtx<'b>,
    cfg: &'a BlowCfg,
    sd: f64,
    tick: f64,
    /// the print of the extreme the wave is counted from
    anchor: usize,
    clock: i64,
    /// the flight of the cancel of a resting order; 0 while `bg=x` waits (nothing is in the book)
    lag: i64,
    wave_end: Option<i64>,
    /// `wx`: a second order is taken away then by the next counted blow; `i64::MAX` = never
    cut: i64,
}

impl Life<'_, '_> {
    fn restart(&mut self, k: usize) {
        (self.anchor, self.wave_end) = (k, None);
    }

    fn end(&mut self) -> i64 {
        if self.cfg.wave.is_none() {
            return self.clock.saturating_add(self.lag).min(self.cut);
        }
        let (ctx, anchor, sd) = (self.ctx, self.anchor, self.sd);
        self.wave_end
            .get_or_insert_with(|| (ctx.wave)(anchor, sd))
            .saturating_add(self.lag)
            .min(self.cut)
    }

    /// Is the order gone before the print at `tk`? The wave is computed only once a print is past the anchor's bar.
    fn over(&mut self, tk: i64) -> bool {
        if tk > self.cut {
            return true;
        }
        if self.cfg.wave.is_some() && self.wave_end.is_none() {
            let (off, bar) = self.ctx.bars;
            let ta = self.t.get(self.anchor).copied().unwrap_or(tk);
            if tk <= bar_end(bar_of(ta, off, bar), off, bar) {
                return false;
            }
        }
        tk > self.end()
    }

    fn why(&self) -> Gone {
        if self.cfg.wave.is_some() {
            Gone::Wave
        } else {
            Gone::Clock
        }
    }
}

// The definition of a blow, one for the engine (`blow_fills`) and the list of blows (`blowlist`): the reference print, the size of the move, the quiet time.

/// The reference print of print `i`: the last one at or before its time - `win_ms`; `None` when the tape does not go back that far. `j` is the caller's cursor, moved forward only.
pub(crate) fn ref_print(t: &[i64], i: usize, win_ms: i64, j: &mut usize) -> Option<usize> {
    let edge = t.get(i)?.saturating_sub(win_ms);
    while t.get(*j + 1).is_some_and(|&x| x <= edge) {
        *j += 1;
    }
    t.get(*j).is_some_and(|&x| x <= edge).then_some(*j)
}

/// The move from `from` to `price` against side `sd` is smaller than the fraction `x`: no blow.
pub(crate) fn short_of(sd: f64, price: f64, from: f64, x: f64) -> bool {
    sd * (price / from - 1.0) > -x
}

/// A blow at `t` counts when the last one of its coin and side is more than `quiet_ms` back; if it does, it starts the quiet time anew.
pub(crate) fn take_quiet(last: &mut Option<i64>, t: i64, quiet_ms: i64) -> bool {
    if last.is_some_and(|l| t.saturating_sub(l) <= quiet_ms) {
        return false;
    }
    *last = Some(t);
    true
}

/// The fills of one window's blow orders by side (0 = buy), each in the order of the print, and every order in `log`. `last` is the quiet time of the coin and side and is carried from window to window.
#[allow(clippy::too_many_arguments)]
pub fn blow_fills(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i0: usize,
    i1: usize,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    last: &mut [Option<i64>; 2],
    out: &mut [Vec<BlowFill>; 2],
    log: &mut Vec<BlowOrder>,
) {
    for (sdi, (list, last)) in out.iter_mut().zip(last.iter_mut()).enumerate() {
        list.clear();
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        let mut j = 0usize;
        for i in i0..i1.min(t.len()).min(p.len()) {
            let (Some(&ti), Some(&pi)) = (t.get(i), p.get(i)) else {
                break;
            };
            let Some(jr) = ref_print(t, i, cfg.win_ms, &mut j) else {
                continue;
            };
            let Some(&pj) = p.get(jr) else {
                break;
            };
            if short_of(sd, pi, pj, cfg.x) || !take_quiet(last, ti, cfg.quiet_ms) {
                continue;
            }
            if !(ctx.armed)(ti) {
                continue;
            }
            let o = one_order(t, p, tick, i, jr, sd, cfg, ctx, log);
            if o.why == Gone::Filled {
                list.push(BlowFill {
                    i: o.i_fill,
                    price: o.price,
                    base: o.ext,
                });
            }
        }
        list.sort_by_key(|f| f.i);
    }
    // the fills are kept by the side of the lot
    if cfg.follows() {
        out.swap(0, 1);
    }
}

/// The order of the blow of side `sd` at print `i` (its reference print `j`), followed to its end and written to `log`.
#[allow(clippy::too_many_arguments)]
fn one_order(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    sd: f64,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    log: &mut Vec<BlowOrder>,
) -> BlowOrder {
    let at = |k: usize| p.get(k).copied().unwrap_or(f64::NAN);
    let ti = t.get(i).copied().unwrap_or(0);
    let o = BlowOrder {
        sd,
        rung: BLOW_RUNG,
        t_blow: ti,
        t_bounce: 0,
        t_break: 0,
        t_order: 0,
        t_gone: 0,
        why: Gone::NotSent,
        price: f64::NAN,
        ref_p: at(j),
        ext: at(i),
        max1s: f64::NAN,
        i_fill: usize::MAX,
        parent: usize::MAX,
        taker: false,
        rejected: 0,
        old_ext: false,
        i_blow: i,
        i_ref: j,
        blow_move: f64::NAN,
        way_move: f64::NAN,
        drops: Drops::default(),
        t_ref: t.get(j).copied().unwrap_or(0),
        t_end: 0,
    };
    let mut passed = None;
    let mut o = match cfg.with {
        With::Against if cfg.bounce > 0.0 && cfg.bx > 0 => {
            let pass = (cfg.wx == 2).then_some(0);
            flight_fill(t, p, tick, i, j, cfg, ctx, pass, &mut passed, o)
        }
        With::Against if cfg.bounce > 0.0 => bounce_fill(t, p, tick, i, j, cfg, ctx, o),
        With::Against => delay_fill(t, p, tick, i, j, cfg, ctx, o),
        With::Break => break_fill(t, p, tick, i, j, cfg, ctx, o),
        With::Now => take(t, p, cfg, ctx, ti.saturating_add(cfg.flight_ms), o),
    };
    let seen = if o.t_order > 0 {
        t.partition_point(|&x| x < o.t_order)
    } else {
        t.partition_point(|&x| x <= o.t_gone)
    };
    // `bx` has read it up to the print it sent on
    if cfg.bx == 0 || o.max1s.is_nan() {
        o.max1s = max_1s(t, p, j, seen.max(i + 1), sd);
    }
    // from here the record is the order's: a `bs=f` order is on the other side of the blow
    if cfg.follows() {
        o.sd = -sd;
    }
    log.extend(passed);
    log.push(o);
    o
}

/// `bh=1`: where a side stands between its orders.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    /// the end of the side's last order or lot; `i64::MAX` while the lot of a fill is open
    pub free: i64,
    /// the next print of the window to read, and the cursor of its reference print
    next: usize,
    j: usize,
}

impl Side {
    pub const NEW: Side = Side {
        free: i64::MIN,
        next: 0,
        j: 0,
    };

    /// A new window: the prints are read from `i0`; `free` is carried.
    pub fn window(&mut self, i0: usize) {
        (self.next, self.j) = (i0, 0);
    }
}

/// `bh=1`: the side's orders, one after another from where it stands, up to the first that fills or the window's end; every one is written to `log`. A fill closes the side (`free` = `i64::MAX`) until the caller says when its lot left.
#[allow(clippy::too_many_arguments)]
pub fn state_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i1: usize,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    sd: f64,
    side: &mut Side,
    log: &mut Vec<BlowOrder>,
) -> Option<BlowFill> {
    let stop = i1.min(t.len()).min(p.len());
    let last = *t.get(stop.checked_sub(1)?)?;
    // the first print at or after the side's end
    let mut after = t.partition_point(|&x| x < side.free);
    for i in side.next..stop {
        side.next = i + 1;
        let (Some(&ti), Some(&pi)) = (t.get(i), p.get(i)) else {
            break;
        };
        let Some(jr) = ref_print(t, i, cfg.win_ms, &mut side.j) else {
            continue;
        };
        let j = jr.max(after);
        if j > i {
            continue;
        }
        let Some(&pj) = p.get(j) else {
            break;
        };
        if short_of(sd, pi, pj, cfg.x) || !(ctx.armed)(ti) {
            continue;
        }
        let o = one_order(t, p, tick, i, j, sd, cfg, ctx, log);
        if o.why == Gone::Filled {
            side.free = i64::MAX;
            return Some(BlowFill {
                i: o.i_fill,
                price: o.price,
                base: o.ext,
            });
        }
        // no bar of the wave's end on the tape: the order ends with its window
        side.free = if o.t_gone == i64::MAX { last } else { o.t_gone };
        if let Some(x) = log.last_mut() {
            x.t_end = side.free;
        }
        after = t.partition_point(|&x| x < side.free);
    }
    None
}

/// The taker order of `bs=f` in the book at `live`: it fills at the first print from then on, at or before `live` + `bt`, that may fill it (`ctx.accept`: its own aggressor), `ctx.slip` worse than the print. `o.sd` is still the blow's side.
fn take(
    t: &[i64],
    p: &[f64],
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    live: i64,
    mut o: BlowOrder,
) -> BlowOrder {
    let side = -o.sd;
    o.t_order = live;
    let from = t.partition_point(|&x| x < live);
    let until = live.saturating_add(cfg.take_ms);
    let hit = (from..t.len().min(p.len()))
        .take_while(|&k| t.get(k).is_some_and(|&x| x <= until))
        .find_map(|k| {
            let price = p.get(k)? + side * ctx.slip;
            (ctx.accept)(k, side, price).then_some((k, price))
        });
    match hit {
        Some((k, price)) => {
            (o.why, o.i_fill, o.price) = (Gone::Filled, k, price);
            o.t_gone = t.get(k).copied().unwrap_or(0);
        }
        None => {
            (o.why, o.t_gone) = (Gone::NoPrint, until);
        }
    }
    o
}

/// `bg=x`: the running extreme is followed until a print is `bb` back from it; the first print beyond the extreme after that sends the taker order. A life (clock or wave of the last extreme) that ends first ends the waiting.
#[allow(clippy::too_many_arguments)]
fn break_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    mut o: BlowOrder,
) -> BlowOrder {
    let sd = o.sd;
    let mut life = Life {
        t,
        ctx,
        cfg,
        sd,
        tick,
        anchor: i,
        clock: o.t_blow.saturating_add(cfg.life_ms),
        lag: 0,
        wave_end: None,
        cut: i64::MAX,
    };
    // the extreme and the time of the print that set it
    let (mut ext, mut t_ext) = (o.ref_p, o.t_blow);
    let mut bounce: Option<i64> = None;
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        if k > i && life.over(tk) {
            break;
        }
        // after the bounce: the break = a print beyond the extreme, under `bo` one at or past the level that far beyond it (the prints short of it are on the way, the extreme stays)
        let breaks = bounce.filter(|_| {
            if cfg.off > 0.0 {
                !beyond(pk, order_price(ext, sd, tick, cfg.off), sd, tick)
            } else {
                beyond(ext, pk, sd, tick)
            }
        });
        if let Some(b) = breaks {
            if tk.saturating_sub(t_ext) >= cfg.break_ms {
                (o.ext, o.t_bounce, o.t_break) = (ext, b, tk);
                o.price = order_price(ext, sd, tick, cfg.off);
                return take(t, p, cfg, ctx, tk.saturating_add(cfg.flight_ms), o);
            }
            // `bk`: too soon after the extreme. The extreme moves and the bounce starts anew
            bounce = None;
        } else if bounce.is_some() {
            continue;
        }
        if beyond(ext, pk, sd, tick) {
            (ext, t_ext) = (pk, tk);
            if k > i {
                life.restart(k);
            }
        } else if k >= i && bounce.is_none() && sd * (pk / ext - 1.0) >= cfg.bounce {
            bounce = Some(tk);
        }
    }
    (o.ext, o.t_gone) = (ext, life.end());
    o.price = order_price(ext, sd, tick, cfg.off);
    if let Some(b) = bounce {
        (o.t_bounce, o.why) = (b, life.why());
    }
    o
}

/// The largest move against side `sd` within 1 s at the prints `from..to`: each against the last print at or before its time - 1 s.
pub(crate) fn max_1s(t: &[i64], p: &[f64], from: usize, to: usize, sd: f64) -> f64 {
    let Some(&t0) = t.get(from) else {
        return f64::NAN;
    };
    let mut q = t
        .partition_point(|&x| x <= t0.saturating_sub(1_000))
        .saturating_sub(1);
    let mut top = 0.0f64;
    for k in from..to.min(t.len()).min(p.len()) {
        let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
            break;
        };
        let edge = tk.saturating_sub(1_000);
        while t.get(q + 1).is_some_and(|&x| x <= edge) {
            q += 1;
        }
        if let (Some(&tq), Some(&pq)) = (t.get(q), p.get(q)) {
            if tq <= edge {
                top = top.max(-sd * (pk / pq - 1.0));
            }
        }
    }
    top
}

/// `xf=1`: the move of the order `(t_blow, sd, ref_p, ext)`, reference price to the furthest print from the blow's print to the ms of the fill `ie`, that ms
/// included: what the robot knows when the news of the fill reaches it. Never under the move the order was sent with.
#[must_use]
pub(crate) fn move_at_fill(
    t: &[i64],
    p: &[f64],
    (t_blow, sd, ref_p, sent_ext): (i64, f64, f64, f64),
    ie: usize,
) -> f64 {
    let Some(&end) = t.get(ie) else {
        return ((sent_ext - ref_p) / ref_p).abs();
    };
    let from = t.partition_point(|&x| x < t_blow);
    let mut ext = sent_ext;
    for (&tk, &pk) in t.iter().zip(p).skip(from) {
        if tk > end {
            break;
        }
        if sd * (pk - ext) < 0.0 {
            ext = pk;
        }
    }
    ((ext - ref_p) / ref_p).abs()
}

/// The order price for an extreme `ext`: `bo` beyond it, on the tick away from the market; under zero (PS-1515) `|bo|` short of it, nearer to the
/// market, on the tick of the extreme's side (a step wider than `|bo|` leaves the price at the extreme).
fn order_price(ext: f64, sd: f64, tick: f64, off: f64) -> f64 {
    if off != 0.0 {
        tick_round(ext * (1.0 - sd * off), -sd, tick)
    } else {
        ext
    }
}

/// `sd * (price - x) > half a tick`: the print `x` is strictly beyond the order price.
#[inline]
fn beyond(price: f64, x: f64, sd: f64, tick: f64) -> bool {
    sd * (price - x) > 0.5 * tick
}

/// The first print from `from` on, at or before `until`, strictly beyond `price` that may fill the order.
#[allow(clippy::too_many_arguments)]
fn strict_fill(
    t: &[i64],
    p: &[f64],
    from: usize,
    until: i64,
    price: f64,
    sd: f64,
    tick: f64,
    ctx: &BlowCtx,
) -> Option<usize> {
    let (ts, ps) = (t.get(from..)?, p.get(from..)?);
    ts.iter()
        .zip(ps)
        .take_while(|(&tk, _)| tk <= until)
        .enumerate()
        .find(|&(k, (_, &pk))| beyond(price, pk, sd, tick) && (ctx.accept)(from + k, sd, price))
        .map(|(k, _)| from + k)
}

#[allow(clippy::too_many_arguments)]
fn delay_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    mut o: BlowOrder,
) -> BlowOrder {
    let (sd, ti) = (o.sd, o.t_blow);
    let live = ti.saturating_add(cfg.delay_ms);
    let seen = ti.max(live.saturating_sub(cfg.flight_ms));
    let mut ext = o.ref_p;
    let mut anchor = i;
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        if k > i && tk > seen {
            break;
        }
        if sd * (pk - ext) < 0.0 {
            ext = pk;
            anchor = anchor.max(k);
        }
    }
    o.ext = ext;
    o.price = order_price(ext, sd, tick, cfg.off);
    let mut life = Life {
        t,
        ctx,
        cfg,
        sd,
        tick,
        anchor,
        clock: live.saturating_add(cfg.life_ms),
        lag: cfg.flight_ms,
        wave_end: None,
        cut: i64::MAX,
    };
    let ja = t.partition_point(|&x| x < live);
    if life.over(live) {
        o.t_gone = life.end();
        return o;
    }
    if ja
        .checked_sub(1)
        .and_then(|k| p.get(k))
        .is_some_and(|&x| beyond(o.price, x, sd, tick))
    {
        o.t_gone = live;
        return o;
    }
    o.t_order = live;
    let until = life.end();
    match strict_fill(t, p, ja, until, o.price, sd, tick, ctx) {
        Some(k) => {
            (o.why, o.i_fill) = (Gone::Filled, k);
            o.t_gone = t.get(k).copied().unwrap_or(0);
        }
        None => {
            (o.why, o.t_gone) = (life.why(), until);
        }
    }
    o
}

#[allow(clippy::too_many_arguments)]
fn bounce_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    mut o: BlowOrder,
) -> BlowOrder {
    let sd = o.sd;
    let mut life = Life {
        t,
        ctx,
        cfg,
        sd,
        tick,
        anchor: i,
        clock: o.t_blow.saturating_add(cfg.life_ms),
        lag: cfg.flight_ms,
        wave_end: None,
        cut: i64::MAX,
    };
    let mut ext = o.ref_p;
    let mut bounce: Option<i64> = None;
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        if k > i && life.over(tk) {
            break;
        }
        let live = bounce.is_some_and(|b| k > i && tk >= b.saturating_add(cfg.flight_ms));
        if live {
            let price = order_price(ext, sd, tick, cfg.off);
            if beyond(price, pk, sd, tick) && (ctx.accept)(k, sd, price) {
                (o.why, o.i_fill, o.price, o.ext) = (Gone::Filled, k, price, ext);
                o.t_bounce = bounce.unwrap_or(0);
                o.t_order = o.t_bounce.saturating_add(cfg.flight_ms);
                o.t_gone = tk;
                return o;
            }
        } else if beyond(ext, pk, sd, tick) {
            (ext, bounce) = (pk, None);
            if k > i {
                life.restart(k);
            }
        } else if k >= i && bounce.is_none() && sd * (pk / ext - 1.0) >= cfg.bounce {
            bounce = Some(tk);
        }
    }
    let end = life.end();
    o.ext = ext;
    o.price = order_price(ext, sd, tick, cfg.off);
    o.t_gone = end;
    o.t_bounce = bounce.unwrap_or(0);
    let sent = bounce.map(|b| b.saturating_add(cfg.flight_ms));
    if let Some(at) = sent.filter(|&at| at <= end) {
        (o.t_order, o.why) = (at, life.why());
    }
    o
}

/// An order sent at a bounce: when it was sent, when it reaches the exchange, its price and the extreme it was sent at.
#[derive(Clone, Copy)]
struct Sent {
    at: i64,
    arrive: i64,
    price: f64,
    ext: f64,
    /// the print of `ext`
    ke: usize,
}

/// The order of `flight_fill` and what the robot knows.
struct Flight<'a, 'b> {
    life: Life<'a, 'b>,
    /// the running extreme of every print read, and its print
    ext: f64,
    ke: usize,
    /// a print `bb` back from the running extreme is there since it was made
    bounced: bool,
    sent: Option<Sent>,
    /// it arrived and did not cross
    resting: bool,
    /// the last print at or before the arrival
    last: f64,
    /// `bx=3`: when the robot's own cancel reaches the exchange
    cancel: Option<i64>,
    /// the time the robot learns that its order is gone (rejected, cancelled): it may send again after it
    known: Option<i64>,
    /// the prints the robot had read when it last sent, as the upper end of `max_1s`
    read_to: usize,
}

impl Flight<'_, '_> {
    fn send(&mut self, at: i64, last: f64, read_to: usize) {
        let cfg = self.life.cfg;
        self.sent = Some(Sent {
            at,
            arrive: at.saturating_add(cfg.flight_ms),
            price: order_price(self.ext, self.life.sd, self.tick(), cfg.off),
            ext: self.ext,
            ke: self.ke,
        });
        (self.resting, self.cancel, self.known) = (false, None, None);
        (self.last, self.read_to) = (last, read_to);
    }

    fn tick(&self) -> f64 {
        self.life.tick
    }

    /// The order is gone, the robot learns it at `at`; the wave is that of the latest extreme again.
    fn gone(&mut self, at: i64) {
        (self.sent, self.resting, self.cancel) = (None, false, None);
        self.known = Some(at);
        self.life.restart(self.ke);
    }
}

/// `br=w`: the robot reads every print of the ms of `k` before it sends: none of them makes a new extreme and the last is still `bb` back.
fn whole_ms(t: &[i64], p: &[f64], k: usize, ext: f64, sd: f64, tick: f64, bounce: f64) -> bool {
    let Some(&tk) = t.get(k) else {
        return false;
    };
    let mut last = None;
    for (&tm, &pm) in t.iter().zip(p).skip(k) {
        if tm != tk {
            break;
        }
        if beyond(ext, pm, sd, tick) {
            return false;
        }
        last = Some(pm);
    }
    last.is_some_and(|x| sd * (x / ext - 1.0) >= bounce)
}

/// `wx`: the way from the low to E', a fraction of the low: the furthest print back from the extreme (buy: the highest, sell: the lowest) over the prints `from..=to`, the print of the first order's extreme to the print of E'.
fn way(p: &[f64], from: usize, to: usize, ext: f64, sd: f64) -> f64 {
    let low = p
        .get(from..=to)
        .unwrap_or_default()
        .iter()
        .fold(ext, |m, &x| if sd * (x - m) > 0.0 { x } else { m });
    ((ext - low) / low).abs()
}

/// The time of the next counted blow of the side after the one at `t_blow`: the first moving print more than the quiet time later; `i64::MAX` = none on the tape.
fn next_blow(t: &[i64], p: &[f64], t_blow: i64, sd: f64, cfg: &BlowCfg) -> i64 {
    let mut j = 0usize;
    (t.partition_point(|&x| x <= t_blow.saturating_add(cfg.quiet_ms))..t.len().min(p.len()))
        .find(|&k| {
            ref_print(t, k, cfg.win_ms, &mut j)
                .and_then(|r| p.get(r))
                .zip(p.get(k))
                .is_some_and(|(&from, &x)| !short_of(sd, x, from, cfg.x))
        })
        .and_then(|k| t.get(k).copied())
        .unwrap_or(i64::MAX)
}

/// `bm`: the mark of a send at `at`: the way back `MARK_LAG_MS` before it, from the farthest print the stick had reached by then, over
/// the way back of the print the send is made on. The cursor only moves forward: `at` never goes back within an order.
struct Mark {
    next: usize,
    far: f64,
    last: f64,
}

impl Mark {
    fn start(t: &[i64], t_blow: i64) -> Mark {
        Mark {
            next: t.partition_point(|&x| x < t_blow.saturating_sub(MARK_BEFORE_MS)),
            far: f64::NAN,
            last: f64::NAN,
        }
    }

    /// Is the mark under `border`? `called` = the last print by `at`, `ext` = the extreme the order would take. No mark (no print that old,
    /// or `called` not back from `ext`) is not under it.
    #[allow(clippy::too_many_arguments)]
    fn low(
        &mut self,
        t: &[i64],
        p: &[f64],
        at: i64,
        called: f64,
        ext: f64,
        sd: f64,
        border: f64,
    ) -> bool {
        while let Some((&x, &v)) = t.get(self.next).zip(p.get(self.next)) {
            if x > at.saturating_sub(MARK_LAG_MS) {
                break;
            }
            if self.far.is_nan() || sd * (v - self.far) < 0.0 {
                self.far = v;
            }
            self.last = v;
            self.next += 1;
        }
        let (now, then) = (sd * (called - ext), sd * (self.last - self.far));
        now > 0.0 && then < border * now
    }
}

/// `bm`: may the send the robot could make at `at` leave? `held` = the time the order was first held; a held one leaves only later than
/// that, by the mark (`low`), or with `bn` once the extreme (`t_ext`) is that old.
fn marked(cfg: &BlowCfg, held: &mut Option<i64>, at: i64, t_ext: i64, low: bool) -> bool {
    match *held {
        Some(since) if cfg.wait_ms > 0 => at > since && at.saturating_sub(t_ext) >= cfg.wait_ms,
        Some(since) => at > since && !low,
        None => {
            *held = low.then_some(at);
            !low
        }
    }
}

/// The last print of the ms of print `k`.
fn last_of_ms(t: &[i64], p: &[f64], k: usize) -> Option<f64> {
    let tk = *t.get(k)?;
    let n = t.get(k..)?.iter().take_while(|&&x| x == tk).count();
    p.get(k.saturating_add(n.checked_sub(1)?)).copied()
}

/// The bounce entry as an order at an exchange (`bx`): it cannot be taken back in flight. Sent on a bounce print (`br=w`: after the whole ms of it) at the extreme known then, it arrives `bf` later; prints of the very ms of an
/// arrival are before it. If the last print before the arrival is strictly beyond its price it crosses: `bx=1` fills it at the arrival at its own limit as a taker; `bx=2` (post-only) is rejected, the robot learns that `bf`
/// later, and sends again at once if a print `bb` back from the running extreme is already there, else at the next one. Else it rests at the extreme it was sent at, never moved, its wave counted from that extreme, and is filled
/// by the first print strictly beyond it. `bx=4` = `bx=2`, but the refusal is the exchange's own: the best quote of the other side crosses at the arrival (`crossed`), never the last print. `bx=3` = `bx=2`, and the robot sends a cancel on seeing a new extreme: it arrives `bf` later (a fill before stands), the robot learns it `bf` after that and sends again as after a
/// rejection. `bn` above 0: a send is made at a print only, the first one with the bounce seen since the last new extreme and `bn` ms
/// passed since it (after a rejection: not before the robot knows of it). `bm` above 0: a send with a low mark is held (`Mark`,
/// `marked`), over rejections too. `bi=1` moves the arrival before the prints of its ms.
/// `pass` = `Some(after)` (`wx`): the first print that would fill the order fills nothing and is written to `passed`; the order is gone and the second is sent at a print later than that one and than the print `after`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn flight_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    pass: Option<usize>,
    passed: &mut Option<BlowOrder>,
    mut o: BlowOrder,
) -> BlowOrder {
    let sd = o.sd;
    let mut pass = pass;
    // no send at a print before this one
    let mut hold = 0usize;
    // the print of the let-go order's extreme: an order sent after it is a second one
    let mut first_ke: Option<usize> = None;
    // `hd`: when the held order leaves; a print after that time finds it sent
    let mut pending: Option<i64> = None;
    // `ma=b`: the send that waits for a calm row leaves then
    let mut held: Option<i64> = None;
    // `ma`: the send that was dropped
    let mut dropped_at: Option<i64> = None;
    let mut f = Flight {
        life: Life {
            t,
            ctx,
            cfg,
            sd,
            tick,
            anchor: i,
            clock: o.t_blow.saturating_add(cfg.life_ms),
            lag: cfg.flight_ms,
            wave_end: None,
            cut: i64::MAX,
        },
        ext: o.ref_p,
        ke: i,
        bounced: false,
        sent: None,
        resting: false,
        last: f64::NAN,
        cancel: None,
        known: None,
        read_to: 0,
    };
    // `bm`: the mark's cursor, and since when the order is held by it
    let mut mark = Mark::start(t, o.t_blow);
    let mut low_since: Option<i64> = None;
    let first = i64::from(cfg.arrival_first);
    'prints: for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        // what happened between the prints: an arrival, a cancel, a send the robot could make
        loop {
            match f.sent {
                Some(s) if !f.resting && tk > s.arrive - first => {
                    if s.arrive > f.life.end() {
                        break 'prints;
                    }
                    let rests = if cfg.bx == 4 {
                        !(ctx.crossed)(s.arrive, sd, s.price)
                    } else {
                        !beyond(s.price, f.last, sd, tick)
                    };
                    if rests {
                        f.resting = true;
                        o.old_ext = beyond(s.ext, f.ext, sd, tick);
                    } else if cfg.bx == 1 {
                        (o.t_bounce, o.t_order) = (s.at, s.arrive);
                        (o.ext, o.price, o.taker) = (s.ext, s.price, true);
                        (o.why, o.i_fill, o.t_gone) = (Gone::Filled, k, tk);
                        o.max1s = max_1s(t, p, j, f.read_to, sd);
                        return o;
                    } else {
                        o.rejected = o.rejected.saturating_add(1);
                        o.drops.push(s.dropped(s.arrive, false));
                        f.gone(
                            s.arrive
                                .saturating_add(cfg.news_ms.unwrap_or(cfg.flight_ms)),
                        );
                    }
                }
                Some(s) if f.resting && f.cancel.is_some_and(|c| tk > c) => {
                    let gone = f.cancel.unwrap_or(tk);
                    o.drops.push(s.dropped(gone, true));
                    let at = gone.saturating_add(cfg.flight_ms);
                    f.gone(at);
                }
                None if pending.is_some_and(|at| tk > at) => {
                    let at = pending.take().unwrap_or(tk);
                    if at > f.life.end().saturating_sub(cfg.flight_ms) {
                        break 'prints;
                    }
                    let last = k.checked_sub(1).and_then(|m| p.get(m)).copied();
                    f.send(at, last.unwrap_or(pk), k);
                }
                None if held.is_some_and(|at| tk > at) => {
                    let at = held.take().unwrap_or(tk);
                    if at > f.life.end() {
                        break 'prints;
                    }
                    match markgate::verdict(cfg.gate, ctx.marks, t, p, at, sd) {
                        Verdict::Send => {
                            let last = k.checked_sub(1).and_then(|m| p.get(m)).copied();
                            f.send(at, last.unwrap_or(pk), k);
                        }
                        Verdict::Until(x) => held = Some(x),
                        Verdict::Drop => {
                            dropped_at = Some(at);
                            break 'prints;
                        }
                    }
                }
                None if (cfg.wait_ms == 0 || cfg.mark > 0.0)
                    && low_since.is_none()
                    && pending.is_none()
                    && held.is_none()
                    && f.bounced
                    && k >= hold
                    && f.known.is_some_and(|x| tk > x) =>
                {
                    let at = f.known.unwrap_or(tk);
                    if at > f.life.end() {
                        break 'prints;
                    }
                    if cfg.mark > 0.0 {
                        let called = k.checked_sub(1).and_then(|m| p.get(m)).copied();
                        let low = mark.low(t, p, at, called.unwrap_or(pk), f.ext, sd, cfg.mark);
                        let t_ext = t.get(f.ke).copied().unwrap_or(at);
                        if !marked(cfg, &mut low_since, at, t_ext, low) {
                            continue;
                        }
                    }
                    match markgate::verdict(cfg.gate, ctx.marks, t, p, at, sd) {
                        Verdict::Send => {
                            let last = k.checked_sub(1).and_then(|m| p.get(m)).copied();
                            f.send(at, last.unwrap_or(pk), k);
                        }
                        Verdict::Until(x) => held = Some(x),
                        Verdict::Drop => {
                            dropped_at = Some(at);
                            break 'prints;
                        }
                    }
                }
                _ => break,
            }
        }
        if k > i && f.life.over(tk) {
            break;
        }
        if let Some(s) = f.sent {
            if tk <= s.arrive - first {
                f.last = pk;
            }
            if f.resting && beyond(s.price, pk, sd, tick) && (ctx.accept)(k, sd, s.price) {
                (o.ext, o.price) = (s.ext, s.price);
                (o.t_bounce, o.t_order, o.t_gone) = (s.at, s.arrive, tk);
                o.max1s = max_1s(t, p, j, f.read_to, sd);
                let Some(after) = pass.take() else {
                    (o.why, o.i_fill) = (Gone::Filled, k);
                    if let Some(from) = first_ke {
                        o.way_move = way(p, from, s.ke, s.ext, sd);
                    }
                    return o;
                };
                *passed = Some(BlowOrder {
                    why: Gone::Passed,
                    ..o
                });
                o.blow_move = ((s.ext - o.ref_p) / o.ref_p).abs();
                first_ke = Some(s.ke);
                // nothing of the let-go order stays in the record of the second one
                (o.t_bounce, o.t_order, o.rejected, o.old_ext, o.max1s) =
                    (0, 0, 0, false, f64::NAN);
                o.drops = Drops::default();
                (f.sent, f.resting, f.cancel, f.known, f.bounced) =
                    (None, false, None, None, false);
                // E' starts at this print, and the life of the second order with it
                (f.ext, f.ke) = (pk, k);
                f.life.restart(k);
                f.life.cut = next_blow(t, p, o.t_blow, sd, cfg).saturating_add(cfg.flight_ms);
                hold = after.max(k).saturating_add(1);
            }
        }
        if let Some(s) = f.sent {
            if cfg.bx == 3 && f.cancel.is_none() && beyond(s.ext, pk, sd, tick) {
                f.cancel = Some(tk.saturating_add(cfg.flight_ms));
            }
        }
        if beyond(f.ext, pk, sd, tick) {
            (f.ext, f.ke, f.bounced, pending) = (pk, k, false, None);
            // the wave of an order that was sent is that of the extreme it was sent for
            if k > i && f.sent.is_none() {
                f.life.restart(k);
            }
        } else if k > i {
            let back = sd * (pk / f.ext - 1.0) >= cfg.bounce
                && (!cfg.whole || whole_ms(t, p, k, f.ext, sd, tick, cfg.bounce));
            f.bounced |= back;
            let ready = if cfg.wait_ms > 0 && cfg.mark <= 0.0 {
                f.bounced && t.get(f.ke).is_some_and(|&x| tk - x >= cfg.wait_ms)
            } else {
                back
            };
            if ready
                && k >= hold
                && f.sent.is_none()
                && held.is_none()
                && f.known.is_none_or(|x| tk > x)
            {
                if cfg.mark > 0.0 {
                    let called = last_of_ms(t, p, k).unwrap_or(pk);
                    let low = mark.low(t, p, tk, called, f.ext, sd, cfg.mark);
                    let t_ext = t.get(f.ke).copied().unwrap_or(tk);
                    if !marked(cfg, &mut low_since, tk, t_ext, low) {
                        continue;
                    }
                }
                if cfg.hold_ms > 0 {
                    pending.get_or_insert(tk.saturating_add(cfg.hold_ms));
                } else {
                    match markgate::verdict(cfg.gate, ctx.marks, t, p, tk, sd) {
                        Verdict::Send => f.send(tk, pk, k.saturating_add(1)),
                        Verdict::Until(x) => held = Some(x),
                        Verdict::Drop => {
                            dropped_at = Some(tk);
                            break;
                        }
                    }
                }
            }
        }
    }
    // the tape ended inside the hold: the order still leaves
    if let Some(at) = pending.filter(|_| f.sent.is_none()) {
        if at <= f.life.end().saturating_sub(cfg.flight_ms) {
            let n = t.len().min(p.len());
            let last = n.checked_sub(1).and_then(|m| p.get(m)).copied();
            f.send(at, last.unwrap_or(f64::NAN), n);
        }
    }
    // the tape ended inside the wait for a calm row: the order still leaves
    if let Some(at) = held.filter(|_| f.sent.is_none()) {
        if at <= f.life.end() {
            let n = t.len().min(p.len());
            let last = n.checked_sub(1).and_then(|m| p.get(m)).copied();
            f.send(at, last.unwrap_or(f64::NAN), n);
        }
    }
    let end = f.life.end();
    o.t_gone = dropped_at.unwrap_or(end);
    // the way of an order of a next extreme: from the bounce's low to the extreme it was sent at
    if let Some(from) = first_ke {
        let (to, ext) = f.sent.map_or((f.ke, f.ext), |s| (s.ke, s.ext));
        o.way_move = way(p, from, to, ext, sd);
    }
    match f.sent {
        Some(s) => {
            (o.ext, o.price, o.t_bounce) = (s.ext, s.price, s.at);
            if s.arrive <= end {
                o.t_order = s.arrive;
                o.why = if end == f.life.cut {
                    Gone::NewBlow
                } else {
                    f.life.why()
                };
            }
            o.max1s = max_1s(t, p, j, f.read_to, sd);
        }
        None => (o.ext, o.price) = (f.ext, order_price(f.ext, sd, tick, cfg.off)),
    }
    o
}

/// `wx=12`: the order of the next extreme of the wave whose first order `first` filled and whose lot left by its stop at the print `after`; `None` when the replay of the wave holds no such first fill.
#[must_use]
pub fn next_order(
    t: &[i64],
    p: &[f64],
    tick: f64,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
    first: &BlowOrder,
    after: usize,
) -> Option<(Option<BlowFill>, BlowOrder)> {
    let (i, j) = (first.i_blow, first.i_ref);
    let start = BlowOrder {
        rung: BLOW_RUNG_NEXT,
        t_bounce: 0,
        t_order: 0,
        t_gone: 0,
        why: Gone::NotSent,
        price: f64::NAN,
        ext: *p.get(i)?,
        max1s: f64::NAN,
        i_fill: usize::MAX,
        taker: false,
        rejected: 0,
        old_ext: false,
        ..*first
    };
    let mut passed = None;
    let o = flight_fill(t, p, tick, i, j, cfg, ctx, Some(after), &mut passed, start);
    passed?;
    let mut o = o;
    if o.max1s.is_nan() {
        let seen = if o.t_order > 0 {
            t.partition_point(|&x| x < o.t_order)
        } else {
            t.partition_point(|&x| x <= o.t_gone)
        };
        o.max1s = max_1s(t, p, j, seen.max(i + 1), o.sd);
    }
    let fill = (o.why == Gone::Filled).then_some(BlowFill {
        i: o.i_fill,
        price: o.price,
        base: o.ext,
    });
    Some((fill, o))
}

/// The second order of a blow lot filled at print `first` at `price`: `b2` beyond it, live 100 ms later; no fill when the price is already beyond it then or no print goes through it. The order is written as `Left` (the caller knows when
/// the first lot leaves, and drops a fill after it).
#[must_use]
pub fn second_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    first: usize,
    price: f64,
    sd: f64,
    cfg: &BlowCfg,
    ctx: &BlowCtx,
) -> Option<(Option<BlowFill>, BlowOrder)> {
    let t_first = *t.get(first)?;
    let live = t_first.saturating_add(SECOND_DELAY_MS);
    let level = tick_round(price * (1.0 - sd * cfg.second), -sd, tick);
    let mut o = BlowOrder {
        sd,
        rung: BLOW_RUNG2,
        t_blow: t_first,
        t_bounce: 0,
        t_break: 0,
        t_order: 0,
        t_gone: live,
        why: Gone::NotSent,
        price: level,
        ref_p: price,
        ext: price,
        max1s: f64::NAN,
        i_fill: usize::MAX,
        parent: first,
        taker: false,
        rejected: 0,
        old_ext: false,
        i_blow: first,
        i_ref: first,
        blow_move: f64::NAN,
        way_move: f64::NAN,
        drops: Drops::default(),
        t_ref: t_first,
        t_end: 0,
    };
    let ja = t.partition_point(|&x| x < live);
    if ja
        .checked_sub(1)
        .and_then(|k| p.get(k))
        .is_some_and(|&x| beyond(level, x, sd, tick))
    {
        return Some((None, o));
    }
    (o.t_order, o.t_gone, o.why) = (live, 0, Gone::Left);
    let fill = strict_fill(t, p, ja, i64::MAX, level, sd, tick, ctx).map(|k| {
        o.i_fill = k;
        BlowFill {
            i: k,
            price: level,
            base: price,
        }
    });
    Some((fill, o))
}
