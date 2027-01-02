//! The real connections against a made exchange over TLS on loopback: the start settles, orders go out from the deciding thread
//! without an allocation, and the time from a trade's frame (the kernel's receive stamp) to the return of the order's write is taken.
//! `cargo test --release -p alpha-bot-hands --test loopback -- --nocapture`; `LOOPBACK_N=2000` for the figures. Below it, the
//! verifier's tapes against `bot/net` and the real maker.

#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Side, E8, NS_IN_MS};
use alpha_bot_hands::link::{Got, Maker as _, Text, Want};
use alpha_bot_hands::pulse::NoGuard;
use alpha_bot_hands::real::{Hosts, Maker};
use alpha_bot_hands::APART_NS;
use alpha_bot_hands::{Hands, Tick, Told};
use alpha_bot_net::clock::{mono_ns, now_ns, pin};
use alpha_bot_net::conn::Conn;
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::recover::{self, List};
use alpha_bot_wire::{Coins, Contract, Symbol, Writer};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection, StreamOwned};

struct Counting;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<u64> = const { Cell::new(0) };
}

fn note() {
    let _ = ON.try_with(|on| {
        if on.get() {
            ASKED.with(|a| a.set(a.get() + 1));
        }
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note();
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note();
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static A: Counting = Counting;

type Tls = StreamOwned<ServerConnection, TcpStream>;

fn frame(tls: &mut Tls, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut out = vec![0x80 | opcode];
    if payload.len() < 126 {
        out.push(payload.len() as u8);
    } else {
        out.push(126);
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    out.extend_from_slice(payload);
    tls.write_all(&out)?;
    tls.flush()
}

/// One frame of the client: (opcode, payload).
fn read_frame(tls: &mut Tls) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0; 2];
    tls.read_exact(&mut head)?;
    let mut n = usize::from(head[1] & 0x7f);
    if n == 126 {
        let mut long = [0; 2];
        tls.read_exact(&mut long)?;
        n = usize::from(u16::from_be_bytes(long));
    }
    let mut mask = [0; 4];
    tls.read_exact(&mut mask)?;
    let mut body = vec![0; n];
    tls.read_exact(&mut body)?;
    for (i, b) in body.iter_mut().enumerate() {
        *b ^= mask[i % 4];
    }
    Ok((head[0] & 0x0f, body))
}

/// The head of an HTTP request.
fn request(tls: &mut Tls) -> io::Result<String> {
    let mut head = Vec::new();
    let mut one = [0];
    while !head.ends_with(b"\r\n\r\n") {
        tls.read_exact(&mut one)?;
        head.push(one[0]);
    }
    Ok(String::from_utf8_lossy(&head).into_owned())
}

fn wall_ms() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_millis() as i64)
}

/// The order road: logon, listen key, orders (each dies at once, so that the hands' tables never fill).
fn orders(mut tls: Tls) -> io::Result<()> {
    let mut logged = false;
    loop {
        let (opcode, body) = read_frame(&mut tls)?;
        if opcode == 9 {
            frame(&mut tls, 10, &body)?;
            continue;
        }
        let Some(v) = json::parse(&body) else {
            continue;
        };
        let get = |k: &[u8]| v.get(k).and_then(Val::text).unwrap_or(b"");
        let id = String::from_utf8_lossy(get(b"id")).into_owned();
        if let Err(code) = made_key::check_ws(&v, wall_ms(), logged) {
            let reply = format!(r#"{{"id":"{id}","status":401,"error":{{"code":{code}}}}}"#);
            frame(&mut tls, 1, reply.as_bytes())?;
            continue;
        }
        logged |= get(b"method") == b"session.logon";
        let result = match get(b"method") {
            b"order.place" => {
                let client = v
                    .get(b"params")
                    .and_then(|p| p.get(b"newClientOrderId"))
                    .and_then(Val::text)
                    .unwrap_or(b"");
                format!(
                    r#"{{"orderId":1,"symbol":"BTCUSDT","status":"EXPIRED","clientOrderId":"{}","avgPrice":"0","origQty":"0.100","executedQty":"0","timeInForce":"GTC","updateTime":1}}"#,
                    String::from_utf8_lossy(client)
                )
            }
            b"userDataStream.start" => r#"{"listenKey":"made"}"#.into(),
            _ => "{}".into(),
        };
        let reply = format!(r#"{{"id":"{id}","status":200,"result":{result}}}"#);
        frame(&mut tls, 1, reply.as_bytes())?;
    }
}

/// An order on every this many trades, as the bench does (`kb/task/TK-1125/robot-speed.md`): about 40 a second among warm frames.
const EVERY: u32 = 200;

/// A trade about every 100 us.
fn feed(mut tls: Tls) -> io::Result<()> {
    std::thread::sleep(Duration::from_millis(300));
    for id in 1.. {
        let trade = format!(
            r#"{{"e":"trade","E":{id},"T":{id},"s":"BTCUSDT","t":{id},"p":"43187.00","q":"0.010","X":"MARKET","m":false}}"#
        );
        frame(&mut tls, 1, trade.as_bytes())?;
        std::thread::sleep(Duration::from_micros(60));
    }
    Ok(())
}

fn serve(sock: TcpStream, config: Arc<ServerConfig>) -> io::Result<()> {
    sock.set_nodelay(true)?;
    let tls = ServerConnection::new(config).map_err(io::Error::other)?;
    let mut tls = StreamOwned::new(tls, sock);
    let mut head = request(&mut tls)?;
    if !head.contains("Upgrade: websocket") {
        // the lists: nothing is open and nothing is held
        loop {
            assert!(head.starts_with("GET /fapi/"), "{head}");
            let path = head.split_whitespace().nth(1).unwrap_or("");
            // a refused list keeps the hands from coming up: the test says «no start»
            let good = made_key::check_head(&head, path)
                .and_then(|()| made_key::check_rest(path, wall_ms()));
            tls.write_all(match good {
                Ok(()) => b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n[]",
                Err(_) => b"HTTP/1.1 401 X\r\nContent-Length: 2\r\n\r\n{}",
            })?;
            tls.flush()?;
            head = request(&mut tls)?;
        }
    }
    tls.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n")?;
    tls.flush()?;
    if head.starts_with("GET /feed") {
        feed(tls)
    } else if head.starts_with("GET /ws-fapi") {
        orders(tls)
    } else {
        loop {
            let (opcode, body) = read_frame(&mut tls)?;
            if opcode == 9 {
                frame(&mut tls, 10, &body)?;
            }
        }
    }
}

fn exchange() -> (u16, Arc<ClientConfig>) {
    let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let cert = made.cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = ServerConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.clone()], key)
        .unwrap();
    let server = Arc::new(server);
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for sock in listener.incoming().flatten() {
            let server = server.clone();
            std::thread::spawn(move || drop(serve(sock, server)));
        }
    });
    (port, Arc::new(client))
}

/// The steady clock on both sides of the wall one: a thread held between them reads again.
fn tick() -> Tick {
    loop {
        let before = mono_ns();
        let (at, mono) = (now_ns(), mono_ns());
        if mono - before <= APART_NS {
            return Tick { at, mono };
        }
    }
}

#[test]
fn an_order_leaves_from_the_deciding_thread_without_an_allocation() {
    made_key::both(an_order_leaves_from_the_deciding_thread_without_an_allocation_with);
}

fn an_order_leaves_from_the_deciding_thread_without_an_allocation_with() {
    let n: usize = std::env::var("LOOPBACK_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(200);
    let (port, tls) = exchange();
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host.clone(),
        tls: tls.clone(),
    };
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }]);
    let account = made_key::account();
    let maker = Maker::start(hosts, made_key::api_key()).unwrap();
    let mut hands = Hands::new(7, account, coins, maker, NoGuard, None);
    // cpu 0 takes the machine's interrupts
    let _ = pin(2);
    let started = Instant::now();
    while !hands.open_for_entries(tick()) {
        hands.clock_error(1_000_000);
        hands.poll(tick());
        while hands.told().is_some() {}
        assert!(started.elapsed() < Duration::from_secs(20), "no start");
    }
    let mut feed = Conn::open("127.0.0.1", port, "/feed", tls, true).unwrap();
    let mut took: Vec<i64> = Vec::with_capacity(n);
    let warm = 40;
    let mut trades = 0_u32;
    let mut sent = 0_u32;
    let mut troubles = 0;
    while took.len() < n {
        ON.set(sent >= warm);
        let now = tick();
        if took.len().is_multiple_of(64) {
            hands.clock_error(1_000_000);
        }
        hands.poll(now);
        while let Some(told) = hands.told() {
            troubles += u32::from(matches!(told, Told::Alarm(_)));
        }
        feed.poll(|payload, stamp| {
            let trade = json::parse(payload).expect("a trade");
            let px = trade.get(b"p").and_then(Val::dec).expect("a price");
            trades += 1;
            if !trades.is_multiple_of(EVERY) {
                return;
            }
            sent += 1;
            // a plain limit, which no limit of ours holds
            let act = Act::Send(Order {
                id: OrderId(1_000 + sent),
                coin: Coin(0),
                side: Side::Long,
                kind: Kind::Take,
                px,
                qty: E8 / 10,
                sig_ms: now.at / NS_IN_MS,
                at_ms: now.at / NS_IN_MS,
            });
            hands.act(&act, tick());
            if sent > warm && took.len() < took.capacity() {
                took.push(now_ns() - stamp.rx_ns);
            }
        })
        .expect("the feed");
    }
    ON.set(false);
    // the last replies
    let end = Instant::now() + Duration::from_millis(200);
    while Instant::now() < end {
        hands.poll(tick());
        while hands.told().is_some() {}
    }
    assert_eq!(
        ASKED.with(Cell::get),
        0,
        "allocations on the deciding thread"
    );
    assert_eq!(troubles, 0);
    assert!(hands.ledger().flat());
    took.sort_unstable();
    let at = |q: usize| took[(took.len() - 1) * q / 100] as f64 / 1_000.0;
    println!(
        "frame to the order's bytes written, us: p50 {:.0} p99 {:.0} max {:.0} (n {}, HMAC {})",
        at(50),
        at(99),
        at(100),
        took.len(),
        made_key::hmac()
    );
}

/// A TLS server that gives each connection to `on`.
fn server(on: impl Fn(Tls) + Send + Sync + 'static) -> (u16, Arc<ClientConfig>) {
    let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let cert = made.cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let p = Arc::new(rustls::crypto::ring::default_provider());
    let config = Arc::new(
        ServerConfig::builder_with_provider(p.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.clone()], key)
            .unwrap(),
    );
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client = ClientConfig::builder_with_provider(p)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let on = Arc::new(on);
    std::thread::spawn(move || {
        for sock in l.incoming().flatten() {
            let (on, config) = (on.clone(), config.clone());
            std::thread::spawn(move || {
                sock.set_nodelay(true).unwrap();
                on(StreamOwned::new(
                    ServerConnection::new(config).unwrap(),
                    sock,
                ));
            });
        }
    });
    (port, Arc::new(client))
}

const UPGRADE: &[u8] = b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n";

fn wait(c: &mut Conn, ms: u64) -> (Vec<String>, Option<String>) {
    let (mut got, end) = (Vec::new(), Instant::now() + Duration::from_millis(ms));
    while Instant::now() < end {
        if let Err(e) = c.poll(|p, _| got.push(String::from_utf8_lossy(p).into_owned())) {
            return (got, Some(e.to_string()));
        }
    }
    (got, None)
}

/// An order written on a connection the far end does not read; the bot drops the connection; then the far end reads on.
#[test]
fn an_order_outlives_its_connection() {
    let (tell, told) = channel::<Vec<String>>();
    let tell = std::sync::Mutex::new(tell);
    let (port, tls) = server(move |mut t| {
        request(&mut t).unwrap();
        t.write_all(UPGRADE).unwrap();
        t.flush().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        let mut got = Vec::new();
        while let Ok((_, body)) = read_frame(&mut t) {
            got.push(String::from_utf8_lossy(&body).into_owned());
        }
        tell.lock().unwrap().send(got).unwrap();
    });
    let mut c = Conn::open("127.0.0.1", port, "/ws-fapi/v1", tls, false).unwrap();
    c.send_bytes(b"{\"id\":\"n1\"}").unwrap();
    drop(c);
    // so an order written is not an order stopped: its `recvWindow` is what ends it
    assert_eq!(
        told.recv_timeout(Duration::from_secs(5)).unwrap(),
        ["{\"id\":\"n1\"}"]
    );
}

/// The far end stops reading: sends until one fails; then it reads all that came. The failed one must not be whole there.
#[test]
fn a_failed_write_is_never_whole() {
    let (tell, told) = channel::<Vec<usize>>();
    let tell = std::sync::Mutex::new(tell);
    let (port, tls) = server(move |mut t| {
        request(&mut t).unwrap();
        t.write_all(UPGRADE).unwrap();
        t.flush().unwrap();
        std::thread::sleep(Duration::from_millis(1_500));
        let mut got = Vec::new();
        while let Ok((_, body)) = read_frame(&mut t) {
            got.push(
                String::from_utf8_lossy(&body)
                    .split(' ')
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap(),
            );
        }
        tell.lock().unwrap().send(got).unwrap();
    });
    let mut wrong = 0;
    let mut stuck = Vec::new();
    for size in [230_usize, 1_000, 7_001, 16_000] {
        let mut c = Conn::open("127.0.0.1", port, "/ws-fapi/v1", tls.clone(), false).unwrap();
        c.set_send_wait(Duration::from_millis(5));
        let mut k = 0;
        let t = loop {
            let text = format!("{k} {}", "x".repeat(size));
            let t = Instant::now();
            if c.send_bytes(text.as_bytes()).is_err() {
                break t.elapsed();
            }
            k += 1;
        };
        drop(c);
        let got = told.recv_timeout(Duration::from_secs(8)).unwrap();
        wrong += u32::from(got.contains(&k));
        assert!(
            t < Duration::from_millis(200),
            "{size} bytes held the thread {t:?}"
        );
        stuck.push((size, k, got.len()));
    }
    assert_eq!(wrong, 0, "a failed send arrived whole: {stuck:?}");
}

/// Half a frame, then the end; and a whole message in one read with the end of TLS.
#[test]
fn cuts() {
    let (port, tls) = server(|mut t| {
        let head = request(&mut t).unwrap();
        t.write_all(UPGRADE).unwrap();
        t.flush().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        if head.starts_with("GET /half") {
            t.write_all(&[0x81, 40]).unwrap();
            t.write_all(b"{\"id\":\"n1\",\"sta").unwrap();
            t.flush().unwrap();
            let _ = t.sock.shutdown(std::net::Shutdown::Both);
        } else {
            let mut f = vec![0x81, 11];
            f.extend(b"{\"fill\":\"1\"}"[..11].iter());
            t.conn.writer().write_all(&f).unwrap();
            t.conn.send_close_notify();
            let mut all = Vec::new();
            while t.conn.wants_write() {
                t.conn.write_tls(&mut all).unwrap();
            }
            t.sock.write_all(&all).unwrap();
            std::thread::sleep(Duration::from_millis(300));
        }
    });
    for path in ["/half", "/last"] {
        let mut c = Conn::open("127.0.0.1", port, path, tls.clone(), false).unwrap();
        let (got, error) = wait(&mut c, 400);
        let whole = usize::from(path == "/last");
        // never half a message; a whole one read together with the end of TLS is left to the lists asked after a gap
        assert!(got.len() <= whole, "{path}: {got:?}");
        assert!(error.is_some(), "{path}: the end of the link is not said");
    }
}

/// What the error of a refused upgrade says of the path (it holds the listen key).
#[test]
fn a_refused_upgrade() {
    let (port, tls) = server(|mut t| {
        let head = request(&mut t).unwrap();
        let path = head.split(' ').nth(1).unwrap().to_string();
        let _ = t.write_all(
            format!("HTTP/1.1 301 Moved\r\nLocation: https://elsewhere{path}\r\n\r\n").as_bytes(),
        );
        let _ = t.flush();
        std::thread::sleep(Duration::from_millis(200));
    });
    let e = Conn::open("127.0.0.1", port, "/private/ws/LISTENKEY", tls, false)
        .err()
        .map(|e| e.to_string());
    assert!(
        e.as_deref().is_some_and(|e| !e.contains("LISTENKEY")),
        "{e:?}"
    );
}

/// The real maker: a list that never answers holds no order connection back, and is given up.
#[test]
fn a_hanging_list_holds_no_connection() {
    let (port, tls) = server(|mut t| {
        let head = request(&mut t).unwrap_or_default();
        if head.contains("Upgrade: websocket") {
            t.write_all(UPGRADE).unwrap();
            t.flush().unwrap();
        }
        std::thread::sleep(Duration::from_secs(60));
    });
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host,
        tls,
    };
    let mut m = Maker::start(hosts, made_key::api_key()).unwrap();
    let path = Text::new(b"/fapi/v1/openOrders?x").unwrap();
    let t = Instant::now();
    assert!(m.want(Want::Get(List::OpenOrders, path, 1)));
    assert!(m.want(Want::Api(0)));
    let (mut made, mut failed) = (None, None);
    while (made.is_none() || failed.is_none()) && t.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(5));
        match m.got() {
            Some(Got::Api(..)) => made = Some(t.elapsed()),
            Some(Got::Failed(..)) => failed = Some(t.elapsed()),
            _ => {}
        }
    }
    assert!(made.is_some_and(|d| d < Duration::from_secs(1)), "{made:?}");
    assert!(
        failed.is_some_and(|d| d < Duration::from_secs(5)),
        "{failed:?}"
    );
}

/// A list that hangs holds no question about the exchange's time: a stop refused for its stamp waits for that answer.
#[test]
fn a_hanging_list_holds_no_time() {
    let (port, tls) = server(|mut t| {
        let head = request(&mut t).unwrap_or_default();
        if head.contains("/fapi/v1/time") {
            let body = r#"{"serverTime":1}"#;
            let n = body.len();
            let _ = write!(t, "HTTP/1.1 200 OK\r\nContent-Length: {n}\r\n\r\n{body}");
            let _ = t.flush();
        }
        std::thread::sleep(Duration::from_secs(60));
    });
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host,
        tls,
    };
    let mut m = Maker::start(hosts, b"MADEUPKEY").unwrap();
    let list = Text::new(b"/fapi/v1/openOrders?x").unwrap();
    let time = Text::new(b"/fapi/v1/time").unwrap();
    let t = Instant::now();
    assert!(m.want(Want::Get(List::OpenOrders, list, 1)));
    assert!(m.want(Want::Rest {
        post: false,
        path: time,
        key: 1 << 30,
        at_ms: 0,
        queued: t,
    }));
    let mut told = None;
    while told.is_none() && t.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(5));
        if let Some(Got::Rest { .. }) = m.got() {
            told = Some(t.elapsed());
        }
    }
    assert!(told.is_some_and(|d| d < Duration::from_secs(1)), "{told:?}");
}

/// A kept connection that died holds a list's first try for a while: the second one is signed again as it leaves, not sent with
/// the time of its queueing.
#[test]
fn a_list_asked_again_is_signed_when_it_leaves() {
    const DEAD_MS: u64 = 1_200;
    let seen: Arc<Mutex<Vec<(u32, String)>>> = Arc::default();
    let (connections, paths) = (Arc::new(AtomicU32::new(0)), seen.clone());
    let (port, tls) = server(move |mut t| {
        let conn = connections.fetch_add(1, Ordering::Relaxed);
        loop {
            let Ok(head) = request(&mut t) else {
                return;
            };
            let path = head.split(' ').nth(1).unwrap_or_default().to_string();
            let asked = {
                let mut paths = paths.lock().unwrap();
                paths.push((conn, path));
                paths.len()
            };
            // the second request is not answered: its connection dies under it
            if asked == 2 {
                std::thread::sleep(Duration::from_millis(DEAD_MS));
                return;
            }
            let _ = t.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n[]");
            let _ = t.flush();
        }
    });
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host,
        tls,
    };
    let writer = Writer::new(1, made_key::account());
    let account = Box::leak(Box::new(made_key::account()));
    let mut m = Maker::start(hosts, made_key::api_key()).unwrap();
    m.signer(account);
    let mut out = Vec::new();
    let now = u64::try_from(wall_ms()).unwrap();
    recover::open_orders(&writer, now, &mut out);
    let path = Text::new(&out).unwrap();
    let mut answered = 0;
    for round in 1..=2 {
        assert!(m.want(Want::Get(List::OpenOrders, path, round)));
        let t = Instant::now();
        while answered < round && t.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(5));
            if let Some(Got::List(..)) = m.got() {
                answered += 1;
            }
        }
    }
    assert_eq!(answered, 2);
    let seen = seen.lock().unwrap();
    let last = seen.last().unwrap();
    assert!(last.0 > 0, "{seen:?}");
    let time = |path: &str| {
        let after = path.split("timestamp=").nth(1).unwrap();
        after.split('&').next().unwrap().parse::<u64>().unwrap()
    };
    assert!(
        time(&last.1) >= now + DEAD_MS,
        "{} queued at {now}",
        time(&last.1)
    );
    made_key::check_rest(&last.1, wall_ms()).expect("the signature");
}

/// A close answered 429 comes back as surely not carried out, with the exchange's `Retry-After`: as a request with no reply it
/// would leave the core to ask by its own clock.
#[test]
fn a_close_told_to_stay_away_is_told() {
    let (port, tls) = server(|mut t| {
        let _ = request(&mut t);
        let body = r#"{"code":-1003,"msg":"Too many requests."}"#;
        let n = body.len();
        let head = "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 3";
        let _ = write!(t, "{head}\r\nContent-Length: {n}\r\n\r\n{body}");
        let _ = t.flush();
        std::thread::sleep(Duration::from_secs(10));
    });
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host,
        tls,
    };
    let mut m = Maker::start(hosts, b"MADEUPKEY").unwrap();
    m.signer(Box::leak(Box::new(made_key::account())));
    let close = Text::new(b"/fapi/v1/order?symbol=BTCUSDT").unwrap();
    let t = Instant::now();
    assert!(m.want(Want::Rest {
        post: true,
        path: close,
        key: (1 << 23) | 1,
        at_ms: wall_ms(),
        queued: t,
    }));
    let mut told = None;
    while told.is_none() && t.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(5));
        if let Some(Got::Away {
            status, code, ms, ..
        }) = m.got()
        {
            told = Some((status, code, ms));
        }
    }
    assert_eq!(told, Some((429, alpha_bot_hands::link::NOT_SENT, 3_000)));
}
