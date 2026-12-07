//! TK-951 (`xe`, `xx`): external entry / exit times from the file `P42_XE`; the base first lot is only the anchor of an external entry.

use super::*;
use crate::breakout::data::t0_ms;
use crate::breakout::params::parse_variant;
use crate::breakout::tick::xe::{fill, install, XeTab};

/// The signal of `E2World::run` (engine ms).
fn sig_ms(w: &E2World) -> i64 {
    w.abs(10_000)
}

/// One table for every test of the process (the table is global): cells 1…6 entries, 7 exit, all for the signal of `e2_world`;
/// TK-954 cells 21…25 (`xk`, `x2c`, `x2f`, `tk954_tests`).
pub(super) fn table(w: &E2World) {
    let t0 = t0_ms();
    let s = t0 + sig_ms(w);
    let rows = [
        (1, w.abs(30_000)),      // a later entry at 99.95
        (3, w.abs(70_000)),      // after the anchor's stop at 60 s
        (4, w.abs(10_000) - 5),  // before the base entry
        (5, w.abs(45_000)),      // the last print 15 s old
        (6, w.abs(10_000)), // the base entry (abs 10 004) minus lat — the order arrives at the base entry
        (7, w.abs(35_000)), // exit cell
        (21, w.abs(10_000)), // TK-954 skip
        (22, w.abs(15_000)), // TK-954 cut lot 2 before its fill (20 s)
        (23, w.abs(25_000)), // TK-954 cut lot 2 after its fill
        (24, w.abs(30_000)), // TK-954 lot 2 at 30 s
        (25, w.abs(10_000) - 5), // TK-954 lot 2 before lot 1's entry
    ];
    let mut text = String::from("cell,sym,sig_ms,t_ms\n");
    for (c, t) in rows {
        text.push_str(&format!("{c},TEST,{s},{}\n", t0 + t));
    }
    let _ = install(XeTab::parse(&text).expect("table"));
}

fn xe_world(cell: u16) -> E2World {
    let mut w = e2_world();
    w.ex.e2_pm = 0;
    w.ex.xe = cell;
    table(&w);
    w
}

/// Long: signal at 99.7 (anchor), 99.95 at 30 s, a dip at 35 s between the two stops (only the later entry's own stop), every stop at 60 s.
fn ticks(dip: f64) -> Vec<(i64, f64, bool)> {
    vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.8, false),
        (30_000, 99.95, false),
        (35_000, dip, true),
        (40_000, 99.8, false),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
    ]
}

/// The dip price between the own stop of the 99.95 entry and the anchor's stop (99.7).
fn mid_dip(w: &E2World) -> f64 {
    let s = w.ex.s_pm as f64 / 100_000.0;
    (99.95 * (1.0 - s) + 99.7 * (1.0 - s)) / 2.0
}

#[test]
fn table_is_strict() {
    let ok = XeTab::parse("cell,sym,sig_ms,t_ms\n1,AAA,10,20\n2,AAA,10,30\n").expect("ok");
    assert_eq!(ok.get(1, "AAA", 10), Some(20));
    assert_eq!(ok.get(2, "AAA", 10), Some(30));
    assert_eq!(ok.get(3, "AAA", 10), None);
    assert_eq!(ok.get(1, "BBB", 10), None);
    assert!(XeTab::parse("cell,sym,sig,t\n").is_err(), "header");
    assert!(
        XeTab::parse("cell,sym,sig_ms,t_ms\n1,AAA,10,20\n1,AAA,10,21\n").is_err(),
        "repeated"
    );
    assert!(
        XeTab::parse("cell,sym,sig_ms,t_ms\n1,AAA,10\n").is_err(),
        "fields"
    );
}

#[test]
fn enters_at_the_row_time_with_its_own_stop() {
    let w = xe_world(1);
    let r = w.run(&ticks(mid_dip(&w)));
    assert_eq!(r.xe, [0, 0, 0, 0, 1]);
    assert_eq!(r.trades.len(), 1);
    let t = &r.trades[0];
    assert_eq!((t.entry_ms, t.entry_px), (w.abs(30_000) + 4, px(99.95)));
    // the dip at 35 s is below the own stop of the 99.95 entry, above the anchor's stop (99.7): only the own stop takes it
    assert_eq!(t.kind, ExitKind::HardStop);
    assert!(
        t.exit_ms >= w.abs(35_000) && t.exit_ms < w.abs(40_000),
        "{} vs {}",
        t.exit_ms,
        w.abs(35_000)
    );
    assert!(t.lot2.is_none() && t.lad.is_empty());
    // the anchor alone (xe off, e2 0) survives the dip and stops at 60 s
    let mut b = e2_world();
    b.ex.e2_pm = 0;
    let rb = b.run(&ticks(mid_dip(&w)));
    assert_eq!(rb.trades.len(), 1);
    assert!(rb.trades[0].exit_ms >= w.abs(60_000));
}

#[test]
fn at_the_base_entry_it_is_the_base_trade() {
    let w = xe_world(6);
    let tk = ticks(99.75);
    let a = w.run(&tk);
    let mut b = e2_world();
    b.ex.e2_pm = 0;
    let rb = b.run(&tk);
    assert_eq!(a.xe[4], 1);
    let (x, y) = (&a.trades[0], &rb.trades[0]);
    assert_eq!(
        (x.entry_ms, x.entry_px, x.exit_ms, x.kind, x.takes),
        (y.entry_ms, y.entry_px, y.exit_ms, y.kind, y.takes)
    );
    assert!((x.net - y.net).abs() < 1e-9);
}

#[test]
fn no_trade_without_a_row_after_the_anchor_or_before_the_entry_or_without_a_print() {
    for (cell, k) in [(2u16, 0usize), (4, 1), (3, 2), (5, 3)] {
        let w = xe_world(cell);
        let r = w.run(&ticks(99.75));
        assert!(r.trades.is_empty(), "cell {cell}");
        let mut want = [0u64; 5];
        want[k] = 1;
        assert_eq!(r.xe, want, "cell {cell}");
    }
}

#[test]
fn fill_is_the_worse_of_the_last_side_print_and_the_last_print() {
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
    // long: the last buyer-taker print 99.90, then a seller print 99.92 — the worse (higher) price
    let s = mk(&[(0, 99.9, false), (500, 99.92, true)]);
    assert_eq!(fill(&s, "TEST", Side::Long, w.abs(900)), Some(px(99.92)));
    // a later seller print lower than the buyer print — the buyer print stands
    let s = mk(&[(0, 99.9, false), (500, 99.85, true)]);
    assert_eq!(fill(&s, "TEST", Side::Long, w.abs(900)), Some(px(99.9)));
    // the side print older than 1 s — no fill
    assert_eq!(fill(&s, "TEST", Side::Long, w.abs(1_200)), None);
    // short: the frame price — the worse is the lower real price
    let s = mk(&[(0, 99.9, true), (500, 99.88, false)]);
    assert_eq!(fill(&s, "TEST", Side::Short, w.abs(900)), Some(-px(99.88)));
}

#[test]
fn exit_cell_closes_every_lot_at_its_time() {
    let mut w = e2_world();
    w.ex.xx = 7;
    table(&w);
    let tk = vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.9, false), // lot 2 at 0,1 %
        (30_000, 99.95, false),
        (36_000, 99.97, false),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
    ];
    let r = w.run(&tk);
    assert_eq!(r.xx, [1, 0]);
    let t = &r.trades[0];
    assert!(t.lot2.is_some());
    assert_eq!(t.kind1, ExitKind::TimeExit);
    assert!(
        t.exit_ms >= w.abs(36_000) && t.exit_ms < w.abs(60_000),
        "{}",
        t.exit_ms
    );
    assert_eq!(t.lot2.as_ref().map(|o| o.kind), Some(ExitKind::TimeExit));
    // without a row of the cell — the old trade (the stop at 60 s)
    w.ex.xx = 8;
    let r = w.run(&tk);
    assert_eq!(r.xx, [0, 1]);
    assert!(r.trades[0].exit_ms >= w.abs(60_000));
}

#[test]
fn keys_are_strict() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    assert!(p("ew=5 e=0.30 e2=0 xe=3").is_ok());
    assert!(p("ew=5 e=0.30 e2=0.05 xe=3").is_err(), "one lot");
    assert!(p("ew=5 e=0.30 e2=0 xe=3 xx=2").is_err(), "not with xx");
    assert!(p("ew=0 e=0.30 e2=0 xe=3").is_err(), "tape entry");
    assert!(p("ew=5 e=0.30 e2=0.05 xx=2").is_ok());
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(!xt(&Params::base().exit).contains("xe"));
    assert!(xt(&p("ew=5 e=0.30 e2=0 xe=3").expect("ok").exit).contains("xe: 3"));
}
