//! TK-1125 `ma`: the mark row that stands at a send (`markgate.rs`).

use super::blow::{blow_fills, BlowCfg, BlowCtx, BlowFill, BlowOrder, Gone};
use super::markgate::{calm_known, rows_of, standing, tape_standing, Gate, Row};
use super::run::parse_extras;

const E8: i64 = 100_000_000;
const TICK: f64 = 0.01;

fn row(t: i64, moved: f64) -> Row {
    Row { t, moved }
}

/// A blow of 5 % at 1 000 ms, a bounce at 1 100, a print through the extreme at 2 000.
const TAPE: [(i64, f64); 5] = [
    (0, 100.0),
    (1_000, 95.0),
    (1_100, 97.0),
    (1_200, 96.5),
    (2_000, 94.9),
];

fn run(prints: &[(i64, f64)], gate: Gate, marks: &[Row]) -> (Vec<BlowFill>, Vec<BlowOrder>) {
    let cfg = BlowCfg {
        x: 0.04,
        bounce: 0.02,
        bx: 2,
        flight_ms: 4,
        life_ms: 5_000,
        gate,
        ..BlowCfg::OFF
    };
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let ctx = BlowCtx {
        armed: &|_| true,
        accept: &|_, _, _| true,
        wave: &|_, _| i64::MAX,
        bars: (0, 250),
        slip: 0.0,
        marks,
        crossed: &|_, _, _| false,
    };
    let (mut out, mut log) = ([Vec::new(), Vec::new()], Vec::new());
    let n = t.len();
    blow_fills(
        &t,
        &p,
        TICK,
        0,
        n,
        &cfg,
        &ctx,
        &mut [None; 2],
        &mut out,
        &mut log,
    );
    let [buys, _] = out;
    log.retain(|o| o.sd > 0.0);
    (buys, log)
}

#[test]
fn a_row_is_known_250_ms_after_its_stamp_and_stands_60_s() {
    let rows = [row(1_000, -1.5)];
    assert_eq!(standing(&rows, 1_249, 1.0), None);
    assert_eq!(standing(&rows, 1_250, 1.0), Some(0));
    assert_eq!(standing(&rows, 61_000, 1.0), Some(0));
    assert_eq!(standing(&rows, 61_001, 1.0), None);
}

#[test]
fn a_row_the_other_way_under_one_percent_or_a_reset_does_not_stand() {
    let at = 5_000;
    assert_eq!(standing(&[row(1_000, 1.5)], at, 1.0), None);
    assert_eq!(standing(&[row(1_000, 1.5)], at, -1.0), Some(0));
    assert_eq!(standing(&[row(1_000, -0.99)], at, 1.0), None);
    assert_eq!(standing(&[row(1_000, -1.0)], at, 1.0), Some(0));
    assert_eq!(standing(&[row(1_000, f64::NAN)], at, 1.0), None);
    // the last big one, a calm one behind it
    let rows = [row(1_000, -1.5), row(2_000, -2.0), row(3_000, 0.0)];
    assert_eq!(standing(&rows, at, 1.0), Some(1));
}

#[test]
fn the_calm_row_is_the_first_under_0_3_that_way_after_the_big_one() {
    let rows = [
        row(1_000, -1.5),
        row(2_000, -0.3),
        row(3_000, f64::NAN),
        row(4_000, 0.8),
    ];
    assert_eq!(calm_known(&rows, 0, 1.0), 4_250);
    assert_eq!(calm_known(&rows[..3], 0, 1.0), i64::MAX);
}

#[test]
fn stored_records_move_from_the_row_before_and_reset_on_a_gap_or_far_from_the_index() {
    let r = rows_of(vec![
        (2_000, 99 * E8, 99 * E8),
        (1_000, 100 * E8, 100 * E8),
        (4_000, 98 * E8, 98 * E8),
        (5_000, 98 * E8, 70 * E8),
        // the cap of 3 % is no reset however far the index is
        (6_000, 9_506_000_000, 70 * E8),
    ]);
    assert!(r[0].moved.is_nan());
    assert!((r[1].moved + 1.0).abs() < 1e-9);
    assert!(r[2].moved.is_nan() && r[3].moved.is_nan());
    assert!((r[4].moved + 3.0).abs() < 1e-9);
}

#[test]
fn no_rows_and_no_gate_give_the_stored_orders_byte_for_byte() {
    let live = format!("{:?}", run(&TAPE, Gate::Off, &[]));
    assert!(run(&TAPE, Gate::Off, &[]).1[0].why == Gone::Filled);
    assert_eq!(live, format!("{:?}", run(&TAPE, Gate::Skip, &[])));
    assert_eq!(live, format!("{:?}", run(&TAPE, Gate::Wait, &[])));
    // a big row the other way, one not yet known at the send, one over 60 s old
    for r in [row(500, 2.0), row(851, -2.0), row(-58_901, -2.0)] {
        assert_eq!(live, format!("{:?}", run(&TAPE, Gate::Skip, &[r])));
    }
    assert_eq!(
        live,
        format!("{:?}", run(&TAPE, Gate::Off, &[row(500, -2.0)]))
    );
}

#[test]
fn skip_sends_no_order_and_wait_sends_at_the_calm_row() {
    let big = [row(850, -2.0)];
    let (fills, log) = run(&TAPE, Gate::Skip, &big);
    assert!(fills.is_empty());
    assert_eq!((log[0].why, log[0].t_order), (Gone::NotSent, 0));
    // no calm row: nothing is sent
    let (fills, log) = run(&TAPE, Gate::Wait, &big);
    assert!(fills.is_empty() && log[0].why == Gone::NotSent);
    // the calm row is known at 1 400: the order leaves then, at the extreme that stands, and the print at 2 000 fills it
    let calm = [row(850, -2.0), row(1_150, -0.1)];
    let (fills, log) = run(&TAPE, Gate::Wait, &calm);
    assert_eq!(fills.len(), 1);
    assert_eq!((log[0].t_bounce, log[0].t_order), (1_400, 1_404));
    assert!((log[0].price - 95.0).abs() < 1e-9);
    // already calm at the send: sent as live
    let past = [row(100, -2.0), row(600, 0.0)];
    let (_, log) = run(&TAPE, Gate::Wait, &past);
    assert_eq!(log[0].t_bounce, 1_100);
    // a calm row after the life of the blow: no order
    let late = [row(850, -2.0), row(7_000, 0.0)];
    let mut tape = TAPE.to_vec();
    tape.push((8_000, 90.0));
    let (fills, log) = run(&tape, Gate::Wait, &late);
    assert!(fills.is_empty() && log[0].why == Gone::NotSent);
}

#[test]
fn the_control_reads_the_tape_by_whole_seconds() {
    let t = [0, 500, 1_500, 2_500];
    let p = [100.0, 100.0, 98.0, 98.0];
    // the second 2 000 closed 2 % under the second 1 000; it is known at 2 250
    assert!(!tape_standing(&t, &p, 2_249, 1.0));
    assert!(tape_standing(&t, &p, 2_250, 1.0));
    assert!(!tape_standing(&t, &p, 2_250, -1.0));
    assert!(tape_standing(&t, &p, 62_000, 1.0));
    assert!(!tape_standing(&t, &p, 62_251, 1.0));
    let (fills, _) = run(&TAPE, Gate::Tape, &[]);
    assert_eq!(fills.len(), 1);
}

#[test]
fn the_key_ma_names_three_forms_and_needs_the_order_of_bx() {
    let gate = |s: &str| parse_extras(s).map(|e| e.blow.gate);
    for (v, g) in [("a", Gate::Skip), ("b", Gate::Wait), ("c", Gate::Tape)] {
        assert_eq!(gate(&format!("be=5;bb=2;bx=2;ma={v}")).unwrap(), g);
    }
    assert!(gate("be=5;bb=2;bx=2;ma=d").is_err());
    assert!(gate("be=5;bb=2;ma=a").is_err());
}
