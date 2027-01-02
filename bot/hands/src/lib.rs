//! TK-1129: the bot's hands. [`Hands`] takes the core's [`Act`]s and gives its [`Answer`]s and the account's words, on the deciding
//! thread, without a wait and, after the start, without an allocation. `kb/task/TK-1129/hands.md` says what holds and what only live
//! orders can show.
//!
//! - **Two clocks** ([`Tick`]): every interval, pulse and doubt is on the monotonic one; the wall clock is for the exchange's
//!   `timestamp` alone.
//! - **Two order connections**, both logged on and pinged: the first carries, the second stands warm. A connection is *suspect* while a
//!   request on it has no reply for [`STUCK_NS`] or nothing has come for [`QUIET_NS`]: acts go by the other one. Silent for
//!   [`DEAD_NS`], or a read or a write that fails: it is dropped and made again. The orders whose requests have had no reply for
//!   [`STUCK_NS`], or had none when their connection was dropped, are asked about on the other one, closes first.
//! - **No order is given up early**: every one carries a `recvWindow`, and an «unknown» is passed to the core only for a question
//!   written later than that window, the clock's error and [`LATE_NS`] after the order.
//! - **The account's stream** by listen key; after it is (re)opened the account is asked as [`start`] does.
//! - **Entries wait** while anything is not as assumed: a stop code, a limit's hold, an account not yet laid beside the disk or with
//!   something of nobody's on it, no stream, no guard, a state that would not be written, a clock too uncertain. Exits, cancels and
//!   questions go whenever a connection takes them.
//! - An act not sent is answered `Said::Rejected`: -1015 for a limit's hold, [`BLOCKED`] otherwise.
//! - **A stamp refused** (-1021), or a clock that jumps: the exchange's time is asked and a refused close goes again, the same, with
//!   the time learned. Entries wait. If the answer shows the clock where it was, the request was late on its way and they go on;
//!   a clock found moved, or seen to jump, holds them until it is known within the limit: by an answer that close, or by the
//!   syncer's word [`SURE_NS`] after the answer, when a minute's best round trip is all of the new clock.
//! - **One pause** for all that asks over REST (lists, stops, countdowns, the time): after 429, 418 or 503, for `Retry-After`.
//! - **A restart while REST fails**: the coins the state file names are told to the core on its word, to be sold.

use alpha_bot::types::{
    Act, Answer, Coin, Kind, Ns, Order, OrderId, Px, Qty, Said, Side, Usd, NS_IN_MS,
};
use alpha_bot_net::skew::{self, Skew};
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::recover::{self, List};
use alpha_bot_wire::send::REQUEST_MAX;
use alpha_bot_wire::{Account, ClientId, Coins, DummyWord, Heard, Hearer, Limits, Setup, Writer};

pub mod crowd;
pub mod dummy;
pub mod keys;
pub mod lane;
pub mod ledger;
pub mod link;
pub mod own;
pub mod pulse;
pub mod real;
pub mod rig;
mod road;
pub mod shots;
pub mod start;
pub mod state;
pub mod stops;
pub mod trigger;

use ledger::{Ledger, Row, HELD, ROWS};
use link::{Got, Link, Maker, Text, Want};
use pulse::{Beat, Pulse, Reply};
use start::{Difference, Held};

/// The two clocks at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    /// The exchange's time as the bot reckons it: what requests are stamped with and what the core is told.
    pub at: Ns,
    /// The monotonic clock.
    pub mono: Ns,
}

/// A request with no reply for this long makes its connection suspect.
pub const STUCK_NS: Ns = 500 * NS_IN_MS;
/// Nothing from a connection for this long (it is pinged every [`PING_NS`]): suspect.
pub const QUIET_NS: Ns = 2_500 * NS_IN_MS;
/// Nothing for this long, or a request unanswered this long: the connection is dropped.
pub const DEAD_NS: Ns = 4_000 * NS_IN_MS;
pub const PING_NS: Ns = 1_000 * NS_IN_MS;
/// Beside an order's window and the clock's error, before it may be said not to exist.
pub const LATE_NS: Ns = 500 * NS_IN_MS;
/// Between two questions about the positions alone, however many lots ask.
pub const ASK_EVERY_NS: Ns = 1_000 * NS_IN_MS;
/// After a restart, once no order of the earlier run is left, the positions are asked this long: an old entry may have bought late.
pub const POLL_NS: Ns = 60_000 * NS_IN_MS;
/// A clock less certain than this opens nothing, unless set otherwise ([`Hands::clock_limit`]).
pub const CLOCK_NS: Ns = 2 * NS_IN_MS;
/// No word about the clock for this long: it is not known, and nothing is opened.
pub const CLOCK_SILENT_NS: Ns = 120_000 * NS_IN_MS;
/// What every coin's margin is set to by hand, cross: another one is no start.
pub const LEVERAGE: i64 = 10;
/// What an order's end is waited for with, while the clock has not been measured at all.
const UNMEASURED_NS: Ns = 20 * NS_IN_MS;
/// Coins found at the start and still held after this are not the bot's to the guard.
pub const LEFTOVER_NS: Ns = 10_000 * NS_IN_MS;
/// Half of the exchange's 2 400 REST weight a minute: the rest is the guard's.
pub const WEIGHT_MINUTE: u32 = 1_200;
/// Between two tries of what failed.
const RETRY_NS: Ns = 200 * NS_IN_MS;
/// The weight of a connection's first request when it is `v2/account.balance`.
const OPENING_WEIGHT: u32 = 5;
/// The listen key lives 60 min; a second `start` prolongs it.
const KEY_NS: Ns = 30 * 60 * 1_000 * NS_IN_MS;
/// A renewal that failed is tried again after this.
const KEY_RETRY_NS: Ns = 60_000 * NS_IN_MS;
/// The code of an act the hands would not or could not send.
pub const BLOCKED: i32 = 0;
/// The code of a cancel that never left: the exchange's «not processed». Not [`BLOCKED`], which the core takes, of an own stop
/// it has not heard of, as «never left».
const NOT_CANCELLED: i32 = -1001;
/// Spelled in full on the command line, it takes an account with trades the state file has not seen.
pub const ACCEPT_FLAG: &str = "--accept-trades-not-in-the-state-file";
const WAITING: usize = 64;
const TOLD: usize = 512;
const BORN: usize = 512;
const KEY_MAX: usize = 128;
/// A restart whose lists have not come by now tells the state file's coins.
const BLIND_NS: Ns = 700 * NS_IN_MS;
/// An alarm that goes on is said again this often.
const AGAIN_TOLD_NS: Ns = 60_000 * NS_IN_MS;
/// The wall clock moved this much apart from the monotonic one between two turns: it has jumped.
const JUMP_NS: Ns = 20 * NS_IN_MS;
/// The wall and the steady clock read further apart than this are no pair.
pub const APART_NS: Ns = 3 * NS_IN_MS;
/// A refused close waits this long for the exchange's time; then the core is told of the refusal.
const HELD_NS: Ns = 1_000 * NS_IN_MS;
pub const SURE_NS: Ns = 60_000 * NS_IN_MS;
/// The coins' margin is read again this often, and the round of that read: no round of the account has this time.
const MODE_EVERY_NS: Ns = 3_600 * 1_000 * NS_IN_MS;
const AUDIT_MODE: Ns = Ns::MAX - 1;
const NEVER: Ns = Ns::MIN / 2;

/// Something a man must see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// A code after which nothing is opened.
    Stop(i32),
    /// An order or a fill that the bot did not make.
    Foreign(Option<Coin>),
    /// The account is not what the disk or the hands' count says.
    Differs(Difference),
    /// Trades on the account that the state file has not seen: nothing is sent at all.
    NotOurs,
    /// A coin found at the start and still held: the guard is told it is not the bot's.
    Leftover(Coin),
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
    /// The exchange's time is not known closely enough.
    Clock,
    /// A fixed table is full: the hands' count is not to be trusted.
    Spilt,
    /// The exchange would not take the resting stop of a side held.
    Unguarded(Coin),
    /// The leverage or the margin mode of this coin, the first of those, is not what the bot is run with, or is not told: no
    /// entry for them.
    Mode(Coin),
    /// The exchange would not take the countdown of a coin with a resting entry.
    Uncounted(Coin),
    /// The lists have not come since the restart: the state file's coins are sold on its word.
    Blind,
    /// The exchange says to stay away (429, 418, 503): nothing is asked over REST for a while.
    Paused,
    /// A dummy has filled: it is sold at once, and no more dummies until a person starts the program again.
    DummyFilled(Coin),
    /// Two refusals in a row: no more dummies until a person starts the program again.
    DummiesOff(Coin),
    /// The sale of what a dummy filled was refused: a man looks (the guard sells an unnamed position).
    DummyStuck(Coin),
}

/// Coins closed by no order of the core's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sold {
    pub coin: Coin,
    pub side: Side,
    pub px: Px,
    pub qty: Qty,
    /// The $ result by the price against what was paid, fees not in.
    pub usd: Usd,
    pub stamp_ms: i64,
    /// By the safety program; else by a resting stop.
    pub guard: bool,
}

/// The last words about orders that an answer cannot carry.
const WORDS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Sold(Sold),
    Answer(Answer),
    Alarm(Trouble),
    /// A line of the record of dummies ([`dummy`]).
    Dummy(dummy::Shot),
    /// A line of the record of trigger dummies ([`trigger`]).
    Trigger(trigger::TrigShot),
    /// A lot's own stop has ended: its line of the record ([`own`]).
    Own(own::OwnShot),
    /// A line of the record of real orders, or its send ([`shots`]).
    Order(shots::OrderShot),
    /// How old the exchange's list of stops was: it was asked `ms` after a stop was taken and names it (`on`) or does not.
    /// For the log, which another thread writes; `ms` under 0 = the list was on its way as the stop was taken.
    Listed {
        coin: Coin,
        ms: i64,
        on: bool,
    },
    /// The account's word, for `Event::Position`. `asked` = the exchange's time when the question was written; 0 = a word of the
    /// stream, which nobody asked for.
    Position {
        coin: Coin,
        side: Side,
        qty: Qty,
        stamp_ms: i64,
        asked: Ns,
    },
}

#[derive(Clone, Copy)]
struct Seat {
    ready: bool,
    /// Its first request was refused: the connection is made again.
    refused: bool,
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

/// The letter and number of a reply's id, wherever it stands.
fn reply_id(doc: &[u8]) -> Option<(u8, u32)> {
    let at = doc.windows(5).position(|w| w == b"\"id\":")?;
    // the usual place is the front; elsewhere the whole message is read, so that no `"id"` of a row inside is taken for it
    let id = if at == 1 {
        let rest = doc.get(at + 5..)?.strip_prefix(b"\"")?;
        rest.split(|&b| b == b'"').next()?
    } else {
        json::parse(doc)?.get(b"id").and_then(Val::text)?
    };
    let (&letter, digits) = id.split_first()?;
    let n = digits
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .fold(0_u32, |n, &b| {
            n.wrapping_mul(10).wrapping_add(u32::from(b - b'0'))
        });
    Some((letter, n))
}

/// Was the request answered at all?
fn answered_well(doc: &[u8]) -> bool {
    json::parse(doc)
        .and_then(|v| v.get(b"status"))
        .and_then(Val::int)
        == Some(200)
}

const SEAT: Seat = Seat {
    ready: false,
    refused: false,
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

    /// The request this reply answers: when it was written (the earliest, if one id waits twice).
    fn replied(&mut self, letter: u8, id: u32) -> Option<Ns> {
        let mut at: Option<Ns> = None;
        for w in &mut self.waiting {
            if w.letter == letter && w.id == id {
                at = Some(at.map_or(w.at, |a| a.min(w.at)));
                *w = NOTHING;
            }
        }
        at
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

/// A question about the positions on the order road (`Act::AskPosition`).
#[derive(Clone, Copy)]
struct Asking {
    n: u32,
    /// Written at: the monotonic clock for the pace, the exchange's for the core.
    sent: Ns,
    asked: Ns,
    news: u64,
}

/// All but the links and the hearer, so that a message can be heard while its link is read.
struct Desk<M: Maker, P: Pulse> {
    writer: Writer,
    coins: Coins,
    limits: Limits,
    maker: M,
    pulse: P,
    ledger: Ledger,
    account: start::Account,
    seats: [Seat; 2],
    primary: usize,
    stream_up: bool,
    stream_asked: bool,
    stream_heard: Ns,
    stream_pinged: Ns,
    stream_retry: Ns,
    key_asked: Ns,
    key: [u8; KEY_MAX],
    key_len: usize,
    stopped: bool,
    disk_ok: bool,
    clock_limit: Ns,
    /// The uncertainty last told, whether a turn has yet to note the time of that word, and the time of it.
    clock_error: Ns,
    clock_word: bool,
    clock_heard: Ns,
    clock_fine: bool,
    /// The monotonic time of the turn.
    turn_at: Ns,
    /// The leverage every coin must have; `None` = not looked at.
    leverage: Option<i64>,
    resting: stops::Resting,
    /// The exchange's clock less the bot's, learned after a refused stamp.
    skew: Skew,
    /// A stamp was refused or the clock jumped, and the time is not yet known closely enough: no entry.
    clock_doubt: bool,
    /// The doubt is of a jump seen, not of one refused stamp.
    jumped: bool,
    apart: bool,
    /// When the exchange's time was last learned while in doubt.
    learned_at: Ns,
    clock_told: Ns,
    time_next: Ns,
    /// The two clocks of the last turn.
    last_tick: Option<Tick>,
    /// Closes refused for their stamp, to go again: (id, refused at).
    again: [Option<(OrderId, Ns)>; HELD],
    /// Why an order was held back, and the $ result its closing fills had by the price: by id, the newest.
    held_why: [(u32, &'static str); WORDS],
    realized: [(u32, Usd); WORDS],
    /// The letter of the request whose reply is being read.
    reply: Option<u8>,
    /// Nothing is asked over REST before this.
    rest_until: Ns,
    /// Nothing at all before this: the exchange has told the address to stay away.
    ban_until: Ns,
    paused_told: Ns,
    /// How many words of the state file's coins have been told since the restart, and when the last.
    blind: u8,
    blind_at: Ns,
    first_turn: Ns,
    /// By coin: may it be traded by the margin the exchange tells.
    mode: Vec<bool>,
    /// The rows of the margin list being read.
    mode_seen: Vec<bool>,
    /// The contracts that are not on a crypto coin: never traded, so their margin mode says nothing.
    foreign: Vec<bool>,
    /// The coins the bot's pool has not: their margin mode says nothing either.
    unpooled: Vec<bool>,
    /// The pool is not yet known: the margin mode is judged once it is.
    pool_awaited: bool,
    /// A margin list has been read.
    mode_listed: bool,
    mode_next: Ns,
    /// Trades newer than this on the account would not be ours; `None` = asked and clear, or nothing to ask.
    check_since: Option<i64>,
    refused: bool,
    last_beat: Ns,
    /// The last word of the guard.
    guard_said: Ns,
    fenced: bool,
    fired: bool,
    guard_gone: bool,
    /// A guard was lost and none has answered since: no new entry.
    guard_lost: bool,
    /// Each order sent: (number, when).
    born: Box<[(u32, Ns); BORN]>,
    /// When the question whose reply is being read was written.
    question_at: Option<Ns>,
    /// Coins of nobody's: found at the start, or seen since; whether the guard has been told they are not the bot's.
    leftovers: [Option<(Coin, Side, bool)>; HELD],
    started_at: Ns,
    /// Positions the core asked for since the last question was written.
    wanted: [Option<(Coin, Side)>; HELD],
    /// Those the question in the air will answer.
    flying: [Option<(Coin, Side)>; HELD],
    last_question: Ns,
    /// An order of an earlier run may still stand: the core is told no coins yet.
    held_back: bool,
    /// There was a run before this one.
    restarted: bool,
    poll_until: Ns,
    asking: Option<Asking>,
    asks: u32,
    /// The rows of a positions reply being read.
    rows: [Option<Held>; HELD],
    /// The stream told a position that the count does not explain: looked at after this.
    check_at: Option<Ns>,
    minute: i64,
    weight: u32,
    /// The exchange's time of the last trade heard.
    mark_ms: i64,
    /// `None` = no `dummies` setting.
    dummy: Option<Box<dummy::Dummies>>,
    trigger: Option<Box<trigger::Triggers>>,
    own: own::Owns,
    shots: shots::Shots,
    /// A connection has just logged on.
    logged: bool,
    /// REST is given no close before this.
    road_down: Ns,
    /// Something to write to disk has changed.
    dirty: bool,
    told: Box<[Told; TOLD]>,
    head: usize,
    len: usize,
    out: Vec<u8>,
    /// Entries are held by the program that carries the hands: its past is not in, or it is stopping.
    held: Option<&'static str>,
    /// An order's text written each turn, so that the code and the memory of the next one are warm.
    side: Vec<u8>,
    warm: Option<Act>,
}

pub struct Hands<M: Maker, P: Pulse> {
    hearer: Hearer,
    links: [Option<M::Link>; 2],
    stream: Option<M::Link>,
    desk: Desk<M, P>,
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// `run` = the number of this run ([`state::next_run`]); `saved` = the state read from disk, `None` with no file.
    pub fn new(
        run: u64,
        account: Account,
        coins: Coins,
        maker: M,
        pulse: P,
        saved: Option<state::State>,
    ) -> Hands<M, P> {
        let mut writer = Writer::new(run, account);
        let mut hearer = Hearer::new(run, coins.clone());
        let ledger = saved.map_or_else(Ledger::default, |s| s.ledger);
        for r in ledger.open() {
            let client = ClientId {
                start: r.start,
                n: r.id,
            };
            writer.adopt(OrderId(r.id), client);
            hearer.adopt(OrderId(r.id), client);
        }
        let since = saved.map_or(0, |s| {
            if s.mark_ms > 0 {
                s.mark_ms
            } else {
                s.written_ms
            }
        });
        let warm = (0..coins.len()).find_map(|i| {
            let coin = Coin(u16::try_from(i).ok()?);
            let c = coins.get(coin)?;
            Some(Act::Send(Order {
                id: OrderId(1),
                coin,
                side: Side::Long,
                kind: Kind::Entry,
                px: c.tick.saturating_mul(1_000),
                qty: c.step.saturating_mul(10),
                sig_ms: 0,
                at_ms: 0,
            }))
        });
        let mut maker = maker;
        maker.signer(writer.account());
        let n_coins = coins.len();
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
                account: start::Account::new(ledger),
                seats: [SEAT; 2],
                primary: 0,
                stream_up: false,
                stream_asked: false,
                stream_heard: 0,
                stream_pinged: 0,
                stream_retry: 0,
                key_asked: NEVER,
                key: [0; KEY_MAX],
                key_len: 0,
                stopped: false,
                disk_ok: true,
                clock_limit: CLOCK_NS,
                clock_error: UNMEASURED_NS,
                clock_word: false,
                clock_heard: NEVER,
                clock_fine: false,
                turn_at: 0,
                leverage: Some(LEVERAGE),
                resting: stops::Resting::default(),
                skew: Skew::default(),
                clock_doubt: false,
                jumped: false,
                apart: false,
                learned_at: NEVER,
                clock_told: NEVER,
                time_next: NEVER,
                last_tick: None,
                again: [None; HELD],
                held_why: [(0, ""); WORDS],
                realized: [(0, 0); WORDS],
                reply: None,
                rest_until: NEVER,
                ban_until: NEVER,
                paused_told: NEVER,
                blind: 0,
                blind_at: NEVER,
                first_turn: NEVER,
                mode: vec![false; n_coins],
                mode_seen: vec![false; n_coins],
                foreign: vec![false; n_coins],
                unpooled: vec![false; n_coins],
                pool_awaited: false,
                mode_listed: false,
                dummy: None,
                trigger: None,
                own: own::Owns::default(),
                shots: shots::Shots::default(),
                logged: false,
                road_down: NEVER,
                mode_next: NEVER,
                check_since: (since > 0).then_some(since),
                refused: false,
                last_beat: NEVER,
                guard_said: NEVER,
                fenced: false,
                fired: false,
                guard_gone: false,
                guard_lost: false,
                born: Box::new([(0, 0); BORN]),
                question_at: None,
                leftovers: [None; HELD],
                started_at: 0,
                wanted: [None; HELD],
                flying: [None; HELD],
                last_question: NEVER,
                held_back: true,
                restarted: saved.is_some(),
                poll_until: NEVER,
                asking: None,
                asks: 0,
                rows: [None; HELD],
                check_at: None,
                minute: 0,
                weight: 0,
                mark_ms: saved.map_or(0, |s| s.mark_ms),
                dirty: true,
                told: Box::new([Told::Alarm(Trouble::Spilt); TOLD]),
                head: 0,
                len: 0,
                out: Vec::with_capacity(REQUEST_MAX),
                held: None,
                side: Vec::with_capacity(REQUEST_MAX),
                warm,
            },
        }
    }

    pub fn ledger(&self) -> &Ledger {
        &self.desk.ledger
    }

    pub fn coins(&self) -> &Coins {
        &self.desk.coins
    }

    /// The exchange's list has changed while running: `tickSize` and `stepSize` of `coin`, or a new listing in the next row
    /// (16A.16). `false` = not now: an order or coins of it are in the hands' count, or the row cannot be made.
    pub fn set_contract(&mut self, coin: Coin, name: &[u8], tick: Px, step: Qty) -> bool {
        let ledger = &self.desk.ledger;
        if ledger.open().any(|r| r.coin == coin) || ledger.holdings().any(|h| h.coin == coin) {
            return false;
        }
        if !self.hearer.set_coin(coin, name, tick, step) {
            return false;
        }
        self.desk.coins.set(coin, name, tick, step)
    }

    /// The core numbers its new orders after this.
    pub fn floor(&self) -> u32 {
        self.desk.account.floor
    }

    /// The number of this run, as the state keeps it.
    pub fn run(&self) -> u64 {
        self.desk.writer.start()
    }

    /// The exchange's time of the last trade heard.
    pub fn mark_ms(&self) -> i64 {
        self.desk.mark_ms
    }

    /// Has anything for the disk changed since [`Hands::written`]?
    pub fn unwritten(&self) -> bool {
        self.desk.dirty
    }

    pub fn written(&mut self) {
        self.desk.dirty = false;
    }

    /// The user's word ([`ACCEPT_FLAG`]): trades newer than the state file are taken.
    pub fn accept_newer_trades(&mut self) {
        self.desk.check_since = None;
    }

    /// Is the account known to be ours: the trades since the state file have been looked at and none is a stranger's. Until then,
    /// and after a refusal for good, the state file is not written: its time and mark are what the next start looks from.
    pub fn checked(&self) -> bool {
        self.desk.check_since.is_none() && !self.desk.refused
    }

    /// `coin` is not a crypto contract: its margin mode is no alarm.
    pub fn foreign(&mut self, coin: Coin) {
        let i = usize::from(coin.0);
        if i >= self.desk.foreign.len() {
            self.desk.foreign.resize(i + 1, false);
        }
        if let Some(f) = self.desk.foreign.get_mut(i) {
            *f = true;
        }
    }

    /// Is `coin` in the bot's pool? A coin outside it raises no [`Trouble::Mode`].
    pub fn pool(&mut self, coin: Coin, pooled: bool) {
        let i = usize::from(coin.0);
        if i >= self.desk.unpooled.len() {
            self.desk.unpooled.resize(i + 1, false);
        }
        if let Some(u) = self.desk.unpooled.get_mut(i) {
            *u = !pooled;
        }
    }

    /// The pool is not yet known: the margin mode is judged at [`Hands::pool_known`].
    pub fn pool_later(&mut self) {
        self.desk.pool_awaited = true;
    }

    pub fn pool_known(&mut self) {
        if std::mem::take(&mut self.desk.pool_awaited) && self.desk.mode_listed {
            self.desk.mode_alarm();
        }
    }

    /// The account was not ours: the program should end.
    pub fn refused(&self) -> bool {
        self.desk.refused
    }

    /// How uncertain the exchange's time is, as the one who syncs the clock says: half of the best round trip of the last minute.
    /// Entries are closed while it is over the limit, and when nothing has been said for [`CLOCK_SILENT_NS`]; nothing else is.
    pub fn clock_error(&mut self, error: Ns) {
        (self.desk.clock_error, self.desk.clock_word) = (error, true);
    }

    /// Entries are closed over this uncertainty ([`CLOCK_NS`] unless set).
    pub fn clock_limit(&mut self, limit: Ns) {
        self.desk.clock_limit = limit;
    }

    /// The resting stop's distance from the first fill in basis points ([`stops::STOP_BPS`] unless set), `None` = no stop.
    pub fn resting_stop(&mut self, bps: Option<u32>) {
        self.desk.resting.bps = bps;
    }

    /// The leverage every coin must have, cross ([`LEVERAGE`] unless set); `None` = not looked at.
    pub fn leverage(&mut self, leverage: Option<i64>) {
        self.desk.leverage = leverage;
    }

    /// The turn's last step, once the core has heard all and acted: what rests on the exchange for a dead bot ([`stops`]).
    pub fn rest(&mut self, now: Tick) {
        self.desk.rest(now);
    }

    /// Does a countdown of ours run on `coin`, or is one being set?
    pub fn counted(&self, coin: Coin) -> bool {
        self.desk.resting.counted(coin)
    }

    /// Every order and every resting stop of ours cancelled, coin by coin, on both of the exchange's roads: for the program's
    /// stop.
    pub fn cancel_all(&mut self, now: Tick) {
        self.desk.cancel_all(now);
    }

    /// Whether the last write of the state succeeded: with a failed one the file on disk is old, and nothing is opened.
    pub fn disk(&mut self, ok: bool) {
        if !ok && self.desk.disk_ok {
            self.desk.tell(Told::Alarm(Trouble::Disk));
        }
        self.desk.disk_ok = ok;
    }

    /// The core calls the order dead: the count forgets it.
    pub fn dead(&mut self, id: OrderId) {
        self.desk.ledger.forget(id);
        self.desk.changed();
    }

    /// No entry goes out while held; exits, cancels and questions do.
    /// `why` is what the record says of an entry held back so; `None` opens.
    pub fn hold_entries(&mut self, why: Option<&'static str>) {
        self.desk.held = why;
    }

    /// The two clocks of the next [`Hands::poll`] were read more than [`APART_NS`] apart: no jump is judged by them.
    pub fn pair_apart(&mut self) {
        self.desk.apart = true;
    }

    /// Is the account flat or equal to the disk, as the start wants it?
    pub fn settled(&self) -> bool {
        self.desk.account.settled
    }

    /// The connections that stand, for a poll set.
    pub fn each_link(&self, mut f: impl FnMut(&M::Link)) {
        for link in self.links.iter().chain([&self.stream]).flatten() {
            f(link);
        }
    }

    /// May an entry go out at `now`?
    pub fn open_for_entries(&self, now: Tick) -> bool {
        let d = &self.desk;
        let guard = !d.pulse.guarded()
            || (!d.guard_lost && !d.fenced && now.mono - d.guard_said < pulse::SILENCE_NS);
        let account = d.account.settled && !d.account.foreign && !d.refused;
        let clock = d.clock_fine_at(now.mono);
        let sound = !d.stopped && d.disk_ok && clock && !d.fired && !d.clock_doubt;
        d.held.is_none()
            && sound
            && account
            && d.stream_up
            && guard
            && !d.resting.closes_all(now.mono)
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

    /// Why the hands did not send order `id`, if they did not.
    pub fn why_held(&self, id: OrderId) -> Option<&'static str> {
        let (n, why) = *self.desk.held_why.get(id.0 as usize % WORDS)?;
        (n == id.0 && !why.is_empty()).then_some(why)
    }

    /// The $ result by the price of what closing order `id` has filled.
    pub fn realized(&self, id: OrderId) -> Option<Usd> {
        let (n, usd) = *self.desk.realized.get(id.0 as usize % WORDS)?;
        (n == id.0).then_some(usd)
    }

    /// The first thing that shuts the door on an entry of `coin`.
    fn shut_why(&self, coin: Coin, now: Tick) -> Option<&'static str> {
        let d = &self.desk;
        let why = if let Some(why) = d.held {
            why
        } else if d.stopped {
            "the exchange said stop"
        } else if !d.disk_ok {
            "the state is not on disk"
        } else if !d.clock_fine_at(now.mono) || d.clock_doubt {
            "clock"
        } else if d.fired {
            "guard fired"
        } else if !d.account.settled || d.account.foreign {
            "account"
        } else if !d.stream_up {
            "account stream down"
        } else if d.resting.closes(coin, now.mono) {
            "resting stop"
        } else if !self.desk.tradable(coin) {
            "margin or leverage"
        } else if !self.open_for_entries(now) {
            "guard silent"
        } else {
            return None;
        };
        Some(why)
    }

    /// One act of the core, on the wire before this returns.
    pub fn act(&mut self, act: &Act, now: Tick) {
        let now_ms = now.at.div_euclid(NS_IN_MS);
        self.desk.watch_guard(now.mono);
        let entry = matches!(
            act,
            Act::Send(Order {
                kind: Kind::Entry,
                ..
            })
        );
        // the guard's word may be on the socket already
        if entry {
            self.desk.hear_guard(now.mono);
        }
        // a close still held back is let go as refused once the core asks or cancels it
        if let Act::Cancel { id, .. } | Act::Ask { id, .. } = *act {
            self.desk.release(Some(id), now.mono);
        }
        if self.desk.fired || self.desk.fenced || self.desk.refused {
            let why = if self.desk.fired {
                "guard fired"
            } else if self.desk.fenced {
                "fenced off by the guard"
            } else {
                "not our account"
            };
            self.desk.held_back_why(act, why);
            self.desk.refuse(act, now_ms, BLOCKED);
            return;
        }
        if let Act::AskPosition { coin, side, .. } = *act {
            self.desk.want_position(coin, side);
            self.ask_positions(now);
            return;
        }
        match *act {
            Act::Send(
                o @ Order {
                    kind: Kind::OwnStop,
                    ..
                },
            ) => return self.own_send(&o, now),
            Act::Cancel { id, .. } if self.own_cancel(act, id, now) => return,
            Act::Ask { id, .. } if self.own_ask(id, now) => return,
            _ => {}
        }
        let shut = match *act {
            Act::Send(Order {
                coin,
                kind: Kind::Entry,
                ..
            }) => self.shut_why(coin, now),
            _ => None,
        };
        if let Some(why) = shut {
            self.desk.held_back_why(act, why);
            self.desk.refuse(act, now_ms, BLOCKED);
            return;
        }
        if !self.desk.limits.take(act, self.desk.exchange_ms(now)) {
            self.desk.held_back_why(act, "our order limit");
            self.desk.refuse(act, now_ms, -1015);
            return;
        }
        self.put(act, now);
    }

    /// Writes and sends, by the other connection if the first will not take it: a write that failed reached no one whole.
    fn put(&mut self, act: &Act, now: Tick) {
        let (letter, id) = match *act {
            Act::Send(o) => (b'n', o.id),
            Act::Cancel { id, .. } => (b'x', id),
            Act::Ask { id, .. } => (b'q', id),
            Act::AskPosition { .. } => return,
        };
        let now_ms = now.at.div_euclid(NS_IN_MS);
        let ms = u64::try_from(self.desk.exchange_ms(now)).unwrap_or(0);
        if self
            .desk
            .writer
            .act(act, &self.desk.coins, ms, &mut self.desk.out)
            .is_err()
        {
            self.desk.tell(Told::Alarm(Trouble::Unsendable(id)));
            self.desk.held_back_why(act, "cannot be written");
            self.desk.refuse(act, now_ms, BLOCKED);
            return;
        }
        for _ in 0..2 {
            let Some(i) = self.route(alpha_bot_wire::send::urgent(act), now.mono) else {
                break;
            };
            let Some(link) = self.links.get_mut(i).and_then(Option::as_mut) else {
                break;
            };
            if link.send(&self.desk.out).is_ok() {
                if let Some(seat) = self.desk.seats.get_mut(i) {
                    seat.waits(letter, id.0, now.mono);
                }
                self.desk.primary = i;
                if let Act::Send(o) = act {
                    self.desk.shot_sent(o, u8::try_from(i).unwrap_or(0));
                    if let Some(b) = self.desk.born.get_mut(o.id.0 as usize % BORN) {
                        *b = (o.id.0, now.mono);
                    }
                }
                if let Some(d) = self.desk.dummy.as_deref_mut() {
                    match *act {
                        Act::Send(Order { coin, .. }) | Act::Cancel { coin, .. } => {
                            d.real(coin, now.mono);
                        }
                        Act::Ask { .. } | Act::AskPosition { .. } => {}
                    }
                }
                if let Some(t) = self.desk.trigger.as_deref_mut() {
                    match *act {
                        Act::Send(Order { coin, .. }) => t.real(coin, true, now.mono),
                        Act::Cancel { coin, .. } => t.real(coin, false, now.mono),
                        Act::Ask { .. } | Act::AskPosition { .. } => {}
                    }
                }
                let run = self.desk.writer.start();
                self.desk.ledger.acted(act, run);
                self.desk.changed();
                return;
            }
            self.drop_seat(i, now);
            // the other write used the buffer
            let _ = self
                .desk
                .writer
                .act(act, &self.desk.coins, ms, &mut self.desk.out);
        }
        // a close does not wait for a connection: REST takes it
        if self.desk.road(act, now) {
            return;
        }
        self.desk.held_back_why(act, "no order connection");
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

    /// The question about the positions alone, if one is wanted and none is on its way: one a second at most, its answer for every
    /// lot that asked before it was written.
    fn ask_positions(&mut self, now: Tick) {
        let d = &mut self.desk;
        if d.asking.is_some_and(|a| now.mono - a.sent >= DEAD_NS) {
            d.unanswered();
        }
        let wanted = d.wanted.iter().any(Option::is_some) || now.mono < d.poll_until;
        let paced = now.mono - d.last_question >= ASK_EVERY_NS;
        if d.refused || d.asking.is_some() || !wanted || !paced {
            return;
        }
        let Some(i) = self.route(true, now.mono) else {
            return;
        };
        let at_ms = self.desk.exchange_ms(now);
        if !self.desk.weigh(5, at_ms) {
            return;
        }
        let ms = u64::try_from(at_ms).unwrap_or(0);
        let d = &mut self.desk;
        d.asks = d.asks.wrapping_add(1).max(1);
        d.writer.positions(ms, d.asks, &mut d.out);
        let sent = self
            .links
            .get_mut(i)
            .and_then(Option::as_mut)
            .is_some_and(|l| l.send(&self.desk.out).is_ok());
        if sent {
            let d = &mut self.desk;
            d.asking = Some(Asking {
                n: d.asks,
                sent: now.mono,
                asked: now.at,
                news: d.account.news,
            });
            d.last_question = now.mono;
            d.flying = d.wanted;
            d.wanted = [None; HELD];
            d.rows = [None; HELD];
        } else {
            self.drop_seat(i, now);
        }
    }

    /// Reads all that has come, keeps the connections, and pulses. Never waits.
    pub fn poll(&mut self, now: Tick) -> bool {
        self.desk.turn_at = now.mono;
        self.desk.watch_clock(now);
        if self.desk.first_turn == NEVER {
            self.desk.first_turn = now.mono;
        }
        let now_ms = now.at.div_euclid(NS_IN_MS);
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
                let reply = reply_id(doc);
                desk.reply = reply.map(|r| r.0);
                desk.question_at = reply.and_then(|(letter, id)| {
                    desk.seats.get_mut(i).and_then(|s| s.replied(letter, id))
                });
                hearer.feed(doc, now_ms, &mut |h| desk.heard(i, h, now));
                (desk.question_at, desk.reply) = (None, None);
                if let Some((b'p', n)) = reply {
                    desk.answered_positions(n, answered_well(doc), now);
                }
            });
            match read {
                Ok(came) => {
                    any |= came;
                    if let Some(seat) = self.desk.seats.get_mut(i).filter(|_| came) {
                        seat.heard = now.mono;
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
                        self.desk.stream_heard = now.mono;
                    }
                }
                Err(_) => self.drop_stream(),
            }
        }
        // a close that left by REST and has had no word is asked about the moment a connection is back
        if std::mem::take(&mut self.desk.logged) {
            let mut ask = [None; 16];
            for (to, of) in ask.iter_mut().zip(self.desk.by_rest_unknown()) {
                *to = Some(of);
            }
            let sig_ms = now.at.div_euclid(NS_IN_MS);
            for (id, coin) in ask.into_iter().flatten() {
                let (id, coin) = (OrderId(id), Coin(coin));
                self.put(&Act::Ask { id, coin, sig_ms }, now);
            }
        }
        self.dummy_turn(now);
        self.trigger_turn(now);
        self.desk.own_turn(now);
        if !self.desk.stream_up && self.stream.is_some() {
            // the key died, or was renewed as another one
            self.drop_stream();
        }
        self.keep(now);
        self.send_again(now);
        // the next order's text, written while there is nothing else to do
        if let Some(act) = self.desk.warm {
            let ms = u64::try_from(now_ms).unwrap_or(0);
            let d = &mut self.desk;
            let _ = d.writer.act(&act, &d.coins, ms, &mut d.side);
            std::hint::black_box(&d.side);
        }
        any
    }

    fn got(&mut self, got: Got<M::Link>, now: Tick) {
        match got {
            Got::Api(i, mut link) => {
                let ms = u64::try_from(self.desk.exchange_ms(now)).unwrap_or(0);
                self.desk.writer.opening(ms, &mut self.desk.out);
                if !self.desk.writer.account().session {
                    // its `v2/account.balance` is of the minute's weight; a logon is not counted
                    let at_ms = self.desk.exchange_ms(now);
                    self.desk.spend(OPENING_WEIGHT, at_ms);
                }
                let Some(seat) = self.desk.seats.get_mut(i) else {
                    return;
                };
                seat.wanted = false;
                if link.send(&self.desk.out).is_ok() {
                    let mono = now.mono;
                    (seat.heard, seat.pinged, seat.waiting) = (mono, mono, [NOTHING; WAITING]);
                    seat.refused = false;
                    seat.waits(b'l', 0, mono);
                    if let Some(to) = self.links.get_mut(i) {
                        *to = Some(link);
                    }
                } else {
                    seat.retry = now.mono + RETRY_NS;
                }
            }
            Got::Stream(link) => {
                self.stream = Some(link);
                let d = &mut self.desk;
                (d.stream_up, d.stream_asked, d.stream_heard) = (true, false, now.mono);
                d.account.want();
            }
            Got::List(list, round, body) => self.list(list, round, &body, now),
            Got::Rest {
                key: stops::TIME,
                status,
                code,
                ..
            } => self.desk.time_answered(status, code, now.mono),
            Got::Rest {
                key,
                post,
                status,
                code,
            } => {
                let away = real::away_ms(status);
                self.desk.pause(away, now.mono);
                if road::is_key(key) {
                    self.desk.road_answered(key, status, code, now);
                } else {
                    self.desk.rest_answered(key, post, status, code, now.mono);
                }
            }
            Got::Away {
                key,
                status,
                code,
                ms,
            } => {
                self.desk.pause(ms, now.mono);
                self.desk.road_answered(key, status, code, now);
            }
            Got::Failed(want, retry_after_ms) => {
                let wait = Ns::try_from(retry_after_ms).unwrap_or(0) * NS_IN_MS;
                let again = now.mono + RETRY_NS.max(wait);
                match want {
                    Want::Api(i) => {
                        if let Some(seat) = self.desk.seats.get_mut(i) {
                            (seat.wanted, seat.retry) = (false, again);
                        }
                    }
                    Want::Stream(_) => {
                        self.desk.stream_asked = false;
                        self.desk.stream_retry = again;
                    }
                    Want::Rest { key, .. } if key == stops::TIME => {
                        self.desk.pause(retry_after_ms, now.mono);
                        self.desk.skew.lost();
                    }
                    Want::Rest { post, key, .. } if !road::is_key(key) => {
                        self.desk.pause(retry_after_ms, now.mono);
                        self.desk.rest_answered(key, post, 0, 0, now.mono);
                    }
                    // no word: the core asks by its own clock
                    Want::Rest { .. } => {
                        self.desk.pause(retry_after_ms, now.mono);
                        self.desk.road_lost(now);
                    }
                    Want::Get(_, _, round) => {
                        self.desk.pause(retry_after_ms, now.mono);
                        if self.desk.resting.listing.map(stops::round_of) == Some(round) {
                            self.desk.not_audited();
                        }
                        self.desk.account.not_before(now.mono + wait);
                        if self.desk.account.round.is_some_and(|r| r.asked == round) {
                            self.desk.account.failed(now.mono);
                        }
                    }
                }
            }
        }
    }

    fn list(&mut self, list: List, round: Ns, body: &[u8], now: Tick) {
        // an answer to a round that was given up says nothing
        let stops = stops::is_stops(round) && round != AUDIT_MODE;
        if stops && self.desk.resting.listing.map(stops::round_of) != Some(round) {
            return;
        }
        let audit = stops || round == AUDIT_MODE;
        if !audit && self.desk.account.round.is_none_or(|r| r.asked != round) {
            return;
        }
        let rows = json::parse(body).filter(|_| body.trim_ascii_start().starts_with(b"["));
        let Some(rows) = rows else {
            let code = json::parse(body).and_then(|v| v.get(b"code").and_then(Val::code));
            if code == Some(skew::OUT_OF_TIME) {
                self.desk.out_of_time();
            }
            self.desk.tell(Told::Alarm(Trouble::Unreadable));
            self.desk.account.failed(now.mono);
            return;
        };
        if list == List::SymbolConfig {
            self.desk.mode_seen.fill(false);
        }
        if audit {
            let desk = &mut self.desk;
            let asked = desk.resting.listing.unwrap_or(0);
            self.hearer
                .list(list, body, &mut |h| desk.listed(list, h, now, asked));
            match list {
                List::SymbolConfig => self.desk.mode_read(now.mono),
                _ => self.desk.audited(now.mono),
            }
            return;
        }
        if list == List::Commissions {
            if rows.items().next().is_some() {
                self.desk.refused = true;
                self.desk.tell(Told::Alarm(Trouble::NotOurs));
            }
            self.desk.check_since = None;
        } else {
            let desk = &mut self.desk;
            self.hearer
                .list(list, body, &mut |h| desk.listed(list, h, now, round));
            match list {
                List::OpenOrders => desk.account.orders_in(),
                List::Positions => desk.account.positions_in(),
                List::OpenAlgo => desk.account.algos_in(),
                List::SymbolConfig => {
                    desk.mode_read(now.mono);
                    desk.account.mode_in();
                }
                _ => {}
            }
        }
        // nothing is judged before the account is known to be ours
        if self.desk.check_since.is_some() || self.desk.refused {
            return;
        }
        let complete = self.desk.account.complete();
        if let Some(asked) = self.desk.account.judge(now.mono) {
            self.judged(asked, now);
        }
        // after the judging, so that the answers are not news against this round
        if complete && self.desk.account.started {
            self.ask_open(now);
        }
    }

    /// A believed pair of lists: the account as it is.
    fn judged(&mut self, asked: Ns, now: Tick) {
        let sig_ms = now.at.div_euclid(NS_IN_MS);
        let count = self.desk.ledger;
        let floor = self.desk.account.floor;
        let first = !self.desk.account.started;
        if first {
            self.first_look(now);
        }
        // an earlier run's orders: forgotten if gone, else cancelled, again each round until the list lacks them
        let mut old_open = false;
        for r in count.open().filter(|r| r.id <= floor) {
            if self.desk.account.open_order(r.id) {
                old_open = true;
                let act = Act::Cancel {
                    id: OrderId(r.id),
                    coin: r.coin,
                    sig_ms,
                };
                self.put(&act, now);
            } else {
                self.desk.ledger.forget(OrderId(r.id));
                // an own stop is no open order: the list of conditional orders tells of one left
                if first && r.kind != Kind::OwnStop {
                    let gone = Difference::OrderGone(OrderId(r.id));
                    self.desk.tell(Told::Alarm(Trouble::Differs(gone)));
                }
            }
        }
        let desk = &mut self.desk;
        desk.compare(first);
        if !desk.account.settled {
            // whatever is there before the first entry was not bought by this run
            desk.leftover();
            let saved = desk.account.saved;
            let equal = !desk.account.differences(&saved, &mut |_| {});
            let flat = desk.account.positions().is_empty();
            desk.account.settled =
                desk.account.strange_order().is_none() && !old_open && (flat || equal);
        }
        let was = desk.held_back;
        desk.held_back = old_open;
        if !desk.held_back {
            if was && desk.restarted {
                desk.poll_until = now.mono + POLL_NS;
            }
            if was && !desk.account.positions().is_empty() {
                desk.account.second_word(now.mono);
            }
            desk.words(asked, sig_ms);
        }
        desk.changed();
        let held = desk
            .leftovers
            .iter()
            .flatten()
            .any(|&(c, s, _)| desk.ledger.coins(c, s) > 0);
        let account = &mut desk.account;
        if !account.settled || account.foreign || account.odd || old_open || held {
            account.again(now.mono);
        }
    }

    /// The first believed pair: what it differs from the disk in is said, its coins become the count and the core's to sell.
    fn first_look(&mut self, now: Tick) {
        let desk = &mut self.desk;
        desk.account.started = true;
        desk.started_at = now.mono;
        let mut differs = [None; ROWS];
        let mut n = 0;
        let saved = desk.account.saved;
        desk.account.differences(&saved, &mut |d| {
            if let Some(to) = differs.get_mut(n) {
                *to = Some(d);
                n += 1;
            }
        });
        for d in differs.into_iter().flatten() {
            desk.tell(Told::Alarm(Trouble::Differs(d)));
        }
        let account = &desk.account;
        let held = account.positions().iter();
        desk.ledger
            .hold(held.map(|p| (p.coin, p.side, p.qty, p.px)));
        if !account.positions().is_empty() {
            desk.account.second_word(now.mono);
        }
    }

    /// `order.status` of each open order of this run: after a gap a fill or a death may have gone unheard.
    fn ask_open(&mut self, now: Tick) {
        let sig_ms = now.at.div_euclid(NS_IN_MS);
        let ledger = self.desk.ledger;
        let floor = self.desk.account.floor;
        for r in ledger.open().filter(|r| r.id > floor) {
            let act = Act::Ask {
                id: OrderId(r.id),
                coin: r.coin,
                sig_ms,
            };
            self.put(&act, now);
        }
    }

    fn drop_stream(&mut self) {
        self.stream = None;
        let d = &mut self.desk;
        d.stream_up = false;
        d.stream_asked = false;
        d.key_asked = NEVER;
        d.tell(Told::Alarm(Trouble::Lost(2)));
    }

    /// Drops a connection and asks by the other one about every order whose request had no reply.
    fn drop_seat(&mut self, i: usize, now: Tick) {
        if let Some(link) = self.links.get_mut(i) {
            *link = None;
        }
        let Some(seat) = self.desk.seats.get_mut(i) else {
            return;
        };
        let waiting = seat.waiting;
        (seat.ready, seat.waiting, seat.retry) = (false, [NOTHING; WAITING], now.mono);
        self.desk.primary = 1 - i;
        self.desk.tell(Told::Alarm(Trouble::Lost(i)));
        self.ask_about(&waiting, now);
    }

    /// A request with no reply for [`STUCK_NS`]: its order is asked about by the other connection at once, without waiting for
    /// this one to be given up.
    fn ask_stuck(&mut self, i: usize, now: Tick) {
        let Some(seat) = self.desk.seats.get_mut(i) else {
            return;
        };
        let mut stuck = [NOTHING; WAITING];
        let mut any = false;
        for (w, to) in seat.waiting.iter_mut().zip(&mut stuck) {
            if matches!(w.letter, b'n' | b'x') && !w.asked && now.mono - w.at > STUCK_NS {
                w.asked = true;
                (*to, any) = (*w, true);
            }
        }
        if any {
            self.ask_about(&stuck, now);
        }
    }

    /// `order.status` of the orders of these requests: closes first, entries last.
    fn ask_about(&mut self, waiting: &[Waiting; WAITING], now: Tick) {
        let sig_ms = now.at.div_euclid(NS_IN_MS);
        for kinds in [
            [Kind::Market, Kind::StopLimit],
            [Kind::OwnStop, Kind::OwnStop],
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
    fn keep(&mut self, now: Tick) {
        let mono = now.mono;
        for i in 0..2 {
            let up = self.links.get(i).is_some_and(Option::is_some);
            let Some(seat) = self.desk.seats.get_mut(i) else {
                continue;
            };
            if !up {
                if !seat.wanted && mono >= seat.retry {
                    seat.wanted = self.desk.maker.want(Want::Api(i));
                }
                continue;
            }
            if seat.refused && !self.desk.stopped && mono >= seat.retry {
                (seat.refused, seat.waiting) = (false, [NOTHING; WAITING]);
                if let Some(link) = self.links.get_mut(i) {
                    *link = None;
                }
                continue;
            }
            if mono - seat.heard > DEAD_NS || seat.age(mono) > DEAD_NS {
                self.drop_seat(i, now);
                continue;
            }
            if mono - seat.pinged >= PING_NS {
                seat.pinged = mono;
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
            if mono - d.stream_heard > DEAD_NS {
                self.drop_stream();
            } else if mono - d.stream_pinged >= PING_NS {
                d.stream_pinged = mono;
                if self.stream.as_mut().is_some_and(|l| l.ping().is_err()) {
                    self.drop_stream();
                }
            }
        }
        self.listen_key(now);
        self.ask_positions(now);
        self.desk.ask_time(now);
        self.desk.go_blind(now);
        self.desk.release(None, mono);
        self.desk.looks(mono);
        self.desk.look_at_clock(mono);
        self.lists(now);
        self.desk.beat(mono);
    }

    /// Asked again every second while there is no stream, and every half hour to keep the key alive.
    fn listen_key(&mut self, now: Tick) {
        let d = &self.desk;
        let every = if d.stream_up { KEY_NS } else { PING_NS };
        if now.mono - d.key_asked < every || d.stream_asked || now.mono < d.stream_retry {
            return;
        }
        let Some(i) = self.route(true, now.mono) else {
            return;
        };
        self.desk.writer.listen_key(&mut self.desk.out);
        if let Some(link) = self.links.get_mut(i).and_then(Option::as_mut) {
            if link.send(&self.desk.out).is_ok() {
                self.desk.key_asked = now.mono;
            } else {
                self.drop_seat(i, now);
            }
        }
    }

    /// A round of lists, when one is due and the minute's weight has room for it.
    fn lists(&mut self, now: Tick) {
        let d = &mut self.desk;
        if d.stream_up && !d.refused && now.mono >= d.rest_until {
            d.read_mode_again(now);
        }
        if now.mono < d.rest_until {
            d.account.not_before(d.rest_until);
            return;
        }
        if !d.stream_up || d.refused || !d.account.due(now.mono) {
            return;
        }
        let mut traded = [None; ROWS];
        let mut n = 0;
        for r in d.ledger.open() {
            if !traded.contains(&Some(r.coin)) {
                if let Some(to) = traded.get_mut(n) {
                    *to = Some(r.coin);
                    n += 1;
                }
            }
        }
        // the weights of the exchange's pages: open orders of all symbols 40, a symbol's trades 5, positions 5, income 30
        let trades = u32::try_from(n).unwrap_or(u32::MAX).saturating_mul(5);
        let income = if d.check_since.is_some() { 30 } else { 0 };
        // at the start the conditional orders (the list of open orders does not show them) and the coins' margin are asked too
        let algos = if d.account.started { 0 } else { 45 };
        let cost = trades
            .saturating_add(45 + income + algos)
            .min(WEIGHT_MINUTE);
        let at_ms = d.exchange_ms(now);
        if !d.weigh(cost, at_ms) {
            let left = 60_000 - at_ms.rem_euclid(60_000);
            d.account.not_before(now.mono + left * NS_IN_MS);
            return;
        }
        d.account.asking(now.mono, now.at);
        let ms = u64::try_from(at_ms).unwrap_or(0);
        if let Some(since) = d.check_since {
            let since = u64::try_from(since).unwrap_or(0).saturating_add(1);
            recover::commissions(&d.writer, since, ms, &mut d.out);
            d.get(List::Commissions, now.mono);
        }
        for coin in traded.iter().flatten() {
            if let Some(c) = d.coins.get(*coin) {
                recover::trades(&d.writer, &c.symbol, None, ms, &mut d.out);
                d.get(List::Trades, now.mono);
            }
        }
        recover::open_orders(&d.writer, ms, &mut d.out);
        d.get(List::OpenOrders, now.mono);
        if !d.account.started {
            recover::open_algo_orders(&d.writer, ms, &mut d.out);
            d.get(List::OpenAlgo, now.mono);
            recover::symbol_config(&d.writer, ms, &mut d.out);
            d.get(List::SymbolConfig, now.mono);
        }
        recover::positions(&d.writer, ms, &mut d.out);
        d.get(List::Positions, now.mono);
    }
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// The closes whose stamp was refused go again, once the exchange's time is learned.
    fn send_again(&mut self, now: Tick) {
        if self.desk.skew.wanted() || self.desk.fired || self.desk.fenced || self.desk.refused {
            return;
        }
        let sig_ms = now.at.div_euclid(NS_IN_MS);
        for i in 0..HELD {
            let Some((id, _)) = self.desk.again.get_mut(i).and_then(Option::take) else {
                continue;
            };
            let Some(r) = self.desk.ledger.row(id).copied().filter(|r| r.open) else {
                continue;
            };
            let act = Act::Send(Order {
                id,
                coin: r.coin,
                side: r.side,
                kind: r.kind,
                px: r.px,
                qty: r.qty.saturating_sub(r.filled),
                sig_ms,
                at_ms: sig_ms,
            });
            self.desk.ledger.unsent(id);
            if self.desk.limits.take(&act, self.desk.exchange_ms(now)) {
                self.put(&act, now);
            } else {
                self.desk.held_back_why(&act, "our order limit");
                self.desk.refuse(&act, sig_ms, -1015);
            }
        }
    }
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// The exchange's time as a request is stamped with it, ms.
    fn exchange_ms(&self, now: Tick) -> i64 {
        now.at.div_euclid(NS_IN_MS).saturating_add(self.skew.ms())
    }

    /// A stamp was refused, or the clock has jumped.
    fn out_of_time(&mut self) {
        if !self.clock_doubt && self.turn_at - self.clock_told >= AGAIN_TOLD_NS {
            self.clock_told = self.turn_at;
            self.tell(Told::Alarm(Trouble::Clock));
        }
        self.clock_doubt = true;
        self.skew.refused();
    }

    /// The poll's pair only: an act's time is its event's, read before whatever waited in front of it.
    fn watch_clock(&mut self, now: Tick) {
        if std::mem::take(&mut self.apart) {
            return;
        }
        let Some(last) = self.last_tick.replace(now) else {
            return;
        };
        if (now.at - last.at - (now.mono - last.mono)).abs() > JUMP_NS {
            (self.jumped, self.learned_at) = (true, NEVER);
            self.out_of_time();
        }
    }

    fn ask_time(&mut self, now: Tick) {
        let paused = now.mono < self.rest_until;
        let wall = now.at.div_euclid(NS_IN_MS);
        if paused || now.mono < self.time_next || !self.skew.ask(wall, now.mono) {
            return;
        }
        self.out.clear();
        self.out.extend_from_slice(skew::PATH.as_bytes());
        if !self.send_rest(false, stops::TIME, now) {
            self.skew.lost();
        }
    }

    fn time_answered(&mut self, status: u16, server_ms: i64, now: Ns) {
        self.pause(real::away_ms(status), now);
        let before = self.skew.ms();
        let learned = (status == 200)
            .then(|| self.skew.learned(server_ms, now))
            .flatten();
        let Some(error) = learned else {
            self.skew.lost();
            self.time_next = now + PING_NS;
            return;
        };
        // one late request is no wrong clock
        let moved = (self.skew.ms() - before).abs() > error / NS_IN_MS + 2;
        if moved {
            self.resting.hurry(now);
        } else {
            self.skew.keep(before);
        }
        self.learned_at = now;
        if error <= self.clock_limit || !moved && !self.jumped {
            (self.clock_doubt, self.jumped) = (false, false);
        }
    }

    /// Lets the held closes go as refused: the one asked about, else those that have waited too long.
    fn release(&mut self, asked: Option<OrderId>, now: Ns) {
        for i in 0..HELD {
            let Some((id, since)) = self.again.get(i).copied().flatten() else {
                continue;
            };
            if asked.map_or(now - since < HELD_NS, |a| a != id) {
                continue;
            }
            if let Some(to) = self.again.get_mut(i) {
                *to = None;
            }
            let said = Said::Rejected {
                code: skew::OUT_OF_TIME,
            };
            self.ledger.heard(id, said);
            self.changed();
            if id.0 > self.account.floor {
                let stamp_ms = self.last_tick.map_or(0, |t| t.at.div_euclid(NS_IN_MS));
                self.tell(Told::Answer(Answer { id, stamp_ms, said }));
            }
        }
    }

    /// Nothing is asked over REST for `ms`.
    fn pause(&mut self, ms: i64, now: Ns) {
        if ms <= 0 {
            return;
        }
        let wait = Ns::try_from(ms).unwrap_or(0).saturating_mul(NS_IN_MS);
        self.rest_until = self.rest_until.max(now.saturating_add(wait));
        if wait > stops::SHORT_NS {
            self.ban_until = self.ban_until.max(now.saturating_add(wait));
        }
        if now - self.paused_told >= AGAIN_TOLD_NS {
            self.paused_told = now;
            self.tell(Told::Alarm(Trouble::Paused));
        }
    }

    /// A restart whose lists do not come: the coins the state file names are told on its word, twice, as the lists' would be.
    fn go_blind(&mut self, now: Tick) {
        if self.account.started || self.refused || self.first_turn == NEVER {
            return;
        }
        let held = self.ledger.holdings().any(|h| h.qty > 0);
        let due = match self.blind {
            0 => now.mono - self.first_turn >= BLIND_NS,
            1 => now.mono - self.blind_at >= start::WORD_NS,
            _ => now.mono - self.blind_at >= AGAIN_TOLD_NS,
        };
        if !held || !due {
            return;
        }
        if self.blind != 1 {
            self.tell(Told::Alarm(Trouble::Blind));
        }
        if self.blind < 2 {
            let stamp_ms = now.at.div_euclid(NS_IN_MS);
            let count = self.ledger;
            for h in count.holdings().filter(|h| h.qty > 0) {
                self.tell(Told::Position {
                    coin: h.coin,
                    side: h.side,
                    qty: h.qty,
                    stamp_ms,
                    asked: now.at,
                });
            }
        }
        self.blind = self.blind.saturating_add(1).min(2);
        self.blind_at = now.mono;
    }

    /// Orders or coins have changed: the disk and what must rest follow.
    fn changed(&mut self) {
        (self.dirty, self.resting.stir) = (true, true);
    }

    fn tradable(&self, coin: Coin) -> bool {
        self.leverage.is_none() || self.mode.get(usize::from(coin.0)) == Some(&true)
    }

    /// The margin list is read: a coin it lacks is not known. One alarm for all that are not as assumed.
    fn mode_read(&mut self, now: Ns) {
        self.mode_next = now + MODE_EVERY_NS;
        for (mode, seen) in self.mode.iter_mut().zip(&self.mode_seen) {
            *mode &= *seen;
        }
        self.mode_listed = true;
        if !self.pool_awaited {
            self.mode_alarm();
        }
    }

    /// One alarm, naming the first coin of the pool whose margin is not as assumed.
    fn mode_alarm(&mut self) {
        let off = |row: &[bool], i: usize| row.get(i).copied().unwrap_or(false);
        let first = self.mode.iter().enumerate().find_map(|(i, &mode)| {
            let coin = Coin(u16::try_from(i).ok()?);
            let pooled = !off(&self.foreign, i) && !off(&self.unpooled, i);
            (!mode && pooled && self.coins.get(coin).is_some()).then_some(coin)
        });
        if let Some(coin) = first.filter(|_| self.leverage.is_some()) {
            self.tell(Told::Alarm(Trouble::Mode(coin)));
        }
    }

    fn read_mode_again(&mut self, now: Tick) {
        if !self.account.started || self.leverage.is_none() || now.mono < self.mode_next {
            return;
        }
        let at_ms = self.exchange_ms(now);
        if !self.weigh(5, at_ms) {
            return;
        }
        // a lost one is asked again in a minute
        self.mode_next = now.mono + AGAIN_TOLD_NS;
        let ms = u64::try_from(at_ms).unwrap_or(0);
        recover::symbol_config(&self.writer, ms, &mut self.out);
        self.get(List::SymbolConfig, AUDIT_MODE);
    }

    fn clock_fine_at(&self, now: Ns) -> bool {
        self.clock_error <= self.clock_limit && now - self.clock_heard < CLOCK_SILENT_NS
    }

    /// Notes the time of a word about the clock; says once when the clock stops being good enough.
    fn look_at_clock(&mut self, now: Ns) {
        if std::mem::take(&mut self.clock_word) {
            self.clock_heard = now;
            let fresh = self.learned_at != NEVER && now - self.learned_at >= SURE_NS;
            if fresh && !self.skew.wanted() && self.clock_error <= self.clock_limit {
                (self.clock_doubt, self.jumped) = (false, false);
            }
        }
        let fine = self.clock_fine_at(now);
        if self.clock_fine && !fine {
            self.tell(Told::Alarm(Trouble::Clock));
        }
        self.clock_fine = fine;
    }

    /// The request in `out`, asked over HTTPS for the round written at `round`.
    fn get(&mut self, list: List, round: Ns) {
        let asked =
            Text::new(&self.out).is_some_and(|path| self.maker.want(Want::Get(list, path, round)));
        if !asked {
            self.account.failed(round);
        }
    }

    /// Counts `cost` of the minute's weight for what goes out whatever the count says.
    fn spend(&mut self, cost: u32, at_ms: i64) {
        let _ = self.weigh(0, at_ms);
        self.weight = self.weight.saturating_add(cost);
    }

    /// Takes `cost` of the minute's weight; `false` = no room.
    fn weigh(&mut self, cost: u32, at_ms: i64) -> bool {
        let minute = at_ms.div_euclid(60_000);
        if minute != self.minute {
            (self.minute, self.weight) = (minute, 0);
        }
        let room = self.weight.saturating_add(cost) <= WEIGHT_MINUTE;
        if room {
            self.weight += cost;
        }
        room
    }

    fn tell(&mut self, what: Told) {
        // the account's word of a dummy that filled is no news to the core: it would take the coins for a lot of its own
        if let Told::Position {
            coin,
            side,
            qty,
            stamp_ms,
            ..
        } = what
        {
            // a word of nothing held is no dummy's doing: the core hears of a lot a stop has closed
            if let Some(n) = self.dummys_position(coin, side).filter(|_| qty > 0) {
                // hidden means sold: the dummy's own word may be late or lost
                self.dummy_filled(n, qty, stamp_ms);
                return;
            }
            if let Some(n) = self.triggers_position(coin, side).filter(|_| qty > 0) {
                self.trigger_filled(n, qty, stamp_ms);
                return;
            }
            // someone else's lot where a trigger waits: the trigger dummies are over, the word goes on
            if qty > 0 && !self.ours(coin, side) {
                if let Some(t) = self.trigger.as_deref_mut() {
                    if t.foreign(coin, side) {
                        self.tell(Told::Alarm(Trouble::DummiesOff(coin)));
                    }
                }
            }
        }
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

    /// The dummy whose doing a position of `coin` and `side` is, with no lot and no order of ours there.
    fn dummys_position(&self, coin: Coin, side: Side) -> Option<u32> {
        let n = self.dummy.as_deref()?.behind(coin, side)?;
        (!self.ours(coin, side)).then_some(n)
    }

    /// The same of a trigger dummy.
    fn triggers_position(&self, coin: Coin, side: Side) -> Option<u32> {
        let n = self.trigger.as_deref()?.mine(coin, side)?;
        (!self.ours(coin, side)).then_some(n)
    }

    /// Is a lot or an order of ours on this coin and side?
    fn ours(&self, coin: Coin, side: Side) -> bool {
        let mut open = self.ledger.open();
        self.ledger.coins(coin, side) != 0 || open.any(|r| r.coin == coin && r.side == side)
    }

    fn held_back_why(&mut self, act: &Act, why: &'static str) {
        if let Act::Send(o) = act {
            if let Some(to) = self.held_why.get_mut(o.id.0 as usize % WORDS) {
                *to = (o.id.0, why);
            }
        }
    }

    /// An act that did not go out: the core hears it of a placing and of a cancel, which it paces; a question it asks again by
    /// its own clock.
    fn refuse(&mut self, act: &Act, stamp_ms: i64, code: i32) {
        let (id, code) = match *act {
            Act::Send(o) => (o.id, code),
            Act::Cancel { id, .. } => (id, NOT_CANCELLED),
            Act::Ask { .. } | Act::AskPosition { .. } => return,
        };
        self.tell(Told::Answer(Answer {
            id,
            stamp_ms,
            said: Said::Rejected { code },
        }));
    }

    /// May the exchange be taken at its word that order `id` does not exist? Only of a question written after the order's window,
    /// the clock's error and [`LATE_NS`] had passed since the order.
    fn surely_not_coming(&self, id: OrderId) -> bool {
        let Some(&(n, sent)) = self.born.get(id.0 as usize % BORN) else {
            return true;
        };
        if n != id.0 {
            return true;
        }
        let w = self.writer.windows;
        let window = match self.ledger.row(id).map(|r| r.kind) {
            Some(Kind::Entry) => w.entry_ms,
            _ => w.close_ms,
        };
        let window = Ns::try_from(window).unwrap_or(0) * NS_IN_MS;
        self.question_at
            .is_some_and(|asked| asked >= sent + window + self.clock_error + LATE_NS)
    }

    /// The ledger and, for the core's own orders, the core.
    fn answer(&mut self, a: Answer) {
        if a.said == Said::Unknown && !self.surely_not_coming(a.id) {
            return;
        }
        let late = Said::Rejected {
            code: skew::OUT_OF_TIME,
        };
        if a.said == late {
            self.out_of_time();
            // a close is not given up for its stamp: it goes again, and the core hears of that one
            let row = self.ledger.row(a.id).filter(|r| r.kind != Kind::Entry);
            if self.reply == Some(b'n') && row.is_some_and(|r| r.open) {
                let held = self.again.iter().flatten().any(|h| h.0 == a.id);
                if held {
                    return;
                }
                if let Some(to) = self.again.iter_mut().find(|h| h.is_none()) {
                    *to = Some((a.id, self.turn_at));
                    return;
                }
            }
        }
        if let Said::Filled { .. } = a.said {
            self.mark_ms = self.mark_ms.max(a.stamp_ms);
        }
        let entry = self.ledger.row(a.id).filter(|r| r.kind == Kind::Entry);
        let entry = entry.map(|r| (r.coin, r.side));
        let before = entry.map_or(0, |(c, s)| self.ledger.coins(c, s));
        self.own_answer(&a);
        let usd = self.ledger.heard(a.id, a.said);
        if entry.is_none() && usd != 0 {
            if let Some(to) = self.realized.get_mut(a.id.0 as usize % WORDS) {
                let had = if to.0 == a.id.0 { to.1 } else { 0 };
                *to = (a.id.0, had.saturating_add(usd));
            }
        }
        // coins where there were none: a new lot
        if let Some((coin, side)) = entry {
            if before <= 0 && self.ledger.coins(coin, side) > 0 {
                let px: Px = match a.said {
                    Said::Filled { px, .. } | Said::State { px, .. } => px,
                    _ => 0,
                };
                self.lot_opened(coin, side, px);
            }
        }
        self.changed();
        if self.ledger.spilt {
            self.tell(Told::Alarm(Trouble::Spilt));
        }
        if a.id.0 > self.account.floor {
            self.tell(Told::Answer(a));
        }
    }

    fn sold_beside(
        &mut self,
        coin: Coin,
        side: Side,
        px: Px,
        qty: Qty,
        stamp_ms: i64,
        guard: bool,
    ) {
        self.account.news += 1;
        self.mark_ms = self.mark_ms.max(stamp_ms);
        let usd = self.ledger.closed(coin, side, qty, px);
        self.changed();
        self.want_position(coin, side);
        self.tell(Told::Sold(Sold {
            coin,
            side,
            px,
            qty,
            usd,
            stamp_ms,
            guard,
        }));
    }

    /// News of the account on either road.
    fn heard(&mut self, seat: usize, heard: Heard<'_>, now: Tick) {
        match heard {
            Heard::Answer(a) => {
                self.account.news += 1;
                self.shot_heard(&a, seat < 2);
                self.answer(a);
            }
            Heard::LoggedOn => {
                self.logged = true;
                if let Some(s) = self.seats.get_mut(seat) {
                    s.ready = true;
                }
            }
            Heard::ListenKey(key) => self.listen_key_is(key),
            Heard::Dummy(DummyWord::Sale { n, stamp_ms }) if n >= trigger::FIRST => {
                if stamp_ms > self.mark_ms {
                    (self.mark_ms, self.dirty) = (stamp_ms, true);
                }
            }
            Heard::Dummy(DummyWord::SaleRefused { n, .. }) if n >= trigger::FIRST => {
                self.trigger_sale_refused(n);
            }
            Heard::Dummy(word) => self.dummy_heard(word),
            Heard::Trigger(word) => self.trigger_heard(word),
            Heard::OwnStop {
                id,
                state,
                stamp_ms,
            } => self.own_heard(id, state, stamp_ms),
            // a list's row: taken where the lists are read
            Heard::OwnListed(client) => self.own_listed(client, now.mono),
            Heard::Stop(code) => {
                self.stopped = true;
                self.tell(Told::Alarm(Trouble::Stop(code)));
            }
            Heard::Hold { until_ms, .. } => self.limits.hold(until_ms),
            Heard::Count { ten_s, minute } => {
                self.limits.told(ten_s, minute, self.exchange_ms(now));
            }
            Heard::StreamLost => self.stream_up = false,
            // closed by the stop that rests there or by the safety program: the count follows, the core learns it from the
            // account's word, the record and the brake from this
            Heard::StopFill {
                coin,
                side,
                px,
                qty,
                stamp_ms,
            } => self.sold_beside(coin, side, px, qty, stamp_ms, false),
            Heard::GuardFill {
                coin,
                side,
                px,
                qty,
                stamp_ms,
            } => self.sold_beside(coin, side, px, qty, stamp_ms, true),
            Heard::Resting { .. } | Heard::Mode { .. } => {}
            Heard::Failed {
                what,
                code: skew::OUT_OF_TIME,
            } => {
                self.out_of_time();
                if what == Setup::Positions {
                    self.unanswered();
                }
                if what == Setup::Logon {
                    self.refused_at_opening(seat, now);
                }
            }
            Heard::Failed { what, .. } => match what {
                Setup::Logon => {
                    self.refused_at_opening(seat, now);
                    self.tell(Told::Alarm(Trouble::Lost(seat)));
                }
                Setup::ListenKey => {
                    if self.stream_up {
                        // a renewal: the key lives on for half an hour yet
                        self.key_asked = now.mono - KEY_NS + KEY_RETRY_NS;
                    }
                    self.tell(Told::Alarm(Trouble::Unreadable));
                }
                Setup::Positions => {
                    self.unanswered();
                    self.tell(Told::Alarm(Trouble::Unreadable));
                }
            },
            Heard::Foreign { coin, .. } => {
                self.account.news += 1;
                self.account.foreign = true;
                self.account.want();
                self.tell(Told::Alarm(Trouble::Foreign(coin)));
            }
            Heard::Broken => self.tell(Told::Alarm(Trouble::Unreadable)),
            Heard::Position(p) => {
                if seat < 2 {
                    // a row of the reply to our question
                    if let Some(to) = self.rows.iter_mut().find(|r| r.is_none()) {
                        *to = Some(Held {
                            coin: p.coin,
                            side: p.side,
                            qty: p.coins,
                            stamp_ms: p.stamp_ms,
                            px: p.px,
                        });
                    }
                } else {
                    self.account.news += 1;
                    if self.ledger.coins(p.coin, p.side) != p.coins
                        && self.dummys_position(p.coin, p.side).is_none()
                        && self.triggers_position(p.coin, p.side).is_none()
                    {
                        // the fill may follow: looked at a second later
                        self.check_at.get_or_insert(now.mono + PING_NS);
                    }
                    if !self.held_back {
                        self.tell(Told::Position {
                            coin: p.coin,
                            side: p.side,
                            qty: p.coins,
                            stamp_ms: p.stamp_ms,
                            asked: 0,
                        });
                    }
                }
            }
            // the core asks by its own clock
            Heard::Ask(_) => {}
        }
    }

    /// The first request of order connection `seat` was refused: it takes nothing, and is made again in a second, or once the
    /// exchange's hold is over (too many requests), unless the code says that the key itself is no good.
    fn refused_at_opening(&mut self, seat: usize, now: Tick) {
        let held = self.limits.held_ms(self.exchange_ms(now));
        let wait = PING_NS.max(Ns::try_from(held).unwrap_or(0).saturating_mul(NS_IN_MS));
        if let Some(s) = self.seats.get_mut(seat) {
            (s.ready, s.refused, s.retry) = (false, true, now.mono + wait);
        }
    }

    fn listen_key_is(&mut self, key: &[u8]) {
        if self.stream_up {
            // a renewal that brings another key: the old stream may be deaf
            if self.key.get(..self.key_len) != Some(key) {
                self.stream_up = false;
            }
            return;
        }
        if self.stream_asked {
            return;
        }
        let mut path = [0_u8; 256];
        let head = b"/private/ws/";
        let n = head.len() + key.len();
        if let (Some(to), Some(kept)) = (path.get_mut(..n), self.key.get_mut(..key.len())) {
            let (a, b) = to.split_at_mut(head.len());
            a.copy_from_slice(head);
            b.copy_from_slice(key);
            kept.copy_from_slice(key);
            self.key_len = key.len();
            if let Some(path) = Text::new(to) {
                self.stream_asked = self.maker.want(Want::Stream(path));
            }
        }
    }

    /// A row of a REST list: what it says of an order goes on as news does, but it does not count as news against its own round.
    fn listed(&mut self, list: List, heard: Heard<'_>, now: Tick, asked: Ns) {
        match (list, heard) {
            (List::OpenOrders, Heard::Answer(a)) => {
                self.account.found(a.id);
                self.answer(a);
            }
            (List::OpenOrders, Heard::Foreign { coin, .. }) => self.account.strange(coin),
            (List::OpenAlgo, Heard::Resting { coin, side, id }) => {
                self.stop_stands(coin, side, id, now.mono, asked);
            }
            (
                List::SymbolConfig,
                Heard::Mode {
                    coin,
                    leverage,
                    cross,
                },
            ) => {
                let good = self.leverage.is_none_or(|l| l == leverage && cross);
                let at = usize::from(coin.0);
                if let (Some(to), Some(seen)) = (self.mode.get_mut(at), self.mode_seen.get_mut(at))
                {
                    (*to, *seen) = (good, true);
                }
            }
            (List::Positions, Heard::Position(p)) => self.account.position(Held {
                coin: p.coin,
                side: p.side,
                qty: p.coins,
                stamp_ms: p.stamp_ms,
                px: p.px,
            }),
            (List::Trades, Heard::Answer(a)) => self.answer(a),
            // a trade of an order the run does not know is told by the positions
            (List::Trades, Heard::Foreign { .. }) => {}
            (_, other) => self.heard(2, other, now),
        }
    }

    /// Orders and coins of nobody, by a believed pair: entries are closed while one is there. Coins are of nobody once two believed
    /// pairs in a row (or one after a fill of nobody) do not agree with the count; the count then takes the account's word, so that
    /// a sale of them is counted right.
    fn compare(&mut self, first: bool) {
        let mut mismatch = [None; HELD];
        let mut n = 0;
        self.account.differences(&self.ledger, &mut |d| {
            if let Some(to) = mismatch.get_mut(n) {
                *to = Some(d);
                n += 1;
            }
        });
        let was = self.account.foreign;
        let confirmed = n > 0 && (self.account.odd || was);
        self.account.odd = n > 0 && !confirmed;
        if confirmed {
            for d in mismatch.into_iter().flatten() {
                self.tell(Told::Alarm(Trouble::Differs(d)));
                let Difference::Coins(coin, side, counted, there) = d else {
                    continue;
                };
                let ours = counted != 0 || self.ledger.open().any(|r| r.coin == coin);
                let known = self
                    .leftovers
                    .iter()
                    .flatten()
                    .any(|l| l.0 == coin && l.1 == side);
                if !ours && !known && there != 0 {
                    if let Some(to) = self.leftovers.iter_mut().find(|l| l.is_none()) {
                        // not named to the guard, as before it was counted
                        *to = Some((coin, side, true));
                    }
                }
            }
            let held = self.account.positions().iter();
            self.ledger
                .hold(held.map(|p| (p.coin, p.side, p.qty, p.px)));
        }
        let strangers = !first
            && self
                .leftovers
                .iter()
                .flatten()
                .any(|&(c, s, told)| told && self.ledger.coins(c, s) > 0);
        let strange = self.account.strange_order();
        if let Some(coin) = strange.filter(|_| !was) {
            self.tell(Told::Alarm(Trouble::Differs(Difference::StrangeOrder(
                coin,
            ))));
        }
        self.account.foreign = strange.is_some() || strangers;
    }

    /// The coins of the believed round, to be looked at [`LEFTOVER_NS`] after the start.
    fn leftover(&mut self) {
        for p in self.account.positions() {
            let mut all = self.leftovers.iter().flatten();
            if !all.any(|l| l.0 == p.coin && l.1 == p.side) {
                if let Some(to) = self.leftovers.iter_mut().find(|l| l.is_none()) {
                    *to = Some((p.coin, p.side, false));
                }
            }
        }
    }

    fn want_position(&mut self, coin: Coin, side: Side) {
        let same = |w: &Option<(Coin, Side)>| *w == Some((coin, side));
        if !self.wanted.iter().any(same) {
            if let Some(to) = self.wanted.iter_mut().find(|w| w.is_none()) {
                *to = Some((coin, side));
            }
        }
    }

    /// The question in the air will not be answered: who waited for it waits for the next.
    fn unanswered(&mut self) {
        self.asking = None;
        for i in 0..HELD {
            if let Some((coin, side)) = self.flying.get_mut(i).and_then(Option::take) {
                self.want_position(coin, side);
            }
        }
    }

    /// The reply to question `n` about the positions: believed if no news came since it was written, else asked again.
    fn answered_positions(&mut self, n: u32, well: bool, now: Tick) {
        let Some(a) = self.asking.filter(|a| a.n == n) else {
            return;
        };
        if !well || a.news != self.account.news {
            self.unanswered();
            return;
        }
        self.asking = None;
        let stamp = now.at.div_euclid(NS_IN_MS);
        let polled = now.mono < self.poll_until;
        for i in 0..HELD {
            let Some((coin, side)) = self.flying.get_mut(i).and_then(Option::take) else {
                continue;
            };
            let listed = self.row(coin, side);
            // a poll tells these below
            let held = self.ledger.coins(coin, side) != 0;
            if !self.held_back && !(polled && (listed.is_some() || held)) {
                self.word(coin, side, listed, stamp, a.asked);
            }
        }
        if !polled || self.held_back {
            return;
        }
        for i in 0..HELD {
            if let Some(row) = self.rows.get(i).copied().flatten().filter(|r| r.qty != 0) {
                self.word(row.coin, row.side, Some(row), stamp, a.asked);
            }
        }
        let count = self.ledger;
        for h in count.holdings() {
            if self.row(h.coin, h.side).is_none() {
                self.word(h.coin, h.side, None, stamp, a.asked);
            }
        }
    }

    fn row(&self, coin: Coin, side: Side) -> Option<Held> {
        let mut rows = self.rows.iter().flatten();
        rows.find(|r| r.coin == coin && r.side == side).copied()
    }

    /// One word of a positions reply: no row = nothing held.
    fn word(&mut self, coin: Coin, side: Side, row: Option<Held>, stamp_ms: i64, asked: Ns) {
        self.tell(Told::Position {
            coin,
            side,
            qty: row.map_or(0, |r| r.qty),
            stamp_ms: row.map_or(stamp_ms, |r| r.stamp_ms),
            asked,
        });
    }

    /// The believed round's words: every position it holds, and every one the count holds that it lacks.
    fn words(&mut self, asked: Ns, now_ms: i64) {
        for i in 0..HELD {
            let Some(&p) = self.account.positions().get(i) else {
                break;
            };
            self.tell(Told::Position {
                coin: p.coin,
                side: p.side,
                qty: p.qty,
                stamp_ms: p.stamp_ms,
                asked,
            });
        }
        let count = self.ledger;
        for h in count.holdings() {
            let there = self.account.positions();
            if !there.iter().any(|p| p.coin == h.coin && p.side == h.side) {
                self.tell(Told::Position {
                    coin: h.coin,
                    side: h.side,
                    qty: 0,
                    stamp_ms: now_ms,
                    asked,
                });
            }
        }
    }

    /// What waits for its time: a position of the stream that the count did not explain, coins of the start still held.
    fn looks(&mut self, now: Ns) {
        if self.check_at.is_some_and(|at| now >= at) {
            self.check_at = None;
            self.account.want();
        }
        if !self.account.started || now - self.started_at < LEFTOVER_NS {
            return;
        }
        for i in 0..HELD {
            let Some(Some((coin, side, told))) = self.leftovers.get(i).copied() else {
                continue;
            };
            if !told && self.ledger.coins(coin, side) > 0 {
                if let Some(to) = self.leftovers.get_mut(i) {
                    *to = Some((coin, side, true));
                }
                self.account.foreign = true;
                self.account.want();
                self.tell(Told::Alarm(Trouble::Leftover(coin)));
            }
        }
    }

    fn watch_guard(&mut self, now: Ns) {
        // before the first pulse there is nothing to have stalled after
        if !self.pulse.guarded() || self.fenced || self.last_beat == NEVER {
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

    /// What the guard has answered.
    fn hear_guard(&mut self, now: Ns) {
        while let Some(r) = self.pulse.reply() {
            self.guard_said = now;
            match r {
                Reply::Fired if !self.fired => {
                    self.fired = true;
                    self.tell(Told::Alarm(Trouble::Fired));
                }
                Reply::Fired => {}
                Reply::Well => (self.fenced, self.guard_lost) = (false, false),
            }
        }
    }

    fn beat(&mut self, now: Ns) {
        // until the account is known to be ours the guard is not armed
        // with coins that the state file names, the guard hears of them from the first turn
        let unknown = self.check_since.is_some() && self.ledger.holdings().next().is_none();
        if !self.pulse.guarded() || self.refused || unknown {
            return;
        }
        self.watch_guard(now);
        self.hear_guard(now);
        // with no connection to sell by, a bot with something open goes silent and the guard takes over
        let able = self.seats.iter().any(|s| s.ready) || self.ledger.flat();
        let since = now - self.last_beat;
        let name_now = self
            .dummy
            .as_deref_mut()
            .is_some_and(|d| std::mem::take(&mut d.name_now))
            | self
                .trigger
                .as_deref_mut()
                .is_some_and(|t| std::mem::take(&mut t.name_now));
        let soon = since < pulse::BEAT_NS && !self.fenced || since < pulse::BEAT_NS / 10;
        if soon && !name_now || !able {
            return;
        }
        let mut bytes = [0; pulse::BEAT_MAX];
        let coins = &self.coins;
        let leftovers = &self.leftovers;
        // a coin of nobody's is not named: the guard takes it for a stranger's and sells
        let ours = |c: &Coin| !leftovers.iter().flatten().any(|l| l.0 == *c && l.2);
        // the coins held first
        let held = self
            .ledger
            .holdings()
            .map(|h| h.coin)
            .chain(self.ledger.open().map(|r| r.coin))
            .filter(ours)
            .chain(self.dummy.iter().flat_map(|d| d.coins()))
            .chain(self.trigger.iter().flat_map(|t| t.coins()));
        let (n, whole) = pulse::write(
            &mut bytes,
            now,
            self.writer.start(),
            held.filter_map(|c| coins.get(c).map(|c| c.symbol)),
        );
        if !whole {
            self.tell(Told::Alarm(Trouble::Spilt));
        }
        match self.pulse.beat(bytes.get(..n).unwrap_or(&[])) {
            Beat::Sent => {
                (self.last_beat, self.guard_gone) = (now, false);
            }
            // no one listens: nothing can be selling beside the bot; entries stop
            Beat::Gone => {
                (self.last_beat, self.guard_gone, self.fenced) = (now, true, false);
                // no new entry until a guard has answered again
                self.guard_lost = true;
            }
            Beat::Full => {}
        }
    }
}
