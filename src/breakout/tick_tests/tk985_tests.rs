//! TK-985 (`s1`): lot 1's stop while lot 2 is pending — `s1` % from lot 1's entry until lot 2 fills, then both lots at `s` from their own entry.

use super::*;
use crate::breakout::params::parse_variant;

/// Long, level 100.0, `e2` = 0,1 % (99.9); stop `s` = 2 %, `s1` = 1 %.
fn s1_world(s1_pm: i64) -> E2World {
    let mut w = e2_world();
    w.ex.s_pm = 2000;
    w.ex.s1_pm = s1_pm;
    w
}

/// Lot 1 at the signal (99.7), then `tail`.
fn tape(tail: &[(i64, f64, bool)]) -> Vec<(i64, f64, bool)> {
    let mut v = vec![(0, 99.6, false), (10_000, 99.7, false)];
    v.extend_from_slice(tail);
    v
}

#[test]
fn off_a_dip_inside_s_while_lot_2_is_pending_stops_nothing() {
    let w = s1_world(0);
    let r = w.run(&tape(&[(20_000, 98.2, true), (50_000, 97.0, true)]));
    let t = &r.trades[0];
    assert!(t.lot2.is_none(), "lot 2 did not fill");
    assert_eq!((t.exit_ms, t.kind), (w.abs(50_000), ExitKind::HardStop));
}

#[test]
fn while_lot_2_is_pending_lot_1_stops_at_s1() {
    // −1,5 % from lot 1: beyond s1 = 1 %, inside s = 2 %
    let w = s1_world(1000);
    let r = w.run(&tape(&[(20_000, 98.2, true), (50_000, 97.0, true)]));
    let t = &r.trades[0];
    assert!(t.lot2.is_none(), "lot 2 did not fill");
    assert_eq!((t.exit_ms, t.kind), (w.abs(20_000), ExitKind::HardStop));
    let off = s1_world(0).run(&tape(&[(20_000, 98.2, true), (50_000, 97.0, true)]));
    assert!(
        t.net > off.trades[0].net,
        "the earlier stop loses less: {} vs {}",
        t.net,
        off.trades[0].net
    );
}

#[test]
fn a_lot_1_stopped_at_s1_cancels_lot_2() {
    // the price dips beyond s1, then comes up to the lot-2 distance: with the key lot 1 is gone and lot 2 never fills
    let tail = [
        (20_000, 98.2, true),
        (30_000, 99.95, false),
        (60_000, 97.0, true),
    ];
    let on = s1_world(1000).run(&tape(&tail));
    let off = s1_world(0).run(&tape(&tail));
    assert!(
        on.trades[0].lot2.is_none(),
        "lot 1 stopped first — lot 2 cancelled"
    );
    assert!(
        off.trades[0].lot2.is_some(),
        "without the key lot 2 fills at 30 s"
    );
}

#[test]
fn after_lot_2_fills_both_lots_stand_at_s() {
    // lot 2 fills at 20 s, then a dip −1,5 % from lot 1: inside s = 2 % — the key changes nothing
    let tail = [
        (20_000, 99.92, false),
        (30_000, 98.2, true),
        (60_000, 97.0, true),
    ];
    let (a, b) = (
        s1_world(1000).run(&tape(&tail)),
        s1_world(0).run(&tape(&tail)),
    );
    let (ta, tb) = (&a.trades[0], &b.trades[0]);
    assert!(ta.lot2.is_some(), "lot 2 filled");
    let w = s1_world(1000);
    assert_eq!((ta.exit_ms, ta.kind), (w.abs(60_000), ExitKind::HardStop));
    assert_eq!((ta.exit_ms, ta.kind), (tb.exit_ms, tb.kind));
    assert!((ta.net - tb.net).abs() < 1e-9, "{} vs {}", ta.net, tb.net);
}

#[test]
fn a_dip_inside_s1_changes_nothing() {
    let tail = [
        (20_000, 99.2, true),
        (30_000, 99.92, false),
        (60_000, 97.0, true),
    ];
    let (a, b) = (
        s1_world(1000).run(&tape(&tail)),
        s1_world(0).run(&tape(&tail)),
    );
    let (ta, tb) = (&a.trades[0], &b.trades[0]);
    assert_eq!((ta.exit_ms, ta.kind), (tb.exit_ms, tb.kind));
    assert!((ta.net - tb.net).abs() < 1e-9, "{} vs {}", ta.net, tb.net);
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    let ok = p("ew=5 e=0.30 e2=0.05 s1=1.0").unwrap();
    assert_eq!(ok.exit.s1_pm, 1000);
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(xt(&ok.exit).contains("s1_pm: 1000"));
    assert!(!xt(&Params::base().exit).contains("s1_pm"));
    assert!(p("ew=5 e=0.30 s1=1.0").is_err(), "needs the second entry");
    assert!(p("ew=5 e=0.30 e2=0.05 s1=6").is_err(), "s1 < s (5 %)");
    assert!(p("ew=5 e=0.30 e2=0.05 s1=1.0 l2s=0.5").is_err());
    assert!(p("ew=5 e=0.30 e2=0.05 s1=1.0 gk=3").is_err());
    assert!(p("ew=5 e=0.30 e2=0.05 s1=1.0 mk=1").is_err());
}
