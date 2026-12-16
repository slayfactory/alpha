//! Tests of the generator of the critic's null (`signull.rs`): what a draw is (the same count per stratum, a subset of the pool, uniform, the same on every call, one number per row shared by the cells), how
//! the pools of a mask action and of a rule action are made from a window, how the donor timer of a rule is chosen, the labels of a cell, the blind sample and the blocks. The walks of the drawn columns against
//! hand-made physical flags, and the runs of the whole null on sweeps, are in `mask/tests.rs`.

use super::*;
use crate::breakout::xgrid::table::{Sig, Table};

/// A window of `n` rows with `lot_lo` 0 (rows the evaluator takes), buckets given.
fn view(buckets: &[u8]) -> View {
    let sigs = vec![
        Sig {
            lot_lo: 0,
            ..Sig::default()
        };
        buckets.len()
    ];
    let mut v = View::new(Table {
        sigs,
        ..Table::default()
    });
    v.bucket = buckets.to_vec();
    v
}

/// A pool of `(id, stratum)` items whose table row is the id.
fn pool_of(items: &[(u32, u8)], need: &[(u8, u32)]) -> Pool {
    let mut p = Pool {
        items: items
            .iter()
            .map(|&(id, s)| Item { id, row: id, s })
            .collect(),
        ..Pool::default()
    };
    for &(_, s) in items {
        p.pool[usize::from(s)] += 1;
    }
    for &(s, n) in need {
        p.need[usize::from(s)] = n;
    }
    p
}

fn taken(p: &Pool, seed: u64) -> Vec<u32> {
    let mut t = Vec::new();
    p.draw(seed, |i| t.push(i));
    t
}

#[test]
fn a_draw_takes_the_same_count_in_every_stratum_from_the_pool_once() {
    // strata 0, 3 and 255 interleaved; 40 rows, the item ids are not the positions
    let items: Vec<(u32, u8)> = (0..40u32)
        .map(|i| (i * 3 + 1, [0u8, 3, 255, 0, 3][i as usize % 5]))
        .collect();
    let p = pool_of(&items, &[(0, 5), (3, 2), (255, 8)]);
    for seed in 0..200u64 {
        let t = taken(&p, seed);
        assert_eq!(t, taken(&p, seed), "the same seed gives the same subset");
        let mut by = [0u32; STRATA];
        for i in &t {
            let (_, s) = items
                .iter()
                .find(|x| x.0 == *i)
                .expect("an item of the pool");
            by[usize::from(*s)] += 1;
        }
        assert_eq!((by[0], by[3], by[255]), (5, 2, 8), "seed {seed}");
        assert!(
            t.windows(2).all(|w| w[0] < w[1]),
            "taken in pool order, none twice"
        );
    }
    assert_ne!(taken(&p, 1), taken(&p, 2));
}

#[test]
fn every_row_of_a_stratum_is_equally_likely() {
    // one stratum of 10 rows, 3 taken, 30 000 draws: each row about 9000 times (σ ≈ 79)
    let items: Vec<(u32, u8)> = (0..10u32).map(|i| (i, 7)).collect();
    let p = pool_of(&items, &[(7, 3)]);
    let mut hits = [0u32; 10];
    for d in 0..30_000u64 {
        for i in taken(&p, draw_seed(1112, d, 0)) {
            hits[i as usize] += 1;
        }
    }
    for (i, &h) in hits.iter().enumerate() {
        assert!(
            (8_600..=9_400).contains(&h),
            "row {i} taken {h} times of 30000"
        );
    }
    // pairs too: rows 0 and 1 together in 3·2/(10·9) = 1/15 of the draws (2000, σ ≈ 43)
    let both = (0..30_000u64)
        .filter(|&d| {
            let t = taken(&p, draw_seed(1112, d, 0));
            t.contains(&0) && t.contains(&1)
        })
        .count();
    assert!(
        (1_800..=2_200).contains(&both),
        "rows 0 and 1 together {both}"
    );
}

#[test]
fn a_stratum_the_pool_is_short_of_is_taken_whole() {
    let items: Vec<(u32, u8)> = (0..6u32).map(|i| (i, if i < 2 { 1 } else { 2 })).collect();
    let p = pool_of(&items, &[(1, 5), (2, 1), (9, 4)]);
    // the real action took 5 in stratum 1 (2 rows), 1 in 2 (4 rows) and 4 in 9 (no rows at all): short 3 + 4
    assert_eq!(p.short(), 3 + 4);
    let t = taken(&p, 9);
    assert_eq!(t.iter().filter(|&&i| i < 2).count(), 2);
    assert_eq!(t.iter().filter(|&&i| i >= 2).count(), 1);
}

#[test]
fn the_seed_depends_on_draw_and_window_and_the_number_on_the_row() {
    // F2: no action in the seed — the numbers are by (seed, draw, window, row), shared by every cell
    let s = [
        draw_seed(1, 0, 0),
        draw_seed(1, 1, 0),
        draw_seed(1, 0, 1),
        draw_seed(2, 0, 0),
    ];
    for i in 0..s.len() {
        for j in 0..i {
            assert_ne!(s[i], s[j]);
        }
    }
    // the number of a row is the row-th output of splitmix64 started at the base: counter based, any order
    let base = draw_seed(1112, 3, 2);
    let mut st = base;
    let stream: Vec<u64> = (0..50).map(|_| splitmix(&mut st)).collect();
    for r in (0..50u32).rev() {
        assert_eq!(number(base, r), stream[r as usize]);
    }
    assert_ne!(number(base, 7), number(draw_seed(1112, 4, 2), 7));
    assert_ne!(number(base, 7), number(base, 8));
}

/// TK-1117: the stream of a feature. Without a code identity and a column it is the run's seed (the rule axis draws as before); a code and a column each make another stream; the same ones the same.
#[test]
fn every_feature_has_its_own_stream_and_the_same_feature_the_same() {
    assert_eq!(stream_seed(1112, 0, ""), 1112);
    let a = stream_seed(1112, 5, "f1");
    assert_eq!(a, stream_seed(1112, 5, "f1"));
    let others = [
        stream_seed(1112, 5, "f2"),
        stream_seed(1112, 6, "f1"),
        stream_seed(1112, 0, "f1"),
        stream_seed(1112, 5, ""),
        stream_seed(1113, 5, "f1"),
        1112,
    ];
    for (i, &o) in others.iter().enumerate() {
        assert_ne!(a, o, "{i}");
    }
    // 56 features (one code each, one column name): 56 different streams
    let mut seen: Vec<u64> = (1..=56u64).map(|c| stream_seed(1112, c, "f")).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 56);
}

/// TK-1117: the draws of two features are independent, the draws of one feature at its two ends are not the same set. A pool of 40 rows, 8 taken: two independent draws share 8 × 8 / 40 = 1.6 rows on
/// average (a shared stream shares all 8), and the draw of the low end of the column (`rev`) and the draw of the high end of the same numbers share none (8 + 8 <= 40).
#[test]
fn two_features_draw_independently_and_the_two_ends_of_a_column_do_not_overlap() {
    let items: Vec<(u32, u8)> = (0..40).map(|i| (i, 0)).collect();
    let p = pool_of(&items, &[(0, 8)]);
    let mut q = pool_of(&items, &[(0, 8)]);
    q.rev = true;
    let (mut shared, mut same_col, mut ends) = (0usize, 0usize, 0usize);
    let n = 300u64;
    for d in 0..n {
        let fa = draw_seed(stream_seed(1112, 11, "f"), d, 0);
        let fb = draw_seed(stream_seed(1112, 12, "f"), d, 0);
        let (ta, tb) = (taken(&p, fa), taken(&p, fb));
        shared += ta.iter().filter(|x| tb.contains(x)).count();
        same_col += taken(&p, fa).iter().filter(|x| ta.contains(x)).count();
        let tq = taken(&q, fa);
        assert_eq!((ta.len(), tq.len()), (8, 8));
        ends += ta.iter().filter(|x| tq.contains(x)).count();
    }
    let mean = shared as f64 / n as f64;
    assert!(
        mean > 1.2 && mean < 2.0,
        "two features share {mean} rows of 8, 1.6 expected"
    );
    assert_eq!(
        same_col,
        8 * n as usize,
        "a feature drawn twice is the same subset"
    );
    assert_eq!(ends, 0, "the two ends of one stream overlap");
    // the rev draw is the 8 LARGEST numbers
    let base = draw_seed(stream_seed(1112, 11, "f"), 0, 0);
    let mut by_num: Vec<(u64, u32)> = (0..40u32).map(|r| (number(base, r), r)).collect();
    by_num.sort_unstable();
    let mut want: Vec<u32> = by_num[32..].iter().map(|x| x.1).collect();
    want.sort_unstable();
    assert_eq!(taken(&q, base), want);
}

/// A list of 8 rows: state 0 rows, a batch config's own dropped form (state 3 that the filter did not make), and rows the filter dropped.
fn filtered_view() -> View {
    let mut v = view(&[0, 0, 0, 1, 1, 1, 255, 255]);
    // row 2 is in the batch config's dropped form already; rows 1, 4 and 7 are the filter's drops; row 5 is not in the list (the config does not have it)
    v.masks = vec![vec![
        0 << 2,
        1 << 2 | 3,
        2 << 2 | 3,
        3 << 2,
        4 << 2 | 3,
        6 << 2,
        7 << 2 | 3,
    ]];
    let mut f = vec![0u64];
    for r in [1usize, 4, 7] {
        f[0] |= 1 << r;
    }
    v.filt = vec![f];
    v
}

#[test]
fn the_pool_of_a_filter_is_the_rows_it_could_have_dropped() {
    let v = filtered_view();
    let p = mask_pool(&v, 0);
    // the list positions of rows 0, 1, 3, 4, 6, 7 (row 2 was dropped by the batch config, row 5 is not listed)
    let got: Vec<(u32, u32, u8)> = p.items.iter().map(|x| (x.id, x.row, x.s)).collect();
    // (list position, table row, stratum)
    assert_eq!(
        got,
        vec![
            (0, 0, 0),
            (1, 1, 0),
            (3, 3, 1),
            (4, 4, 1),
            (5, 6, 255),
            (6, 7, 255)
        ]
    );
    // the rows the filter dropped, by table row
    assert_eq!(p.need_rows, vec![1, 4, 7]);
    assert_eq!((p.need[0], p.need[1], p.need[255]), (1, 1, 1));
    assert_eq!((p.pool[0], p.pool[1], p.pool[255]), (2, 2, 2));
    assert_eq!(p.short(), 0);
}

#[test]
fn a_drawn_list_is_the_batch_list_with_the_same_count_dropped() {
    let v = filtered_view();
    let p = mask_pool(&v, 0);
    let mut seen = std::collections::HashSet::new();
    for seed in 0..300u64 {
        let mut out = Vec::new();
        draw_list(&v, 0, &p, seed, &mut out);
        assert_eq!(out.len(), v.masks[0].len());
        // rows that are not in the pool are as the batch config has them
        assert_eq!(out[2], v.masks[0][2]);
        let dropped: Vec<usize> = (0..out.len())
            .filter(|&k| out[k] & 3 == 3 && k != 2)
            .collect();
        // one per stratum: rows {0, 1}, {3, 4}, {6, 7} (list positions 0/1, 3/4, 5/6)
        let by = |lo: usize, hi: usize| dropped.iter().filter(|&&k| k >= lo && k <= hi).count();
        assert_eq!((by(0, 1), by(3, 4), by(5, 6)), (1, 1, 1), "seed {seed}");
        // the row ids are kept
        assert!(out.iter().zip(&v.masks[0]).all(|(a, b)| a >> 2 == b >> 2));
        seen.insert(dropped);
    }
    // 2 × 2 × 2 possible draws, all met
    assert_eq!(seen.len(), 8);
}

/// A rule «changes» a row here when it fires on it (rule column 0, timer column 1).
fn by_fire(v: &View) -> impl Fn(usize) -> (bool, bool) + '_ {
    move |r| {
        (
            v.rules.at(Some(0), r).is_some(),
            v.rules.at(Some(1), r).is_some(),
        )
    }
}

#[test]
fn a_rule_pool_counts_the_fires_and_the_timer_rows_by_stratum() {
    let mut v = view(&[0, 0, 0, 0, 5, 5, 5, 5]);
    let never = i64::MAX;
    // rule: fires on rows 0, 1, 4 (row 2 has a fire but no fill in the horizon); timer: rows 0, 1, 2, 3, 4, 5, 6 (not 7)
    v.rules.names = vec!["r".into(), "timer_ent_300s".into()];
    v.rules.fire = vec![
        vec![10, 11, 12, never, 14, never, never, never],
        vec![1, 2, 3, 4, 5, 6, 7, never],
    ];
    v.rules.fill_ms = vec![
        vec![20, 21, never, never, 24, never, never, never],
        vec![2, 3, 4, 5, 6, 7, 8, never],
    ];
    v.rules.fill_p = vec![
        vec![0; 8],
        vec![-100, -101, -102, -103, -104, -105, -106, 0],
    ];
    let p = rule_pool_by(&v, None, by_fire(&v));
    assert_eq!(p.items.len(), 7);
    assert_eq!((p.need[0], p.need[5]), (2, 1));
    assert_eq!((p.pool[0], p.pool[5]), (4, 3));
    // the entry list restricts the rows: rows 0, 4, 5 only
    v.masks = vec![vec![0 << 2, 4 << 2, 5 << 2 | 3]];
    let q = rule_pool_by(&v, Some(0), by_fire(&v));
    assert_eq!(
        q.items.iter().map(|x| x.id).collect::<Vec<_>>(),
        vec![0, 4, 5]
    );
    assert_eq!((q.need[0], q.need[5]), (1, 1));
    assert_eq!(q.need_rows, vec![0, 4]);
    assert_eq!(p.need_rows, vec![0, 1, 4]);
    // a draw: the timer's triple on the drawn rows, never elsewhere
    for seed in 0..20u64 {
        let (f, m, pr) = draw_rule(&v, 1, &p, Some(seed));
        let on: Vec<usize> = (0..8).filter(|&r| f[r] != never).collect();
        assert_eq!(on.iter().filter(|&&r| r < 4).count(), 2);
        assert_eq!(on.iter().filter(|&&r| r >= 4).count(), 1);
        for r in 0..8 {
            if on.contains(&r) {
                assert_eq!(
                    (f[r], m[r], pr[r]),
                    (
                        v.rules.fire[1][r],
                        v.rules.fill_ms[1][r],
                        v.rules.fill_p[1][r]
                    )
                );
            } else {
                assert_eq!((f[r], m[r], pr[r]), (never, never, 0));
            }
        }
    }
    // the twin: the timer on every pool row
    let (f, _, _) = draw_rule(&v, 1, &p, None);
    assert_eq!(f.iter().filter(|&&x| x != never).count(), 7);
}

#[test]
fn the_donor_is_the_timer_nearest_to_the_median_age_of_the_rule() {
    let mut v = view(&[0; 9]);
    let ent: Vec<i64> = (0..9).map(|i| 1_000 * i).collect();
    let col = |age_s: i64| -> Vec<i64> { ent.iter().map(|e| e + age_s * 1000).collect() };
    let ages = [250i64, 260, 270, 280, 290, 400, 1_000, 3_000, 3_500];
    v.rules.names = vec![
        "timer_ent_30s".into(),
        "r".into(),
        "timer_ent_300s".into(),
        "timer_ent_3600s".into(),
        "timer_sig_60s".into(),
    ];
    v.rules.fire = vec![
        col(30),
        ent.iter().zip(&ages).map(|(e, a)| e + a * 1000).collect(),
        col(300),
        col(3600),
        col(60),
    ];
    v.rules.fill_ms = v
        .rules
        .fire
        .iter()
        .map(|f| f.iter().map(|x| x + 4).collect())
        .collect();
    v.rules.fill_p = vec![vec![0; 9]; 5];
    // the median age of the rule is 290 s: the 300 s timer, not the 30 s one; `timer_sig_*` is not a donor
    let (i, age) = donor_of(std::slice::from_ref(&v), 1, None).expect("a donor");
    assert_eq!(
        (v.rules.names[i].as_str(), age),
        ("timer_ent_300s", 300_000)
    );
    // a rule that fires at about 2000 s: the 3600 s timer (|3600 − 2000| < |300 − 2000|)
    v.rules.fire[1] = ent.iter().map(|e| e + 2_000_000).collect();
    let (i, _) = donor_of(std::slice::from_ref(&v), 1, None).expect("a donor");
    assert_eq!(v.rules.names[i], "timer_ent_3600s");
    // a rule that never fires, or no timer column: no donor
    let fires = std::mem::replace(&mut v.rules.fire[1], vec![i64::MAX; 9]);
    assert!(donor_of(std::slice::from_ref(&v), 1, None).is_none());
    v.rules.fire[1] = fires;
    for k in [0usize, 2, 3] {
        v.rules.names[k] = format!("other{k}");
    }
    assert!(donor_of(std::slice::from_ref(&v), 1, None).is_none());
}

// ───────────── TK-1114 part N: F1 labels, F2 numbers shared by the cells, F3 the blind sample, the blocks ─────────────

fn cell_res(short: u64, degenerate: bool) -> CellRes {
    CellRes {
        rank: 1,
        id: 0,
        describe: String::new(),
        action: String::new(),
        key: 0,
        real: 0.0,
        null: vec![1.0, 2.0],
        by_draw: vec![2.0, 1.0],
        ge: 1,
        short,
        degenerate,
        need: 0,
        pool: 0,
        twin: None,
    }
}

#[test]
fn a_cell_is_labelled_short_or_degenerate_beside_its_p() {
    // F1: the label is part of the result, never a bare «done»
    assert_eq!(cell_res(0, false).label(), "ok");
    assert_eq!(cell_res(3, false).label(), "short 3");
    assert_eq!(cell_res(0, true).label(), "degenerate");
    assert_eq!(cell_res(4, true).label(), "short 4, degenerate");
    let sn = SigNull {
        draws: 2,
        seed: 1,
        cells: vec![cell_res(3, false), cell_res(0, true), cell_res(0, false)],
        best_null: vec![1.0, 2.0],
        status: "done, 1 of 3 cells short, 1 degenerate".to_string(),
        ..SigNull::default()
    };
    assert_eq!((sn.n_short(), sn.n_degenerate()), (1, 1));
    let t = sn.text();
    assert!(
        t.contains("[short 3]") && t.contains("[degenerate]") && t.contains("[ok]"),
        "{t}"
    );
    assert!(t.contains("best of 3 cells (1 short, 1 degenerate)"), "{t}");
    let j = sn.to_json();
    assert_eq!(j["cells"][0]["label"], "short 3");
    assert_eq!(j["cells"][1]["degenerate"], true);
    assert_eq!(j["cells_short"], 1);
    assert_eq!(j["best_of_cells"]["cells_degenerate"], 1);
}

#[test]
fn the_stats_of_the_pools_of_an_action_become_the_label_of_its_cells() {
    // a rule that changes 13 signals of stratum 1 where its timer changes 8: short 5 (the pool has no room), and the other strata have a choice
    let items: Vec<(u32, u8)> = (0..24u32).map(|i| (i, (i % 3) as u8)).collect();
    let short = pool_of(&items, &[(0, 3), (1, 13), (2, 2)]);
    let st = stat_of(std::slice::from_ref(&short));
    assert_eq!(
        (st.short, st.need, st.pool, st.degenerate),
        (5, 18, 24, false)
    );
    // two windows: one short, one with the pool equal to need everywhere (the whole pool, no freedom) — the action is degenerate only when every window is
    let whole = pool_of(&items, &[(0, 8), (1, 8), (2, 8)]);
    let st2 = stat_of(&[short.clone(), whole.clone()]);
    assert_eq!((st2.short, st2.degenerate), (5, false));
    assert!(stat_of(&[whole.clone(), whole]).degenerate);
    let mut c = cell_res(st.short, st.degenerate);
    assert_eq!(c.label(), "short 5");
    (c.short, c.degenerate) = (0, stat_of(&[pool_of(&items, &[(1, 8)])]).degenerate);
    // only stratum 1 is asked for (all 8 of it): the other strata take none — no freedom
    assert_eq!(c.label(), "degenerate");
}

#[test]
fn a_draw_with_no_freedom_is_degenerate() {
    let items: Vec<(u32, u8)> = (0..12u32).map(|i| (i, (i % 3) as u8)).collect();
    // the pool equals need in every stratum (the timer judged against itself): the same subset every draw
    let same = pool_of(&items, &[(0, 4), (1, 4), (2, 4)]);
    assert!(same.degenerate());
    assert_eq!(taken(&same, 1), taken(&same, 2));
    // none taken in a stratum, whole stratum taken (short): no freedom either
    assert!(pool_of(&items, &[(0, 0), (1, 9), (2, 0)]).degenerate());
    assert_eq!(pool_of(&items, &[(0, 0), (1, 9), (2, 0)]).short(), 5);
    // one stratum with a choice is enough
    assert!(!pool_of(&items, &[(0, 4), (1, 4), (2, 2)]).degenerate());
    // an empty pool and nothing taken
    assert!(Pool::default().degenerate());
}

/// The value of a row for the statistic of the shared-numbers tests: positive, not the same on neighbours.
fn val(r: u32) -> f64 {
    1.0 + f64::from((r * 7919 + 13) % 101) / 50.0
}

#[test]
fn cells_see_the_same_number_on_the_same_row() {
    // F2: a pool is by cell, the numbers are by row. Pools P ⊂ Q in one stratum with the same need: a row Q takes that lies in P is taken by P
    let q_rows: Vec<u32> = (0..60).collect();
    let p_rows: Vec<u32> = (0..60).filter(|r| r % 3 != 1).collect();
    let make = |rows: &[u32], need: u32| {
        pool_of(
            &rows.iter().map(|&r| (r, 4u8)).collect::<Vec<_>>(),
            &[(4, need)],
        )
    };
    for d in 0..100u64 {
        let base = draw_seed(1112, d, 0);
        let (q, p) = (make(&q_rows, 12), make(&p_rows, 12));
        let (tq, tp) = (taken_at(&q, base), taken_at(&p, base));
        assert_eq!((tq.len(), tp.len()), (12, 12));
        for r in &tq {
            if p_rows.contains(r) {
                assert!(
                    tp.contains(r),
                    "draw {d}: row {r} is in both pools, taken by Q only"
                );
            }
        }
        // the same pool, a larger need: the smaller draw is inside the larger one
        let (small, large) = (make(&q_rows, 7), make(&q_rows, 19));
        let (ts, tl) = (taken_at(&small, base), taken_at(&large, base));
        assert!(ts.iter().all(|r| tl.contains(r)), "draw {d}: nested");
        // another window's stream is another subset
        assert_ne!(tq, taken_at(&q, draw_seed(1112, d, 1)));
    }
}

#[test]
fn a_draw_from_the_numbers_made_once_is_the_draw_of_the_stream() {
    // the run makes the numbers of a (draw, window) once for every cell (`numbers`) and keeps a scratch buffer: the same subsets as the draw that computes them row by row
    let items: Vec<(u32, u8)> = (0..120u32)
        .map(|i| (i * 2, [1u8, 4, 4, 9][i as usize % 4]))
        .collect();
    let p = pool_of(&items, &[(1, 7), (4, 11), (9, 40)]);
    let (mut nums, mut scratch) = (Vec::new(), Vec::new());
    for d in 0..60u64 {
        let base = draw_seed(5, d, (d % 3) as usize);
        numbers(base, 300, &mut nums);
        assert_eq!(nums.len(), 300);
        assert!((0..300u32).all(|r| nums[r as usize] == number(base, r)));
        let mut t = Vec::new();
        p.draw_by(|r| nums[r as usize], &mut scratch, |i| t.push(i));
        assert_eq!(t, taken(&p, base), "draw {d}");
    }
}

fn taken_at(p: &Pool, base: u64) -> Vec<u32> {
    let mut t = Vec::new();
    p.draw(base, |i| t.push(i));
    t
}

/// The p of the best of eight neighbour cells (pools of 200 rows that differ by one row each, 10 signals drawn) with shared numbers and with a stream per cell (the generator of part D): with the real score of
/// every cell at the median of its own draws, the per-cell p is one half, and the best of eight is about one half when the draws are nearly the same objects and 1 − 0.5⁸ when they are independent.
#[test]
fn the_best_of_eight_neighbour_cells_is_not_the_best_of_eight_independent_trials() {
    let cells: Vec<Pool> = (0..8u32)
        .map(|i| {
            let items: Vec<(u32, u8)> = (0..200u32).filter(|&r| r != i).map(|r| (r, 2u8)).collect();
            pool_of(&items, &[(2, 10)])
        })
        .collect();
    let score = |p: &Pool, base: u64| -> f64 { taken_at(p, base).iter().map(|&r| val(r)).sum() };
    let draws = 600u64;
    let mut best_p = [0.0f64; 2];
    for (mode, bp) in best_p.iter_mut().enumerate() {
        // mode 0: shared numbers (window 0 for every cell); mode 1: a stream per cell (the window index stands in for part D's key)
        let sc: Vec<Vec<f64>> = (0..8)
            .map(|i| {
                (0..draws)
                    .map(|d| score(&cells[i], draw_seed(7, d, if mode == 0 { 0 } else { i })))
                    .collect()
            })
            .collect();
        let real: Vec<f64> = sc
            .iter()
            .map(|v| {
                let mut w = v.clone();
                w.sort_by(f64::total_cmp);
                w[w.len() / 2]
            })
            .collect();
        let best_real = real.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let ge = (0..draws as usize)
            .filter(|&d| sc.iter().map(|v| v[d]).fold(f64::NEG_INFINITY, f64::max) >= best_real)
            .count();
        *bp = (1 + ge) as f64 / (draws + 1) as f64;
    }
    assert!(
        (0.4..=0.7).contains(&best_p[0]),
        "shared: best of 8 p {}",
        best_p[0]
    );
    assert!(best_p[1] > 0.95, "independent: best of 8 p {}", best_p[1]);
}

#[test]
fn a_sample_is_allocated_to_the_strata_in_proportion_to_their_sizes() {
    assert_eq!(allocate(&[50, 30, 20], 10), vec![5, 3, 2]);
    // remainders: 7 of 3 equal strata is 3, 2, 2 (the larger remainder to the earlier stratum)
    assert_eq!(allocate(&[9, 9, 9], 7), vec![3, 2, 2]);
    assert_eq!(allocate(&[1, 1, 100], 2).iter().sum::<u64>(), 2);
    // more than the population: everything
    assert_eq!(allocate(&[4, 5], 100), vec![4, 5]);
    assert_eq!(allocate(&[4, 5], 9), vec![4, 5]);
    for k in 0..=40u64 {
        let sizes = [13u64, 7, 1, 19];
        let n = allocate(&sizes, k);
        assert_eq!(n.iter().sum::<u64>(), k.min(40), "k {k}");
        assert!(n.iter().zip(&sizes).all(|(a, b)| a <= b), "k {k}: {n:?}");
    }
}

#[test]
fn floyd_draws_distinct_numbers_uniformly_and_by_the_seed() {
    let mut hits = [0u32; 20];
    for seed in 0..4_000u64 {
        let mut st = seed;
        let v = floyd(20, 5, &mut st);
        assert_eq!(v.len(), 5);
        assert!(v.windows(2).all(|w| w[0] < w[1]) && v.iter().all(|&x| x < 20));
        for x in v {
            hits[x as usize] += 1;
        }
        let mut again = seed;
        assert_eq!(floyd(20, 5, &mut again), floyd(20, 5, &mut { seed }));
    }
    // each of the 20 numbers in a quarter of the 4000 draws (1000, σ ≈ 27)
    assert!(hits.iter().all(|&h| (880..=1120).contains(&h)), "{hits:?}");
    // all of them
    let mut st = 1;
    assert_eq!(floyd(6, 6, &mut st), vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn actions_go_in_blocks_that_fit_the_memory() {
    // (pool bytes, bytes of one draw): everything fits — one block with every draw at once
    let cost = [(100u64, 10u64), (100, 10), (100, 10)];
    assert_eq!(plan_blocks(&cost, 50, 10_000), vec![(vec![0, 1, 2], 50)]);
    // 1500 bytes: pools 300 + 50 draws × 30 = 1800 do not fit; two actions (200 + 50 × 20 = 1200) do
    assert_eq!(
        plan_blocks(&cost, 50, 1_500),
        vec![(vec![0, 1], 50), (vec![2], 50)]
    );
    // one action does not fit with every draw: its draws go in chunks, at least one draw
    let b = plan_blocks(&[(100, 40)], 50, 500);
    assert_eq!(b, vec![(vec![0], 10)]);
    let b = plan_blocks(&[(100, 4_000)], 50, 500);
    assert_eq!(b, vec![(vec![0], 1)]);
    // every action in some block, in order
    let many: Vec<(u64, u64)> = (0..9).map(|i| (10 + i, 5 + i)).collect();
    let b = plan_blocks(&many, 20, 600);
    assert_eq!(
        b.iter().flat_map(|x| x.0.clone()).collect::<Vec<_>>(),
        (0..9).collect::<Vec<_>>()
    );
    assert!(b.len() > 1);
}
