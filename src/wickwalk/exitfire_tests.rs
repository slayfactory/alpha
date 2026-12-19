//! Tests of `exitfire.rs` (TK-1125 exit depth stop, the descriptive fire count): the first print at each depth, the order check first, no print after the fill counts, no look-ahead, at the close against after the
//! close, the count and the readable choices.

use super::exitfire::{adverse_pct, count, readable, scan, Fire, FireRow, Scan};

/// A long of average entry 100, tick 0.01: the floor is 100.03 (two maker fees 2.8 bps, rounded up), the order fills at a print of 100.04 or more; the live centre sits at 100.
const AVG: f64 = 100.0;
const TICK: f64 = 0.01;
const FLOOR: f64 = 100.03;

fn grid() -> Vec<f64> {
    vec![100.0; 200]
}

fn run(t: &[i64], p: &[f64], depths: &[f64]) -> Option<Scan> {
    scan(1.0, AVG, TICK, FLOOR, t, p, &grid(), 0, depths)
}

#[test]
fn adverse_is_below_for_a_long_and_above_for_a_short() {
    assert!((adverse_pct(1.0, 100.0, 97.0) - 3.0).abs() < 1e-12);
    assert!((adverse_pct(-1.0, 100.0, 103.0) - 3.0).abs() < 1e-12);
    assert!(adverse_pct(1.0, 100.0, 101.0) < 0.0);
}

#[test]
fn the_first_print_at_each_depth_fires_and_a_print_after_the_fill_does_not() {
    let t = [1_000, 1_100, 1_200, 1_300, 1_400, 1_500];
    let p = [100.0, 98.9, 97.9, 97.0, 101.0, 50.0];
    let s = run(&t, &p, &[1.0, 2.0, 4.0, 64.0]);
    let Some(s) = s else {
        panic!("a tape with prints must scan");
    };
    assert_eq!(s.fires.first().copied().flatten().map(|f| f.idx), Some(1));
    assert_eq!(s.fires.get(1).copied().flatten().map(|f| f.idx), Some(2));
    assert_eq!(s.fires.get(1).copied().flatten().map(|f| f.p), Some(97.9));
    // worst before the fill is 3 %: 4 % never fires; the 50 % print comes after the fill at index 4
    assert_eq!(s.fires.get(2).copied().flatten(), None);
    assert_eq!(s.fires.get(3).copied().flatten(), None);
    assert_eq!(s.fill, Some((4, 1_400)));
    assert!((s.worst - 3.0).abs() < 1e-9);
    assert!(s.adv0.abs() < 1e-12);
}

#[test]
fn a_later_spike_or_a_longer_tape_never_changes_an_earlier_fire() {
    let t = [1_000, 1_100, 1_200, 1_300, 1_400, 1_500];
    let p = [100.0, 98.9, 97.9, 97.0, 101.0, 50.0];
    let depths = [1.0, 2.0];
    let full = run(&t, &p, &depths);
    // the same tape cut right after the deepest print before the fill: no fill, no later print
    let cut = run(&t[..4], &p[..4], &depths);
    // a spike appended far after: the fires are the same
    let mut t2 = t.to_vec();
    let mut p2 = p.to_vec();
    t2.push(9_000);
    p2.push(1.0);
    let long = run(&t2, &p2, &depths);
    let (Some(f), Some(c), Some(l)) = (full, cut, long) else {
        panic!("all three tapes have prints");
    };
    assert_eq!(f.fires, c.fires);
    assert_eq!(f.fires, l.fires);
    assert_eq!(c.fill, None);
}

#[test]
fn a_leg_that_starts_deep_fires_at_the_close_and_a_gap_exit_never_fires() {
    // the first carried print is 3 % under water: depth 2 fires on it (at the close), depth 4 only later
    let t = [1_000, 1_100, 1_200];
    let p = [97.0, 96.5, 95.5];
    let Some(s) = run(&t, &p, &[2.0, 4.0]) else {
        panic!("prints");
    };
    assert_eq!(s.fires.first().copied().flatten().map(|f| f.idx), Some(0));
    assert_eq!(
        s.fires.get(1).copied().flatten(),
        Some(Fire {
            idx: 2,
            t: 1_200,
            p: 95.5
        })
    );
    assert!((s.adv0 - 3.0).abs() < 1e-9);
    // a gap exit: the very first print is through the order: it fills, nothing fires
    let Some(g) = run(&[1_000, 1_100], &[101.0, 50.0], &[2.0]) else {
        panic!("prints");
    };
    assert_eq!(g.fill, Some((0, 1_000)));
    assert_eq!(g.fires, vec![None]);
}

#[test]
fn the_fires_are_monotone_in_depth_and_no_prints_give_none() {
    let t: Vec<i64> = (0..50).map(|i| 1_000 + i * 10).collect();
    let p: Vec<f64> = (0..50)
        .map(|i| 100.0 - f64::from(u32::try_from((i * 7) % 23).unwrap_or(0)) * 0.4)
        .collect();
    let depths = [1.0, 2.0, 4.0, 8.0];
    let Some(s) = run(&t, &p, &depths) else {
        panic!("prints");
    };
    let idx: Vec<Option<usize>> = s.fires.iter().map(|f| f.map(|f| f.idx)).collect();
    let mut last = 0usize;
    for i in idx.iter().flatten() {
        assert!(*i >= last, "a deeper depth fired earlier: {idx:?}");
        last = *i;
    }
    assert!(run(&[], &[], &depths).is_none());
}

fn row(part: &str, key: usize, fires: Vec<Option<usize>>, back: bool) -> FireRow {
    FireRow {
        part: part.to_string(),
        m: 0,
        key: format!("{}|{key}", part.split('-').next().unwrap_or("")),
        short: key.is_multiple_of(2),
        sc: Scan {
            n_prints: 10,
            adv0: 0.0,
            worst: 0.0,
            fill: back.then_some((9, 9_000)),
            fires: fires
                .into_iter()
                .map(|i| {
                    i.map(|idx| Fire {
                        idx,
                        t: 1_000,
                        p: 90.0,
                    })
                })
                .collect(),
        },
    }
}

#[test]
fn the_count_splits_at_the_close_from_after_it_and_the_readable_choices_need_seven_in_both_months()
{
    let mut rows = Vec::new();
    // choice c1: 7 legs that fire after the close at depth 0 in A and in B; choice c2: 6 in A, 7 in B
    for k in 0..7 {
        rows.push(row("A-c1", k, vec![Some(3)], k < 4));
        rows.push(row("B-c1", k, vec![Some(3)], false));
        rows.push(row("B-c2", k, vec![Some(3)], true));
    }
    for k in 0..6 {
        rows.push(row("A-c2", k, vec![Some(2)], true));
    }
    // one leg of A-c2 is already deep at the close: it counts at the close, not after it
    rows.push(row("A-c2", 99, vec![Some(0)], true));
    // and one that never reaches the depth
    rows.push(row("A-c2", 98, vec![None], true));
    let cells = count(&rows, &[2.0]);
    let a_rows = cells
        .iter()
        .find(|c| c.universe == "rows" && c.month == "A")
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        (a_rows.n, a_rows.at_close, a_rows.after),
        (7 + 6 + 2, 1, 13)
    );
    assert_eq!((a_rows.after_back, a_rows.after_not_back), (4 + 6, 3));
    assert_eq!(a_rows.n_parts, 2);
    assert_eq!(a_rows.part_after, (6, 7));
    assert_eq!(a_rows.parts_ge_gate, 1);
    let r = readable(&rows, &[2.0]);
    assert_eq!(r.len(), 1);
    // c1 has 7 after the close in both months, c2 has 6 in A
    assert_eq!(r.first().map(|x| (x.choices, x.both_months)), Some((2, 1)));
}
