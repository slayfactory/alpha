//! TK-1038 (the TK-1036 retest protocol, owner «для ретестов на время можно выключить или ослабить выход по возврату за уровень»).
//! `rw` / `rwd` / `rwt`: the return exit `rt` is held at the level + `rwt` (never tighter than `rf`; negative — off) for `rw` minutes counted from the BREAK print (the first print beyond the level by `rwd`),
//! not from the touch; default 0 = the earlier flow. Lot level: a short through `sim_fill_mem` (level 99,6, entry 100,0, `rf` 0,2 % → 99,7992; the break 1 % → 98,604; the window threshold 0,5 % → 100,098).
//! `rre` / `rrd` / `rrw` / `rrb` / `rrz` / `rrn`: the re-sell on the retest of the broken level after the base lot's exit — trade level, in the frame (a long world, level 100,0: the break is 101,0, the band
//! limit 100,3 for `rrd` 0,3 %). Maker line (`rre = 1`): a limit at the level + `rrd` on the tick grid, filled by the first print strictly through it, at the limit price; taker line (`rre = 2`): the first print
//! `lat` after the trigger; the new lot has its own stop, the return exit off; only if the base position is closed at the fill moment.

use super::*;
use crate::breakout::fingerprint::{exit_text, fingerprint};
use crate::breakout::orders::{EV_CANCEL, EV_REPRICE, OID_RT};
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{sim_fill_mem, LevelCtx, TickResult, Units};

// ---------------------------------------------------------------- rw: lot level (short)

const D: usize = 3;
const N: i64 = 1_000_000_000; // 1000 $ lot, micro-USD
const E0: u32 = 1_000; // the entry moment (ms of the day)
const TICK: i64 = 1_000_000; // 0,01 in price ×1e8

fn at(off: u32) -> i64 {
    D as i64 * DAY_MS + i64::from(off)
}

/// A short entered at 100,0, the stop 2,5 % = 102,5, the takes far away, the return exit 0,2 % (hold 0 s); the window `rw` minutes (0 — off) with the threshold `rwt` (‰ of a percent, negative — off).
fn ex_rw(rw_min: i64, rwt_pm: i64) -> ExitCfg {
    let mut ex = ex_test();
    ex.be_mode = 1;
    ex.s_pm = 2500;
    ex.t_low_m = 20_000;
    ex.t_high_m = 30_000;
    ex.lat_ms = 0;
    ex.lat_exit_ms = 0;
    ex.rt_f_pm = 200;
    ex.rt_s = 0;
    ex.rw_min = rw_min;
    ex.rw_t_pm = rwt_pm;
    ex
}

fn run_rw(ticks: &[(u32, f64)], ex: &ExitCfg, rm_tk: i64) -> TickOut {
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
        s1_end: None,
        sk: Default::default(),
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    };
    sim_fill_mem(
        &src,
        "TEST",
        at(E0),
        -px(100.0),
        Side::Short,
        Units::from(NATR),
        ex,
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

/// The touch at 99,6 (2 s), the break at 98,5 (3 s, beyond 98,604), the bounce at 99,85 (4 s: past the base threshold 99,7992, short of the window one 100,098), then `rest`.
fn tape(rest: &[(u32, f64)]) -> Vec<(u32, f64)> {
    let mut v = vec![(2_000, 99.6), (3_000, 98.5), (4_000, 99.85)];
    v.extend_from_slice(rest);
    v
}

#[test]
fn rw_off_is_the_base_return_exit_at_the_bounce() {
    let o = run_rw(&tape(&[]), &ex_rw(0, 500), 0);
    assert_eq!(exit_of(&o), (at(4_000), ExitKind::Return, px(99.85)));
    // `rw` on but the price never breaks (98,604): the window never opens, the base exit
    let nb = run_rw(
        &[(2_000, 99.6), (3_000, 99.0), (4_000, 99.85)],
        &ex_rw(5, 500),
        0,
    );
    assert_eq!(exit_of(&nb), (at(4_000), ExitKind::Return, px(99.85)));
}

#[test]
fn rw_holds_the_threshold_at_the_level_plus_rwt_inside_the_window() {
    let ex = ex_rw(5, 500);
    // the bounce at 99,85 is inside the window: no exit; 100,2 ≥ 100,098 — the exit
    let o = run_rw(&tape(&[(5_000, 100.2)]), &ex, 0);
    assert_eq!(exit_of(&o), (at(5_000), ExitKind::Return, px(100.2)));
    // the window is counted from the BREAK (3 s), not from the touch (2 s): it ends at 303 s
    let end = 3_000 + 5 * 60_000;
    let before = run_rw(&tape(&[(end - 1, 99.85), (end + 1_000, 99.0)]), &ex, 0);
    assert_eq!(
        before.kind,
        ExitKind::Forced,
        "99,85 at the last ms of the window: no exit"
    );
    let after = run_rw(&tape(&[(end - 1, 99.85), (end, 99.85)]), &ex, 0);
    assert_eq!(exit_of(&after), (at(end), ExitKind::Return, px(99.85)));
}

#[test]
fn rwt_negative_switches_the_return_exit_off_inside_the_window() {
    let ex = ex_rw(5, -1000);
    // 100,5 is far past any threshold, short of the stop 102,5: no exit inside the window
    let o = run_rw(&tape(&[(5_000, 100.5), (6_000, 99.0)]), &ex, 0);
    assert_eq!(o.kind, ExitKind::Forced);
    // the window is over: the base threshold again
    let end = 3_000 + 5 * 60_000;
    let after = run_rw(&tape(&[(5_000, 100.5), (end, 99.85)]), &ex, 0);
    assert_eq!(exit_of(&after), (at(end), ExitKind::Return, px(99.85)));
}

#[test]
fn rw_never_tightens_a_deeper_rf() {
    // rf 0,8 % → 100,3968 outside the window; rwt 0,5 % would be tighter — the window keeps the deeper one
    let mut ex = ex_rw(5, 500);
    ex.rt_f_pm = 800;
    let o = run_rw(&tape(&[(5_000, 100.2), (6_000, 100.5)]), &ex, 0);
    assert_eq!(exit_of(&o), (at(6_000), ExitKind::Return, px(100.5)));
}

#[test]
fn rw_break_counts_only_within_60_minutes_of_the_fill() {
    let ex = ex_rw(5, 500);
    // the break at 3 500 s (inside the cap fill + 3 600 s): the bounce at 3 501 s is inside the window — no exit
    let inside = run_rw(
        &[(2_000, 99.6), (3_500_000, 98.5), (3_501_000, 99.85)],
        &ex,
        0,
    );
    assert_eq!(inside.kind, ExitKind::Forced);
    // the break at 3 700 s (after the cap): no window opens, the base return exit works
    let late = run_rw(
        &[(2_000, 99.6), (3_700_000, 98.5), (3_701_000, 99.85)],
        &ex,
        0,
    );
    assert_eq!(exit_of(&late), (at(3_701_000), ExitKind::Return, px(99.85)));
}

#[test]
fn rw_maker_return_order_stands_at_the_window_threshold() {
    // rm 1: the trigger inside the window is 100,12 (≥ 100,098); the limit — the threshold on the tick grid (100,09), filled by a trade one tick through (100,08)
    let mut ex = ex_rw(5, 500);
    ex.rm = 1;
    ex.rx_pm = 100;
    let o = run_rw(&tape(&[(5_000, 100.12), (6_000, 100.08)]), &ex, TICK);
    assert_eq!((o.kind, o.exit_ms, o.rtm), (ExitKind::Return, at(6_000), 1));
    assert_eq!(
        o.legs.last().map(|l| (l.px, l.maker)),
        Some((px(100.09), true))
    );
    // without the window the 99,85 bounce already places the order at 99,79
    let b = run_rw(
        &tape(&[(5_000, 99.78)]),
        &{
            let mut e = ex_rw(0, 500);
            e.rm = 1;
            e.rx_pm = 100;
            e
        },
        TICK,
    );
    assert_eq!(
        b.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.79), true))
    );
}

#[test]
fn rw_order_log_shows_the_conditional_order_moved_at_the_break_and_back_at_the_end() {
    let mut ex = ex_rw(5, 500);
    ex.keep_orders = true;
    let end = 3_000 + 5 * 60_000;
    let o = run_rw(&tape(&[(end, 99.85)]), &ex, 0);
    let ev: Vec<(i64, u8, &str)> = o
        .ord
        .iter()
        .filter(|e| e.oid == OID_RT && e.note.starts_with("rw"))
        .map(|e| (e.ms, e.ev, e.note))
        .collect();
    assert_eq!(
        ev,
        vec![
            (at(3_000), EV_REPRICE, "rw window"),
            (at(end), EV_REPRICE, "rw window over"),
        ]
    );
    // `rwt < 0`: cancelled at the break
    let mut off = ex_rw(5, -1000);
    off.keep_orders = true;
    let o2 = run_rw(&tape(&[(end, 99.85)]), &off, 0);
    let first = o2
        .ord
        .iter()
        .find(|e| e.oid == OID_RT && e.note.starts_with("rw"))
        .expect("event");
    assert_eq!((first.ms, first.ev), (at(3_000), EV_CANCEL));
    // off: no `rw` events at all
    let mut plain = ex_rw(0, 500);
    plain.keep_orders = true;
    let o3 = run_rw(&tape(&[]), &plain, 0);
    assert!(o3.ord.iter().all(|e| !e.note.starts_with("rw")));
}

// ---------------------------------------------------------------- rre: trade level (a long world)

const FILLERS: usize = 100;

/// The base tape of the long world: 100 filler prints (the coin tick 0,01 is defined from ≥ 100 trades), the signal at 10 s (99,7), the entry at +4 ms; `rest` — (ms from the minute start, price).
fn world_run(ex: &ExitCfg, rest: &[(i64, f64)]) -> (TickResult, i64) {
    world_run_o(ex, rest, RunOpts::default())
}

fn world_run_o(ex: &ExitCfg, rest: &[(i64, f64)], o: RunOpts) -> (TickResult, i64) {
    let w = e2_world();
    let mut ticks: Vec<Tick> = (0..FILLERS as i64)
        .map(|i| {
            Tick::new(
                px(99.50 + 0.01 * (i % 10) as f64),
                (w.base + i) as u32,
                false,
            )
        })
        .collect();
    ticks.push(Tick::new(px(99.7), (w.base + 10_000) as u32, false));
    ticks.extend(
        rest.iter()
            .map(|&(off, p)| Tick::new(px(p), (w.base + off) as u32, false)),
    );
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), w.t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let sg = TSig {
        ms: (w.t1 as i64 / 1440) * DAY_MS + w.base + 10_000,
        sym: 0,
        level: 0,
        dist: 0,
        t: w.t1 as u32,
        day: (w.t1 / 1440) as u16,
        idx: FILLERS as u32,
        lp: px(100.0),
        far: px(99.9),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    };
    let r = run_tick(&w.syms, &[sg], Side::Long, ex, &w.port, &src, o);
    (r, (w.t1 as i64 / 1440) * DAY_MS + w.base)
}

/// The base cell: one lot, the takes far away, the return exit 0,2 % (→ 99,8 in this frame), no latency but the entry's 4 ms; `rre` mode and its stop 0,5 % (→ 99,5).
fn ex_rre(rre: u8) -> ExitCfg {
    let mut ex = e2_world().ex;
    ex.e2_pm = 0;
    ex.t_low_m = 20_000;
    ex.t_high_m = 30_000;
    ex.lat_exit_ms = 0;
    ex.rt_f_pm = 200;
    ex.rt_s = 0;
    ex.rre = rre;
    ex.rre_z_pm = if rre > 0 { 500 } else { 0 };
    ex
}

/// The base trade ends by the return exit at 22 s (before the break), then: the break at 25 s (101,2 ≥ 101,0), 100,9 (no fill), 100,2 at 30 s (through the band limit 100,3), 100,0 at 31 s, the retest lot
/// falls through its stop 99,5 at 35 s (99,4).
const RETEST: [(i64, f64); 9] = [
    (20_000, 100.05),
    (22_000, 99.7),
    (25_000, 101.2),
    (26_000, 100.9),
    (30_000, 100.2),
    (31_000, 100.0),
    (35_000, 99.4),
    (36_000, 99.4),
    (40_000, 99.4),
];

fn fee(maker_entry: bool, entry: f64, exit: f64) -> f64 {
    let n = NOTIONAL_U as f64 / 1e6;
    n * crate::breakout::costs::leg_fee_bps(!maker_entry) / 1e4
        + n * (exit / entry) * crate::breakout::costs::leg_fee_bps(true) / 1e4
}

#[test]
fn rre_maker_sells_the_retest_after_the_base_exit_with_its_own_stop() {
    let (r, day0) = world_run(&ex_rre(1), &RETEST);
    assert_eq!(r.rre, [1, 0, 0, 0, 0, 1], "found, entered");
    assert_eq!(r.trades.len(), 2);
    let (b, t) = (&r.trades[0], &r.trades[1]);
    assert_eq!(
        (b.kind, b.exit_ms, b.att),
        (ExitKind::Return, day0 + 22_000, 1)
    );
    // the limit 100,3 (the band 100,0 + 0,3 %, on the tick grid), filled by the print at 30 s through it, at the limit price, maker fee
    assert_eq!(
        (t.entry_ms, t.entry_px, t.att),
        (day0 + 30_000, px(100.3), 2)
    );
    assert_eq!((t.kind, t.exit_ms), (ExitKind::HardStop, day0 + 35_000));
    assert_eq!(t.legs.last().map(|l| l.px), Some(px(99.4)));
    assert!(
        (t.fees - fee(true, 100.3, 99.4)).abs() < 0.01,
        "fees {} vs {}",
        t.fees,
        fee(true, 100.3, 99.4)
    );
    // the whole stake, one lot, no return exit (the print 99,7 after the fill would have been one)
    assert!(t.lot2.is_none() && t.lot3.is_none());
}

#[test]
fn rre_taker_line_fills_lat_after_the_trigger_with_the_taker_fee() {
    let (r, day0) = world_run(&ex_rre(2), &RETEST);
    assert_eq!(r.rre, [1, 0, 0, 0, 0, 1]);
    let t = &r.trades[1];
    // the trigger — the print 100,2 at 30 s (≤ 100,3); the order arrives 4 ms later: the first print then is 100,0 at 31 s
    assert_eq!(
        (t.entry_ms, t.entry_px, t.att),
        (day0 + 31_000, px(100.0), 2)
    );
    assert_eq!((t.kind, t.exit_ms), (ExitKind::HardStop, day0 + 35_000));
    assert!(
        (t.fees - fee(false, 100.0, 99.4)).abs() < 0.01,
        "fees {} vs {}",
        t.fees,
        fee(false, 100.0, 99.4)
    );
}

#[test]
fn rre_taker_line_pays_the_taker_fee_even_when_the_base_entry_is_a_maker_limit() {
    // the base entry is the `mk1` limit (99,69 filled by the print 99,6 at 12 s); the re-sell on the taker line is a taker entry
    let rest: Vec<(i64, f64)> = [(12_000, 99.6)].into_iter().chain(RETEST).collect();
    let o = RunOpts {
        mk: 1,
        ..RunOpts::default()
    };
    let (r, day0) = world_run_o(&ex_rre(2), &rest, o);
    assert_eq!(r.trades.len(), 2, "{:?}", r.rre);
    let (b, t) = (&r.trades[0], &r.trades[1]);
    assert_eq!(
        b.entry_ms,
        day0 + 12_000,
        "the base lot entered by the limit"
    );
    assert_eq!((t.entry_ms, t.entry_px), (day0 + 31_000, px(100.0)));
    assert!(
        (t.fees - fee(false, 100.0, 99.4)).abs() < 0.01,
        "fees {} vs taker {}",
        t.fees,
        fee(false, 100.0, 99.4)
    );
    // the maker line stays a maker entry under the same base
    let (r1, _) = world_run_o(&ex_rre(1), &rest, o);
    assert!((r1.trades[1].fees - fee(true, 100.3, 99.4)).abs() < 0.01);
}

#[test]
fn rre_off_is_the_single_base_trade() {
    let (r, day0) = world_run(&ex_rre(0), &RETEST);
    assert_eq!(r.rre, [0; 6]);
    assert_eq!(r.trades.len(), 1);
    assert_eq!(r.trades[0].exit_ms, day0 + 22_000);
}

#[test]
fn rre_needs_the_base_position_closed_at_the_fill() {
    // no return exit: the base lot is open at the retest fill (30 s) — counted, no new lot
    let mut ex = ex_rre(1);
    ex.rt_f_pm = 0;
    let (r, _) = world_run(&ex, &RETEST);
    assert_eq!(r.rre, [0, 0, 1, 0, 0, 0]);
    assert_eq!(r.trades.len(), 1);
}

#[test]
fn rre_no_break_or_no_fill_in_the_life_enters_nothing() {
    // the price never gets to 101,0
    let calm: Vec<(i64, f64)> = vec![
        (20_000, 100.05),
        (22_000, 99.7),
        (30_000, 100.6),
        (40_000, 99.4),
    ];
    let (r, _) = world_run(&ex_rre(1), &calm);
    assert_eq!((r.rre, r.trades.len()), ([0, 1, 0, 0, 0, 0], 1));
    // the break at 25 s, life 1 min: the fill print at 90 s is too late
    let mut ex = ex_rre(1);
    ex.rre_w_min = 1;
    let late: Vec<(i64, f64)> = vec![
        (20_000, 100.05),
        (22_000, 99.7),
        (25_000, 101.2),
        (90_000, 100.0),
    ];
    let (r2, _) = world_run(&ex, &late);
    assert_eq!((r2.rre, r2.trades.len()), ([0, 1, 0, 0, 0, 0], 1));
    // the same print inside a 3-min life fills
    ex.rre_w_min = 3;
    let (r3, _) = world_run(&ex, &late);
    assert_eq!((r3.rre[0], r3.rre[5], r3.trades.len()), (1, 1, 2));
}

#[test]
fn rre_limit_at_the_level_fills_only_strictly_through_it() {
    // rrd 0: the limit is the level 100,0; 100,2 and 100,0 do not fill it, 99,9 does (at 100,0)
    let mut ex = ex_rre(1);
    ex.rre_d_pm = 0;
    let (r, day0) = world_run(&ex, &RETEST);
    assert_eq!(
        r.rre,
        [1, 0, 0, 0, 0, 1],
        "100,2 and 100,0 do not fill it; 99,4 at 35 s does"
    );
    let t = &r.trades[1];
    assert_eq!((t.entry_ms, t.entry_px), (day0 + 35_000, px(100.0)));
}

#[test]
fn rre_lot_config_switches_the_return_family_off_and_takes_the_stop_keys() {
    let mut e = ex_rre(1);
    e.rm = 2;
    e.rx_pm = 100;
    e.rw_min = 5;
    e.rt_k = true;
    e.zs_pm = 700;
    e.sl_m = 3000;
    e.rre_z_pm = 500;
    e.rre_n_m = 1000;
    let l = e.rre_lot();
    assert_eq!((l.rt_f_pm, l.rt_s, l.rm, l.rw_min, l.rre), (0, 0, 0, 0, 0));
    assert!(!l.rt_k);
    assert_eq!((l.zs_pm, l.sl_m), (500, 1000));
    assert_eq!((l.s_pm, l.n_tp, l.q_pct), (e.s_pm, e.n_tp, e.q_pct));
}

// ---------------------------------------------------------------- keys

#[test]
fn rw_rre_parse_validate_fingerprint_only_when_on() {
    let (_, p0) = parse_variant("x ew=5 rf=200").expect("parse");
    assert_eq!((p0.exit.rw_min, p0.exit.rre), (0, 0));
    let f0 = fingerprint(&p0);
    let d0 = exit_text(&p0.exit);
    assert!(
        !d0.contains("rw:") && !d0.contains("rre:"),
        "off — no field: {d0}"
    );
    let (_, z) = parse_variant("x ew=5 rf=200 rw=0 rre=0").expect("parse");
    assert_eq!(fingerprint(&z), f0, "explicit zeros — the same fingerprint");
    let (_, w) = parse_variant("x ew=5 rf=200 rw=5 rwd=1 rwt=0.5").expect("parse");
    assert_eq!(
        (w.exit.rw_min, w.exit.rw_d_pm, w.exit.rw_t_pm),
        (5, 1000, 500)
    );
    assert_ne!(fingerprint(&w), f0);
    let (_, off) = parse_variant("x ew=5 rf=200 rw=5 rwt=-1").expect("parse");
    assert_eq!(off.exit.rw_t_pm, -1000);
    let (_, r) = parse_variant("x ew=5 rre=1 rrd=0 rrw=3 rrz=0.5").expect("parse");
    assert_eq!(
        (
            r.exit.rre,
            r.exit.rre_d_pm,
            r.exit.rre_w_min,
            r.exit.rre_z_pm
        ),
        (1, 0, 3, 500)
    );
    let d = exit_text(&r.exit);
    assert!(d.contains("rre: 1") && d.contains("rrw: 3"), "{d}");
    assert_ne!(fingerprint(&r), f0);
    for bad in [
        "x ew=5 rw=5",                      // no return exit
        "x ew=5 rf=200 rwd=2",              // rwd without rw
        "x ew=5 rf=200 rwt=0.5 rw=5 rwd=0", // a zero break depth
        "x ew=5 rf=200 rw=5 rwt=-2",        // below -1
        "x ew=5 rrw=3",                     // rre keys without rre
        "x ew=5 rre=3",                     // beyond the range
        "x ew=5 rre=1 rrw=0",               // no life
        "x ew=5 rre=1 zn=1",                // attempts counter
        "x ew=5 rre=1 pw=1000",             // the candidate window
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    assert!(
        crate::breakout::cli::reject_tick_only(&w, "x").is_err(),
        "the minute engine rejects rw"
    );
    assert!(
        crate::breakout::cli::reject_tick_only(&r, "x").is_err(),
        "the minute engine rejects rre"
    );
}
