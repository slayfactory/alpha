//! What rests on the exchange for a dead bot.
//!
//! - **The stop**, for a dead machine: a `STOP_MARKET` of the whole side, placed at the news of the first fill [`STOP_BPS`] beyond
//!   it, by the last price, and cancelled when the side is flat. The core does not know it; a fill by it reaches the core as a
//!   changed position. On unless switched off ([`crate::Hands::resting_stop`]).
//! - **The countdown**, for a dead bot's entry: `countdownCancelAll` of each coin with a resting entry of ours, set again every
//!   [`BEAT_NS`] while anything of ours rests on the coin and switched off when nothing does. Set again by nobody, it cancels the
//!   coin's orders [`COUNTDOWN_MS`] later.
//!
//! Never on the hot path: they are looked at once the core has heard all that was told and its acts are on their way.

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
/// The exchange's weight of one setting.
const COUNTDOWN_WEIGHT: u32 = 10;
/// Between two tries.
const AGAIN_NS: Ns = 1_000 * NS_IN_MS;
/// A request with no answer for this long is sent again.
const LOST_NS: Ns = 10_000 * NS_IN_MS;
/// Between two looks at what rests.
const LOOK_NS: Ns = 100 * NS_IN_MS;
/// A request's key: a countdown's carries its coin and this bit, a stop's is its number.
const COUNTDOWN: u32 = 1 << 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Due,
    /// Sent, not answered.
    Placing,
    Stands,
    /// The cancel is sent, not answered.
    Cancelling,
    /// The exchange would not take it: left until the side is flat.
    Refused,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Stop {
    coin: Coin,
    side: Side,
    id: ClientId,
    state: State,
    /// The price of the first fill; 0 = not heard, the entry price of the coins held is taken.
    fill: Px,
    /// Nothing is sent for it before this, or (in the air) it is lost after this.
    at: Ns,
}

/// What rests, as far as the hands have to look after it. Of fixed size.
pub(crate) struct Resting {
    /// The distance of the stop, bps; `None` = none is placed.
    pub(crate) bps: Option<u32>,
    stops: [Option<Stop>; HELD],
    /// The stops' numbers of this run.
    n: u32,
    /// The coins whose countdown runs: (the coin, when it is set again).
    counting: [Option<(Coin, Ns)>; HELD],
    looked: Ns,
}

impl Default for Resting {
    fn default() -> Resting {
        Resting {
            bps: Some(STOP_BPS),
            stops: [None; HELD],
            n: 0,
            counting: [None; HELD],
            looked: Ns::MIN / 2,
        }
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

fn wall_ms(now: Tick) -> u64 {
    u64::try_from(now.at.div_euclid(NS_IN_MS)).unwrap_or(0)
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// An entry's fill: the first of a side sets the stop's price.
    pub(crate) fn first_fill(&mut self, coin: Coin, side: Side, px: Px, now: Ns) {
        if self.resting.bps.is_none() {
            return;
        }
        let known = |s: &Stop| s.coin == coin && s.side == side && s.state != State::Cancelling;
        if !self.resting.stops.iter().flatten().any(known) {
            self.new_stop(coin, side, px, now);
        }
    }

    /// In the place of the side's stop that is being cancelled, or in a free one.
    fn new_stop(&mut self, coin: Coin, side: Side, fill: Px, now: Ns) {
        let start = self.writer.start();
        let stops = &mut self.resting.stops;
        let same = |s: &Option<Stop>| s.is_some_and(|s| s.coin == coin && s.side == side);
        let at = stops.iter().position(same);
        let at = at.or_else(|| stops.iter().position(Option::is_none));
        if let Some(to) = at.and_then(|i| stops.get_mut(i)) {
            self.resting.n += 1;
            *to = Some(Stop {
                coin,
                side,
                id: ClientId {
                    start,
                    n: self.resting.n,
                },
                state: State::Due,
                fill,
                at: now,
            });
        }
    }

    /// The turn's last step: the stops, and ten times a second the countdowns.
    pub(crate) fn rest(&mut self, now: Tick) {
        if self.len > 0 || self.refused || self.held_back || !self.account.started {
            return;
        }
        // a bot that the guard has taken over places nothing and lets its countdowns run out
        let alive = !self.fired && !self.fenced;
        if alive && self.resting.bps.is_some() {
            // coins with no fill heard: of the run before, or a fill told only by the lists
            for i in 0..HELD {
                let Some(h) = self.ledger.held.get(i).copied() else {
                    break;
                };
                let known = |s: &Stop| s.coin == h.coin && s.side == h.side;
                if h.qty > 0 && h.cost > 0 && !self.resting.stops.iter().flatten().any(known) {
                    self.new_stop(h.coin, h.side, 0, now.mono);
                }
            }
        }
        for i in 0..HELD {
            if alive {
                self.place(i, now);
            }
            self.clear(i, now);
        }
        if alive && now.mono - self.resting.looked >= LOOK_NS {
            self.resting.looked = now.mono;
            self.count_down(now);
        }
    }

    fn place(&mut self, i: usize, now: Tick) {
        let Some(bps) = self.resting.bps else {
            return;
        };
        let Some(s) = self.resting.stops.get(i).copied().flatten() else {
            return;
        };
        let lost = s.state == State::Placing && now.mono >= s.at;
        if s.state != State::Due && !lost || now.mono < s.at {
            return;
        }
        let Some(h) = self
            .ledger
            .holdings()
            .find(|h| h.coin == s.coin && h.side == s.side && h.qty > 0)
        else {
            return;
        };
        let held = i128::from(h.cost) * i128::from(E8) / i128::from(h.qty);
        let fill = if s.fill > 0 {
            s.fill
        } else {
            i64::try_from(held).unwrap_or(0)
        };
        let Some(contract) = self.coins.get(s.coin).copied() else {
            return;
        };
        let Some(trigger) = level(fill, s.side, bps, contract.tick) else {
            return;
        };
        let stop = recover::RestingStop {
            symbol: &contract.symbol,
            side: s.side,
            trigger,
            places: alpha_bot_wire::num::decimals(contract.tick),
            id: s.id,
        };
        recover::resting_stop(&self.writer, &stop, wall_ms(now), &mut self.out);
        if self.send_rest(true, s.id.n) {
            self.set_stop(i, State::Placing, now.mono + LOST_NS);
        }
    }

    /// A side that is flat, with no entry left to fill it, needs no stop.
    fn clear(&mut self, i: usize, now: Tick) {
        let Some(s) = self.resting.stops.get(i).copied().flatten() else {
            return;
        };
        let held = self.ledger.coins(s.coin, s.side) > 0;
        let entry = self
            .ledger
            .open()
            .any(|r| r.coin == s.coin && r.side == s.side && r.kind == Kind::Entry);
        if held || entry {
            return;
        }
        match s.state {
            State::Due | State::Refused => {
                if let Some(to) = self.resting.stops.get_mut(i) {
                    *to = None;
                }
            }
            State::Stands | State::Cancelling if now.mono >= s.at => {
                recover::cancel_resting_stop(&self.writer, s.id, wall_ms(now), &mut self.out);
                if self.send_rest(false, s.id.n) {
                    self.set_stop(i, State::Cancelling, now.mono + LOST_NS);
                }
            }
            State::Stands | State::Cancelling | State::Placing => {}
        }
    }

    fn set_stop(&mut self, i: usize, state: State, at: Ns) {
        if let Some(s) = self.resting.stops.get_mut(i).and_then(Option::as_mut) {
            (s.state, s.at) = (state, at);
        }
    }

    /// The signed request in `out`; `false` = not taken now.
    fn send_rest(&mut self, post: bool, key: u32) -> bool {
        Text::new(&self.out).is_some_and(|path| self.maker.want(Want::Rest { post, path, key }))
    }

    fn count_down(&mut self, now: Tick) {
        // switched on by a resting entry
        for i in 0..self.ledger.rows.len() {
            let Some(r) = self.ledger.rows.get(i).copied() else {
                break;
            };
            let counted = |c: &(Coin, Ns)| c.0 == r.coin;
            if !r.open
                || r.kind != Kind::Entry
                || self.resting.counting.iter().flatten().any(counted)
            {
                continue;
            }
            if let Some(at) = self.resting.counting.iter().position(Option::is_none) {
                if let Some(to) = self.resting.counting.get_mut(at) {
                    // due at once
                    *to = Some((r.coin, now.mono));
                }
            }
        }
        for i in 0..HELD {
            let Some((coin, next)) = self.resting.counting.get(i).copied().flatten() else {
                continue;
            };
            let rests = self.ledger.open().any(|r| r.coin == coin);
            if rests && now.mono < next {
                continue;
            }
            let ms = if rests { COUNTDOWN_MS } else { 0 };
            let sent = self.set_countdown(coin, ms, now);
            if let Some(to) = self.resting.counting.get_mut(i) {
                match (sent, rests) {
                    (true, true) => *to = Some((coin, now.mono + BEAT_NS)),
                    (true, false) => *to = None,
                    (false, _) => {}
                }
            }
        }
    }

    fn set_countdown(&mut self, coin: Coin, ms: u64, now: Tick) -> bool {
        let Some(contract) = self.coins.get(coin).copied() else {
            return true;
        };
        recover::countdown(
            &self.writer,
            &contract.symbol,
            ms,
            wall_ms(now),
            &mut self.out,
        );
        let sent = self.send_rest(true, COUNTDOWN | u32::from(coin.0));
        if sent {
            // never held back by the count, as a close is not: the lists get what it leaves
            self.spend(COUNTDOWN_WEIGHT, now.at.div_euclid(NS_IN_MS));
        }
        sent
    }

    /// Every order of ours and every stop, coin by coin, on both of the exchange's roads: for the program's stop.
    pub(crate) fn cancel_all(&mut self, now: Tick) {
        let mut coins = [None; HELD];
        let open = self.ledger.open().map(|r| r.coin);
        let stopped = self.resting.stops.iter().flatten().map(|s| s.coin);
        for coin in open.chain(stopped) {
            if !coins.contains(&Some(coin)) {
                if let Some(to) = coins.iter_mut().find(|c| c.is_none()) {
                    *to = Some(coin);
                }
            }
        }
        for coin in coins.into_iter().flatten() {
            let Some(contract) = self.coins.get(coin).copied() else {
                continue;
            };
            for algo in [false, true] {
                let symbol = &contract.symbol;
                recover::cancel_all(&self.writer, symbol, algo, wall_ms(now), &mut self.out);
                let _ = self.send_rest(false, 0);
            }
        }
        for s in &mut self.resting.stops {
            *s = None;
        }
    }

    /// The exchange's answer to a request of what rests; `status` 0 = no answer came.
    pub(crate) fn rest_answered(&mut self, key: u32, post: bool, status: u16, code: i64, now: Ns) {
        if key & COUNTDOWN != 0 {
            // a failed setting is tried again at once
            if status != 200 {
                let coin = u16::try_from(key & !COUNTDOWN).unwrap_or(u16::MAX);
                for c in self.resting.counting.iter_mut().flatten() {
                    if c.0 == Coin(coin) {
                        c.1 = now + AGAIN_NS;
                    }
                }
            }
            return;
        }
        let asked = if post {
            State::Placing
        } else {
            State::Cancelling
        };
        let Some(slot) = self
            .resting
            .stops
            .iter_mut()
            .find(|s| s.is_some_and(|s| s.id.n == key && s.state == asked))
        else {
            return;
        };
        let Some(s) = slot.as_mut() else {
            return;
        };
        // by the exchange's pages: a duplicate id (-4116) = it stands already; an unknown order (-2011, -2013) = it is gone
        let coin = s.coin;
        let mut unguarded = false;
        match (post, status, code) {
            (true, 200, _) | (true, _, -4116) => (s.state, s.at) = (State::Stands, now),
            (false, 200, _) | (false, _, -2011 | -2013) => *slot = None,
            (true, 400, _) => (s.state, unguarded) = (State::Refused, true),
            (true, ..) => (s.state, s.at) = (State::Due, now + AGAIN_NS),
            (false, ..) => (s.state, s.at) = (State::Stands, now + AGAIN_NS),
        }
        if unguarded {
            self.tell(Told::Alarm(Trouble::Unguarded(coin)));
        }
    }

    /// A stop of the bot's that the exchange's list shows: it is cancelled like one placed now.
    pub(crate) fn stop_stands(&mut self, coin: Coin, side: Side, id: ClientId, now: Ns) {
        let found = Stop {
            coin,
            side,
            id,
            state: State::Stands,
            fill: 0,
            at: now,
        };
        let stops = &mut self.resting.stops;
        let same = |s: &Option<Stop>| s.is_some_and(|s| s.coin == coin && s.side == side);
        let at = stops.iter().position(same);
        let at = at.or_else(|| stops.iter().position(Option::is_none));
        if let Some(to) = at.and_then(|i| stops.get_mut(i)) {
            *to = Some(found);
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
