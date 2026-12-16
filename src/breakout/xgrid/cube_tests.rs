//! TK-1116 part K: the cube on a synthetic tape — every plane against a brute-force recomputation from the ticks, the fill index against `xcols::fire_fill` (every native fire moment and 400 foreign
//! moments), the producer's two reference columns from the pre bars, the file round trip, the BTC merge. The real windows are proved by `breakout xcols --cube … --check-cube` and
//! `tools/p42/tk1116/cube_proof.py` (card `kb/task/TK-1116.md`).

use super::*;
use crate::breakout::xgrid::xcols::{compute, fire_fill, np_sum_f32, value_specs, RowOut};

const D0: i64 = 20_000;
const HOUR: i64 = 3_600_000;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

/// An irregular coin tape over `[ent - 24 h, ent + 25 h)`: gaps of 0..2 s (a quarter of the prints share the ms of the one before), two quiet stretches (one right after the entry), random sides, notional
/// and a price walk that dips below the entry now and then (so the stuck / absorb / burst families fire); the entry is not on a minute or a second.
fn tape(seed: u64) -> (Span, SigIn, Cfg) {
    let ent = D0 * DAY + 10 * HOUR + 5_037;
    let mut r = Lcg(seed);
    let mut sp = Span::default();
    let (mut t, mut p) = (ent - 24 * HOUR, 10_000_000_000i64);
    let end = ent + 25 * HOUR;
    while t < end {
        let quiet = (t > ent + 2_000 && t < ent + 9 * 60_000)
            || (t > ent - 3 * HOUR && t < ent - 3 * HOUR + 600_000);
        t += if quiet {
            // one print every ~2 minutes
            100_000 + (r.next() % 40_000) as i64
        } else if r.next().is_multiple_of(4) {
            0
        } else {
            (r.next() % 2_000) as i64
        };
        let step = (r.next() % 400_000) as i64 - 200_000 - i64::from(t > ent) * 1_500;
        p = (p + step).max(1_000_000_000);
        sp.t.push(t);
        sp.p.push(p);
        sp.v.push((r.next() % 1000 + 1) as f64 * 1.5);
        sp.bm.push(r.next().is_multiple_of(2));
    }
    for d in (ent - 24 * HOUR).div_euclid(DAY)..=end.div_euclid(DAY) {
        sp.ok.push((d, true));
    }
    let si = SigIn {
        sig: ent - 4,
        ent,
        l8: 10_000_000_000,
        e8: 10_000_000_000,
        p0_tab: 10_000_000_000,
    };
    let cfg = Cfg {
        t0: D0 * DAY,
        latx: 4,
        x_side: true,
        horizon_ms: 72 * HOUR,
    };
    (sp, si, cfg)
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xcube_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).expect("tmp dir");
    d
}

fn rd_i64(p: &Path) -> Vec<i64> {
    fs::read(p)
        .expect("read")
        .chunks_exact(8)
        .map(|c| i64::from_le_bytes(c.try_into().expect("8")))
        .collect()
}

fn rd_u32(p: &Path) -> Vec<u32> {
    fs::read(p)
        .expect("read")
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes(c.try_into().expect("4")))
        .collect()
}

fn rd_f32(p: &Path) -> Vec<f32> {
    fs::read(p)
        .expect("read")
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().expect("4")))
        .collect()
}

/// The ticks of `[a, b)` of the span by a plain scan from the first tick not before `a`: (high, low, last or None, taker-sell sum, taker-buy sum, count).
fn scan(sp: &Span, a: i64, b: i64) -> (i64, i64, Option<i64>, f64, f64, u32) {
    let (mut h, mut l, mut last, mut sv, mut bv, mut n) =
        (i64::MIN, i64::MAX, None, 0.0f64, 0.0f64, 0u32);
    let mut q = sp.t.partition_point(|&t| t < a);
    while q < sp.t.len() && sp.t[q] < b {
        h = h.max(sp.p[q]);
        l = l.min(sp.p[q]);
        last = Some(sp.p[q]);
        if sp.bm[q] {
            sv += sp.v[q];
        } else {
            bv += sp.v[q];
        }
        n += 1;
        q += 1;
    }
    (h, l, last, sv, bv, n)
}

fn write_cube(root: &Path, rows: &[(Option<SigIn>, &Span)], cfg: &Cfg) -> (Vec<RowOut>, Vec<Sig>) {
    let syms = vec!["AAAUSDT".to_string()];
    let sigs: Vec<Sig> = rows
        .iter()
        .enumerate()
        .map(|(i, (si, _))| Sig {
            sig_ms: si.map_or(500 + i as i64, |x| x.sig - cfg.t0),
            sym: 0,
            ..Default::default()
        })
        .collect();
    let ins: Vec<Option<SigIn>> = rows.iter().map(|r| r.0).collect();
    let cw = CubeWriter::create_keeping(root, "w1", &syms, &sigs, cfg, &ins, 0).expect("create");
    let (mut sc, mut cs) = (Scratch::default(), CubeScratch::default());
    let mut outs = Vec::new();
    for (i, (si, sp)) in rows.iter().enumerate() {
        let mut out = RowOut::default();
        if let Some(si) = si {
            let n = compute(sp, si, cfg, &BtcTab::default(), &mut sc, &mut out);
            cw.row(&mut cs, i, sp, si, &sc, &n);
        }
        outs.push(out);
    }
    cw.finish(&BtcTab::default()).expect("finish");
    (outs, sigs)
}

#[test]
fn the_planes_equal_a_brute_force_scan_of_the_ticks() {
    let (sp, si, cfg) = tape(7);
    let root = tmp("planes");
    // row 0: a lot; row 1: no lot (all zero)
    let (_, sigs) = write_cube(&root, &[(Some(si), &sp), (None, &sp)], &cfg);
    let d = root.join("w1");
    let rc = CubeReader::open(&d).expect("open");
    assert_eq!(rc.meta.rows, 2);
    assert_eq!(rc.meta.rows_key, rows_key(&sigs, &["AAAUSDT".to_string()]));
    assert_eq!(rc.recs[0].flags & F_LOT, F_LOT);
    assert_eq!(rc.recs[1].flags, 0);
    assert_eq!(rc.recs[1].n_bins, 0);
    let ent = si.ent;
    let n = rc.recs[0].n_bins as usize;
    assert_eq!(n, N_BINS);
    // the path: the producer's carry starts from the first print at or before the entry
    let ie = sp.t.partition_point(|&x| x <= ent);
    let p0 = sp.p[ie - 1];
    assert_eq!(rc.recs[0].p0, p0);
    let (last, hi, lo) = (
        rd_i64(&d.join("path_last.bin")),
        rd_i64(&d.join("path_hi.bin")),
        rd_i64(&d.join("path_lo.bin")),
    );
    let (sell, buy, cnt) = (
        rd_f32(&d.join("path_sell.bin")),
        rd_f32(&d.join("path_buy.bin")),
        rd_u32(&d.join("path_cnt.bin")),
    );
    assert_eq!(last.len(), 2 * N_BINS);
    let mut carry = p0;
    let mut empty = 0;
    for k in 0..n {
        let a = ent + 1 + k as i64 * BIN_MS;
        let (h, l, ls, sv, bv, c) = scan(&sp, a, a + BIN_MS);
        if let Some(x) = ls {
            carry = x;
            assert_eq!((hi[k], lo[k]), (h, l), "bin {k}");
        } else {
            empty += 1;
            assert_eq!((hi[k], lo[k]), (carry, carry), "empty bin {k}");
        }
        assert_eq!(last[k], carry, "bin {k}");
        assert_eq!(sell[k].to_bits(), (sv as f32).to_bits(), "sell {k}");
        assert_eq!(buy[k].to_bits(), (bv as f32).to_bits(), "buy {k}");
        assert_eq!(cnt[k], c, "count {k}");
    }
    assert!(
        empty > 1000 && empty < n * 3 / 4,
        "{empty} empty bins: the tape has gaps and traffic"
    );
    // the row without a lot is zero
    assert!(last[N_BINS..].iter().all(|&x| x == 0));
    assert!(cnt[N_BINS..].iter().all(|&x| x == 0));
    // the 1-min bars before the entry minute
    let m_ent = ent.div_euclid(MIN);
    assert_eq!(rc.recs[0].pre_end_ms, m_ent * MIN);
    let (ph, pl, pc) = (
        rd_i64(&d.join("pre_h.bin")),
        rd_i64(&d.join("pre_l.bin")),
        rd_i64(&d.join("pre_c.bin")),
    );
    let (ps, pb, pn) = (
        rd_f32(&d.join("pre_sell.bin")),
        rd_f32(&d.join("pre_buy.bin")),
        rd_u32(&d.join("pre_cnt.bin")),
    );
    assert_eq!(ph.len(), 2 * PRE_BARS);
    let start = (m_ent - PRE_BARS as i64) * MIN;
    assert!(
        start > ent - 24 * HOUR,
        "the first bar is whole inside the span"
    );
    let mut carry = sp.p[sp.t.partition_point(|&x| x < start) - 1];
    for k in 0..PRE_BARS {
        let a = start + k as i64 * MIN;
        let (h, l, ls, sv, bv, c) = scan(&sp, a, a + MIN);
        if let Some(x) = ls {
            carry = x;
            assert_eq!((ph[k], pl[k]), (h, l), "pre bar {k}");
        } else {
            assert_eq!((ph[k], pl[k]), (carry, carry), "empty pre bar {k}");
        }
        assert_eq!(pc[k], carry, "pre close {k}");
        assert_eq!(ps[k].to_bits(), (sv as f32).to_bits());
        assert_eq!(pb[k].to_bits(), (bv as f32).to_bits());
        assert_eq!(pn[k], c);
    }
    assert!(pn[PRE_BARS - 1] > 0 || pn[PRE_BARS - 2] > 0);
    // the 1-s bins of the hour before the signal: anchored at sig_ms, the last bin ends at the signal (a print at sig_ms itself is not in it)
    let sb: Vec<Vec<u8>> = ["last", "hi", "lo", "sell", "buy", "cnt"]
        .iter()
        .map(|n| fs::read(d.join(format!("pre1s_{n}.bin"))).expect("pre1s"))
        .collect();
    assert_eq!(sb[0].len(), 2 * PRE1S_BINS * 8);
    assert_eq!(sb[3].len(), 2 * PRE1S_BINS * 4);
    let i64s = |b: &[u8]| -> Vec<i64> {
        b.chunks_exact(8)
            .map(|c| i64::from_le_bytes(c.try_into().expect("8")))
            .collect()
    };
    let f32s = |b: &[u8]| -> Vec<f32> {
        b.chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().expect("4")))
            .collect()
    };
    let (sl, sh, so) = (i64s(&sb[0]), i64s(&sb[1]), i64s(&sb[2]));
    let (ss, sy) = (f32s(&sb[3]), f32s(&sb[4]));
    let sn: Vec<u32> = sb[5]
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes(c.try_into().expect("4")))
        .collect();
    let s1 = si.sig - 3_600_000;
    let mut carry = sp.p[sp.t.partition_point(|&x| x < s1) - 1];
    let mut busy = 0;
    for k in 0..PRE1S_BINS {
        let a = s1 + k as i64 * 1000;
        let (h, l, ls, sv, bv, c) = scan(&sp, a, a + 1000);
        if let Some(x) = ls {
            carry = x;
            busy += 1;
            assert_eq!((sh[k], so[k]), (h, l), "pre1s bin {k}");
        } else {
            assert_eq!((sh[k], so[k]), (carry, carry), "empty pre1s bin {k}");
        }
        assert_eq!(sl[k], carry, "pre1s close {k}");
        assert_eq!(ss[k].to_bits(), (sv as f32).to_bits());
        assert_eq!(sy[k].to_bits(), (bv as f32).to_bits());
        assert_eq!(sn[k], c);
    }
    assert!(busy > 500 && busy < PRE1S_BINS, "{busy} busy pre1s bins");
    assert!(
        sl[PRE1S_BINS..].iter().all(|&x| x == 0),
        "the row without a lot is zero"
    );
    assert_eq!(rc.recs[0].flags & F_PRE1S_OK, F_PRE1S_OK);
    // the producer's own `agg` on the same bins: the 1-s bins anchored at the signal and the 1-min bars before the entry minute (high, low, close, taker-sell flow as the f32-rounded f64)
    let c1 = sp.p[sp.t.partition_point(|&x| x < s1) - 1];
    let (ah, al, ac, av) = xcols::agg_planes(&sp, s1, 1000, PRE1S_BINS, c1);
    assert_eq!(
        (&sh[..PRE1S_BINS], &so[..PRE1S_BINS], &sl[..PRE1S_BINS]),
        (&ah[..], &al[..], &ac[..]),
        "pre1s vs agg"
    );
    assert!(
        ss[..PRE1S_BINS]
            .iter()
            .zip(&av)
            .all(|(&x, &y)| f64::from(x) == y),
        "pre1s sell vs agg"
    );
    let c2 = sp.p[sp.t.partition_point(|&x| x < start) - 1];
    let (ah, al, ac, av) = xcols::agg_planes(&sp, start, MIN, PRE_BARS, c2);
    assert_eq!(
        (&ph[..PRE_BARS], &pl[..PRE_BARS], &pc[..PRE_BARS]),
        (&ah[..], &al[..], &ac[..]),
        "pre bars vs agg"
    );
    assert!(
        ps[..PRE_BARS]
            .iter()
            .zip(&av)
            .all(|(&x, &y)| f64::from(x) == y),
        "pre sell vs agg"
    );
    // the flags: the entry minute starts before the signal here (sig = ent - 4 ms, ent is 5 s into the minute)
    assert_eq!(rc.recs[0].flags & F_PRE_AFTER_SIG, 0);
    assert_eq!(rc.recs[0].flags & F_PRE24_OK, F_PRE24_OK);
    assert_eq!(rc.recs[0].flags & F_REF_OK, F_REF_OK);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_fill_index_gives_the_fill_of_fire_fill_for_every_moment() {
    let (sp, si, cfg) = tape(11);
    let root = tmp("fill");
    let (outs, _) = write_cube(&root, &[(Some(si), &sp)], &cfg);
    let rc = CubeReader::open(&root.join("w1")).expect("open");
    let mut ix = RowIndex::default();
    rc.row_index(0, &mut ix).expect("index");
    assert!(
        ix.tk.len() < sp.t.len(),
        "the distinct ms are fewer than the prints"
    );
    assert!(ix.xs_t.len() < ix.tk.len());
    let want = |f: xcols::Fire| (f.fill_ms != i64::MAX).then(|| (cfg.t0 + f.fill_ms, -f.fill_p));
    // every native fire moment
    let mut n = 0;
    for f in &outs[0].f {
        if f.ms != i64::MAX {
            n += 1;
            let got = fill_at(&ix, si.ent, cfg.t0 + f.ms, cfg.latx, cfg.horizon_ms);
            assert_eq!(got, want(*f));
        }
    }
    assert!(n >= 16, "{n} native columns fire on this tape");
    // foreign moments: before the entry, inside the gaps, on a print's own ms, on the last prints and beyond the span
    let mut r = Lcg(99);
    let mut with_fill = 0;
    for k in 0..400 {
        let f = match k % 4 {
            0 => si.ent - 3_000 + (r.next() % 6_000) as i64,
            1 => si.ent + (r.next() % (24 * HOUR as u64)) as i64,
            2 => sp.t[sp.t.partition_point(|&x| x <= si.ent) + (r.next() % 50_000) as usize],
            _ => sp.t[sp.t.len() - 1 - (r.next() % 20) as usize] + (r.next() % 3) as i64 - 1,
        };
        let got = fill_at(&ix, si.ent, f, cfg.latx, cfg.horizon_ms);
        assert_eq!(got, want(fire_fill(&sp, &si, &cfg, Some(f))), "moment {f}");
        with_fill += usize::from(got.is_some());
    }
    assert!(
        with_fill > 250 && with_fill < 400,
        "{with_fill} of 400 have a fill"
    );
    // beyond the end of the span: no fill
    let last = sp.t[sp.t.len() - 1];
    assert_eq!(
        fill_at(&ix, si.ent, last + 1, cfg.latx, cfg.horizon_ms),
        None
    );
    assert_eq!(want(fire_fill(&sp, &si, &cfg, Some(last + 1))), None);
    // the exit side only: both sides when `x_side` is off
    let cfg2 = Cfg {
        x_side: false,
        ..cfg
    };
    let root2 = tmp("fill2");
    let (outs2, _) = write_cube(&root2, &[(Some(si), &sp)], &cfg2);
    let rc2 = CubeReader::open(&root2.join("w1")).expect("open");
    let mut ix2 = RowIndex::default();
    rc2.row_index(0, &mut ix2).expect("index");
    assert_eq!(ix2.xs_t, ix2.tk, "every print is exit side");
    for f in &outs2[0].f {
        if f.ms != i64::MAX {
            let got = fill_at(&ix2, si.ent, cfg.t0 + f.ms, cfg2.latx, cfg2.horizon_ms);
            assert_eq!(
                got,
                (f.fill_ms != i64::MAX).then(|| (cfg.t0 + f.fill_ms, -f.fill_p))
            );
        }
    }
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&root2);
}

#[test]
fn the_fill_index_by_hand_the_trigger_print_decides_the_order_time() {
    // prints at ms 10 (buy side), 20 (sell: not an exit print), 30 (buy)... offsets from the entry
    let ix = RowIndex {
        tk: vec![10, 20, 30, 50],
        xs_t: vec![10, 30, 50],
        xs_p: vec![100, 300, 500],
    };
    let ent = 1_000;
    // f just after the print at 10: the trigger is the print at 20, the order at 24 → the fill at 30
    assert_eq!(fill_at(&ix, ent, ent + 11, 4, 1_000), Some((ent + 30, 300)));
    // f on the print at 10 itself: trigger 10, order at 14 → 30 (the exit print at 10 is before the order)
    assert_eq!(fill_at(&ix, ent, ent + 10, 4, 1_000), Some((ent + 30, 300)));
    // no latency: the exit print at 10 itself
    assert_eq!(fill_at(&ix, ent, ent + 10, 0, 1_000), Some((ent + 10, 100)));
    // before the entry: the first print after it
    assert_eq!(
        fill_at(&ix, ent, ent - 500, 0, 1_000),
        Some((ent + 10, 100))
    );
    // the order reaches past the last exit print: none; the trigger past the last print: none
    assert_eq!(fill_at(&ix, ent, ent + 31, 40, 1_000), None);
    assert_eq!(fill_at(&ix, ent, ent + 51, 0, 1_000), None);
    // the horizon
    assert_eq!(fill_at(&ix, ent, ent + 31, 0, 40), None);
    assert_eq!(fill_at(&ix, ent, ent + 31, 0, 50), Some((ent + 50, 500)));
}

#[test]
fn the_two_reference_columns_of_the_producer_come_from_the_pre_bars() {
    let (sp, si, cfg) = tape(23);
    let root = tmp("refs");
    let (outs, _) = write_cube(&root, &[(Some(si), &sp)], &cfg);
    let d = root.join("w1");
    let (ph, pl, pc) = (
        rd_i64(&d.join("pre_h.bin")),
        rd_i64(&d.join("pre_l.bin")),
        rd_i64(&d.join("pre_c.bin")),
    );
    let ps = rd_f32(&d.join("pre_sell.bin"));
    let b = PRE_BARS - 15;
    // pre_atr1m_bps: ATR(14) of the last 15 bars, bps of the last close
    let mut s = 0.0f64;
    for i in b + 1..PRE_BARS {
        let pcl = pc[i - 1];
        s += ((ph[i] - pl[i])
            .max((ph[i] - pcl).abs())
            .max((pl[i] - pcl).abs())) as f64;
    }
    let atr = s / 14.0;
    let v = (atr / pc[PRE_BARS - 1] as f64 * 1e4 * 1000.0).round() as i32;
    let k = value_specs()
        .iter()
        .position(|c| c.name == "pre_atr1m_bps")
        .expect("col");
    assert_eq!(outs[0].v[k], v);
    // pre_flow15_kusd: the f32 minute sums of the 15 bars (numpy's pairwise f32 sum), thousand USD
    let u15 = f64::from(np_sum_f32(&ps[b..]));
    let v = (u15 / 1000.0).round() as i32;
    let k = value_specs()
        .iter()
        .position(|c| c.name == "pre_flow15_kusd")
        .expect("col");
    assert_eq!(outs[0].v[k], v);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_bad_producer_path_stops_the_run_and_no_cube_json_is_written() {
    let (sp, si, cfg) = tape(5);
    let root = tmp("bad");
    let syms = vec!["AAAUSDT".to_string()];
    let sigs = vec![Sig {
        sig_ms: si.sig - cfg.t0,
        ..Default::default()
    }];
    let cw = CubeWriter::create_keeping(&root, "w1", &syms, &sigs, &cfg, &[Some(si)], 0)
        .expect("create");
    // a scratch of another signal (a later entry): the flows do not match the cube's bins
    let si2 = SigIn {
        ent: si.ent + 700_000,
        sig: si.sig + 700_000,
        ..si
    };
    let (mut sc, mut cs) = (Scratch::default(), CubeScratch::default());
    let mut out = RowOut::default();
    let n = compute(&sp, &si2, &cfg, &BtcTab::default(), &mut sc, &mut out);
    cw.row(&mut cs, 0, &sp, &si, &sc, &n);
    let e = cw.finish(&BtcTab::default()).expect_err("must stop");
    assert!(format!("{e:#}").contains("taker-sell flow"), "{e:#}");
    assert!(!root.join("w1").join("cube.json").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_window_name_must_be_a_directory_name() {
    let cfg = Cfg {
        t0: 0,
        latx: 0,
        x_side: true,
        horizon_ms: 1,
    };
    for bad in ["", "..", "a/b", ".hidden", "a b"] {
        assert!(
            CubeWriter::create(&std::env::temp_dir(), bad, &[], &[], &cfg, &[]).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn the_record_is_88_bytes_and_round_trips() {
    let r = RowRec {
        sig_ms: -5,
        ent_ms: 1_700_000_000_123,
        e8: 123_456_789,
        p0: 7,
        pre_end_ms: 1_700_000_000_000,
        sym: 530,
        n_bins: 86_400,
        flags: F_LOT | F_REF_OK,
        tk_off: 1 << 40,
        tk_n: 12,
        xs_off: 3,
        xs_n: 4,
    };
    let mut b = Vec::new();
    r.put(&mut b);
    assert_eq!(b.len(), REC_BYTES);
    assert_eq!(RowRec::from_bytes(&b), r);
    let w: usize = rec_fields()
        .iter()
        .map(|(_, d)| d[2..].parse::<usize>().expect("width"))
        .sum();
    assert_eq!(w, REC_BYTES);
}

#[test]
fn the_btc_minute_closes_of_all_days_are_one_file_that_grows() {
    let root = tmp("btc");
    let day = |k: i64| -> Vec<i64> { (0..1440).map(|m| k * 1_000_000 + m).collect() };
    let mut a = HashMap::new();
    a.insert(20_000, day(1));
    a.insert(20_001, day(2));
    assert_eq!(merge_btc(&root, &a).expect("merge"), (2, 0));
    // a second process: one day again (same closes), one new day with a gap before it, one conflicting day
    let mut b = HashMap::new();
    b.insert(20_001, day(2));
    b.insert(20_004, day(5));
    let mut c = day(9);
    c[3] += 1;
    b.insert(20_000, c);
    assert_eq!(merge_btc(&root, &b).expect("merge"), (1, 1));
    let m: BtcMeta =
        serde_json::from_slice(&fs::read(root.join("btc/btc.json")).expect("meta")).expect("json");
    assert_eq!(
        (m.day0, m.ndays, m.days_have, m.conflicts),
        (20_000, 5, 3, 1)
    );
    let cl = rd_i64(&root.join("btc/btc_close.bin"));
    let hv = fs::read(root.join("btc/btc_have.bin")).expect("have");
    assert_eq!(hv, vec![1, 1, 0, 0, 1]);
    assert_eq!(cl.len(), 5 * 1440);
    assert_eq!(
        &cl[..1440],
        &day(1)[..],
        "the first closes of a conflicting day stay"
    );
    assert_eq!(&cl[4 * 1440..], &day(5)[..]);
    assert!(cl[2 * 1440..4 * 1440].iter().all(|&x| x == 0));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_cube_that_leaves_less_than_the_reserve_free_is_refused() {
    // the estimate follows the measured u16 set: 1 556 lot rows took 11.46 GB
    let b = cube_bytes(1556);
    assert!(b > 11_000_000_000 && b < 12_500_000_000, "{b}");
    assert_eq!(cube_bytes(0), 0);
    assert!(check_free(100 << 30, b, RESERVE_BYTES).is_ok());
    assert!(check_free(b + RESERVE_BYTES, b, RESERVE_BYTES).is_ok());
    let e = check_free(b + RESERVE_BYTES - 1, b, RESERVE_BYTES).expect_err("one byte short");
    assert!(format!("{e:#}").contains("refused"), "{e:#}");
    assert!(
        check_free(20_000_000_000, b, RESERVE_BYTES).is_err(),
        "20 GB free is not enough for 11.6 GB + 10 GB"
    );
    assert!(
        check_free(u64::MAX - 1, u64::MAX, RESERVE_BYTES).is_err(),
        "a sum that overflows is refused, not wrapped"
    );
}

#[test]
fn create_checks_the_free_space_of_the_disk_before_it_writes_a_plane() {
    let (_sp, si, cfg) = tape(5);
    let root = tmp("free");
    let syms = vec!["AAAUSDT".to_string()];
    let sigs = vec![Sig {
        sig_ms: si.sig - cfg.t0,
        ..Default::default()
    }];
    // no real disk keeps 2^62 bytes free: refused before any plane exists
    let e = CubeWriter::create_keeping(&root, "w1", &syms, &sigs, &cfg, &[Some(si)], 1 << 62)
        .err()
        .expect("refused");
    assert!(format!("{e:#}").contains("refused"), "{e:#}");
    assert!(!root.join("w1").join("path_last.bin").exists());
    assert!(!root.join("w1").join("cube.json").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_verify_against_agg_accepts_the_cube_bars_and_stops_on_a_changed_one() {
    let (sp, si, _cfg) = tape(5);
    let mut cs = CubeScratch::default();
    for (start, step, nb) in [
        (si.sig - PRE1S_BINS as i64 * 1000, 1000, PRE1S_BINS),
        (
            (si.ent.div_euclid(MIN) - PRE_BARS as i64) * MIN,
            MIN,
            PRE_BARS,
        ),
    ] {
        let carry = carry_before(&sp, start, si.e8);
        bars(&sp, start, step, nb, carry, &mut cs);
        let grid = (start, step, nb, carry);
        verify_bars("t", &sp, grid, &cs).expect("the same bars");
        for k in [0, nb / 2, nb - 1] {
            cs.pc[k] += 1;
            assert!(verify_bars("t", &sp, grid, &cs).is_err(), "close {k}");
            cs.pc[k] -= 1;
            cs.ph[k] += 1;
            assert!(verify_bars("t", &sp, grid, &cs).is_err(), "high {k}");
            cs.ph[k] -= 1;
            cs.pl[k] -= 1;
            assert!(verify_bars("t", &sp, grid, &cs).is_err(), "low {k}");
            cs.pl[k] += 1;
            cs.sell[k] += 1.0;
            assert!(verify_bars("t", &sp, grid, &cs).is_err(), "sell {k}");
            cs.sell[k] -= 1.0;
        }
        verify_bars("t", &sp, grid, &cs).expect("restored");
    }
}
