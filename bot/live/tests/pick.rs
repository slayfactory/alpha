//! TK-1129, `lines_pick N`: the chooser whole, against a made exchange whose connections are quick or slow. Each connection says
//! the same prints, later by its own delay; the standing line's copies come through the first thread's end of the tap.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used)]

use alpha_bot_live::address::Address;
use alpha_bot_live::clock::now_ns;
use alpha_bot_live::engine::Shared;
use alpha_bot_live::pick::{tap, Ask, Chooser, Outcome, Place};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn trade(id: u64) -> Vec<u8> {
    let text = format!(
        r#"{{"stream":"c0usdt@trade","data":{{"e":"trade","E":{id},"T":{id},"s":"C0USDT","t":{id},"p":"1.5","q":"1","X":"MARKET","m":false}}}}"#
    );
    let mut out = vec![0x81, 126];
    out.extend_from_slice(&(text.len() as u16).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
    out
}

/// A print of the made market: its id and when it was made.
type Made = (u64, Instant);

/// One comparison against an exchange whose `n`th connection is `delays_ms[n]` late, `None` = closed at once; the standing
/// line of slot 0 is 20 ms late.
fn compare(delays_ms: &'static [Option<u64>]) -> Outcome {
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

    let lines: Arc<Mutex<Vec<Sender<Made>>>> = Arc::default();
    let accepting = lines.clone();
    std::thread::spawn(move || {
        for delay in delays_ms {
            let (mut sock, _) = listener.accept().unwrap();
            sock.set_nodelay(true).unwrap();
            let server = server.clone();
            let (send, made) = channel::<Made>();
            accepting.lock().unwrap().push(send);
            std::thread::spawn(move || {
                let mut tls = ServerConnection::new(server).unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    tls.complete_io(&mut sock).unwrap();
                    let mut got = [0; 1024];
                    if let Ok(n) = tls.reader().read(&mut got) {
                        request.extend_from_slice(&got[..n]);
                    }
                }
                let mut say = |bytes: &[u8]| {
                    tls.writer().write_all(bytes).is_ok() && {
                        let mut wire = Vec::new();
                        while tls.wants_write() {
                            tls.write_tls(&mut wire).unwrap();
                        }
                        sock.write_all(&wire).is_ok()
                    }
                };
                say(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n");
                let Some(delay) = *delay else { return };
                for (id, at) in made {
                    let due = at + Duration::from_millis(delay);
                    std::thread::sleep(due.saturating_duration_since(Instant::now()));
                    if !say(&trade(id)) {
                        return;
                    }
                }
            });
        }
    });

    let (mut standing, flags, tapped) = tap();
    let done = Arc::new(AtomicBool::new(false));
    let market = {
        let (done, lines) = (done.clone(), lines.clone());
        std::thread::spawn(move || {
            for id in 1.. {
                if done.load(Relaxed) {
                    return;
                }
                let at = Instant::now();
                standing.print(0, 0, id, now_ns() + 20_000_000);
                for line in lines.lock().unwrap().iter() {
                    let _ = line.send((id, at));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        })
    };
    let tls = Arc::new(client);
    let mut chooser = Chooser {
        address: Address {
            rest: ("127.0.0.1".into(), port),
            stream: ("127.0.0.1".into(), port),
            archive: ("127.0.0.1".into(), port),
            tls,
        },
        flags,
        tapped,
        shared: Arc::new(Shared::default()),
        measure: Duration::from_secs(1),
    };
    let outcome = chooser.compare(&Ask {
        places: vec![Place {
            slot: 0,
            coins: 1,
            wanted: true,
        }],
        coins: vec![(0, "C0USDT".into())],
        candidates: delays_ms.len(),
    });
    done.store(true, Relaxed);
    market.join().unwrap();
    outcome
}

#[test]
fn the_quickest_candidate_takes_the_slow_line_s_place() {
    let outcome = compare(&[Some(30), Some(0), Some(30)]);
    assert_eq!(outcome.moves.len(), 1, "{:?}", outcome.words);
    assert_eq!(outcome.moves[0].slot, 0);
    assert_eq!(outcome.moves[0].have, ["C0USDT"]);
    let said = outcome
        .words
        .iter()
        .any(|w| w.starts_with("line 0 moves to candidate 1 "));
    assert!(said, "{:?}", outcome.words);
}

#[test]
fn candidates_that_are_all_dead_move_nothing() {
    let outcome = compare(&[None, None]);
    assert!(outcome.moves.is_empty(), "{:?}", outcome.words);
}
