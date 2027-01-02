use super::*;
use crate::xtape::Tape;

/// A long filled at 1 000 at 100.00 (x1e8), stop 1 % below (99.00), the step 0.01.
fn entry() -> Entry {
    Entry {
        sd: 1,
        send: 900,
        arrive: 904,
        fill: 1_000,
        from: 0,
        p_in: 100.0e8,
        size: 100.0,
        s: 0.01,
        still: true,
        fee_in: MAKER,
    }
}

/// (ms, price, the taker sold), 100 000 $ each.
fn tape(prints: &[(i64, f64, bool)]) -> Tape {
    let mut t = Tape::default();
    for &(ms, px, sold) in prints {
        t.t.push(ms);
        #[allow(clippy::cast_possible_truncation)]
        t.p.push((px * 1e8).round() as i64);
        t.v.push(100_000.0);
        t.bm.push(sold);
    }
    t
}

fn sale<'a>(tape: &'a Tape, e: &'a Entry, decide: i64) -> Sale<'a> {
    Sale {
        tape,
        e,
        step: 1.0e6,
        decide,
        fees: OURS,
    }
}

fn arm(exchange: bool, ms: i64, cure: Cure) -> Late {
    Late {
        name: "t".into(),
        exchange,
        ms,
        busy_only: false,
        cure,
        venue: false,
    }
}

fn plan(busy: &[i64]) -> Plan {
    Plan {
        arms: arms(),
        busy: busy.iter().copied().collect(),
        door: DOOR,
    }
}

#[test]
fn news_is_late_only_in_a_busy_minute_for_the_busy_arms() {
    let p = plan(&[2]);
    let mut a = arm(true, 65, Cure::Nothing);
    assert_eq!(p.late(&a, 5), 65);
    a.busy_only = true;
    assert_eq!(p.late(&a, 5), 0);
    assert_eq!(p.late(&a, 2 * MINUTE_MS + 5), 65);
}

#[test]
fn own_stop_waits_for_the_news_and_the_exchange_stop_does_not() {
    // the touch at 2 000, a lower market behind it, and a lower one still later
    let t = tape(&[
        (1_000, 100.0, true),
        (2_000, 99.0, true),
        (2_005, 98.9, true),
        (2_070, 98.0, true),
        (2_200, 97.0, true),
        (2_400, 96.0, true),
    ]);
    let e = entry();
    let s = sale(&t, &e, 60_000);
    let p = plan(&[]);
    let own = p.left(&arm(false, 0, Cure::Nothing), &s);
    let late = p.left(&arm(false, 65, Cure::Nothing), &s);
    let exchange = p.left(&arm(true, 65, Cure::Nothing), &s);
    assert!(own.stopped && late.stopped && exchange.stopped);
    // our own sale meets the market that much later: a worse price
    assert!(late.exit.net < own.exit.net);
    // the standing limit is there at once; only the sale of its rest is late
    assert!(exchange.unfilled);
    assert_eq!(exchange.exit.t, 2_200);
}

/// The stop touched at 2 000, then the bounce: the next seller's print is over the level, then the price runs on.
fn wick() -> Tape {
    tape(&[
        (1_000, 100.0, true),
        (2_000, 98.9, true),
        (2_003, 99.5, true),
        (2_020, 99.5, true),
        (2_200, 97.0, true),
        (2_400, 96.0, true),
        (3_100, 90.0, true),
    ])
}

#[test]
fn the_exchange_stop_sells_at_its_level_and_never_at_the_bounce() {
    let t = wick();
    let e = entry();
    let s = sale(&t, &e, 60_000);
    let p = plan(&[]);
    let (lot, own) = p.lot(&arm(false, 0, Cure::Nothing), &s, "a", 0);
    assert!((own.exit.net - s.net(99.5e8, TAKER)).abs() < 1e-12 && lot.market == lot.limit);
    let (lot, got) = p.lot(&arm(true, 0, Cure::Nothing), &s, "a", 0);
    assert!((got.exit.net - s.net(99.0e8, MAKER)).abs() < 1e-12);
    assert_eq!(lot.market.t, AT_LEVEL);
    // touched before it stands (9 ms after the send at 900): our own sale
    let early = tape(&[(905, 98.9, true), (912, 99.5, true), (940, 99.5, true)]);
    let s = sale(&early, &e, 60_000);
    let got = p.lot(&arm(true, 0, Cure::Nothing), &s, "a", 0).1;
    assert!(got.exit.net > s.net(99.0e8, MAKER));
}

#[test]
fn a_stop_further_out_leaves_the_bounce_to_our_own_sale_and_sells_when_that_does_not_come() {
    let t = wick();
    let e = entry();
    let s = sale(&t, &e, 60_000);
    let p = plan(&[]);
    let far = |silent| Cure::Far(Far { bps: 100, silent });
    let got = p.left(&arm(true, 0, far(0)), &s);
    assert!((got.exit.net - s.net(99.5e8, TAKER)).abs() < 1e-12);
    // the line is dead for 1 s: the stop at 98.0 is reached at 2 200 and sells there
    let got = p.left(&arm(true, 0, far(1_000)), &s);
    assert!(got.exit.t < 3_000 && got.flag != 0);
    // no stop on the exchange: our sale meets what is there a second later
    let bare = p.left(&arm(false, 0, far(1_000)), &s);
    assert!(bare.exit.net < got.exit.net);
}

#[test]
fn the_colour_sale_is_late_and_the_standing_stop_may_still_fire() {
    let t = tape(&[
        (1_000, 100.0, true),
        (3_000, 101.0, true),
        (3_010, 101.0, true),
        (3_100, 99.0, true),
        (3_300, 98.0, true),
        (3_600, 98.0, true),
    ]);
    let e = entry();
    let s = sale(&t, &e, 3_005);
    let p = plan(&[]);
    assert!(!p.left(&arm(false, 0, Cure::Nothing), &s).stopped);
    assert_eq!(p.left(&arm(false, 250, Cure::Nothing), &s).exit.t, 3_300);
    assert!(p.left(&arm(true, 250, Cure::Nothing), &s).stopped);
}

#[test]
fn the_lot_is_sold_at_once_after_the_news_was_late_for_m_ms() {
    let t = tape(&[
        (1_000, 100.0, true),
        (1_100, 101.0, true),
        (2_100, 102.0, true),
        (9_000, 100.5, true),
    ]);
    let e = entry();
    let s = sale(&t, &e, 8_000);
    let p = plan(&[0]);
    // late 65 from the fill, 1 000 ms more: in the book at 1 000 + 65 + 1 000 + 4
    let got = p.left(&arm(true, 65, Cure::Sell(1_000)), &s);
    assert_eq!(got.exit.t, 2_100);
    assert_eq!(
        p.at_once(&arm(true, 65, Cure::Sell(1_000)), &s, 1_500, 1_000),
        None
    );
    assert_eq!(p.at_once(&arm(true, 0, Cure::Sell(0)), &s, 9_000, 0), None);
    // no busy minute in the lot's life: nothing is late
    assert_eq!(
        plan(&[5]).at_once(&arm(true, 65, Cure::Sell(0)), &s, 9_000, 0),
        None
    );
}

#[test]
fn the_late_colour_sale_as_a_limit_fills_at_the_decisions_price() {
    // the price known at the decision is 101; the market is lower when the order arrives, then comes back past it
    let t = tape(&[
        (1_000, 100.0, true),
        (3_000, 101.0, true),
        (3_050, 100.5, true),
        (3_500, 101.5, false),
        (9_000, 100.0, true),
    ]);
    let e = entry();
    let s = sale(&t, &e, 3_010);
    let p = plan(&[]);
    let got = p.left(&arm(true, 65, Cure::Rest(1_000)), &s);
    assert_eq!(got.exit.t, 3_500);
    let want = s.net(101.0e8, MAKER);
    assert!((got.exit.net - want).abs() < 1e-12);
}

#[test]
fn five_coins_make_a_minute_busy() {
    let lot = |coin: &str, send: i64| Lot {
        stream: Stream::V4,
        grid: 0,
        coin: coin.to_owned(),
        sd: 1,
        send,
        arrive: send + 4,
        fill: send + 4,
        line: false,
        size: 5.0,
        p_in: 1.0,
        price: 1.0,
        share: 0.0,
        limit: Exit { t: send, net: 0.0 },
        market: Exit { t: send, net: 0.0 },
        quals: Vec::new(),
        walk: None,
        book: true,
    };
    let mut lots: Vec<Lot> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|c| lot(c, 10))
        .collect();
    lots.extend(["a", "b", "c", "d"].iter().map(|c| lot(c, MINUTE_MS + 10)));
    assert_eq!(busy_minutes(lots.iter()), std::iter::once(0).collect());
}

#[test]
fn a_sends_lots_add_up_by_span_and_side() {
    let mut by = Sums::new();
    let line = "ex65b\t2026-03-02\tAAAUSDT\t-1\t5\t4\t8.0000\t6.0000\t-1.0000\t0\t0\t0\t0\t4\t-4.0000\t-2.0000\t-1.5000";
    add(&mut by, line).unwrap_or_else(|e| unreachable!("{e}"));
    let got = by.get(&("ex65b".to_owned(), "feb-jul", "short")).copied();
    let Some((sends, made)) = got else {
        unreachable!("no row")
    };
    assert_eq!(
        (sends, made.all.n, made.unfilled.n, made.rejected.n),
        (1, 4, 4, 0)
    );
    assert!((made.unfilled.worst + 1.5).abs() < 1e-12);
    assert!(by.contains_key(&("ex65b".to_owned(), "year", "all")));
}
