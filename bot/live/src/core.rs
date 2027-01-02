//! What the first thread asks. The core is `alpha-bot`'s [`Core`] (`main_loop`); the live program tells it two things more
//! ([`LiveCore`]). [`Dry`] is step (a) of the ladder: the core's orders go to the simulator of the tape (`sim`, M7), fed by the
//! live prints, 4 ms to arrive and 4 ms to be heard of: lots live and close on paper, nothing leaves the process. [`NoCore`] is
//! the feed alone.
//!
//! With no late limit (a host far from the exchange, where every news is older than 16A.13 allows) the core and the simulator
//! live on the exchange's stamps, as the replay does: a print is heard 4 ms after its stamp, whenever it really came. The disk
//! thread writes on each send how late it would have been. With a limit the core gets the real time of hearing.

pub use alpha_bot::main_loop::Core;

use crate::blind::{self, Blind, Census};
use crate::trades::{Kept, Row, Tally};
use alpha_bot_hands::dummy::Shot;
use alpha_bot_hands::own::OwnShot;
use alpha_bot_hands::shots::OrderShot;
use alpha_bot_hands::trigger::TrigShot;
use alpha_bot_hands::Trouble;
use std::io;

/// Where the first thread's log goes: what the hands' turn tells.
pub trait Sink {
    /// `why` = the core's reason of a send refused `Blind`.
    fn note(&mut self, note: Note, why: Option<Blind>, at: Ns);
    fn alarm(&mut self, what: Trouble, at: Ns);
    /// How old the exchange's list of stops was (`bot/hands`, `Told::Listed`).
    fn listed(&mut self, coin: Coin, ms: i64, on: bool, at: Ns);
    /// A line of the record of dummies.
    fn dummy(&mut self, _shot: Shot, _at: Ns) {}
    /// A line of the record of trigger dummies, or its send.
    fn trigger(&mut self, _shot: TrigShot, _at: Ns) {}
    /// The line of a lot's own stop that has ended.
    fn own(&mut self, _shot: OwnShot, _at: Ns) {}
    fn order(&mut self, _shot: OrderShot, _at: Ns) {}
}

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::sim::{NoBook, Road, Sim};
use alpha_bot::size::{self, Risk};
use alpha_bot::types::{Act, Coin, Event, Note, Ns, Out, Print, Px, Side, Timed, NS_IN_MS};

pub trait LiveCore: Core {
    /// The exchange's steps and yesterday's price step of a coin; `old` = the step of the day before yesterday stands.
    fn rules(&mut self, _coin: Coin, _rules: Rules, _old: bool) {}
    /// `out` = the coin is left out of the pool (В-409): no new entry, whatever its rules say.
    fn set_out(&mut self, _coin: Coin, _out: bool) {}
    /// The coin was not heard and is again: all it knew of its prints is forgotten.
    fn renew(&mut self, _coin: Coin) {}
    /// Is a lot or an order of the coin alive? While one is, the coin stays in the feed.
    fn busy(&self, _coin: Coin) -> bool {
        false
    }
    /// `on` = an id of the coin's prints is missing: it may not send (live; the dry run holds its prints instead).
    fn gap(&mut self, _coin: Coin, _on: bool) {}
    /// The next send, fill or closed piece for the record.
    fn row(&mut self) -> Option<Row> {
        None
    }
    /// A new listing, heard while running: its name, before its first rules.
    fn coin(&mut self, _coin: Coin, _name: &[u8]) {}
    /// Past closes of a coin, `(open time of the minute, close; 0 = no print)`, asked for at `now_ms`.
    fn past_closes(&mut self, _coin: Coin, _now_ms: i64, _closes: &[(i64, Px)]) {}
    /// Orders the core gave, and those of them with their last row.
    fn tally(&self) -> Tally {
        Tally::default()
    }

    /// The steady clock read just before the wall clock of the next [`LiveCore::turn`].
    fn wall_read(&mut self, _before: Ns) {}

    /// Why the core refused the last send of a coin and side `Blind`.
    fn blind(&self, _coin: Coin, _side: Side) -> Option<Blind> {
        None
    }
    /// Does the core read past minutes of the coin? `Some(true)` = it has printed.
    fn reads_past(&self, _coin: Coin) -> Option<bool> {
        None
    }
    /// Has the core heard a print since the start or the last silence?
    fn heard(&self) -> bool {
        false
    }
    /// The exchange's clock less ours, as the feed reckons it.
    fn offset(&mut self, _ns: i64) {}
    /// Live: may entries go by the clock, and what the offset may be wrong by.
    fn clock(&mut self, _sound: bool, _error_ns: Ns) {}
    /// Silences the core has heard since the start.
    fn silences(&self) -> u64 {
        0
    }
    /// The coins by what holds them now.
    fn census(&self) -> Option<Census> {
        None
    }
    /// The exchange's stamp of the print about to be given, before the clock events due before it.
    fn stamp(&mut self, _t_ms: i64) {}
    /// The past of every coin has been given: entries may go.
    fn past_in(&mut self) {}
    /// The account is not ours: the program ends.
    fn refused(&self) -> bool {
        false
    }
    /// Is the start laid beside the account?
    fn settled(&self) -> bool {
        true
    }
    /// The receiver of acts that lives on a real road: reads what came and keeps its connections. `true` = something had come.
    fn turn(&mut self, _now: Ns, _sink: &mut dyn Sink) -> bool {
        false
    }
    /// The connections to sleep on beside the feed's.
    fn waits(&self, _fds: &mut Vec<libc::pollfd>) {}
    /// Stopping: no new entry. `true` = nothing is held and nothing rests.
    fn close_down(&mut self) -> bool {
        true
    }
    /// After the first thread has ended: what must be on disk.
    fn finish(&mut self) -> io::Result<()> {
        Ok(())
    }
    /// What must survive a restart.
    fn risk(&self) -> Option<Risk> {
        None
    }
}

pub struct NoCore;

impl Core for NoCore {
    fn on(&mut self, _t: Timed, _out: &mut Out) {}
}

impl LiveCore for NoCore {}

/// Coins that may have an order at the simulator at once: 500 $ hold few lots.
const HELD: usize = 32;
/// Prints of one coin and millisecond; more go to the simulator in two parts.
const GROUP: usize = 4096;
/// A millisecond with no later print is given to the simulator this long after it was first heard.
const FLUSH_NS: Ns = 2 * NS_IN_MS;
/// On the exchange's stamps the clock is the newest stamp heard; real time pushes it only after this long with no print at all.
/// A jam of the road is not a hole: what it delays still comes, so the silence rule is off too.
const LAG_NS: Ns = 60_000 * NS_IN_MS;

/// The prints of the millisecond under way of a coin with orders: the simulator takes a millisecond at a time.
struct Group {
    coin: Coin,
    prints: Vec<Print>,
    heard: Ns,
}

/// The clock of a run on the exchange's stamps.
struct Replay {
    /// The newest stamp heard, as the replay would hear it.
    seen: Ns,
    /// The last time given to the core: it never goes back.
    now: Ns,
}

/// 11.4: a bar closes this long after its end, so that prints still on the road are in it: live by the clock, dry by the stamps.
pub const BAR_CLOSE_MS: i64 = 5;

pub struct Dry {
    kept: Kept,
    sim: Sim<NoBook>,
    groups: Vec<Group>,
    used: usize,
    replay: Option<Replay>,
    /// The newest time the core was given.
    last_at: Ns,
}

impl Dry {
    /// `coins` = the room of the table: a new listing takes a spare place. `risk` as read from disk. `late_ms` = the limit of
    /// 16A.13 on the real age of the news; `None` = off, and the run is on the exchange's stamps.
    pub fn new(coins: usize, risk: Risk, late_ms: Option<i64>) -> Dry {
        Dry::sized(coins, risk, late_ms, Default::default())
    }

    /// The same with the sizes of a settings file of `live`.
    pub fn sized(coins: usize, risk: Risk, late_ms: Option<i64>, size: size::Settings) -> Dry {
        // Silence, the warm-up and the checks are the core's; every coin is not traded until its rules come.
        let settings = Settings {
            late_ms: late_ms.unwrap_or(i64::MAX),
            silence_ms: late_ms.and(Settings::default().silence_ms),
            size,
            bar_close_ms: BAR_CLOSE_MS,
            ..Settings::default()
        };
        let mut bot = Bot::new(settings, &vec![Rules::default(); coins]);
        bot.set_risk(risk);
        let mut kept = Kept::new(bot, coins);
        kept.mark_passed();
        let mut sim = Sim::new(Road::default(), NoBook, Vec::new());
        sim.set_step(Coin(coins.saturating_sub(1) as u16), 0);
        Dry {
            kept,
            sim,
            groups: (0..HELD)
                .map(|_| Group {
                    coin: Coin(0),
                    heard: 0,
                    prints: Vec::with_capacity(GROUP),
                })
                .collect(),
            used: 0,
            replay: late_ms.is_none().then_some(Replay { seen: 0, now: 0 }),
            last_at: 0,
        }
    }

    fn group(&mut self, coin: Coin) -> Option<&mut Group> {
        self.groups
            .iter_mut()
            .take(self.used)
            .find(|g| g.coin == coin)
    }

    fn flush(sim: &mut Sim<NoBook>, g: &mut Group) {
        if !g.prints.is_empty() {
            sim.tape(&g.prints);
            g.prints.clear();
        }
    }

    fn print(&mut self, p: Print, at: Ns) {
        // With no order standing, the places are free again.
        if self.sim.open() == 0 {
            self.used = 0;
        }
        let Some(g) = self
            .groups
            .iter_mut()
            .take(self.used)
            .find(|g| g.coin == p.coin)
        else {
            return;
        };
        if g.prints.first().is_some_and(|f| f.t_ms != p.t_ms) || g.prints.len() >= GROUP {
            Self::flush(&mut self.sim, g);
        }
        if g.prints.is_empty() {
            g.heard = at;
        }
        g.prints.push(p);
    }

    fn give(&mut self, t: Timed, out: &mut Out) {
        self.kept.on(t, out);
        for a in out.acts() {
            self.sim.act(a);
            if let Act::Send(o) = a {
                if self.group(o.coin).is_none() {
                    if let Some(g) = self.groups.get_mut(self.used) {
                        g.coin = o.coin;
                        g.prints.clear();
                        self.used += 1;
                    }
                }
            }
        }
    }

    /// The first thing the core, the simulator or a millisecond waiting wants done.
    fn due(&self) -> Option<Ns> {
        [
            self.kept.deadline(),
            self.sim.next_heard(),
            self.sim.deadline().map(|ms| ms * NS_IN_MS),
            self.flush_due(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// Does the first thing due by `t.at`.
    fn clock(&mut self, t: Timed, out: &mut Out) {
        if let Some(ms) = self.sim.deadline().filter(|ms| ms * NS_IN_MS <= t.at) {
            // The tape of the milliseconds before the cancel arrives comes first.
            for g in self.groups.iter_mut().take(self.used) {
                if g.prints.first().is_some_and(|p| p.t_ms < ms) {
                    Self::flush(&mut self.sim, g);
                }
            }
            self.sim.advance(ms);
        } else if self.sim.next_heard().is_some_and(|at| at <= t.at) {
            if let Some(a) = self.sim.hear() {
                self.give(a, out);
            }
        } else if self.flush_due().is_some_and(|at| at <= t.at) {
            for g in self.groups.iter_mut().take(self.used) {
                if g.heard + FLUSH_NS <= t.at {
                    Self::flush(&mut self.sim, g);
                }
            }
        } else {
            self.give(t, out);
        }
    }

    fn flush_due(&self) -> Option<Ns> {
        self.groups
            .iter()
            .take(self.used)
            .filter(|g| !g.prints.is_empty())
            .map(|g| g.heard + FLUSH_NS)
            .min()
    }
}

impl Core for Dry {
    /// One thing a call, as the loop asks: a print, or for a clock the first of what is due.
    fn on(&mut self, mut t: Timed, out: &mut Out) {
        if let Some(r) = self.replay.as_mut() {
            t.at = match t.ev {
                Event::Clock => {
                    let by = r.seen.max(t.at.saturating_sub(LAG_NS));
                    match self.due().filter(|&d| d <= by) {
                        Some(d) => d,
                        None => return,
                    }
                }
                Event::Print(p) => (p.t_ms + Road::default().news_ms) * NS_IN_MS,
                Event::Answer(_) | Event::Position { .. } => t.at,
            };
            if let Some(r) = self.replay.as_mut() {
                r.now = r.now.max(t.at);
                t.at = r.now;
            }
        }
        self.last_at = self.last_at.max(t.at);
        match t.ev {
            Event::Print(p) => {
                self.print(p, t.at);
                self.give(t, out);
            }
            // The account is not asked in a dry run: the simulator's answers only.
            Event::Answer(_) | Event::Position { .. } => self.give(t, out),
            Event::Clock => self.clock(t, out),
        }
    }

    fn deadline(&self) -> Option<Ns> {
        let due = self.due()?;
        match &self.replay {
            // Not reached by the stamps yet: the real clock brings it, `LAG_NS` later.
            Some(r) if due > r.seen => Some(due.saturating_add(LAG_NS)),
            _ => Some(due),
        }
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        let at = self.replay.as_ref().map_or(at, |r| r.now);
        self.kept.hole(coin, at);
    }
}

impl LiveCore for Dry {
    /// A send still on its way when the program is asked to stop gets its last word first.
    fn close_down(&mut self) -> bool {
        let tally = self.kept.tally();
        tally.ends == tally.acts
    }

    fn tally(&self) -> Tally {
        self.kept.tally()
    }

    fn rules(&mut self, coin: Coin, rules: Rules, old: bool) {
        self.kept.set_rules(coin, rules, old);
        self.sim.set_step(coin, rules.tick);
    }

    fn set_out(&mut self, coin: Coin, out: bool) {
        self.kept.bot.set_out(coin, out);
    }

    fn renew(&mut self, coin: Coin) {
        self.kept.bot.renew(coin);
    }

    fn busy(&self, coin: Coin) -> bool {
        self.kept.bot.holds(coin)
    }

    fn gap(&mut self, coin: Coin, on: bool) {
        self.kept.bot.set_gap(coin, on);
    }

    fn row(&mut self) -> Option<Row> {
        self.kept.row()
    }

    fn stamp(&mut self, t_ms: i64) {
        if let Some(r) = self.replay.as_mut() {
            r.seen = r.seen.max((t_ms + Road::default().news_ms) * NS_IN_MS);
        }
    }

    fn past_closes(&mut self, coin: Coin, now_ms: i64, closes: &[(i64, Px)]) {
        self.kept.bot.past_closes(coin, now_ms, closes);
    }

    fn blind(&self, coin: Coin, side: Side) -> Option<Blind> {
        self.kept.bot.why_blind(coin, side)
    }

    fn reads_past(&self, coin: Coin) -> Option<bool> {
        self.kept.bot.reads_past(coin)
    }

    fn heard(&self) -> bool {
        self.kept.bot.heard()
    }

    /// On the stamps the core's silence rule is off: none is counted.
    fn silences(&self) -> u64 {
        self.kept.bot.silences()
    }

    fn census(&self) -> Option<Census> {
        (self.last_at > 0).then(|| blind::census(&self.kept.bot, self.last_at.div_euclid(NS_IN_MS)))
    }

    fn risk(&self) -> Option<Risk> {
        Some(self.kept.bot.risk())
    }
}
