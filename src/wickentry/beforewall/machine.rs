//! The order of H-537 over one coin's tape and mark rows. Armed by the first print 1 % off the last print at least 1 s old; priced from the last mark row known (its stamp + 95 ms), sent at the print and
//! there 4 ms later; moved with every new row, 4 ms later; refused when the price is there at its arrival (a move refused leaves the order where it rests); filled only by a print beyond its price; taken
//! away 4 ms after the close of the MACD 6/52/21 wave of the arming print. One order a coin, side and variant; a filled side stays busy until its lot's stop is touched or the live exit fires.

use super::{split, PLACES};
use crate::wickentry::newhighs::wall_stream::Marks;
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};

/// A mark row is known this long after its stamp.
pub const KNOWN_MS: i64 = 95;
/// A row older than this prices no order.
pub const STALE_MS: i64 = 3_000;
/// Every message of ours takes this long to arrive.
pub const FLIGHT_MS: i64 = 4;
pub const ARM_MOVE: f64 = 0.01;
pub const ARM_BACK_MS: i64 = 1_000;
/// The stop stands this far behind the wall of the moment of the fill.
pub const STOP_BEHIND: f64 = 0.005;
/// A lot with neither a stop nor an exit on the tape frees its side after this.
const NO_EXIT_MS: i64 = 3_600_000;
/// +1 = a fall, we buy at the lower wall; -1 = a rise, we sell at the upper one.
pub const SIDES: [i8; 2] = [1, -1];

/// What the tape says about the future of an order or a lot opened at print `k` of the slice: the close of the bar the wave (the exit) fires at, `i64::MAX` = not on this slice.
pub trait Ends {
    fn wave(&mut self, k: usize, sd: i8) -> i64;
    fn exit(&mut self, k: usize, sd: i8) -> i64;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    #[default]
    Resting,
    Filled,
    Refused,
    Wave,
}

/// One order; prices and marks in 1e8 units, 0 = none.
#[derive(Clone, Copy, Debug, Default)]
pub struct Order {
    pub variant: usize,
    pub sd: i8,
    pub arm_t: i64,
    pub end_t: i64,
    pub end: End,
    /// the price it rests at (or was refused at)
    pub price: i64,
    /// a mark row priced it
    pub priced: bool,
    pub moves: u32,
    pub moves_refused: u32,
    pub at_price: bool,
    /// the first print at the price
    pub at_t: i64,
    /// the mark of the row that priced it at the arming
    pub arm_mark: i64,
    /// at the fill: the mark row known, its stamp, the wall it draws, the print, the stop, and when the lot is over
    pub fill_mark: i64,
    pub stamp: i64,
    pub wall: i64,
    pub fill_px: i64,
    pub stop: i64,
    pub out_t: i64,
    /// the price step the order was armed with, when the machine was given steps; 0 = the slice's
    pub step: i64,
}

#[derive(Clone, Copy, Debug)]
struct Pending {
    at: i64,
    price: i64,
}

#[derive(Clone, Copy, Debug)]
struct Live {
    o: Order,
    bound: f64,
    /// the first mark row not read yet
    next: usize,
    cancel_at: i64,
    pending: Option<Pending>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    live: Option<Live>,
    busy_until: i64,
}

/// The order's price and the wall of a mark row: the price stands `place` before the wall, rounded away from it to the tick.
pub fn price_of(mark: i64, bound: f64, place: f64, sd: i8, tick: i64) -> (i64, i64) {
    let s = f64::from(sd);
    let wall = f64_from_i64(mark) * (1.0 - s * bound);
    let steps = wall * (1.0 + s * place) / f64_from_i64(tick.max(1));
    let steps = if sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    (
        i64_from_f64(steps) * tick.max(1),
        i64_from_f64(wall.round()),
    )
}

/// The price is there: the last print is at the order's price or beyond it.
fn there(sd: i8, price: i64, last: i64) -> bool {
    i64::from(sd) * (price - last) >= 0
}

/// A slice of the tape: `t` ms, `p` price in 1e8 units.
#[derive(Clone, Copy)]
pub struct Tape<'a> {
    pub t: &'a [i64],
    pub p: &'a [i64],
    pub tick: i64,
}

/// A message of ours: (decided at, kind, variant); kind 0 = send, 1 = move, 2 = cancel.
pub type Msg = (i64, u8, u8);
pub const SEND: u8 = 0;
pub const MOVE: u8 = 1;
pub const CANCEL: u8 = 2;

/// How late we know the mark and how long our message flies, and the messages when they are wanted.
pub struct Wire {
    pub known: i64,
    pub flight: i64,
    pub log: Option<Vec<Msg>>,
}

impl Wire {
    fn note(&mut self, at: i64, kind: u8, variant: usize) {
        if let Some(log) = self.log.as_mut() {
            log.push((at, kind, u8::try_from(variant).unwrap_or(u8::MAX)));
        }
    }
}

pub struct Machine<'m> {
    marks: &'m Marks,
    pub wire: Wire,
    /// arm only when the arming print is within this share of the wall; `None` = wherever it is
    within: Option<f64>,
    /// by variant: the bound its wall is drawn with on this coin; `None` = not on this coin
    bounds: Vec<Option<f64>>,
    slots: Vec<[Slot; 2]>,
    active: Vec<(usize, usize)>,
    /// was the last print 1 % off, by side
    cond: [bool; 2],
    /// by print of the slice: the price step known before it; empty = the slice's `tick` for every order
    pub steps: Vec<i64>,
    /// orders that ended
    pub done: Vec<Order>,
    /// arming prints, by side (whether or not a slot was free)
    pub signals: [u64; 2],
}

impl<'m> Machine<'m> {
    pub fn new(marks: &'m Marks, bounds: Vec<Option<f64>>) -> Machine<'m> {
        let slots = vec![[Slot::default(); 2]; bounds.len()];
        Machine {
            marks,
            wire: Wire {
                known: KNOWN_MS,
                flight: FLIGHT_MS,
                log: None,
            },
            within: None,
            bounds,
            slots,
            active: Vec::new(),
            cond: [false; 2],
            steps: Vec::new(),
            done: Vec::new(),
            signals: [0; 2],
        }
    }

    /// A mark row known `known` ms after its stamp and messages of ours `flight` ms on the way (step 0 of H-537: 95 and 4).
    pub fn timed(mut self, known: i64, flight: i64) -> Machine<'m> {
        self.wire.known = known;
        self.wire.flight = flight;
        self
    }

    /// Arm only when the arming print stands within `share` of the wall of the row known then.
    pub fn armed_within(mut self, share: Option<f64>) -> Machine<'m> {
        self.within = share;
        self
    }

    /// Keep every message.
    pub fn logged(mut self) -> Machine<'m> {
        self.wire.log = Some(Vec::new());
        self
    }

    /// Is the print `px` of side index `s` within `share` of the wall of the fresh row known at `now`?
    fn near_wall(&self, s: usize, px: i64, now: i64, share: f64) -> bool {
        let (Some(&sd), Some(bound)) = (SIDES.get(s), self.bounds.iter().flatten().next()) else {
            return false;
        };
        let Some(mark) = self.fresh_mark(now) else {
            return false;
        };
        let wall = f64_from_i64(mark) * (1.0 - f64::from(sd) * bound);
        f64::from(sd) * (f64_from_i64(px) - wall) / wall <= share
    }

    /// The mark of the last row known at `now`, unless it is stale.
    fn fresh_mark(&self, now: i64) -> Option<i64> {
        let known = self
            .marks
            .t
            .partition_point(|&x| x + self.wire.known <= now);
        let k = known.checked_sub(1)?;
        let (&stamp, &mark) = (self.marks.t.get(k)?, self.marks.mark.get(k)?);
        (now - stamp <= STALE_MS + self.wire.known && mark > 0).then_some(mark)
    }

    /// The prints of `[from, till)` of the slice; the slice holds history before `from` and the future after `till`.
    pub fn run(&mut self, tape: Tape<'_>, from: i64, till: i64, ends: &mut impl Ends) {
        let start = tape.t.partition_point(|&x| x < from);
        let mut j = tape
            .t
            .partition_point(|&x| x <= from - ARM_BACK_MS)
            .saturating_sub(1);
        for i in start..tape.t.len() {
            let (Some(&now), Some(&px)) = (tape.t.get(i), tape.p.get(i)) else {
                break;
            };
            if now >= till {
                break;
            }
            let last = i
                .checked_sub(1)
                .and_then(|k| tape.p.get(k))
                .copied()
                .unwrap_or(px);
            if !self.active.is_empty() {
                self.serve(tape, i, now, px, last, ends);
            }
            while tape.t.get(j + 1).is_some_and(|&x| x <= now - ARM_BACK_MS) {
                j += 1;
            }
            let mv = tape
                .t
                .get(j)
                .filter(|&&x| x <= now - ARM_BACK_MS)
                .and_then(|_| tape.p.get(j))
                .filter(|&&r| r > 0)
                .map_or(0.0, |&r| f64_from_i64(px) / f64_from_i64(r) - 1.0);
            // a rise arms the sell (side 1), a fall the buy (side 0)
            let mut cond = [mv <= -ARM_MOVE + 1e-12, mv >= ARM_MOVE - 1e-12];
            if let Some(share) = self.within {
                for (s, is) in cond.iter_mut().enumerate() {
                    *is = *is && self.near_wall(s, px, now, share);
                }
            }
            for (s, (&is, was)) in cond.iter().zip(self.cond).enumerate() {
                if is && !was {
                    if let Some(n) = self.signals.get_mut(s) {
                        *n += 1;
                    }
                    self.arm(s, i, now, ends);
                }
            }
            self.cond = cond;
        }
        // what rests past the slice's day is carried: its time runs on to `till`
        self.serve_till(tape, till);
    }

    /// The end of the data: what still rests is written as resting until `at`.
    pub fn finish(&mut self, at: i64) {
        for (v, s) in std::mem::take(&mut self.active) {
            if let Some(mut live) = self
                .slots
                .get_mut(v)
                .and_then(|x| x.get_mut(s))
                .and_then(|x| x.live.take())
            {
                live.o.end_t = at;
                self.done.push(live.o);
            }
        }
    }

    fn arm(&mut self, s: usize, i: usize, now: i64, ends: &mut impl Ends) {
        let Some(&sd) = SIDES.get(s) else { return };
        let known = self
            .marks
            .t
            .partition_point(|&x| x + self.wire.known <= now);
        let row = self.fresh_mark(now);
        let step = self.steps.get(i).copied().unwrap_or(0);
        let flight = self.wire.flight;
        let mut wave = None;
        for (v, bound) in self.bounds.iter().enumerate() {
            let Some(bound) = *bound else { continue };
            let Some(slot) = self.slots.get_mut(v).and_then(|x| x.get_mut(s)) else {
                continue;
            };
            if slot.live.is_some() || slot.busy_until > now {
                continue;
            }
            let cancel_at = wave
                .get_or_insert_with(|| ends.wave(i, sd))
                .saturating_add(flight);
            slot.live = Some(Live {
                o: Order {
                    variant: v,
                    sd,
                    arm_t: now,
                    arm_mark: row.unwrap_or(0),
                    step,
                    ..Order::default()
                },
                bound,
                next: known,
                cancel_at,
                pending: None,
            });
            self.active.push((v, s));
        }
    }

    /// The order's messages up to `upto`, the price of the send first when a row was known at the arming; `true` = it is gone.
    fn advance(
        marks: &Marks,
        wire: &mut Wire,
        live: &mut Live,
        tick: i64,
        upto: i64,
        last: i64,
    ) -> bool {
        let (_, q) = split(live.o.variant);
        let tick = if live.o.step > 0 { live.o.step } else { tick };
        let place = PLACES.get(q).copied().unwrap_or(0.0);
        // the send itself: priced by the row of the arming, when there is one
        if !live.o.priced && live.pending.is_none() && live.o.arm_mark > 0 {
            let (price, _) = price_of(live.o.arm_mark, live.bound, place, live.o.sd, tick);
            live.pending = Some(Pending {
                at: live.o.arm_t + wire.flight,
                price,
            });
            live.o.priced = true;
            wire.note(live.o.arm_t, SEND, live.o.variant);
        }
        loop {
            let row_at = marks.t.get(live.next).map_or(i64::MAX, |&x| x + wire.known);
            let arrives = live.pending.map_or(i64::MAX, |x| x.at);
            let first = row_at.min(arrives);
            if live.cancel_at <= first && live.cancel_at < upto {
                live.o.end = End::Wave;
                live.o.end_t = live.cancel_at;
                if live.o.priced {
                    wire.note(live.cancel_at - wire.flight, CANCEL, live.o.variant);
                }
                return true;
            }
            if first >= upto {
                return false;
            }
            if arrives <= row_at {
                let Some(msg) = live.pending.take() else {
                    return false;
                };
                if there(live.o.sd, msg.price, last) {
                    if live.o.price == 0 {
                        live.o.price = msg.price;
                        live.o.end = End::Refused;
                        live.o.end_t = msg.at;
                        return true;
                    }
                    live.o.moves_refused += 1;
                } else {
                    live.o.moves += u32::from(live.o.price != 0);
                    live.o.price = msg.price;
                }
            } else {
                let mark = marks.mark.get(live.next).copied().unwrap_or(0);
                live.next += 1;
                if mark <= 0 {
                    continue;
                }
                let (price, _) = price_of(mark, live.bound, place, live.o.sd, tick);
                let meant = live.pending.map_or(live.o.price, |x| x.price);
                if price != meant {
                    // a message not arrived yet is overtaken: the newer price is the one that arrives
                    live.pending = Some(Pending {
                        at: row_at + wire.flight,
                        price,
                    });
                    let kind = if live.o.priced { MOVE } else { SEND };
                    wire.note(row_at, kind, live.o.variant);
                    live.o.priced = true;
                }
            }
        }
    }

    fn serve(
        &mut self,
        tape: Tape<'_>,
        i: usize,
        now: i64,
        px: i64,
        last: i64,
        ends: &mut impl Ends,
    ) {
        let mut k = 0;
        while let Some(&(v, s)) = self.active.get(k) {
            let Some(slot) = self.slots.get_mut(v).and_then(|x| x.get_mut(s)) else {
                self.active.swap_remove(k);
                continue;
            };
            let Some(live) = slot.live.as_mut() else {
                self.active.swap_remove(k);
                continue;
            };
            let mut gone = Self::advance(self.marks, &mut self.wire, live, tape.tick, now, last);
            if !gone && live.o.price != 0 {
                let past = i64::from(live.o.sd) * (live.o.price - px);
                if past > 0 {
                    gone = true;
                    Self::fill(self.marks, self.wire.known, live, tape, i, now, ends);
                    slot.busy_until = live.o.out_t.saturating_add(self.wire.flight);
                } else if past == 0 {
                    if !live.o.at_price {
                        live.o.at_t = now;
                    }
                    live.o.at_price = true;
                }
            }
            if gone {
                if let Some(live) = slot.live.take() {
                    self.done.push(live.o);
                }
                self.active.swap_remove(k);
            } else {
                k += 1;
            }
        }
    }

    /// The messages and the waves that fall between the last print and `till`.
    fn serve_till(&mut self, tape: Tape<'_>, till: i64) {
        let n = tape.t.partition_point(|&x| x < till);
        let Some(&last) = n.checked_sub(1).and_then(|k| tape.p.get(k)) else {
            return;
        };
        let mut k = 0;
        while let Some(&(v, s)) = self.active.get(k) {
            let gone = self
                .slots
                .get_mut(v)
                .and_then(|x| x.get_mut(s))
                .and_then(|slot| {
                    let live = slot.live.as_mut()?;
                    Self::advance(self.marks, &mut self.wire, live, tape.tick, till, last)
                        .then(|| slot.live.take())
                        .flatten()
                });
            if let Some(live) = gone {
                self.done.push(live.o);
                self.active.swap_remove(k);
            } else {
                k += 1;
            }
        }
    }

    fn fill(
        marks: &Marks,
        known: i64,
        live: &mut Live,
        tape: Tape<'_>,
        i: usize,
        now: i64,
        ends: &mut impl Ends,
    ) {
        let o = &mut live.o;
        o.end = End::Filled;
        o.end_t = now;
        o.fill_px = tape.p.get(i).copied().unwrap_or(0);
        let row = marks.t.partition_point(|&x| x + known <= now);
        if let Some(k) = row.checked_sub(1) {
            o.stamp = marks.t.get(k).copied().unwrap_or(0);
            o.fill_mark = marks.mark.get(k).copied().unwrap_or(0);
        }
        let s = f64::from(o.sd);
        let wall = f64_from_i64(o.fill_mark) * (1.0 - s * live.bound);
        o.wall = i64_from_f64(wall.round());
        o.stop = i64_from_f64((wall * (1.0 - s * STOP_BEHIND)).round());
        let exit = ends.exit(i, o.sd);
        let stopped = tape
            .t
            .iter()
            .zip(tape.p)
            .skip(i + 1)
            .take_while(|(&t, _)| t < exit)
            .find(|(_, &p)| i64::from(o.sd) * (o.stop - p) >= 0)
            .map_or(i64::MAX, |(&t, _)| t);
        let out = exit.min(stopped);
        o.out_t = if out == i64::MAX {
            now + NO_EXIT_MS
        } else {
            out
        };
    }
}
