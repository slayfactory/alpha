//! TK-1125 spec v8 EK5 (c): tests of `regimesource` (the bar of a coin, the tick bar of a minute, the lists).

use super::regimesource::{read_fail_list, report, tape_bar, CoinSrc};

fn same(c: &mut CoinSrc, n: usize) {
    for _ in 0..n {
        c.minute((101.0, 102.0, 99.0), (101.0, 102.0, 99.0));
    }
}

#[test]
fn a_coin_passes_at_99_percent_agreement_and_1_percent_one_sided() {
    let mut c = CoinSrc::default();
    same(&mut c, 990);
    // 10 minutes with a wrong close (1.0 % of 1 000: the bar is >= 99 %, so exactly at it)
    for _ in 0..10 {
        c.minute((101.5, 102.0, 99.0), (101.0, 102.0, 99.0));
    }
    assert_eq!(
        (c.compared, c.eq_close, c.eq_high, c.eq_low),
        (1000, 990, 1000, 1000)
    );
    assert!(c.pass());
    c.minute((101.5, 102.0, 99.0), (101.0, 102.0, 99.0));
    assert!(!c.pass(), "989 / 1001 closes agree: below 99 %");
}

#[test]
fn a_wrong_high_or_low_alone_fails_the_coin_and_a_minute_in_neither_source_is_ignored() {
    let mut c = CoinSrc::default();
    same(&mut c, 900);
    for _ in 0..100 {
        c.minute((101.0, 103.0, 99.0), (101.0, 102.0, 99.0));
    }
    assert_eq!((c.eq_close, c.eq_high), (1000, 900));
    assert!(!c.pass());
    let mut d = CoinSrc::default();
    same(&mut d, 1000);
    for _ in 0..50 {
        d.minute(
            (f64::NAN, f64::NAN, f64::NAN),
            (f64::NAN, f64::NAN, f64::NAN),
        );
    }
    assert_eq!(d.compared + d.only_tape + d.only_m42, 1000);
    assert!(d.pass());
}

#[test]
fn minutes_known_in_one_source_only_are_counted_and_fail_above_one_percent() {
    let mut c = CoinSrc::default();
    same(&mut c, 990);
    for _ in 0..5 {
        c.minute((101.0, 102.0, 99.0), (f64::NAN, f64::NAN, f64::NAN));
    }
    for _ in 0..5 {
        c.minute((f64::NAN, f64::NAN, f64::NAN), (101.0, 102.0, 99.0));
    }
    assert_eq!((c.only_tape, c.only_m42), (5, 5));
    assert!(c.pass(), "10 of 1 000 minutes: exactly 1 %");
    c.minute((101.0, 102.0, 99.0), (f64::NAN, f64::NAN, f64::NAN));
    assert!(!c.pass());
    assert!(
        !CoinSrc::default().pass(),
        "no minute compared: never a pass"
    );
}

#[test]
fn the_tick_bar_of_a_minute_is_close_high_low_of_its_prints_and_unknown_when_empty() {
    let t = [0, 10, 59_999, 60_000, 90_000, 125_000];
    let p = [10.0, 12.0, 9.0, 20.0, 25.0, 1.0];
    assert_eq!(tape_bar(&t, &p, 0, 60_000), (9.0, 12.0, 9.0));
    assert_eq!(tape_bar(&t, &p, 60_000, 120_000), (25.0, 25.0, 20.0));
    let e = tape_bar(&t, &p, 120_000 - 1000, 124_000);
    assert!(e.0.is_nan() && e.1.is_nan() && e.2.is_nan());
}

#[test]
fn the_report_lists_the_failing_coins_and_the_list_reads_back() {
    let mut a = CoinSrc {
        sym: "AAAUSDT".into(),
        ..CoinSrc::default()
    };
    same(&mut a, 1000);
    let b = CoinSrc {
        sym: "BBBUSDT".into(),
        ..CoinSrc::default()
    };
    let (csv, fail) = report(&[a, b]);
    assert_eq!(fail, "BBBUSDT\n");
    assert!(csv.lines().nth(1).unwrap().ends_with(",true"));
    let t = tempfile::tempdir().unwrap();
    let f = t.path().join("source-fail.txt");
    std::fs::write(&f, format!("# c\n{fail}\n")).unwrap();
    assert_eq!(
        read_fail_list(&f).unwrap().into_iter().collect::<Vec<_>>(),
        vec!["BBBUSDT"]
    );
}
