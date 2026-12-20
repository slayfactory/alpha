//! Tests of the retune axes (`run::Extras`, `filter::FilterParams`, `filter::centre_tau`): the live values give the stored numbers bit for bit, the entry engine's filter equals the walker's own copy at other constants, the base grammar.

use super::filter::{centre_tau, grid_filter, grid_filter_fp, FilterParams, STEP};
use super::run::{base_name, parse_base, Base, Extras, LAD};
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
    for bad in [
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
