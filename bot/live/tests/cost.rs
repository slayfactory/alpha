//! The road's own code without a socket: bytes of a trade's record in the buffer -> the core has judged it; an act -> the order's
//! record sealed and ready to be written. `cargo test --release -p alpha-bot-live --test cost -- --ignored --nocapture`.
//! Minima and middles in ns; for instructions run one part under `perf stat -e instructions:u` with `COST=print` or
//! `COST=order` and two values of `COST_N`: the difference over the difference of N is one pass.

#![cfg(target_os = "linux")]

#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use std::collections::VecDeque;
use std::hint::black_box;
use std::io;
use std::os::fd::RawFd;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::types::{Act, Coin, Event, Kind, Order, OrderId, Out, Print, Side, Timed, E8};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::NoGuard;
use alpha_bot_hands::state::State;
use alpha_bot_hands::{Hands, Tick};
use alpha_bot_live::core::{Core, LiveCore};
use alpha_bot_live::ids::Ids;
use alpha_bot_live::live::{Keep, Live, Waited};
use alpha_bot_live::parse::{self, Parsed, Symbols};
use alpha_bot_net::record::Half;
use alpha_bot_net::ws;
use alpha_bot_wire::{Account, Coins, Contract, Symbol};
use rustls::crypto::cipher::{AeadKey, Iv};
use rustls::ConnectionTrafficSecrets;

fn half(seq: u64) -> Half {
    let secrets = ConnectionTrafficSecrets::Aes256Gcm {
        key: AeadKey::from([9; 32]),
        iv: Iv::new([3; 12]),
    };
    Half::new(seq, &secrets).unwrap()
}

/// A connection without a socket: what is sent is framed and sealed, and the answers wait in a queue.
struct Sealer {
    frame: Vec<u8>,
    out: Vec<u8>,
    tx: Half,
    /// The logon has been answered.
    logged: bool,
    inbox: Arc<Mutex<VecDeque<Vec<u8>>>>,
}

impl Waited for Sealer {
    fn waited(&self) -> Option<RawFd> {
        None
    }
}

impl Link for Sealer {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        let n = ws::client(&mut self.frame, ws::TEXT, text, 0x1234_5678).unwrap();
        let n = self.tx.seal(&self.frame[..n], &mut self.out)?;
        black_box(&self.out[..n]);
        if !std::mem::replace(&mut self.logged, true) {
            self.inbox
                .lock()
                .unwrap()
                .push_back(br#"{"id":"l0","status":200,"result":{}}"#.to_vec());
        }
        Ok(())
    }
    fn ping(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let Some(doc) = self.inbox.lock().unwrap().pop_front() else {
            return Ok(false);
        };
        on(&doc);
        Ok(true)
    }
}

#[derive(Default)]
struct Made(VecDeque<Want>);

impl Maker for Made {
    type Link = Sealer;
    fn signer(&mut self, _: &'static Account) {}
    fn want(&mut self, what: Want) -> bool {
        self.0.push_back(what);
        true
    }
    fn got(&mut self) -> Option<Got<Sealer>> {
        let link = || Sealer {
            frame: vec![0; 1 << 15],
            out: vec![0; 1 << 15],
            tx: half(0),
            logged: false,
            inbox: Arc::default(),
        };
        Some(match self.0.pop_front()? {
            Want::Api(i) => Got::Api(i, link()),
            Want::Stream(_) => Got::Stream(link()),
            Want::Get(list, _, round) => Got::List(list, round, b"[]".to_vec()),
            Want::Rest { key, post, .. } => Got::Rest {
                key,
                post,
                status: 200,
                code: 1,
            },
        })
    }
}

struct Nowhere;

impl Keep for Nowhere {
    fn offer(&mut self, _: &State) -> bool {
        true
    }
    fn last(&mut self, _: &State) -> io::Result<()> {
        Ok(())
    }
}

fn hands() -> Hands<Made, NoGuard> {
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }]);
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    let account = made_key::account();
    Hands::new(7, account, coins, Made::default(), NoGuard, None)
}

const MS: i64 = 1_000_000;

fn print_of(id: u64, at_ms: i64) -> Timed {
    Timed {
        at: at_ms * MS,
        ev: Event::Print(Print {
            coin: Coin(0),
            px: 4_318_700_000_000,
            qty: 1_000_000,
            t_ms: at_ms,
            id,
            taker_buy: true,
        }),
    }
}

fn show(name: &str, n: usize, mut pass: impl FnMut()) {
    // the clock's own cost is a part of each sample: batches of 16
    let mut v = Vec::with_capacity(n / 16);
    for _ in 0..n / 16 {
        let from = Instant::now();
        for _ in 0..16 {
            pass();
        }
        v.push(from.elapsed().as_nanos() as f64 / 16.0);
    }
    v.sort_by(f64::total_cmp);
    println!(
        "{name:<44} min {:>8.0} p50 {:>8.0} ns (n {n})",
        v[0],
        v[v.len() / 2]
    );
}

#[test]
#[ignore = "timing, run by hand"]
fn the_road_without_a_socket() {
    made_key::both(the_road_without_a_socket_with);
}

fn the_road_without_a_socket_with() {
    let only = std::env::var("COST").ok();
    let n: usize = std::env::var("COST_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(160_000);
    let wants = |part: &str| only.as_deref().is_none_or(|o| o == part);

    let trade = br#"{"stream":"btcusdt@trade","data":{"e":"trade","E":1796342400125,"T":1796342400123,"s":"BTCUSDT","t":7123456789,"p":"43187.00","q":"0.010","X":"MARKET","m":false}}"#;
    let mut msg = vec![0x81, 126];
    msg.extend_from_slice(&(trade.len() as u16).to_be_bytes());
    msg.extend_from_slice(trade);
    let mut sym = Symbols::default();
    sym.insert(b"BTCUSDT").unwrap();

    if wants("empty") {
        // one turn of the spinning thread is some of these
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let sock = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        sock.set_nonblocking(true).unwrap();
        let mut buf = [0; 64];
        show("a read of a socket with nothing", n, || {
            let r = io::Read::read(&mut &sock, &mut buf);
            assert!(black_box(r).is_err());
        });
        let fd = std::os::fd::AsRawFd::as_raw_fd(&sock);
        let mut five = [libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        }; 5];
        show("one poll of five sockets with nothing", n, || {
            // SAFETY: the array is live and as long as said.
            black_box(unsafe { libc::poll(five.as_mut_ptr(), 5, 0) });
        });
    }

    if wants("parse") {
        show("the trade's json alone", n, || {
            black_box(parse::frame(black_box(trade), &sym));
        });
    }

    if wants("print") {
        // records of one trade each, sealed ahead
        let mut tx = half(0);
        let mut wire = Vec::new();
        let mut one = vec![0; 1024];
        // the same whatever `COST_N`: the set-up drops out of a difference of two counts
        for _ in 0..n.max(160_000) {
            let len = tx.seal(&msg, &mut one).unwrap();
            wire.extend_from_slice(&one[..len]);
        }
        let mut rx = half(0);
        let bot = Bot::new(Settings::default(), &[Rules::default()]);
        let mut live = Live::new(1, 1, bot, hands(), None, Nowhere);
        live.rules(
            Coin(0),
            Rules::new(1_000_000, 100_000, 5 * E8, true, false, Some(1_000_000)),
            false,
        );
        live.past_in();
        let mut ids = Ids::default();
        let mut out = Out::default();
        let mut plain = vec![0; 1 << 12];
        let (mut at, mut id) = (0, 0_u64);
        show("record -> parsed -> core's judgement", n, || {
            let o = rx.open(&mut wire[at..]).unwrap().unwrap();
            let len = o.end - o.start;
            plain[..len].copy_from_slice(&wire[at + o.start..at + o.end]);
            at += o.used;
            let f = ws::next(&plain[..len]).unwrap();
            let Parsed::Trade(t) = parse::frame(&plain[f.start..f.end], &sym) else {
                panic!("not a trade")
            };
            black_box(t);
            id += 1;
            black_box(ids.see(id));
            out.clear();
            live.on(print_of(id, 1_796_342_400_000 + id as i64 / 4), &mut out);
            black_box(&out);
        });
    }
    if wants("order") {
        let mut h = hands();
        let mut now = 1_796_342_400_000 * MS;
        for _ in 0..2_000 {
            now += MS;
            h.poll(Tick { at: now, mono: now });
            while h.told().is_some() {}
        }
        let mut id = 1_000;
        let mut order = || {
            id += 1;
            // under the exchange's order limits
            now += 100 * MS;
            let act = Act::Send(Order {
                id: OrderId(id),
                coin: Coin(0),
                side: Side::Long,
                kind: Kind::Take,
                px: 4_318_700_000_000,
                qty: E8 / 10,
                sig_ms: now / MS,
                at_ms: now / MS,
            });
            h.act(&act, Tick { at: now, mono: now });
        };
        // `COST_COLD=bytes`: that much other memory is written before each order, as the work between two orders does
        match std::env::var("COST_COLD")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
        {
            None => show("act -> order's record sealed", n, &mut order),
            Some(bytes) => {
                let mut other = vec![1_u8; bytes];
                let mut v: Vec<u128> = (0..1_000)
                    .map(|_| {
                        for b in other.iter_mut().step_by(64) {
                            *b = b.wrapping_add(1);
                        }
                        black_box(&mut other);
                        let from = Instant::now();
                        order();
                        from.elapsed().as_nanos()
                    })
                    .collect();
                v.sort_unstable();
                println!(
                    "act -> sealed after {bytes} other bytes: min {} p50 {} p99 {} ns (n 1000)",
                    v[0], v[500], v[990]
                );
            }
        }
        println!("held back: {:?}", h.why_held(OrderId(id)));
    }
}
