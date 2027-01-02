//! The first thread's law: after the start a turn over a live connection allocates nothing. Frames in the exchange's form are
//! served over TLS on loopback; the allocator counts what this thread alone asks for.

use alpha_bot::coin::Rules;
use alpha_bot_live::conn::Conn;
use alpha_bot_live::core::{Dry, LiveCore, NoCore};
use alpha_bot_live::engine::{Cmd, Engine, Rec, Shared};
use alpha_bot_live::line::Line;
use alpha_bot_live::parse::Symbols;
use alpha_bot_live::pick;
use alpha_bot_live::ring::ring;
use alpha_bot_live::ws;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{channel, sync_channel};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Counting;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<u64> = const { Cell::new(0) };
}

fn note() {
    let _ = COUNTING.try_with(|c| {
        if c.get() {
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

const COINS: usize = 50;

fn server_frame(out: &mut Vec<u8>, opcode: u8, payload: &[u8]) {
    out.push(0x80 | opcode);
    if payload.len() < 126 {
        out.push(payload.len() as u8);
    } else {
        out.push(126);
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    out.extend_from_slice(payload);
}

fn trade(coin: usize, id: u64, t: u64) -> String {
    format!(
        r#"{{"stream":"c{coin}usdt@trade","data":{{"e":"trade","E":{t},"T":{t},"s":"C{coin}USDT","t":{id},"p":"1.2345","q":"10","X":"MARKET","m":false}}}}"#
    )
}

/// `n` prints over the coins from id `first` on, with a second hearing, a hole and a ping now and then; the bytes and how many
/// prints are new.
fn frames(first: u64, n: u64) -> (Vec<u8>, u64) {
    let (mut b, mut unique) = (Vec::new(), 0);
    for i in 0..n {
        let coin = (i % COINS as u64) as usize;
        let id = first + i / COINS as u64;
        // Coin 7 loses every 40th print: a hole no one fills.
        if coin == 7 && id % 40 == 3 {
            continue;
        }
        let text = trade(coin, id, 1_000_000 + 10 * id);
        server_frame(&mut b, ws::TEXT, text.as_bytes());
        unique += 1;
        if i % 97 == 0 {
            server_frame(&mut b, ws::TEXT, text.as_bytes());
        }
        if i % 500 == 0 {
            server_frame(&mut b, ws::PING, b"ping");
        }
    }
    (b, unique)
}

#[test]
fn a_turn_of_the_feed_allocates_nothing() {
    run(NoCore, None, 1);
}

#[test]
fn a_turn_with_the_core_and_the_simulator_allocates_nothing() {
    let mut core = Dry::new(COINS, Default::default(), None);
    for c in 0..COINS {
        let rules = Rules::new(10_000, 100_000_000, 500_000_000, true, false, Some(10_000));
        core.rules(alpha_bot::types::Coin(c as u16), rules, false);
    }
    run(core, None, 1);
}

/// `lines split N`: a group's line is read and counted within its group; at the end it is lost with no twin, which shuts its coins.
#[test]
fn a_turn_of_a_split_allocates_nothing() {
    let mut core = Dry::new(COINS, Default::default(), None);
    for c in 0..COINS {
        let rules = Rules::new(10_000, 100_000_000, 500_000_000, true, false, Some(10_000));
        core.rules(alpha_bot::types::Coin(c as u16), rules, false);
    }
    run(core, None, 2);
}

/// `+ours`: the line after the group's two carries it alone, and its loss then shuts the coins.
#[test]
fn a_turn_of_a_split_with_ours_allocates_nothing() {
    let mut core = Dry::new(COINS, Default::default(), None);
    for c in 0..COINS {
        let rules = Rules::new(10_000, 100_000_000, 500_000_000, true, false, Some(10_000));
        core.rules(alpha_bot::types::Coin(c as u16), rules, false);
    }
    run(core, None, 3);
}

/// The dry run as it runs: the delay line, with a coin's gaps holding it.
#[test]
fn a_turn_with_the_delay_line_allocates_nothing() {
    let mut core = Dry::new(COINS, Default::default(), None);
    for c in 0..COINS {
        let rules = Rules::new(10_000, 100_000_000, 500_000_000, true, false, Some(10_000));
        core.rules(alpha_bot::types::Coin(c as u16), rules, false);
    }
    let mut line = Line::new(20, 1 << 15);
    line.gap_ns = 200_000_000;
    run(core, Some(line), 1);
}

/// `conns`: 1 = no split, 2 = one group's pair, 3 = the pair and `ours`. The one line that stands is the last.
fn run<C: LiveCore>(core: C, line: Option<Line>, conns: usize) {
    let split = conns > 1;
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let der = cert.cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(cert.key_pair.serialize_der()));
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = ServerConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![der.clone()], key)
        .unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(der).unwrap();
    let client = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();

    let listener = TcpListener::bind("localhost:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (go, batches) = channel::<Vec<u8>>();
    let serve = std::thread::spawn(move || {
        let (sock, _) = listener.accept().unwrap();
        let tls = ServerConnection::new(Arc::new(server)).unwrap();
        let mut s = StreamOwned::new(tls, sock);
        let mut request = Vec::new();
        let mut byte = [0u8; 1];
        while !request.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        s.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n")
            .unwrap();
        for b in batches {
            // In pieces that cut frames and records anywhere.
            for piece in b.chunks(3_001) {
                s.write_all(piece).unwrap();
                s.flush().unwrap();
            }
        }
    });

    let conn = Conn::open("localhost", port, "/stream", Arc::new(client), true).unwrap();
    let mut sym = Symbols::default();
    for c in 0..COINS {
        sym.insert(format!("C{c}USDT").as_bytes()).unwrap();
    }
    let shared = Arc::new(Shared::default());
    let (producer, mut consumer) = ring::<Rec>(1 << 17);
    let (cmds, rx) = sync_channel(4);
    let mut engine = Engine::new(sym, core, producer, shared.clone(), rx, conns, false);
    if split {
        engine = engine.with_split((0..COINS).map(|c| (c as u16, 0)));
    }
    // `lines_pick`: every print of the turn is written down
    let (tap, flags, _tapped) = pick::tap();
    flags.listen(&(0..COINS as u16).collect::<Vec<_>>());
    if split {
        engine = engine.with_tap(tap);
    }
    if let Some(line) = line {
        engine = engine.with_line(line);
    }
    let handed = cmds.send(Cmd::Link {
        slot: if conns == 3 { 2 } else { 0 },
        conn: Box::new(conn),
    });
    assert!(handed.is_ok());

    let mut feed = |first: u64, n: u64| {
        let (bytes, unique) = frames(first, n);
        go.send(bytes).unwrap();
        let (mut heard, started) = (0, Instant::now());
        while heard < unique {
            COUNTING.set(true);
            engine.step();
            COUNTING.set(false);
            while let Some(r) = consumer.pop() {
                heard += u64::from(matches!(r, Rec::Print(_)));
            }
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "{heard} of {unique}"
            );
        }
    };
    feed(1, 2_000);
    ASKED.set(0);
    feed(1 + 2_000 / COINS as u64, 20_000);
    assert_eq!(
        ASKED.get(),
        0,
        "allocations on the first thread after the start"
    );
    assert!(shared.again.load(Relaxed) > 0);
    assert_eq!(
        (shared.bad.load(Relaxed), shared.unknown.load(Relaxed)),
        (0, 0)
    );
    assert_eq!(shared.ring_lost.load(Relaxed), 0);
    drop(go);
    serve.join().unwrap();
    if split {
        // not counted: the lost connection's error allocates its words, with a split or without
        let started = Instant::now();
        while shared.want.load(Relaxed) == 0 && started.elapsed() < Duration::from_secs(5) {
            engine.step();
        }
        engine.step();
        let shut = std::iter::from_fn(|| consumer.pop())
            .filter(|r| matches!(r, Rec::Group { shut: true, .. }));
        assert_eq!(shut.count(), 1);
    }
}
