//! TK-852 (`e1b`, `e1c`): the first lot in equal parts at `e` / `e1b` / `e1c` — each later part is a conditional market entry like lot 2.

use super::*;
use crate::breakout::flot::sizes;
use crate::breakout::params::parse_variant;

/// Long, level 100.0, `e2` = 0,1 % (99.9); parts: `e1b` = 0,25 % (99.75), `e1c` = 0,20 % (99.8); stop 2 %.
fn thirds_world(c: bool) -> E2World {
    let mut w = e2_world();
    w.ex.s_pm = 2000;
    w.ex.e1b_pm = 250;
    w.ex.e1c_pm = if c { 200 } else { 0 };
    w
}

const LOT1: i64 = NOTIONAL_U / 2;

#[test]
fn parts_enter_on_their_own_touch_with_equal_sizes() {
    let w = thirds_world(true);
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),  // signal; part 1 at 99.7
        (20_000, 99.76, false), // part 2 (≥ 99.75)
        (30_000, 99.81, false), // part 3 (≥ 99.8)
        (40_000, 99.91, false), // lot 2 (≥ 99.9)
        (50_000, 97.0, true),   // below every stop
    ]);
    let t = &r.trades[0];
    assert_eq!(t.lad.len(), 2);
    let want = sizes(LOT1, 3, 1);
    assert_eq!(t.lad.iter().map(|g| g.u).collect::<Vec<_>>(), want[1..]);
    assert_eq!(
        want.iter().sum::<i64>(),
        LOT1,
        "the first lot's money is unchanged"
    );
    assert_eq!(t.lad[0].out.as_ref().unwrap().entry_ms, w.abs(20_000) + 4);
    assert_eq!(t.lad[0].out.as_ref().unwrap().entry_px, px(99.76));
    assert_eq!(t.lad[1].out.as_ref().unwrap().entry_px, px(99.81));
    assert!(t
        .lad
        .iter()
        .all(|g| g.taker && g.stop.is_none() && g.end.filled));
    assert!(t.lot2.is_some(), "lot 2 is untouched");
    assert_eq!(t.kind, ExitKind::HardStop);
}

#[test]
fn level_touch_cancels_the_parts_not_yet_entered() {
    let w = thirds_world(true);
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.76, false), // part 2 only
        (30_000, 100.0, false), // level: part 3 and lot 2 cancelled
        (40_000, 97.0, true),
    ]);
    let t = &r.trades[0];
    assert_eq!(t.lad.len(), 2);
    assert!(t.lad[0].end.filled && t.lad[0].out.is_some());
    assert!(!t.lad[1].end.filled && t.lad[1].out.is_none());
    assert_eq!(
        t.lad[1].end.why,
        "price reached the level before the e2 distance"
    );
    assert!(t.lot2.is_none());
}

#[test]
fn two_parts_without_e1c() {
    let w = thirds_world(false);
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.76, false),
        (40_000, 97.0, true),
    ]);
    let t = &r.trades[0];
    assert_eq!(t.lad.len(), 1);
    assert_eq!(t.lad[0].u, sizes(LOT1, 2, 1)[1]);
}

#[test]
fn parts_inside_the_distance_at_the_first_entry_equal_the_single_lot() {
    // the first fill is already inside e1c: both parts enter immediately at the price and moment of part 1 — the trade equals the unsplit one
    let ticks = [
        (0, 99.6, false),
        (10_000, 99.85, false),
        (20_000, 99.95, false),
        (40_000, 99.0, true),
        (50_000, 97.0, true),
    ];
    let split = thirds_world(true).run(&ticks);
    let mut one = thirds_world(true);
    one.ex.e1b_pm = 0;
    one.ex.e1c_pm = 0;
    let single = one.run(&ticks);
    let (a, b) = (&split.trades[0], &single.trades[0]);
    assert_eq!(a.lad.len(), 2);
    assert!(a.lad.iter().all(|g| g.end.why.starts_with("immediate")));
    assert!((a.net - b.net).abs() < 1e-6, "{} vs {}", a.net, b.net);
    assert!((a.net1.unwrap() - b.net1.unwrap()).abs() < 1e-6);
    assert_eq!((a.exit_ms, a.kind), (b.exit_ms, b.kind));
}

#[test]
fn off_adds_no_parts() {
    let mut w = thirds_world(true);
    w.ex.e1b_pm = 0;
    w.ex.e1c_pm = 0;
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.95, false),
        (50_000, 97.0, true),
    ]);
    assert!(r.trades[0].lad.is_empty());
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    let ok = p("ew=5 e=0.30 e2=0.05 e1b=0.25 e1c=0.20").unwrap();
    assert_eq!((ok.exit.e1b_pm, ok.exit.e1c_pm), (250, 200));
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(xt(&ok.exit).contains("e1b_pm: 250"));
    assert!(!xt(&Params::base().exit).contains("e1b"));
    assert!(p("ew=5 e=0.30 e2=0.05 e1b=0.25").is_ok(), "two parts");
    assert!(
        p("ew=5 e=0.30 e2=0.05 e1c=0.20").is_err(),
        "e1c without e1b"
    );
    assert!(p("ew=5 e=0.30 e2=0.05 e1b=0.30").is_err(), "e1b < e");
    assert!(p("ew=5 e=0.30 e2=0.05 e1b=0.05").is_err(), "e1b > e2");
    assert!(
        p("ew=5 e=0.30 e2=0.05 e1b=0.25 e1c=0.25").is_err(),
        "e1c < e1b"
    );
    assert!(
        p("ew=5 e=0.30 e2=0.05 e1b=0.25 e1c=0.05").is_err(),
        "e1c > e2"
    );
    assert!(p("ew=5 e=0.30 e1b=0.25").is_err(), "needs e2");
    assert!(p("e=0.30 e2=0.05 e1b=0.25").is_err(), "needs ew");
    assert!(p("ew=5 e=0.30 e2=0.05 e1b=0.25 gk=3").is_err());
    assert!(p("ew=5 e=0.30 e2=0.05 e1b=0.25 mk=1").is_err());
}
