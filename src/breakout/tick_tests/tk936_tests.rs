//! TK-936 (`lq`): the entry ladder — touch rungs over the zone, a stop-entry beyond the deepest pivot, an optional early part; the base first lot is only the anchor.

use super::*;
use crate::breakout::params::parse_variant;
use crate::breakout::tick::ladder::{plan, weights, PartDec, PartKind};

/// Long world of `e2_world` (level 100.0, signal at +10 s at 99.7), lot 2 off, the ladder on: `lq` rungs, rung 1 at `lqt` (thousandths of a percent), stop-entry 15 bps.
fn lq_world(lq: u8, lqt: i64) -> E2World {
    let mut w = e2_world();
    w.ex.e2_pm = 0;
    w.ex.lq = lq;
    w.ex.lqt_pm = lqt;
    w.ex.lqx_bp = 15;
    w
}

/// `E2World::run` with the deepest pivot `deep` (real price; 0 — unknown).
fn run_deep(
    w: &E2World,
    ticks: &[(i64, f64, bool)],
    deep: f64,
) -> crate::breakout::tick::TickResult {
    let tk: Vec<Tick> = ticks
        .iter()
        .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), w.t1 / 1440), Arc::new(tk));
    let src = MemSrc(m);
    let sg = TSig {
        ms: (w.t1 as i64 / 1440) * DAY_MS + w.base + 10_000,
        sym: 0,
        level: 0,
        dist: 0,
        t: w.t1 as u32,
        day: (w.t1 / 1440) as u16,
        idx: 1,
        lp: px(100.0),
        far: px(100.0),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: if deep > 0.0 { px(deep) } else { 0 },
    };
    run_tick(
        &w.syms,
        &[sg],
        Side::Long,
        &w.ex,
        &w.port,
        &src,
        RunOpts::default(),
    )
}

#[test]
fn weights_and_sizes() {
    assert_eq!(weights(3, 0)[..3], [1, 1, 1]);
    assert_eq!(weights(3, 1)[..3], [50, 30, 20]);
    assert_eq!(weights(3, 2)[..3], [20, 30, 50]);
    assert_eq!(weights(5, 1)[..5], [30, 25, 20, 15, 10]);
    assert_eq!(weights(5, 2)[..5], [10, 15, 20, 25, 30]);
    let w = lq_world(5, 300);
    let sg = TSig {
        ms: 0,
        sym: 0,
        level: 0,
        dist: 0,
        t: 0,
        day: 0,
        idx: 0,
        lp: px(100.0),
        far: px(100.0),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: px(100.1),
    };
    let (p, n) = plan(&sg, &w.ex, NOTIONAL_U);
    assert_eq!(n, 5);
    // touch rungs evenly 0,30 / 0,20 / 0,10 / 0 % below the level (long), the stop-entry 15 bps beyond the deepest pivot
    assert_eq!(
        p[..4].iter().map(|x| x.d_pm).collect::<Vec<_>>(),
        [300, 200, 100, 0]
    );
    assert_eq!(p[0].trig, px(99.7));
    assert_eq!(p[3].trig, px(100.0));
    assert_eq!(p[4].kind, PartKind::Stop);
    assert_eq!(p[4].trig, px(100.1) + px(100.0) * 15 / 10_000);
    assert_eq!(p[..n].iter().map(|x| x.u).sum::<i64>(), NOTIONAL_U);
    // an early part: lqf % of the stake, the rungs share the rest
    let mut e = w.ex.clone();
    e.lqe_pm = 100;
    e.lqf_pct = 25;
    e.lqw = 1;
    let (p, n) = plan(&sg, &e, NOTIONAL_U);
    assert_eq!(n, 6);
    assert_eq!(
        (p[0].kind, p[0].j, p[0].trig),
        (PartKind::Early, 0, px(99.9))
    );
    assert_eq!(p[0].u, NOTIONAL_U / 4);
    assert_eq!(p[1].u, (NOTIONAL_U - NOTIONAL_U / 4) * 30 / 100);
    assert_eq!(p[..n].iter().map(|x| x.u).sum::<i64>(), NOTIONAL_U);
}

#[test]
fn every_rung_enters_by_its_own_rule() {
    let w = lq_world(3, 300);
    let r = run_deep(
        &w,
        &[
            (0, 99.6, false),
            (10_000, 99.7, false), // signal: rung 1 (0,30 %) — at once at the anchor
            (20_000, 99.95, false), // not yet the level
            (30_000, 100.0, false), // the touch of the level — rung 2
            (40_000, 100.2, false), // below the stop-entry trigger 100.1 + 0,15 % = 100.25
            (50_000, 100.26, false), // stop-entry
            (60_000, 85.0, true),  // every stop
        ],
        100.1,
    );
    assert_eq!(r.trades.len(), 1);
    assert_eq!(r.lq_deep0, 0, "deep known → not counted");
    let t = &r.trades[0];
    assert_eq!((t.entry_px, t.entry_ms), (px(99.7), w.abs(10_000) + 4));
    assert_eq!(t.lq.len(), 3);
    assert!(t.lq.iter().all(|q| matches!(q.dec, PartDec::Fill { .. })));
    assert_eq!(t.lq[1].entry_px, px(100.0));
    assert_eq!(t.lq[1].entry_ms, w.abs(30_000) + 4);
    assert_eq!(t.lq[2].entry_px, px(100.26));
    assert_eq!(t.lad.iter().map(|g| g.j).collect::<Vec<_>>(), [2, 3]);
    let u3 = NOTIONAL_U / 3;
    assert_eq!(t.lad[1].u, NOTIONAL_U - 2 * u3);
    let sum: f64 = t.lq.iter().map(|q| q.net).sum();
    assert!((sum - t.net).abs() < 1e-6, "{sum} vs {}", t.net);
    assert_eq!(t.kind, ExitKind::HardStop);
}

#[test]
fn a_touch_rung_is_cancelled_when_the_level_comes_first_and_the_stop_entry_waits_for_the_break() {
    let w = lq_world(3, 200); // rung 1 at 0,20 % (99.8), rung 2 at the level, stop-entry 100.15 (deep unknown → the level)
    let r = run_deep(
        &w,
        &[
            (0, 99.6, false),
            (10_000, 99.7, false),   // signal: outside 0,20 %
            (20_000, 100.05, false), // a gap to the level: rung 1 cancelled, rung 2 enters
            (30_000, 85.0, true),
        ],
        0.0,
    );
    let t = &r.trades[0];
    assert!(matches!(t.lq[0].dec, PartDec::Cancel { .. }));
    assert!(matches!(t.lq[1].dec, PartDec::Fill { .. }));
    assert_eq!(
        t.entry_px,
        px(100.05),
        "lot 1 of the trade = the first filled part"
    );
    assert!(
        matches!(t.lq[2].dec, PartDec::Cancel { .. }),
        "100.05 < 100.15"
    );
    assert!(t.lad.is_empty());
}

#[test]
fn no_part_filled_gives_no_trade_and_holds_the_slot() {
    let w = lq_world(2, 0); // touch at the level + stop-entry
    let r = run_deep(
        &w,
        &[
            (0, 99.6, false),
            (10_000, 99.7, false),
            (20_000, 99.8, false),
            (30_000, 85.0, true), // the anchor is stopped: the orders are cancelled
        ],
        0.0,
    );
    assert!(r.trades.is_empty());
    assert_eq!(r.lq_none, 1);
    assert_eq!(
        r.lq_deep0, 1,
        "deep unknown → counted (meta lq_deep_unknown)"
    );
}

#[test]
fn early_part_enters_on_its_own_distance() {
    let mut w = lq_world(3, 0);
    w.ex.lqe_pm = 100; // 99.9
    w.ex.lqf_pct = 50;
    let r = run_deep(
        &w,
        &[
            (0, 99.6, false),
            (10_000, 99.7, false),
            (20_000, 99.92, false), // early part
            (30_000, 100.0, false), // both touch rungs
            (40_000, 85.0, true),
        ],
        0.0,
    );
    let t = &r.trades[0];
    assert_eq!(t.lq[0].part.kind, PartKind::Early);
    assert_eq!((t.entry_px, t.lq[0].part.u), (px(99.92), NOTIONAL_U / 2));
    assert_eq!(t.lq[1].entry_px, px(100.0));
    assert_eq!(t.lq[2].entry_px, px(100.0));
    assert!(matches!(t.lq[3].dec, PartDec::Cancel { .. }));
}

#[test]
fn off_is_the_old_trade() {
    let ticks = [
        (0, 99.6, false),
        (10_000, 99.7, false),
        (30_000, 100.0, false),
        (40_000, 85.0, true),
    ];
    let mut w = lq_world(3, 300);
    w.ex.lq = 0;
    w.ex.lqt_pm = 0;
    w.ex.lqx_bp = 0;
    let a = run_deep(&w, &ticks, 0.0);
    let b = w.run(&ticks);
    assert_eq!(a.trades.len(), 1);
    assert!(a.trades[0].lq.is_empty());
    assert_eq!(a.trades[0].net, b.trades[0].net);
    assert_eq!(a.lq_none, 0);
}

#[test]
fn deep_pivot_is_the_farthest_member_along_the_breakout() {
    let lv = Level {
        born: 0,
        end: u32::MAX,
        segs: vec![(0, px(100.0)), (50, px(100.0))],
        first_bar: 0,
        mem: vec![
            vec![(1, px(100.0)), (2, px(99.9))],
            vec![(1, px(100.0)), (2, px(99.9)), (3, px(99.85))],
        ],
        src: 0,
        why: 0,
        fresh: Vec::new(),
        ext: Vec::new(),
    };
    // short (support): the deepest pivot is the lowest low, in the long frame −99.9 then −99.85
    assert_eq!(lv.deep_at(10, -1), Some(-px(99.9)));
    assert_eq!(lv.deep_at(60, -1), Some(-px(99.85)));
    assert_eq!(lv.deep_at(60, 1), Some(px(100.0)));
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    let ok = p("ew=5 e=0.30 lq=3 lqt=0.30 lqx=15 lqw=1 lqe=0.1 lqf=25").unwrap();
    assert_eq!(
        (
            ok.exit.lq,
            ok.exit.lqt_pm,
            ok.exit.lqx_bp,
            ok.exit.lqw,
            ok.exit.lqe_pm,
            ok.exit.lqf_pct
        ),
        (3, 300, 15, 1, 100, 25)
    );
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(xt(&ok.exit).contains("lq: 3"));
    assert!(!xt(&Params::base().exit).contains("lq"));
    assert!(p("ew=5 e=0.30 lq=5 lqt=0 lqx=15").is_ok());
    assert!(p("ew=5 e=0.30 lq=3 lqt=0.30").is_err(), "needs lqx");
    assert!(p("ew=5 e=0.30 lq=1 lqx=15").is_err(), "lq ≥ 2");
    assert!(p("ew=5 e=0.30 lq=3 lqt=0.35 lqx=15").is_err(), "lqt ≤ e");
    assert!(p("ew=5 e=0.30 e2=0.05 lq=3 lqx=15").is_err(), "not with e2");
    assert!(p("e=0.30 lq=3 lqx=15").is_err(), "needs ew");
    assert!(
        p("ew=5 e=0.30 lq=8 lqx=15 lqw=1").is_err(),
        "weights 1, 2 — lq ≤ 5"
    );
    assert!(
        p("ew=5 e=0.30 lq=3 lqx=15 lqe=0.1").is_err(),
        "lqe needs lqf"
    );
    assert!(p("ew=5 e=0.30 lqx=15").is_err(), "lqx needs lq");
}

#[test]
fn ladder_is_refused_on_the_signal_cache() {
    use crate::breakout::tick::ladder::sig_cache_guard;
    let on = lq_world(3, 300).ex;
    let off = crate::breakout::params::ExitCfg {
        lq: 0,
        ..on.clone()
    };
    assert!(sig_cache_guard(true, [&off, &on].into_iter()).is_err());
    assert!(sig_cache_guard(false, [&on].into_iter()).is_ok());
    assert!(sig_cache_guard(true, [&off].into_iter()).is_ok());
}
