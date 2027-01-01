//! M4: the blow, its extreme and the bounce of one coin, both sides (spec 2.1 - 2.3, 3.1 - 3.2, 4.1 - 4.2, 12.1 - 12.2, 16A.8).
//!
//! - **Blow** (2): the reference is the last print at or before t - 1 000 ms (no print that old = no blow); 5 % or more against it, equal counts;
//!   one counted blow a coin and side in 60 000 ms (the next one strictly more), counted whether or not an order follows.
//! - **Extreme** (3): the furthest price from the reference print on, so it can be older than the blow.
//! - **Bounce** (4): a print after the blow's print, 2 % or more back from the extreme, equal counts. A whole millisecond is judged at once: its
//!   last print must be back from the extreme the whole ms made. A ms is over at the first print of a later ms, or 1 ms after the last print
//!   heard of it ([`Blow::deadline`]); it is judged once.
//! - **Wave** (12.1 - 12.2): colour exit on MACD 6/52/21 from the blow's print, started again by every new extreme; no bounce of a ms later than
//!   its bar's end + 4 ms. One bounce a blow (16A.8): after it the order's life belongs to `exits`.
//! - **Two waiting** (16A.8): a new counted blow does not replace a waiting one. Both wait; the older sends first, as the engine does. The
//!   second is rare and kept beside: what a print reads is as if there were one.
//!
//! The "side" of a blow is the side of the position it offers: [`Side::Long`] = the price fell.
//!
//! **The 3 - 5 % sticks** (spec «C», [`Blow::with_sticks`]): a second pair of lanes with a 3 % blow and its own 60 s of quiet, on the same ring.
//! Their bounces are read by [`Blow::sticks`] and only written down; one whose extreme reached 5 % is the main lanes' and is dropped.
//!
//! **Order of calls:** every bar of 6/52/21 that a print closes goes to [`Blow::on_bar`] before the print goes to [`Blow::on_print`].
//!
//! **The ring** holds one slot for each millisecond that had a print: the reference's ms and the ms younger than t - 1 000. Older ones leave when a
//! new ms comes, so at most 1 + 999 + 1 = 1 001 slots live; the ring has 1 024 and cannot overflow. The reference is its oldest slot, moved
//! forward only. The slots are scanned for the extreme only when a blow is counted. Nothing allocates after [`Blow::new`].

use crate::bars::Colour;
use crate::types::{BarEnd, Ns, Print, Px, Side, NS_IN_MS};

const WINDOW_MS: i64 = 1_000;
const SLOTS: usize = 1_024;
/// 2.3.
const QUIET_MS: i64 = 60_000;
/// 4.2: silence that closes a millisecond.
const SILENCE_NS: Ns = NS_IN_MS;
/// 12.1: the cancel's flight after the wave's last bar; a print exactly there still counts.
const CANCEL_MS: i64 = 4;

/// A stick that turned back: what an order is made of (spec 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounce {
    pub side: Side,
    /// The judged millisecond.
    pub sig_ms: i64,
    pub reference: Px,
    pub extreme: Px,
    /// The blow's own millisecond.
    pub blow_ms: i64,
}

/// What one call can give: the long's bounce and the short's (one price can be 2 % off both ends of a wide minute).
pub type Bounces = [Option<Bounce>; 2];

/// The prints of one millisecond.
#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    ms: i64,
    last: Px,
    low: Px,
    high: Px,
}

#[derive(Debug)]
struct Ring {
    slots: Box<[Slot]>,
    /// Running counts: the oldest slot and one past the newest.
    tail: usize,
    head: usize,
}

impl Ring {
    fn at(&self, k: usize) -> Slot {
        self.slots.get(k % SLOTS).copied().unwrap_or_default()
    }

    fn put(&mut self, k: usize, slot: Slot) {
        if let Some(s) = self.slots.get_mut(k % SLOTS) {
            *s = slot;
        }
    }

    fn newest(&self) -> Option<Slot> {
        (self.head > self.tail).then(|| self.at(self.head - 1))
    }

    /// A print of a new millisecond; the slots no later reference can be are dropped first.
    fn push(&mut self, ms: i64, px: Px) {
        while self.head - self.tail >= 2 && self.at(self.tail + 1).ms <= ms - WINDOW_MS {
            self.tail += 1;
        }
        self.put(
            self.head,
            Slot {
                ms,
                last: px,
                low: px,
                high: px,
            },
        );
        self.head += 1;
    }

    /// One more print of the newest millisecond; a print heard late (`own` false) is not its last one.
    fn add(&mut self, px: Px, own: bool) {
        if let Some(mut s) = self.newest() {
            s.low = s.low.min(px);
            s.high = s.high.max(px);
            if own {
                s.last = px;
            }
            self.put(self.head - 1, s);
        }
    }

    /// 2.1: the last print at or before `ms` - 1 000.
    fn reference(&self, ms: i64) -> Option<Px> {
        if self.head == self.tail {
            return None;
        }
        let s = self.at(self.tail);
        (s.ms <= ms - WINDOW_MS).then_some(s.last)
    }

    /// 3.1: the furthest price from the reference print on. Call only when [`Ring::reference`] gave one.
    fn extreme(&self, side: Side) -> Px {
        let mut ext = self.at(self.tail).last;
        for k in self.tail + 1..self.head {
            let s = self.at(k);
            ext = match side {
                Side::Long => ext.min(s.low),
                Side::Short => ext.max(s.high),
            };
        }
        ext
    }
}

/// A counted blow that still waits for its bounce.
#[derive(Clone, Copy, Debug)]
struct Live {
    blow_ms: i64,
    reference: Px,
    extreme: Px,
    wave: Colour,
    /// The end of the wave's last bar, once it is known.
    wave_end: Option<i64>,
    /// The newest ms with a print after the blow's print.
    after_ms: i64,
}

impl Live {
    fn wave_alive(&self, ms: i64) -> bool {
        self.wave_end.is_none_or(|end| ms <= end + CANCEL_MS)
    }

    /// 4.1 - 4.2 and 12.1 for the millisecond in `slot`.
    fn bounces(&self, side: Side, slot: Slot) -> bool {
        let back = (slot.last - self.extreme).saturating_mul(side.sign());
        self.after_ms == slot.ms
            && back.saturating_mul(50) >= self.extreme
            && self.wave_alive(slot.ms)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct OneSide {
    last_blow: Option<i64>,
    live: Option<Live>,
}

/// A new counted blow where one waits already: it goes behind, unless the first one's wave is over.
#[cold]
#[inline(never)]
fn wait(
    one: &mut OneSide,
    spare: &mut [Option<Live>; 4],
    seconds: &mut u8,
    lane: usize,
    new: Live,
    ms: i64,
) {
    let Some(spare) = spare.get_mut(lane) else {
        return;
    };
    if one.live.is_none_or(|l| !l.wave_alive(ms)) {
        one.live = spare.take().filter(|l| l.wave_alive(ms));
    }
    if one.live.is_none() {
        one.live = Some(new);
    } else {
        *spare = Some(new);
    }
    let bit = 1_u8 << lane;
    *seconds = (*seconds & !bit) | if spare.is_some() { bit } else { 0 };
}

/// Each lane's position side and the blow's size, per cent: the two main lanes, then the two of the sticks.
const LANES: [(Side, i64); 4] = [
    (Side::Long, 5),
    (Side::Short, 5),
    (Side::Long, 3),
    (Side::Short, 3),
];

/// One coin's blows.
#[derive(Debug)]
pub struct Blow {
    ring: Ring,
    sides: [OneSide; 4],
    /// The second waiting blow of each lane, behind `sides`' one; boxed once at the start.
    spare: Box<[Option<Live>; 4]>,
    /// The lanes whose `spare` holds one, a bit each.
    seconds: u8,
    /// 2, or 4 with the sticks.
    lanes: usize,
    sticks: Bounces,
    /// The two last bars of 6/52/21, the older first: what a new wave is seeded with.
    recent: [BarEnd; 2],
    /// When the last print was heard.
    last_at: Ns,
    /// The newest millisecond has been judged.
    judged: bool,
}

impl Default for Blow {
    fn default() -> Self {
        Self::new()
    }
}

fn wave_from(side: Side, ms: i64, recent: &[BarEnd; 2]) -> Colour {
    let mut wave = Colour::new(side, ms);
    for bar in recent {
        wave.on_bar(bar);
    }
    wave
}

impl Blow {
    pub fn new() -> Self {
        let none = BarEnd {
            end_ms: i64::MIN,
            hist: None,
        };
        Blow {
            ring: Ring {
                slots: vec![Slot::default(); SLOTS].into_boxed_slice(),
                tail: 0,
                head: 0,
            },
            sides: [OneSide::default(); 4],
            spare: Box::default(),
            seconds: 0,
            lanes: 2,
            sticks: [None; 2],
            recent: [none; 2],
            last_at: 0,
            judged: true,
        }
    }

    /// With the 3 - 5 % lanes of the record.
    pub fn with_sticks() -> Self {
        Blow {
            lanes: 4,
            ..Self::new()
        }
    }

    /// Forgets everything (the warm-up starts again), without allocating.
    pub fn reset(&mut self) {
        self.ring.tail = 0;
        self.ring.head = 0;
        self.sides = [OneSide::default(); 4];
        *self.spare = [None; 4];
        self.seconds = 0;
        self.sticks = [None; 2];
        let none = BarEnd {
            end_ms: i64::MIN,
            hist: None,
        };
        self.recent = [none; 2];
        self.judged = true;
    }

    /// The sticks that turned back in the last [`Blow::on_print`] or [`Blow::on_clock`].
    pub fn sticks(&self) -> Bounces {
        self.sticks
    }

    /// The newest print is `percent` % or more from the reference of its millisecond (2.1 - 2.2): the side of the position the
    /// move offers, the reference, the furthest print from it on, and that print. Reads only.
    pub fn moved(&self, percent: i64) -> Option<(Side, Px, Px, Px)> {
        let newest = self.ring.newest()?;
        let reference = self.ring.reference(newest.ms)?;
        [Side::Long, Side::Short].into_iter().find_map(|side| {
            let moved = (reference - newest.last).saturating_mul(side.sign());
            (moved.saturating_mul(100) >= reference.saturating_mul(percent))
                .then(|| (side, reference, self.ring.extreme(side), newest.last))
        })
    }

    /// One print, heard at `at`. A bounce it gives belongs to the millisecond **before** this print.
    pub fn on_print(&mut self, print: &Print, at: Ns) -> Bounces {
        let newest = self.ring.newest().map(|s| s.ms);
        // a print of an older ms heard late counts in the newest one
        let t = newest.map_or(print.t_ms, |n| n.max(print.t_ms));
        let own = print.t_ms == t;
        let later = newest.is_none_or(|n| t > n);
        let mut out = [None; 2];
        self.sticks = [None; 2];
        if !self.judged && (later || at - self.last_at >= SILENCE_NS) {
            out = self.judge();
        }
        if later {
            self.ring.push(t, print.px);
            self.judged = false;
        } else {
            self.ring.add(print.px, own);
        }
        self.last_at = at;

        let reference = self.ring.reference(t);
        if self.seconds != 0 {
            self.print_spare(print.px, t, own);
        }
        for (lane, ((side, percent), one)) in LANES
            .into_iter()
            .zip(self.sides.iter_mut())
            .take(self.lanes)
            .enumerate()
        {
            if let Some(live) = one.live.as_mut() {
                // 3.2; 12.2: a new extreme starts the wave again, if it has not ended before
                if side.worse(print.px, live.extreme) {
                    live.extreme = print.px;
                    if live.wave_alive(t) {
                        live.wave = wave_from(side, t, &self.recent);
                        live.wave_end = None;
                    }
                }
                if own {
                    live.after_ms = t;
                }
            }
            let Some(reference) = reference else {
                continue;
            };
            // 2.2: (reference - px) / reference >= the lane's per cent against the position's side
            let moved = (reference - print.px).saturating_mul(side.sign());
            if moved.saturating_mul(100) < reference.saturating_mul(percent)
                || one.last_blow.is_some_and(|last| t - last <= QUIET_MS)
            {
                continue;
            }
            one.last_blow = Some(t);
            let new = Live {
                blow_ms: t,
                reference,
                extreme: self.ring.extreme(side),
                wave: wave_from(side, t, &self.recent),
                wave_end: None,
                after_ms: i64::MIN,
            };
            if one.live.is_some_and(|l| l.wave_alive(t)) || self.seconds != 0 {
                wait(one, &mut self.spare, &mut self.seconds, lane, new, t);
            } else {
                one.live = Some(new);
            }
        }
        out
    }

    /// The second blows see the print too.
    #[cold]
    #[inline(never)]
    fn print_spare(&mut self, px: Px, t: i64, own: bool) {
        for ((side, _), live) in LANES.into_iter().zip(self.spare.iter_mut()) {
            let Some(live) = live else {
                continue;
            };
            if side.worse(px, live.extreme) {
                live.extreme = px;
                if live.wave_alive(t) {
                    live.wave = wave_from(side, t, &self.recent);
                    live.wave_end = None;
                }
            }
            if own {
                live.after_ms = t;
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn spare_bounces(&self, slot: Slot) -> bool {
        LANES
            .into_iter()
            .zip(self.spare.iter())
            .any(|((side, _), live)| live.is_some_and(|l| l.bounces(side, slot)))
    }

    #[cold]
    #[inline(never)]
    fn bar_spare(&mut self, bar: &BarEnd) {
        for live in self.spare.iter_mut().flatten() {
            if live.wave_end.is_none() && live.wave.on_bar(bar) {
                live.wave_end = Some(bar.end_ms);
            }
        }
    }

    /// Before the judging of a millisecond: a second blow that would send with the first is dropped (a second lot is refused, 7.2), one
    /// that would send alone takes the first place.
    #[cold]
    #[inline(never)]
    fn before_two(&mut self, slot: Slot) {
        for (((side, _), one), spare) in LANES
            .into_iter()
            .zip(self.sides.iter_mut())
            .zip(self.spare.iter_mut())
        {
            if !spare.is_some_and(|l| l.bounces(side, slot)) {
                continue;
            }
            if one.live.is_some_and(|l| l.bounces(side, slot)) {
                *spare = None;
            } else if one.live.is_some_and(|l| l.wave_alive(slot.ms)) {
                std::mem::swap(&mut one.live, spare);
            } else {
                one.live = spare.take();
            }
        }
        self.count_seconds();
    }

    /// After it: where the first has sent, the second takes its place.
    #[cold]
    #[inline(never)]
    fn after_two(&mut self) {
        for (one, spare) in self.sides.iter_mut().zip(self.spare.iter_mut()) {
            if one.live.is_none() {
                one.live = spare.take();
            }
        }
        self.count_seconds();
    }

    fn count_seconds(&mut self) {
        self.seconds = (0..)
            .zip(self.spare.iter())
            .filter(|(_, s)| s.is_some())
            .fold(0, |bits, (lane, _)| bits | (1_u8 << lane));
    }

    /// Time alone: the newest millisecond is judged if 1 ms has passed since its last print.
    pub fn on_clock(&mut self, at: Ns) -> Bounces {
        self.sticks = [None; 2];
        if self.judged || at - self.last_at < SILENCE_NS {
            return [None; 2];
        }
        self.judge()
    }

    /// When silence would make a bounce; `None` while nothing would come of it.
    pub fn deadline(&self) -> Option<Ns> {
        if self.judged {
            return None;
        }
        let slot = self.ring.newest()?;
        let first = LANES
            .into_iter()
            .zip(self.sides.iter())
            .take(self.lanes)
            .any(|((side, _), one)| one.live.is_some_and(|l| l.bounces(side, slot)));
        (first || (self.seconds != 0 && self.spare_bounces(slot)))
            .then(|| self.last_at + SILENCE_NS)
    }

    /// One closed bar of MACD 6/52/21.
    pub fn on_bar(&mut self, bar: &BarEnd) {
        if self.seconds != 0 {
            self.bar_spare(bar);
        }
        let [_, last] = self.recent;
        self.recent = [last, *bar];
        for one in &mut self.sides {
            if let Some(live) = one.live.as_mut() {
                if live.wave_end.is_none() && live.wave.on_bar(bar) {
                    live.wave_end = Some(bar.end_ms);
                }
            }
        }
    }

    fn judge(&mut self) -> Bounces {
        self.judged = true;
        let mut out = [None; 2];
        let Some(slot) = self.ring.newest() else {
            return out;
        };
        if self.seconds != 0 {
            self.before_two(slot);
        }
        let lanes = LANES.into_iter().zip(self.sides.iter_mut());
        for (lane, ((side, _), one)) in lanes.take(self.lanes).enumerate() {
            let Some(live) = one.live.filter(|l| l.bounces(side, slot)) else {
                continue;
            };
            one.live = None;
            let bounce = Bounce {
                side,
                sig_ms: slot.ms,
                reference: live.reference,
                extreme: live.extreme,
                blow_ms: live.blow_ms,
            };
            let made = if lane < 2 {
                out.get_mut(lane)
            } else if (live.extreme - live.reference)
                .saturating_abs()
                .saturating_mul(20)
                < live.reference
            {
                self.sticks.get_mut(lane - 2)
            } else {
                None
            };
            if let Some(made) = made {
                *made = Some(bounce);
            }
        }
        if self.seconds != 0 {
            self.after_two();
        }
        out
    }
}

#[cfg(test)]
mod tests;
