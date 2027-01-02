use std::collections::{HashMap, HashSet};

use super::super::super::{blows, bounce, edge, Door, Out};
use super::super::{scenarios, stick, Money, Plan};
use super::*;

/// A 3 % blow down at 2 000 from 100.00, its extreme 96.50 at 2 010, 2 % back at 2 020; then `rest`.
fn tape(rest: &[(i64, f64, bool)]) -> Tape {
    let mut t = Tape::default();
    let head = [
        (500, 100.0, true),
        (2_000, 96.9, true),
        (2_010, 96.5, true),
        (2_020, 98.5, false),
    ];
    for &(ms, px, sold) in head.iter().chain(rest) {
        t.t.push(ms);
        #[allow(clippy::cast_possible_truncation)]
        t.p.push((px * 1e8).round() as i64);
        t.v.push(100_000.0);
        t.bm.push(sold);
    }
    t
}

const STEP: i64 = 1_000_000;

fn blow(t: &Tape) -> Blow {
    let mut quiet = [None; 2];
    let found = blows(t, 1, t.t.len(), 3, &mut quiet);
    let Some(&b) = found.first() else {
        unreachable!("no blow")
    };
    b
}

fn send(t: i64, ext: f64, ext_ms: i64) -> Option<Send> {
    #[allow(clippy::cast_possible_truncation)]
    let ext = (ext * 1e8).round() as i64;
    Some(Send { t, ext, ext_ms })
}

#[test]
fn todays_cell_is_the_strategys_price_and_send() {
    for x in [9_650_000_000.0, 12_345_678.0, 99_999_999_999.0] {
        for sd in [1, -1] {
            assert!((limit_at(x, STEP, sd, 5) - edge(x, STEP, sd)).abs() < 1e-9);
        }
    }
    let t = tape(&[(900_000, 99.0, false)]);
    let old = bounce(&t, blow(&t)).map(|v| Send {
        t: v.t,
        ext: v.ext,
        ext_ms: v.ext_ms,
    });
    assert_eq!(Sends::new(&t, blow(&t), 200).next(i64::MIN), old);
    assert_eq!(old, send(2_020, 96.5, 2_010));
}

#[test]
fn a_smaller_way_back_sends_earlier_and_a_new_extreme_starts_it_again() {
    // 1 % back from 96.50 is 97.47: the print at 2 014 has it, the 2 % has not come yet
    let mut t = tape(&[]);
    t.t.insert(3, 2_014);
    t.p.insert(3, 9_760_000_000);
    t.v.insert(3, 100_000.0);
    t.bm.insert(3, false);
    let b = blow(&t);
    assert_eq!(
        Sends::new(&t, b, 100).next(i64::MIN),
        send(2_014, 96.5, 2_010)
    );
    assert_eq!(
        Sends::new(&t, b, 200).next(i64::MIN),
        send(2_020, 96.5, 2_010)
    );
}

#[test]
fn after_a_refusal_it_goes_at_once_where_a_ms_has_ended_back_and_else_waits_for_one() {
    // a new low after the send, and 2 % back again before the refusal is heard at 2 027
    let t = tape(&[
        (2_022, 96.4, true),
        (2_023, 99.0, false),
        (2_060, 99.0, false),
    ]);
    let mut s = Sends::new(&t, blow(&t), 200);
    assert_eq!(s.next(i64::MIN), send(2_020, 96.5, 2_010));
    assert_eq!(s.next(2_027), send(2_027, 96.4, 2_022));
    // the same low with no way back yet: the next ms that ends 2 % back
    let t = tape(&[(2_022, 96.4, true), (2_040, 99.0, false)]);
    let mut s = Sends::new(&t, blow(&t), 200);
    assert_eq!(s.next(i64::MIN), send(2_020, 96.5, 2_010));
    assert_eq!(s.next(2_027), send(2_040, 96.4, 2_022));
    assert_eq!(s.next(2_047), send(2_047, 96.4, 2_022));
}

#[test]
fn a_refused_order_is_sent_again_and_fills_a_lot_a_grid() {
    let t = tape(&[
        (2_022, 96.4, true),
        (2_040, 99.0, false),
        (2_050, 96.3, true),
        (900_000, 99.0, false),
    ]);
    let mut st = stick(&t, blow(&t), STEP, "AAAUSDT");
    let busy = HashSet::new();
    let door = Door {
        calm: 4,
        crowd: 11,
        prints: 294,
    };
    let mut all = scenarios(door, &busy);
    all.retain(|s| s.name == "e200d5");
    let job = Money {
        roots: Vec::new(),
        first: 0,
        last: 0,
        stored: &HashMap::new(),
        stops: &HashMap::new(),
        door,
        exact: false,
        scenarios: &all,
        control: Plan {
            arms: Vec::new(),
            busy,
            door,
        },
        gap: None,
    };
    let mut out = Out::default();
    job.cells(&mut st, &mut out);
    let count = |what: &str| {
        out.said
            .get(&format!("cell\te200d5\tlong\t1970-01\t{what}"))
            .copied()
    };
    assert_eq!(
        (count("sent"), count("refused"), count("filled")),
        (Some(2), Some(1), Some(1))
    );
    let lots = out.lots.get("e200d5-lim-all").map_or(0, Vec::len);
    assert_eq!(lots, GRIDS.len());
    assert_eq!(out.lots.get("e200d5-lim-long").map_or(0, Vec::len), lots);
    let fill = out.lots.get("e200d5-lim-all").and_then(|l| l.first());
    assert_eq!(
        fill.map(|l| (l.send, l.arrive, l.fill)),
        Some((2_040, 2_044, 2_050))
    );
}
