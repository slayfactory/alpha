//! The MACD exit over the shared series (`MacdMemo`) against the print-by-print copy it replaced (`macd_ref`): every field of `Exit` and `Shape` by bits, on random tapes.

use super::macd::{
    macd_exit, macd_exit_memo, ExitKind, MacdCfg, MacdMemo, MacdMode, PosIn, SecondSet, Shape,
    RULE_G, RULE_P, RULE_R, RULE_T,
};
use super::walk::Exit;

const T0: i64 = 1_797_609_000_123;
const TICK: f64 = 0.01;

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *s >> 33
}

fn below(s: &mut u64, n: u64) -> usize {
    usize::try_from(lcg(s) % n).unwrap()
}

/// A random walk with dense runs, bursts of several prints a bar and, now and then, a hole longer than any warm-up here.
fn tape(s: &mut u64, n: usize) -> (Vec<i64>, Vec<f64>, Vec<bool>) {
    let gap = [3u64, 40, 150, 900][below(s, 4)];
    let (mut t, mut k) = (T0, 10_000i64);
    let (mut ts, mut ps, mut bm) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..n {
        t += i64::try_from(lcg(s) % gap).unwrap();
        if lcg(s).is_multiple_of(700) {
            t += 200_000;
        }
        k += i64::try_from(lcg(s) % 7).unwrap() - 3;
        ts.push(t);
        ps.push(f64::from(i32::try_from(k).unwrap()) * TICK);
        bm.push(lcg(s).is_multiple_of(2));
    }
    (ts, ps, bm)
}

fn exit_words(x: &Exit) -> [u64; 7] {
    let Exit {
        kx,
        kt,
        xp,
        how,
        net,
        mfe,
        mae,
        standing: _,
    } = *x;
    [
        u64::try_from(kx).unwrap(),
        u64::try_from(kt).unwrap(),
        xp.to_bits(),
        u64::from(how),
        net.to_bits(),
        mfe.to_bits(),
        mae.to_bits(),
    ]
}

fn shape_words(x: &Shape) -> [u64; 26] {
    let Shape {
        kind,
        bars,
        flips,
        silent,
        runs,
        runs1,
        flips_pm,
        t_sig,
        sig_close,
        hold_s,
        best_pb,
        capture,
        lag_pb_s,
        lag_fav_s,
        lag_adv_s,
        giveback_bps,
        stop_gap_ms,
        brk,
        brk_x1,
        brk_new,
        brk_bars,
        brk_s,
        brk_silent,
        brk_x_silent,
        p_entry_fav,
        p_nrun,
        hs: _,
        touch: _,
        halves: _,
        ev: _,
        stop_sent: _,
        loss_ms: _,
    } = *x;
    [
        u64::from(kind),
        u64::from(bars),
        u64::from(flips),
        u64::from(silent),
        u64::from(runs),
        u64::from(runs1),
        flips_pm.to_bits(),
        u64::try_from(t_sig).unwrap(),
        sig_close.to_bits(),
        hold_s.to_bits(),
        best_pb.to_bits(),
        capture.to_bits(),
        lag_pb_s.to_bits(),
        lag_fav_s.to_bits(),
        lag_adv_s.to_bits(),
        giveback_bps.to_bits(),
        stop_gap_ms.to_bits(),
        brk.to_bits(),
        brk_x1.to_bits(),
        brk_new.to_bits(),
        brk_bars.to_bits(),
        brk_s.to_bits(),
        brk_silent.to_bits(),
        brk_x_silent.to_bits(),
        p_entry_fav.to_bits(),
        p_nrun.to_bits(),
    ]
}

/// A few settings: the lots of one tape share the series of these, as the cells of a grid do.
fn cfgs(s: &mut u64) -> Vec<MacdCfg> {
    let sets = [(2u32, 39u32, 15u32), (5, 30, 9), (2, 6, 3)];
    let rules = [
        RULE_R,
        RULE_G,
        RULE_T,
        RULE_P,
        RULE_R | RULE_G,
        RULE_G | RULE_T,
        RULE_P | RULE_T,
    ];
    (0..24)
        .map(|i| {
            let (fast, slow, sig) = sets[below(s, 3)];
            let two = i % 3 == 0;
            let z = sets[below(s, 3)];
            let w = if lcg(s).is_multiple_of(2) { 100 } else { 250 };
            MacdCfg {
                mode: if lcg(s).is_multiple_of(2) {
                    MacdMode::Only
                } else {
                    MacdMode::OrTake
                },
                kind: match i {
                    22 => ExitKind::Timer,
                    23 => ExitKind::Low,
                    _ => ExitKind::Macd,
                },
                rule: if two { RULE_P } else { rules[below(s, 7)] },
                fast,
                slow,
                sig,
                skip: u32::try_from(below(s, 3)).unwrap(),
                off_ms: [0, 37][below(s, 2)],
                bar_ms: w,
                timer_k: 4,
                lat_ms: [-1, 0, 100][below(s, 3)],
                sig_delay_ms: [0, 0, 250, 1_000][below(s, 4)],
                slip: u32::try_from(below(s, 3)).unwrap(),
                intrabar: i == 21,
                second: two.then_some(SecondSet {
                    fast: z.0,
                    slow: z.1,
                    sig: z.2,
                    zero: lcg(s).is_multiple_of(2),
                }),
                ..MacdCfg::OFF
            }
        })
        .collect()
}

#[test]
fn the_shared_series_give_the_exit_and_shape_of_the_print_by_print_copy() {
    let mut s = 7u64;
    let (mut lots, mut signals, mut breaks) = (0, 0, 0);
    for _ in 0..60 {
        let n = 300 + below(&mut s, 6_000);
        let (t, p, bm) = tape(&mut s, n);
        let cfgs = cfgs(&mut s);
        // a few entries walked over and over, in mixed order, as the cells of a grid walk them
        let entries: Vec<usize> = (0..12).map(|_| below(&mut s, n as u64)).collect();
        let mut memo = MacdMemo::default();
        for _ in 0..400 {
            let cfg = cfgs[below(&mut s, cfgs.len() as u64)];
            let ie = entries[below(&mut s, 12)];
            let sd = if lcg(&mut s).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let kx = (ie + below(&mut s, 2_000)).min(n - 1);
            let stop = if lcg(&mut s).is_multiple_of(3) {
                p[ie] - sd * f64::from(u32::try_from(below(&mut s, 40)).unwrap()) * TICK
            } else {
                0.0
            };
            let pos = PosIn {
                t: &t,
                p: &p,
                ie,
                entry_p: p[ie],
                sd,
                lat: 4,
                tick: TICK,
                stop,
                arm_t: if lcg(&mut s).is_multiple_of(2) {
                    i64::MIN
                } else {
                    t[ie] + 500
                },
                bm: (lcg(&mut s).is_multiple_of(2)).then_some(bm.as_slice()),
            };
            let walked = Some(Exit {
                standing: None,
                kx,
                kt: kx,
                xp: p[kx],
                how: 0,
                net: 1.5,
                mfe: 2.0,
                mae: -3.0,
            });
            let want = super::macd_ref::macd_exit(&pos, &cfg, walked);
            let want = want.map(|(x, sh)| (exit_words(&x), shape_words(&sh)));
            for (name, got) in [
                (
                    "shared",
                    macd_exit_memo(&pos, &cfg, walked, Some(&mut memo)),
                ),
                ("plain", macd_exit(&pos, &cfg, walked)),
            ] {
                let got = got.map(|(x, sh)| (exit_words(&x), shape_words(&sh)));
                assert_eq!(got, want, "{name} ie {ie} sd {sd} kx {kx} {cfg:?}");
            }
            if let Some((_, sh)) = want {
                lots += 1;
                signals += usize::from(sh[0] != 0);
                breaks += usize::from(f64::from_bits(sh[17]).is_finite());
            }
        }
    }
    // the comparison saw the paths it is for
    assert!(lots > 20_000, "{lots}");
    assert!(signals > lots / 3, "{signals} of {lots}");
    assert!(breaks > 500, "{breaks}");
}
