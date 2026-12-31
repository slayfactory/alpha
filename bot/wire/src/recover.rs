//! After a lost account stream or a restart. The WebSocket API has `order.status` ([`crate::Writer::act`] with `Act::Ask`) and
//! `v2/account.position` ([`crate::Writer::positions`]); the list of open orders and the trade list are REST only.
//!
//! The order of asking: the trades since the last one known (per symbol, `fromId`), the open orders, `order.status` of each of our orders
//! that is not among them, the positions. Trades first: each comes out as its own `Filled`, and a later `State` only confirms the sum.
//!
//! The builders write the path with its query; the caller sends it with [`KEY_HEADER`].

use alpha_bot::types::Coin;

use crate::hear::{read_order, Heard, Hearer, Trade};
use crate::json::{self, Val};
use crate::num::{self, Fixed, Sink};
use crate::send::Writer;
use crate::ClientId;

/// The header that carries the API key of a REST request.
pub const KEY_HEADER: &str = "X-MBX-APIKEY";

/// The trade list's widest page.
const PAGE: u64 = 1_000;

fn signed(
    w: &Writer,
    path: &[u8],
    now_ms: u64,
    out: &mut Vec<u8>,
    params: impl FnOnce(&mut Fixed<256>),
) {
    let mut query = Fixed::<256>::default();
    params(&mut query);
    if w.windows.other_ms > 0 {
        query.put(b"recvWindow=");
        num::put_int(&mut query, w.windows.other_ms);
        query.put(b"&");
    }
    query.put(b"timestamp=");
    num::put_int(&mut query, now_ms);
    out.clear();
    out.put(path);
    out.put(b"?");
    out.put(query.as_bytes());
    out.put(b"&signature=");
    w.account().sign(query.as_bytes(), true, out);
}

/// `GET`: every open order of the account.
pub fn open_orders(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/openOrders", now_ms, out, |_| {});
}

/// `GET`: the trades of one symbol from the trade id `from` on (`None` = the newest page).
pub fn trades(
    w: &Writer,
    symbol: &crate::Symbol,
    from: Option<u64>,
    now_ms: u64,
    out: &mut Vec<u8>,
) {
    signed(w, b"/fapi/v1/userTrades", now_ms, out, |q| {
        if let Some(from) = from {
            q.put(b"fromId=");
            num::put_int(q, from);
            q.put(b"&");
        }
        q.put(b"limit=");
        num::put_int(q, PAGE);
        q.put(b"&symbol=");
        q.put(symbol.as_bytes());
        q.put(b"&");
    });
}

/// `GET`: the account's commissions from `since_ms` on, one row: is there any trade after that moment, of any symbol? (The trade list
/// asks for a symbol; the income list does not.)
pub fn commissions(w: &Writer, since_ms: u64, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/income", now_ms, out, |q| {
        q.put(b"incomeType=COMMISSION&limit=1&startTime=");
        num::put_int(q, since_ms);
        q.put(b"&");
    });
}

/// `GET`: the positions of every symbol.
pub fn positions(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v3/positionRisk", now_ms, out, |_| {});
}

/// Which list a reply body is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    OpenOrders,
    Trades,
    Positions,
    /// The answer of [`commissions`]: rows mean trades.
    Commissions,
}

impl Hearer {
    /// The body of a REST reply. A body that is not the whole list (an error's object, a cut one) is [`Heard::Broken`]; rows told before the
    /// broken one stand.
    pub fn list<'a>(&mut self, list: List, body: &'a [u8], sink: &mut impl FnMut(Heard<'a>)) {
        let read = json::parse(body).filter(|v| v.items().next().is_some() || empty(body));
        let Some(rows) = read else {
            sink(Heard::Broken);
            return;
        };
        for (_, row) in rows.items() {
            let read = match list {
                List::OpenOrders => self.open_order(row, sink),
                List::Trades => self.listed_trade(row, sink),
                // any row is a trade: the caller counts them
                List::Commissions => Some(()),
                List::Positions => row.get(b"updateTime").and_then(Val::int).and_then(|t| {
                    self.position(row, b"symbol", b"positionAmt", b"positionSide", t, sink)
                }),
            };
            if read.is_none() {
                sink(Heard::Broken);
            }
        }
    }

    fn open_order<'a>(&mut self, row: Val<'a>, sink: &mut impl FnMut(Heard<'a>)) -> Option<()> {
        let t = read_order(row)?;
        let client: Option<ClientId> = t.client();
        match client.and_then(|c| self.order_of(c)) {
            Some(id) => {
                self.learn(id, t.exchange()?);
                self.state(id, &t, sink)
            }
            None => {
                let coin: Option<Coin> = t.coin(self.coins());
                sink(Heard::Foreign { coin, client });
                Some(())
            }
        }
    }

    fn listed_trade<'a>(&mut self, row: Val<'a>, sink: &mut impl FnMut(Heard<'a>)) -> Option<()> {
        let coin = self.coins().find(row.get(b"symbol")?.text()?);
        let exchange = row.get(b"orderId")?.uint()?;
        let fill = Trade {
            trade: row.get(b"id")?.uint()?,
            px: row.get(b"price")?.dec().filter(|&p| p > 0)?,
            qty: row.get(b"qty")?.dec().filter(|&q| q > 0)?,
            maker: row.get(b"maker")?.flag()?,
            stamp_ms: row.get(b"time")?.int()?,
        };
        // the list names only the exchange's order number
        match (self.by_exchange(exchange), coin) {
            (Some(id), Some(coin)) => self.trade(id, coin, fill, sink),
            _ => sink(Heard::Foreign { coin, client: None }),
        }
        Some(())
    }
}

/// `[]` with any spaces.
fn empty(body: &[u8]) -> bool {
    let mut marks = body.iter().filter(|b| !b.is_ascii_whitespace());
    (marks.next(), marks.next(), marks.next()) == (Some(&b'['), Some(&b']'), None)
}
