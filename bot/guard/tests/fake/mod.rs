//! A made exchange: the order requests, the account's stream, the lists and the guard's calls, over made prices, with faults by
//! chance. It keeps its own count of orders and positions; the tests judge by that count alone.

#![allow(dead_code)]

use std::collections::VecDeque;

use crate::made_key;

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
    /// Own stops (the verifier's): out of 1 000 requests. The `POST`'s or `DELETE`'s answer never comes, carried out by a toss.
    pub own_lost: u64,
    /// `408`, `-1007`, carried out by a toss. `503` the same.
    pub own_408: u64,
    pub own_503: u64,
    pub own_429: u64,
    /// An `ALGO_UPDATE` is never said.
    pub word_lost: u64,
    /// A touched stop waits up to this long for its match, ms.
    pub queue_ms: u64,
}

/// A lot's own stop.
#[derive(Clone)]
pub struct Own {
    pub client: String,
    pub coin: usize,
    pub long: bool,
    pub trigger: Px,
    pub limit: Option<Px>,
    pub qty: Qty,
    /// Touched: when it reaches the matching engine.
    pub due: Option<i64>,
    /// No lot of the core's since.
    pub ghost: i64,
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
    own_lost: 0,
    own_408: 0,
    own_503: 0,
    own_429: 0,
    word_lost: 0,
    queue_ms: 0,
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
    /// Made by a resting stop that triggered.
    pub stop: bool,
}

/// A stop that rests on the exchange: a market close of the whole side once a print reaches the trigger.
#[derive(Clone)]
pub struct Algo {
    pub client: String,
    pub coin: usize,
    pub long: bool,
    pub trigger: Px,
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
    /// `session.logon` taken: its requests carry no key.
    logged: bool,
    silent_until: i64,
    /// Requests on their way in, replies on their way out: (due, text).
    inbound: VecDeque<(i64, String)>,
    outbound: VecDeque<(i64, String)>,
}

pub struct Exchange {
    /// Half of the book's spread: 0 = a post-only is judged by the last print.
    pub half: Px,
    pub names: Vec<String>,
    pub last: Vec<Px>,
    pub orders: Vec<Order>,
    pub algos: Vec<Algo>,
    /// The bot's own stops, with a quantity: (client id, coin). None of them triggers here. And how many were placed.
    pub owns: Vec<Own>,
    pub cash: i128,
    /// (filled, rejected with nothing held, expired over what was held, -2022 to the bot's own sales)
    pub own_tally: [u64; 4],
    /// The `POST`s and `DELETE`s of own stops.
    pub own_rest: [u64; 2],
    pub stuck: Vec<String>,
    pub owns_placed: u64,
    /// The rows of the account's commissions.
    pub income: String,
    /// Whether a stop's number once taken is refused for ever (-4116), and the numbers taken.
    pub spent: bool,
    pub had: Vec<String>,
    /// Stops placed, and stops that triggered with coins to close.
    /// The coins whose countdown runs: (the coin, when it runs out); how often one was set and ran out.
    pub countdowns: Vec<(usize, i64)>,
    pub countdowns_set: u64,
    pub counted_out: u64,
    pub stops_placed: u64,
    pub stops_hit: u64,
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
    /// place, cancel, status by the order connections.
    pub reqs: [u32; 3],
    /// The size a part fill is cut to: `STEP`, or the walk's own.
    pub step: Qty,
    /// Requests a fault has taken, and when.
    pub hit: Vec<i64>,
    /// `order.status` as it arrived: (the order's text, when).
    pub asked: Vec<(String, i64)>,
    /// The largest cost of the positions ever seen.
    pub most_cost: i128,
    /// Requests refused for their key, signature or stamp, by code.
    pub refused_keys: Vec<i32>,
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
            half: 0,
            names,
            last: vec![0; n],
            orders: Vec::new(),
            algos: Vec::new(),
            owns: Vec::new(),
            cash: 0,
            own_tally: [0; 4],
            own_rest: [0; 2],
            stuck: Vec::new(),
            owns_placed: 0,
            income: "[]".into(),
            spent: false,
            had: Vec::new(),
            countdowns: Vec::new(),
            countdowns_set: 0,
            counted_out: 0,
            stops_placed: 0,
            stops_hit: 0,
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
            reqs: [0; 3],
            step: STEP,
            hit: Vec::new(),
            asked: Vec::new(),
            most_cost: 0,
            refused_keys: Vec::new(),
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
        while let Some(i) = self.countdowns.iter().position(|c| c.1 <= now) {
            let (coin, _) = self.countdowns.swap_remove(i);
            self.counted_out += 1;
            self.cancel_coin(Some(coin));
            // the conditional ones go with it: seen on the exchange on 1 January 2027
            self.algos.retain(|a| a.coin != coin);
            self.drop_owns(|o| o.coin == coin && o.due.is_none());
        }
        while let Some(i) = self
            .owns
            .iter()
            .position(|o| o.due.is_some_and(|d| d <= now))
        {
            let o = self.owns.remove(i);
            self.own_match(o);
        }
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

    /// A fault of a request about an own stop: (the answer it gives, whether it is carried out). Status 0 = no answer comes.
    fn own_fault(&mut self) -> (Option<(u16, String)>, bool) {
        let f = self.faults;
        let toss = self.rng.below(2) == 0;
        if self.roll(f.own_lost) {
            return (Some((0, "{}".into())), toss);
        }
        if self.roll(f.own_408) {
            return (Some((408, r#"{"code":-1007}"#.into())), toss);
        }
        if self.roll(f.own_503) {
            return (Some((503, r#"{"code":-1000}"#.into())), toss);
        }
        if self.roll(f.own_429) {
            return (Some((429, r#"{"code":-1003}"#.into())), false);
        }
        (None, true)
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
        for (n, m) in ["order.place", "order.cancel", "order.status"]
            .iter()
            .enumerate()
        {
            self.reqs[n] += u32::from(method == *m);
        }
        if std::env::var_os("DBG").is_some() {
            eprintln!(
                "REQ {} conn {conn} {method} {id} {request}",
                self.now - 1_800_000_000_000
            );
        }
        if let Err(code) = made_key::check_ws(&v, self.now, self.conns[conn].logged) {
            self.refused_keys.push(code);
            return self.error(conn, &id, 401, code);
        }
        match method.as_str() {
            "session.logon" => {
                self.conns[conn].logged = true;
                return self.reply(conn, &id, 200, "{}");
            }
            "v2/account.balance" => return self.reply(conn, &id, 200, "[]"),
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
                    self.own_tally[3] += 1;
                    return self.error(conn, id, 400, -2022);
                }
                let last = self.last[coin];
                // a post-only meets the other side of the book, `half` from the last print
                let half = if gtx { self.half } else { 0 };
                let marketable = market
                    || (if buy {
                        px >= last + half
                    } else {
                        px <= last - half
                    });
                if gtx && marketable {
                    return self.error(conn, id, 400, -5022);
                }
                let at = self.orders.len();
                self.take_over(Order {
                    stop: false,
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
            r#"{{"e":"ORDER_TRADE_UPDATE","E":{now},"T":{now},"o":{{"s":"{}","c":"{}","S":"{}","f":"{}","q":"{}","x":"{exec}","X":"{}","i":{},"l":"{}","z":"{}","L":"{}","T":{now},"t":{trade},"m":{},"ps":"{}"{}}}}}"#,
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
            if o.stop {
                r#","ot":"STOP_MARKET","cp":true"#
            } else {
                ""
            },
        );
        if let Some(s) = self.stream.as_mut() {
            s.push_back((due, text));
        }
    }

    /// The stops a print reaches: the whole side is closed at the print's price, and the stop is gone.
    fn trigger(&mut self, coin: usize, px: Px) {
        let hit = |a: &Algo| {
            a.coin == coin
                && if a.long {
                    px <= a.trigger
                } else {
                    px >= a.trigger
                }
        };
        let (now, queue) = (self.now, self.faults.queue_ms);
        for i in 0..self.owns.len() {
            let o = &self.owns[i];
            let touched = if o.long {
                px <= o.trigger
            } else {
                px >= o.trigger
            };
            if o.coin == coin && o.due.is_none() && touched {
                let wait = if queue > 0 {
                    self.rng.below(queue) as i64
                } else {
                    0
                };
                self.owns[i].due = Some(now + 1 + wait);
            }
        }
        while let Some(i) = self.algos.iter().position(hit) {
            let a = self.algos.remove(i);
            let qty = self.positions[coin][usize::from(!a.long)].qty;
            if qty == 0 {
                continue;
            }
            self.stops_hit += 1;
            let at = self.orders.len();
            self.take_over(Order {
                stop: true,
                number: at as u64 + 1,
                client: a.client,
                coin,
                long: a.long,
                buy: !a.long,
                market: true,
                gtx: false,
                px: 0,
                qty,
                filled: 0,
                cost: 0,
                status: "NEW",
            });
            self.fill(at, qty, px);
        }
    }

    fn cancel_coin(&mut self, coin: Option<usize>) {
        for at in self.live.clone() {
            if Some(self.orders[at].coin) == coin && self.orders[at].open() {
                self.orders[at].status = "CANCELED";
                self.event(at, "CANCELED", 0, 0);
            }
        }
    }

    /// A touched own stop in the matching engine: with nothing held it is refused, else it sells what is there.
    fn own_match(&mut self, o: Own) {
        let held = self.positions[o.coin][usize::from(!o.long)].qty;
        if held == 0 {
            self.own_tally[1] += 1;
            self.algo_event(&o.client, o.coin, "REJECTED", 5);
            return;
        }
        let last = self.last[o.coin];
        let at = self.orders.len();
        self.take_over(Order {
            stop: false,
            number: at as u64 + 1,
            client: o.client.clone(),
            coin: o.coin,
            long: o.long,
            buy: !o.long,
            market: o.limit.is_none(),
            gtx: false,
            px: o.limit.unwrap_or(0),
            qty: o.qty,
            filled: 0,
            cost: 0,
            status: "NEW",
        });
        self.event(at, "NEW", 0, 0);
        let crosses = o
            .limit
            .is_none_or(|l| if o.long { last >= l } else { last <= l });
        if crosses {
            self.fill(at, o.qty, last);
            if self.orders[at].filled > 0 {
                self.own_tally[0] += 1;
            }
            if self.orders[at].filled < o.qty {
                self.own_tally[2] += 1;
                if o.limit.is_some() && self.orders[at].open() {
                    // over what is held: nothing of it can rest
                    self.orders[at].status = "EXPIRED";
                    self.event(at, "EXPIRED", 0, 0);
                }
            }
        }
        self.algo_event(&o.client, o.coin, "TRIGGERED", 5);
    }

    /// `ALGO_UPDATE` of one of the bot's own stops, `late` ms behind the other news.
    fn algo_event(&mut self, client: &str, coin: usize, state: &str, late: i64) {
        let (now, mut due) = (self.now, self.now + self.road + late);
        if self.roll(self.faults.word_lost) {
            return;
        }
        // one stream: nothing overtakes
        if let Some(s) = self.stream.as_ref().and_then(|s| s.back()) {
            due = due.max(s.0);
        }
        let text = format!(
            r#"{{"e":"ALGO_UPDATE","E":{now},"T":{now},"o":{{"s":"{}","caid":"{client}","X":"{state}","ai":"","rm":""}}}}"#,
            self.names[coin]
        );
        if let Some(s) = self.stream.as_mut() {
            s.push_back((due, text));
        }
    }

    fn drop_owns(&mut self, which: impl Fn(&Own) -> bool) {
        while let Some(i) = self.owns.iter().position(&which) {
            let o = self.owns.remove(i);
            self.algo_event(&o.client, o.coin, "CANCELED", 5);
        }
    }

    pub fn list_algos(&self) -> String {
        let rows: Vec<String> = self
            .algos
            .iter()
            .map(|a| {
                format!(
                    r#"{{"symbol":"{}","clientAlgoId":"{}","positionSide":"{}","orderType":"STOP_MARKET","closePosition":true,"triggerPrice":"{}.{:08}"}}"#,
                    self.names[a.coin],
                    a.client,
                    if a.long { "LONG" } else { "SHORT" },
                    a.trigger / E8,
                    a.trigger % E8
                )
            })
            .chain(self.owns.iter().filter(|o| o.due.is_none()).map(|o| {
                format!(
                    r#"{{"symbol":"{}","clientAlgoId":"{}","positionSide":"{}","orderType":"STOP_MARKET","closePosition":false,"triggerPrice":"{}","quantity":"{}"}}"#,
                    self.names[o.coin],
                    o.client,
                    if o.long { "LONG" } else { "SHORT" },
                    dec(o.trigger),
                    dec(o.qty)
                )
            }))
            .collect();
        format!("[{}]", rows.join(","))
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
            let usd = i128::from(px) * i128::from(qty) / i128::from(E8);
            self.cash += if buy { -usd } else { usd };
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
        self.trigger(coin, px);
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
            let qty = if part {
                left / 2 / self.step * self.step
            } else {
                left
            };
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
        // the exchange's time alone is asked unsigned
        if !path.starts_with("/fapi/v1/time") {
            if let Err(code) = made_key::check_rest(path, self.now) {
                self.refused_keys.push(code);
                return (401, format!(r#"{{"code":{code},"msg":"made"}}"#));
            }
        }
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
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
            ("GET", "/fapi/v1/income") => (200, self.income.clone()),
            ("GET", "/fapi/v1/openAlgoOrders") => (200, self.list_algos()),
            ("POST", "/fapi/v1/algoOrder") => {
                let coin = self.coin(&param("symbol")).expect("a symbol");
                let long = param("positionSide") == "LONG";
                if param("closePosition").is_empty() {
                    assert!(matches!(&*param("type"), "STOP_MARKET" | "STOP"));
                    assert_ne!(param("quantity"), "");
                    let client = param("clientAlgoId");
                    self.own_rest[0] += 1;
                    assert_eq!(param("side"), if long { "SELL" } else { "BUY" });
                    let num = |k: &str| parse_dec_cut(param(k).as_bytes());
                    let trigger = num("triggerPrice").expect("a price");
                    let limit = num("price");
                    assert_eq!(limit.is_some(), param("type") == "STOP");
                    let qty = num("quantity").expect("a quantity");
                    let (answer, done) = self.own_fault();
                    if !done {
                        return answer.expect("an answer");
                    }
                    if self.owns.iter().any(|o| o.client == client) {
                        return (400, r#"{"code":-4116}"#.into());
                    }
                    let last = self.last[coin];
                    if last > 0
                        && if long {
                            last <= trigger
                        } else {
                            last >= trigger
                        }
                    {
                        return answer.unwrap_or((400, r#"{"code":-2021}"#.into()));
                    }
                    self.owns.push(Own {
                        client: client.clone(),
                        coin,
                        long,
                        trigger,
                        limit,
                        qty,
                        due: None,
                        ghost: 0,
                    });
                    self.owns_placed += 1;
                    self.algo_event(&client, coin, "NEW", 5);
                    return answer.unwrap_or((200, "{}".into()));
                }
                assert_eq!(param("closePosition"), "true");
                assert_eq!(param("type"), "STOP_MARKET");
                assert_eq!(param("side"), if long { "SELL" } else { "BUY" });
                assert_eq!(param("quantity"), "", "closePosition takes none");
                let client = param("clientAlgoId");
                let trigger = parse_dec_cut(param("triggerPrice").as_bytes()).expect("a price");
                if self.algos.iter().any(|a| a.client == client)
                    || self.spent && self.had.contains(&client)
                {
                    return (400, r#"{"code":-4116}"#.into());
                }
                if self.algos.iter().any(|a| a.coin == coin && a.long == long) {
                    return (400, r#"{"code":-4130}"#.into());
                }
                let last = self.last[coin];
                if last > 0
                    && if long {
                        last <= trigger
                    } else {
                        last >= trigger
                    }
                {
                    return (400, r#"{"code":-2021}"#.into());
                }
                self.stops_placed += 1;
                self.had.push(client.clone());
                self.algos.push(Algo {
                    client,
                    coin,
                    long,
                    trigger,
                });
                (200, "{}".into())
            }
            ("DELETE", "/fapi/v1/algoOrder") => {
                let client = param("clientAlgoId");
                if client.starts_with('r') {
                    self.own_rest[1] += 1;
                    let (answer, done) = self.own_fault();
                    if !done {
                        return answer.expect("an answer");
                    }
                    if self
                        .owns
                        .iter()
                        .any(|o| o.client == client && o.due.is_none())
                    {
                        self.drop_owns(|o| o.client == client && o.due.is_none());
                        return answer.unwrap_or((200, "{}".into()));
                    }
                    return answer.unwrap_or((400, r#"{"code":-2011}"#.into()));
                }
                let before = self.algos.len();
                self.algos.retain(|a| a.client != client);
                if self.algos.len() == before {
                    return (400, r#"{"code":-2011}"#.into());
                }
                (200, "{}".into())
            }
            ("DELETE", "/fapi/v1/algoOpenOrders") => {
                let coin = self.coin(&param("symbol"));
                self.algos.retain(|a| Some(a.coin) != coin);
                self.drop_owns(|o| Some(o.coin) == coin && o.due.is_none());
                (200, "{}".into())
            }
            ("DELETE", "/fapi/v1/allOpenOrders") => {
                self.cancel_coin(self.coin(&param("symbol")));
                (200, "{}".into())
            }
            ("GET", "/fapi/v1/symbolConfig") => {
                let row = |n: &String| {
                    format!(r#"{{"symbol":"{n}","marginType":"CROSSED","leverage":10}}"#)
                };
                let rows: Vec<String> = self.names.iter().map(row).collect();
                (200, format!("[{}]", rows.join(",")))
            }
            ("POST", "/fapi/v1/countdownCancelAll") => {
                let coin = self.coin(&param("symbol")).expect("a symbol");
                let ms: i64 = param("countdownTime").parse().expect("ms");
                self.countdowns.retain(|c| c.0 != coin);
                if ms > 0 {
                    self.countdowns_set += 1;
                    self.countdowns.push((coin, self.now + ms));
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
                    stop: false,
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
