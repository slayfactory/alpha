//! What the first thread asks. The core is `alpha-bot`'s [`Core`] (`main_loop`); the live program tells it two things more
//! ([`LiveCore`]). [`Dry`] is step (a) of the ladder: the core's orders go to the simulator of the tape (`sim`, M7), fed by the
//! live prints, 4 ms to arrive and 4 ms to be heard of: lots live and close on paper, nothing leaves the process. [`NoCore`] is
//! the feed alone.

pub use alpha_bot::main_loop::Core;

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::sim::{NoBook, Road, Sim};
use alpha_bot::size::Risk;
use alpha_bot::types::{Act, Coin, Event, Ns, Out, Print, Px, Timed, NS_IN_MS};

pub trait LiveCore: Core {
    /// The exchange's steps and yesterday's price step of a coin.
    fn rules(&mut self, _coin: Coin, _rules: Rules) {}
    /// The close of a past minute, for the still window.
    fn minute_close(&mut self, _coin: Coin, _open_ms: i64, _px: Px) {}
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

/// The prints of the millisecond under way of a coin with orders: the simulator takes a millisecond at a time.
struct Group {
    coin: Coin,
    prints: Vec<Print>,
    heard: Ns,
}

pub struct Dry {
    bot: Bot,
    sim: Sim<NoBook>,
    groups: Vec<Group>,
    used: usize,
}

impl Dry {
    /// `coins` = the room of the table: a new listing takes a spare place. `risk` as read from disk.
    pub fn new(coins: usize, risk: Risk) -> Dry {
        // Silence, the warm-up and the checks are the core's; every coin is not traded until its rules come.
        let mut bot = Bot::new(Settings::default(), &vec![Rules::default(); coins]);
        bot.set_risk(risk);
        let mut sim = Sim::new(Road::default(), NoBook, Vec::new());
        sim.set_step(Coin(coins.saturating_sub(1) as u16), 0);
        Dry {
            bot,
            sim,
            groups: (0..HELD)
                .map(|_| Group {
                    coin: Coin(0),
                    heard: 0,
                    prints: Vec::with_capacity(GROUP),
                })
                .collect(),
            used: 0,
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
        self.bot.on(&t, out);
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
    fn on(&mut self, t: Timed, out: &mut Out) {
        match t.ev {
            Event::Print(p) => {
                self.print(p, t.at);
                self.give(t, out);
            }
            Event::Answer(_) => self.give(t, out),
            Event::Clock => {
                if let Some(ms) = self.sim.deadline().filter(|ms| ms * NS_IN_MS <= t.at) {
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
        }
    }

    fn deadline(&self) -> Option<Ns> {
        [
            self.bot.deadline(),
            self.sim.next_heard(),
            self.sim.deadline().map(|ms| ms * NS_IN_MS),
            self.flush_due(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        self.bot.hole(coin, at);
    }
}

impl LiveCore for Dry {
    fn rules(&mut self, coin: Coin, rules: Rules) {
        self.bot.set_rules(coin, rules);
        self.sim.set_step(coin, rules.tick);
    }

    // `main_loop` has no way in for past closes: it counts the 240 minutes of a still coin from its own prints.

    fn risk(&self) -> Option<Risk> {
        Some(self.bot.risk())
    }
}
