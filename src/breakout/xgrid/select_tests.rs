//! Tests of the walk-forward selection helper (TK-1108).

use super::super::out::{key_total, Dump, GridKey, GridSpec, Sink, VarOut};
use super::*;

fn panel(rows: &[&[i32]]) -> MemPanel {
    MemPanel::from_rows(&rows.iter().map(|r| r.to_vec()).collect::<Vec<_>>())
}

/// A: strong early and a crash in month 3; B: flat; C: steady and a crash in the last month.
fn three() -> MemPanel {
    panel(&[
        &[10, 10, 10, -50, 10, 10],
        &[1, 1, 1, 1, 1, 1],
        &[5, 5, 5, 5, 5, -100],
    ])
}

fn cfg(months: usize, window: Window, rule: Rule) -> WfCfg {
    WfCfg {
        months,
        window,
        rule,
        min_train: 3,
        null_draws: 0,
        seed: 7,
        threads: 1,
    }
}

#[test]
fn expanding_window_known_answer() {
    let r = walk_forward(&three(), &cfg(6, Window::Expanding, Rule::Total)).unwrap();
    assert_eq!(r.folds.len(), 3);
    // training months 0..2 -> A (30), test month 3 = -50; B (1) and C (5) are above it
    let f = &r.folds[0];
    assert_eq!(
        (f.train_lo, f.train_hi, f.test_month, f.trial),
        (0, 2, 3, 0)
    );
    assert_eq!(
        (f.train_sum, f.test_net, f.test_above, f.n_trials),
        (30, -50, 2, 3)
    );
    // 0..3 -> A -20, B 4, C 20: C; test month 4 = 5, only A (10) is above
    let f = &r.folds[1];
    assert_eq!(
        (f.train_lo, f.train_hi, f.test_month, f.trial),
        (0, 3, 4, 2)
    );
    assert_eq!((f.train_sum, f.test_net, f.test_above), (20, 5, 1));
    // 0..4 -> A -10, B 5, C 25: C; test month 5 = -100, A and B are above it
    let f = &r.folds[2];
    assert_eq!(
        (f.trial, f.train_sum, f.test_net, f.test_above),
        (2, 25, -100, 2)
    );
    let (n, pos, neg, zero, sum) = r.oos_counts();
    assert_eq!((n, pos, neg, zero, sum), (3, 1, 2, 0, -145));
    assert!(r.folds.iter().all(|f| f.null.is_none()));
}

#[test]
fn rolling_window_known_answer() {
    let r = walk_forward(&three(), &cfg(6, Window::Rolling(3), Rule::Total)).unwrap();
    assert_eq!(r.folds.len(), 3);
    // window 1..3: A 10+10-50 = -30, B 3, C 15 -> C
    let f = &r.folds[1];
    assert_eq!(
        (f.train_lo, f.train_hi, f.trial, f.train_sum, f.test_net),
        (1, 3, 2, 15, 5)
    );
    // window 2..4: A -30, B 3, C 15 -> C
    let f = &r.folds[2];
    assert_eq!(
        (f.train_lo, f.train_hi, f.trial, f.train_sum, f.test_net),
        (2, 4, 2, 15, -100)
    );
}

#[test]
fn rules_choose_differently() {
    // X: one great month and two small minuses; Y: three small plus months
    let p = panel(&[&[100, -10, -10, 7], &[5, 5, 5, 6]]);
    let total = walk_forward(&p, &cfg(4, Window::Expanding, Rule::Total)).unwrap();
    let up = walk_forward(&p, &cfg(4, Window::Expanding, Rule::MonthsUpThenTotal)).unwrap();
    assert_eq!(
        total.folds[0].trial, 0,
        "X has the larger sum (80 against 15)"
    );
    assert_eq!(
        up.folds[0].trial, 1,
        "Y has 3 months at or above 0 against 1"
    );
    assert_eq!(
        up.folds[0].train_sum, 15,
        "the training sum is the plain sum of the nets"
    );
}

#[test]
fn a_tie_goes_to_the_first_row() {
    let p = panel(&[&[1, 2, 3, 4], &[1, 2, 3, 4], &[0, 0, 0, 0]]);
    let r = walk_forward(&p, &cfg(4, Window::Expanding, Rule::Total)).unwrap();
    assert_eq!(r.folds[0].trial, 0);
    assert_eq!(r.folds[0].test_above, 0);
}

#[test]
fn month_lines_are_counts() {
    let r = walk_forward(&three(), &cfg(6, Window::Expanding, Rule::Total)).unwrap();
    let m3 = &r.by_month[3];
    assert_eq!(
        (m3.n, m3.pos, m3.neg, m3.zero, m3.best, m3.worst),
        (3, 2, 1, 0, 5, -50)
    );
    assert!(r
        .by_month
        .iter()
        .all(|m| m.n == 3 && m.pos + m.neg + m.zero == m.n));
    assert_eq!(r.by_month.len(), 6);
}

#[test]
fn a_record_standing_for_several_variants_counts_that_many_times() {
    let rec = |trial: u64, cells: u64, nets: [i32; 6]| {
        let mut v = VarOut {
            trial,
            cells,
            ..VarOut::default()
        };
        v.net[..6].copy_from_slice(&nets);
        v
    };
    // the same three variants as `three()`, with 4, 1 and 2 variants behind them
    let p = MemPanel::from_recs(&[
        rec(100, 4, [10, 10, 10, -50, 10, 10]),
        rec(200, 1, [1, 1, 1, 1, 1, 1]),
        rec(300, 2, [5, 5, 5, 5, 5, -100]),
    ]);
    let r = walk_forward(&p, &cfg(6, Window::Expanding, Rule::Total)).unwrap();
    assert_eq!((r.n_trials, r.rows), (7, 3));
    let f = &r.folds[0];
    assert_eq!((f.trial, f.cells, f.n_trials), (100, 4, 7));
    assert_eq!(
        f.test_above, 3,
        "B (1 variant) and C (2 variants) are above A's -50"
    );
    let m3 = &r.by_month[3];
    assert_eq!((m3.n, m3.pos, m3.neg), (7, 3, 4));
    let text = render(&r, &month_labels(6), "u");
    assert!(
        text.contains("100 (x4)") && text.contains("3 of 7"),
        "{text}"
    );
}

#[test]
fn bad_configs_are_errors() {
    let p = three();
    assert!(walk_forward(&p, &cfg(1, Window::Expanding, Rule::Total)).is_err());
    assert!(
        walk_forward(&p, &cfg(7, Window::Expanding, Rule::Total)).is_err(),
        "more months than the panel has"
    );
    assert!(
        walk_forward(&p, &cfg(3, Window::Expanding, Rule::Total)).is_err(),
        "no fold after 3 training months"
    );
    assert!(
        walk_forward(&p, &cfg(6, Window::Rolling(2), Rule::Total)).is_err(),
        "window shorter than min_train"
    );
    assert!(walk_forward(&panel(&[]), &cfg(6, Window::Expanding, Rule::Total)).is_err());
}

#[test]
fn permutations_are_valid_and_reproducible() {
    for d in 0..50 {
        let mut p = perm(17, 3, d);
        assert_eq!(perm(17, 3, d), p, "same seed and draw, same order");
        p.sort_unstable();
        assert_eq!(p, (0..17).collect::<Vec<_>>());
    }
    assert_ne!(perm(17, 3, 0), perm(17, 3, 1));
    assert_ne!(perm(17, 3, 0), perm(17, 4, 0));
}

/// 60 noise variants and one regime variant: +100 in the first 6 months, -100 in the next 6.
fn regime_panel() -> MemPanel {
    let mut st = 99u64;
    let mut rows: Vec<Vec<i32>> = (0..60)
        .map(|_| {
            (0..12)
                .map(|_| {
                    st = st
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    ((st >> 33) % 101) as i32 - 50
                })
                .collect()
        })
        .collect();
    rows[7] = (0..12).map(|m| if m < 6 { 100 } else { -100 }).collect();
    MemPanel::from_rows(&rows)
}

#[test]
fn null_line_counts_and_ranges() {
    let mut c = cfg(12, Window::Expanding, Rule::Total);
    c.null_draws = 200;
    let r = walk_forward(&regime_panel(), &c).unwrap();
    let f0 = &r.folds[0];
    assert_eq!(
        f0.trial, 7,
        "the regime variant wins the first three months"
    );
    assert_eq!(f0.train_sum, 300);
    let n = f0.null.as_ref().unwrap();
    assert_eq!(n.draws, 200);
    assert!(n.train_lo5 <= n.train_hi95 && n.test_lo5 <= n.test_hi95);
    assert!(n.train_ge <= 200 && n.test_ge <= 200);
    // three months in a row at +100 are rare in a shuffled order (6 of 12 months are +100): a minority of draws reach 300
    assert!(
        n.train_ge < 70,
        "draws at or above the observed training sum: {}",
        n.train_ge
    );
    // every fold has a null line with the same draw count
    assert!(r
        .folds
        .iter()
        .all(|f| f.null.as_ref().is_some_and(|x| x.draws == 200)));
}

#[test]
fn null_does_not_depend_on_the_thread_count() {
    let mut c = cfg(12, Window::Rolling(4), Rule::MonthsUpThenTotal);
    c.null_draws = 64;
    let a = walk_forward(&regime_panel(), &c).unwrap();
    c.threads = 5;
    let b = walk_forward(&regime_panel(), &c).unwrap();
    assert_eq!(a.folds, b.folds);
}

#[test]
fn fixed_point_text() {
    assert_eq!(fmt_fx(0), "0.0000");
    assert_eq!(fmt_fx(-5), "-0.0005");
    assert_eq!(fmt_fx(12345), "1.2345");
    assert_eq!(fmt_fx(-10_000), "-1.0000");
}

#[test]
fn printed_text_has_no_mean_median_or_average() {
    let mut c = cfg(12, Window::Expanding, Rule::Total);
    c.null_draws = 20;
    let r = walk_forward(&regime_panel(), &c).unwrap();
    let text = render(&r, &month_labels(12), "cents of the deposit");
    let low = text.to_lowercase();
    for w in ["mean", "median", "average", "avg"] {
        assert!(!low.contains(w), "`{w}` in the printed report:\n{text}");
    }
    for h in FOLD_HEAD.iter().chain(MONTH_HEAD.iter()) {
        assert!(!h.is_empty());
        assert!(text.contains(h), "header `{h}` is printed");
    }
    assert!(
        text.contains("of 60"),
        "counts against the trial count:\n{text}"
    );
    // without a null the line says so
    let r0 = walk_forward(&regime_panel(), &cfg(12, Window::Expanding, Rule::Total)).unwrap();
    assert!(render(&r0, &[], "u").contains("not counted"));
}

fn grid_of(n: u64) -> GridSpec {
    GridSpec {
        keys: vec![GridKey {
            name: "k".into(),
            values: (0..n).map(|i| i.to_string()).collect(),
        }],
    }
}

fn dump_of(name: &str, recs: &[VarOut], upto: usize) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("xgrid-select-test-{}-{name}", std::process::id()));
    let dump = Dump::create(&path, &grid_of(recs.len() as u64), "select test").unwrap();
    let sink = Sink::new(key_total, 0, Some(dump));
    let mut h = sink.handle();
    for r in &recs[..upto] {
        h.push(r);
    }
    drop(h);
    let _ = sink.finish().unwrap();
    path
}

fn recs() -> Vec<VarOut> {
    (0..30u64)
        .map(|t| {
            let mut v = VarOut {
                trial: t,
                cells: 1 + t % 3,
                ..VarOut::default()
            };
            for (m, x) in v.net.iter_mut().enumerate() {
                *x = ((t * 7 + m as u64 * 13 + t * m as u64) % 41) as i32 - 20;
            }
            v.fill_month_stats();
            v
        })
        .collect()
}

#[test]
fn a_dump_panel_gives_the_same_report_as_memory() {
    let rs = recs();
    let path = dump_of("full.xgo", &rs, rs.len());
    let rd = DumpReader::open(&path).unwrap();
    let dp = DumpPanel::new(&rd).unwrap();
    let mut c = cfg(17, Window::Expanding, Rule::Total);
    c.null_draws = 30;
    let a = walk_forward(&dp, &c).unwrap();
    let b = walk_forward(&MemPanel::from_recs(&rs), &c).unwrap();
    assert_eq!(a.folds, b.folds);
    assert_eq!(a.by_month, b.by_month);
    assert_eq!(a.n_trials, rs.iter().map(|r| r.cells).sum::<u64>());
    assert_eq!(a.rows, 30);
    drop(rd);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn an_incomplete_dump_is_not_a_panel() {
    let rs = recs();
    let path = dump_of("part.xgo", &rs, 20);
    let rd = DumpReader::open(&path).unwrap();
    let err = DumpPanel::new(&rd).err().expect("refused").to_string();
    assert!(err.contains("20 of 30"), "{err}");
    drop(rd);
    std::fs::remove_file(&path).unwrap();
}
