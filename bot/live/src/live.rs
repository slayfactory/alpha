//! `live`: the same core as the dry run, its acts to the hands (`bot/hands`) instead of the simulator, on the first thread: a print
//! and the order it makes meet no channel. The hands answer the core, keep their state on a thread of their own and pulse to the
//! safety program from here.

use crate::blind::{Blind, Census, Watch};
use crate::core::{Core, LiveCore, Sink};
use crate::trades::{Kept, Row};
use alpha_bot::coin::Rules;
use alpha_bot::main_loop::Bot;
use alpha_bot::types::{Coin, Event, Note, Ns, Out, Px, Qty, Timed, Why, NS_IN_MS};
use alpha_bot_hands::link::Maker;
use alpha_bot_hands::pulse::Pulse;
use alpha_bot_hands::real;
use alpha_bot_hands::rig::{Offered, Record, Rig};
use alpha_bot_hands::state::{self, State};
use alpha_bot_hands::{Hands, Trouble};
use alpha_bot_wire::send::urgent;
use alpha_bot_wire::Coins;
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
    fn offer(&mut self, state: &State) -> Offered;
    /// At the end of a run: on the disk when this returns.
    fn last(&mut self, state: &State) -> io::Result<()>;
}

/// The state file of a directory, written by a thread of its own.
pub struct OnDisk {
    disk: real::Disk,
    dir: PathBuf,
    coins: Coins,
}

impl OnDisk {
    pub fn new(dir: PathBuf, coins: Coins) -> io::Result<OnDisk> {
        Ok(OnDisk {
            disk: real::Disk::start(dir.clone(), coins.clone())?,
            dir,
            coins,
        })
    }
}

impl Keep for OnDisk {
    fn offer(&mut self, state: &State) -> Offered {
        self.disk.offer(state)
    }

    fn last(&mut self, state: &State) -> io::Result<()> {
        state::save(&self.dir, state, &self.coins)
    }
}

pub struct Live<M: Maker, P: Pulse, K: Keep> {
    pub rig: Rig<Kept, M, P>,
    watch: Watch,
    /// The tick and lot of each coin at the start: what the hands write their numbers by.
    first: Box<[Option<(Px, Qty)>]>,
    keep: K,
    /// The past of the coins is in: entries may go.
    past_in: bool,
    /// Coins of the hands' table.
    coins: usize,
    /// Stopping: no new entry.
    closing: bool,
    /// The clock is not known well enough: no new entry.
    unsound: bool,
    last_at: Ns,
}

/// What the hands' turn tells, on its way to the thread's own log.
struct Turned<'a, K: Keep> {
    sink: &'a mut dyn Sink,
    watch: &'a Watch,
    keep: &'a mut K,
}

impl<K: Keep> Record for Turned<'_, K> {
    fn note(&mut self, note: Note, at: Ns) {
        self.sink.note(note, at);
        if let Note::Bounce {
            coin,
            sig_ms,
            sent: Err(Why::Blind),
            ..
        } = note
        {
            self.sink.blind(
                coin,
                sig_ms,
                self.watch.why(usize::from(coin.0), sig_ms),
                at,
            );
        }
    }

    fn alarm(&mut self, what: Trouble, at: Ns) {
        self.sink.alarm(what, at);
    }

    fn state(&mut self, state: &State) -> Offered {
        self.keep.offer(state)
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
            watch: Watch::new(coins),
            first: vec![None; coins].into_boxed_slice(),
            keep,
            past_in: false,
            coins: listed,
            closing: false,
            unsound: false,
            last_at: 0,
        };
        live.rig.hands.hold_entries(true);
        live
    }

    fn hold(&mut self) {
        self.rig
            .hands
            .hold_entries(!self.past_in || self.closing || self.unsound);
    }
}

impl<M: Maker, P: Pulse, K: Keep> Core for Live<M, P, K> {
    /// The core's acts are on the wire when this returns, every exit, cancel and question before any entry.
    fn on(&mut self, t: Timed, out: &mut Out) {
        self.last_at = self.last_at.max(t.at);
        if let Event::Print(p) = t.ev {
            self.watch.print(usize::from(p.coin.0), p.t_ms, p.px, t.at);
        }
        self.rig.core.on(t, out);
        for first in [true, false] {
            for act in out.acts().filter(|a| urgent(a) == first) {
                self.rig.hands.act(act, t.at);
            }
        }
    }

    fn deadline(&self) -> Option<Ns> {
        self.rig.core.deadline()
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        self.watch.hole(usize::from(coin.0), at);
        self.rig.core.hole(coin, at);
    }
}

impl<M, P, K> LiveCore for Live<M, P, K>
where
    M: Maker + Send,
    M::Link: Waited + Send,
    P: Pulse + Send,
    K: Keep,
{
    fn rules(&mut self, coin: Coin, mut rules: Rules, old: bool) {
        // The hands' table of names, ticks and lots is that of the start: a coin it lacks or has otherwise is not traded
        // before a restart.
        if let Some(first) = self.first.get_mut(usize::from(coin.0)) {
            let first = *first.get_or_insert((rules.tick, rules.lot));
            let listed = usize::from(coin.0) < self.coins;
            rules.traded &= listed && first == (rules.tick, rules.lot);
        }
        self.watch.rules(usize::from(coin.0), rules);
        self.rig.core.set_rules(coin, rules, old);
    }

    fn gap(&mut self, coin: Coin, on: bool) {
        self.rig.core.bot.set_gap(coin, on);
    }

    fn row(&mut self) -> Option<Row> {
        self.rig.core.row()
    }

    fn past_closes(&mut self, coin: Coin, now_ms: i64, closes: &[(i64, Px)]) {
        self.watch.past(usize::from(coin.0), now_ms, closes);
        self.rig.core.bot.past_closes(coin, now_ms, closes);
    }

    fn blind(&self, coin: Coin, ms: i64) -> Option<Blind> {
        self.watch.why(usize::from(coin.0), ms)
    }

    fn clock(&mut self, sound: bool, _error_ns: Ns) {
        if self.unsound == sound {
            self.unsound = !sound;
            self.hold();
        }
    }

    fn silences(&self) -> u64 {
        self.watch.silences()
    }

    fn census(&self) -> Option<Census> {
        (self.last_at > 0).then(|| self.watch.census(self.last_at.div_euclid(NS_IN_MS)))
    }

    fn past_in(&mut self) {
        self.past_in = true;
        self.hold();
    }

    fn settled(&self) -> bool {
        self.rig.hands.settled()
    }

    fn turn(&mut self, now: Ns, sink: &mut dyn Sink) -> bool {
        let mut record = Turned {
            sink,
            watch: &self.watch,
            keep: &mut self.keep,
        };
        self.rig.turn(now, &mut record)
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
        self.rig.hands.ledger().flat()
    }

    fn finish(&mut self) -> io::Result<()> {
        let state = State {
            risk: self.rig.core.bot.risk(),
            ledger: *self.rig.hands.ledger(),
        };
        self.keep.last(&state)
    }
}
