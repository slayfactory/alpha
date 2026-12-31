//! ns a message at 50 and 99. `cargo test --release -p alpha-bot-wire --test speed -- --ignored --nocapture`

mod samples;

use std::hint::black_box;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Instant;

use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Side};
use alpha_bot_wire::send::REQUEST_MAX;
use alpha_bot_wire::{Account, Coins, Contract, Heard, Hearer, Key, Symbol, Writer};

const ROUNDS: usize = 200_000;

fn report(what: &str, mut ns: Vec<u64>) {
    ns.sort_unstable();
    let at = |p: usize| ns[(ns.len() - 1) * p / 100];
    println!("{what:<34} p50 {:>7} ns   p99 {:>7} ns", at(50), at(99));
}

fn timed(n: usize, mut f: impl FnMut(usize)) -> Vec<u64> {
    (0..n)
        .map(|i| {
            let t = Instant::now();
            f(i);
            u64::try_from(t.elapsed().as_nanos()).unwrap_or(u64::MAX)
        })
        .collect()
}

fn ed25519() -> Key {
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    Key::ed25519_pkcs8(&der).unwrap()
}

fn entry(n: u32) -> Act {
    Act::Send(Order {
        id: OrderId(n),
        coin: Coin(0),
        side: Side::Short,
        kind: Kind::Entry,
        px: 4_318_700_000_000,
        qty: 4_000_000,
        sig_ms: 0,
        at_ms: 0,
    })
}

#[test]
#[ignore = "a measurement, not a check"]
fn ns_a_message() {
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }]);
    let mut out = Vec::with_capacity(REQUEST_MAX);
    report("clock alone", timed(ROUNDS, |_| {}));
    for (name, key, session) in [
        ("order: logged-on session", ed25519(), true),
        ("order: HMAC, signed", Key::hmac(b"made-up"), false),
        ("order: Ed25519, signed", ed25519(), false),
    ] {
        let w = Writer::new(7, Account::new(b"MADEUPKEY", key, session).unwrap());
        report(
            name,
            timed(ROUNDS, |i| {
                let act = entry(u32::try_from(i).unwrap_or(0) + 1);
                w.act(black_box(&act), &coins, 1_798_000_000_000, &mut out)
                    .unwrap();
                black_box(&out);
            }),
        );
    }
    let mut hearer = Hearer::new(samples::START, coins.clone());
    let trade = samples::update(
        "TRADE",
        "FILLED",
        "GTX",
        ["0.100", "0.100", "0.100", "43187.00"],
        1,
    );
    let new = samples::update("NEW", "NEW", "GTX", ["0.100", "0", "0", "0"], 0);
    for (name, doc) in [
        ("answer: place reply", samples::PLACE_REPLY),
        ("answer: stream NEW", new.as_str()),
        ("answer: stream TRADE (repeat)", trade.as_str()),
        ("position: ACCOUNT_UPDATE", samples::ACCOUNT_UPDATE),
    ] {
        report(
            name,
            timed(ROUNDS, |_| {
                hearer.feed(black_box(doc.as_bytes()), 1, &mut |h: Heard| {
                    black_box(h);
                });
            }),
        );
    }
    loopback(&coins);
}

/// Act -> bytes -> a socket of this machine -> a reply -> bytes -> `Answer`.
fn loopback(coins: &Coins) {
    const N: usize = 20_000;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    let reply = samples::PLACE_REPLY.as_bytes().to_vec();
    let echo = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        s.set_nodelay(true).unwrap();
        let mut buf = [0_u8; REQUEST_MAX];
        while s.read(&mut buf).is_ok_and(|n| n > 0) {
            s.write_all(&reply).unwrap();
        }
    });
    let mut s = TcpStream::connect(at).unwrap();
    s.set_nodelay(true).unwrap();
    let w = Writer::new(7, Account::new(b"MADEUPKEY", ed25519(), true).unwrap());
    let mut hearer = Hearer::new(samples::START, coins.clone());
    let mut out = Vec::with_capacity(REQUEST_MAX);
    let mut buf = vec![0_u8; samples::PLACE_REPLY.len()];
    report(
        "loopback: act to answer",
        timed(N, |i| {
            let act = entry(u32::try_from(i).unwrap_or(0) + 1);
            w.act(&act, coins, 1_798_000_000_000, &mut out).unwrap();
            s.write_all(&out).unwrap();
            s.read_exact(&mut buf).unwrap();
            hearer.feed(&buf, 1, &mut |h: Heard| {
                black_box(h);
            });
        }),
    );
    drop(s);
    echo.join().unwrap();
}
