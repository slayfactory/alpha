//! Tests of the generator of the critic's null (`signull.rs`): what a draw is (the same count per stratum, a subset of the pool, uniform, the same on every call), how the pools of a mask action and of a
//! rule action are made from a window, and how the donor timer of a rule is chosen. The walks of the drawn columns against hand-made physical flags are in `mask/tests.rs`.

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

fn pool_of(items: &[(u32, u8)], need: &[(u8, u32)]) -> Pool {
    let mut p = Pool {
        items: items.to_vec(),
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
        for i in taken(&p, draw_seed(1112, d, 0, 0)) {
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
            let t = taken(&p, draw_seed(1112, d, 0, 0));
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
fn the_seed_depends_on_draw_window_and_action() {
    let s = [
        draw_seed(1, 0, 0, 0),
        draw_seed(1, 1, 0, 0),
        draw_seed(1, 0, 1, 0),
        draw_seed(1, 0, 0, 1),
        draw_seed(2, 0, 0, 0),
    ];
    for i in 0..s.len() {
        for j in 0..i {
            assert_ne!(s[i], s[j]);
        }
    }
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
    assert_eq!(
        p.items,
        vec![(0, 0), (1, 0), (3, 1), (4, 1), (5, 255), (6, 255)]
    );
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
        q.items.iter().map(|x| x.0).collect::<Vec<_>>(),
        vec![0, 4, 5]
    );
    assert_eq!((q.need[0], q.need[5]), (1, 1));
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
