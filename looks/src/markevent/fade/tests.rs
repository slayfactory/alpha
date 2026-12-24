//! Hand-made prints: the way in, the way out, one lot a coin, a reset row, a row on the block's edge.

use super::day::Day;
use super::lots::{lot, one, rule1, rule2, Fill};
use super::rec::{self, block, is_open, record, Rec};
use super::{DAY_MS, FIRST_DAY};
use crate::markevent::rows::Mark;

/// (ms, price, the taker sold, $)
fn day(prints: &[(i64, f64, bool, f64)]) -> Day {
    Day {
        t: prints.iter().map(|x| x.0).collect(),
        p: prints.iter().map(|x| x.1).collect(),
        sell: prints.iter().map(|x| x.2).collect(),
        usd: prints.iter().map(|x| x.3).collect(),
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_way_in_takes_the_first_500_dollars_of_our_side() {
    let d = day(&[
        (1_000, 100.0, true, 900.0),
        (1_010, 101.0, false, 200.0),
        (1_020, 99.0, true, 900.0),
        (1_030, 102.0, false, 400.0),
        (12_000, 103.0, false, 900.0),
    ]);
    // buying: 200 $ at 101 and 300 $ of the next at 102, the sells are not ours
    let (p, ms) = d.vwap(1_000, true, 500.0).unwrap_or((0.0, 0));
    assert!(close(p, 500.0 / (200.0 / 101.0 + 300.0 / 102.0)) && ms == 30);
    assert!(close(d.first(1_000, true), 101.0) && close(d.first(1_000, false), 100.0));
    // the print 11 s later is past the 10 s, but still the first print of our side
    assert!(d.vwap(1_031, true, 500.0).is_none());
    assert!(close(d.first(1_031, true), 103.0));
    assert!(d.first(12_001, true).is_nan());
}

/// The row of `s` with the given move, read over `prints`.
fn row(d: &Day, day_no: i64, s: i64, moved: f64) -> Option<Rec> {
    let mark = Mark {
        t: s,
        mark: 1e10,
        index: 1e10,
    };
    let step = rec::Step {
        moved,
        reset: false,
        gap: false,
        debt: 0.0,
        cap: false,
    };
    record(d, day_no, 0, &mark, step, (0.01, false))
}

#[test]
fn the_lot_sells_a_rise_and_buys_it_back() {
    let s = FIRST_DAY * DAY_MS + 3_600_000;
    let d = day(&[
        (s - 12_000, 100.0, false, 1_000.0),
        (s - 500, 101.5, false, 1_000.0),
        (s + 100, 102.5, false, 1_000.0),
        (s + 260, 103.0, true, 1_000.0),
        (s + 270, 103.2, false, 1_000.0),
        (s + 10_100, 102.0, false, 1_000.0),
        (s + 10_200, 101.8, true, 1_000.0),
    ]);
    let r = row(&d, FIRST_DAY, s, 1.5).expect("a record");
    assert!(
        rule2(&r) && rule1(&r),
        "1 % in 10 s and 0.3 % further by + 200"
    );
    // against a rise: we sell at + 250 (103.0) and buy at + 10 000 (102.0)
    let x = lot(&r, Fill::Big(250, 10_000), 1.0);
    assert!(close(x, -(102.0 / 103.0 - 1.0) * 100.0), "{x}");
    let f = lot(&r, Fill::First(250, 10_000), 1.0);
    assert!(close(x, f));
}

#[test]
fn a_row_at_the_end_of_the_day_has_no_way_out_and_a_quiet_second_before_is_no_row() {
    let s = (FIRST_DAY + 1) * DAY_MS - 5_000;
    let d = day(&[
        (s - 500, 100.0, false, 1_000.0),
        (s + 260, 101.0, true, 1_000.0),
    ]);
    let r = row(&d, FIRST_DAY, s, 1.5).expect("a record");
    assert!(lot(&r, Fill::Big(250, 10_000), 1.0).is_nan());
    assert!(row(&d, FIRST_DAY, s + 2_000, 1.5).is_none());
}

fn at(coin: u32, s: i64) -> Rec {
    let d = day(&[
        (s - 12_000, 100.0, false, 1_000.0),
        (s - 500, 102.0, false, 1_000.0),
        (s + 100, 103.0, false, 1_000.0),
    ]);
    let mut r = row(&d, FIRST_DAY, s, 1.5).expect("a record");
    r.coin = coin;
    r
}

#[test]
fn one_lot_a_coin_at_a_time() {
    let s = FIRST_DAY * DAY_MS + 3_600_000;
    let recs = vec![at(0, s), at(0, s + 9_999), at(0, s + 10_000), at(1, s + 1)];
    assert_eq!(one(&recs, 0, rule1, 10_000), vec![0, 2, 3]);
    assert_eq!(
        one(&recs, 1, rule1, 10_000),
        Vec::<usize>::new(),
        "day 1 is open"
    );
}

#[test]
fn a_reset_row_is_no_row() {
    let m = |t: i64, mark: f64, index: f64| Mark { t, mark, index };
    let t = FIRST_DAY * DAY_MS;
    let v = [
        m(t, 100.0, 100.0),
        m(t + 1_000, 101.0, 101.0),
        // 2 s apart
        m(t + 3_000, 103.0, 103.0),
        // the mark 20 % off the index, not at the cap
        m(t + 4_000, 104.5, 87.0),
        m(t + 5_000, 106.0, 106.0),
    ];
    let steps = rec::steps(&v);
    assert_eq!(
        steps.iter().map(|s| s.reset).collect::<Vec<_>>(),
        [true, false, true, true, false]
    );
    let want = rec::wanted(&v, &steps, i64::MAX, &|_| true);
    let rows: Vec<usize> = want.values().flatten().copied().collect();
    assert!(
        rows.contains(&1) && !rows.contains(&2) && !rows.contains(&3),
        "{rows:?}"
    );
    // the last half hour before the coin left
    assert!(rec::wanted(&v, &steps, t, &|_| true).is_empty());
}

#[test]
fn a_quiet_second_with_nothing_near_it_is_in_the_pool() {
    let t = FIRST_DAY * DAY_MS;
    let m = |s: i64, mark: f64| Mark {
        t: t + s,
        mark,
        index: mark,
    };
    // no row of 1 % and no blow anywhere: the quiet second is still read, the row of 0.5 % is neither
    let v = [m(0, 100.0), m(1_000, 100.01), m(2_000, 100.51)];
    let want = rec::wanted(&v, &rec::steps(&v), i64::MAX, &|_| true);
    assert_eq!(want.into_values().flatten().collect::<Vec<_>>(), [1]);
}

#[test]
fn a_block_is_three_days_and_its_edge_goes_to_the_next() {
    assert_eq!(
        (block(FIRST_DAY), block(FIRST_DAY + 2), block(FIRST_DAY + 3)),
        (1, 1, 2)
    );
    // blocks 1 - 3 open, 4 closed, 5 open
    assert!(is_open(FIRST_DAY + 8) && !is_open(FIRST_DAY + 9) && !is_open(FIRST_DAY + 11));
    assert!(is_open(FIRST_DAY + 12));
}
