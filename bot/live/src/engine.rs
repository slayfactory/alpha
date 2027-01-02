//! The first thread: read, parse, count each print once, ask the core, push records. After the start it allocates nothing
//! (`tests/no_alloc.rs`); a connection is made elsewhere and handed over ready.
//!
//! A millisecond is closed by the first connection that shows a later one: prints go to the core in the order first heard, and
//! the core judges a ms at the first print of a later one (spec 4.2), whichever connection brought it.

use crate::blind::{Blind, Census};
use crate::clock::{mono_ns, now_ns, pin, thread_cpu_ns};
use crate::conn::{Conn, Stamp};
use crate::core::{LiveCore, Sink};
use crate::ids::{Ids, Seen};
use crate::line::{Line, Waiting};
use crate::lines::{self, LineSec, Listen, Tally};
use crate::parse::{self, Parsed, Symbols, MAX_COINS};
use crate::pick::Tap;
use crate::ring::Producer;
use crate::sound::Sound;
use crate::trades::Row;
use alpha_bot::coin::Rules;
use alpha_bot::size::Risk;
use alpha_bot::types::{Act, Coin, Event, Note, Out, Print, Px, Timed, Why as WhyNot, NS_IN_MS};
use alpha_bot_hands::dummy::Shot;
use alpha_bot_hands::own::OwnShot;
use alpha_bot_hands::shots::OrderShot;
use alpha_bot_hands::trigger::TrigShot;
use alpha_bot_hands::Trouble;
use alpha_bot_hands::CLOCK_NS;
use alpha_bot_net::probe;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::sync::Mutex;

/// `lines split N`: a coin of no group.
const NO_GROUP: u8 = u8::MAX;
/// Lines at most.
const SLOTS: usize = 9;

/// A print at a hole's edge: its id, the exchange's ms and its price.
pub type Edge = (u64, i64, i64);

/// A hole not filled by another connection in this time is a lost print.
const HOLE_AFTER_NS: i64 = 2_000_000_000;
/// Clock events before one print or in one turn: the core serves one thing a call.
const CLOCKS: usize = 1_000;
/// The hands' two order connections and the account's stream.
const ORDER_LINKS: usize = 3;
/// A stop waits this long for what is under way; then the process ends, and its silent pulse hands the rest to the safety program.
const CLOSE_NS: i64 = 10_000_000_000;
/// How often the coins are counted by what holds them.
const CENSUS_NS: i64 = 60_000_000_000;
/// A connection that says nothing for this long, while another talks, is replaced.
const SILENT_NS: i64 = 15_000_000_000;
/// No word on any connection for this long: every one is replaced, and again after as long, until one talks.
const DEAF_NS: i64 = 5_000_000_000;
/// `lines_pick`: a place's new line is heard beside the old one this long before the old one goes.
const MOVE_NS: i64 = 3_000_000_000;
/// Prints the line lets go in one turn.
const RELEASED: usize = 4_096;
/// Reads of one connection in one turn: 256 KB of it ([`crate::conn`] takes 16 KB a read). With 64 a jam of 20 000 prints kept the
/// hands waiting 32 - 54 ms, with 16 it is 10 - 15 (the verifier, 1 January 2027); a burst of 500 is about 90 KB.
const READS: usize = 16;

/// What the other threads read and write.
#[derive(Default)]
pub struct Shared {
    pub stop: AtomicBool,
    /// Exchange's clock minus ours, ns.
    pub offset_ns: AtomicI64,
    /// A bit for each slot that needs a new connection.
    pub want: AtomicU32,
    pub again: AtomicU64,
    pub unknown: AtomicU64,
    pub bad: AtomicU64,
    /// Late prints older than the coin's newest: counted, not given to the core.
    pub withheld: AtomicU64,
    /// Prints the full delay line let go before their time.
    pub line_full: AtomicU64,
    /// Asked to stop: no new entry, and the run ends when nothing is held.
    pub closing: AtomicBool,
    /// The start is laid beside the account.
    pub settled: AtomicBool,
    /// Counts the readings of `exchangeInfo` that changed something.
    pub listed: AtomicU64,
    /// Coins left out of the pool that hold nothing of ours any more: the slow thread takes them off the feed.
    pub freed: Mutex<Vec<u16>>,
    /// Coins whose past closes are to be read again: after a silence every coin the core reads them of, printed ones first;
    /// after a hole its coin.
    pub wanted: Mutex<Vec<u16>>,
    /// The longest round trip an offset is taken from, ns; 0 = the clock is not judged.
    pub rtt_limit_ns: AtomicI64,
    /// The dry form: the clock's gate is judged and written, and holds nothing back.
    pub judged_only: AtomicBool,
    /// When the offset in use was read from a round trip within the limit, ns of our clock; 0 = never.
    pub offset_at_ns: AtomicI64,
    /// What that offset may be wrong by: half its round trip, ns.
    pub clock_error_ns: AtomicI64,
    /// Records the ring had no room for.
    pub ring_lost: AtomicU64,
    /// Of them the lines of holes: the comparison cannot do without them.
    pub holes_lost: AtomicU64,
    /// CPU time of the first thread, ns.
    pub engine_cpu_ns: AtomicI64,
}

/// Places of the core's table at most.
const ASKED_MOST: u16 = 4096;
pub const MARKET: u8 = 1;
pub const TAKER_BUY: u8 = 2;
pub const LATE: u8 = 4;

#[derive(Clone, Copy, Debug)]
pub struct PrintRec {
    pub coin: u16,
    pub slot: u8,
    pub flags: u8,
    pub px: i64,
    pub qty: i64,
    pub t_ms: i64,
    pub id: u64,
    /// When it was heard (the read's return), on the exchange's scale.
    pub heard_ns: i64,
    /// From the kernel's receive stamp to the end of the core's work on it.
    pub wait_ns: u32,
    /// The part of it inside our own thread: from the read's return.
    pub own_ns: u32,
    /// Ids not heard just before this one.
    pub gap: u32,
}

/// The words of an error, cut to fit a record; writing them allocates nothing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Why([u8; 80]);

impl Why {
    fn of(e: &std::io::Error) -> Why {
        let mut b = [0; 80];
        // A full buffer cuts the words, which is all the error here can be.
        let _ = write!(&mut b[..], "{e}");
        Why(b)
    }
}

impl std::fmt::Debug for Why {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let end = self.0.iter().position(|&c| c == 0).unwrap_or(self.0.len());
        f.write_str(&String::from_utf8_lossy(self.0.get(..end).unwrap_or(&[])))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkWhat {
    Up,
    Replaced,
    /// What ended it.
    Lost(Why),
    Silent,
}

#[derive(Clone, Copy, Debug)]
pub enum Rec {
    Print(PrintRec),
    /// A send, a fill or a closed piece.
    Row(Row),
    /// What one line of the feed brought in one second.
    Line(LineSec),
    /// `lines split N`: both lines of a group are gone, or one stands again. `spare`: they are gone and the `ours` line of
    /// `+ours` carries the group's coins, so they stay open.
    Group {
        group: u8,
        shut: bool,
        spare: bool,
        at_ns: i64,
    },
    /// No word on any connection: every one is being replaced.
    Deaf {
        secs: i64,
        at_ns: i64,
    },
    /// The delay line was full: so many prints since the last word of it left early.
    LineFull {
        prints: u64,
        at_ns: i64,
    },
    Link {
        slot: u8,
        what: LinkWhat,
        at_ns: i64,
    },
    /// The clock has opened or closed the entries; the quickest print of the last whole minute after its stamp.
    /// Dry: a minute in which the clock's gate would have been shut.
    WouldShut {
        quickest_ns: Option<i64>,
        error_ns: i64,
        at_ns: i64,
    },
    Clock {
        sound: bool,
        quickest_ns: Option<i64>,
        at_ns: i64,
    },
    Note {
        note: Note,
        /// The core's reason of a send refused `Blind`.
        why: Option<Blind>,
        at_ns: i64,
    },
    /// Ids of a coin are lost: the last print heard before them and the first after, `(id, T, price)`.
    Hole {
        coin: u16,
        from: Edge,
        to: Edge,
        at_ns: i64,
    },
    /// The brake and the launch rule have changed: to be written.
    Risk(Risk),
    Census {
        census: Census,
        at_ns: i64,
    },
    /// The hands' word of something a man must see.
    Alarm {
        what: Trouble,
        at_ns: i64,
    },
    /// How old the exchange's list of stops was.
    Listed {
        coin: Coin,
        ms: i64,
        on: bool,
        at_ns: i64,
    },
    /// A line of the record of dummies.
    Dummy {
        shot: Shot,
        at_ns: i64,
    },
    /// A line of the record of trigger dummies, or its send.
    Trigger {
        shot: TrigShot,
        at_ns: i64,
    },
    /// A line of the record of real orders, or its send.
    Order {
        shot: OrderShot,
        at_ns: i64,
    },
    /// The line of a lot's own stop.
    Own {
        shot: OwnShot,
        at_ns: i64,
    },
    /// The core asked what the account holds: the simulator keeps no account, so nothing answers.
    PositionAsked {
        coin: u16,
        at_ns: i64,
    },
}

/// From the slow thread.
pub enum Cmd {
    Link {
        slot: usize,
        conn: Box<Conn>,
    },
    /// `lines_pick`: a quicker line for the slot. Both are read until the new one has been heard for a while; one that dies
    /// meanwhile is let go and the old one stays.
    Move {
        slot: usize,
        conn: Box<Conn>,
    },
    /// The living list (В-409): the coin is left out of the pool, or is in it again.
    Out {
        coin: Coin,
        out: bool,
    },
    /// A new listing: it takes the next index of the table.
    Coin(Vec<u8>),
    /// `lines full+ours`: a new listing our rules never trade.
    Foreign(Coin),
    /// `lines split N`: a new listing's group.
    Group {
        coin: Coin,
        group: u8,
    },
    Rules {
        coin: Coin,
        rules: Rules,
        /// The price step of the day before yesterday stands.
        old: bool,
    },
    /// The past of every coin has been given.
    PastIn,
    /// `(open time, close)` of past minutes, asked for at `now_ms` of the exchange.
    Closes {
        coin: Coin,
        now_ms: i64,
        closes: Vec<(i64, Px)>,
    },
}

#[derive(Clone, Copy, Default)]
struct CoinFeed {
    ids: Ids,
    last_t: i64,
    open: u32,
    open_since: i64,
    /// The newest print heard.
    newest: Edge,
    /// The newest before the open gap, and the first after its last jump.
    before_gap: Edge,
    after_gap: Edge,
}

struct Hub<C> {
    sym: Symbols,
    coins: Box<[CoinFeed]>,
    /// Coins with a hole still open.
    holed: Vec<u16>,
    /// The dry run's delay line; without it a gap stops the coin's sends.
    line: Option<Line>,
    sound: Sound,
    core: C,
    risk: Option<Risk>,
    out: Out,
    ring: Producer<Rec>,
    shared: Arc<Shared>,
    /// Each slot's second; the second being counted, and where it ends on the exchange's scale, ns.
    tally: Box<[Tally]>,
    sec: i64,
    sec_end: i64,
    /// `lines full+ours`: slot 0 hears every contract.
    full: bool,
    /// Coins whose prints are dropped before the core: heard on the full line only.
    off: Box<[bool]>,
    /// `lines split N`: the groups (0 = no split) and each coin's; lines `2 g` and `2 g + 1` carry group `g`.
    groups: u8,
    group_of: Box<[u8]>,
    /// A bit for each group that has had a line, and for each whose coins are shut now.
    born: u32,
    shut: u32,
    /// `+ours`: the groups the `ours` line carries alone, and each group's prints it brought first in this second.
    bare: u32,
    spare_firsts: [u32; SLOTS / 2],
    /// `lines_pick`: the copies of a few coins' prints, written down for the chooser.
    tap: Option<Tap>,
}

/// The thread's log as the hands write it.
struct Ring<'a> {
    ring: &'a mut Producer<Rec>,
    shared: &'a Shared,
}

impl Ring<'_> {
    fn push(&mut self, r: Rec) {
        if !self.ring.push(r) {
            self.shared.ring_lost.fetch_add(1, Relaxed);
        }
    }
}

impl Sink for Ring<'_> {
    fn note(&mut self, note: Note, why: Option<Blind>, at: i64) {
        self.push(Rec::Note {
            note,
            why,
            at_ns: at,
        });
    }

    fn alarm(&mut self, what: Trouble, at: i64) {
        self.push(Rec::Alarm { what, at_ns: at });
    }

    fn dummy(&mut self, shot: Shot, at: i64) {
        self.push(Rec::Dummy { shot, at_ns: at });
    }

    fn trigger(&mut self, shot: TrigShot, at: i64) {
        self.push(Rec::Trigger { shot, at_ns: at });
    }

    fn own(&mut self, shot: OwnShot, at: i64) {
        self.push(Rec::Own { shot, at_ns: at });
    }

    fn order(&mut self, shot: OrderShot, at: i64) {
        self.push(Rec::Order { shot, at_ns: at });
    }

    fn listed(&mut self, coin: Coin, ms: i64, on: bool, at: i64) {
        self.push(Rec::Listed {
            coin,
            ms,
            on,
            at_ns: at,
        });
    }
}

impl<C: LiveCore> Hub<C> {
    fn push(&mut self, r: Rec) {
        if !self.ring.push(r) {
            self.shared.ring_lost.fetch_add(1, Relaxed);
        }
    }

    fn ask(&mut self, t: Timed) {
        self.out.clear();
        self.core.on(t, &mut self.out);
        if self.out.spilt {
            self.shared.stop.store(true, Relaxed);
        }
        // TK-1129 step (a): the acts of the core stay with its simulator; none leaves this process.
        for &note in self.out.notes() {
            let why = match note {
                Note::Bounce {
                    coin,
                    side,
                    sent: Err(WhyNot::Blind),
                    ..
                } => self.core.blind(coin, side),
                _ => None,
            };
            let record = Rec::Note {
                note,
                why,
                at_ns: t.at,
            };
            if !self.ring.push(record) {
                self.shared.ring_lost.fetch_add(1, Relaxed);
            }
        }
        for &act in self.out.acts() {
            if let Act::AskPosition { coin, .. } = act {
                if !self.ring.push(Rec::PositionAsked {
                    coin: coin.0,
                    at_ns: t.at,
                }) {
                    self.shared.ring_lost.fetch_add(1, Relaxed);
                }
            }
        }
        self.rows();
        let risk = self.core.risk();
        if risk != self.risk {
            self.risk = risk;
            if let Some(r) = risk {
                self.push(Rec::Risk(r));
            }
        }
    }

    fn turn(&mut self, at: i64) -> bool {
        let mut sink = Ring {
            ring: &mut self.ring,
            shared: &self.shared,
        };
        let any = self.core.turn(at, &mut sink);
        self.rows();
        any
    }

    /// The clock events that are due at `at`, before anything later.
    fn due(&mut self, at: i64) {
        for _ in 0..CLOCKS {
            if self.core.deadline().is_none_or(|d| d > at) {
                return;
            }
            self.ask(Timed {
                at,
                ev: Event::Clock,
            });
        }
    }

    fn message(&mut self, slot: u8, payload: &[u8], stamp: Stamp) -> bool {
        let t = match parse::frame(payload, &self.sym) {
            Parsed::Trade(t) => t,
            Parsed::Unknown => {
                self.shared.unknown.fetch_add(1, Relaxed);
                return false;
            }
            Parsed::Bad => {
                self.shared.bad.fetch_add(1, Relaxed);
                return false;
            }
            Parsed::Other => return false,
        };
        probe::mark(probe::PARSED);
        let road = stamp.rx_ns + self.shared.offset_ns.load(Relaxed);
        let road = road.saturating_sub(t.t_ms.saturating_mul(NS_IN_MS));
        if let Some(n) = self.tally.get_mut(usize::from(slot)) {
            n.print(lines::us(road), lines::us(stamp.got_ns - stamp.rx_ns));
        }
        if let Some(tap) = self.tap.as_mut() {
            tap.print(slot, t.coin, t.id, stamp.rx_ns);
        }
        if self.off.get(usize::from(t.coin)) == Some(&true) {
            return true;
        }
        let Some(c) = self.coins.get_mut(usize::from(t.coin)) else {
            return true;
        };
        let (gap, late) = match c.ids.see(t.id) {
            Seen::Again => {
                self.shared.again.fetch_add(1, Relaxed);
                return true;
            }
            Seen::New { gap } => (u32::try_from(gap).unwrap_or(u32::MAX), false),
            Seen::Late => (0, true),
        };
        if let Some(n) = self.tally.get_mut(usize::from(slot)) {
            n.first();
        }
        // `+ours`: the line after the groups' brought it; its group's `first_share` counts it too
        if self.groups > 0 && slot == 2 * self.groups {
            let group = self.group_of.get(usize::from(t.coin));
            if let Some(f) = group.and_then(|&g| self.spare_firsts.get_mut(usize::from(g))) {
                *f += 1;
            }
        }
        let mut opened = false;
        if gap > 0 {
            if c.open == 0 {
                c.open_since = stamp.got_ns;
                c.before_gap = c.newest;
                opened = true;
                if !self.holed.contains(&t.coin) && self.holed.len() < MAX_COINS {
                    self.holed.push(t.coin);
                }
            }
            c.open = c.open.saturating_add(gap);
            c.after_gap = (t.id, t.t_ms, t.px);
        }
        let mut filled = false;
        if late {
            filled = c.open == 1;
            c.open = c.open.saturating_sub(1);
        } else {
            c.newest = (t.id, t.t_ms, t.px);
        }
        let flags = (u8::from(t.market) * MARKET)
            | (u8::from(!t.buyer_maker) * TAKER_BUY)
            | (u8::from(late) * LATE);
        let now = now_ns();
        let w = Waiting {
            t_ms: t.t_ms,
            coin: t.coin,
            id: t.id,
            px: t.px,
            qty: t.qty,
            slot,
            flags,
            gap,
            got_ns: stamp.got_ns,
            wait_ns: now - stamp.rx_ns,
            own_ns: now - stamp.got_ns,
        };
        if let Some(line) = self.line.as_mut() {
            if let Some(first) = line.push(w) {
                self.shared.line_full.fetch_add(1, Relaxed);
                self.give(first);
            }
            return true;
        }
        // live: the coin sends nothing from the jump on, and this print is already judged so
        if opened {
            self.core.gap(Coin(t.coin), true);
        }
        let withheld = self.give(w);
        if late {
            if withheld
                && self
                    .coins
                    .get(usize::from(t.coin))
                    .is_some_and(|c| c.open > 0 || filled)
            {
                // a print the core will never see: as lost
                self.lose(t.coin, stamp.got_ns);
            } else if filled {
                self.core.gap(Coin(t.coin), false);
            }
        }
        true
    }

    /// One print to the core and to the record. `true` = a market print older than the coin's newest, not given.
    fn give(&mut self, w: Waiting) -> bool {
        let Some(c) = self.coins.get_mut(usize::from(w.coin)) else {
            return false;
        };
        let market = w.flags & MARKET != 0;
        let in_order = w.t_ms >= c.last_t;
        if in_order && market {
            c.last_t = w.t_ms;
        }
        let at = w.got_ns + self.shared.offset_ns.load(Relaxed);
        // the dry form's line too: `at` is when the print was heard, not when it left the line
        if market {
            self.sound.print(at - w.t_ms * NS_IN_MS);
        }
        let began = now_ns();
        if market {
            if in_order {
                self.core.stamp(w.t_ms);
                self.due(at);
                self.ask(Timed {
                    at,
                    ev: Event::Print(Print {
                        coin: Coin(w.coin),
                        px: w.px,
                        qty: w.qty,
                        t_ms: w.t_ms,
                        id: w.id,
                        taker_buy: w.flags & TAKER_BUY != 0,
                    }),
                });
            } else {
                self.shared.withheld.fetch_add(1, Relaxed);
            }
        }
        let spent = now_ns() - began;
        let ns = |before: i64| (before + spent).clamp(0, i64::from(u32::MAX)) as u32;
        self.push(Rec::Print(PrintRec {
            coin: w.coin,
            slot: w.slot,
            flags: w.flags,
            px: w.px,
            qty: w.qty,
            t_ms: w.t_ms,
            id: w.id,
            heard_ns: at,
            wait_ns: ns(w.wait_ns),
            own_ns: ns(w.own_ns),
            gap: w.gap,
        }));
        market && !in_order
    }

    /// Lets go what has waited its time. A gap of a coin holds its later prints, and the other coins' from the stamp of its last
    /// print before it on.
    fn release(&mut self, now: i64) -> bool {
        let mut any = false;
        for _ in 0..RELEASED {
            let Some(line) = self.line.as_mut() else {
                break;
            };
            let hold = line.hold_ns;
            let Some(&w) = line.first() else {
                break;
            };
            if now - w.got_ns < hold {
                break;
            }
            let held = self.holed.iter().any(|&coin| {
                self.coins.get(usize::from(coin)).is_some_and(|c| {
                    let (id, t_ms, _) = c.before_gap;
                    c.open > 0
                        && if coin == w.coin {
                            w.id > id
                        } else {
                            w.t_ms > t_ms
                        }
                })
            });
            if held {
                break;
            }
            line.pop();
            self.give(w);
            any = true;
        }
        any
    }

    fn is_shut(&self, coin: u16) -> bool {
        let group = self.group_of.get(usize::from(coin));
        group.is_some_and(|&g| g != NO_GROUP && self.shut & (1 << g) != 0)
    }

    /// `alive` = a bit for each group with a line of its own standing, `spare` = the `ours` line of `+ours` stands. A group
    /// that has lost both of its lines sends nothing until one stands again, unless the spare carries it; the prints lost
    /// meanwhile are then found by each coin's ids, as after any other gap. The other groups go on.
    fn groups_alive(&mut self, alive: u32, spare: bool, now: i64) {
        self.born |= alive;
        if spare {
            self.born |= (1 << self.groups) - 1;
        }
        let gone = self.born & !alive;
        let (shut, bare) = if spare { (0, gone) } else { (gone, 0) };
        let changed = shut ^ self.shut;
        let told = changed | (bare ^ self.bare);
        if told == 0 {
            return;
        }
        (self.shut, self.bare) = (shut, bare);
        for (coin, &group) in (0u16..).zip(self.group_of.iter()) {
            if group == NO_GROUP || changed & (1 << group) == 0 {
                continue;
            }
            // a hole still open holds the coin by itself
            let open = self
                .coins
                .get(usize::from(coin))
                .is_some_and(|c| c.open > 0);
            let on = shut & (1 << group) != 0;
            if on || !open {
                self.core.gap(Coin(coin), on);
            }
        }
        let at_ns = now + self.shared.offset_ns.load(Relaxed);
        for group in 0..self.groups {
            if told & (1 << group) != 0 {
                self.push(Rec::Group {
                    group,
                    shut: shut & (1 << group) != 0,
                    spare: bare & (1 << group) != 0,
                    at_ns,
                });
            }
        }
    }

    /// Ids of a coin are lost: it is blind for a warm-up, and no longer held by its gap.
    fn lose(&mut self, coin: u16, now: i64) {
        let Some(c) = self.coins.get_mut(usize::from(coin)) else {
            return;
        };
        c.open = 0;
        let (from, to) = (c.before_gap, c.after_gap);
        let at_ns = now + self.shared.offset_ns.load(Relaxed);
        self.core.hole(Coin(coin), at_ns);
        if !self.is_shut(coin) {
            self.core.gap(Coin(coin), false);
        }
        if self.core.reads_past(Coin(coin)).is_some() {
            if let Ok(mut wanted) = self.shared.wanted.lock() {
                if !wanted.contains(&coin) {
                    wanted.push(coin);
                }
            }
        }
        let line = Rec::Hole {
            coin,
            from,
            to,
            at_ns,
        };
        if !self.ring.push(line) {
            self.shared.ring_lost.fetch_add(1, Relaxed);
            self.shared.holes_lost.fetch_add(1, Relaxed);
        }
    }

    fn holes(&mut self, now: i64) {
        let after = self.line.as_ref().map_or(HOLE_AFTER_NS, |l| l.gap_ns);
        let mut i = 0;
        while let Some(&coin) = self.holed.get(i) {
            let Some(c) = self.coins.get(usize::from(coin)) else {
                break;
            };
            let (open, since) = (c.open, c.open_since);
            if open > 0 && now - since < after {
                i += 1;
                continue;
            }
            self.holed.swap_remove(i);
            if open > 0 {
                self.lose(coin, now);
            }
        }
    }

    /// The core's rows, to the record.
    fn rows(&mut self) {
        while let Some(r) = self.core.row() {
            self.push(Rec::Row(r));
        }
    }
}

#[derive(Default)]
struct Link {
    now: Option<Box<Conn>>,
    /// The replacement, until it has shown a print.
    next: Option<Box<Conn>>,
    heard_ns: i64,
    /// `next` is a quicker line, not a replacement: when it first showed a print, 0 = not yet.
    moving: bool,
    shown_ns: i64,
}

pub struct Engine<C> {
    hub: Hub<C>,
    links: Vec<Link>,
    cmds: Receiver<Cmd>,
    fds: Vec<libc::pollfd>,
    spin: bool,
    checked_ns: i64,
    counted_ns: i64,
    closing_since: i64,
    /// When any connection last said anything; 0 = none has yet.
    word_ns: i64,
    /// The clock's last judgement, live.
    sound: Option<bool>,
    /// The last minute written as one the gate would have been shut.
    shut_minute: i64,
    /// When every one was last asked anew.
    asked_ns: i64,
    /// Coins left out of the pool and still in the feed.
    leaving: Vec<u16>,
    /// Silences after which the closes have been asked.
    silences: u64,
    line_full: u64,
    move_ns: i64,
}

impl<C: LiveCore> Engine<C> {
    pub fn new(
        sym: Symbols,
        core: C,
        ring: Producer<Rec>,
        shared: Arc<Shared>,
        cmds: Receiver<Cmd>,
        conns: usize,
        spin: bool,
    ) -> Engine<C> {
        if let Ok(mut wanted) = shared.wanted.lock() {
            // no allocation on this thread when a hole or a silence asks
            wanted.reserve(usize::from(ASKED_MOST));
        }
        if let Ok(mut freed) = shared.freed.lock() {
            freed.reserve(MAX_COINS);
        }
        let risk = core.risk();
        Engine {
            hub: Hub {
                sym,
                coins: vec![CoinFeed::default(); MAX_COINS].into_boxed_slice(),
                holed: Vec::with_capacity(MAX_COINS),
                line: None,
                sound: Sound::default(),
                core,
                risk,
                out: Out::default(),
                ring,
                shared,
                tally: (0..conns).map(|_| Tally::default()).collect(),
                sec: 0,
                sec_end: 0,
                full: false,
                off: vec![false; MAX_COINS].into_boxed_slice(),
                groups: 0,
                group_of: vec![NO_GROUP; MAX_COINS].into_boxed_slice(),
                born: 0,
                shut: 0,
                bare: 0,
                spare_firsts: [0; SLOTS / 2],
                tap: None,
            },
            links: (0..conns).map(|_| Link::default()).collect(),
            cmds,
            fds: Vec::with_capacity(2 * conns + ORDER_LINKS),
            spin,
            checked_ns: 0,
            counted_ns: 0,
            closing_since: 0,
            word_ns: 0,
            sound: None,
            shut_minute: 0,
            asked_ns: 0,
            leaving: Vec::with_capacity(MAX_COINS),
            silences: 0,
            line_full: 0,
            move_ns: MOVE_NS,
        }
    }

    /// `lines_pick`.
    pub fn with_tap(mut self, tap: Tap) -> Engine<C> {
        self.hub.tap = Some(tap);
        self
    }

    /// The overlap of a move ([`MOVE_NS`]; the tests shorten it).
    pub fn with_move_ns(mut self, ns: i64) -> Engine<C> {
        self.move_ns = ns;
        self
    }

    /// The dry run: the prints wait in this line ([`crate::line`]).
    pub fn core(&self) -> &C {
        &self.hub.core
    }

    /// Every coin whose past the core reads, those that have printed first.
    fn want_past(&mut self) {
        let core = &self.hub.core;
        if let Ok(mut wanted) = self.hub.shared.wanted.lock() {
            wanted.clear();
            for printed in [true, false] {
                let coins = 0..ASKED_MOST;
                wanted.extend(coins.filter(|&c| core.reads_past(Coin(c)) == Some(printed)));
            }
        }
    }

    pub fn with_line(mut self, line: Line) -> Engine<C> {
        self.hub.line = Some(line);
        self
    }

    /// `lines full+ours`: slot 0 hears every contract, and the prints of `off` (those that are not ours) are dropped before the
    /// core.
    pub fn with_full(mut self, off: impl IntoIterator<Item = u16>) -> Engine<C> {
        self.hub.full = true;
        for coin in off {
            if let Some(o) = self.hub.off.get_mut(usize::from(coin)) {
                *o = true;
            }
        }
        self
    }

    /// `lines split N`, with `2 N` connections: lines `2 g` and `2 g + 1` carry the coins of group `g`, given as `(coin, g)`.
    /// One connection more (`+ours`) carries all of them.
    pub fn with_split(mut self, of: impl IntoIterator<Item = (u16, u8)>) -> Engine<C> {
        self.hub.groups = u8::try_from(self.links.len().min(SLOTS) / 2).unwrap_or(0);
        for (coin, group) in of {
            if let Some(g) = self.hub.group_of.get_mut(usize::from(coin)) {
                *g = group;
            }
        }
        self
    }

    /// The groups whose lines are gone are shut, those with a line again opened. The dry run's delay line holds its own gaps.
    fn watch_groups(&mut self) {
        if self.hub.groups == 0 || self.hub.line.is_some() {
            return;
        }
        let groups = usize::from(self.hub.groups);
        let (mut alive, mut spare) = (0, false);
        for (slot, link) in self.links.iter().enumerate() {
            if link.now.is_some() {
                if slot / 2 < groups {
                    alive |= 1 << (slot / 2);
                } else {
                    spare = true;
                }
            }
        }
        self.hub.groups_alive(alive, spare, now_ns());
    }

    /// Each line's second to the record; `at` is on the exchange's scale, in the second that begins.
    fn second(&mut self, at: i64) {
        // `first_all`: of all lines; of a group's line, of the group's two and of what `+ours` brought first for its coins
        let groups = usize::from(self.hub.groups);
        let total: u32 = self.hub.tally.iter().map(Tally::firsts).sum();
        let mut firsts = self.hub.spare_firsts;
        self.hub.spare_firsts = [0; SLOTS / 2];
        for (slot, n) in self.hub.tally.iter().enumerate().take(2 * groups) {
            if let Some(f) = firsts.get_mut(slot / 2) {
                *f += n.firsts();
            }
        }
        let mut slot = 0u8;
        for (n, l) in self.hub.tally.iter_mut().zip(&self.links) {
            let port = l.now.as_ref().map_or(0, |c| c.port());
            let group = usize::from(slot / 2);
            let (listen, first_all) = if group < groups {
                let of_group = firsts.get(group).copied().unwrap_or(0);
                (Listen::Group(slot / 2), of_group)
            } else if self.hub.full && slot == 0 {
                (Listen::Full, total)
            } else {
                (Listen::Ours, total)
            };
            if let Some(r) = n.take(self.hub.sec, slot, listen, port, first_all) {
                if !self.hub.ring.push(Rec::Line(r)) {
                    self.hub.shared.ring_lost.fetch_add(1, Relaxed);
                }
            }
            slot = slot.wrapping_add(1);
        }
        self.hub.sec = at.div_euclid(1_000_000_000);
        self.hub.sec_end = (self.hub.sec + 1) * 1_000_000_000;
    }

    fn link_event(hub: &mut Hub<C>, slot: usize, what: LinkWhat, now: i64) {
        if !matches!(what, LinkWhat::Up) {
            if let Some(n) = hub.tally.get_mut(slot) {
                n.change();
            }
        }
        let at_ns = now + hub.shared.offset_ns.load(Relaxed);
        hub.push(Rec::Link {
            slot: slot as u8,
            what,
            at_ns,
        });
    }

    fn command(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Out { coin, out } => self.leave(coin, out),
            Cmd::Coin(name) => {
                if let Some(i) = self.hub.sym.insert(&name) {
                    self.hub.core.coin(Coin(i), &name);
                }
            }
            Cmd::Foreign(coin) => {
                if let Some(o) = self.hub.off.get_mut(usize::from(coin.0)) {
                    *o = self.hub.full;
                }
            }
            Cmd::Group { coin, group } => {
                if let Some(g) = self.hub.group_of.get_mut(usize::from(coin.0)) {
                    *g = group;
                }
                if self.hub.is_shut(coin.0) {
                    self.hub.core.gap(coin, true);
                }
            }
            Cmd::Rules { coin, rules, old } => self.hub.core.rules(coin, rules, old),
            Cmd::PastIn => self.hub.core.past_in(),
            Cmd::Closes {
                coin,
                now_ms,
                closes,
            } => self.hub.core.past_closes(coin, now_ms, &closes),
            Cmd::Link { slot, mut conn } => {
                // what the subscriptions' wait read is no second's
                conn.take_read();
                let now = now_ns();
                if let Some(l) = self.links.get_mut(slot) {
                    if l.now.is_none() {
                        l.now = Some(conn);
                        l.heard_ns = now;
                        if self.word_ns == 0 {
                            self.word_ns = now;
                        }
                        Self::link_event(&mut self.hub, slot, LinkWhat::Up, now);
                    } else {
                        l.next = Some(conn);
                        l.moving = false;
                    }
                }
            }
            Cmd::Move { slot, conn } => {
                let waits = self
                    .links
                    .get(slot)
                    .map(|l| (l.now.is_none(), l.next.is_some()));
                match waits {
                    // no line stands: it is the line
                    Some((true, false)) => self.command(Cmd::Link { slot, conn }),
                    Some((false, false)) => {
                        if let Some(l) = self.links.get_mut(slot) {
                            let mut conn = conn;
                            conn.take_read();
                            l.next = Some(conn);
                            (l.moving, l.shown_ns) = (true, 0);
                        }
                    }
                    // a replacement is on its way: it goes first, and this one is let go
                    _ => {}
                }
            }
        }
    }

    fn leave(&mut self, coin: Coin, out: bool) {
        self.hub.core.set_out(coin, out);
        let at = self.leaving.iter().position(|&c| c == coin.0);
        match (out, at) {
            (true, None) if self.leaving.len() < self.leaving.capacity() => {
                self.leaving.push(coin.0)
            }
            (false, at) => {
                if let Some(at) = at {
                    self.leaving.swap_remove(at);
                }
                let off = self.hub.off.get_mut(usize::from(coin.0));
                let dropped = off.is_some_and(std::mem::take);
                // one that never left the feed, and whose prints were not dropped, keeps what it knows of them
                if at.is_none() || dropped {
                    self.hub.core.renew(coin);
                    self.hub.holed.retain(|&c| c != coin.0);
                    if let Some(c) = self.hub.coins.get_mut(usize::from(coin.0)) {
                        *c = CoinFeed::default();
                    }
                }
            }
            _ => {}
        }
    }

    /// The left-out coins with nothing of ours any more, told to the slow thread.
    fn let_go(&mut self) {
        if self.leaving.is_empty() || !self.hub.core.settled() {
            return;
        }
        let core = &self.hub.core;
        let (full, off, holed) = (self.hub.full, &mut self.hub.off, &mut self.hub.holed);
        let coins = &mut self.hub.coins;
        if let Ok(mut freed) = self.hub.shared.freed.lock() {
            self.leaving.retain(|&c| {
                let stays = core.busy(Coin(c)) || freed.len() == freed.capacity();
                if !stays {
                    freed.push(c);
                    // the full line goes on hearing it: dropped from here on, its open gap with it
                    if full {
                        if let Some(o) = off.get_mut(usize::from(c)) {
                            *o = true;
                        }
                        holed.retain(|&h| h != c);
                        if let Some(feed) = coins.get_mut(usize::from(c)) {
                            feed.open = 0;
                        }
                    }
                }
                stays
            });
        }
    }

    /// The clock's gate, by the feed's word and the offset's age.
    fn judge_clock(&mut self, now: i64) {
        let offset = self.hub.shared.offset_ns.load(Relaxed);
        self.hub.core.offset(offset);
        if self.hub.shared.rtt_limit_ns.load(Relaxed) > 0 {
            let offset_at = self.hub.shared.offset_at_ns.load(Relaxed);
            let error = self.hub.shared.clock_error_ns.load(Relaxed);
            let (sound, quickest_ns) = self.hub.sound.judge(now, offset_at, error);
            self.hub.core.clock(sound, error);
            if self.hub.shared.judged_only.load(Relaxed) {
                // each minute the gate would have been shut, by the feed's word or by the hands' own limit
                let minute = now / 60_000_000_000;
                if (!sound || error > CLOCK_NS) && minute != self.shut_minute {
                    self.shut_minute = minute;
                    let at_ns = now + self.hub.shared.offset_ns.load(Relaxed);
                    self.hub.push(Rec::WouldShut {
                        quickest_ns,
                        error_ns: error,
                        at_ns,
                    });
                }
            } else if self.sound != Some(sound) {
                self.sound = Some(sound);
                let at_ns = now + self.hub.shared.offset_ns.load(Relaxed);
                self.hub.push(Rec::Clock {
                    sound,
                    quickest_ns,
                    at_ns,
                });
            }
        } else {
            // not judged (dry, and the tests' made time): live settings always give a limit
            let error = self.hub.shared.clock_error_ns.load(Relaxed);
            self.hub.core.clock(true, error);
        }
    }

    /// One turn over every connection. `true` = something had come.
    pub fn step(&mut self) -> bool {
        while let Ok(cmd) = self.cmds.try_recv() {
            self.command(cmd);
        }
        if self.hub.sec_end == 0 {
            // the first turn: nothing is counted yet, the second is named
            self.second(now_ns() + self.hub.shared.offset_ns.load(Relaxed));
        }
        let mut any = false;
        for (slot, link) in self.links.iter_mut().enumerate() {
            let hub = &mut self.hub;
            if let Some(next) = link.next.as_mut() {
                let mut ready = false;
                let mut r = next.poll(|p, s| ready |= hub.message(slot as u8, p, s));
                let mut came = matches!(r, Ok(true));
                // a moving line is read as a standing one is: it is to be level with the old one at the end
                for _ in 1..READS {
                    if !(link.moving && matches!(r, Ok(true))) {
                        break;
                    }
                    r = next.poll(|p, s| ready |= hub.message(slot as u8, p, s));
                    came |= matches!(r, Ok(true));
                }
                if came {
                    any = true;
                    self.word_ns = now_ns();
                }
                // a print and the end of the connection in one read: dead already
                if r.is_err() {
                    link.next = None;
                    // a quicker line that dies on the way takes nothing with it
                    if !std::mem::take(&mut link.moving) {
                        hub.shared.want.fetch_or(1 << slot, Relaxed);
                    }
                } else if ready && !link.moving {
                    link.now = link.next.take();
                    link.heard_ns = now_ns();
                    Self::link_event(hub, slot, LinkWhat::Replaced, link.heard_ns);
                } else if ready && link.shown_ns == 0 {
                    link.shown_ns = now_ns();
                }
            }
            // Until it has no more: the next connection says the same prints, and its copies of all of them are not to stand
            // before the end of what this one has said.
            let (mut came, mut lost, mut drained) = (false, None, false);
            if let Some(c) = link.now.as_mut() {
                for _ in 0..READS {
                    match c.poll(|p, s| {
                        hub.message(slot as u8, p, s);
                    }) {
                        Ok(true) => came = true,
                        Ok(false) => {
                            // nothing at all: the receive path is gone through, so a silence does not make it cold
                            if !came {
                                c.dry(|p| {
                                    std::hint::black_box(parse::frame(p, &hub.sym));
                                });
                            }
                            drained = true;
                            break;
                        }
                        Err(e) => {
                            lost = Some(e);
                            break;
                        }
                    }
                }
            }
            if came {
                any = true;
                link.heard_ns = now_ns();
                self.word_ns = link.heard_ns;
                if let (Some(c), Some(n)) = (link.now.as_mut(), hub.tally.get_mut(slot)) {
                    n.bytes(c.take_read());
                }
            }
            if let Some(e) = lost {
                link.now = link.next.take();
                // a quicker line on its way stands in at once: no other is asked for
                if !(std::mem::take(&mut link.moving) && link.now.is_some()) {
                    hub.shared.want.fetch_or(1 << slot, Relaxed);
                }
                Self::link_event(hub, slot, LinkWhat::Lost(Why::of(&e)), now_ns());
            }
            // the old line down: only after the new one was heard beside it, and with nothing of the old one left unread
            if link.moving && link.next.is_some() && link.shown_ns > 0 {
                let over = now_ns() - link.shown_ns;
                if over >= self.move_ns && (drained || over >= 10 * self.move_ns) {
                    link.moving = false;
                    link.now = link.next.take();
                    link.heard_ns = now_ns();
                    if let Some(c) = link.now.as_mut() {
                        c.take_read();
                    }
                    Self::link_event(hub, slot, LinkWhat::Replaced, link.heard_ns);
                }
            }
        }
        // before any act of the clock: a cut group's coins are silent for want of a line, not of trades
        self.watch_groups();
        self.hub.core.wall_read(mono_ns());
        let now = now_ns();
        let at = now + self.hub.shared.offset_ns.load(Relaxed);
        if at >= self.hub.sec_end {
            self.second(at);
        }
        any |= self.hub.release(now);
        self.hub.due(at);
        any |= self.hub.turn(at);
        if now - self.checked_ns > 100 * NS_IN_MS {
            self.checked_ns = now;
            self.hub.holes(now);
            self.let_go();
            let settled = self.hub.core.settled();
            self.hub.shared.settled.store(settled, Relaxed);
            if self.hub.shared.closing.load(Relaxed) {
                if self.closing_since == 0 {
                    self.closing_since = now;
                }
                if self.hub.core.close_down() || now - self.closing_since > CLOSE_NS {
                    self.hub.shared.stop.store(true, Relaxed);
                }
            }
            // an account that is not ours: nothing is sent, and the program ends
            if self.hub.core.refused() {
                self.hub.shared.stop.store(true, Relaxed);
            }
            let talking = self
                .links
                .iter()
                .any(|l| l.now.is_some() && now - l.heard_ns < 1_000 * NS_IN_MS);
            if let Some(tap) = &self.hub.tap {
                for (slot, l) in self.links.iter().enumerate() {
                    tap.stands(slot, l.now.as_ref().map(|c| c.peer()));
                }
            }
            for (slot, l) in self.links.iter_mut().enumerate() {
                if talking && l.now.is_some() && now - l.heard_ns > SILENT_NS {
                    l.now = None;
                    if std::mem::take(&mut l.moving) {
                        l.now = l.next.take();
                        l.heard_ns = now;
                    }
                    if l.now.is_none() {
                        self.hub.shared.want.fetch_or(1 << slot, Relaxed);
                    }
                    Self::link_event(&mut self.hub, slot, LinkWhat::Silent, now);
                }
            }
            let deaf = self.word_ns > 0 && now - self.word_ns > DEAF_NS;
            if deaf && now - self.asked_ns >= DEAF_NS {
                self.asked_ns = now;
                let all = (1u32 << self.links.len().min(31)) - 1;
                self.hub.shared.want.fetch_or(all, Relaxed);
                self.hub.push(Rec::Deaf {
                    secs: (now - self.word_ns) / 1_000_000_000,
                    at_ns: now + self.hub.shared.offset_ns.load(Relaxed),
                });
            }
            self.judge_clock(now);
            // once the feed is heard again: the closes must reach the minute the listening began in
            let silences = self.hub.core.silences();
            if silences != self.silences && self.hub.core.heard() {
                self.silences = silences;
                self.want_past();
            }
            let full = self.hub.shared.line_full.load(Relaxed);
            if full > self.line_full {
                let prints = full - std::mem::replace(&mut self.line_full, full);
                self.hub.push(Rec::LineFull {
                    prints,
                    at_ns: now + self.hub.shared.offset_ns.load(Relaxed),
                });
            }
            self.hub
                .shared
                .engine_cpu_ns
                .store(thread_cpu_ns(), Relaxed);
            if now - self.counted_ns >= CENSUS_NS {
                if let Some(census) = self.hub.core.census() {
                    self.counted_ns = now;
                    let at_ns = now + self.hub.shared.offset_ns.load(Relaxed);
                    self.hub.push(Rec::Census { census, at_ns });
                }
            }
        }
        any
    }

    /// Sleeps until a socket has something, or 1 ms.
    fn wait(&mut self) {
        self.fds.clear();
        for l in &self.links {
            for c in [&l.now, &l.next].into_iter().flatten() {
                self.fds.push(libc::pollfd {
                    fd: c.fd(),
                    events: libc::POLLIN,
                    revents: 0,
                });
            }
        }
        self.hub.core.waits(&mut self.fds);
        // SAFETY: the array is live and as long as said.
        unsafe { libc::poll(self.fds.as_mut_ptr(), self.fds.len() as libc::nfds_t, 1) };
    }

    /// Until `shared.stop`. Gives the core back.
    pub fn run(mut self, cpu: Option<usize>) -> C {
        if let Some(c) = cpu {
            if let Err(e) = pin(c) {
                eprintln!("pin to cpu {c}: {e}");
            }
        }
        while !self.hub.shared.stop.load(Relaxed) {
            if !self.step() {
                if self.spin {
                    std::hint::spin_loop();
                } else {
                    self.wait();
                }
            }
        }
        // the last second, begun and not ended
        self.second(now_ns() + self.hub.shared.offset_ns.load(Relaxed));
        self.hub
            .shared
            .engine_cpu_ns
            .store(thread_cpu_ns(), Relaxed);
        self.hub.core
    }
}

#[cfg(test)]
mod tests;
