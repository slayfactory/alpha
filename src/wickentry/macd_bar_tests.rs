//! TK-1125, the MACD bar length `mw` (owner: «и кажется щас макди толще сильно чем лента тиков, за счет этого медленнее. Может попробуем макди 0.1с сделать?»): the default bar (250 ms) gives the
//! signal exits of the code before the key bit for bit (their fingerprint, computed on the tree of 5daab65a5 and written here); the 100-ms bars on a hand-made tape (the bars, the closes, the silent bars,
//! the signal bar against an independent histogram, the offset inside the bar); the naive-reference tests of `macd_tests.rs` run on the 100-ms bars too.

use super::macd::{
    bar_end, bar_of, each_bar, macd_exit, ExitKind, MacdCfg, MacdMode, PosIn, Shape, BUCKET_MS,
    HOW_MACD, RULE_G, RULE_R, RULE_T,
};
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

/// A random-walk tape: gaps of 1..=`gap` ms, steps of -3..=3 ticks around 100 (as `macd_tests.rs`).
fn tape(seed: u64, n: usize, gap: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(11);
    let (mut t, mut k) = (T0, 10_000i64);
    let (mut ts, mut ps) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n {
        t += 1 + i64::try_from(lcg(&mut s) % gap).unwrap_or(0);
        k += i64::try_from(lcg(&mut s) % 7).unwrap_or(3) - 3;
        ts.push(t);
        ps.push(f64::from(i32::try_from(k).unwrap_or(0)) * TICK);
    }
    (ts, ps)
}

fn exit_at(p: &[f64], kx: usize) -> Option<Exit> {
    Some(Exit {
        standing: None,
        kx,
        kt: kx,
        xp: p.get(kx).copied().unwrap_or(f64::NAN),
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    })
}

/// The settings of the fingerprint, every one with the default bar: the MACD rules at the owner's, stage B's best and the 2.5 x periods, closed bars and intrabar, the four offsets of the grid; skipped bars;
/// the cost knobs; the baselines (timer, first lower close, target).
fn sweep() -> Vec<MacdCfg> {
    let only = MacdCfg {
        mode: MacdMode::Only,
        ..MacdCfg::OFF
    };
    let mut v = Vec::new();
    for (fast, slow, sig) in [(2u32, 39u32, 15u32), (6, 52, 21), (5, 98, 38)] {
        for rule in [
            RULE_R,
            RULE_G,
            RULE_T,
            RULE_R | RULE_G,
            RULE_R | RULE_G | RULE_T,
        ] {
            for intrabar in [false, true] {
                for off_ms in [0i64, 62, 125, 187] {
                    v.push(MacdCfg {
                        rule,
                        intrabar,
                        off_ms,
                        fast,
                        slow,
                        sig,
                        ..only
                    });
                }
            }
        }
    }
    for skip in [1u32, 3] {
        v.push(MacdCfg { skip, ..only });
    }
    for (lat_ms, slip) in [(0i64, 0u32), (100, 2), (250, 2), (-1, 5)] {
        v.push(MacdCfg {
            lat_ms,
            slip,
            rule: RULE_T,
            ..only
        });
    }
    for (timer_k, off_ms) in [(0u32, 0i64), (3, 62), (12, 187)] {
        v.push(MacdCfg {
            kind: ExitKind::Timer,
            timer_k,
            off_ms,
            ..only
        });
    }
    for off_ms in [0i64, 125] {
        v.push(MacdCfg {
            kind: ExitKind::Low,
            off_ms,
            ..only
        });
    }
    for tgt_pct in [0.05f64, 0.3] {
        v.push(MacdCfg {
            kind: ExitKind::Target,
            tgt_pct,
            ..only
        });
    }
    v
}

/// FNV-1a over every exit and shape of the sweep: per setting, side and fill print, `Only` without a stop, `Only` with an armed-later stop 0.2 % against the position, `OrTake` against a take 150 prints after the fill.
fn fingerprint() -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |x: u64| {
        for b in x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    let cfgs = sweep();
    for seed in [3u64, 5, 7] {
        let (t, p) = tape(seed, 6_000, 120);
        let last = t.len() - 1;
        for c in &cfgs {
            for sd in [-1.0f64, 1.0] {
                for ie in [4_000usize, 4_800, 5_500] {
                    let (Some(&te), Some(&pe)) = (t.get(ie), p.get(ie)) else {
                        continue;
                    };
                    let base = PosIn {
                        t: &t,
                        p: &p,
                        ie,
                        entry_p: pe,
                        sd,
                        lat: LAT,
                        tick: TICK,
                        stop: 0.0,
                        arm_t: i64::MIN,
                        bm: None,
                    };
                    let stopped = PosIn {
                        stop: pe * (1.0 - sd * 0.002),
                        arm_t: te + 2_000,
                        ..base
                    };
                    let or_take = MacdCfg {
                        mode: MacdMode::OrTake,
                        ..*c
                    };
                    let runs = [
                        macd_exit(&base, c, exit_at(&p, last)),
                        macd_exit(&stopped, c, exit_at(&p, last)),
                        macd_exit(&base, &or_take, exit_at(&p, (ie + 150).min(last))),
                    ];
                    for r in runs {
                        match r {
                            Some((x, sh)) => {
                                for v in exit_words(&x).into_iter().chain(shape_words(&sh)) {
                                    put(v);
                                }
                            }
                            None => put(u64::MAX),
                        }
                    }
                }
            }
        }
    }
    h
}

fn exit_words(x: &Exit) -> [u64; 7] {
    [
        u64::try_from(x.kx).unwrap_or(u64::MAX),
        u64::try_from(x.kt).unwrap_or(u64::MAX),
        u64::from(x.how),
        x.xp.to_bits(),
        x.net.to_bits(),
        x.mfe.to_bits(),
        x.mae.to_bits(),
    ]
}

fn shape_words(s: &Shape) -> [u64; 17] {
    [
        u64::from(s.kind),
        u64::from(s.bars),
        u64::from(s.flips),
        u64::from(s.silent),
        u64::from(s.runs),
        u64::from(s.runs1),
        s.flips_pm.to_bits(),
        u64::from_ne_bytes(s.t_sig.to_ne_bytes()),
        s.sig_close.to_bits(),
        s.hold_s.to_bits(),
        s.best_pb.to_bits(),
        s.capture.to_bits(),
        s.lag_pb_s.to_bits(),
        s.lag_fav_s.to_bits(),
        s.lag_adv_s.to_bits(),
        s.giveback_bps.to_bits(),
        s.stop_gap_ms.to_bits(),
    ]
}

/// The signal exits as the code BEFORE the key `mw` (the tree of 5daab65a5, the 250-ms bar a constant) produced them on the same sweep: its fingerprint, computed there and written here. The default bar must give
/// exactly it.
const OLD_MACD_FINGERPRINT: u64 = 0x6fc3_030c_3c6d_7734;

#[test]
fn the_default_bar_equals_the_fingerprint_of_the_code_before_the_key() {
    assert_eq!(MacdCfg::OFF.bar_ms, BUCKET_MS);
    assert_eq!(
        format!("{:016x}", fingerprint()),
        format!("{OLD_MACD_FINGERPRINT:016x}"),
        "FAILED the default bar moved the signal exits"
    );
}

/// The textbook MACD histogram of a series of closes (an independent recursion, `a x + (1 - a) e`).
fn ref_hist(c: &[f64], f: u32, s: u32, g: u32) -> Vec<f64> {
    let ema = |xs: &[f64], n: u32| -> Vec<f64> {
        let a = 2.0 / (f64::from(n) + 1.0);
        let mut e: Vec<f64> = Vec::with_capacity(xs.len());
        for &x in xs {
            let v = match e.last() {
                Some(&prev) => a * x + (1.0 - a) * prev,
                None => x,
            };
            e.push(v);
        }
        e
    };
    let (ef, es) = (ema(c, f), ema(c, s));
    let m: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sg = ema(&m, g);
    m.iter().zip(&sg).map(|(a, b)| a - b).collect()
}

/// 100-ms bars on a hand-made tape: prints at 0, 40, 99 ms (bar 0, close the third), 100 (bar 1), 350 (bar 3; bar 2 silent), 375 (bar 3), 1000 (bar 10): the closes, the silent bars, the print that completes each bar;
/// the offset 25 ms moves the grid by a quarter of the bar.
#[test]
fn hundred_ms_bars_close_on_the_last_print_and_forward_fill() {
    let t0 = (T0 / 1000) * 1000;
    let t = [
        t0,
        t0 + 40,
        t0 + 99,
        t0 + 100,
        t0 + 350,
        t0 + 375,
        t0 + 1000,
    ];
    let p = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0];
    let b = bar_of(t0, 0, 100);
    let mut got = Vec::new();
    each_bar(&t, &p, 0, 100, 0, 6, |gb, c, k, silent| {
        got.push((gb - b, c, k, silent));
        false
    });
    let mut want = vec![
        (0, 12.0, 3, false),
        (1, 13.0, 4, false),
        (2, 13.0, 4, true),
        (3, 15.0, 6, false),
    ];
    want.extend((4..10).map(|i| (i, 15.0, 6, true)));
    assert_eq!(got, want, "{got:?}");
    // the same prints on the stored 250-ms bars: 0 .. 249 (close 13), 250 .. 499 (close 15), two silent bars, then the print at 1000
    let b250 = bar_of(t0, 0, BUCKET_MS);
    let mut g250 = Vec::new();
    each_bar(&t, &p, 0, BUCKET_MS, 0, 6, |gb, c, k, silent| {
        g250.push((gb - b250, c, k, silent));
        false
    });
    assert_eq!(
        g250,
        [
            (0, 13.0, 4, false),
            (1, 15.0, 6, false),
            (2, 15.0, 6, true),
            (3, 15.0, 6, true)
        ]
    );
    // the offset 25 ms: the prints at 40, 99 and 100 ms are in the bar 25 .. 124; the print at 0 belongs to the bar before it (-75 .. 24)
    assert_eq!(bar_of(t0 + 99, 25, 100), bar_of(t0 + 100, 25, 100));
    assert_eq!(bar_of(t0 + 40, 25, 100), bar_of(t0 + 99, 25, 100));
    assert_eq!(bar_of(t0, 25, 100) + 1, bar_of(t0 + 99, 25, 100));
    assert_eq!(bar_end(b, 25, 100), (b + 1) * 100 + 25);
    assert_eq!(bar_end(b, 0, 100), t0 + 100);
}

/// One print 10 ms into every `w`-ms bar: `lead` flat bars at 100.0 (the fill is the last of them), then the path, then one print 400 ms later so the last bar closes.
fn bar_tape(w: i64, lead: usize, path: &[f64]) -> (Vec<i64>, Vec<f64>, usize) {
    let t0 = (T0 / 1000) * 1000;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let mut put = |x: f64| {
        t.push(t0 + i64::try_from(p.len()).unwrap_or(0) * w + 10);
        p.push(x);
    };
    for _ in 0..lead {
        put(100.0);
    }
    for &x in path {
        put(x);
    }
    let (Some(&tl), Some(&pl)) = (t.last(), p.last()) else {
        return (t, p, 0);
    };
    t.push(tl + 400);
    p.push(pl);
    (t, p, lead - 1)
}

/// A short on a hand-made 100-ms tape (the price falls for 12 bars, then climbs back): rule R exits at the end of the first red bar after the fill, rule T at the end of the first bar back at >= 0 after the red
/// phase, both read on the independent histogram of the bar closes; the order fills at the first print `lat` after the bar's end. The same prints read on 250-ms bars give another signal time: the key is read.
#[test]
fn hundred_ms_bars_signal_at_the_end_of_the_bar_of_an_independent_histogram() {
    let mut path: Vec<f64> = (1..=12).map(|i| 100.0 - f64::from(i) * 0.05).collect();
    path.extend((1..=30).map(|i| 99.4 + f64::from(i) * 0.08));
    let w = 100;
    let (t, p, ie) = bar_tape(w, 300, &path);
    let last = t.len() - 1;
    // one print per bar: the closes are the prices, the bar of print i is the i-th bar
    let h = ref_hist(&p, 2, 39, 15);
    let b0 = bar_of(t[ie], 0, w);
    let ib = |b: i64| usize::try_from(b - bar_of(t[0], 0, w)).unwrap_or(0);
    let first_red = (b0 + 1..).find(|&b| h[ib(b)] < 0.0).unwrap_or(b0);
    let back = (first_red..).find(|&b| h[ib(b)] >= 0.0).unwrap_or(b0);
    assert!(
        first_red > b0 && back > first_red + 3,
        "a real red phase: {first_red} {back}"
    );
    let cfg = |rule: u8, bar_ms: i64| MacdCfg {
        mode: MacdMode::Only,
        rule,
        bar_ms,
        ..MacdCfg::OFF
    };
    let pos = PosIn {
        t: &t,
        p: &p,
        ie,
        entry_p: p[ie],
        sd: -1.0,
        lat: LAT,
        tick: TICK,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    };
    let none = (
        Exit {
            standing: None,
            kx: 0,
            kt: 0,
            xp: f64::NAN,
            how: 255,
            net: 0.0,
            mfe: 0.0,
            mae: 0.0,
        },
        Shape::NONE,
    );
    let run = |c: &MacdCfg| macd_exit(&pos, c, exit_at(&p, last)).unwrap_or(none);
    let (xr, sr) = run(&cfg(RULE_R, w));
    let (xt, st) = run(&cfg(RULE_T, w));
    assert_eq!(
        (sr.t_sig, sr.kind, xr.how),
        (bar_end(first_red, 0, w), 1, HOW_MACD)
    );
    assert_eq!((st.t_sig, xt.how), (bar_end(back, 0, w), HOW_MACD));
    for (x, s) in [(xr, sr), (xt, st)] {
        let m = t
            .iter()
            .position(|&v| v >= s.t_sig + LAT)
            .unwrap_or(usize::MAX);
        assert_eq!(x.kx, m);
        assert_eq!(x.xp.to_bits(), p[m].to_bits());
    }
    // the same prints on the stored 250-ms bars (2.5 prints a bar): the signal sits on the 250-ms grid and is the independent histogram's first red bar of the 250-ms closes
    let mut c250 = Vec::new();
    each_bar(&t, &p, 0, BUCKET_MS, 0, last, |gb, c, _, _| {
        c250.push((gb, c));
        false
    });
    let h250 = ref_hist(&c250.iter().map(|x| x.1).collect::<Vec<_>>(), 2, 39, 15);
    let b250 = bar_of(t[ie], 0, BUCKET_MS);
    let red250 = c250
        .iter()
        .zip(&h250)
        .find(|((b, _), &hv)| *b > b250 && hv < 0.0)
        .map_or(b250, |((b, _), _)| *b);
    let (x250, s250) = run(&cfg(RULE_R, BUCKET_MS));
    assert_eq!(
        (s250.t_sig, x250.how),
        (bar_end(red250, 0, BUCKET_MS), HOW_MACD)
    );
    assert_eq!((s250.t_sig - t[0] + 10) % BUCKET_MS, 0);
    assert_eq!((sr.t_sig - t[0] + 10) % w, 0);
}
