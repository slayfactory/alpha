//! The real connections against a made exchange over TLS on loopback: the start settles, orders go out from the deciding thread
//! without an allocation, and the time from a trade's frame (the kernel's receive stamp) to the return of the order's write is taken.
//! `cargo test --release -p alpha-bot-hands --test loopback -- --nocapture`; `LOOPBACK_N=2000` for the figures.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Side, E8, NS_IN_MS};
use alpha_bot_hands::pulse::NoGuard;
use alpha_bot_hands::real::{Hosts, Maker};
use alpha_bot_hands::{Hands, Told};
use alpha_bot_net::clock::{now_ns, pin};
use alpha_bot_net::conn::Conn;
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::{Account, Coins, Contract, Key, Symbol};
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

/// The order road: logon, listen key, orders (each dies at once, so that the hands' tables never fill).
fn orders(mut tls: Tls) -> io::Result<()> {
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
            tls.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n[]")?;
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

#[test]
fn an_order_leaves_from_the_deciding_thread_without_an_allocation() {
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
    // a PKCS#8 of a made-up seed: the logon takes Ed25519 only
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    let account = Account::new(b"MADEUPKEY", Key::ed25519_pkcs8(&der).unwrap(), true).unwrap();
    let maker = Maker::start(hosts, b"MADEUPKEY").unwrap();
    let mut hands = Hands::new(7, account, coins, maker, NoGuard, None);
    // cpu 0 takes the machine's interrupts
    let _ = pin(2);
    let started = Instant::now();
    while !hands.open_for_entries(now_ns()) {
        hands.poll(now_ns());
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
        let now = now_ns();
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
                sig_ms: now / NS_IN_MS,
                at_ms: now / NS_IN_MS,
            });
            hands.act(&act, now_ns());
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
        hands.poll(now_ns());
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
        "frame to the order's bytes written, us: p50 {:.0} p99 {:.0} max {:.0} (n {})",
        at(50),
        at(99),
        at(100),
        took.len()
    );
}
