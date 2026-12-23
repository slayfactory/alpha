//! Made-up updates: a snapshot, a delta, a removed level, a stale book, a missing hour.

use super::*;
use crate::wickentry::book::hour::{Dec, Raw};

fn row(tx: i64, u: i64, snap: bool, bid: bool, price: u64, qty: u64) -> Raw {
    Raw {
        tx,
        u,
        pu: -1,
        snap,
        bid,
        price: Dec { m: price, dp: 2 },
        qty: Dec { m: qty, dp: 0 },
    }
}

fn rows() -> Rows {
    let mut t = Rows::default();
    for r in [
        row(1_000, 10, true, false, 101, 100),
        row(1_000, 10, true, false, 102, 500),
        row(1_000, 10, true, true, 99, 300),
        // delta: the best ask is taken out, a level changes
        row(1_020, 11, false, false, 101, 0),
        row(1_020, 11, false, true, 99, 400),
        // update 12 is lost
        row(5_000, 13, false, false, 103, 7),
    ] {
        t.push(&r);
    }
    t
}

fn look(r: &Read) -> &Look {
    match r {
        Read::Look(l) => l,
        other => panic!("{other:?}"),
    }
}

#[test]
fn snapshot_delta_removed_level_stale_and_broken() {
    let t = rows();
    let got = replay(
        Some(&t),
        &[
            (5_000, true),
            (999, true),
            (1_000, true),
            (1_019, false),
            (4_000, true),
            (1_020, false),
        ],
    )
    .unwrap();
    // before the snapshot there is no book
    assert_eq!(got[1], Read::NoBook);
    assert_eq!(look(&got[2]).levels, [(1.01, 100.0), (1.02, 500.0)]);
    assert_eq!(look(&got[2]).age, 0);
    assert_eq!(look(&got[3]).levels, [(0.99, 300.0)]);
    assert_eq!(look(&got[3]).age, 19);
    assert_eq!(look(&got[5]).levels, [(0.99, 400.0)]);
    // stale: the last update is 2 980 ms old, the removed level stays out
    assert_eq!(look(&got[4]).levels, [(1.02, 500.0)]);
    assert_eq!(look(&got[4]).age, 2_980);
    assert!(!look(&got[4]).broken);
    assert!(look(&got[0]).broken);
    assert_eq!(look(&got[0]).levels, [(1.02, 500.0), (1.03, 7.0)]);
}

#[test]
fn a_missing_hour_is_not_an_empty_book() {
    assert_eq!(replay(None, &[(1, true)]).unwrap(), [Read::NoFile]);
    assert_eq!(gaps(&rows(), 1_000, 5_000), [20, 3_980]);
}

#[test]
fn a_rise_whose_quotes_waited() {
    // Binance at 1.10, the extreme 1.12; Bybit still asks 1.00 (300 $) and 1.05 (1 050 $)
    let m = measure(
        &[(1.0, 300.0), (1.05, 1_000.0), (1.099, 10.0)],
        1.0,
        1.0,
        1.10,
        1.12,
    );
    assert!((m.usd - 1_350.0).abs() < 1e-9);
    // 300 $ at 1.00 and 200 $ at 1.05
    let average = 500.0 / (300.0 + 200.0 / 1.05);
    assert!((m.left.unwrap() - (1.10 / average - 1.0) * 100.0).abs() < 1e-9);
    assert!((m.ahead.unwrap() - 12.0).abs() < 1e-9);
    assert!(!m.cut);
}

#[test]
fn a_fall_read_on_the_bids_and_a_book_too_short() {
    // Binance at 0.90, the extreme 0.89; the factor moves Bybit's bid of 0.90 to 0.909, one side short of it
    let m = measure(&[(0.90, 100.0)], 1.01, -1.0, 0.90, 0.89);
    assert!(m.left.is_none());
    assert!((m.ahead.unwrap() - (1.0 - 0.89 / 0.909) * 100.0).abs() < 1e-9);
    // 0.909 is 0.99 % over 0.90: not a whole per cent
    assert!(m.usd.abs() < 1e-9);
    assert!(!m.cut);
    let deep = measure(&[(1.0, 100.0)], 1.0, -1.0, 0.90, 0.89);
    assert!((deep.usd - 100.0).abs() < 1e-9);
    assert!(deep.cut);
}

#[test]
fn a_count_without_its_largest_coin() {
    let c = Count::of(["B", "A", "B", "C", "B"].into_iter());
    assert_eq!((c.n, c.coins, c.top.as_str(), c.top_n), (5, 3, "B", 3));
    assert_eq!(c.cells(), "5\t3\tB\t3\t2");
    assert_eq!(Count::of(std::iter::empty()).cells(), "0\t0\t-\t0\t0");
}

#[test]
fn only_the_takers_of_the_blows_side_and_only_behind_prices_count() {
    let bn = Series::new([(1_000, 1.10), (1_010, 1.10)]);
    // a rise: buys count; 1.00 is behind, 1.095 is not; a sell is not a taker of a rise
    let prints = [
        (1_001, false, 1.0, 300.0),
        (1_002, false, 1.095, 50.0),
        (1_003, true, 1.0, 900.0),
    ];
    let got = between(&prints, &bn, 1.0, 1.0);
    assert_eq!((got.all, got.behind), (2, 1));
    assert!((got.all_usd - 350.0).abs() < 1e-9 && (got.behind_usd - 300.0).abs() < 1e-9);
}
