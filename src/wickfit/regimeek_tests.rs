//! Tests of the EK2 / EK4 checks on real coins (`regimeek.rs`; flat-spikes SPEC § 6, A5): the plans, the counters, the base window against the store's filter on a synthetic tape, a window that starts later,
//! the plan builder that reads nothing for a skipped chunk, the seeded draw.

use super::regimeek::*;
use super::regimeg::{chunk_recs_from_prints, GRec, NB};
use super::regimek::{build_coin_plan, chunk_plan, Span};
use super::{DAY0, STEP};
use crate::wickwalk::tape::CoinTape;

fn rec() -> GRec {
    GRec {
        t: 0,
        cl: [100.0; NB + 1],
        tr: [0.01; NB],
        kc: [100.0; 8],
        sd: [1.0; 7],
        kn: [60; 7],
    }
}

/// `n` prints, one every `dt` ms from `t0`, a seeded random walk around 50
fn tape(t0: i64, n: i64, dt: i64) -> (Vec<i64>, Vec<f64>) {
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let mut x: u64 = 987_654_321;
    let mut price = 50.0f64;
    for k in 0..n {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let u = f64::from(u32::try_from(x >> 40).unwrap()) / f64::from(1u32 << 24) - 0.5;
        price += 0.02 * u;
        t.push(t0 + k * dt);
        p.push(price);
    }
    (t, p)
}

#[test]
fn the_registered_plan_tiles_the_range_in_chunks_of_the_given_length() {
    let p = chunk_plan(10, 22, 5);
    let v: Vec<(i64, i64, bool)> = p.iter().map(|s| (s.ds, s.de, s.skip)).collect();
    assert_eq!(v, vec![(10, 14, false), (15, 19, false), (20, 22, false)]);
    assert_eq!(chunk_plan(7, 7, 5).len(), 1);
    // a chunk length of zero cannot loop for ever
    assert_eq!(chunk_plan(1, 3, 0).len(), 3);
}

#[test]
fn the_continuous_plan_is_one_chunk_after_the_last_missing_day() {
    let one = continuous_plan(100, 130, None);
    assert_eq!(
        one,
        vec![Span {
            ds: 100,
            de: 130,
            skip: false
        }]
    );
    assert_eq!(plan_start(&one), Some(100));
    let two = continuous_plan(100, 130, Some(110));
    assert_eq!(
        two,
        vec![
            Span {
                ds: 100,
                de: 110,
                skip: true
            },
            Span {
                ds: 111,
                de: 130,
                skip: false
            }
        ]
    );
    assert_eq!(plan_start(&two), Some(111));
    let none = continuous_plan(100, 130, Some(130));
    assert_eq!(none.len(), 1);
    assert_eq!(plan_start(&none), None);
}

#[test]
fn a_plan_that_does_not_tile_is_refused_and_a_skipped_chunk_reads_nothing() {
    let day = DAY0 + 100;
    let mut tape = CoinTape::new("/nonexistent-tick-store-for-the-test", "XUSDT");
    let bad = [
        Span {
            ds: day,
            de: day + 2,
            skip: false,
        },
        Span {
            ds: day + 4,
            de: day + 9,
            skip: false,
        },
    ];
    assert!(build_coin_plan(&mut tape, day, day + 9, &[], &bad).is_err());
    let short = chunk_plan(day, day + 5, 5);
    assert!(build_coin_plan(&mut tape, day, day + 9, &[], &short).is_err());
    // a tiling plan on a tape with no files: every chunk is unknown, the bars are all unknown, the count of chunks is the plan's
    let plan = continuous_plan(day, day + 9, Some(day + 4));
    let (kd, recs, st) =
        build_coin_plan(&mut tape, day, day + 9, &[day * 86_400_000 + 5], &plan).unwrap();
    assert_eq!((st.chunks, st.chunks_unknown, st.ticks), (2, 2, 0));
    assert_eq!(kd.bars.len(), 10 * 1440);
    assert!(kd.bars.iter().all(|b| b.cb.is_nan() && b.n == 0));
    assert!(recs.is_empty());
}

#[test]
fn the_counters_count_what_differs_and_nothing_else() {
    let a = rec();
    let mut acc = Acc::default();
    acc.add(&a, &a);
    assert_eq!(
        (
            acc.recs,
            acc.kc_cmp,
            acc.kc_over,
            acc.sd_over,
            acc.kn_diff,
            acc.price_diff
        ),
        (1, 8, 0, 0, 0, 0)
    );
    assert!(acc.kc_max_abs.abs() < f64::MIN_POSITIVE);
    let mut b = rec();
    b.kc[0] += 1e-6;
    b.kc[1] = f64::NAN;
    b.kn[2] = 59;
    b.sd[3] += 1e-3;
    b.cl[0] = 99.0;
    let mut acc = Acc::default();
    acc.add(&a, &b);
    assert_eq!(acc.kc_cmp, 7);
    assert_eq!(acc.kc_over, 1);
    assert_eq!(acc.kc_one_sided, 1);
    assert!((acc.kc_max_abs - 1e-6).abs() < 1e-12);
    assert!((acc.kc_max_rel - 1e-8).abs() < 1e-12);
    assert_eq!(acc.kn_diff, 1);
    assert_eq!(acc.sd_over, 1);
    assert_eq!(acc.price_diff, 1);
    // the windows read by the cells: a change only in the 120-minute centre is outside the first five centres
    let mut far = rec();
    far.kc[6] += 1e-6;
    let (mut near_acc, mut all_acc) = (Acc::default(), Acc::default());
    near_acc.add_n(&a, &far, 5, 4);
    all_acc.add(&a, &far);
    assert_eq!((near_acc.kc_over, all_acc.kc_over), (0, 1));
    assert_eq!((near_acc.kc_cmp, all_acc.kc_cmp), (5, 8));
    assert!(rec_bits_eq(&a, &a.clone()));
    assert!(!rec_bits_eq(&a, &b));
    // NaN equals NaN to the bit
    let mut c = rec();
    c.kc[4] = f64::NAN;
    assert!(rec_bits_eq(&c, &c.clone()));
}

#[test]
fn the_walker_window_filter_equals_the_store_filter_bit_for_bit_on_a_synthetic_tape_ek4() {
    // 6 hours of prints every 700 ms; the same grid from the same origin read by the walker's `grid_filter` and by the store's
    let secs = 6 * 3600;
    let (t, p) = tape(0, secs * 1000 / 700, 700);
    let instants = [4 * 3600 * 1000i64 + 17, 5 * 3600 * 1000 + 59_999];
    let ns = usize::try_from(secs).unwrap();
    let (base, c) = window_recs(&t, &p, 0, ns, &instants);
    let store = chunk_recs_from_prints(&t, &p, 0, ns, &instants);
    assert_eq!(base.len(), 2);
    for (a, b) in base.iter().zip(&store) {
        assert!(rec_bits_eq(a, b), "{a:?} vs {b:?}");
        assert!(a.kc.iter().all(|x| x.is_finite()));
    }
    assert_eq!(c.len(), ns + 1);
}

#[test]
fn a_window_that_starts_later_gives_the_same_centre_after_the_warm_up_ek4() {
    // 2 days of prints every 2 s: one grid from the start (the chunk) and one that starts 1 day later with the base's own 2-hour warm-up in front of the decision
    let day: i64 = 86_400_000;
    let (t, p) = tape(0, 2 * 86_400 / 2, 2000);
    let long = chunk_recs_from_prints(
        &t,
        &p,
        0,
        2 * 86_400,
        &[day + 9 * 3_600_000 + 123, day + 20 * 3_600_000],
    );
    let w0 = day;
    let from = t.partition_point(|&x| x < w0);
    let (win, _) = window_recs(
        &t[from..],
        &p[from..],
        w0,
        86_400,
        &[day + 9 * 3_600_000 + 123, day + 20 * 3_600_000],
    );
    let mut acc = Acc::default();
    for (a, b) in long.iter().zip(&win) {
        acc.add(a, b);
    }
    assert_eq!(acc.recs, 2);
    // the windows up to 60 minutes lie inside the shorter grid; the longer ones are one-sided or equal
    assert!(acc.kc_cmp >= 6, "{acc:?}");
    assert!(acc.kc_max_rel <= REL_TOL, "max rel {:e}", acc.kc_max_rel);
    assert_eq!(acc.kn_diff, 0, "{acc:?}");
    assert_eq!(acc.price_diff, 0);
}

#[test]
fn the_decision_instant_of_a_fill_is_the_window_origin_plus_its_second() {
    let r = FillRow {
        sym: "XUSDT".into(),
        d: 1_792_130_400_000.0,
        wend: 1_792_137_600_000,
        sec: 7_508,
        t_in: 1_792_131_000_000,
        level: 1.0,
        centre: 2.0,
    };
    // `natr::w0_of` (the gate's rule): (D - 2 h) rounded down to a second, plus the phase
    assert_eq!(r.w0(0), 1_792_123_200_000);
    assert_eq!(r.dec_t(0), 1_792_123_200_000 + 7_508 * STEP);
    assert_eq!(r.dec_t(250), 1_792_123_200_250 + 7_508 * STEP);
    assert_eq!(r.g_t(), 1_792_131_000_000 - 4);
}

#[test]
fn the_draw_is_a_seeded_sorted_subset() {
    let v: Vec<String> = (0..40).map(|i| format!("C{i:02}")).collect();
    let a = draw(v.clone(), 10, 7);
    let b = draw(v.clone(), 10, 7);
    let c = draw(v.clone(), 10, 8);
    assert_eq!(a, b);
    assert_ne!(a, c);
    assert_eq!(a.len(), 10);
    assert!(a.windows(2).all(|w| w[0] < w[1]));
    assert!(a.iter().all(|x| v.contains(x)));
    assert_eq!(draw(v.clone(), 100, 7).len(), 40);
}
