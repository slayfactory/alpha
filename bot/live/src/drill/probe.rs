//! The probe (В-410, `kb/task/TK-1129/mechanics.md`): five mechanics of the exchange asked with orders of 20 $ on one coin, five times
//! each, each answer written with the exchange's stamps and ours. It is a mode of the drill: the same roads (the maker, the record,
//! the `GET`s, the safety program's pulse), not the same hands: the hands put a stop of their own over every position and a countdown
//! over every resting order, which is what is being measured here.
//!
//! Never more than two orders' worth is open. It ends flat with no order of any kind left on the coin; every end, a broken one too,
//! goes through [`Probe::flatten`].

use super::{scrub, Around, Clock, Plan, Record};
use crate::live::Waited;
use crate::parse::fixed;
use alpha_bot::types::{Ns, Px, Qty, E8, NS_IN_MS};
use alpha_bot_hands::link::{Got, Link, Maker, Text, Want};
use alpha_bot_hands::pulse::{self, Pulse, Reply};
use alpha_bot_wire::recover;
use alpha_bot_wire::{Symbol, Writer};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Each question is asked this often.
const REPS: u32 = 5;
/// An answer is waited for this long.
const ANSWER_MS: i64 = 3_000;
/// A level one tick off is waited for this long, then the stop is put at the new price.
const TOUCH_MS: i64 = 5_000;
const TOUCH_TRIES: u32 = 2;
/// All pairs of trailing orders together are waited for this long; one pair may stand for the whole of it.
const TRAIL_ALL_MS: i64 = 75_000;
/// After the level is touched or an order is sent, the rest of its news.
const NEWS_MS: i64 = 1_500;
/// The probe's clock is checked against this: past it no new repetition starts.
const WHOLE_MS: i64 = 360_000;
/// The prints and books kept.
const KEPT_MS: i64 = 40_000;

/// One print of the coin.
#[derive(Clone, Copy, Debug)]
struct Print {
    /// The exchange's stamp of the trade, ms.
    t: i64,
    px: Px,
    /// The taker sold: the print is at the bid.
    sell: bool,
    /// When we read it.
    at: Ns,
}

/// The best bid and ask at a stamp of the exchange.
#[derive(Clone, Copy, Debug, Default)]
struct Book {
    t: i64,
    bid: Px,
    ask: Px,
}

/// One message of the account's stream.
struct Event {
    at: Ns,
    v: Value,
}

/// The answer to one of our requests over the order connections.
struct Answer {
    at: Ns,
    id: String,
    v: Value,
}

/// A request sent and its answer over an order connection.
struct Asked {
    cid: String,
    id: String,
    sent: Ns,
}

/// A conditional order as its `POST` was answered.
struct Algo {
    cid: String,
    status: u16,
    code: i64,
    sent: Ns,
    back: Ns,
}

impl Algo {
    fn taken(&self) -> bool {
        self.status == 200
    }

    fn word(&self) -> String {
        if self.taken() {
            "taken".into()
        } else {
            format!("refused {} code {}", self.status, self.code)
        }
    }
}

/// What a conditional order asks for.
#[derive(Clone, Copy)]
struct Cond<'a> {
    kind: &'a str,
    long: bool,
    buy: bool,
    trigger: Option<Px>,
    price: Option<Px>,
    callback: Option<&'a str>,
    activate: Option<Px>,
}

/// One order of the order road.
#[derive(Clone, Copy)]
struct Order<'a> {
    kind: &'a str,
    long: bool,
    buy: bool,
    qty: Qty,
    price: Option<Px>,
    tif: Option<&'a str>,
    price_match: Option<&'a str>,
}

pub struct Probe<M: Maker, P: Pulse, A: Around> {
    maker: M,
    pulse: P,
    around: A,
    signer: Writer,
    record: Rc<RefCell<Record>>,
    clock: Clock,
    plan: Plan,
    say: Box<dyn FnMut(&str)>,
    seats: [Option<M::Link>; 2],
    market: Option<M::Link>,
    user: Option<M::Link>,
    answers: Vec<Answer>,
    events: Vec<Event>,
    prints: VecDeque<Print>,
    books: VecDeque<Book>,
    /// What we hold by the stream's fills: long, short.
    held: [Qty; 2],
    /// Orders that may still add to a position: (client id, coins).
    openers: Vec<(String, Qty)>,
    n: u32,
    beaten: Ns,
    well: bool,
    /// Why nothing more is to be asked.
    dead: Option<String>,
    /// The account was flat at the start: what is on the coin now is the probe's to close.
    mine: bool,
    started: Ns,
}

fn number(v: &Value) -> Option<i64> {
    let t = v.as_str()?;
    let n = fixed(t.trim_start_matches('-').as_bytes(), &mut 0)?;
    Some(if t.starts_with('-') { -n } else { n })
}

fn dec(v: i64) -> String {
    format!("{}.{:08}", v / E8, v % E8)
}

fn stamped(t: Option<i64>) -> String {
    t.map_or_else(|| "-".into(), |t| t.to_string())
}

/// `b - a`, ms, or `-`.
fn since(a: Option<i64>, b: Option<i64>) -> String {
    a.zip(b)
        .map_or_else(|| "-".into(), |(a, b)| format!("{:+} ms", b - a))
}

fn micros(ns: Ns) -> String {
    format!("{} us", ns / 1_000)
}

fn median(mut v: Vec<i64>) -> String {
    v.sort_unstable();
    match (v.get(v.len() / 2), v.first(), v.last()) {
        (Some(m), Some(a), Some(b)) => format!("median {m} ({a} to {b}, n {})", v.len()),
        _ => "not measured".into(),
    }
}

/// How often each answer came: `5 x taken`, `3 x refused 400 code -4509, 2 x taken`.
fn tally(words: &[String]) -> String {
    let mut seen: Vec<(&String, u32)> = Vec::new();
    for w in words {
        match seen.iter_mut().find(|s| s.0 == w) {
            Some(s) => s.1 += 1,
            None => seen.push((w, 1)),
        }
    }
    let told: Vec<String> = seen.iter().map(|(w, n)| format!("{n} x {w}")).collect();
    if told.is_empty() {
        "not asked".into()
    } else {
        told.join(", ")
    }
}

impl<M, P, A> Probe<M, P, A>
where
    M: Maker,
    M::Link: Waited,
    P: Pulse,
    A: Around,
{
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        mut maker: M,
        pulse: P,
        around: A,
        signer: Writer,
        record: Rc<RefCell<Record>>,
        clock: Clock,
        plan: Plan,
        say: Box<dyn FnMut(&str)>,
    ) -> Probe<M, P, A> {
        maker.signer(signer.account());
        let started = clock();
        Probe {
            maker,
            pulse,
            around,
            signer,
            record,
            clock,
            plan,
            say,
            seats: [None, None],
            market: None,
            user: None,
            answers: Vec::new(),
            events: Vec::new(),
            prints: VecDeque::new(),
            books: VecDeque::new(),
            held: [0; 2],
            openers: Vec::new(),
            n: 0,
            beaten: 0,
            well: false,
            dead: None,
            mine: false,
            started,
        }
    }

    /// The five questions. `Err` = it could not go on, or could not end flat.
    pub fn run(&mut self) -> Result<(), String> {
        let asked = self.questions();
        if let Err(why) = &asked {
            self.tell(&format!("probe stopped: {why}"));
        }
        if !self.mine {
            self.tell("probe end: nothing was sent");
            return asked;
        }
        // the ids of one repetition are never asked again: the end is by the exchange's own lists
        self.dead = None;
        match self.flatten() {
            Ok(()) => self.tell("probe end: flat, no order and no conditional order on the coin"),
            Err(left) => {
                let line = format!("probe end: NOT FLAT, close by hand on the exchange: {left}");
                self.tell(&line);
                return Err(line);
            }
        }
        asked
    }

    fn questions(&mut self) -> Result<(), String> {
        self.account()?;
        self.connect()?;
        // the quick ones first, the ones that wait for the price last
        self.before_position()?;
        self.with_resting_entry()?;
        self.two_lines()?;
        self.price_match()?;
        self.fires_bare()?;
        self.fires_held()?;
        self.over_held()?;
        self.trailing()
    }

    // ---- the loop

    fn now(&self) -> Ns {
        (self.clock)()
    }

    fn ms(&self) -> u64 {
        u64::try_from(self.now() / NS_IN_MS).unwrap_or(0)
    }

    fn tell(&mut self, line: &str) {
        (self.say)(line);
        self.record.borrow_mut().add("line", line.as_bytes());
    }

    fn pump(&mut self) {
        while let Some(got) = self.maker.got() {
            match got {
                Got::Api(i, mut link) => {
                    let mut out = Vec::new();
                    self.signer.opening(self.ms(), &mut out);
                    self.record.borrow_mut().add("sent", &out);
                    if link.send(&out).is_ok() {
                        if let Some(seat) = self.seats.get_mut(i) {
                            *seat = Some(link);
                        }
                    }
                }
                // the market's is asked first and alone, the account's after it
                Got::Stream(link) if self.market.is_none() => self.market = Some(link),
                Got::Stream(link) => self.user = Some(link),
                Got::Failed(want, _) => self.dead = Some(format!("not connected: {want:?}")),
                Got::List(..) | Got::Rest { .. } | Got::Away { .. } => {}
            }
        }
        for i in 0..self.seats.len() {
            let Some(mut link) = self.seats.get_mut(i).and_then(Option::take) else {
                continue;
            };
            let mut got = Vec::new();
            let read = link.poll(|d| got.push(d.to_vec()));
            if let Some(seat) = self.seats.get_mut(i) {
                *seat = Some(link);
            }
            for d in got {
                self.answered(&d);
            }
            if read.is_err() {
                self.dead = Some("an order connection is lost".into());
            }
        }
        if let Some(mut link) = self.market.take() {
            let mut got = Vec::new();
            let read = link.poll(|d| got.push(d.to_vec()));
            self.market = Some(link);
            for d in got {
                self.printed(&d);
            }
            if read.is_err() {
                self.dead = Some("the market's stream is lost".into());
            }
        }
        if let Some(mut link) = self.user.take() {
            let mut got = Vec::new();
            let read = link.poll(|d| got.push(d.to_vec()));
            self.user = Some(link);
            for d in got {
                self.event(&d);
            }
            if read.is_err() {
                self.dead = Some("the account's stream is lost".into());
            }
        }
        self.beat();
    }

    /// The safety program's pulse, the coin named in every one.
    fn beat(&mut self) {
        while let Some(reply) = self.pulse.reply() {
            match reply {
                Reply::Well => self.well = true,
                Reply::Fired => self.dead = Some("the safety program has fired".into()),
            }
        }
        let now = self.now();
        if now - self.beaten < pulse::BEAT_NS {
            return;
        }
        let mut bytes = [0; pulse::BEAT_MAX];
        let coin = Symbol::new(self.plan.symbol.as_bytes());
        let (n, _) = pulse::write(&mut bytes, now, self.signer.start(), coin.into_iter());
        if let Some(b) = bytes.get(..n) {
            self.pulse.beat(b);
            self.beaten = now;
        }
    }

    fn idle(&mut self) {
        let mut fds = Vec::with_capacity(4);
        let links = self.seats.iter().chain([&self.market, &self.user]);
        for fd in links.flatten().filter_map(Waited::waited) {
            fds.push(libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            });
        }
        self.around.idle(&mut fds);
    }

    /// Reads until `done` or for `ms`.
    fn until(&mut self, ms: i64, mut done: impl FnMut(&Self) -> bool) -> bool {
        let end = self.now() + ms * NS_IN_MS;
        loop {
            self.pump();
            if done(self) {
                return true;
            }
            if self.now() >= end || self.dead.is_some() {
                return false;
            }
            self.idle();
        }
    }

    fn wait(&mut self, ms: i64) {
        self.until(ms, |_| false);
    }

    /// Waits the whole of `ms`, a connection lost or not: an order sent just before the loss has its time to match.
    fn sit(&mut self, ms: i64) {
        let end = self.now() + ms * NS_IN_MS;
        while self.now() < end {
            self.pump();
            self.idle();
        }
    }

    fn alive(&self) -> Result<(), String> {
        match &self.dead {
            Some(why) => Err(why.clone()),
            None => Ok(()),
        }
    }

    /// Whether one more repetition may start.
    fn time(&self) -> Result<bool, String> {
        self.alive()?;
        Ok(self.now() - self.started < WHOLE_MS * NS_IN_MS)
    }

    // ---- what is heard

    fn answered(&mut self, doc: &[u8]) {
        self.record.borrow_mut().add("reply", doc);
        let Ok(v) = serde_json::from_slice::<Value>(doc) else {
            return;
        };
        let Some(id) = v["id"].as_str().map(str::to_string) else {
            return;
        };
        let at = self.now();
        self.answers.push(Answer { at, id, v });
    }

    fn printed(&mut self, doc: &[u8]) {
        let Ok(v) = serde_json::from_slice::<Value>(doc) else {
            return;
        };
        let data = &v["data"];
        let at = self.now();
        let t = data["T"].as_i64().unwrap_or(0);
        match data["e"].as_str() {
            Some("trade") => {
                // an insurance or adl line has price 0
                if let Some(px) = number(&data["p"]).filter(|&p| p > 0) {
                    let sell = data["m"].as_bool() == Some(true);
                    self.prints.push_back(Print { t, px, sell, at });
                }
            }
            Some("bookTicker") => {
                let bid = number(&data["b"]).filter(|&p| p > 0);
                let ask = number(&data["a"]).filter(|&p| p > 0);
                if let Some((bid, ask)) = bid.zip(ask) {
                    self.books.push_back(Book { t, bid, ask });
                }
            }
            _ => {}
        }
        while self.prints.front().is_some_and(|p| t - p.t > KEPT_MS) {
            self.prints.pop_front();
        }
        while self.books.front().is_some_and(|b| t - b.t > KEPT_MS) {
            self.books.pop_front();
        }
    }

    fn event(&mut self, doc: &[u8]) {
        let Ok(v) = serde_json::from_slice::<Value>(doc) else {
            return;
        };
        if v["e"].as_str() == Some("ACCOUNT_UPDATE") || v["e"].as_str().is_none() {
            return;
        }
        self.record.borrow_mut().add("stream", doc);
        let o = &v["o"];
        let mine = o["s"].as_str() == Some(self.plan.symbol.as_str());
        if v["e"] == "ORDER_TRADE_UPDATE" && mine {
            if o["x"] == "TRADE" {
                let qty = number(&o["l"]).unwrap_or(0);
                let long = o["ps"] == "LONG";
                let adds = (o["S"] == "BUY") == long;
                if let Some(h) = self.held.get_mut(usize::from(!long)) {
                    *h += if adds { qty } else { -qty };
                }
            }
            if matches!(o["X"].as_str(), Some("FILLED" | "CANCELED" | "EXPIRED")) {
                let cid = o["c"].as_str().unwrap_or("");
                self.openers.retain(|p| p.0 != cid);
            }
        }
        let over = ["CANCELED", "REJECTED", "EXPIRED", "TRIGGERED", "FINISHED"];
        if v["e"] == "ALGO_UPDATE" && over.contains(&o["X"].as_str().unwrap_or("")) {
            let cid = o["caid"].as_str().unwrap_or("");
            self.openers.retain(|p| p.0 != cid);
        }
        let at = self.now();
        self.events.push(Event { at, v });
    }

    // ---- what was heard

    fn last(&self) -> Option<Print> {
        self.prints.back().copied()
    }

    fn book_now(&self) -> Book {
        self.books.back().copied().unwrap_or_default()
    }

    fn book_at(&self, t: i64) -> Book {
        let found = self.books.iter().rev().find(|b| b.t <= t);
        found.copied().unwrap_or_default()
    }

    fn answer(&self, id: &str) -> Option<&Answer> {
        self.answers.iter().find(|a| a.id == id)
    }

    /// The conditional order's states in the order they came: (state, stamp).
    fn states(&self, cid: &str) -> Vec<(String, i64)> {
        self.events
            .iter()
            .filter(|e| e.v["e"] == "ALGO_UPDATE" && e.v["o"]["caid"] == cid)
            .map(|e| {
                let o = &e.v["o"];
                let mut state = o["X"].as_str().unwrap_or("?").to_string();
                if let Some(why) = o["rm"].as_str().filter(|w| !w.is_empty()) {
                    state = format!("{state} ({why})");
                }
                (state, e.v["T"].as_i64().unwrap_or(0))
            })
            .collect()
    }

    fn state_t(&self, cid: &str, state: &str) -> Option<i64> {
        let found = self.states(cid).into_iter();
        found.filter(|s| s.0.starts_with(state)).map(|s| s.1).next()
    }

    fn path_of(&self, cid: &str) -> String {
        let states: Vec<String> = self.states(cid).into_iter().map(|s| s.0).collect();
        if states.is_empty() {
            "no word in the stream".into()
        } else {
            states.join(">")
        }
    }

    /// The matching engine's number of the order a conditional one has become.
    fn became(&self, cid: &str) -> Option<String> {
        self.events
            .iter()
            .filter(|e| e.v["e"] == "ALGO_UPDATE" && e.v["o"]["caid"] == cid)
            .filter_map(|e| {
                let ai = &e.v["o"]["ai"];
                let text = ai
                    .as_str()
                    .map(str::to_string)
                    .or_else(|| ai.as_i64().map(|n| n.to_string()));
                text.filter(|t| !t.is_empty() && t != "0")
            })
            .next()
    }

    /// The fills of an order, ours by its client id or a conditional one's by either name: (stamp, when read, order number).
    fn fills(&self, cid: &str) -> Vec<(i64, Ns, i64)> {
        let number = self.became(cid);
        self.events
            .iter()
            .filter(|e| e.v["e"] == "ORDER_TRADE_UPDATE" && e.v["o"]["x"] == "TRADE")
            .filter(|e| {
                let o = &e.v["o"];
                let i = o["i"].as_i64().map(|n| n.to_string());
                o["c"] == cid || number.is_some() && i == number
            })
            .map(|e| {
                let t = e.v["T"].as_i64().unwrap_or(0);
                (t, e.at, e.v["o"]["i"].as_i64().unwrap_or(0))
            })
            .collect()
    }

    // ---- what is asked

    fn next_id(&mut self, tag: &str) -> String {
        self.n += 1;
        format!("{tag}{}-{}", self.signer.start(), self.n)
    }

    fn open_coins(&self) -> Qty {
        let resting: Qty = self.openers.iter().map(|p| p.1).sum();
        self.held.iter().sum::<Qty>() + resting
    }

    /// Never more than two orders' worth.
    fn may_open(&mut self, cid: &str, qty: Qty) -> Result<(), String> {
        // after a lost connection or a firing nothing opens, in the middle of a repetition too
        self.alive()?;
        // a tenth over: one order is counted in coins at each send, and the price moves between two of them
        let one = self.size()?;
        let limit = 2 * one + one / 10;
        if self.open_coins() + qty > limit {
            return Err(format!(
                "this order would put more than two orders out ({} coins open)",
                dec(self.open_coins())
            ));
        }
        self.openers.push((cid.to_string(), qty));
        Ok(())
    }

    /// One order's coins at the last print.
    fn size(&self) -> Result<Qty, String> {
        let px = self.last().ok_or("no print of the coin yet")?.px;
        let qty = i128::from(self.plan.entry) * i128::from(E8) / i128::from(px);
        let step = i128::from(self.plan.step.max(1));
        match Qty::try_from(qty / step * step) {
            Ok(q) if q > 0 => Ok(q),
            _ => Err("the coin's step is coarser than one order".into()),
        }
    }

    fn down(&self, px: Px) -> Px {
        px / self.plan.tick * self.plan.tick
    }

    /// A price as the request writes it: the decimals of `unit`.
    fn written(v: i64, unit: i64) -> String {
        let mut out = Vec::new();
        alpha_bot_wire::num::put_dec(&mut out, v, alpha_bot_wire::num::decimals(unit));
        String::from_utf8_lossy(&out).into_owned()
    }

    fn params(&self, cid: &str, o: &Order<'_>) -> Vec<(&'static str, String, bool)> {
        let side = if o.buy { "BUY" } else { "SELL" };
        let position = if o.long { "LONG" } else { "SHORT" };
        let mut p = vec![
            ("newClientOrderId", cid.to_string(), true),
            ("positionSide", position.to_string(), true),
            ("quantity", Self::written(o.qty, self.plan.step), true),
            ("side", side.to_string(), true),
            ("symbol", self.plan.symbol.clone(), true),
            ("type", o.kind.to_string(), true),
        ];
        if let Some(px) = o.price {
            p.push(("price", Self::written(px, self.plan.tick), true));
        }
        if let Some(t) = o.tif {
            p.push(("timeInForce", t.to_string(), true));
        }
        if let Some(m) = o.price_match {
            p.push(("priceMatch", m.to_string(), true));
        }
        p
    }

    /// `order.place` as text.
    fn order_text(&self, id: &str, cid: &str, o: &Order<'_>) -> Vec<u8> {
        let p = self.params(cid, o);
        let p: Vec<(&str, &str, bool)> = p.iter().map(|p| (p.0, p.1.as_str(), p.2)).collect();
        let mut out = Vec::new();
        self.signer.any(id, "order.place", &p, self.ms(), &mut out);
        out
    }

    fn push(&mut self, seat: usize, text: &[u8]) -> Result<Ns, String> {
        let at = self.now();
        let link = self.seats.get_mut(seat).and_then(Option::as_mut);
        let link = link.ok_or("no order connection")?;
        link.send(text).map_err(|e| format!("send: {e}"))?;
        self.record.borrow_mut().add("sent", text);
        Ok(at)
    }

    /// An order over the first connection. Its answer is not waited for.
    fn order(&mut self, o: &Order<'_>) -> Result<Asked, String> {
        let cid = self.next_id("pb");
        if o.buy == o.long {
            self.may_open(&cid, o.qty)?;
        }
        let id = format!("w{cid}");
        let text = self.order_text(&id, &cid, o);
        let sent = self.push(0, &text)?;
        Ok(Asked { cid, id, sent })
    }

    /// The answer in one word: `200 NEW` or `code -5022`.
    fn word(&self, id: &str) -> String {
        let Some(a) = self.answer(id) else {
            return "no answer".into();
        };
        if a.v["status"] == 200 {
            format!("taken {}", a.v["result"]["status"].as_str().unwrap_or("?"))
        } else {
            format!("refused code {}", a.v["error"]["code"])
        }
    }

    fn settle(&mut self, id: &str) -> String {
        self.until(ANSWER_MS, |p| p.answer(id).is_some());
        self.word(id)
    }

    fn market(&mut self, long: bool, buy: bool, qty: Qty) -> Result<Asked, String> {
        self.order(&Order {
            kind: "MARKET",
            long,
            buy,
            qty,
            price: None,
            tif: None,
            price_match: None,
        })
    }

    /// A signed request over HTTPS: the status and the body.
    fn rest(
        &mut self,
        method: &str,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<(u16, Value), String> {
        let mut query = String::new();
        for (name, value) in params {
            query.push_str(&format!("{name}={value}&"));
        }
        let mut out = format!("{path}?{query}recvWindow=5000&").into_bytes();
        recover::stamp(self.signer.account(), self.ms(), &mut out);
        let signed = String::from_utf8(out).map_err(|e| e.to_string())?;
        let got = match method {
            "GET" => self.around.get(&signed),
            "POST" => self.around.post(&signed),
            _ => self.around.delete(&signed),
        };
        let (status, body) = got.map_err(|e| format!("{method} {path}: {e}"))?;
        let text = format!(
            "{method} {} {status} {}",
            scrub(&signed, ""),
            String::from_utf8_lossy(&body)
        );
        self.record.borrow_mut().add("rest", text.as_bytes());
        let body = serde_json::from_slice(&body).unwrap_or(Value::Null);
        self.pump();
        Ok((status, body))
    }

    fn list(&mut self, path: &str, params: &[(&str, String)]) -> Result<Vec<Value>, String> {
        let (status, body) = self.rest("GET", path, params)?;
        match body.as_array() {
            Some(rows) if status == 200 => Ok(rows.clone()),
            _ => Err(format!("{path} answered {status}: {body}")),
        }
    }

    fn of_coin(&self) -> [(&'static str, String); 1] {
        [("symbol", self.plan.symbol.clone())]
    }

    fn algo(&mut self, w: Cond<'_>, qty: Qty) -> Result<Algo, String> {
        let cid = self.next_id("pa");
        if w.buy == w.long {
            self.may_open(&cid, qty)?;
        }
        let side = if w.buy { "BUY" } else { "SELL" };
        let position = if w.long { "LONG" } else { "SHORT" };
        let mut p = vec![
            ("algoType", "CONDITIONAL".to_string()),
            ("clientAlgoId", cid.clone()),
            ("positionSide", position.to_string()),
            ("quantity", Self::written(qty, self.plan.step)),
            ("side", side.to_string()),
            ("symbol", self.plan.symbol.clone()),
            ("type", w.kind.to_string()),
            ("workingType", "CONTRACT_PRICE".to_string()),
        ];
        if let Some(t) = w.trigger {
            p.push(("triggerPrice", Self::written(t, self.plan.tick)));
        }
        if let Some(px) = w.price {
            p.push(("price", Self::written(px, self.plan.tick)));
        }
        if let Some(c) = w.callback {
            p.push(("callbackRate", c.to_string()));
        } else {
            p.push(("timeInForce", "GTC".to_string()));
        }
        if let Some(a) = w.activate {
            p.push(("activatePrice", Self::written(a, self.plan.tick)));
        }
        let sent = self.now();
        let (status, body) = self.rest("POST", "/fapi/v1/algoOrder", &p)?;
        let back = self.now();
        let code = body["code"].as_i64().unwrap_or(0);
        if status != 200 {
            self.openers.retain(|o| o.0 != cid);
        }
        Ok(Algo {
            cid,
            status,
            code,
            sent,
            back,
        })
    }

    fn stop_market(&mut self, trigger: Px, qty: Qty) -> Result<Algo, String> {
        self.algo(
            Cond {
                kind: "STOP_MARKET",
                long: true,
                buy: false,
                trigger: Some(trigger),
                price: None,
                callback: None,
                activate: None,
            },
            qty,
        )
    }

    fn drop_algo(&mut self, cid: &str) -> Result<(), String> {
        self.rest(
            "DELETE",
            "/fapi/v1/algoOrder",
            &[("clientAlgoId", cid.to_string())],
        )?;
        self.openers.retain(|o| o.0 != cid);
        Ok(())
    }

    fn listed(&mut self, cid: &str) -> Result<bool, String> {
        let coin = self.of_coin();
        let rows = self.list("/fapi/v1/openAlgoOrders", &coin)?;
        Ok(rows.iter().any(|r| r["clientAlgoId"] == cid))
    }

    /// (symbol, long?, coins) of everything the account holds.
    fn positions(&mut self) -> Result<Vec<(String, bool, Qty)>, String> {
        let rows = self.list("/fapi/v3/positionRisk", &[])?;
        let mut held = Vec::new();
        for r in &rows {
            let qty = number(&r["positionAmt"]).unwrap_or(0).abs();
            if qty != 0 {
                let name = r["symbol"].as_str().unwrap_or("?").to_string();
                held.push((name, r["positionSide"] == "LONG", qty));
            }
        }
        Ok(held)
    }

    /// Cancels every order and conditional order of the coin and closes what the exchange says is held of it.
    fn flatten(&mut self) -> Result<(), String> {
        let mut left = String::from("not looked at");
        for _ in 0..4 {
            let coin = self.of_coin();
            self.rest("DELETE", "/fapi/v1/algoOpenOrders", &coin)?;
            self.rest("DELETE", "/fapi/v1/allOpenOrders", &coin)?;
            self.sit(150);
            let held: Vec<_> = self
                .positions()?
                .into_iter()
                .filter(|h| h.0 == self.plan.symbol)
                .collect();
            let orders = self.list("/fapi/v1/openOrders", &coin)?.len();
            let algos = self.list("/fapi/v1/openAlgoOrders", &coin)?.len();
            if held.is_empty() && orders == 0 && algos == 0 {
                self.held = [0; 2];
                self.openers.clear();
                return Ok(());
            }
            left = format!(
                "{} positions, {orders} orders, {algos} conditional on {}",
                held.len(),
                self.plan.symbol
            );
            for (symbol, long, qty) in held {
                let cid = self.next_id("pc");
                let side = if long { "SELL" } else { "BUY" };
                let position = if long { "LONG" } else { "SHORT" };
                self.rest(
                    "POST",
                    "/fapi/v1/order",
                    &[
                        ("symbol", symbol),
                        ("side", side.to_string()),
                        ("positionSide", position.to_string()),
                        ("type", "MARKET".to_string()),
                        ("quantity", Self::written(qty, self.plan.step)),
                        ("newClientOrderId", cid),
                    ],
                )?;
            }
            self.sit(400);
        }
        Err(left)
    }

    // ---- the start

    fn account(&mut self) -> Result<(), String> {
        let (status, body) = self.rest("GET", "/fapi/v1/positionSide/dual", &[])?;
        if body["dualSidePosition"].as_bool() != Some(true) {
            return Err(format!(
                "the account is not in hedge mode ({status}): {body}"
            ));
        }
        let coin = self.of_coin();
        let config = self.list("/fapi/v1/symbolConfig", &coin)?;
        let row = config.first().cloned().unwrap_or(Value::Null);
        if row["leverage"].as_i64() != Some(super::LEVERAGE) || row["marginType"] != "CROSSED" {
            return Err(format!("set 10x cross on {}: {row}", self.plan.symbol));
        }
        if !self.positions()?.is_empty() {
            return Err("the account holds a position: stop the bot and be flat".into());
        }
        if !self.list("/fapi/v1/openOrders", &[])?.is_empty() {
            return Err("the account has an open order".into());
        }
        if !self.list("/fapi/v1/openAlgoOrders", &[])?.is_empty() {
            return Err("the account has a conditional order".into());
        }
        self.mine = true;
        Ok(())
    }

    /// The market's stream, both order connections, the account's stream, the safety program.
    fn connect(&mut self) -> Result<(), String> {
        let name = self.plan.symbol.to_lowercase();
        let path = format!("/public/stream?streams={name}@trade/{name}@bookTicker");
        let path = Text::new(path.as_bytes()).ok_or("the stream's path is too long")?;
        self.maker.want(Want::Stream(path));
        if !self.until(15_000, |p| p.last().is_some() && p.book_now().bid > 0) {
            return Err("no print and no book of the coin in 15 s".into());
        }
        self.maker.want(Want::Api(0));
        self.maker.want(Want::Api(1));
        if !self.until(15_000, |p| p.seats.iter().all(Option::is_some)) {
            return Err("the two order connections are not up".into());
        }
        let logged = |p: &Self| p.answers.iter().filter(|a| a.id == "l").count();
        if !self.until(ANSWER_MS, |p| logged(p) >= 2)
            || self.answers.iter().any(|a| a.v["status"] != 200)
        {
            return Err("the key was not taken on an order connection".into());
        }
        let mut out = Vec::new();
        self.signer.listen_key(&mut out);
        self.push(0, &out)?;
        self.until(ANSWER_MS, |p| p.answer("s").is_some());
        let key = self
            .answer("s")
            .and_then(|a| a.v["result"]["listenKey"].as_str().map(str::to_string))
            .ok_or("no listen key")?;
        let path = format!("/private/ws/{key}");
        let path = Text::new(path.as_bytes()).ok_or("the listen key is too long")?;
        self.maker.want(Want::Stream(path));
        if !self.until(15_000, |p| p.user.is_some()) {
            return Err("the account's stream is not up".into());
        }
        if self.pulse.guarded() && !self.until(3_000, |p| p.well) {
            return Err("the safety program does not answer".into());
        }
        let qty = self.size()?;
        let line = format!(
            "probe {}: one order {} coins, connections up, the clock offset {} ms",
            self.plan.symbol,
            dec(qty),
            self.plan.offset_ms
        );
        self.tell(&line);
        Ok(())
    }

    // ---- (a) before a position

    fn before_position(&mut self) -> Result<(), String> {
        for kind in ["STOP_MARKET", "STOP", "TAKE_PROFIT"] {
            let mut words = Vec::new();
            for rep in 1..=REPS {
                if !self.time()? {
                    break;
                }
                let px = self.last().ok_or("no print")?.px;
                let far = if kind == "TAKE_PROFIT" {
                    self.down(px / 100 * 104)
                } else {
                    self.down(px / 100 * 96)
                };
                let qty = self.size()?;
                let a = self.algo(
                    Cond {
                        kind,
                        long: true,
                        buy: false,
                        trigger: Some(far),
                        price: (kind != "STOP_MARKET").then_some(far),
                        callback: None,
                        activate: None,
                    },
                    qty,
                )?;
                let mut listed = false;
                if a.taken() {
                    self.until(NEWS_MS, |p| !p.states(&a.cid).is_empty());
                    listed = self.listed(&a.cid)?;
                    self.drop_algo(&a.cid)?;
                    self.until(NEWS_MS, |p| p.state_t(&a.cid, "CANCELED").is_some());
                }
                let line = format!(
                    "a1 {kind} #{rep} no position: {}, listed {listed}, stream {}, answered in {}, its stamp {}",
                    a.word(),
                    self.path_of(&a.cid),
                    micros(a.back - a.sent),
                    stamped(self.state_t(&a.cid, "NEW")),
                );
                self.tell(&line);
                words.push(a.word());
            }
            let line = format!(
                "RESULT a1: {kind} with a quantity before any position: {}",
                tally(&words)
            );
            self.tell(&line);
        }
        self.flatten()
    }

    fn with_resting_entry(&mut self) -> Result<(), String> {
        let (mut words, mut stayed) = (Vec::new(), Vec::new());
        for rep in 1..=REPS {
            if !self.time()? {
                break;
            }
            let px = self.last().ok_or("no print")?.px;
            let qty = self.size()?;
            let entry = self.order(&Order {
                kind: "LIMIT",
                long: true,
                buy: true,
                qty,
                price: Some(self.down(px / 100 * 97)),
                tif: Some("GTX"),
                price_match: None,
            })?;
            let low = self.down(px / 100 * 96);
            let stop = self.stop_market(low, qty)?;
            let first = self.settle(&entry.id);
            if stop.taken() {
                self.until(NEWS_MS, |p| !p.states(&stop.cid).is_empty());
            }
            let (cancel, _) = self.rest(
                "DELETE",
                "/fapi/v1/order",
                &[
                    ("symbol", self.plan.symbol.clone()),
                    ("origClientOrderId", entry.cid.clone()),
                ],
            )?;
            self.openers.retain(|o| o.0 != entry.cid);
            self.wait(1_000);
            let stays = stop.taken() && self.listed(&stop.cid)?;
            if stop.taken() {
                stayed.push(if stays { "stayed" } else { "went" }.to_string());
                if stays {
                    self.drop_algo(&stop.cid)?;
                }
            }
            let line = format!(
                "a2 #{rep} entry resting and stop in one ms: entry {first}, stop {} ({} after the entry), cancel of the entry {cancel}, \
                 the stop then {}, stream {}",
                stop.word(),
                micros(stop.sent - entry.sent),
                if stays { "stands" } else { "is not listed" },
                self.path_of(&stop.cid),
            );
            self.tell(&line);
            words.push(stop.word());
        }
        let line = format!(
            "RESULT a2: STOP_MARKET sent with a resting entry: {}; after the entry's cancel: {}",
            tally(&words),
            tally(&stayed)
        );
        self.tell(&line);
        self.flatten()
    }

    // ---- (a), (b): the level is touched

    /// A stop one tick under a print at the ask: the next sale at the bid touches it. `-2021` (the price has gone) is asked again.
    fn arm(&mut self, qty: Qty) -> Result<(Px, Algo), String> {
        let mut tries = 0;
        loop {
            let from = self.now();
            self.until(2_000, |p| p.last().is_some_and(|x| !x.sell && x.at > from));
            let trigger = self.last().ok_or("no print")?.px - self.plan.tick;
            let stop = self.stop_market(trigger, qty)?;
            tries += 1;
            if stop.code != -2021 || tries >= 4 {
                return Ok((trigger, stop));
            }
        }
    }

    /// The first print at or under the level that the stop could see: stamped after the stream's word that it was taken, or,
    /// without that word, read after its `POST` was answered.
    fn touch(&self, trigger: Px, stop: &Algo) -> Option<Print> {
        let taken = self.state_t(&stop.cid, "NEW");
        let seen = |p: &&Print| match taken {
            Some(t) => p.t > t,
            None => p.at >= stop.back,
        };
        let found = self.prints.iter().filter(seen).find(|p| p.px <= trigger);
        found.copied()
    }

    fn fires_bare(&mut self) -> Result<(), String> {
        let mut words = Vec::new();
        for rep in 1..=REPS {
            if !self.time()? {
                break;
            }
            let mut told = None;
            for _ in 0..TOUCH_TRIES {
                let qty = self.size()?;
                let (trigger, stop) = self.arm(qty)?;
                if !stop.taken() {
                    told = Some((format!("not taken: {}", stop.word()), String::new()));
                    break;
                }
                self.until(TOUCH_MS, |p| p.touch(trigger, &stop).is_some());
                let Some(print) = self.touch(trigger, &stop) else {
                    self.drop_algo(&stop.cid)?;
                    continue;
                };
                self.wait(NEWS_MS);
                let stands = self.listed(&stop.cid)?;
                let fills = self.fills(&stop.cid).len();
                let trig = self.state_t(&stop.cid, "TRIGGER");
                let word = if trig.is_none() && stands {
                    "touched, never fired, still stands".into()
                } else {
                    format!("{} with {fills} fills", self.path_of(&stop.cid))
                };
                let stamps = format!("print {} trigger {}", print.t, since(Some(print.t), trig));
                if stands {
                    self.drop_algo(&stop.cid)?;
                }
                told = Some((word, stamps));
                break;
            }
            let (word, stamps) =
                told.unwrap_or_else(|| ("level not touched".into(), String::new()));
            let line = format!("a3 #{rep} level touched with no position: {word} {stamps}");
            self.tell(&line);
            words.push(word);
            self.flatten()?;
        }
        let line = format!(
            "RESULT a3: STOP_MARKET touched with no position: {}",
            tally(&words)
        );
        self.tell(&line);
        Ok(())
    }

    /// (a) with a position, (b) the times, against our own sale on the same print. Reps 1 - 5 hold two orders, so that both sales
    /// can match; 6 and 7 hold one, so that the two race for the same coins.
    fn fires_held(&mut self) -> Result<(), String> {
        let (mut words, mut together, mut race) = (Vec::new(), Vec::new(), Vec::new());
        let (mut trig, mut theirs, mut ours) = (Vec::new(), Vec::new(), Vec::new());
        for rep in 1..=REPS + 2 {
            if !self.time()? {
                break;
            }
            let two = rep <= REPS;
            let mut told = None;
            for _ in 0..TOUCH_TRIES {
                let from = self.now();
                self.until(2_000, |p| p.last().is_some_and(|x| !x.sell && x.at > from));
                let qty = self.size()?;
                let mut trigger = self.last().ok_or("no print")?.px - self.plan.tick;
                let entry = self.market(true, true, qty)?;
                let mut stop = self.stop_market(trigger, qty)?;
                let apart = micros(stop.sent - entry.sent);
                if two {
                    self.market(true, true, qty)?;
                }
                let want = if two { 2 * qty } else { qty };
                together.push(stop.word());
                if !stop.taken() {
                    self.until(ANSWER_MS, |p| p.held[0] >= want);
                    let first = stop.word();
                    (trigger, stop) = self.arm(qty)?;
                    let line = format!(
                        "a4 #{rep} stop sent with its market entry: {first}; sent again after the fill: {}",
                        stop.word()
                    );
                    self.tell(&line);
                    if !stop.taken() {
                        told = Some(format!("not taken with a position: {}", stop.word()));
                        break;
                    }
                }
                self.until(TOUCH_MS, |p| p.touch(trigger, &stop).is_some());
                let Some(print) = self.touch(trigger, &stop) else {
                    self.flatten()?;
                    continue;
                };
                // on the same print: our own sale
                let sale = self.market(true, false, qty)?;
                let answered = self.settle(&sale.id);
                self.wait(NEWS_MS);
                let stop_fill = self.fills(&stop.cid).first().copied();
                let sale_fill = self.fills(&sale.cid).first().copied();
                let t_trigger = self.state_t(&stop.cid, "TRIGGER");
                let (a, b) = (stop_fill.map(|f| f.0), sale_fill.map(|f| f.0));
                let stands = self.listed(&stop.cid)?;
                let fired = if t_trigger.is_none() && stands {
                    "touched, never fired".into()
                } else {
                    self.path_of(&stop.cid)
                };
                let line = format!(
                    "b #{rep} ({} held) stop {apart} after the entry, level {}: print {} read {}, sale sent {} after reading it; \
                     trigger {}, stop's match {}, our sale's match {} (answer {answered}); stop: {fired}",
                    if two { "two orders" } else { "one order" },
                    dec(trigger),
                    print.t,
                    print.at / NS_IN_MS,
                    micros(sale.sent - print.at),
                    since(Some(print.t), t_trigger),
                    since(Some(print.t), a),
                    since(Some(print.t), b),
                );
                self.tell(&line);
                if two {
                    trig.extend(t_trigger.map(|t| t - print.t));
                    theirs.extend(a.map(|t| t - print.t));
                    ours.extend(b.map(|t| t - print.t));
                } else {
                    let coins = self.held[0];
                    race.push(format!(
                        "stop {}, our sale {}, long left {}",
                        if a.is_some() { "filled" } else { "did not" },
                        if b.is_some() { "filled" } else { "did not" },
                        dec(coins)
                    ));
                }
                told = Some(fired);
                break;
            }
            let word = told.unwrap_or_else(|| "level not touched".into());
            words.push(word);
            self.flatten()?;
        }
        for line in [
            format!("RESULT a4: STOP_MARKET with a position: {}; sent in the ms of its market entry: {}", tally(&words), tally(&together)),
            format!(
                "RESULT b: ms from the touching print (its stamp): trigger {}; stop's match {}; our own sale's match {}",
                median(trig),
                median(theirs),
                median(ours)
            ),
            format!("RESULT b-race, one order held: {}", tally(&race)),
        ] {
            self.tell(&line);
        }
        Ok(())
    }

    /// What a lot sold in part meets: a stop for twice what is held.
    fn over_held(&mut self) -> Result<(), String> {
        let (mut words, mut beside) = (Vec::new(), Vec::new());
        for rep in 1..=REPS {
            if !self.time()? {
                break;
            }
            let qty = self.size()?;
            let entry = self.market(true, true, qty)?;
            self.settle(&entry.id);
            self.until(ANSWER_MS, |p| p.held[0] >= qty);
            // the bot's spare of today, 10 % off and of the whole side: does a stop with a quantity stand beside it
            let spare = self.spare()?;
            let (trigger, stop) = self.arm(2 * qty)?;
            let mut word = format!("not taken: {}", stop.word());
            if stop.taken() {
                self.until(TOUCH_MS, |p| p.touch(trigger, &stop).is_some());
                if self.touch(trigger, &stop).is_some() {
                    self.wait(NEWS_MS);
                    let filled = self.fills(&stop.cid).len();
                    word = format!(
                        "{} with {filled} fills, long left {}",
                        self.path_of(&stop.cid),
                        dec(self.held[0])
                    );
                } else {
                    word = "level not touched".into();
                }
            }
            let line = format!(
                "b-over #{rep} the 10 % closePosition stop: {spare}; then a stop of twice what is held: {word}"
            );
            self.tell(&line);
            beside.push(format!("spare {spare}, second {}", stop.word()));
            words.push(word);
            self.flatten()?;
        }
        let line = format!(
            "RESULT b-over: STOP_MARKET for more than is held: {}",
            tally(&words)
        );
        self.tell(&line);
        let line = format!(
            "RESULT a5: a stop with a quantity beside the closePosition one: {}",
            tally(&beside)
        );
        self.tell(&line);
        Ok(())
    }

    /// The hands' spare stop of today on the long held: `closePosition`, 10 % under the last print.
    fn spare(&mut self) -> Result<String, String> {
        let px = self.last().ok_or("no print")?.px;
        let p = [
            ("algoType", "CONDITIONAL".to_string()),
            ("clientAlgoId", self.next_id("ps")),
            ("closePosition", "true".to_string()),
            ("positionSide", "LONG".to_string()),
            ("side", "SELL".to_string()),
            ("symbol", self.plan.symbol.clone()),
            (
                "triggerPrice",
                Self::written(self.down(px / 10 * 9), self.plan.tick),
            ),
            ("type", "STOP_MARKET".to_string()),
            ("workingType", "CONTRACT_PRICE".to_string()),
        ];
        let (status, body) = self.rest("POST", "/fapi/v1/algoOrder", &p)?;
        Ok(if status == 200 {
            "taken".into()
        } else {
            format!("refused {status} code {}", body["code"])
        })
    }

    // ---- (c) the trailing entry

    fn trail(
        &mut self,
        long: bool,
        rate: &str,
        activate: Option<Px>,
        qty: Qty,
    ) -> Result<Algo, String> {
        self.algo(
            Cond {
                kind: "TRAILING_STOP_MARKET",
                long,
                buy: long,
                trigger: None,
                price: None,
                callback: Some(rate),
                activate,
            },
            qty,
        )
    }

    fn trailing(&mut self) -> Result<(), String> {
        let (mut bare, mut with, mut words) = (None, None, Vec::new());
        for (rate, activate) in [
            ("0.1", false),
            ("0.05", false),
            ("0.01", false),
            ("0.1", true),
            ("0.05", true),
        ] {
            if !self.time()? {
                break;
            }
            let qty = self.size()?;
            let below = self.last().ok_or("no print")?.px - self.plan.tick;
            let a = self.trail(true, rate, activate.then_some(below), qty)?;
            if a.taken() {
                let slot = if activate { &mut with } else { &mut bare };
                *slot = Some(rate);
                self.drop_algo(&a.cid)?;
            }
            let how = if activate { "with" } else { "without" };
            words.push(format!("{rate} % {how} activatePrice: {}", a.word()));
        }
        let line = format!("RESULT c1: {}", words.join("; "));
        self.tell(&line);
        self.flatten()?;
        let Some((rate, activate)) = bare.map(|r| (r, false)).or(with.map(|r| (r, true))) else {
            self.tell("RESULT c2: no trailing order taken, nothing to wait for");
            return Ok(());
        };
        let back: f64 = rate.parse().unwrap_or(0.1);
        let (mut delays, mut fired) = (Vec::new(), 0);
        let from = self.now();
        for rep in 1..=REPS {
            if !self.time()? || self.now() - from >= TRAIL_ALL_MS * NS_IN_MS {
                break;
            }
            let qty = self.size()?;
            let px = self.last().ok_or("no print")?.px;
            let (under, over) = (px - self.plan.tick, px + self.plan.tick);
            let buy = self.trail(true, rate, activate.then_some(under), qty)?;
            let sell = self.trail(false, rate, activate.then_some(over), qty)?;
            let done =
                |p: &Self, c: &str| p.state_t(c, "TRIGGER").is_some() || !p.fills(c).is_empty();
            let left = TRAIL_ALL_MS - (self.now() - from) / NS_IN_MS;
            self.until(left, |p| done(p, &buy.cid) || done(p, &sell.cid));
            for (algo, long) in [(&buy, true), (&sell, false)] {
                let side = if long { "buy" } else { "sell" };
                if !algo.taken() {
                    let line = format!("c #{rep} {side}: {}", algo.word());
                    self.tell(&line);
                    continue;
                }
                if !done(self, &algo.cid) {
                    self.drop_algo(&algo.cid)?;
                    continue;
                }
                self.until(NEWS_MS, |p| !p.fills(&algo.cid).is_empty());
                fired += 1;
                let armed = self.state_t(&algo.cid, "NEW");
                let turn = armed.and_then(|t| self.turned(t, long, back));
                let fill = self.fills(&algo.cid).first().map(|f| f.0);
                delays.extend(turn.zip(fill).map(|(t, f)| f - t));
                let line = format!(
                    "c #{rep} {side} {rate} %: taken {}, turning print {}, trigger {}, match {}, stream {}",
                    stamped(armed),
                    stamped(turn),
                    since(turn, self.state_t(&algo.cid, "TRIGGER")),
                    since(turn, fill),
                    self.path_of(&algo.cid),
                );
                self.tell(&line);
            }
            self.flatten()?;
        }
        let line = format!(
            "RESULT c2: {fired} trailing entries fired; ms from the turning print to the match {}",
            median(delays)
        );
        self.tell(&line);
        Ok(())
    }

    /// The stamp of the first print `rate` % back from the extreme since `armed`: what a trailing order turns on, by our prints.
    fn turned(&self, armed: i64, long: bool, rate: f64) -> Option<i64> {
        let mut best: Option<Px> = None;
        for p in self.prints.iter().filter(|p| p.t >= armed) {
            let b = match best {
                Some(b) if long => b.min(p.px),
                Some(b) => b.max(p.px),
                None => p.px,
            };
            best = Some(b);
            let moved = if long { p.px - b } else { b - p.px };
            // a rate in percent of a price x 1e8: exact enough for a tick
            if moved as f64 >= b as f64 * rate / 100.0 {
                return Some(p.t);
            }
        }
        None
    }

    // ---- (d) priceMatch

    fn price_match(&mut self) -> Result<(), String> {
        for (how, tif) in [
            ("QUEUE", "GTX"),
            ("QUEUE", "GTC"),
            ("OPPONENT_5", "GTC"),
            ("OPPONENT_5", "GTX"),
        ] {
            let (mut words, mut moved, mut by_match, mut by_send) = (Vec::new(), 0, 0, 0);
            // the one that never takes is asked more often: the book must move while the order is in the queue
            let reps = if (how, tif) == ("QUEUE", "GTX") {
                4 * REPS
            } else {
                REPS
            };
            for rep in 1..=reps {
                if !self.time()? {
                    break;
                }
                // sent on a move of the bid: the next one is likeliest then
                let was = self.book_now().bid;
                self.until(1_000, |p| p.book_now().bid != was);
                let qty = self.size()?;
                let sent_book = self.book_now();
                let o = self.order(&Order {
                    kind: "LIMIT",
                    long: true,
                    buy: true,
                    qty,
                    price: None,
                    tif: Some(tif),
                    price_match: Some(how),
                })?;
                let word = self.settle(&o.id);
                self.wait(200);
                let got = self.answer(&o.id).map(|a| a.v["result"].clone());
                let got = got.unwrap_or(Value::Null);
                let price = number(&got["price"]).filter(|&p| p > 0);
                let price = price.or_else(|| self.price_told(&o.cid));
                let t = got["updateTime"].as_i64();
                let at_book = t.map(|t| self.book_at(t)).unwrap_or_default();
                // QUEUE joins our side, OPPONENT_5 takes the other one's fifth level: four ticks past its best on a full book
                let expect = |b: Book| {
                    if how == "QUEUE" {
                        b.bid
                    } else {
                        b.ask + 4 * self.plan.tick
                    }
                };
                let ticks = |p: Px, b: Book| (p - expect(b)) / self.plan.tick;
                let told = price.map_or_else(
                    || "no price".to_string(),
                    |p| {
                        format!(
                            "price {}, {} ticks from {how} of the book at our send, {} from the book at its stamp",
                            dec(p),
                            ticks(p, sent_book),
                            ticks(p, at_book)
                        )
                    },
                );
                if let Some(p) = price.filter(|_| expect(sent_book) != expect(at_book)) {
                    moved += 1;
                    by_match += u32::from(p == expect(at_book));
                    by_send += u32::from(p == expect(sent_book));
                }
                let line = format!(
                    "d {how} {tif} #{rep}: {word}; {told}; stamp {}, answer in {}",
                    stamped(t),
                    micros(self.answer(&o.id).map_or(0, |a| a.at - o.sent))
                );
                self.tell(&line);
                words.push(word);
                self.flatten()?;
            }
            let line = format!(
                "RESULT d: priceMatch {how} with {tif}: {}; the book moved between send and stamp in {moved}: price of the stamp's book \
                 {by_match}, of the send's {by_send}",
                tally(&words)
            );
            self.tell(&line);
        }
        Ok(())
    }

    /// The price the account's stream names for an order.
    fn price_told(&self, cid: &str) -> Option<Px> {
        self.events
            .iter()
            .filter(|e| e.v["e"] == "ORDER_TRADE_UPDATE" && e.v["o"]["c"] == cid)
            .find_map(|e| number(&e.v["o"]["p"]).filter(|&p| p > 0))
    }

    // ---- (e) one name, two connections

    fn two_lines(&mut self) -> Result<(), String> {
        for crossing in [false, true] {
            let (mut words, mut gaps, mut stamps) = (Vec::new(), Vec::new(), Vec::new());
            for rep in 1..=REPS {
                if !self.time()? {
                    break;
                }
                let qty = self.size()?;
                let px = self.book_now();
                let price = if crossing {
                    self.down(px.ask / 1_000 * 1_005)
                } else {
                    self.down(px.bid / 100 * 97)
                };
                let order = Order {
                    kind: "LIMIT",
                    long: true,
                    buy: true,
                    qty,
                    price: Some(price),
                    tif: Some(if crossing { "GTC" } else { "GTX" }),
                    price_match: None,
                };
                let cid = self.next_id("pb");
                // both may be taken: two orders' worth
                self.may_open(&cid, 2 * qty)?;
                let (one, two) = (format!("ea{cid}"), format!("eb{cid}"));
                let first = self.order_text(&one, &cid, &order);
                let second = self.order_text(&two, &cid, &order);
                let t1 = self.push(0, &first)?;
                let t2 = self.push(1, &second)?;
                let (a, b) = (self.settle(&one), self.settle(&two));
                self.wait(300);
                let resting = {
                    let coin = self.of_coin();
                    let rows = self.list("/fapi/v1/openOrders", &coin)?;
                    rows.iter()
                        .filter(|r| r["clientOrderId"] == cid.as_str())
                        .count()
                };
                let mut numbers: Vec<i64> = self.fills(&cid).iter().map(|f| f.2).collect();
                numbers.sort_unstable();
                numbers.dedup();
                let orders = if crossing { numbers.len() } else { resting };
                let back = |p: &Self, id: &str| p.answer(id).map(|x| x.at);
                let gap = back(self, &one).zip(back(self, &two));
                let gap = gap.map(|(x, y)| (y - x) / 1_000);
                let stamp = |p: &Self, id: &str| {
                    p.answer(id)
                        .and_then(|x| x.v["result"]["updateTime"].as_i64())
                };
                let (s1, s2) = (stamp(self, &one), stamp(self, &two));
                gaps.extend(gap);
                stamps.extend(s1.zip(s2).map(|(x, y)| y - x));
                let line = format!(
                    "e {} #{rep}: first {a}, second {b}; sent {} apart, answers {} us apart, stamps {} {}; {orders} orders under \
                     one name, long {}",
                    if crossing { "crossing" } else { "resting" },
                    micros(t2 - t1),
                    gap.map_or_else(|| "-".into(), |g| g.to_string()),
                    stamped(s1),
                    stamped(s2),
                    dec(self.held[0])
                );
                self.tell(&line);
                words.push(format!("first {a}, second {b}, {orders} orders"));
                self.flatten()?;
            }
            let line = format!(
                "RESULT e: one client id on both connections, {}: {}; answers second minus first, us: {}; stamps second minus first, \
                 ms: {}",
                if crossing { "crossing the book" } else { "resting" },
                tally(&words),
                median(gaps),
                median(stamps)
            );
            self.tell(&line);
        }
        Ok(())
    }
}
