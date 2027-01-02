//! `live`: the same core as the dry run, its acts to the hands (`bot/hands`) instead of the simulator, on the first thread: a print
//! and the order it makes meet no channel. The hands answer the core, keep their state on a thread of their own and pulse to the
//! safety program from here.

use crate::away::Gone;
use crate::blind::{self, Blind, Census};
use crate::core::{Core, LiveCore, Sink};
use crate::trades::{Kept, Row, Tally, What};
use alpha_bot::coin::Rules;
use alpha_bot::main_loop::Bot;
use alpha_bot::types::{Coin, Note, Ns, Out, Px, Qty, Side, Timed, Why, NS_IN_MS};
use alpha_bot_hands::dummy::Shot;
use alpha_bot_hands::link::Maker;
use alpha_bot_hands::own::OwnShot;
use alpha_bot_hands::pulse::Pulse;
use alpha_bot_hands::real;
use alpha_bot_hands::rig::{self, Record, Rig};
use alpha_bot_hands::shots::OrderShot;
use alpha_bot_hands::state::State;
use alpha_bot_hands::trigger::TrigShot;
use alpha_bot_hands::{Hands, Tick, Trouble, APART_NS};
use alpha_bot_net::clock::mono_ns;
use alpha_bot_wire::send::urgent;
use alpha_bot_wire::{say, Coins};
use std::io;
use std::os::fd::{AsRawFd, RawFd};
use std::path::PathBuf;

/// A connection the first thread can sleep on.
pub trait Waited {
    fn waited(&self) -> Option<RawFd>;
}

impl Waited for alpha_bot_net::conn::Conn {
    fn waited(&self) -> Option<RawFd> {
        Some(self.fd())
    }
}

impl Waited for std::os::unix::net::UnixStream {
    fn waited(&self) -> Option<RawFd> {
        Some(self.as_raw_fd())
    }
}

/// Where the hands' state goes.
pub trait Keep: Send {
    /// `false` = not taken now, offered again.
    fn offer(&mut self, state: &State) -> bool;
    /// Did the last write succeed? Entries wait while it did not.
    fn healthy(&self) -> bool {
        true
    }
    /// The hands' list of coins has changed (a new listing).
    fn listed(&mut self, _coins: &Coins) {}
    /// At the end of a run: on the disk when this returns.
    fn last(&mut self, state: &State) -> io::Result<()>;
}

/// The state file of a directory, written by a thread of its own.
pub struct OnDisk {
    disk: real::Disk,
}

impl OnDisk {
    pub fn new(dir: PathBuf, coins: Coins) -> io::Result<OnDisk> {
        Ok(OnDisk {
            disk: real::Disk::start(dir, coins)?,
        })
    }
}

impl Keep for OnDisk {
    fn offer(&mut self, state: &State) -> bool {
        self.disk.offer(state)
    }

    fn healthy(&self) -> bool {
        self.disk.healthy()
    }

    fn listed(&mut self, coins: &Coins) {
        self.disk.coins(coins);
    }

    fn last(&mut self, state: &State) -> io::Result<()> {
        self.disk.last(state)
    }
}

/// Our own clock, for every wait of the hands.
fn monotonic(_at: Ns) -> Ns {
    mono_ns()
}

pub struct Live<M: Maker, P: Pulse, K: Keep> {
    pub rig: Rig<Kept, M, P>,
    /// Room for [`Turned::held`].
    held: Vec<(Note, Ns)>,
    /// The tick and lot the hands write each coin's numbers by.
    first: Box<[Option<(Px, Qty)>]>,
    /// The names of the coins listed while running.
    new_names: Vec<(Coin, Vec<u8>)>,
    /// A changed tick or lot that waits until its coin has no lot: (coin, rules, old step).
    waiting: Vec<(Coin, Rules, bool)>,
    keep: K,
    /// The past of the coins is in: entries may go.
    past_in: bool,
    /// Coins of the hands' table.
    coins: usize,
    /// Stopping: no new entry.
    closing: bool,
    /// When everything of ours was last asked to be cancelled, at the stop.
    cancelled_at: Ns,
    /// The clock is not known well enough: no new entry.
    unsound: bool,
    /// The steady clock just before the wall clock of the turn under way was read.
    wall_read: Ns,
    last_at: Ns,
    /// The hands' waits are counted on it, by the exchange's time of what is under way.
    mono: fn(Ns) -> Ns,
}

/// What the hands' turn tells, on its way to the thread's own log.
struct Turned<'a, K: Keep> {
    sink: &'a mut dyn Sink,
    /// Sends refused `Blind` in this turn: told once the core can be asked why.
    held: &'a mut Vec<(Note, Ns)>,
    keep: &'a mut K,
}

impl<K: Keep> Record for Turned<'_, K> {
    fn note(&mut self, note: Note, at: Ns) {
        let blind = matches!(
            note,
            Note::Bounce {
                sent: Err(Why::Blind),
                ..
            }
        );
        if blind && self.held.len() < self.held.capacity() {
            self.held.push((note, at));
        } else {
            self.sink.note(note, None, at);
        }
    }

    fn alarm(&mut self, what: Trouble, at: Ns) {
        self.sink.alarm(what, at);
    }

    fn listed(&mut self, coin: Coin, ms: i64, on: bool, at: Ns) {
        self.sink.listed(coin, ms, on, at);
    }

    fn dummy(&mut self, shot: Shot, at: Ns) {
        self.sink.dummy(shot, at);
    }

    fn trigger(&mut self, shot: TrigShot, at: Ns) {
        self.sink.trigger(shot, at);
    }

    fn own(&mut self, shot: OwnShot, at: Ns) {
        self.sink.own(shot, at);
    }

    fn order(&mut self, shot: OrderShot, at: Ns) {
        self.sink.order(shot, at);
    }

    fn state(&mut self, state: &State) -> bool {
        self.keep.offer(state)
    }

    fn disk_ok(&mut self) -> bool {
        self.keep.healthy()
    }
}

impl<M: Maker, P: Pulse, K: Keep> Live<M, P, K>
where
    M::Link: Waited,
{
    /// `coins` = the room of the core's table, `listed` = the coins of the hands'; `bot` made with the settings of the file.
    pub fn new(
        coins: usize,
        listed: usize,
        bot: Bot,
        hands: Hands<M, P>,
        saved: Option<State>,
        keep: K,
    ) -> Live<M, P, K> {
        let risk = saved.map_or_else(Default::default, |s| s.risk);
        let mut live = Live {
            rig: Rig::new(Kept::new(bot, coins), hands, risk),
            held: Vec::with_capacity(64),
            first: vec![None; coins].into_boxed_slice(),
            new_names: Vec::new(),
            waiting: Vec::with_capacity(coins),
            keep,
            past_in: false,
            coins: listed,
            closing: false,
            cancelled_at: 0,
            unsound: false,
            wall_read: 0,
            last_at: 0,
            mono: monotonic,
        };
        live.hold();
        live.rig.hands.pool_later();
        live
    }

    fn hold(&mut self) {
        let why = if self.closing {
            Some("the program is stopping")
        } else if !self.past_in {
            Some("the past is not in yet")
        } else {
            self.unsound.then_some("clock")
        };
        self.rig.hands.hold_entries(why);
    }
}

impl<M: Maker, P: Pulse, K: Keep> Core for Live<M, P, K> {
    /// The core's acts are on the wire when this returns, every exit, cancel and question before any entry.
    fn on(&mut self, t: Timed, out: &mut Out) {
        self.last_at = self.last_at.max(t.at);
        self.rig.core.on(t, out);
        let now = self.tick(t.at);
        for first in [true, false] {
            for act in out.acts().filter(|a| urgent(a) == first) {
                self.rig.hands.act(act, now);
            }
        }
        // after every act of the core: nothing stands before a real order
        rig::crowd_counts(&mut self.rig.hands, &t.ev);
        rig::dummies(&mut self.rig.hands, &self.rig.core, out, now);
        rig::crowds(&mut self.rig.hands, &self.rig.core, &t.ev, now);
        rig::triggers(&mut self.rig.hands, &self.rig.core, &t.ev, now);
    }

    fn deadline(&self) -> Option<Ns> {
        self.rig.core.deadline()
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        self.rig.core.hole(coin, at);
    }
}

impl<M: Maker, P: Pulse, K: Keep> Live<M, P, K> {
    /// The record's rows of what was sold while no bot listened.
    pub fn sold_before(&mut self, gone: &[Gone]) {
        for g in gone {
            self.rig.core.put(Row {
                what: What::Sold,
                coin: g.coin.0,
                side: g.side,
                ms: g.ms,
                px: g.px,
                qty: g.qty,
                send_ms: 0,
                step: 0,
                lot: 0,
                usd: g.usd,
                flags: g.by,
                id: 0,
                code: 0,
            });
        }
    }

    /// A made world: its one clock is the exchange's, the hands' waits are counted on it too (the tests' made time).
    pub fn one_clock(&mut self) {
        self.mono = |at| at;
    }

    /// The exchange's time of what is under way, and ours.
    fn tick(&self, at: Ns) -> Tick {
        Tick {
            at,
            mono: (self.mono)(at),
        }
    }

    /// Tells the hands whether the coin is in the pool.
    fn pooled(&mut self, coin: Coin) {
        let pooled = self.rig.core.bot.pooled(coin).is_some();
        self.rig.hands.pool(coin, pooled);
    }

    /// The rules go to the core; a new tick, lot or contract goes to the hands' table first (16A.16). While a lot of the coin
    /// is open the old tick and lot stand for both, and the new ones wait.
    fn apply(&mut self, coin: Coin, mut rules: Rules, old: bool) {
        let i = usize::from(coin.0);
        if rules.foreign {
            self.rig.hands.foreign(coin);
        }
        let want = (rules.tick, rules.lot);
        let have = self.first.get(i).copied().flatten();
        let have = have.or_else(|| (i < self.coins).then_some(want));
        match have {
            Some(have) if have == want => self.set_first(i, want),
            Some(have) => {
                if !self.rig.core.bot.holds(coin) && self.relist(coin, want) {
                    self.set_first(i, want);
                } else {
                    self.waiting.push((coin, rules, old));
                    (rules.tick, rules.lot) = have;
                    self.set_first(i, have);
                }
            }
            None => {
                if self.relist(coin, want) {
                    self.set_first(i, want);
                } else {
                    rules.traded = false;
                }
            }
        }
        self.rig.core.set_rules(coin, rules, old);
        self.pooled(coin);
    }

    fn set_first(&mut self, i: usize, to: (Px, Qty)) {
        if let Some(first) = self.first.get_mut(i) {
            *first = Some(to);
        }
    }

    /// The hands' table takes the coin's new tick and lot, or the new coin itself.
    fn relist(&mut self, coin: Coin, (tick, lot): (Px, Qty)) -> bool {
        let new = self.new_names.iter().find(|n| n.0 == coin);
        let name = new.map(|n| n.1.clone()).or_else(|| {
            let known = self.rig.hands.coins().get(coin)?;
            Some(known.symbol.as_bytes().to_vec())
        });
        let done = name.is_some_and(|n| self.rig.hands.set_contract(coin, &n, tick, lot));
        if done {
            self.coins = self.coins.max(usize::from(coin.0) + 1);
            self.keep.listed(self.rig.hands.coins());
        }
        done
    }

    /// The waiting ticks and lots whose coins have no lot now.
    fn retry(&mut self) {
        let mut at = 0;
        while let Some(&(coin, rules, old)) = self.waiting.get(at) {
            if self.rig.core.bot.holds(coin) {
                at += 1;
                continue;
            }
            self.waiting.swap_remove(at);
            self.apply(coin, rules, old);
            // the hands still have an order of it: it waits on, at the end of the list
            at += 1;
        }
    }
}

impl<M, P, K> LiveCore for Live<M, P, K>
where
    M: Maker + Send,
    M::Link: Waited + Send,
    P: Pulse + Send,
    K: Keep,
{
    fn rules(&mut self, coin: Coin, rules: Rules, old: bool) {
        self.waiting.retain(|w| w.0 != coin);
        self.apply(coin, rules, old);
    }

    fn coin(&mut self, coin: Coin, name: &[u8]) {
        self.new_names.push((coin, name.to_vec()));
    }

    fn set_out(&mut self, coin: Coin, out: bool) {
        self.rig.core.bot.set_out(coin, out);
        self.pooled(coin);
    }

    fn renew(&mut self, coin: Coin) {
        self.rig.core.bot.renew(coin);
    }

    fn busy(&self, coin: Coin) -> bool {
        let ledger = self.rig.hands.ledger();
        self.rig.core.bot.holds(coin)
            || ledger.open().any(|r| r.coin == coin)
            || ledger.holdings().any(|h| h.coin == coin)
    }

    fn gap(&mut self, coin: Coin, on: bool) {
        self.rig.core.bot.set_gap(coin, on);
    }

    fn row(&mut self) -> Option<Row> {
        self.rig.core.row()
    }

    fn past_closes(&mut self, coin: Coin, now_ms: i64, closes: &[(i64, Px)]) {
        self.rig.core.bot.past_closes(coin, now_ms, closes);
    }

    fn tally(&self) -> Tally {
        self.rig.core.tally()
    }

    fn blind(&self, coin: Coin, side: Side) -> Option<Blind> {
        self.rig.core.bot.why_blind(coin, side)
    }

    fn reads_past(&self, coin: Coin) -> Option<bool> {
        self.rig.core.bot.reads_past(coin)
    }

    fn heard(&self) -> bool {
        self.rig.core.bot.heard()
    }

    fn offset(&mut self, ns: i64) {
        self.rig.hands.dummy_offset(ns);
    }

    fn clock(&mut self, sound: bool, error_ns: Ns) {
        // Over 2 ms of it the hands close the entries themselves, and after two minutes without a word; the print's word of
        // [`crate::sound`] is held here.
        self.rig.hands.clock_error(error_ns);
        if self.unsound == sound {
            self.unsound = !sound;
            self.hold();
        }
    }

    fn silences(&self) -> u64 {
        self.rig.core.bot.silences()
    }

    fn census(&self) -> Option<Census> {
        (self.last_at > 0)
            .then(|| blind::census(&self.rig.core.bot, self.last_at.div_euclid(NS_IN_MS)))
    }

    fn wall_read(&mut self, before: Ns) {
        self.wall_read = before;
    }

    fn past_in(&mut self) {
        self.past_in = true;
        self.hold();
        self.rig.hands.pool_known();
    }

    fn settled(&self) -> bool {
        self.rig.hands.settled()
    }

    fn turn(&mut self, now: Ns, sink: &mut dyn Sink) -> bool {
        let now = self.tick(now);
        // the steady clock on both sides of the wall one: before it by the thread, after it here
        if self.wall_read > 0 && now.mono - self.wall_read > APART_NS {
            self.rig.hands.pair_apart();
        }
        let mut record = Turned {
            sink,
            held: &mut self.held,
            keep: &mut self.keep,
        };
        let any = self.rig.turn(now, &mut record);
        for (note, at) in self.held.drain(..) {
            let why = match note {
                Note::Bounce { coin, side, .. } => self.rig.core.bot.why_blind(coin, side),
                _ => None,
            };
            sink.note(note, why, at);
        }
        self.retry();
        any
    }

    fn waits(&self, fds: &mut Vec<libc::pollfd>) {
        self.rig.hands.each_link(|l| {
            if let Some(fd) = l.waited() {
                if fds.len() < fds.capacity() {
                    fds.push(libc::pollfd {
                        fd,
                        events: libc::POLLIN,
                        revents: 0,
                    });
                }
            }
        });
    }

    fn close_down(&mut self) -> bool {
        self.closing = true;
        self.hold();
        let flat = self.rig.hands.ledger().flat();
        // With nothing held, every order and resting stop of ours is taken down; with coins still held the stop stays.
        if flat && self.last_at - self.cancelled_at >= 1_000 * NS_IN_MS {
            self.cancelled_at = self.last_at;
            self.rig.hands.cancel_all(self.tick(self.last_at));
        }
        // not before every order has its last row: a send still resting gets the word of its cancel
        let tally = self.rig.core.tally();
        flat && tally.ends == tally.acts
    }

    fn refused(&self) -> bool {
        self.rig.hands.refused()
    }

    fn finish(&mut self) -> io::Result<()> {
        // a start that was refused, or ended before it heard anything, leaves the file as it found it: a time of 0 written
        // there would switch the check of strangers' trades off
        if !self.rig.hands.checked() || self.last_at == 0 {
            return Ok(());
        }
        let state = State {
            risk: self.rig.core.bot.risk(),
            ledger: *self.rig.hands.ledger(),
            run: self.rig.hands.run(),
            written_ms: self.last_at.div_euclid(NS_IN_MS),
            mark_ms: self.rig.hands.mark_ms(),
        };
        let tally = self.rig.core.tally();
        if tally.acts > tally.ends {
            let n = tally.acts - tally.ends;
            say!("ALARM: {n} sends have no last row: the program ended before the exchange's word");
        }
        self.keep.last(&state)
    }
}
