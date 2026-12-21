//! Tests of the risk metrics (`retune::risk`, TK-1125 combos): the return, the drawdown on the running peak, the new highs and the longest gap between them, the months, the liquidation counts from the margin label.

use super::margin::{label as margin_label, MarginOut};
use super::risk::{
    compose, days_rows, dd_episode_days, label as label_mk, ret_at_dd, row, without_worst_day,
    worst_day, DayRow, RiskOut, DAYS_HEAD, HEAD,
};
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

/// `label` with the lots of the series (the coin shares read them).
fn label(ps: &PortSeries, ms0: i64, spans: &[(usize, usize)], d0: f64, mg: &MarginOut) -> RiskOut {
    label_mk(ps, ms0, spans, d0, mg, &[])
}

fn lot_c(coin: u16, s_in: i64, u: &[f64], w: &[f64], net: f64) -> MarkRun {
    MarkRun {
        coin,
        ..lot(s_in, u, w, net)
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
    // the drawdown in $ (not a share of its own peak) and the calmar on it: -30 $ over a 50 $ drawdown; a block without a drawdown has none
    assert!(
        near(o.dd_usd, 50.0) && near(o.calmar, -0.6),
        "{} {}",
        o.dd_usd,
        o.calmar
    );
    assert!(near(o.calmar_month[0], -0.6) && o.calmar_month[1].is_nan());
    assert_eq!(o.pos_months, 0);
    assert!(!o.gap_over_15d);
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

/// The return is the MARKED one: a lot still open at the window's end counts with its last mark; the realised return beside it leaves it out.
#[test]
fn the_return_is_marked_and_the_realised_one_stays_beside() {
    let mk = [lot(190, &[5.0; 10], &[3.0; 10], 7.0)];
    let o = label_mk(
        &series(200, &mk),
        0,
        &[(0, 200)],
        10_000.0,
        &MarginOut::default(),
        &mk,
    );
    assert!(
        near(o.ret_pct, 0.05) && near(o.ret_real_pct, 0.0),
        "{} {}",
        o.ret_pct,
        o.ret_real_pct
    );
    assert!(near(o.open_end_usd, 5.0));
    assert_eq!(o.pos_months, 1);
    // the open lot's mark counts in the coin's result
    assert!(near(o.ret_ex_top1_pct, 0.0));
}

/// UTC weeks start on Monday and the partial ones at the edges count; months are the spans; a window of two Monday-to-Sunday weeks has two weeks, one positive.
#[test]
fn the_weeks_and_the_months_count_the_marked_result() {
    let d0 = 10_000.0;
    let day = 86_400usize;
    // the origin Monday 1970-01-05 00:00 UTC
    let ms0 = 4 * 86_400_000;
    let (a, b) = (
        lot(day as i64, &[1.0; 10], &[1.0; 10], 50.0),
        lot(8 * day as i64, &[-1.0; 10], &[-1.0; 10], -20.0),
    );
    let mk = [a, b];
    let ps = series(14 * day, &mk);
    let o = label_mk(
        &ps,
        ms0,
        &[(0, 7 * day), (7 * day, 14 * day)],
        d0,
        &MarginOut::default(),
        &mk,
    );
    assert_eq!((o.weeks, o.pos_weeks), (2, 1));
    assert_eq!((o.days, o.pos_months), (14, 1));
    assert!(
        near(o.month_pct[0], 0.5) && near(o.month_pct[1], -0.2),
        "{:?}",
        o.month_pct
    );
    assert!(near(o.month_pct_30d[0], 0.5 * 30.0 / 7.0));
    // the same two weeks started on a Wednesday: the partial weeks at both edges count
    let ms0 = 6 * 86_400_000;
    let o = label_mk(&ps, ms0, &[(0, 14 * day)], d0, &MarginOut::default(), &mk);
    assert_eq!(o.weeks, 3);
}

/// A gap of more than 15 days between two highs is flagged; the account's wipe-out lines read the block's lowest equity.
#[test]
fn the_fifteen_day_gap_and_the_wipe_lines() {
    let d0 = 10_000.0;
    let day = 86_400usize;
    let up = [1.0; 5];
    let mk = [lot(10, &up, &up, 5.0)];
    let o = label(
        &series(16 * day, &mk),
        0,
        &[(0, 16 * day)],
        d0,
        &MarginOut::default(),
    );
    assert!(o.gap_max_s > 15 * 86_400 && o.gap_over_15d);
    let o = label(
        &series(14 * day, &mk),
        0,
        &[(0, 14 * day)],
        d0,
        &MarginOut::default(),
    );
    assert!(!o.gap_over_15d);
    // a lot whose worst print is 2 600 $ against: a 2 500 $ deposit is gone, 10 000 $ is not; the cell's own peak open is 500 $, so the 2x deposit (250 $) and the 5x one (100 $) are gone too
    let d0 = 10_000.0;
    let mk = [lot(5, &[-300.0; 5], &[-2_600.0; 5], -300.0)];
    let ps = series(50, &mk);
    let mg = margin_label(&mk, &ps, 1_000_000, &[(0, 50)], d0);
    let o = label(&ps, 1_000_000, &[(0, 50)], d0, &mg);
    assert!(near(o.eq_low_usd[0], -2_600.0), "{:?}", o.eq_low_usd);
    assert_eq!((o.wipe_2500, o.wipe_2x, o.wipe_5x), (1, 1, 1));
    assert_eq!(o.liq_eq0, 0);
}

/// The coin shares: seven coins, the five best hold more than the total when two lose; the drawdown episode's loss splits by coin and sums to the drawdown.
#[test]
fn the_top_coins_share_the_result_and_the_drawdown() {
    let d0 = 10_000.0;
    let nets = [100.0, 50.0, 40.0, 30.0, 20.0, 10.0, -20.0];
    let mk: Vec<MarkRun> = nets
        .iter()
        .enumerate()
        .map(|(i, &x)| lot_c(i as u16, 10, &[x / 2.0; 5], &[x / 2.0; 5], x))
        .collect();
    let o = label_mk(
        &series(100, &mk),
        0,
        &[(0, 100)],
        d0,
        &MarginOut::default(),
        &mk,
    );
    assert!(
        near(o.top5_share_pct, 100.0 * 240.0 / 230.0),
        "{}",
        o.top5_share_pct
    );
    assert!(
        near(o.ret_ex_top1_pct, 100.0 * 130.0 / d0),
        "{}",
        o.ret_ex_top1_pct
    );
    // six lots on six coins at -10 at the worst print, one at +30: the account is 30 $ under D0, six coins carry -60
    let mut mk: Vec<MarkRun> = (0..6)
        .map(|c| lot_c(c, 10, &[-5.0; 5], &[-10.0; 5], -5.0))
        .collect();
    mk.push(lot_c(6, 10, &[30.0; 5], &[30.0; 5], 30.0));
    let o = label_mk(
        &series(100, &mk),
        0,
        &[(0, 100)],
        d0,
        &MarginOut::default(),
        &mk,
    );
    assert!(near(o.dd_usd, 30.0), "{}", o.dd_usd);
    // the five worst coins: -50 of a total of -30
    assert!(
        near(o.top5_dd_share_pct, 100.0 * (-50.0) / (-30.0)),
        "{}",
        o.top5_dd_share_pct
    );
}

/// The per-day tuples rebuild the result and the drawdown of the whole series in their own order (the bootstrap resamples them).
#[test]
fn the_days_compose_back_into_the_series() {
    let d0 = 10_000.0;
    let day = 86_400usize;
    let mut x: u64 = 12345;
    let mut next = move || {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((x >> 33) % 2000) as f64 / 10.0 - 100.0
    };
    let mut mk = Vec::new();
    for i in 0..60 {
        let len = 3_000 + (i % 7) * 4_000;
        let u: Vec<f64> = (0..len).map(|_| next()).collect();
        let w: Vec<f64> = u.iter().map(|m| m - 30.0).collect();
        let net = next();
        mk.push(lot(i64::from(i * 5_000), &u, &w, net));
    }
    let n = 6 * day;
    let ps = series(n, &mk);
    let o = label_mk(
        &ps,
        20 * 86_400_000 - 40_000_000,
        &[(0, n)],
        d0,
        &MarginOut::default(),
        &mk,
    );
    assert!(o.day_rows.len() >= 6);
    let (ret, dd) = compose(&o.day_rows, d0);
    assert!(
        near_rel(ret, o.ret_pct * d0 / 100.0),
        "{ret} {}",
        o.ret_pct * d0 / 100.0
    );
    assert!(near_rel(dd, o.dd_usd), "{dd} {}", o.dd_usd);
    // a reversed order is a different path: same result, another drawdown
    let mut rv = o.day_rows.clone();
    rv.reverse();
    let (ret2, _) = compose(&rv, d0);
    assert!(near_rel(ret, ret2));
    assert_eq!(days_rows(3, 0, &o).lines().count(), o.day_rows.len());
    assert_eq!(
        DAYS_HEAD.split('\t').count(),
        days_rows(3, 0, &o)
            .lines()
            .next()
            .unwrap()
            .split('\t')
            .count()
    );
}

fn near_rel(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + a.abs().max(b.abs()))
}

/// The drawdown helpers (TK-1125 sabotage audit F1 / F2): the single worst day, the book without it, and the return at another book's drawdown.
#[test]
fn the_book_without_its_worst_day_and_the_return_at_a_drawdown() {
    let d = |e, up, dn, dd_in| DayRow { e, up, dn, dd_in };
    // a day of +100, the one bad day (-500, down to -520 inside), a day of +200
    let days = [
        d(100.0, 120.0, -10.0, 30.0),
        d(-500.0, 0.0, -520.0, 520.0),
        d(200.0, 210.0, -5.0, 15.0),
    ];
    // whole: the drawdown is the bad day (540 from the peak 10 120), the result -200
    let (ret, dd) = compose(&days, 10_000.0);
    assert!(near(ret, -200.0) && near(dd, 540.0), "{ret} {dd}");
    assert_eq!(worst_day(&days), Some(1));
    // without it the book chains on: +300 with the drawdown of the good days (30)
    let (ret, dd) = without_worst_day(&days, 10_000.0);
    assert!(near(ret, 300.0) && near(dd, 30.0), "{ret} {dd}");
    // the first of equal worst days; no days: nothing to drop, nothing to compose
    assert_eq!(
        worst_day(&[d(-1.0, 0.0, -1.0, 1.0), d(-1.0, 0.0, -1.0, 1.0)]),
        Some(0)
    );
    assert_eq!(worst_day(&[]), None);
    assert_eq!(without_worst_day(&[], 10_000.0), (0.0, 0.0));
    // the return at the reference's drawdown: the lot scales return and drawdown alike
    // the episode of the whole book: the peak of day 0, the trough of day 1 = 2 days; the good days alone: inside one day = 1; none = 0
    assert_eq!(dd_episode_days(&days, 10_000.0), 2);
    assert_eq!(dd_episode_days(&[days[0], days[2]], 10_000.0), 1);
    assert_eq!(dd_episode_days(&[], 10_000.0), 0);
    assert_eq!(dd_episode_days(&[d(5.0, 6.0, 0.0, 0.0)], 10_000.0), 0);
    assert!(near(ret_at_dd(10.0, 5.0, 20.0), 40.0));
    assert!(near(ret_at_dd(-10.0, 5.0, 2.5), -5.0));
    assert!(ret_at_dd(10.0, 0.0, 20.0).is_nan() && ret_at_dd(10.0, 5.0, f64::NAN).is_nan());
}
