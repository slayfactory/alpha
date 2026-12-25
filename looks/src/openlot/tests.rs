//! A long at 100 with the stop at 95, over a small tape and its rows.

use super::rules::{decide, Cell, Ctx, Send, Signal};
use super::signal::Rows;
use crate::clock::exit::Prints;
use crate::markevent::rows::Mark;

const T_IN: i64 = 10_500;

fn rows(marks: &[(i64, f64)]) -> Rows {
    let v: Vec<Mark> = marks
        .iter()
        .map(|&(t, mark)| Mark {
            t,
            mark,
            index: mark,
        })
        .collect();
    Rows::new(&v)
}

fn run(
    cell: Cell,
    signal: Signal,
    marks: &[(i64, f64)],
    prints: &[(i64, f64)],
    live: i64,
    turn: Option<i64>,
    stopped: bool,
) -> Option<Send> {
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
    let bm = vec![false; prints.len()];
    let rows = rows(marks);
    let ctx = Ctx {
        tape: Prints {
            t: &t,
            p: &p,
            bm: &bm,
        },
        rows: &rows,
        signal,
        sd: 1.0,
        t_in: T_IN,
        p_in: 100.0,
        stop: 95.0,
        armed: T_IN,
        ie: t.partition_point(|&v| v < T_IN),
    };
    decide(cell, &ctx, live, turn, stopped)
}

#[test]
fn a_row_against_us_leaves_at_its_stamp_and_95_ms_only_if_known_after_the_fill() {
    // the row at 10 000 is known at 10 095, before the fill: it moves nothing, the row at 11 000 does
    let marks = [
        (9_000, 100.0),
        (10_000, 98.0),
        (11_000, 96.0),
        (12_000, 96.0),
    ];
    let prints = [(10_500, 100.0), (20_000, 100.0)];
    let s = run(Cell::L1, Signal::Mark, &marks, &prints, 30_000, None, false).unwrap();
    assert_eq!((s.at, s.row), (11_095, 11_000));
    // live's order leaves first or in the same ms: nothing changes
    assert!(run(Cell::L1, Signal::Mark, &marks, &prints, 11_095, None, false).is_none());
    // the futures made nothing: the control is silent
    assert!(run(
        Cell::L1,
        Signal::Futures,
        &marks,
        &prints,
        30_000,
        None,
        false
    )
    .is_none());
    // a row stamped in the fill's second but known after the fill counts
    let near = [(9_490, 100.0), (10_490, 98.0)];
    let s = run(Cell::L2, Signal::Mark, &near, &prints, 30_000, None, false).unwrap();
    assert_eq!(s.at, 10_585);
}

#[test]
fn in_plus_asks_for_the_price_above_the_entry() {
    let marks = [(10_000, 100.0), (11_000, 99.0), (12_000, 98.0)];
    let minus = [(10_500, 100.0), (11_000, 99.0), (12_000, 99.0)];
    assert!(run(Cell::E2, Signal::Mark, &marks, &minus, 30_000, None, false).is_none());
    let plus = [(10_500, 100.0), (11_000, 99.0), (12_000, 101.0)];
    let s = run(Cell::E2, Signal::Mark, &marks, &plus, 30_000, None, false).unwrap();
    assert_eq!(s.at, 12_095);
}

#[test]
fn the_colour_waits_while_the_rows_push_our_way() {
    let marks = [
        (10_000, 100.0),
        (11_000, 101.0),
        (12_000, 102.0),
        (13_000, 102.0),
    ];
    let prints = [(10_500, 100.0), (20_000, 100.0)];
    let s = run(
        Cell::E1,
        Signal::Mark,
        &marks,
        &prints,
        11_500,
        Some(11_500),
        false,
    )
    .unwrap();
    assert_eq!((s.at, s.how), (13_095, 30));
    // the last known row did not push: the colour stands
    assert!(run(
        Cell::E1,
        Signal::Mark,
        &marks,
        &prints,
        13_500,
        Some(13_500),
        false
    )
    .is_none());
    // the stop stands while we wait
    let fall = [(10_500, 100.0), (11_600, 94.0), (20_000, 94.0)];
    let s = run(
        Cell::E1,
        Signal::Mark,
        &marks,
        &fall,
        11_500,
        Some(11_500),
        false,
    )
    .unwrap();
    assert_eq!((s.at, s.how), (11_600, 4));
}

#[test]
fn the_stop_waits_for_a_row_against_and_the_hard_one_does_not() {
    let quiet = [
        (9_000, 100.0),
        (10_000, 100.0),
        (11_000, 100.0),
        (12_000, 99.0),
    ];
    let prints = [(10_500, 100.0), (11_200, 94.0), (13_000, 94.0)];
    let s = run(
        Cell::L4,
        Signal::Mark,
        &quiet,
        &prints,
        11_200,
        Some(20_000),
        true,
    )
    .unwrap();
    assert_eq!((s.at, s.how, s.row), (12_095, 4, 12_000));
    // two stops from the entry: out without a row
    let deep = [
        (10_500, 100.0),
        (11_200, 94.0),
        (11_300, 90.0),
        (13_000, 90.0),
    ];
    let s = run(
        Cell::L4,
        Signal::Mark,
        &quiet,
        &deep,
        11_200,
        Some(20_000),
        true,
    )
    .unwrap();
    assert_eq!((s.at, s.how), (11_300, 4));
    // the price is back above the old stop when the row comes: it stays for the colour
    let back = [
        (10_500, 100.0),
        (11_200, 94.0),
        (11_400, 99.0),
        (13_000, 99.0),
    ];
    let s = run(
        Cell::L4,
        Signal::Mark,
        &quiet,
        &back,
        11_200,
        Some(20_000),
        true,
    )
    .unwrap();
    assert_eq!((s.at, s.how), (20_000, 30));
}
