use super::inputs::{blows, open_stamp, sends};
use super::measure::{after, empty_seconds, known, way_s, SEND};
use super::stats::{shares, Item};
use crate::markevent::fade::day::Day;
use crate::markevent::{DAY_MS, FIRST_DAY};

const S: i64 = FIRST_DAY * DAY_MS + 100_000;

fn day(prints: &[(i64, f64)]) -> Day {
    Day {
        t: prints.iter().map(|x| S + x.0).collect(),
        p: prints.iter().map(|x| x.1).collect(),
        sell: vec![false; prints.len()],
        usd: vec![1.0; prints.len()],
    }
}

#[test]
fn s_is_taken_between_its_borders() {
    let d = day(&[(-1_250, 100.0), (200, 101.0), (201, 150.0)]);
    let x = way_s(&d, S, 1.0, 1_250).unwrap();
    assert!(
        (x - 1.0).abs() < 1e-9,
        "the print at + 201 is not known: {x}"
    );
    assert!((way_s(&d, S, -1.0, 1_250).unwrap() + 1.0).abs() < 1e-9);
    // nothing printed in (- 1 250; + 200]: the row is left out
    let dead = day(&[(-1_250, 100.0), (201, 101.0)]);
    assert!(way_s(&dead, S, 1.0, 1_250).is_none());
}

#[test]
fn a_print_after_the_send_does_not_enter_s_or_the_known_furthest() {
    let d = day(&[(-2_000, 100.0), (100, 101.0), (300, 120.0)]);
    assert!((way_s(&d, S, 1.0, 1_250).unwrap() - 1.0).abs() < 1e-9);
    assert!((known(&d, S, 1.0).unwrap().0 - 101.0).abs() < 1e-9);
}

#[test]
fn ended_counts_only_prints_after_the_send() {
    let between = day(&[(100, 101.0), (SEND, 105.0)]);
    let a = after(&between, S, 1.0, 101.0, 0.5);
    assert_eq!(a.passed, [false; 3]);
    let later = day(&[(100, 101.0), (SEND + 1, 101.2)]);
    let a = after(&later, S, 1.0, 101.0, 0.5);
    assert!(a.passed[0] && a.passed[1] && !a.by_push && !a.by_half);
    let far = day(&[(100, 101.0), (20_000, 103.0), (60_001, 130.0)]);
    let a = after(&far, S, 1.0, 101.0, 0.5);
    assert!(a.passed[0] && !a.passed[1] && a.passed[2] && a.by_push && a.by_half);
    assert!((a.beyond - 2.0 / 101.0 * 100.0).abs() < 1e-9 && (a.secs - 20.0).abs() < 1e-9);
    // a print equal to the furthest does not pass it
    let equal = day(&[(100, 101.0), (500, 101.0)]);
    assert_eq!(after(&equal, S, 1.0, 101.0, 0.0).passed, [false; 3]);
    assert_eq!(empty_seconds(&equal, S), 59);
}

#[test]
fn a_closed_day_is_refused() {
    // 1 October opens, the fourth block (10 - 12 October) is closed
    assert!(open_stamp(FIRST_DAY * DAY_MS));
    assert!(!open_stamp((FIRST_DAY + 9) * DAY_MS));
    let line = |coin: &str, t: i64| {
        [coin, "1", &t.to_string(), &t.to_string(), "10", "9"]
            .map(str::to_string)
            .to_vec()
    };
    let shut = (FIRST_DAY + 9) * DAY_MS;
    let (open, left) = blows(&[line("A", S), line("A", S), line("B", shut)]).unwrap();
    assert_eq!((open.len(), left), (1, 1));
    assert!(open[0].way < 0.0);
    let lot = |phase: &str, t: i64| {
        [phase, "A", "1", &t.to_string()]
            .map(str::to_string)
            .to_vec()
    };
    let (open, left) = sends(&[lot("0", S), lot("250", S + 1), lot("0", shut)]).unwrap();
    assert_eq!((open.len(), left), (1, 1));
}

#[test]
fn the_groups_are_compared_inside_their_cells_weighted_by_the_turned() {
    let item = |y: f64, turned: bool, cell: usize| Item {
        y,
        turned,
        cell,
        x: 0.0,
        coin_day: (1, 1),
        block: 0,
    };
    let items = [
        item(1.0, true, 0),
        item(0.0, false, 0),
        item(1.0, true, 1),
        item(1.0, true, 1),
        item(1.0, true, 1),
        item(1.0, false, 1),
        // a cell without the other group is left out
        item(0.0, true, 2),
    ];
    let s = shares(&items);
    assert!((s.turned - 1.0).abs() < 1e-9);
    assert!((s.others - 0.75).abs() < 1e-9);
    assert!((s.diff - 0.25).abs() < 1e-9);
}
