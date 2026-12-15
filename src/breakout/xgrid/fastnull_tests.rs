//! Tests of the fast null (`fastnull.rs`): every reading equals `flip_null` on its own panel to the last bit.

use super::super::select::{flip_null, MemPanel};
use super::*;

/// Records of small integers (many ties and many equal rows) with levels 0 … 3; the base cell is the last row, level 0.
fn data(n: usize, months: usize, seed: u64) -> (Vec<Vec<i32>>, Vec<u8>) {
    let mut st = seed;
    let mut rows: Vec<Vec<i32>> = Vec::new();
    let mut level: Vec<u8> = Vec::new();
    for i in 0..n {
        if i % 7 == 3 && !rows.is_empty() {
            // an equal row of an earlier record (same level on half of them)
            let k = (splitmix(&mut st) as usize) % rows.len();
            rows.push(rows[k].clone());
            level.push(if i % 2 == 0 { level[k] } else { 3 });
            continue;
        }
        rows.push(
            (0..months)
                .map(|_| (splitmix(&mut st) % 41) as i32 - 20)
                .collect(),
        );
        level.push((splitmix(&mut st) % 4) as u8);
    }
    rows.push((0..months).map(|m| (m as i32 % 5) - 2).collect());
    level.push(0);
    (rows, level)
}

fn cfg(months: usize, min_train: usize, threads: usize) -> WfCfg {
    let mut c = WfCfg::new(months);
    c.min_train = min_train;
    c.seed = 1111;
    c.threads = threads;
    c
}

/// The reference: `flip_null` on the panel of the rows with level ≤ `stratum`, the base cell last.
fn reference(rows: &[Vec<i32>], level: &[u8], r: Reading, c: &WfCfg, draws: u32) -> FlipNull {
    let keep: Vec<Vec<i32>> = rows
        .iter()
        .zip(level)
        .enumerate()
        .filter(|(i, (_, &l))| *i + 1 == rows.len() || usize::from(l) <= r.stratum)
        .map(|(_, (x, _))| x.clone())
        .collect();
    let p = MemPanel::from_rows(&keep);
    let mut cc = c.clone();
    cc.rule = r.rule;
    cc.reverse = r.reverse;
    flip_null(&p, &cc, keep.len() - 1, draws).unwrap()
}

fn all_readings() -> Vec<Reading> {
    let mut v = Vec::new();
    for stratum in [3usize, 0, 1, 2] {
        for rule in [
            Rule::Total,
            Rule::MonthsUpThenTotal,
            Rule::WorstThenTotal,
            Rule::UpWorstTotal,
        ] {
            for reverse in [false, true] {
                v.push(Reading {
                    rule,
                    reverse,
                    stratum,
                });
            }
        }
    }
    v
}

#[test]
fn every_reading_equals_flip_null_on_its_own_panel() {
    for (months, min_train) in [(16usize, 5usize), (9, 3)] {
        let (rows, level) = data(400, months, 5 + months as u64);
        let p = MemPanel::from_rows(&rows);
        let c = cfg(months, min_train, 3);
        let rs = all_readings();
        let fast = flip_null_many(&p, &level, &rs, &c, rows.len() - 1, 300).unwrap();
        assert!(fast.distinct < fast.records, "equal rows are merged");
        for (r, got) in rs.iter().zip(&fast.nulls) {
            let want = reference(&rows, &level, *r, &c, 300);
            assert_eq!(*got, want, "months {months} reading {r:?}");
        }
    }
}

#[test]
fn the_thread_count_changes_nothing() {
    let (rows, level) = data(150, 16, 9);
    let p = MemPanel::from_rows(&rows);
    let rs = all_readings();
    let a = flip_null_many(&p, &level, &rs, &cfg(16, 5, 1), rows.len() - 1, 120).unwrap();
    let b = flip_null_many(&p, &level, &rs, &cfg(16, 5, 5), rows.len() - 1, 120).unwrap();
    assert_eq!(a.nulls, b.nulls);
}

#[test]
fn refusals() {
    let (rows, level) = data(20, 16, 3);
    let p = MemPanel::from_rows(&rows);
    let rs = all_readings();
    let last = rows.len() - 1;
    let mut roll = cfg(16, 5, 1);
    roll.window = Window::Rolling(6);
    assert!(flip_null_many(&p, &level, &rs, &roll, last, 5).is_err());
    assert!(flip_null_many(&p, &level, &[], &cfg(16, 5, 1), last, 5).is_err());
    assert!(flip_null_many(&p, &level, &rs, &cfg(16, 16, 1), last, 5).is_err());
    assert!(flip_null_many(&p, &level, &rs, &cfg(16, 5, 1), last + 1, 5).is_err());
    assert!(flip_null_many(&p, &level[1..], &rs, &cfg(16, 5, 1), last, 5).is_err());
    // the base cell must be in every stratum
    let mut bad = level.clone();
    bad[last] = 2;
    assert!(flip_null_many(&p, &bad, &rs, &cfg(16, 5, 1), last, 5).is_err());
}
