//! TK-1129, the first thread's connections. N1 and N2 of `tk1129-verifier-2027-01-01-road.md`: a fresh connection that is dead
//! already does not take the place of the living one; messages that came with the upgrade's answer are given without waiting
//! for further bytes. The second pass of the road: a read takes 16 KB at most and loses nothing, and one connection is read to
//! its end before the next one's copies.

#![cfg(target_os = "linux")]

use alpha_bot_live::conn::Conn;
use alpha_bot_live::core::NoCore;
use alpha_bot_live::engine::{Cmd, Engine, LinkWhat, Rec, Shared};
use alpha_bot_live::parse::Symbols;
use alpha_bot_live::ring::ring;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{channel, sync_channel, Sender};
use std::sync::Arc;
use std::time::Duration;

const UPGRADE: &[u8] = b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n";

fn trade(id: u64) -> Vec<u8> {
    let text = format!(
        r#"{{"stream":"btcusdt@trade","data":{{"e":"trade","E":{id},"T":{id},"s":"BTCUSDT","t":{id},"p":"43187.00","q":"0.010","X":"MARKET","m":false}}}}"#
    );
    let mut out = vec![0x81, 126];
    out.extend_from_slice(&(text.len() as u16).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
    out
}

/// What the server writes after the request, every piece in one write of the socket: records of a piece each, and TLS's own
/// farewell after them if `bye`.
struct Say {
    records: Vec<Vec<u8>>,
    bye: bool,
}

fn send(tls: &mut ServerConnection, sock: &mut TcpStream, say: &Say) {
    let mut wire = Vec::new();
    for r in &say.records {
        tls.writer().write_all(r).unwrap();
        while tls.wants_write() {
            tls.write_tls(&mut wire).unwrap();
        }
    }
    if say.bye {
        tls.send_close_notify();
        while tls.wants_write() {
            tls.write_tls(&mut wire).unwrap();
        }
    }
    sock.write_all(&wire).unwrap();
}

/// One connection of a made server: `first` is written when the request is in, what comes on the channel afterwards.
fn open(first: Say) -> (Conn, Sender<Say>) {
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
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (says, said) = channel::<Say>();
    std::thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        let mut tls = ServerConnection::new(Arc::new(server)).unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            tls.complete_io(&mut sock).unwrap();
            let mut got = [0; 1024];
            if let Ok(n) = tls.reader().read(&mut got) {
                request.extend_from_slice(&got[..n]);
            }
        }
        send(&mut tls, &mut sock, &first);
        for say in said {
            send(&mut tls, &mut sock, &say);
        }
        // open until the test ends
        std::thread::sleep(Duration::from_secs(5));
    });
    let conn = Conn::open("127.0.0.1", port, "/stream", Arc::new(client), true).unwrap();
    (conn, says)
}

fn given(conn: &mut Conn) -> usize {
    let mut n = 0;
    conn.poll(|_, _| n += 1).unwrap();
    n
}

#[test]
fn messages_with_the_upgrades_answer_are_given_at_once() {
    // in the answer's own record
    let mut one = UPGRADE.to_vec();
    one.extend(trade(1));
    one.extend(trade(2));
    let (mut conn, _keep) = open(Say {
        records: vec![one],
        bye: false,
    });
    assert_eq!(given(&mut conn), 2);
    assert_eq!(given(&mut conn), 0);
    // in the next record of the same write
    let (mut conn, _keep) = open(Say {
        records: vec![UPGRADE.to_vec(), trade(1)],
        bye: false,
    });
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(given(&mut conn), 1);
}

#[test]
fn a_connection_that_ends_in_the_read_of_its_first_print_does_not_replace_the_living_one() {
    let answer = || Say {
        records: vec![UPGRADE.to_vec()],
        bye: false,
    };
    let ((old, old_says), (new, new_says)) = (open(answer()), open(answer()));
    let mut sym = Symbols::default();
    sym.insert(b"BTCUSDT").unwrap();
    let shared = Arc::new(Shared::default());
    let (producer, mut log) = ring::<Rec>(1 << 10);
    let (cmds, rx) = sync_channel(4);
    let mut engine = Engine::new(sym, NoCore, producer, shared.clone(), rx, 1, false);
    for conn in [old, new] {
        let conn = Box::new(conn);
        assert!(cmds.send(Cmd::Link { slot: 0, conn }).is_ok());
    }
    engine.step();
    new_says
        .send(Say {
            records: vec![trade(1)],
            bye: true,
        })
        .unwrap();
    std::thread::sleep(Duration::from_millis(100));
    engine.step();
    old_says
        .send(Say {
            records: vec![trade(2)],
            bye: false,
        })
        .unwrap();
    std::thread::sleep(Duration::from_millis(100));
    engine.step();
    let (mut prints, mut links) = (Vec::new(), Vec::new());
    while let Some(r) = log.pop() {
        match r {
            Rec::Print(p) => prints.push(p.id),
            Rec::Link { what, .. } => links.push(what),
            _ => {}
        }
    }
    assert_eq!(links, [LinkWhat::Up], "the living one stays");
    // the dead one's print is heard, and the living one goes on
    assert_eq!(prints, [1, 2]);
    assert_eq!(shared.want.load(Relaxed), 1, "another is asked for");
}

#[test]
fn a_message_longer_than_a_read_comes_whole() {
    let (mut conn, says) = open(Say {
        records: vec![UPGRADE.to_vec()],
        bye: false,
    });
    let long = |n: usize, byte: u8| {
        let mut out = vec![0x81, 126];
        out.extend_from_slice(&(n as u16).to_be_bytes());
        out.resize(out.len() + n, byte);
        out
    };
    // a record as long as a record may be, and a message over three of them
    let big = long(40_000, b'b');
    let mut records = vec![long(16_380, b'a')];
    records.extend(big.chunks(16_000).map(<[u8]>::to_vec));
    records.push(long(5, b'c'));
    says.send(Say {
        records,
        bye: false,
    })
    .unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let mut got = Vec::new();
    while conn.poll(|p, _| got.push((p.len(), p[0]))).unwrap() {}
    assert_eq!(got, [(16_380, b'a'), (40_000, b'b'), (5, b'c')]);
}

#[test]
fn a_connection_is_read_to_its_end_before_the_next_ones_copies() {
    let answer = || Say {
        records: vec![UPGRADE.to_vec()],
        bye: false,
    };
    let ((first, first_says), (second, second_says)) = (open(answer()), open(answer()));
    let mut sym = Symbols::default();
    sym.insert(b"BTCUSDT").unwrap();
    let shared = Arc::new(Shared::default());
    let (producer, mut log) = ring::<Rec>(1 << 12);
    let (cmds, rx) = sync_channel(4);
    let mut engine = Engine::new(sym, NoCore, producer, shared.clone(), rx, 2, false);
    for (slot, conn) in [first, second].into_iter().enumerate() {
        let conn = Box::new(conn);
        assert!(cmds.send(Cmd::Link { slot, conn }).is_ok());
    }
    engine.step();
    // 500 prints, some 90 KB, waiting on both
    for says in [&first_says, &second_says] {
        let records = (1..=500).map(trade).collect();
        says.send(Say {
            records,
            bye: false,
        })
        .unwrap();
    }
    std::thread::sleep(Duration::from_millis(200));
    engine.step();
    let mut from = [0, 0];
    while let Some(r) = log.pop() {
        if let Rec::Print(p) = r {
            from[usize::from(p.slot)] += 1;
        }
    }
    assert_eq!(from, [500, 0]);
    assert_eq!(shared.again.load(Relaxed), 500);
}

#[test]
fn a_dry_print_is_the_first_print_and_leaves_the_connection_as_it_was() {
    let (mut conn, says) = open(Say {
        records: vec![UPGRADE.to_vec()],
        bye: false,
    });
    let say = |records| {
        says.send(Say {
            records,
            bye: false,
        })
        .unwrap()
    };
    let heard = |conn: &mut Conn| {
        std::thread::sleep(Duration::from_millis(50));
        let mut got = Vec::new();
        while conn.poll(|p, _| got.push(p.to_vec())).unwrap() {}
        got
    };
    conn.dry(|_| panic!("nothing heard yet"));
    say(vec![trade(1)]);
    assert_eq!(heard(&mut conn), [&trade(1)[4..]]);
    say(vec![trade(2)]);
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(1));
        let mut dried = Vec::new();
        conn.dry(|p| dried = p.to_vec());
        assert_eq!(dried, &trade(1)[4..]);
    }
    assert_eq!(heard(&mut conn), [&trade(2)[4..]]);
}
