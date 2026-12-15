//! Tests of the null built into a sweep (`nullrun.rs`): the four walk-forward readings equal `select::flip_null` on the panel of
//! all boxes to the last bit, the best-row null equals a brute force on explicitly drawn panels, the collection of the rows
//! does not depend on the order or the thread of arrival, the count of distinct result vectors counts what the dump holds.

use super::super::eval::dump_rec;
use super::super::select::{flip_null, MemPanel, WfCfg};
use super::super::xselect::decode_rec;
use super::*;

/// Rows of small integers (many ties, many equal rows); the base cell is returned apart.
fn data(n: usize, months: usize, seed: u64) -> (Vec<Vec<i32>>, Vec<i32>) {
    let mut st = seed;
    let mut rows: Vec<Vec<i32>> = Vec::new();
    for i in 0..n {
        if i % 7 == 3 && !rows.is_empty() {
            let k = (splitmix(&mut st) as usize) % rows.len();
            rows.push(rows[k].clone());
            continue;
        }
        rows.push(
            (0..months)
                .map(|_| (splitmix(&mut st) % 41) as i32 - 20)
                .collect(),
        );
    }
    let base: Vec<i32> = (0..months).map(|m| (m as i32 % 5) - 2).collect();
    (rows, base)
}

fn row16(v: &[i32]) -> Row {
    let mut r = [0i32; MONTHS];
    r[..v.len()].copy_from_slice(v);
    r
}

/// The panel of the null from the rows (as the dump holds them: ids 0, 1, …).
fn rows_of(rows: &[Vec<i32>]) -> Rows {
    rows_of_boxes(
        rows.iter()
            .enumerate()
            .map(|(i, r)| (i as u64, 1, row16(r))),
    )
}

fn cfg(months: usize, min_train: usize, threads: usize, rank: Rank) -> NullCfg {
    let mut c = NullCfg::new(1, 1111, threads, rank);
    c.months = months;
    c.min_train = min_train;
    c
}

#[test]
fn every_reading_equals_flip_null_on_the_panel_of_all_boxes() {
    for (months, min_train) in [(16usize, 5usize), (9, 3), (16, 3)] {
        let (rows, base) = data(500, MONTHS, 5 + months as u64);
        let panel_rows: Vec<Vec<i32>> = rows
            .iter()
            .cloned()
            .chain(std::iter::once(base.clone()))
            .collect();
        let p = MemPanel::from_rows(&panel_rows);
        let merged = rows_of(&rows);
        assert!(merged.nets.len() < rows.len(), "equal rows are merged");
        assert_eq!(merged.cells.iter().sum::<u64>(), rows.len() as u64);
        let mut c = cfg(months, min_train, 3, Rank::Sum16);
        c.draws = 300;
        let got = sweep_null(&merged, &row16(&base), &c).unwrap();
        // not vacuous: the draws are neither all at nor all below the real value for some reading
        assert!(
            got.walks
                .iter()
                .any(|(_, f)| f.ge_sum > 0 && f.ge_sum < 300),
            "{:?}",
            got.walks
        );
        for (r, f) in &got.walks {
            let mut w = WfCfg::new(months);
            w.rule = r.rule;
            w.reverse = r.reverse;
            w.min_train = min_train;
            w.seed = 1111;
            w.threads = 2;
            let want = flip_null(&p, &w, panel_rows.len() - 1, 300).unwrap();
            assert_eq!(
                *f,
                want,
                "months {months} min_train {min_train} {}",
                r.name()
            );
        }
    }
}

/// The best-row null brute force: draw the signs, build the drawn rows explicitly (clamped like `FlipPanel`), take the maximum of the key.
fn brute_best(
    rows: &[Vec<i32>],
    base: &[i32],
    draws: u32,
    seed: u64,
    rank: Rank,
    months: usize,
) -> (i64, u32, i64, i64) {
    let key = |v: &[i64]| -> i64 {
        match rank {
            Rank::Sum16 => v.iter().sum(),
            Rank::Worst => *v.iter().min().unwrap(),
            Rank::Robust => {
                let mut s = v.to_vec();
                s.sort_unstable_by(|a, b| b.cmp(a));
                v.iter().sum::<i64>() - s[0] - s[1]
            }
        }
    };
    let best_of = |flip: &[bool]| -> i64 {
        rows.iter()
            .chain(std::iter::once(&base.to_vec()))
            .map(|r| {
                let v: Vec<i64> = (0..months)
                    .map(|m| {
                        let x = i64::from(r[m]);
                        if flip[m] {
                            (2 * i64::from(base[m]) - x)
                                .clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                        } else {
                            x
                        }
                    })
                    .collect();
                key(&v)
            })
            .max()
            .unwrap()
    };
    let real = best_of(&vec![false; months]);
    let mut bests: Vec<i64> = (0..draws as usize)
        .map(|d| {
            let mut st = seed ^ (d as u64).wrapping_mul(0xA24B_AED4_963E_E407);
            let flip: Vec<bool> = (0..months).map(|_| splitmix(&mut st) & 1 == 1).collect();
            best_of(&flip)
        })
        .collect();
    let ge = bests.iter().filter(|&&b| b >= real).count() as u32;
    bests.sort_unstable();
    (real, ge, pctl(&bests, 5), pctl(&bests, 95))
}

#[test]
fn the_best_row_null_equals_a_brute_force_on_drawn_panels() {
    let (rows, base) = data(240, MONTHS, 77);
    let merged = rows_of(&rows);
    for rank in [Rank::Sum16, Rank::Worst, Rank::Robust] {
        let mut c = cfg(MONTHS, 5, 3, rank);
        c.draws = 150;
        c.seed = 99;
        let got = sweep_null(&merged, &row16(&base), &c).unwrap();
        let (real, ge, lo5, hi95) = brute_best(&rows, &base, 150, 99, rank, MONTHS);
        let b = &got.best;
        assert_eq!(
            (b.real, b.ge, b.lo5, b.hi95),
            (real, ge, lo5, hi95),
            "{rank:?}"
        );
    }
    // the base cell is a candidate like the others: a panel whose best row is the base says so
    let weak = vec![vec![-5i32; MONTHS], vec![-6; MONTHS]];
    let g = sweep_null(
        &rows_of(&weak),
        &row16(&[1; MONTHS]),
        &cfg(MONTHS, 5, 1, Rank::Sum16),
    )
    .unwrap();
    assert!(g.best.real_row.is_none());
    let g = sweep_null(
        &rows_of(&weak),
        &row16(&[-9; MONTHS]),
        &cfg(MONTHS, 5, 1, Rank::Sum16),
    )
    .unwrap();
    assert_eq!(g.best.real_row, Some(0));
}

#[test]
fn the_thread_count_changes_nothing() {
    let (rows, base) = data(150, MONTHS, 9);
    let m = rows_of(&rows);
    let mut a = cfg(MONTHS, 5, 1, Rank::Robust);
    a.draws = 120;
    let mut b = a.clone();
    b.threads = 5;
    let (x, y) = (
        sweep_null(&m, &row16(&base), &a).unwrap(),
        sweep_null(&m, &row16(&base), &b).unwrap(),
    );
    assert_eq!(x.best, y.best);
    assert_eq!(x.walks, y.walks);
}

#[test]
fn refusals_and_p() {
    let (rows, base) = data(10, MONTHS, 3);
    let m = rows_of(&rows);
    let ok = cfg(MONTHS, 5, 1, Rank::Sum16);
    assert!(sweep_null(&m, &row16(&base), &ok).is_ok());
    assert!(sweep_null(&m, &row16(&base), &cfg(MONTHS, MONTHS, 1, Rank::Sum16)).is_err());
    assert!(sweep_null(&m, &row16(&base), &cfg(MONTHS + 1, 5, 1, Rank::Sum16)).is_err());
    let mut z = ok.clone();
    z.draws = 0;
    assert!(sweep_null(&m, &row16(&base), &z).is_err());
    assert!((p_of(0, 399) - 1.0 / 400.0).abs() < 1e-12);
    assert!((p_of(399, 399) - 1.0).abs() < 1e-12);
}

fn vo(id: u64, cells: u64, net: &[f64], n: [u32; 3], sum: [f64; 3], unres: u32) -> VarOut {
    let mut v = VarOut {
        id,
        cells,
        n,
        sum,
        unres,
        ..VarOut::default()
    };
    for (d, x) in v.net.iter_mut().zip(net) {
        *d = *x;
    }
    v
}

#[test]
fn the_panel_net_is_what_the_dump_gives_back() {
    // the dump keeps f32, `xselect` reads it back to fixed point: the in-memory panel must hold the same integers
    let mut st = 5u64;
    for _ in 0..200 {
        let net: Vec<f64> = (0..17)
            .map(|_| (splitmix(&mut st) % 2_000_001) as f64 / 1000.0 - 1000.0 + 0.123_456_789)
            .collect();
        let v = vo(7, 3, &net, [1, 2, 3], [1.5, -2.25, 3.125], 1);
        let mut b = Vec::new();
        dump_rec(&mut b, &v);
        let r = decode_rec(&b);
        for m in 0..MONTHS {
            assert_eq!(dump_net(v.net[m]), r.net[m], "month {m}");
        }
    }
}

#[test]
fn distinct_result_vectors_are_what_the_dump_holds() {
    let a = vo(1, 4, &[1.0, 2.0, -3.5], [1, 0, 2], [1.0, 0.0, 2.5], 0);
    let b = vo(9, 1, &[1.0, 2.0, -3.5], [1, 0, 2], [1.0, 0.0, 2.5], 0);
    assert_eq!(
        result_hash(&a),
        result_hash(&b),
        "the id and the variants it stands for are no part of it"
    );
    let mut diff: Vec<VarOut> = Vec::new();
    for k in 0..17 {
        let mut c = a.clone();
        c.net[k] += 0.5;
        diff.push(c);
    }
    for k in 0..3 {
        let mut c = a.clone();
        c.n[k] += 1;
        diff.push(c);
        let mut c = a.clone();
        c.sum[k] += 0.5;
        diff.push(c);
    }
    let mut c = a.clone();
    c.unres = 1;
    diff.push(c);
    let hs: HashSet<u64> = diff
        .iter()
        .map(result_hash)
        .chain([result_hash(&a)])
        .collect();
    assert_eq!(
        hs.len(),
        diff.len() + 1,
        "every field is part of the vector"
    );
    // a difference below the dump's f32 precision is no difference of the dump
    let mut tiny = a.clone();
    tiny.net[0] += 1e-12;
    assert_eq!(result_hash(&tiny), result_hash(&a));
}

fn collector(keep: bool, cap: u64) -> Collector {
    Collector::new(
        Some(1_000_000),
        keep.then_some(cap),
        Arc::new(Budget::default()),
    )
}

#[test]
fn the_collection_does_not_depend_on_the_order_or_the_thread() {
    let mut st = 11u64;
    let boxes: Vec<VarOut> = (0..400u64)
        .map(|i| {
            // a few dozen distinct vectors, repeated under different ids
            let k = (splitmix(&mut st) % 37) as f64;
            let net: Vec<f64> = (0..17)
                .map(|m| ((k as i64 * (m + 1)) % 11) as f64 - 5.0)
                .collect();
            vo(
                i * 3 + 1,
                1 + i % 4,
                &net,
                [k as u32, 0, 1],
                [k, 0.0, 1.0],
                0,
            )
        })
        .collect();
    let one = |order: &[usize], parts: usize| -> Collected {
        let used = Arc::new(Budget::default());
        let mut cs: Vec<Collector> = (0..parts)
            .map(|_| Collector::new(Some(1000), Some(1000), Arc::clone(&used)))
            .collect();
        for (i, &o) in order.iter().enumerate() {
            cs[i % parts].push(&boxes[o]);
        }
        let mut all = cs.remove(0);
        for c in cs.into_iter().rev() {
            all.merge(c);
        }
        all.finish(true)
    };
    let fwd: Vec<usize> = (0..boxes.len()).collect();
    let rev: Vec<usize> = fwd.iter().rev().copied().collect();
    let a = one(&fwd, 1);
    for (order, parts) in [(&rev, 1usize), (&fwd, 4), (&rev, 7)] {
        let b = one(order, parts);
        assert_eq!(a.distinct, b.distinct);
        assert!(a.distinct.is_some());
        assert_eq!((a.records, a.cells), (b.records, b.cells));
        assert_eq!(a.rows, b.rows, "{parts} parts");
    }
    let rows = a.rows.unwrap();
    assert!(
        rows.nets.len() <= 37 && rows.nets.len() > 5,
        "{}",
        rows.nets.len()
    );
    assert!(a.distinct.unwrap() as usize >= rows.nets.len());
    assert!(
        rows.id.windows(2).all(|w| w[0] < w[1]),
        "rows in the order of their first variant"
    );
    assert_eq!(rows.cells.iter().sum::<u64>(), a.cells);
    // the first variant of a row is the smallest id of its boxes
    for (r, id) in rows.nets.iter().zip(&rows.id) {
        let first = boxes
            .iter()
            .filter(|b| b.net.iter().zip(r).all(|(x, y)| dump_net(*x) == *y))
            .map(|b| b.id)
            .min();
        assert_eq!(first, Some(*id));
    }
}

#[test]
fn rows_past_the_budget_are_dropped_and_the_count_goes_on() {
    let boxes: Vec<VarOut> = (0..50u64)
        .map(|i| vo(i, 1, &[i as f64], [0; 3], [0.0; 3], 0))
        .collect();
    let mut c = collector(true, 10);
    for b in &boxes {
        c.push(b);
    }
    let got = c.finish(true);
    assert!(got.rows.is_none() && got.overflow);
    assert_eq!(got.distinct, Some(50), "the vectors are still counted");
    // off: no rows, no overflow
    let mut c = collector(false, 0);
    for b in &boxes {
        c.push(b);
    }
    let got = c.finish(false);
    assert!(got.rows.is_none() && !got.overflow);
    assert_eq!(got.distinct, Some(50));
    // the hashes have a budget of their own: past it the count is «не посчитано», the rows stay
    let mut c = Collector::new(Some(10), Some(1000), Arc::new(Budget::default()));
    for b in &boxes {
        c.push(b);
    }
    let got = c.finish(true);
    assert_eq!(got.distinct, None);
    assert_eq!(got.rows.unwrap().nets.len(), 50);
    // not counting at all: no hash is made
    let mut c = Collector::new(None, Some(1000), Arc::new(Budget::default()));
    for b in &boxes {
        c.push(b);
    }
    assert_eq!(c.finish(true).distinct, None);
}
