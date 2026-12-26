use super::lines::{parse_trade, parse_ws, CAP_PER_MIN};
use super::read::{clock_ms, quantiles, reading, sums, troubles, Late, Moment, Way};
use super::trigger::{BurstGate, Detector, RateGuard};
use super::wire::{parse_response, refusal};
use super::Row;

#[test]
fn jump_needs_two_percent_from_a_print_a_second_old() {
    let mut d = Detector::default();
    assert_eq!(d.print("A", 10_000, 100.0), None);
    // 3 % inside the same second: no print is old enough.
    assert_eq!(d.print("A", 10_500, 103.0), None);
    // The last print at least 1 s old is the one of 10 000 (100.0).
    assert_eq!(d.print("A", 11_200, 101.9), None);
    assert_eq!(d.print("A", 11_300, 98.0), Some("jump"));
    // Now the last old print is 103.0 (10 500).
    assert_eq!(d.print("A", 11_600, 102.0), None);
    // A quiet coin: the old print may be minutes old; another coin does not mix in.
    assert_eq!(d.print("B", 11_600, 1.0), None);
    assert_eq!(d.print("B", 200_000, 1.02), Some("jump"));
}

#[test]
fn crowd_is_300_prints_inside_24_ms() {
    let mut d = Detector::default();
    for _ in 0..299 {
        assert_eq!(d.print("A", 1_000, 1.0), None);
    }
    // 24 ms later the first ones have left the window.
    for _ in 0..299 {
        assert_eq!(d.print("A", 1_024, 1.0), None);
    }
    assert_eq!(d.print("A", 1_047, 1.0), Some("crowd"));
}

#[test]
fn one_burst_in_ten_seconds() {
    let mut g = BurstGate::default();
    assert!(g.admit(1_000));
    assert!(!g.admit(10_999));
    assert!(g.admit(11_000));
}

#[test]
fn rate_guard_caps_any_minute() {
    let mut g = RateGuard::new(CAP_PER_MIN, 60_000);
    // The planned worst minute: 2 a second and six bursts of 20 = 240.
    for i in 0..240 {
        assert!(g.allow(i * 250));
    }
    for i in 240..CAP_PER_MIN {
        assert!(g.allow(60_000 - 1 - i64::try_from(CAP_PER_MIN - i).unwrap_or(0)));
    }
    assert!(!g.allow(59_999));
    assert!(g.allow(60_000));
}

#[test]
fn refusals() {
    for s in [403, 418, 429, 451] {
        assert!(refusal(s));
    }
    assert!(!refusal(200));
    assert!(!refusal(503));
}

#[test]
fn http_response_whole_and_in_parts() {
    let full = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nX-Mbx-Used-Weight-1m: 7\r\n\r\nabcd";
    assert_eq!(parse_response(&full[..full.len() - 1]), Ok(None));
    let r = parse_response(full).unwrap().unwrap();
    assert_eq!((r.status, r.body.as_slice()), (200, &b"abcd"[..]));
    assert_eq!(r.header("x-mbx-used-weight-1m"), Some("7"));
    let chunked =
        b"HTTP/1.1 429 Too Many\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nab\r\n1\r\nc\r\n0\r\n\r\n";
    assert_eq!(parse_response(&chunked[..chunked.len() - 5]), Ok(None));
    let r = parse_response(chunked).unwrap().unwrap();
    assert_eq!((r.status, r.body.as_slice()), (429, &b"abc"[..]));
}

#[test]
fn raw_trade_and_not_the_batched_one() {
    let t = r#"{"stream":"a@trade","data":{"e":"trade","E":5,"s":"AUSDT","t":1,"p":"1.5","q":"2","T":4,"X":"MARKET","m":true}}"#;
    assert_eq!(parse_trade(t), Some(("AUSDT".to_string(), 4, 5, 1.5)));
    assert_eq!(parse_trade(&t.replace("\"1.5\"", "\"0\"")), None);
    assert_eq!(
        parse_trade(&t.replace("\"e\":\"trade\"", "\"e\":\"aggTrade\"")),
        None
    );
    assert_eq!(parse_trade(r#"{"result":null,"id":1}"#), None);
}

#[test]
fn row_and_way() {
    let mut w = Way::default();
    let row = Row {
        line: "rest",
        burst: Some((0, "AUSDT", 7)),
        send_ns: 5_000_000,
        recv_ns: 9_000_000,
        server_ms: Some(8),
        status: 200,
        weight: None,
        ip: "1.2.3.4",
    };
    w.row(row.tsv().trim_end_matches('\n'));
    let key = ("rest".to_string(), true);
    assert_eq!(w.half.get(&key), Some(&vec![2.0]));
    assert_eq!(w.gate.get(&key), Some(&vec![3.0]));
    assert_eq!(w.bursts.len(), 1);
    assert_eq!(w.bad, 0);
}

#[test]
fn moment_rows_as_feed_lateness() {
    let mut late = Late::default();
    late.moments
        .entry("A".into())
        .or_default()
        .insert(100, Moment::default());
    for (t, us) in [
        (76, 9_000),
        (77, 8_000),
        (100, 3_000),
        (100, 4_000),
        (101, 1_000),
    ] {
        late.stamp_line(&format!("A\t{t}\t{t}\t{}", t * 1_000_000 + us * 1_000));
    }
    let m = late.moments["A"][&100].clone();
    // 76 is 24 ms before the moment: outside the window.
    assert_eq!(
        (m.first, m.last, m.worst),
        (Some(3.0), Some(4.0), Some(8.0))
    );
}

#[test]
fn reading_rule_and_tables() {
    let mut s = vec![4.0, 4.9, 5.5, 6.9, 9.5];
    let r = reading("ws", &mut s);
    assert!(
        r.contains("half 5.50 ms, fewer than 30 moments: no row is named"),
        "{r}"
    );
    assert!(r.contains("4 ms (191 %): 40 of 100"), "{r}");
    let r = reading("ws", &mut s.repeat(6));
    assert!(r.contains("at most the row of 5 ms = 163 %"), "{r}");
    assert!(reading("ws", &mut []).contains("no moment"));
    assert_eq!(
        quantiles(&mut [3.0, 1.0, 2.0]),
        "| 3 | 1.00 | 1.00 | 2.00 | 2.00 | 2.00 | 2.00 |"
    );
    let c = "1790000000,A9FE,metadata,3,1790000000.0,-0.000012,0.000001,0.000002";
    assert!(clock_ms(c).is_some_and(|x| (x - 0.012).abs() < 1e-9), "{c}");
}

/// A made-up moment: the print at `T`, heard 3 ms later; a request sent at T+4, at the gate at T+6, back at T+8 (the exchange's time). Our clock reads
/// `off` ms more.
fn sum_with_clock_off(off: i64) -> (f64, f64, (f64, f64)) {
    let t = 1_000_000;
    let ns = |ms: i64| (t + ms + off) * 1_000_000;
    let mut way = Way::default();
    let row = Row {
        line: "ws",
        burst: Some((0, "AUSDT", t)),
        send_ns: ns(4),
        recv_ns: ns(8),
        server_ms: Some(t + 6),
        status: 200,
        weight: None,
        ip: "1.2.3.4",
    };
    way.row(row.tsv().trim_end_matches('\n'));
    let mut late = Late::default();
    late.moments
        .entry("AUSDT".into())
        .or_default()
        .insert(t, Moment::default());
    late.stamp_line(&format!("AUSDT\t{t}\t{t}\t{}", ns(3)));
    let (s, by_half) = sums(&way, &late, "ws", false);
    let (beside, _) = sums(&way, &late, "ws", true);
    assert_eq!((s.len(), by_half), (1, 0));
    let bounds = way.clock.values().next().copied().unwrap_or_default();
    (s[0], beside[0], bounds)
}

#[test]
fn our_clock_50_ms_off_leaves_the_sum() {
    for off in [-50, 0, 50] {
        let (s, beside, (lo, hi)) = sum_with_clock_off(off);
        // 3 ms of news + 2 ms of way.
        assert!((s - 5.0).abs() < 1e-9, "off {off}: {s}");
        // Half of there and back keeps the error.
        assert!((beside - 5.0 - f64::from(i32::try_from(off).unwrap_or(0))).abs() < 1e-9);
        // The exchange's clock less ours is -off.
        let want = -f64::from(i32::try_from(off).unwrap_or(0));
        assert!(lo <= want && want <= hi, "off {off}: {lo}..{hi}");
    }
}

#[test]
fn ws_time_answer_and_failures_counted() {
    let t = r#"{"id":"7","status":200,"result":{"serverTime":5},"rateLimits":[{"rateLimitType":"REQUEST_WEIGHT","count":3}]}"#;
    let a = parse_ws(t, "7");
    assert!(a.is_some_and(|a| (a.server_ms, a.status, a.weight) == (Some(5), 200, Some(3))));
    assert!(parse_ws(t, "8").is_none());
    let e = [
        r#"{"event":"request_failed","line":"ws"}"#,
        r#"{"event":"request_failed","line":"ws"}"#,
        r#"{"event":"burst"}"#,
    ];
    let n = troubles(e.iter().map(ToString::to_string));
    assert_eq!(n.len(), 1);
    assert_eq!(n.get(&("request_failed".into(), "ws".into())), Some(&2));
}
