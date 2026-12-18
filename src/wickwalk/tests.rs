//! Unit tests of the walker kernels; the equality with the numba kernel on the stored runs is `tools/p42/tk1125/wick_walk_compare.py`.

use super::cache::{self, WinCache};
use super::kernel::*;
use super::mtm::{drawdown, window_closes};
use super::tape::{tick_of, DAY0, DAY1};
use crate::breakout::xgrid::xcols::date_of_day;

/// A deterministic pseudo-random walk tape: prints every 50 – 350 ms, a price on a 0.01 tick.
fn tape(n: usize, seed: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed;
    let mut next = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) as i64
    };
    let mut t = Vec::with_capacity(n);
    let mut p = Vec::with_capacity(n);
    let mut tt = 1_790_000_000_000i64;
    let mut pp = 10_000i64;
    for _ in 0..n {
        tt += 50 + next() % 300;
        pp += next() % 5 - 2;
        t.push(tt);
        p.push(pp as f64 / 100.0);
    }
    (t, p)
}

#[test]
fn day_constants() {
    assert_eq!(date_of_day(DAY0), "2025-12-12");
    assert_eq!(date_of_day(DAY1), "2026-11-13");
}

#[test]
fn tick_round_sides() {
    assert_eq!(tick_round(100.004, 1.0, 0.01), 100.01);
    assert_eq!(tick_round(100.004, -1.0, 0.01), 100.0);
    assert_eq!(tick_round(100.0, 1.0, 0.01), 100.0);
}

#[test]
fn tick_of_gcd() {
    assert_eq!(
        tick_of(&[
            10_000_000_000,
            10_000_000_010,
            10_000_000_030,
            10_000_000_010
        ]),
        10.0 / 1e8
    );
    assert_eq!(tick_of(&[5, 5, 5]), 1e-8);
}

#[test]
fn centre_tau_at_the_grid_gain_is_the_grid_centre() {
    let (t, p) = tape(60_000, 7);
    let w0 = t[0] - t[0] % 1000;
    let ns = ((t[t.len() - 1] - w0) / 1000 + 1) as usize;
    let (y, c, sg) = grid_filter(&t, &p, w0, ns);
    assert_eq!(y.len(), ns + 1);
    let c2 = centre_tau(&y, &sg, KG);
    assert!(
        c.iter().zip(&c2).all(|(a, b)| a == b),
        "centre_tau(0.05) must equal the grid centre bit by bit"
    );
    assert!(sg[SMIN - 1].is_nan() && !sg[SMIN].is_nan());
}

#[test]
fn constant_tape_has_the_floor_sigma() {
    let t: Vec<i64> = (0..4000).map(|i| 1_790_000_000_000 + i * 500).collect();
    let p = vec![50.0; t.len()];
    let w0 = t[0];
    let ns = ((t[t.len() - 1] - w0) / 1000 + 1) as usize;
    let (_, c, sg) = grid_filter(&t, &p, w0, ns);
    assert!(c.iter().all(|&x| x == 50.0));
    assert!((sg[SMIN] - 2e-4 * 50.0).abs() < 1e-12);
}

/// A long fill at 99.50 whose centre is 100.00: the maker exit at the centre (how 0), net = (100 - 99.5) / 99.5 in bps minus the two maker fees.
fn simple_window<'a>(t: &'a [i64], p: &'a [f64], gcx: &'a [f64]) -> Window<'a> {
    Window {
        t,
        p,
        tick: 0.01,
        lat: 4,
        gcx,
        own_gc: true,
        w0: t[0],
    }
}

#[test]
fn ctrl_live_maker_exit_at_the_centre() {
    let t: Vec<i64> = (0..400).map(|i| 1_790_000_000_000 + i * 100).collect();
    let mut p = vec![99.5; 400];
    for v in p.iter_mut().skip(100) {
        *v = 99.8;
    }
    for v in p.iter_mut().skip(200) {
        *v = 100.02;
    }
    let gcx = vec![100.0; 100];
    let f = [Fill {
        sd: 1.0,
        ie: 50,
        ep: 99.5,
        level: 99.5,
        tgt: 100.0,
        sec: 0,
    }];
    let mut x = [[0.0; 8]];
    stack_walk(
        &simple_window(&t, &p, &gcx),
        &f,
        &[f64::NAN],
        0.0,
        &[0.0; NPAR],
        None,
        &mut x,
    );
    assert_eq!(
        x[0][0], 200.0,
        "the first print through the centre by more than half a tick"
    );
    assert_eq!(x[0][2], 100.0);
    assert_eq!(x[0][3], 0.0);
    let want = (100.0 - 99.5) / 99.5 * 1e4 - MK - MK;
    assert!((x[0][4] - want).abs() < 1e-9, "net {} vs {}", x[0][4], want);
}

#[test]
fn stack_stop_in_percent_is_a_taker_at_the_arrival_print() {
    let t: Vec<i64> = (0..400).map(|i| 1_790_000_000_000 + i * 100).collect();
    let mut p = vec![100.0; 400];
    for v in p.iter_mut().skip(100) {
        *v = 98.9;
    }
    let gcx = vec![101.0; 100];
    let f = [Fill {
        sd: 1.0,
        ie: 50,
        ep: 100.0,
        level: 100.0,
        tgt: 101.0,
        sec: 0,
    }];
    let mut par = [0.0; NPAR];
    par[P_STOPPX] = 1.0;
    let mut x = [[0.0; 8]];
    stack_walk(
        &simple_window(&t, &p, &gcx),
        &f,
        &[f64::NAN],
        0.0,
        &par,
        None,
        &mut x,
    );
    assert_eq!(x[0][3], 9.0, "how 9 = stack stop in percent");
    assert_eq!(
        x[0][0], 101.0,
        "the order sent at print 100 arrives at the next print (100 ms later)"
    );
    assert_eq!(x[0][2], 98.9);
    let want = (98.9 - 100.0) / 100.0 * 1e4 - MK - TK;
    assert!((x[0][4] - want).abs() < 1e-9);
}

#[test]
fn open_leg_leaves_at_the_end_of_the_tape() {
    let t: Vec<i64> = (0..300).map(|i| 1_790_000_000_000 + i * 100).collect();
    let p = vec![100.0; 300];
    let gcx = vec![105.0; 100];
    let f = [Fill {
        sd: 1.0,
        ie: 10,
        ep: 100.0,
        level: 100.0,
        tgt: 105.0,
        sec: 0,
    }];
    let mut x = [[0.0; 8]];
    stack_walk(
        &simple_window(&t, &p, &gcx),
        &f,
        &[f64::NAN],
        0.0,
        &[0.0; NPAR],
        None,
        &mut x,
    );
    assert_eq!((x[0][0], x[0][3]), (299.0, 3.0));
}

#[test]
fn window_closes_and_drawdown() {
    let t = [1_000_100i64, 1_000_900, 1_001_100, 1_003_500];
    let p = [1.0, 2.0, 3.0, 4.0];
    let (sa, cl) = window_closes(&t, &p, 1_000_000.0);
    assert_eq!(sa, 0);
    assert_eq!(cl, vec![2.0, 3.0, 3.0, 4.0]);
    assert_eq!(drawdown(&[1.0, 3.0, 2.0, 2.5, 0.5]), 2.5);
    assert_eq!(drawdown(&[-1.0, -2.0]), 2.0);
}

#[test]
fn cache_round_trip() {
    let w = WinCache {
        coin: 3,
        d: 1.5e12,
        wend: 1.6e12,
        src: 1.0,
        w0: 1_790_000_000_000,
        tick: 0.01,
        k0: 7,
        t: vec![1, 2, 3],
        p: vec![1.5, 2.5, 3.5],
        y: vec![1.0, 2.0],
        c: vec![1.0, 1.5],
        sg: vec![f64::NAN, 0.5],
    };
    let mut buf = Vec::new();
    cache::write_header(&mut buf, 1).unwrap();
    w.encode(&mut buf).unwrap();
    let r = cache::read_all(&mut buf.as_slice()).unwrap();
    assert_eq!(r.len(), 1);
    let x = &r[0];
    assert_eq!((x.coin, x.k0, x.w0), (3, 7, 1_790_000_000_000));
    assert_eq!(
        (x.t.clone(), x.p.clone(), x.y.clone(), x.c.clone()),
        (w.t.clone(), w.p.clone(), w.y.clone(), w.c.clone())
    );
    assert!(x.sg[0].is_nan() && x.sg[1] == 0.5);
}
