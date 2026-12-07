//! TK-953 (`x2`, `x2m`, `x2f`, `x2q`): lot 2 / an add-on lot at an external time from the file `P42_XE` (the table of `tk951_tests`: cell 1 — 30 s, 3 — 70 s (after the
//! stop at 60 s), 4 — before the base entry, 5 — 45 s (the last print 15 s old), 8 — no row).

use super::tk951_tests::table;
use super::*;
use crate::breakout::params::parse_variant;
use crate::breakout::tick::xe::fill_next;

fn x2_world(cell: u16, mode: u8) -> E2World {
    let mut w = e2_world();
    w.ex.x2 = cell;
    w.ex.x2m = mode;
    if mode == 3 {
        w.ex.x2f = 100;
    }
    table(&w);
    w
}

/// Long, level 100, lot 1 at 99.7 (10 s), the `e2` limit (0,1 %) fills at 99.9 (20 s) when `lim`, 99.95 / 99.85 at 30 s (the row of cell 1), every stop at 60 s.
fn ticks(lim: bool, at30: f64) -> Vec<(i64, f64, bool)> {
    vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, if lim { 99.9 } else { 99.8 }, false),
        (30_000, at30, false),
        (35_000, 99.75, true),
        (40_000, 99.8, false),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
    ]
}

fn lot2(r: &crate::breakout::tick::TickResult) -> Option<(i64, i64)> {
    r.trades[0].lot2.as_ref().map(|o| (o.entry_ms, o.entry_px))
}

#[test]
fn only_at_the_row() {
    let w = x2_world(1, 0);
    let r = w.run(&ticks(true, 99.95));
    assert_eq!(r.x2, [0, 0, 0, 0, 1, 0]);
    assert_eq!(lot2(&r), Some((w.abs(30_000) + 4, px(99.95))));
    // no row — no lot 2 (the limit is not placed)
    let w = x2_world(8, 0);
    let r = w.run(&ticks(true, 99.95));
    assert_eq!(r.x2, [1, 0, 0, 0, 0, 0]);
    assert!(r.trades[0].lot2.is_none());
    assert_eq!(r.trades[0].x2net, Some([0.0, 0.0]));
}

#[test]
fn no_lot2_after_lot1_or_before_it_or_without_a_print() {
    for (cell, k) in [(4u16, 1usize), (3, 2), (5, 3)] {
        let w = x2_world(cell, 0);
        let r = w.run(&ticks(true, 99.95));
        let mut want = [0u64; 6];
        want[k] = 1;
        assert_eq!(r.x2, want, "cell {cell}");
        assert!(r.trades[0].lot2.is_none(), "cell {cell}");
    }
}

#[test]
fn replace_keeps_the_limit_without_a_row() {
    let base = {
        let mut b = e2_world();
        b.ex.e2_pm = 100;
        b.run(&ticks(true, 99.95))
    };
    assert_eq!(lot2(&base), Some((e2_world().abs(20_000) + 4, px(99.9))));
    let w = x2_world(8, 1);
    let r = w.run(&ticks(true, 99.95));
    let (x, y) = (&r.trades[0], &base.trades[0]);
    assert_eq!(lot2(&r), lot2(&base));
    assert!((x.net - y.net).abs() < 1e-9);
    let w = x2_world(1, 1);
    let r = w.run(&ticks(true, 99.95));
    assert_eq!(lot2(&r), Some((w.abs(30_000) + 4, px(99.95))));
}

#[test]
fn first_of_the_limit_and_the_row() {
    // the limit fills first (20 s) — it stands
    let w = x2_world(1, 2);
    let r = w.run(&ticks(true, 99.95));
    assert_eq!(lot2(&r), Some((w.abs(20_000) + 4, px(99.9))));
    assert_eq!(r.x2[4], 0);
    // the limit never fills (the price stays below 99.9) — the row enters
    let r = w.run(&ticks(false, 99.85));
    assert_eq!(lot2(&r), Some((w.abs(30_000) + 4, px(99.85))));
    assert_eq!(r.x2[4], 1);
}

#[test]
fn add_on_keeps_the_base_and_adds_a_lot() {
    let mut b = e2_world();
    b.ex.e2_pm = 100;
    let base = b.run(&ticks(true, 99.95));
    let w = x2_world(1, 3);
    let r = w.run(&ticks(true, 99.95));
    let (x, y) = (&r.trades[0], &base.trades[0]);
    assert_eq!(lot2(&r), lot2(&base));
    let l3 = x.lot3.as_ref().expect("add-on lot");
    assert_eq!((l3.entry_ms, l3.entry_px), (w.abs(30_000) + 4, px(99.95)));
    let n = x.x2net.expect("x2net");
    assert!(
        (x.net - n[1] - y.net).abs() < 1e-9,
        "{} {} {}",
        x.net,
        n[1],
        y.net
    );
    // the add-on lot at 1× lot 1 = the size of lot 1 (w2 50): its loss on the stop equals lot 1's per price move
    assert!(n[1] < 0.0);
    // half size — half the money of the add-on lot
    let mut h = x2_world(1, 3);
    h.ex.x2f = 50;
    let rh = h.run(&ticks(true, 99.95));
    let nh = rh.trades[0].x2net.expect("x2net");
    assert!((nh[1] - n[1] / 2.0).abs() < 1e-6, "{} {}", nh[1], n[1]);
    // no row — the base trade
    let w = x2_world(8, 3);
    let r = w.run(&ticks(true, 99.95));
    assert!(r.trades[0].lot3.is_none());
    assert!((r.trades[0].net - y.net).abs() < 1e-9);
}

#[test]
fn fill_next_takes_the_first_side_print_after_the_arrival() {
    let w = e2_world();
    let mk = |v: &[(i64, f64, bool)]| {
        let tk: Vec<Tick> = v
            .iter()
            .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
            .collect();
        let mut m = HashMap::new();
        m.insert(("TEST".to_string(), w.t1 / 1440), Arc::new(tk));
        MemSrc(m)
    };
    // long buys at the ask: the first buyer-taker print at / after the arrival
    let s = mk(&[(0, 99.9, false), (500, 99.92, true), (950, 99.97, false)]);
    assert_eq!(
        fill_next(&s, "TEST", Side::Long, w.abs(900)),
        Some(px(99.97))
    );
    // nothing after within 1 s — the last buyer print before (age ≤ 1 s)
    assert_eq!(
        fill_next(&s, "TEST", Side::Long, w.abs(1_200)),
        Some(px(99.97))
    );
    assert_eq!(fill_next(&s, "TEST", Side::Long, w.abs(2_000)), None);
    // short: seller-taker prints, frame price
    let s = mk(&[(0, 99.9, true), (950, 99.8, true)]);
    assert_eq!(
        fill_next(&s, "TEST", Side::Short, w.abs(900)),
        Some(-px(99.8))
    );
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    assert!(p("ew=5 e=0.30 e2=0.05 x2=3").is_ok());
    assert!(p("ew=5 e=0.30 e2=0.05 x2=3 x2m=3 x2f=50").is_ok());
    assert!(p("ew=5 e=0.30 e2=0 x2=3").is_err(), "needs e2");
    assert!(
        p("ew=5 e=0.30 e2=0.05 x2=3 x2m=3").is_err(),
        "add-on needs x2f"
    );
    assert!(
        p("ew=5 e=0.30 e2=0.05 x2=3 x2f=50").is_err(),
        "x2f only for the add-on"
    );
    assert!(p("ew=5 e=0.30 e2=0.05 x2=3 x2m=4").is_err(), "mode");
    assert!(p("ew=5 e=0.30 e2=0.05 x2m=1").is_err(), "x2m needs x2");
    assert!(p("ew=0 e=0.30 e2=0.05 x2=3").is_err(), "tape entry");
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(!xt(&Params::base().exit).contains("x2: "));
    assert!(xt(&p("ew=5 e=0.30 e2=0.05 x2=3 x2q=1").expect("ok").exit).contains("x2: 3"));
}
