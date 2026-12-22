//! `book late` by hand: one rule each.

use super::*;

/// A long lot filled at 100 at ms 1 000 (bounce at 900), gone at 5 000 at 101, a MACD exit: model = 1 % less 1.4 + 3.5 bps.
fn long() -> Trade {
    Trade {
        phase: "0".into(),
        job: "j".into(),
        coin: "AUSDT".into(),
        pos: "1".into(),
        lot: "1".into(),
        sd: 1,
        t_in: 1000,
        t_out: 5000,
        how: 30,
        p_in: 100.0,
        p_out: 101.0,
        filled: 500.0,
        mfe: 0.0,
        mae: 0.0,
        size: 500.0,
        planned: 5.0,
        partial: false,
        net: 0.01 - 4.9e-4,
        real: 0.0,
        deep: 0.0,
        unknown: false,
        taken: false,
    }
}

fn book(bid: f64, ask: f64) -> Book {
    Book {
        bid,
        ask,
        age: 10,
        sgap: -1,
        b: [1e9; 14],
        a: [1e9; 14],
    }
}

#[test]
fn a_touch_is_at_or_beyond_and_strictly_before_the_arrival() {
    let t = [900, 910, 950, 1000];
    let p = [102.0, 100.0, 99.9, 99.0];
    let at = |x| at_or_beyond(1.0, 100.0, x, 0.1);
    assert_eq!(first_touch(&t, &p, 900, 1000, at), Some(910));
    // strictly beyond: the print at our price does not count
    assert_eq!(
        first_touch(&t, &p, 900, 1000, |x| 100.0 - x > 0.05),
        Some(950)
    );
    // the print at the arrival itself meets the order
    assert_eq!(first_touch(&t, &p, 900, 910, at), None);
    // a short is touched from below
    assert!(at_or_beyond(-1.0, 100.0, 100.0, 0.1));
    assert!(!at_or_beyond(-1.0, 100.0, 99.8, 0.1));
}

#[test]
fn a_trade_touched_later_than_the_arrival_is_unchanged() {
    let t = long();
    assert_eq!(fate(&t, 1000, Some(1000), None), Fate::Unchanged);
    assert_eq!(fate(&t, 1000, None, None), Fate::Unchanged);
}

#[test]
fn a_late_order_crosses_when_the_other_side_stands_at_our_price_or_better() {
    let t = long();
    let better = book(99.0, 99.5);
    let Fate::Crossed { px, capped } = fate(&t, 1150, Some(960), Some(&better)) else {
        panic!("it must cross");
    };
    assert!((99.5..99.6).contains(&px) && !capped);
    // at our price exactly: filled at the limit, never worse
    let mut thin = book(99.9, 100.0);
    thin.a = [500.0; 14];
    let Fate::Crossed { px, capped } = fate(&t, 1150, Some(960), Some(&thin)) else {
        panic!("it must cross");
    };
    assert_eq!((px, capped), (100.0, true));
}

#[test]
fn a_late_order_rests_when_the_price_is_back_or_the_book_unknown() {
    let t = long();
    let back = book(100.4, 100.5);
    assert_eq!(
        fate(&t, 1150, Some(960), Some(&back)),
        Fate::Resting { unknown: false }
    );
    assert_eq!(
        fate(&t, 1150, Some(960), None),
        Fate::Resting { unknown: true }
    );
    let mut old = book(99.0, 99.5);
    old.age = MAX_AGE_MS + 1;
    assert_eq!(
        fate(&t, 1150, Some(960), Some(&old)),
        Fate::Resting { unknown: true }
    );
}

#[test]
fn a_trade_the_base_closed_before_the_arrival_is_apart() {
    let mut t = long();
    t.t_out = 1100;
    assert_eq!(
        fate(&t, 1150, Some(960), Some(&book(99.0, 99.5))),
        Fate::Before
    );
}

#[test]
fn the_exit_at_our_own_price_gives_the_stored_result_back() {
    let t = long();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} {b}");
    // walked
    let e = exit_of(&t, t.net, Some(0.008), 0.001);
    close(net_of(1, 100.0, MAKER_BPS, e), 0.008);
    // a better price and the taker fee, the exit the same
    let new = net_of(1, 99.0, TAKER_BPS, e);
    close(new, e.px / 99.0 - 1.0 - 7.0e-4);
    // unknown book: the model less the gap
    let e = exit_of(&t, t.net, None, 0.001);
    close(net_of(1, 100.0, MAKER_BPS, e), t.net - 0.001);
    // netted: a maker exit at the model price, no gap
    let mut n = long();
    n.how = HOW_NETTED;
    n.net = 0.01 - 2.8e-4;
    let e = exit_of(&n, n.net, Some(n.net), 0.001);
    close(net_of(1, 100.0, MAKER_BPS, e), n.net);
}

#[test]
fn the_two_bounds_keep_or_drop_a_resting_order() {
    let item = Item {
        trade: long(),
        exit: exit_of(&long(), long().net, Some(0.008), 0.0),
        known: true,
        t_bounce: 900,
        seen: Seen {
            at: Some(910),
            ..Seen::default()
        },
    };
    let items = [item];
    let mut books = Answers::new();
    books.insert(("AUSDT".into(), 1150), Some(book(100.4, 100.5)));
    assert_eq!(variant(&items, 250, false, false, &books).len(), 1);
    assert_eq!(variant(&items, 250, false, true, &books).len(), 0);
    // not touched strictly beyond: unchanged in both
    assert_eq!(variant(&items, 250, true, true, &books).len(), 1);
    books.insert(("AUSDT".into(), 1150), Some(book(99.0, 99.5)));
    let v = variant(&items, 250, false, true, &books);
    let t = v.first().unwrap();
    assert!(t.taken && t.t_in == 1150 && t.p_in < 100.0 && t.net > 0.008);
}

#[test]
fn the_replay_counts_the_order_the_engine_took_back() {
    // ref 110, blow to 100 at 1 000, bounce at 1 001, a new low 20 ms later (in flight), bounce again, filled 80 ms later
    let t = [0, 1000, 1001, 1021, 1022, 1102];
    let p = [110.0, 100.0, 102.0, 99.0, 101.0, 98.9];
    let (back, bounce) = replay(&t, &p, 0, 1000, 1102, 1.0, 0.1);
    assert_eq!((back, bounce), (1, Some(1022)));
}

#[test]
fn the_sentence_needs_both_bounds_below_zero() {
    assert_eq!(
        sentence(&[(250, false, -5.0, 1.0), (250, true, -50.0, -10.0)]),
        "не видно"
    );
    assert_eq!(
        sentence(&[(250, false, -5.0, -1.0), (250, true, -50.0, -10.0)]),
        "задержка 0,25 с стоит 5.0 $ (как в базе) - 50.0 $ (как 0)"
    );
}

#[test]
fn the_worst_quarter_and_the_volume_band() {
    assert!((worst_quarter(vec![1.0, 5.0, 2.0, 4.0, 3.0]) - 4.5).abs() < 1e-12);
    assert_eq!(band_of(Some(1e6)), 0);
    assert_eq!(band_of(Some(5e6)), 1);
    assert_eq!(band_of(Some(1e9)), 4);
    assert_eq!(band_of(None), 5);
}
