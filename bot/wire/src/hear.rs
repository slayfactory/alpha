//! Binance's messages as the core's [`Answer`]s. A reply to a request and an event of the account's stream are two roads for one fact:
//! `Accepted`, the death of an order and each trade come out once, whichever road is first and however often each repeats.
//!
//! Fills come from trades only (the stream's `TRADE`, or the trade list after a gap), never from a reply's executed quantity; a question's
//! reply is `Said::State`, and trades it already holds are not told again. A message that cannot be read whole and exactly is
//! [`Heard::Broken`], with [`Heard::Ask`] before it if it was the reply about an order of ours.
//!
//! Only what the exchange says to be final kills an order ([`crate::codes`]). [`Heard::Ask`] is not an order to send at once: the core asks
//! by its own clock, with growing pauses.

use alpha_bot::types::{Answer, Coin, OrderId, Px, Qty, Said, Side};

use crate::codes::{verdict, Asked, Verdict, HOLDS, STOPS};
use crate::json::{self, Val};
use crate::num;
use crate::{Adopted, ClientId, Coins};

/// Orders remembered: an order's state is forgotten only after this many newer ones.
const ORDERS: usize = 1024;
/// Trades remembered, in sets of four.
const SETS: usize = 2048;

/// The exchange's own count of a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub coin: Coin,
    pub side: Side,
    /// Held, never negative.
    pub coins: Qty,
    pub stamp_ms: i64,
}

/// A request of the start that the exchange did not serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setup {
    Logon,
    ListenKey,
    Positions,
}

/// What one message told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard<'a> {
    Answer(Answer),
    Position(Position),
    /// Whether the request was carried out is not known: ask by our id.
    Ask(OrderId),
    /// A code after which the bot opens nothing more.
    Stop(i32),
    /// Too many requests or orders: no entry before `until_ms` ([`crate::Limits::hold`]).
    Hold {
        code: i32,
        until_ms: i64,
    },
    /// Nothing is heard until the caller asks this again; `code` 0 = no code.
    Failed {
        what: Setup,
        code: i32,
    },
    /// Our orders counted by the exchange in its 10 s and 1 min windows.
    Count {
        ten_s: Option<u32>,
        minute: Option<u32>,
    },
    ListenKey(&'a [u8]),
    LoggedOn,
    /// The listen key is dead: a new one, then `recover`.
    StreamLost,
    /// A fill or an order that this run did not make (an earlier start, a hand, a liquidation).
    Foreign {
        coin: Option<Coin>,
        client: Option<ClientId>,
    },
    Broken,
}

#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    /// 0 = empty.
    id: u32,
    /// The exchange's own order number, once any message told it.
    exchange: u64,
    accepted: bool,
    dead: bool,
    /// Coins of the trades met: told, or held by a state.
    heard: Qty,
    /// A question's reply told so many coins as of so late.
    stated: Qty,
    stated_ms: i64,
}

/// The memory that makes two roads one.
pub struct Hearer {
    start: u64,
    coins: Coins,
    adopted: Adopted,
    orders: Vec<Slot>,
    /// Keys of trades told; 0 = empty.
    trades: Vec<[u64; 4]>,
    next_way: usize,
}

/// The fields of an order in an event or a reply; `None` = not in the message.
#[derive(Default)]
pub(crate) struct Told<'a> {
    client: Option<&'a [u8]>,
    symbol: Option<&'a [u8]>,
    exchange: Option<u64>,
    exec: &'a [u8],
    status: &'a [u8],
    tif: &'a [u8],
    qty: Option<Qty>,
    /// Filled in all.
    cum: Option<Qty>,
    last: Option<Qty>,
    last_px: Option<Px>,
    average: Option<Px>,
    stamp: Option<i64>,
    trade: Option<u64>,
    maker: Option<bool>,
}

/// The message's own fields, read in one pass.
#[derive(Default)]
struct Top<'a> {
    id: Option<Val<'a>>,
    event: Option<&'a [u8]>,
    order: Option<Val<'a>>,
    account: Option<Val<'a>>,
    time: Option<Val<'a>>,
    status: Option<Val<'a>>,
    result: Option<Val<'a>>,
    error: Option<Val<'a>>,
    limits: Option<Val<'a>>,
}

impl<'a> Top<'a> {
    fn of(v: Val<'a>) -> Top<'a> {
        let mut top = Top::default();
        for (key, value) in v.fields() {
            match key {
                b"id" => top.id = Some(value),
                b"e" => top.event = value.text(),
                b"o" => top.order = Some(value),
                b"a" => top.account = Some(value),
                b"T" => top.time = Some(value),
                b"status" => top.status = Some(value),
                b"result" => top.result = Some(value),
                b"error" => top.error = Some(value),
                b"rateLimits" => top.limits = Some(value),
                _ => {}
            }
        }
        top
    }
}

/// A status after which the order trades no more.
fn over(status: &[u8]) -> bool {
    matches!(
        status,
        b"FILLED" | b"CANCELED" | b"EXPIRED" | b"EXPIRED_IN_MATCH" | b"REJECTED"
    )
}

impl Hearer {
    /// `start` = the number in this run's ids.
    pub fn new(start: u64, coins: Coins) -> Hearer {
        Hearer {
            start,
            coins,
            adopted: Adopted::new(),
            orders: vec![Slot::default(); ORDERS],
            trades: vec![[0; 4]; SETS],
            next_way: 0,
        }
    }

    pub fn coins(&self) -> &Coins {
        &self.coins
    }

    /// One message of either socket. `now_ms` stamps what the exchange did not stamp (an error's reply).
    pub fn feed<'a>(&mut self, doc: &'a [u8], now_ms: i64, sink: &mut impl FnMut(Heard<'a>)) {
        let Some(v) = json::parse(doc) else {
            lost(doc, sink);
            return;
        };
        let top = Top::of(v);
        let read = match (top.event, top.id) {
            (Some(b"ORDER_TRADE_UPDATE"), _) => top.order.and_then(|o| self.order_event(o, sink)),
            (Some(b"ACCOUNT_UPDATE"), _) => self.account_event(&top, sink),
            (Some(b"listenKeyExpired"), _) => {
                sink(Heard::StreamLost);
                Some(())
            }
            // TRADE_LITE, ACCOUNT_CONFIG_UPDATE, MARGIN_CALL and the rest hold nothing the bot reads.
            (Some(_), _) => Some(()),
            (None, Some(id)) => self.reply(&top, id, now_ms, sink),
            (None, None) => None,
        };
        if read.is_none() {
            lost(doc, sink);
        }
    }

    fn slot(&mut self, id: u32) -> Option<&mut Slot> {
        let at = usize::try_from(id).ok()? % ORDERS;
        let slot = self.orders.get_mut(at)?;
        if slot.id != id {
            *slot = Slot {
                id,
                ..Slot::default()
            };
        }
        Some(slot)
    }

    /// Our number for the exchange's order number (the trade list knows no other).
    pub(crate) fn by_exchange(&self, exchange: u64) -> Option<OrderId> {
        self.orders
            .iter()
            .find(|s| s.id != 0 && s.exchange == exchange)
            .map(|s| OrderId(s.id))
    }

    /// Was this trade told? It is remembered as told.
    fn seen(&mut self, coin: Coin, trade: u64) -> bool {
        // trade ids are per symbol; 48 bits hold them
        let key = (u64::from(coin.0) << 48 | (trade & 0xffff_ffff_ffff)).wrapping_add(1);
        let set = usize::try_from(key % 2_039).unwrap_or(0);
        let way = self.next_way;
        let Some(ways) = self.trades.get_mut(set) else {
            return false;
        };
        if ways.contains(&key) {
            return true;
        }
        let free = ways.iter().position(|&w| w == 0).unwrap_or(way);
        if let Some(to) = ways.get_mut(free) {
            *to = key;
        }
        self.next_way = (way + 1) % 4;
        false
    }

    fn accept<'a>(&mut self, id: OrderId, stamp_ms: i64, sink: &mut impl FnMut(Heard<'a>)) {
        if let Some(s) = self.slot(id.0) {
            if !s.accepted && !s.dead {
                s.accepted = true;
                sink(answer(id, stamp_ms, Said::Accepted));
            }
        }
    }

    fn die<'a>(
        &mut self,
        id: OrderId,
        stamp_ms: i64,
        said: Said,
        sink: &mut impl FnMut(Heard<'a>),
    ) {
        if let Some(s) = self.slot(id.0) {
            if !s.dead {
                s.dead = true;
                sink(answer(id, stamp_ms, said));
            }
        }
    }

    /// Cancelled, expired or refused, with `left` coins not filled.
    fn gone<'a>(
        &mut self,
        id: OrderId,
        t: &Told,
        stamp: i64,
        sink: &mut impl FnMut(Heard<'a>),
    ) -> Option<()> {
        let cum = t.cum?;
        let left = t.qty?.checked_sub(cum).filter(|&l| l >= 0)?;
        // post-only that expired before it ever rested: refused
        let refused = t.status.starts_with(b"EXPIRED")
            && t.tif == b"GTX"
            && cum == 0
            && self.slot(id.0).is_some_and(|s| !s.accepted);
        let said = if refused {
            Said::Refused
        } else {
            Said::Cancelled { left }
        };
        self.die(id, stamp, said, sink);
        Some(())
    }

    /// One trade of ours, from either road.
    pub(crate) fn trade<'a>(
        &mut self,
        id: OrderId,
        coin: Coin,
        fill: Trade,
        sink: &mut impl FnMut(Heard<'a>),
    ) {
        if self.seen(coin, fill.trade) {
            return;
        }
        let Some(s) = self.slot(id.0) else {
            return;
        };
        // a question's reply already held it: by the order's total on the stream; in the trade list by time, and in the state's own
        // millisecond only as far as the state's coins reach
        let met = s.heard.saturating_add(fill.qty);
        let held = match fill.cum {
            Some(cum) => cum <= s.stated,
            None => {
                s.stated > 0
                    && (fill.stamp_ms < s.stated_ms
                        || (fill.stamp_ms == s.stated_ms && met <= s.stated))
            }
        };
        s.heard = met;
        if held {
            return;
        }
        s.accepted = true;
        sink(answer(
            id,
            fill.stamp_ms,
            Said::Filled {
                px: fill.px,
                qty: fill.qty,
                maker: fill.maker,
            },
        ));
    }

    fn order_event<'a>(&mut self, o: Val<'a>, sink: &mut impl FnMut(Heard<'a>)) -> Option<()> {
        let mut t = Told::default();
        for (key, value) in o.fields() {
            match key {
                b"c" => t.client = Some(value.text()?),
                b"s" => t.symbol = Some(value.text()?),
                b"i" => t.exchange = Some(value.uint()?),
                b"x" => t.exec = value.text()?,
                b"X" => t.status = value.text()?,
                b"f" => t.tif = value.text()?,
                b"q" => t.qty = Some(value.dec()?),
                b"z" => t.cum = Some(value.dec()?),
                b"l" => t.last = Some(value.dec()?),
                b"L" => t.last_px = Some(value.dec()?),
                b"T" => t.stamp = Some(value.int()?),
                b"t" => t.trade = Some(value.uint()?),
                b"m" => t.maker = Some(value.flag()?),
                _ => {}
            }
        }
        let symbol = t.symbol?;
        let coin = self.coins.find(symbol);
        let client = ClientId::read(t.client?);
        let ours = client.and_then(|c| self.order_of(c));
        let (Some(id), Some(coin)) = (ours, coin) else {
            sink(Heard::Foreign { coin, client });
            return Some(());
        };
        let stamp = t.stamp?;
        if let Some(s) = self.slot(id.0) {
            s.exchange = t.exchange?;
        }
        match t.exec {
            b"NEW" => self.accept(id, stamp, sink),
            b"TRADE" => {
                let fill = Trade {
                    trade: t.trade?,
                    px: t.last_px.filter(|&p| p > 0)?,
                    qty: t.last.filter(|&q| q > 0)?,
                    cum: Some(t.cum?),
                    maker: t.maker?,
                    stamp_ms: stamp,
                };
                self.trade(id, coin, fill, sink);
            }
            b"CANCELED" | b"EXPIRED" => self.gone(id, &t, stamp, sink)?,
            // never asked for; a liquidation
            b"AMENDMENT" | b"CALCULATED" => {}
            _ => return None,
        }
        Some(())
    }

    /// `ACCOUNT_UPDATE`: the positions that changed.
    fn account_event<'a>(&self, top: &Top<'a>, sink: &mut impl FnMut(Heard<'a>)) -> Option<()> {
        let stamp_ms = top.time?.int()?;
        for (_, p) in top.account?.get(b"P")?.items() {
            self.position(p, b"s", b"pa", b"ps", stamp_ms, sink)?;
        }
        Some(())
    }

    /// One position of the stream or of a positions reply. `BOTH` (one-way mode) and coins the bot does not know are left out.
    pub(crate) fn position<'a>(
        &self,
        v: Val<'a>,
        symbol: &[u8],
        amount: &[u8],
        side: &[u8],
        stamp_ms: i64,
        sink: &mut impl FnMut(Heard<'a>),
    ) -> Option<()> {
        let side = match v.get(side)?.text()? {
            b"LONG" => Side::Long,
            b"SHORT" => Side::Short,
            _ => return Some(()),
        };
        let coins = v.get(amount)?.dec()?.checked_abs()?;
        if let Some(coin) = self.coins.find(v.get(symbol)?.text()?) {
            sink(Heard::Position(Position {
                coin,
                side,
                coins,
                stamp_ms,
            }));
        }
        Some(())
    }

    fn reply<'a>(
        &mut self,
        top: &Top<'a>,
        id: Val<'a>,
        now_ms: i64,
        sink: &mut impl FnMut(Heard<'a>),
    ) -> Option<()> {
        let status = top.status?.uint()?;
        if let Some(limits) = top.limits {
            count(limits, sink);
        }
        // a revoked session answers with a null id
        let id = id.text().unwrap_or(b"");
        let (letter, rest) = id.split_first().unwrap_or((&0, &[]));
        let order = num::parse_uint(rest)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n != 0)
            .map(OrderId);
        let asked = match (letter, order) {
            (b'n', Some(_)) => Asked::Place,
            (b'x', Some(_)) => Asked::Cancel,
            (b'q', Some(_)) => Asked::Status,
            _ => Asked::Other,
        };
        if status != 200 {
            self.refusal(top, *letter, asked, order, status, now_ms, sink);
            return Some(());
        }
        match (letter, asked) {
            (_, Asked::Place | Asked::Cancel | Asked::Status) => {
                self.order_reply(top.result?, order?, asked, sink)
            }
            (b'l', _) => {
                sink(Heard::LoggedOn);
                Some(())
            }
            (b's', _) => {
                let key = top.result?.get(b"listenKey")?.text()?;
                sink(Heard::ListenKey(key));
                Some(())
            }
            (b'p', _) => {
                for (_, p) in top.result?.items() {
                    let stamp = p.get(b"updateTime")?.int()?;
                    self.position(p, b"symbol", b"positionAmt", b"positionSide", stamp, sink)?;
                }
                Some(())
            }
            _ => None,
        }
    }

    /// A reply that is not a 200.
    #[allow(clippy::too_many_arguments)]
    fn refusal<'a>(
        &mut self,
        top: &Top<'a>,
        letter: u8,
        asked: Asked,
        order: Option<OrderId>,
        status: u64,
        now_ms: i64,
        sink: &mut impl FnMut(Heard<'a>),
    ) {
        let code = top.error.and_then(|e| e.get(b"code"));
        // too many requests needs no code
        let code = code
            .and_then(Val::code)
            .or_else(|| matches!(status, 418 | 429).then_some(-1003));
        let known = code.unwrap_or(0);
        if STOPS.contains(&known) {
            sink(Heard::Stop(known));
        }
        if HOLDS.contains(&known) {
            let until_ms = until(known, top, now_ms);
            sink(Heard::Hold {
                code: known,
                until_ms,
            });
        }
        let Some(order) = order.filter(|_| asked != Asked::Other) else {
            let what = match letter {
                b'l' => Setup::Logon,
                b's' => Setup::ListenKey,
                b'p' => Setup::Positions,
                _ => return,
            };
            sink(Heard::Failed { what, code: known });
            return;
        };
        let mut what = code.map_or(Verdict::AskIt, |c| verdict(c, asked, status));
        // an order already heard of is not unmade by a failure of its placing
        let heard = self.slot(order.0).is_some_and(|s| s.accepted);
        if asked == Asked::Place && heard && matches!(what, Verdict::Refused | Verdict::Rejected) {
            what = Verdict::AskIt;
        }
        let rejected = |code| Said::Rejected { code };
        match what {
            Verdict::AskIt => sink(Heard::Ask(order)),
            Verdict::Unknown => sink(answer(order, now_ms, Said::Unknown)),
            Verdict::Refused => self.die(order, now_ms, Said::Refused, sink),
            Verdict::Gone => sink(answer(order, now_ms, rejected(-2011))),
            // the order was not made: dead. A refused cancel says nothing of the order.
            Verdict::Rejected if asked == Asked::Place => {
                self.die(order, now_ms, rejected(known), sink);
            }
            Verdict::Rejected => sink(answer(order, now_ms, rejected(known))),
        }
    }

    fn order_reply<'a>(
        &mut self,
        result: Val<'a>,
        id: OrderId,
        asked: Asked,
        sink: &mut impl FnMut(Heard<'a>),
    ) -> Option<()> {
        let t = read_order(result)?;
        if !known(t.status) {
            return None;
        }
        let stamp = t.stamp?;
        if let Some(s) = self.slot(id.0) {
            s.exchange = t.exchange?;
        }
        match asked {
            Asked::Status => self.state(id, &t, sink)?,
            Asked::Place if over(t.status) && t.status != b"FILLED" => {
                self.gone(id, &t, stamp, sink)?;
            }
            // NEW, or a result that has already traded: the trades themselves come by the stream
            Asked::Place => self.accept(id, stamp, sink),
            Asked::Cancel if over(t.status) && t.status != b"FILLED" => {
                self.gone(id, &t, stamp, sink)?;
            }
            _ => {}
        }
        Some(())
    }

    /// `Said::State` from a question's reply or from the list of open orders.
    pub(crate) fn state<'a>(
        &mut self,
        id: OrderId,
        t: &OrderText,
        sink: &mut impl FnMut(Heard<'a>),
    ) -> Option<()> {
        if !known(t.status) {
            return None;
        }
        let filled = t.cum?;
        let left = t.qty?.checked_sub(filled).filter(|&l| l >= 0)?;
        let px = t.average?;
        let stamp = t.stamp?;
        let open = !over(t.status);
        let s = self.slot(id.0)?;
        // a question's answer may lag behind the death already told
        if s.dead && open {
            return Some(());
        }
        s.accepted = true;
        s.dead |= !open;
        if filled >= s.stated {
            s.stated = filled;
            s.stated_ms = stamp;
        }
        sink(answer(
            id,
            stamp,
            Said::State {
                filled,
                left,
                px,
                open,
            },
        ));
        Some(())
    }
}

/// One trade, from the stream or from the trade list.
pub(crate) struct Trade {
    pub(crate) trade: u64,
    pub(crate) px: Px,
    pub(crate) qty: Qty,
    /// The order's filled total after it: only the stream tells it.
    pub(crate) cum: Option<Qty>,
    pub(crate) maker: bool,
    pub(crate) stamp_ms: i64,
}

/// An order as a reply or the list of open orders writes it.
pub(crate) type OrderText<'a> = Told<'a>;

pub(crate) fn read_order(v: Val<'_>) -> Option<OrderText<'_>> {
    let mut t = Told::default();
    for (key, value) in v.fields() {
        match key {
            b"clientOrderId" => t.client = Some(value.text()?),
            b"symbol" => t.symbol = Some(value.text()?),
            b"orderId" => t.exchange = Some(value.uint()?),
            b"status" => t.status = value.text()?,
            b"timeInForce" => t.tif = value.text()?,
            b"origQty" => t.qty = Some(value.dec()?),
            b"executedQty" => t.cum = Some(value.dec()?),
            b"avgPrice" => t.average = Some(num::parse_dec_cut(value.text()?)?),
            b"updateTime" => t.stamp = Some(value.int()?),
            _ => {}
        }
    }
    Some(t)
}

impl<'a> OrderText<'a> {
    pub(crate) fn client(&self) -> Option<ClientId> {
        ClientId::read(self.client?)
    }

    pub(crate) fn coin(&self, coins: &Coins) -> Option<Coin> {
        coins.find(self.symbol?)
    }

    pub(crate) fn exchange(&self) -> Option<u64> {
        self.exchange
    }
}

impl Hearer {
    /// Events and lists that carry this text are order `id`'s from now on (see [`crate::Writer::adopt`]).
    pub fn adopt(&mut self, id: OrderId, client: ClientId) -> bool {
        self.adopted.add(id, client)
    }

    /// Our order behind an id's text.
    pub(crate) fn order_of(&self, client: ClientId) -> Option<OrderId> {
        self.adopted.order(self.start, client)
    }

    pub(crate) fn learn(&mut self, id: OrderId, exchange: u64) {
        if let Some(s) = self.slot(id.0) {
            s.exchange = exchange;
        }
    }
}

/// A status the bot can read.
fn known(status: &[u8]) -> bool {
    over(status) || matches!(status, b"NEW" | b"PARTIALLY_FILLED")
}

/// A message that could not be read. A reply about an order of ours still names it in its first bytes.
fn lost<'a>(doc: &[u8], sink: &mut impl FnMut(Heard<'a>)) {
    let id = doc.strip_prefix(b"{\"id\":\"").and_then(|rest| {
        let end = rest.iter().position(|&b| b == b'"')?;
        let (letter, digits) = rest.get(..end)?.split_first()?;
        matches!(letter, b'n' | b'x' | b'q').then(|| num::parse_uint(digits))?
    });
    if let Some(n) = id.and_then(|n| u32::try_from(n).ok()).filter(|&n| n != 0) {
        sink(Heard::Ask(OrderId(n)));
    }
    sink(Heard::Broken);
}

/// When entries may go again: the reply's `retryAfter`, else the end of the window that is full.
fn until(code: i32, top: &Top, now_ms: i64) -> i64 {
    let said = top
        .error
        .and_then(|e| e.get(b"data"))
        .and_then(|d| d.get(b"retryAfter"))
        .and_then(Val::int)
        .filter(|&t| t > now_ms);
    // ten seconds only when the counts show that the minute's window is not the full one
    let short = code == -1015 && top.limits.is_some_and(minute_has_room);
    said.unwrap_or_else(|| now_ms.saturating_add(if short { 10_000 } else { 60_000 }))
}

fn minute_has_room(limits: Val) -> bool {
    limits.items().any(|(_, row)| {
        let get = |key: &[u8]| row.get(key).and_then(Val::uint);
        row.get(b"interval").and_then(Val::text) == Some(b"MINUTE")
            && row.get(b"rateLimitType").and_then(Val::text) == Some(b"ORDERS")
            && matches!((get(b"count"), get(b"limit")), (Some(n), Some(max)) if n < max)
    })
}

fn answer<'a>(id: OrderId, stamp_ms: i64, said: Said) -> Heard<'a> {
    Heard::Answer(Answer { id, stamp_ms, said })
}

/// The `ORDERS` rows of a reply's `rateLimits`.
fn count<'a>(limits: Val<'a>, sink: &mut impl FnMut(Heard<'a>)) {
    let (mut ten_s, mut minute) = (None, None);
    for (_, row) in limits.items() {
        let (mut kind, mut interval, mut num, mut n) = (None, None, None, None);
        for (key, value) in row.fields() {
            match key {
                b"rateLimitType" => kind = value.text(),
                b"interval" => interval = value.text(),
                b"intervalNum" => num = value.uint(),
                b"count" => n = value.uint().and_then(|n| u32::try_from(n).ok()),
                _ => {}
            }
        }
        match (kind, interval, num) {
            (Some(b"ORDERS"), Some(b"SECOND"), Some(10)) => ten_s = n,
            (Some(b"ORDERS"), Some(b"MINUTE"), Some(1)) => minute = n,
            _ => {}
        }
    }
    if ten_s.is_some() || minute.is_some() {
        sink(Heard::Count { ten_s, minute });
    }
}
