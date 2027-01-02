use std::collections::{BTreeMap, HashSet};

use super::*;
use crate::xtape::Tape;

/// A 3 % blow down at 2 000 from 100.00, its extreme 96.50 at 2 010, the 2 % back at 2 020, then trades through our price.
fn tape() -> Tape {
    let mut t = Tape::default();
    let prints: [(i64, f64, bool); 8] = [
        (500, 100.0, true),
        (2_000, 96.9, true),
        (2_010, 96.5, true),
        (2_020, 98.5, false),
        (2_030, 96.4, true),
        (2_032, 96.4, false),
        (2_040, 99.0, false),
        (900_000, 99.0, false),
    ];
    for (ms, px, sold) in prints {
        t.t.push(ms);
        #[allow(clippy::cast_possible_truncation)]
        t.p.push((px * 1e8).round() as i64);
        t.v.push(100_000.0);
        t.bm.push(sold);
    }
    t
}

const D: Door = Door {
    calm: 4,
    crowd: 11,
    prints: 294,
};

#[test]
fn the_door_is_read_from_its_three_numbers() {
    let d = parse_door("5,14,200").unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!((d.calm, d.crowd, d.prints), (5, 14, 200));
    assert!(parse_door("11,4,294").is_err());
    assert!(parse_door("4,11").is_err());
}

#[test]
fn the_scenarios_move_one_thing_each() {
    let all = scenarios(D, &HashSet::new());
    let by = |name: &str| {
        all.iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| unreachable!("no {name}"))
    };
    assert_eq!((by("q0").entry.calm, by("q0").entry.crowd), (4, 4));
    assert_eq!(by("q0").plan.door, D);
    assert_eq!((by("ms3").entry.calm, by("ms3").plan.door.crowd), (3, 10));
    assert_eq!(by("halfwait").entry.crowd, 7);
    assert_eq!(
        by("free").plan.arms.first().map(|a| a.cure),
        Some(Cure::Free)
    );
    assert_eq!(by("skip").crowd, Crowd::Skip);
    // version 4 alone has an exact 11 ms table; the sticks take the model there
    assert!(stored_wait(11, true, true) && !stored_wait(11, false, true));
    assert!(stored_wait(4, false, false) && !stored_wait(7, true, true));
}

#[test]
fn a_halved_order_is_half_of_what_the_ceiling_lets_it_be() {
    assert!((halved(450.0, false) - 150.0).abs() < 1e-9);
    assert!((halved(450.0, true) - 225.0).abs() < 1e-9);
}

#[test]
fn a_still_sticks_send_makes_a_lot_of_c_and_of_sticks_and_none_of_version_4() {
    let tape = tape();
    let mut quiet = [None; 2];
    let b = blows(&tape, 1, tape.t.len(), 3, &mut quiet);
    let Some(&blow) = b.first() else {
        unreachable!("no blow")
    };
    let mut st = stick(&tape, blow, 1_000_000, "AAAUSDT");
    st.still = true;
    let busy = HashSet::new();
    let all = scenarios(D, &busy);
    let job = Money {
        roots: Vec::new(),
        first: 0,
        last: 0,
        stored: &HashMap::new(),
        stops: &HashMap::new(),
        door: D,
        exact: false,
        scenarios: &all,
        control: Plan {
            arms: Vec::new(),
            busy,
            door: D,
        },
        gap: None,
    };
    let mut out = Out::default();
    // only the model's waits: a 4 ms wait is the stored table's
    job.model(&mut st, false, &mut out);
    assert!(!out.lots.contains_key("door-lim-sticks"));
    assert!(!out.lots.contains_key("door-own-c"));
    assert_eq!(out.said.get("send\tc\tcalm"), Some(&1));
    let mut out = Out::default();
    let slow = scenarios(
        Door {
            calm: 5,
            crowd: 11,
            prints: 294,
        },
        &HashSet::new(),
    );
    let job = Money {
        scenarios: &slow,
        ..job
    };
    job.model(&mut st, false, &mut out);
    assert!(out.lots.contains_key("door-lim-sticks"));
    assert!(out.lots.contains_key("door-own-c"));
    assert!(!out.lots.keys().any(|k| k.ends_with("-v4")));
    assert!(out
        .lots
        .get("door-lim-c")
        .is_some_and(|v| v.iter().all(|l| l.stream == Stream::C)));
}

#[test]
fn the_pieces_counts_add_up_for_the_year_and_the_span() {
    let mut by = BTreeMap::new();
    for line in [
        "2026-02-01_2026-02-28\tsend\ts\tcalm\t3",
        "2026-10-01_2026-10-31\tsend\ts\tcalm\t4",
    ] {
        add(&mut by, line).unwrap_or_else(|e| unreachable!("{e}"));
    }
    let key = "send\ts\tcalm".to_owned();
    assert_eq!(by.get(&(key.clone(), "year")), Some(&7));
    assert_eq!(by.get(&(key, "feb-jul")), Some(&3));
}

#[test]
fn a_nearer_price_fills_where_the_strategys_does_not_and_is_paid_in_the_fill() {
    // the blow's extreme is 96.50, our strategy's price 96.54; after the send the price comes back to 96.60 only
    let mut tape = tape();
    for (p, px) in tape
        .p
        .iter_mut()
        .zip([100.0, 96.9, 96.5, 98.5, 96.6, 96.6, 99.0, 99.0_f64])
    {
        #[allow(clippy::cast_possible_truncation)]
        let e8 = (px * 1e8).round() as i64;
        *p = e8;
    }
    let mut quiet = [None; 2];
    let Some(&b) = blows(&tape, 1, tape.t.len(), 3, &mut quiet).first() else {
        unreachable!("no blow")
    };
    let st = stick(&tape, b, 1_000_000, "AAAUSDT");
    let Some(v) = bounce(&tape, b) else {
        unreachable!("no bounce")
    };
    assert!(st.near(v, v.t + 4, 0).is_none());
    assert!(st.near(v, v.t + 4, 10).is_some());
    let Some(e) = st.near(v, v.t + 4, 20) else {
        unreachable!("not filled 20 bps nearer")
    };
    // 96.50 x 1.002 x 1.0005, down to the step: paid 20 bps over the strategy's 96.54
    assert!((e.p_in / 1e8 - 96.74).abs() < 1e-9);
    assert!((e.s - 0.25 * 0.035).abs() < 1e-9);
}
