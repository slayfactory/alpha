//! Unit tests of the walker kernels; the equality with the numba kernel on the stored runs is `tools/p42/tk1125/wick_walk_compare.py`.

use super::cache::{self, WinCache};
use super::kernel::*;
use super::mtm::{drawdown, mtm_add_sized, window_closes};
use super::tape::{last_day_for, tick_of, DAY0, DAY1, DAY_MS};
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
fn last_day_follows_the_month_but_never_below_the_old_bound() {
    // A (14.10 - 13.11) and B (14.09 - 13.10) read exactly the days they read before; month C (14.11 - 18.12.2026) reads up to 18.12
    assert_eq!(last_day_for((DAY1 + 1) * DAY_MS), DAY1);
    assert_eq!(last_day_for(1_791_936_000_000), DAY1);
    let c18 = last_day_for(1_797_638_400_000);
    assert_eq!(date_of_day(c18), "2026-12-18");
    assert_eq!(c18, DAY1 + 35);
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

// ---- TK-1125 gap rows 5 / 6: the ladder off at a stop, the resting stop order, the stop AT the rung, the farthest stop of the open fills ----

fn long_fill(ie: usize) -> Fill {
    Fill {
        sd: 1.0,
        ie,
        ep: 100.0,
        level: 100.0,
        tgt: 110.0,
        sec: 0,
    }
}

/// 100 ms prints; the price 100 until print 99, then `lo` (a fall through every stop level).
fn fall_tape(n: usize, lo: f64) -> (Vec<i64>, Vec<f64>) {
    let t: Vec<i64> = (0..n as i64).map(|i| 1_790_000_000_000 + i * 100).collect();
    let p: Vec<f64> = (0..n).map(|i| if i < 100 { 100.0 } else { lo }).collect();
    (t, p)
}

fn walk1(
    t: &[i64],
    p: &[f64],
    fills: &[Fill],
    cap: f64,
    par: &[f64; NPAR],
    rg: Option<&[[f64; 2]]>,
    off_in: &[f64],
) -> (Vec<[f64; 8]>, Vec<f64>) {
    let gcx = vec![110.0; 100];
    let mut x = vec![[0.0; 8]; fills.len()];
    let mut off_out = Vec::new();
    stack_walk_off(
        &simple_window(t, p, &gcx),
        fills,
        &vec![f64::NAN; fills.len()],
        cap,
        par,
        rg,
        off_in,
        &mut off_out,
        &mut x,
    );
    (x, off_out)
}

#[test]
fn resting_stop_in_percent_fills_at_the_level_at_the_crossing_print() {
    let (t, p) = fall_tape(400, 98.9);
    let mut par = [0.0; NPAR];
    par[P_STOPPX] = 1.0;
    par[P_REST] = 1.0;
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 0.0, &par, None, &[]);
    assert_eq!(x[0][3], 9.0);
    assert_eq!(
        x[0][0], 100.0,
        "the crossing print is the exit, no order delay"
    );
    assert_eq!(
        x[0][2], 99.0,
        "AT the stop level (100 - 1 %), not at the print 98.9"
    );
    let want = (99.0 - 100.0) / 100.0 * 1e4 - MK - TK;
    assert!((x[0][4] - want).abs() < 1e-9, "net {} vs {want}", x[0][4]);
    par[P_REST] = 0.0;
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 0.0, &par, None, &[]);
    assert_eq!(
        (x[0][0], x[0][2]),
        (101.0, 98.9),
        "the taker 4 ms after, at the print"
    );
}

#[test]
fn resting_stack_stop_in_percent_of_the_capital_is_the_same_level() {
    // 500 $ at 100: 5 units; a stop at 0.5 % of a 1 000 $ capital = 5 $ = a fall of 1.0 -> 99.0
    let (t, p) = fall_tape(400, 98.9);
    let mut par = [0.0; NPAR];
    par[P_STOPCAP] = 0.5;
    par[P_REST] = 1.0;
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 1000.0, &par, None, &[]);
    assert_eq!((x[0][3], x[0][0]), (8.0, 100.0));
    assert!((x[0][2] - 99.0).abs() < 1e-9, "level {}", x[0][2]);
}

#[test]
fn rung_stop_at_the_rung_needs_rgon() {
    let (t, p) = fall_tape(400, 98.9);
    let rg = [[99.0, 1.0]];
    let mut par = [0.0; NPAR];
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 0.0, &par, Some(&rg), &[]);
    assert_eq!(
        x[0][3], 3.0,
        "k = 0 without rgon is not armed: the end of the tape"
    );
    par[P_RGON] = 1.0;
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 0.0, &par, Some(&rg), &[]);
    assert_eq!((x[0][3], x[0][0], x[0][2]), (19.0, 101.0, 98.9));
    par[P_REST] = 1.0;
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 0.0, &par, Some(&rg), &[]);
    assert_eq!((x[0][3], x[0][0], x[0][2]), (19.0, 100.0, 99.0));
    par[P_RGON] = 0.0;
    par[P_RGK] = 0.1; // 0.1 x its distance 1.0 beyond the rung: 98.9
    par[P_REST] = 0.0;
    let (x, _) = walk1(&t, &p, &[long_fill(50)], 0.0, &par, Some(&rg), &[]);
    assert_eq!((x[0][3], x[0][0]), (19.0, 101.0), "98.9 <= 99.0 - 0.1");
}

#[test]
fn farthest_stop_waits_for_every_open_leg() {
    // two fills, the stop levels 99.0 and 98.0; the price falls to 98.5 (print 100), then to 97.9 (print 200)
    let n = 400;
    let t: Vec<i64> = (0..n as i64).map(|i| 1_790_000_000_000 + i * 100).collect();
    let p: Vec<f64> = (0..n)
        .map(|i| {
            if i < 100 {
                100.0
            } else if i < 200 {
                98.5
            } else {
                97.9
            }
        })
        .collect();
    let rg = [[99.0, 1.0], [98.0, 2.0]];
    let fills = [long_fill(50), long_fill(60)];
    let mut par = [0.0; NPAR];
    par[P_RGON] = 1.0;
    par[P_REST] = 1.0;
    let (x, _) = walk1(&t, &p, &fills, 0.0, &par, Some(&rg), &[]);
    assert_eq!(
        (x[0][0], x[0][2], x[1][0], x[1][2]),
        (100.0, 99.0, 100.0, 99.0),
        "nearest: the first level crossed"
    );
    par[P_RGFAR] = 1.0;
    let (x, _) = walk1(&t, &p, &fills, 0.0, &par, Some(&rg), &[]);
    assert_eq!(
        (x[0][0], x[0][2], x[1][0], x[1][2]),
        (200.0, 98.0, 200.0, 98.0),
        "farthest: every level crossed"
    );
    par[P_REST] = 0.0;
    let (x, _) = walk1(&t, &p, &fills, 0.0, &par, Some(&rg), &[]);
    assert_eq!(
        (x[0][0], x[0][2], x[0][3]),
        (201.0, 97.9, 19.0),
        "farthest, taker after"
    );
}

#[test]
fn ladder_off_drops_the_fills_after_a_stop_that_executes() {
    // fill 0 is stopped at print 101 (taker); fill 1 enters at print 300, 19.9 s later
    let (t, p) = fall_tape(400, 98.9);
    let fills = [long_fill(50), long_fill(300)];
    let mut par = [0.0; NPAR];
    par[P_STOPPX] = 1.0;
    let (x, o) = walk1(&t, &p, &fills, 0.0, &par, None, &[]);
    assert_eq!(
        (x[1][0] >= 0.0, o.len()),
        (true, 0),
        "ladder on: fill 1 happens"
    );
    par[P_OFFD] = -1.0;
    let (x, o) = walk1(&t, &p, &fills, 0.0, &par, None, &[]);
    assert_eq!(x[0][3], 9.0);
    assert_eq!(
        x[1],
        [-1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0],
        "off for the rest of the window"
    );
    assert!(
        o.is_empty(),
        "the rest of the window carries nothing to the next one"
    );
    par[P_OFFD] = 5000.0; // 5 s after the stop's exit print 101: fill 1 at 300 is later
    let (x, o) = walk1(&t, &p, &fills, 0.0, &par, None, &[]);
    assert!(x[1][0] >= 0.0, "5 s have passed");
    assert_eq!(
        o,
        vec![t[101] as f64, t[302] as f64],
        "both stops executed (fill 1 is stopped at print 302)"
    );
    par[P_OFFD] = 30_000.0;
    let (x, _) = walk1(&t, &p, &fills, 0.0, &par, None, &[]);
    assert_eq!(x[1][0], -1.0, "30 s after the stop covers print 300");
    par[P_REST] = 1.0;
    let (x, o) = walk1(&t, &p, &fills, 0.0, &par, None, &[]);
    assert_eq!(
        (x[1][0], o),
        (-1.0, vec![t[100] as f64]),
        "a resting stop switches it off at its own print"
    );
}

#[test]
fn ladder_off_is_carried_into_the_next_window_and_a_take_does_not_switch_it_off() {
    let t: Vec<i64> = (0..400i64).map(|i| 1_790_000_000_000 + i * 100).collect();
    let p = vec![100.0; 400];
    let mut par = [0.0; NPAR];
    par[P_OFFD] = 1_000_000.0;
    // an earlier window's stop executed 10 s before print 300 -> the fill at 300 never happens
    let (x, _) = walk1(
        &t,
        &p,
        &[long_fill(300)],
        0.0,
        &par,
        None,
        &[t[300] as f64 - 10_000.0],
    );
    assert_eq!(x[0][0], -1.0);
    // an earlier stop whose off time ended before: the fill happens
    let (x, _) = walk1(
        &t,
        &p,
        &[long_fill(300)],
        0.0,
        &par,
        None,
        &[t[300] as f64 - 2_000_000.0],
    );
    assert!(x[0][0] >= 0.0);
    // a maker exit at the centre is no stop: the second fill still happens with the ladder off after a stop
    let mut p2 = vec![100.0; 400];
    for v in p2.iter_mut().skip(100) {
        *v = 110.5;
    }
    par[P_OFFD] = -1.0;
    let (x, o) = walk1(
        &t,
        &p2,
        &[long_fill(50), long_fill(300)],
        0.0,
        &par,
        None,
        &[],
    );
    assert_eq!(x[0][3], 0.0);
    assert!(x[1][0] >= 0.0 && o.is_empty());
}

#[test]
fn legacy_cells_rows_are_padded_with_zeros() {
    use super::io::read_cells;
    let dir = std::env::temp_dir().join(format!("wickwalk-cells-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("cells.tsv");
    let legacy = format!("old\t0.0\t0\t{}\n", vec!["0.5"; NPAR_LEGACY].join("\t"));
    let new = format!("new\t0.0\t0\t{}\n", vec!["0.25"; NPAR].join("\t"));
    std::fs::write(&f, format!("# c\n{legacy}{new}")).unwrap();
    let c = read_cells(&f).unwrap();
    assert_eq!((c[0].par[NPAR_LEGACY - 1], c[0].par[P_OFFD]), (0.5, 0.0));
    assert_eq!((c[1].par[P_OFFD], c[1].par[P_RGFAR]), (0.25, 0.25));
    std::fs::write(&f, "bad\t0.0\t0\t1.0\n").unwrap();
    assert!(read_cells(&f).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn tables_ratios_have_the_named_denominators() {
    use super::io::{FillRow, FillsFile};
    use super::tables::{aggregate, RunSpec};
    use std::collections::HashMap;
    let row = |coin: u32, cap: f64| FillRow {
        coin,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        rung: 0.0,
        sd: 1.0,
        ie: 0,
        t_in: 0,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf: f64::NAN,
        cap,
        t_out0: None,
    };
    let ff = FillsFile {
        meta: HashMap::new(),
        syms: HashMap::from([(0, "AAAUSDT".to_string()), (1, "UAIUSDT".to_string())]),
        rows: vec![
            row(0, 1000.0),
            row(0, 1000.0),
            row(1, 2000.0),
            row(1, 2000.0),
        ],
    };
    let spec = RunSpec {
        label: "r".into(),
        base: "b".into(),
        phase_ms: 0,
        fills: String::new(),
        dir: String::new(),
    };
    // cell 0 = the base: nets 100, 200 bps on AAA, -400, 0 on UAI; cell 1 = a stop: AAA 100, -100 (one fill stopped), UAI 0, 0
    let r = |c: f64, coin: f64, how: f64, net: f64| {
        vec![
            c, coin, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, how, net, 0.0, 0.0, 0.0,
        ]
    };
    let rows = vec![
        r(0.0, 0.0, 0.0, 100.0),
        r(0.0, 0.0, 0.0, 200.0),
        r(0.0, 1.0, 0.0, -400.0),
        r(0.0, 1.0, 0.0, 0.0),
        r(1.0, 0.0, 0.0, 100.0),
        r(1.0, 0.0, 9.0, -100.0),
        r(1.0, 1.0, 0.0, 0.0),
    ];
    let m = vec![
        vec![0.0, 0.0, 50.0, 30.0, 0.0, 0.0, 0.0],
        vec![0.0, 1.0, 100.0, 10.0, 0.0, 0.0, 0.0],
        vec![1.0, 0.0, 20.0, 20.0, 0.0, 0.0, 0.0],
        vec![1.0, 1.0, 40.0, 0.0, 0.0, 0.0, 0.0],
    ];
    let res = aggregate(
        &spec,
        &ff,
        &["ctrl-live".to_string(), "stk".to_string()],
        &rows,
        &m,
    );
    assert_eq!(res.base_fills, 4);
    let (a, b) = (&res.cells[0], &res.cells[1]);
    assert!(
        (a.money_ex - 500.0 * 300.0 / 1e4).abs() < 1e-12,
        "AAA only: 15 $"
    );
    assert!(
        (a.money_all - 500.0 * -100.0 / 1e4).abs() < 1e-12,
        "all coins: -5 $"
    );
    assert!((b.money_ex - 0.0).abs() < 1e-12);
    assert_eq!((b.fills, b.stopped), (3, 1));
    assert!(
        (a.dd_mtm_pct - 5.0).abs() < 1e-12 && a.dd_mtm_coin == "AAAUSDT",
        "50 / 1000 = 5 %, 100 / 2000 = 5 %: the first"
    );
    assert!((a.dd_real_pct - 3.0).abs() < 1e-12);
    assert!(
        (b.dd_mtm_pct - 2.0).abs() < 1e-12 && b.dd_mtm_coin == "AAAUSDT",
        "20 / 1000 = 2 % and 40 / 2000 = 2 %: the first stays"
    );
}

// ---- TK-1125 gaps 5 / 6 follow-up: the MTM selection null (`selnull`) ----

use super::io::{Cell, FillRow, FillsFile};
use super::selnull::{draw_sets, selection_null, summary_row, Params, SUMMARY_HEADER};
use std::collections::HashMap;

/// Three coins on the same fall tape: coin 1 fills at prints 50 and 300, coin 2 (`UAIUSDT`) at 60 and 320, coin 3 at 70. The base cell stops every fill at the arrival print of the 1 % stop (the same loss
/// `L` each); the test cell is the same with the ladder off for the rest of the window, so it drops the second fill of coins 1 and 2: 5 fills against 3, `n` = 2.
pub(super) fn sel_fixture() -> (FillsFile, Vec<WinCache>, Vec<Cell>) {
    let (t, p) = fall_tape(400, 98.9);
    let d = 1_790_000_000_000.0;
    let mut meta = HashMap::new();
    meta.insert("ms0".to_string(), t[0].to_string());
    meta.insert("ms1".to_string(), t[399].to_string());
    meta.insert("off".to_string(), "2".to_string());
    meta.insert("lad".to_string(), "1,2".to_string());
    let mut syms = HashMap::new();
    syms.insert(1u32, "AAAUSDT".to_string());
    syms.insert(2u32, "UAIUSDT".to_string());
    syms.insert(3u32, "CCCUSDT".to_string());
    let mut rows = Vec::new();
    for (coin, ies) in [
        (1u32, vec![50usize, 300]),
        (2, vec![60, 320]),
        (3, vec![70]),
    ] {
        for ie in ies {
            rows.push(FillRow {
                coin,
                d,
                wend: d + 1.0e6,
                src: 1.0,
                rung: 0.0,
                sd: 1.0,
                ie,
                t_in: 0,
                p_in: 100.0,
                level: 100.0,
                centre: 110.0,
                unit: 1.0,
                sec: 0,
                natf: 0.0,
                cap: 1000.0,
                t_out0: None,
            });
        }
    }
    let cw: Vec<WinCache> = (1u32..=3)
        .map(|coin| WinCache {
            coin,
            d,
            wend: d + 1.0e6,
            src: 1.0,
            w0: t[0],
            tick: 0.01,
            k0: 0,
            t: t.clone(),
            p: p.clone(),
            y: vec![100.0; 100],
            c: vec![110.0; 100],
            sg: vec![0.5; 100],
        })
        .collect();
    let mut par = [0.0; NPAR];
    par[P_STOPPX] = 1.0;
    let base = Cell {
        name: "base".to_string(),
        tau: 0.0,
        use_natf: false,
        par,
        onepos: false,
        t1_floor: None,
    };
    par[P_OFFD] = -1.0;
    let test = Cell {
        name: "test".to_string(),
        tau: 0.0,
        use_natf: false,
        par,
        onepos: false,
        t1_floor: None,
    };
    (FillsFile { meta, syms, rows }, cw, vec![base, test])
}

fn sel_params(threads: usize, seed0: u32) -> Params {
    Params {
        base: "base".to_string(),
        test: "test".to_string(),
        seeds: 60,
        seed0,
        threads,
    }
}

#[test]
fn selnull_refusal_sets_are_seeded_distinct_and_of_the_asked_size() {
    let a = draw_sets(5, 2, 30, 7).unwrap();
    assert_eq!(a, draw_sets(5, 2, 30, 7).unwrap(), "same seed, same sets");
    assert_ne!(
        a,
        draw_sets(5, 2, 30, 8).unwrap(),
        "another seed, other sets"
    );
    for s in &a {
        assert_eq!(s.len(), 2);
        assert!(s[0] != s[1] && s.iter().all(|&i| i < 5));
    }
    // every one of the C(5,2) = 10 pairs turns up in 30 draws: the draw is not stuck on a few fills
    let mut seen: Vec<[usize; 2]> = a
        .iter()
        .map(|s| {
            let mut p = [s[0], s[1]];
            p.sort_unstable();
            p
        })
        .collect();
    seen.sort_unstable();
    seen.dedup();
    assert!(seen.len() >= 8, "{} of 10 pairs", seen.len());
    assert_eq!(draw_sets(5, 0, 3, 7).unwrap(), vec![Vec::<usize>::new(); 3]);
    assert!(draw_sets(5, 6, 3, 7).is_err(), "more refusals than fills");
}

#[test]
fn selnull_counts_money_and_dd_follow_the_walker_not_a_subtraction() {
    let (ff, cw, cells) = sel_fixture();
    let r = selection_null("fx", &ff, &cw, cells, &sel_params(2, 7)).unwrap();
    assert_eq!((r.fills_base, r.fills_test, r.removed), (5, 3, 2));
    // one fill = one stopped loss L, the same for every fill: money is a count of fills
    let l = r.money_base[1] / 5.0;
    assert!(l < 0.0);
    assert!(
        (r.money_test[1] - 3.0 * l).abs() < 1e-6,
        "the test cell keeps 3 fills"
    );
    assert!(
        (r.money_test[0] - 2.0 * l).abs() < 1e-6,
        "ex-UAI: coins 1 and 3"
    );
    let sets = draw_sets(5, 2, 60, 7).unwrap();
    // pool order = coin, window, fill: indices 0, 1 = coin 1; 2, 3 = UAIUSDT; 4 = coin 3
    let single = r.test.all; // the dd of one stopped fill, in % of the capital
    assert!(
        single > 0.0 && r.base.all > 1.5 * single,
        "two stopped fills in a row: about twice the dd"
    );
    for (d, set) in r.draws.iter().zip(&sets) {
        let n_in = |ids: &[usize]| set.iter().filter(|i| ids.contains(i)).count();
        let ex_fills = 3 - n_in(&[0, 1, 4]);
        assert!(
            (d.money_ex - l * cnt_f(ex_fills)).abs() < 1e-6,
            "money ex-UAI of a thinned cell is a count of its fills"
        );
        assert!((d.money_all - l * cnt_f(5 - 2)).abs() < 1e-6);
        let coin1_double = n_in(&[0, 1]) == 0;
        let uai_double = n_in(&[2, 3]) == 0;
        assert_eq!(
            d.stat.ex > 1.5 * single,
            coin1_double,
            "ex-UAI dd of {set:?}"
        );
        assert_eq!(
            d.stat.all > 1.5 * single,
            coin1_double || uai_double,
            "dd of {set:?}"
        );
        assert_eq!(
            d.coins_hit,
            [n_in(&[0, 1]) > 0, n_in(&[2, 3]) > 0, n_in(&[4]) > 0]
                .iter()
                .filter(|&&b| b)
                .count()
        );
    }
    assert!(
        r.draws.iter().any(|d| d.stat.all <= 1.5 * single),
        "some draws leave one fill per coin"
    );
    assert!(
        r.draws.iter().any(|d| d.stat.all > 1.5 * single),
        "some draws leave two fills in a coin"
    );
    assert_eq!(
        summary_row(&r).split(',').count(),
        SUMMARY_HEADER.split(',').count()
    );
}

fn cnt_f(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[test]
fn selnull_is_the_same_on_one_and_on_four_threads_and_k_zero_is_the_base_cell() {
    let (ff, cw, cells) = sel_fixture();
    let a = selection_null("fx", &ff, &cw, cells, &sel_params(1, 7)).unwrap();
    let (ff, cw, cells) = sel_fixture();
    let b = selection_null("fx", &ff, &cw, cells, &sel_params(4, 7)).unwrap();
    assert_eq!(
        format!("{:?}", a.draws),
        format!("{:?}", b.draws),
        "bit for bit, whatever the thread count"
    );
    assert_eq!(summary_row(&a), summary_row(&b));
    let (ff, cw, mut cells) = sel_fixture();
    let c = cells.remove(0);
    let twin = Cell {
        name: "twin".to_string(),
        tau: c.tau,
        use_natf: c.use_natf,
        par: c.par,
        onepos: false,
        t1_floor: None,
    };
    let p = Params {
        base: "base".to_string(),
        test: "twin".to_string(),
        seeds: 5,
        seed0: 1,
        threads: 2,
    };
    let z = selection_null("fx", &ff, &cw, vec![c, twin], &p).unwrap();
    assert_eq!((z.removed, z.rewalks), (0, 0));
    for d in &z.draws {
        assert_eq!(
            (
                d.stat.all.to_bits(),
                d.stat.ex.to_bits(),
                d.stat.w5.to_bits()
            ),
            (
                z.base.all.to_bits(),
                z.base.ex.to_bits(),
                z.base.w5.to_bits()
            ),
            "no refusal: the draw is the base cell"
        );
    }
}

/// A long fill at 100 (print 50) whose stack loses 0.3 % from print 100 on, on a tape that never reaches the target; capital 100 $ so that 1 R = 1 $ = 0.2 % of the 500 $ position.
fn size_cut_case(
    par: &[f64; NPAR],
    sz: Option<&[f64]>,
) -> ([[f64; 8]; 1], [[f64; 4]; 1], Vec<i64>, Vec<f64>, Fill) {
    let t: Vec<i64> = (0..400).map(|i| 1_790_000_000_000 + i * 100).collect();
    let mut p = vec![100.0; 400];
    for v in p.iter_mut().skip(100) {
        *v = 99.7;
    }
    let gcx = vec![105.0; 100];
    let f = Fill {
        sd: 1.0,
        ie: 50,
        ep: 100.0,
        level: 100.0,
        tgt: 105.0,
        sec: 0,
    };
    let mut x = [[0.0; 8]];
    let mut so = [[1.0, -1.0, 1.0, 0.0]];
    let mut off = Vec::new();
    stack_walk_sized(
        &simple_window(&t, &p, &gcx),
        &[f],
        &[f64::NAN],
        100.0,
        par,
        None,
        &[],
        &mut off,
        sz,
        &mut x,
        &mut so,
    );
    (x, so, t, p, f)
}

#[test]
fn size_cut_in_loss_closes_a_fraction_at_the_arrival_print() {
    let mut par = [0.0; NPAR];
    par[P_SCUTR] = 1.0;
    par[P_SCUTF] = 0.5;
    let (x, so, ..) = size_cut_case(&par, None);
    let one = (-30.0 - MK - TK) * 0.5;
    assert_eq!(
        so[0][1], 101.0,
        "the trigger at print 100, the order arrives at the next print"
    );
    assert_eq!(so[0][2], 0.5);
    assert!(
        (so[0][3] - one).abs() < 1e-9,
        "piece {} vs {}",
        so[0][3],
        one
    );
    assert_eq!(x[0][7], 1.0, "cut flag");
    assert_eq!(x[0][3], 3.0, "the rest leaves at the end of the tape");
    assert!(
        (x[0][4] - 2.0 * one).abs() < 1e-9,
        "net {} vs {}",
        x[0][4],
        2.0 * one
    );
}

#[test]
fn size_cut_waits_for_its_trigger_and_default_is_the_base() {
    let mut par = [0.0; NPAR];
    par[P_SCUTR] = 3.0; // 3 R = 3 $ = 0.6 %: the 0.3 % loss never gets there
    par[P_SCUTF] = 0.5;
    let (x, so, ..) = size_cut_case(&par, None);
    assert_eq!(so[0], [1.0, -1.0, 1.0, 0.0]);
    let (x0, so0, ..) = size_cut_case(&[0.0; NPAR], None);
    assert_eq!(x[0].map(f64::to_bits), x0[0].map(f64::to_bits));
    assert_eq!(so0[0], [1.0, -1.0, 1.0, 0.0]);
    // an explicit multiplier of 1.0 changes no bit
    let (x1, ..) = size_cut_case(&[0.0; NPAR], Some(&[1.0]));
    assert_eq!(x1[0].map(f64::to_bits), x0[0].map(f64::to_bits));
}

#[test]
fn size_multiplier_scales_the_net_and_the_loss_trigger() {
    let (x1, ..) = size_cut_case(&[0.0; NPAR], None);
    let (x2, so2, ..) = size_cut_case(&[0.0; NPAR], Some(&[2.0]));
    assert!((x2[0][4] - 2.0 * x1[0][4]).abs() < 1e-9);
    assert_eq!(so2[0][0], 2.0);
    // 2.9 R is 0.58 % of the base position, more than the tape's 0.3 %, and 0.29 % of the double position, less than it
    let mut par = [0.0; NPAR];
    par[P_SCUTR] = 2.9;
    par[P_SCUTF] = 0.5;
    let (_, so_base, ..) = size_cut_case(&par, None);
    let (_, so_dbl, ..) = size_cut_case(&par, Some(&[2.0]));
    assert_eq!(so_base[0][1], -1.0);
    assert_eq!(so_dbl[0][1], 101.0);
}

#[test]
fn marks_follow_the_size_cut_and_the_realised_pieces_add_up() {
    let mut par = [0.0; NPAR];
    par[P_SCUTR] = 1.0;
    par[P_SCUTF] = 0.5;
    let (x, so, t, p, f) = size_cut_case(&par, None);
    let ms0 = t[0] as f64;
    let (mut u, mut s) = (vec![0.0; 60], vec![0.0; 60]);
    mtm_add_sized(&t, &p, ms0, 0, &[f], &x, &so, &mut u, &mut s);
    let fee = MK * 1e-4 * POS;
    // entry second 5, cut second 10, exit second 39
    assert!(
        (u[5] + fee).abs() < 1e-12 && (u[9] + fee).abs() < 1e-12,
        "before the cut: the full position, only the entry fee"
    );
    let after = (-0.003 * POS - fee) * 0.5;
    assert!(
        (u[10] - after).abs() < 1e-9 && (u[38] - after).abs() < 1e-9,
        "after the cut: half the position {} {}",
        u[10],
        u[38]
    );
    assert_eq!(u[39], 0.0);
    let piece = so[0][3] * 1e-4 * POS;
    assert!((s[10] - piece).abs() < 1e-12);
    assert!((s[39] - (x[0][4] * 1e-4 * POS - piece)).abs() < 1e-12);
    // the realised side adds up to the fill's net
    assert!((s.iter().sum::<f64>() - x[0][4] * 1e-4 * POS).abs() < 1e-12);
    // no size path: the old arithmetic (a fill at the base size with no cut is untouched)
    let (mut u0, mut s0) = (vec![0.0; 60], vec![0.0; 60]);
    mtm_add_sized(&t, &p, ms0, 0, &[f], &x, &[], &mut u0, &mut s0);
    assert!((u0[10] - (-0.003 * POS - fee)).abs() < 1e-9);
    assert_eq!(s0[10], 0.0);
}

#[test]
fn natr_constant_matches_the_exposure_and_the_rung_weights_sum_to_the_ladder() {
    use super::io::{FillRow, FillsFile};
    use super::run::{natr_k, size_mults, Prep, LAT};
    let row = |natf: f64| FillRow {
        coin: 1,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        rung: 0.0,
        sd: 1.0,
        ie: 0,
        t_in: 0,
        t_out0: None,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf,
        cap: 100.0,
    };
    let ff = FillsFile {
        meta: HashMap::new(),
        syms: HashMap::new(),
        rows: vec![row(0.02), row(0.04), row(f64::NAN)],
    };
    let k = natr_k(&ff);
    assert!((k - 2.0 / (50.0 + 25.0)).abs() < 1e-15);
    let wc = WinCache {
        coin: 1,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        w0: 0,
        tick: 0.01,
        k0: 0,
        t: vec![],
        p: vec![],
        y: vec![],
        c: vec![],
        sg: vec![],
    };
    let pr = Prep {
        w: &wc,
        fills: vec![],
        natf: vec![0.02, 0.04, f64::NAN],
        rg: vec![],
        ie_abs: vec![],
        src: 0.0,
        rung: vec![0.0, 1.0, 2.0],
        nrung: 3.0,
        knat: k,
        lat: LAT,
    };
    let mut par = [0.0; NPAR];
    assert!(size_mults(&par, &pr).is_none());
    par[P_NATRSZ] = 1.0;
    let m = size_mults(&par, &pr).unwrap();
    assert!(
        (m[0] + m[1] - 2.0).abs() < 1e-12,
        "the exposure of the fills that have a NATR is the base's count"
    );
    assert_eq!(m[2], 1.0, "no NATR: the base size");
    assert!((m[0] / m[1] - 2.0).abs() < 1e-12, "inverse to the NATR");
    par[P_NATRSZ] = 0.0;
    par[P_RWT] = 0.5;
    let w = size_mults(&par, &pr).unwrap();
    assert_eq!(
        w,
        vec![1.5, 1.0, 0.5],
        "front-loaded: the shallow rung is heavier"
    );
    assert!(
        (w.iter().sum::<f64>() - 3.0).abs() < 1e-12,
        "the same total size over the ladder"
    );
    par[P_RWT] = -0.5;
    assert_eq!(size_mults(&par, &pr).unwrap(), vec![0.5, 1.0, 1.5]);
}

#[test]
fn size_lever_cells_are_validated_and_the_22_field_rows_are_padded() {
    use super::io::read_cells;
    let dir = std::env::temp_dir().join(format!("wickwalk-size-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("cells.tsv");
    let mut stops = vec!["0".to_string(); NPAR_STOPS];
    stops[P_RGK] = "0.25".to_string();
    let row22 = format!("s\t0.0\t0\t{}\n", stops.join("\t"));
    let mut full = vec!["0".to_string(); NPAR];
    full[P_SCUTR] = "1".to_string();
    full[P_SCUTF] = "0.5".to_string();
    let row26 = format!("c\t0.0\t0\t{}\n", full.join("\t"));
    std::fs::write(&f, format!("{row22}{row26}")).unwrap();
    let c = read_cells(&f).unwrap();
    assert_eq!(
        (c[0].par[P_RGK], c[0].par[P_SCUTR], c[0].par[P_RWT]),
        (0.25, 0.0, 0.0)
    );
    assert_eq!((c[1].par[P_SCUTR], c[1].par[P_SCUTF]), (1.0, 0.5));
    for (i, v) in [(P_SCUTF, "1.5"), (P_RWT, "1.0")] {
        let mut bad = full.clone();
        bad[i] = v.to_string();
        std::fs::write(&f, format!("b\t0.0\t0\t{}\n", bad.join("\t"))).unwrap();
        assert!(read_cells(&f).is_err(), "{i} = {v}");
    }
    std::fs::remove_dir_all(&dir).ok();
}

// ---- TK-1125 size levers: the hooks of the nulls and the two nulls (critic S1) ----

fn ext_case(par: &[f64; NPAR], at: Option<&[(usize, usize)]>) -> ([[f64; 4]; 1], Vec<[usize; 3]>) {
    let t: Vec<i64> = (0..400).map(|i| 1_790_000_000_000 + i * 100).collect();
    let mut p = vec![100.0; 400];
    for v in p.iter_mut().skip(100) {
        *v = 99.7;
    }
    let gcx = vec![105.0; 100];
    let f = Fill {
        sd: 1.0,
        ie: 50,
        ep: 100.0,
        level: 100.0,
        tgt: 105.0,
        sec: 0,
    };
    let (mut x, mut so, mut off, mut lives) =
        ([[0.0; 8]], [[1.0, -1.0, 1.0, 0.0]], Vec::new(), Vec::new());
    stack_walk_ext(
        &simple_window(&t, &p, &gcx),
        &[f],
        &[f64::NAN],
        100.0,
        par,
        None,
        &[],
        &mut off,
        None,
        &mut x,
        &mut so,
        &mut Ext {
            scut_at: at,
            lives: Some(&mut lives),
        },
        None,
    );
    (so, lives)
}

#[test]
fn external_cut_trigger_replaces_the_loss_test_and_the_stack_life_is_recorded() {
    let mut par = [0.0; NPAR];
    par[P_SCUTF] = 0.5;
    // no trigger: no cut, one stack: long side, first order arrived at print 51, open to the last print
    let (so, lives) = ext_case(&par, None);
    assert_eq!(so[0], [1.0, -1.0, 1.0, 0.0]);
    assert_eq!(lives, vec![[0, 51, 399]]);
    // a listed print before any loss: the order is sent there and arrives at the next print
    let (so, _) = ext_case(&par, Some(&[(0, 60)]));
    assert_eq!((so[0][1], so[0][2]), (61.0, 0.5));
    // the other side, or a print before the first leg's order has arrived: nothing
    assert_eq!(ext_case(&par, Some(&[(1, 60)])).0[0][1], -1.0);
    assert_eq!(ext_case(&par, Some(&[(0, 50)])).0[0][1], -1.0);
    // the list REPLACES the loss test: a loss past `P_SCUTR` does not cut when the list is empty
    par[P_SCUTR] = 1.0;
    assert_eq!(ext_case(&par, Some(&[])).0[0][1], -1.0);
    assert_eq!(ext_case(&par, None).0[0][1], 101.0);
}

#[test]
fn permutation_keeps_the_multiset_and_the_key_follows_the_fill_not_its_position() {
    use super::sizenull::{assign_perm, ident};
    let ids: Vec<u64> = (0..40)
        .map(|i| ident(7, 1.79e12, f64::from(i), 0))
        .collect();
    let m: Vec<f64> = (0..40).map(|i| 0.5 + f64::from(i) * 0.05).collect();
    let a = assign_perm(&ids, &m, 11);
    let mut sa = a.clone();
    sa.sort_by(f64::total_cmp);
    assert_eq!(sa, m, "the same multiset");
    assert_ne!(a, m, "actually permuted");
    assert_eq!(a, assign_perm(&ids, &m, 11), "seeded");
    assert_ne!(a, assign_perm(&ids, &m, 12));
    // the same fills in another order of a part's list: every fill gets the same size
    let rev: Vec<u64> = ids.iter().rev().copied().collect();
    let b = assign_perm(&rev, &m, 11);
    for (i, id) in ids.iter().enumerate() {
        let j = rev.iter().position(|r| r == id).unwrap_or(0);
        assert_eq!(a[i], b[j]);
    }
}

#[test]
fn random_cut_takes_n_distinct_stacks_and_prints_inside_their_life() {
    use super::sizenull::{ident, pick_cuts, StackInfo};
    let st: Vec<StackInfo> = (0..6usize)
        .map(|i| StackInfo {
            window: i % 2,
            side: i % 2,
            k_lo: 10 + i,
            k_hi: 50 + i,
            ident: ident(3, 1.79e12, 100.0 + i as f64, i % 2),
        })
        .collect();
    let total = |v: &[Vec<(usize, usize)>]| v.iter().map(Vec::len).sum::<usize>();
    let c = pick_cuts(&st, 3, 5, 2);
    assert_eq!(total(&c), 3);
    for (wi, w) in c.iter().enumerate() {
        for &(side, k) in w {
            assert!(
                st.iter()
                    .any(|s| s.window == wi && s.side == side && (s.k_lo..=s.k_hi).contains(&k)),
                "print {k} of side {side} in window {wi} is outside every stack"
            );
        }
    }
    assert_eq!(c, pick_cuts(&st, 3, 5, 2), "seeded");
    assert_ne!(c, pick_cuts(&st, 3, 6, 2));
    assert_eq!(
        total(&pick_cuts(&st, 10, 5, 2)),
        6,
        "fewer eligible than asked: all of them"
    );
    assert_eq!(total(&pick_cuts(&st, 0, 5, 2)), 0);
}

#[test]
fn a_part_counts_only_under_all_five_conditions_and_the_margin_is_a_second_count() {
    use super::selnull::Stat;
    use super::sizenull::{counts, HostRef, PartStat};
    let host = HostRef {
        stat: Stat {
            all: 10.0,
            ex: 8.0,
            w5: 30.0,
        },
        money_ex: 100.0,
        top: Vec::new(),
    };
    let ps = |all: f64, ex: f64, w5: f64, money: f64, low: usize| PartStat {
        stat: Stat { all, ex, w5 },
        money_ex: money,
        low,
        low_mat: low,
    };
    assert!(counts(&host, &ps(9.9, 7.9, 29.9, 95.0, 3), false));
    assert!(
        !counts(&host, &ps(9.9, 7.9, 29.9, 89.0, 3), false),
        "money below 90 %"
    );
    assert!(
        !counts(&host, &ps(9.9, 7.9, 29.9, 95.0, 2), false),
        "carried by 2 coins"
    );
    assert!(
        !counts(&host, &ps(10.0, 7.9, 29.9, 95.0, 3), false),
        "strict: all not lower"
    );
    assert!(
        !counts(&host, &ps(9.9, 7.9, 30.0, 95.0, 3), false),
        "w5 not lower (S4)"
    );
    let dead = HostRef {
        money_ex: 0.0,
        ..host
    };
    assert!(
        !counts(&dead, &ps(9.0, 7.0, 29.0, 5.0, 3), false),
        "a host with no money"
    );
    let host = HostRef {
        stat: Stat {
            all: 10.0,
            ex: 8.0,
            w5: 30.0,
        },
        money_ex: 100.0,
        top: Vec::new(),
    };
    assert!(counts(&host, &ps(9.5, 6.0, 20.0, 95.0, 3), false));
    assert!(
        !counts(&host, &ps(9.5, 6.0, 20.0, 95.0, 3), true),
        "material: 0.5 pp is not 1 pp"
    );
    assert!(counts(&host, &ps(9.0, 7.0, 29.0, 95.0, 3), true));
}

fn size_null_params(threads: usize, draws: usize) -> super::sizenull::SizeParams {
    super::sizenull::SizeParams {
        host: "base".to_string(),
        cell: "lever".to_string(),
        draws,
        seed0: 7,
        threads,
        causal: super::run::Causal::default(),
        natr_k_by_base: HashMap::new(),
        full: false,
        check_full: false,
    }
}

/// `sel_fixture` with a second window per coin: another window start on a flat tape of the same seconds (nothing falls, so the loss cut never fires in it and a draw leaves it alone), so the series of the two windows
/// of a coin overlap in time and add into non-zero seconds.
fn sel_fixture_two_windows() -> (FillsFile, Vec<WinCache>, Vec<Cell>) {
    let (mut ff, cw, cells) = sel_fixture();
    let flat = fall_tape(400, 100.0).1;
    let d2 = 1_790_000_000_000.0 + 2.0e6;
    let more: Vec<FillRow> = ff
        .rows
        .iter()
        .map(|r| FillRow {
            d: d2,
            wend: d2 + 1.0e6,
            ie: r.ie + 7,
            ..r.clone()
        })
        .collect();
    ff.rows.extend(more);
    let mut all = Vec::new();
    for w in &cw {
        all.push(WinCache {
            coin: w.coin,
            d: d2,
            wend: d2 + 1.0e6,
            src: w.src,
            w0: w.w0,
            tick: w.tick,
            k0: w.k0,
            t: w.t.clone(),
            p: flat.clone(),
            y: w.y.clone(),
            c: w.c.clone(),
            sg: w.sg.clone(),
        });
    }
    let mut cw = cw;
    cw.extend(all);
    (ff, cw, cells)
}

/// The cut lever of the null fixtures: a loss cut of 0.05 R, half, on a host with no stop.
fn cut_pair(cells: &[Cell]) -> Vec<Cell> {
    let mut host = cells[0].clone();
    host.par[P_STOPPX] = 0.0;
    let mut lever = host.clone();
    lever.name = "lever".to_string();
    lever.par[P_SCUTR] = 0.05;
    lever.par[P_SCUTF] = 0.5;
    vec![host, lever]
}

/// A window the draw leaves alone is replayed from the host's tape and a coin is scanned over its touched seconds only: the series and the drawdown equal the full walk bit for bit, also when two windows add into the same seconds.
#[test]
fn tape_replay_and_the_sparse_scan_equal_mtm_add_sized_and_the_full_scan() {
    use super::mtm::{mtm_tape_sized, series_dd_sparse};
    let mut par = [0.0; NPAR];
    par[P_SCUTR] = 1.0;
    par[P_SCUTF] = 0.5;
    let (x1, so1, t, p, f1) = size_cut_case(&par, None);
    let (x2, so2, _, _, f2) = size_cut_case(&[0.0; NPAR], Some(&[2.0]));
    let ms0 = t[0] as f64;
    let n = 60usize;
    // two windows of one coin on the same seconds: the first has a cut path, the second a doubled fill at full size
    let wins: [(Fill, [f64; 8], [f64; 4]); 2] = [(f1, x1[0], so1[0]), (f2, x2[0], so2[0])];
    let (mut ua, mut sa) = (vec![0.0; n], vec![0.0; n]);
    let (mut ub, mut sb) = (vec![0.0; n], vec![0.0; n]);
    let mut touched = Vec::new();
    let mut lo_hi = (usize::MAX, 0usize);
    for (f, x, so) in &wins {
        let (_, lo, hi) = mtm_add_sized(&t, &p, ms0, 0, &[*f], &[*x], &[*so], &mut ua, &mut sa);
        lo_hi = (lo_hi.0.min(lo), lo_hi.1.max(hi));
        let tape = mtm_tape_sized(&t, &p, ms0, 0, &[*f], &[*x], &[*so], n);
        tape.replay(&mut ub, &mut sb);
        tape.touched(&mut touched);
    }
    let bits = |v: &[f64]| v.iter().map(|a| a.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&ua), bits(&ub), "the marks series");
    assert_eq!(bits(&sa), bits(&sb), "the realised series");
    // the walker's scan over [lo, hi + 1]
    let (mut cs, mut peak, mut best) = (0.0f64, 0.0f64, 0.0f64);
    for i in lo_hi.0..=lo_hi.1 + 1 {
        cs += sa[i];
        let v = cs + ua[i];
        if v > peak {
            peak = v;
        }
        if peak - v > best {
            best = peak - v;
        }
    }
    assert!(best > 0.0, "the fixture has a drawdown");
    let dd = series_dd_sparse(&mut ub, &mut sb, &mut touched);
    assert_eq!(dd.to_bits(), best.to_bits());
    assert!(
        ub.iter().chain(&sb).all(|&v| v == 0.0) && touched.is_empty(),
        "the series are zero again"
    );
}

/// The reuse path of the cut null (a window no draw touches is replayed, the others re-walked) equals the full re-walk of EVERY coin of EVERY draw bit for bit, and the draws equal those of the `full` path.
#[test]
fn reuse_cut_null_equals_a_full_rewalk_of_every_coin() {
    use super::sizenull::{one_part, Kind};
    let (ff, cw, cells) = sel_fixture_two_windows();
    let pair = cut_pair(&cells);
    let mut p = size_null_params(2, 40);
    p.check_full = true;
    let reuse = one_part("p", &ff, &cw, &pair, Kind::Cut, &p).unwrap();
    let ck = reuse.check.expect("the check ran");
    assert_eq!(ck.pairs, 40 * 3, "40 draws x 3 coins compared");
    assert_eq!(ck.bit_diffs, 0, "dd and money bit for bit");
    assert_eq!(ck.cut_diffs, 0, "the stacks cut");
    assert!(reuse.cut_target >= 1, "the cell cut {}", reuse.cut_target);
    assert!(
        reuse.win_walks > 0 && reuse.win_replays > 0,
        "walked {} replayed {}",
        reuse.win_walks,
        reuse.win_replays
    );
    let mut q = size_null_params(2, 40);
    q.full = true;
    let full = one_part("p", &ff, &cw, &pair, Kind::Cut, &q).unwrap();
    assert_eq!(full.win_replays, 0, "the full path replays nothing");
    let bits = |r: &super::sizenull::PartResult| -> Vec<u64> {
        r.draws
            .iter()
            .flat_map(|d| {
                [
                    d.stat.all.to_bits(),
                    d.stat.ex.to_bits(),
                    d.stat.w5.to_bits(),
                    d.money_ex.to_bits(),
                ]
            })
            .collect()
    };
    assert_eq!(bits(&reuse), bits(&full));
    assert_eq!(reuse.cut_realised, full.cut_realised);
}

/// The cut capital and K of month B: the median of B's capitals rounded down to the step for a coin B lacks, the pooled `N / sum(1 / n)` per base over the phase files.
#[test]
fn size_inputs_fallback_capital_and_pooled_k_per_base() {
    use super::sizeinputs::{median, read_natr_k_file, run, InputsParams};
    assert_eq!(median(&mut [3.0, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&mut [4.0, 1.0, 2.0, 3.0]), Some(2.5));
    assert_eq!(median(&mut []), None);
    let dir = std::env::temp_dir().join(format!("tk1125-sizeinputs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fills = |name: &str, rows: &[(u32, &str, f64)]| {
        let mut s = String::from("#meta ms0=0 ms1=1000 off=0 lad=1,2\ncoin\tsym\tD\twend\tsrc\trung\tsd\tie\tp_in\tlevel\tcentre\tunit\tsec\tnatf\tcap\tt_in\n");
        for (coin, sym, natf) in rows {
            s.push_str(&format!(
                "{coin}\t{sym}\t1\t2\t0\t0\t1\t5\t100\t100\t110\t1\t0\t{natf}\t1000\t0\n"
            ));
        }
        let path = dir.join(name);
        std::fs::write(&path, s).unwrap();
        path
    };
    // month under test: coins AAA, BBB, CCC; month B has capitals for AAA and BBB only (1 500 and 2 700: the median 2 100 rounds down to 2 000)
    let a = fills(
        "a.tsv",
        &[
            (1, "AAAUSDT", 0.02),
            (2, "BBBUSDT", 0.02),
            (3, "CCCUSDT", 0.02),
        ],
    );
    let caps = dir.join("b-caps.csv");
    std::fs::write(
        &caps,
        "coin,capital,max_open\nAAAUSDT,1500.0,3\nBBBUSDT,2700.0,5\nZZZUSDT,0.0,0\n",
    )
    .unwrap();
    // month B fills of base r3 in two phase files and of base r2 in one: n = 0.02, 0.04 | 0.04, nan | 0.05
    let b1 = fills("b1.tsv", &[(1, "AAAUSDT", 0.02), (2, "BBBUSDT", 0.04)]);
    let b2 = fills("b2.tsv", &[(1, "AAAUSDT", 0.04), (2, "BBBUSDT", f64::NAN)]);
    let b3 = fills("b3.tsv", &[(1, "AAAUSDT", 0.05)]);
    let out = dir.join("out");
    run(&InputsParams {
        b_capitals: caps,
        a_fills: vec![a],
        b_fills: vec![
            ("r3".to_string(), b1),
            ("r3".to_string(), b2),
            ("r2".to_string(), b3),
        ],
        step: 500.0,
        out: out.clone(),
    })
    .unwrap();
    let csv = std::fs::read_to_string(out.join("cut-caps.csv")).unwrap();
    assert_eq!(
        csv,
        "symbol,capital,source\nAAAUSDT,1500.0,B\nBBBUSDT,2700.0,B\nCCCUSDT,2000.0,fallback\n"
    );
    let k = read_natr_k_file(&out.join("natr-k.tsv")).unwrap();
    // r3: N = 3 fills with a NATR, sum 1/n = 50 + 25 + 25 = 100, K = 0.03; r2: K = 0.05
    assert!((k["r3"] - 0.03).abs() < 1e-12, "{}", k["r3"]);
    assert!((k["r2"] - 0.05).abs() < 1e-12, "{}", k["r2"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The pre-check of the block key: a base whose phases hold the same fills and stacks shares all its keys, and a part of another base is not compared.
#[test]
fn key_check_finds_the_same_keys_in_two_phase_parts_of_a_base() {
    use super::sizenull::{keys_csv, part_keys};
    let (ff, cw, cells) = sel_fixture_two_windows();
    let pair = cut_pair(&cells);
    let p = size_null_params(1, 0);
    let parts: Vec<_> = ["r3-ph0", "r3-ph250", "r2-ph0"]
        .iter()
        .map(|l| part_keys(l, &ff, &cw, &pair, &p).unwrap())
        .collect();
    let csv = keys_csv(&parts);
    assert_eq!(
        csv.lines().count(),
        2,
        "one row: r3-ph0 against r3-ph250: {csv}"
    );
    let row: Vec<&str> = csv.lines().nth(1).unwrap().split(',').collect();
    assert_eq!((row[0], row[1], row[2]), ("r3", "r3-ph0", "r3-ph250"));
    assert_eq!(
        row[6], "1.00000",
        "every fill key of ph0 is in ph250: {csv}"
    );
    assert_eq!(row[8], "1.00000", "every fill time too: {csv}");
    assert_eq!(row[12], "1.00000", "every stack key too: {csv}");
    assert_eq!(row[16], "1.00000", "every stack time too: {csv}");
    assert!(row[3].parse::<usize>().unwrap() > 0 && row[9].parse::<usize>().unwrap() > 0);
}

/// The per-cell table: money from `net` bps, `exited` = a `how` outside {0, 1, 3}, the drawdown of a coin in % of its capital, the largest over the coins, a coin without a capital left out and counted.
#[test]
fn agg_table_per_cell() {
    use super::agg::{aggregate, csv_line, read_f64, M_COLS, ROW_COLS};
    use super::io::{write_f64, FillRow, FillsFile};
    use std::collections::HashMap;
    let fr = |coin: u32, cap: f64| FillRow {
        coin,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        rung: 0.0,
        sd: 1.0,
        ie: 0,
        t_in: 0,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf: f64::NAN,
        cap,
        t_out0: None,
    };
    let ff = FillsFile {
        meta: HashMap::new(),
        syms: HashMap::from([
            (1, "AAAUSDT".to_string()),
            (2, "BBBUSDT".to_string()),
            (3, "CCCUSDT".to_string()),
        ]),
        rows: vec![fr(1, 1000.0), fr(2, 500.0), fr(3, 0.0)],
    };
    // cell, coin, D, src, ie, kx, t_out, p_out, how, net, mfe, mae, cut
    let row = |cell: f64, coin: f64, how: f64, net: f64| {
        vec![
            cell, coin, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, how, net, 0.0, 0.0, 0.0,
        ]
    };
    let rows = vec![
        row(0.0, 1.0, 0.0, 10.0),
        row(0.0, 1.0, 3.0, 20.0),
        row(1.0, 1.0, 7.0, 30.0),
        row(1.0, 1.0, 0.0, 20.0),
        row(1.0, 2.0, 8.0, -10.0),
    ];
    // cell, coin, dd_mtm_usd, dd_real_usd, float_min, n_marks, n_fills
    let m = vec![
        vec![0.0, 1.0, 50.0, 30.0, 0.0, 9.0, 2.0],
        vec![0.0, 3.0, 999.0, 999.0, 0.0, 9.0, 1.0],
        vec![1.0, 1.0, 20.0, 10.0, 0.0, 9.0, 2.0],
        vec![1.0, 2.0, 40.0, 5.0, 0.0, 9.0, 1.0],
    ];
    let names = vec!["ctrl-live".to_string(), "stk-x".to_string()];
    let a = aggregate(&ff, &rows, &m, &names, 0);
    // the control: 2 fills, money (10 + 20) x 1e-4 x 500 = 1.5 $, none exited by a rule (how 0 and 3), coin 1 only (coin 3 has no capital)
    assert_eq!(
        (a[0].n_fills, a[0].n_exit, a[0].n_coins, a[0].n_nocap),
        (2, 0, 2, 1)
    );
    assert!((a[0].money_usd - 1.5).abs() < 1e-12 && (a[0].money_pct_ctrl - 100.0).abs() < 1e-12);
    assert!((a[0].dd_mtm_pct - 5.0).abs() < 1e-12 && (a[0].dd_real_pct - 3.0).abs() < 1e-12);
    assert_eq!(a[0].dd_mtm_coin, "AAAUSDT");
    // the rule cell: money (30 + 20 - 10) x 0.05 = 2.0 $ = 133.33 % of the control; 2 of 3 fills exited by the rule (how 7, 8)
    assert_eq!((a[1].n_fills, a[1].n_exit), (3, 2));
    assert!(
        (a[1].money_usd - 2.0).abs() < 1e-12
            && (a[1].money_pct_ctrl - 100.0 * 2.0 / 1.5).abs() < 1e-9
    );
    // coin 2: 40 / 500 = 8 % marked, 5 / 500 = 1 % realised; coin 1: 20 / 1000 = 2 %, 10 / 1000 = 1 % -> the largest is coin 2's marked 8 %, coin 1's realised and coin 2's 1 % tie: the first stays
    assert!((a[1].dd_mtm_pct - 8.0).abs() < 1e-12 && a[1].dd_mtm_coin == "BBBUSDT");
    assert!((a[1].dd_real_pct - 1.0).abs() < 1e-12 && a[1].dd_real_coin == "AAAUSDT");
    assert!(csv_line(&a[1])
        .starts_with("stk-x,3,2,66.6667,2.0000,133.3333,1.0000,AAAUSDT,8.0000,BBBUSDT,2,0"));
    // the f64 file round trip
    let path = std::env::temp_dir().join(format!("wick_agg_test_{}.f64", std::process::id()));
    write_f64(&path, &rows).unwrap();
    assert_eq!(read_f64(&path, ROW_COLS).unwrap(), rows);
    write_f64(&path, &m).unwrap();
    assert_eq!(read_f64(&path, M_COLS).unwrap(), m);
    assert!(read_f64(&path, 5).is_err(), "a ragged file is refused");
    let _ = std::fs::remove_file(&path);
}

/// The month of a pass is `FIRST:LAST` (both days inclusive); the default is the month of the passes before the second one.
#[test]
fn month_parses_the_first_and_the_last_day() {
    use super::month::Month;
    assert_eq!(
        Month::parse("2026-10-14:2026-11-13").unwrap(),
        Month::DEFAULT
    );
    assert_eq!(Month::DEFAULT.days(), 31);
    let b = Month::parse("2026-09-14:2026-10-13").unwrap();
    assert_eq!(
        (b.ms0, b.ms1, b.days()),
        (1_789_344_000_000, 1_791_936_000_000, 30)
    );
    assert_eq!(
        b.ms1,
        Month::DEFAULT.ms0,
        "the second month ends where the first begins"
    );
    assert_eq!(Month::parse("2024-02-01:2024-02-29").unwrap().days(), 29);
    assert!(Month::parse("2026-10-14").is_err(), "no colon");
    assert!(
        Month::parse("2026-11-13:2026-10-14").is_err(),
        "last before first"
    );
    assert!(Month::parse("2026-02-30:2026-03-05").is_err(), "not a date");
    assert!(
        Month::parse("2026-01-01:2026-12-31").is_err(),
        "more than 62 days"
    );
    assert!((b.ms0_f() - 1_789_344_000_000.0).abs() < 0.5);
}

// ---- TK-1125 R7: the one capital per coin (`capital`) ----

use super::capital::{
    against, capitals, capitals_csv, max_open, part_from_exits, part_from_walk, read_stored, Part,
};

#[test]
fn max_open_closes_an_exit_before_an_entry_at_the_same_instant() {
    assert_eq!(max_open(&[]), 0);
    // touching: the first exits at 20, the second enters at 20 -> never two open
    assert_eq!(max_open(&[(10, 20), (20, 30)]), 1);
    // overlapping by one ms
    assert_eq!(max_open(&[(10, 21), (20, 30)]), 2);
    // three stacked, a fourth after all of them
    assert_eq!(max_open(&[(0, 50), (5, 40), (6, 30), (50, 60)]), 3);
    // a position that exits at its own entry instant is never open, and hides no neighbour
    assert_eq!(max_open(&[(10, 10)]), 0);
    assert_eq!(max_open(&[(5, 30), (10, 10), (12, 40)]), 2);
    // the order of the input does not matter
    assert_eq!(max_open(&[(12, 40), (5, 30), (10, 10)]), 2);
}

fn part(label: &str, coins: &[(&str, Vec<(i64, i64)>)]) -> Part {
    Part {
        label: label.to_string(),
        by_coin: coins
            .iter()
            .map(|(c, v)| ((*c).to_string(), v.clone()))
            .collect(),
    }
}

#[test]
fn capital_is_the_maximum_over_the_parts_and_a_coin_with_none_is_counted() {
    let p1 = part(
        "a-ph0",
        &[
            ("AAAUSDT", vec![(0, 10), (5, 15)]),
            ("BBBUSDT", vec![(0, 10)]),
            ("DDDUSDT", vec![(7, 7)]),
        ],
    );
    let p2 = part(
        "a-ph250",
        &[
            ("AAAUSDT", vec![(0, 10)]),
            ("BBBUSDT", vec![(0, 10), (1, 9), (2, 8)]),
        ],
    );
    let universe = vec![
        "AAAUSDT".to_string(),
        "CCCUSDT".to_string(),
        "DDDUSDT".to_string(),
    ];
    let c = capitals(&[p1, p2], &universe);
    let got: Vec<(&str, usize, f64)> = c
        .coins
        .iter()
        .map(|x| (x.sym.as_str(), x.max_open, x.capital()))
        .collect();
    assert_eq!(got, vec![("AAAUSDT", 2, 1000.0), ("BBBUSDT", 3, 1500.0)]);
    assert_eq!(
        c.coins.first().map(|x| x.per_part.clone()),
        Some(vec![2, 1])
    );
    assert_eq!(c.coins.get(1).map(|x| x.per_part.clone()), Some(vec![1, 3]));
    // CCC has windows and no fill, DDD has one fill that exits at its own entry: no capital
    assert_eq!(c.none, vec!["CCCUSDT".to_string(), "DDDUSDT".to_string()]);
    assert_eq!(
        capitals_csv(&c),
        "coin,capital,max_open,a-ph0,a-ph250\nAAAUSDT,1000.0,2,2,1\nBBBUSDT,1500.0,3,1,3\n"
    );
}

/// The fills of one coin in one window with the given entry indices and entry times.
fn fills_file(rows: &[(u32, f64, usize, i64, Option<i64>)]) -> super::io::FillsFile {
    let fr = |&(coin, d, ie, t_in, t_out0): &(u32, f64, usize, i64, Option<i64>)| FillRow {
        coin,
        d,
        wend: d + 1.0e6,
        src: 1.0,
        rung: 0.0,
        sd: 1.0,
        ie,
        t_in,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf: f64::NAN,
        cap: 0.0,
        t_out0,
    };
    FillsFile {
        meta: HashMap::new(),
        syms: HashMap::from([(1, "AAAUSDT".to_string()), (2, "BBBUSDT".to_string())]),
        rows: rows.iter().map(fr).collect(),
    }
}

#[test]
fn capital_exit_times_come_from_the_walker_rows_or_from_t_out0_and_agree() {
    // coin 1: two windows (D 100 and 200); the entry print index repeats across windows, not inside one
    let ff = fills_file(&[
        (1, 100.0, 5, 1_000, Some(1_500)),
        (1, 100.0, 9, 1_100, Some(1_600)),
        (1, 200.0, 5, 3_000, Some(3_400)),
        (2, 100.0, 5, 1_050, Some(1_080)),
    ]);
    let from_exits = part_from_exits("p", &ff).unwrap();
    // rows of cell 1 (`ctrl-live`) in an order other than the file's, plus a row of cell 0 that must be ignored: cell, coin, D, src, ie, X0, X1 = exit time, X2 ..
    let r = |cell: f64, coin: f64, d: f64, ie: f64, t_out: f64| {
        vec![
            cell, coin, d, 1.0, ie, 0.0, t_out, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ]
    };
    let rows = vec![
        r(1.0, 2.0, 100.0, 5.0, 1_080.0),
        r(0.0, 1.0, 100.0, 5.0, 9_999.0),
        r(1.0, 1.0, 200.0, 5.0, 3_400.0),
        r(1.0, 1.0, 100.0, 9.0, 1_600.0),
        r(1.0, 1.0, 100.0, 5.0, 1_500.0),
    ];
    let names = vec!["other".to_string(), "ctrl-live".to_string()];
    let from_walk = part_from_walk("p", &ff, &names, &rows, "ctrl-live").unwrap();
    for (a, b) in from_exits.by_coin.iter().zip(&from_walk.by_coin) {
        let (mut x, mut y) = (a.1.clone(), b.1.clone());
        x.sort_unstable();
        y.sort_unstable();
        assert_eq!((a.0, x), (b.0, y));
    }
    assert_eq!(max_open(&from_walk.by_coin["AAAUSDT"]), 2);
    // a walk that lost a row of the cell is loud, so is an unknown cell, so is a file without t_out0
    assert!(part_from_walk("p", &ff, &names, rows.get(..4).unwrap_or(&[]), "ctrl-live").is_err());
    assert!(part_from_walk("p", &ff, &names, &rows, "nope").is_err());
    let none = fills_file(&[(1, 100.0, 5, 1_000, None)]);
    assert!(part_from_exits("p", &none).is_err());
}

#[test]
fn capital_against_a_stored_csv_names_the_difference_and_the_part_that_holds_it() {
    let p1 = part(
        "x-ph0",
        &[
            ("AAAUSDT", vec![(0, 10)]),
            ("BBBUSDT", vec![(0, 10), (1, 9)]),
            ("CCCUSDT", vec![(0, 5), (1, 5), (2, 9)]),
        ],
    );
    let p2 = part(
        "x-ph250",
        &[
            ("AAAUSDT", vec![(0, 10), (1, 9)]),
            ("BBBUSDT", vec![(0, 10), (1, 9)]),
        ],
    );
    let c = capitals(&[p1, p2], &[]);
    let dir = std::env::temp_dir().join(format!("wickwalk-capital-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("stored.csv");
    // AAA stored 1 position (the rule sees 2 in ph250), BBB 2 (equal in both parts), DDD only stored, CCC only the rule
    std::fs::write(
        &f,
        "coin,capital,cap_src\nAAAUSDT,500.0,base\nBBBUSDT,1000.0,base\nDDDUSDT,500.0,base\n",
    )
    .unwrap();
    let stored = read_stored(&f).unwrap();
    let (csv, a) = against(&c, &stored);
    assert_eq!(
        (
            a.same,
            a.rule_higher,
            a.rule_lower,
            a.only_rule,
            a.only_stored
        ),
        (1, 1, 0, 1, 1)
    );
    assert_eq!(
        a.part_equal,
        vec![("x-ph0".to_string(), 2), ("x-ph250".to_string(), 1)]
    );
    assert!(
        csv.contains("AAAUSDT,1000.0,500.0,rule_higher,2,1,x-ph250,1,2\n"),
        "{csv}"
    );
    assert!(
        csv.contains("BBBUSDT,1000.0,1000.0,same,2,2,x-ph0|x-ph250,2,2\n"),
        "{csv}"
    );
    assert!(
        csv.contains("CCCUSDT,1500.0,-,only_rule,3,-,x-ph0,3,0\n"),
        "{csv}"
    );
    assert!(
        csv.contains("DDDUSDT,-,500.0,only_stored,-,1,-,-,-\n"),
        "{csv}"
    );
    std::fs::write(&f, "AAAUSDT,300.0,base\n").unwrap();
    assert!(
        read_stored(&f).is_err(),
        "300 $ is not a whole number of 500 $ positions"
    );
    std::fs::remove_dir_all(&dir).ok();
}

// ---- TK-1125 R7: the reading of month B (`reading`) ----

#[test]
fn reading_label_order_and_thresholds() {
    use super::reading::{label_of, Label};
    assert_eq!(label_of(4, 8, 8, 8), Label::L0, "L0 comes first");
    assert_eq!(label_of(3, 4, 9, 8), Label::L4, "a <= 4");
    assert_eq!(label_of(0, 5, 2, 8), Label::L2, "a >= 5, b <= 2");
    assert_eq!(label_of(0, 8, 3, 5), Label::L3, "money below the null");
    assert_eq!(label_of(0, 5, 3, 6), Label::L1);
    assert_eq!(
        label_of(3, 8, 8, 8),
        Label::L1,
        "n = 0 at 3 parts is not L0"
    );
}

/// One fills file of two coins with one capital each (`AAAUSDT` 1 000 $, `BBBUSDT` 1 000 $) and a walker run of three cells: `ctrl-live`, `stk`, `off`.
fn reading_run() -> (
    super::io::FillsFile,
    Vec<String>,
    Vec<Vec<f64>>,
    Vec<Vec<f64>>,
) {
    use super::io::{FillRow, FillsFile};
    use std::collections::HashMap;
    let fr = |coin: u32, ie: usize| FillRow {
        coin,
        d: 100.0,
        wend: 200.0,
        src: 1.0,
        rung: 0.0,
        sd: 1.0,
        ie,
        t_in: 1_000,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf: f64::NAN,
        cap: 1000.0,
        t_out0: None,
    };
    let ff = FillsFile {
        meta: HashMap::new(),
        syms: HashMap::from([(1, "AAAUSDT".to_string()), (2, "BBBUSDT".to_string())]),
        rows: vec![fr(1, 5), fr(1, 9), fr(2, 5)],
    };
    let names: Vec<String> = ["ctrl-live", "stk", "off"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    // cell, coin, D, src, ie, kx, t_out, p_out, how, net bps, mfe, mae, cut
    let row = |cell: f64, coin: f64, ie: f64, how: f64, net: f64| {
        vec![
            cell, coin, 100.0, 1.0, ie, 0.0, 5_000.0, 1.0, how, net, 10.0, -20.0, 0.0,
        ]
    };
    let rows = vec![
        row(0.0, 1.0, 5.0, 0.0, -2000.0),
        row(0.0, 1.0, 9.0, 0.0, 1000.0),
        row(0.0, 2.0, 5.0, 0.0, 400.0),
        row(1.0, 1.0, 5.0, 0.0, -2000.0),
        row(1.0, 1.0, 9.0, 19.0, 1000.0),
        row(1.0, 2.0, 5.0, 0.0, 400.0),
        row(2.0, 1.0, 5.0, 0.0, -2000.0),
        row(2.0, 2.0, 5.0, 0.0, 400.0),
    ];
    // cell, coin, dd_mtm_usd, dd_real_usd, float_min, n_marks, n_fills
    let mrow = |cell: f64, coin: f64, dd: f64| vec![cell, coin, dd, 0.0, 0.0, 0.0, 0.0];
    let m = vec![
        mrow(0.0, 1.0, 200.0),
        mrow(0.0, 2.0, 50.0),
        mrow(1.0, 1.0, 180.0),
        mrow(1.0, 2.0, 50.0),
        mrow(2.0, 1.0, 100.0),
        mrow(2.0, 2.0, 50.0),
    ];
    (ff, names, rows, m)
}

fn reading_null(dd_test: f64) -> super::reading::NullRow {
    use std::collections::HashMap;
    let kv = [
        ("fills_base", 3.0),
        ("fills_test", 2.0),
        ("removed", 1.0),
        ("dd_all_base", 18.0),
        ("dd_all_test", dd_test),
        ("null_all_p5", 15.0),
        ("test_below_p5_all", 1.0),
        ("money_ex_base_usd", -30.0),
        ("money_ex_test_usd", -80.0),
        ("null_money_ex_p50", -90.0),
        ("test_money_ge_null_p50", 1.0),
        ("w5_test", 15.0),
        ("null_w5_p5", 20.0),
        ("test_below_p5_w5", 1.0),
    ];
    super::reading::NullRow {
        label: "p".to_string(),
        v: HashMap::from(kv.map(|(k, v)| (k.to_string(), v))),
    }
}

#[test]
fn reading_part_counts_the_hit_the_coin_and_the_rung_stop() {
    use super::reading::{read_part, Names};
    use super::tables::RunSpec;
    let (ff, names, rows, m) = reading_run();
    let spec = RunSpec {
        label: "p".to_string(),
        base: "b".to_string(),
        phase_ms: 0,
        fills: String::new(),
        dir: String::new(),
    };
    let nm = Names {
        ctrl: "ctrl-live",
        base: "stk",
        test: "off",
    };
    let p = read_part(&spec, &ff, &names, &rows, &m, &nm, &reading_null(10.0)).unwrap();
    assert_eq!(p.n, 1, "3 fills of the base cell, 2 of the test cell");
    assert_eq!(p.added, 0);
    assert!(p.a && p.a0 && p.c && p.b_hit && p.b_hit_stk && p.w5_below);
    assert_eq!(p.worst_coin, "AAAUSDT");
    assert!(
        (p.w_ctrl - 20.0).abs() < 1e-9
            && (p.w_stk - 18.0).abs() < 1e-9
            && (p.w_off - 10.0).abs() < 1e-9
    );
    assert_eq!(
        p.rung_on_worst, 1,
        "the second fill of AAAUSDT closed by how 19 in `stk`"
    );
    assert_eq!(p.falls.len(), 1, "only AAAUSDT falls by >= 1 pp");
    assert_eq!(p.clusters.len(), 1);
    let k = p.clusters.first().unwrap();
    assert_eq!((k.coin.as_str(), k.windows, k.removed), ("AAAUSDT", 1, 1));
    let c = super::reading::counts(&[p], &[-90.0]);
    assert_eq!((c.a, c.b, c.c, c.n0, c.rung), (1, 1, 1, 0, 1));
    assert_eq!(c.b_coins, vec!["AAAUSDT".to_string()]);
    assert_eq!((c.b_stk, c.b_stk_coins.len()), (1, 1));
    // a number that the null prints differently stops the reading
    let e = read_part(&spec, &ff, &names, &rows, &m, &nm, &reading_null(11.0));
    assert!(e.is_err(), "dd of the test cell 10 here, 11 in the null");
}

#[test]
fn reading_cell_part_leaves_out_uai_dropped_fills_and_coins_without_capital() {
    use super::io::{FillRow, FillsFile};
    use super::reading::cell_part;
    use std::collections::HashMap;
    let fr = |coin: u32, cap: f64| FillRow {
        coin,
        d: 1.0,
        wend: 2.0,
        src: 1.0,
        rung: 0.0,
        sd: 1.0,
        ie: 0,
        t_in: 0,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf: f64::NAN,
        cap,
        t_out0: None,
    };
    let ff = FillsFile {
        meta: HashMap::new(),
        syms: HashMap::from([
            (1, "AAAUSDT".to_string()),
            (2, "UAIUSDT".to_string()),
            (3, "CCCUSDT".to_string()),
        ]),
        rows: vec![fr(1, 1000.0), fr(2, 500.0), fr(3, 0.0)],
    };
    let names = vec!["x".to_string()];
    let row = |coin: f64, how: f64, net: f64| {
        vec![
            0.0, coin, 1.0, 1.0, 0.0, 0.0, 9.0, 1.0, how, net, 0.0, 0.0, 0.0,
        ]
    };
    let rows = vec![
        row(1.0, 0.0, 100.0),
        row(2.0, 0.0, 200.0),
        row(1.0, -1.0, 999.0),
        row(3.0, 8.0, -100.0),
    ];
    let mrow = |coin: f64, dd: f64| vec![0.0, coin, dd, 0.0, 0.0, 0.0, 0.0];
    let m = vec![mrow(1.0, 100.0), mrow(2.0, 125.0), mrow(3.0, 80.0)];
    let c = cell_part(&ff, &names, &rows, &m, "x").unwrap();
    assert_eq!(c.fills, 3, "the how -1 row is no fill");
    assert!(
        (c.money_all - 500.0 * 200.0 / 1e4).abs() < 1e-9,
        "100 + 200 - 100 bps of 500 $"
    );
    assert!(
        (c.money_ex - 500.0 * 0.0 / 1e4).abs() < 1e-9,
        "UAIUSDT out: 100 - 100 bps"
    );
    assert_eq!(c.dd.len(), 2, "CCCUSDT has no capital");
    let (w, coin) = c.worst();
    assert_eq!(coin, "UAIUSDT");
    assert!((w - 25.0).abs() < 1e-9);
    assert!((c.w5() - 10.0).abs() < 1e-9, "w5 leaves UAIUSDT out");
    assert_eq!(c.coins.get("CCCUSDT").map(|r| r.stopped), Some(1));
}
