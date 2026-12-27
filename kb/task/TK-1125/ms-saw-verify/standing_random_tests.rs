//! TK-1125 verifier, temporary: `sb` on random tapes, the engine's race against the reference, and the reference with the key off against master's of 4f305a6af.

use super::macd::{
    macd_exit, macd_exit_memo, ExitKind, MacdCfg, MacdMemo, MacdMode, PosIn, SecondSet, Shape,
    RULE_G, RULE_P, RULE_R, RULE_T,
};
use super::walk::{walk_centre_stop_fill_bm, Exit, TakerFill, HOW_STOP};

const T0: i64 = 1_000_123;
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
                stop_lat_ms: [0, 4, 30][below(s, 3)],
                ..MacdCfg::OFF
            }
        })
        .collect()
}

#[test]
fn the_race_with_a_standing_stop_is_the_reference_s_on_random_tapes() {
    let mut s = 11u64;
    // lots, fired at the arming, a signal before the arrival, differs from the key off, taken in `OrTake`
    let mut c = [0usize; 5];
    for _ in 0..60 {
        let n = 300 + below(&mut s, 6_000);
        let (t, p, bm) = tape(&mut s, n);
        let cfgs = cfgs(&mut s);
        let gc = vec![1_000.0; 40_000];
        let entries: Vec<usize> = (0..12).map(|_| below(&mut s, n as u64)).collect();
        let mut memo = MacdMemo::default();
        for _ in 0..500 {
            let off = cfgs[below(&mut s, cfgs.len() as u64)];
            let on = MacdCfg {
                stop_standing: true,
                ..off
            };
            let ie = entries[below(&mut s, 12)];
            let sd = if lcg(&mut s).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let stop =
                p[ie] - sd * (f64::from(u32::try_from(below(&mut s, 24)).unwrap()) - 12.0) * TICK;
            let arm_t = match below(&mut s, 3) {
                0 => i64::MIN,
                1 => t[ie] + 500,
                _ => t[ie] + i64::try_from(below(&mut s, 5_000)).unwrap(),
            };
            let bm = (lcg(&mut s).is_multiple_of(2)).then_some(bm.as_slice());
            let pos = PosIn {
                t: &t,
                p: &p,
                ie,
                entry_p: p[ie],
                sd,
                lat: 4,
                tick: TICK,
                stop,
                arm_t,
                bm,
            };
            let walked = |cfg: &MacdCfg| {
                walk_centre_stop_fill_bm(
                    &t,
                    &p,
                    ie,
                    p[ie],
                    sd,
                    TICK,
                    4,
                    &gc,
                    0,
                    p[ie],
                    p[ie] + sd * 0.25,
                    stop,
                    arm_t,
                    TakerFill::new(cfg.lat_ms, cfg.slip, TICK)
                        .delayed(cfg.stop_lat_ms)
                        .standing(cfg.stop_standing),
                    bm,
                    None,
                )
            };
            let words = |r: Option<(Exit, Shape)>| {
                r.map(|(x, sh)| {
                    (
                        exit_words(&x),
                        x.standing.map(|z| (z.sent, z.arrives)),
                        shape_words(&sh),
                    )
                })
            };
            let w0 = walked(&off);
            let base = words(super::macd_ref_old::macd_exit(&pos, &off, w0));
            assert_eq!(
                words(super::macd_ref::macd_exit(&pos, &off, w0)),
                base,
                "off, reference {off:?}"
            );
            assert_eq!(
                words(macd_exit(&pos, &off, w0)),
                base,
                "off, engine {off:?}"
            );
            let w1 = walked(&on);
            let want = words(super::macd_ref::macd_exit(&pos, &on, w1));
            assert_eq!(
                words(macd_exit(&pos, &on, w1)),
                want,
                "on, plain ie {ie} sd {sd} {on:?}"
            );
            assert_eq!(
                words(macd_exit_memo(&pos, &on, w1, Some(&mut memo))),
                want,
                "on, shared ie {ie} sd {sd} {on:?}"
            );
            let Some((x, st, sh)) = want else { continue };
            c[0] += 1;
            // my own rule: armed at the later of the fill + 4 ms and `arm_t`, the last print at or before it at or through the stop
            let arm = (t[ie] + 4).max(arm_t);
            let k = t.partition_point(|&v| v <= arm) - 1;
            let beyond = k >= ie && sd * p[k] <= sd * stop + 1e-9 * TICK;
            if !beyond {
                assert_eq!(want, base, "nothing stands: the key changes nothing");
                continue;
            }
            // `ml` -1 is no delay for the stop
            let sent = arm + on.lat_ms.max(0) + on.stop_lat_ms;
            if let Some((a, b)) = st {
                c[1] += 1;
                assert_eq!((x[3], a), (u64::from(HOW_STOP), arm));
                assert!(
                    b == sent
                        || (bm.is_some() && b > sent && t[usize::try_from(x[0]).unwrap()] == b)
                );
                c[4] += usize::from(on.mode == MacdMode::OrTake);
            } else if sh[0] != 0 && t[usize::try_from(x[0]).unwrap()] < sent {
                c[2] += 1;
            } else {
                // no print of our own side at or before the arrival (a later signal may win, or the tape ends)
                let own = |k: usize| bm.is_none_or(|b| b[k] == (sd > 0.0));
                let m = t.partition_point(|&v| v <= sent);
                assert!(
                    !(ie..m).any(own),
                    "a standing stop that nothing beat {want:?} {on:?}"
                );
            }
            c[3] += usize::from(want != base);
        }
    }
    println!(
        "lots, fired at the arming, signal before the arrival, changed by the key, OrTake {c:?}"
    );
    assert!(
        c[0] > 25_000 && c[1] > 5_000 && c[2] > 100 && c[3] > 3_000 && c[4] > 1_000,
        "{c:?}"
    );
}
