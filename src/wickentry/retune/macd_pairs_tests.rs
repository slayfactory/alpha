//! Tests of the paired same-entries table of the MACD exit (`macd_pairs.rs`): the pairing by the lot key, OFF's winners and losers, the hold, a duplicate key, the medians over the phases.

use super::macd_pairs::{pair_stats, pairs_tsv, OffBook, PAIR_HEAD};
use super::macd_tables::Lot;
use std::collections::HashMap;

fn lot(coin: u32, sd: i8, t: i64, net: f64, hold_s: f64) -> Lot {
    Lot {
        key: (coin, sd, t, 0),
        net,
        how: 0,
        hold_s,
    }
}

fn off_lots() -> Vec<Lot> {
    vec![
        lot(1, -1, 100, 10.0, 600.0), // OFF winner
        lot(1, 1, 200, -4.0, 900.0),  // OFF loser
        lot(2, -1, 300, 6.0, 60.0),   // OFF winner, the cell does not take it
        lot(3, 1, 400, -2.0, 30.0),   // OFF loser
    ]
}

#[test]
fn off_book_counts_the_winners_and_losers_of_the_whole_book() {
    let b = OffBook::new(&off_lots());
    assert_eq!((b.n, b.win_n, b.los_n, b.dup), (4.0, 2.0, 2.0, 0.0));
    assert!((b.win_net - 16.0).abs() < 1e-12 && (b.los_net + 6.0).abs() < 1e-12);
}

#[test]
fn a_duplicate_off_key_is_left_out_of_the_pairing_and_counted() {
    let mut l = off_lots();
    l.push(lot(1, -1, 100, 99.0, 1.0)); // the same key as the first lot
    let b = OffBook::new(&l);
    assert_eq!((b.n, b.dup), (5.0, 1.0));
    let s = pair_stats(&[lot(1, -1, 100, 5.0, 2.0), lot(1, 1, 200, -1.0, 2.0)], &b);
    assert_eq!(s.paired_n, 1.0); // only the second key pairs
}

#[test]
fn the_cell_is_paired_with_off_by_the_key_and_split_by_offs_outcome() {
    let b = OffBook::new(&off_lots());
    let cell = [
        lot(1, -1, 100, 3.0, 2.0), // paired, OFF winner: the cell gives up 7
        lot(1, 1, 200, -1.0, 4.0), // paired, OFF loser: the cell cuts 3
        lot(3, 1, 400, -5.0, 6.0), // paired, OFF loser: the cell is worse by 3
        lot(9, 1, 900, 7.0, 8.0),  // new: not paired
    ];
    let s = pair_stats(&cell, &b);
    assert_eq!((s.lots, s.paired_n), (4.0, 3.0));
    assert!((s.cell_net - -3.0).abs() < 1e-12 && (s.off_net - 4.0).abs() < 1e-12);
    assert_eq!((s.win_n, s.los_n), (1.0, 2.0));
    assert!((s.win_off - 10.0).abs() < 1e-12 && (s.win_cell - 3.0).abs() < 1e-12);
    assert!((s.los_off + 6.0).abs() < 1e-12 && (s.los_cell + 6.0).abs() < 1e-12);
    // the cell is above OFF on one lot (the second); the ceiling is the better of the two per lot: 10 + (-1) + (-2)
    assert_eq!(s.better_n, 1.0);
    assert!((s.best_of_two - 7.0).abs() < 1e-12);
    let c = s.cols(&b);
    // lots, paired, share of OFF's 4 lots, $ cell, $ OFF, diff
    assert_eq!((c[0], c[1], c[2]), (4.0, 3.0, 75.0));
    assert!((c[5] - -7.0).abs() < 1e-12);
    // holds 2 4 6: mean 4, median 4, the 90th percentile is index 2 of 3 = 6
    assert_eq!((c[16], c[17], c[18]), (4.0, 4.0, 6.0));
    // OFF's whole book, paired or not
    assert_eq!((c[19], c[21]), (2.0, 2.0));
    // the cell's whole book 3 - 1 - 5 + 7 = 4 against OFF's 10 - 4 + 6 - 2 = 10
    assert!((c[23] - 4.0).abs() < 1e-12 && (c[24] + 6.0).abs() < 1e-12);
}

#[test]
fn the_table_has_a_row_per_phase_and_the_median_and_equals_off_on_itself() {
    let mut p0: HashMap<u32, Vec<Lot>> = HashMap::new();
    p0.insert(0, off_lots());
    p0.insert(1, vec![lot(1, -1, 100, 3.0, 2.0)]);
    let p1 = p0.clone();
    let (t, g) = pairs_tsv(&[0, 1], 0, &[(0, &p0), (250, &p1)]);
    let rows: Vec<Vec<&str>> = t.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), 1 + 2 * 3); // header + 2 cells x (2 phases + med)
    let w = PAIR_HEAD.split('\t').count();
    assert!(rows.iter().all(|r| r.len() == w));
    let col = |n: &str| rows[0].iter().position(|c| *c == n).unwrap();
    // OFF against itself: every lot paired, the cell's $ = OFF's $, nothing cut
    assert_eq!(rows[1][col("paired_n")], "4.0");
    assert_eq!(rows[1][col("paired_pct_of_off")], "100.00");
    assert_eq!(rows[1][col("diff")], "0.00");
    assert_eq!(rows[3][col("phase")], "med");
    // the cell 1: one paired lot of OFF's 4 (25 %), 3 $ against 10 $
    assert_eq!(rows[4][col("paired_n")], "1.0");
    assert_eq!(rows[4][col("paired_pct_of_off")], "25.00");
    assert_eq!(rows[4][col("diff")], "-7.00");
    assert_eq!(rows[6][col("hold_med_s")], "2.00");
    assert!(g.contains("OFF lots 4") && g.contains("duplicate keys"));
}
