//! The deciding thread's turn: the hands' answers to the core, the core's acts to the hands, the core's clock, the state to the disk.

use alpha_bot::main_loop::{Bot, Core, Depth};
use alpha_bot::size::Risk;
use alpha_bot::types::{Event, Note, Ns, Out, Timed};
use alpha_bot_wire::send::urgent;

use crate::link::Maker;
use crate::pulse::Pulse;
use crate::state::State;
use crate::{Hands, Told, Trouble};

/// What the hands need of the core besides its events.
pub trait Driven: Core {
    fn risk(&self) -> Risk;
    fn set_risk(&mut self, risk: Risk);
    fn set_last_id(&mut self, last: u32);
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
}

/// What leaves the turn for other threads.
pub trait Record {
    fn note(&mut self, note: Note, at: Ns);
    fn alarm(&mut self, what: Trouble, at: Ns);
    /// The state to write.
    fn state(&mut self, state: &State) -> Offered;
}

/// What became of a state offered to the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offered {
    Taken,
    /// Not now: it is offered again.
    Busy,
    /// A write has failed: the file on disk is old. Nothing more is opened.
    Broken,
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

    /// One event of the feed (or the clock): the core's acts are on the wire when this returns.
    pub fn event(&mut self, t: Timed, record: &mut impl Record) {
        self.out.clear();
        self.core.on(t, &mut self.out);
        // every exit, cancel and question before any entry
        for first in [true, false] {
            for act in self.out.acts().filter(|a| urgent(a) == first) {
                self.hands.act(act, t.at);
            }
        }
        for &note in self.out.notes() {
            record.note(note, t.at);
        }
        if self.out.spilt {
            record.alarm(Trouble::Spilt, t.at);
        }
    }

    /// Reads the hands, gives the core what they heard and what is due, and offers the state if it changed. Never waits.
    pub fn turn(&mut self, now: Ns, record: &mut impl Record) -> bool {
        let any = self.hands.poll(now);
        self.core.set_last_id(self.hands.floor());
        while let Some(told) = self.hands.told() {
            match told {
                Told::Answer(a) => self.event(
                    Timed {
                        at: now,
                        ev: Event::Answer(a),
                    },
                    record,
                ),
                Told::Alarm(what) => record.alarm(what, now),
                Told::Position {
                    coin,
                    side,
                    qty,
                    stamp_ms,
                    asked,
                } => self.event(
                    Timed {
                        at: now,
                        ev: Event::Position {
                            coin,
                            side,
                            qty,
                            stamp_ms,
                            asked,
                        },
                    },
                    record,
                ),
                Told::Closed(usd) => {
                    let mut risk = self.core.risk();
                    // price only: the fees of a restart's closes are not counted
                    risk.brake
                        .closed(usd, alpha_bot::size::Settings::default().deposit);
                    self.core.set_risk(risk);
                }
            }
        }
        for _ in 0..CLOCKS {
            if self.core.deadline().is_none_or(|d| d > now) {
                break;
            }
            self.event(
                Timed {
                    at: now,
                    ev: Event::Clock,
                },
                record,
            );
        }
        let risk = self.core.risk();
        if self.hands.desk.settle.dirty || risk != self.written {
            let state = State {
                risk,
                ledger: *self.hands.ledger(),
            };
            match record.state(&state) {
                Offered::Taken => {
                    self.hands.desk.settle.dirty = false;
                    self.written = risk;
                }
                Offered::Busy => {}
                Offered::Broken => self.hands.disk_broken(),
            }
        }
        any
    }
}
