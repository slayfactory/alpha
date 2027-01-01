use super::attack::within;
use super::load::{marks, orders, sticks, times, Meta};
use super::march::kind;
use super::money::Pick;
use super::push::{cut, group, ladder, marks_at, thirds, Prints, MARKS};

fn meta(delay: i64, wait: i64) -> Meta {
    Meta {
        delay,
        wait,
        t_blow: 0,
        blow_pct: 5.0,
        vol: None,
        how: 4,
        mfe: 0.0,
        mae: 0.0,
        tape: 0.0,
        worst: 0.0,
        pre: 0,
        repeated: false,
        past1: false,
        past10: false,
        broken: false,
        stick: 0,
    }
}

#[test]
fn the_cuts_keep_what_is_not_later_than_them() {
    let x = Pick {
        x: Some(10),
        ..Pick::LIVE
    };
    assert!(x.keeps(&meta(10, 500)) && !x.keeps(&meta(11, 1)));
    let y = Pick {
        y: Some(5),
        ..Pick::LIVE
    };
    assert!(y.keeps(&meta(900, 5)) && !y.keeps(&meta(1, 6)));
    let slow = Pick {
        floor: 5,
        ..Pick::LIVE
    };
    assert!(slow.keeps(&meta(1, 5)) && !slow.keeps(&meta(1, 4)));
}

#[test]
fn the_move_before_the_blow_and_the_stop() {
    let e8 = |p: f64| (p * 1e8).round() as i64;
    let t = [0, 1_000, 1_040, 1_100, 1_500, 3_000];
    // a rise of 5.1 % from 100: half of it is passed at 1 040 ms, the blow prints at 1 100
    let p = [100.0, 102.0, 103.0, 105.1, 106.0, 108.0].map(e8);
    let (pre, repeated, past1, past10) = marks(&t, &p, -1, 1_100, 1_200, 100.0, 107.0);
    assert_eq!(pre, 60);
    assert!(!repeated && !past1 && past10);
    // a fall read by a long: the stop lies under
    let p = [100.0, 98.0, 97.0, 94.9, 94.0, 92.0].map(e8);
    let (pre, _, past1, past10) = marks(&t, &p, 1, 1_100, 1_200, 100.0, 94.5);
    assert_eq!(pre, 60);
    assert!(past1 && past10);
}

#[test]
fn one_stick_is_fills_a_minute_apart_at_most() {
    let ids = [
        ("A", 1, 0),
        ("B", 1, 10),
        ("A", 1, 60_000),
        ("A", 1, 120_001),
        ("A", -1, 0),
    ];
    let s = sticks(&ids);
    assert_eq!(s.first(), s.get(2));
    assert_ne!(s.first(), s.get(1));
    assert_ne!(s.get(2), s.get(3));
    assert_ne!(s.first(), s.get(4));
}

#[test]
fn slow_less_fast_inside_the_strata_that_hold_both() {
    // stratum 1: slow 0 R of 2 lots, fast 1 R each of 2; stratum 2 has no slow lot and is left out
    let cells = [[0.0, 2.0, 2.0, 2.0], [0.0, 0.0, 50.0, 5.0]];
    let (diff, slow, fast, strata, lots) = within(cells.iter());
    assert!((diff + 1.0).abs() < 1e-12 && slow.abs() < 1e-12 && (fast - 1.0).abs() < 1e-12);
    assert_eq!(strata, 1);
    assert!((lots - 4.0).abs() < 1e-12);
}

#[test]
fn the_kind_of_a_minus_is_the_first_that_holds() {
    assert_eq!(kind(0.5, -0.1, 3.0, 4), 0);
    assert_eq!(kind(-0.5, -1.0, 2.0, 4), 1);
    assert_eq!(kind(-0.5, -1.0, 1.9, 4), 2);
    assert_eq!(kind(-0.5, -1.0, 0.4, 30), 3);
    assert_eq!(kind(-0.5, -1.0, 0.4, 36), 4);
}

#[test]
fn rule_z_cuts_the_life_of_the_late_turns_only() {
    let z = Pick {
        z: Some((10, 10)),
        ..Pick::LIVE
    };
    assert!(z.keeps(&meta(10, 5_000)));
    assert!(z.keeps(&meta(11, 10)) && !z.keeps(&meta(11, 11)));
}

#[test]
fn the_delay_ends_at_the_bounce_and_the_wait_starts_at_the_arrival() {
    let dir = std::env::temp_dir().join(format!("fastturn-orders-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let head = "cell\tphase\tcoin\tsd\tt_blow_ms\tt_bounce_ms\tt_order_ms\tref_price\tgone";
    let row = "3404\t0\tAAAUSDT\t1\t1000\t1007\t1011\t2.5\tfilled";
    std::fs::write(dir.join("blow-orders.tsv"), format!("{head}\n{row}\n")).unwrap();
    let got = orders(3404, std::slice::from_ref(&dir)).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let order = &got[&(0, "AAAUSDT".to_string(), 1, 1011)];
    assert_eq!(times(order, 1011, 1015), (7, 4));
}

/// A short (`sd` -1) after a blow up at 1 000 ms: the bounce down to 101, then the return up. (ms, price, $, a taker's sell)
fn prints(rows: &[(i64, f64, f64, bool)]) -> Prints {
    let mut x = Prints::default();
    for &(t, p, usd, bm) in rows {
        x.t.push(t);
        x.p.push(p);
        x.usd.push(usd);
        x.bm.push(bm);
    }
    x
}

const RETURN: [(i64, f64, f64, bool); 6] = [
    (900, 100.0, 500.0, false),
    (1_000, 105.0, 500.0, false),
    (1_010, 103.0, 100.0, true),
    (1_050, 101.0, 100.0, true),
    (1_150, 102.0, 300.0, false),
    (1_190, 102.0, 100.0, true),
];

#[test]
fn the_marks_of_a_return() {
    let got = marks_at(&prints(&RETURN), -1, 1_000, 1_010, 1_200);
    // [1100, 1200): 300 bought (against a short), 100 sold
    assert_eq!(got[0], Some(0.75));
    // [1180, 1200): the sell alone
    assert_eq!(got[1], Some(0.0));
    // [900, 1200): 1 300 of 1 600 bought
    assert_eq!(got[2], Some(1_300.0 / 1_600.0));
    // the new extreme of the return was at 1150; the equal price at 1190 is not one
    assert_eq!(got[3], Some(50.0));
    // 101 to 102 in 100 ms
    let speed = (102.0_f64 / 101.0 - 1.0) * 100.0 / 0.1;
    assert!(got[4].is_some_and(|v| (v - speed).abs() < 1e-9));
    // since the bounce 600 $, the stick (from 0 ms to the bounce) 1 000 $
    assert_eq!(got[5], Some(0.6));
}

#[test]
fn no_mark_reads_a_print_at_or_after_its_moment() {
    let before = marks_at(&prints(&RETURN), -1, 1_000, 1_010, 1_200);
    for late in [1_200, 1_201, 1_250] {
        let mut rows = RETURN.to_vec();
        rows.push((late, 110.0, 1e9, false));
        rows.push((late, 90.0, 1e9, true));
        let after = marks_at(&prints(&rows), -1, 1_000, 1_010, 1_200);
        for (k, (name, _)) in MARKS.iter().enumerate() {
            assert_eq!(before[k], after[k], "{name} read the print at {late}");
        }
    }
    // a print one ms before the moment is read by every mark
    let mut rows = RETURN.to_vec();
    rows.push((1_199, 104.0, 1e6, false));
    let seen = marks_at(&prints(&rows), -1, 1_000, 1_010, 1_200);
    for (k, (name, _)) in MARKS.iter().enumerate() {
        assert_ne!(before[k], seen[k], "{name} did not read the print at 1199");
    }
}

#[test]
fn a_long_counts_the_sells_against_it() {
    let got = marks_at(&prints(&RETURN), 1, 1_000, 1_010, 1_200);
    assert_eq!(got[0], Some(0.25));
    // nothing since the bounce, nothing to say
    let none = marks_at(&prints(&RETURN), -1, 1_000, 1_300, 1_250);
    assert_eq!((none[3], none[4], none[5]), (None, None, None));
}

#[test]
fn the_cancel_is_taken_only_where_it_lands_before_the_fill() {
    let x = prints(&[(1_060, 101.0, 100.0, true), (1_100, 102.0, 900.0, false)]);
    // the fill 5 ms after the print that shows the push: the cancel lands 1 ms before it
    let in_time = ladder(&x, -1, 1_000, 1_010, 1_105);
    assert!(cut(&in_time, 0.9));
    let late = ladder(&x, -1, 1_000, 1_010, 1_104);
    assert!(!cut(&late, 0.9));
    // under 50 ms after the blow nothing is judged
    let early = prints(&[(1_049, 102.0, 900.0, false)]);
    assert!(ladder(&early, -1, 1_000, 1_010, 1_300).is_empty());
}

#[test]
fn the_thirds_and_their_ties() {
    let edge = thirds(vec![0.2, 1.0, 1.0, 0.4, 0.6, 1.0]);
    assert_eq!(edge, (0.6, 1.0));
    assert_eq!(group(Some(1.0), edge), 2);
    assert_eq!(group(Some(0.6), edge), 0);
    assert_eq!(group(Some(0.8), edge), 1);
    assert_eq!(group(None, edge), 3);
}

#[test]
fn the_days_of_2025_are_refused_until_the_tape_was_opened_from_before_the_stores_first_day() {
    use super::{allowed, opened};
    use alpha::wickentry::tape::DAY0;
    let day = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap_or_default();
    let (from, to) = (day(2025, 6, 28), day(2025, 12, 11));
    // nobody opened anything: the guard of the run refuses the days
    assert!(!allowed(from, to));
    assert!(!opened(from, to, DAY0));
    // 28 June 2025 = day 20 267: opened from it, the range stands and nothing around it
    assert!(opened(from, to, 20_267));
    assert!(!opened(day(2025, 6, 27), to, 20_267));
    assert!(!opened(from, day(2025, 12, 12), 20_267));
}

#[test]
fn a_day_before_the_stores_first_opens_only_with_the_owners_word() {
    use alpha::wickentry::tape::open_from;
    let early = chrono::NaiveDate::from_ymd_opt(2025, 6, 28);
    assert!(open_from(early, None).is_err());
    assert!(open_from(early, Some("  ")).is_err());
    // no date and a date of the open days ask for no word
    assert!(open_from(None, None).is_ok());
    assert!(open_from(chrono::NaiveDate::from_ymd_opt(2026, 2, 1), None).is_ok());
}

#[test]
fn the_first_day_of_2027_is_read_once_it_is_yesterday() {
    let day = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap_or_default();
    let (oct, first) = (day(2026, 10, 1), day(2027, 1, 1));
    assert!(super::seen(oct, first, first));
    assert!(!super::seen(oct, first, day(2026, 12, 31)));
    // the sealed days and the days before 2026 stay shut
    assert!(!super::seen(day(2025, 12, 12), day(2026, 1, 31), first));
    assert!(!super::seen(day(2026, 1, 1), day(2026, 2, 28), first));
}
