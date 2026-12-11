//! TK-865 (owner 05.12, far part of the exit): `fp` splits every lot into the main part (the ladder, absolute take sizes unchanged) and the far part (its own exit: `fz` far take, `fza` / `fzr` trail,
//! `fzf` return depth, `fzt` time); all keys default to 0 = off (the earlier exit, byte for byte). Short: entry 100, NATR 0,5 %, ladder 2 × 25 % of the lot at 99,5 / 99,0.

use super::*;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{sim_fill_mem, LevelCtx, Units};

const D: usize = 3;
const N: i64 = 1_000_000_000; // 1000 $ lot, micro-USD
/// Entry moment: the day offset in ms; the tape follows it.
const E0: u32 = 1_000;

fn ex_far() -> ExitCfg {
    let mut ex = ex_test();
    ex.be_mode = 1; // the base: breakeven off
    ex.s_pm = 2500; // stop 2,5 %
    ex.lat_ms = 0;
    ex
}

fn lc0() -> LevelCtx {
    LevelCtx {
        lp: -px(98.0),
        far: -px(98.0),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    }
}

fn run(ticks: &[(u32, f64)], ex: &ExitCfg) -> TickOut {
    let v: Vec<Tick> = ticks
        .iter()
        .map(|&(off, p)| Tick::new(px(p), off, false))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), D), Arc::new(v));
    let src = MemSrc(m);
    sim_fill_mem(
        &src,
        "TEST",
        D as i64 * DAY_MS + i64::from(E0),
        -px(100.0),
        Side::Short,
        Units::from(NATR),
        ex,
        lc0(),
        N,
        0,
        None,
    )
}

fn money(o: &TickOut) -> i128 {
    o.legs
        .iter()
        .map(|l| i128::from(l.u) * i128::from(l.px))
        .sum()
}

fn size(o: &TickOut) -> i64 {
    o.legs.iter().map(|l| l.u).sum()
}

#[test]
fn far_part_with_inherited_rules_equals_the_lot_exit() {
    // take 1 at 99,5, then the stop 102,5 by the trade 102,6 — the base lot: 25 % take, 75 % stop
    let ticks = [(2_000, 99.4), (3_000, 102.6)];
    let base = run(&ticks, &ex_far());
    assert_eq!((base.takes, base.kind), (1, ExitKind::HardStop));
    let mut ex = ex_far();
    ex.fp_pct = 50;
    let out = run(&ticks, &ex);
    assert_eq!(out.kind, ExitKind::HardStop);
    assert_eq!((out.takes, out.exit_ms), (base.takes, base.exit_ms));
    assert_eq!(size(&out), size(&base));
    assert_eq!(money(&out), money(&base), "the same money leg by leg");
    // the take legs first (the first leg of a lot with takes is a take), then the exits
    assert!(out.legs[0].maker && out.legs[0].px == px(99.5) && out.legs[0].u == N / 4);
    assert_eq!(out.legs.len(), 3);
}

#[test]
fn far_take_is_a_limit_order_filled_strictly_through_and_closes_the_far_part_only() {
    let mut ex = ex_far();
    ex.fp_pct = 50;
    ex.fz_m = 3000; // 3 NATR = 98,5
                    // 98,5 itself is a touch, not a fill; the main takes (99,5; 99,0) are filled
    let touch = run(&[(2_000, 98.5), (3_000, 102.6)], &ex);
    assert_eq!(touch.takes, 2, "only the main takes");
    assert_eq!(touch.kind, ExitKind::HardStop);
    let through = run(&[(2_000, 98.4), (3_000, 102.6)], &ex);
    assert_eq!(through.takes, 4, "two main takes + two far steps");
    assert_eq!(through.kind, ExitKind::Takes);
    assert_eq!(through.exit_ms, D as i64 * DAY_MS + 2_000);
    assert_eq!(size(&through), N);
    assert!(through.legs.iter().all(|l| l.maker));
    let far: Vec<_> = through
        .legs
        .iter()
        .filter(|l| l.px == px(98.5))
        .map(|l| l.u)
        .collect();
    assert_eq!(far, vec![N / 4, N / 4]);
}

#[test]
fn far_time_exit_closes_the_far_part_by_time_and_the_main_part_keeps_its_exit() {
    let mut ex = ex_far();
    ex.fp_pct = 50;
    ex.fza_m = -1; // no trail
    ex.fzt_min = 1;
    // 61 000 ms = entry + 1 min → the far part leaves at 99,8 (market); the main remainder — by the stop at 102,6
    let out = run(&[(30_000, 99.9), (61_500, 99.8), (100_000, 102.6)], &ex);
    assert_eq!(out.kind, ExitKind::HardStop, "any part stopped → stop");
    assert_eq!(out.exit_ms, D as i64 * DAY_MS + 100_000);
    let exits: Vec<_> = out.legs.iter().filter(|l| !l.maker).collect();
    assert_eq!(exits.len(), 2);
    assert_eq!((exits[0].px, exits[0].u), (px(99.8), N / 2));
    assert_eq!((exits[1].px, exits[1].u), (px(102.6), N / 2));
    // without `fzt` the far part rides to the stop together
    ex.fzt_min = 0;
    let rides = run(&[(30_000, 99.9), (61_500, 99.8), (100_000, 102.6)], &ex);
    assert!(rides.legs.iter().all(|l| l.px == px(102.6)));
}

#[test]
fn far_trail_is_its_own_and_can_be_switched_off() {
    let mut ex = ex_far();
    ex.a_m = 1000; // the trail arms at 1 NATR in profit, pullback 1 NATR
    ex.r_m = 1000;
    ex.fp_pct = 50;
    // low 99,0 (arms at 99,5), the trail 99,5; 99,6 closes the lot's remainder; then the stop 102,6
    let ticks = [(2_000, 99.0), (3_000, 99.6), (4_000, 102.6)];
    let inherit = run(&ticks, &ex);
    assert!(inherit
        .legs
        .iter()
        .filter(|l| !l.maker)
        .all(|l| l.px == px(99.6)));
    assert_eq!(inherit.kind, ExitKind::Trail);
    ex.fza_m = -1;
    let none = run(&ticks, &ex);
    let exits: Vec<_> = none.legs.iter().filter(|l| !l.maker).collect();
    assert_eq!(
        (exits[0].px, exits[0].u),
        (px(99.6), N / 4),
        "main remainder by its trail"
    );
    assert_eq!(
        (exits[1].px, exits[1].u),
        (px(102.6), N / 2),
        "far part — no trail, to the stop"
    );
    // a wide own trail (3 NATR): the far part is still in at 99,6 and leaves at the stop
    ex.fza_m = 1000;
    ex.fzr_m = 3000;
    let wide = run(&ticks, &ex);
    let exits: Vec<_> = wide.legs.iter().filter(|l| !l.maker).collect();
    assert_eq!(exits[1].px, px(102.6));
}

#[test]
fn keys_default_off_validate_and_fingerprint_only_when_on() {
    let (_, p0) = parse_variant("x ew=5").expect("parse");
    let e = &p0.exit;
    assert_eq!(
        (e.fp_pct, e.fz_m, e.fza_m, e.fzr_m, e.fzf_pm, e.fzt_min),
        (0, 0, 0, 0, 0, 0)
    );
    assert!(!e.far_opts());
    let d0 = exit_text(e);
    for f in ["fp_pct", "fz_m", "fza_m", "fzr_m", "fzf_pm", "fzt_min"] {
        assert!(!d0.contains(f), "off — no field in the fingerprint: {f}");
    }
    let (_, z) = parse_variant("x ew=5 fp=0 fz=0 fza=0 fzr=0 fzf=0 fzt=0").expect("parse");
    assert_eq!(
        exit_text(&z.exit),
        d0,
        "explicit zeros — the same fingerprint"
    );
    let (_, p) = parse_variant("x ew=5 q=50 fp=50 fz=10000 fza=-1 fzf=-1 fzt=60").expect("parse");
    assert_eq!(
        (
            p.exit.fp_pct,
            p.exit.fz_m,
            p.exit.fza_m,
            p.exit.fzf_pm,
            p.exit.fzt_min
        ),
        (50, 10_000, -1, -1, 60)
    );
    assert!(p.exit.far_opts() && p.exit.lvl_exit_opts());
    let d = exit_text(&p.exit);
    assert!(d.contains("fp_pct: 50") && d.contains("fz_m: 10000") && d.contains("fzf_pm: -1"));
    for bad in [
        "x ew=5 q=50 fp=96", // beyond the range
        "x ew=5 fz=10000",   // far keys need fp
        "x ew=5 q=60 fp=50", // q > 100 − fp
        "x ew=5 q=50 fp=50 fza=-2",
        "x ew=5 q=50 fp=50 fzf=-2",
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    let (_, q) = parse_variant("x q=50 fp=50").expect("parse");
    assert!(
        crate::breakout::cli::reject_tick_only(&q, "x q=50 fp=50").is_err(),
        "the minute engine rejects it"
    );
}

// TK-918: `fp` not dividing `q·100` (the main part's take share `q / (100 − fp)` is exact) and `fzs` (the far part's own hard stop)

#[test]
fn far_share_30_keeps_the_absolute_take_sizes_and_equals_the_lot_exit() {
    // both main takes (99,5; 99,0), then the stop 102,5 by the trade 102,6 — the base lot: 2 × 25 % takes, 50 % stop
    let ticks = [(2_000, 98.9), (3_000, 102.6)];
    let base = run(&ticks, &ex_far());
    let mut ex = ex_far();
    ex.fp_pct = 30;
    let out = run(&ticks, &ex);
    let takes: Vec<_> = out.legs.iter().filter(|l| l.maker).map(|l| l.u).collect();
    assert_eq!(
        takes,
        vec![N / 4, N / 4],
        "the take sizes of the lot, not of the 70 % main part"
    );
    let exits: Vec<_> = out.legs.iter().filter(|l| !l.maker).map(|l| l.u).collect();
    assert_eq!(exits.iter().sum::<i64>(), N / 2);
    assert!(
        exits.contains(&(N * 3 / 10)),
        "the far part is 30 % of the lot"
    );
    assert_eq!(
        (out.takes, out.kind, out.exit_ms),
        (base.takes, base.kind, base.exit_ms)
    );
    assert_eq!(
        money(&out),
        money(&base),
        "inherited rules — the same money"
    );
}

#[test]
fn far_stop_closes_only_the_far_part_at_its_own_price() {
    let mut ex = ex_far();
    ex.fp_pct = 50;
    ex.fza_m = -1;
    ex.fzf_pm = -1;
    ex.fzs_pm = 1500; // 1,5 %: 101,5
                      // take 1 at 99,5; 101,6 stops the far part; take 2 at 99,0; 102,6 would be the lot stop
    let ticks = [(2_000, 99.4), (3_000, 101.6), (4_000, 98.9), (5_000, 102.6)];
    let out = run(&ticks, &ex);
    assert_eq!(out.kind, ExitKind::HardStop);
    assert_eq!(out.takes, 2, "both main takes");
    assert_eq!(
        out.exit_ms,
        D as i64 * DAY_MS + 4_000,
        "the main part ends at take 2"
    );
    let exits: Vec<_> = out.legs.iter().filter(|l| !l.maker).collect();
    assert_eq!(exits.len(), 1);
    assert_eq!(
        (exits[0].px, exits[0].u, exits[0].ms),
        (px(101.6), N / 2, D as i64 * DAY_MS + 3_000)
    );
    assert_eq!(size(&out), N);
    // without `fzs` the far part rides to the lot stop
    ex.fzs_pm = 0;
    let lot = run(&ticks, &ex);
    let exits: Vec<_> = lot.legs.iter().filter(|l| !l.maker).collect();
    assert_eq!((exits[0].px, exits[0].u), (px(102.6), N / 2));
}

#[test]
fn fzs_parses_validates_and_fingerprints_only_when_on() {
    let (_, p) =
        parse_variant("x ew=5 q=50 fp=30 fz=10000 fza=-1 fzf=-1 fzt=360 fzs=1.5").expect("parse");
    assert_eq!(
        (p.exit.fp_pct, p.exit.fzs_pm, p.exit.q_den),
        (30, 1500, 100)
    );
    let d = exit_text(&p.exit);
    assert!(d.contains("fzs_pm: 1500") && !d.contains("q_den"));
    let (_, h) = parse_variant("x ew=5 q=50 fp=50 fz=10000 fza=-1 fzf=-1 fzt=1440").expect("parse");
    let dh = exit_text(&h.exit);
    assert!(
        !dh.contains("fzs_pm") && !dh.contains("q_den"),
        "TK-914 H10 fingerprint unchanged"
    );
    for bad in ["x ew=5 fzs=1.5", "x ew=5 q=50 fp=50 fzs=101"] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
}
