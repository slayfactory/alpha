use alpha_bot::types::{Act, Coin, Kind, Order, OrderId, Side};

use super::*;
use crate::{json, Symbol};

fn coins() -> Coins {
    Coins::new(vec![Contract {
        symbol: Symbol::new(b"MAGMAUSDT").unwrap(),
        tick: 1_000,
        step: 10_000_000,
    }])
}

fn writer(session: bool) -> Writer {
    let key = if session {
        Key::ed25519_pkcs8(&made_up_ed25519()).unwrap()
    } else {
        Key::hmac(b"made-up-secret")
    };
    let mut w = Writer::new(
        1_798_000_000,
        Account::new(b"MADEUPKEY", key, session).unwrap(),
    );
    // the fixed texts below are written without a window; its own test has it
    w.windows = crate::Windows {
        entry_ms: 0,
        close_ms: 0,
        other_ms: 0,
    };
    w
}

/// A PKCS#8 of a made-up seed: the fixed header of an Ed25519 key and 32 bytes of 7.
fn made_up_ed25519() -> Vec<u8> {
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    der
}

fn order(kind: Kind, side: Side) -> Act {
    Act::Send(Order {
        id: OrderId(5),
        coin: Coin(0),
        side,
        kind,
        px: if kind == Kind::Market { 0 } else { 103_479_000 },
        qty: 36_450_000_000,
        sig_ms: 0,
        at_ms: 0,
    })
}

fn text(w: &Writer, act: &Act) -> String {
    let mut out = Vec::with_capacity(REQUEST_MAX);
    w.act(act, &coins(), 1_798_000_123_456, &mut out).unwrap();
    assert!(json::parse(&out).is_some());
    String::from_utf8(out).unwrap()
}

#[test]
fn a_session_entry_is_the_fixed_text_with_its_holes() {
    assert_eq!(
        text(&writer(true), &order(Kind::Entry, Side::Short)),
        concat!(
            r#"{"id":"n5","method":"order.place","params":{"newClientOrderId":"r1798000000-5","positionSide":"SHORT","#,
            r#""price":"1.03479","quantity":"364.5","side":"SELL","symbol":"MAGMAUSDT","timeInForce":"GTX","#,
            r#""timestamp":1798000123456,"type":"LIMIT"}}"#
        )
    );
}

#[test]
fn closes_name_the_positions_side_and_never_reduce_only() {
    let w = writer(true);
    let take = text(&w, &order(Kind::Take, Side::Short));
    assert!(take.contains(r#""positionSide":"SHORT""#) && take.contains(r#""side":"BUY""#));
    assert!(take.contains(r#""timeInForce":"GTC""#));
    let stop = text(&w, &order(Kind::StopLimit, Side::Long));
    assert!(stop.contains(r#""positionSide":"LONG""#) && stop.contains(r#""side":"SELL""#));
    assert!(stop.contains(r#""timeInForce":"GTC""#));
    let market = text(&w, &order(Kind::Market, Side::Long));
    assert!(market.contains(r#""type":"MARKET""#));
    assert!(!market.contains("price") && !market.contains("timeInForce"));
    for t in [take, stop, market] {
        assert!(!t.contains("reduceOnly") && !t.contains("signature") && !t.contains("apiKey"));
    }
}

#[test]
fn signed_one_by_one_the_signature_covers_the_sorted_query() {
    let w = writer(false);
    let t = text(&w, &order(Kind::Entry, Side::Long));
    let v = json::parse(t.as_bytes()).unwrap();
    let params = v.get(b"params").unwrap();
    let mut names: Vec<&[u8]> = Vec::new();
    let mut query = Vec::new();
    for (name, value) in params.fields().filter(|(n, _)| *n != b"signature") {
        if !names.is_empty() {
            query.push(b'&');
        }
        names.push(name);
        query.extend_from_slice(name);
        query.push(b'=');
        match value.text() {
            Some(s) => query.extend_from_slice(s),
            None => query.extend(value.uint().unwrap().to_string().bytes()),
        }
    }
    assert!(names.is_sorted(), "{names:?}");
    let mut want = Vec::new();
    w.account().sign(&query, false, &mut want);
    assert_eq!(
        params.get(b"signature").and_then(json::Val::text),
        Some(&want[..])
    );
    assert_eq!(
        params.get(b"apiKey").and_then(json::Val::text),
        Some(&b"MADEUPKEY"[..])
    );
}

#[test]
fn cancel_and_question_by_our_own_id() {
    let w = writer(true);
    let (id, coin, sig_ms) = (OrderId(9), Coin(0), 0);
    assert_eq!(
        text(&w, &Act::Cancel { id, coin, sig_ms }),
        r#"{"id":"x9","method":"order.cancel","params":{"origClientOrderId":"r1798000000-9","symbol":"MAGMAUSDT","timestamp":1798000123456}}"#
    );
    assert!(text(&w, &Act::Ask { id, coin, sig_ms })
        .starts_with(r#"{"id":"q9","method":"order.status""#));
}

#[test]
fn logon_listen_key_and_positions() {
    let mut out = Vec::new();
    writer(true).logon(7, &mut out).unwrap();
    let v = json::parse(&out).unwrap();
    assert_eq!(
        v.get(b"method").and_then(json::Val::text),
        Some(&b"session.logon"[..])
    );
    assert!(v.get(b"params").and_then(|p| p.get(b"signature")).is_some());
    assert_eq!(writer(false).logon(7, &mut out), Err(Unsendable::Key));
    writer(true).listen_key(&mut out);
    assert_eq!(
        out,
        br#"{"id":"s","method":"userDataStream.start","params":{"apiKey":"MADEUPKEY"}}"#
    );
    writer(true).positions(7, 0, &mut out);
    assert_eq!(
        out,
        br#"{"id":"p0","method":"v2/account.position","params":{"timestamp":7}}"#
    );
}

#[test]
fn a_number_off_the_step_is_not_sent() {
    let w = writer(true);
    let mut out = Vec::new();
    let mut o = match order(Kind::Entry, Side::Long) {
        Act::Send(o) => o,
        _ => unreachable!(),
    };
    o.px += 1;
    assert_eq!(
        w.act(&Act::Send(o), &coins(), 1, &mut out),
        Err(Unsendable::Price)
    );
    o.px = 103_479_000;
    o.qty += 1;
    assert_eq!(
        w.act(&Act::Send(o), &coins(), 1, &mut out),
        Err(Unsendable::Quantity)
    );
    o.qty = 0;
    assert_eq!(
        w.act(&Act::Send(o), &coins(), 1, &mut out),
        Err(Unsendable::Quantity)
    );
    o.coin = Coin(3);
    assert_eq!(
        w.act(&Act::Send(o), &coins(), 1, &mut out),
        Err(Unsendable::UnknownCoin)
    );
    assert!(out.is_empty());
}

#[test]
fn exits_go_before_entries() {
    let acts = [
        order(Kind::Entry, Side::Long),
        Act::Cancel {
            id: OrderId(1),
            coin: Coin(0),
            sig_ms: 0,
        },
        order(Kind::Market, Side::Long),
    ];
    let sent: Vec<bool> = in_send_order(acts.iter()).map(urgent).collect();
    assert_eq!(sent, [true, true, false]);
}

#[test]
fn every_order_has_its_window() {
    let w = {
        let mut w = writer(true);
        w.windows = Default::default();
        w
    };
    let mut out = Vec::new();
    for (kind, window) in [
        (Kind::Entry, 100),
        (Kind::Take, 1_000),
        (Kind::StopLimit, 1_000),
        (Kind::Market, 1_000),
    ] {
        let mut act = order(kind, Side::Short);
        if let (Kind::Market, Act::Send(o)) = (kind, &mut act) {
            o.px = 0;
        }
        w.act(&act, &coins(), 7, &mut out).unwrap();
        let text = String::from_utf8_lossy(&out).into_owned();
        assert!(
            text.contains(&format!("\"recvWindow\":{window},")),
            "{text}"
        );
    }
}
