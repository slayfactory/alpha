//! TK-954 (`xk`, `x2c`, `x2f`): skip a setup, cut lot 2, lot 2 at an external moment — rows of the file `P42_XE` (the table of `tk951_tests`).

use super::tk951_tests::table;
use super::*;
use crate::breakout::params::parse_variant;

/// Long, level 100: lot 1 at 99,7 (10 s), lot 2 at 99,9 (20 s), 99,95 at 30 s, every stop at 60 s.
fn ticks() -> Vec<(i64, f64, bool)> {
    vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.9, false),
        (30_000, 99.95, false),
        (36_000, 99.97, false),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
    ]
}

fn world() -> E2World {
    let w = e2_world();
    table(&w);
    w
}

fn same(a: &crate::breakout::tick::TickResult, b: &crate::breakout::tick::TickResult) {
    assert_eq!(a.trades.len(), b.trades.len());
    for (x, y) in a.trades.iter().zip(&b.trades) {
        assert_eq!(
            (
                x.entry_ms,
                x.entry_px,
                x.exit_ms,
                x.kind,
                x.lot2.as_ref().map(|o| (o.entry_ms, o.entry_px, o.exit_ms))
            ),
            (
                y.entry_ms,
                y.entry_px,
                y.exit_ms,
                y.kind,
                y.lot2.as_ref().map(|o| (o.entry_ms, o.entry_px, o.exit_ms))
            )
        );
        assert!((x.net - y.net).abs() < 1e-9);
    }
}

#[test]
fn skip_row_means_no_trade_no_row_the_base_trade() {
    let base = world().run(&ticks());
    assert_eq!(base.trades.len(), 1);
    let mut w = world();
    w.ex.xk = 21;
    let r = w.run(&ticks());
    assert!(r.trades.is_empty());
    assert_eq!(r.xk, [1, 0]);
    w.ex.xk = 30;
    let r = w.run(&ticks());
    assert_eq!(r.xk, [0, 1]);
    same(&r, &base);
}

#[test]
fn cut_lot2_only_before_its_fill() {
    let base = world().run(&ticks());
    assert!(base.trades[0].lot2.is_some());
    let mut w = world();
    w.ex.x2c = 22;
    let r = w.run(&ticks());
    assert_eq!(r.x2c, [1, 0, 0]);
    assert!(r.trades[0].lot2.is_none());
    assert_eq!(
        (r.trades[0].entry_ms, r.trades[0].entry_px),
        (base.trades[0].entry_ms, base.trades[0].entry_px)
    );
    w.ex.x2c = 23;
    let r = w.run(&ticks());
    assert_eq!(r.x2c, [0, 1, 0]);
    same(&r, &base);
    w.ex.x2c = 30;
    let r = w.run(&ticks());
    assert_eq!(r.x2c, [0, 0, 1]);
    same(&r, &base);
}

#[test]
fn lot2_at_the_row_moment_or_none() {
    let mut w = world();
    w.ex.x2f = 24;
    let r = w.run(&ticks());
    assert_eq!(r.x2f, [0, 0, 0, 1]);
    let l2 = r.trades[0].lot2.as_ref().expect("lot 2");
    assert_eq!((l2.entry_ms, l2.entry_px), (w.abs(30_000) + 4, px(99.95)));
    w.ex.x2f = 25;
    let r = w.run(&ticks());
    assert_eq!(r.x2f, [0, 1, 0, 0]);
    assert!(r.trades[0].lot2.is_none());
    w.ex.x2f = 30;
    let r = w.run(&ticks());
    assert_eq!(r.x2f, [1, 0, 0, 0]);
    assert!(r.trades[0].lot2.is_none());
}

#[test]
fn keys_are_strict_and_off_is_silent() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    assert!(p("ew=5 e=0.30 e2=0.05 xk=3").is_ok());
    assert!(p("ew=5 e=0.30 e2=0 xe=2 xk=3").is_err(), "xk not with xe");
    assert!(p("ew=5 e=0.30 e2=0.05 x2c=3").is_ok());
    assert!(p("ew=5 e=0.30 e2=0.05 x2f=3").is_ok());
    assert!(p("ew=5 e=0.30 e2=0 x2c=3").is_err(), "needs lot 2");
    assert!(
        p("ew=5 e=0.30 e2=0.05 x2c=3 x2f=4").is_err(),
        "not together"
    );
    let xt = crate::breakout::fingerprint::exit_text;
    let b = xt(&Params::base().exit);
    assert!(!b.contains("xk") && !b.contains("x2c") && !b.contains("x2f"));
    assert!(xt(&p("ew=5 e=0.30 e2=0.05 x2f=3").expect("ok").exit).contains("x2f: 3"));
}
