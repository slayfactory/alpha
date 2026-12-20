//! Tests of the four volatility cut-off reducers moved from Python (`volcut_reduce.rs`): the bin edges (closed above), the medians and Python's tie rules, the join of a position to its window, the top-3 coin-days
//! and the read of a small dump end to end. The expected strings are what the Python scripts print for the same input.

use super::natr::EDGES;
use super::volcut::{bin_index, bin_names};
use super::volcut_reduce::{
    cell_txt, cmd_finebins, fine_bin_names, fine_stats, join_windows, med3, pick_q, share, top3,
    FineArgs, FINE_EDGES,
};
use std::collections::HashMap;

#[test]
fn fine_bins_are_closed_above_and_cover_the_line() {
    let names = fine_bin_names();
    assert_eq!(names.len(), 14);
    assert_eq!(names.first().map(String::as_str), Some("<= 0.25"));
    assert_eq!(names.get(1).map(String::as_str), Some("(0.25, 0.5]"));
    assert_eq!(names.get(3).map(String::as_str), Some("(0.75, 1]"));
    assert_eq!(names.get(11).map(String::as_str), Some("(2.75, 3]"));
    assert_eq!(names.get(12).map(String::as_str), Some("> 3"));
    assert_eq!(names.get(13).map(String::as_str), Some("unknown"));
    assert_eq!(FINE_EDGES.len(), 12);
    let cases = [
        (0.0, 0),
        (-1.0, 0),
        (0.25, 0),
        (0.250_000_1, 1),
        (0.5, 1),
        (0.75, 2),
        (1.0, 3),
        (1.000_000_1, 4),
        (2.75, 10),
        (3.0, 11),
        (3.000_000_1, 12),
        (50.0, 12),
        (f64::NAN, 13),
    ];
    for (x, want) in cases {
        assert_eq!(bin_index(x, &FINE_EDGES), want, "{x}");
    }
}

#[test]
fn step0_bins_use_the_eight_fixed_edges() {
    let names = bin_names(&EDGES).unwrap();
    assert_eq!(names.first().map(String::as_str), Some("(0, 0.18]"));
    assert_eq!(names.get(5).map(String::as_str), Some("(0.71, 1]"));
    assert_eq!(names.get(8).map(String::as_str), Some("> 2"));
    assert_eq!(names.get(9).map(String::as_str), Some("unknown"));
    for (x, want) in [
        (0.18, 0),
        (0.180_001, 1),
        (1.0, 5),
        (2.0, 7),
        (2.000_1, 8),
        (f64::NAN, 9),
    ] {
        assert_eq!(bin_index(x, &EDGES), want, "{x}");
    }
}

#[test]
fn med3_drops_unknowns_and_keeps_python_median() {
    let (m, lo, hi) = med3([3.0, f64::NAN, 1.0, 2.0, 10.0]).unwrap();
    assert!((m - 2.5).abs() < 1e-12 && (lo - 1.0).abs() < 1e-12 && (hi - 10.0).abs() < 1e-12);
    let (m, ..) = med3([5.0, 1.0, 3.0]).unwrap();
    assert!((m - 3.0).abs() < 1e-12);
    assert!(med3([]).is_none());
    assert!(med3([f64::NAN, f64::NAN]).is_none());
}

#[test]
fn cell_text_rounds_half_to_even_like_python() {
    // median of 1, 2, 3, 4 is 2.5: Python `"{:.0f}".format(2.5)` is "2"
    assert_eq!(cell_txt(&[1.0, 2.0, 3.0, 4.0], 0), "2 [1 - 4]");
    assert_eq!(cell_txt(&[f64::NAN, 3.5], 0), "4 [4 - 4]");
    assert_eq!(cell_txt(&[], 0), "n/a");
    assert_eq!(cell_txt(&[f64::NAN], 1), "n/a");
}

#[test]
fn share_is_unknown_for_an_empty_base() {
    assert!(share(1.0, 0.0).is_nan());
    assert!((share(1.0, 3.0) - 33.333_333_333_333_336).abs() < 1e-12);
}

#[test]
fn fine_stats_keep_the_first_of_equal_coin_days_and_the_unknowns() {
    // coin-days: A day 0 = -30 + 10 = -20, B day 0 = 5, C day 1 = 20: |-20| ties |20| and the first one wins
    let rows = [
        ("A", 0, 10.0),
        ("A", 0, -30.0),
        ("B", 0, 5.0),
        ("C", 1, 20.0),
    ];
    let s = fine_stats(&rows, 31.0);
    assert!((s.n - 4.0).abs() < 1e-12 && (s.net - 5.0).abs() < 1e-12);
    assert!((s.pct - 100.0 * 5.0 / 10_000.0 * 30.0 / 31.0).abs() < 1e-15);
    assert!((s.per - 1.25).abs() < 1e-12 && (s.win - 75.0).abs() < 1e-12);
    assert!((s.worst + 30.0).abs() < 1e-12 && (s.cd - 3.0).abs() < 1e-12);
    assert!((s.top + 20.0).abs() < 1e-12, "top {}", s.top);
    assert!((s.topsh + 400.0).abs() < 1e-9, "topsh {}", s.topsh);
    // a bin net under 1 $ has no share
    assert!(fine_stats(&[("A", 0, 0.5)], 30.0).topsh.is_nan());
    // an empty bin: zero money, unknown rates
    let e = fine_stats(&[], 30.0);
    assert!(e.n.abs() < 1e-12 && e.net.abs() < 1e-12 && e.pct.abs() < 1e-12 && e.cd.abs() < 1e-12);
    assert!(e.per.is_nan() && e.win.is_nan() && e.worst.is_nan() && e.top.is_nan());
}

#[test]
fn a_position_joins_the_last_window_that_started_and_not_ended() {
    let windows = [("A", 100, 200), ("A", 300, 400), ("B", 100, 300)];
    let positions = [
        ("A", 150),
        ("A", 250),
        ("A", 300),
        ("A", 399),
        ("A", 400),
        ("C", 150),
        ("A", 50),
        ("B", 299),
    ];
    let j = join_windows(&windows, &positions);
    assert_eq!(
        j.pw,
        vec![Some(0), None, Some(1), Some(1), None, None, None, Some(2)]
    );
    assert_eq!(j.unjoined, 4);
    assert_eq!(j.inwin, vec![vec![0], vec![2, 3], vec![7]]);
    // two windows with the same start: the sort is by (start, end) and the last start <= t wins
    let j = join_windows(
        &[("A", 100, 300), ("A", 100, 200)],
        &[("A", 150), ("A", 250)],
    );
    assert_eq!(j.pw, vec![Some(0), Some(0)]);
}

#[test]
fn top3_orders_by_count_then_key() {
    let mut c: HashMap<(&str, i64), usize> = HashMap::new();
    c.insert(("a", 2), 3);
    c.insert(("a", 1), 3);
    c.insert(("b", 1), 5);
    c.insert(("c", 1), 1);
    c.insert(("d", 9), 3);
    assert_eq!(top3(&c), vec![(("b", 1), 5), (("a", 1), 3), (("a", 2), 3)]);
}

#[test]
fn quantile_index_is_pythons_int_of_q_times_len() {
    let v: Vec<f64> = (0..1000).map(f64::from).collect();
    assert!((pick_q(&v, 0.95) - 950.0).abs() < 1e-12);
    assert!((pick_q(&[3.0, 1.0, 2.0], 0.95) - 3.0).abs() < 1e-12);
    assert!((pick_q(&[3.0, 1.0, 2.0], 0.5) - 2.0).abs() < 1e-12);
    assert!(pick_q(&[], 0.95).is_nan());
}

#[test]
fn fine_bins_end_to_end_on_a_small_dump() {
    let dir = std::env::temp_dir().join(format!("volcut-fine-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for cls in ["i", "open"] {
        let d = dir.join(format!("l-{cls}"));
        std::fs::create_dir_all(&d).unwrap();
        let mut t = String::from("cell\tphase\tblock\tcoin\tt_in\tnatr3_pct\tusd\n");
        for ph in ["0", "250", "500", "750"] {
            t.push_str(&format!("1000\t{ph}\t2026-10\tAAA\t86400000\t0.9\t100.0\n"));
            t.push_str(&format!("1000\t{ph}\t2026-10\tBBB\t86400000\tnan\t-40.0\n"));
        }
        std::fs::write(d.join("positions.tsv"), t).unwrap();
        let mut b = String::from("cell\tpart\tblock\tn_pos\n");
        for ph in ["0", "250", "500", "750"] {
            b.push_str(&format!("1000\t{ph}\t2026-10\t2\n"));
        }
        std::fs::write(d.join("book.tsv"), b).unwrap();
    }
    let out = dir.join("out");
    cmd_finebins(&FineArgs {
        root: dir.clone(),
        out: out.clone(),
        cells: "1000=hbest".to_string(),
        amend: "PS-T".to_string(),
    })
    .unwrap();
    let md = std::fs::read_to_string(out.join("fine-bins.md")).unwrap();
    assert!(md.contains("CHECK: the bins add to the dump's positions (and to the engine book's n_pos) in 24 of 24 (class, centre, month, phase) cells; mismatches 0."));
    assert!(md.contains("Chronicle amendment PS-T;"));
    assert!(md.contains("| (0.75, 1] (thin: median phase < 10 positions) | 1 [1 - 1] | 100 [100 - 100] | 1.0 [1.0 - 1.0] | 100.0 [100.0 - 100.0] | 100 [100 - 100] | 100 [100 - 100] | 1 [1 - 1] | 100 [100 - 100] | 100 [100 - 100] |"));
    assert!(md.contains("| unknown (thin: median phase < 10 positions) | 1 [1 - 1] | -40 [-40 - -40] | -0.4 [-0.4 - -0.4] | -40.0 [-40.0 - -40.0] | 0 [0 - 0] | -40 [-40 - -40] | 1 [1 - 1] | -40 [-40 - -40] | 100 [100 - 100] |"));
    let tsv = std::fs::read_to_string(out.join("fine-cum.tsv")).unwrap();
    // 0.9 is above the edges 0.75, 0.5 and 0.25 (kept) and not above 1 and up (thrown); the unknown row is in no kept book
    assert!(tsv.contains("hbest\ti\t2026-10\t3\t0.0\t0.00\t0.00\t0.00\t2.0\t60.00\t60.00\t60.00\n"));
    assert!(tsv.contains(
        "hbest\ti\t2026-10\t0.75\t1.0\t100.00\t100.00\t100.00\t1.0\t-40.00\t-40.00\t-40.00\n"
    ));
    let _ = std::fs::remove_dir_all(&dir);
}
