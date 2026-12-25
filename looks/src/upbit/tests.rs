use super::measure::{
    first_taker, jump, left, own_jumps, spread, which_first, First, Tape, MIN, SEC,
};
use super::stat::{by_notice, tail};
use crate::notices::speed::first_away;

const P: i64 = 100_000_000;

/// (ms, price in per mille of `P`)
fn hand(v: &[(i64, i64)]) -> (Vec<i64>, Vec<i64>) {
    v.iter().map(|&(t, m)| (t, P * m / 1000)).unzip()
}

#[test]
fn the_hearing_and_the_first_jump() {
    let (t, p) = hand(&[
        (-500, 1000),
        (100, 1005),
        (300, 1012),
        (900, 1060),
        (1_200, 1040),
        (1_400, 1100),
    ]);
    // 1 % away from the last print before the stamp: the print of 300 ms, and 2 % at 900 ms
    assert_eq!(first_away(&t, &p, 0, 120_000, 1), Some(300));
    assert_eq!(first_away(&t, &p, 0, 120_000, 2), Some(900));
    let tape = Tape { t: &t, p: &p };
    let j = jump(&tape, 300).unwrap();
    // from the last print before h (100.5) to the furthest within [h, h + 1 s] = 1200 ms; 1400 ms is outside
    assert!((j.pct - (106.0 / 100.5 - 1.0) * 100.0).abs() < 1e-9);
    assert_eq!((j.prints, j.prints_half), (3, 2));
}

#[test]
fn which_barrier_comes_first_and_the_way_of_the_news() {
    let (t, p) = hand(&[(0, 1000), (SEC, 984), (2 * SEC, 1031), (70 * MIN, 1200)]);
    let tape = Tape { t: &t, p: &p };
    // - 1.6 % comes before + 3.1 %
    assert_eq!(which_first(&tape, 0, 1, (30, 15)), Some(First::Down));
    // the news down: the same fall is half of the way for, the rise is against
    assert_eq!(which_first(&tape, 0, -1, (30, 15)), Some(First::Down));
    assert_eq!(which_first(&tape, 0, -1, (15, 30)), Some(First::Up));
    // a print exactly at the barrier counts, and nothing after 60 minutes does
    assert_eq!(which_first(&tape, 0, 1, (31, 16)), Some(First::Down));
    assert_eq!(which_first(&tape, 0, 1, (50, 25)), Some(First::Neither));
    let l = left(&tape, 0, 1).unwrap();
    assert!((l.for_pct - 3.1).abs() < 1e-9 && (l.against_pct + 1.6).abs() < 1e-9);
    let [at_1m, ..] = l.at;
    assert!((at_1m - 3.1).abs() < 1e-9);
    assert!(left(&tape, -1, 1).is_none());
}

#[test]
fn a_walk_gives_the_upper_barrier_one_third() {
    // 7 of 10 against 1/3: 1 - P(X <= 6) = (120*2^3 + 45*2^2 + 10*2 + 1) / 3^10
    assert!((tail(7, 10, 1.0 / 3.0) - 1161.0 / 59049.0).abs() < 1e-12);
    assert!((tail(0, 10, 1.0 / 3.0) - 1.0).abs() < 1e-12);
    // two pairs of one notice are one bet, a split notice is dropped
    assert_eq!(
        by_notice(&[(1, true), (1, true), (2, false), (3, true), (3, false)]),
        (1, 2, 1)
    );
}

#[test]
fn own_jumps_keep_out_of_the_notices_hour() {
    let hour = 60 * MIN;
    let (t, p) = hand(&[
        (0, 1000),
        // a jump 1 min after the start, inside the notice's hour
        (MIN, 1000),
        (MIN + 500, 1030),
        // a jump 3 hours later
        (3 * hour, 1030),
        (3 * hour + 2 * SEC, 1030),
        (3 * hour + 2 * SEC + 500, 1060),
        // and one 5 minutes after it: the same hour, not counted
        (3 * hour + 5 * MIN, 1060),
        (3 * hour + 5 * MIN + 500, 1090),
        // a fall is not a rise
        (6 * hour, 1090),
        (6 * hour + 2 * SEC, 1040),
    ]);
    let tape = Tape { t: &t, p: &p };
    let mut got = Vec::new();
    own_jumps(&tape, 0, 2.0, true, &[0], &mut got);
    assert_eq!(got, vec![3 * hour + 2 * SEC + 500]);
    let mut fall = Vec::new();
    own_jumps(&tape, 0, 2.0, false, &[0], &mut fall);
    assert_eq!(fall, vec![6 * hour + 2 * SEC]);
    assert_eq!(spread(&[1, 2, 3, 4], 2), vec![1, 3]);
}

#[test]
fn our_taker_print_is_the_side_of_the_news() {
    let (t, p) = hand(&[(0, 1000), (10, 1001), (20, 1002), (30, 1003)]);
    let tape = Tape { t: &t, p: &p };
    // true: the buyer was the maker, a seller took
    let maker_buy = [false, true, false, true];
    assert_eq!(
        first_taker(&tape, &maker_buy, 5, 1),
        Some((20, P / 1000 * 1002))
    );
    assert_eq!(
        first_taker(&tape, &maker_buy, 5, -1),
        Some((10, P / 1000 * 1001))
    );
    assert_eq!(first_taker(&tape, &maker_buy, 31, 1), None);
}
