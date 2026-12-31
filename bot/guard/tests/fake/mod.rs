//! A made exchange: the order requests, the account's stream, the lists and the guard's calls, over made prices, with faults by
//! chance. It keeps its own count of orders and positions; the tests judge by that count alone.

#![allow(dead_code)]

use std::collections::VecDeque;

use alpha_bot::types::{Px, Qty, E8};
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::num::parse_dec_cut;

/// Each way, ms, unless a test says otherwise.
const ROAD: i64 = 4;
pub const STEP: Qty = E8 / 10;

pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Out of 1 000 requests.
#[derive(Clone, Copy, Default)]
pub struct Faults {
    pub lose_request: u64,
    pub lose_reply: u64,
    pub refuse: u64,
    /// 503 «unknown»: carried out or not by a coin's toss.
    pub unknown: u64,
    pub too_many: u64,
    /// The connection is cut, the request carried out or not by a toss.
    pub cut: u64,
    /// The connection says nothing more for 6 s.
    pub silent: u64,
    /// The stream is cut, out of 1 000 000 ms.
    pub stream_cut: u64,
    /// A resting order fills in part.
    pub parts: bool,
    /// A post-only order fills at a print of its coin that does not go through it (the queue ahead was taken).
    pub chance_fill: u64,
}

pub const HARD: Faults = Faults {
    lose_request: 15,
    lose_reply: 15,
    refuse: 15,
    unknown: 10,
    too_many: 5,
    cut: 5,
    silent: 2,
    stream_cut: 30,
    parts: true,
    chance_fill: 150,
};

#[derive(Clone)]
pub struct Order {
    pub number: u64,
    pub client: String,
    pub coin: usize,
    pub long: bool,
    pub buy: bool,
    pub market: bool,
    pub gtx: bool,
    pub px: Px,
    pub qty: Qty,
    pub filled: Qty,
    pub cost: i128,
    pub status: &'static str,
}

impl Order {
    pub fn open(&self) -> bool {
        matches!(self.status, "NEW" | "PARTIALLY_FILLED")
    }
}

#[derive(Clone, Copy, Default)]
pub struct Position {
    pub qty: Qty,
    pub cost: i128,
}

struct Trade {
    id: u64,
    order: u64,
    coin: usize,
    px: Px,
    qty: Qty,
    ms: i64,
}

/// One connection of the order road.
#[derive(Default)]
pub struct Conn {
    pub cut: bool,
    silent_until: i64,
    /// Requests on their way in, replies on their way out: (due, text).
    inbound: VecDeque<(i64, String)>,
    outbound: VecDeque<(i64, String)>,
}

pub struct Exchange {
    pub names: Vec<String>,
    pub last: Vec<Px>,
    pub orders: Vec<Order>,
    pub positions: Vec<[Position; 2]>,
    trades: Vec<Trade>,
    /// Numbers of the orders that may be open: the rest are not looked at again.
    live: Vec<usize>,
    pub conns: Vec<Conn>,
    /// The account's stream: (due, text); `None` = no stream.
    pub stream: Option<VecDeque<(i64, String)>>,
    pub now: i64,
    pub rng: Rng,
    pub faults: Faults,
    /// Each way, ms.
    pub road: i64,
    /// Placings asked by the bot, and by the guard.
    pub placed: u64,
    pub guard_orders: u64,
    pub cuts: u64,
    /// Requests a fault has taken, and when.
    pub hit: Vec<i64>,
    /// `order.status` as it arrived: (the order's text, when).
    pub asked: Vec<(String, i64)>,
    /// The largest cost of the positions ever seen.
    pub most_cost: i128,
}

fn dec(v: i64) -> String {
    format!("{}.{:08}", v / E8, v % E8)
}

fn text(v: Option<Val>) -> String {
    let v = v.and_then(Val::text).unwrap_or(b"");
    String::from_utf8_lossy(v).into_owned()
}

impl Exchange {
    pub fn new(names: Vec<String>, seed: u64) -> Exchange {
        let n = names.len();
        Exchange {
            names,
            last: vec![0; n],
            orders: Vec::new(),
            positions: vec![[Position::default(); 2]; n],
            trades: Vec::new(),
            live: Vec::new(),
            conns: Vec::new(),
            stream: None,
            now: 0,
            rng: Rng(seed),
            faults: Faults::default(),
            road: ROAD,
            placed: 0,
            guard_orders: 0,
            cuts: 0,
            hit: Vec::new(),
            asked: Vec::new(),
            most_cost: 0,
        }
    }

    fn coin(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }

    pub fn connect(&mut self) -> usize {
        self.conns.push(Conn::default());
        self.conns.len() - 1
    }

    pub fn open_stream(&mut self) {
        self.stream = Some(VecDeque::new());
    }

    /// An order as an earlier run left it.
    pub fn take_over(&mut self, o: Order) {
        self.live.push(self.orders.len());
        self.orders.push(o);
    }

    pub fn open_orders(&self) -> usize {
        self.live.iter().filter(|&&i| self.orders[i].open()).count()
    }

    pub fn flat(&self) -> bool {
        self.positions
            .iter()
            .all(|p| p[0].qty == 0 && p[1].qty == 0)
            && self.open_orders() == 0
    }

    /// A request arrives on a connection `road` ms from now.
    pub fn send(&mut self, conn: usize, request: &str) {
        let due = self.now + self.road;
        if let Some(c) = self.conns.get_mut(conn) {
            c.inbound.push_back((due, request.to_string()));
        }
    }

    /// What has come to the bot on this connection; `None` = it is cut.
    pub fn receive(&mut self, conn: usize) -> Option<Vec<String>> {
        let now = self.now;
        let c = self.conns.get_mut(conn)?;
        if c.cut {
            return None;
        }
        let mut out = Vec::new();
        while c.outbound.front().is_some_and(|m| m.0 <= now) {
            out.extend(c.outbound.pop_front().map(|m| m.1));
        }
        Some(out)
    }

    /// The stream's messages; `None` = cut.
    pub fn events(&mut self) -> Option<Vec<String>> {
        let now = self.now;
        let s = self.stream.as_mut()?;
        let mut out = Vec::new();
        while s.front().is_some_and(|m| m.0 <= now) {
            out.extend(s.pop_front().map(|m| m.1));
        }
        Some(out)
    }

    /// A ping: answered unless the connection is silent.
    pub fn ping(&mut self, conn: usize) {
        let due = self.now + 2 * self.road;
        if let Some(c) = self.conns.get_mut(conn) {
            if due > c.silent_until {
                c.outbound.push_back((due, "{\"e\":\"pong\"}".into()));
            }
        }
    }

    /// The clock moves to `now`: the requests that have arrived are carried out.
    pub fn advance(&mut self, now: i64) {
        self.now = now;
        if self.faults.stream_cut > 0 && self.rng.below(1_000_000) < self.faults.stream_cut {
            self.stream = None;
        }
        for i in 0..self.conns.len() {
            while self.conns[i].inbound.front().is_some_and(|m| m.0 <= now) {
                let Some((_, request)) = self.conns[i].inbound.pop_front() else {
                    break;
                };
                if !self.conns[i].cut {
                    self.request(i, &request);
                }
            }
        }
    }

    fn reply(&mut self, conn: usize, id: &str, status: u32, body: &str) {
        let due = self.now + self.road;
        let c = &mut self.conns[conn];
        if due < c.silent_until {
            return;
        }
        let text = if status == 200 {
            format!(r#"{{"id":"{id}","status":200,"result":{body},"rateLimits":[]}}"#)
        } else {
            format!(r#"{{"id":"{id}","status":{status},"error":{{{body}}},"rateLimits":[]}}"#)
        };
        c.outbound.push_back((due, text));
    }

    fn error(&mut self, conn: usize, id: &str, status: u32, code: i32) {
        self.reply(conn, id, status, &format!(r#""code":{code},"msg":"made""#));
    }

    fn roll(&mut self, chance: u64) -> bool {
        chance > 0 && self.rng.below(1_000) < chance
    }

    /// Carried out, the reply lost.
    fn unheard(&mut self, conn: usize, id: &str, method: &str, params: Val) {
        let until = std::mem::replace(&mut self.conns[conn].silent_until, i64::MAX);
        self.carry(conn, id, method, params);
        self.conns[conn].silent_until = until;
    }

    fn request(&mut self, conn: usize, request: &str) {
        let v = json::parse(request.as_bytes()).expect("a request that is JSON");
        let id = text(v.get(b"id"));
        let method = text(v.get(b"method"));
        let params = v.get(b"params").expect("params");
        match method.as_str() {
            "session.logon" => return self.reply(conn, &id, 200, "{}"),
            "userDataStream.start" => {
                return self.reply(conn, &id, 200, r#"{"listenKey":"made"}"#);
            }
            "v2/account.position" => {
                let rows = self.list_positions();
                return self.reply(conn, &id, 200, &rows);
            }
            _ => {}
        }
        let f = self.faults;
        if self.roll(f.cut) {
            self.cuts += 1;
            self.hit.push(self.now);
            if self.rng.below(2) == 0 {
                self.carry(conn, &id, &method, params);
            }
            self.conns[conn].cut = true;
            return;
        }
        if self.roll(f.silent) {
            self.conns[conn].silent_until = self.now + 6_000;
            self.hit.push(self.now);
        }
        if self.roll(f.lose_request) {
            self.hit.push(self.now);
            return;
        }
        if self.roll(f.lose_reply) {
            return self.unheard(conn, &id, &method, params);
        }
        if self.roll(f.unknown) {
            if self.rng.below(2) == 0 {
                self.unheard(conn, &id, &method, params);
            }
            return self.error(conn, &id, 503, -1007);
        }
        if self.roll(f.too_many) {
            return self.error(conn, &id, 429, -1015);
        }
        if self.roll(f.refuse) {
            return self.error(conn, &id, 400, -2010);
        }
        self.carry(conn, &id, &method, params);
    }

    fn carry(&mut self, conn: usize, id: &str, method: &str, params: Val) {
        let get = |k: &str| params.get(k.as_bytes());
        match method {
            "order.place" => {
                self.placed += 1;
                let client = text(get("newClientOrderId"));
                let Some(coin) = self.coin(&text(get("symbol"))) else {
                    return self.error(conn, id, 400, -1121);
                };
                let number = |k: &str| {
                    get(k)
                        .and_then(Val::text)
                        .and_then(parse_dec_cut)
                        .unwrap_or(0)
                };
                let (qty, px) = (number("quantity"), number("price"));
                if self
                    .live
                    .iter()
                    .any(|&i| self.orders[i].open() && self.orders[i].client == client)
                {
                    return self.error(conn, id, 400, -4116);
                }
                let long = text(get("positionSide")) == "LONG";
                let buy = text(get("side")) == "BUY";
                let market = text(get("type")) == "MARKET";
                let gtx = text(get("timeInForce")) == "GTX";
                let held = self.positions[coin][usize::from(!long)].qty;
                // hedge mode: a close larger than the position is refused
                if long != buy && qty > held {
                    return self.error(conn, id, 400, -2022);
                }
                let last = self.last[coin];
                let marketable = market || (if buy { px >= last } else { px <= last });
                if gtx && marketable {
                    return self.error(conn, id, 400, -5022);
                }
                let at = self.orders.len();
                self.take_over(Order {
                    number: at as u64 + 1,
                    client,
                    coin,
                    long,
                    buy,
                    market,
                    gtx,
                    px,
                    qty,
                    filled: 0,
                    cost: 0,
                    status: "NEW",
                });
                let body = self.row(at);
                self.reply(conn, id, 200, &body);
                self.event(at, "NEW", 0, 0);
                if marketable {
                    self.fill(at, qty, last);
                }
            }
            "order.cancel" | "order.status" => {
                let client = text(get("origClientOrderId"));
                if method == "order.status" {
                    self.asked.push((client.clone(), self.now));
                }
                let at = self.orders.iter().rposition(|o| o.client == client);
                if method == "order.status" {
                    return match at {
                        Some(at) => {
                            let body = self.row(at);
                            self.reply(conn, id, 200, &body);
                        }
                        None => self.error(conn, id, 400, -2013),
                    };
                }
                match at.filter(|&at| self.orders[at].open()) {
                    Some(at) => {
                        self.orders[at].status = "CANCELED";
                        let body = self.row(at);
                        self.reply(conn, id, 200, &body);
                        self.event(at, "CANCELED", 0, 0);
                    }
                    None => self.error(conn, id, 400, -2011),
                }
            }
            other => panic!("a method the bot should not ask: {other}"),
        }
    }

    fn average(o: &Order) -> Px {
        if o.filled == 0 {
            0
        } else {
            (o.cost / i128::from(o.filled)) as Px
        }
    }

    /// One order as a reply and the list of open orders write it.
    fn row(&self, at: usize) -> String {
        let o = &self.orders[at];
        format!(
            r#"{{"orderId":{},"symbol":"{}","status":"{}","clientOrderId":"{}","price":"{}","avgPrice":"{}","origQty":"{}","executedQty":"{}","timeInForce":"{}","updateTime":{}}}"#,
            o.number,
            self.names[o.coin],
            o.status,
            o.client,
            dec(o.px),
            dec(Self::average(o)),
            dec(o.qty),
            dec(o.filled),
            if o.gtx { "GTX" } else { "GTC" },
            self.now
        )
    }

    fn event(&mut self, at: usize, exec: &str, last: Qty, last_px: Px) {
        let trade = self.trades.last().map_or(0, |t| t.id);
        let now = self.now;
        let due = now + self.road;
        let o = &self.orders[at];
        let text = format!(
            r#"{{"e":"ORDER_TRADE_UPDATE","E":{now},"T":{now},"o":{{"s":"{}","c":"{}","S":"{}","f":"{}","q":"{}","x":"{exec}","X":"{}","i":{},"l":"{}","z":"{}","L":"{}","T":{now},"t":{trade},"m":{},"ps":"{}"}}}}"#,
            self.names[o.coin],
            o.client,
            if o.buy { "BUY" } else { "SELL" },
            if o.gtx { "GTX" } else { "GTC" },
            dec(o.qty),
            o.status,
            o.number,
            dec(last),
            dec(o.filled),
            dec(last_px),
            !o.market,
            if o.long { "LONG" } else { "SHORT" },
        );
        if let Some(s) = self.stream.as_mut() {
            s.push_back((due, text));
        }
    }

    /// The stream's word of one side's position, after a fill.
    fn account_event(&mut self, coin: usize, long: bool) {
        let now = self.now;
        let due = now + self.road;
        let qty = self.positions[coin][usize::from(!long)].qty;
        let text = format!(
            r#"{{"e":"ACCOUNT_UPDATE","E":{now},"T":{now},"a":{{"m":"ORDER","B":[],"P":[{{"s":"{}","pa":"{}{}","ep":"0","ps":"{}"}}]}}}}"#,
            self.names[coin],
            if long || qty == 0 { "" } else { "-" },
            dec(qty),
            if long { "LONG" } else { "SHORT" },
        );
        if let Some(s) = self.stream.as_mut() {
            s.push_back((due, text));
        }
    }

    fn fill(&mut self, at: usize, qty: Qty, px: Px) {
        let o = &self.orders[at];
        let (coin, long, buy) = (o.coin, o.long, o.buy);
        let mut qty = qty.min(o.qty - o.filled);
        let held = self.positions[coin][usize::from(!long)].qty;
        // a close never takes more than is held
        if long != buy {
            qty = qty.min(held);
        }
        if qty > 0 {
            let o = &mut self.orders[at];
            o.filled += qty;
            o.cost += i128::from(px) * i128::from(qty);
            o.status = if o.filled == o.qty {
                "FILLED"
            } else {
                "PARTIALLY_FILLED"
            };
            let p = &mut self.positions[coin][usize::from(!long)];
            if long == buy {
                p.qty += qty;
                p.cost += i128::from(px) * i128::from(qty) / i128::from(E8);
            } else {
                p.cost -= p.cost * i128::from(qty) / i128::from(p.qty);
                p.qty -= qty;
            }
            let id = self.trades.last().map_or(0, |t| t.id) + 1;
            self.trades.push(Trade {
                id,
                order: at as u64 + 1,
                coin,
                px,
                qty,
                ms: self.now,
            });
            self.event(at, "TRADE", qty, px);
            self.account_event(coin, long);
            let cost: i128 = self.positions.iter().flatten().map(|p| p.cost).sum();
            self.most_cost = self.most_cost.max(cost);
        }
        let o = &mut self.orders[at];
        if o.market && o.open() {
            o.status = "EXPIRED";
            self.event(at, "EXPIRED", 0, 0);
        }
    }

    /// A print: resting orders that it goes through fill.
    pub fn print(&mut self, coin: usize, px: Px) {
        self.last[coin] = px;
        let mut k = 0;
        while k < self.live.len() {
            let at = self.live[k];
            let o = &self.orders[at];
            if !o.open() {
                self.live.swap_remove(k);
                continue;
            }
            k += 1;
            if o.coin != coin {
                continue;
            }
            let through = if o.buy { px < o.px } else { px > o.px };
            let (left, limit, gtx) = (o.qty - o.filled, o.px, o.gtx);
            if !(through || gtx && self.roll(self.faults.chance_fill)) {
                continue;
            }
            let part = self.faults.parts && self.rng.below(3) == 0;
            let qty = if part { left / 2 / STEP * STEP } else { left };
            self.fill(at, qty, limit);
        }
    }

    pub fn list_open(&self) -> String {
        let rows: Vec<String> = self
            .live
            .iter()
            .filter(|&&i| self.orders[i].open())
            .map(|&i| self.row(i))
            .collect();
        format!("[{}]", rows.join(","))
    }

    pub fn list_trades(&self, coin: &str) -> String {
        let coin = self.coin(coin);
        let mut rows: Vec<String> = self
            .trades
            .iter()
            .rev()
            .filter(|t| Some(t.coin) == coin)
            .take(20)
            .map(|t| {
                format!(
                    r#"{{"id":{},"orderId":{},"price":"{}","qty":"{}","symbol":"{}","maker":true,"time":{}}}"#,
                    t.id,
                    t.order,
                    dec(t.px),
                    dec(t.qty),
                    self.names[t.coin],
                    t.ms
                )
            })
            .collect();
        rows.reverse();
        format!("[{}]", rows.join(","))
    }

    pub fn list_positions(&self) -> String {
        let mut rows = Vec::new();
        for (coin, sides) in self.positions.iter().enumerate() {
            for (k, p) in sides.iter().enumerate() {
                if p.qty == 0 {
                    continue;
                }
                let entry = (p.cost * i128::from(E8) / i128::from(p.qty)) as i64;
                let sign = if k == 1 { "-" } else { "" };
                rows.push(format!(
                    r#"{{"symbol":"{}","positionSide":"{}","positionAmt":"{sign}{}","entryPrice":"{}","updateTime":{}}}"#,
                    self.names[coin],
                    if k == 0 { "LONG" } else { "SHORT" },
                    dec(p.qty),
                    dec(entry),
                    self.now
                ));
            }
        }
        format!("[{}]", rows.join(","))
    }

    /// The HTTPS road: `method`, path with query.
    pub fn rest(&mut self, method: &str, path: &str) -> (u16, String) {
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        assert!(query.contains("&signature="), "an unsigned call: {path}");
        let param = |name: &str| {
            query
                .split('&')
                .find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
                .unwrap_or("")
                .to_string()
        };
        match (method, path) {
            ("GET", "/fapi/v1/openOrders") => (200, self.list_open()),
            ("GET", "/fapi/v1/userTrades") => (200, self.list_trades(&param("symbol"))),
            ("GET", "/fapi/v3/positionRisk") => (200, self.list_positions()),
            ("GET", "/fapi/v1/income") => (200, "[]".into()),
            ("DELETE", "/fapi/v1/allOpenOrders") => {
                let coin = self.coin(&param("symbol"));
                for at in self.live.clone() {
                    if Some(self.orders[at].coin) == coin && self.orders[at].open() {
                        self.orders[at].status = "CANCELED";
                        self.event(at, "CANCELED", 0, 0);
                    }
                }
                (200, "{}".into())
            }
            ("POST", "/fapi/v1/order") => {
                self.guard_orders += 1;
                let coin = self.coin(&param("symbol")).expect("a symbol");
                let long = param("positionSide") == "LONG";
                let buy = param("side") == "BUY";
                assert_ne!(long, buy, "the guard never opens");
                let qty = parse_dec_cut(param("quantity").as_bytes()).expect("a quantity");
                if qty > self.positions[coin][usize::from(!long)].qty {
                    return (400, r#"{"code":-2022}"#.into());
                }
                let at = self.orders.len();
                self.take_over(Order {
                    number: at as u64 + 1,
                    client: param("newClientOrderId"),
                    coin,
                    long,
                    buy,
                    market: true,
                    gtx: false,
                    px: 0,
                    qty,
                    filled: 0,
                    cost: 0,
                    status: "NEW",
                });
                let last = self.last[coin];
                self.fill(at, qty, last);
                (200, "{}".into())
            }
            other => panic!("a call that should not be made: {other:?}"),
        }
    }
}
