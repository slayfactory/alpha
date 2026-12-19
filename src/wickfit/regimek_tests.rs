//! Tests of the Kalman measures of the trend filter v6 (`regimek.rs`, the K kinds of `regime.rs`; spec-v6 § 3, § 5, § 8): the per-bar aggregation and the window features on hand-counted coins, the causality of the builder
//! and of every K feature (a value never changes when the data after the gate minute change), chunk equality (EK2), the file round trip, the grid of 120 cells and the verdicts of K1 - K4.

use super::regime::*;
use super::regimek::*;
use super::{DM, NPOS};

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

fn same_bar(a: &Bar, b: &Bar) -> bool {
    a.cb.to_bits() == b.cb.to_bits()
        && a.n == b.n
        && a.sd.to_bits() == b.sd.to_bits()
        && a.up == b.up
        && a.dn == b.dn
}

fn bar(cb: f64, n: u8, sd: f64, up: u8, dn: u8) -> Bar {
    Bar { cb, n, sd, up, dn }
}

/// bars of `NPOS` minutes: c 100, h 100.5, l 99.5 (TR = 0.01 everywhere but the first bar)
fn flat() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    (vec![100.0; NPOS], vec![100.5; NPOS], vec![99.5; NPOS])
}

/// the NATR the research stores for a flat 0.01 TR (f32 widened)
fn n001() -> f64 {
    f64::from(0.01f32)
}

#[test]
fn aggregate_counts_a_hand_counted_three_minute_coin() {
    // 181 seconds, the centre 100 everywhere, sigma 1 from second 1 on (second 0 has none, as the filter's first second)
    let mut y = vec![100.0; 181];
    let c = vec![100.0; 181];
    let mut sg = vec![1.0; 181];
    sg[0] = f64::NAN;
    // bar 0 = seconds 1 ..= 60: ten seconds +1.5 sigma (away up), ten at +0.5 (not away), five at -2 (away down), the rest on the centre
    for s in 1..=10 {
        y[s] = 101.5;
    }
    for s in 11..=20 {
        y[s] = 100.5;
    }
    for s in 21..=25 {
        y[s] = 98.0;
    }
    // bar 1 = seconds 61 ..= 120: three seconds without a valid sigma, the displacement of the valid ones is 0
    for s in 61..=63 {
        sg[s] = f64::NAN;
        y[s] = 150.0;
    }
    // bar 2 = seconds 121 ..= 180: +1.0 sigma exactly on every second (the boundary counts as away)
    for s in 121..=180 {
        y[s] = 101.0;
    }
    let b = aggregate(&y, &c, &sg, 0, 3, 1.0);
    assert_eq!(b.len(), 3);
    assert!(same_bar(&b[0], &bar(100.0, 60, 10.0, 10, 5)), "{:?}", b[0]);
    assert!(same_bar(&b[1], &bar(100.0, 57, 0.0, 0, 0)), "{:?}", b[1]);
    assert!(same_bar(&b[2], &bar(100.0, 60, 60.0, 60, 0)), "{:?}", b[2]);
    // a bar that reaches past the arrays is unknown
    let b4 = aggregate(&y, &c, &sg, 0, 4, 1.0);
    assert!(same_bar(&b4[3], &Bar::UNKNOWN));
    // a non-positive or missing centre is unknown but the seconds still count
    let mut c2 = c.clone();
    c2[0] = f64::NAN;
    assert!(aggregate(&y, &c2, &sg, 0, 1, 1.0)[0].cb.is_nan());
}

fn kdata_by_hand() -> KData {
    // positions p_lo .. p_lo + 3: the centre 100 -> 101 -> 102 -> 103; bar 1 has only 57 valid seconds
    KData {
        p_lo: DM + 1000,
        bars: vec![
            bar(100.0, 60, 10.0, 10, 5),
            bar(101.0, 60, -30.0, 0, 30),
            bar(102.0, 57, 12.0, 4, 0),
            bar(103.0, 60, 0.0, 0, 0),
        ],
    }
}

#[test]
fn the_window_numbers_on_a_hand_counted_coin() {
    let d = kdata_by_hand();
    let k = KMin::new(&d);
    let p = d.p_lo;
    // W = 1 at the position after bar 0: the move of the centre 100 -> 101 and the counts of bar 0
    let w = k.window(p + 1, 1).unwrap();
    assert!(near(w.rk, (101.0f64 / 100.0).ln(), 1e-15));
    assert_eq!((w.n, w.up, w.dn), (60, 10, 5));
    assert!(near(w.time_away(), 5.0 / 60.0, 1e-15), "net (10 - 5) / 60");
    assert!(near(w.distance(), 10.0 / 60.0, 1e-15));
    // W = 2 over bars 0 and 1: 120 valid seconds, up 10, down 35, sum -20
    let w2 = k.window(p + 2, 2).unwrap();
    assert!(near(w2.rk, (102.0f64 / 100.0).ln(), 1e-15));
    assert_eq!((w2.n, w2.up, w2.dn), (120, 10, 35));
    assert!(near(w2.time_away(), -25.0 / 120.0, 1e-15));
    assert!(near(w2.distance(), -20.0 / 120.0, 1e-15));
    // a window that holds the bar with 57 valid seconds is unknown (W = 1 at p + 3, W = 2 at p + 3, W = 3 at p + 3)
    assert!(k.window(p + 3, 1).is_none());
    assert!(k.window(p + 3, 2).is_none());
    assert!(k.window(p + 3, 3).is_none());
    // a window that starts before the data is unknown; so are W = 0 and a position past the arrays
    assert!(k.window(p, 1).is_none());
    assert!(k.window(p + 1, 0).is_none());
    assert!(k.window(NPOS + 5, 1).is_none());
}

#[test]
fn the_features_through_core_on_a_hand_counted_coin() {
    let d = kdata_by_hand();
    let (c, h, l) = flat();
    let core = Core::new(&c, &h, &l, &[]).with_kmin(KMin::new(&d));
    let p = d.p_lo;
    // Yk_1 = |ln(101 / 100)| / (N x 1) with N the NATR of the 180 bars before the window start (flat 0.01)
    let yk1 = core.feat_at(Feat::Yk(1), p + 1);
    assert!(near(yk1, (101.0f64 / 100.0).ln() / n001(), 1e-12), "{yk1}");
    let yk2 = core.feat_at(Feat::Yk(2), p + 2);
    assert!(
        near(
            yk2,
            (102.0f64 / 100.0).ln() / (n001() * 2.0f64.sqrt()),
            1e-12
        ),
        "{yk2}"
    );
    assert!(near(
        core.feat_at(Feat::Rk(1), p + 1),
        (1.01f64).ln(),
        1e-12
    ));
    assert!(near(core.feat_at(Feat::Tk(1), p + 1), 5.0 / 60.0, 1e-12));
    assert!(near(
        core.feat_at(Feat::Tks(2), p + 2),
        -25.0 / 120.0,
        1e-12
    ));
    assert!(near(core.feat_at(Feat::Tk(2), p + 2), 25.0 / 120.0, 1e-12));
    assert!(near(core.feat_at(Feat::Dk(1), p + 1), 10.0 / 60.0, 1e-12));
    assert!(near(
        core.feat_at(Feat::Dks(2), p + 2),
        -20.0 / 120.0,
        1e-12
    ));
    // unknown: the window with the 57-second bar, a position before the data, and every K feature of a Core without a store
    assert!(core.feat_at(Feat::Yk(1), p + 3).is_nan());
    assert!(core.feat_at(Feat::Tk(1), p).is_nan());
    let bare = Core::new(&c, &h, &l, &[]);
    for f in [
        Feat::Yk(1),
        Feat::Rk(1),
        Feat::Tk(1),
        Feat::Tks(1),
        Feat::Dk(1),
        Feat::Dks(1),
    ] {
        assert!(bare.feat_at(f, p + 1).is_nan(), "{f:?}");
        assert!(f.is_kalman());
    }
    assert!(!Feat::Y(1).is_kalman());
    // the thresholds of the K features are per-coin quantiles of the fit period
    assert!(
        Feat::Yk(5).has_threshold() && Feat::Tk(5).has_threshold() && Feat::Dk(5).has_threshold()
    );
    assert!(
        !Feat::Rk(5).has_threshold()
            && !Feat::Tks(5).has_threshold()
            && !Feat::Dks(5).has_threshold()
    );
}

/// a deterministic price path: a random walk with an occasional one-second spike, one print every 200 ms
fn tape(secs: usize) -> (Vec<i64>, Vec<f64>) {
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut price = 100.0f64;
    for k in 0..secs * 5 {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let u = f64::from(u32::try_from(x >> 40).unwrap()) / f64::from(1u32 << 24) - 0.5;
        price += 0.02 * u + 0.0005;
        let spike = if k % 4_999 == 0 { 0.8 } else { 0.0 };
        t.push(i64::try_from(k).unwrap() * 200);
        p.push(price + spike);
    }
    (t, p)
}

#[test]
fn the_builder_is_causal_a_tape_cut_at_a_boundary_gives_the_same_bars() {
    let (t, p) = tape(3 * 3600);
    let ns = 3 * 3600;
    let full = chunk_bars(&t, &p, 0, ns, 0, 180);
    assert_eq!(full.len(), 180);
    // some bars are known (after the 300-s warm-up of sigma) and the walk is not constant
    assert!(full.iter().skip(6).all(|b| b.n == 60));
    assert!(full.iter().any(|b| b.up > 0 || b.dn > 0));
    // cut the prints at minute 100: every bar whose last second ends at or before the cut is bit-equal
    let cut_ms = 100 * 60_000;
    let keep = t.partition_point(|&x| x < cut_ms);
    let part = chunk_bars(&t[..keep], &p[..keep], 0, ns, 0, 180);
    for j in 0..100 {
        assert!(
            same_bar(&full[j], &part[j]),
            "bar {j}: {:?} vs {:?}",
            full[j],
            part[j]
        );
    }
    // not vacuous: after the cut the carried last print differs from the real prints
    assert!((100..180).any(|j| !same_bar(&full[j], &part[j])));
}

#[test]
fn a_chunk_with_one_warm_up_day_equals_the_continuous_run_ek2() {
    // 3 days of prints, one every 2 s
    let day: i64 = 86_400_000;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let mut x: u64 = 12_345;
    let mut price = 50.0f64;
    for k in 0..(3 * 86_400 / 2) {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let u = f64::from(u32::try_from(x >> 40).unwrap()) / f64::from(1u32 << 24) - 0.5;
        price += 0.01 * u;
        t.push(i64::try_from(k).unwrap() * 2000);
        p.push(price);
    }
    let cont = chunk_bars(&t, &p, 0, 3 * 86_400, 2 * day, 1440);
    let from = t.partition_point(|&x| x < day);
    let chunk = chunk_bars(&t[from..], &p[from..], day, 2 * 86_400, 2 * day, 1440);
    assert_eq!((cont.len(), chunk.len()), (1440, 1440));
    let mut differ = 0usize;
    for (a, b) in cont.iter().zip(&chunk) {
        let eq = near(a.cb, b.cb, 1e-9)
            && a.n == b.n
            && a.up == b.up
            && a.dn == b.dn
            && (a.sd - b.sd).abs() <= 1e-9 * a.sd.abs().max(1.0);
        differ += usize::from(!eq);
    }
    assert_eq!(differ, 0, "bars that differ after the warm-up day");
}

#[test]
fn every_k_feature_is_causal_a_cut_store_gives_the_same_bits() {
    // 40 bars with varied numbers; the features at i read nothing after the START of bar i
    let bars: Vec<Bar> = (0..40usize)
        .map(|j| {
            let f = f64::from(u32::try_from(j).unwrap());
            bar(
                100.0 + 0.3 * f + (f * 0.7).sin(),
                60,
                (f * 1.3).cos() * 20.0,
                u8::try_from(j % 7).unwrap(),
                u8::try_from(j % 5).unwrap(),
            )
        })
        .collect();
    let d = KData {
        p_lo: DM + 1000,
        bars,
    };
    let (c, h, l) = flat();
    let full = Core::new(&c, &h, &l, &[]).with_kmin(KMin::new(&d));
    let feats = [
        Feat::Yk(1),
        Feat::Yk(5),
        Feat::Rk(5),
        Feat::Tk(1),
        Feat::Tks(5),
        Feat::Dk(5),
        Feat::Dks(1),
    ];
    for i in [d.p_lo + 6, d.p_lo + 13, d.p_lo + 25, d.p_lo + 39] {
        let cut = Core::new(&c[..i], &h[..i], &l[..i], &[]).with_kmin(KMin::new(&d).cut(i));
        // the same data with every later bar replaced by garbage, the START state of bar i kept (it is built from data before i)
        let mut g = d.clone();
        for (j, b) in g.bars.iter_mut().enumerate() {
            if d.p_lo + j > i {
                *b = bar(1e9, 60, 1e9, 60, 0);
            } else if d.p_lo + j == i {
                b.n = 60;
                b.sd = 1e9;
                b.up = 60;
                b.dn = 0;
            }
        }
        let garbled = Core::new(&c, &h, &l, &[]).with_kmin(KMin::new(&g));
        for f in feats {
            let a = full.feat_at(f, i);
            let b = cut.feat_at(f, i);
            let e = garbled.feat_at(f, i);
            assert!(a.is_finite(), "{f:?} at {i} is known");
            assert_eq!(a.to_bits(), b.to_bits(), "{f:?} at {i}: cut store");
            assert_eq!(a.to_bits(), e.to_bits(), "{f:?} at {i}: later bars changed");
        }
    }
}

#[test]
fn the_k42_file_round_trips_and_refuses_a_foreign_one() {
    let mut d = kdata_by_hand();
    d.bars.push(Bar::UNKNOWN);
    let b = encode(&d).unwrap();
    assert_eq!(b.len(), 20 + d.bars.len() * 19);
    let back = decode(&b).unwrap();
    assert_eq!(back.p_lo, d.p_lo);
    assert_eq!(back.bars.len(), d.bars.len());
    for (x, y) in d.bars.iter().zip(&back.bars) {
        assert!(same_bar(x, y));
    }
    let mut bad = b.clone();
    bad[0] = b'X';
    assert!(decode(&bad).is_err());
    let mut other = b.clone();
    other[12..20].copy_from_slice(&2.0f64.to_le_bytes());
    assert!(
        decode(&other).is_err(),
        "a store written with another away_sig"
    );
    assert!(decode(&b[..30]).is_err());
}

#[test]
fn the_v6_grid_has_120_cells_with_unique_names_and_the_counts_of_the_spec() {
    let g = grid_v6();
    assert_eq!(g.len(), 120);
    let mut names: Vec<&str> = g.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 120);
    // none of them is a cell of v5
    let v5 = grid();
    assert_eq!(v5.len(), 94);
    assert!(g.iter().all(|c| !v5.iter().any(|x| x.name == c.name)));
    let n = |k: Kind| g.iter().filter(|c| c.kind == k).count();
    assert_eq!(
        [
            n(Kind::C1),
            n(Kind::C2),
            n(Kind::C3),
            n(Kind::C4),
            n(Kind::C8),
            n(Kind::C8q),
            n(Kind::K1),
            n(Kind::K2),
            n(Kind::K3),
            n(Kind::K4)
        ],
        [9, 6, 6, 8, 8, 8, 21, 21, 21, 12]
    );
    // the windows of the spec: price cells at the short windows v5 lacks, K1 - K3 at seven windows, K4 from 5 minutes
    assert!(g
        .iter()
        .filter(|c| c.kind == Kind::C1)
        .all(|c| [1, 5, 15].contains(&c.w)));
    assert!(g
        .iter()
        .filter(|c| c.kind == Kind::C3)
        .all(|c| [5, 15].contains(&c.w)));
    assert!(g
        .iter()
        .filter(|c| matches!(c.kind, Kind::K1 | Kind::K2 | Kind::K3))
        .all(|c| [1, 5, 15, 30, 60, 120, 240].contains(&c.w)));
    assert!(g.iter().filter(|c| c.kind == Kind::K4).all(|c| c.w >= 5));
    // the cells file round-trips and names carry the kind
    assert_eq!(parse_cells(&cells_tsv(&g)).unwrap(), g);
    assert!(g.iter().any(|c| c.name == "k1-w1-q90") && g.iter().any(|c| c.name == "k4-w240-q95"));
    // no cell of v6 reads the efficiency at one bar (undefined, spec-v6 § 4): the ER-based concepts start at 5 minutes
    assert!(g
        .iter()
        .filter(|c| matches!(c.kind, Kind::C3 | Kind::C4 | Kind::C8 | Kind::C8q))
        .all(|c| c.w >= 5));
    // the plans read the features the spec names
    let p1 = Cell::new(Kind::K1, 15, 95, 0, 0).plan();
    assert_eq!(p1.f1, Some(Feat::Yk(15)));
    assert_eq!(p1.t1, Some((Feat::Yk(15), 95)));
    assert_eq!(p1.sg, Feat::Rk(15));
    let p4 = Cell::new(Kind::K4, 30, 90, 0, 0).plan();
    assert_eq!((p4.f1, p4.f2), (Some(Feat::Y(30)), Some(Feat::Yk(30))));
    assert_eq!(
        (p4.t1, p4.t2),
        (Some((Feat::Y(30), 90)), Some((Feat::Yk(30), 90)))
    );
    assert_eq!(p4.sg, Feat::R(30));
    assert_eq!(Cell::new(Kind::K2, 5, 90, 0, 0).plan().sg, Feat::Tks(5));
    assert_eq!(Cell::new(Kind::K3, 5, 90, 0, 0).plan().sg, Feat::Dks(5));
}

fn vk(cell: &Cell, f1: f64, f2: f64, t1: Option<f64>, t2: Option<f64>) -> Tri {
    let (a, b, c) = ([f1], [f2], [f64::NAN]);
    let r = Res {
        f1: &a,
        f2: &b,
        f3: &c,
        sg: &[1.0],
        t1,
        t2,
        off: 0,
    };
    verdict(cell, &r, 0).0
}

#[test]
fn the_verdicts_of_k1_to_k4_and_the_unknown_rule() {
    let n = f64::NAN;
    for kind in [Kind::K1, Kind::K2, Kind::K3] {
        let c = Cell::new(kind, 30, 95, 0, 0);
        assert_eq!(vk(&c, 5.0, n, Some(4.0), None), Tri::T);
        assert_eq!(vk(&c, 4.0, n, Some(4.0), None), Tri::T, "at the threshold");
        assert_eq!(vk(&c, 3.0, n, Some(4.0), None), Tri::F);
        assert_eq!(vk(&c, n, n, Some(4.0), None), Tri::U);
        assert_eq!(vk(&c, 5.0, n, None, None), Tri::U);
    }
    // K4: price AND centre; one known false is false, an unknown conjunct leaves the fill in
    let k4 = Cell::new(Kind::K4, 30, 90, 0, 0);
    assert_eq!(vk(&k4, 5.0, 6.0, Some(4.0), Some(5.0)), Tri::T);
    assert_eq!(vk(&k4, 5.0, 4.0, Some(4.0), Some(5.0)), Tri::F);
    assert_eq!(vk(&k4, 3.0, 6.0, Some(4.0), Some(5.0)), Tri::F);
    assert_eq!(vk(&k4, 5.0, n, Some(4.0), Some(5.0)), Tri::U);
    assert_eq!(vk(&k4, 3.0, n, Some(4.0), Some(5.0)), Tri::F);
    assert_eq!(vk(&k4, 5.0, 6.0, Some(4.0), None), Tri::U);
}
