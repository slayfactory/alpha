//! A made exchange on loopback for the built binaries: HTTPS lists, the feed, the order road, the account's stream, the
//! archive; its own count of orders and positions judges. The verifier's (`tk1129-verifier-2027-01-01-join.md`), wall clock.

#![allow(dead_code)]

use crate::fake::Exchange;
use alpha_bot::types::E8;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TICK: i64 = 1_000;
#[derive(Clone)]
struct C {
    name: String,
    tick: i64,
    kind: &'static str,
    under: &'static str,
    quote: &'static str,
    onboard: i64,
    status: &'static str,
    lev: i64,
    cross: bool,
    id: u64,
    blow: i64,
    at: usize,
    skip: u64,
}
pub struct W {
    x: Exchange,
    coins: Vec<C>,
    shift: i64,
    hedge: bool,
    subs: Vec<Sender<Arc<Vec<u8>>>>,
    /// A connection of the feed is sent only what it has asked for, as the exchange does.
    only_asked: bool,
    mute: i64,
    jam: i64,
    held: Vec<Arc<Vec<u8>>>,
    archive: bool,
    rest: HashMap<String, u64>,
    rest_slow: i64,
    lines: Vec<String>,
    feed_ms: i64,
    time_off: bool,
    most_open: usize,
    late: i64,
    queue: std::collections::VecDeque<(i64, Arc<Vec<u8>>)>,
    seen: usize,
}
pub type S = Arc<Mutex<W>>;
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn wall() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
fn dec(v: i64) -> String {
    format!("{}.{:08}", v / E8, v % E8)
}
/// Spec 17's trade in steps, ms after the whole minute + 1 s (the entry has 7 ms more to arrive than in the told tape).
const TOLD: &[(i64, i64, bool)] = &[
    (-14, 99_000, true),
    (-1, 102_350, true),
    (0, 103_510, true),
    (1, 103_530, true),
    (1, 96_600, false),
    (10, 104_000, true),
    (11, 104_060, true),
    (12, 104_130, true),
    (15, 104_338, true),
    (17, 104_487, true),
    (23, 100_187, false),
    (27, 100_100, false),
    (41, 100_100, false),
];
fn told(k: usize) -> Option<(i64, i64, bool)> {
    if let Some(t) = TOLD.get(k) {
        return Some(*t);
    }
    let n = (k - TOLD.len()) as i64;
    let t = 60 + 250 * n;
    if t > 17_000 {
        return None;
    }
    let mut px = 100_000;
    for i in 0..n {
        px = if 53_250 + 250 * i < 56_600 {
            px - 380
        } else {
            (px + 150).min(96_600)
        };
    }
    Some((t, px, (53_250 + 250 * n) % 500 == 0))
}
fn coin(name: &str) -> C {
    C {
        name: name.into(),
        tick: TICK,
        kind: "PERPETUAL",
        under: "COIN",
        quote: "USDT",
        onboard: 1_600_000_000_000,
        status: "TRADING",
        lev: 10,
        cross: true,
        id: 0,
        blow: 0,
        at: 0,
        skip: 0,
    }
}
fn text(payload: &str) -> Vec<u8> {
    let mut out = vec![0x81];
    if payload.len() < 126 {
        out.push(payload.len() as u8)
    } else if payload.len() < 65_536 {
        out.push(126);
        out.extend((payload.len() as u16).to_be_bytes())
    } else {
        out.push(127);
        out.extend((payload.len() as u64).to_be_bytes())
    }
    out.extend(payload.as_bytes());
    out
}
impl W {
    fn now(&self) -> i64 {
        wall() + self.shift
    }
    fn info(&self) -> String {
        let rows: Vec<String> = self.coins.iter().map(|c| format!(r#"{{"symbol":"{}","contractType":"{}","underlyingType":"{}","quoteAsset":"{}","status":"{}","deliveryDate":4133404800000,"onboardDate":{},"filters":[{{"filterType":"PRICE_FILTER","tickSize":"{}"}},{{"filterType":"LOT_SIZE","stepSize":"0.1"}},{{"filterType":"MIN_NOTIONAL","notional":"5"}},{{"filterType":"MARKET_LOT_SIZE","maxQty":"1000000"}}]}}"#, c.name, c.kind, c.under, c.quote, c.status, c.onboard, dec(c.tick))).collect();
        format!(r#"{{"symbols":[{}]}}"#, rows.join(","))
    }
    fn say(&mut self, l: String) {
        let t = self.now();
        self.lines.push(format!("{t} {l}"));
    }
    /// One turn of the made market.
    fn turn(&mut self) {
        let now = self.now();
        if now <= self.x.now {
            return;
        }
        let from = self.x.now.max(now - 50);
        for t in from + 1..=now {
            self.x.advance(t);
            if t < self.mute {
                continue;
            }
            let mut out: Vec<(usize, i64, bool)> = Vec::new();
            for (i, c) in self.coins.iter_mut().enumerate() {
                let telling = c.blow > 0 && t >= c.blow - 100;
                if !telling && (t + 7 * i as i64) % self.feed_ms == 0 {
                    // both sides of the book are gone through, so that a drill's entries fill
                    let side = if (t + 7 * i as i64) / self.feed_ms % 2 == 0 {
                        3
                    } else {
                        -3
                    };
                    out.push((i, 98_501 + side, side > 0));
                }
                while c.blow > 0 && telling {
                    let Some((ms, px, buy)) = told(c.at) else {
                        c.blow = 0;
                        break;
                    };
                    if c.blow + ms > t {
                        break;
                    }
                    out.push((i, px, buy));
                    c.at += 1;
                }
            }
            for (i, px, buy) in out {
                self.x.print(i, px * TICK);
                let c = &mut self.coins[i];
                c.id += 1 + std::mem::take(&mut c.skip);
                let f = Arc::new(text(&format!(
                    r#"{{"stream":"{}@trade","data":{{"e":"trade","E":{t},"T":{t},"s":"{}","t":{},"p":"{}","q":"1000","X":"MARKET","m":{}}}}}"#,
                    c.name.to_lowercase(),
                    c.name,
                    c.id,
                    dec(px * TICK),
                    !buy
                )));
                if self.late > 0 {
                    self.queue.push_back((t + self.late, f));
                } else {
                    self.held.push(f);
                }
            }
        }
        while self.queue.front().is_some_and(|q| q.0 <= now) {
            let q = self.queue.pop_front().unwrap();
            self.held.push(q.1);
        }
        if now >= self.jam {
            for f in std::mem::take(&mut self.held) {
                self.subs.retain(|s| s.send(f.clone()).is_ok());
            }
        }
        while self.seen < self.x.orders.len() {
            let o = &self.x.orders[self.seen];
            let l = format!(
                "ORDER {} {} {} {} px {} qty {} {}",
                o.client,
                self.coins[o.coin].name,
                if o.long { "L" } else { "S" },
                if o.buy == o.long { "ENTRY" } else { "close" },
                o.px,
                o.qty,
                o.status
            );
            self.say(l);
            self.seen += 1;
        }
        self.most_open = self.most_open.max(
            self.x
                .orders
                .iter()
                .rev()
                .take(64)
                .filter(|o| o.open())
                .count(),
        );
    }
    fn http(&mut self, method: &str, path: &str) -> (u16, String) {
        let (p, q) = path.split_once('?').unwrap_or((path, ""));
        *self.rest.entry(format!("{method} {p}")).or_default() += 1;
        let par = |k: &str| {
            q.split('&')
                .find_map(|x| x.strip_prefix(k)?.strip_prefix('='))
                .unwrap_or("")
                .to_string()
        };
        let now = self.now();
        if method != "GET" {
            self.say(format!(
                "REST {method} {}",
                path.split("&signature").next().unwrap_or(path)
            ));
        }
        let i = self.coins.iter().position(|c| c.name == par("symbol"));
        match (method, p) {
            ("GET", "/fapi/v1/time") => (200, format!(r#"{{"serverTime":{now}}}"#)),
            ("GET", "/fapi/v1/exchangeInfo") => (200, self.info()),
            ("GET", "/fapi/v1/klines") => {
                let m = now / 60_000 * 60_000;
                let rows: Vec<String> = (0..241).rev().map(|k| { let o = m - k * 60_000; format!(r#"[{o},"0.98501","0.98501","0.98501","0.98501","9",{},"9",5,"1","1","0"]"#, o + 59_999) }).collect();
                (200, format!("[{}]", rows.join(",")))
            }
            // the later the coin, the fewer its trades
            ("GET", "/fapi/v1/ticker/24hr") => (200, format!("[{}]", self.coins.iter().enumerate().map(|(i, c)| format!(r#"{{"symbol":"{}","count":{}}}"#, c.name, 1_000 - i)).collect::<Vec<_>>().join(","))),
            ("GET", "/fapi/v1/ticker/price") => (200, format!("[{}]", self.coins.iter().map(|c| format!(r#"{{"symbol":"{}","price":"0.98501"}}"#, c.name)).collect::<Vec<_>>().join(","))),
            // the book stands round the last print, two ticks a side
            ("GET", "/fapi/v1/ticker/bookTicker") => {
                let last = self.x.last[i.unwrap_or(0)];
                (200, format!(r#"{{"symbol":"{}","bidPrice":"{}","askPrice":"{}"}}"#, par("symbol"), dec(last - 2 * TICK), dec(last + 2 * TICK)))
            }
            ("GET", "/fapi/v1/positionSide/dual") => (200, format!(r#"{{"dualSidePosition":{}}}"#, self.hedge)),
            ("POST", "/fapi/v1/positionSide/dual") => { self.hedge = par("dualSidePosition") == "true"; (200, r#"{"code":200,"msg":"success"}"#.into()) }
            ("POST", "/fapi/v1/leverage") => { if let Some(i) = i { self.coins[i].lev = par("leverage").parse().unwrap_or(0); } (200, "{}".into()) }
            ("POST", "/fapi/v1/marginType") => { if let Some(i) = i { self.coins[i].cross = par("marginType") == "CROSSED"; } (200, r#"{"code":200,"msg":"success"}"#.into()) }
            ("GET", "/fapi/v1/leverageBracket") => (200, format!("[{}]", self.coins.iter().map(|c| format!(r#"{{"symbol":"{}","brackets":[{{"initialLeverage":50}}]}}"#, c.name)).collect::<Vec<_>>().join(","))),
            ("GET", "/fapi/v1/symbolConfig") => (200, format!("[{}]", self.coins.iter().filter(|c| par("symbol").is_empty() || par("symbol") == c.name).map(|c| format!(r#"{{"symbol":"{}","marginType":"{}","isAutoAddMargin":"false","leverage":{},"maxNotionalValue":"1000000"}}"#, c.name, if c.cross { "CROSSED" } else { "ISOLATED" }, c.lev)).collect::<Vec<_>>().join(","))),
            ("GET", "/fapi/v3/balance") => (200, r#"[{"asset":"USDT","availableBalance":"100.0"}]"#.into()),
            _ if p.starts_with("/data/") => {
                if !self.archive { return (404, "none".into()); }
                (200, "ZIP".into())
            }
            _ => { let (method, path) = (method.to_string(), path.to_string()); self.x.rest(&method, &path) }
        }
    }
}
fn zip() -> Vec<u8> {
    let mut csv = String::from(
        "agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n",
    );
    for i in 0..200 {
        csv += &format!("{i},0.98{:03},1,1,1,1,true\n", 400 + (i * 7) % 90);
    }
    let b = csv.as_bytes();
    let mut z = Vec::new();
    z.extend(b"PK\x03\x04");
    z.extend([0; 22]);
    z.extend(1u16.to_le_bytes());
    z.extend(0u16.to_le_bytes());
    z.push(b'a');
    z.extend(b);
    let dir = z.len() as u32;
    z.extend(b"PK\x01\x02");
    z.extend([0; 6]);
    z.extend(0u16.to_le_bytes());
    z.extend([0; 8]);
    z.extend((b.len() as u32).to_le_bytes());
    z.extend((b.len() as u32).to_le_bytes());
    z.extend(1u16.to_le_bytes());
    z.extend([0; 12]);
    z.extend(0u32.to_le_bytes());
    z.push(b'a');
    z.extend(b"PK\x05\x06");
    z.extend([0; 8]);
    z.extend(0u32.to_le_bytes());
    z.extend(dir.to_le_bytes());
    z.extend([0; 2]);
    z
}
struct Nb {
    tls: ServerConnection,
    sock: TcpStream,
    buf: Vec<u8>,
}
impl Nb {
    /// `false` = the peer is gone.
    fn pull(&mut self) -> io::Result<bool> {
        let mut any = false;
        loop {
            match self.tls.read_tls(&mut self.sock) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(_) => {
                    self.tls.process_new_packets().map_err(io::Error::other)?;
                    any = true;
                    let mut b = [0u8; 16_384];
                    loop {
                        match self.tls.reader().read(&mut b) {
                            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                            Ok(n) => self.buf.extend(&b[..n]),
                            Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                            Err(e) => return Err(e),
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        self.flush()?;
        Ok(any)
    }
    fn flush(&mut self) -> io::Result<()> {
        while self.tls.wants_write() {
            match self.tls.write_tls(&mut self.sock) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_micros(50))
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    fn send(&mut self, b: &[u8]) -> io::Result<()> {
        self.tls.writer().write_all(b)?;
        self.flush()
    }
    fn head(&mut self) -> io::Result<Option<String>> {
        let Some(at) = self.buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            return Ok(None);
        };
        let h: Vec<u8> = self.buf.drain(..at + 4).collect();
        Ok(Some(String::from_utf8_lossy(&h).into_owned()))
    }
    fn frame(&mut self) -> Option<(u8, Vec<u8>)> {
        let b = &self.buf;
        if b.len() < 6 {
            return None;
        }
        let (mut n, mut at) = (usize::from(b[1] & 0x7f), 2);
        if n == 126 {
            n = usize::from(u16::from_be_bytes([b[2], b[3]]));
            at = 4;
        } else if n == 127 {
            n = u64::from_be_bytes(b.get(2..10)?.try_into().ok()?) as usize;
            at = 10;
        }
        if b.len() < at + 4 + n {
            return None;
        }
        let mask = [b[at], b[at + 1], b[at + 2], b[at + 3]];
        let op = b[0] & 15;
        let body = b[at + 4..at + 4 + n]
            .iter()
            .enumerate()
            .map(|(i, v)| v ^ mask[i % 4])
            .collect();
        self.buf.drain(..at + 4 + n);
        Some((op, body))
    }
}
fn serve(s: S, sock: TcpStream, config: Arc<ServerConfig>) -> io::Result<()> {
    sock.set_nodelay(true)?;
    sock.set_nonblocking(true)?;
    let mut c = Nb {
        tls: ServerConnection::new(config).map_err(io::Error::other)?,
        sock,
        buf: Vec::new(),
    };
    let nap = || std::thread::sleep(Duration::from_micros(150));
    let head = loop {
        if !c.pull()? {
            nap();
        }
        let Some(h) = c.head()? else { continue };
        if h.contains("pgrade: websocket") {
            break h;
        }
        let mut words = h.split_whitespace();
        let (method, path) = (
            words.next().unwrap_or("").to_string(),
            words.next().unwrap_or("").to_string(),
        );
        let slow = lock(&s).rest_slow;
        if slow > 0 && !path.starts_with("/fapi/v1/time") {
            std::thread::sleep(Duration::from_millis(slow as u64));
        }
        let public = [
            "/fapi/v1/time",
            "/fapi/v1/exchangeInfo",
            "/fapi/v1/klines",
            "/fapi/v1/ticker/",
        ];
        let good = if path.starts_with("/fapi/") && !public.iter().any(|p| path.starts_with(p)) {
            crate::made_key::check_head(&h, &path)
                .and_then(|()| crate::made_key::check_rest(&path, wall()))
        } else {
            Ok(())
        };
        let (status, body) = match good {
            Ok(()) => lock(&s).http(&method, &path),
            Err(code) => (401, format!(r#"{{"code":{code},"msg":"made"}}"#)),
        };
        let body = if body == "ZIP" {
            zip()
        } else {
            body.into_bytes()
        };
        let mut out = format!(
            "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nX-MBX-USED-WEIGHT-1M: 1\r\n\r\n",
            body.len()
        )
        .into_bytes();
        out.extend(body);
        c.send(&out)?;
    };
    c.send(
        b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n",
    )?;
    let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
    lock(&s).say(format!("WS {}", path.chars().take(24).collect::<String>()));
    if path.contains("ws-fapi") {
        let conn = lock(&s).x.connect();
        loop {
            let mut any = c.pull()?;
            while let Some((op, body)) = c.frame() {
                any = true;
                match op {
                    1 => {
                        let mut w = lock(&s);
                        w.turn();
                        w.x.send(conn, &String::from_utf8_lossy(&body));
                        let t = w.x.now;
                        w.x.advance(t);
                    }
                    9 => {
                        let mut f = vec![0x8a, body.len() as u8];
                        f.extend(&body);
                        c.send(&f)?;
                    }
                    8 => return Ok(()),
                    _ => {}
                }
            }
            let got = {
                let mut w = lock(&s);
                w.turn();
                w.x.receive(conn)
            };
            let Some(got) = got else { return Ok(()) };
            for t in got {
                any = true;
                c.send(&text(&t))?;
            }
            if !any {
                nap();
            }
        }
    } else if path.starts_with("/public/stream") {
        let (tx, rx): (Sender<Arc<Vec<u8>>>, Receiver<_>) = channel();
        let mut tx = Some(tx);
        let mut asked: Vec<Vec<u8>> = Vec::new();
        loop {
            let mut any = c.pull()?;
            while let Some((op, body)) = c.frame() {
                match op {
                    1 => {
                        let words = String::from_utf8_lossy(&body);
                        let streams = words.split('"').filter(|w| w.ends_with("@trade"));
                        asked.extend(streams.map(|w| format!(r#""stream":"{w}""#).into_bytes()));
                        c.send(&text(r#"{"result":null,"id":1}"#))?;
                        if let Some(tx) = tx.take() {
                            lock(&s).subs.push(tx);
                        }
                    }
                    9 => {
                        let mut f = vec![0x8a, body.len() as u8];
                        f.extend(&body);
                        c.send(&f)?;
                    }
                    8 => return Ok(()),
                    _ => {}
                }
            }
            loop {
                match rx.try_recv() {
                    Ok(f) => {
                        any = true;
                        let mine = |s: &Vec<u8>| f.windows(s.len()).any(|w| w == s);
                        if !lock(&s).only_asked || asked.iter().any(mine) {
                            c.send(&f)?;
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) if tx.is_none() => {
                        return Ok(())
                    }
                    Err(_) => break,
                }
            }
            if !any {
                nap();
            }
        }
    } else {
        lock(&s).x.open_stream();
        loop {
            let mut any = c.pull()?;
            while let Some((op, body)) = c.frame() {
                if op == 9 {
                    let mut f = vec![0x8a, body.len() as u8];
                    f.extend(&body);
                    c.send(&f)?;
                } else if op == 1 {
                    c.send(&text(r#"{"result":[],"id":1}"#))?;
                } else if op == 8 {
                    return Ok(());
                }
            }
            let got = lock(&s).x.events();
            let Some(got) = got else { return Ok(()) };
            for t in got {
                any = true;
                c.send(&text(&t))?;
            }
            if !any {
                nap();
            }
        }
    }
}

/// Listens on loopback; `dir/cert.der` is the one certificate to trust. Returns the port and the exchange.
pub fn start(dir: &std::path::Path, coins: usize) -> (u16, S) {
    let made =
        rcgen::generate_simple_self_signed(vec!["127.0.0.1".into(), "localhost".into()]).unwrap();
    std::fs::write(dir.join("cert.der"), made.cert.der()).unwrap();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap();
    let config = Arc::new(
        config
            .with_no_client_auth()
            .with_single_cert(vec![made.cert.der().clone()], key)
            .unwrap(),
    );
    let coins: Vec<C> = (0..coins).map(|i| coin(&format!("C{i:03}USDT"))).collect();
    let mut x = Exchange::new(coins.iter().map(|c| c.name.clone()).collect(), 1);
    x.road = 0;
    x.half = 2 * TICK;
    x.now = wall();
    let s: S = Arc::new(Mutex::new(W {
        x,
        coins,
        shift: 0,
        hedge: true,
        subs: vec![],
        only_asked: false,
        mute: 0,
        jam: 0,
        held: vec![],
        archive: true,
        rest: HashMap::new(),
        rest_slow: 0,
        lines: vec![],
        feed_ms: 100,
        time_off: false,
        most_open: 0,
        late: 0,
        queue: Default::default(),
        seen: 0,
    }));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let turned = s.clone();
    std::thread::spawn(move || loop {
        lock(&turned).turn();
        std::thread::sleep(Duration::from_micros(200));
    });
    let served = s.clone();
    std::thread::spawn(move || {
        for sock in listener.incoming().flatten() {
            let (s, config) = (served.clone(), config.clone());
            std::thread::spawn(move || drop(serve(s, sock, config)));
        }
    });
    (port, s)
}

/// Coin `i` is no crypto contract from here on, and the feed sends a connection only what it asked for.
pub fn not_ours(s: &S, i: usize) {
    let mut w = lock(s);
    w.only_asked = true;
    if let Some(c) = w.coins.get_mut(i) {
        c.under = "EQUITY";
    }
}

/// From here on a feed's connection is sent only what it asked for.
pub fn only_asked(s: &S) {
    lock(s).only_asked = true;
}

/// The feed's first connection still standing is cut.
pub fn cut_first(s: &S) {
    let mut w = lock(s);
    if !w.subs.is_empty() {
        w.subs.remove(0);
    }
}

pub fn flat(s: &S) -> bool {
    lock(s).x.flat()
}
