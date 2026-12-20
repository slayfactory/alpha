//! Tests of the fit inputs. `ref_data.rs` holds the values of the REAL Python functions on seeded inputs (`tools/p42/tk1125/wickfit_ref.py ref-data`); the inputs are rebuilt here with the same LCG, in the same call order.
//! The equality on the stored runs (the P5c `natf` column, the stored watchlist table) is the CLI `alpha-wickfit` + `wickfit_ref.py` on srv, see the card.

use super::bars::{
    hour_series_look, natr_full, natr_full_look, natr_window, natr_window_look, prefix_sums,
    read_minutes, true_range,
};
use super::io::{compare, read_fills, recompute_natf, rewrite_natf};
use super::levers::*;
use super::natr::{natr_at, w0_of};
use super::ref_data as r;
use super::sweep::{rank_tables, sweep, Sweep};
use super::watch::{rank_table, HourSeries};
use super::*;
use crate::breakout::bars42::{encode_day, store_bytes};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as i64
    }
}

fn same(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
}

fn minutes(n: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut g = Lcg(11);
    let mut c_prev = 10_000_000_000i64;
    let (mut h, mut l, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..n {
        let oi = c_prev;
        let ci = oi + (g.next() % 2001 - 1000) * 100_000;
        let hi = oi.max(ci) + (g.next() % 500) * 100_000;
        let li = oi.min(ci) - (g.next() % 500) * 100_000;
        h.push(hi as f64 / 1e8);
        l.push(li as f64 / 1e8);
        c.push(ci as f64 / 1e8);
        c_prev = ci;
    }
    for i in 300..400 {
        h[i] = f64::NAN;
        l[i] = f64::NAN;
        c[i] = f64::NAN;
    }
    c[650] = 0.0;
    (h, l, c)
}

#[test]
fn day_constants() {
    assert_eq!(DAY1 - DAY0 + 1, 337);
    assert_eq!(NH, 337 * 24);
    assert_eq!(T0_MS, 1_765_497_600_000);
    assert_eq!(NPOS, NMIN + DM);
}

#[test]
fn natr_equals_the_python_bar_events() {
    let (h, l, c) = minutes(700);
    let nat = natr_full(&h, &l, &c);
    assert_eq!(nat.len(), 700);
    let idx: Vec<usize> = (0..700).step_by(3).collect();
    assert_eq!(idx.len(), r::NATR_EXP.len());
    let mut finite = 0;
    for (k, &i) in idx.iter().enumerate() {
        assert!(
            same(nat[i], r::NATR_EXP[k]),
            "natr[{i}]: {} vs the Python {}",
            nat[i],
            r::NATR_EXP[k]
        );
        assert!(
            same(f64::from(nat[i] as f32), r::NATR_F32_EXP[k]),
            "natr f32 [{i}]"
        );
        finite += usize::from(nat[i].is_finite());
    }
    assert!(
        finite > 40,
        "the case must hold finite values, has {finite}"
    );
    // the other windows of the sweep: the Python with `setups.LOOK` = 60 and 360
    for (look, exp) in [(60usize, r::NATR_60_EXP), (360, r::NATR_360_EXP)] {
        let nl = natr_full_look(&h, &l, &c, look);
        let mut fin = 0;
        for (k, &i) in idx.iter().enumerate() {
            assert!(
                same(nl[i], exp[k]),
                "look {look} natr[{i}]: {} vs {}",
                nl[i],
                exp[k]
            );
            fin += usize::from(nl[i].is_finite());
        }
        // 360 clean candles never fit between TR[0], the gap and the end of the 700 candles: the Python's answer there is all NaN, and the port must give the same
        // (the finite 360-window values are checked on the stored runs, see the card)
        if look == 60 {
            assert!(fin > 20, "look {look}: finite {fin}");
        } else {
            assert_eq!(fin, 0, "look {look}");
        }
    }
    // the clean-window rule: TR[0] has no previous close, so the first value is at candle 181; the gap 300 .. 400 (and the TR after it) spoils the windows of 301 .. 580;
    // the zero close of 650 makes TR[651] infinite and spoils the windows of 652 ..
    assert!(nat[180].is_nan() && nat[181].is_finite() && nat[300].is_finite());
    assert!(nat[301..=580].iter().all(|x| x.is_nan()));
    assert!(nat[581].is_finite() && nat[651].is_finite());
    assert!(nat[652..].iter().all(|x| x.is_nan()));
}

#[test]
fn natr_is_the_mean_true_range_of_the_180_candles_before() {
    let (h, l, c) = minutes(700);
    let tr = true_range(&h, &l, &c);
    let nat = natr_full(&h, &l, &c);
    for m in [181usize, 250, 300, 590, 620, 651] {
        let direct: f64 = tr[m - LOOK..m].iter().sum::<f64>() / LOOK as f64;
        assert!(
            (nat[m] - direct).abs() <= 1e-12 * direct.abs().max(1e-12),
            "m {m}: {} vs {}",
            nat[m],
            direct
        );
    }
    // a candle never reads itself: the TR of candle m is not in natr[m]
    let mut h2 = h.clone();
    h2[620] += 1.0;
    let nat2 = natr_full(&h2, &l, &c);
    assert!(nat[620].is_finite() && same(nat[620], nat2[620]));
    assert!(nat[621].is_finite() && !same(nat[621], nat2[621]));
}

#[test]
fn nan_to_num_and_np_max_follow_numpy() {
    use super::bars::{nan_to_num, np_max};
    assert_eq!(nan_to_num(f64::NAN), 0.0);
    assert_eq!(nan_to_num(f64::INFINITY), f64::MAX);
    assert_eq!(nan_to_num(f64::NEG_INFINITY), f64::MIN);
    assert!(np_max(f64::NAN, 1.0).is_nan() && np_max(1.0, f64::NAN).is_nan());
    assert_eq!(np_max(2.0, 1.0), 2.0);
    assert_eq!(np_max(1.0, 2.0), 2.0);
    let cs = prefix_sums(&[1.0, f64::NAN, 2.0]);
    assert_eq!(cs, vec![0.0, 1.0, 1.0, 3.0]);
}

#[test]
fn natr_at_picks_the_minute_before_the_decision() {
    let nat: Vec<f32> = (0..2000).map(|i| i as f32 * 0.5).collect();
    // second 60 of a grid that starts T0 + 1 000 000 ms: usd = T0 + 1 060 000, minute 17
    assert_eq!(natr_at(&nat, T0_MS + 1_000_000, 60), 8.5);
    // the last second of a minute and the first of the next
    assert_eq!(natr_at(&nat, T0_MS, 59), 0.0);
    assert_eq!(natr_at(&nat, T0_MS, 60), 0.5);
    assert!(natr_at(&nat, T0_MS - 61_000, 0).is_nan());
    assert!(natr_at(&nat, T0_MS, 2000 * 60).is_nan());
    assert!(natr_at(&[], T0_MS, 5).is_nan());
}

#[test]
fn w0_of_matches_the_python_rule() {
    assert_eq!(w0_of(1_792_130_400_000.0, 0), 1_792_123_200_000);
    assert_eq!(w0_of(1_792_130_400_000.0, 250), 1_792_123_200_250);
    assert_eq!(w0_of(1_792_130_400_500.0, 0), 1_792_123_200_000);
}

fn tape() -> (Vec<i64>, Vec<i64>, i64) {
    let w0 = 1_790_000_000_000i64;
    let mut g = Lcg(23);
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let mut tt = w0 + 1234;
    let mut pp = 1_000_000_000i64;
    for i in 0..500 {
        let mut inc = g.next() % 700 + 1;
        if i % 37 == 36 {
            inc += 3000;
        }
        tt += inc;
        pp += (g.next() % 7 - 3) * 1000;
        t.push(tt);
        p.push(pp);
    }
    (t, p, w0)
}

#[test]
fn second_arrays_equal_the_python() {
    let (t, p, w0) = tape();
    let ns = ((t[t.len() - 1] - w0) / 1000 + 2) as usize;
    let (send, smin, smax) = second_arrays(&t, &p, w0, 4, ns);
    assert_eq!(send, r::SEC_SEND);
    assert_eq!(smin.len(), r::SEC_MIN.len());
    let mut empty = 0;
    for s in 0..ns {
        assert!(same(px(smin[s]), r::SEC_MIN[s]), "smin[{s}]");
        assert!(same(px(smax[s]), r::SEC_MAX[s]), "smax[{s}]");
        empty += usize::from(smin[s] == NO_MIN);
    }
    assert!(empty > 0, "the case must hold an empty second");
}

#[test]
fn return_flags_equal_the_python() {
    let (tk, tx, half) = gate_inputs();
    let (retk, flag) = return_flags(&tk, &tx, &half);
    for (a, b) in retk.iter().zip(r::RETK_EXP) {
        assert!(same(*a, *b), "retk {a} vs {b}");
    }
    let s: String = flag.iter().map(|&f| if f { '1' } else { '0' }).collect();
    assert_eq!(s, r::RETFLAG_EXP);
}

fn gate_inputs() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut g = Lcg(31);
    let mut tk: Vec<f64> = (0..12)
        .map(|_| (T0_MS + 3_600_000 + g.next() % (30 * 3_600_000)) as f64)
        .collect();
    tk.sort_by(f64::total_cmp);
    let tx: Vec<f64> = tk.iter().map(|x| x - 5000.0).collect();
    let half: Vec<f64> = (0..12)
        .map(|_| {
            if g.next() % 5 != 0 {
                (g.next() % 40) as f64
            } else {
                f64::NAN
            }
        })
        .collect();
    (tk, tx, half)
}

#[test]
fn gate_masks_equal_the_python_for_every_selector() {
    let (tk, tx, half) = gate_inputs();
    let (retk, flag) = return_flags(&tk, &tx, &half);
    let mut g = Lcg(37);
    let rank_c: Vec<i16> = (0..NH).map(|_| (g.next() % 45) as i16).collect();
    let us: Vec<i64> = (0..400)
        .map(|i| T0_MS + 2 * 3_600_000 + i * 600_000)
        .collect();
    let exp: [(&str, &str); 10] = [
        (r::GATE_0_0, r::GATE_0_1),
        (r::GATE_1_0, r::GATE_1_1),
        (r::GATE_2_0, r::GATE_2_1),
        (r::GATE_3_0, r::GATE_3_1),
        (r::GATE_4_0, r::GATE_4_1),
        (r::GATE_5_0, r::GATE_5_1),
        (r::GATE_6_0, r::GATE_6_1),
        (r::GATE_7_0, r::GATE_7_1),
        (r::GATE_8_0, r::GATE_8_1),
        (r::GATE_9_0, r::GATE_9_1),
    ];
    let mut ones_total = 0;
    for (si, sel) in SELECTORS.iter().enumerate() {
        for (pa, want) in [(false, exp[si].0), (true, exp[si].1)] {
            let m = gate_masks(&us, &tk, &retk, &flag, &rank_c, sel, pa);
            let s: String = m.iter().map(|&x| if x == 1 { '1' } else { '0' }).collect();
            assert_eq!(s, want, "selector {si} ({}), predA {pa}", sel.name);
            ones_total += s.matches('1').count();
        }
    }
    assert!(
        ones_total > 200,
        "the cases must arm seconds, armed {ones_total}"
    );
    assert_eq!(MAIN_SEL, 1);
    assert_eq!(SELECTORS[MAIN_SEL].name, "top 20, armed 24 h");
}

fn pred_inputs() -> (Vec<f64>, Vec<f64>) {
    let mut g = Lcg(53);
    let cls: Vec<f64> = (0..14)
        .map(|_| {
            if g.next() % 6 != 0 {
                (g.next() % 3) as f64
            } else {
                f64::NAN
            }
        })
        .collect();
    let tl: Vec<f64> = (0..14)
        .map(|i| 1_000_000.0 * (i + 1) as f64 * 3.0)
        .collect();
    (cls, tl)
}

#[test]
fn predict_class_and_known_mask_equal_the_python() {
    let (cls, tl) = pred_inputs();
    let ds = [3e6, 12e6, 20e6, 30e6, 45e6, 60e6];
    let pred = [
        r::PRED_0,
        r::PRED_1,
        r::PRED_2,
        r::PRED_3,
        r::PRED_4,
        r::PRED_5,
    ];
    let known = [
        r::KNOWN_0,
        r::KNOWN_1,
        r::KNOWN_2,
        r::KNOWN_3,
        r::KNOWN_4,
        r::KNOWN_5,
    ];
    for k in 0..6 {
        let (p, cnt) = predict_class(&cls, &tl, ds[k]);
        assert!(same(p, pred[k][0]), "pred {k}: {p} vs {}", pred[k][0]);
        assert_eq!(&cnt[..], &pred[k][1..], "counts {k}");
        let s: String = known_mask(&tl, ds[k])
            .iter()
            .map(|&x| if x { '1' } else { '0' })
            .collect();
        assert_eq!(s, known[k], "known {k}");
    }
}

#[test]
fn predict_class_ties() {
    let tl = [0.0; 6];
    let d = 1e12;
    // [0,0,1,1,2]: counts 2 2 1, the last known is 2 (not tied) -> the lowest tied
    assert_eq!(
        predict_class(&[0.0, 0.0, 1.0, 1.0, 2.0], &tl[..5], d).0,
        0.0
    );
    // [1,0,0,1]: counts 2 2 0, the last is 1 (tied) -> 1
    assert_eq!(predict_class(&[1.0, 0.0, 0.0, 1.0], &tl[..4], d).0, 1.0);
    // fewer than 3 known -> NaN; a NaN class is not known
    assert!(predict_class(&[1.0, f64::NAN, 1.0], &tl[..3], d).0.is_nan());
    // not yet known at D: t_last + 20 min > D
    assert!(predict_class(&[1.0, 1.0, 1.0], &[0.0, 0.0, 1e12], 1e12)
        .0
        .is_nan());
}

#[test]
fn ladder_equals_the_python() {
    let mut g = Lcg(61);
    let dep: Vec<f64> = (0..23)
        .map(|_| {
            if g.next() % 9 != 0 {
                (g.next() % 1000) as f64 / 100.0 - 1.0
            } else {
                f64::NAN
            }
        })
        .collect();
    let lad = ladder_of(&dep).unwrap();
    for (a, b) in lad.iter().zip(r::LADDER_EXP) {
        assert!(same(*a, *b), "ladder {a} vs {b}");
    }
    for (a, b) in ladder_of(&[0.5, 2.0]).unwrap().iter().zip(r::LADDER_2_EXP) {
        assert!(same(*a, *b), "ladder2 {a} vs {b}");
    }
    for (a, b) in ladder_of(&[3.0, 1.0, 2.0])
        .unwrap()
        .iter()
        .zip(r::LADDER_3_EXP)
    {
        assert!(same(*a, *b), "ladder3 {a} vs {b}");
    }
    assert!(ladder_of(&[1.0]).is_none());
    assert!(ladder_of(&[f64::NAN, -1.0, 0.0, 2.0]).is_none());
}

#[test]
fn rank_table_equals_the_python() {
    let (nh, nc) = (24usize, 9usize);
    let mut g = Lcg(41);
    let mut series: Vec<HourSeries> = (0..nc)
        .map(|k| HourSeries {
            sym: format!("C{k}"),
            natr: vec![0.0; nh],
            q24: vec![0.0; nh],
        })
        .collect();
    for h in 0..nh {
        for k in 0..nc {
            let x = g.next();
            series[k].natr[h] = if x % 11 != 0 {
                ((x % 50) as f64 / 1000.0) as f32
            } else {
                f32::NAN
            };
            series[k].q24[h] = if g.next() % 7 != 0 {
                (g.next() % 3_000_000) as f64
            } else {
                0.0
            };
        }
    }
    let rank = rank_table(&series);
    let rows: Vec<String> = (0..nh)
        .map(|h| {
            (0..nc)
                .map(|k| format!("{:02}", rank[h * nc + k]))
                .collect::<String>()
        })
        .collect();
    assert_eq!(rows.join(","), r::RANK_EXP);
    assert!(
        rank.iter().any(|&x| x >= 2),
        "the case must rank several coins in an hour"
    );
}

/// A candle walk of one day for the store fixture: o, h, l, c, qv in the store's integers.
fn day_fixture(seed: u64, c0: i64) -> ([i64; 5 * DM], i64) {
    let mut g = Lcg(seed);
    let mut day = [0i64; 5 * DM];
    let mut c_prev = c0;
    let mut q = 0i64;
    for i in 0..DM {
        let o = c_prev;
        let c = o + (g.next() % 2001 - 1000) * 100_000;
        day[i] = o;
        day[DM + i] = o.max(c) + (g.next() % 500) * 100_000;
        day[2 * DM + i] = o.min(c) - (g.next() % 500) * 100_000;
        day[3 * DM + i] = c;
        q += g.next() % 1_000_000;
        day[4 * DM + i] = q;
        c_prev = c;
    }
    (day, c_prev)
}

fn write_store(dir: &std::path::Path, sym: &str, ndays: i64) -> Vec<[i64; 5 * DM]> {
    let mut days = Vec::new();
    let mut chunks = Vec::new();
    let mut c0 = 10_000_000_000i64;
    for k in 0..ndays {
        let (d, c1) = day_fixture(100 + k as u64, c0);
        c0 = c1;
        chunks.push(((DAY0 - 1 + k) as i32, encode_day(&d, 3).unwrap()));
        days.push(d);
    }
    std::fs::write(dir.join(format!("{sym}.m42")), store_bytes(&chunks, &[])).unwrap();
    days
}

#[test]
fn the_store_is_read_into_the_window_and_a_missing_day_is_nan() {
    let dir = tempfile::tempdir().unwrap();
    let days = write_store(dir.path(), "TESTUSDT", 4);
    let m = read_minutes(&dir.path().join("TESTUSDT.m42"))
        .unwrap()
        .unwrap();
    assert_eq!(m.c.len(), NPOS);
    // day DAY0 - 1 is the look-back day: positions 0 ..; day DAY0 + 2 ends at position 4 x 1440
    assert_eq!(m.o[0], days[0][0] as f64 / 1e8);
    assert_eq!(m.c[DM + 5], days[1][3 * DM + 5] as f64 / 1e8);
    assert_eq!(m.q[3 * DM + 7], days[3][4 * DM + 7] as f64 / 1e5);
    assert!(m.o[4 * DM].is_nan() && m.q[NPOS - 1].is_nan());
    assert!(read_minutes(&dir.path().join("NONE.m42"))
        .unwrap()
        .is_none());
    // the window series: 180 candles of look-back, then values; the days after the stored ones are NaN
    let nat = natr_window(&m);
    assert_eq!(nat.len(), NMIN);
    assert!(nat[0].is_finite() && nat[3 * DM - 1].is_finite());
    assert!(nat[3 * DM + 200].is_nan());
}

/// TK-1125: the 24-h series is the mean true range of the 1 440 candles before the minute; at 180 candles it is the stored series bit for bit.
#[test]
fn natr_window_look_is_the_stored_series_at_180_and_the_longer_mean_at_1440() {
    let dir = tempfile::tempdir().unwrap();
    write_store(dir.path(), "TESTUSDT", 4);
    let m = read_minutes(&dir.path().join("TESTUSDT.m42"))
        .unwrap()
        .unwrap();
    let stored = natr_window(&m);
    let same = natr_window_look(&m, 180);
    assert_eq!(stored.len(), same.len());
    assert!(stored
        .iter()
        .zip(&same)
        .all(|(a, b)| a.to_bits() == b.to_bits()));
    let n24 = natr_window_look(&m, 1440);
    assert_eq!(n24.len(), NMIN);
    let tr = true_range(&m.h, &m.l, &m.c);
    for k in [10usize, 700, DM + 3] {
        // window minute k is candle DM + k; its NATR is the mean TR of the candles [k, DM + k)
        let want: f64 = tr[k..DM + k].iter().sum::<f64>() / 1440.0;
        assert!(
            (f64::from(n24[k]) - want).abs() <= 1e-6 * want.abs() + 1e-9,
            "minute {k}: {} against {want}",
            n24[k]
        );
    }
    // the first candle has no previous close, so its TR is NaN and minute 0 has no 24-h NATR
    assert!(n24[0].is_nan());
}

#[test]
fn the_fills_file_gets_its_natr_column_from_the_store() {
    let dir = tempfile::tempdir().unwrap();
    write_store(dir.path(), "TESTUSDT", 4);
    let f = dir.path().join("fills.tsv");
    let head = "#meta phase=0 ms0=1 ms1=2 off=172800 lad=1.0,2.0 base=test rows=4\n";
    let cols = "coin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n";
    let d = (T0_MS + 1_000_000 + WARM) as f64;
    let row = |sym: &str, sec: i64, natf: &str| {
        format!("3\t{sym}\t{d:?}\t{:?}\t1.0\t0.0\t-1.0\t5.0\t1.0\t2.0\t2.0\t2.5\t0.1\t0.01\t{sec}.0\t{natf}\t3000.0\n", d + 1e6)
    };
    // second 60 -> minute 17; second 90 000 -> minute 1500 (day 1); second 400 000 -> a minute of a day the store lacks
    let body = [
        row("TESTUSDT", 60, "0.5"),
        row("TESTUSDT", 90_000, "nan"),
        row("TESTUSDT", 400_000, "0.25"),
        row("MISSINGUSDT", 60, "0.125"),
    ]
    .concat();
    std::fs::write(&f, format!("{head}{cols}{body}")).unwrap();
    let fills = read_fills(&f).unwrap();
    let new = recompute_natf(&fills, dir.path(), 2).unwrap();
    assert_eq!(new.len(), 4);
    let m = read_minutes(&dir.path().join("TESTUSDT.m42"))
        .unwrap()
        .unwrap();
    let nat = natr_window(&m);
    assert!(new[0].is_finite() && new[1].is_finite());
    assert_eq!(new[0], f64::from(nat[17]));
    assert_eq!(new[1], f64::from(nat[1516]));
    assert!(new[2].is_nan() && new[3].is_nan());
    // the comparison counts what differs from the stored column: row 0 (0.5), row 1 (nan -> value), row 2 (0.25 -> nan), row 3 (0.125 -> nan)
    let old: Vec<f64> = vec![0.5, f64::NAN, 0.25, 0.125];
    let dd = compare(&old, &new, 2);
    assert_eq!(
        (dd.rows, dd.coins, dd.n_diff, dd.n_nan_mismatch),
        (4, 2, 4, 3)
    );
    // rewrite: the text changes where the value differs; a second pass over the result changes nothing and is byte for byte the same
    let g1 = dir.path().join("g1.tsv");
    let g2 = dir.path().join("g2.tsv");
    let (_, changed) = rewrite_natf(&f, Some(&g1), dir.path(), 2).unwrap();
    assert_eq!(changed, 4);
    let (d2, changed2) = rewrite_natf(&g1, Some(&g2), dir.path(), 2).unwrap();
    assert_eq!((d2.n_diff, changed2), (0, 0));
    assert_eq!(std::fs::read(&g1).unwrap(), std::fs::read(&g2).unwrap());
    // every other column is the text it was
    let a = read_fills(&f).unwrap();
    let b = read_fills(&g1).unwrap();
    assert_eq!(a.head, b.head);
    let inat = a.col("natf").unwrap();
    for (ra, rb) in a.rows.iter().zip(&b.rows) {
        for k in 0..ra.len() {
            if k != inat {
                assert_eq!(ra[k], rb[k]);
            }
        }
    }
}

#[test]
fn the_sweep_is_the_per_window_python_path_for_every_window_and_coin() {
    let dir = tempfile::tempdir().unwrap();
    write_store(dir.path(), "AAAUSDT", 4);
    write_store(dir.path(), "CCCUSDT", 3);
    let syms: Vec<String> = ["AAAUSDT", "BBBUSDT", "CCCUSDT"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let looks = [60usize, 180, 360, 1000];
    let sw = sweep(dir.path(), &syms, &looks, 2).unwrap();
    assert_eq!(
        sw.syms,
        ["AAAUSDT", "CCCUSDT"],
        "a coin without minute data is dropped"
    );
    for (k, sym) in sw.syms.iter().enumerate() {
        let m = read_minutes(&dir.path().join(format!("{sym}.m42")))
            .unwrap()
            .unwrap();
        for (v, &look) in looks.iter().enumerate() {
            let (nat, q24) = hour_series_look(&m, look);
            let mut fin = 0;
            for h in 0..NH {
                assert!(
                    same(f64::from(sw.natr[v][k * NH + h]), f64::from(nat[h])),
                    "{sym} look {look} hour {h}"
                );
                assert!(same(sw.q24[k * NH + h], q24[h]), "{sym} q24 hour {h}");
                fin += usize::from(nat[h].is_finite());
            }
            assert!(fin > 0 || look >= 1000, "{sym} look {look}: no finite hour");
        }
    }
}

#[test]
fn the_rank_tables_of_the_sweep_equal_rank_table_and_the_top_cut_keeps_its_ranks() {
    let (nc, looks) = (9usize, vec![180usize, 60]);
    let mut g = Lcg(77);
    let mut natr = vec![vec![0f32; nc * NH]; looks.len()];
    let mut q24 = vec![0f64; nc * NH];
    for k in 0..nc {
        for h in 0..NH {
            q24[k * NH + h] = if g.next() % 7 != 0 {
                (g.next() % 3_000_000) as f64
            } else {
                0.0
            };
            for nv in natr.iter_mut() {
                let x = g.next();
                nv[k * NH + h] = if x % 11 != 0 {
                    ((x % 50) as f64 / 1000.0) as f32
                } else {
                    f32::NAN
                };
            }
        }
    }
    let sw = Sweep {
        syms: (0..nc).map(|k| format!("C{k}")).collect(),
        looks: looks.clone(),
        natr,
        q24,
    };
    let full = rank_tables(&sw, None, 3);
    let top = rank_tables(&sw, Some(3), 2);
    for v in 0..looks.len() {
        let series: Vec<HourSeries> = (0..nc)
            .map(|k| HourSeries {
                sym: sw.syms[k].clone(),
                natr: sw.natr[v][k * NH..(k + 1) * NH].to_vec(),
                q24: sw.q24[k * NH..(k + 1) * NH].to_vec(),
            })
            .collect();
        let want = rank_table(&series);
        assert_eq!(full[v], want, "window {} full table", looks[v]);
        for (i, (&t, &f)) in top[v].iter().zip(&full[v]).enumerate() {
            let exp = if (1..=3).contains(&f) { f } else { 0 };
            assert_eq!(t, exp, "top-3 cell {i}");
        }
    }
    assert!(
        full[0].iter().any(|&x| x >= 4),
        "the table must rank deeper than the cut"
    );
}
