//! Made-up prints: a rise of 10 % on Binance from 100 to 110, `ref` at 1 000 000, E at 1 000 500, sent at the end of ms 1 000 600.

use super::*;

const REF: i64 = 1_000_000;
const T: i64 = 1_000_600;

fn event() -> Event {
    Event {
        t_ref: REF,
        ref_price: 100.0,
        extreme: 110.0,
        t_e: REF + 500,
        t_send: T,
        end: T + 5_000,
    }
}

fn binance() -> Series {
    let mut v = vec![(REF - 600_000, 100.0), (REF, 100.0)];
    v.extend([(REF + 100, 104.0), (REF + 200, 106.0), (REF + 500, 110.0)]);
    v.extend([(REF + 590, 108.0), (REF + 3_000, 101.0)]);
    Series::new(v)
}

/// Bybit stands 1 % under Binance all the 10 minutes, then makes `top` over its own base of 99.
fn bybit(prints: &[(i64, f64)]) -> Series {
    let mut v = vec![(REF - 600_100, 99.0), (REF - 100, 99.0)];
    v.extend(
        prints
            .iter()
            .map(|&(t, pct)| (t, 99.0 * (1.0 + pct / 100.0))),
    );
    Series::new(v)
}

fn close(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1e-9)
}

#[test]
fn both_is_the_move_up_to_the_send_and_not_after() {
    let by = bybit(&[(REF + 150, 4.0), (T + 1, 10.0)]);
    let m = marks(&binance(), &by, &event());
    assert!(!m.silent);
    assert!(close(m.both, 0.4), "{:?}", m.both);
    assert_eq!(m.age_ms, Some(450));
    // but the rule runs on: half of the blow comes after the send
    assert_eq!(m.u, Some(T + 1));
    assert_eq!(m.half_by, Some(T + 1));
    assert_eq!(m.half_bn, Some(REF + 100 + 100));
}

#[test]
fn a_fall_is_turned_to_its_side() {
    let e = Event {
        extreme: 90.0,
        ..event()
    };
    let bn = Series::new([(REF, 100.0), (REF + 500, 90.0)]);
    let by = bybit(&[(REF + 100, 3.0), (REF + 200, -5.0)]);
    let m = marks(&bn, &by, &e);
    assert!(close(m.both, 0.5), "{:?}", m.both);
    assert_eq!(m.u, Some(REF + 200));
    // Binance at E (90) over Bybit's last (94.05): 4.3 % further on the fall's side
    assert!(close(m.gap[0], -(90.0 / (99.0 * 0.95) - 1.0) * 100.0));
}

#[test]
fn both_known_is_read_at_the_age_over_binance_at_that_age() {
    // at T-40 both have 6 % / 3 %: Binance's largest up to there is 10 %
    let by = bybit(&[(T - 41, 5.0), (T - 39, 9.0)]);
    let m = marks(&binance(), &by, &event());
    assert!(close(m.both_known[0], 0.5), "{:?}", m.both_known);
    assert!(close(m.both_known[1], 0.0));
    assert!(close(m.own_move, 0.05));
    assert!(close(m.both, 0.9));
}

#[test]
fn not_knowable_where_binance_had_not_made_half_in_time() {
    // the send 20 ms after E: 40 ms before it Binance had 106 = 6 % of 10 %, 70 ms before it the same; 130 ms after E's half only
    let e = Event {
        t_send: REF + 220,
        t_e: REF + 210,
        ..event()
    };
    let bn = Series::new([(REF, 100.0), (REF + 100, 104.0), (REF + 210, 110.0)]);
    let by = bybit(&[(REF + 100, 8.0)]);
    let m = marks(&bn, &by, &e);
    assert_eq!(m.both_known, [None, None]);
    assert!(close(m.both, 0.8));
}

#[test]
fn silent_is_not_a_both_of_zero() {
    let by = bybit(&[(T + 2_000, 8.0)]);
    let m = marks(&binance(), &by, &event());
    assert!(m.silent);
    assert_eq!((m.both, m.own_move), (None, None));
    assert_eq!(m.age_ms, Some(T - (REF - 100)));
    // a late print still takes the order back
    assert_eq!(m.u, Some(T + 2_000));
    let none = marks(&binance(), &Series::default(), &event());
    assert!(none.silent && none.u.is_none() && none.age_ms.is_none());
}

#[test]
fn gap_is_less_the_standing_difference_of_the_ten_minutes() {
    let by = bybit(&[(REF + 300, 2.0)]);
    let m = marks(&binance(), &by, &event());
    let standing = (100.0 / 99.0 - 1.0) * 100.0;
    for i in 0..3 {
        assert!(close(m.standing[i], standing), "{:?}", m.standing);
    }
    assert!(close(m.ratio_40, standing));
    let at_e = (110.0 / (99.0 * 1.02) - 1.0) * 100.0;
    assert!(close(m.gap[0], at_e), "{:?}", m.gap);
    assert!(close(m.gap_less(1), at_e - standing));
    assert!(close(m.known_px, 99.0 * 1.02));
}

#[test]
fn the_rule_moment_is_the_first_ms_of_half() {
    let by = bybit(&[(REF + 50, 4.9), (REF + 60, 5.0), (REF + 70, 9.0)]);
    assert_eq!(marks(&binance(), &by, &event()).u, Some(REF + 60));
}

#[test]
fn the_cancel_stands_at_u_plus_44_against_the_fill() {
    let u = Some(1_000);
    let gone = 9_000;
    // sent at or after the robot knows: not sent
    assert_eq!(fate(u, AGE, 1_040, Some(1_100), gone), Fate::NotSent);
    // sent before: the fill before u + 44 stays, at it and after it is taken back
    assert_eq!(fate(u, AGE, 1_039, Some(1_043), gone), Fate::Stays);
    assert_eq!(fate(u, AGE, 1_039, Some(1_044), gone), Fate::TakenBack);
    assert_eq!(fate(u, AGE_BESIDE, 1_039, Some(1_044), gone), Fate::Stays);
    assert_eq!(fate(u, AGE, 500, None, gone), Fate::Cancelled(1_044));
    assert_eq!(fate(u, AGE, 500, None, 1_040), Fate::Stays);
    assert_eq!(fate(None, AGE, 500, Some(9), gone), Fate::Stays);
}
