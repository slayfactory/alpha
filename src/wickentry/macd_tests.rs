//! Tests of the signal exits (`macd.rs`): the bars and the EMAs against an independent recursion, the warm-up, the rules against a naive reference that reads the whole tape from its first print, no look-ahead, long = mirrored short,
//! the rule T, the baselines, the cost knobs, the base strings.

use super::macd::{
    bar_end, bar_of, each_bar, macd_exit, warm_start, ExitKind, MacdCfg, MacdMode, MacdState,
    PosIn, BUCKET_MS, HOW_LOW, HOW_MACD, HOW_TGT, HOW_TIMER, KIND_LOW, KIND_T, KIND_TIMER, RULE_G,
    RULE_R, RULE_T,
};
use super::run::{base_name, parse_base, parse_plain_base, Extras};
use super::walk::Exit;

const T0: i64 = 1_797_609_000_123;
const TICK: f64 = 0.01;
const LAT: i64 = 4;

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *s >> 33
}

/// A random-walk tape: gaps of 1..=`gap` ms, steps of -3..=3 ticks around 100.
fn tape(seed: u64, n: usize, gap: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(11);
    let (mut t, mut k) = (T0, 10_000i64);
    let (mut ts, mut ps) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n {
        t += 1 + i64::try_from(lcg(&mut s) % gap).unwrap();
        k += i64::try_from(lcg(&mut s) % 7).unwrap() - 3;
        ts.push(t);
        ps.push(f64::from(i32::try_from(k).unwrap()) * TICK);
    }
    (ts, ps)
}

fn cfg(rule: u8) -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        rule,
        ..MacdCfg::OFF
    }
}

fn walked(_t: &[i64], p: &[f64], kx: usize) -> Option<Exit> {
    Some(Exit {
        standing: None,
        kx,
        kt: kx,
        xp: p[kx],
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    })
}

fn pos<'a>(t: &'a [i64], p: &'a [f64], ie: usize, sd: f64) -> PosIn<'a> {
    PosIn {
        t,
        p,
        ie,
        entry_p: p[ie],
        sd,
        lat: LAT,
        tick: TICK,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    }
}

/// The textbook MACD histogram of a series of closes, written the other way round (`a x + (1 - a) e`).
fn ref_hist(c: &[f64], f: u32, s: u32, g: u32) -> Vec<f64> {
    let ema = |xs: &[f64], n: u32| -> Vec<f64> {
        let a = 2.0 / (f64::from(n) + 1.0);
        let mut e = Vec::with_capacity(xs.len());
        for (i, &x) in xs.iter().enumerate() {
            e.push(if i == 0 {
                x
            } else {
                a * x + (1.0 - a) * e[i - 1]
            });
        }
        e
    };
    let (ef, es) = (ema(c, f), ema(c, s));
    let m: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sg = ema(&m, g);
    m.iter().zip(&sg).map(|(a, b)| a - b).collect()
}

/// The closed bars of the whole tape from its first print: (bar, close), the bars `w` ms long.
fn all_bars_w(t: &[i64], p: &[f64], off: i64, w: i64) -> Vec<(i64, f64)> {
    let mut v = Vec::new();
    each_bar(t, p, off, w, 0, t.len() - 1, |b, c, _, _| {
        v.push((b, c));
        false
    });
    v
}

/// The closed bars of the stored 250-ms grid.
fn all_bars(t: &[i64], p: &[f64], off: i64) -> Vec<(i64, f64)> {
    all_bars_w(t, p, off, BUCKET_MS)
}

/// A naive reference of the closed-bar rules: the whole tape from its first print, the textbook histogram, the first bar that starts after the fill's bar that satisfies the rule, the first print at or after its end + `lat`. `(exit print, end of the bar)`.
fn naive_close(
    t: &[i64],
    p: &[f64],
    ie: usize,
    sd: f64,
    rule: u8,
    grid: (i64, i64),
    per: (u32, u32, u32),
) -> Option<(usize, i64)> {
    let (off, w) = grid;
    let bars = all_bars_w(t, p, off, w);
    let h = ref_hist(
        &bars.iter().map(|b| b.1).collect::<Vec<_>>(),
        per.0,
        per.1,
        per.2,
    );
    let b0 = bar_of(t[ie], off, w);
    let mut t_fav = false;
    for (i, &(b, _)) in bars.iter().enumerate() {
        if b <= b0 {
            continue;
        }
        let (hi, prev) = (h[i], h[i - 1]);
        let (r, g, back, fav) = if sd < 0.0 {
            (
                hi < 0.0,
                hi > 0.0 && prev > 0.0 && hi < prev,
                hi >= 0.0,
                hi < 0.0,
            )
        } else {
            (
                hi > 0.0,
                hi < 0.0 && prev < 0.0 && hi > prev,
                hi <= 0.0,
                hi > 0.0,
            )
        };
        let t_fire = rule & RULE_T != 0 && t_fav && back;
        if rule & RULE_T != 0 && !t_fav && fav {
            t_fav = true;
        }
        if (rule & RULE_R != 0 && r) || (rule & RULE_G != 0 && g) || t_fire {
            let e = bar_end(b, off, w);
            let m = t.iter().position(|&v| v >= e + LAT)?;
            return Some((m, e));
        }
    }
    None
}

#[test]
fn bars_close_on_the_last_print_and_forward_fill() {
    let t = [T0, T0 + 100, T0 + 240, T0 + 600, T0 + 1000];
    let p = [10.0, 11.0, 12.0, 13.0, 14.0];
    let b = bar_of(T0, 0, BUCKET_MS);
    let mut got = Vec::new();
    each_bar(&t, &p, 0, BUCKET_MS, 0, 4, |gb, c, k, silent| {
        got.push((gb - b, c, k, silent));
        false
    });
    // T0 = ...123 ms: bar 0 holds 123 .. 249 (prints 0 and 1), bar 1 holds 250 .. 499 (print 2 at 363), then the print at 723 (bar 2), 1123 (bar 4)
    let want = [
        (0, 11.0, 2, false),
        (1, 12.0, 3, false),
        (2, 13.0, 4, false),
        (3, 13.0, 4, true),
    ];
    assert_eq!(got, want, "{got:?}");
    // the offset moves the grid: with 125 ms the first two prints still share a bar but the third moves
    assert_eq!(bar_of(T0 + 100, 0, BUCKET_MS), b);
    assert_eq!(bar_end(b, 125, BUCKET_MS), (b + 1) * BUCKET_MS + 125);
}

#[test]
fn the_ema_state_matches_an_independent_recursion() {
    let (t, p) = tape(1, 3000, 90);
    let bars = all_bars(&t, &p, 0);
    let c: Vec<f64> = bars.iter().map(|b| b.1).collect();
    let want = ref_hist(&c, 2, 39, 15);
    let mut st = MacdState::new(2, 39, 15);
    let mut worst = 0.0f64;
    for (i, &x) in c.iter().enumerate() {
        let peek = st.peek(x);
        let h = st.push(x);
        assert_eq!(
            peek.to_bits(),
            h.to_bits(),
            "peek is push without the update"
        );
        worst = worst.max((h - want[i]).abs());
    }
    assert!(worst < 1e-12 && c.len() > 500, "{worst} {}", c.len());
}

#[test]
fn warm_start_equals_the_full_tape() {
    let (t, p) = tape(2, 40_000, 60);
    let c = cfg(RULE_R);
    // the stored 250-ms grid and the 100-ms bars (`mw`), each with an offset inside its bar
    for (off, w) in [(0, BUCKET_MS), (125, BUCKET_MS), (0, 100), (50, 100)] {
        let full = all_bars_w(&t, &p, off, w);
        let hf = ref_hist(&full.iter().map(|b| b.1).collect::<Vec<_>>(), 2, 39, 15);
        for ie in [30_000usize, 35_000, 39_000] {
            let b0 = bar_of(t[ie], off, w);
            let cf = MacdCfg {
                off_ms: off,
                bar_ms: w,
                ..c
            };
            let k0 = warm_start(&t, b0, &cf);
            assert!(
                k0 > 0 && k0 < ie,
                "the warm-up starts inside the tape: {k0}"
            );
            let mut st = MacdState::new(2, 39, 15);
            let mut last = (0i64, 0.0f64);
            each_bar(&t, &p, off, w, k0, ie, |gb, cl, _, _| {
                last = (gb, st.push(cl));
                false
            });
            let i = full.iter().position(|b| b.0 == last.0).unwrap();
            assert!(
                (last.1 - hf[i]).abs() < 1e-12,
                "off {off} w {w} ie {ie}: {} {}",
                last.1,
                hf[i]
            );
        }
    }
}

#[test]
fn the_closed_bar_rules_equal_a_naive_reference() {
    let (mut cases, mut fired) = (0, 0);
    for seed in 0..4u64 {
        let (t, p) = tape(10 + seed, 12_000, 120);
        let last = t.len() - 1;
        // the stored 250-ms grid (offsets 0 / 62 / 187) and the 100-ms bars of `mw` (offsets 0 / 25 / 75, the same quarters of the bar), the owner's periods; the 100-ms bars also at 5 / 98 / 38 (2.5 x: the same span in time)
        for (off, w, per) in [
            (0i64, BUCKET_MS, (2, 39, 15)),
            (62, BUCKET_MS, (2, 39, 15)),
            (187, BUCKET_MS, (2, 39, 15)),
            (0, 100, (2, 39, 15)),
            (25, 100, (2, 39, 15)),
            (75, 100, (2, 39, 15)),
            (50, 100, (5, 98, 38)),
        ] {
            for rule in [RULE_R, RULE_G, RULE_T, RULE_R | RULE_G, RULE_G | RULE_T] {
                for sd in [-1.0, 1.0] {
                    for ie in [9_000usize, 9_400, 10_100, 10_900] {
                        let c = MacdCfg {
                            off_ms: off,
                            bar_ms: w,
                            fast: per.0,
                            slow: per.1,
                            sig: per.2,
                            ..cfg(rule)
                        };
                        let got = macd_exit(&pos(&t, &p, ie, sd), &c, walked(&t, &p, last));
                        let want = naive_close(&t, &p, ie, sd, rule, (off, w), per);
                        cases += 1;
                        let (x, sh) = got.unwrap();
                        match want {
                            Some((m, e)) => {
                                fired += 1;
                                assert_eq!(
                                    (x.kx, sh.t_sig, x.how),
                                    (m, e, HOW_MACD),
                                    "seed {seed} off {off} w {w} rule {rule} sd {sd} ie {ie}"
                                );
                                assert_eq!(x.xp.to_bits(), p[m].to_bits());
                                // the order reaches the book `lat` after the bar's end; the print is never before that
                                assert!(t[m] >= e + LAT && e > t[ie]);
                            }
                            // no signal until the end of the tape: the end-of-tape exit
                            None => assert_eq!((x.kx, x.how), (last, 3)),
                        }
                    }
                }
            }
        }
    }
    assert!(
        cases == 4 * 7 * 5 * 2 * 4 && fired > cases * 3 / 4,
        "{cases} {fired}"
    );
}

/// The intrabar reference: on every print of a forming bar that starts after the fill's bar, the histogram with that print as the bar's close from the closed bars before it.
fn naive_intrabar(t: &[i64], p: &[f64], ie: usize, sd: f64, rule: u8) -> Option<usize> {
    let b0 = bar_of(t[ie], 0, BUCKET_MS);
    let bars = all_bars(t, p, 0);
    let mut t_fav = false;
    for k in 0..t.len() {
        let b = bar_of(t[k], 0, BUCKET_MS);
        if b <= b0 {
            continue;
        }
        let mut c: Vec<f64> = bars.iter().filter(|x| x.0 < b).map(|x| x.1).collect();
        let n_closed = c.len();
        c.push(p[k]);
        let h = ref_hist(&c, 2, 39, 15);
        let (hi, prev) = (h[n_closed], h[n_closed - 1]);
        let (r, g, back, fav) = if sd < 0.0 {
            (
                hi < 0.0,
                hi > 0.0 && prev > 0.0 && hi < prev,
                hi >= 0.0,
                hi < 0.0,
            )
        } else {
            (
                hi > 0.0,
                hi < 0.0 && prev < 0.0 && hi > prev,
                hi <= 0.0,
                hi > 0.0,
            )
        };
        let t_fire = rule & RULE_T != 0 && t_fav && back;
        if rule & RULE_T != 0 && !t_fav && fav {
            t_fav = true;
        }
        if (rule & RULE_R != 0 && r) || (rule & RULE_G != 0 && g) || t_fire {
            return Some(k);
        }
    }
    None
}

#[test]
fn the_intrabar_rules_equal_a_naive_reference_and_act_on_the_print() {
    let (t, p) = tape(31, 2_400, 150);
    let last = t.len() - 1;
    let (mut cases, mut fired) = (0, 0);
    for rule in [RULE_R, RULE_G, RULE_T] {
        for sd in [-1.0, 1.0] {
            for ie in [1_500usize, 1_700, 1_900] {
                let c = MacdCfg {
                    intrabar: true,
                    ..cfg(rule)
                };
                let (x, sh) = macd_exit(&pos(&t, &p, ie, sd), &c, walked(&t, &p, last)).unwrap();
                cases += 1;
                if let Some(k) = naive_intrabar(&t, &p, ie, sd, rule) {
                    fired += 1;
                    // the decision is the trigger print's time; the order fills at the first print `lat` later
                    assert_eq!(sh.t_sig, t[k], "rule {rule} sd {sd} ie {ie}");
                    assert_eq!(sh.sig_close.to_bits(), p[k].to_bits());
                    let m = t.iter().position(|&v| v >= t[k] + LAT).unwrap();
                    assert_eq!((x.kx, x.how), (m, HOW_MACD));
                    // never later than the closed-bar exit of the same rule: the first closed-bar trigger is also a print
                    let closed = macd_exit(&pos(&t, &p, ie, sd), &cfg(rule), walked(&t, &p, last))
                        .unwrap()
                        .0;
                    assert!(x.kx <= closed.kx, "intrabar {} closed {}", x.kx, closed.kx);
                } else {
                    assert_eq!(x.how, 3);
                }
            }
        }
    }
    assert!(cases == 18 && fired >= 12, "{cases} {fired}");
}

#[test]
fn no_look_ahead_the_decision_reads_nothing_at_or_after_the_bar_end() {
    let (t, p) = tape(40, 12_000, 120);
    let last = t.len() - 1;
    let mut checked = 0;
    for rule in [RULE_R, RULE_G, RULE_T] {
        for sd in [-1.0, 1.0] {
            let ie = 10_000;
            let c = cfg(rule);
            let (x, sh) = macd_exit(&pos(&t, &p, ie, sd), &c, walked(&t, &p, last)).unwrap();
            if x.how != HOW_MACD {
                continue;
            }
            checked += 1;
            let e = sh.t_sig;
            assert!(
                t[x.kx] >= e + LAT,
                "the exit print is after the bar's end + latency"
            );
            // every print at or after the bar's end is replaced: the decision (the bar, its close, the rule) is the same
            let mut p2 = p.clone();
            let mut s = 99u64;
            for k in 0..t.len() {
                if t[k] >= e {
                    p2[k] = 100.0 + f64::from(i32::try_from(lcg(&mut s) % 400).unwrap()) * TICK;
                }
            }
            let (x2, sh2) = macd_exit(&pos(&t, &p2, ie, sd), &c, walked(&t, &p2, last)).unwrap();
            assert_eq!(
                (sh2.t_sig, sh2.kind),
                (sh.t_sig, sh.kind),
                "rule {rule} sd {sd}"
            );
            assert_eq!(sh2.sig_close.to_bits(), sh.sig_close.to_bits());
            assert_eq!(
                x2.kx, x.kx,
                "the exit print is the same print, only its price is the new one"
            );
            // the tape cut right after the exit print gives the same exit
            let (x3, _) = macd_exit(
                &pos(&t[..=x.kx], &p[..=x.kx], ie, sd),
                &c,
                walked(&t, &p, x.kx),
            )
            .unwrap();
            assert_eq!((x3.kx, x3.xp.to_bits()), (x.kx, x.xp.to_bits()));
            // intrabar: the prints after the trigger print never enter
            let ci = MacdCfg {
                intrabar: true,
                ..c
            };
            let (xi, shi) = macd_exit(&pos(&t, &p, ie, sd), &ci, walked(&t, &p, last)).unwrap();
            if xi.how == HOW_MACD {
                let mut p3 = p.clone();
                for k in 0..t.len() {
                    if t[k] > shi.t_sig {
                        p3[k] = 100.0 + f64::from(i32::try_from(lcg(&mut s) % 400).unwrap()) * TICK;
                    }
                }
                let (_, shi3) =
                    macd_exit(&pos(&t, &p3, ie, sd), &ci, walked(&t, &p3, last)).unwrap();
                assert_eq!((shi3.t_sig, shi3.kind), (shi.t_sig, shi.kind));
            }
        }
    }
    assert!(checked >= 4, "{checked}");
}

#[test]
fn a_long_is_the_mirror_of_a_short() {
    let (t, p) = tape(50, 12_000, 120);
    let last = t.len() - 1;
    let mid = 200.0;
    let q: Vec<f64> = p.iter().map(|x| mid - x).collect();
    let mut n = 0;
    for rule in [RULE_R, RULE_G, RULE_T, RULE_R | RULE_G] {
        for intrabar in [false, true] {
            for ie in [9_800usize, 10_300] {
                let c = MacdCfg {
                    intrabar,
                    ..cfg(rule)
                };
                let (xs, ss) = macd_exit(&pos(&t, &p, ie, -1.0), &c, walked(&t, &p, last)).unwrap();
                let (xl, sl) = macd_exit(&pos(&t, &q, ie, 1.0), &c, walked(&t, &q, last)).unwrap();
                assert_eq!(
                    (xs.kx, xs.how, ss.t_sig, ss.kind),
                    (xl.kx, xl.how, sl.t_sig, sl.kind),
                    "rule {rule} intrabar {intrabar} ie {ie}"
                );
                assert!((xs.xp - (mid - xl.xp)).abs() < 1e-9);
                // the move in the position's favour is the same number of price units
                assert!((-(xs.xp - p[ie]) - (xl.xp - q[ie])).abs() < 1e-9);
                n += 1;
            }
        }
    }
    assert_eq!(n, 16);
}

/// One print at the start of every bar of `bars` closes (so every bar has exactly one print and its close is that price), `lead` flat bars of 100.0 before the fill.
fn bar_tape(lead: usize, path: &[f64]) -> (Vec<i64>, Vec<f64>, usize) {
    let t0 = (T0 / BUCKET_MS) * BUCKET_MS;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    for i in 0..lead {
        t.push(t0 + i64::try_from(i).unwrap() * BUCKET_MS + 10);
        p.push(100.0);
    }
    let ie = lead - 1;
    for (i, &x) in path.iter().enumerate() {
        t.push(t0 + i64::try_from(lead + i).unwrap() * BUCKET_MS + 10);
        p.push(x);
    }
    // a last print so the final bar closes
    t.push(t.last().unwrap() + 400);
    p.push(*p.last().unwrap());
    (t, p, ie)
}

#[test]
fn rule_t_waits_for_red_holds_while_red_and_exits_when_it_is_back_at_zero() {
    // a short: the price falls for 12 bars (red), then climbs back up
    let mut path: Vec<f64> = (1..=12).map(|i| 100.0 - f64::from(i) * 0.05).collect();
    path.extend((1..=30).map(|i| 99.4 + f64::from(i) * 0.08));
    let (t, p, ie) = bar_tape(300, &path);
    let last = t.len() - 1;
    let bars = all_bars(&t, &p, 0);
    let h = ref_hist(&bars.iter().map(|b| b.1).collect::<Vec<_>>(), 2, 39, 15);
    let b0 = bar_of(t[ie], 0, BUCKET_MS);
    let ib = |b: i64| bars.iter().position(|x| x.0 == b).unwrap();
    // the red phase of the histogram after the fill, from the independent series
    let first_red = (b0 + 1..).find(|&b| h[ib(b)] < 0.0).unwrap();
    let back = (first_red..).find(|&b| h[ib(b)] >= 0.0).unwrap();
    assert!(back > first_red + 3, "a real red phase: {first_red} {back}");
    let sh_of =
        |rule: u8| macd_exit(&pos(&t, &p, ie, -1.0), &cfg(rule), walked(&t, &p, last)).unwrap();
    let (xr, sr) = sh_of(RULE_R);
    let (xt, st) = sh_of(RULE_T);
    // R is out at the first red bar, T at the first bar back at zero: later, after the red phase
    assert_eq!((sr.t_sig, sr.kind), (bar_end(first_red, 0, BUCKET_MS), 1));
    assert_eq!((st.t_sig, st.kind), (bar_end(back, 0, BUCKET_MS), KIND_T));
    assert!(xt.kx > xr.kx && t[xt.kx] >= st.t_sig + LAT);
    // every bar between is red: the trail holds
    assert!((first_red..back).all(|b| h[ib(b)] < 0.0));
    // the T exit books the move: it exits well below the fill (a short)
    assert!(
        xt.net > 0.0 && xr.xp > xt.xp - 10.0,
        "{} {}",
        xt.net,
        xr.net
    );
    // a long on the mirrored path: green first, back at zero when the mirrored histogram is
    let q: Vec<f64> = p.iter().map(|x| 200.0 - x).collect();
    let (xl, sl) = macd_exit(&pos(&t, &q, ie, 1.0), &cfg(RULE_T), walked(&t, &q, last)).unwrap();
    assert_eq!((xl.kx, sl.t_sig), (xt.kx, st.t_sig));
    // the rule never fires while the histogram has not been in the position's favour: a price that only rises, for a short
    let up: Vec<f64> = (1..=40).map(|i| 100.0 + f64::from(i) * 0.05).collect();
    let (t2, p2, ie2) = bar_tape(300, &up);
    let (x2, _) = macd_exit(
        &pos(&t2, &p2, ie2, -1.0),
        &cfg(RULE_T),
        walked(&t2, &p2, t2.len() - 1),
    )
    .unwrap();
    assert_eq!(
        x2.how, 3,
        "no red phase, no trail exit: the end of the tape"
    );
}

#[test]
fn the_baselines_the_timer_the_first_lower_close_and_the_target() {
    let (t, p) = tape(60, 6_000, 100);
    let last = t.len() - 1;
    let ie = 4_000;
    let b0 = bar_of(t[ie], 0, BUCKET_MS);
    let sd = -1.0;
    // timer: the decision is the end of the bar k bars after the fill's bar
    for k in [0u32, 1, 4, 12] {
        let c = MacdCfg {
            kind: ExitKind::Timer,
            timer_k: k,
            ..cfg(RULE_R)
        };
        let (x, s) = macd_exit(&pos(&t, &p, ie, sd), &c, walked(&t, &p, last)).unwrap();
        let e = bar_end(b0 + i64::from(k), 0, BUCKET_MS);
        assert_eq!((s.t_sig, s.kind, x.how), (e, KIND_TIMER, HOW_TIMER));
        let m = t.iter().position(|&v| v >= e + LAT).unwrap();
        assert_eq!(x.kx, m);
    }
    // first lower close (short): the first later bar whose close is below the close of the fill's bar
    let bars = all_bars(&t, &p, 0);
    let c0 = bars.iter().find(|b| b.0 == b0).unwrap().1;
    let first = bars.iter().find(|b| b.0 > b0 && b.1 < c0).unwrap().0;
    let c = MacdCfg {
        kind: ExitKind::Low,
        ..cfg(RULE_R)
    };
    let (x, s) = macd_exit(&pos(&t, &p, ie, sd), &c, walked(&t, &p, last)).unwrap();
    assert_eq!(
        (s.t_sig, s.kind, x.how),
        (bar_end(first, 0, BUCKET_MS), KIND_LOW, HOW_LOW)
    );
    // ... and for a long the first higher close
    let firstl = bars.iter().find(|b| b.0 > b0 && b.1 > c0).unwrap().0;
    let (_, sl) = macd_exit(&pos(&t, &p, ie, 1.0), &c, walked(&t, &p, last)).unwrap();
    assert_eq!(sl.t_sig, bar_end(firstl, 0, BUCKET_MS));
    // target: a maker limit 1 % below the fill of a short; `walked` is the take far away
    let (t2, p2, ie2) = bar_tape(
        300,
        &(1..=60)
            .map(|i| 100.0 - f64::from(i) * 0.05)
            .collect::<Vec<_>>(),
    );
    let last2 = t2.len() - 1;
    let ct = MacdCfg {
        kind: ExitKind::Target,
        tgt_pct: 1.0,
        ..cfg(RULE_R)
    };
    let (xt, st) = macd_exit(&pos(&t2, &p2, ie2, -1.0), &ct, walked(&t2, &p2, last2)).unwrap();
    assert_eq!((xt.how, st.kind), (HOW_TGT, 5));
    assert!((xt.xp - 99.0).abs() < 1e-9, "the limit price {}", xt.xp);
    let thru = t2
        .iter()
        .zip(&p2)
        .position(|(_, &x)| x < 99.0 - 0.5 * TICK)
        .unwrap();
    assert_eq!(xt.kx, thru);
    // a maker exit pays the maker fee on the way out, a taker exit the taker fee: 2 x 1.4 against 1.4 + 3.5 on the same price move
    let want = -((99.0 - p2[ie2]) / p2[ie2] * 1e4) - 1.4 - 1.4;
    assert!((xt.net - want).abs() < 1e-9, "{} {want}", xt.net);
}

#[test]
fn the_cost_knobs_delay_and_slippage_and_the_take_race() {
    let (t, p) = tape(70, 8_000, 80);
    let last = t.len() - 1;
    let base = cfg(RULE_R);
    let ie = 6_000;
    let (x0, s0) = macd_exit(&pos(&t, &p, ie, -1.0), &base, walked(&t, &p, last)).unwrap();
    assert_eq!(x0.how, HOW_MACD);
    // a longer order delay: the first print at or after the bar's end + 250 ms
    let slow = MacdCfg {
        lat_ms: 250,
        ..base
    };
    let (x1, s1) = macd_exit(&pos(&t, &p, ie, -1.0), &slow, walked(&t, &p, last)).unwrap();
    assert_eq!(s1.t_sig, s0.t_sig);
    assert!(
        x1.kx >= x0.kx
            && t[x1.kx] >= s0.t_sig + 250
            && (x1.kx == 0 || t[x1.kx - 1] < s0.t_sig + 250)
    );
    // two ticks of slippage: the buy-back of a short is dearer, the net lower by 2 ticks of the fill price
    let slip = MacdCfg { slip: 2, ..base };
    let (x2, _) = macd_exit(&pos(&t, &p, ie, -1.0), &slip, walked(&t, &p, last)).unwrap();
    assert_eq!(x2.kx, x0.kx);
    assert!((x2.xp - (x0.xp + 2.0 * TICK)).abs() < 1e-12);
    assert!(x2.net < x0.net);
    // macd-or-take: a take that comes earlier is the exit (and is returned as it was); a take that comes later loses
    let or_take = MacdCfg {
        mode: MacdMode::OrTake,
        ..base
    };
    let early = walked(&t, &p, ie + 1).unwrap();
    let (xe, se) = macd_exit(&pos(&t, &p, ie, -1.0), &or_take, Some(early)).unwrap();
    assert_eq!((xe.kx, xe.how, se.kind), (early.kx, 0, 0));
    assert_eq!(xe.net.to_bits(), early.net.to_bits());
    let late = walked(&t, &p, last).unwrap();
    let (xl, _) = macd_exit(&pos(&t, &p, ie, -1.0), &or_take, Some(late)).unwrap();
    assert_eq!((xl.kx, xl.how), (x0.kx, HOW_MACD));
    // a tie is the take's
    let tie = walked(&t, &p, x0.kx).unwrap();
    let (xt, _) = macd_exit(&pos(&t, &p, ie, -1.0), &or_take, Some(tie)).unwrap();
    assert_eq!((xt.kx, xt.how), (x0.kx, 0));
    // an unwalkable position stays unwalkable
    assert!(macd_exit(&pos(&t, &p, ie, -1.0), &base, None).is_none());
}

#[test]
fn off_is_the_stored_engine_and_the_base_strings_round_trip() {
    let plain = "r2:10:p15:a0.33@1;np=1";
    let plain_core = "r2:10:p15:a0.33@1";
    let b = parse_base(plain).unwrap();
    assert_eq!(b.extras().macd, MacdCfg::OFF);
    assert_eq!(Extras::LIVE.macd, MacdCfg::OFF);
    assert!(!MacdCfg::OFF.on());
    assert!(!base_name(&b).contains(";m"), "{}", base_name(&b));
    // explicit defaults parse to the stored base
    assert_eq!(
        parse_base(&format!(
            "{plain};mx=0;mr=R;mf=2;ms=39;mg=15;mb=0;mo=0;mw=250;mk=m;mi=0;ml=-1;mt=0"
        ))
        .unwrap(),
        b
    );
    for tail in [
        "mx=1",
        "mx=2;mr=T",
        "mx=2;mr=GT;mf=3;ms=26;mg=9;mb=1;mo=125;ml=100;mt=1",
        "mx=1;mi=1;mr=RGT",
        "mx=1;mk=t;mn=6;ml=250",
        "mx=2;mk=d",
        "mx=2;mk=p;mp=2.5",
        "mx=1;mr=T;mw=100;mo=75;ml=100;mt=2",
        "mx=2;mr=T;mw=100;mf=5;ms=98;mg=38;mo=25",
        "mx=1;mr=P;mw=100;mo=25;ml=100;mt=2",
        "mx=2;mr=GP",
        "mx=2;mr=RGTP;mi=1",
    ] {
        let s = format!("{plain};{tail}");
        let x = parse_base(&s).unwrap();
        assert!(x.extras().macd.on() && x != b, "{s}");
        // the name's extras tail (after the cell name) parses back to the same base
        let name = base_name(&x);
        let tail_back = name.split_once(';').unwrap().1;
        assert_eq!(
            parse_base(&format!("{plain_core};{tail_back}")).unwrap(),
            x,
            "{s} -> {name}"
        );
    }
    // refused: the plain run does not read it; a fast period not below the slow; a bad rule; the intrabar of a baseline
    assert!(parse_plain_base(&format!("{plain};mx=1")).is_err());
    for bad in [
        "mx=1;mf=40",
        "mx=1;mr=X",
        "mx=3",
        "mx=1;mk=t;mi=1",
        "mx=1;mo=250",
        "mx=1;mk=p;mp=0",
        "mx=1;mw=100;mo=100",
        "mx=1;mw=200",
        "mx=1;mw=0",
    ] {
        assert!(parse_base(&format!("{plain};{bad}")).is_err(), "{bad}");
    }
}

/// TK-1125 combos: in `Only` mode the stop is the one rival of the signal exit: the first armed print at or through the stop closes the lot (taker, `how` 4, net with the taker fee) when it comes before the signal; a stop the tape
/// never reaches, or one that is disarmed past the signal, leaves the signal exit as it was; the signal wins on a print before the stop's.
#[test]
fn the_stop_races_the_signal_in_only_mode() {
    use super::walk::{HOW_STOP, MK, TK};
    let (t, p) = tape(70, 8_000, 80);
    let last = t.len() - 1;
    let base = cfg(RULE_R);
    let ie = 6_000;
    let sd = -1.0; // a short: the stop is above the fill
    let (x0, _) = macd_exit(&pos(&t, &p, ie, sd), &base, walked(&t, &p, last)).unwrap();
    assert_eq!(x0.how, HOW_MACD);
    let j0 = ie + t[ie..].partition_point(|&v| v < t[ie] + LAT);
    assert!(
        x0.kx > j0 + 1,
        "the signal must come after the first prints"
    );
    // a stop at the highest print before the signal: the first print at or above it, earlier than the signal or at it
    let top = p[j0..x0.kx].iter().copied().fold(f64::MIN, f64::max);
    let k1 = (j0..=last).find(|&k| p[k] >= top).unwrap();
    assert!(k1 < x0.kx);
    let at = |stop: f64, arm_t: i64| PosIn {
        stop,
        arm_t,
        ..pos(&t, &p, ie, sd)
    };
    let (xs, _) = macd_exit(&at(top, i64::MIN), &base, walked(&t, &p, last)).unwrap();
    assert_eq!((xs.kx, xs.how), (k1, HOW_STOP));
    assert!((xs.xp - p[k1]).abs() < 1e-12);
    let net = sd * (p[k1] - p[ie]) / p[ie] * 1e4 - MK - TK;
    assert!((xs.net - net).abs() < 1e-9, "{} vs {net}", xs.net);
    // a stop above every print of the tape: never reached, the signal exit as it was
    let hi = p.iter().copied().fold(f64::MIN, f64::max) + 1.0;
    let (xn, _) = macd_exit(&at(hi, i64::MIN), &base, walked(&t, &p, last)).unwrap();
    assert_eq!((xn.kx, xn.how), (x0.kx, HOW_MACD));
    assert_eq!(xn.net.to_bits(), x0.net.to_bits());
    // disarmed past the signal's print: the signal exit again; armed from the stop print's own time: the same stop exit
    let (xd, _) = macd_exit(&at(top, t[x0.kx] + 1), &base, walked(&t, &p, last)).unwrap();
    assert_eq!((xd.kx, xd.how), (x0.kx, HOW_MACD));
    let (xa, _) = macd_exit(&at(top, t[k1]), &base, walked(&t, &p, last)).unwrap();
    assert_eq!((xa.kx, xa.how), (k1, HOW_STOP));
    // a stop that would only be through after the signal's print does not take the signal's place
    let (xl, _) = macd_exit(&at(hi - 0.5, i64::MIN), &base, walked(&t, &p, last)).unwrap();
    assert!(xl.kx <= x0.kx || xl.how == HOW_STOP);
    // `OrTake`: the stop is inside the walked exit (how 4); the signal that comes first wins, a stop that comes first stays
    let or_take = MacdCfg {
        mode: MacdMode::OrTake,
        ..base
    };
    let stopped = Exit {
        standing: None,
        kx: k1,
        kt: k1,
        xp: p[k1],
        how: HOW_STOP,
        net,
        mfe: 0.0,
        mae: 0.0,
    };
    let (xo, _) = macd_exit(&pos(&t, &p, ie, sd), &or_take, Some(stopped)).unwrap();
    assert_eq!((xo.kx, xo.how), (k1, HOW_STOP));
    assert_eq!(xo.net.to_bits(), net.to_bits());
}
