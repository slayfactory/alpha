//! TK-1129: the verifier's faulted runs on the hands under load (a part of `tapes.rs`, on its made exchange): many lots, worlds of
//! faults, and what the hands sent. Two of them are asserts; the rest print tables and are run by hand:
//! `V_FULL=1 cargo test --release -p alpha-bot-hands --test tapes -- h1_ --include-ignored --nocapture`.

use super::*;

/// The whole matrix, by hand; without it the asserts' own cases.
fn full() -> bool {
    std::env::var_os("V_FULL").is_some()
}
/// `V_OWN`: every world arms the lots' own stops; `V_OUT=<bps>`: they stand that far beyond the level.
fn own_everywhere() -> bool {
    std::env::var_os("V_OWN").is_some()
}
fn stood_bps() -> u32 {
    std::env::var("V_OUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

struct VRng(u64);
impl VRng {
    fn below(&mut self, n: u64) -> i64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16) % n.max(1)) as i64
    }
    fn pct(&mut self, p: u64) -> bool {
        p > 0 && self.below(100) < p as i64
    }
}
/// The faults of a run; the times are ms from the exit.
#[derive(Clone, Copy, Debug, Default)]
struct VF {
    name: &'static str,
    /// -1008 to this share of requests in this stretch; `bare` = «Service Unavailable» with no code.
    over: (i64, i64, u64),
    bare: bool,
    /// The refused cancels only.
    cancels: bool,
    /// -1008 and yet carried out (against the documentation).
    lies: bool,
    /// «Unknown error», half of them carried out.
    unknown: u64,
    lost: u64,
    ev_lost: u64,
    /// The stream's road, up to this.
    late: u64,
    /// Both order connections gone at, for.
    cut: Option<(i64, i64)>,
    /// The REST close: 0 done and answered, 1 no word and not done, 2 no word and done, 3 refused 429, 4 any of them.
    rest: u8,
    rest_ms: i64,
    own: bool,
    /// Something else closes the coins at this ms (the spare stop, a hand).
    outer: Option<i64>,
    /// Market sales fill in part.
    part: u64,
    stop: bool,
    /// One connection answers -1008 to everything, the other is well.
    sick: bool,
    dummies: bool,
    /// `own_stop_out`, bps.
    stood: u32,
}
#[derive(Clone, Debug)]
struct VO {
    id: String,
    n: u32,
    coin: usize,
    kind: char,
    qty: i64,
    done: i64,
    live: bool,
    lot: usize,
    born: i64,
    ended: Option<i64>,
    /// A stop's trigger, in hundredths.
    trig: i64,
}
struct VX {
    f: VF,
    r: VRng,
    now: i64,
    exit: i64,
    orders: Vec<VO>,
    pos: Vec<i64>,
    bought: Vec<i64>,
    lot_of: Vec<usize>,
    /// (due, ms of arrival) stream's words.
    stream: Vec<(i64, String)>,
    trades: u64,
    /// (ms, 'p' place | 'c' cancel | 'q' question | 'd' dummy, road, coin)
    log: Vec<(i64, char, char, usize)>,
    over_pos: u32,
    /// A close of an older lot carried out on a newer one's coins.
    wrong: u32,
    flat: Vec<Option<i64>>,
    main: Vec<Option<i64>>,
    rest_sales: u32,
    sells: u32,
}
fn vcoin(s: &str) -> usize {
    (0..80).find(|&i| vsym(i) == s).unwrap_or(79)
}
fn vq(m: i64) -> String {
    format!("{}.{:03}", m / 1000, m % 1000)
}
fn vm(s: &str) -> i64 {
    (s.parse::<f64>().unwrap_or(0.0) * 1000.0).round() as i64
}
fn vval(t: &str, k: &str) -> String {
    let Some(i) = t.find(&format!("\"{k}\":")) else {
        return String::new();
    };
    let t = &t[i + k.len() + 3..];
    t.trim_start_matches('"')
        .split(['"', ',', '}'])
        .next()
        .unwrap_or("")
        .into()
}
impl VX {
    fn event(&mut self, o: &VO, exec: &str, status: &str, last: i64) {
        if self.f.ev_lost > 0 && self.r.pct(self.f.ev_lost) {
            return;
        }
        self.trades += 1;
        let t = T0 + self.now;
        let doc = format!(
            r#"{{"e":"ORDER_TRADE_UPDATE","E":{t},"T":{t},"o":{{"s":"{}","c":"{}","S":"{}","f":"GTX","q":"{}","p":"100","x":"{exec}","X":"{status}","i":{},"l":"{}","z":"{}","L":"100","T":{t},"t":{},"m":{}}}}}"#,
            vsym(o.coin),
            o.id,
            if o.kind == 'e' { "BUY" } else { "SELL" },
            vq(o.qty),
            9_000 + o.n,
            vq(last),
            vq(o.done),
            self.trades,
            o.kind != 'm'
        );
        let due = self.now + 4 + self.r.below(self.f.late + 1);
        self.stream.push((due, doc));
    }
    fn sell(&mut self, i: usize, want: i64) {
        let o = self.orders[i].clone();
        let q = want.min(o.qty - o.done).min(self.pos[o.coin]);
        if q <= 0 {
            return;
        }
        if o.lot != self.lot_of[o.coin] {
            self.wrong += 1;
        }
        self.sells += 1;
        self.pos[o.coin] -= q;
        self.orders[i].done += q;
        let full = self.orders[i].done >= o.qty;
        self.orders[i].live = !full;
        let o = self.orders[i].clone();
        self.event(
            &o,
            "TRADE",
            if full { "FILLED" } else { "PARTIALLY_FILLED" },
            q,
        );
        if self.pos[o.coin] <= 1_000 && self.main[o.coin].is_none() {
            self.main[o.coin] = Some(self.now);
        }
        if self.pos[o.coin] == 0 && self.flat[o.coin].is_none() {
            self.flat[o.coin] = Some(self.now);
        }
    }
    fn kill(&mut self, i: usize, how: &str) {
        self.orders[i].live = false;
        self.orders[i].ended = Some(self.now);
        let o = self.orders[i].clone();
        self.event(&o, how, how, 0);
    }
    /// `Err` = the code.
    fn place(&mut self, id: &str, coin: usize, kind: char, qty: i64) -> Result<usize, i32> {
        if self.orders.iter().any(|o| o.id == id) {
            return Err(-4116);
        }
        let n = id.rsplit('-').next().unwrap().parse().unwrap();
        if kind != 'e' && kind != 't' && qty > self.pos[coin] {
            self.over_pos += 1;
            return Err(-2022);
        }
        let lot = self
            .orders
            .iter()
            .filter(|o| o.kind == 'e' && o.coin == coin && o.n <= n)
            .map(|o| o.n as usize)
            .max()
            .unwrap_or(n as usize);
        if kind == 'e' {
            self.lot_of[coin] = n as usize;
        }
        self.orders.push(VO {
            id: id.into(),
            n,
            coin,
            kind,
            qty,
            done: 0,
            live: true,
            lot,
            born: self.now,
            ended: None,
            trig: 0,
        });
        let i = self.orders.len() - 1;
        let o = self.orders[i].clone();
        self.event(&o, "NEW", "NEW", 0);
        match kind {
            'm' => {
                let part = self.f.part > 0 && self.r.pct(self.f.part);
                let want = if part { (qty / 2).max(1) } else { qty };
                self.sell(i, want);
                if self.orders[i].live {
                    self.kill(i, "EXPIRED");
                }
            }
            'l' if self.r.pct(50) => {
                let want = 1 + self.r.below(qty as u64);
                self.sell(i, want);
            }
            _ => {}
        }
        Ok(i)
    }
    fn doc(&self, i: usize) -> String {
        let o = &self.orders[i];
        let status = if o.done >= o.qty {
            "FILLED"
        } else if !o.live {
            "CANCELED"
        } else if o.done > 0 {
            "PARTIALLY_FILLED"
        } else {
            "NEW"
        };
        format!(
            r#"{{"orderId":{},"symbol":"{}","status":"{status}","clientOrderId":"{}","avgPrice":"100.0","origQty":"{}","executedQty":"{}","timeInForce":"GTX","updateTime":{}}}"#,
            9_000 + o.n,
            vsym(o.coin),
            o.id,
            vq(o.qty),
            vq(o.done),
            T0 + self.now
        )
    }
    fn overloaded(&mut self, seat: usize, what: char) -> bool {
        let t = self.now - self.exit;
        let (a, b, p) = self.f.over;
        if self.f.sick && seat == 0 && t >= a && t < b {
            return true;
        }
        !self.f.sick && t >= a && t < b && (!self.f.cancels || what == 'c') && self.r.pct(p)
    }
    /// A request by an order connection: the reply, if any.
    fn ws(&mut self, seat: usize, t: &str) -> Option<String> {
        let id = t.split('"').nth(3).unwrap_or("").to_string();
        let method = vval(t, "method");
        let coin = vcoin(&vval(t, "symbol"));
        let what = match method.as_str() {
            "order.place" if id.starts_with('d') => 'd',
            "order.place" => 'p',
            "order.cancel" => 'c',
            "order.status" => 'q',
            _ => return None,
        };
        self.log.push((self.now, what, 'w', coin));
        let (ts, win): (i64, i64) = (
            vval(t, "timestamp").parse().unwrap_or(0),
            vval(t, "recvWindow").parse().unwrap_or(5_000),
        );
        if T0 + self.now > ts + win {
            return Some(error(&id, 400, -1021));
        }
        let client = if what == 'p' || what == 'd' {
            vval(t, "newClientOrderId")
        } else {
            vval(t, "origClientOrderId")
        };
        let over = what != 'q' && self.overloaded(seat, what);
        if over && !self.f.lies {
            return Some(if self.f.bare {
                format!(r#"{{"id":"{id}","status":503,"error":{{"msg":"Service Unavailable."}}}}"#)
            } else {
                error(&id, 503, -1008)
            });
        }
        let unknown = !over
            && self.now >= self.exit
            && what != 'q'
            && what != 'd'
            && self.r.pct(self.f.unknown);
        let unknown_doc = || {
            Some(format!(
                r#"{{"id":"{id}","status":503,"error":{{"code":-1000,"msg":"Unknown error, please check your request or try again later."}}}}"#
            ))
        };
        if unknown && self.r.pct(50) {
            return unknown_doc();
        }
        let said = match what {
            'd' => {
                let n: u64 = client.rsplit('-').next().unwrap().parse().unwrap();
                ok(
                    &id,
                    format!(
                        r#"{{"orderId":{},"symbol":"{}","status":"EXPIRED","clientOrderId":"{client}","avgPrice":"0","origQty":"1","executedQty":"0","timeInForce":"IOC","updateTime":{}}}"#,
                        90_000 + n,
                        vsym(coin),
                        T0 + self.now
                    ),
                )
            }
            'p' => {
                let (sell, market, price) = (
                    vval(t, "side") == "SELL",
                    vval(t, "type") == "MARKET",
                    vval(t, "price").parse::<f64>().unwrap_or(0.0),
                );
                let kind = if !sell {
                    'e'
                } else if market {
                    'm'
                } else if price > 101.0 {
                    't'
                } else {
                    'l'
                };
                match self.place(&client, coin, kind, vm(&vval(t, "quantity"))) {
                    Ok(i) => ok(&id, self.doc(i)),
                    Err(code) => error(&id, 400, code),
                }
            }
            'c' => match self.orders.iter().position(|o| o.id == client && o.live) {
                Some(i) => {
                    self.kill(i, "CANCELED");
                    ok(&id, self.doc(i))
                }
                None => error(&id, 400, -2011),
            },
            _ => match self.orders.iter().position(|o| o.id == client) {
                Some(i) => ok(&id, self.doc(i)),
                None => error(&id, 400, -2013),
            },
        };
        if over {
            return Some(error(&id, 503, -1008));
        }
        if unknown {
            return unknown_doc();
        }
        if what != 'd' && self.now >= self.exit && self.r.pct(self.f.lost) {
            return None;
        }
        Some(said)
    }
    fn rest(&mut self, post: bool, path: &str) -> Option<(u16, i64)> {
        let (name, query) = path.split_once('?').unwrap_or((path, ""));
        let p = |k: &str| {
            query
                .split('&')
                .filter_map(|w| w.split_once('='))
                .find(|w| w.0 == k)
                .map_or("", |w| w.1)
                .to_string()
        };
        if name == "/fapi/v1/algoOrder" && p("clientAlgoId").starts_with('r') {
            let (id, coin) = (p("clientAlgoId"), vcoin(&p("symbol")));
            if post {
                self.log.push((self.now, 'p', 'r', coin));
                let n = id.rsplit('-').next().unwrap().parse().unwrap();
                let lot = self.lot_of[coin];
                self.orders.push(VO {
                    id: id.clone(),
                    n,
                    coin,
                    kind: 'o',
                    qty: vm(&p("quantity")),
                    done: 0,
                    live: true,
                    lot,
                    born: self.now,
                    ended: None,
                    trig: vm(&p("triggerPrice")) / 10,
                });
                let t = T0 + self.now;
                self.stream.push((self.now + 4, format!(r#"{{"e":"ALGO_UPDATE","E":{t},"T":{t},"o":{{"s":"{}","caid":"{id}","X":"NEW","ai":"7","rm":""}}}}"#, vsym(coin))));
                return Some((200, 0));
            }
            self.log.push((self.now, 'c', 'r', coin));
            let Some(i) = self.orders.iter().position(|o| o.id == id && o.live) else {
                return Some((400, -2011));
            };
            self.orders[i].live = false;
            return Some((200, 0));
        }
        if name != "/fapi/v1/order" {
            if post && name == "/fapi/v1/algoOrder" {
                self.log.push((
                    self.now,
                    if p("clientAlgoId").starts_with("dt") {
                        'd'
                    } else {
                        'p'
                    },
                    'r',
                    vcoin(&p("symbol")),
                ));
            }
            return None;
        }
        let coin = vcoin(&p("symbol"));
        self.rest_sales += u32::from(post);
        self.log
            .push((self.now, if post { 'p' } else { 'c' }, 'r', coin));
        let how = if self.f.rest == 4 {
            self.r.below(4) as u8
        } else {
            self.f.rest
        };
        match how {
            1 => return Some((0, 0)),
            // no connection was made: the hands' own word for it
            5 => return Some((0, i64::MIN)),
            3 => return Some((429, -1003)),
            _ => {}
        }
        let said = if post {
            let kind = if p("type") == "MARKET" { 'm' } else { 'l' };
            match self.place(&p("newClientOrderId"), coin, kind, vm(&p("quantity"))) {
                Ok(_) => (200, 0),
                Err(code) => (400, i64::from(code)),
            }
        } else {
            match self
                .orders
                .iter()
                .position(|o| o.id == p("origClientOrderId") && o.live)
            {
                Some(i) => {
                    self.kill(i, "CANCELED");
                    (200, 0)
                }
                None => (400, -2011),
            }
        };
        Some(if how == 2 { (0, 0) } else { said })
    }
}

struct Fleet {
    h: H,
    x: Rc<RefCell<VX>>,
    lots: Vec<(Lot, usize, Option<i64>)>,
    ids: Ids,
    out: Out,
    at: usize,
    seen: usize,
    wire: Vec<(i64, usize, String)>,
    back: Vec<(i64, usize, String)>,
    answers: u32,
    stood: u32,
}
impl Fleet {
    fn new(n: usize, seed: u64, mut f: VF) -> Fleet {
        f.own |= own_everywhere();
        let mut h = H::of(80, None, false);
        h.step(200);
        h.w.borrow_mut().exchange = true;
        h.w.borrow_mut().rest_ms = f.rest_ms.max(1);
        h.step(300);
        h.calm();
        if f.dummies {
            h.hands.dummies(200, 0);
            h.hands.trigger_dummies(200, 0);
        }
        if f.own {
            h.hands.own_stop(Some(OwnStop::Market));
        }
        let x = Rc::new(RefCell::new(VX {
            f,
            r: VRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            now: h.ms(),
            exit: i64::MAX / 2,
            orders: Vec::new(),
            pos: vec![0; 80],
            bought: vec![0; 80],
            lot_of: vec![0; 80],
            stream: Vec::new(),
            trades: 0,
            log: Vec::new(),
            over_pos: 0,
            wrong: 0,
            flat: vec![None; 80],
            main: vec![None; 80],
            rest_sales: 0,
            sells: 0,
        }));
        let y = x.clone();
        h.w.borrow_mut().script = Some(Box::new(move |post, path| y.borrow_mut().rest(post, path)));
        let floor = h.hands.floor();
        let mut fleet = Fleet {
            h,
            x,
            lots: Vec::new(),
            ids: Ids(floor),
            out: Out::default(),
            at: 0,
            seen: 0,
            wire: Vec::new(),
            back: Vec::new(),
            answers: 0,
            stood: f.stood.max(stood_bps()),
        };
        for i in 0..n {
            fleet.enter(i, f.own);
        }
        fleet
    }
    fn enter(&mut self, coin: usize, own: bool) {
        let plan = Plan {
            coin: Coin(coin as u16),
            side: Side::Long,
            px: 100 * E8,
            qty: 3 * E8,
            stop: stop_share(105 * E8, 99 * E8),
            rules: Rules::new(1_000_000, 100_000, 5 * E8, true, false, Some(1_000_000)),
            takes: true,
            sig_ms: T0 + self.h.ms(),
        };
        let mut lot = Lot::send(
            plan,
            Colour::new(Side::Long, i64::MAX),
            &mut self.ids,
            &mut self.out,
        );
        if own {
            lot.stand_out(self.stood);
            lot.arm(OwnStop::Market, self.h.at(), &mut self.ids, &mut self.out);
        }
        self.lots.push((lot, coin, None));
        self.acts();
    }
    fn acts(&mut self) {
        let acts: Vec<Act> = self.out.acts().copied().collect();
        self.out.clear();
        for a in &acts {
            self.h.act(a);
        }
    }
    fn print(&mut self, coin: usize, px: i64) {
        // what the print does on the exchange
        {
            let mut x = self.x.borrow_mut();
            for i in 0..x.orders.len() {
                let o = x.orders[i].clone();
                if !o.live || o.coin != coin {
                    continue;
                }
                if o.kind == 'e' && px < 10_000 {
                    let qty = o.qty;
                    x.orders[i].done = qty;
                    x.orders[i].live = false;
                    x.pos[coin] += qty;
                    x.bought[coin] += qty;
                    x.flat[coin] = None;
                    let o = x.orders[i].clone();
                    x.event(&o, "TRADE", "FILLED", qty);
                }
                if o.kind == 'o' && px <= o.trig {
                    let t = T0 + x.now;
                    let q = o.qty.min(x.pos[coin]);
                    let word = if q > 0 { "TRIGGERED" } else { "REJECTED" };
                    let due = x.now + 4;
                    x.stream.push((due, format!(r#"{{"e":"ALGO_UPDATE","E":{t},"T":{t},"o":{{"s":"{}","caid":"{}","X":"{word}","ai":"7","rm":""}}}}"#, vsym(coin), o.id)));
                    if q > 0 {
                        x.sell(i, q);
                    }
                    x.orders[i].live = false;
                }
            }
        }
        let p = Print {
            coin: Coin(coin as u16),
            px: px * E8 / 100,
            qty: E8,
            t_ms: T0 + self.h.ms(),
            id: 1,
            taker_buy: false,
        };
        let at = self.h.at();
        for k in 0..self.lots.len() {
            if self.lots[k].2.is_none() {
                self.lots[k]
                    .0
                    .on_print(&p, at, &mut self.ids, &mut self.out);
                self.acts();
            }
        }
    }
    fn step(&mut self) {
        let now = self.h.ms() + 1;
        self.x.borrow_mut().now = now;
        // what was written reaches the exchange after 4 ms, by a connection that stands or in half of the cases without it
        {
            let w = self.h.w.borrow();
            for (at, c, t) in w.sent.iter().skip(self.seen) {
                self.wire.push((at / NS_IN_MS - T0 + 4, *c, t.clone()));
            }
            self.seen = w.sent.len();
        }
        while self.wire.first().is_some_and(|m| m.0 <= now) {
            let (_, c, t) = self.wire.remove(0);
            let (cut, seat) = {
                let w = self.h.w.borrow();
                (w.conns[c].cut, w.conns[c].seat)
            };
            let mut x = self.x.borrow_mut();
            if cut && x.r.pct(50) {
                continue;
            }
            if let Some(doc) = x.ws(seat, &t) {
                self.back.push((now + 4, c, doc));
            }
        }
        while self.back.first().is_some_and(|m| m.0 <= now) {
            let (_, c, doc) = self.back.remove(0);
            let mut w = self.h.w.borrow_mut();
            if !w.conns[c].cut {
                w.conns[c].inbox.push_back(doc);
            }
        }
        {
            let mut x = self.x.borrow_mut();
            let due: Vec<String> = x
                .stream
                .iter()
                .filter(|m| m.0 <= now)
                .map(|m| m.1.clone())
                .collect();
            x.stream.retain(|m| m.0 > now);
            let mut w = self.h.w.borrow_mut();
            for d in due {
                w.streams.last_mut().unwrap().inbox.push_back(d);
            }
            let rows: Vec<String> = (0..80).filter(|&i| x.pos[i] > 0).map(|i| format!(r#"{{"symbol":"{}","positionSide":"LONG","positionAmt":"{}","entryPrice":"100","updateTime":{}}}"#, vsym(i), vq(x.pos[i]), T0 + x.now)).collect();
            w.lists[2] = format!("[{}]", rows.join(","));
        }
        self.h.step(1);
        let at = self.h.at();
        while let Some((_, t)) = self.h.told.get(self.at).copied() {
            self.at += 1;
            match t {
                Told::Answer(a) => {
                    self.answers += 1;
                    for k in 0..self.lots.len() {
                        if self.lots[k].2.is_none()
                            && self.lots[k]
                                .0
                                .on_answer(&a, at, &mut self.ids, &mut self.out)
                        {
                            break;
                        }
                    }
                }
                Told::Position {
                    coin,
                    side: Side::Long,
                    qty,
                    stamp_ms,
                    asked,
                    ..
                } => {
                    for k in 0..self.lots.len() {
                        if self.lots[k].2.is_none() && self.lots[k].1 == usize::from(coin.0) {
                            self.lots[k].0.on_position(
                                qty,
                                stamp_ms,
                                asked,
                                at,
                                &mut self.ids,
                                &mut self.out,
                            );
                        }
                    }
                }
                _ => {}
            }
            self.acts();
        }
        for k in 0..self.lots.len() {
            for _ in 0..16 {
                if self.lots[k].2.is_some() || self.lots[k].0.deadline().is_none_or(|d| d > at) {
                    break;
                }
                self.lots[k].0.on_clock(at, &mut self.ids, &mut self.out);
                self.acts();
            }
            if self.lots[k].2.is_none() && self.lots[k].0.done() {
                self.lots[k].2 = Some(self.h.ms());
            }
        }
    }
}
struct Res {
    flat: Vec<i64>,
    main: Vec<i64>,
    done: bool,
    zero: bool,
    books: usize,
    ten: [usize; 3],
    minute: [usize; 3],
    over_pos: u32,
    wrong: u32,
    rest: u32,
    digest: u64,
    alarms: usize,
}
fn vrun(n: usize, seed: u64, f: VF, tail: i64, again: bool) -> Res {
    let mut fl = Fleet::new(n, seed, f);
    for i in 0..1_500 {
        if i == 30 {
            for c in 0..n {
                fl.print(c, 9_950);
            }
        }
        fl.step();
    }
    let exit = fl.h.ms();
    fl.x.borrow_mut().exit = exit;
    let mut reentered = false;
    let mut quiet = 0;
    for ms in 0..tail {
        if ms == 0 {
            if f.stop {
                for c in 0..n {
                    fl.print(c, 9_000);
                }
            } else {
                for k in 0..n {
                    let at = fl.h.at();
                    fl.lots[k].0.flatten(at, &mut fl.ids, &mut fl.out);
                    fl.acts();
                }
            }
        }
        if let Some((at, long)) = f.cut {
            if ms == at {
                let mut w = fl.h.w.borrow_mut();
                w.net = false;
                for c in &mut w.conns {
                    c.cut = true;
                }
            }
            if ms == at + long {
                fl.h.w.borrow_mut().net = true;
            }
        }
        if f.outer == Some(ms) {
            let mut x = fl.x.borrow_mut();
            for c in 0..n {
                x.pos[c] = 0;
                let now = x.now;
                x.flat[c].get_or_insert(now);
            }
        }
        if f.stop && ms % 50 == 49 && ms < 5_000 {
            for c in 0..n {
                fl.print(c, 9_000);
            }
        }
        if f.dummies && ms % 7 == 0 {
            let (coin, now) = (10 + (ms / 7 % 5) as u16, fl.h.tick());
            fl.h.hands.dummy(
                Coin(coin),
                Side::Long,
                Moment::Stick,
                T0 + fl.h.ms(),
                AT_100,
                now,
            );
        }
        fl.step();
        let all = fl.lots.iter().all(|l| l.2.is_some());
        // at once a new lot on the same coins
        if again && all && !reentered {
            reentered = true;
            for c in 0..n {
                fl.enter(c, f.own);
            }
            for _ in 0..12 {
                fl.step();
            }
            for c in 0..n {
                fl.print(c, 9_950);
            }
        }
        quiet = if all { quiet + 1 } else { 0 };
        if quiet > 4_000 && !again && ms > f.over.1 && f.cut.is_none_or(|c| ms > c.0 + c.1 + 3_000)
        {
            break;
        }
    }
    let x = fl.x.borrow();
    let most = |w: i64, road: Option<char>, what: &[char]| {
        let t: Vec<i64> = x
            .log
            .iter()
            .filter(|l| what.contains(&l.1) && road.is_none_or(|r| r == l.2))
            .map(|l| l.0)
            .collect();
        (0..t.len())
            .map(|i| t[i..].partition_point(|&v| v < t[i] + w))
            .max()
            .unwrap_or(0)
    };
    let digest = {
        let w = fl.h.w.borrow();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut add = |t: &str| {
            for b in t.bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
            }
        };
        for s in &w.sent {
            add(&format!("{} {} {}", s.0, s.1, s.2));
        }
        for r in &w.rest {
            add(&format!("{} {} {}", r.0, r.1, r.2));
        }
        h
    };
    Res {
        flat: (0..n).map(|c| x.flat[c].map_or(-1, |t| t - exit)).collect(),
        main: (0..n).map(|c| x.main[c].map_or(-1, |t| t - exit)).collect(),
        done: fl.lots.iter().take(n).all(|l| l.2.is_some()),
        zero: again || x.pos.iter().all(|&p| p == 0),
        books: if again {
            0
        } else {
            fl.h.hands
                .ledger()
                .holdings()
                .filter(|q| q.qty != 0)
                .count()
        },
        ten: [
            most(10_000, None, &['p', 'd']),
            most(10_000, None, &['p', 'd', 'c']),
            most(10_000, None, &['d']),
        ],
        minute: [
            most(60_000, None, &['p', 'd']),
            most(60_000, None, &['p', 'd', 'c']),
            most(60_000, None, &['p', 'd', 'c', 'q']),
        ],
        over_pos: x.over_pos,
        wrong: x.wrong,
        rest: x.rest_sales,
        digest,
        alarms: fl.h.alarms().len(),
    }
}
fn vworlds() -> Vec<VF> {
    let b = VF::default();
    vec![
        VF {
            name: "overload 300 ms, all",
            over: (0, 300, 100),
            ..b
        },
        VF {
            name: "overload 300 ms, bare 503",
            over: (0, 300, 100),
            bare: true,
            ..b
        },
        VF {
            name: "overload 2 s, half",
            over: (0, 2_000, 50),
            ..b
        },
        VF {
            name: "overload 5 s, all",
            over: (0, 5_000, 100),
            ..b
        },
        VF {
            name: "overload 2 s, a lie: carried out",
            over: (0, 2_000, 60),
            lies: true,
            ..b
        },
        VF {
            name: "one connection overloaded 5 s",
            over: (0, 5_000, 100),
            sick: true,
            ..b
        },
        VF {
            name: "unknown 503, lost replies",
            unknown: 30,
            lost: 30,
            late: 60,
            ..b
        },
        VF {
            name: "lost replies and stream words",
            lost: 30,
            ev_lost: 30,
            late: 300,
            ..b
        },
        VF {
            name: "part fills, overload half",
            over: (0, 2_000, 50),
            part: 60,
            late: 40,
            ..b
        },
        VF {
            name: "own stops, a stop, overload",
            over: (0, 1_000, 60),
            own: true,
            stop: true,
            late: 40,
            ..b
        },
        VF {
            name: "a stop, overload, late stream",
            over: (0, 1_000, 60),
            stop: true,
            late: 200,
            ..b
        },
        VF {
            name: "closed by another at 20 ms, overload",
            over: (0, 500, 70),
            outer: Some(20),
            late: 40,
            ..b
        },
        VF {
            name: "cut 300 ms, REST well",
            cut: Some((0, 300)),
            rest: 0,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 300 ms, REST silent, not done",
            cut: Some((0, 300)),
            rest: 1,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 100 ms, REST silent, not done",
            cut: Some((0, 100)),
            rest: 1,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 600 ms, REST silent, not done",
            cut: Some((0, 600)),
            rest: 1,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 300 ms, REST 2.5 s late",
            cut: Some((0, 300)),
            rest: 0,
            rest_ms: 2_500,
            ..b
        },
        VF {
            name: "cut 300 ms, REST silent, done",
            cut: Some((0, 300)),
            rest: 2,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 1 s, REST silent, not done",
            cut: Some((0, 1_000)),
            rest: 1,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 3 s, REST silent, not done",
            cut: Some((0, 3_000)),
            rest: 1,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 10 s, REST silent, not done",
            cut: Some((0, 10_000)),
            rest: 1,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 300 ms, REST 429",
            cut: Some((0, 300)),
            rest: 3,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 3 s, REST any",
            cut: Some((0, 3_000)),
            rest: 4,
            rest_ms: 8,
            late: 60,
            ..b
        },
        VF {
            name: "cut 3 ms after the exit, REST any",
            cut: Some((3, 1_000)),
            rest: 4,
            rest_ms: 8,
            late: 60,
            lost: 20,
            ..b
        },
        VF {
            name: "cut 1 s, REST 1.5 s late",
            cut: Some((0, 1_000)),
            rest: 0,
            rest_ms: 1_500,
            ..b
        },
        VF {
            name: "own stops, a stop, cut 1 s, REST any",
            cut: Some((0, 1_000)),
            rest: 4,
            rest_ms: 8,
            own: true,
            stop: true,
            late: 40,
            ..b
        },
        VF {
            name: "cut 1 s, REST well",
            cut: Some((0, 1_000)),
            rest: 0,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 3 s, REST well",
            cut: Some((0, 3_000)),
            rest: 0,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 300 ms, REST surely not sent",
            cut: Some((0, 300)),
            rest: 5,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 3 s, REST surely not sent",
            cut: Some((0, 3_000)),
            rest: 5,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 10 s, REST surely not sent",
            cut: Some((0, 10_000)),
            rest: 5,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 3 s, REST silent, done",
            cut: Some((0, 3_000)),
            rest: 2,
            rest_ms: 8,
            ..b
        },
        VF {
            name: "cut 10 s, REST well",
            cut: Some((0, 10_000)),
            rest: 0,
            rest_ms: 8,
            ..b
        },
    ]
}
fn mid(v: &mut [i64], q: f64) -> i64 {
    v.sort_unstable();
    v.get(((v.len() as f64 - 1.0) * q).round() as usize)
        .copied()
        .unwrap_or(-1)
}

#[test]
#[ignore = "a table, by hand"]
fn h1_faulted_runs() {
    let seeds: u64 = std::env::var("V_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let pick = std::env::var("V_WORLD")
        .ok()
        .and_then(|s| s.parse::<usize>().ok());
    for (k, f) in vworlds().into_iter().enumerate() {
        if pick.is_some_and(|p| p != k % 6) {
            continue;
        }
        let mut main = Vec::new();
        let (mut flat, mut bad, mut op, mut wrong, mut rest, mut ten, mut al) =
            (Vec::new(), Vec::new(), 0, 0, 0, [0; 3], 0);
        for seed in 1..=seeds {
            let r = vrun(2, seed, f, 40_000, false);
            flat.extend(&r.flat);
            main.extend(&r.main);
            if !r.done || !r.zero || r.books > 0 {
                bad.push((seed, r.done, r.zero, r.books));
            }
            (op, wrong, rest, al) = (
                op + r.over_pos,
                wrong + r.wrong,
                rest + r.rest,
                al + r.alarms,
            );
            for (most, got) in ten.iter_mut().zip(r.ten) {
                *most = (*most).max(got);
            }
        }
        println!("H1 {k:02} {:<40} two thirds sold ms: mid {} p90 {} max {} | flat mid {} p90 {} max {} | -2022 {op} | REST sales {rest} | 10 s: orders {} with cancels {} | not ended {} {:?}", f.name, mid(&mut main, 0.5), mid(&mut main, 0.9), mid(&mut main, 1.0), mid(&mut flat, 0.5), mid(&mut flat, 0.9), mid(&mut flat, 1.0), ten[0], ten[1], bad.len(), bad.iter().take(3).collect::<Vec<_>>());
    }
}

/// A new lot on the same coin right after the old one is done: does a late close of the old one sell it?
#[test]
#[ignore = "a table, by hand"]
fn h2_a_new_lot_right_after() {
    for f in vworlds()
        .into_iter()
        .filter(|f| f.cut.is_some() || f.unknown > 0 || f.lies)
    {
        let (mut wrong, mut runs) = (0, 0);
        for seed in 1..=40 {
            let r = vrun(1, seed, f, 15_000, true);
            runs += 1;
            wrong += u32::from(r.wrong > 0);
        }
        println!(
            "H2 {:<40} runs {runs}, an old close sold the new lot's coins in {wrong}",
            f.name
        );
    }
}

/// Ten lots at once in an overload of 15 s and of a minute, with and without the dummies.
#[test]
#[ignore = "a table, by hand"]
fn h3_ten_lots_and_the_limits() {
    let b = VF::default();
    for (name, n, f, tail) in [
        (
            "10 lots, 15 s",
            10,
            VF {
                over: (0, 15_000, 100),
                ..b
            },
            20_000,
        ),
        (
            "10 lots, 15 s, dummies",
            10,
            VF {
                over: (0, 15_000, 100),
                dummies: true,
                ..b
            },
            20_000,
        ),
        (
            "10 lots, 15 s, own stops, a stop",
            10,
            VF {
                over: (0, 15_000, 100),
                own: true,
                stop: true,
                ..b
            },
            20_000,
        ),
        (
            "10 lots, 70 s",
            10,
            VF {
                over: (0, 70_000, 100),
                dummies: true,
                ..b
            },
            75_000,
        ),
        (
            "10 lots, cancels alone 70 s",
            10,
            VF {
                over: (0, 70_000, 100),
                cancels: true,
                ..b
            },
            75_000,
        ),
        (
            "3 lots, 70 s",
            3,
            VF {
                over: (0, 70_000, 100),
                dummies: true,
                ..b
            },
            75_000,
        ),
    ] {
        let r = vrun(n, 7, f, tail, false);
        println!("H3 {name}: in 10 s orders {} (dummies {}), with cancels {}; in 60 s orders {}, with cancels {}, with questions {}; done {} zero {} flat {:?}", r.ten[0], r.ten[2], r.ten[1], r.minute[0], r.minute[1], r.minute[2], r.done, r.zero, r.flat);
    }
}

/// The entry filled, the stream late: what the question brings. (answer to the question, when the stream speaks)
#[test]
#[ignore = "a table, by hand"]
fn h5_the_question() {
    for (name, answer) in [
        ("open, nothing yet", 0),
        ("a part, open", 1),
        ("no such order", 2),
        ("filled", 3),
        ("the reply is lost", 4),
    ] {
        for late in [20i64, 90, 130, 400, 990, 3_000] {
            let mut r = Ride::new(H::start(None, false));
            r.h.w.borrow_mut().exchange = true;
            let id = r.lot.entry_id().0;
            r.step(4);
            r.h.api(
                0,
                ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
            );
            r.step(20);
            let (from, printed) = (r.h.n_sent(), r.h.ms());
            let (mut seen, mut qs, mut entries, mut takes, mut knew) = (from, 0, 0, 0, None);
            // 400 prints through the price in 200 ms
            for ms in 0..5_000i64 {
                if ms < 200 {
                    for _ in 0..2 {
                        let p = Print {
                            coin: Coin(0),
                            px: 99 * E8 + E8 / 2,
                            qty: E8,
                            t_ms: T0 + printed + ms,
                            id: 1,
                            taker_buy: false,
                        };
                        let at = r.h.at();
                        r.lot.on_print(&p, at, &mut r.ids, &mut r.out);
                        r.acts();
                    }
                }
                if ms == late {
                    r.h.stream(event(
                        &text(RUN, id),
                        "TRADE",
                        "PARTIALLY_FILLED",
                        [3, 1, 1],
                        1,
                        printed,
                    ));
                    r.h.stream(event(
                        &text(RUN, id),
                        "TRADE",
                        "FILLED",
                        [3, 2, 3],
                        2,
                        printed,
                    ));
                }
                r.step(1);
                for (at, seat, word, t) in written(&r.h, seen) {
                    seen += 1;
                    let n = word[1..].to_string();
                    if word.starts_with('q') && n == id.to_string() {
                        qs += 1;
                        let (a, t) = (if qs == 1 { answer } else { 3 }, text(RUN, id));
                        match a {
                            0 => r.h.api(seat, ok(&word, result(&t, "NEW", 3, 0, at))),
                            1 => {
                                r.h.api(seat, ok(&word, result(&t, "PARTIALLY_FILLED", 3, 1, at)))
                            }
                            2 => r.h.api(seat, error(&word, 400, -2013)),
                            3 => r.h.api(seat, ok(&word, result(&t, "FILLED", 3, 3, at))),
                            _ => {}
                        }
                    } else if word.starts_with('x') {
                        let live = n != id.to_string();
                        r.h.api(
                            seat,
                            if live {
                                ok(
                                    &word,
                                    result(&text(RUN, n.parse().unwrap()), "CANCELED", 1, 0, at),
                                )
                            } else {
                                error(&word, 400, -2011)
                            },
                        );
                    } else if word.starts_with('n') {
                        entries += i32::from(t.contains(r#""side":"BUY""#));
                        takes += i32::from(t.contains(r#""side":"SELL""#));
                        r.h.api(
                            seat,
                            ok(
                                &word,
                                result(&text(RUN, n.parse().unwrap()), "NEW", 1, 0, at),
                            ),
                        );
                    }
                }
                if knew.is_none() && r.lot.filled() == 3 * E8 {
                    knew = Some(r.h.ms() - printed);
                }
            }
            let trouble: Vec<_> = r.h.alarms();
            println!("H5 question: {name}; stream {late} ms: whole fill known {knew:?} ms, questions {qs}, second entries {entries}, closes {takes}, open {} of 3, hands {:?}, alarms {}", r.lot.open() / E8, r.h.held(), trouble.len());
            assert_eq!((entries, r.lot.open()), (0, 3 * E8));
        }
    }
}

/// Nothing refused, many coins at once: entries that nobody fills, over and over, and two lots that are held and then left.
/// How long an entry rests past its life, and how long the two lots take to leave.
#[test]
#[ignore = "a table, by hand"]
fn h8_a_busy_minute() {
    for (gap, lots, dummies) in [
        (5_000i64, 10usize, false),
        (2_500, 10, false),
        (1_500, 10, false),
        (1_100, 10, false),
        (5_000, 10, true),
        (2_500, 10, true),
        (1_500, 10, true),
    ] {
        let (mut rest, mut flat, mut most, mut stuck) = (Vec::new(), Vec::new(), 0, 0);
        for seed in 1..=4u64 {
            let f = VF {
                rest_ms: 8,
                dummies,
                ..VF::default()
            };
            let mut fl = Fleet::new(2, seed, f);
            let mut r = VRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let mut next: Vec<i64> = (0..lots).map(|_| 200 + r.below(gap as u64)).collect();
            let mut of: Vec<Option<usize>> = vec![None; lots];
            for ms in 0..25_000i64 {
                if ms == 30 {
                    for c in 0..2 {
                        fl.print(c, 9_950);
                    }
                }
                for c in 0..lots {
                    let free = of[c].is_none_or(|k| fl.lots[k].2.is_some());
                    if ms >= next[c] && ms < 20_000 {
                        next[c] = ms + gap;
                        if free {
                            fl.enter(2 + c, false);
                            of[c] = Some(fl.lots.len() - 1);
                        }
                    }
                }
                if dummies && ms % 100 == 0 {
                    let (coin, now) = (12 + (ms / 100 % 4) as u16, fl.h.tick());
                    fl.h.hands.dummy(
                        Coin(coin),
                        Side::Long,
                        Moment::Stick,
                        T0 + fl.h.ms(),
                        AT_100,
                        now,
                    );
                }
                if ms == 15_000 {
                    let now = fl.h.ms();
                    fl.x.borrow_mut().exit = now;
                    for k in 0..2 {
                        let at = fl.h.at();
                        fl.lots[k].0.flatten(at, &mut fl.ids, &mut fl.out);
                        fl.acts();
                    }
                }
                fl.step();
            }
            let x = fl.x.borrow();
            for c in 0..2 {
                flat.push(x.flat[c].map_or(-1, |t| t - x.exit));
            }
            for o in x.orders.iter().filter(|o| o.kind == 'e' && o.coin >= 2) {
                match o.ended {
                    Some(t) => rest.push(t - o.born),
                    None => stuck += 1,
                }
            }
            let t: Vec<i64> = x
                .log
                .iter()
                .filter(|l| matches!(l.1, 'p' | 'd' | 'c' | 'q'))
                .map(|l| l.0)
                .collect();
            most = most.max(
                (0..t.len())
                    .map(|i| t[i..].partition_point(|&v| v < t[i] + 10_000))
                    .max()
                    .unwrap_or(0),
            );
        }
        let n = rest.len();
        let late = rest.iter().filter(|&&t| t > 1_100).count();
        println!("H8 an entry a coin every {gap} ms on {lots} coins, dummies {dummies}: {n} entries, messages in 10 s {most}; an entry rested ms: mid {} p90 {} max {}, over 1.1 s {late}, never ended {stuck}; the held lots flat after ms: mid {} max {}", mid(&mut rest, 0.5), mid(&mut rest, 0.9), mid(&mut rest, 1.0), mid(&mut flat, 0.5), mid(&mut flat, 1.0));
    }
}

/// Ten lots that leave together: the cap's price, by world.
#[test]
fn h9_ten_lots_leave() {
    let b = VF::default();
    for (name, f) in [
        ("calm", b),
        ("calm, dummies", VF { dummies: true, ..b }),
        (
            "overload 300 ms",
            VF {
                over: (0, 300, 100),
                dummies: true,
                ..b
            },
        ),
        (
            "overload 2 s, all",
            VF {
                over: (0, 2_000, 100),
                dummies: true,
                ..b
            },
        ),
        (
            "overload 2 s, half",
            VF {
                over: (0, 2_000, 50),
                dummies: true,
                ..b
            },
        ),
        (
            "overload 5 s, half",
            VF {
                over: (0, 5_000, 50),
                dummies: true,
                ..b
            },
        ),
        (
            "overload 5 s, all",
            VF {
                over: (0, 5_000, 100),
                dummies: true,
                ..b
            },
        ),
        (
            "overload 5 s, all, own stops, a stop",
            VF {
                over: (0, 5_000, 100),
                own: true,
                stop: true,
                dummies: true,
                ..b
            },
        ),
        (
            "overload 15 s, all",
            VF {
                over: (0, 15_000, 100),
                dummies: true,
                ..b
            },
        ),
        (
            "part fills, overload 2 s half",
            VF {
                over: (0, 2_000, 50),
                part: 60,
                dummies: true,
                ..b
            },
        ),
        (
            "unknown 503, lost replies",
            VF {
                unknown: 40,
                lost: 20,
                dummies: true,
                ..b
            },
        ),
        (
            "cut 3 s, REST well",
            VF {
                cut: Some((0, 3_000)),
                rest: 0,
                rest_ms: 8,
                ..b
            },
        ),
    ] {
        if !full() && !["overload 300 ms", "overload 15 s, all"].contains(&name) {
            continue;
        }
        let seeds = if full() { 12 } else { 2 };
        let (mut flat, mut main, mut ten, mut minute, mut bad, mut op) =
            (Vec::new(), Vec::new(), 0, 0, 0, 0);
        for seed in 1..=seeds {
            let r = vrun(10, seed, f, 30_000, false);
            flat.extend(&r.flat);
            main.extend(&r.main);
            (ten, minute) = (ten.max(r.ten[1]), minute.max(r.minute[2]));
            bad += u32::from(!r.done || !r.zero);
            op += r.over_pos;
        }
        println!("H9 {name:<38} two thirds sold ms: mid {} p90 {} max {} | flat mid {} p90 {} max {} | 10 s with cancels {ten}, 60 s all {minute} | -2022 {op} not ended {bad}", mid(&mut main, 0.5), mid(&mut main, 0.9), mid(&mut main, 1.0), mid(&mut flat, 0.5), mid(&mut flat, 0.9), mid(&mut flat, 1.0));
        assert_eq!((bad, op), (0, 0), "{name}: every lot is sold, and once");
        assert!(minute <= 1_560, "{name}: {minute} messages in a minute");
        if name == "overload 300 ms" {
            assert!(mid(&mut flat, 1.0) < 1_000, "{name}: a lot is held");
        }
    }
}

/// The sends of 22 August 2026, 05:10:18 - 05:10:48 (34 in 10 s, the most of eleven months), each on a coin of its own: (ms, ms to
/// its end in the engine, filled). Here one filled within its second of life is held for `HOLD` ms and left. Nothing is refused.
const STORM: [(i64, i64, u8); 46] = [
    (3289, 2840, 0),
    (3330, 84, 1),
    (5463, 5916, 0),
    (5541, 40, 1),
    (6645, 1942, 1),
    (7391, 4668, 1),
    (8753, 282, 1),
    (12106, 6773, 0),
    (12826, 303, 0),
    (13605, 139, 1),
    (13762, 1617, 0),
    (13770, 469, 1),
    (13779, 448, 1),
    (13846, 208, 1),
    (14069, 1310, 0),
    (14702, 1177, 0),
    (14706, 406, 1),
    (15349, 2548, 1),
    (16120, 1108, 1),
    (16863, 886, 1),
    (17032, 4287, 1),
    (18892, 173, 1),
    (19346, 1033, 0),
    (19705, 1174, 0),
    (20782, 1107, 1),
    (20840, 5289, 0),
    (21178, 5701, 0),
    (21738, 7, 1),
    (22269, 2110, 0),
    (22415, 457, 1),
    (24137, 742, 0),
    (24380, 181, 1),
    (24559, 570, 0),
    (25063, 2816, 0),
    (25733, 101, 1),
    (25900, 39, 1),
    (26070, 1529, 1),
    (26291, 351, 1),
    (27025, 1207, 1),
    (27106, 68, 1),
    (27332, 797, 0),
    (27674, 190, 1),
    (28141, 28, 1),
    (28423, 3206, 0),
    (28670, 6209, 0),
    (29508, 1049, 1),
];
#[test]
fn h12_the_storm_of_august() {
    for (own, dummies, every) in [
        (false, false, 1),
        (true, false, 1),
        (true, true, 1),
        (true, true, 2),
    ] {
        if !full() && (own, dummies, every) != (true, false, 1) {
            continue;
        }
        for hold in [300i64, 2_000] {
            let (mut rest, mut left, mut most, mut late_fill) = (Vec::new(), Vec::new(), 0, 0);
            let f = VF {
                rest_ms: 8,
                own,
                dummies,
                ..VF::default()
            };
            let mut fl = Fleet::new(0, 3, f);
            let mut exit_at: Vec<(i64, usize, usize)> = Vec::new();
            for ms in 0..60_000i64 {
                for (i, &(t, life, filled)) in STORM.iter().enumerate() {
                    for again in 0..every {
                        // a second lot a send: what twice the storm asks
                        let coin = i;
                        if again == 0 && ms == t {
                            fl.enter(coin, own);
                        }
                        if again == 1 && ms == t + 15 && i + 46 < 76 {
                            fl.enter(i + 46, own);
                        }
                        if again == 0 && filled == 1 && life < 1_000 && ms == t + life {
                            fl.print(coin, 9_950);
                            exit_at.push((ms + hold, coin, 0));
                        }
                    }
                }
                for gone in &mut exit_at {
                    let (t, coin, _) = *gone;
                    if t == ms {
                        let now = fl.h.ms();
                        if let Some(l) = fl.lots.iter().position(|l| l.1 == coin) {
                            let at = fl.h.at();
                            fl.lots[l].0.flatten(at, &mut fl.ids, &mut fl.out);
                            fl.acts();
                            gone.2 = now as usize;
                        }
                    }
                }
                if dummies && ms % 1_000 == 0 {
                    let (coin, now) = (76 + (ms / 1_000 % 4) as u16, fl.h.tick());
                    fl.h.hands.dummy(
                        Coin(coin),
                        Side::Long,
                        Moment::Stick,
                        T0 + fl.h.ms(),
                        AT_100,
                        now,
                    );
                }
                fl.step();
            }
            let x = fl.x.borrow();
            let mut stuck = 0;
            for o in x.orders.iter().filter(|o| o.kind == 'e' && o.done == 0) {
                match o.ended {
                    Some(t) => rest.push(t - o.born),
                    None => stuck += 1,
                }
            }
            for &(_, coin, from) in &exit_at {
                left.push(x.flat[coin].map_or(99_999, |t| t - from as i64));
            }
            late_fill += x
                .orders
                .iter()
                .filter(|o| {
                    o.kind == 'e' && o.done == 0 && o.ended.is_some_and(|t| t - o.born > 1_100)
                })
                .count();
            let t: Vec<i64> = x
                .log
                .iter()
                .filter(|l| matches!(l.1, 'p' | 'd' | 'c' | 'q'))
                .map(|l| l.0)
                .collect();
            most = most.max(
                (0..t.len())
                    .map(|i| t[i..].partition_point(|&v| v < t[i] + 10_000))
                    .max()
                    .unwrap_or(0),
            );
            println!("H12 own stops {own}, dummies {dummies}, x{every}, held {hold} ms: messages in 10 s {most}; unfilled entries {} rested ms: mid {} p90 {} max {}, over 1.1 s {late_fill}, never ended {stuck}; {} lots left, flat after ms: mid {} p90 {} max {}", rest.len(), mid(&mut rest, 0.5), mid(&mut rest, 0.9), mid(&mut rest, 1.0), left.len(), mid(&mut left, 0.5), mid(&mut left, 0.9), mid(&mut left, 1.0));
            // an entry nobody fills is cancelled after its second, and a lot leaves when it is told to
            if every == 1 {
                assert_eq!((late_fill, stuck), (0, 0), "entries past 1.1 s");
                assert!(mid(&mut left, 1.0) <= 12, "a lot left late");
            }
        }
    }
}

/// From how many lots the shared budget is felt: all refused for 300 ms and for 2 s.
#[test]
#[ignore = "a table, by hand"]
fn h11_how_many_lots() {
    for long in [300i64, 2_000] {
        for n in [1usize, 2, 3, 4, 5, 6, 8, 10] {
            let f = VF {
                over: (0, long, 100),
                ..VF::default()
            };
            let r = vrun(n, 5, f, 40_000, false);
            println!("H11 overload {long} ms, {n} lots: two thirds sold ms {}, flat ms {}, messages in 10 s {}, done {}", r.main.iter().max().unwrap(), r.flat.iter().max().unwrap(), r.ten[1], r.done);
        }
    }
}

/// The price of a print on a held lot.
#[test]
#[ignore = "a table, by hand"]
fn h6_cost() {
    let mut r = held_ride();
    for (name, px) in [("above our price", 101), ("through our price", 99)] {
        let t = std::time::Instant::now();
        let at = r.h.at();
        for i in 0..20_000_000i64 {
            let p = Print {
                coin: Coin(0),
                px: std::hint::black_box(px * E8),
                qty: E8,
                t_ms: T0 + 1_000 + i / 10_000,
                id: 1,
                taker_buy: false,
            };
            r.lot
                .on_print(std::hint::black_box(&p), at, &mut r.ids, &mut r.out);
        }
        println!(
            "H6 a print of a held coin, {name}: {:.2} ns",
            t.elapsed().as_nanos() as f64 / 20e6
        );
    }
    println!(
        "H6 sizes: Told {} B, Lot {} B",
        std::mem::size_of::<Told>(),
        std::mem::size_of::<Lot>()
    );
}

/// Nothing refused, the stream within 90 ms: the digest of every byte sent, to lay beside the other build's.
#[test]
#[ignore = "a table, by hand"]
fn h4_calm_digests() {
    let mut all = 0u64;
    for seed in 1..=200u64 {
        for (stop, own) in [(false, false), (true, false), (true, true), (false, true)] {
            let f = VF {
                stop,
                own,
                late: 1 + seed % 90,
                part: if seed % 3 == 0 { 40 } else { 0 },
                rest_ms: 8,
                ..VF::default()
            };
            let r = vrun(2, seed, f, 9_000, false);
            assert!(r.done && r.zero, "{seed} {stop} {own}");
            println!("H4 {seed} {stop} {own} {:016x}", r.digest);
            all = all.rotate_left(5) ^ r.digest;
        }
    }
    println!("H4 all {all:016x}");
}

/// The worlds with own stops, the stops at the level and stood 0.5 % beyond it: every lot ends, nothing is left and nothing is
/// sold twice.
#[test]
fn stood_out_the_worlds_with_own_stops_end_flat() {
    for f in vworlds().into_iter().filter(|f| f.own) {
        for (stood, seed) in [0, 50]
            .into_iter()
            .flat_map(|o| (1..=4).map(move |s| (o, s)))
        {
            let r = vrun(2, seed, VF { stood, ..f }, 40_000, false);
            assert!(
                r.done && r.zero && r.books == 0,
                "{} {stood} {seed}",
                f.name
            );
        }
    }
}
