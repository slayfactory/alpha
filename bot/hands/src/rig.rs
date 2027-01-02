//! The deciding thread's turn: the hands' answers and the account's words to the core, the core's acts to the hands, the core's clock,
//! the state to the disk.

use alpha_bot::main_loop::{Bot, Core, Depth};
use alpha_bot::size::Risk;
use alpha_bot::types::{Coin, Event, Note, Ns, OrderId, Out, Px, Said, Timed, Usd, NS_IN_MS};
use alpha_bot_wire::send::urgent;

use crate::dummy::{Moment, Shot};
use crate::link::Maker;
use crate::own::OwnShot;
use crate::pulse::Pulse;
use crate::shots::OrderShot;
use crate::state::State;
use crate::trigger::{Fall, TrigShot, BLOW_PCT};
use crate::{Hands, Sold, Tick, Told, Trouble};

/// What the hands need of the core besides its events.
pub trait Driven: Core {
    fn risk(&self) -> Risk;
    fn set_risk(&mut self, risk: Risk);
    fn set_last_id(&mut self, last: u32);
    /// Is order `id` over for the core?
    fn dead(&self, id: OrderId) -> bool;
    /// The hands did not send order `id`: told before the core hears of it.
    fn held_back(&mut self, _id: OrderId, _why: &'static str) {}
    /// The $ result by the price of what closing order `id` has filled, told before the core hears of the fill.
    fn realized(&mut self, _id: OrderId, _usd: Usd) {}
    /// Coins closed by no order of the core's.
    fn sold(&mut self, _sold: Sold) {}
    /// For a dummy ([`crate::dummy`]): the coin's last print and least order, or why it gets none.
    fn dummy_view(&self, _coin: Coin) -> Result<(Px, Usd), &'static str> {
        Err("pool")
    }
    /// For a trigger dummy ([`crate::trigger`]): the coin's move, if it is one now and the coin is of the pool.
    fn trigger_view(&self, _coin: Coin) -> Option<Fall> {
        None
    }
}

/// The trigger dummy of one print, once the core's acts have left.
pub fn triggers<C: Driven, M: Maker, P: Pulse>(
    hands: &mut Hands<M, P>,
    core: &C,
    ev: &Event,
    now: Tick,
) {
    let Event::Print(print) = ev else {
        return;
    };
    if hands.trigger_due(print.coin, now) {
        if let Some(fall) = core.trigger_view(print.coin) {
            hands.trigger(print.coin, fall, print.t_ms, now);
        }
    }
}

/// A print counted for the crowd dummies, before [`dummies`] reads the count.
pub fn crowd_counts<M: Maker, P: Pulse>(hands: &mut Hands<M, P>, ev: &Event) {
    if let Event::Print(p) = ev {
        hands.crowd_print(p.coin, p.t_ms, p.px, p.taker_buy);
    }
}

/// The crowd dummy of one print, after the notes' dummies: a stick's and a real order go first.
pub fn crowds<C: Driven, M: Maker, P: Pulse>(
    hands: &mut Hands<M, P>,
    core: &C,
    ev: &Event,
    now: Tick,
) {
    let Event::Print(p) = ev else {
        return;
    };
    if hands.crowd_due(p.coin, now) {
        hands.crowd_dummy(p.coin, core.dummy_view(p.coin), now);
    }
}

/// The dummies of one event's notes, once its acts have left: every 3 - 5 % stick, and every bounce with no entry.
pub fn dummies<C: Driven, M: Maker, P: Pulse>(
    hands: &mut Hands<M, P>,
    core: &C,
    out: &Out,
    now: Tick,
) {
    if !hands.has_dummies() {
        return;
    }
    for &note in out.notes() {
        let (coin, side, sig_ms, moment) = match note {
            Note::Stick {
                coin, side, sig_ms, ..
            } => (coin, side, sig_ms, Moment::Stick),
            Note::Bounce {
                coin,
                side,
                sig_ms,
                sent: Err(_),
                ..
            } => (coin, side, sig_ms, Moment::Bounce),
            _ => continue,
        };
        hands.dummy(coin, side, moment, sig_ms, core.dummy_view(coin), now);
    }
}

impl<D: Depth> Driven for Bot<D> {
    fn risk(&self) -> Risk {
        Bot::risk(self)
    }
    fn set_risk(&mut self, risk: Risk) {
        Bot::set_risk(self, risk);
    }
    fn set_last_id(&mut self, last: u32) {
        Bot::set_last_id(self, last);
    }
    fn dead(&self, id: OrderId) -> bool {
        Bot::dead(self, id)
    }
    fn dummy_view(&self, coin: Coin) -> Result<(Px, Usd), &'static str> {
        match self.pooled(coin) {
            None => Err("pool"),
            Some(_) if self.holds(coin) => Err("lot"),
            Some(view) => Ok(view),
        }
    }
    fn trigger_view(&self, coin: Coin) -> Option<Fall> {
        let (side, reference, extreme, last) = self.blow_of(coin, BLOW_PCT)?;
        let (_, min_usd) = self.pooled(coin)?;
        Some(Fall {
            side,
            reference,
            extreme,
            last,
            min_usd,
        })
    }
}

/// What leaves the turn for other threads.
pub trait Record {
    fn note(&mut self, note: Note, at: Ns);
    fn alarm(&mut self, what: Trouble, at: Ns);
    /// The state to write; `false` = not taken now, offered again.
    fn state(&mut self, state: &State) -> bool;
    /// [`Told::Listed`].
    fn listed(&mut self, _coin: Coin, _ms: i64, _on: bool, _at: Ns) {}
    /// [`Told::Dummy`].
    fn dummy(&mut self, _shot: Shot, _at: Ns) {}
    /// [`Told::Trigger`].
    fn trigger(&mut self, _shot: TrigShot, _at: Ns) {}
    /// [`Told::Own`].
    fn own(&mut self, _shot: OwnShot, _at: Ns) {}
    /// [`Told::Order`].
    fn order(&mut self, _shot: OrderShot, _at: Ns) {}
    /// Did the last write succeed? Entries wait while it did not.
    fn disk_ok(&mut self) -> bool {
        true
    }
}

pub struct Rig<C: Driven, M: Maker, P: Pulse> {
    pub core: C,
    pub hands: Hands<M, P>,
    out: Out,
    written: Risk,
}

/// Clock events one turn gives at most.
const CLOCKS: usize = 16;

impl<C: Driven, M: Maker, P: Pulse> Rig<C, M, P> {
    /// `saved` = the brake and the launch line as read from disk.
    pub fn new(mut core: C, hands: Hands<M, P>, saved: Risk) -> Rig<C, M, P> {
        core.set_risk(saved);
        core.set_last_id(hands.floor());
        Rig {
            core,
            hands,
            out: Out::default(),
            written: saved,
        }
    }

    /// One event of the feed (or the clock): the core's acts are on the wire when this returns. `mono` = the monotonic clock.
    pub fn event(&mut self, t: Timed, mono: Ns, record: &mut impl Record) {
        self.out.clear();
        self.core.on(t, &mut self.out);
        let now = Tick { at: t.at, mono };
        // every exit, cancel and question before any entry
        for first in [true, false] {
            for act in self.out.acts().filter(|a| urgent(a) == first) {
                self.hands.act(act, now);
            }
        }
        for &note in self.out.notes() {
            record.note(note, t.at);
        }
        if self.out.spilt {
            record.alarm(Trouble::Spilt, t.at);
        }
        crowd_counts(&mut self.hands, &t.ev);
        dummies(&mut self.hands, &self.core, &self.out, now);
        crowds(&mut self.hands, &self.core, &t.ev, now);
        triggers(&mut self.hands, &self.core, &t.ev, now);
    }

    /// Reads the hands, gives the core what they heard and what is due, and offers the state if it changed. Never waits.
    pub fn turn(&mut self, now: Tick, record: &mut impl Record) -> bool {
        self.hands.disk(record.disk_ok());
        let any = self.hands.poll(now);
        self.core.set_last_id(self.hands.floor());
        while let Some(told) = self.hands.told() {
            let ev = match told {
                Told::Answer(a) => Event::Answer(a),
                Told::Position {
                    coin,
                    side,
                    qty,
                    stamp_ms,
                    asked,
                } => Event::Position {
                    coin,
                    side,
                    qty,
                    stamp_ms,
                    asked,
                },
                Told::Sold(sold) => {
                    self.core.sold(sold);
                    continue;
                }
                Told::Alarm(what) => {
                    record.alarm(what, now.at);
                    continue;
                }
                Told::Listed { coin, ms, on } => {
                    record.listed(coin, ms, on, now.at);
                    continue;
                }
                Told::Dummy(shot) => {
                    record.dummy(shot, now.at);
                    continue;
                }
                Told::Trigger(shot) => {
                    record.trigger(shot, now.at);
                    continue;
                }
                Told::Own(shot) => {
                    record.own(shot, now.at);
                    continue;
                }
                Told::Order(shot) => {
                    record.order(shot, now.at);
                    continue;
                }
            };
            if let Told::Answer(a) = told {
                if let Some(why) = self.hands.why_held(a.id) {
                    self.core.held_back(a.id, why);
                }
                if let Some(usd) = self.hands.realized(a.id) {
                    self.core.realized(a.id, usd);
                }
            }
            self.event(Timed { at: now.at, ev }, now.mono, record);
            if let Told::Answer(a) = told {
                // only the core's word lets the count forget an order the exchange does not know
                if a.said == Said::Unknown && self.core.dead(a.id) {
                    self.hands.dead(a.id);
                }
            }
        }
        for _ in 0..CLOCKS {
            if self.core.deadline().is_none_or(|d| d > now.at) {
                break;
            }
            let clock = Timed {
                at: now.at,
                ev: Event::Clock,
            };
            self.event(clock, now.mono, record);
        }
        let risk = self.core.risk();
        if self.hands.checked() && (self.hands.unwritten() || risk != self.written) {
            let state = State {
                risk,
                ledger: *self.hands.ledger(),
                run: self.hands.run(),
                written_ms: now.at.div_euclid(NS_IN_MS),
                mark_ms: self.hands.mark_ms(),
            };
            if record.state(&state) {
                self.hands.written();
                self.written = risk;
            }
        }
        // last: the take and the closes of this turn are on their way
        self.hands.rest(now);
        any
    }
}
