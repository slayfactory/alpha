//! TK-893 (`l2s`): the lot-2-only tighter stop — from the fill of lot 2 both lots of the position stand at `l2s` % from their own entry price instead of `s`.

use super::*;
use crate::breakout::params::parse_variant;

/// Long, level 100.0, `e2` = 0,1 % (99.9); stop `s` = 2 %, `l2s` = 1 %.
fn l2s_world(l2s_pm: i64) -> E2World {
    let mut w = e2_world();
    w.ex.s_pm = 2000;
    w.ex.l2s_pm = l2s_pm;
    w
}

fn p8(x: i64) -> f64 {
    x as f64 / 1e8
}

/// The tape up to the fill of lot 2, then `tail`.
fn tape(tail: &[(i64, f64, bool)]) -> Vec<(i64, f64, bool)> {
    let mut v = vec![
        (0, 99.6, false),
        (10_000, 99.7, false),  // signal, lot 1
        (20_000, 99.92, false), // lot 2 (≥ 99.9)
    ];
    v.extend_from_slice(tail);
    v
}

/// The entry prices of lots 1 and 2 on the tape without any dip (every stop is far below).
fn entries() -> (f64, f64) {
    let r = l2s_world(0).run(&tape(&[(50_000, 97.0, true)]));
    let t = &r.trades[0];
    (
        p8(t.entry_px),
        p8(t.lot2.as_ref().expect("lot 2 filled").entry_px),
    )
}

#[test]
fn both_lots_stand_at_their_own_tighter_stop_after_lot_2_fills() {
    let (e1, e2) = entries();
    let (st1, st2) = (e1 * 0.99, e2 * 0.99);
    assert!(
        st1 < st2,
        "lot 2 entered higher: its 1 % stop is higher ({st1} < {st2})"
    );
    let d = (st1 + st2) / 2.0; // below the stop of lot 2, above the stop of lot 1
    let w = l2s_world(1000);
    let r = w.run(&tape(&[(30_000, d, true), (50_000, 97.0, true)]));
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("lot 2 filled");
    assert_eq!(
        (l2.exit_ms, l2.kind),
        (w.abs(30_000), ExitKind::HardStop),
        "lot 2 stops at its own entry × 0,99"
    );
    assert_eq!(
        t.exit_ms,
        w.abs(50_000),
        "lot 1 stands above its own 1 % stop until the deep tick"
    );
    assert_eq!(t.kind1, ExitKind::HardStop);
    // the deep tick takes lot 1 out at 1 % from its own entry, not at the 2 % stop: the price of the tick is far lower, the stop is the trigger only
    let r2 = w.run(&tape(&[(30_000, st1 - 0.05, true), (50_000, 97.0, true)]));
    let t2 = &r2.trades[0];
    let l22 = t2.lot2.as_ref().expect("lot 2 filled");
    assert_eq!(
        (t2.exit_ms, l22.exit_ms),
        (w.abs(30_000), w.abs(30_000)),
        "one tick below both stops closes both lots"
    );
    assert_eq!(t2.kind, ExitKind::HardStop);
}

#[test]
fn off_both_lots_stand_at_the_stop_s() {
    let (e1, e2) = entries();
    let d = (e1 * 0.99 + e2 * 0.99) / 2.0;
    let w = l2s_world(0);
    let r = w.run(&tape(&[(30_000, d, true), (50_000, 97.0, true)]));
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("lot 2 filled");
    assert_eq!(
        (t.exit_ms, l2.exit_ms),
        (w.abs(50_000), w.abs(50_000)),
        "the 1 % dip touches nothing: s = 2 %"
    );
    assert_eq!((t.kind, l2.kind), (ExitKind::HardStop, ExitKind::HardStop));
}

#[test]
fn before_lot_2_fills_lot_1_keeps_the_stop_s() {
    // lot 2 never fills (the price falls away from the level), a dip 1,5 % below lot 1's entry is above s = 2 % and below l2s = 1 %: nothing happens until the deep tick
    let w = l2s_world(1000);
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 98.2, true), // −1,5 % from lot 1
        (50_000, 97.0, true),
    ]);
    let t = &r.trades[0];
    assert!(t.lot2.is_none(), "lot 2 did not fill");
    assert_eq!(t.exit_ms, w.abs(50_000));
}

#[test]
fn a_deeper_l2s_than_the_price_move_changes_nothing() {
    // the same tape without a dip below 1 %: the key on and off give the same trade
    let tail = [
        (30_000, 99.5, true),
        (50_000, 100.0, false),
        (60_000, 97.0, true),
    ];
    let (a, b) = (
        l2s_world(1000).run(&tape(&tail)),
        l2s_world(0).run(&tape(&tail)),
    );
    let (ta, tb) = (&a.trades[0], &b.trades[0]);
    assert_eq!((ta.exit_ms, ta.kind), (tb.exit_ms, tb.kind));
    assert!((ta.net - tb.net).abs() < 1e-9, "{} vs {}", ta.net, tb.net);
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    let ok = p("ew=5 e=0.30 e2=0.05 l2s=1.0").unwrap();
    assert_eq!(ok.exit.l2s_pm, 1000);
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(xt(&ok.exit).contains("l2s_pm: 1000"));
    assert!(!xt(&Params::base().exit).contains("l2s"));
    assert!(p("ew=5 e=0.30 l2s=1.0").is_err(), "needs the second entry");
    assert!(p("ew=5 e=0.30 e2=0.05 l2s=6").is_err(), "l2s < s (5 %)");
    assert!(p("ew=5 e=0.30 e2=0.05 l2s=1.0 gk=3").is_err());
    assert!(p("ew=5 e=0.30 e2=0.05 l2s=1.0 mk=1").is_err());
}
