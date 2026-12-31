//! The account as it says it is, laid beside what the bot counts. Asked in **rounds**: the list of open orders and the positions,
//! each question written with our clock (`asked`). A pair is **believed only when no news of the account was heard between its first
//! question and its last answer**; else it is asked again, [`FIRST_NS`] later, then twice that, to [`LAST_NS`].
//!
//! - **At the start** there is no close of the hands' own: coins found on the account go to the core as words of the account (two,
//!   [`WORD_NS`] apart), and the core's close with its questions and resends sells them. Orders an earlier run left open are cancelled.
//!   Entries stay closed until the account is flat or equal to the state on disk.
//! - **In mid-run** an order of nobody, or coins that the hands' count does not explain in two believed rounds in a row, close entries
//!   until a believed round shows them gone.

use alpha_bot::types::{Coin, Ns, OrderId, Qty, Side, NS_IN_MS};

use crate::ledger::{Ledger, HELD, ROWS};

/// The first pause before a round is asked again, and the longest.
pub const FIRST_NS: Ns = 250 * NS_IN_MS;
pub const LAST_NS: Ns = 5_000 * NS_IN_MS;
/// Between the two words the core gets of coins found at the start.
pub const WORD_NS: Ns = 500 * NS_IN_MS;
/// A round not answered whole in this time is given up.
const ROUND_NS: Ns = 10_000 * NS_IN_MS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    /// The disk has an open order that the exchange does not.
    OrderGone(OrderId),
    /// The exchange has an open order that is nobody's of ours.
    StrangeOrder(Option<Coin>),
    /// Coins held: (coin, side, on disk or counted, on the exchange).
    Coins(Coin, Side, Qty, Qty),
}

#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub coin: Coin,
    pub side: Side,
    pub qty: Qty,
    pub stamp_ms: i64,
}

const NONE: Held = Held {
    coin: Coin(0),
    side: Side::Long,
    qty: 0,
    stamp_ms: 0,
};

#[derive(Clone, Copy, Debug)]
pub struct Round {
    /// On the monotonic clock: which round a list answers.
    pub asked: Ns,
    /// The exchange's time of the same moment: what the core's words carry.
    at: Ns,
    news: u64,
    orders: bool,
    positions: bool,
    /// The list of conditional orders and the coins' margin: asked at the start only, `true` = in or not asked.
    algos: bool,
    mode: bool,
    brackets: bool,
}

pub struct Account {
    /// The disk's word, as read.
    pub saved: Ledger,
    /// The core's order numbers start after this.
    pub floor: u32,
    /// Counts every piece of news of the account that came by itself or in a reply.
    pub news: u64,
    pub round: Option<Round>,
    pause: Ns,
    next: Ns,
    /// A round is wanted: the start, a stream (re)opened, something strange.
    wanted: bool,
    /// The first believed pair has been seen.
    pub started: bool,
    /// The account was flat or equal to the disk since the start.
    pub settled: bool,
    /// Something of nobody's is there.
    pub foreign: bool,
    /// The last believed pair showed coins that the count does not explain.
    pub odd: bool,
    found: [u32; ROWS],
    n_found: usize,
    strange: Option<Option<Coin>>,
    /// A coin's margin is not seen yet: the next round reads it.
    mode_wanted: bool,
    positions: [Held; HELD],
    n_positions: usize,
}

impl Account {
    pub fn new(saved: Ledger) -> Account {
        Account {
            saved,
            floor: saved.last_id,
            news: 0,
            round: None,
            pause: FIRST_NS,
            next: Ns::MIN,
            wanted: true,
            started: false,
            settled: false,
            foreign: false,
            odd: false,
            found: [0; ROWS],
            n_found: 0,
            strange: None,
            mode_wanted: false,
            positions: [NONE; HELD],
            n_positions: 0,
        }
    }

    /// Ask again, at `at` at the earliest.
    pub fn again(&mut self, now: Ns) {
        self.wanted = true;
        self.next = self.next.max(now + self.pause);
        self.pause = (self.pause * 2).min(LAST_NS);
    }

    /// A round wanted as soon as may be (a new stream): the pauses start over.
    pub fn want(&mut self) {
        self.wanted = true;
        self.pause = FIRST_NS;
        self.next = Ns::MIN;
    }

    /// Ask in `WORD_NS`: the second word of the coins found at the start.
    pub fn second_word(&mut self, now: Ns) {
        self.wanted = true;
        self.pause = FIRST_NS;
        self.next = now + WORD_NS;
    }

    /// Nothing may be asked before `at` (`Retry-After`, the weight of the minute).
    pub fn not_before(&mut self, at: Ns) {
        self.next = self.next.max(at);
    }

    /// Is a round to be asked now?
    pub fn due(&mut self, now: Ns) -> bool {
        if let Some(r) = self.round {
            if now - r.asked < ROUND_NS {
                return false;
            }
            self.round = None;
            self.wanted = true;
        }
        self.wanted && now >= self.next
    }

    pub fn asking(&mut self, now: Ns, at: Ns) {
        self.wanted = false;
        self.round = Some(Round {
            asked: now,
            at,
            news: self.news,
            orders: false,
            positions: false,
            algos: self.started,
            mode: !self.wants_mode(),
            brackets: !self.wants_mode(),
        });
        self.mode_wanted = false;
        (self.n_found, self.strange, self.n_positions) = (0, None, 0);
    }

    /// A list of the round did not come.
    pub fn failed(&mut self, now: Ns) {
        if let Some(r) = self.round.take() {
            self.mode_wanted |= !(r.mode && r.brackets);
            self.again(now);
        }
    }

    /// Are all lists of the round in?
    pub fn complete(&self) -> bool {
        self.round
            .is_some_and(|r| r.orders && r.positions && r.algos && r.mode && r.brackets)
    }

    /// Does the next round read the coins' margin?
    pub fn wants_mode(&self) -> bool {
        !self.started || self.mode_wanted
    }

    /// A round that reads the coins' margin, soon.
    pub fn look_at_mode(&mut self) {
        self.mode_wanted = true;
        self.want();
    }

    /// The same after a pause.
    pub fn look_again(&mut self, now: Ns) {
        self.mode_wanted = true;
        self.again(now);
    }

    pub fn brackets_in(&mut self) {
        if let Some(r) = self.round.as_mut() {
            r.brackets = true;
        }
    }

    pub fn mode_in(&mut self) {
        if let Some(r) = self.round.as_mut() {
            r.mode = true;
        }
    }

    pub fn algos_in(&mut self) {
        if let Some(r) = self.round.as_mut() {
            r.algos = true;
        }
    }

    pub fn orders_in(&mut self) {
        if let Some(r) = self.round.as_mut() {
            r.orders = true;
        }
    }

    pub fn positions_in(&mut self) {
        if let Some(r) = self.round.as_mut() {
            r.positions = true;
        }
    }

    pub fn found(&mut self, id: OrderId) {
        if let Some(to) = self.found.get_mut(self.n_found) {
            *to = id.0;
            self.n_found += 1;
        }
    }

    pub fn strange(&mut self, coin: Option<Coin>) {
        self.strange = Some(coin);
    }

    pub fn position(&mut self, held: Held) {
        if held.qty == 0 {
            return;
        }
        match self.positions.get_mut(self.n_positions) {
            Some(to) => {
                *to = held;
                self.n_positions += 1;
            }
            None => self.strange = Some(Some(held.coin)),
        }
    }

    pub fn positions(&self) -> &[Held] {
        self.positions.get(..self.n_positions).unwrap_or(&[])
    }

    pub fn open_order(&self, id: u32) -> bool {
        self.found.get(..self.n_found).unwrap_or(&[]).contains(&id)
    }

    pub fn strange_order(&self) -> Option<Option<Coin>> {
        self.strange
    }

    /// The round, once its lists are in: `Some(its exchange time)` if it is believed; if news came between, it is asked again.
    pub fn judge(&mut self, now: Ns) -> Option<Ns> {
        let r = self.round?;
        if !(r.orders && r.positions && r.algos && r.mode && r.brackets) {
            return None;
        }
        self.round = None;
        if r.news != self.news {
            self.again(now);
            return None;
        }
        Some(r.at)
    }

    /// Every difference between `count` and the believed round's positions.
    pub fn differences(&self, count: &Ledger, differs: &mut impl FnMut(Difference)) -> bool {
        let mut any = false;
        let positions = self.positions();
        for h in count.holdings() {
            let there = positions
                .iter()
                .find(|p| p.coin == h.coin && p.side == h.side);
            let there = there.map_or(0, |p| p.qty);
            if there != h.qty {
                any = true;
                differs(Difference::Coins(h.coin, h.side, h.qty, there));
            }
        }
        for p in positions {
            if !count
                .holdings()
                .any(|h| h.coin == p.coin && h.side == p.side)
            {
                any = true;
                differs(Difference::Coins(p.coin, p.side, 0, p.qty));
            }
        }
        any
    }
}
