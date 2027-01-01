//! The bot's requests of the WebSocket API: `order.place`, `order.cancel`, `order.status`, `session.logon` (or, with a key that
//! takes none, a signed `v2/account.balance`), the listen key, positions.
//!
//! A request's id says what it asked, so that a reply without anything else (an error) still finds its order: `n<order>` new, `x<order>`
//! cancel, `q<order>` question, `l` a connection's first request, `s` the listen key, `p` positions.

use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Px, Qty, Side};

use crate::num::{self, Fixed, Sink};
use crate::sign::Account;
use crate::{Adopted, ClientId, Coins, Contract};

/// Room for one request; a `Vec` of this capacity is never grown.
pub const REQUEST_MAX: usize = 768;
/// Parameters of one request, at most.
const PARAMS: usize = 16;

/// An act that cannot be written without changing a number: nothing was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsendable {
    UnknownCoin,
    /// A coin of [`Coins::not_traded`].
    NotTraded,
    /// Not a positive multiple of `tickSize`.
    Price,
    /// Not a positive multiple of `stepSize`.
    Quantity,
}

/// The parameters of one request in the order of their names, as the signature wants them.
#[derive(Default)]
struct Params {
    text: Fixed<384>,
    /// (name, from, to, a JSON string)
    list: [(&'static str, usize, usize, bool); PARAMS],
    n: usize,
}

impl Params {
    fn add(&mut self, name: &'static str, quoted: bool, value: impl FnOnce(&mut Fixed<384>)) {
        let from = self.text.len();
        value(&mut self.text);
        if let Some(slot) = self.list.get_mut(self.n) {
            *slot = (name, from, self.text.len(), quoted);
            self.n += 1;
        }
    }

    fn word(&mut self, name: &'static str, value: &[u8]) {
        self.add(name, true, |t| t.put(value));
    }

    fn iter(&self) -> impl Iterator<Item = (&'static str, &[u8], bool)> {
        self.list
            .iter()
            .take(self.n)
            .map(|&(name, from, to, quoted)| {
                (
                    name,
                    self.text.as_bytes().get(from..to).unwrap_or(&[]),
                    quoted,
                )
            })
    }

    /// `a=1&b=2`: what is signed.
    fn query(&self, out: &mut impl Sink) {
        for (i, (name, value, _)) in self.iter().enumerate() {
            if i > 0 {
                out.put(b"&");
            }
            out.put(name.as_bytes());
            out.put(b"=");
            out.put(value);
        }
    }
}

/// How late the exchange may take a request, ms after its `timestamp` (`recvWindow`); it refuses a later one with -1021. So an
/// order held up on the road cannot come to life after the bot has given it up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Windows {
    pub entry_ms: u64,
    pub close_ms: u64,
    /// Cancels, questions, lists, a connection's first request.
    pub other_ms: u64,
}

impl Default for Windows {
    fn default() -> Self {
        Windows {
            entry_ms: 100,
            close_ms: 1_000,
            other_ms: 1_000,
        }
    }
}

/// Writes the requests of one run. Nothing is kept between calls but the run's number and the account.
#[derive(Debug)]
pub struct Writer {
    start: u64,
    /// For the life of the process: a thread that signs what it sends has it too.
    account: &'static Account,
    adopted: Adopted,
    pub windows: Windows,
}

impl Writer {
    pub fn new(start: u64, account: Account) -> Writer {
        Writer {
            start,
            account: Box::leak(Box::new(account)),
            adopted: Adopted::new(),
            windows: Windows::default(),
        }
    }

    pub fn start(&self) -> u64 {
        self.start
    }

    pub fn account(&self) -> &'static Account {
        self.account
    }

    /// Cancel and question order `id` by this text from now on: an order of an earlier run. The [`crate::Hearer`] is told the same.
    /// `false` = no room, or `id` 0. The core's new ids must start above every id taken over.
    pub fn adopt(&mut self, id: OrderId, client: ClientId) -> bool {
        self.adopted.add(id, client)
    }

    /// The text the exchange knows order `id` by: what a lot kept on disk is saved with.
    pub fn client(&self, id: OrderId) -> ClientId {
        self.adopted.text(self.start, id)
    }

    /// The request of one act; `now_ms` is the exchange's time as the bot reckons it. `out` is cleared first.
    pub fn act(
        &self,
        act: &Act,
        coins: &Coins,
        now_ms: u64,
        out: &mut Vec<u8>,
    ) -> Result<(), Unsendable> {
        out.clear();
        match *act {
            Act::Send(order) => {
                let c = contract(coins, order.coin)?;
                self.place(&order, c, now_ms, out)
            }
            Act::Cancel { id, coin, .. } => {
                let c = contract(coins, coin)?;
                self.by_id(b"x", "order.cancel", id, c, now_ms, out);
                Ok(())
            }
            Act::Ask { id, coin, .. } => {
                let c = contract(coins, coin)?;
                self.by_id(b"q", "order.status", id, c, now_ms, out);
                Ok(())
            }
            Act::AskPosition { .. } => {
                self.positions(now_ms, 0, out);
                Ok(())
            }
        }
    }

    /// Hedge mode: the position's side is named and `reduceOnly` is never sent.
    fn place(
        &self,
        o: &Order,
        c: &Contract,
        now_ms: u64,
        out: &mut Vec<u8>,
    ) -> Result<(), Unsendable> {
        let market = o.kind == Kind::Market;
        if !market && !whole(o.px, c.tick) {
            return Err(Unsendable::Price);
        }
        if !whole(o.qty, c.step) {
            return Err(Unsendable::Quantity);
        }
        let mut p = Params::default();
        self.key(&mut p);
        let client = ClientId::of(self.start, o.id);
        p.add("newClientOrderId", true, |t| client.put(t));
        let position: &[u8] = match o.side {
            Side::Long => b"LONG",
            Side::Short => b"SHORT",
        };
        p.word("positionSide", position);
        if !market {
            p.add("price", true, |t| {
                num::put_dec(t, o.px, num::decimals(c.tick));
            });
        }
        p.add("quantity", true, |t| {
            num::put_dec(t, o.qty, num::decimals(c.step));
        });
        let w = self.windows;
        window(
            &mut p,
            if o.kind == Kind::Entry {
                w.entry_ms
            } else {
                w.close_ms
            },
        );
        // a long opens by a buy and closes by a sale
        let buys = (o.side == Side::Long) == (o.kind == Kind::Entry);
        p.word("side", if buys { b"BUY" } else { b"SELL" });
        p.word("symbol", c.symbol.as_bytes());
        match o.kind {
            Kind::Entry => p.word("timeInForce", b"GTX"),
            Kind::Take | Kind::StopLimit => p.word("timeInForce", b"GTC"),
            Kind::Market => {}
        }
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        p.word("type", if market { b"MARKET" } else { b"LIMIT" });
        self.emit(out, "order.place", &p, |id| {
            id.put(b"n");
            num::put_int(id, u64::from(o.id.0));
        });
        Ok(())
    }

    /// A dummy (TK-1129, `dummies.md`): `px` given = the opening `LIMIT IOC` of it, priced where it cannot match, answered with
    /// its end (`RESULT`); `None` = the market sale of what of it did fill. `side` = the position's.
    #[allow(clippy::too_many_arguments)]
    pub fn dummy(
        &self,
        n: u32,
        c: &Contract,
        side: Side,
        px: Option<Px>,
        qty: Qty,
        now_ms: u64,
        out: &mut Vec<u8>,
    ) -> Result<(), Unsendable> {
        out.clear();
        if px.is_some_and(|px| !whole(px, c.tick)) {
            return Err(Unsendable::Price);
        }
        if !whole(qty, c.step) {
            return Err(Unsendable::Quantity);
        }
        let mut p = Params::default();
        self.key(&mut p);
        let client = ClientId {
            start: self.start,
            n,
        };
        p.add("newClientOrderId", true, |t| match px {
            Some(_) => client.put_dummy(t),
            None => client.put_dummy_close(t),
        });
        if px.is_some() {
            p.word("newOrderRespType", b"RESULT");
        }
        let position: &[u8] = match side {
            Side::Long => b"LONG",
            Side::Short => b"SHORT",
        };
        p.word("positionSide", position);
        if let Some(px) = px {
            p.add("price", true, |t| {
                num::put_dec(t, px, num::decimals(c.tick));
            });
        }
        p.add("quantity", true, |t| {
            num::put_dec(t, qty, num::decimals(c.step));
        });
        window(&mut p, self.windows.close_ms);
        let buys = (side == Side::Long) == px.is_some();
        p.word("side", if buys { b"BUY" } else { b"SELL" });
        p.word("symbol", c.symbol.as_bytes());
        if px.is_some() {
            p.word("timeInForce", b"IOC");
        }
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        let market: &[u8] = if px.is_some() { b"LIMIT" } else { b"MARKET" };
        p.word("type", market);
        let letter: &[u8] = if px.is_some() { b"d" } else { b"e" };
        self.emit(out, "order.place", &p, |id| {
            id.put(letter);
            num::put_int(id, u64::from(n));
        });
        Ok(())
    }

    /// A trigger dummy (TK-1129, `dummies.md`): a conditional `STOP` with the limit `px`, `IOC`, by the algo door; it cannot
    /// fill. `side` = the position's: a long is bought when the price rises to `trigger`.
    #[allow(clippy::too_many_arguments)]
    pub fn trigger(
        &self,
        n: u32,
        c: &Contract,
        side: Side,
        trigger: Px,
        px: Px,
        qty: Qty,
        now_ms: u64,
        out: &mut Vec<u8>,
    ) -> Result<(), Unsendable> {
        out.clear();
        if !whole(trigger, c.tick) || !whole(px, c.tick) {
            return Err(Unsendable::Price);
        }
        if !whole(qty, c.step) {
            return Err(Unsendable::Quantity);
        }
        let mut p = Params::default();
        // "algoType" sorts before "apiKey"
        p.word("algoType", b"CONDITIONAL");
        self.key(&mut p);
        let client = ClientId {
            start: self.start,
            n,
        };
        p.add("clientAlgoId", true, |t| client.put_trigger(t));
        let position: &[u8] = match side {
            Side::Long => b"LONG",
            Side::Short => b"SHORT",
        };
        p.word("positionSide", position);
        p.add("price", true, |t| {
            num::put_dec(t, px, num::decimals(c.tick));
        });
        p.add("quantity", true, |t| {
            num::put_dec(t, qty, num::decimals(c.step));
        });
        window(&mut p, self.windows.close_ms);
        p.word(
            "side",
            if side == Side::Long { b"BUY" } else { b"SELL" },
        );
        p.word("symbol", c.symbol.as_bytes());
        p.word("timeInForce", b"IOC");
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        p.add("triggerPrice", true, |t| {
            num::put_dec(t, trigger, num::decimals(c.tick));
        });
        p.word("type", b"STOP");
        p.word("workingType", b"CONTRACT_PRICE");
        self.emit(out, "algoOrder.place", &p, |id| {
            id.put(b"t");
            num::put_int(id, u64::from(n));
        });
        Ok(())
    }

    /// The cancel of a trigger dummy that has not triggered.
    pub fn cancel_trigger(&self, n: u32, now_ms: u64, out: &mut Vec<u8>) {
        out.clear();
        let mut p = Params::default();
        self.key(&mut p);
        let client = ClientId {
            start: self.start,
            n,
        };
        p.add("clientAlgoId", true, |t| client.put_trigger(t));
        window(&mut p, self.windows.other_ms);
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        self.emit(out, "algoOrder.cancel", &p, |id| {
            id.put(b"u");
            num::put_int(id, u64::from(n));
        });
    }

    /// A cancel or a question by our own id.
    fn by_id(
        &self,
        letter: &[u8],
        method: &str,
        id: OrderId,
        c: &Contract,
        now_ms: u64,
        out: &mut Vec<u8>,
    ) {
        let mut p = Params::default();
        self.key(&mut p);
        let client = self.client(id);
        p.add("origClientOrderId", true, |t| client.put(t));
        window(&mut p, self.windows.other_ms);
        p.word("symbol", c.symbol.as_bytes());
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        self.emit(out, method, &p, |t| {
            t.put(letter);
            num::put_int(t, u64::from(id.0));
        });
    }

    /// The first request of an order connection, once a connection; its 200 is what makes the connection ready. A session's is
    /// `session.logon` (Ed25519). An account signing each request asks `v2/account.balance` (weight 5): the exchange checks the
    /// key, its signature, its address and its stamp on it, and it changes nothing.
    pub fn opening(&self, now_ms: u64, out: &mut Vec<u8>) {
        out.clear();
        let method = if self.account.session {
            "session.logon"
        } else {
            "v2/account.balance"
        };
        let mut p = Params::default();
        p.word("apiKey", self.account.api_key());
        window(&mut p, self.windows.other_ms);
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        self.signed(out, method, &p, |t| t.put(b"l"));
    }

    /// `userDataStream.start` (also keeps a living key alive, as `userDataStream.ping` does): the key alone, no signature.
    pub fn listen_key(&self, out: &mut Vec<u8>) {
        out.clear();
        let mut p = Params::default();
        p.word("apiKey", self.account.api_key());
        write(out, "userDataStream.start", &p, |t| t.put(b"s"), None);
    }

    /// `v2/account.position` of every symbol; `n` comes back in the reply's id.
    pub fn positions(&self, now_ms: u64, n: u32, out: &mut Vec<u8>) {
        out.clear();
        let mut p = Params::default();
        self.key(&mut p);
        window(&mut p, self.windows.other_ms);
        p.add("timestamp", false, |t| num::put_int(t, now_ms));
        self.emit(out, "v2/account.position", &p, |t| {
            t.put(b"p");
            num::put_int(t, u64::from(n));
        });
    }

    fn key(&self, p: &mut Params) {
        if !self.account.session {
            p.word("apiKey", self.account.api_key());
        }
    }

    /// Signed unless the session is logged on.
    fn emit(&self, out: &mut Vec<u8>, method: &str, p: &Params, id: impl FnOnce(&mut Vec<u8>)) {
        if self.account.session {
            write(out, method, p, id, None);
        } else {
            self.signed(out, method, p, id);
        }
    }

    fn signed(&self, out: &mut Vec<u8>, method: &str, p: &Params, id: impl FnOnce(&mut Vec<u8>)) {
        let mut query = Fixed::<REQUEST_MAX>::default();
        p.query(&mut query);
        let mut signature = Fixed::<128>::default();
        self.account.sign(query.as_bytes(), false, &mut signature);
        write(out, method, p, id, Some(signature.as_bytes()));
    }
}

fn window(p: &mut Params, ms: u64) {
    if ms > 0 {
        p.add("recvWindow", false, |t| num::put_int(t, ms));
    }
}

fn contract(coins: &Coins, coin: Coin) -> Result<&Contract, Unsendable> {
    coins.get(coin).ok_or_else(|| {
        if coins.not_traded().iter().any(|n| n.0 == coin) {
            Unsendable::NotTraded
        } else {
            Unsendable::UnknownCoin
        }
    })
}

fn whole(v: i64, step: i64) -> bool {
    v > 0 && step > 0 && v % step == 0
}

/// `{"id":"..","method":"..","params":{..}}`.
fn write(
    out: &mut Vec<u8>,
    method: &str,
    p: &Params,
    id: impl FnOnce(&mut Vec<u8>),
    signature: Option<&[u8]>,
) {
    out.put(b"{\"id\":\"");
    id(out);
    out.put(b"\",\"method\":\"");
    out.put(method.as_bytes());
    out.put(b"\",\"params\":{");
    for (i, (name, value, quoted)) in p.iter().enumerate() {
        if i > 0 {
            out.put(b",");
        }
        out.put(b"\"");
        out.put(name.as_bytes());
        out.put(b"\":");
        if quoted {
            out.put(b"\"");
            out.put(value);
            out.put(b"\"");
        } else {
            out.put(value);
        }
    }
    if let Some(signature) = signature {
        out.put(b",\"signature\":\"");
        out.put(signature);
        out.put(b"\"");
    }
    out.put(b"}}");
}

/// Is this act one that closes or takes back? Those go out before any entry, and no limit of ours holds them.
pub fn urgent(act: &Act) -> bool {
    !matches!(
        act,
        Act::Send(Order {
            kind: Kind::Entry,
            ..
        })
    )
}

/// The acts of one event in the order they are sent: every exit, cancel and question before any entry.
pub fn in_send_order<'a>(
    acts: impl Iterator<Item = &'a Act> + Clone,
) -> impl Iterator<Item = &'a Act> {
    acts.clone()
        .filter(|a| urgent(a))
        .chain(acts.filter(|a| !urgent(a)))
}

#[cfg(test)]
mod tests;
