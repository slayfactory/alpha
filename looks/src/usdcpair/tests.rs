use super::engine::{median, Engine, Gap, Print};
use super::word::{first_after, BOOK_MS};

const T0: i64 = 1_700_000_000_000;

fn thin(t: i64, p: f64, usd: f64) -> Print {
    Print {
        t,
        p,
        usd,
        maker: true,
    }
}

/// 20 seconds of both contracts at 100, so the standing difference is 1.
fn warm() -> Engine {
    let mut e = Engine::new(false);
    for s in 0..20 {
        e.usdt(T0 + s * 1_000, 100.0);
        e.usdc(thin(T0 + s * 1_000 + 500, 100.0, 10.0));
    }
    e
}

/// The gaps of 0.5 % (the second threshold).
fn half(e: &Engine) -> Vec<Gap> {
    e.gaps.iter().filter(|g| g.d == 1).copied().collect()
}

#[test]
fn a_print_below_while_the_deep_one_stands_is_one_gap_and_it_comes_back() {
    let mut e = warm();
    let t = T0 + 30_000;
    e.usdt(t - 500, 100.0);
    e.usdc(thin(t, 99.4, 300.0));
    e.usdc(thin(t, 99.3, 400.0));
    e.usdc(thin(t + 2_000, 99.99, 50.0));
    let g = half(&e);
    assert_eq!(g.len(), 1);
    let Some(g) = g.first() else { return };
    assert!(g.down && g.stood() && g.one_taker);
    assert_eq!((g.rows, g.back_ms), (2, Some(2_000)));
    assert!((g.usd - 700.0).abs() < 1e-9);
    assert!(
        !g.usdt_came,
        "the thin price came back, the deep one did not move"
    );
}

#[test]
fn the_deep_one_holding_the_last_print_for_a_second_ends_the_gap() {
    let mut e = warm();
    let t = T0 + 30_000;
    e.usdc(thin(t, 99.4, 300.0));
    e.usdt(t + 100, 99.4);
    // more than a second later the deep one goes back up: the gap is over, the old price is a new one
    e.usdt(t + 11_200, 100.0);
    e.usdc(thin(t + 11_200, 99.4, 70.0));
    assert_eq!(half(&e).len(), 2);
}

#[test]
fn a_new_gap_needs_ten_seconds_of_quiet() {
    let mut e = warm();
    let t = T0 + 30_000;
    e.usdc(thin(t, 99.4, 300.0));
    e.usdc(thin(t + 1_000, 100.0, 1.0));
    e.usdc(thin(t + 5_000, 99.4, 70.0));
    assert_eq!(half(&e).len(), 1);
    assert_eq!(e.left.early.get(1), Some(&1));
    e.usdc(thin(t + 16_000, 99.4, 70.0));
    assert_eq!(half(&e).len(), 2);
}

#[test]
fn the_deep_one_that_went_first_is_not_stood_and_its_late_dollars_are_counted() {
    let mut e = warm();
    let t = T0 + 30_000;
    e.usdt(t - 200, 100.0);
    e.usdt(t - 30, 101.0);
    e.usdc(thin(t, 100.0, 900.0));
    e.usdc(thin(t + 5, 100.0, 100.0));
    let g = half(&e);
    let Some(g) = g.first() else { panic!("no gap") };
    assert!(g.down && g.stood8() && !g.stood100() && !g.stood());
    assert_eq!(g.moved_at, Some(t - 30));
    assert!((g.late[0] - 1_000.0).abs() < 1e-9 && (g.late[2] - 1_000.0).abs() < 1e-9);
}

#[test]
fn the_deep_one_coming_to_the_thin_price_is_told_apart() {
    let mut e = warm();
    let t = T0 + 30_000;
    e.usdc(thin(t, 99.0, 600.0));
    e.usdt(t + 300, 99.0);
    let g = half(&e);
    let Some(g) = g.first() else { panic!("no gap") };
    assert_eq!(g.back_ms, Some(300));
    assert!(g.usdt_came && g.stood());
}

#[test]
fn no_sample_in_five_minutes_is_counted_and_the_carried_one_is_apart() {
    let mut fresh = warm();
    let mut carried = Engine::new(true);
    for s in 0..20 {
        carried.usdt(T0 + s * 1_000, 100.0);
        carried.usdc(thin(T0 + s * 1_000 + 500, 100.0, 10.0));
    }
    let t = T0 + 900_000;
    fresh.usdc(thin(t, 99.0, 600.0));
    carried.usdc(thin(t, 99.0, 600.0));
    assert_eq!((half(&fresh).len(), fresh.left.no_sd_prints), (0, 2));
    assert_eq!(half(&carried).len(), 1);
}

#[test]
fn the_median_of_an_even_count_is_between_the_two() {
    assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), Some(2.5));
    assert_eq!(median(&mut [3.0, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&mut []), None);
}

#[test]
fn a_state_stamped_before_the_sweep_is_not_the_first_after_it() {
    // before the sweep and inside its ms, though it still holds 20 ms later
    assert!(!first_after(T0 - 5, T0 + 20, T0));
    assert!(!first_after(T0, T0 + 20, T0));
    assert!(first_after(T0 + 3, T0 + 20, T0));
    // a later message of the same ms follows; more than 1 s later is no book
    assert!(!first_after(T0 + 3, T0 + 3, T0));
    assert!(!first_after(T0 + BOOK_MS + 1, i64::MAX, T0));
}
