//! What rests on the exchange for a dead bot, held by **one loop**: what must stand beside what the exchange's answers and lists say
//! stands. Each turn it sends the one request that makes the most urgent difference go.
//!
//! - **The stop**, for a dead machine: a `STOP_MARKET` of the whole side, [`STOP_BPS`] beyond the first fill of **the lot** that
//!   holds the side, by the last price. A lot that opens where another closed gets its own level: the old stop is cancelled, the new
//!   one placed. A side that is flat has none. The core does not know it; a fill by it reaches the core as a changed position. On
//!   unless switched off ([`crate::Hands::resting_stop`]).
//! - **The countdown**, for a dead bot's entry: `countdownCancelAll` of each coin with a resting entry of ours, set again every
//!   [`BEAT_NS`] while anything of ours rests on the coin and switched off once nothing has for that long. Set again by nobody, it
//!   cancels the coin's orders [`COUNTDOWN_MS`] later, **the resting stops with them** (seen on the exchange on 1 January 2027): over
//!   a side held it runs only while an entry rests and is switched off at once after.
//!
//! A list that lacks a lot's stop replaces nothing: the exchange's list may be old. The stop is sent again under its own number:
//! taken = it was not there, which is told; not there twice = its coin is shut until a list names it. `-4116` = it stands, or it
//! is gone and the number is spent: a new number goes at once, and `-4130` to it = the stop stands under the old one.
//!
//! A difference older than [`DIFFER_NS`] is one alarm, said again each minute; while it lives no new entry goes for its coin, and
//! after [`ALL_NS`] for any coin. The requests go unsigned to the maker's lane of their own and are stamped when they are sent.
//!
//! Never on the hot path: they are looked at once the core has heard all that was told and its acts are on their way.

use std::time::Instant;

use alpha_bot::types::{Coin, Kind, Ns, Px, Side, E8, NS_IN_MS};
use alpha_bot_wire::{recover, ClientId, Writer};

use crate::lane;
use crate::ledger::HELD;
use crate::link::{Maker, Text, Want};
use crate::pulse::Pulse;
use crate::{Desk, Tick, Told, Trouble};

/// The resting stop's distance from the first fill, in basis points, unless set otherwise: 10 %.
pub const STOP_BPS: u32 = 1_000;
/// What the exchange counts down from.
pub const COUNTDOWN_MS: u64 = 120_000;
/// Between two settings of one coin's countdown.
pub const BEAT_NS: Ns = 30_000 * NS_IN_MS;
/// A difference this old is told and closes its coin to entries; this old, every coin.
pub const DIFFER_NS: Ns = 2_000 * NS_IN_MS;
pub const ALL_NS: Ns = 10_000 * NS_IN_MS;
/// An alarm that goes on is said again this often.
const TELL_NS: Ns = 60_000 * NS_IN_MS;
/// The exchange's weight of one setting of a countdown.
const COUNTDOWN_WEIGHT: u32 = 10;
/// Between two tries, after a level the price is already past, and after a refusal that will likely come again.
const AGAIN_NS: Ns = 1_000 * NS_IN_MS;
const PAST_NS: Ns = 5_000 * NS_IN_MS;
const REFUSED_NS: Ns = 10_000 * NS_IN_MS;
/// «Only with open positions»: the exchange's stops have not heard of the fill yet, though its stream has told it to us.
/// Asked again after this, then after twice as long each time, no slower than any refusal.
const NO_POSITION: i32 = -4509;
const EARLY_NS: Ns = 20 * NS_IN_MS;
/// Another stop of the side stands, says the exchange: the coin's are cancelled for it no more often than this.
const CLEAR_NS: Ns = 60_000 * NS_IN_MS;
/// The list of stops that would name it is waited for this long.
const LOOK_FOR_NS: Ns = 5_000 * NS_IN_MS;
/// So long after a stop was taken the coin's list is asked whether it stands.
const CHECK_NS: Ns = 1_000 * NS_IN_MS;
/// So many cancels of one stop refused in a row, and the list is asked whether it is there at all.
const REFUSALS: u8 = 3;
/// A pause no longer than this is the exchange's own trouble, not a word against the address: the stops go on, one this often.
pub(crate) const SHORT_NS: Ns = 1_000 * NS_IN_MS;
const STOP_PACE_NS: Ns = 200 * NS_IN_MS;
/// A request with no answer for this long is taken as lost.
const LOST_NS: Ns = 10_000 * NS_IN_MS;
/// While a stop stands the exchange's own list of them is read this often: one may be gone with nothing said.
const AUDIT_NS: Ns = 60_000 * NS_IN_MS;
/// The round of that read carries the time it was asked at, above every time of the account's rounds: an answer given up long
/// ago is not read as the answer to the next question.
const ASKED_STOPS: Ns = Ns::MAX / 2;

pub(crate) fn round_of(asked: Ns) -> Ns {
    ASKED_STOPS.saturating_add(asked)
}

pub(crate) fn is_stops(round: Ns) -> bool {
    round >= ASKED_STOPS
}
/// A request's key: a countdown's carries its coin and this bit, a stop's is its number; [`TIME`] asks the exchange's time.
const COUNTDOWN: u32 = 1 << 31;
pub(crate) const TIME: u32 = 1 << 30;
const NEVER: Ns = Ns::MIN / 2;
/// With nothing changed what must rest is looked at this often: its times are of seconds.
const LOOK_NS: Ns = 10 * NS_IN_MS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// Sent, not answered.
    Placing,
    Stands,
    /// The cancel is sent, or waits to be sent again.
    Cancelling,
    /// No answer: it may stand.
    Unknown,
}

#[derive(Clone, Copy, Debug)]
struct Stop {
    id: ClientId,
    /// The lot it was made for.
    lot: u32,
    state: State,
    /// In the air: taken as lost after this; else nothing is sent before this; standing: since when a list may judge it.
    at: Ns,
    /// A list did not name it: sent again under its own number to learn whether it stands.
    missed: bool,
    /// The exchange answers that it has had the number: sent under a new one next.
    fresh: bool,
    /// While the new number is in the air, the one it was.
    replaces: Option<ClientId>,
    /// A new number was refused for another close-all of the side: ours, under the old one, unless a list denies it again.
    refused: bool,
    /// When the exchange last took it, and whether a list has named it since: the log's measure of how old the lists are.
    taken: Ns,
    named: bool,
}

/// One coin and side that has coins, or a stop.
#[derive(Clone, Copy, Debug)]
struct Held {
    coin: Coin,
    side: Side,
    /// Has coins, as this turn counted them.
    has: bool,
    /// Counts the lots that have held this side.
    lot: u32,
    /// The lot's first fill; 0 = not heard, the price of the coins held is taken.
    fill: Px,
    stop: Option<Stop>,
    /// No new stop before this.
    again: Ns,
    /// Since when: the exchange has a stop of the side that is not known to us. Its list is asked; one of ours is taken up,
    /// else both sides' are cancelled by the coin.
    conflict: Option<Ns>,
    /// A list asked since has been read and does not name it.
    unnamed: bool,
    /// When the coin was last cancelled for it.
    cleared: Ns,
    /// The stop last sent: its number and the lot it was made for.
    made: Option<(u32, u32)>,
    /// When a stop of the side was last known to be gone: a list asked before says nothing of it.
    gone: Ns,
    /// The last placing was refused for its stamp.
    late: bool,
    /// Placings in a row that came before the exchange's stops had heard of the fill.
    early: u8,
    /// Cancels refused in a row.
    refusals: u8,
    /// Shown by the list being read.
    listed: bool,
    /// A stop was taken and no list has been read since: the coin's is asked from this time.
    check: Option<Ns>,
    /// The lot's stop was once taken and then found not to be there; twice: no list is believed until one names it.
    vanished: bool,
    doubted: bool,
    off: Option<Ns>,
    told: Ns,
}

#[derive(Clone, Copy, Debug)]
struct Count {
    coin: Coin,
    /// Something of ours rests on the coin, as this turn counted.
    rests: bool,
    /// Nothing has, since.
    idle: Option<Ns>,
    /// When the setting that stands was sent.
    armed: Option<Ns>,
    /// In the air: when, and whether it switches on.
    sent: Option<(Ns, bool)>,
    again: Ns,
    /// Settings refused in a row.
    fails: u8,
    off: Option<Ns>,
    told: Ns,
}

#[derive(Clone, Copy, Debug)]
enum Job {
    /// Ask the exchange's list of the stops, for side `i`.
    Look(usize),
    /// Cancel every conditional order of the coin of side `i`.
    All(usize),
    Cancel(usize),
    Place(usize),
    Set(usize, bool),
}

/// What must rest and what does. Of fixed size.
pub(crate) struct Resting {
    /// The distance of the stop, bps; `None` = none is placed.
    pub(crate) bps: Option<u32>,
    /// On the heap: the hands are moved by value onto the first thread's stack.
    held: Box<[Option<Held>]>,
    counts: Box<[Option<Count>]>,
    /// The stops' numbers of this run.
    n: u32,
    /// The last setting of a countdown that was one of a row of them.
    renewed: Ns,
    /// When the list of stops was last asked.
    audit: Ns,
    /// A list is on its way, asked at this time: one at a time, so that an answer is judged by its own.
    pub(crate) listing: Option<Ns>,
    /// The one coin that list is of; `None` = every coin's.
    only: Option<Coin>,
    /// A stop has been sent since the last list.
    owed: bool,
    /// No stop goes before this while the exchange is in trouble, and no refused countdown before `count_next`.
    stop_next: Ns,
    count_next: Ns,
    /// When a time was last learned that moved the clock: a stop sent before it had the old one.
    timed: Ns,
    /// Something has changed: looked at this turn.
    pub(crate) stir: bool,
    looked: Ns,
}

impl Default for Resting {
    fn default() -> Resting {
        Resting {
            bps: Some(STOP_BPS),
            held: vec![None; HELD].into_boxed_slice(),
            counts: vec![None; HELD].into_boxed_slice(),
            n: 0,
            renewed: NEVER,
            audit: NEVER,
            listing: None,
            only: None,
            owed: false,
            stop_next: NEVER,
            count_next: NEVER,
            timed: NEVER,
            stir: false,
            looked: NEVER,
        }
    }
}

impl Resting {
    /// The row of this coin and side, made if there is none.
    fn row(&mut self, coin: Coin, side: Side) -> Option<&mut Held> {
        let same = |h: &Option<Held>| h.is_some_and(|h| h.coin == coin && h.side == side);
        let at = self.held.iter().position(same);
        let at = at.or_else(|| self.held.iter().position(Option::is_none))?;
        let to = self.held.get_mut(at)?;
        Some(to.get_or_insert(Held {
            coin,
            side,
            has: false,
            lot: 1,
            fill: 0,
            stop: None,
            again: NEVER,
            conflict: None,
            unnamed: false,
            cleared: NEVER,
            made: None,
            gone: NEVER,
            late: false,
            early: 0,
            refusals: 0,
            listed: false,
            check: None,
            vanished: false,
            doubted: false,
            off: None,
            told: NEVER,
        }))
    }

    /// Does a difference close `coin` to a new entry: its own, or one that closes every coin?
    pub(crate) fn closes(&self, coin: Coin, now: Ns) -> bool {
        let held = self.held.iter().flatten().map(|h| (h.coin, h.off));
        let counts = self.counts.iter().flatten().map(|c| (c.coin, c.off));
        let mut own = held.chain(counts).filter(|&(c, _)| c == coin);
        own.any(|(_, off)| off.is_some_and(|t| now - t >= DIFFER_NS)) || self.closes_all(now)
    }

    /// The clock was wrong and is learned: a stop refused for its stamp waits no longer.
    pub(crate) fn hurry(&mut self, now: Ns) {
        self.timed = now;
        for h in self.held.iter_mut().flatten() {
            if h.late && h.stop.is_none() {
                (h.again, self.stir) = (now, true);
            }
        }
    }

    pub(crate) fn counted(&self, coin: Coin) -> bool {
        let mut counts = self.counts.iter().flatten();
        counts.any(|c| c.coin == coin && (c.armed.is_some() || c.sent.is_some()))
    }

    /// Does a difference close every coin?
    pub(crate) fn closes_all(&self, now: Ns) -> bool {
        // a stop left over where nothing is held harms no other coin
        let bears = |h: &&Held| h.has || h.conflict.is_some();
        let held = self.held.iter().flatten().filter(bears).map(|h| h.off);
        let counts = self.counts.iter().flatten().map(|c| c.off);
        held.chain(counts)
            .any(|off| off.is_some_and(|t| now - t >= ALL_NS))
    }
}

/// Is a side of the coin held, or a stop of ours there?
fn stands_over(held: &[Option<Held>], coin: Coin) -> bool {
    held.iter()
        .flatten()
        .any(|h| h.coin == coin && (h.has || h.stop.is_some()))
}

/// The level: `bps` beyond the fill, rounded to the tick towards the fill.
fn level(fill: Px, side: Side, bps: u32, tick: Px) -> Option<Px> {
    let far = i128::from(bps);
    if far <= 0 || far >= 10_000 || tick <= 0 || fill <= 0 {
        return None;
    }
    let exact = i128::from(fill) * (10_000 - i128::from(side.sign()) * far);
    let step = 10_000 * i128::from(tick);
    let ticks = match side {
        Side::Long => (exact + step - 1) / step,
        Side::Short => exact / step,
    };
    i64::try_from(ticks * i128::from(tick))
        .ok()
        .filter(|&p| p > 0)
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// A side that was flat has been bought: a new lot, with its own level.
    pub(crate) fn lot_opened(&mut self, coin: Coin, side: Side, px: Px) {
        self.resting.stir = true;
        if let Some(h) = self.resting.row(coin, side) {
            h.lot = h.lot.wrapping_add(1);
            (h.fill, h.again) = (px, NEVER);
            (h.vanished, h.doubted, h.early) = (false, false, 0);
        }
    }

    /// The turn's last step.
    pub(crate) fn rest(&mut self, now: Tick) {
        let known = self.account.started || self.blind > 0;
        if self.len > 0 || self.refused || self.held_back && self.blind == 0 || !known {
            return;
        }
        if !self.resting.stir && now.mono - self.resting.looked < LOOK_NS {
            return;
        }
        (self.resting.stir, self.resting.looked) = (false, now.mono);
        self.rows_follow(now.mono);
        self.differences(now.mono);
        if now.mono < self.ban_until {
            return;
        }
        // in a short pause of the exchange's only the stops go, and slowly
        let paused = now.mono < self.rest_until;
        if paused && now.mono < self.resting.stop_next {
            return;
        }
        // a bot that the guard has taken over places nothing and lets its countdowns run out
        let alive = !self.fired && !self.fenced;
        if let Some(job) = self.most_urgent(alive, paused, now.mono) {
            // there may be another behind it
            self.resting.stir = true;
            self.send_job(job, now);
            if paused {
                self.resting.stop_next = now.mono + STOP_PACE_NS;
            }
        }
        if !paused {
            self.check_taken(now);
            self.audit_stops(now);
        }
    }

    /// A row for every side held and every coin with a resting entry; none for what is over. One pass over each table.
    fn rows_follow(&mut self, now: Ns) {
        for slot in self.resting.held.iter_mut().flatten() {
            slot.has = false;
        }
        for i in 0..HELD {
            let Some(h) = self.ledger.held.get(i).copied() else {
                break;
            };
            if h.qty <= 0 {
                continue;
            }
            if let Some(row) = self.resting.row(h.coin, h.side) {
                row.has = true;
                if row.fill <= 0 {
                    let price = i128::from(h.cost) * i128::from(E8) / i128::from(h.qty);
                    row.fill = i64::try_from(price).unwrap_or(0);
                }
            }
        }
        for slot in &mut self.resting.held {
            if slot.is_some_and(|h| h.stop.is_none() && h.conflict.is_none() && !h.has) {
                *slot = None;
            }
        }
        let counts = &mut self.resting.counts;
        for c in counts.iter_mut().flatten() {
            c.rests = false;
        }
        for r in self.ledger.open().filter(|r| r.kind == Kind::Entry) {
            if counts.iter().flatten().any(|c| c.coin == r.coin) {
                continue;
            }
            if let Some(to) = counts.iter_mut().find(|c| c.is_none()) {
                *to = Some(Count {
                    coin: r.coin,
                    rests: false,
                    idle: None,
                    armed: None,
                    sent: None,
                    again: now,
                    fails: 0,
                    off: None,
                    told: NEVER,
                });
            }
        }
        let held = &self.resting.held;
        for r in self.ledger.open() {
            // what closes needs none: a countdown over a side held would take its stop
            if r.kind != Kind::Entry && stands_over(held, r.coin) {
                continue;
            }
            if let Some(c) = counts.iter_mut().flatten().find(|c| c.coin == r.coin) {
                c.rests = true;
            }
        }
        for c in counts.iter_mut().flatten() {
            c.idle = (!c.rests).then(|| c.idle.unwrap_or(now));
        }
        for slot in counts {
            if slot.is_some_and(|c| c.armed.is_none() && c.sent.is_none() && !c.rests) {
                *slot = None;
            }
        }
    }

    /// Since when each row differs; the alarm of one that has for [`DIFFER_NS`].
    fn differences(&mut self, now: Ns) {
        let on = self.resting.bps.is_some();
        for i in 0..HELD {
            let Some(mut h) = self.resting.held.get(i).copied().flatten() else {
                continue;
            };
            let good = match h.stop {
                Some(s) => h.has && s.state == State::Stands && s.lot == h.lot && !h.doubted,
                None => !h.has,
            };
            let off = (on && !good || h.conflict.is_some()).then(|| h.off.unwrap_or(now));
            let due = off.is_some_and(|t| now - t >= DIFFER_NS) && now - h.told >= TELL_NS;
            h.off = off;
            h.told = match (off, due) {
                (None, _) => NEVER,
                (_, true) => now,
                (_, false) => h.told,
            };
            if let Some(to) = self.resting.held.get_mut(i) {
                *to = Some(h);
            }
            if due {
                self.tell(Told::Alarm(Trouble::Unguarded(h.coin)));
            }
        }
        for i in 0..HELD {
            let Some(mut c) = self.resting.counts.get(i).copied().flatten() else {
                continue;
            };
            let rests = c.rests;
            let life = Ns::try_from(COUNTDOWN_MS).unwrap_or(0) * NS_IN_MS;
            let armed = c.armed.is_some_and(|a| now - a < life);
            // one that runs with nothing resting harms nothing
            let off = (rests && !armed).then(|| c.off.unwrap_or(now));
            let due = off.is_some_and(|t| now - t >= DIFFER_NS) && now - c.told >= TELL_NS;
            c.off = off;
            c.told = match (off, due) {
                (None, _) => NEVER,
                (_, true) => now,
                (_, false) => c.told,
            };
            if let Some(to) = self.resting.counts.get_mut(i) {
                *to = Some(c);
            }
            if due {
                self.tell(Told::Alarm(Trouble::Uncounted(c.coin)));
            }
        }
    }

    /// The request whose lack costs most now: a wrong stop, a bare side, an entry with no countdown, what is left over, a renewal.
    fn most_urgent(&mut self, alive: bool, paused: bool, now: Ns) -> Option<Job> {
        let mut best: Option<((u8, Ns), Job)> = None;
        let mut offer = |class: u8, since: Option<Ns>, job: Job| {
            let rank = (class, since.unwrap_or(now));
            if best.is_none_or(|b| rank < b.0) {
                best = Some((rank, job));
            }
        };
        let on = self.resting.bps.is_some();
        let listing = self.resting.listing.is_some_and(|t| now - t < LOST_NS);
        for (i, slot) in self.resting.held.iter_mut().enumerate() {
            let Some(h) = slot.as_mut() else {
                continue;
            };
            let held = h.has;
            if let Some(since) = h.conflict {
                if now >= h.again {
                    if h.unnamed || now - since >= LOOK_FOR_NS {
                        offer(0, h.off, Job::All(i));
                    } else if !listing && !paused {
                        offer(0, h.off, Job::Look(i));
                    }
                }
                continue;
            }
            match h.stop.as_mut() {
                Some(s) => {
                    if s.state == State::Placing && now >= s.at {
                        (s.state, s.at) = (State::Unknown, now);
                    }
                    let waiting = s.state == State::Cancelling && now < s.at;
                    if !held || s.lot != h.lot {
                        if !waiting {
                            offer(if held { 0 } else { 3 }, h.off, Job::Cancel(i));
                        }
                    } else if s.state == State::Unknown && now >= s.at && alive {
                        offer(1, h.off, Job::Place(i));
                    }
                }
                None => {
                    if held && alive && on && now >= h.again {
                        offer(1, h.off, Job::Place(i));
                    }
                }
            }
        }
        let n = self.resting.counts.iter().flatten().count();
        let apart = BEAT_NS / Ns::try_from(n.max(1)).unwrap_or(1);
        for (i, c) in self.resting.counts.iter().enumerate() {
            let Some(c) = c else {
                continue;
            };
            if paused || now < c.again || c.sent.is_some_and(|s| now - s.0 < LOST_NS) {
                continue;
            }
            // refused ones of all coins together go once a second
            if c.fails > 0 && now < self.resting.count_next {
                continue;
            }
            if !c.rests {
                // off only once nothing has rested for a beat: the next entry finds it running; at once over a side held
                let over = stands_over(&self.resting.held, c.coin);
                let due = c.idle.is_some_and(|t| over || now - t >= BEAT_NS);
                if due && (c.armed.is_some() || c.sent.is_some_and(|s| s.1)) {
                    offer(if over { 2 } else { 4 }, c.off, Job::Set(i, false));
                }
                continue;
            }
            if !alive {
                continue;
            }
            match c.armed {
                None => offer(2, c.off, Job::Set(i, true)),
                // spread over the beat, unless one is late
                Some(a) if now - a >= BEAT_NS => {
                    if now - self.resting.renewed >= apart || now - a >= 2 * BEAT_NS {
                        offer(5, Some(a), Job::Set(i, true));
                    }
                }
                Some(_) => {}
            }
        }
        best.map(|b| b.1)
    }

    fn send_job(&mut self, job: Job, now: Tick) {
        match job {
            Job::Look(i) => {
                self.ask_stops(None, now);
                // no room in the minute for the list: the others' stops are not held up by the asking
                if self.resting.listing.is_none() {
                    if let Some(h) = self.resting.held.get_mut(i).and_then(Option::as_mut) {
                        h.again = now.mono + AGAIN_NS;
                    }
                }
            }
            Job::Place(i) => self.place(i, now),
            Job::Cancel(i) => {
                let Some(s) = self
                    .resting
                    .held
                    .get(i)
                    .copied()
                    .flatten()
                    .and_then(|h| h.stop)
                else {
                    return;
                };
                self.limits.message(self.exchange_ms(now));
                // the number it was may stand too: its answer is matched by no row
                if let Some(old) = s.replaces {
                    self.on_lane(|w, out| recover::cancel_resting_stop(w, old, out));
                    let _ = self.send_rest(false, old.n, now);
                }
                self.on_lane(|w, out| recover::cancel_resting_stop(w, s.id, out));
                if self.send_rest(false, s.id.n, now) {
                    self.set_stop(i, State::Cancelling, now.mono + LOST_NS);
                }
            }
            Job::All(i) => {
                let Some(h) = self.resting.held.get(i).copied().flatten() else {
                    return;
                };
                let Some(symbol) = self.coins.get(h.coin).map(|c| c.symbol) else {
                    return;
                };
                // done lately and it stands again: it is a stop of the side whoever's it is, and the other side keeps its own
                if now.mono - h.cleared < CLEAR_NS {
                    if let Some(h) = self.resting.held.get_mut(i).and_then(Option::as_mut) {
                        (h.conflict, h.again) = (None, now.mono + REFUSED_NS);
                    }
                    self.tell(Told::Alarm(Trouble::Unguarded(h.coin)));
                    return;
                }
                self.on_lane(|w, out| recover::cancel_all(w, &symbol, true, out));
                if self.send_rest(false, 0, now) {
                    // both sides' stops are gone with it, ours too; the placings go after it, in this order
                    for other in self.resting.held.iter_mut().flatten() {
                        if other.coin == h.coin {
                            (other.stop, other.conflict, other.unnamed) = (None, None, false);
                            (other.again, other.gone) = (now.mono, now.mono);
                        }
                    }
                    if let Some(h) = self.resting.held.get_mut(i).and_then(Option::as_mut) {
                        h.cleared = now.mono;
                    }
                }
            }
            Job::Set(i, on) => {
                let Some(c) = self.resting.counts.get(i).copied().flatten() else {
                    return;
                };
                let Some(symbol) = self.coins.get(c.coin).map(|c| c.symbol) else {
                    return;
                };
                let ms = if on { COUNTDOWN_MS } else { 0 };
                self.on_lane(|w, out| recover::countdown(w, &symbol, ms, out));
                if self.send_rest(true, COUNTDOWN | u32::from(c.coin.0), now) {
                    if c.fails > 0 {
                        self.resting.count_next = now.mono + AGAIN_NS;
                    }
                    // counted in the minute, never held back by it: it is what stands for a dead bot
                    self.spend(COUNTDOWN_WEIGHT, self.exchange_ms(now));
                    if c.armed.is_some() {
                        self.resting.renewed = now.mono;
                    }
                    if let Some(c) = self.resting.counts.get_mut(i).and_then(Option::as_mut) {
                        c.sent = Some((now.mono, on));
                    }
                }
            }
        }
    }

    fn place(&mut self, i: usize, now: Tick) {
        let (Some(bps), Some(h)) = (
            self.resting.bps,
            self.resting.held.get(i).copied().flatten(),
        ) else {
            return;
        };
        let contract = self.coins.get(h.coin).copied();
        let level = contract.and_then(|c| level(h.fill, h.side, bps, c.tick));
        // a coin whose price nobody told has no level: told, and out of the others' way
        let (Some(contract), Some(trigger)) = (contract, level) else {
            if let Some(row) = self.resting.held.get_mut(i).and_then(Option::as_mut) {
                row.again = now.mono + REFUSED_NS;
            }
            self.tell(Told::Alarm(Trouble::Unguarded(h.coin)));
            return;
        };
        // an unknown one is sent again as it was: the exchange takes an id once
        let id = match h.stop {
            Some(s) if !s.fresh => s.id,
            _ => {
                self.resting.n += 1;
                ClientId {
                    start: self.writer.start(),
                    n: self.resting.n,
                }
            }
        };
        let stop = recover::RestingStop {
            symbol: &contract.symbol,
            side: h.side,
            trigger,
            places: alpha_bot_wire::num::decimals(contract.tick),
            id,
        };
        self.on_lane(|w, out| recover::resting_stop(w, &stop, out));
        if self.send_rest(true, id.n, now) {
            // an algo order counts in the order limits
            self.limits.count_one(self.exchange_ms(now));
            self.resting.owed = true;
            if let Some(h) = self.resting.held.get_mut(i).and_then(Option::as_mut) {
                h.made = Some((id.n, h.lot));
                h.stop = Some(Stop {
                    id,
                    lot: h.lot,
                    state: State::Placing,
                    at: now.mono + LOST_NS,
                    missed: h.stop.is_some_and(|s| s.missed),
                    fresh: false,
                    replaces: h
                        .stop
                        .and_then(|s| if s.fresh { Some(s.id) } else { s.replaces }),
                    refused: false,
                    taken: now.mono,
                    named: false,
                });
            }
        }
    }

    fn set_stop(&mut self, i: usize, state: State, at: Ns) {
        let row = self.resting.held.get_mut(i).and_then(Option::as_mut);
        if let Some(s) = row.and_then(|h| h.stop.as_mut()) {
            (s.state, s.at) = (state, at);
        }
    }

    /// A request of the lane's into `out`, with the lane's window.
    pub(crate) fn on_lane(&mut self, build: impl FnOnce(&Writer, &mut Vec<u8>)) {
        let other = std::mem::replace(&mut self.writer.windows.other_ms, lane::WINDOW_MS);
        build(&self.writer, &mut self.out);
        self.writer.windows.other_ms = other;
    }

    /// The request in `out`, to the lane of what rests; `false` = not taken now.
    pub(crate) fn send_rest(&mut self, post: bool, key: u32, now: Tick) -> bool {
        let at_ms = self.exchange_ms(now);
        Text::new(&self.out).is_some_and(|path| {
            self.maker.want(Want::Rest {
                post,
                path,
                key,
                at_ms,
                queued: Instant::now(),
            })
        })
    }

    /// Every order of ours and every stop, coin by coin, on both of the exchange's roads: for the program's stop.
    pub(crate) fn cancel_all(&mut self, now: Tick) {
        let mut coins = [None; HELD];
        let open = self.ledger.open().map(|r| r.coin);
        let stopped = self.resting.held.iter().flatten().map(|h| h.coin);
        for coin in open.chain(stopped) {
            if !coins.contains(&Some(coin)) {
                if let Some(to) = coins.iter_mut().find(|c| c.is_none()) {
                    *to = Some(coin);
                }
            }
        }
        for coin in coins.into_iter().flatten() {
            let Some(symbol) = self.coins.get(coin).map(|c| c.symbol) else {
                continue;
            };
            for algo in [false, true] {
                self.on_lane(|w, out| recover::cancel_all(w, &symbol, algo, out));
                let _ = self.send_rest(false, 0, now);
            }
        }
        for h in self.resting.held.iter_mut().flatten() {
            (h.stop, h.gone) = (None, now.mono);
        }
    }

    /// The exchange's answer to a request of what rests; `status` 0 = no answer came.
    pub(crate) fn rest_answered(&mut self, key: u32, post: bool, status: u16, code: i64, now: Ns) {
        if crate::own::is_key(key) {
            self.own_answered(key, post, status, code);
            return;
        }
        if crate::trigger::is_key(key) {
            self.trigger_answered(key, post, status, code);
            return;
        }
        self.resting.stir = true;
        let code = i32::try_from(code).unwrap_or(0);
        if code == alpha_bot_net::skew::OUT_OF_TIME {
            self.out_of_time();
        }
        if key & COUNTDOWN != 0 {
            let coin = Coin(u16::try_from(key & !COUNTDOWN).unwrap_or(u16::MAX));
            for slot in &mut self.resting.counts {
                let Some(c) = slot.as_mut().filter(|c| c.coin == coin) else {
                    continue;
                };
                let Some((at, on)) = c.sent.take() else {
                    continue;
                };
                match (status, on) {
                    (200, true) => (c.armed, c.fails) = (Some(at), 0),
                    (200, false) => (c.armed, c.fails) = (None, 0),
                    _ => {
                        let wait = AGAIN_NS.saturating_mul(1 << c.fails.min(4));
                        c.again = now + wait.min(REFUSED_NS);
                        c.fails = c.fails.saturating_add(1);
                    }
                }
            }
            return;
        }
        let mut bare = None;
        let timed = self.resting.timed;
        for h in self.resting.held.iter_mut().flatten() {
            let Some(s) = h.stop.as_mut().filter(|s| s.id.n == key) else {
                continue;
            };
            if !post {
                match (status, code) {
                    (200, _) | (_, -2011 | -2013) => {
                        (h.stop, h.again, h.gone, h.refusals) = (None, now, now, 0);
                    }
                    _ => {
                        (s.state, s.at) = (State::Cancelling, now + AGAIN_NS);
                        h.refusals = h.refusals.saturating_add(1);
                    }
                }
                continue;
            }
            // by the exchange's pages: a duplicate id (-4116) = it stands already
            let missed = s.missed;
            match (status, code) {
                // it has had the number: it stands, or it is gone and the number is spent; a new one at once tells which
                (_, -4116) if missed && status != 200 && s.replaces.is_none() && !s.refused => {
                    (s.state, s.at, s.fresh) = (State::Unknown, now, true);
                }
                // a close-all of the side stands, as it said: ours, under the number it was
                (_, -4130) if status != 200 && s.replaces.is_some() => {
                    if let Some(old) = s.replaces.take() {
                        (s.id, h.made) = (old, Some((old.n, h.lot)));
                    }
                    (s.state, s.at) = (State::Stands, now + REFUSED_NS - CHECK_NS);
                    (s.missed, s.refused, h.late) = (false, true, false);
                    h.check = Some(s.at + CHECK_NS);
                }
                (200, _) | (_, -4116 | -4130) if status == 200 || code == -4116 || missed => {
                    (s.state, s.at, h.late, s.missed) = (State::Stands, now, false, false);
                    h.early = 0;
                    s.replaces = None;
                    (s.taken, s.named) = (now, false);
                    // it stands, says the exchange: the list that lacked it was old, asked again much later
                    let mut later = missed && status != 200;
                    // taken anew: it was not there
                    if missed && status == 200 {
                        (later, h.doubted) = (h.vanished, h.vanished);
                        (h.vanished, bare) = (true, Some(h.coin));
                    }
                    if later {
                        s.at = now + REFUSED_NS - CHECK_NS;
                    }
                    h.check = Some(s.at + CHECK_NS);
                }
                // refused for the moment: the question goes on under the same number
                (429 | 418, _) | (_, alpha_bot_net::skew::OUT_OF_TIME) if missed => {
                    (s.state, s.at) = (State::Unknown, now + AGAIN_NS);
                }
                (0, _) | (500.., _) => (s.state, s.at) = (State::Unknown, now + AGAIN_NS),
                (429 | 418, _) => (h.stop, h.again) = (None, now),
                // at once the first time and for one sent with the clock since moved, then no faster than any refusal
                (_, alpha_bot_net::skew::OUT_OF_TIME) => {
                    let old_clock = s.at - LOST_NS <= timed;
                    let again = if h.late && !old_clock {
                        now + AGAIN_NS
                    } else {
                        now
                    };
                    (h.stop, h.again, h.late) = (None, again, true);
                }
                // no alarm of its own: a lot bare for [`DIFFER_NS`] is told whatever the cause
                (_, NO_POSITION) => {
                    let wait = (EARLY_NS << h.early.min(9)).min(REFUSED_NS);
                    (h.stop, h.again) = (None, now + wait);
                    h.early = h.early.saturating_add(1);
                }
                // another close-all of the side stands, one whose answer was lost or a hand's
                (_, -4130) => {
                    (h.stop, h.conflict, h.unnamed, h.again) = (None, Some(now), false, now);
                }
                // the price is past the level already
                (_, -2021) => {
                    (h.stop, h.again, bare) = (None, now + PAST_NS, Some(h.coin));
                }
                _ => (h.stop, h.again, bare) = (None, now + REFUSED_NS, Some(h.coin)),
            }
        }
        // every code that leaves a lot bare is told at once
        if let Some(coin) = bare {
            self.tell(Told::Alarm(Trouble::Unguarded(coin)));
        }
    }

    /// A stop of the bot's that the exchange's list shows; the list was asked at `asked`.
    pub(crate) fn stop_stands(&mut self, coin: Coin, side: Side, id: ClientId, now: Ns, asked: Ns) {
        let held = self.ledger.coins(coin, side) > 0;
        let run = self.writer.start();
        // an answer is matched by the number alone: none of ours takes the number of a dead run's stop
        self.resting.n = self.resting.n.max(id.n);
        let Some(h) = self.resting.row(coin, side) else {
            return;
        };
        // a list older than the cancel of it shows what is no longer there
        if asked <= h.gone {
            return;
        }
        h.listed = true;
        let mut age = None;
        if let Some(s) = h.stop.as_mut().filter(|s| s.id == id) {
            h.doubted = false;
            // it stands: no new number for it
            (s.fresh, s.refused) = (false, false);
            if !s.named {
                s.named = true;
                age = Some((asked - s.taken) / NS_IN_MS);
            }
        }
        // the side's stop is on the list: a refusal of another for it is answered, however old the list
        h.conflict = None;
        match h.stop.as_mut() {
            Some(s) if s.id == id => {
                if s.state != State::Cancelling {
                    s.state = State::Stands;
                }
            }
            // ours to the side's lot is told by its answer; a second one cannot stand
            Some(_) => {}
            // one this run forgot is its own lot's; one of the run before is this lot's if the side is held; else it goes
            None => {
                let lot = match h.made {
                    Some((n, lot)) if id.start == run && n == id.n => lot,
                    _ if id.start != run && held => h.lot,
                    _ => 0,
                };
                h.stop = Some(Stop {
                    id,
                    lot,
                    state: State::Stands,
                    at: now,
                    missed: false,
                    fresh: false,
                    replaces: None,
                    refused: false,
                    taken: now,
                    named: true,
                });
                // the dead run's own cancel of it may still be on its way: looked for after a second, as one just taken
                h.check = (lot == h.lot).then_some(now + CHECK_NS);
            }
        }
        if let Some(ms) = age {
            self.tell(Told::Listed { coin, ms, on: true });
        }
    }

    /// A stop the exchange took is looked for on its coin's list: «taken» is its word, and one may not stand for all that.
    fn check_taken(&mut self, now: Tick) {
        let rows = self.resting.held.iter().flatten();
        let standing = rows.filter(|h| h.stop.is_some_and(|s| s.state == State::Stands));
        let due = standing.filter_map(|h| Some((h.check.filter(|&t| now.mono >= t)?, h.coin)));
        if let Some((_, coin)) = due.min_by_key(|d| d.0) {
            self.ask_stops(Some(coin), now);
        }
    }

    /// The exchange's list of the stops, every coin's or `only` one's, unless one is on its way or the address's minute has no
    /// room.
    fn ask_stops(&mut self, only: Option<Coin>, now: Tick) {
        let on_its_way = self.resting.listing.is_some_and(|t| now.mono - t < LOST_NS);
        let symbol = only.and_then(|c| self.coins.get(c)).map(|c| c.symbol);
        // the weights of the exchange's pages: one symbol's 1, all symbols' 40
        let cost = if symbol.is_some() { 1 } else { 40 };
        if on_its_way || !self.weigh(cost, self.exchange_ms(now)) {
            return;
        }
        (self.resting.listing, self.resting.only) = (Some(now.mono), only);
        if only.is_none() {
            (self.resting.audit, self.resting.owed) = (now.mono, false);
        }
        for h in self.resting.held.iter_mut().flatten() {
            if only.is_none_or(|c| c == h.coin) {
                h.listed = false;
                // asked for again only if this one is lost
                h.check = h.check.map(|t| t.max(now.mono + AGAIN_NS));
            }
        }
        let ms = u64::try_from(self.exchange_ms(now)).unwrap_or(0);
        match &symbol {
            Some(symbol) => recover::open_algo_orders_of(&self.writer, symbol, ms, &mut self.out),
            None => recover::open_algo_orders(&self.writer, ms, &mut self.out),
        }
        self.get(alpha_bot_wire::recover::List::OpenAlgo, round_of(now.mono));
    }

    /// A minute after a stop was sent or while one stands, the exchange's list of them; sooner for one that will not be
    /// cancelled.
    fn audit_stops(&mut self, now: Tick) {
        let rows = || self.resting.held.iter().flatten();
        let standing = rows().any(|h| h.stop.is_some_and(|s| s.state == State::Stands));
        let stuck = rows().any(|h| h.refusals >= REFUSALS);
        if !(standing || stuck || self.resting.owed) {
            return;
        }
        if self.resting.audit == NEVER {
            // the first read is a minute after the first stop
            self.resting.audit = now.mono;
            return;
        }
        let every = if stuck { REFUSED_NS } else { AUDIT_NS };
        if now.mono - self.resting.audit < every {
            return;
        }
        self.ask_stops(None, now);
    }

    /// The list is read. A lot's stop that it lacks, taken long enough before it was asked, is sent again under its own number: the
    /// list may be old. One with no lot is left to its cancel; one that will not be cancelled and is not there is forgotten.
    pub(crate) fn audited(&mut self, now: Ns) {
        let Some(asked) = self.resting.listing.take() else {
            return;
        };
        self.resting.stir = true;
        let only = self.resting.only;
        let (mut ages, mut bare) = ([None; HELD], [None; HELD]);
        for (at, h) in self.resting.held.iter_mut().enumerate() {
            let Some(h) = h.as_mut().filter(|h| only.is_none_or(|c| c == h.coin)) else {
                continue;
            };
            // a list asked long enough after the stop was taken answers for it
            if h.stop.is_some_and(|s| asked - s.at >= CHECK_NS) {
                h.check = None;
            }
            if h.conflict.is_some_and(|since| since <= asked) {
                if h.stop.is_some() {
                    h.conflict = None;
                } else {
                    h.unnamed = true;
                }
            }
            if h.listed {
                continue;
            }
            let stuck = h.refusals >= REFUSALS;
            let lot = h.has.then_some(h.lot);
            match h.stop.as_mut() {
                Some(s)
                    if s.state == State::Stands
                        && Some(s.lot) == lot
                        && asked - s.at >= CHECK_NS =>
                {
                    if let Some(to) = ages.get_mut(at) {
                        *to = Some((h.coin, (asked - s.taken) / NS_IN_MS));
                    }
                    if s.refused {
                        // one stands, said the exchange, and two lists do not name ours: it is not ours
                        (h.stop, h.conflict, h.unnamed) = (None, Some(now), true);
                        if let Some(to) = bare.get_mut(at) {
                            *to = Some(h.coin);
                        }
                    } else {
                        (s.state, s.at, s.missed) = (State::Unknown, now, true);
                    }
                }
                Some(s) if s.state == State::Cancelling && stuck => {
                    (h.stop, h.refusals) = (None, 0)
                }
                _ => {}
            }
        }
        for (coin, ms) in ages.into_iter().flatten() {
            self.tell(Told::Listed {
                coin,
                ms,
                on: false,
            });
        }
        for coin in bare.into_iter().flatten() {
            self.tell(Told::Alarm(Trouble::Unguarded(coin)));
        }
    }

    /// The list of stops did not come.
    pub(crate) fn not_audited(&mut self) {
        self.resting.listing = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_is_ten_per_cent_beyond_the_first_fill() {
        let tick = E8 / 100;
        let long = level(100 * E8, Side::Long, STOP_BPS, tick);
        assert_eq!(long, Some(90 * E8));
        let short = level(100 * E8, Side::Short, STOP_BPS, tick);
        assert_eq!(short, Some(110 * E8));
        // rounded to the tick towards the fill
        let odd = level(100 * E8 + tick, Side::Long, STOP_BPS, tick);
        assert_eq!(odd, Some(9_001 * E8 / 100));
        assert_eq!(level(100 * E8, Side::Long, 10_000, tick), None);
    }
}
