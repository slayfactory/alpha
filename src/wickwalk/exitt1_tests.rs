//! Tests of `exitt1.rs` (TK-1125 T1 runner): the forced positions, the harmonic average of the open lots, the window money with the carry, the money change with its coin signs, the draws' statistics and the carry of a forced position over a later window.

use super::cache::WinCache;
use super::exitaudit::{EpRow, FlRow};
use super::exitt1::{
    arrival_below_floor, avg_open_of, carry_all, delta, dist, forced_of, label_of, window_sums,
    z_and_bar, Forced, WKey, WinIx,
};
use std::collections::HashMap;

fn ep(ep: i64, sym: &str, t_open: i64, t_close: i64, n_fills: usize, usd: f64) -> EpRow {
    EpRow {
        ep,
        sym: sym.to_string(),
        sd: 1.0,
        t_open,
        t_close,
        n_fills,
        avg_in: 100.0,
        avg_out: 99.0,
        usd,
    }
}

fn fill(sym: &str, d: i64, t_in: i64, p_in: f64, how: i64, epn: i64, usd: f64) -> FlRow {
    FlRow {
        sym: sym.to_string(),
        d,
        ie: 0,
        t_in,
        sd: 1.0,
        centre: p_in,
        p_in,
        how,
        ep: epn,
        usd,
    }
}

fn wc(coin: u32, d: f64, w0: i64, t: Vec<i64>, p: Vec<f64>) -> WinCache {
    WinCache {
        coin,
        d,
        wend: 0.0,
        src: 0.0,
        w0,
        tick: 0.01,
        k0: 0,
        c: vec![50.0; t.len() + 4_000],
        t,
        p,
        y: Vec::new(),
        sg: Vec::new(),
    }
}

#[test]
fn only_the_positions_with_a_lot_closed_at_the_end_of_the_tape_are_forced() {
    let eps = vec![ep(1, "X", 0, 10, 1, 1.0), ep(2, "X", 20, 90, 2, -5.0)];
    let fl = vec![
        fill("X", 1, 0, 100.0, 0, 1, 1.0),
        fill("X", 1, 20, 100.0, 0, 2, -2.0),
        fill("X", 1, 30, 98.0, 3, 2, -3.0),
    ];
    let f = forced_of(&eps, &fl);
    assert_eq!(f, vec![(1usize, vec![2usize])]);
    // the harmonic mean of two equal-$ lots at 100 and 98
    let a = avg_open_of(&[100.0, 98.0]);
    assert!((a - 2.0 / (1.0 / 100.0 + 1.0 / 98.0)).abs() < 1e-12);
    assert!(avg_open_of(&[]).is_nan());
}

#[test]
fn the_window_money_replaces_the_forced_lots_by_their_carried_money() {
    let fl = vec![
        fill("X", 1, 0, 100.0, 0, 1, 1.0),
        fill("X", 1, 20, 100.0, 3, 2, -3.0),
        fill("Y", 2, 0, 50.0, 0, 3, 4.0),
    ];
    let cr = super::exitcarry::Carry {
        usd: 0.5,
        ..super::exitcarry::Carry::default()
    };
    let forced = vec![Forced {
        sym: "X".to_string(),
        d: 1,
        sd: 1.0,
        t_close: 20,
        n_open: 1,
        avg_open: 100.0,
        walker_usd: -3.0,
        cr,
        joins_n: 0,
        joins_usd: 0.0,
    }];
    let plain = window_sums(&fl, &[]);
    let carried = window_sums(&fl, &forced);
    let kx: WKey = ("X".to_string(), 1);
    assert!((plain[&kx] - (-2.0)).abs() < 1e-12);
    assert!((carried[&kx] - 1.5).abs() < 1e-12);
    assert!((carried[&("Y".to_string(), 2)] - 4.0).abs() < 1e-12);
}

#[test]
fn the_money_change_counts_coins_up_and_down_over_the_kept_windows_only() {
    let k = |s: &str, d: i64| -> WKey { (s.to_string(), d) };
    let base: HashMap<WKey, f64> = [(k("X", 1), 1.0), (k("X", 2), 2.0), (k("Y", 1), 5.0)]
        .into_iter()
        .collect();
    let t1: HashMap<WKey, f64> = [
        (k("X", 1), 3.0),
        (k("X", 2), 2.0),
        (k("Y", 1), 1.0),
        (k("Z", 1), 7.0),
    ]
    .into_iter()
    .collect();
    let d = delta(&base, &t1, |_| true);
    assert_eq!((d.windows, d.coins_up, d.coins_down), (4, 2, 1));
    assert!((d.base - 8.0).abs() < 1e-12 && (d.t1 - 13.0).abs() < 1e-12);
    assert!((d.change() - 5.0).abs() < 1e-12);
    // a window absent from one side counts as 0 there; the filter drops a coin
    let d = delta(&base, &t1, |w| w.0 != "Z");
    assert_eq!((d.windows, d.coins_up, d.coins_down), (3, 1, 1));
    assert!((d.change() + 2.0).abs() < 1e-12);
}

#[test]
fn the_z_of_a_margin_is_against_its_own_draws_and_the_bar_is_the_best_of_all() {
    let (m, sd, p5, p95) = dist(&[1.0, 2.0, 3.0, 4.0, 5.0]);
    assert!((m - 3.0).abs() < 1e-12 && (sd - 2.0f64.sqrt()).abs() < 1e-12);
    assert!(p5 <= m && m <= p95);
    let d1: Vec<f64> = (0..100).map(f64::from).collect();
    let d2: Vec<f64> = (0..100).map(|i| 10.0 + 2.0 * f64::from(i)).collect();
    let (z, bar, lo) = z_and_bar(&[49.5 + 100.0, 109.0], &[d1, d2]);
    assert!(lo > -1.8 && lo < -1.5, "{lo}");
    assert!(z[0] > 3.0, "{z:?}");
    assert!(z[1].abs() < 1e-9 || z[1].is_finite());
    // the best z of a draw can not exceed the best of the two columns: sorted draws give a bar near the top of the range
    assert!(bar > 1.5 && bar < 1.8, "{bar}");
}

#[test]
fn a_forced_position_is_carried_over_the_coins_later_window_and_the_joins_are_counted() {
    // the base window (D 1) ends at 100_000 ms with the long open at 100; the next window of the coin (D 2) prints 100.04 at 5_000_000 ms
    let w1 = wc(7, 1.0, 0, vec![0, 100_000], vec![100.0, 98.0]);
    let w2 = wc(
        7,
        2.0,
        4_000_000,
        vec![4_000_000, 5_000_000],
        vec![99.0, 100.04],
    );
    let wins = vec![w1, w2];
    let ix = WinIx::new(&wins);
    let coin_of: HashMap<String, u32> = [("X".to_string(), 7u32)].into_iter().collect();
    let eps = vec![
        ep(1, "X", 0, 100_000, 1, -5.0),
        ep(2, "X", 4_500_000, 4_600_000, 1, 0.2),
    ];
    let fl = vec![
        fill("X", 1, 0, 100.0, 3, 1, -5.0),
        fill("X", 2, 4_500_000, 99.5, 0, 2, 0.2),
    ];
    let f = carry_all(&eps, &fl, 0.0, &ix, &coin_of).unwrap();
    assert_eq!(f.len(), 1);
    let x = &f[0];
    assert!(x.cr.reached && x.cr.t_end == 5_000_000 && x.cr.n_windows == 1);
    assert!((x.avg_open - 100.0).abs() < 1e-9 && (x.walker_usd + 5.0).abs() < 1e-12);
    // the floor 100.03: 500 $ at +3 bps less 2.8 bps
    assert!(
        (x.cr.usd - 500.0 * (3.0 - 2.8) / 1e4).abs() < 1e-6,
        "{}",
        x.cr.usd
    );
    // the later window's own fill (4 500 000 ms, same side) was filled before the carry ended: a join
    assert_eq!((x.joins_n, x.joins_usd.to_bits()), (1, 0.2f64.to_bits()));
    // a coin that is not in the fills file stops the run
    let bad: HashMap<String, u32> = HashMap::new();
    assert!(carry_all(&eps, &fl, 0.0, &ix, &bad).is_err());
}

#[test]
fn a6_the_taker_arrival_exits_below_the_floor_are_counted_from_the_stored_money() {
    let eps = vec![ep(1, "X", 0, 10, 2, 0.0)];
    // net −10 bps of 500 $ = −0.5 $: exit price 100 (1 − (10 − 1.4 − 3.5) / 1e4) = 99.949, under the floor 100.028
    let mut a = fill("X", 1, 0, 100.0, 1, 1, -0.5);
    a.sd = 1.0;
    // net +20 bps = +1.0 $: exit price 100.249, over the floor
    let b = fill("X", 1, 5, 100.0, 1, 1, 1.0);
    let c = fill("X", 1, 6, 100.0, 0, 1, 1.0);
    assert_eq!(arrival_below_floor(&eps, &[a, b, c], 0.0), (2, 1));
}

#[test]
fn the_label_needs_four_choices_and_three_quarters_of_them() {
    assert_eq!(label_of(3, 3, 0), "VU");
    assert_eq!(label_of(8, 6, 0), "V1");
    assert_eq!(label_of(8, 5, 0), "V0");
    assert_eq!(label_of(8, 2, 6), "VC");
}
