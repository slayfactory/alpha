//! The hands' own count of orders and coins, from what they sent and what they heard: what is written to disk and laid beside the
//! exchange's lists after a restart. Of fixed size, no allocation.

use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Px, Qty, Said, Side, Usd, E8};

/// Orders remembered; a dead one gives its row to a new one. 500 $ in lots of 5 $ (the exchange's least) are 100 lots of up to
/// three resting orders each.
pub const ROWS: usize = 384;
/// Coins and sides held at once.
pub const HELD: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// 0 = empty.
    pub id: u32,
    /// The run whose number is in the order's text.
    pub start: u64,
    pub coin: Coin,
    pub side: Side,
    pub kind: Kind,
    pub px: Px,
    pub qty: Qty,
    /// The larger of the trades heard and the exchange's own total.
    pub filled: Qty,
    trades: Qty,
    pub open: bool,
    accepted: bool,
    cancelling: bool,
}

const EMPTY: Row = Row {
    id: 0,
    start: 0,
    coin: Coin(0),
    side: Side::Long,
    kind: Kind::Entry,
    px: 0,
    qty: 0,
    filled: 0,
    trades: 0,
    open: false,
    accepted: false,
    cancelling: false,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holding {
    pub coin: Coin,
    pub side: Side,
    /// 0 = the row is free.
    pub qty: Qty,
    /// What the coins held cost at entry, $.
    pub cost: Usd,
}

const FLAT: Holding = Holding {
    coin: Coin(0),
    side: Side::Long,
    qty: 0,
    cost: 0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ledger {
    pub rows: [Row; ROWS],
    pub held: [Holding; HELD],
    /// The largest order number seen.
    pub last_id: u32,
    /// Something did not fit: the count is not to be trusted.
    pub spilt: bool,
}

impl Default for Ledger {
    fn default() -> Self {
        Ledger {
            rows: [EMPTY; ROWS],
            held: [FLAT; HELD],
            last_id: 0,
            spilt: false,
        }
    }
}

impl Ledger {
    pub fn row(&self, id: OrderId) -> Option<&Row> {
        self.rows.iter().find(|r| r.id == id.0 && id.0 != 0)
    }

    fn row_mut(&mut self, id: OrderId) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.id == id.0 && id.0 != 0)
    }

    pub fn open(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|r| r.id != 0 && r.open)
    }

    pub fn holdings(&self) -> impl Iterator<Item = &Holding> {
        self.held.iter().filter(|h| h.qty != 0)
    }

    /// Nothing held and nothing resting.
    pub fn flat(&self) -> bool {
        self.open().next().is_none() && self.holdings().next().is_none()
    }

    /// The order is dead by the core's word, or gone by the account's.
    pub fn forget(&mut self, id: OrderId) {
        if let Some(r) = self.row_mut(id) {
            r.open = false;
        }
    }

    pub fn coins(&self, coin: Coin, side: Side) -> Qty {
        self.holdings()
            .find(|h| h.coin == coin && h.side == side)
            .map_or(0, |h| h.qty)
    }

    /// The account's word replaces the count of coins. Their cost is the count's average, else at `px`, the account's entry price
    /// (0 = not told).
    pub fn hold(&mut self, held: impl Iterator<Item = (Coin, Side, Qty, Px)>) {
        let before = self.held;
        self.held = [FLAT; HELD];
        for (i, (coin, side, qty, px)) in held.enumerate() {
            let same = |h: &&Holding| h.coin == coin && h.side == side && h.qty > 0 && h.cost > 0;
            let cost = before.iter().find(same).map_or_else(
                || narrow(i128::from(px) * i128::from(qty) / i128::from(E8)),
                |h| narrow(i128::from(h.cost) * i128::from(qty) / i128::from(h.qty)),
            );
            match self.held.get_mut(i) {
                Some(to) => {
                    *to = Holding {
                        coin,
                        side,
                        qty,
                        cost,
                    }
                }
                None => self.spilt = true,
            }
        }
    }

    /// An order goes out, `start` = the run in its text.
    pub fn sent(&mut self, o: &Order, start: u64) {
        self.last_id = self.last_id.max(o.id.0);
        // the longest dead gives way: the row with the smallest number
        let free = self
            .rows
            .iter_mut()
            .filter(|r| !r.open)
            .min_by_key(|r| r.id);
        let Some(row) = free else {
            self.spilt = true;
            return;
        };
        *row = Row {
            id: o.id.0,
            start,
            coin: o.coin,
            side: o.side,
            kind: o.kind,
            px: o.px,
            qty: o.qty,
            open: true,
            ..EMPTY
        };
    }

    /// An order that never was: the exchange refused its stamp and it is to be sent again. Its row is given up.
    pub fn unsent(&mut self, id: OrderId) {
        if let Some(r) = self.row_mut(id) {
            *r = EMPTY;
        }
    }

    /// A row read back from disk.
    #[allow(clippy::too_many_arguments)]
    pub fn restore(&mut self, o: &Order, start: u64, filled: Qty) {
        self.sent(o, start);
        if let Some(r) = self.row_mut(o.id) {
            // the trades are counted from nothing: the list after a restart tells the old ones again
            (r.filled, r.accepted) = (filled, true);
        }
    }

    pub fn acted(&mut self, act: &Act, start: u64) {
        match act {
            Act::Send(o) => self.sent(o, start),
            Act::Cancel { id, .. } => {
                if let Some(r) = self.row_mut(*id) {
                    r.cancelling = true;
                }
            }
            Act::Ask { .. } | Act::AskPosition { .. } => {}
        }
    }

    /// What the exchange said; the $ result of the coins it closed, price only.
    pub fn heard(&mut self, id: OrderId, said: Said) -> Usd {
        let Some(r) = self.row_mut(id) else {
            return 0;
        };
        let before = r.filled;
        let mut at = r.px;
        match said {
            Said::Accepted => r.accepted = true,
            Said::Refused => r.open = false,
            // a refused cancel kills nothing; a refused placing does
            Said::Rejected { .. } => r.open &= r.accepted || r.cancelling,
            Said::Filled { px, qty, .. } => {
                r.accepted = true;
                r.trades = r.trades.saturating_add(qty);
                r.filled = r.filled.max(r.trades);
                r.open &= r.filled < r.qty;
                at = px;
            }
            Said::Cancelled { left } => {
                r.filled = r.filled.max(r.qty.saturating_sub(left));
                r.open = false;
            }
            Said::State {
                filled, px, open, ..
            } => {
                r.accepted = true;
                r.filled = r.filled.max(filled);
                r.open = open && r.filled < r.qty;
                if px > 0 {
                    at = px;
                }
            }
            // never by the hands' own count of these: the core says when it is dead ([`Ledger::forget`])
            Said::Unknown | Said::Triggered => {}
        }
        let delta = r.filled - before;
        let (coin, side, kind) = (r.coin, r.side, r.kind);
        if delta > 0 {
            self.moved(coin, side, kind == Kind::Entry, delta, at)
        } else {
            0
        }
    }

    /// Coins closed by no order of the hands': a stop that rests on the exchange.
    /// Its $ result by the price, fees not in.
    pub fn closed(&mut self, coin: Coin, side: Side, qty: Qty, px: Px) -> Usd {
        self.moved(coin, side, false, qty, px)
    }

    fn moved(&mut self, coin: Coin, side: Side, opens: bool, qty: Qty, px: Px) -> Usd {
        let found = self
            .held
            .iter()
            .position(|h| h.qty != 0 && h.coin == coin && h.side == side);
        let at = found.or_else(|| self.held.iter().position(|h| h.qty == 0));
        let Some(h) = at.and_then(|i| self.held.get_mut(i)) else {
            self.spilt = true;
            return 0;
        };
        if h.qty == 0 {
            *h = Holding { coin, side, ..FLAT };
        }
        let usd = |px: Px, qty: Qty| i128::from(px) * i128::from(qty) / i128::from(E8);
        if opens {
            h.qty = h.qty.saturating_add(qty);
            h.cost = h.cost.saturating_add(narrow(usd(px, qty)));
            return 0;
        }
        // the news of an exit may come before the news of the entry: the coins go below zero for a while
        let part = qty.min(h.qty.max(0));
        let cost = if part > 0 {
            narrow(i128::from(h.cost) * i128::from(part) / i128::from(h.qty))
        } else {
            0
        };
        h.qty -= qty;
        h.cost -= cost;
        if part > 0 && px > 0 {
            narrow((usd(px, part) - i128::from(cost)) * i128::from(side.sign()))
        } else {
            0
        }
    }
}

fn narrow(v: i128) -> i64 {
    i64::try_from(v).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(id: u32, kind: Kind, qty: Qty) -> Order {
        Order {
            id: OrderId(id),
            coin: Coin(3),
            side: Side::Short,
            kind,
            px: 2 * E8,
            qty,
            sig_ms: 0,
            at_ms: 0,
        }
    }

    #[test]
    fn coins_follow_trades_states_and_cancels_once() {
        let mut l = Ledger::default();
        l.sent(&order(1, Kind::Entry, 10 * E8), 7);
        let fill = |qty| Said::Filled {
            px: 2 * E8,
            qty,
            maker: true,
        };
        l.heard(OrderId(1), fill(4 * E8));
        l.heard(OrderId(1), Said::Cancelled { left: 3 * E8 });
        // the trade behind the cancel's total is not counted twice
        l.heard(OrderId(1), fill(3 * E8));
        assert_eq!(l.holdings().next().map(|h| h.qty), Some(7 * E8));
        l.sent(&order(2, Kind::Market, 7 * E8), 7);
        // a short bought back one dollar lower
        assert_eq!(
            l.heard(
                OrderId(2),
                Said::Filled {
                    px: E8,
                    qty: 7 * E8,
                    maker: false
                }
            ),
            7 * E8
        );
        assert!(l.flat());
        assert_eq!(l.last_id, 2);
    }
}
