//! Tests of the portfolio marked series (`marks::{MarkRun, PortSeries, drawdown_of}`, TK-1125 run I): one coin through the portfolio series gives the coin series' numbers bit for bit, the sum over coins, the time under water.

use super::marks::{drawdown_of, Closes, MarkFill, MarkRun, PortSeries, SeriesAcc};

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

/// One coin's fills through `SeriesAcc` and through `PortSeries`: the largest falls (marked, realised), the lowest float, the number of marks and the final realised sum are the same bit for bit.
#[test]
fn the_portfolio_series_of_one_coin_equals_the_coin_series() {
    let ms0 = 1_000_000i64;
    let (t, p) = tape(ms0, 1_000, 400_000, 7);
    let cl = Closes::of(&t, &p, ms0);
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
        let k = usize::try_from(rnd(t.len() as u64)).unwrap_or(0);
        let pin = p.get(k).copied().unwrap_or(100.0);
        fills.push(MarkFill {
            s_in,
            s_out,
            sd: if rnd(2) == 0 { 1.0 } else { -1.0 },
            pin,
            net_bps: f64::from(i32::try_from(rnd(80)).unwrap_or(0)) - 30.0,
        });
    }
    fills.sort_by_key(|f| f.s_in);
    let mut acc = SeriesAcc::new();
    let mut port = PortSeries::new(500);
    for f in &fills {
        acc.add(&cl, 0, f);
        port.add(&MarkRun::of(&cl, 3, f));
    }
    let a = acc.finish();
    let b = port.finish();
    assert!(a.dd_mtm > 0.0 && a.float_min < 0.0);
    assert_eq!(a.dd_mtm.to_bits(), b.dd_mtm.to_bits());
    assert_eq!(a.dd_real.to_bits(), b.dd_real.to_bits());
    assert_eq!(a.float_min.to_bits(), b.float_min.to_bits());
    assert_eq!(a.n_marks, b.n_marks);
    let net: f64 = fills.iter().map(|f| f.net_bps * 1e-4 * 500.0).sum();
    assert!((b.final_real - net).abs() < 1e-9, "{} {}", b.final_real, net);
}

/// Two coins' lots added to the same seconds: the marks and the realised nets sum; the series ends clip a lot that is still open there.
#[test]
fn two_coins_add_into_one_series_and_the_end_clips() {
    let a = MarkRun {
        coin: 1,
        s_in: 0,
        s_out: 3,
        u: vec![-10.0, -20.0, -30.0],
        net_usd: -5.0,
    };
    let b = MarkRun {
        coin: 2,
        s_in: 1,
        s_out: 3,
        u: vec![-5.0, -5.0],
        net_usd: 20.0,
    };
    let mut ps = PortSeries::new(6);
    ps.add(&a);
    ps.add(&b);
    let o = ps.finish();
    // u = -10, -25, -35, 0, 0, 0; s = 0, 0, 0, +15, 0, 0; equity = -10, -25, -35, 15, 15, 15
    assert_eq!(o.n_marks, 5);
    assert!((o.dd_mtm - 35.0).abs() < 1e-12);
    assert!((o.float_min + 35.0).abs() < 1e-12);
    assert!((o.lowest_equity + 35.0).abs() < 1e-12);
    assert!((o.final_real - 15.0).abs() < 1e-12);
    assert_eq!(o.dd_real, 0.0);
    // under water from second 0 (equity below its peak 0) until second 3
    assert_eq!(o.uw_mtm_s, 3);
    assert!(!o.uw_mtm_open_end);
    assert_eq!(o.uw_real_s, 0);
    // a lot still open at the end of a 2-second series: marked for the 2 seconds, never realised
    let mut short = PortSeries::new(2);
    short.add(&a);
    let o = short.finish();
    assert_eq!(o.n_marks, 2);
    assert!((o.dd_mtm - 20.0).abs() < 1e-12);
    assert_eq!(o.final_real, 0.0);
    assert!(o.uw_mtm_open_end);
    assert_eq!(o.uw_mtm_s, 2);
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
    assert!(o2.uw_real_open_end, "the last 2 seconds are under the new peak 10");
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
