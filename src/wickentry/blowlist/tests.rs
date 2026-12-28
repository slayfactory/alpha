//! The list of blows against the engine's own, the windows, the gate's comparison and the selector switched off (`topn=0`).

use super::super::blow::{blow_fills, BlowCfg, BlowCtx, BlowOrder};
use super::super::blowgate::{busy_minutes, compare, Key, Lot};
use super::super::grid::Selector;
use super::super::io::{parse_ticks, tick_on};
use super::super::run::parse_base;
use super::*;
use std::collections::BTreeMap;

const DAY: i64 = DAY_MS;

/// (rows, moved) of a tape given as one day.
fn scan(tape: &[(i64, f64)]) -> (Vec<Row>, Vec<i64>) {
    let (t, p): (Vec<i64>, Vec<f64>) = tape.iter().copied().unzip();
    let (mut rows, mut moved) = (Vec::new(), Vec::new());
    Detector::default().day(&t, &p, DAY, 0, &mut rows, &mut moved);
    (rows, moved)
}

/// A fall, a second print of it, a rise a minute and more later, a fall again inside the quiet minute of the first buy blow and one past it.
const TAPE: [(i64, f64); 11] = [
    (0, 100.0),
    (10_000, 100.0),
    (10_100, 96.0),
    (10_200, 96.0),
    // back up in steps: from 96 at once it would be a blow of the other side
    (20_000, 98.0),
    (29_800, 100.0),
    (30_100, 96.0),
    (80_000, 96.0),
    (80_100, 100.0),
    (90_000, 100.0),
    (90_100, 96.0),
];

#[test]
fn the_list_has_the_blows_of_the_engine() {
    let (rows, moved) = scan(&TAPE);
    assert!(rows.iter().all(|r| r.win_ms == 250));
    let (t, p): (Vec<i64>, Vec<f64>) = TAPE.iter().copied().unzip();
    let mut cfg = BlowCfg::OFF;
    (cfg.x, cfg.win_ms) = (MOVE_X, 250);
    let ctx = BlowCtx {
        armed: &|_| true,
        accept: &|_, _, _| true,
        wave: &|_, _| i64::MAX,
        bars: (0, 1_000),
        slip: 0.0,
        marks: &[],
        crossed: &|_, _, _| false,
    };
    let mut log: Vec<BlowOrder> = Vec::new();
    let mut out = [Vec::new(), Vec::new()];
    blow_fills(
        &t,
        &p,
        0.01,
        0,
        t.len(),
        &cfg,
        &ctx,
        &mut [None; 2],
        &mut out,
        &mut log,
    );
    let mut engine: Vec<(i64, i8)> = log
        .iter()
        .map(|o| (o.t_blow, if o.sd > 0.0 { 1 } else { -1 }))
        .collect();
    engine.sort_unstable();
    let mut list: Vec<(i64, i8)> = rows.iter().map(|r| (r.t, r.sd)).collect();
    list.sort_unstable();
    assert_eq!(list, engine);
    assert_eq!(list, vec![(10_100, 1), (80_100, -1), (90_100, 1)]);
    // every print that moved is kept for the windows, the quiet time not asked
    assert_eq!(moved, vec![10_100, 10_200, 30_100, 80_100, 90_100]);
}

#[test]
fn the_shortest_window_that_has_the_move_is_written() {
    let (rows, _) = scan(&[
        (0, 100.0),
        (20_000, 100.0),
        (20_300, 99.0),
        (20_600, 98.5),
        (20_900, 97.0),
    ]);
    assert_eq!(rows.len(), 1);
    let r = rows[0];
    assert_eq!(
        (r.t, r.win_ms, r.ref_p, r.price),
        (20_900, 1_000, 100.0, 97.0)
    );
    assert!((r.move_pct + 3.0).abs() < 1e-9);
}

#[test]
fn a_reference_crosses_midnight_but_not_a_missing_day() {
    let first = ([DAY - 10_000, DAY - 1_000], [100.0, 100.0]);
    let second = ([DAY + 50], [96.0]);
    for gap in [false, true] {
        let mut det = Detector::default();
        let (mut rows, mut moved) = (Vec::new(), Vec::new());
        det.day(&first.0, &first.1, DAY, 0, &mut rows, &mut moved);
        if gap {
            det.gap();
        }
        det.day(&second.0, &second.1, 2 * DAY, 0, &mut rows, &mut moved);
        assert_eq!(rows.len(), usize::from(!gap), "gap {gap}");
    }
}

#[test]
fn windows_merge_when_they_touch_and_stay_apart_otherwise() {
    let all = |_: i64| true;
    let tail = 660_000;
    // the second opens at the very end of the first, the third far away
    let w = windows(&[100_000, 410_000, 2_000_000], (0, DAY), tail, 1, &all);
    assert_eq!(w, vec![(90_000, 710_000), (1_990_000, 2_300_000)]);
    let w = windows(&[100_000, 410_001], (0, DAY), tail, 1, &all);
    assert_eq!(w, vec![(90_000, 400_000), (400_001, 710_001)]);
}

#[test]
fn a_window_stays_inside_its_block_and_the_days_the_run_reads() {
    let tail = 660_000;
    let all = |_: i64| true;
    // the block is [0, DAY): the blow of its last second ends there, the one of the next block is not its own
    let w = windows(&[5_000, DAY - 1_000, DAY + 5], (0, DAY), tail, 1, &all);
    assert_eq!(w, vec![(0, 305_000), (DAY - 11_000, DAY - 1)]);
    // the run reads no day after the first: the tail must fit, a blow too late for it is left out
    let w = windows(&[DAY - 800_000, DAY - 1_000], (0, DAY), tail, 0, &all);
    assert_eq!(w, vec![(DAY - 810_000, DAY - tail)]);
    // the same when the next day has no file
    let w = windows(&[DAY - 800_000], (0, DAY), tail, 9, &|d| d == 0);
    assert_eq!(w, vec![(DAY - 810_000, DAY - tail)]);
}

#[test]
fn the_gate_sorts_each_lot_into_one_class() {
    let lot = |p: &str, t_blow: i64| Lot {
        p_in: p.to_string(),
        t_out: "9".to_string(),
        p_out: "1".to_string(),
        t_blow,
        big: false,
    };
    let key = |t: i64| -> Key { (1, 1, 100, t) };
    let old: BTreeMap<Key, Lot> = [
        (key(1), lot("1", 1)),
        (key(2), lot("1", 2)),
        (key(3), lot("1", 3)),
    ]
    .into();
    let new: BTreeMap<Key, Lot> = [
        (key(1), lot("1", 1)),
        (key(2), lot("2", 2)),
        (key(4), lot("1", 4)),
        (key(5), lot("1", 5)),
        (key(6), lot("1", 6)),
    ]
    .into();
    let c = compare(&old, &new, &|_, t| match t {
        4 => (true, true),
        5 => (true, false),
        _ => (false, false),
    });
    assert_eq!((c.old, c.new, c.matched), (3, 5, 1));
    assert_eq!(c.differ, vec![key(2)]);
    assert_eq!(c.only_old, vec![key(3)]);
    assert_eq!(c.only_new_in, vec![key(4)]);
    assert_eq!(c.unarmed, vec![key(5)]);
    assert_eq!(c.outside, vec![key(6)]);
}

#[test]
fn topn_zero_switches_the_coin_selector_off() {
    let base = "r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1";
    assert_eq!(
        parse_base(&format!("{base};topn=0")).unwrap().extras().topn,
        0
    );
    assert!(parse_base(&format!("{base};topn=-1")).is_err());
    // no wick, no rank row: armed only when neither is asked for
    let off = Selector {
        n: 0,
        k: 0,
        w_ms: 2_880 * 60_000,
    };
    assert!(off.armed_at(1_000_000, &[], &[], 0));
    let ranked = Selector { n: 25, ..off };
    assert!(!ranked.armed_at(1_000_000, &[], &[], 0));
}

/// One step a coin and day: the exchange changes it inside a block.
#[test]
fn a_window_takes_the_step_of_the_day_it_starts_on() {
    let all = parse_ticks("AUSDT\t2\t0.00001\nAUSDT\t3\t0.0000001\n").unwrap();
    let steps = all.get("AUSDT");
    assert_eq!(tick_on(steps, 3 * DAY - 1), Some(0.000_01));
    assert_eq!(tick_on(steps, 3 * DAY), Some(0.000_000_1));
    assert_eq!(tick_on(steps, 4 * DAY), None);
    assert_eq!(tick_on(None, 3 * DAY), None);
    assert!(parse_ticks("AUSDT\t2\n").is_err());
    assert!(parse_ticks("AUSDT\t2\t0\n").is_err());
}

/// Prints off the grid (a settlement, a few per cent of a day) do not make the step finer; more than one in five does, and a true finer step is not read as twice itself.
#[test]
fn a_few_prints_off_the_grid_leave_the_days_step() {
    let mut p: Vec<i64> = (0..300).map(|i| 1_000_000 + 1_000 * (i % 7)).collect();
    assert_eq!(grid_step(&p), 1_000);
    p.extend([957_170; 30]);
    assert_eq!(grid_step(&p), 1_000);
    p.extend([957_170; 70]);
    assert_eq!(grid_step(&p), 10);
    let fine: Vec<i64> = (0..300).map(|i| 1_000_000 + 100 * i).collect();
    assert_eq!(grid_step(&fine), 100);
    assert_eq!(grid_step(&[1_000_000, 1_000_200, 1_000_400]), 200);
    assert_eq!(grid_step(&[]), 0);
}

#[test]
fn the_busiest_minutes_are_those_of_the_busiest_day_by_coins() {
    let key = |coin: u32, t: i64| -> Key { (coin, 1, 100, t) };
    let day = 3 * DAY;
    let keys = [
        key(1, 100),
        key(1, day + 61_000),
        key(1, day + 62_000),
        key(2, day + 125_000),
        key(3, day + 130_000),
    ];
    assert_eq!(busy_minutes(&keys), (3, vec![(2, 2, 2), (1, 1, 2)]));
}

/// Across midnight the reference of a print is the last one at or before the widest window back, however far that is: the detector keeps it.
#[test]
fn the_last_print_before_the_widest_look_back_at_midnight_is_kept() {
    let mut d = Detector::default();
    let (mut rows, mut moved) = (Vec::new(), Vec::new());
    let (t, p) = ([DAY - 20_000, DAY - 10_000], [100.0, 100.0]);
    d.day(&t, &p, DAY, 0, &mut rows, &mut moved);
    assert!(rows.is_empty());
    d.day(&[DAY + 50], &[96.0], 2 * DAY, 0, &mut rows, &mut moved);
    let got: Vec<(i64, i8, f64)> = rows.iter().map(|r| (r.t, r.sd, r.ref_p)).collect();
    assert_eq!(got, vec![(DAY + 50, 1, 100.0)]);
}
