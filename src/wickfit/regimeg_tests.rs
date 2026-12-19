//! Tests of the gate-instant records of the trend filter v7 (`regimeg.rs`, spec § 3a; owner: «Минутная свеча запаздывает? У тебя ж тики есть»): the g-anchored bars on a hand-counted tape, causality (a record
//! never changes when the prints at or after the instant change), equality with the bar-based features at a minute boundary, the unknown rule, the file round trip.

use super::regime::*;
use super::regimeg::*;
use super::regimek::{chunk_bars, KData, KMin};
use super::{DM, NPOS, T0_MS};

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

/// the NATR the research stores for a flat 0.01 TR (f32 widened)
fn n001() -> f64 {
    f64::from(0.01f32)
}

/// bars of `NPOS` minutes: c 100, h 100.5, l 99.5 (TR = 0.01 everywhere but the first bar)
fn flat() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    (vec![100.0; NPOS], vec![100.5; NPOS], vec![99.5; NPOS])
}

const G0: i64 = T0_MS + 1_000 * 60_000;

/// the hand-counted tape around `G0` (ms offsets from `G0 - 600_000`, so that `g = G0`): bar 0 = [G0-60 s, G0) holds 100, 105, 101 and a print AT `G0` that must not count; bar 1 holds 99.5; bar 2 is empty; bar 3 holds 98
fn hand_tape() -> (Vec<i64>, Vec<f64>) {
    let t = vec![
        G0 - 200_000,
        G0 - 110_000,
        G0 - 50_000,
        G0 - 40_000,
        G0 - 1,
        G0,
    ];
    let p = vec![98.0, 99.5, 100.0, 105.0, 101.0, 500.0];
    (t, p)
}

#[test]
fn price_part_on_a_hand_counted_tape() {
    // bar 0 = [G0 - 60 s, G0): 100 (G0-50 s), 105 (G0-40 s), 101 (G0-1 ms); the print at G0 is not read
    // bar 1 = [G0 - 120 s, G0 - 60 s): 99.5; bar 2 = [G0 - 180 s, G0 - 120 s): none; bar 3 = [G0 - 240 s, G0 - 180 s): 98
    let (t, p) = hand_tape();
    let (cl, tr) = price_part(&t, &p, G0);
    assert_eq!(cl[0], 101.0);
    assert_eq!(cl[1], 99.5);
    assert!(cl[2].is_nan());
    assert_eq!(cl[3], 98.0);
    assert!(cl[4].is_nan());
    // TR of bar 0: high 105, low 100, previous close 99.5: max(5, 5.5, 0.5) / 99.5
    assert!(near(tr[0], 5.5 / 99.5, 1e-14), "{}", tr[0]);
    // bar 1 has the empty bar 2 behind it, bar 2 is empty, bar 3 has no close behind it
    assert!(tr[1].is_nan() && tr[2].is_nan() && tr[3].is_nan());
    // the print at G0 is read from the next instant on: g = G0 + 1
    let (cl2, _) = price_part(&t, &p, G0 + 1);
    assert_eq!(cl2[0], 500.0);
}

#[test]
fn features_on_the_hand_counted_record_and_the_unknown_rule() {
    let (t, p) = hand_tape();
    let (cl, tr) = price_part(&t, &p, G0);
    let rec = GRec {
        t: G0,
        cl,
        tr,
        kc: [f64::NAN; 8],
        sd: [f64::NAN; 7],
        kn: [0; 7],
    };
    let (c, h, l) = flat();
    let core = Core::new(&c, &h, &l, &[]);
    // one bar: Y_1 = |ln(101 / 99.5)| / N, ER_1 = 1, S_1 = 1 (TR 0.0553 >= 5 x 0.01), Qt_1 = TR / N, R_1 signed
    let y1 = feat_g(&core, Feat::Y(1), &rec);
    assert!(near(y1, (101.0f64 / 99.5).ln() / n001(), 1e-12), "{y1}");
    assert!(near(feat_g(&core, Feat::Er(1), &rec), 1.0, 1e-12));
    assert_eq!(feat_g(&core, Feat::S(1), &rec), 1.0);
    assert!(near(
        feat_g(&core, Feat::Qt(1), &rec),
        (5.5 / 99.5) / n001(),
        1e-12
    ));
    assert!(feat_g(&core, Feat::R(1), &rec) > 0.0);
    // unknown, never a number: a window over the empty bar, a window of bars without a true range, every K feature of a record without Kalman numbers
    assert!(feat_g(&core, Feat::Y(2), &rec).is_nan());
    assert!(feat_g(&core, Feat::S(2), &rec).is_nan());
    assert!(feat_g(&core, Feat::Qt(2), &rec).is_nan());
    for f in [Feat::Yk(1), Feat::Rk(5), Feat::Dk(15), Feat::Dks(30)] {
        assert!(feat_g(&core, f, &rec).is_nan(), "{f:?}");
    }
    // a feature without a record
    assert!(feat_g(&core, Feat::Yh(1), &rec).is_nan());
    assert!(g_supported(Feat::Y(30)) && !g_supported(Feat::Y(31)) && !g_supported(Feat::Y(0)));
    assert!(g_supported(Feat::Yk(240)) && !g_supported(Feat::Yk(3)) && !g_supported(Feat::Yh(1)));
    assert!(g_supported(Feat::S(15)) && g_supported(Feat::Dks(1)) && !g_supported(Feat::X(2)));
}

#[test]
fn sx_reads_the_bars_1_to_w_never_the_newest_and_refuses_a_window_past_29() {
    let (c, h, l) = flat();
    let core = Core::new(&c, &h, &l, &[]);
    // N = 0.01, a spike is TR >= 0.05; the record holds the true ranges of the bars 0 .. 29
    let mut tr = [0.01f64; NB];
    let rec = |tr: [f64; NB]| GRec {
        t: G0,
        cl: [100.0; NB + 1],
        tr,
        kc: [f64::NAN; 8],
        sd: [f64::NAN; 7],
        kn: [0; 7],
    };
    // a spike only in the newest bar: S counts it, Sx never does
    tr[0] = 0.2;
    let r = rec(tr);
    assert_eq!(feat_g(&core, Feat::S(1), &r), 1.0);
    assert_eq!(feat_g(&core, Feat::S(15), &r), 1.0);
    for w in [1usize, 2, 15, 29] {
        assert_eq!(feat_g(&core, Feat::Sx(w), &r), 0.0, "Sx({w})");
    }
    // spikes in bar 3 and in bar 29 (the oldest the record holds): bar 3 is inside Sx(3) and not Sx(2); bar 29 only in Sx(29)
    tr[3] = 0.2;
    tr[29] = 0.2;
    let r = rec(tr);
    assert_eq!(feat_g(&core, Feat::Sx(2), &r), 0.0);
    assert_eq!(feat_g(&core, Feat::Sx(3), &r), 1.0);
    assert_eq!(feat_g(&core, Feat::Sx(28), &r), 1.0);
    assert_eq!(feat_g(&core, Feat::Sx(29), &r), 2.0);
    // `S` reads the newest bars `0 .. W`: bars 0 and 3 are both inside `S(4)`, only bar 0 inside `S(3)`
    assert_eq!(feat_g(&core, Feat::S(3), &r), 1.0);
    assert_eq!(feat_g(&core, Feat::S(4), &r), 2.0);
    // the threshold is >= 5 N (a TR of exactly 5 N counts: 0.05 is 5 x 0.01 up to the f32 NATR, so use clear values on both sides)
    tr[3] = 0.049;
    assert_eq!(feat_g(&core, Feat::Sx(3), &rec(tr)), 0.0);
    // an unknown true range inside the window makes the count unknown; outside it, not
    tr[3] = 0.01;
    tr[2] = f64::NAN;
    let r = rec(tr);
    assert!(feat_g(&core, Feat::Sx(2), &r).is_nan());
    assert!(feat_g(&core, Feat::Sx(1), &r).is_finite());
    // W = 0 and W > 29 are refused, not computed (the record keeps the TR of 30 bars)
    assert!(feat_g(&core, Feat::Sx(0), &r).is_nan());
    assert!(feat_g(&core, Feat::Sx(30), &r).is_nan());
    assert!(g_supported(Feat::Sx(1)) && g_supported(Feat::Sx(29)));
    assert!(!g_supported(Feat::Sx(0)) && !g_supported(Feat::Sx(30)));
    assert!(!Feat::Sx(5).is_kalman() && !Feat::Sx(5).has_threshold());
}

/// a deterministic tape from `start` (ms): a random walk with a print every `step_ms` and an occasional spike
fn tape(start: i64, n: usize, step_ms: i64) -> (Vec<i64>, Vec<f64>) {
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut price = 100.0f64;
    for k in 0..n {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let u = f64::from(u32::try_from(x >> 40).unwrap()) / f64::from(1u32 << 24) - 0.5;
        price += 0.02 * u + 0.0004;
        let spike = if k % 4_999 == 0 { 0.8 } else { 0.0 };
        t.push(start + i64::try_from(k).unwrap() * step_ms);
        p.push(price + spike);
    }
    (t, p)
}

fn bytes(r: &GRec) -> Vec<u8> {
    encode(std::slice::from_ref(r)).unwrap()
}

#[test]
fn a_record_never_changes_when_the_prints_after_g_change() {
    // 12 hours of prints every 200 ms from the grid origin; instants inside and between seconds
    let secs = 12 * 3600;
    let (t, p) = tape(0, secs * 5, 200);
    let instants = [20_000_000i64, 30_000_777, 30_000_000 + 59_999, 41_000_123];
    let ns = secs;
    let full = chunk_recs_from_prints(&t, &p, 0, ns, &instants);
    assert_eq!(full.len(), 4);
    for r in &full {
        // the numbers are real: the closes of the 31 bars, the true ranges, the centres and the windows up to 240 minutes
        assert!(r.cl.iter().all(|x| x.is_finite()), "{:?}", r.cl);
        assert!(r.tr.iter().all(|x| x.is_finite() && *x >= 0.0));
        assert!(r.kc.iter().all(|x| x.is_finite()), "{:?}", r.kc);
        assert!(r.kn.iter().zip(KWS).all(|(n, w)| *n == 60 * w as u32));
        assert!(r.sd.iter().any(|x| x.abs() > 0.0));
    }
    for (k, &g) in instants.iter().enumerate() {
        // (a) every print at or after g is replaced by a wild one
        let mut p2 = p.clone();
        for (x, &tt) in p2.iter_mut().zip(&t) {
            if tt >= g {
                *x *= 3.0;
            }
        }
        let wild = chunk_recs_from_prints(&t, &p2, 0, ns, &instants);
        assert_eq!(bytes(&wild[k]), bytes(&full[k]), "wild prints after g={g}");
        // (b) the tape ends at g (no print at or after it); the grid ends with it
        let keep = t.partition_point(|&x| x < g);
        let ns_cut = usize::try_from(g / 1000).unwrap() + 1;
        let cut = chunk_recs_from_prints(&t[..keep], &p[..keep], 0, ns_cut, &[g]);
        assert_eq!(bytes(&cut[0]), bytes(&full[k]), "tape cut at g={g}");
        // (c) a print AT g does count for the next instant only
        let mut t3 = t.clone();
        let mut p3 = p.clone();
        let at = t3.partition_point(|&x| x <= g);
        t3.insert(at, g);
        p3.insert(at, 777.0);
        let with = chunk_recs_from_prints(&t3, &p3, 0, ns, &[g, g + 1]);
        assert_eq!(bytes(&with[0]), bytes(&full[k]), "a print at g={g}");
        assert_eq!(with[1].cl[0], 777.0);
    }
}

#[test]
fn at_a_minute_boundary_the_record_features_equal_the_bar_features() {
    // the grid starts at a minute boundary m0 minutes after T0_MS; 12 hours of prints every 4 s
    let m0: usize = 100 * 1440;
    let w0 = T0_MS + i64::try_from(m0).unwrap() * 60_000;
    let nmin = 12 * 60;
    let (t, p) = tape(w0, nmin * 15, 4_000);
    let ns = nmin * 60;
    // the minute bars of the same prints (close = last print, high, low); every minute holds prints
    let mut c = vec![f64::NAN; NPOS];
    let mut h = vec![f64::NAN; NPOS];
    let mut l = vec![f64::NAN; NPOS];
    for j in 0..nmin {
        let a = w0 + i64::try_from(j).unwrap() * 60_000;
        let (i0, i1) = (
            t.partition_point(|&x| x < a),
            t.partition_point(|&x| x < a + 60_000),
        );
        let s = &p[i0..i1];
        assert!(!s.is_empty());
        let pos = DM + m0 + j;
        c[pos] = *s.last().unwrap();
        h[pos] = s.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        l[pos] = s.iter().copied().fold(f64::INFINITY, f64::min);
    }
    // the Kalman store of the same prints
    let bars = chunk_bars(&t, &p, w0, ns, w0, nmin);
    let kd = KData {
        p_lo: DM + m0,
        bars,
    };
    let core = Core::new(&c, &h, &l, &[]).with_kmin(KMin::new(&kd));
    // an instant at a minute boundary, 700 minutes in (the NATR of the longest Kalman window needs 180 completed bars before its start, 240 minutes back)
    let j = 700usize;
    let g = w0 + i64::try_from(j).unwrap() * 60_000;
    let i = DM + m0 + j;
    let recs = chunk_recs_from_prints(&t, &p, w0, ns, &[g]);
    let rec = &recs[0];
    let mut checked = 0;
    for w in [1usize, 5, 15, 30] {
        for f in [
            Feat::Y(w),
            Feat::Er(w),
            Feat::R(w),
            Feat::V(w),
            Feat::S(w),
            Feat::Qt(w),
        ] {
            let (a, b) = (feat_g(&core, f, rec), core.feat_at(f, i));
            assert!(a.is_finite() && b.is_finite(), "{f:?}: {a} {b}");
            assert!(
                near(a, b, 1e-11) || (a == 0.0 && b == 0.0),
                "{f:?}: {a} {b}"
            );
            checked += 1;
        }
    }
    for w in KWS {
        for f in [Feat::Yk(w), Feat::Rk(w), Feat::Dk(w), Feat::Dks(w)] {
            let (a, b) = (feat_g(&core, f, rec), core.feat_at(f, i));
            assert!(a.is_finite() && b.is_finite(), "{f:?}: {a} {b}");
            assert!(near(a, b, 1e-9) || (a - b).abs() < 1e-12, "{f:?}: {a} {b}");
            checked += 1;
        }
    }
    assert_eq!(checked, 24 + 28);
    // `Sx` (bars 1 ..= W) equals the bar-based `S_W` of the minute before, at three boundaries; the tape has one spike minute at 333 and one at 666 (a print 0.8 % above the walk)
    let mut nonzero = 0;
    for j2 in [335usize, 668, 700] {
        let g2 = w0 + i64::try_from(j2).unwrap() * 60_000;
        let i2 = DM + m0 + j2;
        let r2 = &chunk_recs_from_prints(&t, &p, w0, ns, &[g2])[0];
        for w in [1usize, 5, 15, 29] {
            let (a, b) = (
                feat_g(&core, Feat::Sx(w), r2),
                core.feat_at(Feat::Sx(w), i2),
            );
            let prev = core.feat_at(Feat::S(w), i2 - 1);
            assert!(a.is_finite() && b.is_finite(), "Sx({w}) at {j2}: {a} {b}");
            assert!(a == b && b == prev, "Sx({w}) at {j2}: {a} {b} {prev}");
            nonzero += usize::from(a > 0.0);
        }
    }
    assert_eq!(
        nonzero, 8,
        "the spike minute 333 is bar 1 at 335, the spike minute 666 is bar 1 at 668"
    );
    // the newest minute is excluded: at 334 the spike minute 333 is bar 0, so `S_1` = 1 and `Sx_1` = 0; at 335 it is bar 1, so `S_1` = 0 and `Sx_1` = 1
    let g334 = w0 + 334 * 60_000;
    let r334 = &chunk_recs_from_prints(&t, &p, w0, ns, &[g334])[0];
    assert_eq!(feat_g(&core, Feat::S(1), r334), 1.0);
    assert_eq!(feat_g(&core, Feat::Sx(1), r334), 0.0);
    let r335 = &chunk_recs_from_prints(&t, &p, w0, ns, &[g334 + 60_000])[0];
    assert_eq!(feat_g(&core, Feat::S(1), r335), 0.0);
    assert_eq!(feat_g(&core, Feat::Sx(1), r335), 1.0);
    // inside a minute the record differs from the bar-based value of the same minute (the bar is stale), and it equals the bar-based value of the NEXT boundary only at that boundary
    let g_mid = g + 30_000;
    let mid = &chunk_recs_from_prints(&t, &p, w0, ns, &[g_mid])[0];
    let stale = core.feat_at(Feat::Y(1), i);
    let live = feat_g(&core, Feat::Y(1), mid);
    assert!(live.is_finite() && stale.is_finite() && (live - stale).abs() > 1e-9);
}

#[test]
fn the_g42_file_round_trips_and_refuses_a_foreign_one() {
    let (t, p) = tape(0, 6 * 3600 * 5, 200);
    let recs = chunk_recs_from_prints(&t, &p, 0, 6 * 3600, &[18_000_000, 17_000_000, 18_000_000]);
    let b = encode(&recs).unwrap();
    assert_eq!(b.len(), 8 + recs.len() * (8 + 8 * (31 + 30 + 8 + 7) + 28));
    let back = decode(&b).unwrap();
    assert_eq!(back.len(), 3);
    assert_eq!(bytes(&back[1]), bytes(&recs[1]));
    let st = GStore::new(back);
    // sorted and distinct: two instants
    assert_eq!(st.len(), 2);
    assert!(st.get(18_000_000).is_some() && st.get(17_000_000).is_some());
    assert!(st.get(18_000_001).is_none());
    assert!(decode(b"K42B\0\0\0\0").is_err());
    assert!(decode(&b[..b.len() - 3]).is_err());
}
