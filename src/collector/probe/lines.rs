//! TK-1125, В-378: the two request lines (public, unsigned, no order endpoint) and the raw-trade stream that starts a burst. The stream is `@trade`, not
//! `@aggTrade`: the exchange sends aggregates in batches (event time up to 150 ms behind the trade, measured 26.12), raw prints at once.

use std::fs::File;
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tungstenite::{Error as WsError, Message, WebSocket};

use super::trigger::{BurstGate, Detector, RateGuard};
use super::wire::{self, OpenError, Tls};
use super::{now_ms, now_ns, Shared};
use std::io::{Read, Write};

/// Requests of one burst, spread over one second.
pub const BURST_N: u32 = 20;
pub const BURST_STEP: Duration = Duration::from_millis(50);
/// Hard cap per line: 2 a second is 120 a minute, at most 6 bursts add 120; above this nothing leaves.
pub const CAP_PER_MIN: usize = 300;
/// The exchange's own count of the IP's weight (limit 2 400 a minute): past this the line waits for the next minute.
const WEIGHT_BACKOFF: i64 = 1_200;
const TIMEOUT: Duration = Duration::from_secs(5);
const FEED_TIMEOUT: Duration = Duration::from_secs(30);
const FEED_HOST: &str = "fstream.binance.com";
const SUB_BATCH: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Rest,
    Ws,
}

impl LineKind {
    pub fn name(self) -> &'static str {
        match self {
            LineKind::Rest => "rest",
            LineKind::Ws => "ws",
        }
    }

    fn host(self) -> &'static str {
        match self {
            LineKind::Rest => "fapi.binance.com",
            LineKind::Ws => "ws-fapi.binance.com",
        }
    }
}

/// The moment that started a burst.
#[derive(Clone, Debug)]
pub struct Burst {
    pub coin: String,
    pub moment_ms: i64,
}

pub struct Answer {
    pub rx_ns: i64,
    pub server_ms: Option<i64>,
    pub status: u16,
    pub weight: Option<i64>,
}

enum Conn {
    Rest(Box<Tls>),
    Ws(Box<WebSocket<Tls>>),
}

fn connect(kind: LineKind, symbol: &str, sh: &Shared) -> Result<(Conn, String), OpenError> {
    let (conn, ip, rtt) = match kind {
        LineKind::Rest => {
            let (tls, ip, rtt) = wire::open(kind.host(), TIMEOUT).map_err(OpenError::Other)?;
            (Conn::Rest(Box::new(tls)), ip, rtt)
        }
        LineKind::Ws => {
            let (ws, ip, rtt) = wire::open_ws(kind.host(), "/ws-fapi/v1", TIMEOUT)?;
            (Conn::Ws(Box::new(ws)), ip, rtt)
        }
    };
    sh.event(
        "connect",
        json!({"line": kind.name(), "ip": ip.to_string(), "tcp_rtt_ms": rtt, "symbol": symbol}),
    );
    Ok((conn, ip.to_string()))
}

/// `GET /fapi/v1/time`, weight 1.
fn rest_request(tls: &mut Tls, sh: &Shared, first: bool) -> Result<(i64, Answer), String> {
    let req = b"GET /fapi/v1/time HTTP/1.1\r\nHost: fapi.binance.com\r\nUser-Agent: latency-probe\r\n\r\n";
    let sent = now_ns();
    tls.sock.mark(sent);
    tls.write_all(req)
        .and_then(|()| tls.flush())
        .map_err(|e| e.to_string())?;
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 4096];
    let resp = loop {
        let n = tls.read(&mut chunk).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("closed".to_string());
        }
        buf.extend_from_slice(chunk.get(..n).unwrap_or_default());
        if let Some(r) = wire::parse_response(&buf)? {
            break r;
        }
    };
    if first {
        // Says whether a cache / edge network stands between the machine and the gate.
        sh.event(
            "rest_headers",
            json!({"via": resp.header("via"), "x_cache": resp.header("x-cache"), "pop": resp.header("x-amz-cf-pop"), "server": resp.header("server")}),
        );
    }
    let body: Value = serde_json::from_slice(&resp.body).unwrap_or(Value::Null);
    Ok((
        sent,
        Answer {
            rx_ns: tls.sock.first_rx_ns(),
            server_ms: body.get("serverTime").and_then(Value::as_i64),
            status: resp.status,
            weight: resp
                .header("x-mbx-used-weight-1m")
                .and_then(|v| v.parse().ok()),
        },
    ))
}

/// `time` (weight 1, `serverTime`), or, after `time` was refused, `ticker.price` of one symbol (weight 1, no `serverTime`). The connector's method list
/// names no `time`; the live endpoint answers it (26.12).
fn ws_request(
    ws: &mut WebSocket<Tls>,
    symbol: &str,
    id: u64,
    time: bool,
) -> Result<(i64, Answer), String> {
    let id = id.to_string();
    let req = if time {
        json!({"id": id, "method": "time"})
    } else {
        json!({"id": id, "method": "ticker.price", "params": {"symbol": symbol}})
    }
    .to_string();
    let sent = now_ns();
    ws.get_mut().sock.mark(sent);
    ws.send(Message::text(req)).map_err(|e| e.to_string())?;
    loop {
        match ws.read().map_err(|e| e.to_string())? {
            Message::Text(t) => {
                if let Some(a) = parse_ws(t.as_str(), &id) {
                    return Ok((
                        sent,
                        Answer {
                            rx_ns: ws.get_ref().sock.first_rx_ns(),
                            ..a
                        },
                    ));
                }
            }
            Message::Close(_) => return Err("closed".to_string()),
            _ => {}
        }
    }
}

/// The answer to request `id` in one `ws-fapi` message (the receive stamp is the caller's).
pub fn parse_ws(text: &str, id: &str) -> Option<Answer> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v.get("id").and_then(Value::as_str) != Some(id) {
        return None;
    }
    let weight = v
        .get("rateLimits")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter()
                .find(|r| r.get("rateLimitType").and_then(Value::as_str) == Some("REQUEST_WEIGHT"))
        })
        .and_then(|r| r.get("count"))
        .and_then(Value::as_i64);
    Some(Answer {
        rx_ns: 0,
        server_ms: v.pointer("/result/serverTime").and_then(Value::as_i64),
        status: v
            .get("status")
            .and_then(Value::as_u64)
            .and_then(|s| u16::try_from(s).ok())
            .unwrap_or(0),
        weight,
    })
}

struct Pending {
    burst: Burst,
    done: u32,
    next: Instant,
}

/// One line: a request every `period`, and `BURST_N` requests in the second after a burst's moment.
pub fn run_line(kind: LineKind, symbol: &str, period: Duration, rx: &Receiver<Burst>, sh: &Shared) {
    let mut guard = RateGuard::new(CAP_PER_MIN, 60_000);
    let mut conn: Option<(Conn, String)> = None;
    let mut pause = Duration::from_secs(1);
    let mut next_base = Instant::now();
    let mut burst: Option<Pending> = None;
    let mut id = 0u64;
    // The first REST answer of a connection is not a row: the TLS session ticket that comes after the handshake would be taken for its first byte.
    let mut first = true;
    // `ws` asks `time` until the exchange says it has no such thing.
    let mut ws_time = true;
    let mut wait_until = Instant::now();
    while sh.alive() {
        let due = burst.as_ref().map_or(next_base, |b| b.next).max(wait_until);
        let left = due.saturating_duration_since(Instant::now());
        if !left.is_zero() {
            match rx.recv_timeout(left.min(Duration::from_millis(500))) {
                Ok(b) => {
                    burst = Some(Pending {
                        burst: b,
                        done: 0,
                        next: Instant::now(),
                    });
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            continue;
        }
        if conn.is_none() {
            match connect(kind, symbol, sh) {
                Ok(c) => conn = Some(c),
                Err(OpenError::Refused(s)) => {
                    sh.refuse(kind.name(), s);
                    break;
                }
                Err(OpenError::Other(e)) => {
                    sh.event("connect_failed", json!({"line": kind.name(), "error": e}));
                    wait_until = Instant::now() + pause;
                    pause = (pause * 2).min(Duration::from_secs(60));
                    continue;
                }
            }
        }
        if !guard.allow(now_ms()) {
            sh.event("rate_guard", json!({"line": kind.name()}));
            wait_until = Instant::now() + Duration::from_secs(1);
            continue;
        }
        // Another thread may have been refused while this one was waiting or connecting.
        if !sh.alive() {
            break;
        }
        let Some((c, ip)) = conn.as_mut() else {
            continue;
        };
        id += 1;
        let warm_up = first && kind == LineKind::Rest;
        first = false;
        let answer = match c {
            Conn::Rest(tls) => rest_request(tls, sh, warm_up),
            Conn::Ws(ws) => ws_request(ws, symbol, id, ws_time),
        };
        let moment = burst
            .as_ref()
            .map(|b| (b.done, b.burst.coin.clone(), b.burst.moment_ms));
        match burst.as_mut() {
            Some(b) => {
                b.done += 1;
                b.next += BURST_STEP;
                if b.done >= BURST_N {
                    burst = None;
                    next_base = Instant::now() + period;
                }
            }
            None => next_base = (next_base + period).max(Instant::now()),
        }
        match answer {
            Ok((sent, a)) => {
                pause = Duration::from_secs(1);
                let row = super::Row {
                    line: kind.name(),
                    burst: moment.as_ref().map(|(i, c, t)| (*i, c.as_str(), *t)),
                    send_ns: sent,
                    recv_ns: a.rx_ns,
                    server_ms: a.server_ms,
                    status: a.status,
                    weight: a.weight,
                    ip: ip.as_str(),
                };
                if !warm_up {
                    sh.row(&row);
                }
                if wire::refusal(a.status) {
                    sh.refuse(kind.name(), a.status);
                    break;
                }
                if kind == LineKind::Ws && ws_time && a.status != 200 {
                    ws_time = false;
                    sh.event("ws_time_refused", json!({"status": a.status}));
                }
                if a.weight.is_some_and(|w| w >= WEIGHT_BACKOFF) {
                    sh.event(
                        "weight_backoff",
                        json!({"line": kind.name(), "weight": a.weight}),
                    );
                    let to_minute = 60_000 - now_ms().rem_euclid(60_000);
                    wait_until = Instant::now()
                        + Duration::from_millis(u64::try_from(to_minute).unwrap_or(60_000));
                }
            }
            Err(e) => {
                sh.event("request_failed", json!({"line": kind.name(), "error": e}));
                conn = None;
                first = true;
                wait_until = Instant::now() + pause;
                pause = (pause * 2).min(Duration::from_secs(60));
            }
        }
    }
}

/// One raw trade of the combined stream: `(symbol, T, E, price)`; an entry without a price (insurance fund) is not a print.
pub fn parse_trade(text: &str) -> Option<(String, i64, i64, f64)> {
    let v: Value = serde_json::from_str(text).ok()?;
    let d = v.get("data")?;
    if d.get("e").and_then(Value::as_str) != Some("trade") {
        return None;
    }
    let price: f64 = d.get("p")?.as_str()?.parse().ok()?;
    if price <= 0.0 {
        return None;
    }
    Some((
        d.get("s")?.as_str()?.to_string(),
        d.get("T")?.as_i64()?,
        d.get("E")?.as_i64()?,
        price,
    ))
}

/// The stamps of every raw print: `coin  T  E  receive_ns`, no price. A new file each start, flushed once a second.
pub struct Prints {
    out: zstd::Encoder<'static, File>,
    flushed: Instant,
}

impl Prints {
    pub fn create(dir: &Path) -> std::io::Result<Self> {
        let file = File::create(dir.join(format!("prints-{}.tsv.zst", now_ms())))?;
        Ok(Self {
            out: zstd::Encoder::new(file, 3)?,
            flushed: Instant::now(),
        })
    }

    fn write(&mut self, sym: &str, t_ms: i64, e_ms: i64, rx_ns: i64) -> std::io::Result<()> {
        writeln!(self.out, "{sym}\t{t_ms}\t{e_ms}\t{rx_ns}")?;
        if self.flushed.elapsed() >= Duration::from_secs(1) {
            self.flushed = Instant::now();
            self.out.flush()?;
        }
        Ok(())
    }

    pub fn finish(self) -> std::io::Result<()> {
        self.out.finish().map(drop)
    }
}

/// Detector → gate → both lines.
pub struct Trigger<'a> {
    pub detector: Detector,
    pub gate: BurstGate,
    pub lines: Vec<Sender<Burst>>,
    pub sh: &'a Shared,
}

impl Trigger<'_> {
    pub fn print(&mut self, sym: &str, t_ms: i64, price: f64) {
        let Some(why) = self.detector.print(sym, t_ms, price) else {
            return;
        };
        if !self.gate.admit(now_ms()) {
            return;
        }
        self.sh
            .event("burst", json!({"coin": sym, "moment_ms": t_ms, "why": why}));
        for l in &self.lines {
            // A line that has stopped has dropped its receiver: nothing to tell it.
            let _ = l.send(Burst {
                coin: sym.to_string(),
                moment_ms: t_ms,
            });
        }
    }
}

/// The raw-trade stream of the pool's coins on one connection; `test_after` feeds a synthetic jump of the coin `TEST`.
pub fn run_feed(
    pool: &[String],
    trigger: &mut Trigger<'_>,
    prints: &mut Prints,
    test_after: Option<Duration>,
) {
    let sh = trigger.sh;
    let mut test_at = test_after.map(|d| Instant::now() + d);
    let mut pause = Duration::from_secs(1);
    while sh.alive() {
        let mut ws = match wire::open_ws(FEED_HOST, "/public/stream", FEED_TIMEOUT) {
            Ok((ws, ip, _)) => {
                sh.event(
                    "connect",
                    json!({"line": "feed", "ip": ip.to_string(), "coins": pool.len()}),
                );
                ws
            }
            Err(OpenError::Refused(s)) => {
                sh.refuse("feed", s);
                return;
            }
            Err(OpenError::Other(e)) => {
                sh.event("connect_failed", json!({"line": "feed", "error": e}));
                sh.sleep(pause);
                pause = (pause * 2).min(Duration::from_secs(60));
                continue;
            }
        };
        let subscribed = pool.chunks(SUB_BATCH).enumerate().try_for_each(|(i, c)| {
            let params: Vec<String> = c
                .iter()
                .map(|s| format!("{}@trade", s.to_lowercase()))
                .collect();
            let msg = json!({"method": "SUBSCRIBE", "params": params, "id": i + 1}).to_string();
            std::thread::sleep(Duration::from_millis(250));
            ws.send(Message::text(msg))
        });
        let error = match subscribed {
            Err(e) => e,
            Ok(()) => loop {
                if !sh.alive() {
                    return;
                }
                if test_at.is_some_and(|t| Instant::now() >= t) {
                    test_at = None;
                    let t = now_ms();
                    trigger.print("TEST", t - 2_000, 100.0);
                    trigger.print("TEST", t, 102.5);
                }
                match ws.read() {
                    Ok(Message::Text(t)) => {
                        pause = Duration::from_secs(1);
                        if let Some((s, t_ms, e_ms, price)) = parse_trade(t.as_str()) {
                            let rx_ns = ws.get_ref().sock.last_rx_ns();
                            trigger.print(&s, t_ms, price);
                            if let Err(e) = prints.write(&s, t_ms, e_ms, rx_ns) {
                                sh.event("prints_write_failed", json!({"error": e.to_string()}));
                            }
                        }
                    }
                    Ok(Message::Close(_)) => break WsError::ConnectionClosed,
                    Ok(_) => {}
                    Err(e) => break e,
                }
                // tungstenite queues the pong to a server ping; this sends it.
                let _ = ws.flush();
            },
        };
        sh.event(
            "feed_lost",
            json!({"error": error.to_string(), "stop": sh.stop.load(Relaxed)}),
        );
        sh.sleep(pause);
        pause = (pause * 2).min(Duration::from_secs(60));
    }
}
