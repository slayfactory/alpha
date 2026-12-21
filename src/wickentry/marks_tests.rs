//! Tests of the portfolio marked series (`marks::{Extremes, MarkRun, PortSeries, drawdown_of}`, TK-1125 run I): one coin through the portfolio series gives the coin series' numbers bit for bit, the worst print of a second,
//! the sum over coins, a span restarts the equity at 0, the time under water, the deposit that survives.

use super::marks::{drawdown_of, Closes, Extremes, MarkFill, MarkRun, PortSeries, SeriesAcc};

fn tape(ms0: i64, from: i64, to: i64, seed: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let (mut tt, mut pp) = (ms0 + from, 100_000i64);
    while tt < ms0 + to {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        tt += 20 + i64::try_from((s >> 33) % 400).unwrap_or(0);
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        pp += i64::try_from((s >> 33) % 9).unwrap_or(0) - 4;
        t.push(tt);
        p.push(f64::from(i32::try_from(pp).unwrap_or(0)) / 1000.0);
    }
    (t, p)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// One coin's fills through `SeriesAcc` and through `PortSeries`: the largest falls (marked, realised), the lowest float and the number of marks are the same bit for bit; the worst-print marks are never above the close marks.
#[test]
fn the_portfolio_series_of_one_coin_equals_the_coin_series() {
    let ms0 = 1_000_000i64;
    let (t, p) = tape(ms0, 1_000, 400_000, 7);
    let cl = Closes::of(&t, &p, ms0);
    let ex = Extremes::of(&t, &p, ms0, &cl);
    let mut s = 12345u64;
    let mut rnd = |m: u64| -> i64 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        i64::try_from((s >> 33) % m).unwrap_or(0)
    };
    let mut fills: Vec<MarkFill> = Vec::new();
    for _ in 0..40 {
        let s_in = 2 + rnd(300);
        let s_out = s_in + 1 + rnd(90);
        let k = usize::try_from(rnd(u64::try_from(t.len()).unwrap_or(1))).unwrap_or(0);
        let pin = p.get(k).copied().unwrap_or(100.0);
        fills.push(MarkFill {
            s_in,
            s_out,
            sd: if rnd(2) == 0 { 1.0 } else { -1.0 },
            pin,
            net_bps: f64::from(i32::try_from(rnd(80)).unwrap_or(0)) - 30.0,
            w: 1.0,
        });
    }
    fills.sort_by_key(|f| f.s_in);
    let mut acc = SeriesAcc::new();
    let mut port = PortSeries::new(500);
    for f in &fills {
        acc.add(&cl, 0, f);
        port.add(&MarkRun::of(&cl, &ex, 3, f));
    }
    let a = acc.finish();
    let b = port.span(0, 500, 10_000.0);
    assert!(a.dd_mtm > 0.0 && a.float_min < 0.0);
    assert_eq!(a.dd_mtm.to_bits(), b.close.dd_mtm.to_bits());
    assert_eq!(a.dd_real.to_bits(), b.close.dd_real.to_bits());
    assert_eq!(a.float_min.to_bits(), b.close.float_min.to_bits());
    assert_eq!(a.n_marks, b.n_marks);
    let net: f64 = fills.iter().map(|f| f.net_bps * 1e-4 * 500.0).sum();
    assert!(
        (b.close.final_real - net).abs() < 1e-9,
        "{} {}",
        b.close.final_real,
        net
    );
    // the worst print of a second is never better than its close
    assert!(b.worst.float_min <= b.close.float_min);
    assert_eq!(b.worst.dd_real.to_bits(), b.close.dd_real.to_bits());
}

/// The lowest and the highest print of a second; a second with no print carries the last close.
#[test]
fn the_worst_print_of_a_second_and_the_marks_at_it() {
    // prints: second 1: 10, 9, 11; second 2: 10.5; second 3: none; second 4: 12
    let t = [1_100i64, 1_500, 1_900, 2_300, 4_100];
    let p = [10.0f64, 9.0, 11.0, 10.5, 12.0];
    let cl = Closes::of(&t, &p, 0);
    assert_eq!((cl.sa, cl.cl.clone()), (1, vec![11.0, 10.5, 10.5, 12.0]));
    let ex = Extremes::of(&t, &p, 0, &cl);
    assert_eq!(ex.lo, vec![9.0, 10.5, 10.5, 12.0]);
    assert_eq!(ex.hi, vec![11.0, 10.5, 10.5, 12.0]);
    let fee = 1.4e-4 * 500.0;
    let long = MarkRun::of(
        &cl,
        &ex,
        1,
        &MarkFill {
            s_in: 1,
            s_out: 3,
            sd: 1.0,
            pin: 10.0,
            net_bps: 0.0,
            w: 1.0,
        },
    );
    assert!(near(long.u[0], 50.0 - fee) && near(long.u[1], 25.0 - fee));
    assert!(near(long.w[0], -50.0 - fee) && near(long.w[1], 25.0 - fee));
    let short = MarkRun::of(
        &cl,
        &ex,
        1,
        &MarkFill {
            s_in: 1,
            s_out: 3,
            sd: -1.0,
            pin: 10.0,
            net_bps: 0.0,
            w: 1.0,
        },
    );
    assert!(near(short.u[0], -50.0 - fee) && near(short.u[1], -25.0 - fee));
    assert!(near(short.w[0], -50.0 - fee) && near(short.w[1], -25.0 - fee));
}

/// Two coins' lots added to the same seconds: the marks and the realised nets sum; a span restarts the equity at 0; the series end clips a lot still open there; D3, D5, D7 of the worst instant.
#[test]
fn two_coins_add_into_one_series_and_a_span_restarts_at_zero() {
    let a = MarkRun {
        coin: 1,
        pos: 0,
        blk: 0,
        sd: 1.0,
        s_in: 0,
        s_out: 3,
        u: vec![-10.0, -20.0, -30.0],
        w: vec![-12.0, -25.0, -40.0],
        net_usd: -5.0,
    };
    let b = MarkRun {
        coin: 2,
        pos: 0,
        blk: 0,
        sd: 1.0,
        s_in: 1,
        s_out: 3,
        u: vec![-5.0, -5.0],
        w: vec![-6.0, -8.0],
        net_usd: 20.0,
    };
    let mut ps = PortSeries::new(6);
    ps.add(&a);
    ps.add(&b);
    // u = -10, -25, -35, 0, 0, 0; w = -12, -31, -48, 0, 0, 0; lots = 1, 2, 2, 0, 0, 0; s = 0, 0, 0, +15, 0, 0
    let o = ps.span(0, 6, 1_000.0);
    assert_eq!(o.n_marks, 5);
    assert!(near(o.close.dd_mtm, 35.0) && near(o.worst.dd_mtm, 48.0));
    assert!(near(o.close.float_min, -35.0) && near(o.worst.float_min, -48.0));
    assert!(near(o.close.final_real, 15.0));
    assert_eq!(o.close.dd_real, 0.0);
    // under water from second 0 (equity below its peak 0) until second 3
    assert_eq!(o.close.uw_mtm_s, 3);
    assert!(!o.close.uw_mtm_open_end);
    assert_eq!(o.close.uw_real_s, 0);
    // D3: the lowest open mark at the worst print is second 2, two lots open, 1 000 $ open
    assert_eq!((o.t_umin, o.lots_umin), (2, 2));
    assert!(near(o.notional_umin, 1_000.0) && near(o.peak_notional, 1_000.0));
    // D7 with D0 = 1 000 $: 1 % = 10 $, 5 % = 50 $; 3 seconds in the market
    assert_eq!(o.in_market_s, 3);
    assert_eq!(
        (o.u1_worst, o.u5_worst, o.u1_close, o.u5_close),
        (3, 0, 2, 0)
    );
    // D5: max over t of (-w + mmr x notional): second 2: 48 + 0.01 x 1 000 = 58 and 48 + 0.025 x 1 000 = 73
    assert!(near(o.d_min[0], 58.0) && near(o.d_min[1], 73.0));
    // a span restarts the equity at 0: the first 3 seconds fall 35 and end at 0 realised, the last 3 hold only the +15
    let first = ps.span(0, 3, 1_000.0);
    let second = ps.span(3, 6, 1_000.0);
    assert!(near(first.close.dd_mtm, 35.0) && near(first.close.final_real, 0.0));
    assert!(near(second.close.final_real, 15.0));
    assert_eq!(second.close.dd_mtm, 0.0);
    assert_eq!(second.in_market_s, 0);
    // a lot still open at the end of a 2-second series: marked for the 2 seconds, never realised
    let mut short = PortSeries::new(2);
    short.add(&a);
    let o = short.span(0, 2, 1_000.0);
    assert_eq!(o.n_marks, 2);
    assert!(near(o.close.dd_mtm, 20.0));
    assert_eq!(o.close.final_real, 0.0);
    assert!(o.close.uw_mtm_open_end);
    assert_eq!(o.close.uw_mtm_s, 2);
}

/// The time under water: a stretch strictly below the running peak, from its first second to the second the equity is back at the peak or above; the end of the series ends an open stretch.
#[test]
fn the_time_under_water_is_the_longest_stretch_below_the_peak() {
    // realised: +10, then -30 (under water from second 2), flat, flat, +25 (back above the old peak 10 only at second 6), then -5 until the end
    let s = [0.0, 10.0, -30.0, 0.0, 0.0, 0.0, 25.0, -5.0, 0.0];
    let u = [0.0; 9];
    let o = drawdown_of(&u, &s);
    assert!((o.dd_real - 30.0).abs() < 1e-12);
    assert!((o.dd_mtm - 30.0).abs() < 1e-12);
    // equity: 0, 10, -20, -20, -20, -20, 5, 0, 0 against the peak 10: under from second 2 to the end (the equity never regains 10)
    assert_eq!(o.uw_real_s, 7);
    assert!(o.uw_real_open_end);
    // a recovery: ... + 30 at second 6
    let s2 = [0.0, 10.0, -30.0, 0.0, 0.0, 0.0, 30.0, -5.0, 0.0];
    let o2 = drawdown_of(&u, &s2);
    assert_eq!(o2.uw_real_s, 4);
    assert!(
        o2.uw_real_open_end,
        "the last 2 seconds are under the new peak 10"
    );
    // a flat stretch AT the peak is not under water
    let flat = drawdown_of(&[0.0; 5], &[0.0, 5.0, 0.0, 0.0, 0.0]);
    assert_eq!(flat.uw_real_s, 0);
    assert!(!flat.uw_real_open_end);
    // a mark under the realised sum: equity = cs + u
    let m = drawdown_of(&[0.0, -4.0, -4.0, 0.0], &[0.0, 0.0, 0.0, 0.0]);
    assert!((m.dd_mtm - 4.0).abs() < 1e-12);
    assert_eq!(m.uw_mtm_s, 2);
    assert_eq!(m.dd_real, 0.0);
    assert_eq!(m.uw_real_s, 0);
}
