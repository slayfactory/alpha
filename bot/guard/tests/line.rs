//! The guard's real connection against an answer that comes byte by byte: it is given up, the lane is free again.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::{Duration, Instant};

use alpha_bot_guard::{Https, Lane, Rest};

#[test]
fn an_answer_that_drips_is_given_up() {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let der = made.cert.der().clone();
    let key = rustls::pki_types::PrivateKeyDer::try_from(made.key_pair.serialize_der()).unwrap();
    let ring = Arc::new(rustls::crypto::ring::default_provider());
    let server = rustls::ServerConfig::builder_with_provider(ring.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![der.clone()], key)
        .unwrap();
    let mut roots = rustls::RootCertStore::empty();
    roots.add(der).unwrap();
    let client = rustls::ClientConfig::builder_with_provider(ring)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let listen = TcpListener::bind("localhost:0").unwrap();
    let port = listen.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (sock, _) = listen.accept().unwrap();
        let tls = rustls::ServerConnection::new(Arc::new(server)).unwrap();
        let mut s = BufReader::new(rustls::StreamOwned::new(tls, sock));
        let mut line = String::new();
        while line != "\r\n" {
            line.clear();
            if s.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
        }
        let head = b"HTTP/1.1 200 X\r\nContent-Length: 100\r\n\r\n";
        let _ = s.get_mut().write_all(head);
        // a byte each half second: no single wait of 2 s is ever over
        for _ in 0..100 {
            std::thread::sleep(Duration::from_millis(500));
            if s.get_mut().write_all(b"x").is_err() || s.get_mut().flush().is_err() {
                return;
            }
        }
    });
    let mut rest = Https::start("localhost", port, Arc::new(client), "").unwrap();
    let from = Instant::now();
    rest.start(Lane::Read, "POST", "/".into());
    let answer = loop {
        if let Some((_, answer)) = rest.done() {
            break answer;
        }
        assert!(from.elapsed() < Duration::from_secs(8), "the lane is held");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(answer.is_err(), "{answer:?}");
    assert!(from.elapsed() >= Duration::from_secs(2));
}
