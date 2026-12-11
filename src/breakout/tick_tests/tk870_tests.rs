//! TK-870 (owner 05.12, wave 1 of the P-42 hypotheses). H4 `fu`: a candidate dropped by the feature filter uses up its level exactly as a traded one does (default 0 = the earlier flow: the level stays alive).
//! H1 `rm` / `rx`: the return exit `rt` as a maker order at the return threshold, filled by a trade strictly through it by `rm` ticks, given up by `rx` (the market exit as without `rm`); default 0 = off.

use super::*;
use crate::breakout::fingerprint::{exit_text, fingerprint};
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::{run_tick_skip, sim_fill_mem, LevelCtx, Units};
use std::collections::HashSet;

// ---------------------------------------------------------------- H4: `fu`

fn sig(t: usize, off_ms: i64, level: u32, idx: u32) -> TSig {
    TSig {
        ms: (t as i64 / 1440) * DAY_MS + (t as i64 % 1440) * MIN_MS + off_ms,
        sym: 0,
        level,
        dist: 0,
        t: t as u32,
        day: (t / 1440) as u16,
        idx,
        lp: px(100.0),
        far: px(100.0),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

/// One minute of the model: a signal at +10 s, the entry at +20 s (100,0), then `after`.
fn minute(ticks: &mut Vec<Tick>, t: usize, after: &[(u32, f64, bool)]) {
    ticks.push(tk(t, 0, 99.6, false));
    ticks.push(tk(t, 10_000, 99.8, false));
    ticks.push(tk(t, 20_000, 100.0, false));
    for &(ms, p, bm) in after {
        ticks.push(tk(t, ms, p, bm));
    }
}

fn world(ts: &[usize]) -> Sym {
    let mut c = level_world();
    for &t in ts {
        for m in t - 5..t {
            set(&mut c, m, 99.5, 99.6, 99.4, 99.5); // the NATR before the signal: the exit units exist
        }
    }
    Sym::from_cols("TEST", c, Vec::new())
}

fn src_of(t: usize, ticks: Vec<Tick>) -> MemSrc {
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t / 1440), Arc::new(ticks));
    MemSrc(m)
}

fn kinds(r: &crate::breakout::tick::TickResult) -> Vec<ExitKind> {
    r.trades.iter().map(|t| t.kind).collect()
}

#[test]
fn fu_a_dropped_candidate_uses_up_its_level_and_the_old_flow_re_enters() {
    let p = lv_params();
    let t1 = BORN + 100;
    let ts = [t1, t1 + 60, t1 + 120];
    let syms = [world(&ts)];
    let mut ticks = Vec::new();
    let mut sigs = Vec::new();
    for t in ts {
        sigs.push(sig(t, 10_000, 0, ticks.len() as u32 + 1));
        minute(&mut ticks, t, &[(30_000, 90.0, true)]); // the hard stop 5 %
    }
    let src = src_of(t1, ticks);
    let run = |sg: &[TSig], skip: Option<&HashSet<(u16, i64)>>| {
        run_tick_skip(
            &syms,
            sg,
            Side::Long,
            (&p.exit, &p.port),
            &src,
            (RunOpts::default(), skip),
        )
    };
    // the earlier flow: the filter removes S1 from the list — the same coin re-signals the level and is traded (TK-867: 42 of 42)
    let old = run(&sigs[1..], None);
    assert_eq!(kinds(&old), vec![ExitKind::HardStop], "S2 trades the level");
    assert_eq!(old.rej[0], 1, "S3 — the level is spent by S2");
    assert_eq!(old.fu, [0, 0]);
    // `fu`: S1 stays in the stream as dropped — it uses up the level as a traded one
    let skip: HashSet<(u16, i64)> = [(0, sigs[0].ms)].into_iter().collect();
    let on = run(&sigs, Some(&skip));
    assert!(on.trades.is_empty(), "no re-entry: {:?}", on.rej);
    assert_eq!(on.rej[0], 2, "S2 and S3 — the level is spent");
    assert_eq!(on.fu, [1, 0], "one dropped candidate used the level up");
    // no skip set: `run_tick_skip` is `run_tick`, byte for byte
    let all = run(&sigs, None);
    let plain = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!(kinds(&all), kinds(&plain));
    assert_eq!(all.rej, plain.rej);
    assert_eq!(all.trades.len(), plain.trades.len());
    for (a, b) in all.trades.iter().zip(&plain.trades) {
        assert_eq!(
            (a.entry_ms, a.exit_ms, a.net),
            (b.entry_ms, b.exit_ms, b.net)
        );
    }
    // an empty skip set is the same as none
    let empty = HashSet::new();
    let e = run(&sigs, Some(&empty));
    assert_eq!((kinds(&e), e.rej, e.fu), (kinds(&plain), plain.rej, [0, 0]));
}

#[test]
fn fu_a_dropped_candidate_the_portfolio_rejects_does_not_use_the_level_up() {
    let p = lv_params();
    let t1 = BORN + 100;
    let (t2, t3) = (t1 + 5, t1 + 25);
    let syms = [world(&[t1, t2, t3])];
    let mut ticks = Vec::new();
    // A (level 1) is open when the dropped S1 (level 0) arrives: «busy» — S1 is skipped silently; A stops out at t1 + 8 min; S2 (level 0) is later and trades
    let mut sigs = vec![sig(t1, 10_000, 1, 1)];
    minute(&mut ticks, t1, &[]);
    sigs.push(sig(t2, 10_000, 0, ticks.len() as u32 + 1));
    minute(&mut ticks, t2, &[]);
    ticks.push(tk(t1 + 8, 0, 90.0, true)); // A: the hard stop
    sigs.push(sig(t3, 10_000, 0, ticks.len() as u32 + 1));
    minute(&mut ticks, t3, &[(30_000, 90.0, true)]);
    let src = src_of(t1, ticks);
    let skip: HashSet<(u16, i64)> = [(0, sigs[1].ms)].into_iter().collect();
    let r = run_tick_skip(
        &syms,
        &sigs,
        Side::Long,
        (&p.exit, &p.port),
        &src,
        (RunOpts::default(), Some(&skip)),
    );
    assert_eq!(
        kinds(&r),
        vec![ExitKind::HardStop, ExitKind::HardStop],
        "A and S2 trade: {:?}",
        r.rej
    );
    assert_eq!(r.fu, [0, 0], "the busy dropped candidate leaves no trace");
    assert_eq!(r.rej, [0; 6], "and is not counted as a rejection");
}

#[test]
fn fu_parse_validate_and_fingerprint_only_when_on() {
    let (_, off) = parse_variant("x ew=5 fa=oi fo=hi fv=3").expect("parse");
    assert!(!off.filt.fu);
    let (_, on) = parse_variant("x ew=5 fa=oi fo=hi fv=3 fu=1").expect("parse");
    assert!(on.filt.fu);
    let f0 = fingerprint(&off);
    assert!(
        !f0.contains("fu"),
        "off — the fingerprint is the earlier one"
    );
    let (_, z) = parse_variant("x ew=5 fa=oi fo=hi fv=3 fu=0").expect("parse");
    assert_eq!(fingerprint(&z), f0, "explicit zero — the same fingerprint");
    assert_ne!(fingerprint(&on), f0);
    for bad in [
        "x ew=5 fu=1",                            // no filter
        "x fa=oi fo=hi fv=3 fu=1",                // the entry is not by the tape
        "x ew=5 fa=oi fo=hi fv=3 fu=1 reentry=1", // a stop-only level consumption
        "x ew=5 fa=oi fo=hi fv=3 fu=1 mk=1",      // a limit entry
        "x ew=5 fa=oi fo=hi fv=3 fu=1 pw=1000",   // the candidate window
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    assert!(
        crate::breakout::cli::reject_tick_only(&on, "x").is_err(),
        "the minute engine rejects it (through the filter)"
    );
}

// ---------------------------------------------------------------- H1: `rm` / `rx`

const D: usize = 3;
const N: i64 = 1_000_000_000; // 1000 $ lot, micro-USD
const E0: u32 = 1_000; // the entry moment (ms of the day)
const TICK: i64 = 1_000_000; // 0,01 in price ×1e8

/// Short: entry 100, the level 99,6 (touched at 99,6), the return threshold 99,6 + 0,2 % = 99,7992 → the limit 99,79. `rx` 0,1 % → given up at 99,7992 + 0,0996 ≈ 99,8988.
fn ex_rm(rm: u8, rx_pm: i64) -> ExitCfg {
    let mut ex = ex_test();
    ex.be_mode = 1;
    ex.s_pm = 2500; // the stop 2,5 % = 102,5
    ex.lat_ms = 0;
    ex.lat_exit_ms = 0;
    ex.rt_f_pm = 200;
    ex.rt_s = 0;
    ex.rm = rm;
    ex.rx_pm = rx_pm;
    ex
}

fn ex_rm_off(lat: i64) -> ExitCfg {
    let mut ex = ex_rm(0, 0);
    ex.lat_exit_ms = lat;
    ex
}

fn run_rm(ticks: &[(u32, f64)], ex: &ExitCfg, rm_tk: i64) -> TickOut {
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
        D as i64 * DAY_MS + i64::from(E0),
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

fn at(off: u32) -> i64 {
    D as i64 * DAY_MS + i64::from(off)
}

/// The touch at 99,6, the trigger trade at 99,85 (≥ the threshold 99,7992), then `rest`.
fn tape(rest: &[(u32, f64)]) -> Vec<(u32, f64)> {
    let mut v = vec![(2_000, 99.6), (3_000, 99.85)];
    v.extend_from_slice(rest);
    v
}

#[test]
fn rm_off_is_the_market_return_exit_at_the_trigger_trade() {
    let o = run_rm(&tape(&[(4_000, 99.78)]), &ex_rm(0, 0), 0);
    assert_eq!((o.kind, o.exit_ms, o.rtm), (ExitKind::Return, at(3_000), 0));
    let last = o.legs.last().expect("leg");
    assert_eq!((last.px, last.maker), (px(99.85), false));
    // `rm` on but the coin has no tick (`rm_tk = 0`): the same market exit
    let n = run_rm(&tape(&[(4_000, 99.78)]), &ex_rm(1, 100), 0);
    assert_eq!((n.kind, n.exit_ms, n.rtm), (ExitKind::Return, at(3_000), 0));
    assert_eq!(
        n.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.85), false))
    );
}

#[test]
fn rm1_fills_only_by_a_trade_through_the_limit_by_one_tick_at_the_limit_price() {
    let ex = ex_rm(1, 100);
    // 99,79 = the limit (the threshold 99,7992 rounded down to the tick): a touch does not fill, 99,78 does
    let touch = run_rm(&tape(&[(4_000, 99.79), (5_000, 99.80)]), &ex, TICK);
    assert_eq!(
        touch.kind,
        ExitKind::Forced,
        "touch only — the order stands"
    );
    assert_eq!(touch.rtm, 4);
    let o = run_rm(&tape(&[(4_000, 99.79), (5_000, 99.78)]), &ex, TICK);
    assert_eq!((o.kind, o.exit_ms, o.rtm), (ExitKind::Return, at(5_000), 1));
    let last = o.legs.last().expect("leg");
    assert_eq!((last.px, last.maker, last.u), (px(99.79), true, N));
    assert_eq!(o.legs.len(), 1, "the whole lot by the order");
}

#[test]
fn rm2_needs_two_ticks_through() {
    let ex = ex_rm(2, 100);
    let one = run_rm(&tape(&[(4_000, 99.78)]), &ex, 2 * TICK);
    assert_eq!(one.rtm, 4, "one tick through is not enough");
    let two = run_rm(&tape(&[(4_000, 99.78), (5_000, 99.77)]), &ex, 2 * TICK);
    assert_eq!(
        (two.kind, two.exit_ms, two.rtm),
        (ExitKind::Return, at(5_000), 1)
    );
    assert_eq!(
        two.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.79), true))
    );
}

#[test]
fn rx_gives_the_order_up_and_leaves_at_the_market() {
    let ex = ex_rm(1, 100);
    // 99,95 ≥ 99,8988: the order is cancelled, the exit is the market one at that trade (as the base `rt`)
    let o = run_rm(&tape(&[(4_000, 99.95), (5_000, 99.70)]), &ex, TICK);
    assert_eq!((o.kind, o.exit_ms, o.rtm), (ExitKind::Return, at(4_000), 2));
    assert_eq!(
        o.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.95), false))
    );
    // the trigger trade itself is already beyond the give-up price — no order at all, the base exit
    let b = run_rm(&tape(&[(4_000, 99.70)]), &ex_rm(1, 1), TICK);
    assert_eq!((b.kind, b.exit_ms, b.rtm), (ExitKind::Return, at(3_000), 0));
    assert_eq!(
        b.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.85), false))
    );
}

#[test]
fn another_exit_while_the_order_stands_wins() {
    // a wide give-up (5 %): the stop 102,5 fires first
    let ex = ex_rm(1, 5_000);
    let o = run_rm(&tape(&[(4_000, 102.6)]), &ex, TICK);
    assert_eq!(
        (o.kind, o.exit_ms, o.rtm),
        (ExitKind::HardStop, at(4_000), 3)
    );
    assert!(o.legs.iter().all(|l| !l.maker));
}

#[test]
fn rm_standing_at_the_end_of_data_is_a_forced_exit() {
    let o = run_rm(&tape(&[(4_000, 99.80)]), &ex_rm(1, 100), TICK);
    assert_eq!((o.kind, o.rtm), (ExitKind::Forced, 4));
}

#[test]
fn rm_exit_latency_delays_the_order_and_the_fill() {
    let mut ex = ex_rm(1, 100);
    ex.lat_exit_ms = 500;
    // the order is live from 3 500; the price stays above the limit until then (3 200: 99,85), so it rests; the through-trade at 4 000 fills it
    let o = run_rm(&tape(&[(3_200, 99.85), (4_000, 99.70)]), &ex, TICK);
    assert_eq!((o.kind, o.exit_ms, o.rtm), (ExitKind::Return, at(4_000), 1));
    assert_eq!(
        o.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.79), true))
    );
}

#[test]
fn rm_order_marketable_on_arrival_is_the_market_exit_as_without_rm() {
    // the price falls through the limit (99,70 < 99,79) before the order is live (3 504): the order is marketable — taker, the first trade after the arrival, no maker fill at the limit price
    let mut ex = ex_rm(1, 100);
    ex.lat_exit_ms = 4;
    let ticks = tape(&[(3_002, 99.70), (3_010, 99.72)]);
    let o = run_rm(&ticks, &ex, TICK);
    assert_eq!((o.kind, o.exit_ms, o.rtm), (ExitKind::Return, at(3_010), 5));
    assert_eq!(
        o.legs.last().map(|l| (l.px, l.maker)),
        Some((px(99.72), false))
    );
    // the same tape without `rm`: the same exit (byte for byte the legs)
    let base = run_rm(&ticks, &ex_rm_off(4), 0);
    assert_eq!((base.kind, base.exit_ms), (o.kind, o.exit_ms));
    assert_eq!(base.legs.len(), o.legs.len());
    assert_eq!(
        base.legs.last().map(|l| (l.ms, l.px, l.u, l.maker)),
        o.legs.last().map(|l| (l.ms, l.px, l.u, l.maker))
    );
}

#[test]
fn rm_rx_parse_validate_fingerprint_and_the_minute_engine() {
    let (_, p0) = parse_variant("x ew=5 rf=200").expect("parse");
    assert_eq!((p0.exit.rm, p0.exit.rx_pm), (0, 0));
    let d0 = exit_text(&p0.exit);
    assert!(
        !d0.contains("rm:") && !d0.contains("rx_pm"),
        "off — no field"
    );
    let (_, z) = parse_variant("x ew=5 rf=200 rm=0 rx=0").expect("parse");
    assert_eq!(
        exit_text(&z.exit),
        d0,
        "explicit zeros — the same fingerprint"
    );
    assert_eq!(fingerprint(&z), fingerprint(&p0));
    let (_, p) = parse_variant("x ew=5 rf=200 rm=2 rx=0.1").expect("parse");
    assert_eq!((p.exit.rm, p.exit.rx_pm), (2, 100));
    let d = exit_text(&p.exit);
    assert!(d.contains("rm: 2") && d.contains("rx_pm: 100"), "{d}");
    for bad in [
        "x ew=5 rf=200 rm=6 rx=0.1", // beyond the range
        "x ew=5 rf=200 rm=1",        // no give-up distance
        "x ew=5 rf=200 rx=0.1",      // rx without rm
        "x ew=5 rm=1 rx=0.1",        // no return depth
        "x ew=5 rf=200 rm=1 rx=0.1 mk=1",
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
    assert!(
        crate::breakout::cli::reject_tick_only(&p, "x").is_err(),
        "the minute engine rejects it"
    );
    let (_, plain) = parse_variant("x").expect("parse");
    assert!(crate::breakout::cli::reject_tick_only(&plain, "x").is_ok());
}
