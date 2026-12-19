//! Tests of `exitdepth.rs` (TK-1125 exit depth stop, the descriptive count): the adverse move from the worst mark, the touch rule at the boundary, unique against rows, the per-part range, the base positions' sign
//! for a long and a short, the refused inputs, the output columns.

use super::exitdepth::{count, md, read_base, read_legs, readable, tsv, Leg, GATE_LEGS, GRID};

const ROW_HEAD: &str = "part\tm\tsym\tside\tt_close\tn_open\tavg_in\tkind\treal_mae_usd";

fn rows(lines: &[&str]) -> String {
    let mut s = String::from(ROW_HEAD);
    for l in lines {
        s.push('\n');
        s.push_str(l);
    }
    s
}

fn leg(part: &str, key: &str, adverse: f64, back: bool, short: bool) -> Leg {
    Leg {
        month: part.split('-').next().unwrap_or("A").to_string(),
        part: part.to_string(),
        m: 0,
        key: key.to_string(),
        short,
        adverse,
        back,
    }
}

#[test]
fn adverse_is_the_mark_over_the_notional() {
    // 3 lots = 1 500 $ notional; a mark of -75 $ is -5 %, a mark of -4 500 $ is -300 %
    let l = read_legs(&rows(&[
        "A-r0-ph0\t0\tXUSDT\t-1\t100\t3\t1.5\texit\t-75.0",
        "A-r0-ph0\t0\tYUSDT\t1\t200\t3\t1.5\topen\t-4500.0",
    ]))
    .unwrap();
    assert!((l[0].adverse - 5.0).abs() < 1e-12);
    assert!((l[1].adverse - 300.0).abs() < 1e-12);
    assert!(l[0].short && l[0].back);
    assert!(!l[1].short && !l[1].back);
    assert_eq!(l[0].month, "A");
}

#[test]
fn a_mark_never_below_the_entry_is_zero_adverse() {
    let l = read_legs(&rows(&["B-r0-ph0\t5\tXUSDT\t1\t100\t1\t1.5\texit\t0.0"])).unwrap();
    assert_eq!(l[0].adverse, 0.0);
    assert_eq!(l[0].m, 5);
}

#[test]
fn the_boundary_is_touched() {
    // exactly 4 % is touched at depth 4, not at depth 8
    let legs = [leg("A-r0-ph0", "k1", 4.0, true, false)];
    let c = count("carried-rows", &legs, &[2.0, 4.0, 8.0], false);
    let t: Vec<usize> = c.iter().map(|x| x.touched).collect();
    assert_eq!(t, vec![1, 1, 0]);
}

#[test]
fn back_shorts_and_the_part_range() {
    let legs = [
        leg("A-p1", "k1", 10.0, true, true),
        leg("A-p1", "k2", 10.0, false, false),
        leg("A-p1", "k3", 1.0, false, false),
        leg("A-p2", "k1", 10.0, true, true),
    ];
    let c = count("carried-rows", &legs, &[8.0], false);
    assert_eq!(c.len(), 1);
    let x = &c[0];
    assert_eq!((x.n, x.touched, x.back, x.not_back), (4, 3, 2, 1));
    assert_eq!((x.shorts, x.longs), (2, 1));
    assert_eq!(x.part_n, (1, 3));
    assert_eq!(x.part_touched, (1, 2));
}

#[test]
fn unique_keeps_the_first_row_of_a_position() {
    let legs = [
        leg("A-p1", "k1", 10.0, true, true),
        leg("A-p2", "k1", 10.0, true, true),
        leg("A-p2", "k2", 3.0, false, false),
    ];
    let u = count("carried-unique", &legs, &[2.0, 8.0], true);
    assert_eq!((u[0].n, u[0].touched), (2, 2));
    assert_eq!((u[1].n, u[1].touched), (2, 1));
}

#[test]
fn months_and_margins_are_counted_apart() {
    let a = leg("A-p1", "k1", 10.0, true, false);
    let b = leg("B-p1", "k1", 10.0, true, false);
    let mut a5 = leg("A-p1", "k1", 10.0, true, false);
    a5.m = 5;
    let c = count("carried-unique", &[a, b, a5], &[2.0], true);
    assert_eq!(c.len(), 3);
    assert!(c.iter().all(|x| x.n == 1 && x.touched == 1));
}

#[test]
fn base_positions_long_and_short() {
    let head = "ep\tsym\tsd\tavg_in\tp_low\tusd";
    let text = format!(
        "{head}\n0\tL\t1\t100\t90\t-5.0\n1\tS\t-1\t100\t110\t2.0\n2\tL\t1\t100\t100\t1.0\n3\tL\t1\t100\t101\t1.0"
    );
    let b = read_base(&text, "A").unwrap();
    assert!((b[0].adverse - 10.0).abs() < 1e-9 && !b[0].back && !b[0].short);
    assert!((b[1].adverse - 10.0).abs() < 1e-9 && b[1].back && b[1].short);
    assert_eq!(b[2].adverse, 0.0);
    // a worst price better than the average entry (an add moved it) is no adverse move
    assert_eq!(b[3].adverse, 0.0);
}

#[test]
fn bad_inputs_are_refused() {
    assert!(read_legs(&rows(&["A-p\t0\tX\t1\t1\t0\t1.5\texit\t-1.0"])).is_err());
    assert!(read_legs(&rows(&["A-p\t0\tX\t1\t1\t1\t1.5\tmaybe\t-1.0"])).is_err());
    assert!(read_legs(&rows(&["A-p\t0\tX\t1\t1\t1\t1.5\texit\tNA"])).is_err());
    assert!(read_legs("part\tm\nA\t0").is_err());
    assert!(read_legs(&rows(&["A-p\t0\tX"])).is_err());
}

#[test]
fn the_output_has_every_column_and_every_depth() {
    let legs = [leg("A-p1", "k1", 10.0, true, true)];
    let c = count("carried-unique", &legs, &GRID, true);
    assert_eq!(c.len(), GRID.len());
    let t = tsv(&c);
    let head = t.lines().next().unwrap();
    assert_eq!(head.split('\t').count(), 17);
    assert!(t.lines().skip(1).all(|l| l.split('\t').count() == 17));
    assert!(md(&c, &[]).contains("Carried legs, unique positions, margin 0"));
}

#[test]
fn readable_parts_need_the_gate() {
    // part p1 touches GATE_LEGS legs, part p2 one less: one of two parts is readable
    let mut legs = Vec::new();
    for i in 0..GATE_LEGS {
        legs.push(leg("A-p1", &format!("a{i}"), 10.0, false, false));
    }
    for i in 0..GATE_LEGS - 1 {
        legs.push(leg("A-p2", &format!("b{i}"), 10.0, false, false));
    }
    let c = count("carried-rows", &legs, &[8.0], false);
    assert_eq!((c[0].n_parts, c[0].parts_readable), (2, 1));
    assert_eq!(c[0].part_touched, (GATE_LEGS - 1, GATE_LEGS));
    // the unique universe has no parts
    let u = count("carried-unique", &legs, &[8.0], true);
    assert_eq!((u[0].n_parts, u[0].parts_readable), (0, 0));
}

#[test]
fn a_choice_is_readable_only_when_every_month_clears_the_gate() {
    let mut legs = Vec::new();
    // choice r0: A and B both clear; choice r1: only A clears
    for i in 0..GATE_LEGS {
        legs.push(leg("A-r0", &format!("a0{i}"), 10.0, false, false));
        legs.push(leg("B-r0", &format!("b0{i}"), 10.0, false, false));
        legs.push(leg("A-r1", &format!("a1{i}"), 10.0, false, false));
    }
    legs.push(leg("B-r1", "b10", 10.0, false, false));
    let r = readable(&legs, &[8.0, 16.0]);
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].choices, r[0].both_months), (2, 1));
    // nothing reaches 16 %
    assert_eq!(r[1].both_months, 0);
}
