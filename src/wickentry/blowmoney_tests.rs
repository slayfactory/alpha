//! The $ of a blow counted by hand.

use super::{eaten, money, pearson, quantile, ranks, upto, Money, Stored};
use crate::wickentry::whoblow::Tape;

/// `(t, price, quantity x 1e6, buyer was the maker)`
type Print = (i64, i64, i64, bool);

/// A price of 1 $ ×1e8 is 100_000_000; a quantity of 1 is 1_000_000.
const USD: i64 = 100_000_000;

fn of(v: &[Print], sd: i64, t0: i64, ext: i64) -> Money {
    let t: Vec<i64> = v.iter().map(|x| x.0).collect();
    let p: Vec<i64> = v.iter().map(|x| x.1).collect();
    let q: Vec<i64> = v.iter().map(|x| x.2).collect();
    let bm: Vec<bool> = v.iter().map(|x| x.3).collect();
    let tp = Tape {
        t: &t,
        p: &p,
        q: &q,
        bm: &bm,
    };
    money(&tp, sd, t0, ext)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

const ONE: i64 = 1_000_000;

/// A rise (our side -1) from 100 to 105: the buyers' $ are its own, the sellers' the other side's.
#[test]
fn a_rise() {
    let m = of(
        &[
            (8_000, 99 * USD, 7 * ONE, false),
            // `ref`: the last print at or before t0 - 1000
            (9_000, 100 * USD, 5 * ONE, false),
            (9_500, 100 * USD, ONE, false),
            (10_000, 101 * USD, 2 * ONE, false),
            (10_000, 101 * USD, 3 * ONE, true),
            (10_000, 103 * USD, ONE, false),
            (10_004, 105 * USD, ONE, false),
            // after `E` in the same millisecond: not read
            (10_004, 106 * USD, 9 * ONE, false),
        ],
        -1,
        10_000,
        105 * USD,
    );
    assert_eq!(m.status, "ok");
    assert_eq!((m.ref_tape, m.t_first, m.t_e), (100 * USD, 9_500, 10_004));
    assert!(
        close(m.own_usd, 100.0 + 202.0 + 103.0 + 105.0),
        "{}",
        m.own_usd
    );
    assert!(close(m.other_usd, 303.0), "{}", m.other_usd);
    // more than 2 % over 100: 103 and 105
    assert!(close(m.far_usd, 208.0), "{}", m.far_usd);
    assert_eq!((m.own_prints, m.own_ms, m.span_ms), (4, 3, 504));
    assert!(close(m.way_pct, 5.0));
}

/// A fall (our side 1) from 100 to 95: the sellers (buyer was the maker) are its own side; 98 is not beyond 2 %.
#[test]
fn a_fall() {
    let m = of(
        &[
            (9_000, 100 * USD, ONE, true),
            (10_000, 98 * USD, 2 * ONE, true),
            (10_001, 99 * USD, ONE, false),
            (10_002, 95 * USD, ONE, true),
        ],
        1,
        10_000,
        95 * USD,
    );
    assert_eq!(m.status, "ok");
    assert!(close(m.own_usd, 196.0 + 95.0), "{}", m.own_usd);
    assert!(close(m.other_usd, 99.0));
    assert!(close(m.far_usd, 95.0), "{}", m.far_usd);
    assert_eq!((m.own_prints, m.own_ms, m.span_ms), (2, 2, 2));
}

/// A print exactly at `ref`'s price inside the span counts; one at `ref`'s time (t0 - 1000) is `ref` itself and does not.
#[test]
fn a_print_at_ref() {
    let m = of(
        &[
            (9_000, 100 * USD, 4 * ONE, false),
            (9_001, 100 * USD, 2 * ONE, false),
            (10_000, 105 * USD, ONE, false),
        ],
        -1,
        10_000,
        105 * USD,
    );
    assert!(close(m.own_usd, 305.0), "{}", m.own_usd);
    assert_eq!((m.own_prints, m.t_first), (2, 9_001));
}

/// No print after `ref` reaches `E`, `E` on the wrong side of `ref`, nothing before `t0 - 1000`, sellers alone on a rise: unknown.
#[test]
fn an_empty_span_is_unknown() {
    let v = [(9_000, 100 * USD, ONE, false)];
    let none = of(&v, -1, 10_000, 105 * USD);
    assert_eq!(none.status, "no-ext");
    assert!(none.own_usd.is_nan());
    assert_eq!(of(&v, -1, 10_000, 99 * USD).status, "no-way");
    assert_eq!(of(&v, -1, 9_500, 105 * USD).status, "no-ref");
    let other = [
        (9_000, 100 * USD, ONE, false),
        (10_000, 105 * USD, ONE, true),
    ];
    let m = of(&other, -1, 10_000, 105 * USD);
    assert_eq!(m.status, "no-own");
    assert!(close(m.other_usd, 105.0));
}

/// $ 10 per band on the bids, 20 on the asks.
fn book(age: f64) -> Stored {
    let mut bids = [0.0; 14];
    let mut asks = [0.0; 14];
    let mut n = 0.0;
    for (b, a) in bids.iter_mut().zip(&mut asks) {
        n += 1.0;
        (*b, *a) = (10.0 * n, 20.0 * n);
    }
    Stored {
        age,
        bid: 99.0,
        ask: 100.0,
        bids,
        asks,
    }
}

/// Between two bands a straight line; from nothing at the best; past the last band the last band.
#[test]
fn the_dollars_up_to_a_price() {
    let side = book(0.0).asks;
    assert!(close(upto(&side, 0.025), 10.0));
    // 2.5 % lies half way from the 2 % band (9th) to the 3 % band (10th)
    assert!(close(upto(&side, 2.5), 190.0), "{}", upto(&side, 2.5));
    assert!(close(upto(&side, 40.0), 280.0));
    assert!(upto(&side, 0.0).is_nan());
}

#[test]
fn the_book_of_the_eaten_side() {
    let b = book(500.0);
    let rise = eaten(-1, 103.0, Some(&b));
    assert_eq!(rise.status, "ok");
    assert!(close(rise.near_usd, 180.0) && close(rise.dist_pct, 3.0));
    assert!(close(rise.upto_usd, 200.0), "{}", rise.upto_usd);
    let fall = eaten(1, 97.02, Some(&b));
    assert!(close(fall.near_usd, 90.0) && close(fall.dist_pct, 2.0));
    assert!(close(fall.upto_usd, 90.0));
    assert_eq!(eaten(1, 97.0, Some(&book(2001.0))).status, "old-or-none");
    assert_eq!(eaten(1, 97.0, None).status, "not-stored");
}

#[test]
fn quantiles_and_ranks_by_hand() {
    assert!(close(quantile(&[1.0, 2.0, 4.0], 0.75), 3.0));
    assert!(quantile(&[], 0.5).is_nan());
    assert_eq!(ranks(&[5.0, 1.0, 5.0, 0.0]), vec![3.5, 2.0, 3.5, 1.0]);
    assert!(close(pearson(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]), 1.0));
}
