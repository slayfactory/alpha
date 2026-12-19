//! TK-1125 trend filter, amendment A1 (PS-1425): tests of `regimer4` (the three-control reading) and of the pure parts of `regimeshift` (the circular shift).

use super::regimer4::{is_matched, run, support_word, PartR4};
use super::regimeshift::{entry_order, shift_of, shifted_refused};
use crate::wickfit::regime::grid;
use std::fs;
use std::path::Path;

#[test]
fn the_shift_keeps_the_count_and_the_run_and_follows_the_entry_order() {
    // one run of three refused fills in the middle of seven
    let run3 = [false, true, true, true, false, false, false];
    let ord: Vec<usize> = (0..7).collect();
    for s in 0..7 {
        let r = shifted_refused(&run3, &ord, s);
        assert_eq!(r.iter().filter(|&&x| x).count(), 3, "shift {s}");
        let starts = r
            .iter()
            .enumerate()
            .filter(|&(j, &x)| x && (j == 0 || !r.get(j - 1).copied().unwrap_or(false)))
            .count();
        // the run is cut at the seam into two pieces for some shifts, never more
        assert!((1..=2).contains(&starts), "shift {s}: {r:?}");
    }
    assert_eq!(
        shifted_refused(&run3, &ord, 2),
        [false, false, false, true, true, true, false]
    );
    assert_eq!(shifted_refused(&run3, &ord, 0), run3);
    // the list is not in entry order: positions 3, 0, 1, 2 are the entry order
    let r = [true, false, false, true];
    assert_eq!(
        shifted_refused(&r, &[3, 0, 1, 2], 1),
        [true, true, false, false]
    );
    assert!(shifted_refused(&[], &[], 3).is_empty());
}

#[test]
fn the_shift_is_uniform_in_range_and_a_function_of_draw_coin_and_part_only() {
    let all: Vec<usize> = (0..200).map(|d| shift_of(d, 11, 5, 9)).collect();
    assert!(all.iter().all(|&s| s < 9));
    assert!((0..9).all(|k| all.contains(&k)));
    assert_eq!(shift_of(3, 11, 5, 9), shift_of(3, 11, 5, 9));
    assert_ne!(
        (0..50).map(|d| shift_of(d, 11, 5, 9)).collect::<Vec<_>>(),
        (0..50).map(|d| shift_of(d, 12, 5, 9)).collect::<Vec<_>>()
    );
    assert_eq!(shift_of(1, 1, 1, 0), 0);
    assert!(entry_order(&[]).is_empty());
}

#[test]
fn the_c_support_is_decided_in_the_registered_order() {
    assert_eq!(support_word(6, 8, 8), "C-R4");
    assert_eq!(support_word(5, 6, 8), "C-R1only");
    assert_eq!(support_word(5, 5, 6), "C-R2only");
    assert_eq!(support_word(5, 5, 5), "notC");
}

#[test]
fn a_part_is_matched_when_r2_refuses_at_least_half_of_the_cells_fills() {
    let p = |refused: f64, r2: f64| PartR4 {
        present: true,
        refused,
        r2_ref50: r2,
        ..PartR4::default()
    };
    assert!(is_matched(&p(10.0, 5.0)));
    assert!(!is_matched(&p(10.0, 4.0)));
    assert!(!is_matched(&p(0.0, 0.0)));
    assert!(!is_matched(&PartR4::default()));
}

pub(super) fn put_f64(path: &Path, rows: &[Vec<f64>]) {
    let mut b = Vec::new();
    for r in rows {
        for x in r {
            b.extend_from_slice(&x.to_le_bytes());
        }
    }
    fs::write(path, b).unwrap();
}

/// A null dir of 16 identical parts (8 per month): two coins of 1 000 $, the cell refused one fill of AAA that lost 10 $. R1 spreads +-20 $, R4 +-5 $, R2 refuses nothing.
fn null_dir(dir: &Path, cell: &str, r4_refused: f64) {
    let draws = |amp: f64, refused: f64| -> Vec<Vec<f64>> {
        (0..21)
            .map(|i| vec![refused, 0.0, amp * (f64::from(i) - 10.0) / 10.0, 0.0])
            .collect()
    };
    for m in ["A", "B"] {
        for k in 0..8 {
            let d = dir.join(format!("{m}-{k}"));
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("syms.txt"), "AAAUSDT\nBBBUSDT\n").unwrap();
            fs::write(
                d.join("obs.csv"),
                format!("variant,sym,cap,fills,n_ref,net,dd\nbase,AAAUSDT,1000,5,0,0,5\nbase,BBBUSDT,1000,5,0,0,5\n{cell},AAAUSDT,1000,5,1,-10,5\n{cell},BBBUSDT,1000,5,0,0,5\n"),
            )
            .unwrap();
            put_f64(&d.join(format!("draws-{cell}-r1.f64")), &draws(20.0, 1.0));
            put_f64(&d.join(format!("draws-{cell}-r2.f64")), &draws(0.0, 0.0));
            put_f64(
                &d.join(format!("draws-{cell}-r4.f64")),
                &draws(5.0, r4_refused),
            );
        }
    }
}

pub(super) fn parts_file(dir: &Path) -> std::path::PathBuf {
    let f = dir.join("parts.tsv");
    let mut s = String::new();
    for m in ["A", "B"] {
        for k in 0..8 {
            s.push_str(&format!("{m}-{k}\tf\tc\n"));
        }
    }
    fs::write(&f, s).unwrap();
    f
}

#[test]
fn the_reading_counts_the_parts_below_each_control_and_names_the_support() {
    let dir = tempfile::tempdir().unwrap();
    let cell = grid().first().unwrap().name.clone();
    null_dir(dir.path(), &cell, 1.0);
    let out = dir.path().join("out");
    run(&parts_file(dir.path()), dir.path(), &out).unwrap();
    let csv = fs::read_to_string(out.join("r4.csv")).unwrap();
    let head: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    let row: Vec<&str> = csv
        .lines()
        .find(|l| l.starts_with(&format!("{cell},")))
        .unwrap()
        .split(',')
        .collect();
    let at = |c: &str| row[head.iter().position(|h| *h == c).unwrap()];
    // m_obs = -10 $ / 1 000 $ = -1 pp; R1 p5 = -1.8 pp (not below), R4 p5 = -0.45 pp (below), R2 p5 = 0 (below, but R2 refuses 0 of 1)
    for m in ["A", "B"] {
        assert_eq!(at(&format!("c_r4_{m}")), "8", "{m}");
        assert_eq!(at(&format!("c_r1_{m}")), "0", "{m}");
        assert_eq!(at(&format!("c_r2_{m}")), "8", "{m}");
        assert_eq!(at(&format!("matched_{m}")), "0", "{m}");
        assert_eq!(at(&format!("c_matched_{m}")), "0", "{m}");
        assert_eq!(at(&format!("support_{m}")), "C-R4", "{m}");
        assert_eq!(at(&format!("tier_{m}")), "C", "{m}");
        assert_eq!(at(&format!("empty_{m}")), "false", "{m}");
    }
    assert_eq!(at("L4"), "TC");
    let bp = fs::read_to_string(out.join("r4-by-part.csv")).unwrap();
    assert_eq!(bp.lines().count(), 1 + 94 * 16);
}

#[test]
fn an_r4_draw_that_changes_the_refused_count_stops_the_reading() {
    let dir = tempfile::tempdir().unwrap();
    let cell = grid().first().unwrap().name.clone();
    null_dir(dir.path(), &cell, 2.0);
    let e = run(&parts_file(dir.path()), dir.path(), &dir.path().join("out")).unwrap_err();
    assert!(format!("{e:#}").contains("R4 must keep the count"), "{e:#}");
}
