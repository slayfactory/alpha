//! TK-1129: the safety program. It hears the bot's pulse ([`alpha_bot_hands::pulse`]) and reads the exchange's positions over
//! connections of its own. It cancels everything and sells everything, then says so, when the pulse is silent for 1 s, when the
//! positions cost more than the step's room and 1 %, or when one stands in a coin the bot did not name. **It never opens**: the one order it can write
//! closes a side of a position with the very quantity the exchange told.
//!
//! **Nothing waits.** Each kind of request has a [`Lane`] of its own: a close waits for no list and no cancel, and pulses are read
//! while requests are in the air. **The weight**: the guard's half of the exchange's minute is 1 200; positions at their fastest take
//! 600 of it, the lists of orders at most 560, which leaves the cancels and the time their few; a close and a cancel are held by neither. **What it has done is on
//! disk** ([`Mark`]): started again, it goes on where it was.

use std::io;

use alpha_bot::types::{Ns, Usd, E8, NS_IN_MS};
use alpha_bot_hands::pulse::{self, Reply};
use alpha_bot_hands::Tick;
use alpha_bot_net::skew::{self, Skew, OUT_OF_TIME};
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::num::parse_dec_cut;
use alpha_bot_wire::Account;

mod https;
mod mark;
mod serve;

pub use https::Https;
pub use mark::Mark;
pub use serve::serve;

/// Between two reads of the positions while all is well (5 of weight a read).
const LOOK_NS: Ns = 1_000 * NS_IN_MS;
/// Between two reads of the positions while selling.
const AGAIN_NS: Ns = 500 * NS_IN_MS;
/// The one look there is after `Flat`.
const QUIET_NS: Ns = 10_000 * NS_IN_MS;
/// Between two asks of one list of orders while selling: the first of these, then twice as long each time.
const LIST_FIRST_NS: Ns = 1_000 * NS_IN_MS;
const LIST_LAST_NS: Ns = 8_000 * NS_IN_MS;
/// The lists of orders in one minute: what the positions leave of the guard's half, less the cancels' few. The exchange takes 40 for each.
const LIST_WEIGHT_MINUTE: u32 = 560;
const LIST_WEIGHT: u32 = 40;
/// After firing the closes wait this long for a read asked after it; then they go from the last one.
const READ_WAIT_NS: Ns = 300 * NS_IN_MS;
/// A request the exchange refused as too many goes again this long after.
const REFUSED_AGAIN_NS: Ns = 1_000 * NS_IN_MS;
/// A close that was not taken goes again from the same read this long after; a newer read sends it at once.
const SAME_READ_NS: Ns = 2_000 * NS_IN_MS;
/// A close refused goes again no sooner than this times the sides held: 40 sides make 200 orders in 10 s, the exchange takes 300.
const PER_SIDE_NS: Ns = 60 * NS_IN_MS;
/// The exchange's code for a stamp outside its window.
/// Its code for a cancel of what it does not hold.
const UNKNOWN_ORDER: i32 = -2011;
/// Weight used by the whole address (the reply's header) above which no list of orders is asked in that minute.
const ADDRESS_NEAR_LIMIT: u32 = 2_200;
/// The wait after `429` or `418` that names none.
const AWAY_NS: Ns = 10_000 * NS_IN_MS;
/// A coin named in a pulse is known for this long.
const KNOWN_NS: Ns = 5_000 * NS_IN_MS;
/// The guard says `Well` only while its own reads work.
const ABLE_NS: Ns = 5_000 * NS_IN_MS;
/// A turn this much after the one before: the guard itself stood still.
const PAUSE_NS: Ns = 250 * NS_IN_MS;
/// All the waiting for such pauses since the bot's last word, from the first of them.
const MOST_NS: Ns = 1_500 * NS_IN_MS;
/// Between two questions about the exchange's time.
const TIME_AGAIN_NS: Ns = 1_000 * NS_IN_MS;
/// A close under the exchange's least order: it will be refused as long as it stands.
const BELOW_LEAST: i32 = -4164;
const LEAST_AGAIN_NS: Ns = 10_000 * NS_IN_MS;
/// After such a pause the silence is judged only when a live bot has had time to speak.
const HEAR_NS: Ns = 1_000 * NS_IN_MS;
/// The `recvWindow` of every request: a close that reaches the exchange later than this is refused, not done.
const WINDOW_MS: u32 = 1_000;
/// A close whose stamp was refused while the time is not to be had asks this window, the widest there is, and is stamped by our
/// clock moved by these, a step a round: a clock off by up to two minutes either way.
const BLIND_WINDOW_MS: u32 = 60_000;
const BLIND_MS: [i64; 5] = [0, -59_000, 59_000, -118_000, 118_000];
/// Closes that may be in the air at once.
pub const CLOSERS: u8 = 4;
/// All lanes.
pub const LANES: usize = 4 + CLOSERS as usize;

/// A connection of its own for one kind of request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// The positions.
    Read,
    /// The lists of orders.
    List,
    Cancel,
    Close(u8),
    /// The exchange's own time, asked when it refuses a stamp.
    Time,
}

impl Lane {
    pub fn index(self) -> usize {
        match self {
            Lane::Read => 0,
            Lane::List => 1,
            Lane::Cancel => 2,
            Lane::Close(n) => 3 + usize::from(n % CLOSERS),
            Lane::Time => LANES - 1,
        }
    }

    pub fn at(index: usize) -> Lane {
        match index {
            0 => Lane::Read,
            1 => Lane::List,
            2 => Lane::Cancel,
            n if n == LANES - 1 => Lane::Time,
            n => Lane::Close(u8::try_from(n - 3).unwrap_or(0) % CLOSERS),
        }
    }
}

/// What the exchange answered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
    /// `X-MBX-USED-WEIGHT-1M`.
    pub used_weight: Option<u32>,
    /// `Retry-After`, seconds.
    pub retry_after: Option<u64>,
}

/// The guard's requests. Neither call waits.
pub trait Rest {
    /// Writes one signed request on a lane that has none in the air; its answer, or the failure, comes by [`Rest::done`].
    fn start(&mut self, lane: Lane, method: &'static str, path: String);
    fn done(&mut self) -> Option<(Lane, io::Result<Answer>)>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Silence,
    Over,
    Unknown,
    /// It had fired before it was started again.
    Before,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Fired(Why),
    /// After firing: no order and no position is left.
    Flat,
    /// A request failed; it is tried again.
    Failing(String),
}

struct Position {
    symbol: Vec<u8>,
    long: bool,
    /// As the exchange wrote it, without the sign.
    qty: String,
    cost: i64,
}

/// The two lists that hold orders: the exchange's plain ones and its conditional ones, neither shows the other's.
const PLAIN: usize = 0;
const ALGO: usize = 1;

/// A request in the air.
enum Asked {
    Positions(u64),
    Orders(usize, u64),
    Cancel(usize, Vec<u8>),
    /// The coin, the side and when it left.
    Close(Vec<u8>, bool, Ns),
    Time,
}

/// What one list of orders said.
#[derive(Default)]
struct Orders {
    /// The number of the ask that was answered last, and the coins it showed.
    seq: u64,
    coins: Vec<Vec<u8>>,
    /// Those of them whose cancel has not been queued.
    todo: Vec<Vec<u8>>,
    next: Ns,
    pace: Ns,
}

struct Cancel {
    which: usize,
    coin: Vec<u8>,
    not_before: Ns,
}

/// The last close of a side and its answer.
struct Tried {
    symbol: Vec<u8>,
    long: bool,
    /// The number of the last read asked before the answer: no older one shows what the close did.
    seq: u64,
    taken: bool,
    /// Refused for its stamp.
    late: bool,
    /// Not sent again before this from that read, and before this at all.
    same_read: Ns,
    not_before: Ns,
}

pub struct Guard<R: Rest> {
    rest: R,
    account: Account,
    last_beat: Option<Ns>,
    /// A pulse has been heard by this process: only then is an unnamed coin a stranger's.
    heard: bool,
    /// Names of pulses, each with the last time it was named.
    known: Vec<(Vec<u8>, Ns)>,
    /// Armed or fired, and for which run of the bot.
    mark: Option<Mark>,
    unsaved: bool,
    looked: Ns,
    /// Coins that stood unnamed at the last read.
    strange: Vec<Vec<u8>>,
    flat: bool,
    closes: u64,
    /// The number of the last read asked.
    seq: u64,
    /// Reads asked after this number were asked after firing.
    fired_seq: u64,
    flying: [Option<Asked>; LANES],
    positions: Vec<Position>,
    positions_seq: u64,
    next_positions: Ns,
    tried: Vec<Tried>,
    lists: [Orders; 2],
    cancels: Vec<Cancel>,
    /// The number of the last list asked before the last cancel was answered: `Flat` wants both lists asked after it.
    cancelled_seq: u64,
    /// The exchange's minute and the weight the lists took in it.
    minute: i64,
    weight: u32,
    /// What the positions may cost: the step's room and 1 % (spec 16A.26).
    limit: Usd,
    /// The minute in which the whole address was near its limit.
    crowded: i64,
    /// Nothing is read before this: the exchange said to stay away.
    away: Ns,
    turned: Option<Ns>,
    deaf: Ns,
    /// The first such pause since the bot's last pulse.
    paused_from: Option<Ns>,
    /// The time is not asked before this.
    time_next: Ns,
    fired_at: Ns,
    /// The last read of the positions failed.
    read_failed: bool,
    /// The exchange's ban (418): nothing is sent before this.
    banned: Ns,
    /// The exchange's clock less ours, ms; asked for when a stamp is refused.
    skew: Skew,
    /// Closes refused for their stamp since the time was last learned, one a round: the next asks [`BLIND_WINDOW_MS`] and
    /// another time. The second number: when the last of them was counted.
    blind: (usize, Ns),
    /// The last pulse named all it had to.
    whole: bool,
}

impl<R: Rest> Guard<R> {
    /// `room` = what the bot's step lets it hold, $; the guard fires over that and one part in a hundred.
    pub fn new(rest: R, account: Account, room: Usd) -> Guard<R> {
        Guard {
            rest,
            account,
            last_beat: None,
            heard: false,
            known: Vec::new(),
            mark: None,
            unsaved: false,
            looked: Ns::MIN / 2,
            strange: Vec::new(),
            flat: false,
            closes: 0,
            seq: 0,
            fired_seq: 0,
            flying: std::array::from_fn(|_| None),
            positions: Vec::new(),
            positions_seq: 0,
            next_positions: Ns::MIN,
            tried: Vec::new(),
            lists: Default::default(),
            cancels: Vec::new(),
            cancelled_seq: 0,
            minute: 0,
            weight: 0,
            limit: room.saturating_add(room / 100),
            crowded: -1,
            away: Ns::MIN,
            turned: None,
            deaf: Ns::MIN,
            paused_from: None,
            time_next: Ns::MIN,
            fired_at: Ns::MIN / 2,
            read_failed: false,
            banned: Ns::MIN,
            skew: Skew::default(),
            blind: (0, Ns::MIN),
            whole: false,
        }
    }

    /// What the guard of before had written. Armed: the silence counts from now. Fired: it sells again and says so for good.
    pub fn restore(&mut self, mark: Mark, now: Ns) {
        if mark.fired {
            self.flat = false;
            (self.next_positions, self.fired_at) = (now, now);
            for list in &mut self.lists {
                (list.next, list.pace) = (now, LIST_FIRST_NS);
            }
        } else {
            self.last_beat = Some(now);
        }
        self.mark = Some(mark);
    }

    pub fn fired(&self) -> bool {
        self.mark.is_some_and(|m| m.fired)
    }

    /// The mark to write, while it is not on disk.
    pub fn unsaved(&self) -> Option<Mark> {
        self.mark.filter(|_| self.unsaved)
    }

    pub fn saved(&mut self) {
        self.unsaved = false;
    }

    /// One pulse, at `now` of the monotonic clock; the answer to send back, or none while the guard's own reads do not work.
    pub fn beat(&mut self, beat: &[u8], now: Ns) -> Option<Reply> {
        let said = pulse::read(beat)?;
        let run = said.run;
        self.whole = said.whole;
        self.known.retain(|k| now - k.1 < KNOWN_NS);
        for name in said.names() {
            match self.known.iter_mut().find(|k| k.0 == name) {
                Some(k) => k.1 = now,
                None => self.known.push((name.to_vec(), now)),
            }
        }
        (self.last_beat, self.heard) = (Some(now), true);
        (self.deaf, self.paused_from) = (Ns::MIN, None);
        if self.fired() {
            return Some(Reply::Fired);
        }
        if self.mark.map(|m| m.run) != Some(run) {
            self.mark = Some(Mark {
                run,
                fired: false,
                since_ms: 0,
            });
            self.unsaved = true;
        }
        (now - self.looked < ABLE_NS).then_some(Reply::Well)
    }

    /// The guard's turn, after every pulse that waited has been given to [`Guard::beat`]; it arms with the first one. Silence and
    /// the pauses are on the monotonic clock.
    pub fn tick(&mut self, at: Tick, say: &mut impl FnMut(Said)) {
        let now = at.mono;
        while let Some((lane, answer)) = self.rest.done() {
            self.answered(lane, answer, at, say);
        }
        // the guard stood still itself: a bot that stood with it has not had time to speak. The silence is judged once the guard
        // has run HEAR_NS with no such pause, and MOST_NS after the first of them at the latest
        if self.turned.is_some_and(|t| now - t > PAUSE_NS) {
            let from = *self.paused_from.get_or_insert(now);
            self.deaf = (now + HEAR_NS).min(from + MOST_NS);
        }
        self.turned = Some(now);
        if let Some(m) = self.mark.as_mut().filter(|m| m.since_ms == 0) {
            (m.since_ms, self.unsaved) = (at.at.div_euclid(NS_IN_MS), true);
        }
        let silent = self.last_beat.is_some_and(|b| now - b > pulse::SILENCE_NS);
        if !self.fired() && silent && now >= self.deaf {
            self.fire(Why::Silence, at, self.seq, say);
        }
        self.act(at, say);
    }

    fn fire(&mut self, why: Why, at: Tick, after: u64, say: &mut impl FnMut(Said)) {
        let run = self.mark.map_or(0, |m| m.run);
        self.mark = Some(Mark {
            run,
            fired: true,
            since_ms: at.at.div_euclid(NS_IN_MS),
        });
        (self.unsaved, self.flat, self.fired_seq) = (true, false, after);
        (self.next_positions, self.fired_at) = (at.mono, at.mono);
        for list in &mut self.lists {
            (list.next, list.pace) = (at.mono, LIST_FIRST_NS);
        }
        // the coins the bot named: their orders are cancelled without waiting for a list
        for (name, _) in &self.known {
            self.cancels.push(Cancel {
                which: PLAIN,
                coin: name.clone(),
                not_before: at.mono,
            });
        }
        say(Said::Fired(why));
    }

    fn answered(
        &mut self,
        lane: Lane,
        answer: io::Result<Answer>,
        at: Tick,
        say: &mut impl FnMut(Said),
    ) {
        let now = at.mono;
        let Some(asked) = self.flying.get_mut(lane.index()).and_then(Option::take) else {
            return;
        };
        let (status, body, retry_after) = match answer {
            Ok(a) => {
                if a.used_weight.is_some_and(|w| w >= ADDRESS_NEAR_LIMIT) {
                    self.crowded = at.at.div_euclid(60_000 * NS_IN_MS);
                }
                (a.status, a.body, a.retry_after)
            }
            Err(e) => {
                say(Said::Failing(format!("{}: {e}", what(&asked))));
                return self.failed(asked, 0, 0, None, now);
            }
        };
        let code = if status == 200 { 0 } else { code_of(&body) };
        let gone = matches!(asked, Asked::Cancel(..)) && code == UNKNOWN_ORDER;
        if status != 200 && !gone {
            say(Said::Failing(format!("{}: {status} {code}", what(&asked))));
            return self.failed(asked, status, code, retry_after, now);
        }
        match asked {
            Asked::Positions(seq) => {
                let Some(positions) = read_positions(&body) else {
                    self.read_failed = true;
                    return say(Said::Failing("positions unreadable".into()));
                };
                (self.looked, self.read_failed) = (now, false);
                self.positions = positions;
                self.positions_seq = seq;
                if !self.fired() && self.last_beat.is_some() {
                    self.judge(at, seq, say);
                }
            }
            Asked::Orders(list, seq) => {
                let Some(coins) = read_symbols(&body) else {
                    return say(Said::Failing("orders unreadable".into()));
                };
                if let Some(l) = self.lists.get_mut(list) {
                    l.todo.clone_from(&coins);
                    (l.seq, l.coins) = (seq, coins);
                }
            }
            Asked::Cancel(which, _) => {
                self.cancelled_seq = self.seq;
                // the list that will tell it is gone is asked soon
                if let Some(l) = self.lists.get_mut(which) {
                    (l.next, l.pace) = (l.next.min(now + LIST_FIRST_NS), LIST_FIRST_NS);
                }
            }
            Asked::Close(symbol, long, _) => self.tried(Tried {
                symbol,
                long,
                seq: self.seq,
                taken: true,
                late: false,
                same_read: now,
                not_before: now,
            }),
            Asked::Time => {
                if self.skew.answered(&body, now).is_none() {
                    self.skew.give_up();
                    return say(Said::Failing("the time unreadable".into()));
                }
                self.blind.0 = 0;
                // what was refused for its stamp goes again at once
                self.tried.retain(|t| !t.late);
                for cancel in &mut self.cancels {
                    cancel.not_before = now;
                }
                self.next_positions = now;
                for list in &mut self.lists {
                    list.next = list.next.min(now);
                }
            }
        }
    }

    fn tried(&mut self, tried: Tried) {
        self.tried
            .retain(|t| t.symbol != tried.symbol || t.long != tried.long);
        self.tried.push(tried);
    }

    /// A request that was not done, or of which we do not know (`status` 0).
    fn failed(&mut self, asked: Asked, status: u16, code: i32, retry_after: Option<u64>, now: Ns) {
        let too_many = status == 429 || status == 418;
        // a bare refusal of the time costs no sale more than one more try of it
        let unnamed = match asked {
            Asked::Time if status != 418 => TIME_AGAIN_NS,
            _ => AWAY_NS,
        };
        let wait = retry_after.map_or(unnamed, |s| Ns::try_from(s).unwrap_or(0) * 1_000 * NS_IN_MS);
        let late = code == OUT_OF_TIME;
        if status == 418 {
            self.banned = now + wait;
        }
        if late && !matches!(asked, Asked::Time) {
            self.skew.refused();
        }
        // a close too many says nothing of the reads; theirs does
        if too_many && !matches!(asked, Asked::Close(..) | Asked::Cancel(..)) {
            self.away = now + wait;
        }
        if status == 503 && matches!(asked, Asked::Time) {
            self.away = now + wait;
        }
        match asked {
            Asked::Positions(_) => self.read_failed = true,
            Asked::Orders(..) => {}
            Asked::Cancel(which, coin) => {
                // one refused for its stamp waits for the time, or a second without it
                let not_before = now + REFUSED_AGAIN_NS;
                self.cancels.retain(|c| c.which != which || c.coin != coin);
                self.cancels.push(Cancel {
                    which,
                    coin,
                    not_before,
                });
            }
            Asked::Close(symbol, long, sent) => {
                let sides = Ns::try_from(self.positions.len()).unwrap_or(0);
                let (same_read, not_before) = if code == BELOW_LEAST {
                    (now + LEAST_AGAIN_NS, now + LEAST_AGAIN_NS)
                } else if status == 429 {
                    (now + REFUSED_AGAIN_NS, now + REFUSED_AGAIN_NS)
                } else if late {
                    // only a close sent since the last one counted says the new stamp is wrong too
                    if sent >= self.blind.1 {
                        self.blind = (self.blind.0 + 1, now);
                    }
                    (now + REFUSED_AGAIN_NS, now)
                } else if status == 0 || status >= 500 {
                    (now + SAME_READ_NS, now)
                } else {
                    (now + SAME_READ_NS, sent + sides * PER_SIDE_NS)
                };
                self.tried(Tried {
                    symbol,
                    long,
                    seq: self.seq,
                    taken: false,
                    late,
                    same_read,
                    not_before,
                });
            }
            Asked::Time => self.skew.give_up(),
        }
    }

    fn judge(&mut self, at: Tick, seq: u64, say: &mut impl FnMut(Said)) {
        let cost = self
            .positions
            .iter()
            .fold(0_i64, |s, p| s.saturating_add(p.cost));
        // the read that shows the fault is the one the closes are made from
        let after = seq.saturating_sub(1);
        if cost > self.limit {
            return self.fire(Why::Over, at, after, say);
        }
        // twice in a row: a fill may be read before the pulse that names its coin
        let strange: Vec<Vec<u8>> = self
            .positions
            .iter()
            .filter(|p| !self.known.iter().any(|k| k.0 == p.symbol))
            .map(|p| p.symbol.clone())
            .collect();
        // a pulse that was cut says nothing of what it does not name
        if self.heard && self.whole && strange.iter().any(|s| self.strange.contains(s)) {
            return self.fire(Why::Unknown, at, after, say);
        }
        self.strange = strange;
    }

    /// Whatever can be sent now.
    fn act(&mut self, at: Tick, say: &mut impl FnMut(Said)) {
        let now = at.mono;
        if self.fired() {
            self.flat_or_not(now, say);
        }
        if now < self.banned {
            return;
        }
        // nothing signed leaves until the exchange has told its time
        // once a second and not in a pause; what cannot be asked holds nothing back
        let flying = !self.free(Lane::Time);
        if self.skew.wanted() && (flying || now >= self.away && now >= self.time_next) {
            if !flying {
                self.time_next = now + TIME_AGAIN_NS;
                self.ask_time(at);
            }
            return;
        }
        if self.fired() {
            self.close(at);
        }
        let pace = match (self.fired(), self.flat) {
            (false, _) => LOOK_NS,
            (true, false) => AGAIN_NS,
            (true, true) => QUIET_NS,
        };
        if now >= self.next_positions && now >= self.away && self.free(Lane::Read) {
            self.next_positions = now + pace;
            self.read(at.at);
        }
        if !self.fired() {
            return;
        }
        if !self.flat && now >= self.away {
            self.list(at);
        }
        self.cancel(at);
    }

    fn flat_or_not(&mut self, now: Ns, say: &mut impl FnMut(Said)) {
        let after = |seq: u64| seq > self.fired_seq;
        let empty = after(self.positions_seq)
            && self.positions.is_empty()
            && self.tried.iter().all(|t| self.positions_seq > t.seq);
        if self.flat {
            if after(self.positions_seq) && !self.positions.is_empty() {
                self.flat = false;
                self.next_positions = now;
                for list in &mut self.lists {
                    (list.next, list.pace) = (now, LIST_FIRST_NS);
                }
            }
            return;
        }
        let no_orders = self
            .lists
            .iter()
            .all(|l| after(l.seq) && l.seq > self.cancelled_seq && l.coins.is_empty());
        let quiet = self.cancels.is_empty()
            && !self
                .flying
                .iter()
                .any(|a| matches!(a, Some(Asked::Cancel(..) | Asked::Close(..))));
        if empty && no_orders && quiet {
            self.flat = true;
            self.next_positions = now + QUIET_NS;
            say(Said::Flat);
        }
    }

    /// Every position of the last read, each on a lane of its own. A read asked after firing is waited for only while it is
    /// likely to come: after that the last one is sold, and the exchange refuses what is not there.
    fn close(&mut self, at: Tick) {
        let now = at.mono;
        let fresh = self.positions_seq > self.fired_seq;
        if !fresh && !self.read_failed && now >= self.away && now - self.fired_at < READ_WAIT_NS {
            return;
        }
        for i in 0..self.positions.len() {
            let Some(p) = self.positions.get(i) else {
                break;
            };
            let flying = self.flying.iter().any(|a| {
                matches!(a, Some(Asked::Close(s, long, _)) if *s == p.symbol && *long == p.long)
            });
            let held = self.tried.iter().any(|t| {
                t.symbol == p.symbol
                    && t.long == p.long
                    && (now < t.not_before
                        || t.seq >= self.positions_seq && (t.taken || now < t.same_read))
            });
            if flying || held {
                continue;
            }
            let Some(lane) = (0..CLOSERS).map(Lane::Close).find(|&l| self.free(l)) else {
                return;
            };
            self.closes += 1;
            let (side, position) = if p.long {
                ("SELL", "LONG")
            } else {
                ("BUY", "SHORT")
            };
            let params = format!(
                "newClientOrderId=g{}-{}&positionSide={position}&quantity={}&side={side}&symbol={}&type=MARKET&",
                at.at.div_euclid(NS_IN_MS),
                self.closes,
                p.qty,
                String::from_utf8_lossy(&p.symbol)
            );
            let asked = Asked::Close(p.symbol.clone(), p.long, now);
            self.send(lane, asked, "POST", "/fapi/v1/order", &params, at.at);
        }
    }

    fn list(&mut self, at: Tick) {
        let now = at.mono;
        let minute = at.at.div_euclid(60_000 * NS_IN_MS);
        if minute != self.minute {
            (self.minute, self.weight) = (minute, 0);
        }
        let room = self.weight + LIST_WEIGHT <= LIST_WEIGHT_MINUTE && self.crowded != minute;
        if !room || !self.free(Lane::List) {
            return;
        }
        // the one that has waited longest
        let Some(which) = [PLAIN, ALGO]
            .into_iter()
            .filter(|&w| self.lists.get(w).is_some_and(|l| now >= l.next))
            .min_by_key(|&w| self.lists.get(w).map_or(0, |l| l.next))
        else {
            return;
        };
        if let Some(l) = self.lists.get_mut(which) {
            l.next = now + l.pace;
            l.pace = (l.pace * 2).min(LIST_LAST_NS);
        }
        self.weight += LIST_WEIGHT;
        self.seq += 1;
        let path = ["/fapi/v1/openOrders", "/fapi/v1/openAlgoOrders"];
        let asked = Asked::Orders(which, self.seq);
        let path = path.get(which).copied().unwrap_or_default();
        self.send(Lane::List, asked, "GET", path, "", at.at);
    }

    fn cancel(&mut self, at: Tick) {
        let now = at.mono;
        // what a list asked after firing showed
        for which in [PLAIN, ALGO] {
            let Some(l) = self.lists.get_mut(which) else {
                continue;
            };
            if l.seq <= self.fired_seq {
                continue;
            }
            let (positions, fresh) = (&self.positions, self.positions_seq > self.fired_seq);
            let (cancels, flying) = (&mut self.cancels, &self.flying);
            l.todo.retain(|coin| {
                // a conditional order is a stop: it stays while the coins it covers stand
                if which == ALGO && (!fresh || positions.iter().any(|p| p.symbol == *coin)) {
                    return true;
                }
                let queued = cancels.iter().any(|c| c.which == which && c.coin == *coin)
                    || flying.iter().any(
                        |a| matches!(a, Some(Asked::Cancel(w, c)) if *w == which && c == coin),
                    );
                if !queued {
                    cancels.push(Cancel {
                        which,
                        coin: coin.clone(),
                        not_before: now,
                    });
                }
                false
            });
        }
        if !self.free(Lane::Cancel) {
            return;
        }
        let Some(next) = self.cancels.iter().position(|c| c.not_before <= now) else {
            return;
        };
        let Cancel { which, coin, .. } = self.cancels.remove(next);
        let path = ["/fapi/v1/allOpenOrders", "/fapi/v1/algoOpenOrders"];
        let params = format!("symbol={}&", String::from_utf8_lossy(&coin));
        let path = path.get(which).copied().unwrap_or_default();
        let asked = Asked::Cancel(which, coin);
        self.send(Lane::Cancel, asked, "DELETE", path, &params, at.at);
    }

    /// The one request that is not signed.
    fn ask_time(&mut self, at: Tick) {
        if !self.skew.ask(at.at.div_euclid(NS_IN_MS), at.mono) {
            return;
        }
        if let Some(to) = self.flying.get_mut(Lane::Time.index()) {
            *to = Some(Asked::Time);
            self.rest.start(Lane::Time, "GET", skew::PATH.into());
        }
    }

    fn read(&mut self, wall: Ns) {
        self.seq += 1;
        let asked = Asked::Positions(self.seq);
        self.send(Lane::Read, asked, "GET", "/fapi/v3/positionRisk", "", wall);
    }

    fn free(&self, lane: Lane) -> bool {
        self.flying.get(lane.index()).is_some_and(Option::is_none)
    }

    /// Every request is signed with the time it leaves at.
    fn send(
        &mut self,
        lane: Lane,
        asked: Asked,
        method: &'static str,
        path: &str,
        params: &str,
        wall: Ns,
    ) {
        // a sale does not wait for a time that is refused: a wider window, then other times
        let blind = match asked {
            Asked::Close(..) => self.blind.0.checked_sub(1),
            _ => None,
        };
        let (window, by) = match blind {
            Some(n) => (BLIND_WINDOW_MS, BLIND_MS[n % BLIND_MS.len()]),
            None => (WINDOW_MS, 0),
        };
        let query = format!(
            "{params}recvWindow={window}&timestamp={}",
            wall.div_euclid(NS_IN_MS) + self.skew.ms() + by
        );
        let mut signature = Vec::new();
        self.account.sign(query.as_bytes(), true, &mut signature);
        let signed = format!(
            "{path}?{query}&signature={}",
            String::from_utf8_lossy(&signature)
        );
        if let Some(to) = self.flying.get_mut(lane.index()) {
            *to = Some(asked);
            self.rest.start(lane, method, signed);
        }
    }
}

/// A request in words, without its signature.
fn what(asked: &Asked) -> String {
    match asked {
        Asked::Positions(_) => "the positions".into(),
        Asked::Orders(PLAIN, _) => "the open orders".into(),
        Asked::Orders(..) => "the conditional orders".into(),
        Asked::Cancel(..) => "a cancel".into(),
        Asked::Time => "the time".into(),
        Asked::Close(symbol, ..) => format!("a close of {}", String::from_utf8_lossy(symbol)),
    }
}

fn code_of(body: &[u8]) -> i32 {
    json::parse(body)
        .and_then(|v| v.get(b"code").and_then(Val::code))
        .unwrap_or(0)
}

fn read_positions(body: &[u8]) -> Option<Vec<Position>> {
    let rows = json::parse(body)?;
    if !body.trim_ascii_start().starts_with(b"[") {
        return None;
    }
    let mut out = Vec::new();
    for (_, row) in rows.items() {
        let text = |key: &[u8]| row.get(key).and_then(Val::text);
        let amount = std::str::from_utf8(text(b"positionAmt")?).ok()?;
        let qty = amount.trim_start_matches('-');
        let coins = parse_dec_cut(qty.as_bytes())?;
        if coins == 0 {
            continue;
        }
        let price = parse_dec_cut(text(b"entryPrice")?)?;
        let cost = i64::try_from(i128::from(coins) * i128::from(price) / i128::from(E8)).ok()?;
        out.push(Position {
            symbol: text(b"symbol")?.to_vec(),
            // one-way mode has the sign only
            long: match text(b"positionSide")? {
                b"LONG" => true,
                b"SHORT" => false,
                _ => !amount.starts_with('-'),
            },
            qty: qty.to_string(),
            cost,
        });
    }
    Some(out)
}

/// The symbols that have open orders, each once.
fn read_symbols(body: &[u8]) -> Option<Vec<Vec<u8>>> {
    let rows = json::parse(body)?;
    if !body.trim_ascii_start().starts_with(b"[") {
        return None;
    }
    let mut out: Vec<Vec<u8>> = Vec::new();
    for (_, row) in rows.items() {
        let symbol = row.get(b"symbol")?.text()?.to_vec();
        if !out.contains(&symbol) {
            out.push(symbol);
        }
    }
    Some(out)
}
