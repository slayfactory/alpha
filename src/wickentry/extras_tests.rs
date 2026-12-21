//! Tests of the retune axes (`run::Extras`, `filter::FilterParams`, `filter::centre_tau`): the live values give the stored numbers bit for bit, the entry engine's filter equals the walker's own copy at other constants, the base grammar.

use super::filter::{centre_tau, grid_filter, grid_filter_fp, FilterParams, STEP};
use super::grid::gate_mask;
use super::run::{base_name, natr_band_mask, parse_base, parse_plain_base, Base, Extras, LAD};
use crate::wickwalk::kernel;

const T0: i64 = 1_790_000_000_000;

fn tape() -> (Vec<i64>, Vec<f64>) {
    let mut s: u64 = 5;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    let (mut tt, mut pp) = (T0, 10_000i64);
    for _ in 0..60_000 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        tt += 50 + i64::try_from((s >> 33) % 300).unwrap_or(0);
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        pp += i64::try_from((s >> 33) % 7).unwrap_or(0) - 3;
        t.push(tt);
        p.push(f64::from(i32::try_from(pp).unwrap_or(0)) / 100.0);
    }
    (t, p)
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn same_all(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(*x, *y))
}

#[test]
fn live_filter_params_are_the_constants() {
    let (t, p) = tape();
    let w0 = T0 - 7_200_000;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    assert!(ns > 4_000);
    let a = grid_filter(&t, &p, w0, ns);
    let b = grid_filter_fp(&t, &p, w0, ns, &FilterParams::LIVE);
    assert!(same_all(&a.0, &b.0) && same_all(&a.1, &b.1) && same_all(&a.2, &b.2));
    // the walker's copy at the live constants
    let w = kernel::grid_filter(&t, &p, w0, ns);
    assert!(same_all(&a.1, &w.1) && same_all(&a.2, &w.2));
}

#[test]
fn entry_filter_equals_the_walker_copy_at_other_constants() {
    let (t, p) = tape();
    let w0 = T0 - 7_200_000 + 250;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    for fp in [
        FilterParams {
            kg: 0.025,
            ..FilterParams::LIVE
        },
        FilterParams {
            kg: 0.14,
            ..FilterParams::LIVE
        },
        FilterParams {
            cl: 2.5,
            ..FilterParams::LIVE
        },
        FilterParams {
            nw: 600,
            ..FilterParams::LIVE
        },
        FilterParams {
            nw: 3600,
            ..FilterParams::LIVE
        },
        FilterParams {
            sfloor: 4e-4,
            ..FilterParams::LIVE
        },
        FilterParams {
            kg: 0.14,
            cl: 6.0,
            nw: 900,
            sfloor: 1e-4,
        },
    ] {
        let a = grid_filter_fp(&t, &p, w0, ns, &fp);
        let b = kernel::grid_filter_fp(&t, &p, w0, ns, &fp);
        assert!(same_all(&a.0, &b.0), "{fp:?}: y");
        assert!(same_all(&a.1, &b.1), "{fp:?}: c");
        assert!(same_all(&a.2, &b.2), "{fp:?}: sigma");
    }
}

#[test]
fn engine_centre_tau_equals_the_walker_copy_and_the_live_centre() {
    let (t, p) = tape();
    let w0 = T0 - 7_200_000;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    let (y, c, sg) = grid_filter(&t, &p, w0, ns);
    for tau in [10.0, 20.0, 40.0, 83.0] {
        let a = centre_tau(&y, &sg, 1.0 / tau);
        let b = kernel::centre_tau(&y, &sg, 1.0 / tau);
        assert!(same_all(&a, &b), "tau {tau}");
    }
    // a memory of 20 s is the gain 0.05 of the filter itself
    assert!(same_all(&centre_tau(&y, &sg, 1.0 / 20.0), &c));
}

#[test]
fn extras_grammar() {
    let live = parse_base("r2:10:p15:a0.33@1").unwrap();
    // a tail at the stored values is the plain base
    assert_eq!(
        live,
        parse_base("r2:10:p15:a0.33@1;kg=0.05;nw=1800;ls=1;ln=10").unwrap()
    );
    let ex =
        parse_base("r3:0.33:0:1:0;kg=0.025;taux=40;topn=10;rg=2.5;dmax=6;ls=2;lk=1;ln=11").unwrap();
    let Base::Ex(b) = &ex else {
        panic!("not an extras base")
    };
    assert_eq!(b.ex.fp.kg, 0.025);
    assert_eq!(b.ex.taux, 40.0);
    assert_eq!(b.ex.topn, 10);
    assert_eq!(b.ex.ladder().len(), 11);
    assert_eq!(b.ex.ladder().first().copied(), Some(2.0));
    assert_eq!(b.ex.ladder().last().copied(), Some(64.0));
    assert_eq!(ex.core(), &parse_base("r3:0.33:0:1:0").unwrap());
    assert_eq!(
        base_name(&ex),
        "r3:gate0.33-capnone-reoff;kg=0.025;taux=40;topn=10;rg=2.5;dmax=6;ls=2;lk=1;ln=11"
    );
    let np = parse_base("r2:10:p15:a0.33@1;np=1").unwrap();
    assert!(np.extras().np && !live.extras().np);
    assert_eq!(
        base_name(&np),
        "r2:10:p15:a0.33@1;np=1".replace("r2:10:p15:a0.33@1", &base_name(&live))
    );
    assert_eq!(parse_base("r2:10:p15:a0.33@1;np=0").unwrap(), live);
    // TK-1125 volatility cut-off study: `rg=0` is the gate off, it keeps its own name
    let off = parse_base("r2:10:p15:a0.33@1;rg=0").unwrap();
    assert_eq!(off.extras().rg, 0.0);
    assert!(base_name(&off).ends_with(";rg=0"));
    assert_ne!(off, live);
    // the NATR bounds (TK-1125): % of the price, 0 = none; a base at the stored values stays the plain base, a base with a bound keeps its own name
    let nb = parse_base("r2:10:p15:a0.33@1;np=1;nlo=0.5;nhi=2;nsrc=24").unwrap();
    let e = nb.extras();
    assert_eq!((e.nlo, e.nhi, e.nsrc), (0.5, 2.0, 24));
    assert!(e.natr_cut() && !live.extras().natr_cut());
    assert!(base_name(&nb).ends_with(";np=1;nlo=0.5;nhi=2;nsrc=24"));
    assert_eq!(
        parse_base("r2:10:p15:a0.33@1;nlo=0;nhi=0;nsrc=3").unwrap(),
        live
    );
    assert!(parse_plain_base("r2:10:p15:a0.33@1;np=1").is_ok());
    for refused in ["nlo=0.5", "nhi=2", "nsrc=24"] {
        assert!(
            parse_plain_base(&format!("r2:10:p15:a0.33@1;{refused}")).is_err(),
            "{refused}"
        );
    }
    for bad in [
        "r3:0.33:0:1:0;nlo=-1",
        "r3:0.33:0:1:0;nhi=nan",
        "r3:0.33:0:1:0;nlo=2;nhi=2",
        "r3:0.33:0:1:0;nlo=3;nhi=2",
        "r3:0.33:0:1:0;nsrc=5",
        "r3:0.33:0:1:0;rg=-0.5",
        "r3:0.33:0:1:0;rg=nan",
        "r3:0.33:0:1:0;kg=0",
        "r3:0.33:0:1:0;kg=2",
        "r3:0.33:0:1:0;nw=300",
        "r3:0.33:0:1:0;nw=9000",
        "r3:0.33:0:1:0;ln=0",
        "r3:0.33:0:1:0;lk=10;ln=3",
        "r3:0.33:0:1:0;topn=0",
        "r3:0.33:0:1:0;taux=-1",
        "r3:0.33:0:1:0;zz=1",
        "r3:0.33:0:1:0;kg",
        "r3:0.33:0:1:0;np=2",
    ] {
        assert!(parse_base(bad).is_err(), "{bad}");
    }
}

/// TK-1125: the gate at 0 sigma is off: every armed second whose sigma is known passes, also one with no print before it (range 0); an unknown sigma still blocks it.
#[test]
fn range_gate_zero_arms_every_selector_second_with_a_known_sigma() {
    let sel = [true, true, true, true, false];
    let r = [0.0, 0.5, 2.0, 0.0, 9.0];
    let sg = [1.0, 1.0, 1.0, f64::NAN, 1.0];
    assert_eq!(
        gate_mask(&sel, &r, &sg, 0.0),
        vec![true, true, true, false, false]
    );
    assert_eq!(
        gate_mask(&sel, &r, &sg, 1.0),
        vec![false, false, true, false, false]
    );
}

/// TK-1125: the NATR band is strict on both sides, 0 = no bound, an unknown NATR is never inside, seconds outside `lo..hi` are false.
#[test]
fn natr_band_mask_is_strict_and_reads_the_minute_of_the_second() {
    use super::run::T0_MS;
    // minutes 0.. of T0_MS: 0.390625 %, 0.78125 %, 1.5625 %, 3.125 %, NaN (powers of two: exact in f32, so that the strict bounds are tested on a tie)
    let natr = [0.00390625f32, 0.0078125, 0.015625, 0.03125, f32::NAN];
    // a grid that starts at the minute 1 (T0_MS + 60 s), 1 s steps: seconds 0 - 59 are minute 1, 60 - 119 minute 2, ...
    let w0 = T0_MS + 60_000;
    let at = |nlo: f64, nhi: f64| natr_band_mask(&natr, w0, 0, 300, 300, nlo, nhi);
    let first_true = |m: &[bool]| (m.iter().position(|&b| b), m.iter().filter(|&&b| b).count());
    // no bound: every second whose NATR is known (minutes 1 - 3 = 180 seconds)
    assert_eq!(first_true(&at(0.0, 0.0)), (Some(0), 180));
    // > 0.78125 %: minute 1 (equal) is out (strict), minutes 2 and 3 are in
    assert_eq!(first_true(&at(0.78125, 0.0)), (Some(60), 120));
    // < 1.5625 %: only minute 1 (0.78125 %); minute 2 (equal) is out
    assert_eq!(first_true(&at(0.0, 1.5625)), (Some(0), 60));
    // 0.78125 < NATR < 3.125: minute 2 only
    assert_eq!(first_true(&at(0.78125, 3.125)), (Some(60), 60));
    // outside the asked range of seconds nothing is armed
    let m = natr_band_mask(&natr, w0, 30, 90, 300, 0.0, 0.0);
    assert_eq!(first_true(&m), (Some(30), 60));
}

#[test]
fn live_ladder_is_the_stored_one() {
    let l = Extras::LIVE.ladder();
    assert_eq!(l.len(), LAD.len());
    assert!(l
        .iter()
        .zip(LAD.iter())
        .all(|(a, b)| a.to_bits() == b.to_bits()));
}

/// The one-position netting of the engine's exits (`np=1`) is the walker's accounting: every row of every fill, bit for bit, on a window where opposite fills arrive inside open positions.
#[test]
fn net_one_position_equals_the_onepos_walker_row_by_row() {
    use super::engine::{net_one_position, Fill, HOW_NET};
    use super::filter::tick_round;
    use super::walk::walk_centre;
    use crate::wickwalk::kernel::{Fill as WFill, Window};
    use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
    use crate::wickwalk::position::{position_walk, PosOut};
    let (t, p) = tape();
    let w0 = T0 - 3_600_000;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    let (_, c, _) = grid_filter(&t, &p, w0, ns);
    let (tick, lat) = (0.01, 4i64);
    let mut s: u64 = 11;
    let mut next = |m: u64| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) % m
    };
    let mut fills: Vec<Fill> = Vec::new();
    let mut wf: Vec<WFill> = Vec::new();
    let mut ie = 40usize;
    while ie < t.len() - 400 {
        let sd = if next(2) == 0 { 1.0 } else { -1.0 };
        let ep = p[ie];
        let off = f64::from(i32::try_from(next(34)).unwrap_or(0)) - 3.0;
        let tgt = tick_round(ep + sd * off * tick, sd, tick);
        let Some(x) = walk_centre(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt) else {
            ie += 1;
            continue;
        };
        fills.push(Fill {
            rung: 0,
            sd,
            ie,
            t_in: t[ie],
            p_in: ep,
            level: ep,
            centre: 0.0,
            sigma: 0.0,
            unit: 0.0,
            target: tgt,
            sec: 0,
            kx: x.kx,
            t_out: t[x.kx],
            p_out: x.xp,
            how: x.how,
            net: x.net,
            mfe: x.mfe,
            mae: x.mae,
            nth: 0,
            share: 0.0,
            nsame: 0,
            shape: super::macd::Shape::NONE,
        });
        wf.push(WFill {
            sd,
            ie,
            ep,
            level: ep,
            tgt,
            sec: 0,
        });
        ie += 20 + usize::try_from(next(160)).unwrap_or(0);
    }
    assert!(fills.len() > 150, "{} fills", fills.len());
    let w = Window {
        t: &t,
        p: &p,
        tick,
        lat,
        gcx: &c,
        own_gc: true,
        w0,
    };
    let mut x = vec![[0.0f64; 8]; wf.len()];
    let mut out = PosOut::default();
    position_walk(&w, &wf, &mut x, &mut out);
    let before: Vec<Fill> = fills.clone();
    net_one_position(&t, &p, lat, &mut fills);
    let netted = fills.iter().filter(|f| f.how == HOW_NET).count();
    assert!(
        netted > 10,
        "only {netted} netted fills: the window does not test the netting"
    );
    for (i, (f, r)) in fills.iter().zip(&x).enumerate() {
        let got = [
            f64_from_usize(f.kx),
            f64_from_i64(f.t_out),
            f.p_out,
            f64::from(f.how),
            f.net,
            f.mfe,
            f.mae,
        ];
        for (j, (g, w)) in got.iter().zip(r).enumerate() {
            assert!(same(*g, *w), "fill {i} column {j}: {g} vs {w}");
        }
    }
    // the fills the netting did not touch keep their own exits
    for (a, b) in before.iter().zip(&fills) {
        if b.how != HOW_NET {
            assert!(same(a.net, b.net) && a.kx == b.kx);
        }
    }
}

/// TK-1125 run K: the spacing key `lr` and the stop key `ihs` parse, validate and print back; off (the default) they leave the stored base string and the stored ladder as they were.
#[test]
fn spacing_and_stop_keys_parse_validate_and_print_back() {
    let plain = "r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10";
    let b = parse_base(plain).unwrap();
    let e = b.extras();
    assert!(e.lr.to_bits() == 0.0f64.to_bits() && e.ihs.to_bits() == 0.0f64.to_bits());
    assert!(!base_name(&b).contains("lr=") && !base_name(&b).contains("ihs="));
    // the stored list from rung 2: 1.5 ... 32, times 0.25
    let want: Vec<f64> = [1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0]
        .iter()
        .map(|m| m * 0.25)
        .collect();
    assert!(same_all(&e.ladder(), &want));
    let k = parse_base(&format!("{plain};lr=1.4;ihs=0.1")).unwrap();
    assert!((k.extras().lr - 1.4).abs() < 1e-15 && (k.extras().ihs - 0.1).abs() < 1e-15);
    assert!((k.extras().stop_frac() - 0.001).abs() < 1e-15);
    assert!(base_name(&k).ends_with(";lr=1.4;ihs=0.1"));
    for bad in [
        "lr=1", "lr=0.5", "lr=-2", "lr=inf", "ihs=-0.1", "ihs=100", "ihs=nan",
    ] {
        assert!(
            parse_base(&format!("{plain};{bad}")).is_err(),
            "{bad} must not parse"
        );
    }
    // lr = 0 and ihs = 0 are the stored values
    assert_eq!(parse_base(&format!("{plain};lr=0;ihs=0")).unwrap(), b);
}

/// TK-1125 run K: the impulse-extreme stop `ihs` and the MACD exit `mx` are refused together (the MACD exit overrides the stop exits); each alone, and `ihs=0` with `mx`, still parse.
#[test]
fn the_impulse_stop_and_the_macd_exit_are_refused_together() {
    let plain = "r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10";
    for mx in ["mx=1", "mx=2"] {
        let err = parse_base(&format!("{plain};ihs=0.1;{mx}"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("ihs") && err.contains("MACD"), "{mx}: {err}");
        // the order of the keys does not matter
        assert!(
            parse_base(&format!("{plain};{mx};ihs=0.2")).is_err(),
            "{mx}"
        );
        // ihs = 0 is off: no conflict
        assert!(parse_base(&format!("{plain};{mx};ihs=0")).is_ok(), "{mx}");
        assert!(parse_base(&format!("{plain};{mx}")).is_ok(), "{mx}");
    }
    assert!(parse_base(&format!("{plain};mx=0;ihs=0.1")).is_ok());
    assert!(parse_base(&format!("{plain};ihs=0.1")).is_ok());
}

/// TK-1125 combos: the stop's window keys. `sp` (default 1: the window belongs to the position and restarts at every fill of the side; 0: the lot's own window) is printed only when it is not the default, needs the stop distance, and
/// round-trips through the name.
#[test]
fn the_stop_window_keys_parse_and_print_back() {
    let plain = "r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10";
    let k = parse_base(&format!("{plain};ihs=0.3;sr=f;sg=2")).unwrap();
    assert!(k.extras().sp && k.extras().stop_cfg().restart);
    assert!(
        base_name(&k).ends_with(";ihs=0.3;sr=f;sg=2"),
        "{}",
        base_name(&k)
    );
    // the default written out is the same cell
    assert_eq!(
        parse_base(&format!("{plain};ihs=0.3;sr=f;sg=2;sp=1")).unwrap(),
        k
    );
    let l = parse_base(&format!("{plain};ihs=0.3;sr=f;sg=2;sp=0")).unwrap();
    assert!(!l.extras().sp && !l.extras().stop_cfg().restart && l != k);
    assert!(
        base_name(&l).ends_with(";ihs=0.3;sr=f;sg=2;sp=0"),
        "{}",
        base_name(&l)
    );
    // the name's extras tail (after the cell name) parses back to the same base
    let plain_core = plain.split_once(';').unwrap().0;
    let name = base_name(&l);
    let tail_back = name.split_once(';').unwrap().1;
    assert_eq!(
        parse_base(&format!("{plain_core};{tail_back}")).unwrap(),
        l,
        "{name}"
    );
    // the window needs the stop distance; the flag is 0 or 1
    assert!(parse_base(&format!("{plain};sp=0")).is_err());
    assert!(parse_base(&format!("{plain};sp=1")).is_ok());
    assert!(parse_base(&format!("{plain};ihs=0.3;sg=2;sp=2")).is_err());
}

/// The geometric ladder starts at the stored multiple of rung `lk`, multiplies by `lr` per rung, takes `ln` rungs and scales by `ls`.
#[test]
fn the_geometric_ladder_starts_at_the_stored_multiple() {
    let e = Extras {
        ls: 0.25,
        lk: 2,
        ln: 4,
        lr: 2.0,
        ..Extras::LIVE
    };
    assert!(same_all(&e.ladder(), &[0.375, 0.75, 1.5, 3.0]));
    let e = Extras {
        ls: 1.0,
        lk: 0,
        ln: 5,
        lr: 1.5,
        ..Extras::LIVE
    };
    assert!(same_all(&e.ladder(), &[0.5, 0.75, 1.125, 1.6875, 2.53125]));
    // the same first rung and count as the stored list
    let st = Extras {
        lk: 3,
        ln: 6,
        ..Extras::LIVE
    }
    .ladder();
    let ge = Extras {
        lk: 3,
        ln: 6,
        lr: 1.4,
        ..Extras::LIVE
    }
    .ladder();
    assert!(st.len() == ge.len() && same(st[0], ge[0]));
}

/// The base exit with a stop (`walk_centre_stop`) against a print-by-print oracle: a stop that is never reached gives `walk_centre`'s exit bit for bit; a stop that is reached first closes the position at that print, taker, how 4.
#[test]
fn the_walk_with_a_stop_closes_at_the_first_print_through_it() {
    use super::filter::tick_round;
    use super::walk::{walk_centre, walk_centre_stop, HOW_STOP, MK, TK};
    let (t, p) = tape();
    let w0 = T0 - 3_600_000;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    let (_, c, _) = grid_filter(&t, &p, w0, ns);
    let (tick, lat) = (0.01f64, 4i64);
    let mut s: u64 = 23;
    let mut next = |m: u64| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) % m
    };
    let (mut stops, mut equal, mut cases) = (0usize, 0usize, 0usize);
    let mut ie = 50usize;
    while ie < t.len() - 600 {
        let sd = if next(2) == 0 { 1.0 } else { -1.0 };
        let ep = p[ie];
        let off = f64::from(i32::try_from(next(30)).unwrap_or(0)) + 1.0;
        let tgt = tick_round(ep + sd * off * tick, sd, tick);
        // a stop 1 ... 40 ticks beyond the entry on the losing side
        let stop = ep - sd * (f64::from(i32::try_from(next(40)).unwrap_or(0)) + 1.0) * tick;
        let (Some(x), Some(y)) = (
            walk_centre_stop(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt, stop),
            walk_centre(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt),
        ) else {
            ie += 1;
            continue;
        };
        cases += 1;
        let j = ie + t[ie..].iter().take_while(|&&v| v < t[ie] + lat).count();
        let hit = |k: usize| sd * (stop - p[k]) >= 0.0;
        if x.how == HOW_STOP {
            stops += 1;
            assert!(hit(x.kx), "ie {ie}: the stop print is not through the stop");
            assert!(
                (j..x.kx).all(|k| !hit(k)),
                "ie {ie}: an earlier print was through the stop"
            );
            assert!(
                x.kx <= y.kx,
                "ie {ie}: the stop closes after the plain exit"
            );
            assert!(same(x.xp, p[x.kx]));
            let net = sd * (x.xp - ep) / ep * 1e4 - MK - TK;
            assert!(same(x.net, net), "ie {ie}: net {} vs {net}", x.net);
        } else {
            equal += 1;
            assert!(
                same(x.net, y.net)
                    && x.kx == y.kx
                    && x.how == y.how
                    && same(x.xp, y.xp)
                    && same(x.mfe, y.mfe)
                    && same(x.mae, y.mae),
                "ie {ie}: {x:?} vs {y:?}"
            );
            if x.how == 0 {
                assert!(
                    (j..=x.kx).all(|k| !hit(k)),
                    "ie {ie}: the stop was through before the centre exit"
                );
            }
        }
        // stop 0 is no stop
        let z = walk_centre_stop(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt, 0.0).unwrap();
        assert!(same(z.net, y.net) && z.kx == y.kx && z.how == y.how);
        ie += 7 + usize::try_from(next(60)).unwrap_or(0);
    }
    assert!(
        cases > 300 && stops > 40 && equal > 40,
        "{cases} {stops} {equal}"
    );
}

/// TK-1125 combos: the stop with a grace window (`walk_centre_stop_at`). A stop print is never earlier than `arm_t`; with no window (`arm_t` at the fill) or none (`i64::MIN`) the exit is `walk_centre_stop`'s bit for bit; a window that
/// outlasts the tape is `walk_centre` (no stop); a stop that fires after the window is the first print through it from the window's end.
#[test]
fn the_stop_is_disarmed_for_the_grace_window_after_the_fill() {
    use super::filter::tick_round;
    use super::walk::{walk_centre, walk_centre_stop, walk_centre_stop_at, HOW_STOP};
    let (t, p) = tape();
    let w0 = T0 - 3_600_000;
    let ns = usize::try_from((t[t.len() - 1] - w0).div_euclid(STEP) + 1).unwrap_or(0);
    let (_, c, _) = grid_filter(&t, &p, w0, ns);
    let (tick, lat) = (0.01f64, 4i64);
    let mut s: u64 = 41;
    let mut next = |m: u64| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) % m
    };
    let (mut late_stops, mut cases, mut shifted) = (0usize, 0usize, 0usize);
    let mut ie = 50usize;
    while ie < t.len() - 600 {
        let sd = if next(2) == 0 { 1.0 } else { -1.0 };
        let ep = p[ie];
        let off = f64::from(i32::try_from(next(30)).unwrap_or(0)) + 1.0;
        let tgt = tick_round(ep + sd * off * tick, sd, tick);
        let stop = ep - sd * (f64::from(i32::try_from(next(15)).unwrap_or(0)) + 1.0) * tick;
        let grace = i64::try_from(next(4_000)).unwrap_or(0);
        let arm_t = t[ie] + grace;
        let j = ie + t[ie..].iter().take_while(|&&v| v < t[ie] + lat).count();
        let hit = |k: usize| sd * (stop - p[k]) >= 0.0;
        let (Some(x), Some(u), Some(y), Some(z)) = (
            walk_centre_stop_at(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt, stop, arm_t),
            walk_centre_stop(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt, stop),
            walk_centre(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt),
            walk_centre_stop_at(
                &t,
                &p,
                ie,
                ep,
                sd,
                tick,
                lat,
                &c,
                w0,
                ep,
                tgt,
                stop,
                i64::MAX,
            ),
        ) else {
            ie += 1;
            continue;
        };
        cases += 1;
        // a stop print is armed: no earlier than the window's end, through the stop, and no armed print before it is
        if x.how == HOW_STOP {
            assert!(
                t[x.kx] >= arm_t && hit(x.kx),
                "ie {ie}: the stop print is not armed or not through"
            );
            assert!(
                (j..x.kx).all(|k| t[k] < arm_t || !hit(k)),
                "ie {ie}: an armed print before the stop print was through the stop"
            );
            assert!(same(x.xp, p[x.kx]));
            if u.how != HOW_STOP || u.kx != x.kx {
                late_stops += 1;
            }
        } else if x.how == 0 {
            assert!(
                (j..=x.kx).all(|k| t[k] < arm_t || !hit(k)),
                "ie {ie}: the centre exit came after an armed print through the stop"
            );
        }
        // the window can only move the exit later or turn a stop into the centre exit / the end, never make a stop earlier
        if x.how != u.how || x.kx != u.kx {
            shifted += 1;
            assert!(
                u.how == HOW_STOP,
                "ie {ie}: only a stop that fell inside the window is moved: {u:?} vs {x:?}"
            );
        }
        // no window (the window ends at the fill's print): the plain stop; a window past the tape: no stop at all
        let z0 = walk_centre_stop_at(&t, &p, ie, ep, sd, tick, lat, &c, w0, ep, tgt, stop, t[ie])
            .unwrap();
        assert!(z0.kx == u.kx && z0.how == u.how && same(z0.net, u.net));
        assert!(z.kx == y.kx && z.how == y.how && same(z.net, y.net) && same(z.xp, y.xp));
        ie += 7 + usize::try_from(next(60)).unwrap_or(0);
    }
    assert!(
        cases > 300 && late_stops > 10 && shifted > 10,
        "{cases} {late_stops} {shifted}"
    );
}
