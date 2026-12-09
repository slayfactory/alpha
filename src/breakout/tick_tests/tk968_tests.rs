//! TK-968 (`xbe`, Fable 3.2 (a): the stop-coming fire used for the stop itself): a row of the file `P42_XE` moves the stop of every lot that is open at the row's arrival
//! (`t_ms + lat`) to its own entry price (break-even, kind `be`), from the first trade not earlier than the arrival.
//! Lot level (a short through `sim_fill_mem`) and trade level (the two-lot world of `tk951_tests`; its table: cell 1 — 30 s, 3 — 70 s (after the stop at 60 s), 4 — before the
//! base entry, 8 — no row, 41 — 15 s, between lot 1 (10 s) and lot 2 (20 s)).

use super::tk951_tests::table;
use super::*;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{sim_fill_mem, LevelCtx, Units};

// ---------------------------------------------------------------- lot level (short)

const D: usize = 3;
const N: i64 = 1_000_000_000; // 1000 $ lot, micro-USD

/// A short entered at 100,0: the stop `s` 2,5 % = 102,5; no slippage, no latency; the takes (20…30 NATR) and the trail are far away — the tests read the stop only.
fn ex_short() -> ExitCfg {
    let mut ex = ex_test();
    ex.be_mode = 1;
    ex.s_pm = 2500;
    ex.t_low_m = 20_000;
    ex.t_high_m = 30_000;
    ex.lat_ms = 0;
    ex.lat_exit_ms = 0;
    ex
}

fn at(off: u32) -> i64 {
    D as i64 * DAY_MS + i64::from(off)
}

/// One short lot: entry 100,0 at `entry` (ms of the day), the tape `ticks` (ms of the day, price), the row's arrival `xbe` (ms of the day; `None` — no row).
fn lot(entry: u32, ticks: &[(u32, f64)], xbe: Option<u32>) -> TickOut {
    let v: Vec<Tick> = ticks
        .iter()
        .map(|&(off, p)| Tick::new(px(p), off, false))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), D), Arc::new(v));
    let src = MemSrc(m);
    let lc = LevelCtx {
        lp: -px(99.6),
        far: -px(99.6),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: xbe.map(at),
    };
    sim_fill_mem(
        &src,
        "TEST",
        at(entry),
        -px(100.0),
        Side::Short,
        Units::from(NATR),
        &ex_short(),
        lc,
        N,
        0,
        None,
    )
}

fn exit_of(o: &TickOut) -> (i64, ExitKind, i64) {
    (
        o.exit_ms,
        o.kind,
        o.legs.last().map(|l| l.px).expect("exit leg"),
    )
}

#[test]
fn short_stop_moves_to_its_entry_price_from_the_arrival() {
    let tape = [
        (2_000, 99.0),
        (3_000, 98.5),
        (5_000, 99.6),  // below the entry price: the new stop (100,0) is not touched
        (6_000, 100.0), // exactly at the entry price: the stop triggers, the exit is at the entry price
        (7_000, 103.0),
    ];
    // no row: the stop stays at 102,5 and takes the print at 103
    assert_eq!(
        exit_of(&lot(1_000, &tape, None)),
        (at(7_000), ExitKind::HardStop, px(103.0))
    );
    // a row arriving at 4 s: from it the stop stands at the entry price, break-even, filled at 100,0
    assert_eq!(
        exit_of(&lot(1_000, &tape, Some(4_000))),
        (at(6_000), ExitKind::BreakEven, px(100.0))
    );
}

#[test]
fn a_print_before_the_arrival_does_not_stop_and_a_gap_fills_at_the_print() {
    let tape = [
        (2_000, 100.5), // above the entry price but before the arrival: the stop is still 102,5
        (3_000, 99.0),
        (5_000, 99.9),
        (6_000, 100.2), // through the new stop: filled at the print, not at the stop price
        (7_000, 103.0),
    ];
    assert_eq!(
        exit_of(&lot(1_000, &tape, Some(4_000))),
        (at(6_000), ExitKind::BreakEven, px(100.2))
    );
}

#[test]
fn a_position_beyond_its_entry_price_at_the_arrival_exits_on_the_first_print() {
    let tape = [(2_000, 101.0), (4_500, 101.2), (5_000, 99.0)];
    assert_eq!(
        exit_of(&lot(1_000, &tape, Some(4_000))),
        (at(4_500), ExitKind::BreakEven, px(101.2))
    );
}

#[test]
fn a_lot_filled_at_or_after_the_arrival_keeps_its_base_stop() {
    let tape = [(6_000, 100.5), (7_000, 103.0)];
    let base = exit_of(&lot(5_000, &tape, None));
    assert_eq!(base, (at(7_000), ExitKind::HardStop, px(103.0)));
    // the row arrives before the fill (4 s < 5 s) and at the very moment of the fill (5 s): the lot is not open at it
    assert_eq!(exit_of(&lot(5_000, &tape, Some(4_000))), base);
    assert_eq!(exit_of(&lot(5_000, &tape, Some(5_000))), base);
}

#[test]
fn a_lot_that_exited_before_the_arrival_is_unchanged() {
    let tape = [(2_000, 103.0), (5_000, 100.0)];
    let base = exit_of(&lot(1_000, &tape, None));
    assert_eq!(base, (at(2_000), ExitKind::HardStop, px(103.0)));
    assert_eq!(exit_of(&lot(1_000, &tape, Some(4_000))), base);
}

// ---------------------------------------------------------------- trade level (long, two lots)

/// The two-lot world of `tk951_tests` (level 100, lot 1 at 99,7 at 10 s, the `e2` limit 99,9 fills at 20 s) with the takes far away; `cell` — the `xbe` cell.
fn world(cell: u16) -> E2World {
    let mut w = e2_world();
    w.ex.t_low_m = 5_000;
    w.ex.t_high_m = 6_000;
    w.ex.xbe = cell;
    table(&w);
    w
}

/// Lot 1 at 99,7 (10 s), lot 2 at 99,9 (20 s); a seller print at 99,85 (40 s) — below lot 2's entry, above lot 1's; 99,7 (50 s) — lot 1's entry price; the base stops at 60 s.
fn ticks() -> Vec<(i64, f64, bool)> {
    vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.9, false),
        (30_000, 99.95, false),
        (40_000, 99.85, true),
        (50_000, 99.7, true),
        (60_000, 85.0, true),
        (61_000, 85.0, false),
    ]
}

fn lot1(t: &crate::breakout::tick::TickTrade) -> (i64, ExitKind, i64) {
    let l = t.legs.last().expect("lot 1 exit leg");
    (l.ms, t.kind1, l.px)
}

fn lot2(t: &crate::breakout::tick::TickTrade) -> (i64, ExitKind, i64) {
    let o = t.lot2.as_ref().expect("lot 2");
    exit_of(o)
}

fn same(a: &crate::breakout::tick::TickResult, b: &crate::breakout::tick::TickResult) {
    assert_eq!(a.trades.len(), b.trades.len());
    for (x, y) in a.trades.iter().zip(&b.trades) {
        assert_eq!(
            (x.entry_ms, x.entry_px, x.exit_ms, x.kind, lot1(x), lot2(x)),
            (y.entry_ms, y.entry_px, y.exit_ms, y.kind, lot1(y), lot2(y))
        );
        assert!((x.net - y.net).abs() < 1e-9);
    }
}

#[test]
fn each_open_lot_stops_at_its_own_entry_price() {
    let w = world(1); // the row at 30 s: both lots are open at its arrival (30,004 s)
    let r = w.run(&ticks());
    assert_eq!(r.xbe, [1, 0]);
    let t = &r.trades[0];
    assert_eq!(t.entry_px, px(99.7));
    // lot 2 (entered 99,9) goes out on the 99,85 print, lot 1 (entered 99,7) stands until the print at its entry price
    assert_eq!(
        lot2(t),
        (w.abs(40_000), ExitKind::BreakEven, px(99.85)),
        "lot 2 at its own entry price: 99,85 ≤ 99,9"
    );
    assert_eq!(
        lot1(t),
        (w.abs(50_000), ExitKind::BreakEven, px(99.7)),
        "lot 1 exits at its entry price"
    );
    assert_eq!(t.exit_ms, w.abs(50_000));
    // no row of the cell: the base trade, both lots on the stops at 60 s
    let b = world(8).run(&ticks());
    assert_eq!(b.xbe, [0, 1]);
    assert_eq!(b.trades[0].exit_ms, w.abs(60_000));
    assert_eq!(lot1(&b.trades[0]).1, ExitKind::HardStop);
    assert_eq!(lot2(&b.trades[0]).1, ExitKind::HardStop);
}

#[test]
fn a_row_between_the_lots_moves_lot_1_only() {
    let w = world(41); // arrives at 15,004 s: lot 1 (10,004 s) is open, lot 2 (20,004 s) is not yet
    let r = w.run(&ticks());
    assert_eq!(r.xbe, [1, 0]);
    let t = &r.trades[0];
    assert_eq!(lot1(t), (w.abs(50_000), ExitKind::BreakEven, px(99.7)));
    assert_eq!(
        lot2(t),
        (w.abs(60_000), ExitKind::HardStop, px(85.0)),
        "lot 2 filled after the row: its base stop; 99,85 and 99,7 touch nothing"
    );
    assert_eq!(t.exit_ms, w.abs(60_000));
}

#[test]
fn a_row_before_the_entry_or_after_the_exit_changes_nothing() {
    let base = world(8).run(&ticks());
    for cell in [4u16, 3] {
        // 4: arrives at 9,999 s, before lot 1's fill (10,004 s); 3: at 70 s, after both stops (60 s)
        let r = world(cell).run(&ticks());
        assert_eq!(r.xbe, [1, 0], "cell {cell}");
        same(&r, &base);
    }
}

#[test]
fn keys_are_strict_and_off_is_silent() {
    let p = |l: &str| parse_variant(&format!("x {l}")).map(|(_, p)| p);
    assert!(p("ew=5 e=0.30 e2=0.05 xbe=3").is_ok());
    assert!(p("ew=5 e=0.30 e2=0 xbe=3").is_ok(), "one lot is fine");
    assert!(p("ew=5 e=0.30 e2=0 xe=2 xbe=3").is_err(), "not with xe");
    let xt = crate::breakout::fingerprint::exit_text;
    assert!(!xt(&Params::base().exit).contains("xbe"));
    assert!(xt(&p("ew=5 e=0.30 e2=0.05 xbe=3").expect("ok").exit).contains("xbe: 3"));
}
