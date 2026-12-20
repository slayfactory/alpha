//! Tests of the volatility cut-off tables moved from Python (`volcut.rs`): Python's number formats, `sum` and `median`, the realised drawdown of a bin, the bins and the profile read rules.
//! The expected strings and numbers are Python 3.13's own.

use super::volcut::{
    beats, bin_index, bin_names, fmt_f, fmt_g, lomo_ok, median, py_sum, realised_dd, single_peaked,
    LevelSt, MonthSt,
};

#[test]
fn g_format_is_pythons() {
    let cases = [
        (0.18, 6, "0.18"),
        (2.0, 6, "2"),
        (1e-5, 4, "1e-05"),
        (123_456_789.0, 6, "1.23457e+08"),
        (12.5, 6, "12.5"),
        (0.000_123_4, 4, "0.0001234"),
        (100_000.0, 6, "100000"),
        (1_000_000.0, 6, "1e+06"),
        (2715.5, 4, "2716"),
        (43.038_864_4, 4, "43.04"),
        (-0.000_012_34, 4, "-1.234e-05"),
        (99_999.95, 6, "99999.9"),
        (f64::NAN, 4, "nan"),
    ];
    for (x, p, want) in cases {
        assert_eq!(fmt_g(x, p), want, "{x} .{p}g");
    }
}

#[test]
fn f_format_rounds_half_to_even_and_keeps_the_sign() {
    assert_eq!(fmt_f(2.5, 0), "2");
    assert_eq!(fmt_f(3.5, 0), "4");
    assert_eq!(fmt_f(0.125, 2), "0.12");
    assert_eq!(fmt_f(-0.4, 0), "-0");
    assert_eq!(fmt_f(f64::NAN, 2), "nan");
}

#[test]
fn the_sum_is_compensated_like_python_312() {
    assert_eq!(py_sum(vec![0.1; 10]).to_bits(), 1.0f64.to_bits());
    assert_eq!(py_sum([0.1, 0.2, 0.3]).to_bits(), 0.6f64.to_bits());
    assert_eq!(py_sum([1e100, 1.0, -1e100]).to_bits(), 1.0f64.to_bits());
    assert_eq!(py_sum([2715.5, 0.1, 0.2]).to_bits(), 2715.8f64.to_bits());
    assert_eq!(py_sum([-0.0]).to_bits(), 0.0f64.to_bits());
    assert_eq!(py_sum(Vec::new()).to_bits(), 0.0f64.to_bits());
}

#[test]
fn the_median_is_the_middle_or_the_mean_of_the_two() {
    assert_eq!(median(&[3.0, 1.0, 2.0]).to_bits(), 2.0f64.to_bits());
    assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]).to_bits(), 2.5f64.to_bits());
    assert!(median(&[]).is_nan());
}

#[test]
fn drawdown_is_realised_in_exit_order_with_one_second_together() {
    // +10, -30, +5: the peak 10, the trough -20, dd 30
    let rows = [(1_000, 10.0), (5_000, -30.0), (9_000, 5.0)];
    assert_eq!(realised_dd(&rows).to_bits(), 30.0f64.to_bits());
    // the loss and the gain in the same second are one step: -30 + 40 = +10, no drawdown from the intermediate low
    let same = [(1_000, 10.0), (5_100, -30.0), (5_900, 40.0)];
    assert_eq!(realised_dd(&same).to_bits(), 0.0f64.to_bits());
    assert_eq!(realised_dd(&[]).to_bits(), 0.0f64.to_bits());
}

#[test]
fn bins_are_absolute_and_open_at_the_top() {
    let e = [0.18, 0.25, 0.35];
    assert_eq!(bin_index(0.1, &e), 0);
    assert_eq!(bin_index(0.18, &e), 0); // an edge belongs to the lower bin
    assert_eq!(bin_index(0.2, &e), 1);
    assert_eq!(bin_index(0.35, &e), 2);
    assert_eq!(bin_index(5.0, &e), 3);
    assert_eq!(bin_index(f64::NAN, &e), 4);
    let names = bin_names(&e).unwrap_or_default();
    assert_eq!(
        names,
        [
            "(0, 0.18]",
            "(0.18, 0.25]",
            "(0.25, 0.35]",
            "> 0.35",
            "unknown"
        ]
    );
}

fn month(lo: f64, hi: f64) -> MonthSt {
    MonthSt {
        n: 10.0,
        net: 100.0,
        win: 6.0,
        wr: 60.0,
        dd: 20.0,
        m_lo: lo,
        m_hi: hi,
        m_med: (lo + hi) / 2.0,
    }
}

fn level(lo: f64, hi: f64) -> LevelSt {
    LevelSt::of([month(lo, hi), month(lo, hi), month(lo, hi)])
}

#[test]
fn beats_needs_the_lowest_phase_above_the_highest_in_every_month() {
    assert!(beats(&level(5.0, 6.0), &level(1.0, 4.0)));
    assert!(!beats(&level(5.0, 6.0), &level(1.0, 5.0)));
    let mut a = level(5.0, 6.0);
    a.m[1] = month(3.0, 6.0);
    assert!(!beats(&a, &level(1.0, 4.0)));
}

#[test]
fn the_curve_must_rise_and_fall_once() {
    assert!(single_peaked(&[1.0, 2.0, 3.0, 2.0, 1.0]));
    assert!(single_peaked(&[1.0, 2.0, 3.0]));
    assert!(single_peaked(&[3.0, 2.0, 1.0]));
    assert!(!single_peaked(&[1.0, 3.0, 2.0, 3.5, 1.0]));
}

#[test]
fn leave_one_month_out_keeps_a_level_that_wins_on_every_pair_of_months() {
    // six levels: level 2 is the best in every month, level 4 the second
    let make = |best: usize| -> Vec<LevelSt> {
        (0..6)
            .map(|i| {
                if i == best {
                    level(9.0, 10.0)
                } else if i == 4 {
                    level(5.0, 6.0)
                } else {
                    level(1.0, 2.0)
                }
            })
            .collect()
    };
    let lv = make(2);
    let refs: Vec<&LevelSt> = lv.iter().collect();
    assert!(lomo_ok(&refs, 2));
    // level 4 is never the pick on two months
    assert!(!lomo_ok(&refs, 4));
    // a level that wins on two months only fails the fold that leaves one of them out
    let mut lv2 = make(2);
    if let Some(l) = lv2.get_mut(2) {
        l.m[0] = month(0.0, 0.5);
        l.m[1] = month(0.0, 0.5);
    }
    let refs2: Vec<&LevelSt> = lv2.iter().collect();
    assert!(!lomo_ok(&refs2, 2));
}
