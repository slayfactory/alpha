//! What rests on the exchange for a dead bot, held by **one loop**: what must stand beside what the exchange's answers and lists say
//! stands. Each turn it sends the one request that makes the most urgent difference go.
//!
//! - **The stop**, for a dead machine: a `STOP_MARKET` of the whole side, [`STOP_BPS`] beyond the first fill of **the lot** that
//!   holds the side, by the last price. A lot that opens where another closed gets its own level: the old stop is cancelled, the new
//!   one placed. A side that is flat has none. The core does not know it; a fill by it reaches the core as a changed position. On
//!   unless switched off ([`crate::Hands::resting_stop`]).
//! - **The countdown**, for a dead bot's entry: `countdownCancelAll` of each coin with a resting entry of ours, set again every
//!   [`BEAT_NS`] while anything of ours rests on the coin and switched off once nothing has for that long. Set again by nobody, it
//!   cancels the coin's orders [`COUNTDOWN_MS`] later.
//!
//! A difference older than [`DIFFER_NS`] is one alarm, said again each minute; while it lives no new entry goes for its coin, and
//! after [`ALL_NS`] for any coin. The requests go unsigned to the maker's lane of their own and are stamped when they are sent.
//!
//! Never on the hot path: they are looked at once the core has heard all that was told and its acts are on their way.

use std::time::Instant;

use alpha_bot::types::{Coin, Kind, Ns, Px, Side, E8, NS_IN_MS};
use alpha_bot_wire::{recover, ClientId};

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
/// A request with no answer for this long is taken as lost.
const LOST_NS: Ns = 10_000 * NS_IN_MS;
/// While a stop stands the exchange's own list of them is read this often: one may be gone with nothing said.
const AUDIT_NS: Ns = 60_000 * NS_IN_MS;
/// The round of that read: no round of the account has this time.
pub(crate) const AUDIT_STOPS: Ns = Ns::MAX;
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
    /// In the air: taken as lost after this; else nothing is sent before this; standing: since when.
    at: Ns,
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
    /// The exchange has a stop of the side that is not ours to name: both sides' are cancelled by the coin.
    conflict: bool,
    /// Shown by the list being read.
    listed: bool,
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
    off: Option<Ns>,
    told: Ns,
}

#[derive(Clone, Copy, Debug)]
enum Job {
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
    held: [Option<Held>; HELD],
    counts: [Option<Count>; HELD],
    /// The stops' numbers of this run.
    n: u32,
    /// The last setting of a countdown that was one of a row of them.
    renewed: Ns,
    /// The list of stops being read, or last read: when it was asked.
    audit: Ns,
    /// Something has changed: looked at this turn.
    pub(crate) stir: bool,
    looked: Ns,
}

impl Default for Resting {
    fn default() -> Resting {
        Resting {
            bps: Some(STOP_BPS),
            held: [None; HELD],
            counts: [None; HELD],
            n: 0,
            renewed: NEVER,
            audit: NEVER,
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
            conflict: false,
            listed: false,
            off: None,
            told: NEVER,
        }))
    }

    /// Does a difference close `coin` to a new entry?
    pub(crate) fn closes(&self, coin: Coin, now: Ns) -> bool {
        let held = self.held.iter().flatten().map(|h| (h.coin, h.off));
        let counts = self.counts.iter().flatten().map(|c| (c.coin, c.off));
        held.chain(counts).any(|(c, off)| {
            off.is_some_and(|t| now - t >= if c == coin { DIFFER_NS } else { ALL_NS })
        })
    }

    /// Does a difference close every coin?
    pub(crate) fn closes_all(&self, now: Ns) -> bool {
        let held = self.held.iter().flatten().map(|h| h.off);
        let counts = self.counts.iter().flatten().map(|c| c.off);
        held.chain(counts)
            .any(|off| off.is_some_and(|t| now - t >= ALL_NS))
    }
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
        if now.mono < self.rest_until {
            return;
        }
        // a bot that the guard has taken over places nothing and lets its countdowns run out
        let alive = !self.fired && !self.fenced;
        if let Some(job) = self.most_urgent(alive, now.mono) {
            // there may be another behind it
            self.resting.stir = true;
            self.send_job(job, now);
        }
        self.audit_stops(now);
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
            if slot.is_some_and(|h| h.stop.is_none() && !h.conflict && !h.has) {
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
                    off: None,
                    told: NEVER,
                });
            }
        }
        for r in self.ledger.open() {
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
                Some(s) => h.has && s.state == State::Stands && s.lot == h.lot,
                None => !h.has,
            };
            let off = (on && !good || h.conflict).then(|| h.off.unwrap_or(now));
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
    fn most_urgent(&mut self, alive: bool, now: Ns) -> Option<Job> {
        let mut best: Option<((u8, Ns), Job)> = None;
        let mut offer = |class: u8, since: Option<Ns>, job: Job| {
            let rank = (class, since.unwrap_or(now));
            if best.is_none_or(|b| rank < b.0) {
                best = Some((rank, job));
            }
        };
        let on = self.resting.bps.is_some();
        for (i, slot) in self.resting.held.iter_mut().enumerate() {
            let Some(h) = slot.as_mut() else {
                continue;
            };
            let held = h.has;
            if h.conflict {
                if now >= h.again {
                    offer(0, h.off, Job::All(i));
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
            if now < c.again || c.sent.is_some_and(|s| now - s.0 < LOST_NS) {
                continue;
            }
            if !c.rests {
                // off only once nothing has rested for a beat: the next entry finds it running
                let due = c.idle.is_some_and(|t| now - t >= BEAT_NS);
                if due && (c.armed.is_some() || c.sent.is_some_and(|s| s.1)) {
                    offer(4, c.off, Job::Set(i, false));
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
                recover::cancel_resting_stop(&self.writer, s.id, &mut self.out);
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
                recover::cancel_all(&self.writer, &symbol, true, &mut self.out);
                if self.send_rest(false, 0, now) {
                    // both sides' stops are gone with it, ours too
                    for other in self.resting.held.iter_mut().flatten() {
                        if other.coin == h.coin {
                            (other.stop, other.conflict) = (None, false);
                            other.again = now.mono + AGAIN_NS;
                        }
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
                recover::countdown(&self.writer, &symbol, ms, &mut self.out);
                if self.send_rest(true, COUNTDOWN | u32::from(c.coin.0), now) {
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
        let Some(contract) = self.coins.get(h.coin).copied() else {
            return;
        };
        let Some(trigger) = level(h.fill, h.side, bps, contract.tick) else {
            return;
        };
        // an unknown one is sent again as it was: the exchange takes an id once
        let id = match h.stop {
            Some(s) => s.id,
            None => {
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
        recover::resting_stop(&self.writer, &stop, &mut self.out);
        if self.send_rest(true, id.n, now) {
            // an algo order counts in the order limits
            self.limits.count_one(self.exchange_ms(now));
            if let Some(h) = self.resting.held.get_mut(i).and_then(Option::as_mut) {
                h.stop = Some(Stop {
                    id,
                    lot: h.lot,
                    state: State::Placing,
                    at: now.mono + LOST_NS,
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
                recover::cancel_all(&self.writer, &symbol, algo, &mut self.out);
                let _ = self.send_rest(false, 0, now);
            }
        }
        for h in self.resting.held.iter_mut().flatten() {
            h.stop = None;
        }
    }

    /// The exchange's answer to a request of what rests; `status` 0 = no answer came.
    pub(crate) fn rest_answered(&mut self, key: u32, post: bool, status: u16, code: i64, now: Ns) {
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
                    (200, true) => c.armed = Some(at),
                    (200, false) => c.armed = None,
                    _ => c.again = now + AGAIN_NS,
                }
            }
            return;
        }
        let mut bare = None;
        for h in self.resting.held.iter_mut().flatten() {
            let Some(s) = h.stop.as_mut().filter(|s| s.id.n == key) else {
                continue;
            };
            if !post {
                match (status, code) {
                    (200, _) | (_, -2011 | -2013) => (h.stop, h.again) = (None, now),
                    _ => (s.state, s.at) = (State::Cancelling, now + AGAIN_NS),
                }
                continue;
            }
            // by the exchange's pages: a duplicate id (-4116) = it stands already
            match (status, code) {
                (200, _) | (_, -4116) => (s.state, s.at) = (State::Stands, now),
                (0, _) => (s.state, s.at) = (State::Unknown, now + AGAIN_NS),
                (500.., _) => (s.state, s.at) = (State::Unknown, now + AGAIN_NS),
                (429 | 418, _) | (_, alpha_bot_net::skew::OUT_OF_TIME) => {
                    (h.stop, h.again) = (None, now);
                }
                // another close-all of the side stands, one whose answer was lost or a hand's
                (_, -4130) => (h.stop, h.conflict, h.again) = (None, true, now),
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

    /// A stop of the bot's that the exchange's list shows.
    pub(crate) fn stop_stands(&mut self, coin: Coin, side: Side, id: ClientId, now: Ns) {
        let held = self.ledger.coins(coin, side) > 0;
        let Some(h) = self.resting.row(coin, side) else {
            return;
        };
        h.listed = true;
        match h.stop.as_mut() {
            Some(s) if s.id == id => {
                if s.state != State::Cancelling {
                    s.state = State::Stands;
                }
            }
            // ours to the side's lot is told by its answer; a second one cannot stand
            Some(_) => {}
            // of the run before: it is this lot's if the side is held, else it goes
            None => {
                let lot = if held { h.lot } else { 0 };
                h.stop = Some(Stop {
                    id,
                    lot,
                    state: State::Stands,
                    at: now,
                });
            }
        }
    }

    /// While a stop stands, the exchange's list of them, once a minute.
    fn audit_stops(&mut self, now: Tick) {
        let standing = self
            .resting
            .held
            .iter()
            .flatten()
            .any(|h| h.stop.is_some_and(|s| s.state == State::Stands));
        if !standing {
            // the first read is a minute after the first stop
            self.resting.audit = now.mono;
            return;
        }
        if now.mono - self.resting.audit < AUDIT_NS || !self.weigh(40, self.exchange_ms(now)) {
            return;
        }
        self.resting.audit = now.mono;
        for h in self.resting.held.iter_mut().flatten() {
            h.listed = false;
        }
        let ms = u64::try_from(self.exchange_ms(now)).unwrap_or(0);
        recover::open_algo_orders(&self.writer, ms, &mut self.out);
        self.get(alpha_bot_wire::recover::List::OpenAlgo, AUDIT_STOPS);
    }

    /// The list is read: a stop that stood before it was asked and is not on it is gone.
    pub(crate) fn audited(&mut self) {
        let asked = self.resting.audit;
        for h in self.resting.held.iter_mut().flatten() {
            let gone = h
                .stop
                .is_some_and(|s| s.state == State::Stands && s.at < asked && !h.listed);
            if gone {
                h.stop = None;
            }
        }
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
