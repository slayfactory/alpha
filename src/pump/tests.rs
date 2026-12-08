//! TK-965 engine tests: book chain / walk, first-touch index, past percentiles, template fills (maker limits strictly
//! through, stop-market at + 4 ms), the label time guard and the noise-after-t test (decisions at t are identical when
//! every event ≥ t is replaced by noise).

use super::book::DenseBook;
use super::evc::{Hour, K_DIFF, K_MARK, K_SNAP, K_TRADE};
use super::label::{
    simulate, templates, Entry, Exit, Template, FEE, FEE_MAKER, KIND_STOP, KIND_TAKE, LAT_NS,
    UNIT_USD,
};
use super::pass::{Cfg, Pass, NF, NS_MIN, NS_S};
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

// ---- own GBM (gbm.rs / fit.rs) ----

mod gbm_tests {
    use super::super::fit::{permuted, run_model, schedule, Dec, Lab, GAP_NS, K0};
    use super::super::gbm::{Binner, Fitter, Matrix, Params, STRIDE};
    use super::Rng;

    fn synth(m: usize, seed: u64) -> (Vec<Vec<f32>>, Vec<f32>) {
        let mut r = Rng(seed);
        let mut cols = vec![Vec::new(); 5];
        let mut y = Vec::new();
        for _ in 0..m {
            let f0 = r.unif() as f32;
            let nan1 = r.unif() < 0.2;
            let f1 = if nan1 { f32::NAN } else { r.unif() as f32 };
            let f2 = (r.below(6)) as f32;
            let f3 = (r.unif() * 100.0 - 50.0) as f32;
            let f4 = r.unif() as f32;
            let sig = 2.0 * f32::from(f0 > 0.6) + f32::from(nan1) + 0.5 * f32::from(f2 >= 3.0);
            y.push(sig + 0.5 * (r.unif() as f32 - 0.5));
            for (c, v) in cols.iter_mut().zip([f0, f1, f2, f3, f4]) {
                c.push(v);
            }
        }
        (cols, y)
    }

    fn matrix(bn: &Binner, cols: &[Vec<f32>], m: usize) -> Matrix {
        let nf = cols.len();
        let mut rb = vec![0u8; m * STRIDE];
        let mut x = vec![0f32; nf];
        for q in 0..m {
            for f in 0..nf {
                x[f] = cols[f][q];
            }
            bn.bin_row(&x, &mut rb[q * STRIDE..q * STRIDE + nf]);
        }
        Matrix::from_rows(rb, m, nf)
    }

    #[test]
    fn binning_zero_nan_and_order() {
        let mut v: Vec<f32> = (0..200).map(|i| (i as f32 - 100.0) / 10.0).collect();
        v.extend([f32::NAN; 10]);
        let m = super::super::gbm::find_bins(&v);
        assert!(m.used);
        let nb = m.nan_bin.expect("nan bin");
        assert_eq!(m.bin(f32::NAN), nb);
        let mut last = 0;
        for i in 0..200 {
            let b = m.bin((i as f32 - 100.0) / 10.0);
            assert!(b >= last && b < nb);
            last = b;
        }
        // zero has its own bin
        let z = m.bin(0.0);
        assert_ne!(m.bin(-0.1), z);
        assert_ne!(m.bin(0.1), z);
        // no NaN in the sample: NaN is binned as zero
        let m2 = super::super::gbm::find_bins(&v[..200]);
        assert_eq!(m2.bin(f32::NAN), m2.bin(0.0));
        // a constant feature is trivial
        assert!(!super::super::gbm::find_bins(&[1.0; 200]).used);
    }

    #[test]
    fn root_split_matches_brute_force() {
        let m = 600;
        let (cols, y) = synth(m, 7);
        let bn = Binner::from_columns(&cols);
        let mx = matrix(&bn, &cols, m);
        let p = Params {
            trees: 1,
            leaves: 2,
            bag: 1.0,
            col: 1.0,
            lr: 1.0,
            ..Params::default()
        };
        let mut ft = Fitter::default();
        let model = ft.fit(&bn, &mx, &y, &p);
        assert_eq!(model.trees.len(), 1);
        let nd = model.trees[0].nodes[0];
        let init = y.iter().map(|&v| v as f64).sum::<f64>() / m as f64;
        let g: Vec<f64> = y.iter().map(|&v| (init - v as f64) as f32 as f64).collect();
        let tot: f64 = g.iter().sum();
        let gain_of = |f: usize, thr: u8, dl: bool| -> Option<f64> {
            let nanb = bn.maps[f].nan_bin;
            let (mut lg, mut lc) = (0.0, 0.0);
            for (q, &gq) in g.iter().enumerate() {
                let b = mx.rows[q * STRIDE + f];
                let left = if Some(b) == nanb { dl } else { b <= thr };
                if left {
                    lg += gq;
                    lc += 1.0;
                }
            }
            let rc = m as f64 - lc;
            if lc < 40.0 || rc < 40.0 {
                return None;
            }
            let rg = tot - lg;
            Some(lg * lg / (lc + 1.0) + rg * rg / (rc + 1.0) - tot * tot / (m as f64 + 1.0))
        };
        let mut best = f64::NEG_INFINITY;
        for &f in &bn.valid {
            for thr in 0..bn.maps[f].nbin as u8 {
                for dl in [true, false] {
                    if let Some(gn) = gain_of(f, thr, dl) {
                        best = best.max(gn);
                    }
                }
            }
        }
        let got = gain_of(nd.feat as usize, nd.thr, nd.dl).expect("legal split");
        assert!(
            (got - best).abs() < 1e-6 * best.abs(),
            "gain {got} vs brute {best}"
        );
        assert_eq!(nd.feat, 0, "the strong signal is feature 0");
    }

    #[test]
    fn boosting_learns_the_signal() {
        let m = 3000;
        let (cols, y) = synth(m, 11);
        let bn = Binner::from_columns(&cols);
        let mx = matrix(&bn, &cols, m);
        let p = Params {
            trees: 60,
            ..Params::default()
        };
        let mut ft = Fitter::default();
        let model = ft.fit(&bn, &mx, &y, &p);
        let mean = y.iter().map(|&v| v as f64).sum::<f64>() / m as f64;
        let var: f64 = y.iter().map(|&v| (v as f64 - mean).powi(2)).sum::<f64>() / m as f64;
        let mse: f64 = (0..m)
            .map(|q| {
                (model.predict(&mx.rows[q * STRIDE..q * STRIDE + STRIDE]) - y[q] as f64).powi(2)
            })
            .sum::<f64>()
            / m as f64;
        assert!(mse < 0.2 * var, "mse {mse} var {var}");
    }

    #[test]
    fn schedule_cadence() {
        let close: Vec<i64> = (0..2000).map(|i| i as i64 * 1_000_000_000).collect();
        let dec: Vec<i64> = (0..2000)
            .map(|i| i as i64 * 1_000_000_000 - 500_000_000)
            .collect();
        let s = schedule(&close, &dec);
        assert_eq!(s[0].t, close[K0 - 1] + 1);
        assert_eq!(s[0].m, K0);
        for w in s.windows(2) {
            assert!(w[1].t - w[0].t >= GAP_NS);
            assert!(w[1].m >= w[0].m + K0);
            assert_eq!(w[0].b, w[1].a);
        }
        assert_eq!(s.last().expect("fits").b, dec.len());
    }

    #[test]
    fn permuted_is_a_permutation() {
        let y: Vec<f32> = (0..100).map(|i| i as f32).collect();
        let mut p = permuted(&y, 3, 2);
        assert_ne!(p, y);
        p.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(p, y);
        assert_eq!(permuted(&y, 3, 2), permuted(&y, 3, 2));
    }

    /// Rows closed at or after T_r never enter the fit of T_r: changing their labels (and the features of decisions after
    /// T_r) leaves every earlier prediction bit-identical.
    #[test]
    fn fit_has_no_leak() {
        let n = 4000;
        let nf = 6;
        let mut r = Rng(5);
        let t: Vec<i64> = (0..n).map(|i| i as i64 * 2_000_000_000).collect();
        let last: Vec<i64> = t
            .iter()
            .map(|&x| x + (30.0 + 600.0 * r.unif()) as i64 * 1_000_000_000)
            .collect();
        let mk = |x: Vec<f32>, net: Vec<f32>| {
            (
                Dec {
                    n,
                    nf,
                    t: t.clone(),
                    x,
                },
                Lab {
                    net,
                    r: vec![1.0; n],
                    last: last.clone(),
                },
            )
        };
        let mut x = vec![0f32; n * nf];
        let mut net = vec![0f32; n];
        for i in 0..n {
            for f in 0..nf {
                x[i * nf + f] = r.unif() as f32;
            }
            net[i] = x[i * nf] * 2.0 + (r.unif() as f32 - 0.5);
        }
        let p = Params {
            trees: 12,
            ..Params::default()
        };
        let (d0, l0) = mk(x.clone(), net.clone());
        let o0 = run_model(0, &d0, &l0, &p, 8, &mut Fitter::default(), true);
        let t3 = o0.fits[3].0.t;
        let a3 = o0.fits[3].0.a;
        let (mut x2, mut net2) = (x.clone(), net.clone());
        for i in 0..n {
            if last[i] >= t3 {
                net2[i] = -net2[i] + 5.0;
            }
            if t[i] > t3 {
                for f in 0..nf {
                    x2[i * nf + f] = 1.0 - x2[i * nf + f];
                }
            }
        }
        let (d1, l1) = mk(x2, net2);
        let o1 = run_model(0, &d1, &l1, &p, 8, &mut Fitter::default(), true);
        assert!(a3 > 0);
        for i in 0..a3 {
            assert_eq!(o0.pred[i].to_bits(), o1.pred[i].to_bits(), "pred {i}");
            assert_eq!(o0.plac[i].to_bits(), o1.plac[i].to_bits(), "placebo {i}");
        }
        // and the later ones do change
        assert!((a3..n).any(|i| o0.pred[i].is_finite() && o0.pred[i] != o1.pred[i]));
    }
}
