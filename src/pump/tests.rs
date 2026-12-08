//! TK-965 engine tests: book chain / walk, first-touch index, past percentiles, template fills (maker limits strictly
//! through, stop-market at + 4 ms), the label time guard and the noise-after-t test (decisions at t are identical when
//! every event ≥ t is replaced by noise).

use super::book::DenseBook;
use super::evc::{Hour, K_DIFF, K_MARK, K_SNAP, K_TRADE};
use super::label::{
    simulate, templates, Entry, Exit, Template, FEE, FEE_MAKER, KIND_STOP, KIND_TAKE, LAT_NS,
    UNIT_USD,
};
use super::mlabel::{self, labels_at, usable, Row, NO_CLOSE, N_ML};
use super::pass::{Cfg, Market, Pass, NF, NS_MIN, NS_S};
use super::runs::{candidates, frame, frame_a, past_pctl, Rng};

const STEP: i64 = 1_000_000; // tick 0.01 in e8
const NLV: usize = 4000;

#[allow(clippy::too_many_arguments)]
fn push(h: &mut Hour, ts: i64, kind: i64, side: i64, px: i64, qty: i64, u: i64, pu: i64) {
    h.ts.push(ts);
    h.ex.push(ts);
    h.kind.push(kind);
    h.side.push(side);
    h.px.push(px);
    h.qty.push(qty);
    h.u.push(u);
    h.pu.push(pu);
    h.aux.push(0);
    h.aux2.push(0);
}

/// Random-walk market: every 100 ms a book diff around the mid tick and a trade at the touch; a mark row every second.
/// Ticks ≥ `noise_from` use a different random seed (the noise-after-t test).
fn market(seed: u64, n_steps: usize, noise_from: i64, seed2: u64) -> Hour {
    let mut h = Hour::default();
    let mut r = Rng(seed);
    let mut r2 = Rng(seed2);
    let mut mid: i64 = 1000;
    let mut u: i64 = 1;
    let t0: i64 = 1_700_000_000 * NS_S;
    // snapshot
    for k in 1..=20 {
        push(
            &mut h,
            t0,
            K_SNAP,
            1,
            (mid - k) * STEP,
            500 * 100_000_000,
            u,
            -1,
        );
        push(
            &mut h,
            t0,
            K_SNAP,
            -1,
            (mid + k) * STEP,
            500 * 100_000_000,
            u,
            -1,
        );
    }
    for i in 1..n_steps as i64 {
        let ts = t0 + i * 100_000_000;
        let rr = if ts >= noise_from { &mut r2 } else { &mut r };
        let mv = rr.below(3) as i64 - 1;
        let q = (200 + rr.below(800) as i64) * 100_000_000;
        let buy = rr.below(2) == 1;
        let big = rr.below(50) == 0;
        mid += mv;
        let pu = u;
        u += 1;
        for k in -8..=8i64 {
            let l = mid + k;
            if k < 0 {
                push(&mut h, ts, K_DIFF, 1, l * STEP, q, u, pu);
                push(&mut h, ts, K_DIFF, -1, l * STEP, 0, u, pu);
            } else if k > 0 {
                push(&mut h, ts, K_DIFF, -1, l * STEP, q, u, pu);
                push(&mut h, ts, K_DIFF, 1, l * STEP, 0, u, pu);
            } else {
                push(&mut h, ts, K_DIFF, 1, l * STEP, 0, u, pu);
                push(&mut h, ts, K_DIFF, -1, l * STEP, 0, u, pu);
            }
        }
        let tq = if big { 3000 } else { 30 } * 100_000_000;
        push(
            &mut h,
            ts + 1,
            K_TRADE,
            if buy { 1 } else { -1 },
            (mid + if buy { 1 } else { -1 }) * STEP,
            tq,
            i,
            -1,
        );
        if i % 10 == 0 {
            let mut hm = Hour::default();
            push(
                &mut hm,
                ts + 2,
                K_MARK,
                0,
                mid * STEP,
                0,
                (ts / 1_000_000 / 3_600_000 + 1) * 3_600_000,
                -1,
            );
            h.append(&hm);
        }
    }
    h
}

fn pass_of(h: Hour) -> Pass {
    let t0 = h.ts[0];
    let mut p = Pass::new(Cfg {
        w0_ns: t0 + 10 * NS_MIN,
        w1_ns: t0 + 10_000 * NS_MIN,
        step_e8: STEP,
        n_levels: NLV,
    });
    p.run_hours(vec![h]);
    p
}

#[test]
fn book_chain_and_walk() {
    let mut b = DenseBook::new(STEP, NLV);
    b.begin(true, 10, -1);
    b.set(true, 999 * STEP, 100 * 100_000_000);
    b.set(false, 1001 * STEP, 100 * 100_000_000);
    b.set(false, 1002 * STEP, 100 * 100_000_000);
    b.end();
    assert!(b.ready());
    assert_eq!(b.best_ask_e8(), 1001 * STEP);
    // $ of the first ask level = 10.01 × 100 = 1,001; a $1,500 buy walks into 10.02
    let v = b.walk(true, 1500.0).expect("walk");
    let q1 = 1001.0 / 10.01;
    let q2 = 499.0 / 10.02;
    assert!((v - 1500.0 / (q1 + q2) * 1e8).abs() < 1.0, "{v}");
    let mut lad = Vec::new();
    assert_eq!(b.ladder(true, 1500.0, &mut lad), 2);
    // a diff that chains (pu = 10) keeps the book verified; a broken chain marks it unverified
    b.begin(false, 11, 10);
    b.set(false, 1001 * STEP, 0);
    b.end();
    assert!(b.ready() && b.best_ask_e8() == 1002 * STEP);
    b.begin(false, 13, 12);
    b.end();
    assert!(!b.ready() && b.breaks == 1);
}

#[test]
fn first_touch_matches_brute_force() {
    let p = pass_of(market(7, 20_000, i64::MAX, 0));
    let m = &p.mk;
    let ns = m.sec_hi.len();
    let mut r = Rng(3);
    for _ in 0..2000 {
        let a = r.below(ns);
        let b = a + r.below(ns - a + 1);
        let up = (1000 + r.below(40) as i64 - 20) as f64 * STEP as f64;
        let dn = (1000 + r.below(40) as i64 - 20) as f64 * STEP as f64;
        let brute = (a..b)
            .find(|&s| m.sec_hi[s] as f64 >= up || m.sec_lo[s] as f64 <= dn)
            .unwrap_or(b);
        assert_eq!(m.first_touch(a, b, up, dn), brute);
    }
}

#[test]
fn past_percentile_matches_brute_force() {
    let mut r = Rng(11);
    let v: Vec<f32> = (0..500)
        .map(|i| {
            if i % 7 == 0 {
                f32::NAN
            } else {
                (r.below(50) as f32) - 25.0
            }
        })
        .collect();
    let got = past_pctl(&v);
    for d in 0..v.len() {
        let past: Vec<f32> = v[..d].iter().copied().filter(|x| x.is_finite()).collect();
        if !v[d].is_finite() || past.is_empty() {
            assert!(got[d].is_nan());
        } else {
            let e = past.iter().filter(|&&x| x <= v[d]).count() as f32 / past.len() as f32;
            assert!((got[d] - e).abs() < 1e-6, "{d}");
        }
    }
}

#[test]
fn frames_and_candidates() {
    let c = candidates();
    assert_eq!(c.len(), 128);
    let mut s = c.clone();
    s.sort_unstable();
    s.dedup();
    assert_eq!(s.len(), 128);
    let a = frame_a();
    let tp = templates()[a.tmpl];
    assert_eq!(
        (tp.entry, tp.exit, tp.k_sl, tp.h_min),
        (Entry::Full, Exit::Bracket(1.5), 1.0, 15)
    );
    assert_eq!(frame(3239).tmpl, 89);
}

/// A hand-made market: book flat at 10.00 / 10.01 for the first second, then trades climb one tick per second.
fn ramp(up: bool) -> Pass {
    let mut h = Hour::default();
    let t0: i64 = 1_700_000_000 * NS_S;
    for k in 0..40 {
        push(
            &mut h,
            t0,
            K_SNAP,
            1,
            (999 - k) * STEP,
            1000 * 100_000_000,
            1,
            -1,
        );
        push(
            &mut h,
            t0,
            K_SNAP,
            -1,
            (1001 + k) * STEP,
            1000 * 100_000_000,
            1,
            -1,
        );
    }
    let mut u = 1;
    for i in 1..3000i64 {
        let ts = t0 + i * NS_S;
        let mid = if up { 1000 + i } else { 1000 - i };
        let pu = u;
        u += 1;
        for k in 1..=30 {
            push(
                &mut h,
                ts,
                K_DIFF,
                1,
                (mid - k) * STEP,
                1000 * 100_000_000,
                u,
                pu,
            );
            push(
                &mut h,
                ts,
                K_DIFF,
                -1,
                (mid + k) * STEP,
                1000 * 100_000_000,
                u,
                pu,
            );
        }
        // the level the move uncovered (the old touch on the other side) is removed
        push(&mut h, ts, K_DIFF, -1, mid * STEP, 0, u, pu);
        push(&mut h, ts, K_DIFF, 1, mid * STEP, 0, u, pu);
        push(&mut h, ts + 1, K_TRADE, 1, mid * STEP, 100_000_000, i, -1);
    }
    pass_of(h)
}

#[test]
fn bracket_take_is_a_maker_limit_strictly_through() {
    let p = ramp(true);
    let t = p.mk.tr_ts[5] + 1;
    let tp = Template {
        entry: Entry::Full,
        exit: Exit::Bracket(1.5),
        k_sl: 1.0,
        h_min: 60,
    };
    let sigma = 0.01; // R = 1 %
    let o = simulate(&p.mk, t, 1, sigma, &tp, UNIT_USD).expect("outcome");
    assert_eq!(o.kind, KIND_TAKE);
    let p0 = o.leg_px[0] as f64;
    let take = p0 * 1.015;
    let exp = UNIT_USD * (take / p0 - 1.0) - UNIT_USD * (FEE + FEE_MAKER);
    assert!(
        (o.net_usd as f64 - exp).abs() < 1e-3,
        "{} vs {exp}",
        o.net_usd
    );
    // filled on the first trade strictly above the take
    let k = (0..p.mk.tr_ts.len())
        .find(|&i| p.mk.tr_ts[i] > o.first_ns && p.mk.tr_px[i] as f64 > take)
        .expect("cross");
    assert_eq!(o.last_ns, p.mk.tr_ts[k]);
    assert!(o.first_ns >= t + LAT_NS);
}

#[test]
fn stop_is_market_at_plus_latency_and_label_closes_after_its_legs() {
    let p = ramp(false);
    let t = p.mk.tr_ts[5] + 1;
    let tp = Template {
        entry: Entry::Split3,
        exit: Exit::Bracket(3.0),
        k_sl: 1.0,
        h_min: 60,
    };
    let o = simulate(&p.mk, t, 1, 0.01, &tp, UNIT_USD).expect("outcome");
    assert_eq!(o.kind, KIND_STOP);
    // the pullback legs filled (maker, at their levels) before the stop; the label closes after every leg
    for k in 0..3 {
        assert!(o.leg_t[k] <= o.last_ns, "leg {k}");
    }
    assert!(o.leg_t[1] < i64::MAX && o.leg_t[2] < i64::MAX);
    assert!(o.net_usd < 0.0, "FAILED {o:?}");
    // the stop trigger is a trade at or below the stop; the market exit arrives 4 ms later
    let stop = o.leg_px[0] as f64 * 0.99;
    let trig = (0..p.mk.tr_ts.len())
        .find(|&i| p.mk.tr_ts[i] > o.first_ns && p.mk.tr_px[i] as f64 <= stop)
        .expect("trigger");
    assert!(o.last_ns >= p.mk.tr_ts[trig] + LAT_NS);
}

#[test]
fn decisions_ignore_everything_at_or_after_t() {
    let n = 40_000;
    let base = market(5, n, i64::MAX, 0);
    let t_cut = base.ts[0] + 3000 * NS_S;
    let pa = pass_of(market(5, n, i64::MAX, 0));
    let pb = pass_of(market(5, n, t_cut, 99));
    let ka = pa.dec.t.iter().filter(|&&x| x < t_cut).count();
    let kb = pb.dec.t.iter().filter(|&&x| x < t_cut).count();
    assert!(ka > 50, "too few decisions: {ka}");
    assert_eq!(ka, kb);
    for d in 0..ka {
        assert_eq!(pa.dec.t[d], pb.dec.t[d]);
        assert_eq!(pa.dec.etype[d], pb.dec.etype[d]);
        for j in 0..NF {
            let (x, y) = (pa.dec.feat[d * NF + j], pb.dec.feat[d * NF + j]);
            assert!(
                x.to_bits() == y.to_bits(),
                "decision {d} feature {j}: {x} vs {y}"
            );
        }
    }
    // and the streams do differ after the cut
    assert!(pa.mk.tr_px.len() == pb.mk.tr_px.len() && pa.mk.tr_px != pb.mk.tr_px);
}

#[test]
fn rl_policy_ignores_everything_at_or_after_t() {
    use super::rl::{run_arm, ArmCfg};
    use super::runs::Ctx;
    let n = 40_000;
    let t_cut = market(5, 2, i64::MAX, 0).ts[0] + 3000 * NS_S;
    let pa = pass_of(market(5, n, i64::MAX, 0));
    let pb = pass_of(market(5, n, t_cut, 99));
    let go = |p: &Pass| {
        let w1 = p.mk.tr_ts[p.mk.tr_ts.len() - 1];
        let mut ctx = Ctx::new(&p.mk, &p.dec, w1);
        ctx.fill_template(frame_a().tmpl, 2);
        let t0 = p.dec.t[20];
        let starts: Vec<(usize, i64)> = (0..6)
            .map(|k| {
                let ts = t0 + k * 5 * NS_MIN;
                (p.dec.t.partition_point(|&x| x < ts), ts)
            })
            .collect();
        let cfg = ArmCfg {
            c: None,
            seed: 965,
            placebo: false,
            death: 300.0,
            threads: 2,
            thirds: [i64::MAX; 2],
            round_every: 10,
            round_gap_ns: 0,
        };
        let ao = run_arm(&ctx, &starts, &cfg);
        (
            ao.rounds,
            ao.entries
                .iter()
                .map(|v| {
                    v.iter()
                        .filter(|(d, _)| p.dec.t[*d as usize] < t_cut)
                        .copied()
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
        )
    };
    let (ra, ea) = go(&pa);
    let (_, eb) = go(&pb);
    assert!(ra > 3, "rounds {ra}");
    assert!(
        ea.iter().map(|v| v.len()).sum::<usize>() > 5,
        "too few RL entries before the cut"
    );
    assert_eq!(ea, eb);
}

#[test]
fn trade_at_t_sees_the_book_before_the_diff_at_t() {
    // amendment 6: a diff stamped T already contains the trades at T; the trade must see the book before it
    let mut h = Hour::default();
    let q = 100 * 100_000_000;
    push(&mut h, NS_S, K_SNAP, 1, 999 * STEP, q, 10, -1);
    push(&mut h, NS_S, K_SNAP, -1, 1001 * STEP, q, 10, -1);
    push(&mut h, NS_S, K_SNAP, -1, 1002 * STEP, q, 10, -1);
    // file order: the diff that removes 1001 first, then the buy that consumed it, both at T = 2 s
    push(&mut h, 2 * NS_S, K_DIFF, -1, 1001 * STEP, 0, 11, 10);
    push(&mut h, 2 * NS_S, K_TRADE, 1, 1001 * STEP, q, 0, 0);
    push(&mut h, 3 * NS_S, K_TRADE, 1, 1002 * STEP, q / 2, 0, 0);
    // a source row with price 0 and quantity 0 is dropped (it would be a print far through every level)
    push(&mut h, 4 * NS_S, K_TRADE, -1, 0, 0, 0, 0);
    let p = pass_of(h);
    assert_eq!(p.bad_trades, 1);
    assert_eq!(p.mk.tr_px.len(), 2);
    assert_eq!(p.top_check, [2, 0, 0]);
    // the first order closed on the book before the 3 s trade: real VWAP = walk VWAP
    assert_eq!(p.fill_bias[0][0], 1.0);
    assert!(p.fill_bias[0][1].abs() < 1e-9, "{:?}", p.fill_bias);
}

#[test]
fn replay_subsample_matches_the_python_fit_subsample() {
    // keep_mask(40) in tools/pump/tk965_fit.py
    let kept: Vec<usize> = (0..40).filter(|&d| super::rl::keep_old(d)).collect();
    assert_eq!(kept, vec![0, 4, 6, 7, 12, 13, 27, 34, 38]);
}

// ---- pass cache and pipelined pass (TK-965 speed-up) ----

fn bits32(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn bits64(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Every field of the market, the decisions and the counters equal (floats bit for bit).
fn assert_pass_eq(a: &Pass, b: &Pass) {
    let (m, n) = (&a.mk, &b.mk);
    assert_eq!(m.tr_ts, n.tr_ts);
    assert_eq!(m.tr_px, n.tr_px);
    assert_eq!(m.tr_buy, n.tr_buy);
    assert_eq!(bits64(&m.tr_usd), bits64(&n.tr_usd));
    assert_eq!(bits64(&m.cum_usd), bits64(&n.cum_usd));
    assert_eq!(bits64(&m.cum_buy), bits64(&n.cum_buy));
    assert_eq!(m.b_ts, n.b_ts);
    assert_eq!(m.b_lad, n.b_lad);
    assert_eq!(m.lad_start, n.lad_start);
    assert_eq!(m.lad_na, n.lad_na);
    assert_eq!(m.lad, n.lad);
    assert_eq!(m.mk_ts, n.mk_ts);
    assert_eq!(m.mk_px, n.mk_px);
    assert_eq!(m.msec_hi, n.msec_hi);
    assert_eq!(m.msec_lo, n.msec_lo);
    assert_eq!(m.mst_hi, n.mst_hi);
    assert_eq!(m.mst_lo, n.mst_lo);
    assert_eq!(m.g0, n.g0);
    assert_eq!(bits32(&m.g_depth1), bits32(&n.g_depth1));
    assert_eq!(bits64(&m.g_depth_cum), bits64(&n.g_depth_cum));
    assert_eq!(m.funding.len(), n.funding.len());
    for (x, y) in m.funding.iter().zip(&n.funding) {
        assert_eq!((x.0, x.1.to_bits()), (y.0, y.1.to_bits()));
    }
    assert_eq!(m.sec0, n.sec0);
    assert_eq!(m.sec_first, n.sec_first);
    assert_eq!(m.sec_hi, n.sec_hi);
    assert_eq!(m.sec_lo, n.sec_lo);
    assert_eq!(m.st_hi, n.st_hi);
    assert_eq!(m.st_lo, n.st_lo);
    assert_eq!(a.dec.t, b.dec.t);
    assert_eq!(a.dec.etype, b.dec.etype);
    assert_eq!(bits32(&a.dec.feat), bits32(&b.dec.feat));
    assert_eq!(bits32(&a.dec.sigma5), bits32(&b.dec.sigma5));
    assert_eq!(a.dec.event_counts, b.dec.event_counts);
    assert_eq!(a.late, b.late);
    assert_eq!(a.top_check, b.top_check);
    for k in 0..3 {
        assert_eq!(bits64(&a.fill_bias[k]), bits64(&b.fill_bias[k]));
    }
    assert_eq!(a.fill_bias_skip, b.fill_bias_skip);
    assert_eq!(a.bad_trades, b.bad_trades);
    assert_eq!(
        (a.book.breaks, a.book.crossed, a.book.snaps),
        (b.book.breaks, b.book.crossed, b.book.snaps)
    );
}

fn tmp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("tk965-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp dir");
    d
}

fn write_evc(path: &std::path::Path, h: &Hour) {
    let mut raw = b"EVC1".to_vec();
    raw.extend_from_slice(&(h.len() as u64).to_le_bytes());
    for c in [
        &h.ts, &h.ex, &h.kind, &h.side, &h.px, &h.qty, &h.u, &h.pu, &h.aux, &h.aux2,
    ] {
        for x in c {
            raw.extend_from_slice(&x.to_le_bytes());
        }
    }
    std::fs::write(path, zstd::encode_all(&raw[..], 1).expect("zstd")).expect("write");
}

fn rows(h: &Hour, r: std::ops::Range<usize>) -> Hour {
    let mut o = Hour::default();
    o.ts.extend_from_slice(&h.ts[r.clone()]);
    o.ex.extend_from_slice(&h.ex[r.clone()]);
    o.kind.extend_from_slice(&h.kind[r.clone()]);
    o.side.extend_from_slice(&h.side[r.clone()]);
    o.px.extend_from_slice(&h.px[r.clone()]);
    o.qty.extend_from_slice(&h.qty[r.clone()]);
    o.u.extend_from_slice(&h.u[r.clone()]);
    o.pu.extend_from_slice(&h.pu[r.clone()]);
    o.aux.extend_from_slice(&h.aux[r.clone()]);
    o.aux2.extend_from_slice(&h.aux2[r]);
    o
}

fn cfg_for(t0: i64) -> Cfg {
    Cfg {
        w0_ns: t0 + 10 * NS_MIN,
        w1_ns: t0 + 10_000 * NS_MIN,
        step_e8: STEP,
        n_levels: NLV,
    }
}

#[test]
fn pass_cache_roundtrip_is_bit_identical() {
    let p = pass_of(market(11, 40_000, i64::MAX, 0));
    assert!(p.dec.t.len() > 50 && !p.mk.lad_na.is_empty());
    let dir = tmp_dir("cache");
    let path = dir.join("pass.bin");
    super::cache::save(&path, "key-a", &p).expect("save");
    let t0 = p.mk.tr_ts[0];
    // a different key (or a missing file) means recompute
    assert!(super::cache::load(&path, "key-b", cfg_for(t0))
        .expect("load")
        .is_none());
    assert!(
        super::cache::load(&dir.join("none.bin"), "key-a", cfg_for(t0))
            .expect("load")
            .is_none()
    );
    let q = super::cache::load(&path, "key-a", cfg_for(t0))
        .expect("load")
        .expect("hit");
    assert_pass_eq(&p, &q);
    // labels from the loaded pass equal the labels of the computed one
    let tps = templates();
    for d in (0..p.dec.t.len()).step_by(7) {
        for k in (0..tps.len()).step_by(11) {
            for s in [1, -1] {
                let sg = p.dec.sigma5[d] as f64;
                let a = simulate(&p.mk, p.dec.t[d], s, sg, &tps[k], UNIT_USD);
                let b = simulate(&q.mk, q.dec.t[d], s, sg, &tps[k], UNIT_USD);
                assert_eq!(
                    format!("{a:?}"),
                    format!("{b:?}"),
                    "decision {d} template {k}"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pipelined_run_dir_matches_the_serial_pass() {
    // three files; the tail of the first two arrives in the next file (later receive time, earlier exchange time than
    // the rows held back), so the held-back rows are merged with the next file
    let h = market(12, 40_000, i64::MAX, 0);
    let n = h.len();
    let (c1, c2) = (n / 2, n * 4 / 5);
    let blk = 3_000;
    let dir = tmp_dir("pipe");
    let parts = [
        rows(&h, 0..c1 - blk),
        {
            let mut x = rows(&h, c1 - blk..c1);
            x.append(&rows(&h, c1..c2 - blk));
            x
        },
        {
            let mut x = rows(&h, c2 - blk..c2);
            x.append(&rows(&h, c2..n));
            x
        },
    ];
    for (k, x) in parts.iter().enumerate() {
        write_evc(&dir.join(format!("2023-11-14-{:02}.evc.zst", 22 + k)), x);
    }
    let t0 = h.ts[0];
    let mut a = Pass::new(cfg_for(t0));
    a.run_dir_serial(&dir).expect("serial");
    for w in ["1", "3"] {
        std::env::set_var("PUMP_PASS_WORKERS", w);
        let mut b = Pass::new(cfg_for(t0));
        b.run_dir(&dir).expect("pipelined");
        assert_pass_eq(&a, &b);
    }
    assert!(a.dec.t.len() > 50);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dense_book_scans_match_plain_loops() {
    let mut r = Rng(77);
    let mut b = DenseBook::new(STEP, NLV);
    b.begin(true, 1, -1);
    for _ in 0..300 {
        let l = 900 + r.below(200) as i64;
        let q = (1 + r.below(900) as i64) * 1_000_000;
        // bids below 1000, asks from 1000 up
        b.set(l < 1000, l * STEP, q);
    }
    b.end();
    let mut u = 1;
    for step in 0..3000 {
        u += 1;
        b.begin(false, u, u - 1);
        for _ in 0..1 + r.below(4) {
            let bid = r.below(2) == 1;
            let l = if bid {
                900 + r.below(100) as i64
            } else {
                1000 + r.below(100) as i64
            };
            let q = if r.below(3) == 0 {
                0
            } else {
                (1 + r.below(900) as i64) * 1_000_000
            };
            b.set(bid, l * STEP, q);
        }
        b.end();
        if !b.ready() {
            continue;
        }
        let (bb, ba) = (b.best_bid_e8() / STEP, b.best_ask_e8() / STEP);
        // best prices against a plain scan
        let nb = (0..NLV as i64)
            .rev()
            .find(|&l| b.qty_at(true, l * STEP) > 0);
        let na = (0..NLV as i64).find(|&l| b.qty_at(false, l * STEP) > 0);
        assert_eq!((Some(bb), Some(ba)), (nb, na), "step {step}");
        // depth within ±1 % against the plain loops
        let mid = b.mid_e8();
        let (lo, hi) = (
            ((mid * 0.99) / STEP as f64).ceil() as i64,
            ((mid * 1.01) / STEP as f64).floor() as i64,
        );
        let (mut bu, mut au) = (0.0f64, 0.0f64);
        let mut l = bb;
        while l >= lo.max(0) {
            let q = b.qty_at(true, l * STEP);
            if q > 0 {
                bu += (l * STEP) as f64 * 1e-8 * q as f64 * 1e-8;
            }
            l -= 1;
        }
        let mut l = ba;
        while l <= hi.min(NLV as i64 - 1) {
            let q = b.qty_at(false, l * STEP);
            if q > 0 {
                au += (l * STEP) as f64 * 1e-8 * q as f64 * 1e-8;
            }
            l += 1;
        }
        let d = b.depth(0.01);
        assert_eq!(
            (d.bid_usd.to_bits(), d.ask_usd.to_bits()),
            (bu.to_bits(), au.to_bits())
        );
        // median level notional against a sort
        let mut v = Vec::new();
        for l in lo.max(0)..=hi.min(NLV as i64 - 1) {
            for bid in [true, false] {
                let q = b.qty_at(bid, l * STEP);
                if q > 0 {
                    v.push((l * STEP) as f64 * 1e-8 * q as f64 * 1e-8);
                }
            }
        }
        v.sort_by(|x, y| x.total_cmp(y));
        let want = if v.is_empty() { 0.0 } else { v[v.len() / 2] };
        let mut sc = Vec::new();
        assert_eq!(b.level_median(lo, hi, &mut sc).to_bits(), want.to_bits());
    }
}

#[test]
fn radix_sort_matches_the_comparison_sort() {
    let mut r = Rng(5);
    let mut h = market(21, 3_000, i64::MAX, 0);
    // exchange times jittered by up to ±50 ms, ties on purpose (coarse jitter), mixed kinds
    for i in 0..h.len() {
        let j = (r.below(11) as i64 - 5) * 10_000_000;
        h.ex[i] += j;
        h.aux[i] = i as i64; // row id: the sorted order must keep file order within equal keys
    }
    let mut a = h.clone();
    a.sort_by_ex();
    let mut b = h.clone();
    b.sort_by_ex_radix(&mut Default::default());
    assert_eq!(a.ex, b.ex);
    assert_eq!(a.aux, b.aux);
    assert_eq!(a.kind, b.kind);
    assert_eq!(a.px, b.px);
    // an already sorted hour is left alone
    let mut c = a.clone();
    c.sort_by_ex_radix(&mut Default::default());
    assert_eq!(a.aux, c.aux);
}

// ---- market labels (amendment 8 §1) ----

const ML_T0: i64 = 1_700_000_000 * NS_S;
const ML_SG: f32 = 0.015625; // σ5 = 1/64 (exact in f32): 1 σ = 15.625 ticks at p0 = 1000 ticks

/// A market with only trades (ts, price in ticks) and a one-level book (ask 1001, bid 999 ticks → mid 1000) or none.
fn ml_market(trades: &[(i64, i64)], book: bool) -> Market {
    let mut m = Market::default();
    for &(ts, px) in trades {
        m.tr_ts.push(ts);
        m.tr_px.push(px * STEP);
    }
    if book {
        m.b_ts = vec![0];
        m.b_lad = vec![0];
        m.lad_start = vec![0, 2];
        m.lad_na = vec![1];
        m.lad = vec![[(1001 * STEP) as f32, 1.0], [(999 * STEP) as f32, 1.0]];
    }
    m.build_sec_index();
    m
}

/// Seconds (f64) after ML_T0 → ns.
fn at(sec: f64) -> i64 {
    ML_T0 + (sec * 1e9) as i64
}

fn sigma_units(px: f64, p0: f64) -> f32 {
    ((px / p0 - 1.0) / ML_SG as f64) as f32
}

#[test]
fn mlabel_swing_on_a_hand_made_path() {
    // up: counter-excursion within 1 σ, break up, run to 1040, pull back
    let path = [
        (1.0, 995),
        (2.0, 1005),
        (3.0, 1017), // ≥ 1000 + 15.625: the up side starts
        (4.0, 1030),
        (5.0, 1040), // extreme
        (6.0, 1030),
        (7.0, 1022), // ≤ 1040 − 15.625 = 1024.375: S_1 reverses here
        (8.0, 1015),
        (9.0, 1005), // ≤ 1040 − 31.25 = 1008.75: S_2 reverses here
        (10.0, 990),
        (11.0, 1065), // ≥ 1000 + 62.5: S_4 starts and never reverses
    ];
    let tr: Vec<(i64, i64)> = path.iter().map(|&(s, p)| (at(s), p)).collect();
    let m = ml_market(&tr, true);
    let (row, _) = labels_at(&m, at(0.5), None, ML_SG, at(100.0));
    assert!(
        (row[8].0 - sigma_units(1040.0, 1000.0)).abs() < 1e-5,
        "{:?}",
        row[8]
    );
    assert_eq!(row[8].1, at(7.0));
    assert!(
        (row[9].0 - sigma_units(1040.0, 1000.0)).abs() < 1e-5,
        "{:?}",
        row[9]
    );
    assert_eq!(row[9].1, at(9.0));
    assert!(row[10].0.is_nan() && row[10].1 == NO_CLOSE, "{:?}", row[10]);
    // down: mirror
    let path = [
        (1.0, 1005),
        (2.0, 995),
        (3.0, 982), // ≤ 1000 − 15.625
        (4.0, 970),
        (5.0, 960), // extreme
        (6.0, 970), // < 960 + 15.625 = 975.625: no reversal yet
        (7.0, 976), // ≥ 975.625
    ];
    let tr: Vec<(i64, i64)> = path.iter().map(|&(s, p)| (at(s), p)).collect();
    let m = ml_market(&tr, true);
    let (row, _) = labels_at(&m, at(0.5), None, ML_SG, at(100.0));
    assert!(
        (row[8].0 - sigma_units(960.0, 1000.0)).abs() < 1e-5,
        "{:?}",
        row[8]
    );
    assert!(row[8].0 < 0.0);
    assert_eq!(row[8].1, at(7.0));
    // a clean break with no pull-back by the horizon is censored, not a zero swing
    let tr: Vec<(i64, i64)> = (1..=20).map(|k| (at(k as f64), 1000 + 3 * k)).collect();
    let m = ml_market(&tr, true);
    let (row, _) = labels_at(&m, at(0.5), None, ML_SG, at(100.0));
    assert!(row[8].0.is_nan() && row[8].1 == NO_CLOSE);
}

#[test]
fn mlabel_windows_are_exact_at_the_edge_seconds() {
    let t = at(0.5);
    let te = t + 5 * NS_MIN;
    let mut tr = vec![
        (t, 1300),       // at t: not in (t, ..]
        (at(0.9), 1050), // the maximum, in the partial first second
        (at(40.0), 1010),
        (at(100.0), 990),
        (te - 300_000_000, 950), // the minimum, in the partial last second (300.2 s)
        (te, 955),               // at te: inside; the last trade of the window
        (te + 1, 2000),          // after the close: not in the label
        (te + NS_S, 100),
    ];
    tr.sort();
    let m = ml_market(&tr, true);
    let tn = at(3.0);
    let (row, fl) = labels_at(&m, t, Some(tn), ML_SG, te + 10 * NS_S);
    assert_eq!(fl, 0);
    let f = |px: f64| sigma_units(px, 1000.0);
    assert_eq!(row[0], (f(1050.0), te));
    assert_eq!(row[1], (-f(950.0), te)); // D = 1 − min / p0 = −(min / p0 − 1)
    assert_eq!(row[6], (f(955.0), te));
    // the 60-min labels close after the horizon: censored
    for k in [2, 3, 7] {
        assert!(row[k].0.is_nan() && row[k].1 == NO_CLOSE, "{k}");
    }
    // (t, t_{d+1}]: only the 1050 print
    assert_eq!(row[4], (f(1050.0), tn));
    assert_eq!(row[5], (-f(1050.0), tn));
    // no trade before the next decision: 0 and flagged
    let (row, fl) = labels_at(&m, at(41.0), Some(at(50.0)), ML_SG, te + 10 * NS_S);
    assert_eq!(fl & mlabel::F_ND_EMPTY, mlabel::F_ND_EMPTY);
    assert_eq!((row[4].0, row[5].0), (0.0, 0.0));
    // the last decision has no next one: censored
    let (row, _) = labels_at(&m, t, None, ML_SG, te + 10 * NS_S);
    assert!(row[4].0.is_nan() && row[4].1 == NO_CLOSE);
}

/// Trade-by-trade reference of `labels_at` (no sparse tables, no skipping).
fn naive_labels(m: &Market, t: i64, tn: Option<i64>, sigma5: f32, hz: i64, p0: f64) -> Row {
    let sg = (sigma5 as f64).max(super::label::R_FLOOR);
    let mut out: Row = [(f32::NAN, NO_CLOSE); N_ML];
    let win = |a: i64, b: i64| {
        let (mut hi, mut lo, mut any) = (i64::MIN, i64::MAX, false);
        for (&ts, &px) in m.tr_ts.iter().zip(&m.tr_px) {
            if ts > a && ts <= b {
                hi = hi.max(px);
                lo = lo.min(px);
                any = true;
            }
        }
        if any {
            (
                ((hi as f64 / p0 - 1.0) / sg) as f32,
                ((1.0 - lo as f64 / p0) / sg) as f32,
            )
        } else {
            (0.0, 0.0)
        }
    };
    for (u, d, r, h) in [(0, 1, 6, 5 * NS_MIN), (2, 3, 7, 60 * NS_MIN)] {
        if t + h <= hz {
            let (uu, dd) = win(t, t + h);
            out[u] = (uu, t + h);
            out[d] = (dd, t + h);
            if let Some(i) = m.tr_ts.iter().rposition(|&x| x <= t + h) {
                out[r] = (((m.tr_px[i] as f64 / p0 - 1.0) / sg) as f32, t + h);
            }
        }
    }
    if let Some(tn) = tn.filter(|&x| x <= hz) {
        let (uu, dd) = win(t, tn);
        out[4] = (uu, tn);
        out[5] = (dd, tn);
    }
    for (idx, k) in [(8usize, 1.0f64), (9, 2.0), (10, 4.0)] {
        let dist = k * sg * p0;
        let (mut dir, mut ext) = (0i8, p0);
        for (&ts, &px) in m.tr_ts.iter().zip(&m.tr_px) {
            if ts <= t || ts > hz {
                continue;
            }
            let p = px as f64;
            let done = match dir {
                0 => {
                    if p >= p0 + dist {
                        dir = 1;
                        ext = p;
                    } else if p <= p0 - dist {
                        dir = -1;
                        ext = p;
                    }
                    false
                }
                1 => {
                    if p > ext {
                        ext = p;
                        false
                    } else {
                        p <= ext - dist
                    }
                }
                _ => {
                    if p < ext {
                        ext = p;
                        false
                    } else {
                        p >= ext + dist
                    }
                }
            };
            if done {
                out[idx] = (((ext / p0 - 1.0) / sg) as f32, ts);
                break;
            }
        }
    }
    out
}

/// Random trades: dense bursts, gaps of tens of seconds, a random walk in ticks.
fn ml_random_trades(seed: u64, n: usize) -> Vec<(i64, i64)> {
    let mut r = Rng(seed);
    let (mut ts, mut px) = (ML_T0, 1000i64);
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        let g = match r.below(10) {
            0 => r.below(90_000_000_000),
            1..=3 => r.below(2_500_000_000),
            _ => r.below(40_000_000),
        };
        ts += g as i64 + 1;
        px += r.below(9) as i64 - 4;
        v.push((ts, px));
    }
    v
}

#[test]
fn mlabel_matches_the_trade_by_trade_reference() {
    let mut compared = 0;
    for seed in 0..6u64 {
        let tr = ml_random_trades(100 + seed, 6_000);
        let last = tr.last().expect("trades").0;
        let book = seed % 2 == 0; // odd seeds: unverified book → p0 = last trade before t
        let m = ml_market(&tr, book);
        let mut r = Rng(7 + seed);
        for _ in 0..60 {
            let t = ML_T0 + (r.unif() * (last - ML_T0) as f64) as i64;
            let tn = (r.below(4) != 0).then(|| t + r.below(70_000_000_000) as i64 + 1);
            let sg = [0.0f32, 0.001, 0.004, 0.015625, 0.03][r.below(5)];
            let hz = if r.below(3) == 0 {
                t + 20 * NS_MIN
            } else {
                last
            };
            let hz = hz.min(last);
            let (row, fl) = labels_at(&m, t, tn, sg, hz);
            let p0 = if book {
                1000.0 * STEP as f64
            } else {
                m.px_before(t) as f64
            };
            if p0 <= 0.0 {
                assert_eq!(fl & mlabel::F_NO_PRICE, mlabel::F_NO_PRICE);
                continue;
            }
            let want = naive_labels(&m, t, tn, sg, hz, p0);
            for k in 0..N_ML {
                assert_eq!(row[k].1, want[k].1, "seed {seed} label {k} close at t {t}");
                assert!(
                    row[k].0 == want[k].0 || (row[k].0.is_nan() && want[k].0.is_nan()),
                    "seed {seed} label {k}: {} vs {}",
                    row[k].0,
                    want[k].0
                );
                compared += (row[k].1 != NO_CLOSE) as usize;
            }
        }
    }
    assert!(compared > 1_500, "{compared}");
}

#[test]
fn mlabel_range_extremes_match_a_scan() {
    let tr = ml_random_trades(3, 5_000);
    let m = ml_market(&tr, false);
    let mut r = Rng(11);
    for _ in 0..400 {
        let i = r.below(tr.len());
        let j = i + r.below(tr.len() - i + 1);
        let (hi, lo) = mlabel::range_hi_lo(&m, i, j);
        let (mut h, mut l) = (i64::MIN, i64::MAX);
        for k in i..j {
            h = h.max(m.tr_px[k]);
            l = l.min(m.tr_px[k]);
        }
        assert_eq!((hi, lo), (h, l), "range {i}..{j}");
    }
}

#[test]
fn mlabel_close_after_the_horizon_is_censored_and_unusable() {
    let tr = ml_random_trades(5, 3_000);
    let m = ml_market(&tr, true);
    let t = at(100.0);
    // horizon 4 min after t: the 5-min labels close after it
    let (row, _) = labels_at(&m, t, None, ML_SG, t + 4 * NS_MIN);
    for k in [0, 1, 6] {
        assert!(row[k].0.is_nan() && row[k].1 == NO_CLOSE, "{k}");
        assert!(!usable(row[k].1, i64::MAX));
    }
    // with a long horizon the label is there, and usable only strictly after its close
    let (row, _) = labels_at(&m, t, None, ML_SG, t + 400 * NS_MIN);
    assert_eq!(row[0].1, t + 5 * NS_MIN);
    assert!(row[0].0.is_finite());
    assert!(!usable(row[0].1, t + 5 * NS_MIN));
    assert!(usable(row[0].1, t + 5 * NS_MIN + 1));
    // a swing closes at its reversal print, after t
    for k in [8, 9, 10] {
        assert!(row[k].1 > t);
    }
}

#[test]
fn mlabel_noise_after_the_close_does_not_change_the_label() {
    let tr = ml_random_trades(9, 5_000);
    let last = tr.last().expect("trades").0;
    let m = ml_market(&tr, true);
    let mut r = Rng(13);
    let mut checked = 0;
    for _ in 0..40 {
        let t = ML_T0 + (r.unif() * (last - ML_T0) as f64 * 0.8) as i64;
        let tn = Some(t + 30 * NS_S);
        let (row, _) = labels_at(&m, t, tn, ML_SG, last);
        for k in 0..N_ML {
            let c = row[k].1;
            if c == NO_CLOSE {
                continue;
            }
            // every trade strictly after the close replaced by noise
            let noisy: Vec<(i64, i64)> = tr
                .iter()
                .map(|&(ts, px)| {
                    if ts > c {
                        (ts, 400 + (ts / 997) % 1200)
                    } else {
                        (ts, px)
                    }
                })
                .collect();
            let m2 = ml_market(&noisy, true);
            let (row2, _) = labels_at(&m2, t, tn, ML_SG, last);
            assert_eq!(row2[k].1, c, "label {k}");
            assert_eq!(row2[k].0.to_bits(), row[k].0.to_bits(), "label {k} t {t}");
            checked += 1;
        }
    }
    assert!(checked > 150, "{checked}");
}

#[test]
fn mlabel_file_layout() {
    let o = mlabel::MLabels {
        n: 3,
        val: (0..N_ML).map(|k| vec![k as f32, f32::NAN, 2.0]).collect(),
        close: (0..N_ML).map(|k| vec![k as i64, i64::MAX, 5]).collect(),
        flags: vec![0, 1, 2],
    };
    let dir = tmp_dir("mlb");
    let p = dir.join("mlabels.bin");
    super::io::write_mlabels(&p, &o).expect("write");
    let b = std::fs::read(&p).expect("read");
    assert_eq!(&b[..4], b"MLB1");
    assert_eq!(u64::from_le_bytes(b[8..16].try_into().expect("8")), 3);
    assert_eq!(
        u64::from_le_bytes(b[16..24].try_into().expect("8")),
        N_ML as u64
    );
    assert_eq!(b.len(), 24 + 8 * N_ML * 3 + 4 * N_ML * 3 + 3);
    // label 2, decision 1: close i64::MAX at 24 + 8·(2·3 + 1); value NaN at 24 + 8·N_ML·3 + 4·(2·3 + 1)
    let c = 24 + 8 * 7;
    assert_eq!(
        i64::from_le_bytes(b[c..c + 8].try_into().expect("8")),
        i64::MAX
    );
    let v = 24 + 8 * N_ML * 3 + 4 * 7;
    assert!(f32::from_le_bytes(b[v..v + 4].try_into().expect("4")).is_nan());
}

#[test]
fn mlabel_compute_divides_by_the_sigma5_of_the_decision() {
    // two decisions at the same instant with sigma5 1/64 and 1/32: every label of the second is exactly half of the first;
    // a third decision 1 s later has its own sigma5 (not the sigma5 of the first / of any fit time)
    let mut tr = vec![
        (at(1.0), 1010),
        (at(2.0), 1040),
        (at(3.0), 990),
        (at(100.0), 1020),
        (at(4000.0), 1000),
    ];
    tr.sort();
    let m = ml_market(&tr, true);
    let dec = super::pass::Decisions {
        t: vec![at(0.5), at(0.5), at(1.5)],
        sigma5: vec![0.015625, 0.03125, 0.0078125],
        ..Default::default()
    };
    let o = mlabel::compute(&m, &dec, at(5000.0), 1);
    for k in [0usize, 1, 2, 3, 6, 7, 8, 9] {
        let (a, b) = (o.val[k][0], o.val[k][1]);
        if a.is_finite() && b.is_finite() {
            assert_eq!(a, 2.0 * b, "label {k}: sigma5 of the decision");
        }
    }
    // U_5m of decision 0: max 1040 over (t, t + 5 min], p0 = 1000, sigma 1/64
    assert!((o.val[0][0] - 0.04 * 64.0).abs() < 1e-5, "{}", o.val[0][0]);
    assert!((o.val[0][1] - 0.04 * 32.0).abs() < 1e-5);
    // decision 2: the same maximum, sigma5 1/128 (above the 20 bps floor)
    assert!((o.val[0][2] - 0.04 * 128.0).abs() < 1e-4, "{}", o.val[0][2]);
}
