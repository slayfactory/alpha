//! Hand tapes of the keys `kd` / `kw` (TK-1125, `keep.rs`): the engine with a flat centre, a flat extreme at 100 and unit 0.04, so a buy rung of multiple `m` sits at `100 - 0.04 m` (0.5 -> 99.98, 25 -> 99.0) and a sell rung mirrored above.

use super::engine::{gen, Fill, Ledger, Params};
use super::grid::second_arrays;
use super::keep::{Keep, KeepRow};
use super::macd::MacdCfg;
use super::run::parse_base;
use super::scan::Scan;

const LAT: i64 = 4;
const TICK: f64 = 0.01;
const NS: usize = 12;

struct Fx {
    t: Vec<i64>,
    p: Vec<f64>,
    gy: Vec<f64>,
    gc: Vec<f64>,
    flat: Vec<f64>,
    low: Vec<f64>,
    unit: Vec<f64>,
    act: Vec<bool>,
    nact: Vec<u32>,
    send: Vec<usize>,
    smin: Vec<f64>,
    smax: Vec<f64>,
}

/// `centre` 100.05 for the buy tapes, 99.95 for the sell ones; every second from the second one on is armed.
fn fx(rows: &[(i64, f64)], centre: f64) -> Fx {
    let t: Vec<i64> = rows.iter().map(|r| r.0).collect();
    let p: Vec<f64> = rows.iter().map(|r| r.1).collect();
    let sa = second_arrays(&t, &p, 0, LAT, NS);
    let mut gy = Vec::new();
    let (mut j, mut last) = (0usize, f64::NAN);
    for s in 0..NS {
        while j < t.len() && t[j] < LAT + i64::try_from(s).unwrap() * 1000 {
            last = p[j];
            j += 1;
        }
        gy.push(last);
    }
    Fx {
        t,
        p,
        gy,
        gc: vec![centre; NS],
        flat: vec![0.01; NS],
        low: vec![100.0; NS],
        unit: vec![0.04; NS],
        act: (0..NS).map(|s| s >= 1).collect(),
        nact: (0..NS).map(|s| u32::try_from(s.max(1)).unwrap()).collect(),
        send: sa.send,
        smin: sa.smin,
        smax: sa.smax,
    }
}

fn scan(x: &Fx) -> Scan<'_> {
    Scan {
        t: &x.t,
        p: &x.p,
        w0: 0,
        lat: LAT,
        tick: TICK,
        gy: &x.gy,
        gc: &x.gc,
        gx: &x.gc,
        gs: &x.flat,
        lbase: [&x.low, &x.low],
        lunit: [&x.unit, &x.unit],
        dfloor: 0.0,
        dmaxv: 0.0,
        ihs: 0.0,
        act: &x.act,
        nact: &x.nact,
        send: &x.send,
        smin: &x.smin,
        smax: &x.smax,
        cands: None,
        fill: None,
        flow: None,
    }
}

fn keep(pct: f64) -> Keep {
    Keep {
        dist: pct / 100.0,
        ..Keep::OFF
    }
}

/// The fills (entry time, level) and the refused count of the ladder `lad` under `k`.
fn run(x: &Fx, lad: &[f64], k: Keep) -> (Vec<(i64, f64)>, u64) {
    let sc = scan(x);
    let prm = Params {
        share_min: 0.0,
        r10: &[],
        r60: &[],
        cap_n: 0,
        cap_mode: 0,
        reentry: false,
        lad,
        macd: MacdCfg::OFF,
    };
    let mut led = Ledger::new();
    led.keep = k;
    let mut out: Vec<Fill> = Vec::new();
    gen(&sc, 0, x.t.len(), &prm, &mut led, &mut out);
    (
        out.iter().map(|f| (f.t_in, f.p_in)).collect(),
        led.keep.refused,
    )
}

fn at(fills: &[(i64, f64)], want: &[(i64, f64)]) -> bool {
    fills.len() == want.len()
        && fills
            .iter()
            .zip(want)
            .all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1e-9)
}

#[test]
fn a_slow_approach_does_not_fill_the_limit() {
    let x = fx(
        &[
            (500, 101.5),
            (2_000, 101.2),
            (3_000, 100.8),
            (4_000, 100.4),
            (4_800, 100.1),
            (5_000, 99.9),
            (9_000, 100.0),
        ],
        100.05,
    );
    let (off, r0) = run(&x, &[0.5], Keep::OFF);
    assert!(at(&off, &[(5_000, 99.98)]), "{off:?}");
    assert_eq!(r0, 0);
    let (on, r1) = run(&x, &[0.5], keep(1.0));
    assert!(on.is_empty(), "{on:?}");
    assert_eq!(r1, 1);
}

#[test]
fn a_stroke_inside_the_delay_fills_the_limit() {
    let x = fx(&[(500, 101.5), (4_900, 101.1), (5_000, 99.9)], 100.05);
    let (on, r) = run(&x, &[0.5], keep(1.0));
    assert!(at(&on, &[(5_000, 99.98)]), "{on:?}");
    assert_eq!(r, 0);
}

#[test]
fn the_price_goes_away_and_comes_back_in_a_stroke() {
    // near at first (the limit is out), then far, then a stroke
    let x = fx(&[(500, 100.2), (3_000, 101.5), (5_000, 99.9)], 100.05);
    let (on, r) = run(&x, &[0.5], keep(1.0));
    assert!(at(&on, &[(5_000, 99.98)]), "{on:?}");
    assert_eq!(r, 0);
}

#[test]
fn only_the_deeper_rung_is_far_enough() {
    // 100.5 is 1 % above 99.0 (the deep rung) and not above 99.98 (the shallow one)
    let x = fx(&[(500, 100.5), (3_000, 100.5), (5_000, 98.9)], 100.05);
    let (off, _) = run(&x, &[0.5, 25.0], Keep::OFF);
    assert_eq!(off.len(), 2);
    let (on, r) = run(&x, &[0.5, 25.0], keep(1.0));
    assert!(at(&on, &[(5_000, 99.0)]), "{on:?}");
    assert_eq!(r, 1);
}

#[test]
fn the_sell_side_is_mirrored() {
    // the sell rung at 100.02 is far while the price is at or below 99.0198
    let stroke = fx(&[(500, 98.5), (4_900, 98.9), (5_000, 100.1)], 99.95);
    let (on, _) = run(&stroke, &[0.5], keep(1.0));
    assert!(at(&on, &[(5_000, 100.02)]), "{on:?}");
    let slow = fx(
        &[(500, 98.5), (3_000, 99.5), (4_800, 99.9), (5_000, 100.1)],
        99.95,
    );
    let (off, _) = run(&slow, &[0.5], Keep::OFF);
    assert!(at(&off, &[(5_000, 100.02)]), "{off:?}");
    let (on, r) = run(&slow, &[0.5], keep(1.0));
    assert!(on.is_empty(), "{on:?}");
    assert_eq!(r, 1);
}

#[test]
fn a_limit_crossed_while_pulled_is_not_put_back_into_the_crossed_market() {
    // second 5: near at 5 100, far at 5 250, the crossing at 5 300 finds the limit pulled (the print of 5 100); at 5 460 the condition holds (the print of 5 250) but the market is through the level
    let x = fx(
        &[
            (500, 101.5),
            (3_000, 100.2),
            (5_100, 100.2),
            (5_250, 101.5),
            (5_300, 99.9),
            (5_460, 99.9),
        ],
        100.05,
    );
    let (on, r) = run(&x, &[0.5], keep(1.0));
    assert!(on.is_empty(), "{on:?}");
    assert_eq!(r, 1);
    // once a print is back above the level, the put-back limit is hit again
    let back = fx(
        &[
            (500, 101.5),
            (5_100, 100.2),
            (5_300, 99.9),
            (5_400, 101.5),
            (5_800, 99.9),
        ],
        100.05,
    );
    let (on, _) = run(&back, &[0.5], keep(1.0));
    assert!(at(&on, &[(5_800, 99.98)]), "{on:?}");
}

#[test]
fn kd_zero_is_the_engine_without_the_key() {
    let x = fx(
        &[
            (500, 100.2),
            (3_000, 101.5),
            (4_000, 99.9),
            (6_000, 100.2),
            (7_000, 98.9),
            (9_000, 100.2),
        ],
        100.05,
    );
    let plain = run(&x, &[0.5, 25.0], Keep::OFF);
    let zero = run(
        &x,
        &[0.5, 25.0],
        Keep {
            late_ms: 5_000,
            ..keep(0.0)
        },
    );
    assert!(!plain.0.is_empty());
    assert_eq!(plain, zero);
}

#[test]
fn a_pull_and_a_put_back_are_counted() {
    // far, near from 3 000, far again from 6 000: the limit leaves at 3 200 and returns at 6 200
    let x = fx(
        &[(500, 101.5), (3_000, 100.5), (6_000, 101.5), (9_000, 101.5)],
        100.05,
    );
    let n = x.t.len();
    let k = keep(1.0);
    assert_eq!(k.messages(&scan(&x), 0, 1.0, 0.5, 0, n, n), (1, 1));
    let mut k = Keep {
        refused: 2,
        pulls: 1,
        ..keep(1.0)
    };
    let mut rows = Vec::new();
    KeepRow::take(&mut rows, 0, 86_400_000, &mut k);
    KeepRow::take(&mut rows, 0, 86_400_000, &mut k);
    assert_eq!((rows.len(), k.refused, k.pulls), (1, 0, 0));
    let mut text = String::new();
    KeepRow::write(&mut text, 7, 500, &mut rows, &["AAA".to_string()]);
    assert_eq!(text, "7\t500\t1970-01-02\tAAA\t2\t1\t0\n");
}

#[test]
fn the_keys_parse() {
    let base = "g2:10:p15:a0.33@1";
    let k = |s: &str| parse_base(s).unwrap().extras().keep;
    assert_eq!(k(base), Keep::OFF);
    assert_eq!(k(&format!("{base};kd=1")), keep(1.0));
    assert_eq!(
        k(&format!("{base};kd=0.5;kw=50")),
        Keep {
            late_ms: 50,
            ..keep(0.5)
        }
    );
    assert!(parse_base(&format!("{base};kd=100")).is_err());
    assert!(parse_base(&format!("{base};kw=0")).is_err());
}
