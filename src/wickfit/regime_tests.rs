//! Tests of the trend filter (`regime.rs`, `regime_run.rs`): the grid, every measure on a hand-counted coin, the causality of every feature (a value never changes when the bars at and after its minute change: E1),
//! the verdict logic of the ten concepts with the unknown rule, the order statistic, and the file layer end to end on a synthetic store.

use super::regime::*;
use super::regime_run::{run, Opts};
use super::{DAY0, DAY1, DM, LOOK, NPOS, WARM};
use crate::breakout::bars42::{encode_day, store_bytes};
use crate::wickwalk::month::Month;

fn same(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

/// bars of `NPOS` minutes: c 100, h 100.5, l 99.5 (TR = 0.01 everywhere but the first bar)
fn flat() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    (vec![100.0; NPOS], vec![100.5; NPOS], vec![99.5; NPOS])
}

/// the NATR the research stores for a flat 0.01 TR (f32 widened)
fn n001() -> f64 {
    f64::from(0.01f32)
}

fn put(c: &mut [f64], h: &mut [f64], l: &mut [f64], j: usize, cl: f64, hi: f64, lo: f64) {
    c[j] = cl;
    h[j] = hi;
    l[j] = lo;
}

#[test]
fn the_grid_has_94_cells_with_unique_names_and_the_critic_counts() {
    let g = grid();
    assert_eq!(g.len(), 94);
    let mut names: Vec<&str> = g.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 94);
    let n = |k: Kind| g.iter().filter(|c| c.kind == k).count();
    assert_eq!(
        [
            n(Kind::C1),
            n(Kind::C2),
            n(Kind::C3),
            n(Kind::C4),
            n(Kind::C5),
            n(Kind::C6),
            n(Kind::C7),
            n(Kind::C7c),
            n(Kind::C8),
            n(Kind::C8q)
        ],
        [12, 6, 12, 12, 12, 12, 6, 6, 8, 8]
    );
    // the cells file round-trips
    let back = parse_cells(&cells_tsv(&g)).unwrap();
    assert_eq!(back, g);
    assert!(parse_cells("x\tc9\t1\t2\t3\t4\n").is_err());
}

/// a seeded random walk over the whole window (bars of `NPOS` minutes, no gap)
fn walk() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut g = 0x5EED_1125_0000_0001u64;
    let mut rnd = move || {
        g = g
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(g >> 40).unwrap()) / 16_777_216.0
    };
    let (mut c, mut h, mut l) = (vec![0.0; NPOS], vec![0.0; NPOS], vec![0.0; NPOS]);
    let mut p = 100.0f64;
    for j in 0..NPOS {
        let o = p;
        p *= 1.0 + (rnd() - 0.5) * 0.004;
        c[j] = p;
        h[j] = o.max(p) * (1.0 + rnd() * 0.001);
        l[j] = o.min(p) * (1.0 - rnd() * 0.001);
    }
    (c, h, l)
}

#[test]
fn the_long_windows_grid_has_96_new_cells_with_unique_names_and_the_old_grids_are_untouched() {
    let g = grid_w();
    assert_eq!(g.len(), 96);
    let n = |k: Kind| g.iter().filter(|c| c.kind == k).count();
    assert_eq!(
        [
            n(Kind::C1),
            n(Kind::C2),
            n(Kind::C3),
            n(Kind::C4),
            n(Kind::C7),
            n(Kind::C7c),
            n(Kind::C8),
            n(Kind::C8q)
        ],
        [12, 8, 12, 16, 8, 8, 16, 16]
    );
    // the hour axes are not in it (C5 / C6 already hold 6, 12, 24 hours), nor the Kalman cells
    assert!(g
        .iter()
        .all(|c| !matches!(c.kind, Kind::C5 | Kind::C6 | Kind::K1 | Kind::K2)));
    // only the four long windows, 6 / 8 / 12 / 24 hours of one-minute bars
    assert!(g.iter().all(|c| [360, 480, 720, 1440].contains(&c.w)));
    // new ids: none is an id of v5, v6 or the flat-spikes grid; the ids are unique
    let earlier: Vec<String> = grid()
        .into_iter()
        .chain(grid_v6())
        .chain(grid_fs())
        .map(|c| c.name)
        .collect();
    assert!(g.iter().all(|c| !earlier.contains(&c.name)));
    let mut names: Vec<&str> = g.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 96);
    assert!(names.contains(&"c4-w1440-y80-e50") && names.contains(&"c8q-w360-q70-s3"));
    // the earlier grids and their first ids are unchanged
    assert_eq!(
        (grid().len(), grid_v6().len(), grid_fs().len()),
        (94, 87, 20)
    );
    assert_eq!(grid()[0].name, "c1-w30-q90");
    assert_eq!(grid_v6()[0].name, "c1-w1-q90");
    // the cells file round-trips and the name switch finds it
    assert_eq!(parse_cells(&cells_tsv(&g)).unwrap(), g);
    assert_eq!(grid_named("w").unwrap(), g);
}

#[test]
fn at_1440_bars_the_features_wait_for_the_natr_and_a_gap_costs_the_window_plus_the_look() {
    // warm-up: the window starts at `lo = i - W`, whose NATR needs LOOK clean bars after bar 0 (bar 0 has no true range): the first known minute is LOOK + 1 + W
    let (c, h, l) = flat();
    let core = Core::new(&c, &h, &l, &[]);
    for w in [240usize, 360, 480, 720, 1440] {
        let first = LOOK + 1 + w;
        for f in [Feat::Y(w), Feat::V(w), Feat::Qt(w), Feat::S(w)] {
            assert!(
                core.feat_at(f, first - 1).is_nan(),
                "{f:?} before its first minute"
            );
            assert!(
                core.feat_at(f, first).is_finite(),
                "{f:?} at its first minute"
            );
        }
    }
    // one missing bar at g: the returns of g and g + 1 are unknown and the NATR is unknown until g + LOOK + 2; the feature is unknown from g + 1 to g + LOOK + 1 + W and known again after
    let g = 5000usize;
    let (mut c, mut h, mut l) = flat();
    put(&mut c, &mut h, &mut l, g, f64::NAN, f64::NAN, f64::NAN);
    let core = Core::new(&c, &h, &l, &[]);
    for w in [240usize, 360, 480, 720, 1440] {
        for f in [Feat::Y(w), Feat::V(w), Feat::Qt(w), Feat::S(w)] {
            assert!(core.feat_at(f, g).is_finite(), "{f:?} before the gap");
            assert!(core.feat_at(f, g + 1).is_nan(), "{f:?} after the gap");
            assert!(
                core.feat_at(f, g + LOOK + 1 + w).is_nan(),
                "{f:?} last unknown"
            );
            assert!(
                core.feat_at(f, g + LOOK + 2 + w).is_finite(),
                "{f:?} first known again"
            );
        }
    }
    // the fit period (60 days of minutes): one gap costs LOOK + 1 + W minutes and the threshold stays (the floor is 20 000 finite minutes)
    let fit = 60 * 1440;
    let (lo, hi) = (10_000usize, 10_000 + fit);
    let (mut c, mut h, mut l) = flat();
    put(&mut c, &mut h, &mut l, 40_000, f64::NAN, f64::NAN, f64::NAN);
    let core = Core::new(&c, &h, &l, &[]);
    for w in [360usize, 1440] {
        let s = sorted_finite(&core.series(Feat::Y(w), lo, hi));
        assert_eq!(s.len(), fit - (LOOK + 1 + w));
        assert!(threshold(&s, 90).is_some());
    }
    // a coin with a missing bar every 1000 minutes: 360 minutes keep 459 of every 1000 (a threshold), 720 keep 99 (none), 1440 keep none: the cell never refuses that coin, the run counts it
    let (mut c, mut h, mut l) = flat();
    for j in (2_000..NPOS).step_by(1000) {
        put(&mut c, &mut h, &mut l, j, f64::NAN, f64::NAN, f64::NAN);
    }
    let core = Core::new(&c, &h, &l, &[]);
    let known = |w: usize| sorted_finite(&core.series(Feat::Y(w), lo, hi));
    assert!(threshold(&known(360), 90).is_some());
    assert!(threshold(&known(720), 90).is_none());
    assert!(known(1440).is_empty());
}

#[test]
fn the_long_windows_are_causal_and_the_sliding_median_equals_the_direct_one_at_every_one_of_them() {
    let (mut c, mut h, mut l) = walk();
    for j in 200_000..200_030 {
        c[j] = f64::NAN;
        h[j] = f64::NAN;
        l[j] = f64::NAN;
    }
    let ws = [360usize, 480, 720, 1440];
    let mut feats = Vec::new();
    for w in ws {
        feats.extend([
            Feat::Y(w),
            Feat::Er(w),
            Feat::R(w),
            Feat::Qt(w),
            Feat::S(w),
            Feat::V(w),
        ]);
    }
    let full = Core::new(&c, &h, &l, &[]);
    for i in [30_000usize, 150_001, 200_015, 201_700, 333_333] {
        let (mut c2, mut h2, mut l2) = (c.clone(), h.clone(), l.clone());
        for j in i..NPOS {
            c2[j] = if j % 3 == 0 { f64::NAN } else { 7.0e5 };
            h2[j] = 9.0e5;
            l2[j] = 1.0e-3;
        }
        let poisoned = Core::new(&c2, &h2, &l2, &[]);
        let cut = Core::new(&c[..i], &h[..i], &l[..i], &[]);
        for f in &feats {
            let v = full.feat_at(*f, i);
            assert!(same(v, poisoned.feat_at(*f, i)), "{f:?} at {i}: poisoned");
            assert!(same(v, cut.feat_at(*f, i)), "{f:?} at {i}: cut");
        }
    }
    // the sliding median over a range that crosses the gap equals the direct sort at every minute, at every long window
    for w in ws {
        let s = full.series(Feat::Qt(w), 199_990, 202_500);
        for (k, v) in s.iter().enumerate() {
            let d = full.feat_at(Feat::Qt(w), 199_990 + k);
            assert!(same(*v, d), "Qt({w}) at {}", 199_990 + k);
        }
        assert!(s.iter().any(|x| x.is_nan()) && s.iter().any(|x| x.is_finite()));
    }
}

#[test]
fn the_tie_mass_at_q_and_the_degenerate_flag_spec_v7() {
    // 20 000 values: 19 000 zeros (a feature piled at its minimum) and 1 000 distinct larger ones
    let mut v: Vec<f64> = vec![0.0; 19_000];
    v.extend((1..=1_000).map(f64::from));
    let (mass, degen) = tie_at(&v, 90).unwrap();
    assert!(degen, "Q at 0.90 is the minimum");
    assert!(near(mass, 0.95, 1e-12), "tie mass {mass}");
    // above the pile: Q = 1.0 is not the minimum, its tie mass is 1 / 20 000
    let (mass, degen) = tie_at(&v, 98).unwrap();
    assert!(!degen);
    assert!(near(mass, 1.0 / 20_000.0, 1e-12), "tie mass {mass}");
    // all distinct: no ties, the lowest quantile is not the minimum
    let w: Vec<f64> = (1..=20_000).map(f64::from).collect();
    let (mass, degen) = tie_at(&w, 25).unwrap();
    assert!(!degen && near(mass, 1.0 / 20_000.0, 1e-12));
    // fewer than 20 000 finite minutes: no threshold, no tie
    assert!(tie_at(&w[..19_999], 90).is_none());
}

#[test]
fn the_threshold_is_the_order_statistic_in_integer_arithmetic() {
    let v: Vec<f64> = (1..=20_000).map(f64::from).collect();
    // ceil(0.90 x 20 000) = 18 000: the value 18 000 (no float rounding to 18 001)
    assert!(near(threshold(&v, 90).unwrap(), 18_000.0, 0.0));
    assert!(near(threshold(&v, 98).unwrap(), 19_600.0, 0.0));
    assert!(near(threshold(&v, 25).unwrap(), 5_000.0, 0.0));
    // fewer than 20 000 finite minutes: no threshold
    assert!(threshold(&v[..19_999], 90).is_none());
    // NaN and inf never enter
    let mut w = v.clone();
    w.push(f64::NAN);
    w.push(f64::INFINITY);
    let s = sorted_finite(&w);
    assert_eq!(s.len(), 20_000);
}

#[test]
fn drift_over_volatility_and_efficiency_on_a_hand_counted_coin() {
    let (mut c, mut h, mut l) = flat();
    // the window [996, 999] climbs 100 -> 108 in steps of 2; the NATR before it is the flat 0.01
    for (k, j) in (996..1000).enumerate() {
        let cl = 102.0 + 2.0 * f64::from(u8::try_from(k).unwrap());
        put(&mut c, &mut h, &mut l, j, cl, cl + 0.5, cl - 0.5);
    }
    let core = Core::new(&c, &h, &l, &[]);
    // R = ln(108 / 100), Y = R / (N x sqrt 4), a straight line: ER = 1
    let r = (108.0f64 / 100.0).ln();
    assert!(near(core.feat_at(Feat::R(4), 1000), r, 1e-12));
    assert!(near(
        core.feat_at(Feat::Y(4), 1000),
        r / (n001() * 2.0),
        1e-6
    ));
    assert!(near(core.feat_at(Feat::Er(4), 1000), 1.0, 1e-9));
    // P = R on a straight line: V = P / (N sqrt W) = Y here
    assert!(near(
        core.feat_at(Feat::V(4), 1000),
        r / (n001() * 2.0),
        1e-6
    ));
    // a zig-zag 101, 100, 101 over the window [997, 999] from c_996 = 100: R = ln 1.01, P = 3 ln 1.01, ER = 1/3
    let (mut c, mut h, mut l) = flat();
    for (j, cl) in [(997, 101.0), (998, 100.0), (999, 101.0)] {
        put(&mut c, &mut h, &mut l, j, cl, cl + 0.5, cl - 0.5);
    }
    let core = Core::new(&c, &h, &l, &[]);
    assert!(near(core.feat_at(Feat::Er(3), 1000), 1.0 / 3.0, 1e-9));
    assert!(near(core.feat_at(Feat::R(3), 1000), 1.01f64.ln(), 1e-12));
    // an even window that returns to its start: R = 0, ER = 0, the sign is 0
    let (mut c, mut h, mut l) = flat();
    for (j, cl) in [(997, 101.0), (998, 100.0), (999, 101.0), (1000, 100.0)] {
        put(&mut c, &mut h, &mut l, j, cl, cl + 0.5, cl - 0.5);
    }
    let core = Core::new(&c, &h, &l, &[]);
    assert!(core.feat_at(Feat::Er(4), 1001).abs() < 1e-12);
    assert!(core.feat_at(Feat::Y(4), 1001).abs() < 1e-9);
}

#[test]
fn the_spike_count_and_the_quietness_on_a_hand_counted_coin() {
    let (mut c, mut h, mut l) = flat();
    // spikes (TR = 12 / 100 = 0.12 >= 5 x 0.01) at 990 and 995
    for j in [990usize, 995] {
        put(&mut c, &mut h, &mut l, j, 100.0, 106.0, 94.0);
    }
    let core = Core::new(&c, &h, &l, &[]);
    assert!(near(core.feat_at(Feat::S(10), 1000), 2.0, 0.0));
    assert!(near(core.feat_at(Feat::S(6), 1000), 1.0, 0.0));
    assert!(
        near(core.feat_at(Feat::S(4), 1000), 0.0, 1e-300) || core.feat_at(Feat::S(4), 1000) == 0.0
    );
    // the median of the ordinary bar: one spike in the window of 4 does not move it, two spikes do
    let (mut c, mut h, mut l) = flat();
    put(&mut c, &mut h, &mut l, 997, 100.0, 106.0, 94.0);
    let core = Core::new(&c, &h, &l, &[]);
    assert!(near(core.feat_at(Feat::Qt(4), 1000), 0.01 / n001(), 1e-6));
    put(&mut c, &mut h, &mut l, 998, 100.0, 106.0, 94.0);
    let core = Core::new(&c, &h, &l, &[]);
    // the middle two of [0.01, 0.01, 0.12, 0.12] are 0.01 and 0.12: the median 0.065
    assert!(near(core.feat_at(Feat::Qt(4), 1000), 0.065 / n001(), 1e-6));
}

#[test]
fn the_new_extreme_run_on_a_hand_counted_coin() {
    // a straight climb from bar 2000: every bar is a new 1-hour (and 4-hour) high
    let (mut c, mut h, mut l) = flat();
    for j in 2000..3000 {
        let cl = 100.0 + f64::from(u16::try_from(j - 1999).unwrap());
        put(&mut c, &mut h, &mut l, j, cl, cl, cl);
    }
    for j in 0..2000 {
        put(&mut c, &mut h, &mut l, j, 100.0, 100.0, 100.0);
    }
    let core = Core::new(&c, &h, &l, &[1, 4]);
    // the window [2010, 2069] holds 60 up bars; [1950, 2009] holds 10 (the flat bars equal the high, not above it)
    assert!(near(core.feat_at(Feat::X(1), 2070), 60.0, 0.0));
    assert!(near(core.feat_at(Feat::Xs(1), 2070), 60.0, 0.0));
    assert!(near(core.feat_at(Feat::X(1), 2010), 10.0, 0.0));
    assert!(near(core.feat_at(Feat::X(4), 2070), 60.0, 0.0));
    // a straight fall: the signed count is -60, the run is 60
    let (mut c, mut h, mut l) = flat();
    for j in 0..2000 {
        put(&mut c, &mut h, &mut l, j, 100.0, 100.0, 100.0);
    }
    for j in 2000..3000 {
        let cl = 100.0 - 0.01 * f64::from(u16::try_from(j - 1999).unwrap());
        put(&mut c, &mut h, &mut l, j, cl, cl, cl);
    }
    let core = Core::new(&c, &h, &l, &[1]);
    assert!(near(core.feat_at(Feat::Xs(1), 2070), -60.0, 0.0));
    assert!(near(core.feat_at(Feat::X(1), 2070), 60.0, 0.0));
    // an N that was not asked for is unknown, never a value
    assert!(core.feat_at(Feat::X(4), 2070).is_nan());
}

#[test]
fn the_hour_drift_on_a_hand_counted_coin() {
    // hourly closes: +a / -a alternating up to hour J-L, then L hours of +a; a = 0.01, J = 400, L = 4
    let a = 0.01f64;
    let (j_last, l_hours) = (400usize, 4usize);
    let (mut c, mut h, mut l) = flat();
    let mut ch = 100.0f64;
    for j in 0..=j_last {
        if j > 0 {
            let up = j > j_last - l_hours || j % 2 == 1;
            ch *= if up { a.exp() } else { (-a).exp() };
        }
        for k in 0..60 {
            let p = DM + 60 * j + k;
            put(&mut c, &mut h, &mut l, p, ch, ch, ch);
        }
    }
    // everything after the last completed hour is poison: it must never be read
    for p in DM + 60 * (j_last + 1)..NPOS {
        put(&mut c, &mut h, &mut l, p, 1.0e6, 1.0e6, 1.0e6);
    }
    let core = Core::new(&c, &h, &l, &[]);
    let i = DM + 60 * (j_last + 1) + 30;
    // RH = 4a, the sd of the 336 hours before the window = a, YH = 4a / (a x 2) = 2
    assert!(near(core.feat_at(Feat::Rh(4), i), 4.0 * a, 1e-9));
    assert!(near(core.feat_at(Feat::Yh(4), i), 2.0, 1e-6));
}

#[test]
fn every_feature_is_causal_a_cut_store_gives_the_same_bits() {
    // a seeded random walk over the whole window
    let mut g = 0x9E37_79B9_7F4A_7C15u64;
    let mut rnd = move || {
        g = g
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(g >> 40).unwrap()) / 16_777_216.0
    };
    let (mut c, mut h, mut l) = (vec![0.0; NPOS], vec![0.0; NPOS], vec![0.0; NPOS]);
    let mut p = 100.0f64;
    for j in 0..NPOS {
        let o = p;
        p *= 1.0 + (rnd() - 0.5) * 0.004;
        c[j] = p;
        h[j] = o.max(p) * (1.0 + rnd() * 0.001);
        l[j] = o.min(p) * (1.0 - rnd() * 0.001);
    }
    // a gap of missing bars
    for j in 200_000..200_030 {
        c[j] = f64::NAN;
        h[j] = f64::NAN;
        l[j] = f64::NAN;
    }
    let ext = [1usize, 4, 12, 24];
    let mut feats = Vec::new();
    for w in [30usize, 60, 120, 240] {
        feats.extend([
            Feat::Y(w),
            Feat::Er(w),
            Feat::R(w),
            Feat::Qt(w),
            Feat::S(w),
            Feat::V(w),
        ]);
    }
    for lh in [6usize, 12, 24, 72] {
        feats.extend([Feat::Yh(lh), Feat::Rh(lh)]);
    }
    for n in ext {
        feats.extend([Feat::X(n), Feat::Xs(n)]);
    }
    let full = Core::new(&c, &h, &l, &ext);
    for i in [
        30_000usize,
        77_777,
        150_001,
        200_015,
        200_100,
        333_333,
        480_000,
    ] {
        // (a) the bars at and after `i` replaced by garbage
        let (mut c2, mut h2, mut l2) = (c.clone(), h.clone(), l.clone());
        for j in i..NPOS {
            c2[j] = if j % 3 == 0 { f64::NAN } else { 7.0e5 };
            h2[j] = 9.0e5;
            l2[j] = 1.0e-3;
        }
        let poisoned = Core::new(&c2, &h2, &l2, &ext);
        // (b) the store cut: the later bars do not exist
        let cut = Core::new(&c[..i], &h[..i], &l[..i], &ext);
        for f in &feats {
            let v = full.feat_at(*f, i);
            assert!(same(v, poisoned.feat_at(*f, i)), "{f:?} at {i}: poisoned");
            assert!(same(v, cut.feat_at(*f, i)), "{f:?} at {i}: cut");
        }
    }
}

#[test]
fn the_sliding_median_equals_the_direct_one_across_a_gap() {
    let mut g = 12_345u64;
    let mut rnd = move || {
        g = g.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        f64::from(u32::try_from(g >> 40).unwrap()) / 16_777_216.0
    };
    let (mut c, mut h, mut l) = (vec![0.0; NPOS], vec![0.0; NPOS], vec![0.0; NPOS]);
    let mut p = 50.0f64;
    for j in 0..NPOS {
        let o = p;
        p *= 1.0 + (rnd() - 0.5) * 0.006;
        c[j] = p;
        h[j] = o.max(p) * (1.0 + rnd() * 0.002);
        l[j] = o.min(p) * (1.0 - rnd() * 0.002);
    }
    for j in 100_500..100_510 {
        c[j] = f64::NAN;
        h[j] = f64::NAN;
        l[j] = f64::NAN;
    }
    let core = Core::new(&c, &h, &l, &[]);
    for w in [60usize, 120, 240] {
        let s = core.series(Feat::Qt(w), 100_000, 101_500);
        for (k, v) in s.iter().enumerate() {
            let d = core.feat_at(Feat::Qt(w), 100_000 + k);
            assert!(same(*v, d), "Qt({w}) at {}", 100_000 + k);
        }
        assert!(s.iter().any(|x| x.is_nan()) && s.iter().any(|x| x.is_finite()));
    }
}

#[test]
fn the_monotone_deque_equals_the_naive_extreme() {
    let v = [
        3.0,
        1.0,
        4.0,
        1.0,
        5.0,
        9.0,
        2.0,
        6.0,
        f64::NAN,
        5.0,
        3.0,
        5.0,
    ];
    for len in [1usize, 2, 3, 5] {
        for max in [true, false] {
            let got = sliding_extreme(&v, len, max);
            for j in 0..v.len() {
                let want = if j < len {
                    f64::NAN
                } else {
                    let w: Vec<f64> = v[j - len..j]
                        .iter()
                        .copied()
                        .filter(|x| x.is_finite())
                        .collect();
                    if w.is_empty() {
                        f64::NAN
                    } else if max {
                        w.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                    } else {
                        w.iter().copied().fold(f64::INFINITY, f64::min)
                    }
                };
                assert!(same(got[j], want), "len {len} max {max} j {j}");
            }
        }
    }
}

#[test]
fn spearman_counts_ranks_and_skips_unknown_pairs() {
    let x = [1.0, 2.0, 3.0, 4.0, f64::NAN, 6.0];
    let y = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
    let (n, r) = spearman(&x, &y);
    assert_eq!(n, 5);
    assert!(near(r, 1.0, 1e-12));
    let yr = [6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
    assert!(near(spearman(&x, &yr).1, -1.0, 1e-12));
    // ties share the mean rank: x = 1,1,2 against y = 1,2,3
    let (_, r) = spearman(&[1.0, 1.0, 2.0], &[1.0, 2.0, 3.0]);
    assert!(near(r, 0.866_025_403_784_438_6, 1e-9));
    assert!(spearman(&[1.0, 2.0], &[1.0, 2.0]).1.is_nan());
}

fn res<'a>(
    f1: &'a [f64],
    f2: &'a [f64],
    f3: &'a [f64],
    sg: &'a [f64],
    t1: Option<f64>,
    t2: Option<f64>,
) -> Res<'a> {
    Res {
        f1,
        f2,
        f3,
        sg,
        t1,
        t2,
        off: 0,
    }
}

fn v(cell: &Cell, f1: f64, f2: f64, f3: f64, t1: Option<f64>, t2: Option<f64>) -> Tri {
    let (a, b, c) = ([f1], [f2], [f3]);
    verdict(cell, &res(&a, &b, &c, &[1.0], t1, t2), 0).0
}

#[test]
fn the_verdicts_of_the_ten_concepts_and_the_unknown_rule() {
    let n = f64::NAN;
    // C1: Y >= Q; an unknown Y or no threshold never refuses
    let c1 = Cell::new(Kind::C1, 30, 90, 0, 0);
    assert_eq!(v(&c1, 5.0, n, n, Some(4.0), None), Tri::T);
    assert_eq!(v(&c1, 3.0, n, n, Some(4.0), None), Tri::F);
    assert_eq!(v(&c1, n, n, n, Some(4.0), None), Tri::U);
    assert_eq!(v(&c1, 5.0, n, n, None, None), Tri::U);
    // C2: the band lo <= Y < hi, the strong tail is NOT refused
    let c2 = Cell::new(Kind::C2, 60, 70, 90, 0);
    assert_eq!(v(&c2, 5.0, n, n, Some(4.0), Some(6.0)), Tri::T);
    assert_eq!(v(&c2, 7.0, n, n, Some(4.0), Some(6.0)), Tri::F);
    assert_eq!(v(&c2, 3.0, n, n, Some(4.0), Some(6.0)), Tri::F);
    // C3: ER >= Q AND Y >= 1 (f1 = ER, f2 = Y)
    let c3 = Cell::new(Kind::C3, 30, 70, 0, 0);
    assert_eq!(v(&c3, 0.9, 1.5, n, Some(0.8), None), Tri::T);
    assert_eq!(v(&c3, 0.9, 0.5, n, Some(0.8), None), Tri::F);
    // C4: Y >= Qy AND ER <= Qe (f1 = Y, f2 = ER)
    let c4 = Cell::new(Kind::C4, 60, 80, 25, 0);
    assert_eq!(v(&c4, 5.0, 0.1, n, Some(4.0), Some(0.2)), Tri::T);
    assert_eq!(v(&c4, 5.0, 0.5, n, Some(4.0), Some(0.2)), Tri::F);
    // C6: X >= k
    let c6 = Cell::new(Kind::C6, 4, 0, 0, 4);
    assert_eq!(v(&c6, 4.0, n, n, None, None), Tri::T);
    assert_eq!(v(&c6, 3.0, n, n, None, None), Tri::F);
    assert_eq!(v(&c6, n, n, n, None, None), Tri::U);
    // C7 (keep the flat): refuse when flat is KNOWN false; an unknown conjunct does not refuse unless the other is known false
    let c7 = Cell::new(Kind::C7, 60, 30, 0, 0);
    assert_eq!(v(&c7, 1.0, 0.1, n, Some(2.0), Some(0.2)), Tri::F);
    assert_eq!(v(&c7, 3.0, 0.1, n, Some(2.0), Some(0.2)), Tri::T);
    assert_eq!(v(&c7, n, 0.1, n, Some(2.0), Some(0.2)), Tri::U);
    assert_eq!(v(&c7, n, 0.9, n, Some(2.0), Some(0.2)), Tri::T);
    // C7c (cancel the dead flat): flat AND S = 0, both KNOWN true
    let c7c = Cell::new(Kind::C7c, 60, 30, 0, 0);
    assert_eq!(v(&c7c, 1.0, 0.1, 0.0, Some(2.0), Some(0.2)), Tri::T);
    assert_eq!(v(&c7c, 1.0, 0.1, 1.0, Some(2.0), Some(0.2)), Tri::F);
    assert_eq!(v(&c7c, 3.0, 0.1, 0.0, Some(2.0), Some(0.2)), Tri::F);
    assert_eq!(v(&c7c, 1.0, 0.1, n, Some(2.0), Some(0.2)), Tri::U);
    // C8 (keep the flat that gives spikes): refuse when ANY conjunct is known false
    let c8 = Cell::new(Kind::C8, 120, 50, 0, 1);
    assert_eq!(v(&c8, 1.0, 0.1, 2.0, Some(2.0), Some(0.2)), Tri::F);
    assert_eq!(v(&c8, 1.0, 0.1, 0.0, Some(2.0), Some(0.2)), Tri::T);
    assert_eq!(v(&c8, 1.0, 0.1, n, Some(2.0), Some(0.2)), Tri::U);
    assert_eq!(v(&c8, 3.0, 0.1, n, Some(2.0), Some(0.2)), Tri::T);
    // C8q (keep the quiet bar that gives spikes): f1 = Qt
    let c8q = Cell::new(Kind::C8q, 120, 50, 0, 3);
    assert_eq!(v(&c8q, 1.0, n, 3.0, Some(2.0), None), Tri::F);
    assert_eq!(v(&c8q, 1.0, n, 2.0, Some(2.0), None), Tri::T);
    assert_eq!(v(&c8q, 5.0, n, n, Some(2.0), None), Tri::T);
    assert_eq!(v(&c8q, n, n, 3.0, Some(2.0), None), Tri::U);
    // the sign of the move
    let c5 = Cell::new(Kind::C5, 6, 80, 0, 0);
    let (a, b, c) = ([5.0], [n], [n]);
    assert_eq!(
        verdict(&c5, &res(&a, &b, &c, &[-0.01], Some(4.0), None), 0),
        (Tri::T, -1)
    );
    assert_eq!(
        verdict(&c5, &res(&a, &b, &c, &[n], Some(4.0), None), 0),
        (Tri::T, 0)
    );
}

#[test]
fn the_flat_with_spikes_kinds_the_names_the_windows_and_the_grid_of_20_cells() {
    let n = f64::NAN;
    // FS1 / FS2: the centre is flat when `Yk < Q` (STRICT, the kept side of K1) AND the spikes are `>= s`; refuse everything else
    for kind in [Kind::Fs1, Kind::Fs2] {
        let c = Cell::new(kind, 15, 50, 0, 1);
        assert_eq!(
            v(&c, 1.0, n, 1.0, Some(2.0), None),
            Tri::F,
            "{kind:?} flagged"
        );
        assert_eq!(
            v(&c, 2.0, n, 1.0, Some(2.0), None),
            Tri::T,
            "Yk = Q is not flat"
        );
        assert_eq!(v(&c, 1.0, n, 0.0, Some(2.0), None), Tri::T, "no spike");
        assert_eq!(
            v(&c, 5.0, n, n, Some(2.0), None),
            Tri::T,
            "known not flat, spikes unknown"
        );
        assert_eq!(
            v(&c, n, n, 0.0, Some(2.0), None),
            Tri::T,
            "known no spike, centre unknown"
        );
        assert_eq!(v(&c, 1.0, n, n, Some(2.0), None), Tri::U, "spikes unknown");
        assert_eq!(v(&c, n, n, 3.0, Some(2.0), None), Tri::U, "centre unknown");
        assert_eq!(v(&c, 1.0, n, 3.0, None, None), Tri::U, "no threshold");
    }
    // FS3: the price flat of C8 (`Y <= Qy` AND `ER <= Qe`, non-strict) AND `Sx >= s`
    let c3 = Cell::new(Kind::Fs3, 29, 50, 0, 1);
    assert_eq!(v(&c3, 2.0, 0.2, 1.0, Some(2.0), Some(0.2)), Tri::F);
    assert_eq!(v(&c3, 2.1, 0.2, 1.0, Some(2.0), Some(0.2)), Tri::T);
    assert_eq!(v(&c3, 1.0, 0.1, 0.0, Some(2.0), Some(0.2)), Tri::T);
    assert_eq!(v(&c3, 1.0, 0.1, n, Some(2.0), Some(0.2)), Tri::U);
    // the spikes-only halves
    for kind in [Kind::Spx, Kind::Sp] {
        let c = Cell::new(kind, 15, 0, 0, 1);
        assert_eq!(v(&c, n, n, 1.0, None, None), Tri::F);
        assert_eq!(v(&c, n, n, 0.0, None, None), Tri::T);
        assert_eq!(v(&c, n, n, n, None, None), Tri::U);
    }
    // names and the cells file
    assert_eq!(Cell::new(Kind::Fs1, 29, 50, 0, 1).name, "fs1-w29-q50-s1");
    assert_eq!(Cell::new(Kind::Fs3, 15, 50, 0, 1).name, "fs3-w15-q50-s1");
    assert_eq!(Cell::new(Kind::Spx, 15, 0, 0, 1).name, "spx-w15-s1");
    assert_eq!(Cell::new(Kind::Sp, 29, 0, 0, 1).name, "sp-w29-s1");
    // the spike window is paired with the stored centre window: 15 -> 15, 29 -> 30 (the record holds the centre at 1, 5, 15, 30, ... only)
    assert_eq!(
        [
            centre_window(1),
            centre_window(15),
            centre_window(29),
            centre_window(30),
            centre_window(31)
        ],
        [1, 15, 30, 30, 60]
    );
    let p1 = Cell::new(Kind::Fs1, 29, 50, 0, 1).plan();
    assert_eq!((p1.f1, p1.f3), (Some(Feat::Yk(30)), Some(Feat::Sx(29))));
    assert_eq!(p1.t1, Some((Feat::Yk(30), 50)));
    let p2 = Cell::new(Kind::Fs2, 29, 50, 0, 1).plan();
    assert_eq!((p2.f1, p2.f3), (Some(Feat::Yk(30)), Some(Feat::S(29))));
    let p3 = Cell::new(Kind::Fs3, 29, 50, 0, 1).plan();
    assert_eq!(
        (p3.f1, p3.f2, p3.f3),
        (Some(Feat::Y(29)), Some(Feat::Er(29)), Some(Feat::Sx(29)))
    );
    // the grid: 20 cells, unique names; 8 flag cells with s = 1 only (s = 3 is dropped, critic F5), 12 reference cells; the cells file round-trips
    let g = grid_fs();
    assert_eq!(g.len(), 20);
    let mut names: Vec<&str> = g.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 20);
    let k = |kind: Kind| g.iter().filter(|c| c.kind == kind).count();
    assert_eq!(
        [
            k(Kind::Fs1),
            k(Kind::Fs2),
            k(Kind::Fs3),
            k(Kind::Spx),
            k(Kind::Sp),
            k(Kind::K1),
            k(Kind::C7),
            k(Kind::C8)
        ],
        [4, 2, 2, 2, 2, 4, 2, 2]
    );
    assert!(g
        .iter()
        .filter(|c| matches!(c.kind, Kind::Fs1 | Kind::Fs2 | Kind::Fs3))
        .all(|c| c.s == 1));
    assert_eq!(parse_cells(&cells_tsv(&g)).unwrap(), g);
    // the built-in grids by name: the v5 and v6 counts do not move
    assert_eq!(grid_named("fs").unwrap().len(), 20);
    assert_eq!(grid_named("v5").unwrap().len(), 94);
    assert_eq!(grid_named("v6").unwrap().len(), 87);
    assert!(grid_named("v7").is_err());
    // every Fs cell reads only features the tick record has (the gate refuses a cell it cannot read)
    for c in &g {
        assert!(
            c.plan()
                .feats()
                .iter()
                .all(|f| super::regimeg::g_supported(*f)),
            "{}",
            c.name
        );
    }
}

// ---- the file layer end to end on a synthetic store ----

fn day_arrays(first_day: i64, ndays: i64, path: impl Fn(usize) -> f64) -> Vec<(i32, Vec<u8>)> {
    let mut chunks = Vec::new();
    let mut prev = 100.0f64;
    for d in 0..ndays {
        let mut day = [0i64; 5 * DM];
        for i in 0..DM {
            let k = usize::try_from(d).unwrap() * DM + i;
            let (o, c) = (prev, path(k));
            prev = c;
            let e8 = |x: f64| (x * 1e8).round() as i64;
            day[i] = e8(o);
            day[DM + i] = e8(o.max(c) * 1.0005);
            day[2 * DM + i] = e8(o.min(c) * 0.9995);
            day[3 * DM + i] = e8(c);
            day[4 * DM + i] = 0;
        }
        chunks.push((
            i32::try_from(first_day + d).unwrap(),
            encode_day(&day, 3).unwrap(),
        ));
    }
    chunks
}

#[test]
fn the_file_layer_drops_the_trend_fills_and_writes_gate_blocks_and_the_comparators() {
    let dir = tempfile::tempdir().unwrap();
    let month = Month::parse("2026-10-14:2026-10-14").unwrap();
    let day0 = month.ms0 / 86_400_000;
    assert!((DAY0..=DAY1).contains(&day0));
    let ndays = 62i64;
    let first = day0 - (ndays - 1);
    // a seeded random walk; on the month day minutes 600 .. 719 climb 0.5 % a minute
    let mut g = 99u64;
    let mut price = 100.0f64;
    let steps: Vec<f64> = (0..(usize::try_from(ndays).unwrap() * DM))
        .map(|_| {
            g = g.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (f64::from(u32::try_from(g >> 40).unwrap()) / 16_777_216.0 - 0.5) * 0.0016
        })
        .collect();
    let month_start = usize::try_from(ndays - 1).unwrap() * DM;
    let path: Vec<f64> = (0..steps.len())
        .map(|k| {
            let in_trend = k >= month_start + 600 && k < month_start + 720;
            price *= 1.0 + if in_trend { 0.005 } else { steps[k] };
            price
        })
        .collect();
    let chunks = day_arrays(first, ndays, |k| path[k]);
    let m42 = dir.path().join("m42");
    std::fs::create_dir_all(&m42).unwrap();
    std::fs::write(m42.join("TESTUSDT.m42"), store_bytes(&chunks, &[])).unwrap();
    // the fills: 05:00 flat, 05:01 + 0.5 s flat (an edge print), 11:00 inside the trend, 12:05 after it (the window still holds it), 13:20 flat again, and one coin with no store
    let ms0 = month.ms0;
    let at = |minute: i64, extra: i64| ms0 + minute * 60_000 + extra;
    let rows = [
        ("TESTUSDT", at(300, 20_000), 1, 0.001),
        ("TESTUSDT", at(301, 500), 1, 0.002),
        ("TESTUSDT", at(660, 20_000), 1, 0.003),
        ("TESTUSDT", at(725, 20_000), -1, 0.009),
        ("TESTUSDT", at(800, 20_000), 1, 0.008),
        ("NOSTORE", at(660, 20_000), 1, 0.004),
    ];
    let mut text = format!(
        "#meta phase=0 ms0={} ms1={} off=0 lad=1,2 base=r2\ncoin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n",
        month.ms0, month.ms1
    );
    for (n, (sym, t, sd, natf)) in rows.iter().enumerate() {
        let coin = if *sym == "TESTUSDT" { 1 } else { 2 };
        // `D` sets the decision second `w0 + sec x 1000` of the rested orders: row 2 (prints in the trend) was decided at 05:00 (calm), rows 3 and 4 at 11:40 (in the trend); the other rows have no known decision minute
        let dec_at = match n {
            2 => Some(at(300, 30_000)),
            3 | 4 => Some(at(700, 30_000)),
            _ => None,
        };
        let d = dec_at.map_or(i64::try_from(n).unwrap(), |x| x + WARM);
        text.push_str(&format!(
            "{coin}\t{sym}\t{d}\t0\t0\t0\t{sd}\t0\t{t}\t100\t100\t100\t0\t1\t0\t{natf}\t500\n"
        ));
    }
    let fills = dir.path().join("p0.tsv");
    std::fs::write(&fills, text).unwrap();
    let cells = vec![
        Cell::new(Kind::C1, 30, 90, 0, 0),
        Cell::new(Kind::C6, 1, 0, 0, 8),
    ];
    let mk = |out: &str, r3: &[&str], r3b: &[&str], dec: bool| Opts {
        parts: vec![("p0".into(), fills.clone())],
        cells: cells.clone(),
        only: Vec::new(),
        r3: r3.iter().map(|s| (*s).to_string()).collect(),
        r3b: r3b.iter().map(|s| (*s).to_string()).collect(),
        m42: m42.clone(),
        k42: None,
        g42: None,
        month,
        out: dir.path().join(out),
        threads: 2,
        e1: 1,
        dec,
        price_unknown: Default::default(),
    };
    let sm = run(&mk("out", &[], &[], false)).unwrap();
    assert_eq!((sm.cells, sm.coins, sm.fills), (2, 2, 6));
    // E1: no feature differs when the store is cut at the gate minute, no threshold differs when it is cut at the month start
    assert!(sm.e1_checked > 0);
    assert_eq!((sm.e1_differ, sm.e1_thr_differ), (0, 0));
    let out = dir.path().join("out/p0");
    let kept = |name: &str| -> Vec<String> {
        std::fs::read_to_string(out.join(name))
            .unwrap()
            .lines()
            .skip(2)
            .map(|l| l.split('\t').nth(8).unwrap().to_string())
            .collect()
    };
    // C1 (30 min, q 90): the prints at 11:00 and 12:05 are refused, the others stay (the coin with no store stays: unknown)
    let k = kept("fills-c1-w30-q90.tsv");
    let t = |m: i64, e: i64| at(m, e).to_string();
    assert_eq!(
        k,
        vec![t(300, 20_000), t(301, 500), t(800, 20_000), t(660, 20_000)]
    );
    let gate = std::fs::read_to_string(out.join("gate-c1-w30-q90.csv")).unwrap();
    let line = |sym: &str| gate.lines().find(|l| l.contains(sym)).unwrap().to_string();
    // coin,sym,fills,refused,unknown,with,against,no_dir,edge_ref,edge_all,flips
    assert!(
        line("TESTUSDT").ends_with(",5,2,0,1,1,0,0,1,0"),
        "{}",
        line("TESTUSDT")
    );
    assert!(
        line("NOSTORE").ends_with(",1,0,1,0,0,0,0,0,0"),
        "{}",
        line("NOSTORE")
    );
    // one regime run holds both refused prints: a block of kind 4 that starts before 11:00 and ends after 12:05
    let b = std::fs::read(out.join("blocks-c1-w30-q90.f64")).unwrap();
    assert_eq!(b.len(), 5 * 8);
    let f = |k: usize| f64::from_le_bytes(b[8 * k..8 * k + 8].try_into().unwrap());
    assert_eq!((f(0), f(1), f(2)), (0.0, 1.0, 4.0));
    let (start, len) = (f(3), f(4));
    assert!(start <= at(660, 0) as f64 && start + len >= at(725, 0) as f64);
    // E8 / E9 files exist
    for n in [
        "overlap.csv",
        "spearman.csv",
        "common.csv",
        "wall.txt",
        "e1.txt",
        "cells.tsv",
    ] {
        assert!(dir.path().join("out").join(n).exists(), "{n}");
    }
    // R3: the same count (2) dropped, the highest natf of the coin: 12:05 (0.009) and 13:20 (0.008)
    run(&mk("r3", &["c1-w30-q90"], &[], false)).unwrap();
    let r3: Vec<String> = std::fs::read_to_string(dir.path().join("r3/p0/fills-c1-w30-q90-r3.tsv"))
        .unwrap()
        .lines()
        .skip(2)
        .map(|l| l.split('\t').nth(8).unwrap().to_string())
        .collect();
    assert_eq!(
        r3,
        vec![t(300, 20_000), t(301, 500), t(660, 20_000), t(660, 20_000)]
    );
    // r3-short: TESTUSDT refused 2 and has 6 finite natf (not short); NOSTORE refused 0 (not a coin-part of the count)
    let short = std::fs::read_to_string(dir.path().join("r3/r3short.csv")).unwrap();
    assert!(
        short.lines().any(|l| l == "r3,c1-w30-q90,p0,1,0,0"),
        "{short}"
    );
    // R3b: the highest V_W at the print: the two trend prints (the same as the gate here)
    run(&mk("r3b", &[], &["c1-w30-q90"], false)).unwrap();
    let r3b: Vec<String> =
        std::fs::read_to_string(dir.path().join("r3b/p0/fills-c1-w30-q90-r3b.tsv"))
            .unwrap()
            .lines()
            .skip(2)
            .map(|l| l.split('\t').nth(8).unwrap().to_string())
            .collect();
    assert_eq!(r3b, k);
    // E5: the print reading refuses the 11:00 and 12:05 prints; the decision reading the 12:05 and the 13:20 orders (decided at 11:40, in the trend); the 11:00 order was decided at 05:00 (calm)
    let e5 = std::fs::read_to_string(dir.path().join("out/e5.csv")).unwrap();
    assert!(e5.lines().any(|l| l == "p0,c1-w30-q90,6,2,2,1,1"), "{e5}");
    // E7 files exist (no cell of C7c / C8 / C8q here: header only)
    let e7 = std::fs::read_to_string(dir.path().join("out/e7.csv")).unwrap();
    assert_eq!(e7.lines().count(), 1, "{e7}");
    // `--dec`: the verdict file is the decision reading: the 12:05 and 13:20 orders go, the 11:00 order stays, so does the coin with no store
    run(&mk("dec", &[], &[], true)).unwrap();
    let kd: Vec<String> = std::fs::read_to_string(dir.path().join("dec/p0/fills-c1-w30-q90.tsv"))
        .unwrap()
        .lines()
        .skip(2)
        .map(|l| l.split('\t').nth(8).unwrap().to_string())
        .collect();
    assert_eq!(
        kd,
        vec![t(300, 20_000), t(301, 500), t(660, 20_000), t(660, 20_000)]
    );
}

#[test]
fn the_spike_shares_of_the_keep_set_cells_are_counted_at_the_gate_minute() {
    // E7 on the synthetic coin: C8 with s = 1 reads `S_W`; a calm random walk has no spike bar (TR < 5 x NATR), so every known fill is `S = 0`
    let dir = tempfile::tempdir().unwrap();
    let month = Month::parse("2026-10-14:2026-10-14").unwrap();
    let day0 = month.ms0 / 86_400_000;
    let ndays = 62i64;
    let first = day0 - (ndays - 1);
    let chunks = day_arrays(first, ndays, |k| {
        100.0 + 0.001 * f64::from(u16::try_from(k % 1000).unwrap())
    });
    let m42 = dir.path().join("m42");
    std::fs::create_dir_all(&m42).unwrap();
    std::fs::write(m42.join("TESTUSDT.m42"), store_bytes(&chunks, &[])).unwrap();
    let mut text = format!(
        "#meta phase=0 ms0={} ms1={} off=0 lad=1,2 base=r2\ncoin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n",
        month.ms0, month.ms1
    );
    for n in 0..3i64 {
        let t = month.ms0 + (300 + 100 * n) * 60_000 + 20_000;
        text.push_str(&format!(
            "1\tTESTUSDT\t{n}\t0\t0\t0\t1\t0\t{t}\t100\t100\t100\t0\t1\t0\t0.001\t500\n"
        ));
    }
    let fills = dir.path().join("p0.tsv");
    std::fs::write(&fills, text).unwrap();
    let cells = vec![
        Cell::new(Kind::C8, 120, 50, 0, 1),
        Cell::new(Kind::C7c, 60, 30, 0, 0),
        Cell::new(Kind::C1, 30, 90, 0, 0),
    ];
    run(&Opts {
        parts: vec![("p0".into(), fills)],
        cells,
        only: Vec::new(),
        r3: Vec::new(),
        r3b: Vec::new(),
        m42,
        k42: None,
        g42: None,
        month,
        out: dir.path().join("out"),
        threads: 1,
        e1: 0,
        dec: false,
        price_unknown: Default::default(),
    })
    .unwrap();
    let e7 = std::fs::read_to_string(dir.path().join("out/e7.csv")).unwrap();
    // part,cell,fills,need_s,unknown,s_zero,s_between,s_ge: 3 fills, none unknown, all S = 0; C1 does not read S and has no row
    assert!(
        e7.lines().any(|l| l == "p0,c8-w120-q50-s1,3,1,0,3,0,0"),
        "{e7}"
    );
    assert!(
        e7.lines().any(|l| l == "p0,c7c-w60-q30,3,1,0,3,0,0"),
        "{e7}"
    );
    assert_eq!(e7.lines().count(), 3, "{e7}");
}

#[test]
fn the_tick_gate_reads_the_record_of_the_instant_and_counts_a_missing_one_spec_v8() {
    use super::regimeg::{write_g42, GRec};
    use crate::wickwalk::run::LAT;
    let dir = tempfile::tempdir().unwrap();
    let month = Month::parse("2026-10-14:2026-10-14").unwrap();
    let day0 = month.ms0 / 86_400_000;
    let ndays = 62i64;
    let first = day0 - (ndays - 1);
    // a seeded random walk (calm), so the Y quantiles of the fit period are small
    let mut g = 7u64;
    let mut price = 100.0f64;
    let path: Vec<f64> = (0..(usize::try_from(ndays).unwrap() * DM))
        .map(|_| {
            g = g.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            price *=
                1.0 + (f64::from(u32::try_from(g >> 40).unwrap()) / 16_777_216.0 - 0.5) * 0.0016;
            price
        })
        .collect();
    let chunks = day_arrays(first, ndays, |k| path[k]);
    let m42 = dir.path().join("m42");
    std::fs::create_dir_all(&m42).unwrap();
    std::fs::write(m42.join("TESTUSDT.m42"), store_bytes(&chunks, &[])).unwrap();
    let at = |minute: i64, extra: i64| month.ms0 + minute * 60_000 + extra;
    // three fills of one coin: a calm record, a record of a violent 2 % a minute climb, and an instant with NO record
    let times = [at(300, 20_000), at(660, 20_000), at(800, 20_000)];
    let mut text = format!(
        "#meta phase=0 ms0={} ms1={} off=0 lad=1,2 base=r2\ncoin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n",
        month.ms0, month.ms1
    );
    for (n, t) in times.iter().enumerate() {
        text.push_str(&format!(
            "1\tTESTUSDT\t{n}\t0\t0\t0\t1\t0\t{t}\t100\t100\t100\t0\t1\t0\t0.00{n}\t500\n"
        ));
    }
    let fills = dir.path().join("p0.tsv");
    std::fs::write(&fills, text).unwrap();
    let rec = |t: i64, growth: f64| {
        let mut cl = [100.0f64; 31];
        for (j, x) in cl.iter_mut().enumerate() {
            *x = 100.0 * growth.powi(-i32::try_from(j).unwrap());
        }
        GRec {
            t,
            cl,
            tr: [0.001; 30],
            kc: [f64::NAN; 8],
            sd: [f64::NAN; 7],
            kn: [0; 7],
        }
    };
    let gdir = dir.path().join("g42");
    std::fs::create_dir_all(&gdir).unwrap();
    write_g42(
        &gdir.join("TESTUSDT.g42"),
        &[rec(times[0] - LAT, 1.0), rec(times[1] - LAT, 1.02)],
    )
    .unwrap();
    let cells = vec![Cell::new(Kind::C1, 30, 90, 0, 0)];
    let o = Opts {
        parts: vec![("p0".into(), fills.clone())],
        cells,
        only: Vec::new(),
        r3: Vec::new(),
        r3b: Vec::new(),
        m42: m42.clone(),
        k42: None,
        g42: Some(gdir),
        month,
        out: dir.path().join("out"),
        threads: 1,
        e1: 0,
        dec: false,
        price_unknown: Default::default(),
    };
    let sm = run(&o).unwrap();
    assert_eq!((sm.cells, sm.coins, sm.fills, sm.g_missing), (1, 1, 3, 0));
    let out = dir.path().join("out");
    // the climb is refused, the calm record and the fill with no record stay
    let kept: Vec<String> = std::fs::read_to_string(out.join("p0/fills-c1-w30-q90.tsv"))
        .unwrap()
        .lines()
        .skip(2)
        .map(|l| l.split('\t').nth(8).unwrap().to_string())
        .collect();
    assert_eq!(kept, vec![times[0].to_string(), times[2].to_string()]);
    // the missing record is counted, not silent: 3 fills, 1 without a record, 1 unknown verdict
    let missing = std::fs::read_to_string(out.join("missing.csv")).unwrap();
    assert!(missing.contains("p0,c1-w30-q90,3,1,1"), "{missing}");
    // the completed-minute reading is a check column
    assert!(out.join("ebar.csv").exists());
    let wall = std::fs::read_to_string(out.join("wall.txt")).unwrap();
    assert!(wall.contains("tick gate (g42)"), "{wall}");
    // spec v8 EK5 (c): a coin of `source-fail.txt` has every PRICE verdict unknown, so the climb is kept too and the 3 fills count as unknown
    let o2 = Opts {
        parts: o.parts.clone(),
        cells: o.cells.clone(),
        only: Vec::new(),
        r3: Vec::new(),
        r3b: Vec::new(),
        m42,
        k42: None,
        g42: o.g42.clone(),
        month: o.month,
        out: dir.path().join("out2"),
        threads: 1,
        e1: 0,
        dec: false,
        price_unknown: ["TESTUSDT".to_string()].into_iter().collect(),
    };
    run(&o2).unwrap();
    let out2 = dir.path().join("out2");
    let kept2 = std::fs::read_to_string(out2.join("p0/fills-c1-w30-q90.tsv")).unwrap();
    assert_eq!(kept2.lines().skip(2).count(), 3);
    let missing2 = std::fs::read_to_string(out2.join("missing.csv")).unwrap();
    assert!(missing2.contains("p0,c1-w30-q90,3,1,3"), "{missing2}");
}

#[test]
fn the_gate_writes_the_per_fill_verdict_file_and_the_source_fail_list_blinds_only_the_price_features(
) {
    use super::regimeg::{write_g42, GRec};
    use crate::wickwalk::run::LAT;
    let dir = tempfile::tempdir().unwrap();
    let month = Month::parse("2026-10-14:2026-10-14").unwrap();
    let day0 = month.ms0 / 86_400_000;
    let ndays = 62i64;
    let first = day0 - (ndays - 1);
    let mut g = 7u64;
    let mut price = 100.0f64;
    let path: Vec<f64> = (0..(usize::try_from(ndays).unwrap() * DM))
        .map(|_| {
            g = g.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            price *=
                1.0 + (f64::from(u32::try_from(g >> 40).unwrap()) / 16_777_216.0 - 0.5) * 0.0016;
            price
        })
        .collect();
    let chunks = day_arrays(first, ndays, |k| path[k]);
    let m42 = dir.path().join("m42");
    std::fs::create_dir_all(&m42).unwrap();
    std::fs::write(m42.join("TESTUSDT.m42"), store_bytes(&chunks, &[])).unwrap();
    let at = |minute: i64, extra: i64| month.ms0 + minute * 60_000 + extra;
    // four fills: a spike only in the newest bar (bar 0), a spike in bar 2, no spike, and an instant with NO record
    let times = [
        at(300, 20_000),
        at(660, 20_000),
        at(700, 20_000),
        at(800, 20_000),
    ];
    let mut text = format!(
        "#meta phase=0 ms0={} ms1={} off=0 lad=1,2 base=r2\ncoin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n",
        month.ms0, month.ms1
    );
    for (n, t) in times.iter().enumerate() {
        text.push_str(&format!(
            "1\tTESTUSDT\t{n}\t0\t0\t0\t1\t0\t{t}\t100\t100\t100\t0\t1\t0\t0.00{n}\t500\n"
        ));
    }
    let fills = dir.path().join("p0.tsv");
    std::fs::write(&fills, text).unwrap();
    let rec = |t: i64, bar: Option<usize>| {
        let mut tr = [0.001f64; 30];
        if let Some(b) = bar {
            tr[b] = 0.05;
        }
        GRec {
            t,
            cl: [100.0; 31],
            tr,
            kc: [f64::NAN; 8],
            sd: [f64::NAN; 7],
            kn: [0; 7],
        }
    };
    let gdir = dir.path().join("g42");
    std::fs::create_dir_all(&gdir).unwrap();
    write_g42(
        &gdir.join("TESTUSDT.g42"),
        &[
            rec(times[0] - LAT, Some(0)),
            rec(times[1] - LAT, Some(2)),
            rec(times[2] - LAT, None),
        ],
    )
    .unwrap();
    let cells = vec![
        Cell::new(Kind::Spx, 3, 0, 0, 1),
        Cell::new(Kind::Sp, 3, 0, 0, 1),
    ];
    let mk = |out: &str, pu: &[&str]| Opts {
        parts: vec![("p0".into(), fills.clone())],
        cells: cells.clone(),
        only: Vec::new(),
        r3: Vec::new(),
        r3b: Vec::new(),
        m42: m42.clone(),
        k42: None,
        g42: Some(gdir.clone()),
        month,
        out: dir.path().join(out),
        threads: 1,
        e1: 0,
        dec: false,
        price_unknown: pu.iter().map(|x| (*x).to_string()).collect(),
    };
    run(&mk("out", &[])).unwrap();
    let v = |out: &str, cell: &str| {
        std::fs::read_to_string(dir.path().join(out).join(format!("p0/verdict-{cell}.txt")))
            .unwrap()
    };
    // Sx(3): the spike in the newest bar does not count (R), the spike in bar 2 does (K), no spike (R), no record (U)
    assert_eq!(v("out", "spx-w3-s1"), "RKRU\n");
    // S(3): the newest bar counts too
    assert_eq!(v("out", "sp-w3-s1"), "KKRU\n");
    // the fills file keeps what the verdict file does not call refused (K and U), in the base order
    let kept = std::fs::read_to_string(dir.path().join("out/p0/fills-spx-w3-s1.tsv")).unwrap();
    assert_eq!(kept.lines().skip(2).count(), 2);
    // a coin of the source-fail list: every price feature unknown, so every verdict is U and every fill is kept
    run(&mk("out2", &["TESTUSDT"])).unwrap();
    assert_eq!(v("out2", "spx-w3-s1"), "UUUU\n");
}
