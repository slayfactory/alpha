use super::allowed;
use super::fetch::e8;
use super::stat::{band, holm, seen_at_80};
use super::trade::{
    at_limit, entry, first_second, largest_rise, pinned, trade, End, Tape, FEES_PCT, WORD,
};

const P: i64 = 100_000_000;

/// (ms, price in per mille of `P`, the buyer was the maker)
fn tape(v: &[(i64, i64, bool)]) -> Tape {
    let mut t = Tape::default();
    for &(ms, m, bm) in v {
        t.push(ms, P * m / 1000, 1.0, bm);
    }
    t
}

#[test]
fn our_price_is_the_worst_a_buyer_paid_within_a_second() {
    let t = tape(&[
        (0, 1000, false),
        (5_000, 990, true),
        (5_100, 1010, false),
        (5_600, 1030, false),
        (5_700, 1030, false),
        (6_200, 1050, false),
    ]);
    let e = entry(&t, 5_000, 1, false).unwrap();
    // 5_100 is the first buyer's print; 6_200 is over a second later
    assert_eq!((e.t, e.p, e.wait, e.k), (5_600, P * 1030 / 1000, 100, 3));
    let first = entry(&t, 5_000, 1, true).unwrap();
    assert_eq!((first.t, first.p), (5_100, P * 1010 / 1000));
    // a short takes a seller's print
    let short = entry(&t, 5_000, -1, false).unwrap();
    assert_eq!(short.t, 5_000);
}

#[test]
fn the_stop_leaves_at_the_first_seller_after_the_lag() {
    let t = tape(&[
        (0, 1000, false),
        (1_000, 940, false),
        (1_050, 930, true),
        (1_100, 920, true),
        (1_200, 990, true),
    ]);
    let e = entry(&t, 0, 1, true).unwrap();
    let got = trade(&t, e, 1, WORD);
    // crossed at 1_000; out at the first seller's print from 1_100 on
    assert_eq!(got.end, End::Near);
    assert!((got.net - (-8.0 - FEES_PCT)).abs() < 1e-9);
}

#[test]
fn the_target_is_paid_at_its_own_price_and_neither_takes_the_last() {
    let t = tape(&[(0, 1000, false), (10, 1200, false), (20, 960, false)]);
    let e = entry(&t, 0, 1, true).unwrap();
    let got = trade(&t, e, 1, WORD);
    assert_eq!(got.end, End::Far);
    assert!((got.net - (10.0 - FEES_PCT)).abs() < 1e-9);
    let flat = tape(&[(0, 1000, false), (10, 1020, false), (20, 1030, false)]);
    let got = trade(&flat, entry(&flat, 0, 1, true).unwrap(), 1, WORD);
    assert_eq!(got.end, End::Neither);
    assert!((got.net - (3.0 - FEES_PCT)).abs() < 1e-9);
}

#[test]
fn pinned_is_a_quarter_percent_given_back_of_the_price_before() {
    let held = tape(&[(0, 1000, false), (100, 1100, false), (900, 1098, false)]);
    let f = first_second(&held, 100).unwrap();
    assert!(pinned(f) && (f.jump - 10.0).abs() < 1e-9);
    let gave = tape(&[(0, 1000, false), (100, 1100, false), (900, 1090, false)]);
    assert!(!pinned(first_second(&gave, 100).unwrap()));
}

#[test]
fn the_placebo_takes_the_largest_one_second_rise() {
    let t = tape(&[
        (0, 1000, false),
        (5_000, 1000, false),
        (5_500, 1015, false),
        (5_900, 1040, false),
        (20_000, 1040, false),
    ]);
    assert_eq!(largest_rise(&t, 1_000, 3_600_000, 3.0), Some(5_500));
    assert_eq!(largest_rise(&t, 1_000, 3_600_000, 5.0), None);
}

#[test]
fn closed_days_are_refused() {
    let ms = |day: i64| day * 86_400_000;
    // 2024-01-01, 2025-12-11, 2026-10-01, 2026-12-18
    for day in [19_723, 20_433, 20_727, 20_805] {
        assert!(allowed(ms(day)).is_ok(), "{day}");
    }
    // 2023-12-31, 2025-12-12, 2026-09-30, 2026-12-19
    for day in [19_722, 20_434, 20_726, 20_806] {
        assert!(allowed(ms(day)).is_err(), "{day}");
    }
}

#[test]
fn the_archive_price_is_read_exactly() {
    assert_eq!(e8("0.0012345").unwrap(), 123_450);
    assert_eq!(e8("61234.5").unwrap(), 6_123_450_000_000);
    assert_eq!(e8("7").unwrap(), 700_000_000);
    assert_eq!(e8("2.878E-4").unwrap(), 28_780);
    assert_eq!(e8("1.2e1").unwrap(), 1_200_000_000);
}

#[test]
fn holm_over_two_and_the_band() {
    assert_eq!(holm([Some(0.02), Some(0.04)]), [true, true]);
    assert_eq!(holm([Some(0.04), Some(0.03)]), [false, false]);
    assert_eq!(holm([Some(0.06), Some(0.01)]), [false, true]);
    assert_eq!(holm([Some(0.01), None]), [true, false]);
    let b = band(&[(1, 9.9), (2, 9.9), (3, -5.1), (4, 9.9)]);
    assert!((b.paid - 75.0).abs() < 1e-9 && b.paid_lo <= 75.0 && b.paid_hi >= 75.0);
    assert!(seen_at_80(75, 45).unwrap() > 45.0);
}

#[test]
fn the_limit_is_a_late_buyer_and_a_higher_price() {
    let wall = tape(&[(0, 1000, false), (700, 1020, false), (900, 1030, false)]);
    assert_eq!(at_limit(&wall, 100, 1), Some(true));
    // the buyer comes at once: not the wall
    assert_eq!(at_limit(&wall, 650, 1), Some(false));
    let low = tape(&[(0, 1000, false), (700, 1020, false)]);
    assert_eq!(at_limit(&low, 100, 1), Some(false));
}
