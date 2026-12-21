//! Tests of the risk metrics (`retune::risk`, TK-1125 combos): the return, the drawdown on the running peak, the new highs and the longest gap between them, the months, the liquidation counts from the margin label.

use super::margin::{label as margin_label, MarginOut};
use super::risk::{label, row, HEAD};
use crate::wickentry::marks::{MarkRun, PortSeries};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// A lot open for `u.len()` seconds from `s_in`, marks `u` at the close and `w` at the worst print, the net booked at the exit second.
fn lot(s_in: i64, u: &[f64], w: &[f64], net: f64) -> MarkRun {
    MarkRun {
        coin: 1,
        pos: 1,
        blk: 0,
        sd: 1.0,
        s_in,
        s_out: s_in + i64::try_from(u.len()).unwrap(),
        u: u.to_vec(),
        w: w.to_vec(),
        net_usd: net,
    }
}

fn series(n: usize, mk: &[MarkRun]) -> PortSeries {
    let mut ps = PortSeries::new(n);
    for r in mk {
        ps.add(r);
    }
    ps
}

/// Lot A: seconds 10 ..< 20, marks 1 .. 10, +10 booked at second 20. Lot B: seconds 30 ..< 40, mark -40 (worst print -50), -40 booked at second 40.
fn two_lots() -> Vec<MarkRun> {
    let a: Vec<f64> = (1..=10).map(f64::from).collect();
    vec![
        lot(10, &a, &a, 10.0),
        lot(30, &[-40.0; 10], &[-50.0; 10], -40.0),
    ]
}

#[test]
fn return_drawdown_highs_and_the_gap_on_two_lots() {
    let d0 = 10_000.0;
    let mk = two_lots();
    let ps = series(200, &mk);
    let o = label(&ps, 0, &[(0, 100), (100, 200)], d0, &MarginOut::default());
    // the realised result: +10 - 40 = -30 $
    assert!(near(o.ret_pct, -0.3), "{}", o.ret_pct);
    // the peak of the close equity is 10 010 (seconds 19, 20); the worst print of lot B is 10 010 - 50 = 9 960
    assert!(near(o.dd_pct, 100.0 * 50.0 / 10_010.0), "{}", o.dd_pct);
    // the realised equity: peak 10 010 (second 20), 9 970 after second 40
    assert!(
        near(o.dd_real_pct, 100.0 * 40.0 / 10_010.0),
        "{}",
        o.dd_real_pct
    );
    // new highs: seconds 10 .. 19 (the marks climb past D0); the second 20 books the same equity (not a new high)
    assert_eq!((o.hi_days, o.days), (1, 1));
    // the longest stretch between highs: from the last high (second 19) to the end of the window (200), still open
    assert_eq!(o.gap_max_s, 181);
    assert!(o.gap_open_end);
    assert!(o.month_pct.len() == 2 && near(o.month_pct[0], -0.3) && near(o.month_pct[1], 0.0));
    assert!(near(o.worst_month_pct, -0.3));
    // one lot at a time at most: 500 $ open; 20 of 200 seconds in the market
    assert!(near(o.peak_notional_usd, 500.0) && near(o.in_market_pct, 10.0));
    assert_eq!((o.liq_eq0, o.liq_cross1, o.liq_iso), (0, 0, [0; 4]));
}

/// A book that never makes a new high has the whole window as its gap, and an account that stays flat has no drawdown; the gap ends open.
#[test]
fn a_flat_account_and_a_falling_one() {
    let d0 = 10_000.0;
    let o = label(&series(50, &[]), 0, &[(0, 50)], d0, &MarginOut::default());
    assert!(near(o.ret_pct, 0.0) && near(o.dd_pct, 0.0) && near(o.dd_real_pct, 0.0));
    assert_eq!((o.hi_days, o.gap_max_s, o.gap_open_end), (0, 50, true));
    // a single lot that only loses: no high, a drawdown from D0
    let mk = [lot(5, &[-100.0; 5], &[-120.0; 5], -100.0)];
    let o = label(&series(50, &mk), 0, &[(0, 50)], d0, &MarginOut::default());
    assert!(near(o.ret_pct, -1.0));
    assert!(
        near(o.dd_pct, 1.2) && near(o.dd_real_pct, 1.0),
        "{} {}",
        o.dd_pct,
        o.dd_real_pct
    );
    assert_eq!(o.hi_days, 0);
}

/// A window that crosses a UTC midnight is two days; the highs are counted per day.
#[test]
fn the_days_are_utc_days_and_a_high_counts_once_a_day() {
    let d0 = 10_000.0;
    // the origin 5 s before a midnight: seconds 0 .. 4 are one day, 5 .. the next
    let ms0 = 86_400_000 * 20 - 5_000;
    let up: Vec<f64> = (1..=20).map(f64::from).collect();
    let mk = [lot(2, &up, &up, 20.0)];
    let o = label(
        &series(100, &mk),
        ms0,
        &[(0, 100)],
        d0,
        &MarginOut::default(),
    );
    assert_eq!(o.days, 2);
    assert_eq!(
        o.hi_days, 2,
        "the climb runs over the midnight: a high on both days"
    );
    let early = [lot(2, &[1.0, 2.0], &[1.0, 2.0], 2.0)];
    let o = label(
        &series(100, &early),
        ms0,
        &[(0, 100)],
        d0,
        &MarginOut::default(),
    );
    assert_eq!((o.days, o.hi_days), (2, 1));
}

/// The liquidation counts come from the margin label: a lot whose worst print is 1 100 $ against a 1 000 $ account is liquidated at every leverage, the deposit is gone and the cross line is breached.
#[test]
fn the_liquidation_counts_read_the_margin_label() {
    let d0 = 1_000.0;
    let mk = [lot(5, &[-300.0; 5], &[-1_100.0; 5], -300.0)];
    let ps = series(50, &mk);
    let mg = margin_label(&mk, &ps, 1_000_000, &[(0, 50)], d0);
    let o = label(&ps, 1_000_000, &[(0, 50)], d0, &mg);
    assert_eq!((o.liq_eq0, o.liq_cross1), (1, 1));
    assert_eq!(o.liq_iso, [1, 1, 1, 1]);
    // the same lot on a 10 000 $ account: nothing is hit at 1x, only the isolated lines the position's own adverse move reaches
    let mg = margin_label(&mk, &ps, 1_000_000, &[(0, 50)], 10_000.0);
    let o = label(&ps, 1_000_000, &[(0, 50)], 10_000.0, &mg);
    assert_eq!((o.liq_eq0, o.liq_cross1), (0, 0));
}

#[test]
fn the_row_matches_the_header() {
    let o = label(
        &series(50, &two_lots()),
        0,
        &[(0, 25), (25, 50)],
        10_000.0,
        &MarginOut::default(),
    );
    let r = row(7, 250, 2, &o);
    assert_eq!(HEAD.split('\t').count(), r.trim_end().split('\t').count());
    assert!(r.starts_with("7\t250\t2\t"));
}
