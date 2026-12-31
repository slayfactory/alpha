//! The start (item 3 of the task): what the disk says is laid beside the exchange's open orders and positions. **Any difference is an
//! alarm and no new entry until settled**: settled = the exchange is flat and has no open order (a man or the guard does it). With no
//! difference, what an earlier run left is closed (16A.14) and entries open once the exchange is flat.

use alpha_bot::types::{Coin, Ns, OrderId, Qty, Side, NS_IN_MS};
use alpha_bot_wire::recover::List;

use crate::ledger::{Ledger, HELD, ROWS};
use crate::ID_GAP;

/// Between two looks while not settled: the list of open orders weighs 40 of the minute's 2 400.
const AGAIN_NS: Ns = 3_000 * NS_IN_MS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    /// The disk has an open order that the exchange does not.
    OrderGone(OrderId),
    /// The exchange has an open order that the disk does not.
    StrangeOrder(Option<Coin>),
    /// Coins held: (coin, side, on disk, on the exchange).
    Coins(Coin, Side, Qty, Qty),
}

#[allow(clippy::large_enum_variant)] // returned once a start
pub enum Verdict {
    /// The lists are not both in.
    Wait,
    /// Nothing to do.
    Settled,
    /// The exchange is flat: the hands' count is to be emptied, and entries open.
    Flat,
    /// The exchange has exactly what the disk says: close it.
    Close(Ledger),
}

pub struct Settle {
    /// The disk's word, as read.
    saved: Ledger,
    /// The core's order numbers start after this.
    pub floor: u32,
    settled: bool,
    /// The first comparison is made.
    judged: bool,
    /// A stream was (re)opened: ask the lists.
    pub recover: bool,
    /// The ledger or the brake may differ from what is on disk.
    pub dirty: bool,
    next: Ns,
    /// Lists of the round under way: open orders, positions.
    seen: [bool; 2],
    found: [u32; ROWS],
    n_found: usize,
    strange: Option<Option<Coin>>,
    positions: [(Coin, Side, Qty); HELD],
    n_positions: usize,
}

impl Settle {
    pub fn new(saved: Ledger) -> Settle {
        Settle {
            saved,
            floor: saved.last_id.saturating_add(ID_GAP),
            settled: false,
            judged: false,
            recover: false,
            dirty: true,
            next: Ns::MIN,
            seen: [false; 2],
            found: [0; ROWS],
            n_found: 0,
            strange: None,
            positions: [(Coin(0), Side::Long, 0); HELD],
            n_positions: 0,
        }
    }

    pub fn settled(&self) -> bool {
        self.settled
    }

    /// Ask the lists now?
    pub fn due(&mut self, now: Ns) -> bool {
        let due = self.recover || (!self.settled && now >= self.next);
        if due {
            self.recover = false;
            self.next = now + AGAIN_NS;
            self.seen = [false; 2];
        }
        due
    }

    pub fn failed(&mut self, now: Ns) {
        if self.settled {
            self.recover = true;
        }
        self.next = now + NS_IN_MS * 200;
    }

    pub fn begin(&mut self, list: List) {
        match list {
            List::OpenOrders => (self.n_found, self.strange) = (0, None),
            List::Positions => self.n_positions = 0,
            List::Trades => {}
        }
    }

    pub fn end(&mut self, list: List) {
        match list {
            List::OpenOrders => self.seen[0] = true,
            List::Positions => self.seen[1] = true,
            List::Trades => {}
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

    pub fn position(&mut self, coin: Coin, side: Side, qty: Qty) {
        if qty == 0 {
            return;
        }
        match self.positions.get_mut(self.n_positions) {
            Some(to) => {
                *to = (coin, side, qty);
                self.n_positions += 1;
            }
            None => self.strange = Some(Some(coin)),
        }
    }

    pub fn judge(&mut self, differs: &mut impl FnMut(Difference)) -> Verdict {
        if self.settled {
            return Verdict::Settled;
        }
        if !(self.seen[0] && self.seen[1]) {
            return Verdict::Wait;
        }
        self.seen = [false; 2];
        let found = self.found.get(..self.n_found).unwrap_or(&[]);
        let positions = self.positions.get(..self.n_positions).unwrap_or(&[]);
        if found.is_empty() && positions.is_empty() && self.strange.is_none() {
            // flat now; if the disk said otherwise and this is the first look, say so
            if !self.judged && !self.saved.flat() {
                self.report(differs);
            }
            (self.settled, self.judged, self.dirty) = (true, true, true);
            return Verdict::Flat;
        }
        if self.judged {
            return Verdict::Wait;
        }
        self.judged = true;
        if self.report(differs) {
            Verdict::Wait
        } else {
            Verdict::Close(self.saved)
        }
    }

    /// Every difference between the disk and the round's lists; `true` = there is one.
    fn report(&self, differs: &mut impl FnMut(Difference)) -> bool {
        let mut any = false;
        let mut say = |d| {
            any = true;
            differs(d);
        };
        let found = self.found.get(..self.n_found).unwrap_or(&[]);
        let positions = self.positions.get(..self.n_positions).unwrap_or(&[]);
        for r in self.saved.open().filter(|r| !found.contains(&r.id)) {
            say(Difference::OrderGone(OrderId(r.id)));
        }
        if let Some(coin) = self.strange {
            say(Difference::StrangeOrder(coin));
        }
        for h in self.saved.holdings() {
            let there = positions.iter().find(|p| p.0 == h.coin && p.1 == h.side);
            let there = there.map_or(0, |p| p.2);
            if there != h.qty {
                say(Difference::Coins(h.coin, h.side, h.qty, there));
            }
        }
        for &(coin, side, qty) in positions {
            if !self
                .saved
                .holdings()
                .any(|h| h.coin == coin && h.side == side)
            {
                say(Difference::Coins(coin, side, 0, qty));
            }
        }
        any
    }
}
