//! TK-1125, H-465: two settings of the MACD exit (owner: «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире» · «середина это 0 да. смена цвета») and
//! the re-arming on a new impulse (В-361). The second set equal to the first is rule P bit for bit; otherwise the exit is the first lower bar (or the return to zero) of an independent second histogram after
//! the middle found on an independent first one; the keys round trip; a rung is re-armed after a print at or through the live centre.

use super::engine::{rearm_from, Params};
use super::macd::{
    bar_end, bar_of, macd_exit, MacdCfg, MacdMode, PosIn, SecondSet, Shape, HOW_MACD, RULE_P,
};
use super::run::parse_base;
use super::walk::Exit;

const T0: i64 = 1_797_609_000_000;
const LEAD: usize = 400;
const W: i64 = 100;

fn ref_hist(c: &[f64], fast: u32, slow: u32, sig: u32) -> Vec<f64> {
    let ema = |xs: &[f64], n: u32| -> Vec<f64> {
        let a = 2.0 / (f64::from(n) + 1.0);
        let mut e: Vec<f64> = Vec::with_capacity(xs.len());
        for &x in xs {
            e.push(e.last().map_or(x, |&prev: &f64| a * x + (1.0 - a) * prev));
        }
        e
    };
    let (ef, es) = (ema(c, fast), ema(c, slow));
    let m: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sg = ema(&m, sig);
    m.iter().zip(&sg).map(|(a, b)| a - b).collect()
}

/// `LEAD` flat bars, then a seeded walk whose step keeps its direction for several bars; one print a bar, a last print 400 ms later.
fn tape(seed: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = |n: u64| {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) % n
    };
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let (mut x, mut step) = (10_000i32, 0i32);
    for i in 0..LEAD + 400 {
        if i >= LEAD {
            if rnd(9) == 0 {
                step = i32::try_from(rnd(13)).unwrap_or(0) - 6;
            }
            x += step + i32::try_from(rnd(3)).unwrap_or(0) - 1;
        }
        t.push(T0 + i64::try_from(i).unwrap_or(0) * W + 10);
        p.push(f64::from(x) / 100.0);
    }
    t.push(t[t.len() - 1] + 400);
    p.push(p[p.len() - 1]);
    (t, p)
}

fn cfg_of(second: Option<SecondSet>) -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        rule: RULE_P,
        bar_ms: W,
        second,
        ..MacdCfg::OFF
    }
}

fn exit_of(t: &[i64], p: &[f64], ie: usize, sd: f64, second: Option<SecondSet>) -> (Exit, Shape) {
    exit_with(t, p, ie, sd, &cfg_of(second))
}

fn exit_with(t: &[i64], p: &[f64], ie: usize, sd: f64, cfg: &MacdCfg) -> (Exit, Shape) {
    let last = t.len() - 1;
    let pos = PosIn {
        t,
        p,
        ie,
        entry_p: p[ie],
        sd,
        lat: 4,
        tick: 0.01,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    };
    let walked = Some(Exit {
        standing: None,
        kx: last,
        kt: last,
        xp: p[last],
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    });
    macd_exit(&pos, cfg, walked).expect("a walked position")
}

/// The signal bar of the two-setting exit on the independent histograms: `f` finds the middle, `s` ends the trail.
fn expect_z(f: &[f64], s: &[f64], b0: usize, zero: bool) -> Option<usize> {
    let mid = (b0..f.len()).find(|&b| f[b] > 0.0 && f[b - 1] <= 0.0)?;
    if !zero {
        return (mid + 1..s.len()).find(|&b| s[b] < s[b - 1]);
    }
    let green = (mid..s.len()).find(|&b| s[b] > 0.0)?;
    (green + 1..s.len()).find(|&b| s[b] <= 0.0)
}

#[test]
fn the_same_set_twice_is_rule_p_bit_for_bit() {
    let same = SecondSet {
        fast: MacdCfg::OFF.fast,
        slow: MacdCfg::OFF.slow,
        sig: MacdCfg::OFF.sig,
        zero: false,
    };
    let mut fired = 0;
    for seed in 0..60 {
        let (t, p) = tape(seed);
        for sd in [1.0, -1.0] {
            for ie in [LEAD + 20, LEAD + 77, LEAD + 140] {
                let one = exit_of(&t, &p, ie, sd, None);
                let two = exit_of(&t, &p, ie, sd, Some(same));
                assert_eq!(
                    format!("{one:?}"),
                    format!("{two:?}"),
                    "seed {seed} sd {sd} ie {ie}"
                );
                fired += usize::from(one.0.how == HOW_MACD);
            }
        }
    }
    assert!(fired > 300, "{fired}");
}

#[test]
fn after_the_middle_only_the_second_set_is_read() {
    for zero in [false, true] {
        let (mut fired, mut moved) = (0, 0);
        for seed in 0..60 {
            let (t, p) = tape(seed);
            for sd in [1.0, -1.0] {
                let ie = LEAD + 40;
                let set = SecondSet {
                    fast: 4,
                    slow: 78,
                    sig: 30,
                    zero,
                };
                let (x, s) = exit_of(&t, &p, ie, sd, Some(set));
                let n = p.len() - 1;
                let u = |f, sl, g| -> Vec<f64> {
                    ref_hist(&p[..n], f, sl, g).iter().map(|h| sd * h).collect()
                };
                let (f, s2) = (u(2, 39, 15), u(4, 78, 30));
                let Some(b) = expect_z(&f, &s2, ie, zero) else {
                    continue;
                };
                assert_eq!(x.how, HOW_MACD, "seed {seed} sd {sd} zero {zero}");
                assert_eq!(
                    s.t_sig,
                    bar_end(bar_of(t[b], 0, W), 0, W),
                    "seed {seed} sd {sd} zero {zero}"
                );
                fired += 1;
                moved += usize::from(exit_of(&t, &p, ie, sd, None).1.t_sig != s.t_sig);
            }
        }
        assert!(fired > 80 && moved > 20, "zero {zero}: {fired} {moved}");
    }
}

#[test]
fn the_keys_round_trip_and_refuse_a_half_set() {
    let b = "r2:10:p15:a0.33@1;mx=1;mr=P;mi=0;mf=2;ms=39;mg=15;mo=50;mw=100";
    let one = parse_base(b).unwrap();
    for tail in [
        ";zf=4;zs=78;zg=30",
        ";zf=4;zs=78;zg=30;zx=1;rn=1",
        ";rn=1",
        ";md=2000",
    ] {
        let two = parse_base(&format!("{b}{tail}")).unwrap();
        assert_ne!(one, two, "{tail}");
        let name = super::run::base_name(&two);
        let (_, keys) = name.split_once(';').unwrap();
        let back = parse_base(&format!("r2:10:p15:a0.33@1;{keys}")).unwrap();
        assert_eq!(back, two, "{tail}");
    }
    for bad in [
        ";zf=4",
        ";zf=4;zs=78",
        ";zx=1",
        ";zf=78;zs=4;zg=30",
        ";md=-1",
    ] {
        assert!(parse_base(&format!("{b}{bad}")).is_err(), "{bad}");
    }
    let t = b.replace("mr=P", "mr=T");
    assert!(parse_base(&format!("{t};zf=4;zs=78;zg=30")).is_err());
}

#[test]
fn a_new_impulse_starts_after_the_price_was_back_at_the_centre() {
    let d = super::tests::random_scan_data(11);
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
    let prm = |renew| Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 3,
        cap_mode: 1,
        reentry: true,
        lad: &super::run::LAD,
        macd: MacdCfg {
            renew,
            ..MacdCfg::OFF
        },
    };
    let last = sc.gx.len() - 1;
    let at = |k: usize| {
        let s = super::scan::sec_of(sc.t[k], sc.lat, sc.w0).max(0);
        sc.gx[usize::try_from(s).unwrap_or(0).min(last)]
    };
    let (mut waited, mut never) = (0, 0);
    for kx in (0..d.t.len()).step_by(7) {
        for sd in [1.0, -1.0] {
            assert_eq!(rearm_from(&sc, &prm(false), kx, HOW_MACD, sd), Some(kx + 1));
            assert_eq!(rearm_from(&sc, &prm(true), kx, 0, sd), Some(kx + 1));
            match rearm_from(&sc, &prm(true), kx, HOW_MACD, sd) {
                Some(k) => {
                    assert!(k >= kx + 2 && sd * (sc.p[k - 1] - at(k - 1)) >= 0.0);
                    assert!((kx + 1..k - 1).all(|j| sd * (sc.p[j] - at(j)) < 0.0 || at(j).is_nan()));
                    waited += usize::from(k > kx + 2);
                }
                None => never += 1,
            }
        }
    }
    assert!(waited > 20, "{waited} {never}");
}

#[test]
fn the_zero_line_exit_reads_the_colour_of_a_middle_on_the_fills_own_bar() {
    // the second set equal to the first: at the middle it is in the position's favour, so the exit is the first return to zero, wherever the middle stands
    let o = MacdCfg::OFF;
    let set = SecondSet {
        fast: o.fast,
        slow: o.slow,
        sig: o.sig,
        zero: true,
    };
    let (mut own_bar, mut later) = (0, 0);
    for seed in 0..40 {
        let (t, p) = tape(seed);
        let n = p.len() - 1;
        for sd in [1.0, -1.0] {
            let f: Vec<f64> = ref_hist(&p[..n], o.fast, o.slow, o.sig)
                .iter()
                .map(|h| sd * h)
                .collect();
            for ie in LEAD + 20..LEAD + 120 {
                let Some(b) = expect_z(&f, &f, ie, true) else {
                    continue;
                };
                let on_fill = f[ie] > 0.0 && f[ie - 1] <= 0.0;
                if !on_fill && ie % 10 != 0 {
                    continue;
                }
                let (x, s) = exit_of(&t, &p, ie, sd, Some(set));
                assert_eq!(x.how, HOW_MACD, "seed {seed} sd {sd} ie {ie}");
                assert_eq!(
                    s.t_sig,
                    bar_end(bar_of(t[b], 0, W), 0, W),
                    "seed {seed} sd {sd} ie {ie}"
                );
                own_bar += usize::from(on_fill);
                later += usize::from(!on_fill);
            }
        }
    }
    assert!(own_bar > 100 && later > 100, "{own_bar} {later}");
}

#[test]
fn the_run_labels_are_empty_when_the_second_set_was_not_in_favour() {
    let set = SecondSet {
        fast: 4,
        slow: 78,
        sig: 30,
        zero: false,
    };
    let (mut out, mut inside) = (0, 0);
    for seed in 0..60 {
        let (t, p) = tape(seed);
        let n = p.len() - 1;
        for sd in [1.0, -1.0] {
            let u = |f, sl, g| -> Vec<f64> {
                ref_hist(&p[..n], f, sl, g).iter().map(|h| sd * h).collect()
            };
            let (f, s2) = (u(2, 39, 15), u(4, 78, 30));
            let Some(b) = expect_z(&f, &s2, LEAD + 40, false) else {
                continue;
            };
            let (_, s) = exit_of(&t, &p, LEAD + 40, sd, Some(set));
            assert!(s.p_nrun >= 1.0, "seed {seed} sd {sd}");
            if s2[b - 1] > 0.0 {
                assert!(!s.brk_new.is_nan(), "seed {seed} sd {sd}");
                inside += 1;
            } else {
                assert!(
                    s.brk.is_nan() && s.brk_x1.is_nan() && s.brk_new.is_nan(),
                    "seed {seed} sd {sd}"
                );
                out += 1;
            }
        }
    }
    assert!(out > 5 && inside > 30, "{out} {inside}");
}

#[test]
fn the_signal_delay_moves_the_signal_exit_and_leaves_the_stop() {
    let (t, p) = tape(3);
    let mut moved = 0;
    for ie in (LEAD + 20..LEAD + 200).step_by(5) {
        for sd in [1.0, -1.0] {
            let a = exit_of(&t, &p, ie, sd, None);
            let late = MacdCfg {
                sig_delay_ms: 5 * W,
                ..cfg_of(None)
            };
            let b = exit_with(&t, &p, ie, sd, &late);
            if a.0.how == HOW_MACD && b.0.how == HOW_MACD {
                assert_eq!(a.1.t_sig, b.1.t_sig, "ie {ie} sd {sd}");
                assert_eq!(b.0.kx, a.0.kx + 5, "ie {ie} sd {sd}");
                moved += 1;
            }
        }
    }
    assert!(moved > 40, "{moved}");
}

#[test]
fn the_warm_up_covers_the_longer_set() {
    let one = cfg_of(None).warm_buckets();
    let set = SecondSet {
        fast: 4,
        slow: 78,
        sig: 30,
        zero: false,
    };
    assert_eq!(cfg_of(Some(set)).warm_buckets(), 2 * one);
}

#[test]
fn the_engine_takes_a_repeat_only_after_the_return_to_the_centre() {
    use super::engine::gen_counted;
    use super::macd::is_signal_how;
    let (mut repeats, mut fewer) = (0usize, 0usize);
    for seed in 0..12u64 {
        let d = super::tests::random_scan_data(500 + seed);
        let n = d.t.len();
        let i0 = d.t.partition_point(|&x| x < d.w0 + 4 + 600);
        let nact = super::scan::next_armed(&d.act);
        let sc = super::tests::scan_of(&d, &d.act, &nact, (0.0, 0.0), None);
        // a one-bar timer: a signal exit on nearly every lot, most of them away from the centre
        let run = |renew: bool, x: f64| {
            let prm = Params {
                share_min: 0.0,
                r10: &d.r10,
                r60: &d.r60,
                cap_n: 0,
                cap_mode: 1,
                reentry: true,
                lad: &super::run::LAD,
                macd: MacdCfg {
                    mode: MacdMode::Only,
                    kind: super::macd::ExitKind::Timer,
                    timer_k: 1,
                    renew,
                    stop: super::walk::StopCfg {
                        x,
                        refr: super::walk::StopRef::Fill,
                        grace_ms: 3_000,
                        restart: true,
                    },
                    ..MacdCfg::OFF
                },
            };
            let (mut led, mut out) = (super::engine::Ledger::new(), Vec::new());
            let mut dr = super::drops::Drops::default();
            gen_counted(&sc, i0, n - 100, &prm, &mut led, &mut out, None, &mut dr);
            out
        };
        for x in [0.0, 0.0004] {
            let (free, out) = (run(false, x), run(true, x));
            fewer += usize::from(out.len() < free.len());
            for f in out.iter().filter(|f| is_signal_how(f.how)) {
                let next = out
                    .iter()
                    .filter(|g| g.sd == f.sd && g.rung == f.rung && g.ie > f.ie)
                    .min_by_key(|g| g.ie);
                let Some(g) = next else { continue };
                let last = sc.gx.len() - 1;
                let back = (f.kx + 1..g.ie).any(|k| {
                    let s = super::scan::sec_of(sc.t[k], sc.lat, sc.w0).max(0);
                    let c = sc.gx[usize::try_from(s).unwrap_or(0).min(last)];
                    f.sd * (sc.p[k] - c) >= 0.0
                });
                assert!(back, "seed {seed} x {x}: a repeat without the centre");
                repeats += 1;
            }
        }
    }
    assert!(repeats > 20 && fewer > 3, "{repeats} {fewer}");
}
