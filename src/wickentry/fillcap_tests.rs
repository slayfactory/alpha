//! Tests of the per-lot fill cap (TK-1125, `fillcap.rs`, the engine's `gen_core` / `cap_exit`, the side-aware taker exits of `walk.rs`) on hand-built tapes: the predicate, the matching $ (half-open window, other aggressor, zero volume),
//! Hall's condition (seven lots on one print share what traded; a later fill falls into an earlier window), the entry granted a share of its lot (the LYN 17.12 case: 500 $ against 45.2 $ -> 0.0904), the side-aware touch, a zero-volume
//! touch, a maker exit split in two pieces, and the exit side of a stop; with the rules off the engine is the stored one.

use super::engine::{gen, Fill, Ledger, Params};
use super::fillcap::{e8, matches_at, matching_usd, ms_has_match, CapBook, FillView, LIFE_MS};
use super::grid::second_arrays;
use super::macd::MacdCfg;
use super::scan::Scan;
use super::walk::{
    exit_side_ok, taker_fill_at_bm, walk_centre_stop_fill, walk_centre_stop_fill_bm, TakerFill,
    HOW_STOP,
};

const LAT: i64 = 4;
const TICK: f64 = 0.01;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_predicate_is_the_side_and_the_price_of_each_role() {
    let l = e8(100.0);
    // our maker buy at 100: a seller's print (bm) at 100 or lower
    assert!(matches_at(true, true, l, e8(99.99), true));
    assert!(matches_at(true, true, l, e8(100.0), true));
    assert!(!matches_at(true, true, l, e8(100.01), true));
    assert!(!matches_at(true, true, l, e8(99.99), false));
    // our maker sell at 100: a buyer's print at 100 or higher
    assert!(matches_at(false, true, l, e8(100.01), false));
    assert!(!matches_at(false, true, l, e8(99.99), false));
    assert!(!matches_at(false, true, l, e8(100.01), true));
    // a taker sell consumes the bid: a seller's print; a taker buy a buyer's print
    assert!(matches_at(false, false, l, e8(100.0), true));
    assert!(matches_at(true, false, l, e8(100.0), false));
    // the integer price is the tape's unit
    assert_eq!(e8(0.0012345678), 123_457);
}

fn tape_of(rows: &[(i64, f64, f64, bool)]) -> (Vec<i64>, Vec<f64>, Vec<f64>, Vec<bool>) {
    (
        rows.iter().map(|r| r.0).collect(),
        rows.iter().map(|r| r.1).collect(),
        rows.iter().map(|r| r.2).collect(),
        rows.iter().map(|r| r.3).collect(),
    )
}

#[test]
fn the_matching_usd_counts_the_window_the_aggressor_and_the_price() {
    // our maker buy at 99.98 touched at t = 1000: [1000, 2000) half-open
    let (t, p, v, bm) = tape_of(&[
        (999, 99.97, 1.0, true),    // before the touch
        (1000, 99.97, 2.0, true),   // the touch
        (1500, 99.98, 4.0, true),   // at the level
        (1700, 99.99, 8.0, true),   // above the level: not ours
        (1800, 99.97, 16.0, false), // a buyer's print: cannot fill a bid
        (1999, 99.90, 32.0, true),  // through, last ms of the window
        (2000, 99.90, 64.0, true),  // the window's end
    ]);
    let fv = FillView {
        v: &v,
        bm: &bm,
        cap: 1.0,
        lot_usd: 500.0,
    };
    let m = matching_usd(&fv, &t, &p, 1000, LIFE_MS, true, true, 99.98);
    assert!(close(m, 2.0 + 4.0 + 32.0), "{m}");
    // the touch's own millisecond holds a valid print; a millisecond of the other aggressor only does not
    assert!(ms_has_match(&fv, &t, &p, 1000, true, true, 99.98));
    assert!(!ms_has_match(&fv, &t, &p, 1800, true, true, 99.98));
    assert!(!ms_has_match(&fv, &t, &p, 1700, true, true, 99.98));
    // a zero-volume print is a valid print with nothing traded
    let (t0, p0, v0, bm0) = tape_of(&[(0, 99.97, 0.0, true)]);
    let f0 = FillView {
        v: &v0,
        bm: &bm0,
        cap: 1.0,
        lot_usd: 500.0,
    };
    assert!(ms_has_match(&f0, &t0, &p0, 0, true, true, 99.98));
    assert!(close(
        matching_usd(&f0, &t0, &p0, 0, LIFE_MS, true, true, 99.98),
        0.0
    ));
}

#[test]
fn an_entry_against_45_dollars_gets_0904_of_its_lot() {
    // the LYN 17.12 entry: 500 $ of ours against 45.2 $ that traded in its second
    let mut b = CapBook::default();
    let g = b.grant(1_000, e8(99.98), true, true, 500.0, 1.0 * 45.2);
    assert!(close(g / 500.0, 0.0904), "{g}");
    // the 25 % row: a quarter of the same prints
    let mut b = CapBook::default();
    let g = b.grant(1_000, e8(99.98), true, true, 500.0, 0.25 * 45.2);
    assert!(close(g, 11.3));
    // nothing traded: nothing is granted
    let mut b = CapBook::default();
    assert!(close(
        b.grant(1_000, e8(99.98), true, true, 500.0, 0.0),
        0.0
    ));
    // plenty traded: the whole lot
    let mut b = CapBook::default();
    assert!(close(
        b.grant(1_000, e8(99.98), true, true, 500.0, 5_000.0),
        500.0
    ));
}

#[test]
fn seven_lots_on_one_print_share_what_traded() {
    // seven rungs of a buy ladder filled by one sweep at t = 1000, prices 99.98 down to 99.92, 500 $ each; the prints at
    // or below each level in the second: 484 $ at the shallowest, less at the deeper ones (the sweep went through them)
    let mut b = CapBook::default();
    let lim = [484.0, 484.0, 400.0, 300.0, 300.0, 200.0, 100.0];
    let mut got = Vec::new();
    for (k, l) in lim.iter().enumerate() {
        let px = e8(99.98 - 0.01 * (k as f64));
        got.push(b.grant(1_000, px, true, true, 500.0, *l));
    }
    // price priority: the shallowest takes what it can; the deeper ones find the window used
    assert!(close(got[0], 484.0), "{got:?}");
    assert!(got[1..].iter().all(|&g| close(g, 0.0)), "{got:?}");
    let total: f64 = got.iter().sum();
    assert!(total <= 484.0 + 1e-9, "{total}");
    // the window of each earlier fill holds at most its own limit (Hall's condition)
    let mut b = CapBook::default();
    let g1 = b.grant(1_000, e8(99.98), true, true, 300.0, 400.0); // 300 of 400
    let g2 = b.grant(1_500, e8(99.97), true, true, 300.0, 1_000.0); // deeper, 500 ms later: the first window has 100 left
    assert!(close(g1, 300.0) && close(g2, 100.0), "{g1} {g2}");
    // a fill after the first one's second does not share its prints
    let g3 = b.grant(2_000, e8(99.97), true, true, 300.0, 1_000.0);
    assert!(close(g3, 300.0), "{g3}");
    // a shallower later fill is not inside the deeper one's window: only its own limit binds it
    let mut b = CapBook::default();
    b.grant(1_000, e8(99.97), true, true, 100.0, 100.0);
    let g = b.grant(1_200, e8(99.98), true, true, 500.0, 1_000.0);
    assert!(close(g, 500.0), "{g}");
    // the other side is another pool
    let mut b = CapBook::default();
    b.grant(1_000, e8(100.02), false, true, 100.0, 100.0);
    assert!(close(
        b.grant(1_000, e8(99.98), true, true, 500.0, 500.0),
        500.0
    ));
    b.prune(10_000);
    assert!(b.is_empty());
    // a taker piece and a resting order of one side are filled by different prints: two pools; two taker pieces of one window share
    let mut b = CapBook::default();
    b.grant(1_000, e8(100.02), false, true, 100.0, 100.0);
    assert!(close(
        b.grant(1_000, e8(100.02), false, false, 500.0, 500.0),
        500.0
    ));
    assert!(close(
        b.grant(1_200, e8(100.02), false, false, 500.0, 500.0),
        0.0
    ));
    assert!(close(
        b.grant(1_200, e8(100.02), false, true, 500.0, 500.0),
        0.0
    ));
}

/// A hand tape of one coin: `ns` seconds from `w0` = 0, the live centre `gc`, one buy rung (multiple 0.5, base 100, unit 0.04: the level is 99.98), armed only in the seconds `armed`.
struct Fx {
    t: Vec<i64>,
    p: Vec<f64>,
    v: Vec<f64>,
    bm: Vec<bool>,
    gy: Vec<f64>,
    gc: Vec<f64>,
    gs: Vec<f64>,
    low: Vec<f64>,
    unit: Vec<f64>,
    act: Vec<bool>,
    nact: Vec<u32>,
    send: Vec<usize>,
    smin: Vec<f64>,
    smax: Vec<f64>,
}

fn fx(rows: &[(i64, f64, f64, bool)], gc: &[f64], armed: &[usize]) -> Fx {
    let (t, p, v, bm) = tape_of(rows);
    let ns = gc.len();
    let sa = second_arrays(&t, &p, 0, LAT, ns);
    let mut gy = Vec::new();
    let (mut j, mut last) = (0usize, f64::NAN);
    for s in 0..ns {
        while j < t.len() && t[j] < LAT + i64::try_from(s).unwrap() * 1000 {
            last = p[j];
            j += 1;
        }
        gy.push(last);
    }
    Fx {
        t,
        p,
        v,
        bm,
        gy,
        gc: gc.to_vec(),
        gs: vec![0.01; ns],
        low: vec![100.0; ns],
        unit: vec![0.04; ns],
        act: (0..ns).map(|s| armed.contains(&s)).collect(),
        nact: (0..ns)
            .map(|s| {
                (s..ns)
                    .find(|k| armed.contains(k))
                    .map_or(u32::try_from(ns).unwrap(), |k| u32::try_from(k).unwrap())
            })
            .collect(),
        send: sa.send,
        smin: sa.smin,
        smax: sa.smax,
    }
}

fn scan_of<'a>(x: &'a Fx, fill: Option<FillView<'a>>) -> Scan<'a> {
    Scan {
        t: &x.t,
        p: &x.p,
        w0: 0,
        lat: LAT,
        tick: TICK,
        gy: &x.gy,
        gc: &x.gc,
        gx: &x.gc,
        gs: &x.gs,
        lbase: [&x.low, &x.low],
        lunit: [&x.unit, &x.unit],
        dfloor: 0.0,
        dmaxv: 0.0,
        ihs: 0.0,
        act: &x.act,
        nact: &x.nact,
        send: &x.send,
        smin: &x.smin,
        smax: &x.smax,
        cands: None,
        fill,
        flow: None,
    }
}

fn run(x: &Fx, cap: Option<f64>) -> Vec<Fill> {
    let fv = cap.map(|c| FillView {
        v: &x.v,
        bm: &x.bm,
        cap: c,
        lot_usd: 500.0,
    });
    let sc = scan_of(x, fv);
    let prm = Params {
        share_min: 0.0,
        r10: &[],
        r60: &[],
        cap_n: 0,
        cap_mode: 0,
        reentry: false,
        lad: &[0.5],
        macd: MacdCfg::OFF,
    };
    let mut led = Ledger::new();
    let mut out = Vec::new();
    gen(&sc, 0, x.t.len(), &prm, &mut led, &mut out);
    out
}

/// The tape of the entry and the exit tests: a quiet start, the touch at 5 010 ms (through the level 99.98), the matching prints of its second 20.0 + 25.2 = 45.2 $, prints that do not match, then the centre exits.
fn rows_a() -> Vec<(i64, f64, f64, bool)> {
    vec![
        (3_010, 100.00, 10.0, false),
        (5_010, 99.97, 20.0, true), // the touch: through the level, a seller's print
        (5_300, 99.98, 25.2, true), // at the level, a seller's print
        (5_600, 99.99, 100.0, true), // above the level: not ours
        (5_900, 99.97, 30.0, false), // a buyer's print: cannot fill a bid
        (6_100, 99.97, 500.0, true), // after the order's second
        (8_010, 100.06, 10.0, false), // through the centre 100.05: our exit sells, a buyer lifts it
        (8_500, 100.07, 5.0, false),
        (9_100, 100.11, 400.0, false), // the next second: the centre moved to 100.10
    ]
}

const GC: [f64; 12] = [
    100.05, 100.05, 100.05, 100.05, 100.05, 100.05, 100.05, 100.05, 100.05, 100.10, 100.10, 100.10,
];

#[test]
fn the_entry_is_granted_the_matching_dollars_of_its_second_and_the_exit_sells_in_pieces() {
    let x = fx(&rows_a(), &GC, &[5]);
    // the rules off: the stored fill, a whole lot, the centre exit at the first print through 100.05 (8 010 ms)
    let off = run(&x, None);
    assert_eq!(off.len(), 1);
    let f0 = &off[0];
    assert_eq!((f0.t_in, f0.how, f0.t_out), (5_010, 0, 8_010));
    assert!(close(f0.w, 1.0) && f0.m_in.is_nan() && f0.parts == 0);
    // cap 100 %: 45.2 $ of 500 $ traded in the second -> 0.0904 of the lot
    let on = run(&x, Some(1.0));
    assert_eq!(on.len(), 1);
    let f = &on[0];
    assert_eq!(f.t_in, 5_010);
    assert!(
        close(f.m_in, 45.2) && close(f.w, 0.0904),
        "{} {}",
        f.m_in,
        f.w
    );
    // the exit order: want = 0.0904 x 500 x 100.05 / 99.98 = 45.23 $; the prints of its second (8 010 .. 9 010) at or above 100.05
    // that a buyer lifted: 10 + 5 = 15 $ -> the share 15 / 45.23 leaves at 100.05, the rest is walked from the next second
    // (second 9, centre 100.10: the print 100.11 at 9 100 ms sells it at 100.10)
    assert_eq!(f.parts, 1);
    assert_eq!((f.t_out, f.how), (9_100, 0));
    let want = 0.0904 * 500.0 * 100.05 / 99.98;
    let d = 15.0 / want;
    let (n1, n2) = (
        (100.05 - 99.98) / 99.98 * 1e4 - 2.8,
        (100.10 - 99.98) / 99.98 * 1e4 - 2.8,
    );
    assert!(
        close(f.p_out, d * 100.05 + (1.0 - d) * 100.10),
        "{}",
        f.p_out
    );
    assert!(
        (f.net - (d * n1 + (1.0 - d) * n2)).abs() < 1e-6,
        "{} vs {}",
        f.net,
        d * n1 + (1.0 - d) * n2
    );
    // the 25 % row: 11.3 $ of the entry; the exit is capped by a quarter of 15 $
    let q = run(&x, Some(0.25));
    assert!(close(q[0].w, 11.3 / 500.0), "{}", q[0].w);
    assert!(q[0].parts >= 1);
}

#[test]
fn side_only_keeps_the_whole_lot_and_the_stored_exit() {
    // `fs`: the side rules without a cap (cap 0): the touch print is a seller's, so the entry is whole
    let x = fx(&rows_a(), &GC, &[5]);
    let s = run(&x, Some(0.0));
    assert_eq!(s.len(), 1);
    assert!(close(s[0].w, 1.0) && s[0].parts == 0);
    assert_eq!((s[0].t_in, s[0].t_out, s[0].how), (5_010, 8_010, 0));
}

#[test]
fn the_keys_off_give_the_stored_bits() {
    // no `fc` / `fs`: `Scan::fill` is None; the lot is whole (w = 1.0 to the bit, no matching $, no pieces) and the weight multiplies every stored $ to the same bits
    let x = fx(&rows_a(), &GC, &[5]);
    let off = run(&x, None);
    assert_eq!(off.len(), 1);
    let f = &off[0];
    assert_eq!(f.w.to_bits(), 1.0f64.to_bits());
    assert!(f.m_in.is_nan());
    assert_eq!(f.parts, 0);
    for net in [f.net, -3.7e-9, 1234.5678, 0.1 + 0.2] {
        let stored = net * 500.0 * 1e-4;
        let weighted = net * 500.0 * f.w * 1e-4;
        assert_eq!(stored.to_bits(), weighted.to_bits());
    }
    // the exit, the price and the times are those of the side-only run on a tape where nothing is refused
    let s = run(&x, Some(0.0));
    assert_eq!(
        (
            s[0].t_in,
            s[0].t_out,
            s[0].how,
            s[0].p_in.to_bits(),
            s[0].p_out.to_bits(),
            s[0].net.to_bits()
        ),
        (
            f.t_in,
            f.t_out,
            f.how,
            f.p_in.to_bits(),
            f.p_out.to_bits(),
            f.net.to_bits()
        )
    );
}

#[test]
fn a_touch_by_a_print_that_cannot_trade_against_the_order_does_not_fill_it() {
    // the first print through the level is a buyer's: the scan goes on to the seller's print 490 ms later
    let rows = vec![
        (3_010, 100.00, 10.0, false),
        (5_010, 99.97, 50.0, false),
        (5_500, 99.97, 50.0, true),
        (8_010, 100.06, 1_000.0, false),
    ];
    let x = fx(&rows, &GC, &[5]);
    let off = run(&x, None);
    assert_eq!(off[0].t_in, 5_010); // the stored engine fills on a print of either side
    let on = run(&x, Some(1.0));
    assert_eq!(on.len(), 1);
    assert_eq!(on[0].t_in, 5_500);
    assert!(
        close(on[0].m_in, 50.0) && close(on[0].w, 0.1),
        "{} {}",
        on[0].m_in,
        on[0].w
    );
}

#[test]
fn a_touch_with_no_dollars_traded_gives_no_lot() {
    // a zero-volume seller's print: a valid print, nothing traded -> nothing granted, the rung is re-armed and nothing else trades
    let rows = vec![
        (3_010, 100.00, 10.0, false),
        (5_010, 99.97, 0.0, true),
        (8_010, 100.06, 1_000.0, false),
    ];
    let x = fx(&rows, &GC, &[5]);
    assert_eq!(run(&x, None).len(), 1);
    assert!(run(&x, Some(1.0)).is_empty());
    // armed in the next second too and a real print there: the order fills then, in full
    let rows2 = vec![
        (3_010, 100.00, 10.0, false),
        (5_010, 99.97, 0.0, true),
        (5_800, 100.00, 5.0, false),
        (6_100, 99.96, 900.0, true),
        (8_010, 100.06, 1_000.0, false),
    ];
    let x2 = fx(&rows2, &GC, &[5, 6]);
    let on = run(&x2, Some(1.0));
    assert_eq!(on.len(), 1);
    assert_eq!(on[0].t_in, 6_100);
    assert!(close(on[0].w, 1.0), "{}", on[0].w);
}

#[test]
fn a_taker_exit_fills_at_a_print_of_its_own_side() {
    let t = [0i64, 100, 1_010, 1_020, 1_030, 1_040];
    let p = [100.00, 100.00, 99.89, 99.88, 99.87, 99.86];
    // a long exits by selling: a seller's print (bm true); the print through the stop (99.90) is a buyer's, the next is a seller's
    let bm = [false, false, false, true, true, true];
    let gc = [120.0f64; 4];
    let (stop, tf) = (99.90, TakerFill::NONE);
    let stored = walk_centre_stop_fill(
        &t,
        &p,
        0,
        100.0,
        1.0,
        TICK,
        LAT,
        &gc,
        0,
        99.98,
        120.0,
        stop,
        i64::MIN,
        tf,
    )
    .unwrap();
    assert_eq!((stored.kx, stored.how), (2, HOW_STOP));
    assert!(close(stored.xp, 99.89));
    let side = walk_centre_stop_fill_bm(
        &t,
        &p,
        0,
        100.0,
        1.0,
        TICK,
        LAT,
        &gc,
        0,
        99.98,
        120.0,
        stop,
        i64::MIN,
        tf,
        Some(&bm),
        None,
    )
    .unwrap();
    assert_eq!((side.kx, side.how), (3, HOW_STOP));
    assert!(close(side.xp, 99.88));
    // the flags absent: the stored walk bit for bit
    let none = walk_centre_stop_fill_bm(
        &t,
        &p,
        0,
        100.0,
        1.0,
        TICK,
        LAT,
        &gc,
        0,
        99.98,
        120.0,
        stop,
        i64::MIN,
        tf,
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        (none.kx, none.xp.to_bits(), none.net.to_bits()),
        (stored.kx, stored.xp.to_bits(), stored.net.to_bits())
    );
    // a short exits by buying: a buyer's print
    assert!(exit_side_ok(Some(&bm), 0, -1.0) && !exit_side_ok(Some(&bm), 3, -1.0));
    assert!(exit_side_ok(Some(&bm), 3, 1.0) && !exit_side_ok(Some(&bm), 0, 1.0));
    assert!(exit_side_ok(None, 0, 1.0));
    // the stop order of a delay: fills at the first seller's print from the trigger's fill time
    let td = TakerFill::new(25, 0, TICK);
    let (m, px) = taker_fill_at_bm(&t, &p, 2, 1.0, &td, Some(&bm)).unwrap();
    assert_eq!(m, 5); // 1 010 + 25 = 1 035: the first print from then is 1 040, a seller's
    assert!(close(px, 99.86), "{px}");
}

#[test]
fn the_walk_of_the_rest_starts_at_its_print_with_that_seconds_target() {
    // a long at 99.98, the centre 100.05 then 100.10; prints through it at 8 010 (100.06) and 9 100 (100.11)
    let x = fx(&rows_a(), &GC, &[5]);
    let whole = walk_centre_stop_fill_bm(
        &x.t,
        &x.p,
        1,
        99.98,
        1.0,
        TICK,
        LAT,
        &x.gc,
        0,
        99.98,
        100.05,
        0.0,
        i64::MIN,
        TakerFill::NONE,
        None,
        None,
    )
    .unwrap();
    assert_eq!((x.t[whole.kx], whole.how), (8_010, 0));
    // from the print after the second 8's end: the next through print, at the second-9 centre
    let j2 = x.send[8];
    assert_eq!(x.t[j2], 9_100);
    let rest = walk_centre_stop_fill_bm(
        &x.t,
        &x.p,
        1,
        99.98,
        1.0,
        TICK,
        LAT,
        &x.gc,
        0,
        99.98,
        100.05,
        0.0,
        i64::MIN,
        TakerFill::NONE,
        None,
        Some(j2),
    )
    .unwrap();
    assert_eq!((x.t[rest.kx], rest.how), (9_100, 0));
    assert!(close(rest.xp, 100.10), "{}", rest.xp);
}

/// The tape of the rest test: the entry and the first exit piece as `rows_a`, but the market runs away: the buyer's print at 8 800 ms (100.20) is above the next centre (100.10), so the rest is marketable at its re-placement (`how` 1).
fn rows_rest() -> Vec<(i64, f64, f64, bool)> {
    vec![
        (3_010, 100.00, 10.0, false),
        (5_010, 99.97, 20.0, true),
        (5_300, 99.98, 25.2, true),
        (5_600, 99.99, 100.0, true),
        (5_900, 99.97, 30.0, false),
        (6_100, 99.97, 500.0, true),
        (8_010, 100.06, 10.0, false), // through the centre 100.05: the first piece, 10 + 5 + 7 = 22 $ of buyers at 100.05 or higher
        (8_500, 100.07, 5.0, false),
        (8_800, 100.20, 7.0, false),
        (9_100, 100.15, 8.0, true), // second 9: the first seller's print, our taker sell at 100.15; the seller's $ at 100.15 or better in its second: 8 + 6
        (9_400, 100.16, 6.0, true),
        (9_500, 100.20, 100.0, false), // a buyer's print: no depth for a sell
        (9_600, 100.12, 50.0, true),   // a seller's print below the piece's price: not counted
        (10_300, 100.18, 500.0, true), // second 10: the rest is marketable again, the seller's $ cover it
    ]
}

#[test]
fn the_rest_that_meets_the_centre_through_is_capped_every_second_until_it_is_filled() {
    // critic F1: the rest of a split exit that left as an uncapped taker carried 89 % / 71 % of the net; now each following second is capped by the $ that traded at its price or better
    let x = fx(&rows_rest(), &GC, &[5]);
    let on = run(&x, Some(1.0));
    assert_eq!(on.len(), 1);
    let f = &on[0];
    let w = 45.2 / 500.0;
    assert!(close(f.w, w), "{}", f.w);
    // piece 1 (maker at 100.05): 22 $ of 45.23 $
    let d1 = 22.0 / (w * 500.0 * 100.05 / 99.98);
    // piece 2 (taker at 100.15 in second 9): 14 $ of the rest's 0.5136 x 45.2 x 100.15 / 99.98
    let r1 = 1.0 - d1;
    let d2 = 14.0 / (r1 * w * 500.0 * 100.15 / 99.98);
    let r2 = r1 * (1.0 - d2);
    // piece 3 (taker at 100.18 in second 10): 500 $ of prints, the whole rest leaves
    assert_eq!(f.parts, 2, "{} {}", f.parts, f.how);
    assert_eq!((f.t_out, f.how), (10_300, 1));
    let xp = d1 * 100.05 + r1 * d2 * 100.15 + r2 * 100.18;
    assert!(close(f.p_out, xp), "{} vs {xp}", f.p_out);
    let n = |px: f64, fee: f64| (px - 99.98) / 99.98 * 1e4 - 1.4 - fee;
    let net = d1 * n(100.05, 1.4) + r1 * d2 * n(100.15, 3.5) + r2 * n(100.18, 3.5);
    assert!((f.net - net).abs() < 1e-6, "{} vs {net}", f.net);
    // the 25 % row holds the rest to a quarter of the same prints: the rest needs more seconds, never fewer
    let q = run(&x, Some(0.25));
    assert!(q[0].parts >= f.parts, "{} {}", q[0].parts, f.parts);
    // the side rules alone (no cap) keep the stored shape: the whole lot leaves at the first print through the centre
    let s = run(&x, Some(0.0));
    assert_eq!((s[0].parts, s[0].how, s[0].t_out), (0, 0, 8_010));
}
