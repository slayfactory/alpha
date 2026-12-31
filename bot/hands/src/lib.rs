//! TK-1129: the bot's hands. [`Hands`] takes the core's [`Act`]s and gives its [`Answer`]s, on the deciding thread, without a wait and,
//! after the start, without an allocation. `kb/task/TK-1129/hands.md` says what holds and what only live orders can show.
//!
//! - **Two order connections**, both logged on and pinged: the first carries, the second stands warm. A connection is *suspect* while a
//!   request on it has no reply for [`STUCK_NS`] or nothing has come for [`QUIET_NS`]: acts go by the other one. Silent for
//!   [`DEAD_NS`], or a read or a write that fails: it is dropped and made again. The orders whose requests have had no reply for
//!   [`STUCK_NS`], or had none when their connection was dropped, are asked about on the other one, closes first.
//! - **The account's stream** by listen key; after it is (re)opened: the trades, then the open orders, then `order.status`.
//! - **Entries wait** while anything is not as assumed: a stop code, a limit's hold, a start not yet laid beside the exchange
//!   ([`start`]), no stream, no guard. Exits, cancels and questions go whenever a connection takes them.
//! - An act not sent is answered `Said::Rejected`: -1015 for a limit's hold, [`BLOCKED`] otherwise.

use alpha_bot::types::{
    Act, Answer, Coin, Kind, Ns, Order, OrderId, Qty, Said, Side, Usd, NS_IN_MS,
};
use alpha_bot_wire::recover::{self, List};
use alpha_bot_wire::send::REQUEST_MAX;
use alpha_bot_wire::{Account, ClientId, Coins, Heard, Hearer, Limits, Setup, Writer};

pub mod keys;
pub mod ledger;
pub mod link;
pub mod pulse;
pub mod real;
pub mod rig;
pub mod start;
pub mod state;

use ledger::{Ledger, Row};
use link::{Got, Link, Maker, Text, Want};
use pulse::{Beat, Pulse, Reply};
use start::{Difference, Settle};

/// A request with no reply for this long makes its connection suspect.
pub const STUCK_NS: Ns = 500 * NS_IN_MS;
/// Nothing from a connection for this long (it is pinged every [`PING_NS`]): suspect.
pub const QUIET_NS: Ns = 2_500 * NS_IN_MS;
/// Nothing for this long, or a request unanswered this long: the connection is dropped.
pub const DEAD_NS: Ns = 4_000 * NS_IN_MS;
pub const PING_NS: Ns = 1_000 * NS_IN_MS;
/// Between two tries of what failed.
const RETRY_NS: Ns = 200 * NS_IN_MS;
/// The listen key lives 60 min; a second `start` prolongs it.
const KEY_NS: Ns = 30 * 60 * 1_000 * NS_IN_MS;
/// The code of an act the hands would not or could not send.
pub const BLOCKED: i32 = 0;
/// Order numbers of the hands' own closes at a start stay under this many above the last known; the core's begin after it.
pub const ID_GAP: u32 = 1_000;
const WAITING: usize = 64;
const TOLD: usize = 256;
/// Questions about a position under way at once; the core asks again by its own clock.
const ASKED: usize = 16;

/// Something a man must see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// A code after which nothing is opened.
    Stop(i32),
    /// An order or a fill that the bot did not make.
    Foreign(Option<Coin>),
    /// The start's lists are not what the disk says.
    Differs(Difference),
    Unreadable,
    /// An order connection (0, 1) or the stream (2) was dropped.
    Lost(usize),
    /// An act that cannot be written.
    Unsendable(OrderId),
    /// The safety program has fired: the bot sends nothing more.
    Fired,
    /// The bot stalled, or the guard is gone.
    Fenced,
    /// The state could not be written.
    Disk,
    /// A fixed table is full: the hands' count is not to be trusted.
    Spilt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Answer(Answer),
    Alarm(Trouble),
    /// The $ result of a close the hands made themselves at a start: the brake takes it (16A.14).
    Closed(Usd),
    /// The answer to the core's [`Act::AskPosition`], from the positions list.
    Position {
        coin: Coin,
        side: Side,
        qty: Qty,
        stamp_ms: i64,
        /// When the list that answers was asked for, by our clock.
        asked: Ns,
    },
}

#[derive(Clone, Copy)]
struct Seat {
    ready: bool,
    /// Asked of the maker, not yet come.
    wanted: bool,
    retry: Ns,
    heard: Ns,
    pinged: Ns,
    /// Requests without a reply.
    waiting: [Waiting; WAITING],
}

#[derive(Clone, Copy)]
struct Waiting {
    /// The request's kind as its id writes it; 0 = the row is free.
    letter: u8,
    id: u32,
    at: Ns,
    /// Already asked about.
    asked: bool,
}

const NOTHING: Waiting = Waiting {
    letter: 0,
    id: 0,
    at: 0,
    asked: false,
};

const SEAT: Seat = Seat {
    ready: false,
    wanted: false,
    retry: 0,
    heard: 0,
    pinged: 0,
    waiting: [NOTHING; WAITING],
};

impl Seat {
    fn waits(&mut self, letter: u8, id: u32, at: Ns) {
        let free = self
            .waiting
            .iter_mut()
            .min_by_key(|w| (w.letter != 0, w.at));
        if let Some(w) = free {
            *w = Waiting {
                letter,
                id,
                at,
                asked: false,
            };
        }
    }

    fn replied(&mut self, doc: &[u8]) {
        let Some(rest) = doc.strip_prefix(b"{\"id\":\"") else {
            return;
        };
        let Some((&letter, digits)) = rest.split_first() else {
            return;
        };
        let id = digits
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .fold(0_u32, |n, &b| {
                n.wrapping_mul(10).wrapping_add(u32::from(b - b'0'))
            });
        for w in &mut self.waiting {
            if w.letter == letter && w.id == id {
                *w = NOTHING;
            }
        }
    }

    fn oldest(&self) -> Option<Ns> {
        self.waiting
            .iter()
            .filter(|w| w.letter != 0)
            .map(|w| w.at)
            .min()
    }

    fn age(&self, now: Ns) -> Ns {
        self.oldest().map_or(0, |at| now - at)
    }

    fn suspect(&self, now: Ns) -> bool {
        self.age(now) > STUCK_NS || now - self.heard > QUIET_NS
    }
}

/// All but the links and the hearer, so that a message can be heard while its link is read.
struct Desk<M: Maker, P: Pulse> {
    writer: Writer,
    coins: Coins,
    limits: Limits,
    maker: M,
    pulse: P,
    ledger: Ledger,
    seats: [Seat; 2],
    primary: usize,
    stream_up: bool,
    stream_asked: bool,
    stream_heard: Ns,
    stream_pinged: Ns,
    stream_retry: Ns,
    key_asked: Ns,
    stopped: bool,
    disk_broken: bool,
    settle: Settle,
    last_beat: Ns,
    /// The last word of the guard.
    guard_said: Ns,
    fenced: bool,
    fired: bool,
    guard_gone: bool,
    told: [Told; TOLD],
    head: usize,
    len: usize,
    out: Vec<u8>,
    /// Entries are held by the program that carries the hands: its past is not in, or it is stopping.
    held: bool,
    /// [`Act::AskPosition`]s under way: (coin, side, coins the list has shown).
    positions_asked: [Option<(Coin, Side, Qty)>; ASKED],
    /// When the last positions list was asked for.
    positions_sent: Ns,
}

pub struct Hands<M: Maker, P: Pulse> {
    hearer: Hearer,
    links: [Option<M::Link>; 2],
    stream: Option<M::Link>,
    desk: Desk<M, P>,
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// `start` = the number of this run (seconds of its start); `saved` = the state read from disk, `None` with no file.
    pub fn new(
        start: u64,
        account: Account,
        coins: Coins,
        maker: M,
        pulse: P,
        saved: Option<state::State>,
    ) -> Hands<M, P> {
        let mut writer = Writer::new(start, account);
        let mut hearer = Hearer::new(start, coins.clone());
        let ledger = saved.map_or_else(Ledger::default, |s| s.ledger);
        for r in ledger.open() {
            let client = ClientId {
                start: r.start,
                n: r.id,
            };
            writer.adopt(OrderId(r.id), client);
            hearer.adopt(OrderId(r.id), client);
        }
        Hands {
            hearer,
            links: [None, None],
            stream: None,
            desk: Desk {
                writer,
                coins,
                limits: Limits::new(Default::default()),
                maker,
                pulse,
                ledger,
                seats: [SEAT; 2],
                primary: 0,
                stream_up: false,
                stream_asked: false,
                stream_heard: 0,
                stream_pinged: 0,
                stream_retry: 0,
                key_asked: Ns::MIN / 2,
                stopped: false,
                disk_broken: false,
                settle: Settle::new(ledger),
                last_beat: Ns::MIN / 2,
                guard_said: Ns::MIN / 2,
                fenced: false,
                fired: false,
                guard_gone: false,
                told: [Told::Alarm(Trouble::Spilt); TOLD],
                head: 0,
                len: 0,
                out: Vec::with_capacity(REQUEST_MAX),
                held: false,
                positions_asked: [None; ASKED],
                positions_sent: 0,
            },
        }
    }

    pub fn ledger(&self) -> &Ledger {
        &self.desk.ledger
    }

    pub fn coins(&self) -> &Coins {
        &self.desk.coins
    }

    /// The core numbers its new orders after this.
    pub fn floor(&self) -> u32 {
        self.desk.settle.floor
    }

    /// A write of the state failed: what is on disk is old, so nothing more is opened.
    pub fn disk_broken(&mut self) {
        if !self.desk.disk_broken {
            self.desk.disk_broken = true;
            self.desk.tell(Told::Alarm(Trouble::Disk));
        }
    }

    /// No entry goes out while held; exits, cancels and questions do.
    pub fn hold_entries(&mut self, held: bool) {
        self.desk.held = held;
    }

    /// Is the start laid beside the exchange?
    pub fn settled(&self) -> bool {
        self.desk.settle.settled()
    }

    /// The connections that stand, for a poll set.
    pub fn each_link(&self, mut f: impl FnMut(&M::Link)) {
        for link in self.links.iter().chain([&self.stream]).flatten() {
            f(link);
        }
    }

    /// May an entry go out at `now`?
    pub fn open_for_entries(&self, now: Ns) -> bool {
        let d = &self.desk;
        let guard = !d.pulse.guarded()
            || (!d.guard_gone && !d.fenced && now - d.guard_said < pulse::SILENCE_NS);
        !d.held
            && !d.stopped
            && !d.disk_broken
            && !d.fired
            && d.settle.settled()
            && d.stream_up
            && guard
    }

    /// What has been told since the last call.
    pub fn told(&mut self) -> Option<Told> {
        let d = &mut self.desk;
        if d.len == 0 {
            return None;
        }
        let told = d.told.get(d.head).copied();
        d.head = (d.head + 1) % TOLD;
        d.len -= 1;
        told
    }

    /// One act of the core, on the wire before this returns. `now` is the exchange's time as the bot reckons it.
    pub fn act(&mut self, act: &Act, now: Ns) {
        let now_ms = now.div_euclid(NS_IN_MS);
        if let Act::AskPosition { coin, side, .. } = *act {
            // a list of the account: taken with the next round, whatever else holds
            let asked = &mut self.desk.positions_asked;
            if !asked.iter().flatten().any(|a| a.0 == coin && a.1 == side) {
                if let Some(free) = asked.iter_mut().find(|a| a.is_none()) {
                    *free = Some((coin, side, 0));
                    self.desk.settle.recover = true;
                }
            }
            return;
        }
        self.desk.watch_guard(now);
        if self.desk.fired || self.desk.fenced {
            self.desk.refuse(act, now_ms, BLOCKED);
            return;
        }
        let entry = matches!(
            act,
            Act::Send(Order {
                kind: Kind::Entry,
                ..
            })
        );
        if entry && !self.open_for_entries(now) {
            self.desk.refuse(act, now_ms, BLOCKED);
            return;
        }
        if !self.desk.limits.take(act, now_ms) {
            self.desk.refuse(act, now_ms, -1015);
            return;
        }
        self.put(act, now);
    }

    /// Writes and sends, by the other connection if the first will not take it: a write that failed reached no one whole.
    fn put(&mut self, act: &Act, now: Ns) {
        let (letter, id) = match *act {
            Act::Send(o) => (b'n', o.id),
            Act::Cancel { id, .. } => (b'x', id),
            Act::Ask { id, .. } => (b'q', id),
            // answered from a list, never written
            Act::AskPosition { .. } => return,
        };
        let now_ms = now.div_euclid(NS_IN_MS);
        let ms = u64::try_from(now_ms).unwrap_or(0);
        if self
            .desk
            .writer
            .act(act, &self.desk.coins, ms, &mut self.desk.out)
            .is_err()
        {
            self.desk.tell(Told::Alarm(Trouble::Unsendable(id)));
            self.desk.refuse(act, now_ms, BLOCKED);
            return;
        }
        for _ in 0..2 {
            let Some(i) = self.route(alpha_bot_wire::send::urgent(act), now) else {
                break;
            };
            let Some(link) = self.links.get_mut(i).and_then(Option::as_mut) else {
                break;
            };
            if link.send(&self.desk.out).is_ok() {
                if let Some(seat) = self.desk.seats.get_mut(i) {
                    seat.waits(letter, id.0, now);
                }
                self.desk.primary = i;
                let start = self.desk.writer.start();
                self.desk.ledger.acted(act, start);
                self.desk.settle.dirty = true;
                return;
            }
            self.drop_seat(i, now);
            // the other write used the buffer
            let _ = self
                .desk
                .writer
                .act(act, &self.desk.coins, ms, &mut self.desk.out);
        }
        self.desk.refuse(act, now_ms, BLOCKED);
    }

    /// The connection an act goes by: the first that is not suspect; an exit, a cancel and a question by a suspect one rather than none.
    fn route(&self, urgent: bool, now: Ns) -> Option<usize> {
        let p = self.desk.primary;
        let ready = |i: usize| {
            self.links.get(i).is_some_and(Option::is_some)
                && self.desk.seats.get(i).is_some_and(|s| s.ready)
        };
        let good = |i: usize| ready(i) && !self.desk.seats.get(i).is_none_or(|s| s.suspect(now));
        [p, 1 - p].into_iter().find(|&i| good(i)).or_else(|| {
            urgent
                .then(|| [p, 1 - p].into_iter().find(|&i| ready(i)))
                .flatten()
        })
    }

    /// Reads all that has come, keeps the connections, and pulses. Never waits.
    pub fn poll(&mut self, now: Ns) -> bool {
        let now_ms = now.div_euclid(NS_IN_MS);
        let mut any = false;
        while let Some(got) = self.desk.maker.got() {
            any = true;
            self.got(got, now);
        }
        for i in 0..2 {
            let Some(link) = self.links.get_mut(i).and_then(Option::as_mut) else {
                continue;
            };
            let (hearer, desk) = (&mut self.hearer, &mut self.desk);
            let read = link.poll(|doc| {
                if let Some(seat) = desk.seats.get_mut(i) {
                    seat.replied(doc);
                }
                hearer.feed(doc, now_ms, &mut |h| desk.heard(i, h, now));
            });
            match read {
                Ok(came) => {
                    any |= came;
                    if let Some(seat) = self.desk.seats.get_mut(i).filter(|_| came) {
                        seat.heard = now;
                    }
                }
                Err(_) => self.drop_seat(i, now),
            }
        }
        if let Some(link) = self.stream.as_mut() {
            let (hearer, desk) = (&mut self.hearer, &mut self.desk);
            match link.poll(|doc| hearer.feed(doc, now_ms, &mut |h| desk.heard(2, h, now))) {
                Ok(came) => {
                    any |= came;
                    if came {
                        self.desk.stream_heard = now;
                    }
                }
                Err(_) => self.drop_stream(),
            }
        }
        if !self.desk.stream_up && self.stream.is_some() {
            // the key died
            self.drop_stream();
        }
        self.keep(now);
        any
    }

    fn got(&mut self, got: Got<M::Link>, now: Ns) {
        match got {
            Got::Api(i, mut link) => {
                let ms = u64::try_from(now.div_euclid(NS_IN_MS)).unwrap_or(0);
                let logon = self.desk.writer.logon(ms, &mut self.desk.out);
                let Some(seat) = self.desk.seats.get_mut(i) else {
                    return;
                };
                seat.wanted = false;
                if logon.is_ok() && link.send(&self.desk.out).is_ok() {
                    (seat.heard, seat.pinged, seat.waiting) = (now, now, [NOTHING; WAITING]);
                    seat.waits(b'l', 0, now);
                    if let Some(to) = self.links.get_mut(i) {
                        *to = Some(link);
                    }
                } else {
                    seat.retry = now + RETRY_NS;
                }
            }
            Got::Stream(link) => {
                self.stream = Some(link);
                let d = &mut self.desk;
                (d.stream_up, d.stream_asked, d.stream_heard) = (true, false, now);
                d.settle.recover = true;
            }
            Got::List(list, body) => self.list(list, &body, now),
            Got::Failed(want) => match want {
                Want::Api(i) => {
                    if let Some(seat) = self.desk.seats.get_mut(i) {
                        (seat.wanted, seat.retry) = (false, now + RETRY_NS);
                    }
                }
                Want::Stream(_) => {
                    (self.desk.stream_asked, self.desk.stream_retry) = (false, now + RETRY_NS);
                }
                Want::Get(..) => self.desk.settle.failed(now),
            },
        }
    }

    fn list(&mut self, list: List, body: &[u8], now: Ns) {
        self.desk.settle.begin(list);
        let desk = &mut self.desk;
        self.hearer
            .list(list, body, &mut |h| desk.listed(list, h, now));
        self.desk.settle.end(list);
        if list == List::Positions {
            let stamp_ms = now.div_euclid(NS_IN_MS);
            let asked = self.desk.positions_sent;
            for i in 0..ASKED {
                if let Some((coin, side, qty)) =
                    self.desk.positions_asked.get_mut(i).and_then(Option::take)
                {
                    self.desk.tell(Told::Position {
                        coin,
                        side,
                        qty,
                        stamp_ms,
                        asked,
                    });
                }
            }
        }
        if list == List::OpenOrders {
            self.ask_open(now);
        }
        self.settle(now);
    }

    /// `order.status` of each open order of ours: after a gap a fill or a death may have gone unheard.
    fn ask_open(&mut self, now: Ns) {
        let sig_ms = now.div_euclid(NS_IN_MS);
        let ledger = self.desk.ledger;
        for r in ledger.open() {
            let act = Act::Ask {
                id: OrderId(r.id),
                coin: r.coin,
                sig_ms,
            };
            self.put(&act, now);
        }
    }

    /// The start's comparison, once both lists of a round are in.
    fn settle(&mut self, now: Ns) {
        let mut differs = [None; ledger::ROWS];
        let mut n = 0;
        let verdict = self.desk.settle.judge(&mut |d| {
            if let Some(to) = differs.get_mut(n) {
                *to = Some(d);
                n += 1;
            }
        });
        for d in differs.into_iter().flatten() {
            self.desk.tell(Told::Alarm(Trouble::Differs(d)));
        }
        let desk = &mut self.desk;
        match verdict {
            start::Verdict::Wait | start::Verdict::Settled => {}
            start::Verdict::Flat => desk.ledger.clear(),
            start::Verdict::Close(left) => self.close(&left, now),
        }
    }

    /// 16A.14: what the earlier run left, and the exchange agrees it left: its orders cancelled, its coins sold.
    fn close(&mut self, left: &Ledger, now: Ns) {
        let sig_ms = now.div_euclid(NS_IN_MS);
        for r in left.open() {
            let act = Act::Cancel {
                id: OrderId(r.id),
                coin: r.coin,
                sig_ms,
            };
            self.put(&act, now);
        }
        let mut id = left.last_id;
        for h in left.holdings() {
            id = id.wrapping_add(1);
            let act = Act::Send(Order {
                id: OrderId(id),
                coin: h.coin,
                side: h.side,
                kind: Kind::Market,
                px: 0,
                qty: h.qty,
                sig_ms,
                at_ms: sig_ms,
            });
            self.put(&act, now);
        }
    }

    fn drop_stream(&mut self) {
        self.stream = None;
        let d = &mut self.desk;
        d.stream_up = false;
        d.stream_asked = false;
        d.key_asked = Ns::MIN / 2;
        d.tell(Told::Alarm(Trouble::Lost(2)));
    }

    /// Drops a connection and asks by the other one about every order whose request had no reply.
    fn drop_seat(&mut self, i: usize, now: Ns) {
        if let Some(link) = self.links.get_mut(i) {
            *link = None;
        }
        let Some(seat) = self.desk.seats.get_mut(i) else {
            return;
        };
        let waiting = seat.waiting;
        (seat.ready, seat.waiting, seat.retry) = (false, [NOTHING; WAITING], now);
        self.desk.primary = 1 - i;
        self.desk.tell(Told::Alarm(Trouble::Lost(i)));
        self.ask_about(&waiting, now);
    }

    /// A request with no reply for [`STUCK_NS`]: its order is asked about by the other connection at once, without waiting for
    /// this one to be given up.
    fn ask_stuck(&mut self, i: usize, now: Ns) {
        let Some(seat) = self.desk.seats.get_mut(i) else {
            return;
        };
        let mut stuck = [NOTHING; WAITING];
        let mut any = false;
        for (w, to) in seat.waiting.iter_mut().zip(&mut stuck) {
            if matches!(w.letter, b'n' | b'x') && !w.asked && now - w.at > STUCK_NS {
                w.asked = true;
                (*to, any) = (*w, true);
            }
        }
        if any {
            self.ask_about(&stuck, now);
        }
    }

    /// `order.status` of the orders of these requests: closes first, entries last.
    fn ask_about(&mut self, waiting: &[Waiting; WAITING], now: Ns) {
        let sig_ms = now.div_euclid(NS_IN_MS);
        for kinds in [
            [Kind::Market, Kind::StopLimit],
            [Kind::Take, Kind::Take],
            [Kind::Entry, Kind::Entry],
        ] {
            for w in waiting {
                let row = self.desk.ledger.row(OrderId(w.id)).copied();
                let Some(Row { coin, kind, .. }) =
                    row.filter(|_| matches!(w.letter, b'n' | b'x' | b'q'))
                else {
                    continue;
                };
                if kinds.contains(&kind) {
                    let act = Act::Ask {
                        id: OrderId(w.id),
                        coin,
                        sig_ms,
                    };
                    self.put(&act, now);
                }
            }
        }
    }

    /// Connections made again, pings, the listen key, the lists, the pulse.
    fn keep(&mut self, now: Ns) {
        for i in 0..2 {
            let up = self.links.get(i).is_some_and(Option::is_some);
            let Some(seat) = self.desk.seats.get_mut(i) else {
                continue;
            };
            if !up {
                if !seat.wanted && now >= seat.retry {
                    seat.wanted = self.desk.maker.want(Want::Api(i));
                }
                continue;
            }
            if now - seat.heard > DEAD_NS || seat.age(now) > DEAD_NS {
                self.drop_seat(i, now);
                continue;
            }
            if now - seat.pinged >= PING_NS {
                seat.pinged = now;
                if self
                    .links
                    .get_mut(i)
                    .and_then(Option::as_mut)
                    .is_some_and(|l| l.ping().is_err())
                {
                    self.drop_seat(i, now);
                }
            }
            self.ask_stuck(i, now);
        }
        if self.stream.is_some() {
            let d = &mut self.desk;
            if now - d.stream_heard > DEAD_NS {
                self.drop_stream();
            } else if now - d.stream_pinged >= PING_NS {
                d.stream_pinged = now;
                if self.stream.as_mut().is_some_and(|l| l.ping().is_err()) {
                    self.drop_stream();
                }
            }
        }
        self.listen_key(now);
        self.lists(now);
        self.desk.beat(now);
    }

    /// Asked again every second while there is no stream, and every half hour to keep the key alive.
    fn listen_key(&mut self, now: Ns) {
        let d = &self.desk;
        let every = if d.stream_up { KEY_NS } else { PING_NS };
        if now - d.key_asked < every || d.stream_asked || now < d.stream_retry {
            return;
        }
        let Some(i) = self.route(true, now) else {
            return;
        };
        self.desk.writer.listen_key(&mut self.desk.out);
        if let Some(link) = self.links.get_mut(i).and_then(Option::as_mut) {
            if link.send(&self.desk.out).is_ok() {
                self.desk.key_asked = now;
            } else {
                self.drop_seat(i, now);
            }
        }
    }

    /// The REST lists: after a gap, and every few seconds while the start is not settled.
    fn lists(&mut self, now: Ns) {
        let d = &mut self.desk;
        if !d.stream_up || !d.settle.due(now) {
            return;
        }
        let ms = u64::try_from(now.div_euclid(NS_IN_MS)).unwrap_or(0);
        let mut coins = [None; ledger::ROWS];
        for (to, r) in coins.iter_mut().zip(d.ledger.open()) {
            *to = Some(r.coin);
        }
        for (i, coin) in coins.iter().enumerate() {
            let Some(coin) = coin.filter(|c| !coins.iter().take(i).any(|b| *b == Some(*c))) else {
                continue;
            };
            if let Some(c) = d.coins.get(coin) {
                recover::trades(&d.writer, &c.symbol, None, ms, &mut d.out);
                d.get(List::Trades);
            }
        }
        recover::open_orders(&d.writer, ms, &mut d.out);
        d.get(List::OpenOrders);
        recover::positions(&d.writer, ms, &mut d.out);
        d.positions_sent = now;
        d.get(List::Positions);
    }
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    fn get(&mut self, list: List) {
        if let Some(path) = Text::new(&self.out) {
            self.maker.want(Want::Get(list, path));
        }
    }

    fn tell(&mut self, what: Told) {
        if self.len == TOLD {
            // the oldest is kept: an answer lost is worse than a late alarm, and the core asks again
            return;
        }
        let at = (self.head + self.len) % TOLD;
        if let Some(to) = self.told.get_mut(at) {
            *to = what;
            self.len += 1;
        }
    }

    /// An act that did not go out: the core hears it of a placing; a cancel and a question it asks again by its own clock.
    fn refuse(&mut self, act: &Act, stamp_ms: i64, code: i32) {
        if let Act::Send(o) = act {
            self.tell(Told::Answer(Answer {
                id: o.id,
                stamp_ms,
                said: Said::Rejected { code },
            }));
        }
    }

    /// The ledger and, for the core's own orders, the core.
    fn answer(&mut self, a: Answer) {
        let usd = self.ledger.heard(a.id, a.said);
        self.settle.dirty = true;
        if self.ledger.spilt {
            self.tell(Told::Alarm(Trouble::Spilt));
        }
        if a.id.0 > self.settle.floor {
            self.tell(Told::Answer(a));
        } else if usd != 0 {
            self.tell(Told::Closed(usd));
        }
    }

    fn heard(&mut self, seat: usize, heard: Heard<'_>, now: Ns) {
        match heard {
            Heard::Answer(a) => self.answer(a),
            Heard::LoggedOn => {
                if let Some(s) = self.seats.get_mut(seat) {
                    s.ready = true;
                }
            }
            Heard::ListenKey(key) => {
                let mut path = [0_u8; 256];
                let head = b"/private/ws/";
                let n = head.len() + key.len();
                if let Some(to) = path.get_mut(..n) {
                    let (a, b) = to.split_at_mut(head.len());
                    a.copy_from_slice(head);
                    b.copy_from_slice(key);
                    if !self.stream_up && !self.stream_asked {
                        if let Some(path) = Text::new(to) {
                            self.stream_asked = self.maker.want(Want::Stream(path));
                        }
                    }
                }
            }
            Heard::Stop(code) => {
                self.stopped = true;
                self.tell(Told::Alarm(Trouble::Stop(code)));
            }
            Heard::Hold { until_ms, .. } => self.limits.hold(until_ms),
            Heard::Count { ten_s, minute } => {
                self.limits.told(ten_s, minute, now.div_euclid(NS_IN_MS));
            }
            Heard::StreamLost => self.stream_up = false,
            Heard::Failed { what, .. } => match what {
                Setup::Logon => {
                    if let Some(s) = self.seats.get_mut(seat) {
                        s.ready = false;
                    }
                    self.tell(Told::Alarm(Trouble::Lost(seat)));
                }
                Setup::ListenKey | Setup::Positions => self.tell(Told::Alarm(Trouble::Unreadable)),
            },
            Heard::Foreign { coin, .. } => self.tell(Told::Alarm(Trouble::Foreign(coin))),
            Heard::Broken => self.tell(Told::Alarm(Trouble::Unreadable)),
            // the core asks by its own clock; positions of the stream are the guard's business
            Heard::Ask(_) | Heard::Position(_) => {}
        }
    }

    /// A row of a REST list.
    fn listed(&mut self, list: List, heard: Heard<'_>, now: Ns) {
        match (list, heard) {
            (List::OpenOrders, Heard::Answer(a)) => {
                self.settle.found(a.id);
                self.answer(a);
            }
            (List::OpenOrders, Heard::Foreign { coin, client }) => {
                if let Some(c) = client {
                    // an order the disk does not know: new numbers start above it
                    self.settle.floor = self.settle.floor.max(c.n.saturating_add(ID_GAP));
                }
                self.settle.strange(coin);
            }
            (List::Positions, Heard::Position(p)) => {
                for a in self.positions_asked.iter_mut().flatten() {
                    if a.0 == p.coin && a.1 == p.side {
                        a.2 = p.coins;
                    }
                }
                self.settle.position(p.coin, p.side, p.coins);
            }
            // a trade of an order the run does not know is told by the positions
            (List::Trades, Heard::Foreign { .. }) => {}
            (_, other) => self.heard(2, other, now),
        }
    }

    fn watch_guard(&mut self, now: Ns) {
        if !self.pulse.guarded() || self.fenced {
            return;
        }
        // a stall: the guard may have taken over
        if now - self.last_beat > pulse::FENCE_NS && !self.guard_gone {
            self.fenced = true;
            // only an answer to a later pulse counts
            while let Some(r) = self.pulse.reply() {
                self.fired |= r == Reply::Fired;
            }
            self.tell(Told::Alarm(Trouble::Fenced));
        }
    }

    fn beat(&mut self, now: Ns) {
        if !self.pulse.guarded() {
            return;
        }
        self.watch_guard(now);
        while let Some(r) = self.pulse.reply() {
            self.guard_said = now;
            match r {
                Reply::Fired if !self.fired => {
                    self.fired = true;
                    self.tell(Told::Alarm(Trouble::Fired));
                }
                Reply::Fired => {}
                Reply::Well => self.fenced = false,
            }
        }
        // with no connection to sell by, a bot with something open goes silent and the guard takes over
        let able = self.seats.iter().any(|s| s.ready) || self.ledger.flat();
        if now - self.last_beat < pulse::BEAT_NS && !self.fenced || !able {
            return;
        }
        if now - self.last_beat < pulse::BEAT_NS / 10 {
            return;
        }
        let mut bytes = [0; pulse::BEAT_MAX];
        let coins = &self.coins;
        let held = self
            .ledger
            .open()
            .map(|r| r.coin)
            .chain(self.ledger.holdings().map(|h| h.coin));
        let n = pulse::write(
            &mut bytes,
            now,
            held.filter_map(|c| coins.get(c).map(|c| c.symbol)),
        );
        match self.pulse.beat(bytes.get(..n).unwrap_or(&[])) {
            Beat::Sent => {
                (self.last_beat, self.guard_gone) = (now, false);
            }
            // no one listens: nothing can be selling beside the bot; entries stop
            Beat::Gone => (self.last_beat, self.guard_gone, self.fenced) = (now, true, false),
            Beat::Full => {}
        }
    }
}
