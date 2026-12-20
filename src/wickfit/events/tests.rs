//! Tests of the events port: the numpy / pandas numerics against values taken from numpy 2.2 / pandas 2.2.3 (the bit patterns below), the rows of a synthetic tape worked out by hand, the burst ids, the rank.

use super::bars::{candidate, ranks_of};
use super::bursts::{bursts_of, classify, ACOLS};
use super::np::{ewm_mean, np_median, np_nanmedian, np_quantile, np_sum, EWM_ALPHA_BITS};
use super::tape::{event_row, Row, Tape, COLS};
use super::{Cand, Window};
use crate::wickfit::bars::Minutes;

/// The test series: the LCG of the Python generator that made the references.
fn lcg(n: usize, seed: u64, f: impl Fn(usize, f64) -> f64) -> Vec<f64> {
    let mut s = seed;
    (0..n)
        .map(|i| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f(i, (s >> 33) as f64 / 2_147_483_648.0)
        })
        .collect()
}

fn spread(i: usize, x: f64) -> f64 {
    x * 1e-3 + if i.is_multiple_of(5) { 1e9 } else { 0.0 }
}

#[test]
fn np_sum_equals_numpy_pairwise() {
    let cases: [(usize, u64); 19] = [
        (0, 0x0000_0000_0000_0000),
        (1, 0x41cd_cd65_0000_0397),
        (7, 0x41dd_cd65_0000_3de0),
        (8, 0x41dd_cd65_0000_444a),
        (9, 0x41dd_cd65_0000_51a5),
        (15, 0x41e6_5a0b_c000_4688),
        (16, 0x41ed_cd65_0000_4942),
        (17, 0x41ed_cd65_0000_4eac),
        (127, 0x4218_36e2_1000_416e),
        (128, 0x4218_36e2_1000_4192),
        (129, 0x4218_36e2_1000_4266),
        (200, 0x4222_a05f_2000_32a8),
        (1000, 0x4247_4876_e800_4164),
        (4097, 0x4267_dd79_e100_421a),
        (8192, 0x4277_d9c0_3460_41b8),
        (8193, 0x4277_d9c0_3460_41bb),
        (16384, 0x4287_d7e3_5e10_41b2),
        (20001, 0x428d_1c71_7850_5065),
        (40000, 0x429d_1a94_a200_502c),
    ];
    let mut naive_differs = 0;
    for (n, want) in cases {
        let a = lcg(n, 12345, spread);
        assert_eq!(np_sum(&a).to_bits(), want, "n = {n}");
        let mut naive = 0.0;
        for v in &a {
            naive += v;
        }
        if naive.to_bits() != want {
            naive_differs += 1;
        }
    }
    assert!(naive_differs >= 4, "the test must tell pairwise from naive");
}

#[test]
fn np_sum_of_a_slice_is_chunked_like_numpy() {
    let a = lcg(30000, 12345, spread);
    assert_eq!(np_sum(&a[3..20003]).to_bits(), 0x428d_1a94_a200_5064);
    // a naive left-to-right sum differs from numpy's chunked pairwise sum
    let naive: f64 = a[3..20003].iter().sum();
    assert_ne!(naive.to_bits(), 0x428d_1a94_a200_5064);
}

#[test]
fn median_and_quantile_equal_numpy() {
    let cases: [(usize, u64, u64, u64); 6] = [
        (
            1,
            0x41cd_cd65_0000_04b5,
            0x41cd_cd65_0000_04b5,
            0x41cd_cd65_0000_04b5,
        ),
        (
            2,
            0x41bd_cd65_0000_21ea,
            0x41ca_d274_8000_0728,
            0x4197_d784_0000_d610,
        ),
        (
            5,
            0x3f38_338a_60c4_9ba6,
            0x41c1_e1a3_0000_0e82,
            0x3f15_c4e4_e76c_8b44,
        ),
        (
            30,
            0x3f47_ef37_a168_72b0,
            0x41cd_cd65_0000_0943,
            0x3f21_7415_03e4_25b0,
        ),
        (
            240,
            0x3f44_3be3_a978_d4fe,
            0x41cd_cd65_0000_0dcf,
            0x3f23_17c9_fd70_a3d7,
        ),
        (
            241,
            0x3f44_5edb_d893_74bd,
            0x41cd_cd65_0000_0e27,
            0x3f23_19cb_2d0e_5604,
        ),
    ];
    for (n, med, q90, q10) in cases {
        let a = lcg(n, 777, spread);
        assert_eq!(np_median(&a).to_bits(), med, "median n = {n}");
        assert_eq!(np_quantile(&a, 0.9).to_bits(), q90, "q90 n = {n}");
        assert_eq!(np_quantile(&a, 0.1).to_bits(), q10, "q10 n = {n}");
    }
    let mut a = lcg(40, 5, spread);
    a[3] = f64::NAN;
    a[10] = f64::NAN;
    assert_eq!(np_nanmedian(&a).to_bits(), 0x3f3f_ebd4_9687_2b02);
    assert!(np_median(&a).is_nan());
    assert!(np_median(&[]).is_nan());
}

#[test]
fn ewm_equals_pandas() {
    const NAN: u64 = u64::MAX;
    let first: [u64; 24] = [
        NAN,
        NAN,
        0x4059_376a_d048_0000,
        0x4059_3760_2a68_c695,
        0x4059_3745_45c2_0ad1,
        0x4059_373a_ca3f_f5c4,
        0x4059_371d_7114_a2b6,
        0x4059_371d_7114_a2b6,
        0x4059_371d_7114_a2b6,
        0x4059_3700_2940_1cd6,
        0x4059_36e2_f2b8_25b0,
        0x4059_36cc_03ae_4876,
        0x4059_36ca_9174_4ddd,
        0x4059_36ca_686c_b996,
        0x4059_36c2_1e78_5435,
        0x4059_36c2_8fe5_ca42,
        0x4059_36bd_ee16_0f73,
        0x4059_36a2_2ca8_2a46,
        0x4059_369f_42a8_2cf6,
        0x4059_36a0_e17f_d444,
        0x4059_369c_8344_bd9f,
        0x4059_3691_b1a3_03a1,
        0x4059_3677_0dc1_6baf,
        0x4059_367c_141e_6935,
    ];
    let mut a = lcg(24, 99, |_, x| 100.0 + x);
    for k in [0, 1, 7, 8] {
        a[k] = f64::NAN;
    }
    a[9] = a[6];
    a[10] = a[9];
    for (k, (got, want)) in ewm_mean(&a).iter().zip(first).enumerate() {
        if want == NAN {
            assert!(got.is_nan(), "k = {k}");
        } else {
            assert_eq!(got.to_bits(), want, "first series, k = {k}");
        }
    }
    let second: [u64; 24] = [
        0x4059_0eed_ba40_8000,
        0x4059_0ef6_7c0f_5a1e,
        0x4059_0f0e_629b_b4cd,
        0x4059_0f1b_9529_fb0f,
        0x4059_0f18_7ada_3ba0,
        0x4059_0f25_bba0_f24e,
        0x4059_0f20_10b8_8832,
        0x4059_0f2d_753f_04a5,
        0x4059_0f43_7684_e026,
        0x4059_0f5b_c164_acdd,
        0x4059_0f73_fdea_58b8,
        0x4059_0f74_5b01_621e,
        0x4059_0f8a_2724_ae6f,
        0x4059_0fa1_2ebe_e31f,
        0x4059_0fb0_07b8_e5b9,
        0x4059_0fc7_8e69_7af0,
        0x4059_0fd9_f439_a9de,
        0x4059_0fd5_2cd0_879d,
        0x4059_0fe9_2f42_3045,
        0x4059_1001_ad00_65b2,
        0x4059_1014_2028_c5b0,
        0x4059_1020_126f_667e,
        0x4059_101c_2503_046d,
        0x4059_1037_d46a_0522,
    ];
    let mut b = lcg(24, 99, |_, x| 100.0 + x);
    b[10] = b[9];
    for (k, (got, want)) in ewm_mean(&b).iter().zip(second).enumerate() {
        assert_eq!(got.to_bits(), want, "second series, k = {k}");
    }
}

#[test]
fn ewm_constant_series_is_exact() {
    let e = ewm_mean(&[100.0; 50]);
    assert!(e.iter().all(|&x| x.to_bits() == 100f64.to_bits()));
}

#[test]
fn ewm_constants_equal_the_formula() {
    let decay = 1.0 - (0.5f64.ln() / 300.0).exp();
    let com = 1.0 / decay - 1.0;
    let alpha = 1.0 / (1.0 + com);
    assert_eq!(alpha.to_bits(), EWM_ALPHA_BITS);
}

#[test]
fn window_matches_the_stored_run() {
    let w = Window::parse("2025-12-12", "2026-11-13").unwrap();
    assert_eq!((w.day0, w.day1), (20_434, 20_770));
    assert_eq!(w.nmin(), 337 * 1440);
    let c = Window::parse("2025-12-12", "2026-12-13").unwrap();
    assert_eq!(c.day1, 20_800);
    assert!(Window::parse("2026-01-02", "2026-01-01").is_err());
}

#[test]
fn column_lists_are_consistent() {
    assert_eq!(COLS.len(), 53);
    assert_eq!(Row::nan().cells().len(), COLS.len());
    assert_eq!(COLS.first(), Some(&"coin"));
    assert_eq!(COLS.get(52), Some(&"n_min_prints"));
    let mut u: Vec<&str> = COLS.to_vec();
    u.sort_unstable();
    u.dedup();
    assert_eq!(u.len(), COLS.len());
    assert_eq!(ACOLS.len(), 21);
}

fn cand(i: i64, side: i8, px: f64, lo: f64, hi: f64) -> Cand {
    Cand {
        coin: 3,
        side,
        i,
        depth: 0.03,
        z: 7.0,
        share: 0.9,
        wb: 15.0,
        natr: 0.001,
        q: 5.0,
        q60: 6.0,
        ret: 0.002,
        pc: 100.0,
        px,
        lo,
        hi,
        op: 100.0,
        rank: 0.95,
    }
}

/// A flat tape at 100.0 every 100 ms (1000 $ a print, all taker buys) with one print at 97.0 at `Tm + 30 s`.
fn flat_tape_with_spike(tm: i64) -> Tape {
    let (mut t, mut p, mut nv, mut tb) = (vec![], vec![], vec![], vec![]);
    let mut x = tm - 700_000;
    while x <= tm + 700_000 {
        t.push(x);
        p.push(if x == tm + 30_000 { 97.0 } else { 100.0 });
        nv.push(1000.0);
        tb.push(true);
        x += 100;
    }
    Tape { t, p, nv, tb }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs().max(1.0)
}

#[test]
fn event_row_of_a_spike_back_in_one_print() {
    let day = 20_500;
    let minute = day * 1440 + 700;
    let tm = minute * 60_000;
    let tp = flat_tape_with_spike(tm);
    let ev = cand(minute, 1, 99.0, 97.0, 100.3);
    let r = event_row(&ev, &tp, day * 86_400_000);
    let tx = (tm + 30_000) as f64;
    assert_eq!((r.tx_ms, r.px, r.recon), (tx, 97.0, 1.0));
    assert_eq!((r.early, r.trunc), (0.0, 0.0));
    assert_eq!((r.centre, r.dev), (100.0, 0.02));
    assert!(close(r.depth_c, 0.03) && close(r.kdev, 150.0));
    assert!(close(r.close_frac, 2.0 / 3.0));
    assert_eq!(
        (r.half_s, r.cen_s, r.fall_s, r.width_s),
        (0.1, 0.1, 0.1, 0.2)
    );
    assert_eq!(
        (r.big_n_wick, r.n_wick, r.maxfrac, r.deeper),
        (2000.0, 2.0, 1.0, 0.0)
    );
    assert_eq!((r.settle10, r.settle60), (1.0, 1.0));
    assert_eq!((r.n_m1, r.big_n_m1, r.big_n_m05), (10.0, 10_000.0, 5000.0));
    assert_eq!(
        (r.big_n_p05, r.big_n_p1, r.big_n_p2, r.big_n_p5),
        (5000.0, 5000.0, 10_000.0, 30_000.0)
    );
    assert_eq!(
        (r.n_p1, r.n_p3, r.with_p1, r.against_m1),
        (10.0, 10.0, 1.0, 0.0)
    );
    assert_eq!((r.repeat, r.peak_off), (1.0, 1.5));
    assert!(close(r.decay, 5000.0 / 6000.0));
    assert_eq!((r.h_n1, r.h_big_n1, r.h_with), (10.0, 10_000.0, 1.0));
    assert!(close(r.h_vs_peak, 10_000.0 / 12_000.0));
    assert_eq!((r.c_n1, r.c_big_n1), (10.0, 10_000.0));
    assert_eq!((r.coin, r.side, r.minute), (3.0, 1.0, minute as f64));
    assert_eq!((r.z, r.rank, r.depth_bar), (7.0, 0.95, 0.03));
}

#[test]
fn event_row_without_prints_in_the_minute_keeps_the_candle_columns() {
    let day = 20_500;
    let minute = day * 1440 + 700;
    let mut tp = flat_tape_with_spike(minute * 60_000);
    let keep: Vec<bool> =
        tp.t.iter()
            .map(|&x| x < minute * 60_000 || x >= (minute + 1) * 60_000)
            .collect();
    let pick = |v: &Vec<f64>| -> Vec<f64> {
        v.iter()
            .zip(&keep)
            .filter(|(_, &k)| k)
            .map(|(&x, _)| x)
            .collect()
    };
    tp.p = pick(&tp.p);
    tp.nv = pick(&tp.nv);
    tp.tb = tp
        .tb
        .iter()
        .zip(&keep)
        .filter(|(_, &k)| k)
        .map(|(&x, _)| x)
        .collect();
    tp.t =
        tp.t.iter()
            .zip(&keep)
            .filter(|(_, &k)| k)
            .map(|(&x, _)| x)
            .collect();
    let r = event_row(&cand(minute, 1, 99.0, 97.0, 100.3), &tp, day * 86_400_000);
    assert_eq!(r.n_min_prints, 0.0);
    assert!(r.tx_ms.is_nan() && r.centre.is_nan());
    assert_eq!((r.depth_bar, r.minute), (0.03, minute as f64));
}

#[test]
fn candidate_of_a_long_lower_wick() {
    let n = 1500;
    let mut m = Minutes {
        o: vec![100.0; n],
        h: vec![100.0; n],
        l: vec![100.0; n],
        c: vec![100.0; n],
        q: vec![10.0; n],
    };
    let k = 1450;
    (m.o[k], m.c[k], m.h[k], m.l[k]) = (100.0, 100.2, 100.3, 97.0);
    let natr = crate::wickfit::bars::natr_full(&m.h, &m.l, &m.c);
    let qcs = crate::wickfit::bars::prefix_sums(&m.q);
    let c = candidate(&m, &natr, &qcs, k, 1, 1000).unwrap();
    assert_eq!(c.i, 1000 + k as i64);
    assert!(close(c.depth, 0.03) && close(c.share, 3.0 / 3.3) && close(c.wb, 15.0));
    assert_eq!(
        (c.lo, c.hi, c.op, c.px, c.pc),
        (97.0, 100.3, 100.0, 100.2, 100.0)
    );
    assert_eq!(c.q60, 600.0);
    assert!(candidate(&m, &natr, &qcs, k, -1, 1000).is_none());
    assert!(candidate(&m, &natr, &qcs, 1449, 1, 1000).is_none());
}

#[test]
fn rank_is_the_share_of_coins_below() {
    let nat: Vec<Vec<f32>> = vec![
        vec![f32::NAN, 0.1, 0.2],
        vec![f32::NAN, 0.3, 0.2],
        vec![f32::NAN, 0.2, f32::NAN],
    ];
    let day0 = 10;
    let at = |coin: usize, mi: i64| {
        let mut c = cand(day0 * 1440 + mi, 1, 1.0, 1.0, 1.0);
        c.coin = coin;
        c
    };
    let cands = vec![at(0, 1), at(1, 1), at(2, 1), at(0, 2), at(1, 2)];
    let r = ranks_of(&cands, &nat, day0, 0, cands.len());
    assert_eq!(r, vec![0.0, 2.0 / 3.0, 1.0 / 3.0, 0.0, 0.0]);
}

#[test]
fn burst_ids_use_every_event_and_the_burst_keeps_the_extreme() {
    let head: Vec<String> = ["coin", "side", "minute", "tx_ms", "px"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let nan = f64::NAN;
    let rows = vec![
        vec![1.0, 1.0, 100.0, 6_000_000.0, 50.0],
        vec![1.0, 1.0, 108.0, nan, nan],
        vec![1.0, 1.0, 115.0, 6_900_000.0, 49.0],
        vec![1.0, 1.0, 140.0, 8_400_000.0, 51.0],
        vec![0.0, -1.0, 50.0, 3_000_000.0, 10.0],
        vec![0.0, -1.0, 52.0, 3_120_000.0, 12.0],
        vec![0.0, -1.0, 53.0, 3_180_000.0, 11.0],
    ];
    let ev_syms = vec!["BBB".to_string(), "AAA".to_string()];
    let (syms, jobs) = bursts_of(&head, &rows, &ev_syms).unwrap();
    assert_eq!(syms, vec!["AAA".to_string(), "BBB".to_string()]);
    assert_eq!(jobs.len(), 2);
    let (a, ab) = &jobs[0];
    assert_eq!(a, "AAA");
    assert_eq!(ab.len(), 2);
    assert_eq!(
        (
            ab[0].n,
            ab[0].t_first,
            ab[0].t_last,
            ab[0].t_ext,
            ab[0].p_ext
        ),
        (2, 6_000_000.0, 6_900_000.0, 6_900_000.0, 49.0)
    );
    assert_eq!(
        (ab[1].n, ab[1].t_ext, ab[1].p_ext, ab[1].coin, ab[1].side),
        (1, 8_400_000.0, 51.0, 0, 1)
    );
    let (b, bb) = &jobs[1];
    assert_eq!(b, "BBB");
    assert_eq!(
        (
            bb.len(),
            bb[0].n,
            bb[0].t_ext,
            bb[0].p_ext,
            bb[0].coin,
            bb[0].side
        ),
        (1, 3, 3_120_000.0, 12.0, 1, -1)
    );
}

/// 700 s of prints every 100 ms: `before` up to the extreme (index 6000 = +0 s), `after` from the next print on.
fn series(before: f64, after: impl Fn(i64) -> f64) -> (Vec<i64>, Vec<f64>, usize) {
    let t0 = 1_000_000i64;
    let t: Vec<i64> = (0..13_000).map(|k| t0 + k * 100).collect();
    let ix = 6000usize;
    let p: Vec<f64> = (0..13_000usize)
        .map(|k| match k.cmp(&ix) {
            std::cmp::Ordering::Less => before,
            std::cmp::Ordering::Equal => 97.0,
            std::cmp::Ordering::Greater => after(i64::try_from(k - ix).unwrap() * 100),
        })
        .collect();
    (t, p, ix)
}

#[test]
fn classify_a_and_b() {
    let (t, p, ix) = series(100.0, |_| 100.0);
    let te = *t.get(ix).unwrap();
    let a = classify(&t, &p, ix, 1.0, 97.0, 3.0, te);
    assert_eq!(
        (a.cls, a.thalf, a.r1s, a.s60, a.s300, a.rng),
        (0.0, 0.1, 1.0, 1.0, 1.0, 0.0)
    );
    assert_eq!((a.p60, a.p300, a.p600), (100.0, 100.0, 100.0));
    let (t, p, ix) = series(100.0, |_| 97.0);
    let b = classify(&t, &p, ix, 1.0, 97.0, 3.0, te);
    assert_eq!(
        (b.cls, b.r1s, b.s60, b.s300, b.rng),
        (1.0, 0.0, 0.0, 0.0, 0.0)
    );
    assert!(b.thalf.is_nan());
    let (t, p, ix) = series(100.0, |dt| if dt < 30_000 { 97.0 } else { 100.0 });
    let c = classify(&t, &p, ix, 1.0, 97.0, 3.0, te);
    assert_eq!(c.cls, 2.0);
    assert_eq!(c.thalf, 30.0);
}
