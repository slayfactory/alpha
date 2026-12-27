use super::attack::within;
use super::load::{marks, orders, sticks, times, Meta};
use super::march::kind;
use super::money::Pick;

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
