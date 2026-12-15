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
        base_row: None,
        reverse: false,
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
    assert_eq!(
        r.folds[0].ties, 2,
        "two records share the best training score"
    );
    assert_eq!(
        r.folds[0].train_best, 3,
        "the best training month of the pick"
    );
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
    MemPanel::from_rows(&regime_rows())
}

fn regime_rows() -> Vec<Vec<i32>> {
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
    rows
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

#[test]
fn reversed_walk_known_answer() {
    let mut c = cfg(6, Window::Expanding, Rule::Total);
    c.reverse = true;
    let r = walk_forward(&three(), &c).unwrap();
    assert_eq!(r.folds.len(), 3);
    // training months 5, 4, 3 (A -30, B 3, C -90) -> B, test month 2 (B = 1); then 5..2 -> B, test month 1; 5..1 -> B, test month 0
    let f = &r.folds[0];
    assert_eq!(
        (f.train_lo, f.train_hi, f.test_month, f.trial),
        (3, 5, 2, 1)
    );
    assert_eq!((f.train_sum, f.test_net, f.test_above), (3, 1, 2));
    let f = &r.folds[1];
    assert_eq!(
        (f.train_lo, f.train_hi, f.test_month, f.train_sum),
        (2, 5, 1, 4)
    );
    let f = &r.folds[2];
    assert_eq!(
        (
            f.train_lo,
            f.train_hi,
            f.test_month,
            f.train_sum,
            f.test_net
        ),
        (1, 5, 0, 5, 1)
    );
    let text = render(&r, &month_labels(6), "u");
    assert!(text.contains("REVERSED"), "{text}");
}

#[test]
fn differences_to_the_base_are_counted_with_ties_apart() {
    // base = B (flat 1): the picks of `three()` are A (test -50), C (5), C (-100)
    let mut c = cfg(6, Window::Expanding, Rule::Total);
    c.base_row = Some(1);
    let r = walk_forward(&three(), &c).unwrap();
    let ds: Vec<Option<i32>> = r.folds.iter().map(|f| f.delta).collect();
    assert_eq!(ds, vec![Some(-51), Some(4), Some(-101)]);
    assert_eq!(r.folds[0].base_test, Some(1));
    let d = r.delta_counts(10).unwrap();
    assert_eq!((d.folds, d.pos, d.zero, d.neg), (3, 1, 0, 2));
    assert_eq!((d.sum, d.sum_without_best), (-148, -152));
    assert_eq!(d.null_hits, None, "no null drawn");
    // a pick equal to the base is a tie, not a success
    let p = panel(&[&[1, 2, 3, 4], &[1, 2, 3, 4], &[0, 0, 0, 0]]);
    let r = walk_forward(&p, &c_with_base(4, 1)).unwrap();
    let d = r.delta_counts(10).unwrap();
    assert_eq!((d.pos, d.zero, d.neg), (0, 1, 0));
    // without a base row there are no difference lines
    let r = walk_forward(&three(), &cfg(6, Window::Expanding, Rule::Total)).unwrap();
    assert!(r.delta_counts(10).is_none() && r.folds.iter().all(|f| f.delta.is_none()));
}

fn c_with_base(months: usize, base: usize) -> WfCfg {
    let mut c = cfg(months, Window::Expanding, Rule::Total);
    c.base_row = Some(base);
    c
}

#[test]
fn a_base_row_outside_the_panel_is_an_error() {
    assert!(walk_forward(&three(), &c_with_base(6, 3)).is_err());
}

/// TK-1110 FIX 1: a calendar month that is better for EVERY variant must not move the null of the difference to the
/// base; the old absolute-month null does move with it (that is why it is a side row).
#[test]
fn the_difference_null_does_not_move_with_a_month_shift() {
    let rows = regime_rows();
    let mut shifted = rows.clone();
    for r in &mut shifted {
        r[9] += 1000;
    }
    let mut c = c_with_base(12, 0);
    c.null_draws = 200;
    let a = walk_forward(&MemPanel::from_rows(&rows), &c).unwrap();
    let b = walk_forward(&MemPanel::from_rows(&shifted), &c).unwrap();
    assert_eq!(a.folds.len(), b.folds.len());
    for (fa, fb) in a.folds.iter().zip(&b.folds) {
        assert_eq!(fa.trial, fb.trial, "the shift is common: the choice stays");
        assert_eq!(fa.delta, fb.delta, "fold {}", fa.fold);
        assert!(fa.delta.is_some());
        let (na, nb) = (fa.null.as_ref().unwrap(), fb.null.as_ref().unwrap());
        assert_eq!(
            na.delta, nb.delta,
            "the difference null at fold {}",
            fa.fold
        );
        assert!(na.delta.is_some());
        assert_eq!(na.rank_le, nb.rank_le, "the within-month rank null");
    }
    // the old null reads the pick's absolute net: the shifted test month 9 passes it
    let (fa, fb) = (
        a.folds.iter().find(|f| f.test_month == 9).unwrap(),
        b.folds.iter().find(|f| f.test_month == 9).unwrap(),
    );
    let (ga, gb) = (
        fa.null.as_ref().unwrap().test_ge,
        fb.null.as_ref().unwrap().test_ge,
    );
    assert!(
        gb + 50 < ga,
        "the absolute null moves with the month ({ga} draws at or above before the shift, {gb} after)"
    );
    // the counts of the lead rule do not move either
    assert_eq!(a.delta_counts(10), b.delta_counts(10));
}

#[test]
fn the_difference_table_is_printed_with_the_side_row_named() {
    let mut c = c_with_base(12, 0);
    c.null_draws = 20;
    let r = walk_forward(&regime_panel(), &c).unwrap();
    let text = render(&r, &month_labels(12), "cents of the deposit");
    for h in DELTA_HEAD {
        assert!(text.contains(h), "header `{h}` is printed:\n{text}");
    }
    assert!(
        text.contains("side row") && text.contains("pick minus base in the same month"),
        "{text}"
    );
    let low = text.to_lowercase();
    for w in ["mean", "median", "average", "avg"] {
        assert!(!low.contains(w), "`{w}` in the printed report:\n{text}");
    }
}

#[test]
fn the_lead_core_is_counted_on_the_real_picks_and_on_the_null_draws() {
    // two variants: the base (row 0) loses 10 a month, the other (row 1) gains 10 a month: every draw, every fold picks it
    let rows = vec![vec![-10; 12], vec![10; 12]];
    let mut c = c_with_base(12, 0);
    c.null_draws = 40;
    let r = walk_forward(&MemPanel::from_rows(&rows), &c).unwrap();
    assert_eq!(r.months_below_zero(), 0);
    assert_eq!(r.lead_core(), Some(true));
    let n = r.null_leads.clone().unwrap();
    assert_eq!(
        (n.draws, n.hits),
        (40, 40),
        "the same rule scores the draws"
    );
    // the null reaches the difference of 20 in every draw: the null clause fails, the core stands
    assert_eq!(r.lead_row_without_trades(), Some(false));
    // a panel without any difference to the base: no lead, no null draw leads either
    let flat = vec![vec![1; 12], vec![1; 12]];
    let r = walk_forward(&MemPanel::from_rows(&flat), &c).unwrap();
    assert_eq!(r.lead_core(), Some(false));
    assert_eq!(r.null_leads.clone().unwrap().hits, 0);
    // without a base row nothing of it is counted
    let r = walk_forward(&three(), &cfg(6, Window::Expanding, Rule::Total)).unwrap();
    assert!(r.lead_core().is_none() && r.null_leads.is_none());
    let text = render(&r, &[], "u");
    assert!(!text.contains("lead row"), "{text}");
}

#[test]
fn the_lead_core_bars() {
    let ok = [1, 2, 3, 4, 5, 6, -1, -1, -1, -1, -1];
    let nets = [5; 11];
    assert!(
        lead_core(&ok, &nets),
        "6 folds above 0, the sum 16, 10 without the best"
    );
    // five folds above 0 are not enough
    assert!(!lead_core(&[1, 2, 3, 4, 5, 0, 0, 0, 0, 0, 0], &nets));
    // ties at 0 do not count as folds above 0
    assert!(!lead_core(&[1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0], &nets));
    // one fold carries the sum: without it the sum is not above 0
    assert!(!lead_core(&[100, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1], &nets));
    // three test months below 0 are too many, two are not
    let mut t3 = nets;
    t3[0] = -1;
    t3[1] = -1;
    assert!(lead_core(&ok, &t3));
    t3[2] = -1;
    assert!(!lead_core(&ok, &t3));
}

// ---- TK-1111: the «worst month first» rules, the rank counts, the sign-flip null ----

#[test]
fn worst_first_rules_pick_the_steady_row() {
    // A: the largest sum with a month below 0, B: steady
    let p = panel(&[&[20, -5, 20, 0], &[8, 8, 8, 8]]);
    let t = walk_forward(&p, &cfg(4, Window::Expanding, Rule::Total)).unwrap();
    assert_eq!(t.folds[0].trial, 0);
    let w = walk_forward(&p, &cfg(4, Window::Expanding, Rule::WorstThenTotal)).unwrap();
    assert_eq!((w.folds[0].trial, w.folds[0].test_net), (1, 8));
    // A 1 month at or above 0 and the largest sum; B 2 months, worst -2; D 3 months, worst 1, sum 8; E 3 months, worst 2, sum 6
    let q = panel(&[
        &[100, -1, -1, 0],
        &[3, 3, -2, 0],
        &[1, 1, 6, 0],
        &[2, 2, 2, 0],
    ]);
    let pick = |rule| {
        walk_forward(&q, &cfg(4, Window::Expanding, rule))
            .unwrap()
            .folds[0]
            .trial
    };
    assert_eq!(pick(Rule::Total), 0);
    assert_eq!(pick(Rule::MonthsUpThenTotal), 2);
    assert_eq!(pick(Rule::UpWorstTotal), 3);
    assert_eq!(pick(Rule::WorstThenTotal), 3);
}

#[test]
fn worst_first_rules_follow_a_rolling_window() {
    // window of 3 months: at the fold testing month 4 the window is months 1..3
    let p = panel(&[&[50, -9, 1, 1, 0, 0], &[2, 2, 2, 2, 7, 7]]);
    let mut c = cfg(6, Window::Rolling(3), Rule::WorstThenTotal);
    c.min_train = 3;
    let r = walk_forward(&p, &c).unwrap();
    // months 0..2: worsts -9 and 2 -> row 1; months 1..3: -9 and 2 -> row 1; months 2..4: 0 and 2 -> row 1
    assert!(r.folds.iter().all(|f| f.trial == 1));
}

#[test]
fn rank_counts_split_above_and_equal() {
    let p = three();
    // month 3 holds -50, 1, 5
    assert_eq!(rank_counts(&p, 3, 1), (1, 1));
    assert_eq!(rank_counts(&p, 3, -50), (2, 1));
    assert_eq!(rank_counts(&p, 3, 99), (0, 0));
}

#[test]
fn flip_null_is_seeded_and_scores_the_sum_of_differences() {
    // row 0 is the base, row 1 = base + 1 in every month
    let p = MemPanel::from_rows(&[vec![10; 6], vec![11; 6]]);
    let mut c = cfg(6, Window::Expanding, Rule::Total);
    c.threads = 1;
    let a = flip_null(&p, &c, 0, 400).unwrap();
    c.threads = 3;
    let b = flip_null(&p, &c, 0, 400).unwrap();
    assert_eq!(a, b, "the draws do not depend on the thread count");
    assert_eq!((a.real_sum, a.real_pos, a.folds), (3, 3, 3));
    // a draw reaches 3 only when the three test signs are all + and the training sums back row 1: about 1 in 16
    assert!(a.ge_sum > 0 && a.ge_sum < 100, "{}", a.ge_sum);
    assert!(a.lo5 <= 0 && a.hi95 >= 0);
}

#[test]
fn flip_null_of_a_panel_without_differences_is_always_reached() {
    let p = MemPanel::from_rows(&[vec![10; 6], vec![10; 6]]);
    let f = flip_null(&p, &cfg(6, Window::Expanding, Rule::Total), 0, 50).unwrap();
    assert_eq!((f.real_sum, f.ge_sum, f.ge_pos), (0, 50, 50));
    assert!(flip_null(&p, &cfg(6, Window::Expanding, Rule::Total), 9, 5).is_err());
}
