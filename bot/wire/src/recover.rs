//! After a lost account stream or a restart. The WebSocket API has `order.status` ([`crate::Writer::act`] with `Act::Ask`) and
//! `v2/account.position` ([`crate::Writer::positions`]); the list of open orders and the trade list are REST only.
//!
//! The order of asking: the trades since the last one known (per symbol, `fromId`), the open orders, `order.status` of each of our orders
//! that is not among them, the positions. Trades first: each comes out as its own `Filled`, and a later `State` only confirms the sum.
//!
//! The builders write the path with its query; the caller sends it with [`KEY_HEADER`].

use alpha_bot::types::{Coin, Px, Qty, Side};

use crate::hear::{read_order, Heard, Hearer, Trade};
use crate::json::{self, Val};
use crate::num::{self, Fixed, Sink};
use crate::send::Writer;
use crate::ClientId;

/// The header that carries the API key of a REST request.
pub const KEY_HEADER: &str = "X-MBX-APIKEY";

/// The trade list's widest page.
const PAGE: u64 = 1_000;

/// The path and its query without the time and the signature: [`stamp`] finishes it, at the moment it is sent.
fn unsigned(w: &Writer, path: &[u8], out: &mut Vec<u8>, params: impl FnOnce(&mut Fixed<360>)) {
    let mut query = Fixed::<360>::default();
    params(&mut query);
    if w.windows.other_ms > 0 {
        query.put(b"recvWindow=");
        num::put_int(&mut query, w.windows.other_ms);
        query.put(b"&");
    }
    out.clear();
    out.put(path);
    out.put(b"?");
    out.put(query.as_bytes());
}

/// The time and the signature of a request whose path ends where its parameters do.
pub fn stamp(account: &crate::Account, now_ms: u64, out: &mut Vec<u8>) {
    out.put(b"timestamp=");
    num::put_int(out, now_ms);
    let from = out.iter().position(|&b| b == b'?').map_or(0, |at| at + 1);
    let mut signed = Fixed::<384>::default();
    signed.put(out.get(from..).unwrap_or(&[]));
    out.put(b"&signature=");
    account.sign(signed.as_bytes(), true, out);
}

/// A signed `GET` that waited `waited_ms` to leave, signed again: its time moved by the wait. A path with no time is left as it is.
pub fn restamp(account: &crate::Account, path: &[u8], waited_ms: u64, out: &mut Vec<u8>) {
    const TIME: &[u8] = b"timestamp=";
    out.clear();
    let at = path.windows(TIME.len()).rposition(|w| w == TIME);
    let time = at.and_then(|at| {
        let digits = path.get(at + TIME.len()..)?;
        let end = digits.iter().position(|b| !b.is_ascii_digit());
        num::parse_uint(digits.get(..end.unwrap_or(digits.len()))?)
    });
    match (at.and_then(|at| path.get(..at)), time) {
        (Some(head), Some(time)) => {
            out.put(head);
            stamp(account, time.saturating_add(waited_ms), out);
        }
        _ => out.put(path),
    }
}

fn signed(
    w: &Writer,
    path: &[u8],
    now_ms: u64,
    out: &mut Vec<u8>,
    params: impl FnOnce(&mut Fixed<360>),
) {
    unsigned(w, path, out, params);
    stamp(w.account(), now_ms, out);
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

/// `GET`: whether the account keeps a long and a short apart (hedge mode).
pub fn position_side(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/positionSide/dual", now_ms, out, |_| {});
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

/// `GET`: the account's commissions from `since_ms` on, a page of them: one row a trade, of every symbol.
pub fn commissions_since(w: &Writer, since_ms: u64, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/income", now_ms, out, |q| {
        q.put(b"incomeType=COMMISSION&limit=");
        num::put_int(q, PAGE);
        q.put(b"&startTime=");
        num::put_int(q, since_ms);
        q.put(b"&");
    });
}

/// `GET`: the positions of every symbol.
pub fn positions(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v3/positionRisk", now_ms, out, |_| {});
}

/// `GET`: every conditional order of the account. [`open_orders`] shows none of them.
pub fn open_algo_orders(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/openAlgoOrders", now_ms, out, |_| {});
}

/// `GET`: the conditional orders of one coin.
pub fn open_algo_orders_of(w: &Writer, symbol: &crate::Symbol, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/openAlgoOrders", now_ms, out, |q| {
        put_symbol(q, symbol)
    });
}

/// The text of a resting stop's id: `s<run>-<n>`.
fn put_stop_id(q: &mut impl Sink, id: ClientId) {
    q.put(b"s");
    num::put_int(q, id.start);
    q.put(b"-");
    num::put_int(q, u64::from(id.n));
}

/// A stop that rests on the exchange and closes the whole side of a position.
#[derive(Clone, Copy, Debug)]
pub struct RestingStop<'a> {
    pub symbol: &'a crate::Symbol,
    pub side: Side,
    /// The last price that triggers it, and the decimals of the coin's tick.
    pub trigger: Px,
    pub places: u32,
    pub id: ClientId,
}

/// `POST`: the stop.
pub fn resting_stop(w: &Writer, stop: &RestingStop<'_>, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/algoOrder", out, |q| {
        q.put(b"algoType=CONDITIONAL&clientAlgoId=");
        put_stop_id(q, stop.id);
        q.put(match stop.side {
            Side::Long => b"&closePosition=true&positionSide=LONG&side=SELL&symbol=",
            Side::Short => b"&closePosition=true&positionSide=SHORT&side=BUY&symbol=",
        });
        q.put(stop.symbol.as_bytes());
        q.put(b"&triggerPrice=");
        num::put_dec(q, stop.trigger, stop.places);
        q.put(b"&type=STOP_MARKET&workingType=CONTRACT_PRICE&");
    });
}

/// A lot's own stop (`own_stop`, В-410): a conditional order of the coins given, under the id of the core's order. The order it
/// becomes when touched carries that id too.
#[derive(Clone, Copy, Debug)]
pub struct OwnStop<'a> {
    pub symbol: &'a crate::Symbol,
    /// The position's side: a long is sold when the last price falls to `trigger`.
    pub side: Side,
    pub trigger: Px,
    /// `Some` = `STOP` with this limit (`GTC`); `None` = `STOP_MARKET`.
    pub limit: Option<Px>,
    pub qty: Qty,
    pub price_places: u32,
    pub qty_places: u32,
    pub id: ClientId,
}

/// `POST`: a lot's own stop, by the door and with the signing of the resting stop.
pub fn own_stop(w: &Writer, stop: &OwnStop<'_>, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/algoOrder", out, |q| {
        q.put(b"algoType=CONDITIONAL&clientAlgoId=");
        stop.id.put(q);
        q.put(match stop.side {
            Side::Long => b"&positionSide=LONG&side=SELL&symbol=",
            Side::Short => b"&positionSide=SHORT&side=BUY&symbol=",
        });
        q.put(stop.symbol.as_bytes());
        if let Some(limit) = stop.limit {
            q.put(b"&price=");
            num::put_dec(q, limit, stop.price_places);
            q.put(b"&timeInForce=GTC");
        }
        q.put(b"&quantity=");
        num::put_dec(q, stop.qty, stop.qty_places);
        q.put(b"&triggerPrice=");
        num::put_dec(q, stop.trigger, stop.price_places);
        q.put(match stop.limit {
            Some(_) => b"&type=STOP&workingType=CONTRACT_PRICE&",
            None => b"&type=STOP_MARKET&workingType=CONTRACT_PRICE&",
        });
    });
}

/// A close by REST, for when no order connection takes it: `limit` = a `GTC` limit, else a market order.
#[derive(Clone, Copy, Debug)]
pub struct Close<'a> {
    pub symbol: &'a crate::Symbol,
    /// The position's side.
    pub side: Side,
    pub limit: Option<Px>,
    pub qty: Qty,
    pub price_places: u32,
    pub qty_places: u32,
    pub id: ClientId,
}

/// `POST`: the close.
pub fn close(w: &Writer, close: &Close<'_>, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/order", out, |q| {
        q.put(b"newClientOrderId=");
        close.id.put(q);
        q.put(match close.side {
            Side::Long => b"&positionSide=LONG&side=SELL&symbol=",
            Side::Short => b"&positionSide=SHORT&side=BUY&symbol=",
        });
        q.put(close.symbol.as_bytes());
        if let Some(limit) = close.limit {
            q.put(b"&price=");
            num::put_dec(q, limit, close.price_places);
            q.put(b"&timeInForce=GTC");
        }
        q.put(b"&quantity=");
        num::put_dec(q, close.qty, close.qty_places);
        q.put(match close.limit {
            Some(_) => b"&type=LIMIT&",
            None => b"&type=MARKET&",
        });
    });
}

/// `DELETE`: one plain order by its id.
pub fn cancel_order(w: &Writer, symbol: &crate::Symbol, id: ClientId, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/order", out, |q| {
        q.put(b"origClientOrderId=");
        id.put(q);
        q.put(b"&");
        put_symbol(q, symbol);
    });
}

/// `DELETE`: one own stop by its id.
pub fn cancel_own_stop(w: &Writer, id: ClientId, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/algoOrder", out, |q| {
        q.put(b"clientAlgoId=");
        id.put(q);
        q.put(b"&");
    });
}

/// A trigger dummy (TK-1129, `dummies.md`): a conditional `STOP` with a limit, `IOC`, priced so that it cannot fill.
#[derive(Clone, Copy, Debug)]
pub struct TriggerDummy<'a> {
    pub symbol: &'a crate::Symbol,
    /// The position's side: a long is bought when the last price rises to `trigger`.
    pub side: Side,
    pub trigger: Px,
    pub limit: Px,
    pub qty: Qty,
    pub price_places: u32,
    pub qty_places: u32,
    pub id: ClientId,
}

/// `POST`: a trigger dummy, by the door and with the signing of the resting stop.
pub fn trigger_dummy(w: &Writer, d: &TriggerDummy<'_>, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/algoOrder", out, |q| {
        q.put(b"algoType=CONDITIONAL&clientAlgoId=");
        d.id.put_trigger(q);
        q.put(match d.side {
            Side::Long => b"&positionSide=LONG&side=BUY&symbol=",
            Side::Short => b"&positionSide=SHORT&side=SELL&symbol=",
        });
        q.put(d.symbol.as_bytes());
        q.put(b"&price=");
        num::put_dec(q, d.limit, d.price_places);
        q.put(b"&quantity=");
        num::put_dec(q, d.qty, d.qty_places);
        q.put(b"&triggerPrice=");
        num::put_dec(q, d.trigger, d.price_places);
        q.put(b"&timeInForce=IOC&type=STOP&workingType=CONTRACT_PRICE&");
    });
}

/// `DELETE`: one trigger dummy by its id.
pub fn cancel_trigger_dummy(w: &Writer, id: ClientId, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/algoOrder", out, |q| {
        q.put(b"clientAlgoId=");
        id.put_trigger(q);
        q.put(b"&");
    });
}

/// `DELETE`: one resting stop by its id.
pub fn cancel_resting_stop(w: &Writer, id: ClientId, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/algoOrder", out, |q| {
        q.put(b"clientAlgoId=");
        put_stop_id(q, id);
        q.put(b"&");
    });
}

fn put_symbol(q: &mut impl Sink, symbol: &crate::Symbol) {
    q.put(b"symbol=");
    q.put(symbol.as_bytes());
    q.put(b"&");
}

/// `DELETE`: every open order of one coin, the plain ones or (`algo`) the conditional ones.
pub fn cancel_all(w: &Writer, symbol: &crate::Symbol, algo: bool, out: &mut Vec<u8>) {
    let path: &[u8] = if algo {
        b"/fapi/v1/algoOpenOrders"
    } else {
        b"/fapi/v1/allOpenOrders"
    };
    unsigned(w, path, out, |q| put_symbol(q, symbol));
}

/// `POST`: the exchange cancels the coin's orders `ms` from now unless told again; 0 = no longer.
pub fn countdown(w: &Writer, symbol: &crate::Symbol, ms: u64, out: &mut Vec<u8>) {
    unsigned(w, b"/fapi/v1/countdownCancelAll", out, |q| {
        q.put(b"countdownTime=");
        num::put_int(q, ms);
        q.put(b"&");
        put_symbol(q, symbol);
    });
}

/// `GET`: the account's trades of one coin from `since_ms` on.
pub fn trades_since(
    w: &Writer,
    symbol: &crate::Symbol,
    since_ms: u64,
    now_ms: u64,
    out: &mut Vec<u8>,
) {
    signed(w, b"/fapi/v1/userTrades", now_ms, out, |q| {
        q.put(b"startTime=");
        num::put_int(q, since_ms);
        q.put(b"&limit=");
        num::put_int(q, PAGE);
        q.put(b"&");
        put_symbol(q, symbol);
    });
}

/// `GET`: one order by the exchange's own number: whose it was is in its `clientOrderId`.
pub fn order_by_number(
    w: &Writer,
    symbol: &crate::Symbol,
    number: u64,
    now_ms: u64,
    out: &mut Vec<u8>,
) {
    signed(w, b"/fapi/v1/order", now_ms, out, |q| {
        q.put(b"orderId=");
        num::put_int(q, number);
        q.put(b"&");
        put_symbol(q, symbol);
    });
}

/// `GET`: the margin mode and the leverage of every coin.
pub fn symbol_config(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/symbolConfig", now_ms, out, |_| {});
}

/// `GET`: the brackets of every coin; the first one's leverage is the coin's maximum.
pub fn leverage_brackets(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/leverageBracket", now_ms, out, |_| {});
}

/// `POST`: hedge mode on for the account.
pub fn hedge_mode(w: &Writer, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/positionSide/dual", now_ms, out, |q| {
        q.put(b"dualSidePosition=true&");
    });
}

/// `POST`: cross margin for one coin.
pub fn margin_cross(w: &Writer, symbol: &crate::Symbol, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/marginType", now_ms, out, |q| {
        q.put(b"marginType=CROSSED&");
        put_symbol(q, symbol);
    });
}

/// `POST`: the leverage of one coin.
pub fn set_leverage(w: &Writer, symbol: &crate::Symbol, n: u64, now_ms: u64, out: &mut Vec<u8>) {
    signed(w, b"/fapi/v1/leverage", now_ms, out, |q| {
        q.put(b"leverage=");
        num::put_int(q, n);
        q.put(b"&");
        put_symbol(q, symbol);
    });
}

/// Which list a reply body is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    OpenOrders,
    /// The conditional orders: only the bot's resting stops and its lots' own stops are told.
    OpenAlgo,
    /// Each coin's margin mode and leverage.
    SymbolConfig,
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
                List::OpenAlgo => self.resting(row, sink),
                List::SymbolConfig => self.mode(row, sink),
                List::Trades => self.listed_trade(row, sink),
                // any row is a trade: the caller counts them
                List::Commissions => Some(()),
                List::Positions => row.get(b"updateTime").and_then(Val::int).and_then(|t| {
                    let keys: [&[u8]; 4] =
                        [b"symbol", b"positionAmt", b"positionSide", b"entryPrice"];
                    self.position(row, keys, t, sink)
                }),
            };
            if read.is_none() {
                sink(Heard::Broken);
            }
        }
    }

    fn open_order<'a>(&mut self, row: Val<'a>, sink: &mut impl FnMut(Heard<'a>)) -> Option<()> {
        let t = read_order(row)?;
        // a dummy still on its way is no order of anyone's to wait for
        if self.dummy(&t) {
            return Some(());
        }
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
