//! TK-1044 (`xea`): the external entry `xe` without the anchor gate (an order after the base trade's exit still enters) and with the fill by the first print after the arrival.
//! The table of `tk951_tests`: cell 1 — 30 s (the anchor is open), 3 — 70 s (after the anchor's stop at 60 s).

use super::tk951_tests::table;
use super::*;
use crate::breakout::params::parse_variant;
use crate::breakout::tick::xe::fill_by;

fn xea_world(cell: u16, xea: u8) -> E2World {
    let mut w = e2_world();
    w.ex.e2_pm = 0;
    w.ex.xe = cell;
    w.ex.xea = xea;
    table(&w);
    w
}

/// Long: the anchor (99.7) stops at 60 s (85.0); at 69.8 s a buyer print 89.0 (the last before the order of cell 3, 70 004 ms), at 70.5 s the first buyer print after it (90.1),
/// the entry's own stop (2,5 % below) is taken at 75 s.
fn late_ticks() -> Vec<(i64, f64, bool)> {
    vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.8, false),
        (30_000, 99.95, false),
        (40_000, 99.8, false),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
        (69_800, 89.0, false),
        (70_500, 90.1, false),
        (75_000, 80.0, true),
        (76_000, 80.0, false),
    ]
}

#[test]
fn an_order_after_the_base_exit_enters_only_without_the_gate() {
    // the TK-951 gate: the order at 70 s arrives after the anchor's exit — no trade, counted in `xe[2]`
    let w = xea_world(3, 0);
    let r = w.run(&late_ticks());
    assert!(r.trades.is_empty());
    assert_eq!(r.xe, [0, 0, 1, 0, 0]);
    // xea = 1: the entry at 70 s + lat, the fill by the first buyer print after the arrival (90.1, not the stale 89.0), its own stop at 75 s
    let w = xea_world(3, 1);
    let r = w.run(&late_ticks());
    assert_eq!(r.xe, [0, 0, 0, 0, 1]);
    assert_eq!(r.trades.len(), 1);
    let t = &r.trades[0];
    assert_eq!((t.entry_ms, t.entry_px), (w.abs(70_000) + 4, px(90.1)));
    assert_eq!(t.kind, ExitKind::HardStop);
    assert!(t.exit_ms >= w.abs(75_000), "{}", t.exit_ms);
}

#[test]
fn an_open_anchor_changes_nothing_when_the_last_print_is_the_fill() {
    // cell 1 (30 s, the anchor open): no print within 1 s after the arrival, so `fill_next` falls back to the last before — the trade of `xea = 0` byte for byte
    let tk = vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.8, false),
        (30_000, 99.95, false),
        (35_000, 99.75, true),
        (40_000, 99.8, false),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
    ];
    let a = xea_world(1, 0).run(&tk);
    let b = xea_world(1, 1).run(&tk);
    assert_eq!(a.xe, b.xe);
    assert_eq!(a.xe[4], 1);
    let (x, y) = (&a.trades[0], &b.trades[0]);
    assert_eq!(
        (x.entry_ms, x.entry_px, x.exit_ms, x.kind),
        (y.entry_ms, y.entry_px, y.exit_ms, y.kind)
    );
    assert!((x.net - y.net).abs() < 1e-9);
}

#[test]
fn the_fill_switch_takes_the_first_print_after_the_arrival() {
    let w = e2_world();
    let tk: Vec<Tick> = [(69_800, 89.0, false), (70_500, 90.1, false)]
        .iter()
        .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), w.t1 / 1440), Arc::new(tk));
    let s = MemSrc(m);
    let t = w.abs(70_004);
    assert_eq!(fill_by(&s, "TEST", Side::Long, t, false), Some(px(89.0)));
    assert_eq!(fill_by(&s, "TEST", Side::Long, t, true), Some(px(90.1)));
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    assert!(p("ew=5 e=0.30 e2=0 xe=3 xea=1").is_ok());
    assert!(p("ew=5 e=0.30 e2=0 xe=3 xea=0").is_ok());
    assert!(p("ew=5 e=0.30 e2=0 xe=3 xea=2").is_err(), "0…1");
    assert!(p("ew=5 e=0.30 e2=0 xea=1").is_err(), "only with xe");
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(!xt(&p("ew=5 e=0.30 e2=0 xe=3").expect("ok").exit).contains("xea"));
    assert!(xt(&p("ew=5 e=0.30 e2=0 xe=3 xea=1").expect("ok").exit).contains("xea: 1"));
}
