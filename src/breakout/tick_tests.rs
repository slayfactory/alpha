//! Tests of step B of П-42 (§13.2): signal from trades without look-ahead, entry before the breakout, entry on the side's aggressive trade,
//! takes only strictly through the price, stop at the trade price, funding and daily revaluation from trades.

use super::data::{Cols, Fund, Sym, MIN_MS, SCALE, START_DAY};
use super::levels::{build_levels, Level};
use super::params::Params;
use super::tests::{flat, level_world, lv_params, mirror, px, run_scan, set, sym, BORN};
use super::tick::{
    candidates, candidates_group, entry_decision, exit_natr, first_signal, fresh_ok, minute_range,
    parse_px, parse_trades, run_tick, settle_tick, signals_for_coin, sim_fill, sim_stream, tp_lots,
    tp_mult_m, xb_decision, CandOpts, EntryDec, EntryRej, FillOpts, LoadStat, RunOpts, TLeg, TSig,
    Tick, TickCtr, TickOut, TradeSrc, DAY_MS,
};
use super::trade::{ExitKind, NOTIONAL_U};
use super::Side;
use crate::breakout::fingerprint::{exit_text, fingerprint, sig_text};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

fn tk(m: usize, ms: u32, price: f64, bm: bool) -> Tick {
    Tick::new(px(price), (m % 1440) as u32 * 60_000 + ms, bm)
}

const E_E8: i64 = 300_000; // 0,3 %

#[test]
fn csv_parse_header_fields_and_out_of_day() {
    let day = START_DAY;
    let base = super::data::T0_MS + day as i64 * DAY_MS;
    let csv = format!(
        "agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n\
         1,78549.6,0.025,10,11,{},false\n\
         2,78549.5,0.016,12,16,{},true\n\
         3,78549.0,0.003,17,17,{},true\n\
         4,1.0,1,18,18,{},false\n",
        base + 5,
        base + 3, // time going backwards — the file will be sorted
        base + 20,
        base + DAY_MS + 1, // outside the day — discarded
    );
    let mut st = LoadStat::default();
    let v = parse_trades(Cursor::new(csv.as_bytes()), day, &mut st).expect("разбор");
    assert_eq!(v.len(), 3);
    assert_eq!(st.out_of_day, 1);
    assert_eq!(
        st.unsorted_files, 1,
        "убывание времени замечено и сделки отсортированы"
    );
    assert_eq!(
        v.iter().map(|t| t.off()).collect::<Vec<_>>(),
        vec![3, 5, 20]
    );
    assert_eq!({ v[0].px }, px(78549.5));
    assert!(v[0].bm() && !v[1].bm());
}

#[test]
fn csv_parse_spot_ms_and_us_days() {
    // TK-907: Binance spot aggTrades — no header, 8 columns, `True`/`False`; time in ms before 2025-01-01, in µs from it.
    let day = START_DAY;
    let base = super::data::T0_MS + day as i64 * DAY_MS;
    let ms = format!(
        "54129046,0.04956000,9000.00000000,74706745,74706746,{},False,True\n\
         54129047,0.04957000,3098.60000000,74706747,74706747,{},True,True\n",
        base + 7_047,
        base + 7_048,
    );
    let us = format!(
        "54137794,0.04956000,9000.00000000,74720617,74720617,{},False,True\n\
         54137795,0.04957000,3098.60000000,74720618,74720618,{},True,True\n\
         54137796,0.04957000,1.00000000,74720619,74720619,{},True,True\n",
        (base + 7_047) * 1000 + 999, // µs inside ms 7047 → floor
        (base + 7_048) * 1000,
        (base + DAY_MS) * 1000, // next day in µs — discarded
    );
    let mut sm = LoadStat::default();
    let vm = parse_trades(Cursor::new(ms.as_bytes()), day, &mut sm).expect("разбор");
    let mut su = LoadStat::default();
    let vu = parse_trades(Cursor::new(us.as_bytes()), day, &mut su).expect("разбор");
    assert_eq!((sm.rows, sm.bad_rows, sm.out_of_day), (2, 0, 0));
    assert_eq!((su.rows, su.bad_rows, su.out_of_day), (2, 0, 1));
    let key = |v: &[Tick]| {
        v.iter()
            .map(|t| (t.off(), { t.px }, t.bm()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        key(&vm),
        vec![(7_047, 4_956_000, false), (7_048, 4_957_000, true)]
    );
    assert_eq!(key(&vu), key(&vm), "µs day = the same trades as the ms day");
    // futures rows (13-digit ms, lowercase) are unchanged
    let fut = format!("1,1.0,1,1,1,{},true\n", base + 1);
    let mut sf = LoadStat::default();
    let vf = parse_trades(Cursor::new(fut.as_bytes()), day, &mut sf).expect("разбор");
    assert_eq!(key(&vf), vec![(1, 100_000_000, true)]);
}

#[test]
fn csv_parse_java_exponent_prices() {
    // Binance writes prices < 0.001 as `9.16E-4`: such rows used to be discarded as «bad»
    assert_eq!(parse_px(b"9.16E-4"), Some(91_600));
    assert_eq!(parse_px(b"5.996E-5"), Some(5_996));
    assert_eq!(parse_px(b"1.3E-4"), Some(13_000));
    assert_eq!(parse_px(b"1E-5"), Some(1_000));
    assert_eq!(parse_px(b"7.0E-5"), Some(7_000));
    assert_eq!(parse_px(b"1.2345E+2"), Some(12_345_000_000));
    assert_eq!(parse_px(b"78549.6"), Some(px(78549.6)));
    assert_eq!(parse_px(b"0.00091600"), Some(91_600));
    assert_eq!(parse_px(b"9.16E"), None);
    assert_eq!(parse_px(b"abc"), None);
    let day = START_DAY;
    let base = super::data::T0_MS + day as i64 * DAY_MS;
    let csv = format!(
        "1,9.16E-4,5,1,1,{},false\n2,0.000917,5,2,2,{},true\n3,xx,5,3,3,{},true\n",
        base + 1,
        base + 2,
        base + 3
    );
    let mut st = LoadStat::default();
    let v = parse_trades(Cursor::new(csv.as_bytes()), day, &mut st).expect("разбор");
    assert_eq!(
        v.iter().map(|t| t.px).collect::<Vec<_>>(),
        vec![91_600, 91_700]
    );
    assert_eq!(st.bad_rows, 1);
}

#[test]
fn signal_on_approach_before_the_break_in_the_crossing_minute() {
    // 1m version: the minute bar crossed the level → no trade; by trades the signal stands at the approach, before the crossing
    let p = lv_params();
    let t1 = BORN + 100;
    let mut c = level_world();
    set(&mut c, t1, 99.0, 100.10, 98.9, 100.00);
    let (sigs, _) = run_scan(c.clone(), &p);
    assert!(
        sigs.iter().all(|s| s.t as usize != t1),
        "1м: минутка с пересечением сигнала не даёт"
    );
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    let c1 = cs
        .iter()
        .find(|c| c.t as usize == t1)
        .expect("кандидат в минуте пересечения");
    let ticks = vec![
        tk(t1, 0, 99.0, false),
        tk(t1, 10_000, 99.5, false), // further than 0.3 %
        tk(t1, 20_000, 99.8, false), // 0.22 % below the level, above the minute's open → signal
        tk(t1, 30_000, 100.10, false),
        tk(t1, 40_000, 99.9, true),
    ];
    let (from, to) = minute_range(&ticks, t1);
    assert_eq!((from, to), (0, 5));
    let r = first_signal(&ticks, from, to, 1, c1.lp, E_E8, true).expect("сигнал");
    assert_eq!(r.0, 2);
}

#[test]
fn no_signal_after_level_reached_in_same_minute() {
    let lp = px(100.025);
    let ticks = vec![
        tk(10, 0, 99.0, false),
        tk(10, 5_000, 100.025, false), // reached the level (touch = reached)
        tk(10, 9_000, 99.9, false),
    ];
    assert!(first_signal(&ticks, 0, 3, 1, lp, E_E8, true).is_none());
}

#[test]
fn colour_uses_forming_minute_and_signal_ignores_later_trades() {
    let lp = px(100.025);
    let mut ticks = vec![
        tk(10, 0, 99.9, false), // first trade of the minute: the open, cannot be a signal
        tk(10, 1_000, 99.85, true), // below the open — red
        tk(10, 2_000, 99.95, false), // above the open — green, in the zone → signal
    ];
    let a = first_signal(&ticks, 0, 3, 1, lp, E_E8, true).expect("сигнал");
    assert_eq!(a.0, 2);
    // without color the signal stands on the trade that approached the zone (99.9 is the first in the zone, but it is the first: the open, not a signal by color; without color — a signal)
    assert_eq!(
        first_signal(&ticks, 0, 3, 1, lp, E_E8, false).map(|x| x.0),
        Some(0)
    );
    // no look-ahead: trades after the signal do not change the signal
    ticks.push(tk(10, 3_000, 150.0, false));
    ticks.push(tk(10, 4_000, 1.0, true));
    assert_eq!(
        first_signal(&ticks, 0, 5, 1, lp, E_E8, true).map(|x| x.0),
        Some(2)
    );
    assert_eq!(
        first_signal(&ticks, 0, 3, 1, lp, E_E8, true).map(|x| x.0),
        Some(2)
    );
}

#[test]
fn short_side_mirrors_signal() {
    // short: floor level 100, the price approaches from above; in the long frame the prices have the opposite sign
    let lp = -px(100.0);
    let ticks = vec![
        tk(10, 0, 101.0, true),
        tk(10, 1_000, 100.20, true), // 0.2 % above the floor, below the minute's open (red for a short = green in the frame) → signal
        tk(10, 2_000, 99.9, true),
    ];
    let r = first_signal(&ticks, 0, 3, -1, lp, E_E8, true).expect("сигнал шорта");
    assert_eq!(r.0, 1);
}

#[test]
fn candidates_use_closed_minutes_for_pool() {
    // the turnover of minute t1 does not enter the hour turnover at the signal of minute t1 (only closed minutes ≤ t1−1); with t1+1 it does
    let mut p = lv_params();
    p.sig.t1h_u = 1;
    let t1 = BORN + 100;
    let mut c = level_world();
    c.qv[t1] = 1_000_000_000_000;
    set(&mut c, t1, 99.85, 99.95, 99.84, 99.90);
    set(&mut c, t1 + 1, 99.85, 99.95, 99.84, 99.90);
    let (sigs, _) = run_scan(c.clone(), &p);
    assert_eq!(
        sigs.iter().map(|s| s.t as usize).collect::<Vec<_>>(),
        vec![t1, t1 + 1],
        "1м: пул по закрытию t"
    );
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    assert_eq!(
        cs.iter().map(|c| c.t as usize).collect::<Vec<_>>(),
        vec![t1 + 1]
    );
}

#[test]
fn false_breakout_ban_applies_from_next_minute() {
    let p = lv_params();
    let mut c = level_world();
    set(&mut c, BORN + 50, 100.00, 100.20, 99.80, 99.85); // crossing and return deeper than f: ban from the close of the minute
    set(&mut c, BORN + 51, 99.85, 99.95, 99.84, 99.90);
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    assert_eq!(
        cs.iter().map(|c| c.t as usize).collect::<Vec<_>>(),
        vec![BORN + 50]
    );
}

fn ex_test() -> super::params::ExitCfg {
    let mut e = Params::base().exit;
    e.slip_bps = 0;
    e.n_tp = 2;
    e.t_low_m = 1000;
    e.t_high_m = 2000;
    e.q_pct = 50;
    e.be = true;
    e.a_m = 1_000_000; // trail is not armed
                       // TK-800: tests before TK-800 — the previous execution (exit on any trade, touch only after the fill, without the top of the zone); the new one — `tk800_tests`
    e.x_side = false;
    e.rt_p = false;
    e.ez = 0;
    e
}

const NATR: i64 = 500_000; // 0.5 %: 1 NATR = 0.5 at entry 100

fn stream(ticks: Vec<(i64, f64, bool)>) -> impl FnMut() -> Option<(i64, i64, bool)> {
    let mut it = ticks.into_iter();
    move || it.next().map(|(ms, p, bm)| (ms, px(p), bm))
}

#[test]
fn entry_is_next_aggressor_trade_of_side_with_slippage_and_latency() {
    let mut ex = ex_test();
    ex.slip_bps = 1;
    let ticks = vec![
        (900, 100.0, false),  // before the signal
        (1000, 99.0, true),   // seller-taker: does not suit a long
        (1200, 100.0, false), // buyer-taker → entry
        (1300, 100.0, false),
    ];
    let out = sim_stream(&mut stream(ticks.clone()), 1000, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(out.entry_ms, 1200);
    assert_eq!(out.entry_px, 10_001_000_000, "100,0 + 1 bp");
    // latency: trades earlier than 1500 ms are not taken
    ex.lat_ms = 500;
    let ticks2 = vec![
        (1200, 100.0, false),
        (1600, 101.0, false),
        (1700, 101.0, false),
    ];
    let out = sim_stream(&mut stream(ticks2), 1000, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(out.entry_ms, 1600);
    // short: seller-taker, entry price lower by 1 bp; a trade at the moment of the signal suits (≥)
    ex.lat_ms = 0;
    let out = sim_stream(&mut stream(ticks), 1000, Side::Short, NATR, &ex).expect("исход");
    assert_eq!(out.entry_ms, 1000);
    assert_eq!(out.entry_px, 9_899_010_000, "99,0 − 1 bp");
    // no suitable trade — no outcome
    assert!(sim_stream(
        &mut stream(vec![(1100, 100.0, true)]),
        1000,
        Side::Long,
        NATR,
        &ex
    )
    .is_none());
}

#[test]
fn take_fills_only_when_trade_goes_strictly_through() {
    let ex = ex_test();
    let touch = vec![(10, 100.0, false), (20, 100.5, false), (30, 100.2, true)];
    let out = sim_stream(&mut stream(touch), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(
        out.takes, 0,
        "сделка по цене тейка (100,5) не исполняет его"
    );
    let through = vec![
        (10, 100.0, false),
        (20, 100.5 + 1e-8, false),
        (30, 100.2, true),
    ];
    let out = sim_stream(&mut stream(through), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(out.takes, 1);
    assert_eq!(
        out.legs[0].px,
        px(100.5),
        "тейк исполнен по своей цене, мейкер"
    );
    assert!(out.legs[0].maker);
    assert_eq!(out.legs[0].ms, 20);
}

#[test]
fn stop_fills_at_trade_price_that_broke_it() {
    let ex = ex_test();
    // touch of the stop level (95.0) — triggers, trade price = 95
    let t = vec![
        (10, 100.0, false),
        (20, 96.0, true),
        (30, 95.0, true),
        (40, 90.0, true),
    ];
    let out = sim_stream(&mut stream(t), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 30));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(95.0)));
    // gap: the next trade 94.0 → fill at 94.0, not at the stop
    let g = vec![(10, 100.0, false), (20, 94.0, true)];
    let out = sim_stream(&mut stream(g), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(94.0)));
    // taker: slippage worse by 1 bp
    let mut ex1 = ex_test();
    ex1.slip_bps = 1;
    let g = vec![(10, 100.0, false), (20, 94.0, true)];
    let out = sim_stream(&mut stream(g), 0, Side::Long, NATR, &ex1).expect("исход");
    assert_eq!(
        out.legs.last().map(|l| l.px),
        Some(px(94.0) - px(94.0) / 10_000)
    );
}

#[test]
fn exit_latency_fills_stop_on_first_trade_after_delay_and_takes_stay_limits() {
    // §13.6: exit latency — stop/trail/BE fill on the first trade not earlier than the trigger + latency; takes are limit orders
    let mut ex = ex_test();
    let ticks = vec![
        (10, 100.0, false),  // entry
        (100, 94.0, true),   // stop 5 % triggered
        (120, 101.5, false), // during the latency the price passed both takes (100.5 and 101.0)
        (160, 93.0, true),   // first trade ≥ 100 + 50 → exit fill at its price
        (200, 90.0, true),
    ];
    let out = sim_stream(&mut stream(ticks.clone()), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::HardStop, 100, 0)
    );
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(94.0)));
    ex.lat_exit_ms = 50;
    let out = sim_stream(&mut stream(ticks), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::HardStop, 160, 2)
    );
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(93.0)));
    assert!(out.legs[0].maker && out.legs[1].maker && !out.legs[2].maker);
}

#[test]
fn breakeven_after_first_take_then_exit_on_next_trade_at_entry() {
    let ex = ex_test();
    let t = vec![
        (10, 100.0, false),
        (20, 100.6, false), // take 1 (100.5) filled → the stop moves to the entry price
        (30, 100.0, true),  // trade at the entry price → breakeven
        (40, 90.0, true),
    ];
    let out = sim_stream(&mut stream(t), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::BreakEven, 30, 1)
    );
}

#[test]
fn trail_arms_on_trade_prices_and_exits_on_trade() {
    let mut ex = ex_test();
    ex.a_m = 1000; // arming at +1 NATR (0.5)
    ex.r_m = 1000; // pullback of 1 NATR
    ex.be = false;
    ex.n_tp = 2;
    ex.t_low_m = 4000;
    ex.t_high_m = 5000; // takes far away
    let t = vec![
        (10, 100.0, false),
        (20, 100.6, false), // maximum 100.6 ≥ entry + 0.5 → trail armed: 100.6 − 0.5 = 100.1
        (30, 100.3, true),  // above the trail
        (40, 100.1, true),  // ≤ 100.1 → exit on the trail at the trade price
    ];
    let out = sim_stream(&mut stream(t), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 40));
}

fn out_manual(entry_ms: i64, exit_ms: i64, exit_px: f64, marks: Vec<(usize, i64)>) -> TickOut {
    TickOut {
        entry_ms,
        entry_px: px(100.0),
        legs: vec![TLeg {
            ms: exit_ms,
            px: px(exit_px),
            u: NOTIONAL_U,
            maker: false,
        }],
        exit_ms,
        kind: ExitKind::Forced,
        takes: 0,
        marks,
        floor: [false; 2],
        ord: Vec::new(),
        tl: None,
        rtm: 0,
        xbe: 0,
    }
}

fn fee_taker(n: f64) -> f64 {
    n * 3.5 * 0.9 / 1e4
}

#[test]
fn funding_strictly_between_entry_and_exit_and_daily_mtm_sums() {
    let day_end = (START_DAY as i64 + 1) * DAY_MS;
    let fund = |ms: i64| Fund {
        min: (ms / MIN_MS) as u32,
        rate_e8: 10_000,
        mark: px(100.0),
    };
    let s = Sym::from_cols(
        "T",
        flat(START_DAY * 1440 + 4000, 100.0),
        vec![fund(day_end)],
    );
    let tr = out_manual(
        day_end - 3_600_000,
        day_end + 3_600_000,
        102.0,
        vec![(START_DAY, px(101.0))],
    );
    let st = settle_tick(&s, Side::Long, &tr, NOTIONAL_U, true);
    assert!(
        (st.funding - (-0.05)).abs() < 1e-9,
        "лонг платит 0,05: {}",
        st.funding
    );
    let total = 10.0 - fee_taker(500.0) - fee_taker(500.0 * 1.02) - 0.05;
    assert_eq!(st.daily.len(), 2);
    assert_eq!((st.daily[0].0, st.daily[1].0), (0, 1));
    assert!(
        (st.daily[0].1 - (5.0 - fee_taker(500.0))).abs() < 1e-6,
        "день 0: переоценка по последней сделке дня"
    );
    assert!(
        (st.daily[0].1 + st.daily[1].1 - total).abs() < 1e-9,
        "сумма по суткам = итог сделки"
    );
    // payment at the moment of entry or exit — not «strictly through»
    let at_entry = settle_tick(
        &s,
        Side::Long,
        &out_manual(day_end, day_end + 3_600_000, 100.0, vec![]),
        NOTIONAL_U,
        true,
    );
    assert!(at_entry.funding.abs() < 1e-12);
    let at_exit = settle_tick(
        &s,
        Side::Long,
        &out_manual(day_end - 3_600_000, day_end, 100.0, vec![]),
        NOTIONAL_U,
        true,
    );
    assert!(at_exit.funding.abs() < 1e-12);
    // the short receives
    let sh = settle_tick(&s, Side::Short, &tr, NOTIONAL_U, true);
    assert!((sh.funding - 0.05).abs() < 1e-9);
}

/// TK-865 follow-up: every leg closed before the payment (taker legs too, not only maker ones) reduces the notional that pays funding
/// and the notional that is marked at the day boundary.
#[test]
fn funding_and_daily_unrealized_count_the_taker_leg_closed_before_them() {
    let day_end = (START_DAY as i64 + 1) * DAY_MS;
    let s = Sym::from_cols(
        "T",
        flat(START_DAY * 1440 + 4000, 100.0),
        vec![Fund {
            min: (day_end / MIN_MS) as u32,
            rate_e8: 10_000,
            mark: px(100.0),
        }],
    );
    let half = NOTIONAL_U / 2;
    let tr = TickOut {
        entry_ms: day_end - 3 * 3_600_000,
        entry_px: px(100.0),
        legs: vec![
            TLeg {
                ms: day_end - 2 * 3_600_000,
                px: px(102.0),
                u: half,
                maker: false, // taker leg closed before the payment and before the day boundary
            },
            TLeg {
                ms: day_end + 3_600_000,
                px: px(104.0),
                u: half,
                maker: false,
            },
        ],
        exit_ms: day_end + 3_600_000,
        kind: ExitKind::Forced,
        takes: 0,
        marks: vec![(START_DAY, px(101.0))],
        floor: [false; 2],
        ord: Vec::new(),
        tl: None,
        rtm: 0,
        xbe: 0,
    };
    let st = settle_tick(&s, Side::Long, &tr, NOTIONAL_U, true);
    assert!(
        (st.funding - (-0.025)).abs() < 1e-9,
        "funding is paid on the remaining 250 only (0.05 on the full 500): {}",
        st.funding
    );
    // day 0: realized = −entry fee + leg 1 (+5.00 − taker fee on 255); unrealized = remaining 250 × (101 − 100) / 100 = +2.5 (5.0 if the full 500 were marked)
    let day0 = -fee_taker(500.0) + 5.0 - fee_taker(250.0 * 1.02) + 2.5;
    assert!(
        (st.daily[0].1 - day0).abs() < 1e-9,
        "day 0: {} against {day0}",
        st.daily[0].1
    );
    let total =
        5.0 + 10.0 - fee_taker(500.0) - fee_taker(250.0 * 1.02) - fee_taker(250.0 * 1.04) - 0.025;
    assert!(
        (st.daily[0].1 + st.daily[1].1 - total).abs() < 1e-9,
        "the days sum to the trade total"
    );
}

struct MemSrc(HashMap<(String, usize), Arc<Vec<Tick>>>);

impl TradeSrc for MemSrc {
    fn day(&self, sym: &str, day: usize) -> Option<Arc<Vec<Tick>>> {
        self.0.get(&(sym.to_string(), day)).cloned()
    }
}

#[test]
fn end_to_end_trade_entered_before_the_break_inside_the_crossing_minute() {
    let p = lv_params();
    let t1 = BORN + 100;
    let mut c = level_world();
    for m in t1 - 5..t1 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5); // volatility before the signal: exit NATR > 0
    }
    set(&mut c, t1, 99.0, 100.10, 98.9, 100.00);
    let (sigs, _) = run_scan(c.clone(), &p);
    assert!(
        sigs.iter().all(|s| s.t as usize != t1),
        "1м-версия в этой минутке не входит"
    );
    let s = Sym::from_cols("TEST", c, Vec::new());
    let ticks = vec![
        tk(t1, 0, 99.0, false),
        tk(t1, 10_000, 99.5, false),
        tk(t1, 20_000, 99.8, false),   // signal
        tk(t1, 30_000, 100.10, false), // next buyer-taker trade → entry, already above the level
        tk(t1, 40_000, 99.9, true),
        tk(t1 + 1, 0, 90.0, true), // below the stop 5 % → exit
    ];
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let jobs = vec![(p.sig.clone(), Side::Long)];
    let mut outs = vec![Vec::new()];
    let mut ctrs = vec![TickCtr::default()];
    signals_for_coin(&s, 0, &jobs, &src, &mut outs, &mut ctrs);
    assert_eq!(outs[0].len(), 1);
    assert_eq!(outs[0][0].t as usize, t1);
    let syms = [s];
    let r = run_tick(
        &syms,
        &outs[0],
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!(r.trades.len(), 1, "отказы: {:?}", r.rej);
    let tr = &r.trades[0];
    assert_eq!(tr.entry_ms % DAY_MS, (t1 as i64 % 1440) * MIN_MS + 30_000);
    assert_eq!(tr.kind, ExitKind::HardStop);
    assert!(tr.net < 0.0);
}

#[test]
fn reentry_modes_consume_level_per_protocol() {
    // §13.5: without `reentry` any exit consumes the level; with `reentry` — only the hard stop
    let mut p = lv_params();
    let t1 = BORN + 100;
    let (t2, t3) = (t1 + 60, t1 + 120);
    let mut c = level_world();
    for t in [t1, t2, t3] {
        for m in t - 5..t {
            set(&mut c, m, 99.5, 99.6, 99.4, 99.5); // exit NATR > 0
        }
    }
    let s = Sym::from_cols("TEST", c, Vec::new());
    let mut ticks = Vec::new();
    let mut sigs = Vec::new();
    for (t, good) in [(t1, true), (t2, false), (t3, false)] {
        sigs.push(TSig {
            ms: (t as i64 / 1440) * DAY_MS + (t as i64 % 1440) * MIN_MS + 10_000,
            sym: 0,
            level: 0,
            dist: 0,
            t: t as u32,
            day: (t / 1440) as u16,
            idx: ticks.len() as u32 + 1,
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
        });
        ticks.push(tk(t, 0, 99.6, false));
        ticks.push(tk(t, 10_000, 99.8, false)); // signal
        ticks.push(tk(t, 20_000, 100.0, false)); // entry
        if good {
            ticks.push(tk(t, 30_000, 105.0, false)); // takes, trail armed
            ticks.push(tk(t, 40_000, 104.0, true)); // exit on the trail
        } else {
            ticks.push(tk(t, 30_000, 90.0, true)); // hard stop 5 %
        }
    }
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let syms = [s];
    let kinds = |r: &super::tick::TickResult| r.trades.iter().map(|t| t.kind).collect::<Vec<_>>();
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!(kinds(&r), vec![ExitKind::Trail], "отказы: {:?}", r.rej);
    assert_eq!(
        r.rej[0], 2,
        "второй и третий сигналы — уровень израсходован"
    );
    p.port.reentry = 1;
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!(
        kinds(&r),
        vec![ExitKind::Trail, ExitKind::HardStop],
        "отказы: {:?}",
        r.rej
    );
    assert_eq!(r.rej[0], 1, "после жёсткого стопа уровень расходуется");
    p.port.reentry = 2;
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!(
        kinds(&r),
        vec![ExitKind::Trail, ExitKind::HardStop, ExitKind::HardStop],
        "отказы: {:?}",
        r.rej
    );
    assert_eq!(r.rej[0], 0, "reentry=2: выходы уровень не расходуют");
    p.port.reentry = 3;
    assert!(p.validate().is_err());
}

/// TK-773: `zn` — one re-entry after the hard stop; `zs` — stop at the level instead of `s`.
#[test]
fn zn_allows_one_reentry_after_stop_and_zs_tightens_the_stop() {
    let mut p = lv_params();
    let t1 = BORN + 100;
    let ts = [t1, t1 + 60, t1 + 120];
    let mut c = level_world();
    for t in ts {
        for m in t - 5..t {
            set(&mut c, m, 99.5, 99.6, 99.4, 99.5);
        }
    }
    let s = Sym::from_cols("TEST", c, Vec::new());
    let mut ticks = Vec::new();
    let mut sigs = Vec::new();
    for t in ts {
        sigs.push(TSig {
            ms: (t as i64 / 1440) * DAY_MS + (t as i64 % 1440) * MIN_MS + 10_000,
            sym: 0,
            level: 0,
            dist: 0,
            t: t as u32,
            day: (t / 1440) as u16,
            idx: ticks.len() as u32 + 1,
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
        });
        ticks.push(tk(t, 0, 99.6, false));
        ticks.push(tk(t, 10_000, 99.8, false));
        ticks.push(tk(t, 20_000, 100.0, false));
        ticks.push(tk(t, 25_000, 99.0, true));
        ticks.push(tk(t, 30_000, 90.0, true));
    }
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let syms = [s];
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!((r.trades.len(), r.rej[0]), (1, 2), "zn=0: одна сделка");
    let base = r.trades[0].net;
    p.port.zn = 1;
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    let att: Vec<u8> = r.trades.iter().map(|t| t.att).collect();
    assert_eq!((att, r.rej[0]), (vec![1, 2], 1), "zn=1: один перезаход");
    p.port.zn = 2;
    assert!(p.validate().is_err());
    p.port.zn = 1;
    p.port.reentry = 1;
    assert!(p.validate().is_err());
    p.port.reentry = 0;
    p.exit.zs_pm = 500;
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert_eq!(r.trades[0].kind, ExitKind::HardStop);
    assert!(r.trades[0].net > base, "zs=0.5: стоп ближе s=5 %");
}

fn cand_minutes(c: Cols, p: &Params, side: Side) -> Vec<usize> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, side);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, side, &mut cs);
    cs.iter().map(|c| c.t as usize).collect()
}

#[test]
fn pk_minute_pierce_kills_level_from_next_minute() {
    // minute BORN+50: high 100.30 (> limit 100.225), close 100.10 above the false-breakout ban boundary (99.925);
    // BORN+51 — a candidate if the level is alive. The pierce minute remains a candidate (a signal before the pierce is possible), the next one does not.
    let mut c = level_world();
    set(&mut c, BORN + 50, 99.85, 100.30, 99.84, 100.10);
    set(&mut c, BORN + 51, 99.85, 99.95, 99.84, 99.90);
    let off = lv_params();
    let mut on = lv_params();
    on.sig.lv.pk = true;
    assert_eq!(
        cand_minutes(c.clone(), &off, Side::Long),
        vec![BORN + 50, BORN + 51],
        "без pk прокол без возврата глубже f уровня не убивает"
    );
    assert_eq!(
        cand_minutes(c.clone(), &on, Side::Long),
        vec![BORN + 50],
        "pk: прокол 0,27 % > τ убивает со следующей минуты"
    );
    // short — mirrored
    let m = mirror(&c, 200.0);
    assert_eq!(
        cand_minutes(m.clone(), &off, Side::Short),
        vec![BORN + 50, BORN + 51]
    );
    assert_eq!(cand_minutes(m, &on, Side::Short), vec![BORN + 50]);
    // pierce within τ (100.20 < 100.225) — the level is alive with pk too
    let mut c = level_world();
    set(&mut c, BORN + 50, 99.85, 100.20, 99.84, 100.10);
    set(&mut c, BORN + 51, 99.85, 99.95, 99.84, 99.90);
    assert_eq!(cand_minutes(c, &on, Side::Long), vec![BORN + 50, BORN + 51]);
}

#[test]
fn pk_death_is_permanent() {
    // after the pierce the level does not come back to life, even if the price returned and stays in the entry zone for many minutes in a row
    let mut c = level_world();
    set(&mut c, BORN + 50, 99.85, 100.30, 99.84, 100.10);
    for m in BORN + 51..BORN + 70 {
        set(&mut c, m, 99.85, 99.95, 99.84, 99.95);
    }
    let mut on = lv_params();
    on.sig.lv.pk = true;
    on.sig.ban = false;
    assert_eq!(cand_minutes(c, &on, Side::Long), vec![BORN + 50]);
}

// ───────────── §13.13: `ap` (approach from the correct side) and `pb` (a pierce kills the level on a trade) ─────────────

/// Signals of coin TEST of side `side` from trades `days` = [(day, trades)]; without `ap`/`pb` — as before.
fn ap_signals(
    c: Cols,
    p: &Params,
    side: Side,
    days: Vec<(usize, Vec<Tick>)>,
) -> (Vec<TSig>, TickCtr) {
    let s = sym(c);
    let mut m = HashMap::new();
    for (d, v) in days {
        m.insert(("TEST".to_string(), d), Arc::new(v));
    }
    let src = MemSrc(m);
    let jobs = vec![(p.sig.clone(), side)];
    let mut outs = vec![Vec::new()];
    let mut ctrs = vec![TickCtr::default()];
    signals_for_coin(&s, 0, &jobs, &src, &mut outs, &mut ctrs);
    (outs.remove(0), ctrs.remove(0))
}

fn sig_minutes(v: &[TSig]) -> Vec<usize> {
    v.iter().map(|s| s.t as usize).collect()
}

/// World on two minutes: `t1` — the price is at the level 100.025 (high 100.30 → reached the level), `t2 = t1 + 1` — the entry zone
/// (99.7249 … 100.025). `flip` mirrors the world for a short (price → 200 − price); the second part is the trade constructor of the world.
fn ap_world(t1: usize, flip: bool) -> (Cols, impl Fn(usize, u32, f64, bool) -> Tick) {
    let mut c = level_world();
    set(&mut c, t1, 99.0, 100.30, 98.9, 99.90); // minute close below the level: the hour bar does not close beyond it
    set(&mut c, t1 + 1, 99.90, 99.95, 99.85, 99.95);
    let f = move |m: usize, ms: u32, price: f64, bm: bool| -> Tick {
        tk(m, ms, if flip { 200.0 - price } else { price }, bm)
    };
    (if flip { mirror(&c, 200.0) } else { c }, f)
}

fn ap_params(ap: u8) -> Params {
    let mut p = lv_params();
    p.sig.ban = false; // a false breakout by minute closes does not interfere: only `ap` is checked
    p.sig.ap = ap;
    p
}

#[test]
fn ap_rejects_signal_when_price_came_into_the_zone_from_above() {
    for (flip, side) in [(false, Side::Long), (true, Side::Short)] {
        let t1 = BORN + 100;
        let t2 = t1 + 1;
        let day = t1 / 1440;
        assert_eq!(day, t2 / 1440);
        let (c, f) = ap_world(t1, flip);
        let above = vec![
            f(t1, 0, 99.0, false),
            f(t1, 10_000, 100.30, false), // reached the level
            f(t1, 20_000, 100.10, true),
            f(t2, 0, 99.90, true), // returned to the zone from above
            f(t2, 10_000, 99.85, true),
            f(t2, 20_000, 99.95, false), // signal (green, in the zone)
        ];
        let (s0, c0) = ap_signals(c.clone(), &ap_params(0), side, vec![(day, above.clone())]);
        assert_eq!(sig_minutes(&s0), vec![t2], "ap=0: сигнал есть, как прежде");
        assert!(!s0[0].ws);
        assert_eq!(c0.ap_wrong, 0);
        let (s1, c1) = ap_signals(c.clone(), &ap_params(1), side, vec![(day, above.clone())]);
        assert!(
            s1.is_empty(),
            "ap=1: цена пришла в зону сверху — сигнал отвергнут"
        );
        assert_eq!(c1.ap_wrong, 1);
        assert_eq!(c1.signals, [0, 0]);
        let (s2, c2) = ap_signals(c, &ap_params(2), side, vec![(day, above)]);
        assert_eq!(sig_minutes(&s2), vec![t2], "ap=2: не отвергает");
        assert!(s2[0].ws, "ap=2: метка «пришла сверху»");
        assert_eq!(c2.ap_wrong, 1);
    }
}

#[test]
fn ap_accepts_approach_from_below_and_recovery_below_the_zone() {
    for (flip, side) in [(false, Side::Long), (true, Side::Short)] {
        let t1 = BORN + 100;
        let t2 = t1 + 1;
        let day = t1 / 1440;
        let (c, f) = ap_world(t1, flip);
        let tail = |v: &mut Vec<Tick>| {
            v.push(f(t2, 0, 99.90, true));
            v.push(f(t2, 10_000, 99.85, true));
            v.push(f(t2, 20_000, 99.95, false));
        };
        // approach from below: the last trade outside the zone is below the zone
        let mut below = vec![f(t1, 0, 99.0, false), f(t1, 10_000, 99.3, false)];
        tail(&mut below);
        let (s, cn) = ap_signals(c.clone(), &ap_params(1), side, vec![(day, below)]);
        assert_eq!(sig_minutes(&s), vec![t2]);
        assert_eq!(cn.ap_wrong, 0);
        // from above → went below the zone → approached again from below: the last out-of-zone state decides — «below the zone»
        let mut again = vec![
            f(t1, 0, 99.0, false),
            f(t1, 10_000, 100.30, false),
            f(t1, 20_000, 99.2, true),
        ];
        tail(&mut again);
        let (s, cn) = ap_signals(c.clone(), &ap_params(1), side, vec![(day, again)]);
        assert_eq!(sig_minutes(&s), vec![t2]);
        assert_eq!(cn.ap_wrong, 0);
        // there is no deciding trade (all previous ones are in the zone, no previous day) → accepted
        let mut none = vec![f(t1, 0, 99.9, false), f(t1, 10_000, 99.95, false)];
        tail(&mut none);
        let (s, _) = ap_signals(c, &ap_params(1), side, vec![(day, none)]);
        assert_eq!(
            sig_minutes(&s),
            vec![t1, t2],
            "сигнал есть и в t1 (99,95 выше открытия минуты)"
        );
    }
}

#[test]
fn ap_looks_back_across_the_day_boundary() {
    for (flip, side) in [(false, Side::Long), (true, Side::Short)] {
        let t2 = 17 * 1440; // first minute of the day
        let t1 = t2 - 1; // last minute of the previous day
        assert!(t1 > BORN);
        let (c, f) = ap_world(t1, flip);
        let today = vec![
            f(t2, 0, 99.90, true),
            f(t2, 10_000, 99.85, true),
            f(t2, 20_000, 99.95, false),
        ];
        let prev_above = vec![
            f(t1, 0, 99.0, false),
            f(t1, 10_000, 100.30, false),
            f(t1, 50_000, 100.10, true),
        ];
        let days = |prev: Vec<Tick>| vec![(16, prev), (17, today.clone())];
        let (s, cn) = ap_signals(c.clone(), &ap_params(1), side, days(prev_above.clone()));
        assert!(s.is_empty(), "до полуночи цена дошла до уровня → сверху");
        assert_eq!(cn.ap_wrong, 1);
        let (s, _) = ap_signals(c.clone(), &ap_params(0), side, days(prev_above));
        assert_eq!(sig_minutes(&s), vec![t2]);
        let prev_below = vec![
            f(t1, 0, 100.30, false),
            f(t1, 10_000, 99.0, false),
            f(t1, 50_000, 99.1, true),
        ];
        let (s, _) = ap_signals(c.clone(), &ap_params(1), side, days(prev_below));
        assert_eq!(
            sig_minutes(&s),
            vec![t2],
            "до полуночи последним внезонным было «ниже зоны»"
        );
        // there is no previous day at all — no deciding trade → accepted
        let (s, _) = ap_signals(c, &ap_params(1), side, vec![(17, today)]);
        assert_eq!(sig_minutes(&s), vec![t2]);
    }
}

#[test]
fn pb_trade_at_or_beyond_level_kills_it_from_next_minute() {
    // minute BORN+50: high 0.005 % above the level (without `pb` the level is alive: pierce ≪ τ, the false-breakout ban is off);
    // the pierce minute remains a candidate (a signal before the pierce is possible), the next one does not; death is irreversible
    let mut c = level_world();
    set(&mut c, BORN + 50, 99.85, 100.030, 99.84, 99.95);
    for m in BORN + 51..BORN + 70 {
        set(&mut c, m, 99.85, 99.95, 99.84, 99.95);
    }
    let mut off = lv_params();
    off.sig.ban = false;
    let mut on = off.clone();
    on.sig.pb = true;
    let all: Vec<usize> = (BORN + 50..BORN + 70).collect();
    assert_eq!(cand_minutes(c.clone(), &off, Side::Long), all);
    assert_eq!(cand_minutes(c.clone(), &on, Side::Long), vec![BORN + 50]);
    // touch of exactly the level (100.025) — also «reached»
    let mut t = level_world();
    set(&mut t, BORN + 50, 99.85, 100.025, 99.84, 99.95);
    set(&mut t, BORN + 51, 99.85, 99.95, 99.84, 99.95);
    assert_eq!(
        cand_minutes(t.clone(), &off, Side::Long),
        vec![BORN + 50, BORN + 51]
    );
    assert_eq!(cand_minutes(t, &on, Side::Long), vec![BORN + 50]);
    // 0.001 below the level — alive
    let mut u = level_world();
    set(&mut u, BORN + 50, 99.85, 100.024, 99.84, 99.95);
    set(&mut u, BORN + 51, 99.85, 99.95, 99.84, 99.95);
    assert_eq!(cand_minutes(u, &on, Side::Long), vec![BORN + 50, BORN + 51]);
    // short — mirrored
    let m = mirror(&c, 200.0);
    assert_eq!(cand_minutes(m.clone(), &off, Side::Short), all);
    assert_eq!(cand_minutes(m, &on, Side::Short), vec![BORN + 50]);
}

#[test]
fn ap_and_pb_keys_parse_validate_and_default_off() {
    let base = Params::base();
    assert_eq!(base.sig.ap, 0);
    assert!(!base.sig.pb);
    let (_, p) = super::params::parse_variant("v ap=1 pb=1").expect("разбор");
    assert_eq!(p.sig.ap, 1);
    assert!(p.sig.pb);
    assert!(super::params::parse_variant("v ap=3").is_err());
    // the keys are part of SigCfg: signal jobs with different ap/pb differ
    let (_, q) = super::params::parse_variant("v").expect("разбор");
    assert_ne!(p.sig, q.sig);
}

// ───────────── §13.12: grid of takes — price skew γ, volume skew κ, NATR source ns ─────────────

#[test]
fn take_grid_defaults_keep_the_old_ladder_and_lots() {
    let ex = Params::base().exit;
    assert_eq!((ex.tp_gamma_m, ex.tp_kappa_m, ex.natr_src), (1000, 0, 0));
    assert!(!ex.take_grid_opts());
    for i in 0..8 {
        assert_eq!(tp_mult_m(&ex, i, 8), 1000 + 4000 * i / 7, "ступень {i}");
    }
    assert_eq!(tp_lots(&ex), vec![NOTIONAL_U * 50 / (100 * 8); 8]);
    assert_eq!(tp_lots(&ex).iter().sum::<i64>(), NOTIONAL_U / 2);
}

#[test]
fn take_grid_gamma_moves_inner_steps_not_the_ends() {
    let mut ex = Params::base().exit;
    ex.n_tp = 5;
    ex.tp_gamma_m = 2000;
    // (i/4)^2 · 4000 = 0, 250, 1000, 2250, 4000
    let sq: Vec<i64> = (0..5).map(|i| tp_mult_m(&ex, i, 5)).collect();
    assert_eq!(sq, vec![1000, 1250, 2000, 3250, 5000]);
    ex.n_tp = 8;
    for g in [500, 2000, 3000] {
        ex.tp_gamma_m = g;
        let v: Vec<i64> = (0..8).map(|i| tp_mult_m(&ex, i, 8)).collect();
        assert_eq!((v[0], v[7]), (1000, 5000), "концы не двигаются, γ={g}");
        assert!(v.windows(2).all(|w| w[0] < w[1]), "возрастание, γ={g}");
        for (i, x) in v.iter().enumerate().take(7).skip(1) {
            let lin = 1000 + 4000 * i as i64 / 7;
            if g < 1000 {
                assert!(*x > lin, "γ<1 — к дальнему краю: ступень {i}");
            } else {
                assert!(*x < lin, "γ>1 — к ближнему краю: ступень {i}");
            }
        }
    }
}

#[test]
fn take_grid_kappa_weights_sum_to_q_and_tilt_by_sign() {
    let mut ex = Params::base().exit;
    for k in [-750, 1000, 3000] {
        ex.tp_kappa_m = k;
        let l = tp_lots(&ex);
        assert_eq!(l.len(), 8);
        assert_eq!(l.iter().sum::<i64>(), NOTIONAL_U / 2, "сумма = q, κ={k}");
        let w = |i: usize| 1.0 + f64::from(k as i32) / 1000.0 * i as f64 / 7.0;
        for i in 1..8 {
            let r = l[i] as f64 / l[0] as f64;
            assert!((r - w(i) / w(0)).abs() < 1e-6, "вес ступени {i}, κ={k}");
        }
        if k < 0 {
            assert!(l[0] > l[7], "κ<0 — больше на ближних");
        } else {
            assert!(l[0] < l[7], "κ>0 — больше на дальних");
        }
    }
    // q = 25 %: the sum of the shares is q, not 50 %
    ex.q_pct = 25;
    ex.tp_kappa_m = 1000;
    assert_eq!(tp_lots(&ex).iter().sum::<i64>(), NOTIONAL_U / 4);
    // admissibility of values
    for bad in ["tpk=-1", "tpg=0", "tpg=-1", "ns=2"] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
    let (_, p) = super::params::parse_variant("x tpg=0.5 tpk=-0.75 ns=1").expect("разбор");
    assert_eq!(
        (p.exit.tp_gamma_m, p.exit.tp_kappa_m, p.exit.natr_src),
        (500, -750, 1)
    );
    assert!(p.exit.take_grid_opts());
}

#[test]
fn take_grid_gamma_and_kappa_drive_the_simulated_takes() {
    // γ: n = 3, 1 NATR = 0.5 → takes 100.5 / 100.75 / 101.0 at γ = 1 and 100.5 / 100.625 / 101.0 at γ = 2
    let mut ex = ex_test();
    ex.n_tp = 3;
    let t = vec![(10, 100.0, false), (20, 100.7, false), (30, 100.0, true)];
    let out = sim_stream(&mut stream(t.clone()), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(
        out.takes, 1,
        "γ=1: сделка 100,7 проходит только первый тейк"
    );
    ex.tp_gamma_m = 2000;
    let out = sim_stream(&mut stream(t), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(out.takes, 2, "γ=2: 100,5 и 100,625 пройдены");
    assert_eq!(out.legs[1].px, px(100.625));
    // κ = 1, n = 2: shares 1 : 2 of q = 50 % → 83 333 333 and 166 666 667 micro-USD; the remaining 50 % goes out by the exit
    let mut ex = ex_test();
    ex.tp_kappa_m = 1000;
    let t = vec![(10, 100.0, false), (20, 101.5, false), (30, 100.0, true)];
    let out = sim_stream(&mut stream(t), 0, Side::Long, NATR, &ex).expect("исход");
    assert_eq!(out.takes, 2);
    let u: Vec<i64> = out.legs.iter().map(|l| l.u).collect();
    assert_eq!(u, vec![83_333_333, 166_666_667, NOTIONAL_U / 2]);
    assert_eq!(u.iter().sum::<i64>(), NOTIONAL_U);
}

#[test]
fn exit_natr_is_the_closed_minute_before_the_signal_unless_ns() {
    let mut c = flat(3000, 100.0);
    let t = 2000;
    set(&mut c, t, 100.0, 101.0, 99.0, 100.0); // range 2 only in the signal minute
    let s = sym(c);
    let mut ex = Params::base().exit;
    assert_eq!(
        exit_natr(&s, &ex, t),
        0,
        "ns=0: 30 баров до сигнальной минуты — плоские"
    );
    ex.natr_src = 1;
    let v = s.natr_for(30).expect("кэш 30")[t];
    assert!(v > 0);
    assert_eq!(
        exit_natr(&s, &ex, t),
        i64::from(v),
        "ns=1: включая минуту t"
    );
}

#[test]
fn take_grid_opts_flag_marks_non_default_keys() {
    for line in ["x tpg=2", "x tpk=1", "x ns=1"] {
        let (_, p) = super::params::parse_variant(line).expect("разбор");
        assert!(p.exit.take_grid_opts(), "{line}");
    }
}

// ───────────── §13.14: «fresh level» — a touch within H or consolidation ─────────────

const FT: usize = 3000; // signal minute in the world `fresh_world`

/// Flat world (all prices 100.0), level 101.0 with the first pivot on bar 10 (minute 600), price version from minute 1000.
fn fresh_world() -> (Sym, Level, i64) {
    let c = flat(5000, 100.0);
    let lv = Level {
        born: 1000,
        end: u32::MAX,
        segs: vec![(1000, px(101.0))],
        first_bar: 10,
        mem: Vec::new(),
        src: 0,
        why: 0,
        fresh: Vec::new(),
        ext: Vec::new(),
    };
    (sym(c), lv, px(101.0))
}

fn fcfg(fh_min: usize, k: usize, share: usize, b_pm: i64) -> super::params::SigCfg {
    let mut c = Params::base().sig;
    c.fr_h_min = fh_min;
    c.fr_k = k;
    c.fr_share = share;
    c.fr_b_pm = b_pm;
    c
}

fn fresh_cols(f: impl Fn(&mut Cols)) -> Sym {
    let mut c = flat(5000, 100.0);
    f(&mut c);
    sym(c)
}

#[test]
fn fresh_off_always_allows() {
    let (s, lv, lp) = fresh_world();
    assert!(!fcfg(0, 120, 0, 500).fresh_on());
    assert!(fresh_ok(&s, &fcfg(0, 120, 0, 500), &lv, 1, lp, FT));
    assert!(fcfg(60, 120, 0, 500).fresh_on() && fcfg(0, 120, 50, 500).fresh_on());
}

#[test]
fn fresh_touch_age_boundary_and_band_edge() {
    let lp = px(101.0);
    let lv = fresh_world().1;
    // touch in minute FT−100 (high 101.0): age 100 — admitted at H = 100, not at H = 99
    let s = fresh_cols(|c| set(c, FT - 100, 100.0, 101.0, 100.0, 100.0));
    assert!(fresh_ok(&s, &fcfg(100, 120, 0, 500), &lv, 1, lp, FT));
    assert!(!fresh_ok(&s, &fcfg(99, 120, 0, 500), &lv, 1, lp, FT));
    // band boundary: level − 0.2 % = 100.798 — a touch (≥), 1e-8 below — not
    let s = fresh_cols(|c| set(c, FT - 1, 100.0, 100.798, 100.0, 100.0));
    assert!(fresh_ok(&s, &fcfg(5, 120, 0, 500), &lv, 1, lp, FT));
    let s = fresh_cols(|c| set(c, FT - 1, 100.0, 100.797_999_99, 100.0, 100.0));
    assert!(!fresh_ok(&s, &fcfg(5, 120, 0, 500), &lv, 1, lp, FT));
    // pierce (high above the level) — also a touch
    let s = fresh_cols(|c| set(c, FT - 2, 100.0, 101.5, 100.0, 100.0));
    assert!(fresh_ok(&s, &fcfg(2, 120, 0, 500), &lv, 1, lp, FT));
    // minute bar t (the signal one) does not count: a touch in t does not refresh the level
    let s = fresh_cols(|c| set(c, FT, 100.0, 101.0, 100.0, 100.0));
    assert!(!fresh_ok(&s, &fcfg(120, 120, 0, 500), &lv, 1, lp, FT));
}

#[test]
fn fresh_touch_run_counts_from_its_last_minute_and_holes_are_ignored() {
    let lp = px(101.0);
    let lv = fresh_world().1;
    // consecutive minute bars FT−5…FT−3 — one touch, age from the last one (3)
    let s = fresh_cols(|c| {
        for m in FT - 5..=FT - 3 {
            set(c, m, 100.0, 100.9, 100.0, 100.0);
        }
    });
    assert!(fresh_ok(&s, &fcfg(3, 120, 0, 500), &lv, 1, lp, FT));
    assert!(!fresh_ok(&s, &fcfg(2, 120, 0, 500), &lv, 1, lp, FT));
    // a minute bar without data (o = 0) does not count as a touch
    let s = fresh_cols(|c| {
        set(c, FT - 1, 100.0, 100.9, 100.0, 100.0);
        c.o[FT - 1] = 0;
    });
    assert!(!fresh_ok(&s, &fcfg(10, 120, 0, 500), &lv, 1, lp, FT));
}

#[test]
fn fresh_touch_window_starts_at_first_pivot_bar() {
    let lp = px(101.0);
    let lv = fresh_world().1; // first_bar = 10 → window from minute 600
    let before = fresh_cols(|c| set(c, 599, 100.0, 101.0, 100.0, 100.0));
    assert!(!fresh_ok(
        &before,
        &fcfg(10_000, 120, 0, 500),
        &lv,
        1,
        lp,
        FT
    ));
    let inside = fresh_cols(|c| set(c, 600, 100.0, 101.0, 100.0, 100.0));
    assert!(fresh_ok(
        &inside,
        &fcfg(10_000, 120, 0, 500),
        &lv,
        1,
        lp,
        FT
    ));
}

#[test]
fn fresh_consolidation_counts_closes_in_band_and_forbids_closes_at_or_beyond() {
    let lp = px(101.0);
    let lv = fresh_world().1;
    // close 100.7: 0.297 % below the level, high 100.7 < the touch band — inside band b = 0.5 %, not a touch
    let n_in = |n: usize| {
        fresh_cols(move |c| {
            for m in FT - n..FT {
                set(c, m, 100.7, 100.7, 100.7, 100.7);
            }
        })
    };
    // K = 60, share 50 % → M = 30
    assert!(fresh_ok(&n_in(30), &fcfg(0, 60, 50, 500), &lv, 1, lp, FT));
    assert!(!fresh_ok(&n_in(29), &fcfg(0, 60, 50, 500), &lv, 1, lp, FT));
    // K = 120: M = 60 — 40 minutes are too few, 60 suffice; window K = 60 skips the same 40 minutes
    assert!(!fresh_ok(&n_in(40), &fcfg(0, 120, 50, 500), &lv, 1, lp, FT));
    assert!(fresh_ok(&n_in(60), &fcfg(0, 120, 50, 500), &lv, 1, lp, FT));
    assert!(fresh_ok(&n_in(40), &fcfg(0, 60, 50, 500), &lv, 1, lp, FT));
    // share 25 % and 75 % at K = 60: M = 15 and 45
    assert!(fresh_ok(&n_in(15), &fcfg(0, 60, 25, 500), &lv, 1, lp, FT));
    assert!(!fresh_ok(&n_in(14), &fcfg(0, 60, 25, 500), &lv, 1, lp, FT));
    assert!(!fresh_ok(&n_in(44), &fcfg(0, 60, 75, 500), &lv, 1, lp, FT));
    assert!(fresh_ok(&n_in(45), &fcfg(0, 60, 75, 500), &lv, 1, lp, FT));
    // one close at the level (101.0) — rejection; outside window K — does not interfere
    let beyond = |m: usize| {
        fresh_cols(move |c| {
            for x in FT - 60..FT {
                set(c, x, 100.7, 100.7, 100.7, 100.7);
            }
            set(c, m, 100.9, 101.2, 100.9, 101.0);
        })
    };
    assert!(!fresh_ok(
        &beyond(FT - 7),
        &fcfg(0, 60, 50, 500),
        &lv,
        1,
        lp,
        FT
    ));
    assert!(fresh_ok(
        &beyond(FT - 61),
        &fcfg(0, 60, 50, 500),
        &lv,
        1,
        lp,
        FT
    ));
    // a shadow above the level with a close below — not a violation
    let wick = fresh_cols(|c| {
        for x in FT - 60..FT {
            set(c, x, 100.7, 100.7, 100.7, 100.7);
        }
        set(c, FT - 7, 100.7, 101.5, 100.7, 100.7);
    });
    assert!(fresh_ok(&wick, &fcfg(0, 60, 50, 500), &lv, 1, lp, FT));
    // minute bars without data are skipped: 30 minutes in the band and 30 holes — enough at M = 30
    let holes = fresh_cols(|c| {
        for x in FT - 60..FT {
            if x % 2 == 0 {
                set(c, x, 100.7, 100.7, 100.7, 100.7);
            } else {
                set(c, x, 100.7, 100.7, 100.7, 100.7);
                c.o[x] = 0;
            }
        }
    });
    assert!(fresh_ok(&holes, &fcfg(0, 60, 50, 500), &lv, 1, lp, FT));
}

#[test]
fn fresh_consolidation_band_width_edge() {
    let lp = px(101.0);
    let lv = fresh_world().1;
    // b = 0.5 %: 101.0 − 0.505 = 100.495 — in the band (inclusive), 100.494 999 99 — not
    let at = |cl: f64| {
        fresh_cols(move |c| {
            for x in FT - 60..FT {
                set(c, x, cl, cl, cl, cl);
            }
        })
    };
    assert!(fresh_ok(
        &at(100.495),
        &fcfg(0, 60, 100, 500),
        &lv,
        1,
        lp,
        FT
    ));
    assert!(!fresh_ok(
        &at(100.494_999_99),
        &fcfg(0, 60, 100, 500),
        &lv,
        1,
        lp,
        FT
    ));
    // b = 1 % and 0.3 %
    assert!(fresh_ok(
        &at(100.0),
        &fcfg(0, 60, 100, 1000),
        &lv,
        1,
        lp,
        FT
    ));
    assert!(!fresh_ok(
        &at(100.0),
        &fcfg(0, 60, 100, 300),
        &lv,
        1,
        lp,
        FT
    ));
}

#[test]
fn fresh_branches_combine_with_or_and_each_can_be_off() {
    let lp = px(101.0);
    let lv = fresh_world().1;
    let old_touch = |c: &mut Cols| set(c, FT - 1000, 100.0, 101.0, 100.0, 100.0); // touch long ago
    let consolidation = |c: &mut Cols| {
        for x in FT - 60..FT {
            set(c, x, 100.7, 100.7, 100.7, 100.7);
        }
    };
    let recent = |c: &mut Cols| set(c, FT - 5, 100.0, 100.9, 100.0, 100.0);
    let a = fcfg(240, 60, 0, 500); // only (а), H = 4 h
    let b = fcfg(0, 60, 50, 500); // only (б)
    let ab = fcfg(240, 60, 50, 500);
    // old touch, no consolidation: rejection everywhere
    let s = fresh_cols(old_touch);
    assert!(!fresh_ok(&s, &a, &lv, 1, lp, FT));
    assert!(!fresh_ok(&s, &b, &lv, 1, lp, FT));
    assert!(!fresh_ok(&s, &ab, &lv, 1, lp, FT));
    // old touch, consolidation: (б) and «or» — yes; (а) — no
    let s = fresh_cols(|c| {
        old_touch(c);
        consolidation(c);
    });
    assert!(!fresh_ok(&s, &a, &lv, 1, lp, FT));
    assert!(fresh_ok(&s, &b, &lv, 1, lp, FT));
    assert!(fresh_ok(&s, &ab, &lv, 1, lp, FT));
    // fresh touch, no consolidation: (а) and «or» — yes; (б) — no
    let s = fresh_cols(recent);
    assert!(fresh_ok(&s, &a, &lv, 1, lp, FT));
    assert!(!fresh_ok(&s, &b, &lv, 1, lp, FT));
    assert!(fresh_ok(&s, &ab, &lv, 1, lp, FT));
}

#[test]
fn fresh_short_mirrors_long() {
    // short: prices in the long frame with the opposite sign; world 100.0 / level 99.0 below the price (mirror of the long world around 200)
    let lv = fresh_world().1;
    let lp = -px(99.0);
    let a = fcfg(100, 120, 0, 500);
    let b = fcfg(0, 60, 50, 500);
    // touch: low not above 99.0 + 0.198 = 99.198
    let s = fresh_cols(|c| set(c, FT - 100, 100.0, 100.0, 99.0, 100.0));
    assert!(fresh_ok(&s, &a, &lv, -1, lp, FT));
    assert!(!fresh_ok(&s, &fcfg(99, 120, 0, 500), &lv, -1, lp, FT));
    // consolidation above the level: closes 99.3 (0.3 % above the level); a close at or below the level — rejection
    let cons = |bad: Option<f64>| {
        fresh_cols(move |c| {
            for x in FT - 60..FT {
                set(c, x, 99.3, 99.3, 99.3, 99.3);
            }
            if let Some(v) = bad {
                set(c, FT - 3, v, v, v, v);
            }
        })
    };
    assert!(fresh_ok(&cons(None), &b, &lv, -1, lp, FT));
    assert!(!fresh_ok(&cons(Some(99.0)), &b, &lv, -1, lp, FT));
    assert!(!fresh_ok(&cons(Some(98.5)), &b, &lv, -1, lp, FT));
}

#[test]
fn fresh_rejection_does_not_consume_the_level_and_next_minute_is_rechecked() {
    // world of level 100.025: the last touch — pivot bar 5 at minute BORN−120 (age at BORN+50 — 170 minutes)
    let mut c = level_world();
    set(&mut c, BORN + 50, 99.85, 99.95, 99.84, 99.90); // candidate; high in the band (≥ 99.825) — a touch for the next minute
    set(&mut c, BORN + 51, 99.85, 99.95, 99.84, 99.90);
    let off = lv_params();
    let mut on = lv_params();
    on.sig.fr_h_min = 120;
    assert_eq!(
        cand_minutes(c.clone(), &off, Side::Long),
        vec![BORN + 50, BORN + 51]
    );
    assert_eq!(
        cand_minutes(c.clone(), &on, Side::Long),
        vec![BORN + 51],
        "BORN+50: возраст 170 > 120 — отказ; BORN+51: касание в минуте BORN+50 — допуск"
    );
    on.sig.fr_h_min = 170;
    assert_eq!(
        cand_minutes(c.clone(), &on, Side::Long),
        vec![BORN + 50, BORN + 51],
        "возраст ровно 170 допускается"
    );
    // short — mirrored (world reflected around 200)
    let m = mirror(&c, 200.0);
    on.sig.fr_h_min = 120;
    assert_eq!(cand_minutes(m, &on, Side::Short), vec![BORN + 51]);
}

#[test]
fn fresh_keys_parse_and_validate_and_minute_engine_flag() {
    let (_, p) = super::params::parse_variant("x fh=4 fk=60 fm=25 fb=0.3").expect("разбор");
    assert_eq!(
        (p.sig.fr_h_min, p.sig.fr_k, p.sig.fr_share, p.sig.fr_b_pm),
        (240, 60, 25, 300)
    );
    assert!(p.sig.fresh_on());
    let (_, p) = super::params::parse_variant("x fh=0 fm=0").expect("разбор");
    assert!(!p.sig.fresh_on());
    let (_, base) = super::params::parse_variant("x").expect("разбор");
    assert_eq!(
        (
            base.sig.fr_h_min,
            base.sig.fr_k,
            base.sig.fr_share,
            base.sig.fr_b_pm
        ),
        (0, 120, 0, 500)
    );
    for bad in ["fm=101", "fk=0", "fk=1441"] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
}

// ───────────────────────────── §13.16: entry by the tape «as at the moment of the signal + lat» ─────────────────────────────

const EDAY: usize = 20;

fn et(off: u32, price: f64, bm: bool) -> Tick {
    Tick::new(px(price), off, bm)
}

fn esig(k: usize, lp: f64) -> TSig {
    TSig {
        ms: EDAY as i64 * DAY_MS + 1000,
        sym: 0,
        level: 0,
        dist: 0,
        t: 0,
        day: EDAY as u16,
        idx: k as u32,
        lp: px(lp),
        far: px(lp),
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

fn esrc(ticks: Vec<Tick>) -> MemSrc {
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), EDAY), Arc::new(ticks));
    MemSrc(m)
}

fn etape_cfg(w: i64, x: i64) -> super::params::ExitCfg {
    let mut ex = ex_test();
    ex.lat_ms = 4;
    ex.ent_w_ms = w;
    ex.ent_x_bp = x;
    ex
}

fn esym() -> Sym {
    Sym::from_cols("TEST", flat(10, 100.0), Vec::new())
}

#[test]
fn tape_entry_keys_parse_and_default_to_old_entry() {
    let (_, p) = super::params::parse_variant("x ew=50 ex=2").expect("разбор");
    assert_eq!((p.exit.ent_w_ms, p.exit.ent_x_bp), (50, 2));
    assert!(p.exit.tape_entry());
    let (_, p) = super::params::parse_variant("x lat=4").expect("разбор");
    assert!(!p.exit.tape_entry());
    assert!(super::params::parse_variant("x ew=-1").is_err());
    assert!(super::params::parse_variant("x ex=-1").is_err());
    let src = esrc(vec![et(1000, 99.0, false)]);
    let dec = entry_decision(&src, &esym(), Side::Long, &esig(0, 100.0), &etape_cfg(0, 0));
    assert_eq!(dec, EntryDec::Next, "ew = 0 — прежний вход");
}

#[test]
fn tape_entry_proxy_is_last_trade_of_side_at_or_before_t() {
    // signal at 1000 ms (trade 0 is in progress), T = 1004
    let ticks = vec![
        et(1000, 99.00, false), // signal trade: buyer-taker
        et(1002, 98.90, true),  // seller-taker: does not suit a long
        et(1004, 99.10, false), // exactly T — taken
        et(1005, 99.50, false), // after T — not taken
    ];
    let src = esrc(ticks);
    let sg = esig(0, 100.0);
    let t = EDAY as i64 * DAY_MS + 1004;
    assert_eq!(
        entry_decision(&src, &esym(), Side::Long, &sg, &etape_cfg(100, 0)),
        EntryDec::Fill {
            ms: t,
            p0: px(99.10)
        }
    );
    // short: seller-taker ≤ T; the price in the frame is negative, the short's level is 98.0 (price 98.90 is above the level — before the breakout)
    let mut shg = esig(0, 98.0);
    shg.lp = -px(98.0);
    let dec = entry_decision(&src, &esym(), Side::Short, &shg, &etape_cfg(100, 0));
    assert_eq!(
        dec,
        EntryDec::Fill {
            ms: t,
            p0: -px(98.90)
        }
    );
}

#[test]
fn tape_entry_age_limit_is_inclusive_and_missing_side_is_stale() {
    let ticks = vec![et(500, 99.0, false), et(1000, 98.0, true)];
    let src = esrc(ticks);
    let sg = esig(1, 100.0);
    // the last buyer trade — 500 ms; T = 1004 → age 504
    let d = |w| entry_decision(&src, &esym(), Side::Long, &sg, &etape_cfg(w, 0));
    assert_eq!(
        d(504),
        EntryDec::Fill {
            ms: EDAY as i64 * DAY_MS + 1004,
            p0: px(99.0)
        },
        "ровно W — допускается"
    );
    assert_eq!(
        d(503),
        EntryDec::Reject(EntryRej::Stale),
        "W − 1 — нет исхода"
    );
    // there are no trades of the side at all
    let src = esrc(vec![et(1000, 98.0, true)]);
    assert_eq!(
        entry_decision(
            &src,
            &esym(),
            Side::Long,
            &esig(0, 100.0),
            &etape_cfg(5000, 0)
        ),
        EntryDec::Reject(EntryRej::Stale)
    );
}

#[test]
fn tape_entry_looks_back_into_previous_day_within_age() {
    let mut m = HashMap::new();
    m.insert(
        ("TEST".to_string(), EDAY - 1),
        Arc::new(vec![et(DAY_MS as u32 - 10, 99.0, false)]),
    );
    m.insert(
        ("TEST".to_string(), EDAY),
        Arc::new(vec![et(1, 98.0, true)]),
    );
    let src = MemSrc(m);
    let mut sg = esig(0, 100.0);
    sg.ms = EDAY as i64 * DAY_MS + 1;
    // T = day + 5; a trade of the previous day 15 ms before T
    let dec = entry_decision(&src, &esym(), Side::Long, &sg, &etape_cfg(15, 0));
    assert_eq!(
        dec,
        EntryDec::Fill {
            ms: EDAY as i64 * DAY_MS + 5,
            p0: px(99.0)
        }
    );
    assert_eq!(
        entry_decision(&src, &esym(), Side::Long, &sg, &etape_cfg(14, 0)),
        EntryDec::Reject(EntryRej::Stale)
    );
}

#[test]
fn tape_entry_beyond_level_rule_x_bp_and_short_mirror() {
    // long: level 100.0
    let long = |p: f64, x: i64| {
        let src = esrc(vec![et(1000, p, false)]);
        entry_decision(
            &src,
            &esym(),
            Side::Long,
            &esig(0, 100.0),
            &etape_cfg(100, x),
        )
    };
    assert!(
        matches!(long(100.0, 0), EntryDec::Fill { .. }),
        "на уровне при X = 0 — допускается"
    );
    assert_eq!(
        long(100.01, 0),
        EntryDec::Reject(EntryRej::Beyond),
        "выше уровня — отказ"
    );
    assert!(
        matches!(long(100.01, 1), EntryDec::Fill { .. }),
        "1 бп = 0,01: допускается при X = 1"
    );
    assert_eq!(long(100.02, 1), EntryDec::Reject(EntryRej::Beyond));
    // short: level 100.0 in the frame −100.0; a seller-taker trade
    let short = |p: f64, x: i64| {
        let src = esrc(vec![et(1000, p, true)]);
        let mut sg = esig(0, 100.0);
        sg.lp = -px(100.0);
        entry_decision(&src, &esym(), Side::Short, &sg, &etape_cfg(100, x))
    };
    assert!(matches!(short(100.0, 0), EntryDec::Fill { .. }));
    assert_eq!(
        short(99.99, 0),
        EntryDec::Reject(EntryRej::Beyond),
        "ниже уровня шорта — отказ"
    );
    assert!(matches!(short(99.99, 1), EntryDec::Fill { .. }));
}

#[test]
fn sim_fill_enters_at_t_and_exits_only_on_trades_after_t() {
    let ex = etape_cfg(100, 0);
    // entry at 1004 at 100.0; trades before T and exactly at T are never exits; below the stop 5 % after T — exit
    let ticks = vec![(1000, 80.0, false), (1004, 80.0, true), (1010, 90.0, true)];
    let out = sim_fill(
        &mut stream(ticks),
        1004,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!(out.entry_ms, 1004);
    assert_eq!(out.entry_px, px(100.0), "slip = 0 в ex_test");
    assert_eq!(out.exit_ms, 1010);
    assert_eq!(out.kind, ExitKind::HardStop);
}

#[test]
fn tape_entry_rejection_does_not_consume_level_and_is_listed() {
    // proxy price beyond the level → rejection with a reason; the level is not consumed; in the counter «no outcome»
    let p = lv_params();
    let mut ex = p.exit.clone();
    ex.lat_ms = 4;
    ex.ent_w_ms = 100;
    ex.ent_x_bp = 0;
    let t1 = BORN + 100;
    let mut c = level_world();
    for m in t1 - 5..t1 + 2 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5); // exit NATR > 0
    }
    let s = Sym::from_cols("TEST", c, Vec::new());
    let base = (t1 as i64 % 1440) * MIN_MS;
    let mk = |off: i64, price: f64, bm: bool| Tick::new(px(price), (base + off) as u32, bm);
    let ticks = vec![
        mk(0, 99.6, false),
        mk(10_000, 100.20, false), // beyond the level 100.05
        mk(10_010, 100.30, false),
        mk(20_000, 90.0, true),
    ];
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let sg = TSig {
        ms: (t1 as i64 / 1440) * DAY_MS + base + 10_000,
        sym: 0,
        level: 0,
        dist: 0,
        t: t1 as u32,
        day: (t1 / 1440) as u16,
        idx: 1,
        lp: px(100.05),
        far: px(100.05),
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
    let syms = [s];
    let r = run_tick(
        &syms,
        &[sg],
        Side::Long,
        &ex,
        &p.port,
        &src,
        RunOpts::default(),
    );
    assert!(r.trades.is_empty());
    assert_eq!(r.entry_rej, vec![(0, 0, sg.ms, EntryRej::Beyond)]);
    assert_eq!(r.rej[5], 1, "в счётчике «нет исхода»");
    assert_eq!(r.rej[0], 0, "уровень не расходуется");
}

// ───────────────────────── §13.19: stop and exits from the level, breakeven, two entries ─────────────────────────

use super::levels::build_levels_far;
use super::tick::{lot2_decision, lot2_dist, LevelCtx, Lot2Dec};

/// Exit of a lot by the stream `ticks` after entry at 1000 ms at the price 100.0 (frame `s`); `lp`/`far` are the real prices of the level and of the far pivot.
fn run_lc(
    ticks: Vec<(i64, f64, bool)>,
    side: Side,
    ex: &super::params::ExitCfg,
    lp: f64,
    far: f64,
) -> TickOut {
    let s = side.s();
    let lc = LevelCtx {
        lp: s * px(lp),
        far: s * px(far),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
    };
    sim_fill(
        &mut stream(ticks),
        1000,
        s * px(100.0),
        side,
        NATR,
        ex,
        FillOpts {
            lc: Some(lc),
            ..FillOpts::default()
        },
    )
}

#[test]
fn level_options_keys_parse_validate_and_default_off() {
    let (_, p) = super::params::parse_variant("x ew=5 e2=0.1 ls=0.5 tt=5 tb=0.3 rf=0.1 rs=2 bm=3")
        .expect("разбор");
    let e = &p.exit;
    assert_eq!(
        (e.e2_pm, e.ls_m, e.tx_min, e.tx_x_pm, e.rt_f_pm, e.rt_s, e.be_mode),
        (100, 500, 5, 300, 100, 2, 3)
    );
    assert!(e.lvl_exit_opts() && e.level_opts());
    let (_, p) = super::params::parse_variant("x lat=4").expect("разбор");
    assert!(!p.exit.lvl_exit_opts(), "по умолчанию всё выключено");
    assert!(
        super::params::parse_variant("x e2=0.1").is_err(),
        "e2 требует ew"
    );
    assert!(super::params::parse_variant("x bm=4").is_err());
    assert!(super::params::parse_variant("x ls=-1").is_err());
    assert!(super::params::parse_variant("x tt=-1").is_err());
    assert!(super::params::parse_variant("x rf=-0.1").is_err());
}

#[test]
fn far_edge_is_lowest_pivot_for_long_and_highest_for_short() {
    let p = lv_params();
    let lv = build_levels_far(&sym(level_world()), &p.sig.lv, Side::Long);
    assert_eq!(
        lv[0].far_edge(0, 1),
        Some(px(100.0)),
        "пивоты 100,00 и 100,05 — край 100,00"
    );
    let m = mirror(&level_world(), 200.0);
    let lv = build_levels_far(&sym(m), &p.sig.lv, Side::Short);
    // short: pivot-minimums 100.00 and 99.95 — the highest is 100.00, in the long frame −100.00
    assert_eq!(lv[0].far_edge(0, -1), Some(-px(100.0)));
    // without the journal there are no members of the far edge
    let plain = build_levels(&sym(level_world()), &p.sig.lv, Side::Long);
    assert_eq!(plain[0].far_edge(0, 1), None);
}

#[test]
fn ls_stop_is_beyond_far_edge_plus_k_natr_capped_by_hard_stop() {
    let mut ex = ex_test();
    ex.ls_m = 500; // 0.5 NATR = 0.25 at entry 100
                   // far pivot below the entry: stop 99.90 − 0.25 = 99.65
    let t = vec![
        (1100, 100.2, false),
        (1200, 99.70, true),
        (1300, 99.65, true),
        (1400, 90.0, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.65)));
    // far pivot above the entry: from the entry — 100.00 − 0.25 = 99.75
    let t = vec![(1100, 99.76, true), (1200, 99.75, true)];
    let out = run_lc(t, Side::Long, &ex, 100.4, 100.2);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // short mirrored: pivot-minimum 99.80 (the highest), stop from the entry 100.00 + 0.25 = 100.25
    let t = vec![
        (1100, 99.9, true),
        (1200, 100.24, false),
        (1300, 100.25, false),
    ];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(100.25)));
    // not farther than the hard stop 5 %: k = 20 NATR → 10 % → 95
    ex.ls_m = 20_000;
    let t = vec![(1100, 95.01, true), (1200, 95.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // off — stop 5 %, as before
    ex.ls_m = 0;
    let t = vec![(1100, 99.0, true), (1200, 95.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.exit_ms, 1200);
}

#[test]
fn time_exit_counts_from_first_touch_and_breakout_cancels() {
    let mut ex = ex_test();
    ex.tx_min = 5;
    ex.tx_x_pm = 300; // «breakout» of depth 0.3 % → 100.6009
                      // touch at 2000; before the deadline 302000 there is no exit; on the first trade not earlier — exit «time»
    let t = vec![
        (1100, 100.0, false),
        (2000, 100.3, false),
        (2500, 100.35, false),
        (301_999, 100.4, false),
        (302_000, 100.4, false),
        (303_000, 100.4, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::TimeExit, 302_000));
    assert_eq!(out.kind.name(), "tx");
    // «breakout» before the deadline cancels the exit (take 1 taken at 100.61)
    let t = vec![
        (2000, 100.3, false),
        (3000, 100.61, false),
        (400_000, 100.2, false),
        (500_000, 100.1, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // there was no touch — the timer does not run
    let t = vec![(1100, 100.0, false), (400_000, 100.1, false)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // off — no exit
    ex.tx_min = 0;
    let t = vec![(2000, 100.3, false), (400_000, 100.4, false)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
}

#[test]
fn return_exit_needs_cross_depth_and_duration_and_resets() {
    let mut ex = ex_test();
    ex.rt_f_pm = 200; // 0.2 % of 100.3 → threshold 100.0994
    ex.rt_s = 2;
    // before the touch there is no return, although the price is below the threshold
    let t = vec![
        (1100, 99.95, false),
        (1200, 100.05, false),
        (2000, 100.3, false),
        (3000, 100.05, false),
        (4000, 100.0, false),
        (5000, 100.0, false),
        (6000, 100.0, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Return, 5000));
    assert_eq!(out.kind.name(), "rt");
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(100.0)));
    // a trade above the threshold resets the count
    let t = vec![
        (2000, 100.3, false),
        (3000, 100.05, false),
        (4000, 100.2, false),
        (4500, 100.05, false),
        (5000, 100.05, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // t = 0: the first trade deeper than f
    ex.rt_s = 0;
    let t = vec![
        (2000, 100.3, false),
        (3000, 100.05, false),
        (4000, 100.0, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Return, 3000));
    // short mirrored: floor 99.7, return — price above 99.7 + 0.2 % = 99.8994
    let t = vec![(2000, 99.7, true), (3000, 99.95, true), (3500, 99.95, true)];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Return, 3000));
}

#[test]
fn return_exit_after_a_take_uses_the_level_when_rk_is_on() {
    let mut ex = ex_test();
    ex.rt_f_pm = 200; // threshold before the take: 100.3 − 0.2 % = 100.0994
    ex.rt_s = 0;
    // take 1 at 100.61, then the price returned to the level 100.3 (but above 100.0994)
    let after_take = || {
        vec![
            (2000, 100.3, false),
            (3000, 100.61, false),
            (4000, 100.25, false),
            (5000, 100.4, false),
        ]
    };
    // rk = 0 — as before: 100.25 is above the threshold rf, no exit
    let out = run_lc(after_take(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.takes), (ExitKind::Forced, 1));
    // rk = 1: after the take the threshold is the level; exit on the first trade not above 100.3
    ex.rt_k = true;
    let out = run_lc(after_take(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::Return, 4000, 1)
    );
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(100.25)));
    // price exactly at the level — also a return (distance 0)
    let t = vec![
        (2000, 100.3, false),
        (3000, 100.61, false),
        (4000, 100.3, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Return, 4000));
    // before the first take rk does not act: 100.25 is above the threshold rf — no exit, deeper than rf — return
    let t = vec![
        (2000, 100.3, false),
        (3000, 100.25, false),
        (4000, 100.4, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.takes), (ExitKind::Forced, 0));
    let t = vec![(2000, 100.3, false), (3000, 100.05, false)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::Return, 3000, 0)
    );
    // `rs` does not change: after the take, exit only after holding 2 s below the level
    ex.rt_s = 2;
    let t = vec![
        (2000, 100.3, false),
        (3000, 100.61, false),
        (4000, 100.25, false),
        (5000, 100.25, false),
        (6000, 100.25, false),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Return, 6000));
    // short mirrored: floor 99.7, take 1 at 99.39, return — price above 99.7
    ex.rt_s = 0;
    let t = vec![(2000, 99.7, true), (3000, 99.39, true), (4000, 99.75, true)];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::Return, 4000, 1)
    );
}

#[test]
fn rk_parses_validates_and_stays_out_of_debug_when_off() {
    use super::params::parse_variant;
    let (_, p) = parse_variant("x ew=5 rf=0.2 rs=2").expect("разбор");
    assert!(!p.exit.rt_k && !exit_text(&p.exit).contains("rt_k"));
    let (_, p) = parse_variant("x ew=5 rf=0.2 rs=2 rk=1").expect("разбор");
    assert!(p.exit.rt_k && exit_text(&p.exit).contains("rt_k: true"));
    let (_, p) = parse_variant("x ew=5 rf=0.2 rk=0").expect("разбор");
    assert!(!p.exit.rt_k);
    assert!(
        parse_variant("x ew=5 rk=1").is_err(),
        "rk без rf — опечатка"
    );
}

#[test]
fn be_modes_move_the_stop_as_registered() {
    let base = |bm: u8| {
        let mut ex = ex_test();
        ex.be_mode = bm;
        ex
    };
    // 0: stop at the entry price after the 1st take (100.5)
    let t = vec![
        (1100, 100.6, false),
        (1200, 99.9, true),
        (1300, 101.1, false),
    ];
    let out = run_lc(t, Side::Long, &base(0), 100.3, 99.9);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::BreakEven, 1200, 1)
    );
    // 1: off — the stop does not move
    let t4 = vec![
        (1100, 100.6, false),
        (1200, 99.9, true),
        (1300, 101.1, false),
        (1400, 99.9, true),
    ];
    let out = run_lc(t4.clone(), Side::Long, &base(1), 100.3, 99.9);
    assert_eq!((out.kind, out.takes), (ExitKind::Forced, 2));
    // 2: after the 2nd take (101.0)
    let out = run_lc(t4, Side::Long, &base(2), 100.3, 99.9);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::BreakEven, 1400, 2)
    );
    // 3: beyond the level — far pivot 99.90 − 0.25 = 99.65 (k = 0.5 at ls = 0)
    let t = vec![(1100, 100.6, false), (1200, 99.9, true), (1250, 99.6, true)];
    let out = run_lc(t, Side::Long, &base(3), 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::BreakEven, 1250));
    // 3 + ls = 1: stop k = 1 → 99.90 − 0.5 = 99.40
    let mut ex = base(3);
    ex.ls_m = 1000;
    let t = vec![(1100, 100.6, false), (1200, 99.5, true), (1250, 99.4, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::BreakEven, 1250));
}

/// World for checking two entries: signal at minute `t1`, level price 100.0, far pivot 99.9, second entry closer than 0.1 % (99.9).
struct E2World {
    syms: Vec<Sym>,
    base: i64,
    t1: usize,
    ex: super::params::ExitCfg,
    port: super::params::PortCfg,
}

fn e2_world() -> E2World {
    let p = lv_params();
    let t1 = BORN + 100;
    let mut c = level_world();
    for m in t1 - 5..t1 + 2 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5); // exit NATR > 0
    }
    let mut ex = ex_test();
    ex.lat_ms = 4;
    ex.ent_w_ms = 100;
    ex.ent_x_bp = 0;
    ex.e2_pm = 100; // 0,1 %
    E2World {
        syms: vec![Sym::from_cols("TEST", c, Vec::new())],
        base: (t1 as i64 % 1440) * MIN_MS,
        t1,
        ex,
        port: p.port,
    }
}

impl E2World {
    fn run(&self, ticks: &[(i64, f64, bool)]) -> super::tick::TickResult {
        let ticks: Vec<Tick> = ticks
            .iter()
            .map(|&(off, price, bm)| Tick::new(px(price), (self.base + off) as u32, bm))
            .collect();
        let mut m = HashMap::new();
        m.insert(("TEST".to_string(), self.t1 / 1440), Arc::new(ticks));
        let src = MemSrc(m);
        let sg = TSig {
            ms: (self.t1 as i64 / 1440) * DAY_MS + self.base + 10_000,
            sym: 0,
            level: 0,
            dist: 0,
            t: self.t1 as u32,
            day: (self.t1 / 1440) as u16,
            idx: 1,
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
        run_tick(
            &self.syms,
            &[sg],
            Side::Long,
            &self.ex,
            &self.port,
            &src,
            RunOpts::default(),
        )
    }

    fn abs(&self, off: i64) -> i64 {
        (self.t1 as i64 / 1440) * DAY_MS + self.base + off
    }
}

#[test]
fn e2_second_lot_enters_when_price_comes_within_d_and_both_exit_independently() {
    let w = e2_world();
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false), // signal
        (20_000, 99.85, false),
        (30_000, 99.95, false), // approached closer than 0.1 % and below the level → lot 2
        (40_000, 85.0, true),
    ]);
    assert_eq!(r.trades.len(), 1);
    assert_eq!(r.lot2, [0, 1, 0, 0]);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!(t.entry_ms, w.abs(10_004));
    assert_eq!(l2.entry_ms, w.abs(30_004));
    assert_eq!(
        l2.entry_px,
        px(99.95),
        "цена-заменитель: последняя сделка стороны ≤ T2"
    );
    assert_eq!((t.exit_ms, l2.exit_ms), (w.abs(40_000), w.abs(40_000)));
    assert_eq!(t.kind, ExitKind::HardStop);
    // 50/50: each exit leg — $250
    assert_eq!(t.legs.last().map(|l| l.u), Some(NOTIONAL_U / 2));
    assert_eq!(l2.legs.last().map(|l| l.u), Some(NOTIONAL_U / 2));
    // gross of two lots: (85 − 99.7)/99.7·250 + (85 − 99.95)/99.95·250
    let want = 250.0 * (85.0 - 99.7) / 99.7 + 250.0 * (85.0 - 99.95) / 99.95;
    assert!(
        (t.gross - want).abs() < 0.01,
        "брутто {} против {}",
        t.gross,
        want
    );
    // fee: two entry fees of $250 = one of $500; exits — $250 each, taker
    let fee = crate::breakout::costs::leg_fee_bps(true) / 1e4;
    let want_fees = 500.0 * fee + 250.0 * (85.0 / 99.7) * fee + 250.0 * (85.0 / 99.95) * fee;
    assert!((t.fees - want_fees).abs() < 0.01, "комиссии {}", t.fees);
}

#[test]
fn e2_immediate_when_lot1_price_already_within_d() {
    let w = e2_world();
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.95, false), // signal: the price of lot 1 is already within 0.1 %
        (40_000, 85.0, true),
    ]);
    assert_eq!(r.lot2, [1, 0, 0, 0]);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!(
        (l2.entry_ms, l2.entry_px),
        (t.entry_ms, t.entry_px),
        "тот же момент и цена"
    );
}

#[test]
fn e2_cancelled_by_cross_by_lot1_exit_and_rejected_when_tape_is_stale() {
    let w = e2_world();
    // crossed the level before entering zone d → no lot 2
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 100.2, false),
        (30_000, 99.95, false),
        (40_000, 85.0, true),
    ]);
    assert_eq!(r.lot2, [0, 0, 1, 0]);
    assert!(r.trades[0].lot2.is_none());
    // lot 1 closed by the stop before the approach → no lot 2
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 85.0, true),
        (30_000, 99.95, false),
    ]);
    assert_eq!(r.lot2, [0, 0, 1, 0]);
    assert!(r.trades[0].lot2.is_none());
    // a trigger trade exists, but the side's trades (buyer-taker) are older than W → rejection, lot 1 stays a half-trade
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (30_000, 99.95, true),
        (40_000, 85.0, true),
    ]);
    assert_eq!(r.lot2, [0, 0, 0, 1]);
    assert!(r.trades[0].lot2.is_none());
    assert_eq!(r.trades.len(), 1);
}

#[test]
fn lot2_decision_does_not_enter_after_lot1_exit_time() {
    let w = e2_world();
    let ticks = vec![
        et(0, 99.6, false),
        et(10_000, 99.7, false),
        et(30_000, 99.95, false),
    ];
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), w.t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let sg = TSig {
        ms: 0,
        sym: 0,
        level: 0,
        dist: 0,
        t: 0,
        day: (w.t1 / 1440) as u16,
        idx: 1,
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
    let d0 = (w.t1 / 1440) as i64 * DAY_MS;
    // lot 1 entered at 10 004 and closed at 30 004: T2 = 30 004 — not earlier than the exit → no second lot
    let dec = lot2_decision(
        &src,
        &w.syms[0],
        Side::Long,
        &sg,
        &w.ex,
        (d0 + 10_004, px(99.7)),
        d0 + 30_004,
        lot2_dist(sg.lp, w.ex.e2_pm),
    )
    .0;
    assert_eq!(dec, Lot2Dec::Cancel);
    // closed 1 ms later — the second lot enters (T2 = 30 004 < 30 005)
    let dec = lot2_decision(
        &src,
        &w.syms[0],
        Side::Long,
        &sg,
        &w.ex,
        (d0 + 10_004, px(99.7)),
        d0 + 30_005,
        lot2_dist(sg.lp, w.ex.e2_pm),
    )
    .0;
    assert_eq!(
        dec,
        Lot2Dec::Fill {
            ms: d0 + 30_004,
            p0: px(99.95),
            immediate: false
        }
    );
}

// ───────────────────────── §13.21: NATR stop (`sn/sg/sb/sr/sd`), take step (`tj`), feature filter (`fa/fo/fv`) ─────────────────────────

use super::ftab::{
    filter_sigs, hot_counts, hot_h3, hot_or_night, night_s0004, rise3, rise3_s1, skip_set, FeatTab,
};

/// Distance of the NATR stop without the multiplier `g`: `|e|·NATR·k0` (engine formula, price ×1e8).
fn natr_d(e: i64, natr: i64, k0_m: i64) -> i64 {
    (i128::from(e) * i128::from(natr) * i128::from(k0_m) / (100_000_000i128 * 1000)) as i64
}

/// ex_test + NATR stop: 1 NATR = 0.5 at entry 100; takes 100.5 / 101.0; breakeven off (`bm = 1`) so that the j-families make sense.
fn nex(sn: f64, sg: u8) -> super::params::ExitCfg {
    let mut e = ex_test();
    e.sn_m = (sn * 1000.0).round() as i64;
    e.sg = sg;
    e.be_mode = 1;
    e
}

/// Outcome by the stream: entry on the first buyer-taker trade (long) / seller-taker trade (short) at the moment ≥ 0.
fn sim(ticks: Vec<(i64, f64, bool)>, side: Side, ex: &super::params::ExitCfg) -> TickOut {
    sim_stream(&mut stream(ticks), 0, side, NATR, ex).expect("исход")
}

#[test]
fn v21_keys_parse_validate_default_off_and_minute_engine_rejects() {
    let (_, p) = super::params::parse_variant("x sn=3 sg=3 sd=0.5 bm=1 tj=0.25").expect("разбор");
    let e = &p.exit;
    assert_eq!((e.sn_m, e.sg, e.sd_m, e.tj_m), (3000, 3, 500, 250));
    assert!(e.natr_stop_opts());
    let (_, p) = super::params::parse_variant("x sn=3 sg=1 sb=1").expect("разбор");
    assert_eq!((p.exit.sg, p.exit.sb_m), (1, 1000));
    let (_, p) = super::params::parse_variant("x sn=3 sg=2 sr=1.5").expect("разбор");
    assert_eq!((p.exit.sg, p.exit.sr_m), (2, 1500));
    // off by default; explicit zeros = base
    let (_, base) = super::params::parse_variant("x lat=4").expect("разбор");
    assert!(!base.exit.natr_stop_opts() && !base.filt.on());
    let (_, zero) =
        super::params::parse_variant("x lat=4 sn=0 sg=0 sb=0 sr=0 sd=0 tj=0").expect("разбор");
    assert_eq!(zero.exit, base.exit);
    assert_eq!(zero.filt, base.filt);
    for bad in [
        "sn=-1",
        "tj=-0.1",
        "sg=4 sn=3",
        "sg=1 sb=1",             // family without sn
        "sn=3 sg=1",             // sg=1 without β
        "sn=3 sg=2",             // sg=2 without ρ
        "sn=3 sg=3",             // sg=3 without δ
        "sn=3 sb=1",             // β at sg=0
        "sn=3 sg=1 sb=1 sd=0.5", // foreign parameter
        "sn=3 ns=1",             // stop NATR — minute t−1
    ] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
    // feature filter
    let (_, p) = super::params::parse_variant("x fa=tfv300 fo=hi fv=-1.5").expect("разбор");
    assert!(p.filt.on());
    assert_eq!(
        (p.filt.name.as_str(), p.filt.hi, p.filt.v),
        ("tfv300", Some(true), Some(-1.5))
    );
    let (_, p) = super::params::parse_variant("x fa=f fo=lo fv=0").expect("разбор");
    assert_eq!(p.filt.hi, Some(false));
    for bad in [
        "fa=f fo=lo",        // no threshold
        "fa=f fv=1",         // no direction
        "fo=lo fv=1",        // no name
        "fa=f fo=mid fv=1",  // direction
        "fa=f fo=lo fv=nan", // not finite
        "fa=f-g fo=lo fv=1", // name
        "fv=1",
    ] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
    // the minute engine rejects new keys rather than ignoring them
    for line in [
        "x sn=3",
        "x sn=3 sg=1 sb=1",
        "x tj=0.25",
        "x fa=f fo=lo fv=1",
    ] {
        let (_, p) = super::params::parse_variant(line).expect("разбор");
        assert!(
            super::cli::reject_tick_only(&p, line).is_err(),
            "минутный движок принял {line}"
        );
    }
    let (_, p) = super::params::parse_variant("x").expect("разбор");
    assert!(super::cli::reject_tick_only(&p, "x").is_ok());
}

#[test]
fn natr_stop_const_level_is_entry_minus_k0_natr_and_fills_at_or_through() {
    // k0 = 3 → 3·0.5 = 1.5 → stop 98.5; a touch of the stop price triggers, the fill — at the trade price
    let ex = nex(3.0, 0);
    let t = vec![
        (10, 100.0, false),
        (20, 98.6, true),
        (30, 98.5, true),
        (40, 90.0, true),
    ];
    let out = sim(t, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 30));
    assert_eq!(out.kind.name(), "stop", "вид выхода — «стоп»");
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(98.5)));
    // gap: the next trade 97.0 → at its price
    let g = vec![(10, 100.0, false), (20, 98.6, true), (30, 97.0, true)];
    let out = sim(g.clone(), Side::Long, &ex);
    assert_eq!(
        (out.exit_ms, out.legs.last().map(|l| l.px)),
        (30, Some(px(97.0)))
    );
    // off — stop 5 % (95), trades 98.5 and 97.0 do not touch it
    let out = sim(g, Side::Long, &nex(0.0, 0));
    assert_eq!(out.kind, ExitKind::Forced);
}

#[test]
fn natr_stop_distance_is_clamped_to_half_percent_and_hard_stop() {
    // lower clamp 0.5 %: k0 = 0.2 → 0.1 → clamped to 0.5 (stop 99.5)
    let t = vec![(10, 100.0, false), (20, 99.6, true), (30, 99.5, true)];
    let out = sim(t, Side::Long, &nex(0.2, 0));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 30));
    // upper clamp S = 5 %: k0 = 20 → 10 % → stop 95
    let t = vec![(10, 100.0, false), (20, 95.01, true), (30, 95.0, true)];
    let out = sim(t, Side::Long, &nex(20.0, 0));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 30));
    // S = 2 %: k0 = 5 → 2.5 % → clamped to 2 % (stop 98.0); k0 = 3 → 1.5 % — not clamped
    let mut ex = nex(5.0, 0);
    ex.s_pm = 2000;
    let t = vec![(10, 100.0, false), (20, 98.01, true), (30, 98.0, true)];
    assert_eq!(sim(t, Side::Long, &ex).exit_ms, 30);
    ex.sn_m = 3000;
    let t = vec![(10, 100.0, false), (20, 98.51, true), (30, 98.5, true)];
    assert_eq!(sim(t, Side::Long, &ex).exit_ms, 30);
    // S < 0.5 %: the upper bound takes precedence — the stop = the hard one (99.7), not 99.5
    ex.s_pm = 300;
    let t = vec![(10, 100.0, false), (20, 99.71, true), (30, 99.7, true)];
    assert_eq!(sim(t, Side::Long, &ex).exit_ms, 30);
}

#[test]
fn natr_stop_short_mirrors_long() {
    // short: entry by a seller-taker at 100.0; stop 100 + 1.5 = 101.5
    let ex = nex(3.0, 0);
    let t = vec![
        (10, 100.0, true),
        (20, 101.4, false),
        (30, 101.5, false),
        (40, 110.0, false),
    ];
    let out = sim(t, Side::Short, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 30));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(101.5)));
    // clamps mirrored: k0 = 0.2 → 0.5 % → 100.5; k0 = 20 → S = 5 % → 105
    let t = vec![(10, 100.0, true), (20, 100.4, false), (30, 100.5, false)];
    assert_eq!(sim(t, Side::Short, &nex(0.2, 0)).exit_ms, 30);
    let t = vec![(10, 100.0, true), (20, 104.99, false), (30, 105.0, false)];
    assert_eq!(sim(t, Side::Short, &nex(20.0, 0)).exit_ms, 30);
    // j-family mirrored: step δ = 0.5 → after the 1st take (99.5) stop 100 + 2.25 = 102.25
    let mut ex = nex(3.0, 3);
    ex.sd_m = 500;
    let t = vec![
        (10, 100.0, true),
        (20, 99.4, true),
        (30, 102.0, false),
        (40, 102.25, false),
    ];
    let out = sim(t, Side::Short, &ex);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::HardStop, 40, 1)
    );
}

#[test]
fn natr_stop_linear_in_hold_time_is_recomputed_on_every_trade() {
    // β = 1/h: d = 1.5·(1 + Δt_h), Δt from the entry (10 ms)
    let mut ex = nex(3.0, 1);
    ex.sb_m = 1000;
    // after 0.5 h the stop is 97.75, after 1 h — 97.0: trades above the level at their own time do not knock it out
    let t = vec![
        (10, 100.0, false),
        (1_800_010, 97.76, true),
        (1_801_010, 97.75, true),
        (3_600_009, 97.01, true),
        (3_600_010, 97.0, true),
        (3_600_011, 90.0, true),
    ];
    let out = sim(t, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 3_600_010));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(97.0)));
    // the same price 97.0 1 ms later is already above the level (it went lower: 96.99999996) — does not knock out; the next one 96.99 — does
    let t = vec![
        (10, 100.0, false),
        (3_600_011, 97.0, true),
        (3_600_012, 96.99, true),
    ];
    let out = sim(t, Side::Long, &ex);
    assert_eq!(out.exit_ms, 3_600_012);
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(96.99)));
    // constant (sg = 0): the same stream knocks out already on the first trade below 98.5
    let t = vec![(10, 100.0, false), (1_800_010, 97.76, true)];
    assert_eq!(sim(t, Side::Long, &nex(3.0, 0)).exit_ms, 1_800_010);
    // upper clamp of a growing stop: after 10 h g = 11 → 16.5 → S = 5 % (95)
    let t = vec![
        (10, 100.0, false),
        (36_000_010, 95.01, true),
        (36_000_011, 95.0, true),
    ];
    assert_eq!(sim(t, Side::Long, &ex).exit_ms, 36_000_011);
}

#[test]
fn natr_stop_geometric_and_step_follow_filled_takes_from_the_next_trade() {
    let mut geo = nex(3.0, 2);
    geo.sr_m = 1500; // d = 1,5·1,5^j
    let mut step = nex(3.0, 3);
    step.sd_m = 500; // d = 1,5·(1 + 0,5·j)
                     // j = 1 (take 100.5): stop 97.75 — a trade at 98.0 no longer knocks out (the constant 98.5 would have)
    let t = vec![
        (10, 100.0, false),
        (20, 100.6, false),
        (30, 98.0, true),
        (40, 97.75, true),
    ];
    for ex in [&geo, &step] {
        let out = sim(t.clone(), Side::Long, ex);
        assert_eq!(
            (out.kind, out.exit_ms, out.takes),
            (ExitKind::HardStop, 40, 1)
        );
        assert_eq!(out.legs.last().map(|l| l.px), Some(px(97.75)));
    }
    let out = sim(t, Side::Long, &nex(3.0, 0));
    assert_eq!(
        (out.exit_ms, out.takes),
        (30, 1),
        "sg = 0: стоп не двигается"
    );
    // j = 2 (both takes by one trade 101.1): geo 96.625; step 97.0
    let t = vec![
        (10, 100.0, false),
        (20, 101.1, false),
        (30, 96.9, true),
        (40, 96.62, true),
    ];
    let out = sim(t.clone(), Side::Long, &geo);
    assert_eq!((out.exit_ms, out.takes), (40, 2), "geo: 96,625");
    let out = sim(t, Side::Long, &step);
    assert_eq!((out.exit_ms, out.takes), (30, 2), "step: 97,0 — 96,9 ниже");
    // j = 0 before a take: both families — as the constant (g = 1)
    let t = vec![(10, 100.0, false), (20, 98.5, true)];
    assert_eq!(sim(t.clone(), Side::Long, &geo).exit_ms, 20);
    assert_eq!(sim(t, Side::Long, &step).exit_ms, 20);
}

fn ex3(tj: f64) -> super::params::ExitCfg {
    let mut e = ex_test();
    e.n_tp = 3;
    e.t_low_m = 1000;
    e.t_high_m = 3000; // steps 1, 2, 3 NATR → 100.5 / 101.0 / 101.5
    e.tj_m = (tj * 1000.0).round() as i64;
    e
}

#[test]
fn tj_recomputes_remaining_ladder_after_each_take_and_acts_from_the_next_trade() {
    // δ = 1: after the j-th take the remaining steps are the original × (1 + j) (not cumulative)
    let t = vec![
        (10, 100.0, false),
        (20, 100.6, false), // take 1 (100.5); steps 2, 3 → ×2: 102.0 / 103.0
        (30, 101.9, false), // the former step 2 (101.0) would have filled — the new one does not
        (40, 102.1, false), // take 2 at 102.0; step 3 → ×3: 104.5
        (50, 103.2, false), // cumulatively it would be 109, the original 101.5 — does not fill here
        (60, 104.6, false), // take 3 at 104.5
    ];
    let out = sim(t, Side::Long, &ex3(1.0));
    assert_eq!(out.takes, 3);
    let v: Vec<(i64, i64)> = out.legs.iter().take(3).map(|l| (l.ms, l.px)).collect();
    assert_eq!(v, vec![(20, px(100.5)), (40, px(102.0)), (60, px(104.5))]);
    assert!(out.legs.iter().take(3).all(|l| l.maker));
    // a trade that passed two steps at once fills both at the former prices; the recalculation — from the next trade
    let t = vec![
        (10, 100.0, false),
        (20, 101.2, false), // takes 1 and 2 at 100.5 and 101.0 (the ladder at the start of the trade)
        (30, 101.6, false), // step 3 → ×3: 104.5 — 101.6 does not fill
        (40, 104.6, false),
    ];
    let out = sim(t.clone(), Side::Long, &ex3(1.0));
    let v: Vec<(i64, i64)> = out.legs.iter().take(3).map(|l| (l.ms, l.px)).collect();
    assert_eq!(v, vec![(20, px(100.5)), (20, px(101.0)), (40, px(104.5))]);
    // off (tj = 0): step 3 — the former 101.5, fills on the trade 101.6
    let out = sim(t, Side::Long, &ex3(0.0));
    assert_eq!(out.legs.get(2).map(|l| (l.ms, l.px)), Some((30, px(101.5))));
}

#[test]
fn natr_stop_coexists_with_other_stops_tightest_wins() {
    // (а) breakeven: after the 1st take the stop → the entry price (100.0) is tighter than the NATR stop 98.5 → «breakeven»
    let mut ex = nex(3.0, 0);
    ex.be_mode = 0;
    let t = vec![(10, 100.0, false), (20, 100.6, false), (30, 99.9, true)];
    let out = sim(t, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::BreakEven, 30));
    // (б) trail is tighter: arming +1 NATR, pullback 1 NATR → 100.1 above 98.5
    let mut ex = nex(3.0, 0);
    ex.a_m = 1000;
    ex.r_m = 1000;
    ex.t_low_m = 4000;
    ex.t_high_m = 5000;
    let t = vec![(10, 100.0, false), (20, 100.6, false), (30, 100.1, true)];
    let out = sim(t, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 30));
    // (в) NATR stop is tighter than the trail: pullback 5 NATR → trail 98.1 below 98.5 → the NATR stop knocks out, kind «stop»
    ex.r_m = 5000;
    let t = vec![
        (10, 100.0, false),
        (20, 100.6, false),
        (30, 98.5, true),
        (40, 98.1, true),
    ];
    let out = sim(t.clone(), Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 30));
    ex.sn_m = 0; // without the NATR stop the trail knocks out at 98.1
    let out = sim(t, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 40));
    // (г) stop beyond the zone edge (`ls`) and the NATR stop: the one nearest to the price wins, the far one is not taken
    let mut ex = nex(1.0, 0); // d = max(0,5, 0,5 %) = 0,5 → 99,5
    ex.ls_m = 500; // 0,25
    let t = vec![(1100, 99.7, true), (1200, 99.65, true), (1300, 90.0, true)];
    // far pivot 99.9 → ls-level 99.65 is tighter than 99.5
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.65)));
    // far pivot 99.0 → ls-level 98.75 is farther than the NATR stop 99.5 → the NATR stop knocks out
    let t = vec![(1100, 99.6, true), (1200, 99.5, true), (1300, 90.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.0);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.5)));
    // (д) hard stop S: the NATR stop is clamped to [0.5 %, S], so it is never farther than the hard one — at k0 = 20 exactly 95
    let t = vec![(10, 100.0, false), (20, 95.0, true)];
    assert_eq!(sim(t, Side::Long, &nex(20.0, 0)).kind, ExitKind::HardStop);
}

#[test]
fn natr_stop_executes_with_exit_latency_and_one_bp_slippage_and_gap() {
    // slip 1 bp: entry 100.0 → 100.01; stop 100.01 − 3·0.5 % · 100.01 = 98.50985; latx = 4 ms
    let mut ex = nex(3.0, 0);
    ex.slip_bps = 1;
    ex.lat_exit_ms = 4;
    let t = vec![
        (10, 100.0, false),
        (20, 98.51, true),    // above the stop
        (30, 98.50985, true), // exactly at the stop → triggers; fill not earlier than 34
        (33, 98.0, true),     // earlier than the due time — not filled
        (40, 97.0, true),     // first trade ≥ 34: gap → at its price, minus 1 bp
        (50, 90.0, true),
    ];
    let out = sim(t, Side::Long, &ex);
    assert_eq!(out.entry_px, px(100.0) + px(100.0) / 10_000);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 40));
    assert_eq!(
        out.legs.last().map(|l| l.px),
        Some(px(97.0) - px(97.0) / 10_000)
    );
    assert!(!out.legs.last().is_some_and(|l| l.maker), "стоп — тейкер");
    // the level is from the entry price of the lot with slippage: 98.51 does not touch it
    let t = vec![(10, 100.0, false), (20, 98.51, true)];
    assert_eq!(sim(t, Side::Long, &ex).kind, ExitKind::Forced);
}

/// World for the NATR stop via the portfolio: signal at minute `t1`; the range of the minutes before it is 0.2; with `t1_range` the signal minute has range 3.0.
fn natr_world(t1_range: bool) -> E2World {
    let mut w = e2_world();
    let mut c = flat(w.t1 + 10, 100.0);
    for m in w.t1 - 5..w.t1 + 2 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5);
    }
    if t1_range {
        set(&mut c, w.t1, 99.5, 101.0, 98.0, 99.5);
    }
    w.syms = vec![Sym::from_cols("TEST", c, Vec::new())];
    w.ex.e2_pm = 0;
    w.ex.sn_m = 30_000;
    w.ex.t_low_m = 100_000; // takes far away: exits are only stops
    w.ex.t_high_m = 200_000;
    w
}

#[test]
fn natr_stop_takes_natr_from_the_closed_minute_before_the_signal_not_the_signal_minute() {
    let w = natr_world(true);
    let nat = w.syms[0].natr_for(30).expect("кэш 30");
    let (n_prev, n_sig) = (i64::from(nat[w.t1 - 1]), i64::from(nat[w.t1]));
    assert!(n_prev > 0 && n_sig > n_prev, "{n_prev} {n_sig}");
    let e = px(99.7);
    let (d_prev, d_sig) = (natr_d(e, n_prev, 30_000), natr_d(e, n_sig, 30_000));
    assert!(
        e / 200 < d_prev && d_prev < d_sig && d_sig < e / 20,
        "дистанции внутри зажима: {d_prev} {d_sig}"
    );
    let lvl = e - d_prev;
    let f = |x: i64| x as f64 / 1e8;
    let ticks = [
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, f(lvl + 1), true),
        (30_000, f(lvl), true),
        (40_000, 80.0, true),
    ];
    let r = w.run(&ticks);
    assert_eq!(r.trades.len(), 1);
    let t = &r.trades[0];
    assert_eq!(t.natr_e8, n_prev, "NATR выхода — минута t−1");
    assert_eq!(
        (t.kind, t.exit_ms),
        (ExitKind::HardStop, w.abs(30_000)),
        "стоп по NATR минуты t−1, а не сигнальной (та дала бы уровень на {} ниже)",
        d_sig - d_prev
    );
    assert_eq!(t.legs.last().map(|l| l.px), Some(lvl));
    assert_eq!(t.entry_px, e);
    // the same tape without the range in the signal minute — the same stop (NATR t−1 does not depend on it)
    let w2 = natr_world(false);
    let r2 = w2.run(&ticks);
    assert_eq!(r2.trades[0].exit_ms, w2.abs(30_000));
    // exit kind «stop» — HardStop: portfolio pauses and stop series count it as a hard one
    assert_eq!(r2.trades[0].kind, ExitKind::HardStop);
}

#[test]
fn natr_stop_each_lot_of_e2_has_its_own_stop_from_its_own_entry() {
    let mut w = natr_world(false);
    w.ex.e2_pm = 100; // 0.1 %: lot 2 enters at 99.95
    let n = i64::from(w.syms[0].natr_for(30).expect("кэш 30")[w.t1 - 1]);
    let (e1, e2) = (px(99.7), px(99.95));
    let (l1, l2) = (e1 - natr_d(e1, n, 30_000), e2 - natr_d(e2, n, 30_000));
    assert!(l1 < l2);
    let f = |x: i64| x as f64 / 1e8;
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false), // signal, lot 1
        (20_000, 99.85, false),
        (30_000, 99.95, false), // lot 2
        (40_000, f(l2), true),  // stop of lot 2; the level of lot 1 is lower
        (50_000, f(l1), true),
    ]);
    assert_eq!(r.lot2, [0, 1, 0, 0]);
    let t = &r.trades[0];
    let l2t = t.lot2.as_ref().expect("второй лот");
    assert_eq!((l2t.kind, l2t.exit_ms), (ExitKind::HardStop, w.abs(40_000)));
    assert_eq!((t.kind1, t.exit_ms), (ExitKind::HardStop, w.abs(50_000)));
    assert_eq!(l2t.legs.last().map(|l| l.px), Some(l2));
    assert_eq!(t.legs.last().map(|l| l.px), Some(l1));
}

// ───────────────────────────── feature filter ─────────────────────────────

fn fsig(ms: i64) -> TSig {
    TSig {
        ms,
        sym: 0,
        level: 0,
        dist: 0,
        t: 0,
        day: 0,
        idx: 0,
        lp: 0,
        far: 0,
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

fn ftab(text: &str, want: &[&str]) -> anyhow::Result<FeatTab> {
    let idx: HashMap<&str, u16> = HashMap::from([("TEST", 0), ("OTHER", 1)]);
    FeatTab::parse(text, &idx, want)
}

#[test]
fn feature_filter_semantics_lo_hi_missing_passes() {
    let text = "sym,sig_ms,f1,f2,note\r\n\
        TEST,1000,0.5,1,x\r\n\
        TEST,2000,1.5,,y\r\n\
        TEST,3000,nan,3,z\r\n\
        OTHER,1000,9,9,w\r\n\
        GONE,1000,9,9,v\r\n\
        TEST,4000,1.0,2,u\r\n";
    let t = ftab(text, &["f1", "f2"]).expect("разбор");
    assert_eq!(t.rows(), 5, "TEST×4 + OTHER; чужая монета (GONE) пропущена");
    let (c1, c2) = (t.col("f1").expect("f1"), t.col("f2").expect("f2"));
    assert_eq!(t.value(c1, 0, 1000), Some(0.5));
    assert_eq!(t.value(c1, 1, 1000), Some(9.0), "ключ — (монета, время)");
    assert_eq!(t.value(c1, 0, 5000), None);
    assert!(t.value(c1, 0, 3000).is_some_and(f64::is_nan));
    assert!(
        t.value(c2, 0, 2000).is_some_and(f64::is_nan),
        "пусто — нет значения"
    );
    let sigs: Vec<TSig> = [1000, 2000, 3000, 4000, 5000].map(fsig).to_vec();
    let ms = |v: &[TSig]| v.iter().map(|s| s.ms).collect::<Vec<_>>();
    // lo: discard value < 1.0 — 1000 (0.5); 1.0 is not discarded; NaN and no row — pass
    let (kept, st) = filter_sigs(&sigs, &t, c1, false, 1.0);
    assert_eq!(ms(&kept), vec![2000, 3000, 4000, 5000]);
    assert_eq!((st.cands, st.dropped, st.no_key, st.no_value), (5, 1, 1, 1));
    // hi: discard value > 1.0 — 2000 (1.5)
    let (kept, st) = filter_sigs(&sigs, &t, c1, true, 1.0);
    assert_eq!(ms(&kept), vec![1000, 3000, 4000, 5000]);
    assert_eq!(st.dropped, 1);
    // an empty value of the second feature passes at any threshold
    let (kept, _) = filter_sigs(&sigs[1..2], &t, c2, false, 100.0);
    assert_eq!(ms(&kept), vec![2000]);
}

#[test]
fn feature_table_rejects_bad_input_and_skips_unwanted_columns() {
    assert!(ftab("", &["f"]).is_err());
    assert!(ftab("coin,sig_ms,f\n", &["f"]).is_err(), "заголовок");
    assert!(
        ftab("sym,sig_ms,g\nTEST,1,1\n", &["f"]).is_err(),
        "нет столбца"
    );
    assert!(
        ftab("sym,sig_ms,f\nTEST,1\n", &["f"]).is_err(),
        "мало полей"
    );
    assert!(
        ftab("sym,sig_ms,f\nTEST,1,abc\n", &["f"]).is_err(),
        "не число"
    );
    assert!(
        ftab("sym,sig_ms,f\nTEST,x,1\n", &["f"]).is_err(),
        "время не число"
    );
    // text in a column that is NOT needed is not parsed
    assert!(ftab("sym,sig_ms,f,note\nTEST,1,2,hello\n", &["f"]).is_ok());
}

/// One signal in the world `natr_world`, the tape for it, and the portfolio; `keep` — a filter on column `f` with the value 5 at the candidate.
fn filtered_run(
    w: &E2World,
    ticks: &[(i64, f64, bool)],
    keep: Option<(bool, f64)>,
) -> super::tick::TickResult {
    let ticks: Vec<Tick> = ticks
        .iter()
        .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
        .collect();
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
        idx: 1,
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
    let mut sigs = vec![sg];
    if let Some((hi, fv)) = keep {
        let t = ftab(&format!("sym,sig_ms,f\nTEST,{},5\n", sg.ms), &["f"]).expect("таблица");
        sigs = filter_sigs(&sigs, &t, 0, hi, fv).0;
    }
    run_tick(
        &w.syms,
        &sigs,
        Side::Long,
        &w.ex,
        &w.port,
        &src,
        RunOpts::default(),
    )
}

#[test]
fn feature_filter_pass_all_is_identical_and_cut_all_gives_zero_trades() {
    let w = natr_world(false);
    let ticks = [
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 100.6, false),
        (30_000, 80.0, true),
    ];
    let plain = filtered_run(&w, &ticks, None);
    assert_eq!(plain.trades.len(), 1);
    // value 5: lo at a threshold not above 5 and hi at a threshold not below 5 — pass everyone
    for keep in [(false, -1e18), (true, 1e18), (false, 5.0), (true, 5.0)] {
        let r = filtered_run(&w, &ticks, Some(keep));
        assert_eq!(
            format!("{:?}", r.trades),
            format!("{:?}", plain.trades),
            "{keep:?}"
        );
        assert_eq!(r.daily, plain.daily);
        assert_eq!(r.coinday, plain.coinday);
        assert_eq!(r.rej, plain.rej);
    }
    // cuts everyone
    for keep in [(false, 1e18), (true, -1e18)] {
        let r = filtered_run(&w, &ticks, Some(keep));
        assert!(r.trades.is_empty(), "{keep:?}");
        assert_eq!(r.rej, [0; 6], "отброшенный кандидат не доходит до портфеля");
        assert!(r.daily.iter().all(|&d| d == 0.0));
    }
}

// ───────────────────────────── §13.21: `busy` and the portfolio signal mode ─────────────────────────────

/// Portfolio by the signals of one coin: `sigs` — (signal time in ms from the start of minute `t1`, number of the trigger trade in the tape); the signal's level is its number.
fn multi_run(
    w: &E2World,
    ticks: &[(i64, f64, bool)],
    sigs: &[(i64, u32)],
    port: &super::params::PortCfg,
) -> super::tick::TickResult {
    let ticks: Vec<Tick> = ticks
        .iter()
        .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), w.t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let sigs: Vec<TSig> = sigs
        .iter()
        .enumerate()
        .map(|(k, &(off, idx))| TSig {
            ms: (w.t1 as i64 / 1440) * DAY_MS + w.base + off,
            sym: 0,
            level: k as u32,
            dist: 0,
            t: w.t1 as u32,
            day: (w.t1 / 1440) as u16,
            idx,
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
        })
        .collect();
    run_tick(
        &w.syms,
        &sigs,
        Side::Long,
        &w.ex,
        port,
        &src,
        RunOpts::default(),
    )
}

/// Signal mode (§13.21): the portfolio limits are turned off by key values; one trade per level remains.
fn sig_mode_port() -> super::params::PortCfg {
    let (_, p) =
        super::params::parse_variant("x p=100000 c=0 m=1000000 s_glob=1000000 ww=0 busy=0")
            .expect("разбор");
    p.port
}

fn port_with(line: &str) -> super::params::PortCfg {
    super::params::parse_variant(&format!("x {line}"))
        .expect("разбор")
        .1
        .port
}

fn sum_net(r: &super::tick::TickResult) -> f64 {
    r.trades.iter().map(|t| t.net).sum()
}

#[test]
fn busy_key_parses_defaults_to_one_and_minute_engine_rejects_it() {
    let (_, base) = super::params::parse_variant("x").expect("разбор");
    assert!(base.port.busy);
    assert!(
        super::params::parse_variant("x busy=1")
            .expect("разбор")
            .1
            .port
            .busy
    );
    // D7 (TK-804): the flag is strict — busy=2 is an error, not «on»
    assert!(super::params::parse_variant("x busy=2").is_err());
    assert_eq!(
        super::params::parse_variant("x busy=1").expect("разбор").1,
        base,
        "явное busy=1 = база"
    );
    let (_, off) = super::params::parse_variant("x busy=0").expect("разбор");
    assert!(!off.port.busy);
    assert!(super::cli::reject_tick_only(&off, "x busy=0").is_err());
    assert!(super::cli::reject_tick_only(&base, "x busy=1").is_ok());
}

#[test]
fn busy_off_lets_a_busy_coin_take_a_second_level_with_independent_exits_and_sums_accounting() {
    let mut w = natr_world(false);
    w.ex.e2_pm = 0;
    w.ex.sn_m = 0;
    // signal A (tape 1) and signal B of another level (tape 3) on the same coin; hard stop 5 %: A (99.7) → 94.715; B (99.85) → 94.8575
    let ticks = [
        (0, 99.6, false),
        (10_000, 99.7, false), // signal A
        (20_000, 99.8, false),
        (30_000, 99.85, false), // signal B, position A still open
        (40_000, 94.8, true),   // below stop B, above stop A
        (50_000, 94.7, true),   // below stop A
    ];
    let sigs = [(10_000, 1), (30_000, 3)];
    // busy = 1 (default and explicit): B is rejected as «busy», result = only A
    let mut p1 = port_with("busy=1");
    p1.p = 3;
    let r1 = multi_run(&w, &ticks, &sigs, &p1);
    assert_eq!((r1.trades.len(), r1.rej), (1, [0, 1, 0, 0, 0, 0]));
    let r_def = multi_run(&w, &ticks, &sigs, &w.port);
    assert_eq!(
        (format!("{:?}", r_def.trades), r_def.rej, r_def.daily),
        (format!("{:?}", r1.trades), r1.rej, r1.daily),
        "лимиты по умолчанию и busy=1 — одно и то же"
    );
    // busy = 0: both positions are open simultaneously, exits are independent
    let mut p0 = w.port.clone();
    p0.busy = false;
    let r0 = multi_run(&w, &ticks, &sigs, &p0);
    assert_eq!((r0.trades.len(), r0.rej), (2, [0; 6]));
    let (a, b) = (&r0.trades[0], &r0.trades[1]);
    assert_eq!(
        (a.level, a.exit_ms, a.kind),
        (0, w.abs(50_000), ExitKind::HardStop)
    );
    assert_eq!(
        (b.level, b.exit_ms, b.kind),
        (1, w.abs(40_000), ExitKind::HardStop)
    );
    assert!(
        b.entry_ms > a.entry_ms && b.entry_ms < a.exit_ms,
        "одновременно"
    );
    assert_eq!(a.legs.last().map(|l| l.px), Some(px(94.7)));
    assert_eq!(b.legs.last().map(|l| l.px), Some(px(94.8)));
    // trade A at busy = 0 is the same as at busy = 1
    assert_eq!(format!("{:?}", a), format!("{:?}", r1.trades[0]));
    // accounting: the sum by days and by coin-days = the sum of trades
    let tot = sum_net(&r0);
    assert!((r0.daily.iter().sum::<f64>() - tot).abs() < 1e-9);
    assert!((r0.coinday.values().sum::<f64>() - tot).abs() < 1e-9);
    assert!((tot - (sum_net(&r1) + b.net)).abs() < 1e-9);
}

#[test]
fn sig_mode_off_values_disable_every_portfolio_limit_and_each_one_alone_binds() {
    let mut w = natr_world(false);
    w.ex.sn_m = 0;
    // 6 signals of one coin (different levels), each knocked out by a hard stop order after 5 s, the next — after 15 s
    let (mut ticks, mut sigs) = (vec![(0, 99.6, false)], Vec::new());
    for k in 0..6i64 {
        let b = 20_000 * k;
        sigs.push((b + 10_000, ticks.len() as u32));
        ticks.push((b + 10_000, 99.7, false));
        ticks.push((b + 15_000, 90.0, true));
    }
    let run = |port: &super::params::PortCfg| multi_run(&w, &ticks, &sigs, port);
    // by default: the pause after a stop (c = 5 min) rejects the rest
    let r = run(&w.port);
    assert_eq!((r.trades.len(), r.rej), (1, [0, 0, 5, 0, 0, 0]));
    // signal mode — all 6 trades, no rejections at all
    let r = run(&sig_mode_port());
    assert_eq!((r.trades.len(), r.rej), (6, [0; 6]));
    assert!(r.trades.iter().all(|t| t.kind == ExitKind::HardStop));
    // each mode key individually (the rest as in the signal mode) takes effect
    let r = run(&port_with(
        "p=100000 c=5 m=1000000 s_glob=1000000 ww=0 busy=0",
    ));
    assert_eq!((r.trades.len(), r.rej[2]), (1, 5), "c = 5");
    let r = run(&port_with(
        "p=100000 c=0 m=3 mm=60 s_glob=1000000 ww=0 busy=0",
    ));
    assert_eq!(
        (r.trades.len(), r.rej[2]),
        (3, 3),
        "m = 3: пауза монеты после 3-го стопа"
    );
    let r = run(&port_with(
        "p=100000 c=0 m=1000000 s_glob=4 w=10 ww=60 busy=0",
    ));
    assert_eq!(
        (r.trades.len(), r.rej[3]),
        (4, 2),
        "s_glob = 4, ww = 60: общая пауза"
    );
    let r = run(&port_with(
        "p=100000 c=0 m=1000000 s_glob=4 w=10 ww=0 busy=0",
    ));
    assert_eq!(
        (r.trades.len(), r.rej),
        (6, [0; 6]),
        "ww = 0 выключает общую паузу и при малом s_glob"
    );
    // position cap p and «busy»: five signals in a row, positions live until the common knockout
    let (mut t2, mut s2) = (vec![(0, 99.6, false)], Vec::new());
    for k in 0..5i64 {
        s2.push((10_000 + 1000 * k, t2.len() as u32));
        t2.push((10_000 + 1000 * k, 99.7, false));
    }
    t2.push((60_000, 90.0, true));
    let r = multi_run(&w, &t2, &s2, &sig_mode_port());
    assert_eq!(
        (r.trades.len(), r.rej),
        (5, [0; 6]),
        "пять позиций одной монеты разом"
    );
    let tot = sum_net(&r);
    assert!((r.daily.iter().sum::<f64>() - tot).abs() < 1e-9);
    assert!((r.coinday.values().sum::<f64>() - tot).abs() < 1e-9);
    let r = multi_run(
        &w,
        &t2,
        &s2,
        &port_with("p=3 c=0 m=1000000 s_glob=1000000 ww=0 busy=0"),
    );
    assert_eq!((r.trades.len(), r.rej[4]), (3, 2), "p = 3: потолок");
    let r = multi_run(
        &w,
        &t2,
        &s2,
        &port_with("p=100000 c=0 m=1000000 s_glob=1000000 ww=0 busy=1"),
    );
    assert_eq!((r.trades.len(), r.rej[1]), (1, 4), "busy = 1: «занята»");
}

// ───────────────────────── §13.28: entry by a limit order (`mk`) ─────────────────────────

use super::tick::{e1_decision, mk_decision, tick_at};

/// TK-683: GCD steps give the same GCD, first price and trade count as the direct pass, for every day start.
#[test]
fn gcd_steps_prefix_equals_direct_gcd_of_every_prefix() {
    use super::tick::{GcdSteps, PxGcd};
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut rnd = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for (n, grid) in [
        (0usize, 1i64),
        (1, 5),
        (300, 1),
        (300, 600),
        (300, 7_000),
        (40, 1 << 20),
    ] {
        // the grid is refined through the day: the first trades on a coarse step, then on an ever finer one
        let ticks: Vec<Tick> = (0..n)
            .map(|i| {
                Tick::new(
                    98_0000_0000
                        + (rnd() % 50) as i64 * grid * (1 << (6 - (i * 7 / n.max(1)).min(6))),
                    i as u32 * 10,
                    false,
                )
            })
            .collect();
        let st = GcdSteps::of(&ticks);
        for k in 0..=n {
            assert_eq!(
                st.prefix(k),
                PxGcd::of(&ticks[..k]),
                "n {n} шаг {grid} k {k}"
            );
        }
        assert_eq!(st.full(), PxGcd::of(&ticks));
        assert_eq!(st.prefix(n + 5), PxGcd::of(&ticks));
    }
}

/// 100 trades of day `EDAY` in the first 100 ms on grid 0.01 (prices 98.00 / 98.01): tick 0.01 and ≥ 100 trades before the signal.
fn mk_fill() -> Vec<Tick> {
    (0..100u32)
        .map(|i| et(i, if i % 2 == 0 { 98.00 } else { 98.01 }, i % 3 == 0))
        .collect()
}

/// Maker decision for the signal on trade `extra[0]` (1000 ms), level `lp` (frame), order `mode`.
fn mk_run(extra: Vec<Tick>, side: Side, lp: i64, mode: u8) -> EntryDec {
    let mut v = mk_fill();
    let k = v.len();
    v.extend(extra);
    let src = esrc(v);
    let mut sg = esig(k, 0.0);
    sg.lp = lp;
    let ex = etape_cfg(100, 0);
    let sym = esym();
    let mut cache = HashMap::new();
    let mut tick_of = |t: i64| tick_at(&src, &sym.name, 0, t, &mut cache);
    mk_decision(&src, &sym, side, &sg, &ex, mode, &mut tick_of)
}

const MK_DAY: i64 = EDAY as i64 * DAY_MS;

fn fill(off: i64, price: f64) -> EntryDec {
    EntryDec::Fill {
        ms: MK_DAY + off,
        p0: px(price),
    }
}

fn rej(why: EntryRej) -> EntryDec {
    EntryDec::Reject(why)
}

#[test]
fn mk1_limit_is_ask_minus_tick_and_fills_only_on_a_trade_strictly_through() {
    let run = |tail: Vec<Tick>| {
        let mut e = vec![et(1000, 99.50, false)];
        e.extend(tail);
        mk_run(e, Side::Long, px(100.0), 1)
    };
    // limit 99.49; a trade exactly at the limit does not fill, 99.48 — fills at the limit price at the moment of the trade
    assert_eq!(
        run(vec![et(1010, 99.49, true), et(1020, 99.50, false)]),
        rej(EntryRej::Unfilled)
    );
    assert_eq!(
        run(vec![et(1010, 99.49, true), et(1030, 99.48, true)]),
        fill(1030, 99.49)
    );
    // the order is placed at T = 1004: a trade at T and earlier does not fill
    assert_eq!(run(vec![et(1004, 99.40, true)]), rej(EntryRej::Unfilled));
    // lifetime — until the end of the minute containing T
    assert_eq!(
        run(vec![et(59_999, 99.40, true)]),
        fill(59_999, 99.49),
        "последняя миллисекунда минуты"
    );
    assert_eq!(
        run(vec![et(60_000, 99.40, true)]),
        rej(EntryRej::Unfilled),
        "следующая минута — заявки нет"
    );
}

#[test]
fn mk1_is_cancelled_by_a_trade_at_or_beyond_the_level_but_only_before_the_fill() {
    let run = |tail: Vec<Tick>| {
        let mut e = vec![et(1000, 99.50, false)];
        e.extend(tail);
        mk_run(e, Side::Long, px(100.0), 1)
    };
    assert_eq!(
        run(vec![et(1010, 100.00, false), et(1020, 99.40, true)]),
        rej(EntryRej::Touched),
        "сделка на уровне снимает заявку"
    );
    assert_eq!(
        run(vec![et(1010, 100.01, false)]),
        rej(EntryRej::Touched),
        "за уровнем — тоже"
    );
    assert_eq!(
        run(vec![et(1010, 99.48, true), et(1020, 100.00, false)]),
        fill(1010, 99.49),
        "касание после заполнения заявку не трогает"
    );
}

#[test]
fn mk1_short_mirrors_the_long_in_the_frame() {
    // short: level 98.0 (frame −98.0); the signal trade — seller-taker 98.90; limit = bid + tick = 98.91 (frame −98.91)
    let run = |tail: Vec<Tick>| {
        let mut e = vec![et(1000, 98.90, true)];
        e.extend(tail);
        mk_run(e, Side::Short, -px(98.0), 1)
    };
    let short = |off: i64, price: f64| EntryDec::Fill {
        ms: MK_DAY + off,
        p0: -px(price),
    };
    assert_eq!(
        run(vec![et(1010, 98.91, false), et(1020, 98.92, false)]),
        short(1020, 98.91),
        "сквозь — цена выше лимита; ровно на лимите не заполняет"
    );
    assert_eq!(run(vec![et(1010, 98.91, false)]), rej(EntryRej::Unfilled));
    assert_eq!(
        run(vec![et(1010, 98.00, true), et(1020, 98.95, false)]),
        rej(EntryRej::Touched),
        "сделка на уровне (рама ≥ −98,0) снимает заявку"
    );
}

#[test]
fn mk2_rests_at_the_level_after_the_breakout_and_fills_on_the_retest_through_it() {
    let run = |tail: Vec<Tick>, lp: f64| {
        let mut e = vec![et(1000, 99.50, false)];
        e.extend(tail);
        mk_run(e, Side::Long, px(lp), 2)
    };
    // breakout (≥ 100.00) at 1010 → working from 1014; a trade at 1012 below the limit does not fill yet, at 1020 — fills at 100.00
    assert_eq!(
        run(
            vec![
                et(1010, 100.00, false),
                et(1012, 99.99, true),
                et(1020, 99.99, true)
            ],
            100.0
        ),
        fill(1020, 100.00)
    );
    // exactly at the limit — no
    assert_eq!(
        run(vec![et(1010, 100.01, false), et(1020, 100.00, true)], 100.0),
        rej(EntryRej::Unfilled)
    );
    // no breakout — no; breakout without retest — no
    assert_eq!(
        run(vec![et(1010, 99.99, false), et(1020, 99.98, true)], 100.0),
        rej(EntryRej::Unfilled)
    );
    assert_eq!(
        run(vec![et(1010, 100.20, false), et(1020, 100.10, true)], 100.0),
        rej(EntryRej::Unfilled)
    );
    // lifetime — until the end of the signal minute
    assert_eq!(
        run(
            vec![et(1010, 100.00, false), et(60_000, 99.99, true)],
            100.0
        ),
        rej(EntryRej::Unfilled)
    );
    // level 100.004 is not on a tick: the limit is rounded down to 100.00; a trade at 100.00 is not yet a breakout (< 100.004)
    assert_eq!(
        run(
            vec![et(1010, 100.01, false), et(1020, 99.99, true)],
            100.004
        ),
        fill(1020, 100.00)
    );
    assert_eq!(
        run(
            vec![et(1010, 100.00, false), et(1020, 99.99, true)],
            100.004
        ),
        rej(EntryRej::Unfilled)
    );
    // short: level 98.004 (frame −98.004) → sell limit 98.01 (rounded up); breakout — a trade ≤ 98.004, retest — above 98.01
    let mut e = vec![et(1000, 98.90, true)];
    e.extend([et(1010, 98.00, true), et(1020, 98.02, false)]);
    assert_eq!(
        mk_run(e, Side::Short, -px(98.004), 2),
        EntryDec::Fill {
            ms: MK_DAY + 1020,
            p0: -px(98.01)
        }
    );
}

#[test]
fn tick_is_causal_windowed_and_falls_back_to_the_last_defined_one() {
    let t = MK_DAY + 1000;
    let on_grid = |n: u32, step: f64| -> Vec<Tick> {
        (0..n)
            .map(|i| et(i, 98.00 + step * f64::from(i % 3), false))
            .collect()
    };
    let tick = |today: Vec<Tick>, old: Vec<(usize, Vec<Tick>)>| {
        let mut m = HashMap::new();
        m.insert(("TEST".to_string(), EDAY), Arc::new(today));
        for (d, v) in old {
            m.insert(("TEST".to_string(), d), Arc::new(v));
        }
        tick_at(&MemSrc(m), "TEST", 0, t, &mut HashMap::new())
    };
    // today 100 trades on grid 0.02 → 0.02; trades after T do not change the tick
    let mut later = on_grid(100, 0.02);
    assert_eq!(tick(later.clone(), vec![]), Some(2_000_000));
    later.push(et(5000, 98.01, false));
    later.push(et(6000, 98.015, false));
    assert_eq!(
        tick(later, vec![]),
        Some(2_000_000),
        "сделки после T не читаются"
    );
    // window: day EDAY−7 on grid 0.03 enters (GCD 0.01), EDAY−8 — does not
    assert_eq!(
        tick(on_grid(100, 0.02), vec![(EDAY - 7, on_grid(10, 0.03))]),
        Some(1_000_000)
    );
    assert_eq!(
        tick(on_grid(100, 0.02), vec![(EDAY - 8, on_grid(10, 0.03))]),
        Some(2_000_000)
    );
    // fewer than 100 trades in the window → the last determined tick (EDAY−12: grid 0.05)
    assert_eq!(
        tick(on_grid(50, 0.02), vec![(EDAY - 12, on_grid(150, 0.05))]),
        Some(5_000_000)
    );
    // nowhere are there 100 trades → no tick; the maker rejects with `notick`, the taker enters on the same signal
    assert_eq!(tick(on_grid(50, 0.02), vec![]), None);
    let mut v = on_grid(50, 0.02);
    v.push(et(1000, 99.50, false));
    let src = esrc(v);
    let sg = esig(50, 100.0);
    let ex = etape_cfg(100, 0);
    let sym = esym();
    let mut cache = HashMap::new();
    let mut tick_of = |t: i64| tick_at(&src, &sym.name, 0, t, &mut cache);
    assert_eq!(
        mk_decision(&src, &sym, Side::Long, &sg, &ex, 1, &mut tick_of),
        rej(EntryRej::NoTick)
    );
    assert!(matches!(
        entry_decision(&src, &sym, Side::Long, &sg, &ex),
        EntryDec::Fill { .. }
    ));
}

#[test]
fn mk_key_parses_validates_and_keeps_the_params_debug_string_at_mk0() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    assert_eq!(p0.mk, 0);
    for (line, mk) in [("x ew=5 mk=1", 1), ("x ew=5 mk=2", 2)] {
        assert_eq!(parse_variant(line).expect("разбор").1.mk, mk);
    }
    assert!(parse_variant("x mk=1").is_err(), "mk требует ew");
    assert!(parse_variant("x ew=5 mk=3").is_err());
    // at mk = 0 the `params` line in meta.json is as in the derived Debug before §13.28
    let d = fingerprint(&p0);
    assert!(!d.contains("mk: "));
    let head = format!(
        "Params {{ sig: {}, exit: {}, port: PortCfg {{ ",
        sig_text(&p0.sig),
        exit_text(&p0.exit)
    );
    assert!(d.starts_with(&head), "{d}");
    // the filter prints as before TK-870 (`fu` only when on)
    let f = &p0.filt;
    assert!(
        d.ends_with(&format!(
            " }}, filt: FilterCfg {{ name: {:?}, hi: {:?}, v: {:?} }} }}",
            f.name, f.hi, f.v
        )),
        "{d}"
    );
    let (_, p1) = parse_variant("x ew=5 mk=1").expect("разбор");
    assert!(fingerprint(&p1).ends_with(", mk: 1 }"));
    assert!(super::cli::reject_tick_only(&p1, "x").is_err());
}

impl E2World {
    /// `run_tick` with `mk` for the signal as in `run`, but with 100 filling trades on grid 0.01 5 s before the scenario (tick and window ≥ 100 trades).
    fn run_mk(
        &self,
        ex: &super::params::ExitCfg,
        ticks: &[(i64, f64, bool)],
        mk: u8,
    ) -> super::tick::TickResult {
        let mut v: Vec<Tick> = (0..100u32)
            .map(|i| {
                Tick::new(
                    px(if i % 2 == 0 { 99.40 } else { 99.41 }),
                    (self.base - 5000) as u32 + i,
                    i % 3 == 0,
                )
            })
            .collect();
        v.extend(
            ticks
                .iter()
                .map(|&(off, price, bm)| Tick::new(px(price), (self.base + off) as u32, bm)),
        );
        let mut m = HashMap::new();
        m.insert(("TEST".to_string(), self.t1 / 1440), Arc::new(v));
        let src = MemSrc(m);
        let sg = TSig {
            ms: (self.t1 as i64 / 1440) * DAY_MS + self.base + 10_000,
            sym: 0,
            level: 0,
            dist: 0,
            t: self.t1 as u32,
            day: (self.t1 / 1440) as u16,
            idx: 101,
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
        run_tick(
            &self.syms,
            &[sg],
            Side::Long,
            ex,
            &self.port,
            &src,
            RunOpts {
                mk,
                ..RunOpts::default()
            },
        )
    }
}

#[test]
fn mk_entry_is_maker_without_slippage_and_exit_clocks_run_from_the_fill() {
    let w = e2_world();
    let mut ex = w.ex.clone();
    ex.e2_pm = 0;
    ex.slip_bps = 1;
    ex.tx_min = 1; // exit by time: 1 min from the first trade ≥ L after the fill
    ex.tx_x_pm = 500; // «пробой» — 100,5
    let scen = [
        (0, 99.60, false),
        (10_000, 99.70, false),  // signal
        (10_100, 100.00, false), // breakout before the fill (mk2)
        (10_200, 99.99, true),   // retest → fill at 100.00
        (10_300, 100.00, false), // the first «crossed» after the fill
        (70_100, 99.95, true),   // 1 min from the breakout to the fill — there must be no exit
        (70_300, 99.95, true),   // 1 min from (10 300) → exit by time
    ];
    let r = w.run_mk(&ex, &scen, 2);
    assert_eq!((r.trades.len(), r.mk), (1, [1, 0, 0]));
    let t = &r.trades[0];
    assert_eq!(
        (t.entry_ms, t.entry_px),
        (w.abs(10_200), px(100.00)),
        "цена лимита, проскальзывание входа 0"
    );
    assert_eq!((t.kind, t.exit_ms), (ExitKind::TimeExit, w.abs(70_300)));
    let fee = |taker| crate::breakout::costs::leg_fee_bps(taker) / 1e4;
    let want = 500.0 * fee(false) + 500.0 * (99.95 * (1.0 - 1e-4) / 100.0) * fee(true);
    assert!(
        (t.fees - want).abs() < 1e-6,
        "комиссии {} против {}: вход мейкер, выход тейкер со своим проскальзыванием",
        t.fees,
        want
    );
    // taker on the same stream: entry with its own slippage of 1 bp
    let r0 = w.run_mk(&ex, &scen, 0);
    let t0 = &r0.trades[0];
    assert_eq!(t0.entry_px, px(99.70) + px(99.70) / 10_000, "99,70 + 1 бп");
    assert_eq!(r0.mk, [0, 0, 0]);
}

#[test]
fn mk1_unfilled_and_touched_orders_are_rejects_that_do_not_consume_the_level() {
    let w = e2_world();
    let mut ex = w.ex.clone();
    ex.e2_pm = 0;
    // not filled: there are no trades below the limit 99.69
    let r = w.run_mk(
        &ex,
        &[
            (0, 99.60, false),
            (10_000, 99.70, false),
            (20_000, 99.80, false),
        ],
        1,
    );
    assert!(r.trades.is_empty());
    assert_eq!((r.mk, r.rej[0], r.rej[5]), ([0, 1, 0], 0, 1));
    assert_eq!(r.entry_rej.len(), 1);
    assert_eq!(r.entry_rej[0].3, EntryRej::Unfilled);
    // level broken
    let r = w.run_mk(
        &ex,
        &[
            (0, 99.60, false),
            (10_000, 99.70, false),
            (20_000, 100.00, false),
        ],
        1,
    );
    assert_eq!(r.mk, [0, 0, 1]);
    assert_eq!(r.entry_rej[0].3, EntryRej::Touched);
}

#[test]
fn mk_second_lot_is_immediate_late_or_cancelled_and_follows_mk2_with_lot1() {
    let w = e2_world();
    // at once: proxy 99.95 → limit 99.94 ≥ L − d = 99.90; lot 2 — by the same event and at the same price
    let r = w.run_mk(
        &w.ex,
        &[
            (0, 99.60, false),
            (10_000, 99.95, false),
            (10_100, 99.93, true),
            (40_000, 85.0, true),
        ],
        1,
    );
    assert_eq!(r.lot2, [1, 0, 0, 0]);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!((t.entry_ms, t.entry_px), (w.abs(10_100), px(99.94)));
    assert_eq!((l2.entry_ms, l2.entry_px), (t.entry_ms, t.entry_px));
    // later: the limit of lot 1 is 99.69 (filled at 10 100 at 99.69), the approach to 99.92 at 20 000 → order 99.91, filled at 20 100
    let r = w.run_mk(
        &w.ex,
        &[
            (0, 99.60, false),
            (10_000, 99.70, false),
            (10_100, 99.68, true),
            (20_000, 99.92, false),
            (20_100, 99.90, true),
            (40_000, 85.0, true),
        ],
        1,
    );
    assert_eq!(r.lot2, [0, 1, 0, 0]);
    let l2 = r.trades[0].lot2.as_ref().expect("второй лот");
    assert_eq!((l2.entry_ms, l2.entry_px), (w.abs(20_100), px(99.91)));
    // cancellation: the level was broken before the fill
    let touched = [
        (0, 99.60, false),
        (10_000, 99.70, false),
        (10_100, 99.68, true),
        (20_000, 99.92, false),
        (20_050, 100.00, false),
        (40_000, 85.0, true),
    ];
    assert_eq!(w.run_mk(&w.ex, &touched, 1).lot2, [0, 0, 1, 0]);
    // cancellation: the filling trade came at the exit of lot 1 — the order lives no longer than it
    let late = [
        (0, 99.60, false),
        (10_000, 99.70, false),
        (10_100, 99.68, true),
        (20_000, 99.92, false),
        (40_000, 85.0, true),
    ];
    let r = w.run_mk(&w.ex, &late, 1);
    assert_eq!(r.lot2, [0, 0, 1, 0]);
    assert!(r.trades[0].lot2.is_none());
    // mk2: lot 2 fills on the same event as lot 1
    let r = w.run_mk(
        &w.ex,
        &[
            (0, 99.60, false),
            (10_000, 99.70, false),
            (10_100, 100.00, false),
            (10_200, 99.99, true),
            (40_000, 85.0, true),
        ],
        2,
    );
    assert_eq!(r.lot2, [1, 0, 0, 0]);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!((l2.entry_ms, l2.entry_px), (t.entry_ms, px(100.00)));
}

// ───────────────────────────── v22 (`tl`): trail by a limit order (TK-603) ─────────────────────────────

/// The trail arms at +0.5 (1 NATR) and holds a pullback of 0.5: entry 100.0 → maximum 100.6 → trail level 100.1; takes far away (102.0 / 102.5), breakeven off.
fn ex_tl(tl: u8) -> super::params::ExitCfg {
    let mut e = ex_test();
    e.a_m = 1000;
    e.r_m = 1000;
    e.be = false;
    e.t_low_m = 4000;
    e.t_high_m = 5000;
    e.tl = tl;
    e
}

/// Entry 100.0 → maximum 100.6 (trail 100.1) → trigger on the trade at 40 ms at the price `trig`.
fn tl_head(trig: f64) -> Vec<(i64, f64, bool)> {
    vec![(10, 100.0, false), (20, 100.6, false), (40, trig, true)]
}

fn with_tail(mut v: Vec<(i64, f64, bool)>, tail: &[(i64, f64, bool)]) -> Vec<(i64, f64, bool)> {
    v.extend_from_slice(tail);
    v
}

#[test]
fn tl_key_parses_validates_default_off_and_minute_engine_rejects() {
    let (_, p) = super::params::parse_variant("x tl=1").expect("разбор");
    assert_eq!(p.exit.tl, 1);
    let (_, p2) = super::params::parse_variant("x tl=2").expect("разбор");
    assert_eq!(p2.exit.tl, 2);
    let (_, base) = super::params::parse_variant("x lat=4").expect("разбор");
    let (_, zero) = super::params::parse_variant("x lat=4 tl=0").expect("разбор");
    assert_eq!(base.exit.tl, 0);
    assert_eq!(zero.exit, base.exit);
    assert!(super::params::parse_variant("x tl=3").is_err());
    assert!(super::cli::reject_tick_only(&p, "x tl=1").is_err());
    assert!(super::cli::reject_tick_only(&base, "x").is_ok());
}

#[test]
fn tl_off_trail_is_taker_at_the_trade_price_that_broke_it() {
    let mut ex = ex_tl(0);
    ex.slip_bps = 1;
    let out = sim(tl_head(99.0), Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 40));
    let last = out.legs.last().expect("нога");
    assert!(!last.maker);
    assert_eq!(
        last.px,
        px(99.0) - px(99.0) / 10_000,
        "цена сделки − проскальзывание"
    );
    assert_eq!(out.tl, None);
}

#[test]
fn tl_limit_fills_at_its_price_when_a_later_trade_reaches_it_for_both_modes() {
    // trigger 100.05 ≤ 100.1; a trade at the order's own price 100.1; then 100.2
    let ticks = with_tail(tl_head(100.05), &[(50, 100.1, false), (60, 100.2, false)]);
    for tl in [1, 2] {
        let out = sim(ticks.clone(), Side::Long, &ex_tl(tl));
        assert_eq!(
            (out.kind, out.exit_ms),
            (ExitKind::Trail, 50),
            "tl={tl}: дошла"
        );
        let last = out.legs.last().expect("нога");
        assert_eq!((last.px, last.maker, last.ms), (px(100.1), true, 50));
        assert_eq!(last.u, NOTIONAL_U, "приказ на весь остаток");
        assert_eq!(out.tl, Some((40, px(100.1))));
    }
    // former behaviour on the same trades: taker on the trigger trade
    let old = sim(tl_head(100.05), Side::Long, &ex_tl(0));
    assert_eq!((old.kind, old.exit_ms), (ExitKind::Trail, 40));
}

#[test]
fn tl_trigger_trade_never_fills_its_own_order() {
    // the trigger trade is exactly at the order price (100.1 ≤ 100.1); there are no further trades — the order is not filled, end of the stream
    let out = sim(tl_head(100.1), Side::Long, &ex_tl(1));
    assert_eq!(out.kind, ExitKind::Forced);
    assert!(!out.legs.last().expect("нога").maker);
    assert_eq!(out.tl, Some((40, px(100.1))));
}

#[test]
fn tl_gap_through_rests_and_fills_at_limit_price_when_price_comes_back() {
    // gap: trigger trade 99.0 (below the order 100.1, above the stop 95.0); then the price returned above the order up to 100.4
    let ticks = with_tail(
        tl_head(99.0),
        &[(50, 99.5, false), (60, 100.4, false), (70, 90.0, true)],
    );
    let out = sim(ticks, Side::Long, &ex_tl(1));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 60));
    let last = out.legs.last().expect("нога");
    assert_eq!(
        (last.px, last.maker),
        (px(100.1), true),
        "по цене приказа, не по сделке 100,4"
    );
    assert_eq!(
        out.tl,
        Some((40, px(100.1))),
        "трейл после срабатывания не двигается"
    );
}

#[test]
fn tl_never_filled_order_rests_until_market_stop_which_is_taker_with_slip() {
    let ticks = with_tail(
        tl_head(99.0),
        &[(50, 98.0, true), (60, 94.0, true), (70, 100.5, false)],
    );
    let out = sim(ticks.clone(), Side::Long, &ex_tl(1));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 60));
    let last = out.legs.last().expect("нога");
    assert_eq!((last.px, last.maker), (px(94.0), false));
    assert_eq!(
        out.tl,
        Some((40, px(100.1))),
        "приказ был выставлен, но не исполнен"
    );
    let mut ex = ex_tl(1);
    ex.slip_bps = 1;
    let out = sim(ticks, Side::Long, &ex);
    assert_eq!(out.kind, ExitKind::HardStop);
    assert_eq!(
        out.legs.last().map(|l| l.px),
        Some(px(94.0) - px(94.0) / 10_000),
        "стоп — тейкер, проскальзывание хуже на 1 бп"
    );
}

#[test]
fn tl_stream_end_with_resting_order_is_forced_taker() {
    let out = sim(
        with_tail(tl_head(99.0), &[(50, 98.0, true)]),
        Side::Long,
        &ex_tl(1),
    );
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Forced, 50));
    let last = out.legs.last().expect("нога");
    assert_eq!((last.px, last.maker), (px(98.0), false));
}

#[test]
fn tl_breakeven_stays_market_while_limit_rests_and_takes_stay_makers() {
    let mut ex = ex_tl(1);
    ex.be = true;
    ex.t_low_m = 1000;
    ex.t_high_m = 2000; // takes 100.5 / 101.0
    let ticks = vec![
        (10, 100.0, false),
        (20, 100.6, false), // take 1 → the stop to the entry price 100.0; maximum 100.6 → trail 100.1
        (30, 100.05, true), // ≤ 100.1: the trail takes precedence over breakeven → order for the remainder at 100.1
        (40, 99.9, true),   // ≤ 100.0 → breakeven, market
        (50, 100.5, false),
    ];
    let out = sim(ticks, Side::Long, &ex);
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::BreakEven, 40, 1)
    );
    assert!(out.legs[0].maker && out.legs[0].px == px(100.5));
    let last = out.legs.last().expect("нога");
    assert_eq!(
        (last.px, last.maker),
        (px(99.9), false),
        "безубыток — тейкер по цене сделки"
    );
    assert_eq!(out.tl, Some((30, px(100.1))));
}

#[test]
fn tl_limit_sells_only_the_remainder_after_takes() {
    let mut ex = ex_tl(1);
    ex.be = true;
    ex.t_low_m = 1000;
    ex.t_high_m = 2000;
    let ticks = vec![
        (10, 100.0, false),
        (20, 100.6, false),
        (30, 100.05, true),
        (40, 100.2, false), // ≥ 100.1 → order filled
    ];
    let out = sim(ticks, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms, out.takes), (ExitKind::Trail, 40, 1));
    let last = out.legs.last().expect("нога");
    assert_eq!(
        (last.px, last.maker, last.u),
        (px(100.1), true, NOTIONAL_U - NOTIONAL_U / 4)
    );
}

#[test]
fn tl_short_mirrors_long() {
    // short: entry 100.0 by a seller-taker; minimum 99.4 → trail 99.9; trigger on the rise to 99.95; the order — a buyback at 99.9
    let head = |trig: f64| vec![(10, 100.0, true), (20, 99.4, true), (40, trig, false)];
    let touch = with_tail(head(99.95), &[(50, 99.9, true), (60, 99.8, true)]);
    let out = sim(touch.clone(), Side::Short, &ex_tl(1));
    assert_eq!(
        (out.kind, out.exit_ms),
        (ExitKind::Trail, 50),
        "tl=1: дошла"
    );
    let last = out.legs.last().expect("нога");
    assert_eq!((last.px, last.maker), (px(99.9), true));
    assert_eq!(out.tl, Some((40, px(99.9))));
    let out = sim(touch, Side::Short, &ex_tl(2));
    assert_eq!(
        (out.kind, out.exit_ms),
        (ExitKind::Trail, 50),
        "tl=2: дошла"
    );
    // gap up (stop 105.0 not touched), then the price falls below the order: fill at 99.9, not at the trade 99.5
    let out = sim(
        with_tail(head(101.0), &[(50, 100.5, true), (60, 99.5, true)]),
        Side::Short,
        &ex_tl(1),
    );
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 60));
    let last = out.legs.last().expect("нога");
    assert_eq!((last.px, last.maker), (px(99.9), true));
    // market stop of the short (price ≥ 105.0) — taker at the trade price
    let out = sim(
        with_tail(head(101.0), &[(50, 106.0, false)]),
        Side::Short,
        &ex_tl(1),
    );
    assert_eq!(out.kind, ExitKind::HardStop);
    let last = out.legs.last().expect("нога");
    assert_eq!((last.px, last.maker), (px(106.0), false));
}

#[test]
fn tl_order_goes_live_after_exit_latency_and_a_pending_stop_does_not_cancel_it_before_it_executes()
{
    let mut ex = ex_tl(1);
    ex.lat_exit_ms = 50; // the order lives from 40 + 50 = 90
                         // price ≥ order until 90 ms — the order is still in transit, not filled; it fills on the first trade ≥ 90 ms
    let out = sim(
        with_tail(tl_head(100.05), &[(60, 100.2, false), (100, 100.2, false)]),
        Side::Long,
        &ex,
    );
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 100));
    assert_eq!(
        out.legs.last().map(|l| (l.px, l.maker)),
        Some((px(100.1), true))
    );
    // the stop triggered at 100 ms (the market exit — from 150), before 150 the price returned to the order → the order filled
    let back = with_tail(
        tl_head(99.0),
        &[(100, 94.0, true), (120, 100.2, false), (160, 93.0, true)],
    );
    let out = sim(back, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 120));
    assert_eq!(
        out.legs.last().map(|l| (l.px, l.maker)),
        Some((px(100.1), true))
    );
    // the price did not return: market exit on the first trade ≥ 150 ms — taker at its price
    let down = with_tail(
        tl_head(99.0),
        &[(100, 94.0, true), (120, 94.5, true), (160, 93.0, true)],
    );
    let out = sim(down, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 160));
    assert_eq!(
        out.legs.last().map(|l| (l.px, l.maker)),
        Some((px(93.0), false))
    );
}

#[test]
fn tl2_order_that_arrives_when_price_is_already_beyond_it_is_a_v21_market_exit_while_tl1_fills_at_its_price(
) {
    let mut ex = ex_tl(1);
    ex.lat_exit_ms = 50; // the order arrives at 90 ms; before that the price had returned above the order (100.2 > 100.1), and at 100 ms again below
    let ticks = with_tail(
        tl_head(100.05),
        &[(60, 100.2, false), (100, 100.0, true), (110, 100.3, false)],
    );
    // tl=1 (the letter of the order): at the order's arrival the trade 100.0 < 100.1 — the order rests; filled by the trade 100.3 at the order price
    let out = sim(ticks.clone(), Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 110));
    assert_eq!(
        out.legs.last().map(|l| (l.px, l.maker)),
        Some((px(100.1), true))
    );
    // tl=2: by the arrival the price is already above the order — the order fills at once as a market one: first trade ≥ 90 ms, taker (like a v21 exit)
    ex.tl = 2;
    ex.slip_bps = 1;
    let out = sim(ticks.clone(), Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 100));
    let last = out.legs.last().expect("нога");
    assert!(!last.maker);
    assert_eq!(last.px, px(100.0) - px(100.0) / 10_000);
    assert_eq!(out.tl, Some((40, out.tl.expect("приказ").1)));
    // tl=2: by the arrival the price is still below the order — the order rests and fills at its own price (as tl=1)
    ex.slip_bps = 0;
    let rest = with_tail(
        tl_head(100.05),
        &[(60, 99.9, true), (100, 100.2, false), (110, 100.3, false)],
    );
    let out = sim(rest, Side::Long, &ex);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 100));
    assert_eq!(
        out.legs.last().map(|l| (l.px, l.maker)),
        Some((px(100.1), true))
    );
    // without latency the order arrives right after the trigger: trigger price ≤ order — the order rests (tl=2 as tl=1)
    ex.lat_exit_ms = 0;
    let out = sim(
        with_tail(tl_head(99.0), &[(50, 99.5, false), (60, 100.4, false)]),
        Side::Long,
        &ex,
    );
    assert_eq!((out.kind, out.exit_ms), (ExitKind::Trail, 60));
    assert_eq!(
        out.legs.last().map(|l| (l.px, l.maker)),
        Some((px(100.1), true))
    );
}

#[test]
fn tl_trail_leg_pays_maker_fee_and_no_slippage_in_settle() {
    let base = START_DAY as i64 * DAY_MS;
    let s = Sym::from_cols("T", flat(START_DAY * 1440 + 4000, 100.0), vec![]);
    let ticks: Vec<(i64, f64, bool)> = tl_head(100.05)
        .into_iter()
        .chain([(50, 100.2, false)])
        .map(|(ms, p, bm)| (base + ms, p, bm))
        .collect();
    let out = sim_stream(&mut stream(ticks), base, Side::Long, NATR, &ex_tl(1)).expect("исход");
    assert_eq!(out.kind, ExitKind::Trail);
    let st = settle_tick(&s, Side::Long, &out, NOTIONAL_U, true);
    let maker = |n: f64| n * 1.4 * 0.9 / 1e4;
    assert!(
        (st.gross - 0.5).abs() < 1e-9,
        "500 $ · (100,1 − 100,0) / 100,0: {}",
        st.gross
    );
    let want = fee_taker(500.0) + maker(500.0 * 1.001);
    assert!(
        (st.fees - want).abs() < 1e-9,
        "вход тейкер, выход мейкер: {} против {want}",
        st.fees
    );
}

// ───────────────────────── §13.31: exit «scenario cancelled» (`nx`), stop from the level (`sl`), stop behind the consolidation (`cw`) ─────────────────────────

use super::tick::cons_range;

/// `run_lc` with the consolidation range `rng` = (low, high) in real prices (the frame — by side).
fn run_rng(
    ticks: Vec<(i64, f64, bool)>,
    side: Side,
    ex: &super::params::ExitCfg,
    lp: f64,
    rng: Option<(f64, f64)>,
) -> TickOut {
    let s = side.s();
    // frame: the lower edge of the range = s·(low for a long | high for a short)
    let rng = rng.map(|(lo, hi)| {
        if s > 0 {
            (px(lo), px(hi))
        } else {
            (-px(hi), -px(lo))
        }
    });
    let lc = LevelCtx {
        lp: s * px(lp),
        far: s * px(lp),
        rng,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
    };
    sim_fill(
        &mut stream(ticks),
        1000,
        s * px(100.0),
        side,
        NATR,
        ex,
        FillOpts {
            lc: Some(lc),
            ..FillOpts::default()
        },
    )
}

#[test]
fn stop_redesign_keys_parse_validate_default_off_and_keep_the_params_debug_string() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    let e = &p0.exit;
    assert_eq!(
        (e.nx_m, e.sl_m, e.cs_w, e.cs_lo_m, e.cs_hi_m, e.cs_m_m),
        (0, 0, 0, 0, 0, 0)
    );
    assert!(!e.stop_redesign_opts() && !e.lvl_exit_opts());
    // off — `Debug` of ExitCfg as in the derived one before §13.31 (meta.json byte for byte)
    assert_eq!(
        exit_text(e),
        "ExitCfg { natr_p: 30, n_tp: 8, t_low_m: 1000, t_high_m: 5000, q_pct: 50, be: true, a_m: 2000, r_m: 2000, s_pm: 5000, slip_bps: 1, \
         best_order: false, lat_ms: 0, lat_exit_ms: 0, tp_gamma_m: 1000, tp_kappa_m: 0, natr_src: 0, ent_w_ms: 5, ent_x_bp: 0, ls_m: 0, \
         tx_min: 0, tx_x_pm: 0, rt_f_pm: 0, rt_s: 0, be_mode: 0, e2_pm: 0, sn_m: 0, sg: 0, sb_m: 0, sr_m: 0, sd_m: 0, tj_m: 0, tl: 0 }"
    );
    let (_, p) = parse_variant("x nx=1.5 sl=2 cw=60 cl=2 ch=6 cm=0.5").expect("разбор");
    let e = &p.exit;
    assert_eq!(
        (e.nx_m, e.sl_m, e.cs_w, e.cs_lo_m, e.cs_hi_m, e.cs_m_m),
        (1500, 2000, 60, 2000, 6000, 500)
    );
    assert!(e.stop_redesign_opts() && e.level_opts() && e.lvl_exit_opts());
    let d = exit_text(e);
    assert!(d.ends_with(
        "tl: 0, nx_m: 1500, sl_m: 2000, zs_pm: 0, cs_w: 60, cs_lo_m: 2000, cs_hi_m: 6000, cs_m_m: 500 }"
    ));
    // validation: consolidation keys only together with cw, cl < ch, non-negativity
    assert!(parse_variant("x cl=2 ch=6").is_err());
    assert!(parse_variant("x cm=1").is_err());
    assert!(parse_variant("x cw=60 cl=6 ch=2").is_err());
    assert!(parse_variant("x cw=60").is_err(), "ch > cl обязателен");
    assert!(parse_variant("x nx=-1").is_err());
    assert!(parse_variant("x sl=-1").is_err());
    // the minute engine rejects
    for line in ["x nx=1", "x sl=1", "x cw=60 cl=1 ch=3"] {
        let (_, p) = parse_variant(line).expect("разбор");
        assert!(super::cli::reject_tick_only(&p, line).is_err(), "{line}");
    }
}

#[test]
fn nx_exits_before_touch_when_price_is_x_natr_below_the_level_and_not_after() {
    let mut ex = ex_test();
    ex.nx_m = 1000; // 1 NATR = 0.5 at entry 100; level 100.3 → threshold 99.8
    let t = vec![
        (1100, 99.85, true),
        (1200, 99.81, true),
        (1300, 99.8, true),
        (1400, 90.0, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::NoTouch, 1300));
    assert_eq!(out.kind.name(), "nt");
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.8)));
    // after the touch (a trade ≥ level) the rule does not act: a drop to 99.0 is not NoTouch (hard stop 5 % = 95)
    let t = vec![
        (1100, 100.0, false),
        (1200, 100.3, false),
        (1300, 99.0, true),
        (1400, 98.0, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // off — no exit
    ex.nx_m = 0;
    let t = vec![(1100, 99.0, true), (1200, 98.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // threshold not above the entry: X = 0.25 NATR → 100.3 − 0.125 = 100.175 > e − 1 → threshold = entry price − 1 (e8)
    ex.nx_m = 250;
    let t = vec![(1100, 100.0, false), (1200, 99.99, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::NoTouch, 1200));
    // short mirrored: level 99.7 (floor), entry 100.0; threshold = 99.7 + 0.5 = 100.2
    ex.nx_m = 1000;
    let t = vec![
        (1100, 100.1, false),
        (1200, 100.2, false),
        (1300, 101.0, false),
    ];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::NoTouch, 1200));
}

#[test]
fn tu_key_parses_validates_defaults_off_and_keeps_the_params_debug_string() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    assert_eq!(p0.exit.tu_min, 0);
    assert!(!p0.exit.level_opts() && !p0.exit.lvl_exit_opts());
    // off — `Debug` of ExitCfg without the field `tu_min` (meta.json of the base byte for byte)
    assert!(!exit_text(&p0.exit).contains("tu_min"));
    let (_, p) = parse_variant("x tu=30").expect("разбор");
    assert_eq!(p.exit.tu_min, 30);
    assert!(p.exit.level_opts() && p.exit.lvl_exit_opts());
    assert!(exit_text(&p.exit).ends_with("tl: 0, tu_min: 30 }"));
    let (_, p) = parse_variant("x nx=1 tu=15").expect("разбор");
    assert!(exit_text(&p.exit).ends_with("cs_m_m: 0, tu_min: 15 }"));
    assert!(parse_variant("x tu=-1").is_err());
    let (_, p) = parse_variant("x tu=60").expect("разбор");
    assert!(
        super::cli::reject_tick_only(&p, "x tu=60").is_err(),
        "минутный движок отвергает"
    );
}

#[test]
fn tu_exits_at_first_trade_t_minutes_after_entry_while_level_untouched_and_not_after_touch() {
    let mut ex = ex_test();
    ex.tu_min = 1; // entry 1000 ms → deadline 61 000 ms; level 100.3
    let t = vec![
        (30_000, 100.1, true),
        (60_999, 100.2, true),
        (61_000, 100.05, true),
        (62_000, 90.0, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::TimeNoTouch, 61_000));
    assert_eq!(out.kind.name(), "tu");
    // the first trade after the deadline (the deadline passed between trades) — exit on it
    let t = vec![(30_000, 100.1, true), (90_000, 100.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::TimeNoTouch, 90_000));
    // touch before the deadline (a trade ≥ level) — the rule does not act
    let t = vec![
        (30_000, 100.3, false),
        (61_000, 100.0, true),
        (120_000, 99.9, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // a touch by a trade exactly at the deadline — the touch is counted before the deadline check
    let t = vec![(61_000, 100.3, false), (62_000, 100.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // the hard stop before the deadline triggers as before
    let t = vec![(30_000, 94.0, true), (61_000, 100.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::HardStop);
    // off — no exit
    ex.tu_min = 0;
    let t = vec![(30_000, 100.1, true), (90_000, 100.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
    // short mirrored: level 99.7 (floor), entry 100.0
    ex.tu_min = 1;
    let t = vec![
        (30_000, 99.8, false),
        (61_000, 99.9, false),
        (62_000, 99.0, false),
    ];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::TimeNoTouch, 61_000));
    let t = vec![(30_000, 99.7, true), (61_000, 99.9, false)];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!(out.kind, ExitKind::Forced);
    // together with `nx`: whichever is earlier is the exit
    ex.nx_m = 1000; // threshold 99.8
    let t = vec![(30_000, 99.8, true), (61_000, 100.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::NoTouch, 30_000));
}

#[test]
fn sl_is_level_minus_k_natr_capped_by_hard_stop_and_works_after_touch() {
    let mut ex = ex_test();
    ex.sl_m = 1500; // 1.5 NATR = 0.75: level 100.3 → stop 99.55
    let t = vec![
        (1100, 99.6, true),
        (1200, 99.56, true),
        (1300, 99.55, true),
        (1400, 90.0, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.55)));
    // the stop also acts after the touch of the level
    let t = vec![
        (1100, 100.0, false),
        (1200, 100.3, false),
        (1300, 99.6, true),
        (1400, 99.5, true),
    ];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1400));
    // the hard stop 5 % remains the cap: k = 40 NATR → 20 → stop 80.3, but not lower than 95
    ex.sl_m = 40_000;
    let t = vec![(1100, 95.01, true), (1200, 95.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // the stop not above entry − 1: k = 0.25 → 100.3 − 0.125 = 100.175 → stop = e − 1
    ex.sl_m = 250;
    let t = vec![(1100, 100.0, false), (1200, 99.99, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // short mirrored: level 99.7, k = 1.5 → stop 99.7 + 0.75 = 100.45
    ex.sl_m = 1500;
    let t = vec![(1100, 100.4, false), (1200, 100.45, false)];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(100.45)));
    // off — hard stop 5 % (in the test the exit is only by stream data: Forced)
    ex.sl_m = 0;
    let t = vec![(1100, 99.0, true), (1200, 98.0, true)];
    let out = run_lc(t, Side::Long, &ex, 100.3, 99.9);
    assert_eq!(out.kind, ExitKind::Forced);
}

#[test]
fn cs_stop_is_beyond_range_low_when_width_in_band_else_falls_back_to_sl() {
    let mut ex = ex_test();
    ex.cs_w = 60;
    ex.cs_lo_m = 1000; // width ≥ 1 NATR = 0.5
    ex.cs_hi_m = 3000; // ≤ 3 NATR = 1,5
    ex.cs_m_m = 500; // offset 0.5 NATR = 0.25
    ex.sl_m = 2000; // fallback stop 100.3 − 1.0 = 99.3
                    // range 99.4–100.0 (width 0.6 ∈ [0.5; 1.5]) → stop 99.4 − 0.25 = 99.15
    let t = vec![(1100, 99.2, true), (1200, 99.16, true), (1300, 99.15, true)];
    let out = run_rng(t, Side::Long, &ex, 100.3, Some((99.4, 100.0)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.15)));
    // narrow range (width 0.2 < 0.5) → fallback stop 99.3
    let t = vec![(1100, 99.31, true), (1200, 99.3, true)];
    let out = run_rng(t, Side::Long, &ex, 100.3, Some((99.8, 100.0)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // wide range (width 2.0 > 1.5) → fallback stop
    let t = vec![(1100, 99.31, true), (1200, 99.3, true)];
    let out = run_rng(t, Side::Long, &ex, 100.3, Some((98.0, 100.0)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // no range (little data) → fallback stop
    let t = vec![(1100, 99.31, true), (1200, 99.3, true)];
    let out = run_rng(t, Side::Long, &ex, 100.3, None);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // tolerance bounds are included: width exactly 0.5 and exactly 1.5
    for (lo, hi) in [(99.5, 100.0), (98.5, 100.0)] {
        let stop = lo - 0.25;
        let t = vec![(1100, stop + 0.01, true), (1200, stop, true)];
        let out = run_rng(t, Side::Long, &ex, 100.3, Some((lo, hi)));
        assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200), "{lo}");
    }
    // stop beyond the edge not above entry − 1: the edge is above the entry (the price left the range downward) → stop = e − 1
    let t = vec![(1100, 100.0, false), (1200, 99.99, true)];
    let out = run_rng(t, Side::Long, &ex, 100.3, Some((100.3, 100.8)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    // short mirrored: range 100.0–100.6 (frame: lower edge = −100.6), stop = 100.6 + 0.25 = 100.85
    let t = vec![(1100, 100.8, false), (1200, 100.85, false)];
    let out = run_rng(t, Side::Short, &ex, 99.7, Some((100.0, 100.6)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(100.85)));
}

#[test]
fn cons_range_is_causal_skips_holes_and_needs_half_the_window() {
    let mut c = flat(5000, 100.0);
    for m in 4000..4060 {
        set(&mut c, m, 100.0, 100.2, 99.8, 100.0);
    }
    set(&mut c, 4010, 100.0, 100.5, 99.5, 100.0);
    set(&mut c, 4060, 100.0, 120.0, 80.0, 100.0); // signal minute — not read
    let s = sym(c);
    let (lo, hi) = cons_range(&s, 1, 4060, 60).expect("диапазон");
    assert_eq!((lo, hi), (px(99.5), px(100.5)));
    // short: the frame — negative prices, lo = −max(high), hi = −min(low)
    let (lo, hi) = cons_range(&s, -1, 4060, 60).expect("диапазон");
    assert_eq!((lo, hi), (-px(100.5), -px(99.5)));
    // shorter window: minutes 4040…4059 — without the outlier 4010
    let (lo, hi) = cons_range(&s, 1, 4060, 20).expect("диапазон");
    assert_eq!((lo, hi), (px(99.8), px(100.2)));
    // holes: 29 of 60 minutes with data — no range; 30 — there is one
    let mut c = Cols::new();
    for m in 4000..4029 {
        set(&mut c, m, 100.0, 100.2, 99.8, 100.0);
    }
    assert!(cons_range(&sym(c.clone()), 1, 4060, 60).is_none());
    set(&mut c, 4029, 100.0, 100.2, 99.8, 100.0);
    assert!(cons_range(&sym(c), 1, 4060, 60).is_some());
    // off
    assert!(cons_range(&s, 1, 4060, 0).is_none());
}

// ───────────────────────────── TK-660: entry on confirmation E(k), option `ek` ─────────────────────────────

impl E2World {
    /// `run_tick` with `ek` for signals `(смещение, индекс сделки сигнала, уровень)` on one trade stream of coin `TEST` (long).
    fn run_ek(
        &self,
        ex: &super::params::ExitCfg,
        ticks: &[(i64, f64, bool)],
        sigs: &[(i64, u32, u32)],
        ek: i64,
    ) -> super::tick::TickResult {
        let v: Vec<Tick> = ticks
            .iter()
            .map(|&(off, price, bm)| Tick::new(px(price), (self.base + off) as u32, bm))
            .collect();
        let mut m = HashMap::new();
        m.insert(("TEST".to_string(), self.t1 / 1440), Arc::new(v));
        let src = MemSrc(m);
        let sgs: Vec<TSig> = sigs
            .iter()
            .map(|&(off, idx, level)| TSig {
                ms: self.abs(off),
                sym: 0,
                level,
                dist: 0,
                t: self.t1 as u32,
                day: (self.t1 / 1440) as u16,
                idx,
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
            })
            .collect();
        super::tick::run_tick(
            &self.syms,
            &sgs,
            Side::Long,
            ex,
            &self.port,
            &src,
            RunOpts {
                ek,
                ..RunOpts::default()
            },
        )
    }
}

fn ek_ex(w: &E2World) -> super::params::ExitCfg {
    let mut ex = w.ex.clone();
    ex.e2_pm = 0;
    ex
}

#[test]
fn ek_enters_at_market_after_the_tape_moves_k_bp_from_the_reference_and_exits_run_from_the_fill() {
    let w = e2_world();
    let mut ex = ek_ex(&w);
    ex.slip_bps = 1;
    let scen = [
        (0, 99.60, false),
        (10_000, 99.70, false), // signal; anchor 99.70 (buyer trade ≤ signal + 4 ms)
        (20_000, 99.79, false), // +9 bp — too little
        (30_000, 99.80, false), // ≥ 99.70·(1 + 10/10⁴) = 99.7997 → trigger, entry by the tape at 30 004
        (40_000, 85.0, true),
    ];
    let r = w.run_ek(&ex, &scen, &[(10_000, 1, 0)], 10);
    assert_eq!((r.trades.len(), r.ek), (1, [1, 0, 0, 0, 0]));
    let t = &r.trades[0];
    assert_eq!(t.entry_ms, w.abs(30_004));
    assert_eq!(t.entry_px, px(99.80) + px(99.80) / 10_000, "99,80 + 1 бп");
    assert_eq!((t.kind, t.exit_ms), (ExitKind::HardStop, w.abs(40_000)));
    // ek = 0 — the former path: entry at the signal, the same result as `run_tick`
    let r0 = w.run_ek(&ex, &scen, &[(10_000, 1, 0)], 0);
    let mut w0 = e2_world();
    w0.ex = ex.clone();
    let rb = w0.run(&scen);
    assert_eq!(r0.trades[0].entry_ms, w.abs(10_004));
    assert_eq!(format!("{:?}", r0.trades), format!("{:?}", rb.trades));
    assert_eq!((r0.ek, r0.rej, r0.lot2), (rb.ek, rb.rej, rb.lot2));
    assert_eq!(r0.daily, rb.daily);
}

#[test]
fn ek_trigger_at_or_beyond_the_level_or_no_trigger_in_60_min_cancels_and_stale_fill_is_rejected() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let sig = [(10_000, 1, 0)];
    // trigger on a trade ≥ level — the order is cancelled
    let r = w.run_ek(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (20_000, 100.0, false),
        ],
        &sig,
        10,
    );
    assert!(r.trades.is_empty());
    assert_eq!((r.ek, r.rej[5], r.rej[0]), ([0, 0, 1, 0, 0], 1, 0));
    assert_eq!(r.entry_rej[0].3, EntryRej::Touched);
    // no trigger within 60 min: a trade later than `сигнал + lat + 60 мин` does not fill
    let late = 10_004 + super::tick::EK_EXPIRY_MS + 1;
    let r = w.run_ek(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (late, 99.9, false),
        ],
        &sig,
        10,
    );
    assert!(r.trades.is_empty());
    assert_eq!(r.ek, [0, 1, 0, 0, 0]);
    assert_eq!(r.entry_rej[0].3, EntryRej::Unfilled);
    // triggered on a seller's trade, there is no buyer trade within W = 100 ms before `ms + lat` — entry rejection (as §13.16)
    let r = w.run_ek(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (30_000, 99.85, true),
        ],
        &sig,
        10,
    );
    assert!(r.trades.is_empty());
    assert_eq!(r.ek, [0, 0, 0, 1, 0]);
    assert_eq!(r.entry_rej[0].3, EntryRej::Stale);
    // anchor rejection (no buyer trade ≤ signal + lat within W) — there is no order, the E(k) counters are empty
    let r = w.run_ek(&ex, &[(0, 99.6, true), (10_000, 99.70, true)], &sig, 10);
    assert_eq!((r.ek, r.entry_rej[0].3), ([0; 5], EntryRej::Stale));
}

#[test]
fn ek_live_order_holds_the_coin_until_cancelled_without_pauses() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let mut port = w.port.clone();
    port.cool_min = 30;
    let w = E2World { port, ..w };
    // signal 1 (level 0): the order lives until 10 004 + 60 min and is cancelled; signal 2 (level 1) after 10 min — the coin is occupied by the order;
    // signal 3 (level 2) after the cancellation — accepted, without the coin pause `c` (cancelling an order is not a position exit)
    let after = 10_004 + super::tick::EK_EXPIRY_MS + 1_000;
    let scen = [
        (0, 99.6, false),
        (10_000, 99.70, false),
        (610_000, 99.70, false),
        (after, 99.50, false),
        (after + 10_000, 99.70, false),
        (after + 20_000, 85.0, true),
    ];
    let sigs = [(10_000, 1, 0), (610_000, 2, 1), (after, 3, 2)];
    let r = w.run_ek(&ex, &scen, &sigs, 10);
    assert_eq!(r.ek, [1, 1, 0, 0, 0]);
    assert_eq!(r.rej[1], 1, "сигнал 2 — монета занята живым приказом");
    assert_eq!(r.trades.len(), 1);
    assert_eq!(
        (r.trades[0].level, r.trades[0].entry_ms),
        (2, w.abs(after + 10_004))
    );
    // without E(k) signal 1 enters at the signal
    let r0 = w.run_ek(&ex, &scen, &sigs[..1], 0);
    assert_eq!(r0.trades[0].entry_ms, w.abs(10_004));
}

#[test]
fn ek_short_confirms_on_a_fall_of_k_bp_in_the_mirror_frame() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let day = w.t1 / 1440;
    let ticks: Vec<Tick> = [
        (0, 100.40, true),
        (10_000, 100.30, true), // short signal: anchor — seller trade 100.30
        (20_000, 100.21, true), // −9 bp — too little
        (30_000, 100.19, true), // ≤ 100.30·(1 − 10/10⁴) = 100.1997 → trigger
    ]
    .iter()
    .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
    .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), day), Arc::new(ticks));
    let src = MemSrc(m);
    let sg = TSig {
        ms: w.abs(10_000),
        sym: 0,
        level: 0,
        dist: 0,
        t: w.t1 as u32,
        day: day as u16,
        idx: 1,
        lp: -px(100.0),
        far: -px(100.1),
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
    let (d, end) = super::tick::ek_decision(&src, &w.syms[0], Side::Short, &sg, &ex, 10);
    assert_eq!(
        (d, end),
        (
            EntryDec::Fill {
                ms: w.abs(30_004),
                p0: -px(100.19)
            },
            Some(w.abs(30_004))
        )
    );
    // k = 11 bp: threshold 100.1897 — 100.19 is too little, the order did not trigger
    let (d, _) = super::tick::ek_decision(&src, &w.syms[0], Side::Short, &sg, &ex, 11);
    assert_eq!(d, EntryDec::Reject(EntryRej::Unfilled));
}

#[test]
fn ek_key_parses_validates_and_keeps_the_params_debug_string_at_ek0() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    assert_eq!(p0.ek, 0);
    assert_eq!(parse_variant("x ew=5 ek=15").expect("разбор").1.ek, 15);
    assert!(parse_variant("x ek=10").is_err(), "ek требует ew");
    assert!(parse_variant("x ew=5 ek=-1").is_err());
    assert!(
        parse_variant("x ew=5 ek=10 mk=1").is_err(),
        "ek несовместим с mk"
    );
    let d = fingerprint(&p0);
    assert!(!d.contains("ek: "));
    let (_, p1) = parse_variant("x ew=5 ek=10").expect("разбор");
    assert!(fingerprint(&p1).ends_with(", ek: 10 }"));
    assert!(super::cli::reject_tick_only(&p1, "x").is_err());
}

#[test]
fn ek_order_with_threshold_at_or_beyond_the_level_is_not_placed_and_holds_nothing() {
    let w = e2_world();
    let ex = ek_ex(&w);
    // anchor 99.70: k = 31 — threshold 100.009 ≥ level 100 — the order is not placed; k = 30 — threshold 99.9991 < 100 — placed
    let scen = [
        (0, 99.6, false),
        (10_000, 99.70, false),
        (20_000, 99.70, false),
        (30_000, 99.9995, false),
        (40_000, 85.0, true),
    ];
    let sigs = [(10_000, 1, 0), (20_000, 2, 1)];
    let r = w.run_ek(&ex, &scen, &sigs, 31);
    assert_eq!(r.ek, [0, 0, 0, 0, 2], "оба сигнала — приказ не поставлен");
    assert_eq!(r.rej[1], 0, "не поставленный приказ монету не держит");
    assert_eq!(r.entry_rej[0].3, EntryRej::NoRoom);
    // k = 30: signal 1 places the order, signal 2 — the coin is occupied; trigger at 99.9995 < 100
    let r = w.run_ek(&ex, &scen, &sigs, 30);
    assert_eq!((r.ek, r.rej[1]), ([1, 0, 0, 0, 0], 1));
    assert_eq!(r.trades[0].entry_ms, w.abs(30_004));
}

#[test]
fn ek_trade_at_the_level_cancels_before_the_threshold_test() {
    let w = e2_world();
    let ex = ek_ex(&w);
    // threshold 99.7997; the first trade after the signal is exactly at the level 100: cancellation, not a trigger
    let r = w.run_ek(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (20_000, 100.0, true),
            (30_000, 99.85, false),
        ],
        &[(10_000, 1, 0)],
        10,
    );
    assert!(r.trades.is_empty());
    assert_eq!(r.ek, [0, 0, 1, 0, 0]);
}

// ───────────────────────────── TK-669: keys `xb` / `fg` / `tpp` / `trp`, exit `takes` ─────────────────────────────

impl E2World {
    /// `run_tick` with `xb` for signals `(смещение, индекс сделки сигнала, уровень)` on one trade stream of coin `TEST` (long).
    fn run_xb(
        &self,
        ex: &super::params::ExitCfg,
        ticks: &[(i64, f64, bool)],
        sigs: &[(i64, u32, u32)],
        xb: i64,
    ) -> super::tick::TickResult {
        let v: Vec<Tick> = ticks
            .iter()
            .map(|&(off, price, bm)| Tick::new(px(price), (self.base + off) as u32, bm))
            .collect();
        let mut m = HashMap::new();
        m.insert(("TEST".to_string(), self.t1 / 1440), Arc::new(v));
        let src = MemSrc(m);
        let sgs: Vec<TSig> = sigs
            .iter()
            .map(|&(off, idx, level)| TSig {
                ms: self.abs(off),
                sym: 0,
                level,
                dist: 0,
                t: self.t1 as u32,
                day: (self.t1 / 1440) as u16,
                idx,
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
            })
            .collect();
        super::tick::run_tick(
            &self.syms,
            &sgs,
            Side::Long,
            ex,
            &self.port,
            &src,
            RunOpts {
                xb,
                ..RunOpts::default()
            },
        )
    }

    /// Threshold `xb` (price, long) by the formula `lp + lp·NATR·X/10³` for the level 100.0 at the signal minute of the world.
    fn xb_thr(&self, ex: &super::params::ExitCfg, xb_m: i64) -> f64 {
        let natr = exit_natr(&self.syms[0], ex, self.t1);
        assert!(natr > 0);
        let lp = px(100.0);
        let thr = lp
            + (i128::from(lp) * i128::from(natr) * i128::from(xb_m) / (i128::from(SCALE) * 1000))
                as i64;
        thr as f64 / 1e8
    }
}

#[test]
fn xb_enters_beyond_the_level_on_the_first_trade_at_the_threshold_without_the_beyond_check() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let thr = w.xb_thr(&ex, 400);
    assert!(thr > 100.0 && thr < 100.5, "порог за уровнем: {thr}");
    let hit = thr + 0.005;
    let scen = [
        (0, 99.60, false),
        (10_000, 99.70, false), // signal; anchor — buyer trade ≤ signal + 4 ms
        (20_000, thr - 0.005, false), // level passed, no threshold
        (30_000, hit, false), // threshold → entry by the tape at 30 004 at the price of this trade (ex = 0: beyond the level — not a rejection)
        (40_000, 85.0, true),
    ];
    let r = w.run_xb(&ex, &scen, &[(10_000, 1, 0)], 400);
    assert_eq!((r.trades.len(), r.xb), (1, [1, 0, 0]));
    let t = &r.trades[0];
    assert_eq!(t.entry_ms, w.abs(30_004));
    assert_eq!(t.entry_px, px(hit), "slip = 0 в ex_test; цена выше уровня");
    assert_eq!((t.kind, t.exit_ms), (ExitKind::HardStop, w.abs(40_000)));
    // xb = 0 — the former path byte for byte: entry at the signal, the same result as `run_tick`
    let r0 = w.run_xb(&ex, &scen, &[(10_000, 1, 0)], 0);
    let mut w0 = e2_world();
    w0.ex = ex.clone();
    let rb = w0.run(&scen);
    assert_eq!(r0.trades[0].entry_ms, w.abs(10_004));
    assert_eq!(format!("{:?}", r0.trades), format!("{:?}", rb.trades));
    assert_eq!((r0.xb, r0.ek, r0.rej), ([0; 3], rb.ek, rb.rej));
    assert_eq!(r0.daily, rb.daily);
}

#[test]
fn xb_expiry_stale_fill_and_reference_rejection_are_counted_and_listed() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let thr = w.xb_thr(&ex, 400);
    let sig = [(10_000, 1, 0)];
    // no trigger within 60 min: a trade later than `сигнал + lat + 60 мин` does not fill
    let late = 10_004 + super::tick::EK_EXPIRY_MS + 1;
    let r = w.run_xb(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (late, thr + 0.1, false),
        ],
        &sig,
        400,
    );
    assert!(r.trades.is_empty());
    assert_eq!((r.xb, r.rej[5]), ([0, 1, 0], 1));
    assert_eq!(r.entry_rej[0].3, EntryRej::Unfilled);
    // triggered on a seller's trade, there is no buyer trade within W = 100 ms before `ms + lat` — entry rejection (as §13.16)
    let r = w.run_xb(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (30_000, thr + 0.01, true),
        ],
        &sig,
        400,
    );
    assert!(r.trades.is_empty());
    assert_eq!(r.xb, [0, 0, 1]);
    assert_eq!(r.entry_rej[0].3, EntryRej::Stale);
    // anchor rejection (no buyer trade ≤ signal + lat within W) — there is no order, the xb counters are empty
    let r = w.run_xb(&ex, &[(0, 99.6, true), (10_000, 99.70, true)], &sig, 400);
    assert_eq!((r.xb, r.entry_rej[0].3), ([0; 3], EntryRej::Stale));
    // a trade at the level does not cancel the order (unlike ek): the threshold is above the level, the fill — on the first trade at the threshold
    let r = w.run_xb(
        &ex,
        &[
            (0, 99.6, false),
            (10_000, 99.70, false),
            (20_000, 100.0, true),
            (30_000, thr + 0.01, false),
        ],
        &sig,
        400,
    );
    assert_eq!((r.trades.len(), r.xb), (1, [1, 0, 0]));
}

#[test]
fn xb_live_order_holds_the_coin_until_expiry_without_pauses_and_the_level_is_not_consumed() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let thr = w.xb_thr(&ex, 400);
    let mut port = w.port.clone();
    port.cool_min = 30;
    let w = E2World { port, ..w };
    // signal 1 (level 0): the order lives 60 min and is cancelled; signal 2 (level 1) after 10 min — the coin is occupied by the order;
    // signal 3 (level 2) after the cancellation — accepted, without the coin pause `c` (cancelling an order is not a position exit)
    let after = 10_004 + super::tick::EK_EXPIRY_MS + 1_000;
    let scen = [
        (0, 99.6, false),
        (10_000, 99.70, false),
        (610_000, 99.70, false),
        (after, 99.50, false),
        (after + 10_000, 99.70, false),
        (after + 20_000, thr + 0.01, false),
        (after + 30_000, 85.0, true),
    ];
    let sigs = [(10_000, 1, 0), (610_000, 2, 1), (after, 3, 2)];
    let r = w.run_xb(&ex, &scen, &sigs, 400);
    assert_eq!(r.xb, [1, 1, 0]);
    assert_eq!(r.rej[1], 1, "сигнал 2 — монета занята живым приказом");
    assert_eq!(r.rej[0], 0, "снятый приказ уровень не расходует");
    assert_eq!(r.trades.len(), 1);
    assert_eq!(
        (r.trades[0].level, r.trades[0].entry_ms),
        (2, w.abs(after + 20_004))
    );
}

#[test]
fn xb_short_fires_on_a_fall_to_the_threshold_below_the_floor_in_the_mirror_frame() {
    let w = e2_world();
    let ex = ek_ex(&w);
    let thr = w.xb_thr(&ex, 400); // mirrored: the price threshold — 100.0 − (thr − 100.0)
    let below = 100.0 - (thr - 100.0);
    let day = w.t1 / 1440;
    let ticks: Vec<Tick> = [
        (0, 100.40, true),
        (10_000, 100.30, true), // short signal: anchor — seller trade 100.30
        (20_000, below + 0.005, true), // below the floor, but above the threshold — too little
        (30_000, below - 0.005, true), // ≤ threshold → trigger
    ]
    .iter()
    .map(|&(off, price, bm)| Tick::new(px(price), (w.base + off) as u32, bm))
    .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), day), Arc::new(ticks));
    let src = MemSrc(m);
    let sg = TSig {
        ms: w.abs(10_000),
        sym: 0,
        level: 0,
        dist: 0,
        t: w.t1 as u32,
        day: day as u16,
        idx: 1,
        lp: -px(100.0),
        far: -px(100.1),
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
    let natr = exit_natr(&w.syms[0], &ex, w.t1);
    let (d, end) = xb_decision(&src, &w.syms[0], Side::Short, &sg, &ex, natr, 400);
    assert_eq!(
        (d, end),
        (
            EntryDec::Fill {
                ms: w.abs(30_004),
                p0: -px(below - 0.005)
            },
            Some(w.abs(30_004))
        )
    );
}

#[test]
fn xb_key_parses_validates_and_keeps_the_params_debug_string_at_xb0() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    assert_eq!(
        (p0.xb, p0.sig.fg_m, p0.exit.tpp, p0.exit.trp),
        (0, 0, false, false)
    );
    assert_eq!(parse_variant("x ew=5 xb=0.4").expect("разбор").1.xb, 400);
    assert!(parse_variant("x xb=0.4").is_err(), "xb требует ew");
    assert!(parse_variant("x ew=5 xb=-1").is_err());
    assert!(
        parse_variant("x ew=5 xb=0.4 ek=10").is_err(),
        "xb несовместим с ek"
    );
    assert!(
        parse_variant("x ew=5 xb=0.4 mk=1").is_err(),
        "xb несовместим с mk"
    );
    assert!(
        parse_variant("x ew=5 xb=0.4 e2=0.05").is_err(),
        "xb несовместим с e2"
    );
    assert!(parse_variant("x ew=5 xb=0.4 e2=0").is_ok());
    let d = fingerprint(&p0);
    assert!(!d.contains("xb: ") && !d.contains("fg_m") && !d.contains("tpp") && !d.contains("trp"));
    let (_, p1) = parse_variant("x ew=5 xb=0.4").expect("разбор");
    assert!(fingerprint(&p1).ends_with(", xb: 400 }"));
    assert!(super::cli::reject_tick_only(&p1, "x").is_err());
}

/// World `fg` (long, level 100.025): volatile prelude (NATR ≫ 0), pierce minute `A = BORN + 50` with candle `a`, `keep` minutes in the entry zone
/// without a pullback past threshold `fg`, pullback minute `R` (low `back` above the threshold — `back < 0` deeper than the threshold) and three minutes in the zone after it; then — holes.
fn fg_world(p: &Params, a: (f64, f64, f64, f64), keep: usize, back: f64) -> (Cols, usize, usize) {
    let thr_at = |c: &Cols, t: usize| -> f64 {
        let s = sym(c.clone());
        let nv = i64::from(s.natr_for(p.sig.natr_p).expect("NATR")[t - 1]);
        let lp = px(100.025);
        (lp - (i128::from(lp) * i128::from(nv) * i128::from(p.sig.fg_m)
            / (i128::from(SCALE) * 1000)) as i64) as f64
            / 1e8
    };
    let mut c = level_world();
    for m in BORN + 1..BORN + 49 {
        set(&mut c, m, 95.0, 96.0, 94.0, 95.0);
    }
    let a_min = BORN + 50;
    set(&mut c, a_min, a.0, a.1, a.2, a.3);
    for i in 1..=keep {
        let m = a_min + i;
        assert!(
            thr_at(&c, m) < 99.85,
            "порог отката ниже low «неоткатных» минут"
        );
        set(&mut c, m, 99.95, 99.98, 99.90, 99.95);
    }
    let r_min = a_min + keep + 1;
    let low = thr_at(&c, r_min) + back;
    assert!(low < 99.95 && low > 50.0);
    set(&mut c, r_min, 99.95, 99.98, low, 99.95);
    for i in 1..=3 {
        set(&mut c, r_min + i, 99.95, 99.98, 99.90, 99.95);
    }
    // then — holes in the data (minutes are skipped): a flat world 90.0 would have lifted the suspension and distorted the counters
    for m in r_min + 4..c.o.len() {
        (c.o[m], c.h[m], c.l[m], c.c[m]) = (0, 0, 0, 0);
    }
    (c, a_min, r_min)
}

fn fg_cands(c: Cols, p: &Params, side: Side) -> (Vec<usize>, [u64; 4]) {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, side);
    let (cs, fgc) = cands_fg(&s, &lv, &p.sig, side);
    (cs.iter().map(|c| c.t as usize).collect(), fgc)
}

/// Candidates of one job with `fg` counters (`candidates_group` on a group of one job).
fn cands_fg(
    s: &Sym,
    lv: &[super::levels::Level],
    cfg: &super::params::SigCfg,
    side: Side,
) -> (Vec<super::tick::Cand>, [u64; 4]) {
    let (mut outs, mut fg) = ([Vec::new()], [[0u64; 4]]);
    candidates_group(s, lv, &[cfg], side, &mut outs, &mut fg, CandOpts::default());
    let [o] = outs;
    (o, fg[0])
}

fn fg_params(fg_m: i64) -> Params {
    let mut p = lv_params();
    p.sig.ban = false;
    p.sig.pb = false;
    p.sig.lv.pk = true;
    p.sig.fg_m = fg_m;
    p
}

const FG_PIERCE: (f64, f64, f64, f64) = (99.85, 100.30, 99.84, 100.10);

#[test]
fn fg_pierce_suspends_the_level_and_a_pullback_of_x_natr_after_it_resumes_the_signals() {
    let p = fg_params(500);
    let (c, a, r) = fg_world(&p, FG_PIERCE, 4, -0.5);
    // fg = 0: a pierce kills forever (pk), as before
    let off = fg_params(0);
    assert_eq!(fg_cands(c.clone(), &off, Side::Long), (vec![a], [0; 4]));
    // fg = 0.5: pullback minute R and the suspension minutes give no candidates; from the one after R — again; counters [pk, pb, ban, lifted]
    assert_eq!(
        fg_cands(c.clone(), &p, Side::Long),
        (vec![a, r + 1, r + 2, r + 3], [1, 0, 0, 1])
    );
    // short — mirrored
    let m = mirror(&c, 200.0);
    assert_eq!(
        fg_cands(m, &p, Side::Short),
        (vec![a, r + 1, r + 2, r + 3], [1, 0, 0, 1])
    );
    // a pullback shallower than the threshold — the suspension holds
    let (c2, a2, _) = fg_world(&p, FG_PIERCE, 4, 0.6);
    assert_eq!(
        fg_cands(c2.clone(), &p, Side::Long),
        (vec![a2], [1, 0, 0, 0])
    );
    assert_eq!(
        fg_cands(mirror(&c2, 200.0), &p, Side::Short),
        (vec![a2], [1, 0, 0, 0])
    );
}

#[test]
fn fg_release_needs_a_minute_strictly_after_the_suspension_and_a_deeper_x_needs_a_deeper_pullback()
{
    let p = fg_params(500);
    // a deep low already at the pierce minute A — does not lift (a minute strictly after is needed); lifting — at R
    let (c, a, r) = fg_world(&p, (99.85, 100.30, 60.0, 100.10), 3, -0.5);
    let (cands, fgc) = fg_cands(c, &p, Side::Long);
    assert_eq!(cands, vec![a, r + 1, r + 2, r + 3]);
    assert_eq!(
        fgc,
        [1, 0, 0, 1],
        "A: приостановка, откат на той же минуте не снимает"
    );
    // fg = 2 against 0.5: a deeper threshold — the same pullback (0.5 below the threshold 0.5) does not reach threshold 2
    let (c, a, _) = fg_world(&p, FG_PIERCE, 4, -0.5);
    let mut deep = p.clone();
    deep.sig.fg_m = 2000;
    let (cands, fgc) = fg_cands(c, &deep, Side::Long);
    assert_eq!(cands, vec![a], "порог 2 NATR глубже отката");
    assert_eq!(fgc, [1, 0, 0, 0]);
}

#[test]
fn fg_counts_the_first_source_in_code_order_ban_then_pk_then_pb() {
    // only pb: high 0.005 % above the level
    let mut p = fg_params(500);
    p.sig.lv.pk = false;
    p.sig.pb = true;
    let (c, a, r) = fg_world(&p, (99.85, 100.03, 99.84, 99.95), 4, -0.5);
    assert_eq!(
        fg_cands(c, &p, Side::Long),
        (vec![a, r + 1, r + 2, r + 3], [0, 1, 0, 1])
    );
    // only ban: crossing and return deeper than f
    let mut p = fg_params(500);
    p.sig.lv.pk = false;
    p.sig.ban = true;
    let (c, a, r) = fg_world(&p, (100.0, 100.20, 99.80, 99.85), 4, -0.5);
    assert_eq!(
        fg_cands(c, &p, Side::Long),
        (vec![a, r + 1, r + 2, r + 3], [0, 0, 1, 1])
    );
    // all three on one minute: the source is ban (the first in code order), one suspension
    let mut p = fg_params(500);
    p.sig.pb = true;
    p.sig.ban = true;
    let (c, a, r) = fg_world(&p, (100.0, 100.30, 99.80, 99.85), 4, -0.5);
    assert_eq!(
        fg_cands(c, &p, Side::Long),
        (vec![a, r + 1, r + 2, r + 3], [0, 0, 1, 1])
    );
}

#[test]
fn fg_a_release_minute_that_pierces_again_suspends_anew_and_counters_reach_tick_ctr() {
    let p = fg_params(500);
    let (mut c, a, r) = fg_world(&p, FG_PIERCE, 4, -0.5);
    // pullback minute R itself breaks the level above τ: lifting, and at once a new suspension (counters 2 / 1), no candidates after it
    let lo = c.l[r] as f64 / 1e8;
    set(&mut c, r, 99.95, 100.30, lo, 100.10);
    assert_eq!(fg_cands(c.clone(), &p, Side::Long), (vec![a], [2, 0, 0, 1]));
    // the counters reach `TickCtr` via `signals_for_coin` (a day without trades — candidates are counted before the day is read)
    let s = sym(c);
    let src = MemSrc(HashMap::new());
    let jobs = vec![(p.sig.clone(), Side::Long)];
    let mut outs = vec![Vec::new()];
    let mut ctrs = vec![TickCtr::default()];
    signals_for_coin(&s, 0, &jobs, &src, &mut outs, &mut ctrs);
    assert_eq!(ctrs[0].fg, [2, 0, 0, 1]);
    let mut sum = TickCtr::default();
    sum.add(&ctrs[0]);
    sum.add(&ctrs[0]);
    assert_eq!(sum.fg, [4, 0, 0, 2]);
}

#[test]
fn fg_key_parses_validates_and_stays_out_of_the_signal_cache_key_and_debug_string_when_off() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    assert_eq!(p0.sig.fg_m, 0);
    let (_, p) = parse_variant("x fg=0.5").expect("разбор");
    assert_eq!(p.sig.fg_m, 500);
    assert!(parse_variant("x fg=-1").is_err());
    assert!(!sig_text(&p0.sig).contains("fg_m"));
    assert!(sig_text(&p.sig).ends_with(", fg_m: 500 }"));
    // signal cache key: at fg = 0 the text does not change, at fg ≠ 0 it contains the value
    assert!(!super::sigcache::cfg_key_text(&p0.sig).contains("fg_m"));
    assert!(super::sigcache::cfg_key_text(&p.sig).contains("fg_m=500"));
    assert!(super::cli::reject_tick_only(&p, "x").is_err());
}

fn v11_exit() -> super::params::ExitCfg {
    let mut ex = ex_test();
    ex.tpp = true;
    ex.trp = true;
    ex.n_tp = 2;
    ex.t_low_m = 4000; // +4 % of the entry price
    ex.t_high_m = 12000; // +12 %
    ex.q_pct = 100;
    ex.s_pm = 4000; // stop −4 %
    ex.be_mode = 2;
    ex.r_m = 2000; // trail 2 % of the entry price
    ex
}

#[test]
fn tpp_puts_the_take_ladder_in_percent_of_the_entry_price_not_in_natr() {
    let mut ex = v11_exit();
    ex.q_pct = 50;
    ex.trp = false;
    let ticks = vec![
        (10, 103.99, false),
        (20, 104.01, false),
        (30, 112.01, false),
    ];
    let out = sim_fill(
        &mut stream(ticks.clone()),
        0,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!(out.takes, 2);
    assert_eq!(
        (out.legs[0].ms, out.legs[0].px),
        (20, px(104.0)),
        "103,99 не доходит до +4 %"
    );
    assert_eq!((out.legs[1].ms, out.legs[1].px), (30, px(112.0)));
    // tpp off: 4 / 12 thousandths of NATR (NATR = 0.5 %) — 102.0 / 106.0
    ex.tpp = false;
    let out = sim_fill(
        &mut stream(ticks),
        0,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!((out.legs[0].ms, out.legs[0].px), (10, px(102.0)));
    // short: prices mirrored, take at −4 %
    ex.tpp = true;
    let sh = vec![(10, 96.01, true), (20, 95.99, true)];
    let out = sim_fill(
        &mut stream(sh),
        0,
        -px(100.0),
        Side::Short,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!((out.takes, out.legs[0].px), (1, px(96.0)));
}

#[test]
fn takes_exit_closes_the_position_at_the_last_take_without_exit_latency_and_pays_only_maker_legs() {
    let base = START_DAY as i64 * DAY_MS;
    let s = Sym::from_cols("T", flat(START_DAY * 1440 + 4000, 100.0), vec![]);
    let mut ex = v11_exit();
    ex.lat_exit_ms = 500; // taker exits are delayed, limit orders are not
    let ticks: Vec<(i64, f64, bool)> = vec![
        (10, 103.0, false),
        (20, 104.01, false),
        (30, 111.0, false),
        (40, 112.01, false),
        (50, 50.0, true), // not read after closing
    ]
    .into_iter()
    .map(|(ms, p, bm)| (base + ms, p, bm))
    .collect();
    let out = sim_fill(
        &mut stream(ticks.clone()),
        base,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::Takes, base + 40, 2)
    );
    assert_eq!(out.legs.len(), 2, "остатка нет — ноги выхода-тейкера нет");
    assert!(out.legs.iter().all(|l| l.maker && l.u == NOTIONAL_U / 2));
    assert_eq!(ExitKind::Takes.name(), "takes");
    let st = settle_tick(&s, Side::Long, &out, NOTIONAL_U, true);
    assert!(
        (st.gross - (250.0 * 0.04 + 250.0 * 0.12)).abs() < 1e-6,
        "брутто: {}",
        st.gross
    );
    let maker = |n: f64| n * 1.4 * 0.9 / 1e4;
    let want = fee_taker(500.0) + maker(250.0 * 1.04) + maker(250.0 * 1.12);
    assert!(
        (st.fees - want).abs() < 1e-9,
        "комиссии {} против {want}",
        st.fees
    );
    // q = 50: the remaining 50 % is not closed by takes — exit `takes` is not enabled (base path)
    ex.q_pct = 50;
    let out = sim_fill(
        &mut stream(ticks),
        base,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_ne!(out.kind, ExitKind::Takes);
    assert_eq!(out.takes, 2);
}

#[test]
fn trp_arms_the_trail_on_the_first_take_with_a_pullback_in_percent_of_the_entry_price() {
    let ex = v11_exit();
    let mut ticks = vec![
        (10, 103.0, false),
        (20, 98.0, false),   // before the first take there is no trail, stop 96
        (30, 104.01, false), // 1st take: trail = 104.01 − 2 % of the entry (2.0) = 102.01
        (40, 102.5, false),
        (50, 102.0, false), // ≤ 102.01 → trail
        (60, 90.0, true),
    ];
    let out = sim_fill(
        &mut stream(ticks.clone()),
        0,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!((out.kind, out.exit_ms, out.takes), (ExitKind::Trail, 50, 1));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(102.0)));
    // trp off: the trail is not armed (a = 10⁶ thousandths of NATR) — a trade at 102.0 is not an exit, the position goes to the stop
    let mut off = ex.clone();
    off.trp = false;
    off.q_pct = 50;
    let out = sim_fill(
        &mut stream(ticks.clone()),
        0,
        px(100.0),
        Side::Long,
        NATR,
        &off,
        FillOpts::default(),
    );
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 60));
    // stop −4 % works until the first take
    ticks.truncate(2);
    ticks.push((25, 95.9, true));
    let out = sim_fill(
        &mut stream(ticks),
        0,
        px(100.0),
        Side::Long,
        NATR,
        &ex,
        FillOpts::default(),
    );
    assert_eq!(
        (out.kind, out.exit_ms, out.takes),
        (ExitKind::HardStop, 25, 0)
    );
}

#[test]
fn tpp_trp_keys_parse_validate_and_show_in_debug_only_when_on() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=5").expect("разбор");
    let d = exit_text(&p0.exit);
    assert!(!d.contains("tpp") && !d.contains("trp"));
    let (_, p) =
        parse_variant("x n_tp=2 t_low=4 t_high=12 tpp=1 q=100 s=4 bm=2 trp=1 rr=2 rf=0 tt=0 e2=0")
            .expect("разбор");
    let e = &p.exit;
    assert_eq!(
        (e.tpp, e.trp, e.q_pct, e.s_pm, e.r_m, e.t_low_m, e.t_high_m),
        (true, true, 100, 4000, 2000, 4000, 12000)
    );
    assert!(exit_text(e).ends_with("tpp: true, trp: true }"));
    assert!(
        parse_variant("x tpp=1 tj=1").is_err(),
        "tpp несовместим с tj"
    );
    assert!(super::cli::reject_tick_only(&p, "x").is_err());
}

// ───────────────────────── TK-677: share of the second lot (`w2`), entry in N ticks (`e2t`), common stop (`s2`) ─────────────────────────

/// Scenario §13.19: lot 1 at 99.70 at the signal, approach to 99.95 → lot 2, then a collapse to 85.
const SPLIT_SCEN: [(i64, f64, bool); 5] = [
    (0, 99.6, false),
    (10_000, 99.7, false),
    (20_000, 99.85, false),
    (30_000, 99.95, false),
    (40_000, 85.0, true),
];

#[test]
fn split_keys_parse_validate_and_default_params_string_unchanged() {
    use super::params::parse_variant;
    let base = Params::base();
    let s0 = fingerprint(&base);
    assert!(
        !s0.contains("w2_pct") && !s0.contains("e2t") && !s0.contains("s2"),
        "ключи выключены — строка params прежняя"
    );
    let (_, p0) = parse_variant("x ew=100 e2=0.05").expect("разбор");
    assert!(
        !fingerprint(&p0).contains("w2_pct"),
        "прежние 50/50 — строка params прежняя"
    );
    assert_eq!(
        p0.exit.lots(NOTIONAL_U),
        (NOTIONAL_U / 2, NOTIONAL_U / 2),
        "умолчание — прежние половины"
    );
    assert_eq!(base.exit.lots(NOTIONAL_U), (NOTIONAL_U, 0));
    let (_, p) = parse_variant("x ew=100 e2t=1 w2=25 s2=1").expect("разбор");
    let e = &p.exit;
    assert_eq!((e.e2t, e.w2_pct, e.s2, e.split()), (1, 25, true, true));
    assert_eq!(e.lots(NOTIONAL_U), (375_000_000, 125_000_000));
    assert!(exit_text(e).ends_with("w2_pct: 25, e2t: 1, s2: true }"));
    assert!(super::cli::reject_tick_only(&p, "x").is_err());
    for bad in [
        "w2=25",                  // share without a second entry
        "s2=1",                   // common stop without a second entry
        "e2t=1",                  // without entry by the tape
        "ew=100 e2t=1 e2=0.05",   // two rules of the second entry
        "ew=100 e2t=-1",          // negative ticks
        "ew=100 e2=0.05 w2=0",    // share outside [5, 95]
        "ew=100 e2=0.05 w2=100",  // the whole stake in the second lot — not two parts
        "ew=100 e2t=1 s2=1 sn=2", // common stop with the NATR stop of the lot
        "ew=100 e2t=1 xb=1",      // entry on breakout — by a single stake
    ] {
        assert!(parse_variant(&format!("x {bad}")).is_err(), "{bad}");
    }
}

#[test]
fn split_default_share_and_stop_keys_equal_legacy_e2_run() {
    let w = e2_world();
    let a = w.run(&SPLIT_SCEN);
    let mut w2 = e2_world();
    w2.ex.w2_pct = 50;
    w2.ex.s2 = false;
    w2.ex.e2t = 0;
    let b = w2.run(&SPLIT_SCEN);
    assert_eq!(a.lot2, b.lot2);
    let (x, y) = (&a.trades[0], &b.trades[0]);
    assert_eq!(
        (
            x.gross.to_bits(),
            x.fees.to_bits(),
            x.net.to_bits(),
            x.exit_ms
        ),
        (
            y.gross.to_bits(),
            y.fees.to_bits(),
            y.net.to_bits(),
            y.exit_ms
        )
    );
}

#[test]
fn w2_share_sizes_both_lots_and_lot1_alone_is_counted_at_its_share() {
    let mut w = e2_world();
    w.ex.w2_pct = 25;
    let r = w.run(&SPLIT_SCEN);
    assert_eq!(r.lot2, [0, 1, 0, 0]);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!(t.legs.last().map(|l| l.u), Some(375_000_000));
    assert_eq!(l2.legs.last().map(|l| l.u), Some(125_000_000));
    let n1 = t.net1.expect("P&L лота 1");
    assert!(n1 < 0.0 && t.net < n1, "лот 2 — net − net1");
    let want = 375.0 * (85.0 - 99.7) / 99.7 + 125.0 * (85.0 - 99.95) / 99.95;
    assert!((t.gross - want).abs() < 0.01, "брутто {}", t.gross);
    let fee = crate::breakout::costs::leg_fee_bps(true) / 1e4;
    let want_fees = 500.0 * fee + 375.0 * (85.0 / 99.7) * fee + 125.0 * (85.0 / 99.95) * fee;
    assert!((t.fees - want_fees).abs() < 0.01, "комиссии {}", t.fees);
    // level not reached (lot 1 closed by the stop before the approach): the trade stays counted at the size of lot 1 — 375 $
    let r = w.run(&[
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 85.0, true),
        (30_000, 99.95, false),
    ]);
    assert_eq!((r.trades.len(), r.lot2), (1, [0, 0, 1, 0]));
    let t = &r.trades[0];
    assert!(t.lot2.is_none());
    assert_eq!(t.kind, ExitKind::HardStop);
    let want = 375.0 * (85.0 - 99.7) / 99.7;
    assert!((t.gross - want).abs() < 0.01, "брутто {}", t.gross);
}

#[test]
fn e2t_second_lot_enters_n_ticks_before_level_and_is_rejected_without_tick() {
    let mut w = e2_world();
    w.ex.e2_pm = 0;
    w.ex.e2t = 2; // tick 0.01 → L − d = 99.98
    let scen = [
        (0, 99.60, false),
        (10_000, 99.70, false), // signal, lot 1
        (20_000, 99.97, false), // 3 ticks to the level — too early
        (30_000, 99.98, false), // 2 ticks → lot 2
        (40_000, 85.0, true),
    ];
    let ex = w.ex.clone();
    let r = w.run_mk(&ex, &scen, 0);
    assert_eq!(r.lot2, [0, 1, 0, 0]);
    let l2 = r.trades[0].lot2.as_ref().expect("второй лот");
    assert_eq!((l2.entry_ms, l2.entry_px), (w.abs(30_004), px(99.98)));
    // at 1 tick the same tape does not give lot 2: 99.98 < L − 0.01
    let mut ex1 = ex.clone();
    ex1.e2t = 1;
    let r = w.run_mk(&ex1, &scen, 0);
    assert_eq!(r.lot2, [0, 0, 1, 0]);
    assert!(r.trades[0].lot2.is_none());
    // fewer trades before the entry of lot 1 than the window — no tick: lot 2 is a rejection, lot 1 stays counted
    let r = w.run(&scen);
    assert_eq!((r.trades.len(), r.lot2), (1, [0, 0, 0, 1]));
}

#[test]
fn s2_common_stop_puts_lot2_hard_stop_at_lot1_stop_price() {
    use super::tick::entry_stop_px;
    let scen = [
        (0, 99.6, false),
        (10_000, 99.7, false),
        (30_000, 99.95, false), // lot 2 at 99.95: its own stop 5 % — 94.9525; the stop of lot 1 — 94.715
        (40_000, 94.9, true),
        (50_000, 94.6, true),
    ];
    let mut w = e2_world();
    let r = w.run(&scen);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!(
        (l2.exit_ms, l2.kind, t.exit_ms),
        (w.abs(40_000), ExitKind::HardStop, w.abs(50_000)),
        "s2 = 0: у лота 2 свой стоп от своей цены входа"
    );
    w.ex.s2 = true;
    let r = w.run(&scen);
    let t = &r.trades[0];
    let l2 = t.lot2.as_ref().expect("второй лот");
    assert_eq!(
        (l2.exit_ms, l2.kind, t.exit_ms),
        (w.abs(50_000), ExitKind::HardStop, w.abs(50_000)),
        "s2 = 1: оба лота закрыты на стопе лота 1"
    );
    let sp = entry_stop_px(px(99.7), Side::Long, NATR, &w.ex, None, 0);
    assert_eq!(sp, px(99.7) - px(99.7) / 20);
}

// ───────────── TK-688: entry by a single limit order within N ticks of the level (`e1t`, the sign is the side) ─────────────

/// Decision `e1t` for the signal on trade `extra[0]` (1000 ms), level `lp` (frame), `ticks` signed ticks; tick 0.01 (`mk_fill`), the order is placed at 1004 ms.
fn e1_run(extra: Vec<Tick>, side: Side, lp: i64, ticks: i64) -> EntryDec {
    let mut v = mk_fill();
    let k = v.len();
    v.extend(extra);
    let src = esrc(v);
    let mut sg = esig(k, 0.0);
    sg.lp = lp;
    let ex = etape_cfg(100, 0);
    let sym = esym();
    let mut cache = HashMap::new();
    let mut tick_of = |t: i64| tick_at(&src, &sym.name, 0, t, &mut cache);
    e1_decision(&src, &sym, side, &sg, &ex, ticks, &mut tick_of)
}

#[test]
fn e1t_approach_limit_is_level_minus_n_ticks_armed_in_the_zone_and_filled_strictly_through() {
    let run = |ticks: i64, tail: Vec<Tick>| {
        let mut e = vec![et(1000, 99.50, false)];
        e.extend(tail);
        e1_run(e, Side::Long, px(100.0), ticks)
    };
    // 2 ticks: limit 99.98; trade 99.99 (zone p ≥ L − 2·tick) places the order from 1014; trade 99.97 after it — fills at the limit price
    assert_eq!(
        run(2, vec![et(1010, 99.99, false), et(1030, 99.97, true)]),
        fill(1030, 99.98)
    );
    // a trade before the end of the latency (1012 ≤ 1014) does not fill; a trade at the limit price (queue ahead) — neither
    assert_eq!(
        run(
            2,
            vec![
                et(1010, 99.99, false),
                et(1012, 99.90, true),
                et(1030, 99.90, true)
            ]
        ),
        fill(1030, 99.98)
    );
    assert_eq!(
        run(2, vec![et(1010, 99.99, false), et(1030, 99.98, true)]),
        rej(EntryRej::Unfilled)
    );
    // the price did not reach the zone: the order is above the market — not a maker, does not fill; no fill on trades below the limit either
    assert_eq!(
        run(2, vec![et(1010, 99.60, false), et(1020, 99.40, true)]),
        rej(EntryRej::Unfilled)
    );
    // N sets the limit price: 1 tick — 99.99, 3 ticks — 99.97
    let tail = || vec![et(1010, 99.99, false), et(1030, 99.95, true)];
    assert_eq!(run(1, tail()), fill(1030, 99.99));
    assert_eq!(run(3, tail()), fill(1030, 99.97));
    // the market is already in the zone at the setting: the order rests from 1004
    let r = e1_run(
        vec![et(1000, 99.99, false), et(1010, 99.97, true)],
        Side::Long,
        px(100.0),
        2,
    );
    assert_eq!(r, fill(1010, 99.98));
    // lifetime — until the end of the minute containing 1004
    assert_eq!(
        run(2, vec![et(1010, 99.99, false), et(59_999, 99.90, true)]),
        fill(59_999, 99.98)
    );
    assert_eq!(
        run(2, vec![et(1010, 99.99, false), et(60_000, 99.90, true)]),
        rej(EntryRej::Unfilled)
    );
}

#[test]
fn e1t_approach_is_cancelled_by_a_touch_of_the_level_only_before_the_fill() {
    let run = |tail: Vec<Tick>| {
        let mut e = vec![et(1000, 99.50, false)];
        e.extend(tail);
        e1_run(e, Side::Long, px(100.0), 2)
    };
    assert_eq!(
        run(vec![
            et(1010, 99.99, false),
            et(1020, 100.00, false),
            et(1030, 99.90, true)
        ]),
        rej(EntryRej::Touched)
    );
    assert_eq!(
        run(vec![
            et(1010, 99.99, false),
            et(1030, 99.97, true),
            et(1040, 100.00, false)
        ]),
        fill(1030, 99.98),
        "касание после заполнения заявку не трогает"
    );
    // the last trade of the side is at the level at the setting — the level has already been touched
    assert_eq!(
        e1_run(vec![et(1000, 100.00, false)], Side::Long, px(100.0), 2),
        rej(EntryRej::Touched)
    );
}

#[test]
fn e1t_beyond_limit_is_level_plus_n_ticks_armed_after_the_breakout_and_filled_on_the_way_back() {
    let run = |ticks: i64, tail: Vec<Tick>| {
        let mut e = vec![et(1000, 99.50, false)];
        e.extend(tail);
        e1_run(e, Side::Long, px(100.0), ticks)
    };
    // −1: limit 100.01; a touch of the level does not cancel the order; trade 100.02 places it from 1024; the return to 100.00 fills at 100.01
    assert_eq!(
        run(
            -1,
            vec![
                et(1010, 100.00, false),
                et(1020, 100.02, false),
                et(1030, 100.00, true)
            ]
        ),
        fill(1030, 100.01)
    );
    // a trade at the limit price does not fill; the price did not go beyond the limit — no order
    assert_eq!(
        run(-1, vec![et(1020, 100.02, false), et(1030, 100.01, true)]),
        rej(EntryRej::Unfilled)
    );
    assert_eq!(
        run(-1, vec![et(1010, 100.00, false), et(1020, 99.90, true)]),
        rej(EntryRej::Unfilled)
    );
    // −2: limit 100.02
    assert_eq!(
        run(-2, vec![et(1020, 100.03, false), et(1030, 100.01, true)]),
        fill(1030, 100.02)
    );
}

#[test]
fn e1t_short_mirrors_the_long_in_the_frame_on_both_sides_of_the_level() {
    // short: level 98.00 (frame −98.00), the signal trade — seller-taker 98.50; approach — from above
    let run = |ticks: i64, tail: Vec<Tick>| {
        let mut e = vec![et(1000, 98.50, true)];
        e.extend(tail);
        e1_run(e, Side::Short, -px(98.0), ticks)
    };
    let short = |off: i64, price: f64| EntryDec::Fill {
        ms: MK_DAY + off,
        p0: -px(price),
    };
    // 2 ticks: limit 98.02 (zone 98.00 < p ≤ 98.02); a price above the limit fills
    assert_eq!(
        run(2, vec![et(1010, 98.02, false), et(1030, 98.03, false)]),
        short(1030, 98.02)
    );
    assert_eq!(
        run(
            2,
            vec![
                et(1010, 98.02, false),
                et(1020, 98.00, true),
                et(1030, 98.03, false)
            ]
        ),
        rej(EntryRej::Touched)
    );
    // beyond the level (−1): limit 97.99 — the order after the price went below, a return above fills
    assert_eq!(
        run(
            -1,
            vec![
                et(1010, 98.00, true),
                et(1020, 97.98, true),
                et(1030, 98.00, false)
            ]
        ),
        short(1030, 97.99)
    );
}

#[test]
fn e1t_run_is_one_maker_lot_without_slippage_and_counts_orders() {
    let w = e2_world();
    let mut ex = w.ex.clone();
    ex.e2_pm = 0;
    ex.slip_bps = 1;
    ex.e1t = 2;
    let crash = [
        (0, 99.60, false),
        (10_000, 99.70, false), // signal
        (10_100, 99.99, false), // zone L − 2·tick, order from 10 104
        (10_200, 99.97, true),  // fill at 99.98
        (40_000, 85.0, true),
    ];
    let r = w.run_mk(&ex, &crash, 0);
    assert_eq!((r.trades.len(), r.mk, r.lot2), (1, [1, 0, 0], [0; 4]));
    let t = &r.trades[0];
    assert!(t.lot2.is_none());
    assert_eq!((t.entry_ms, t.entry_px), (w.abs(10_200), px(99.98)));
    assert_eq!(t.legs.last().map(|l| l.u), Some(NOTIONAL_U), "вся ставка");
    let fee = |taker| crate::breakout::costs::leg_fee_bps(taker) / 1e4;
    let want = 500.0 * fee(false) + 500.0 * (85.0 * (1.0 - 1e-4) / 99.98) * fee(true);
    assert!(
        (t.fees - want).abs() < 1e-6,
        "комиссии {} против {}",
        t.fees,
        want
    );
    // not filled / level broken — rejections, the level is not spent
    let r = w.run_mk(
        &ex,
        &[
            (0, 99.60, false),
            (10_000, 99.70, false),
            (20_000, 99.80, false),
        ],
        0,
    );
    assert!(r.trades.is_empty());
    assert_eq!((r.mk, r.entry_rej[0].3), ([0, 1, 0], EntryRej::Unfilled));
    let r = w.run_mk(
        &ex,
        &[
            (0, 99.60, false),
            (10_000, 99.70, false),
            (20_000, 100.00, false),
        ],
        0,
    );
    assert_eq!((r.mk, r.entry_rej[0].3), ([0, 0, 1], EntryRej::Touched));
    // off: taker with its own slippage, the order counters are zero
    ex.e1t = 0;
    let r = w.run_mk(&ex, &crash, 0);
    let t = &r.trades[0];
    assert_eq!(t.entry_px, px(99.70) + px(99.70) / 10_000);
    assert_eq!(r.mk, [0, 0, 0]);
}

#[test]
fn e1t_key_parses_before_the_level_only_validates_and_keeps_the_params_string_at_zero() {
    use super::params::parse_variant;
    let (_, p0) = parse_variant("x ew=100").expect("разбор");
    assert_eq!(p0.exit.e1t, 0);
    assert!(
        !fingerprint(&p0).contains("e1t"),
        "выключен — строка params прежняя"
    );
    for (line, t) in [
        ("x ew=100 e1t=1", 1),
        ("x ew=100 e1t=2", 2),
        ("x ew=100 e1t=3", 3),
    ] {
        let (_, p) = parse_variant(line).expect(line);
        assert_eq!(p.exit.e1t, t, "{line}");
        assert!(exit_text(&p.exit).ends_with(&format!("e1t: {t} }}")));
    }
    let (_, p) = parse_variant("x ew=100 e1t=2").expect("разбор");
    assert!(super::cli::reject_tick_only(&p, "x").is_err());
    for bad in [
        "e1t=2",                // without entry by the tape
        "ew=100 e1t=1 mk=1",    // two rules of limit entry
        "ew=100 e1t=1 ek=5",    // and confirmation
        "ew=100 e1t=1 xb=1",    // and breakout
        "ew=100 e1t=-1",        // beyond the level is not registered (В-178)
        "ew=100 e1t=1 e2=0.05", // the whole stake by a single order
        "ew=100 e1t=1 e2t=1",
        "ew=100 e1t=2 w2=25",
        "ew=100 e1t=1001",
        "ew=100 e1t=2 pw=1000",
    ] {
        assert!(parse_variant(&format!("x {bad}")).is_err(), "{bad}");
    }
}

#[test]
fn w2_67_and_70_are_accepted_by_both_second_entry_keys_and_split_the_stake() {
    use super::params::parse_variant;
    for w2 in [67, 70] {
        for line in [
            format!("x ew=100 e2t=1 w2={w2}"),
            format!("x ew=100 e2t=2 w2={w2}"),
            format!("x ew=100 e2t=3 w2={w2}"),
            format!("x ew=100 e2=0.05 w2={w2}"),
        ] {
            let (_, p) = parse_variant(&line).expect(&line);
            let (l1, l2) = p.exit.lots(NOTIONAL_U);
            assert_eq!(p.exit.w2_pct, w2);
            assert_eq!(
                (l1, l2),
                (NOTIONAL_U / 100 * (100 - w2), NOTIONAL_U / 100 * w2),
                "{line}"
            );
            assert_eq!(l1 + l2, NOTIONAL_U);
        }
    }
}

// ───────────── TK-681: NATR window 5 (`natr_p=5`), liveness filter source (`nf`), entry zone from volatility (`ev/ea/el/eh`) ─────────────

/// World TK-681: a price move of +1 % at minute `a` and a return at `a + 1` (the rest — 90.0), minute `t1` — at the level 100.025 (`o, h, l, c` = `q`).
/// The realized volatility of the window with both minutes — 1.407 % (1_407_229 e8), with one return minute — 0.990 %.
fn z_world(t1: usize, a: usize, q: (f64, f64, f64, f64)) -> Cols {
    let mut c = level_world();
    set(&mut c, a, 90.0, 90.9, 90.0, 90.9);
    set(&mut c, a + 1, 90.9, 90.9, 90.0, 90.0);
    set(&mut c, t1, q.0, q.1, q.2, q.3);
    c
}

const Z_NEAR: (f64, f64, f64, f64) = (99.85, 99.95, 99.84, 99.90);
const Z_FAR: (f64, f64, f64, f64) = (99.40, 99.50, 99.39, 99.45);

fn z_params(line: &str) -> Params {
    let (_, mut p) = super::params::parse_variant(&format!("x {line}")).expect("разбор");
    p.sig.lv.k = 1;
    p.sig.lv.d_pm = 300;
    p.sig.t1h_u = 0;
    p
}

#[test]
fn natr_window_5_is_allowed_for_the_pool_filter_only() {
    let t1 = BORN + 100;
    let c = z_world(t1, t1 - 3, Z_NEAR);
    let s = sym(c.clone());
    assert_eq!(
        s.natr_for(5).expect("окно 5"),
        super::data::natr_series(&c, 5).as_slice()
    );
    // NATR 5 at `t1 − 1`: (0.9 + 0.9) / 5 / 90 = 0.4 %; NATR 30 — 0.067 %
    let on = z_params("natr_p=5 natr_min=0.3");
    assert_eq!(cand_minutes(c.clone(), &on, Side::Long), vec![t1]);
    let base = z_params("natr_min=0.3");
    assert!(cand_minutes(c, &base, Side::Long).is_empty());
    for bad in ["natr_p=7", "natr_p=10", "natr_exit_p=5"] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn nf_switches_the_liveness_filter_to_a_volatility_series_of_closed_minutes() {
    let t1 = BORN + 100;
    let c = z_world(t1, t1 - 3, Z_NEAR);
    // threshold 0.5 %: NATR 30 (0.067 %) does not pass, the realized 5 minutes (1.407 %) passes
    assert!(cand_minutes(c.clone(), &z_params("natr_min=0.5"), Side::Long).is_empty());
    for nf in [5, 6, 7, 8] {
        let p = z_params(&format!("nf={nf} natr_min=0.5"));
        assert_eq!(cand_minutes(c.clone(), &p, Side::Long), vec![t1], "nf={nf}");
    }
    assert!(cand_minutes(c.clone(), &z_params("nf=5 natr_min=1.5"), Side::Long).is_empty());
    // codes 1–4 are NATR: `nf=1` is the same series as `natr_p=5`
    let a = cand_minutes(c.clone(), &z_params("nf=1 natr_min=0.3"), Side::Long);
    let b = cand_minutes(c.clone(), &z_params("natr_p=5 natr_min=0.3"), Side::Long);
    assert_eq!((a, b), (vec![t1], vec![t1]));
    assert_eq!(
        cand_minutes(c.clone(), &z_params("nf=3 natr_min=0.05"), Side::Long),
        cand_minutes(c, &z_params("natr_min=0.05"), Side::Long),
        "nf=3 — NATR 30, как база"
    );
}

#[test]
fn nf_window_edges_and_no_lookahead() {
    let t1 = BORN + 100;
    // 5-minute window at `t1 − 1` — minutes `t1 − 5 … t1 − 1`: the return at `t1 − 5` is still in the window (0.990 %), at `t1 − 6` — no longer
    let p5 = z_params("nf=5 natr_min=0.5");
    let inside = z_world(t1, t1 - 6, Z_NEAR);
    assert_eq!(cand_minutes(inside, &p5, Side::Long), vec![t1]);
    let outside = z_world(t1, t1 - 7, Z_NEAR);
    assert!(cand_minutes(outside.clone(), &p5, Side::Long).is_empty());
    // the same world is visible in the 15-minute window
    let p15 = z_params("nf=6 natr_min=0.5");
    assert_eq!(cand_minutes(outside.clone(), &p15, Side::Long), vec![t1]);
    // the jump of minute `t1` itself (90 → 99.9) is not read by the filter: the value is the closed minute bar `t1 − 1`
    let rv5 = sym(outside).vol_for(5).expect("rv5").to_vec();
    assert_eq!(rv5[t1 - 1], 0);
    assert!(rv5[t1] > 5_000_000);
}

/// TK-738: RV60 (`vol_for(8)`, a fraction of the price ×1e8) at minute `t`.
fn rv60_at(c: &Cols, t: usize) -> i64 {
    i64::from(sym(c.clone()).vol_for(8).expect("rv60")[t])
}

/// Key `vx` in percent of the price for the cap in thousandths of a percent.
fn vx_line(pm: i64) -> String {
    format!("natr_min=0 vx={}", pm as f64 / 1000.0)
}

#[test]
fn vx_caps_rv60_of_the_closed_minute_and_keys_off_change_nothing() {
    let t1 = BORN + 100;
    let c = z_world(t1, t1 - 3, Z_NEAR);
    let v = rv60_at(&c, t1 - 1);
    assert!(v > 0, "RV60 закрытой минутки есть: {v}");
    // the filter does not read the value of minute `t1` itself (jump 90 → 99.9): a cap slightly above `V[t1−1]` lets it pass, although `V[t1]` is above the cap
    assert!(rv60_at(&c, t1) > v);
    let ceil_pm = (v + 999) / 1000;
    let floor_pm = v / 1000;
    let off = cand_minutes(c.clone(), &z_params("natr_min=0"), Side::Long);
    assert_eq!(off, vec![t1], "без vx кандидат есть");
    assert_eq!(
        cand_minutes(c.clone(), &z_params("natr_min=0 vx=0"), Side::Long),
        off,
        "vx=0 — выкл."
    );
    let at = |pm: i64| {
        let p = z_params(&vx_line(pm));
        assert_eq!(p.sig.vx_pm, pm);
        cand_minutes(c.clone(), &p, Side::Long)
    };
    assert_eq!(at(ceil_pm), off, "потолок ≥ V — проходит");
    assert_eq!(at(ceil_pm + 500), off);
    assert!(at(floor_pm - 1).is_empty(), "потолок < V — кандидата нет");
    assert!(at(1).is_empty());
    // mirror: short
    let m = mirror(&c, 200.0);
    let vm = rv60_at(&m, t1 - 1);
    assert_eq!(
        cand_minutes(
            m.clone(),
            &z_params(&vx_line((vm + 999) / 1000)),
            Side::Short
        )
        .len(),
        1
    );
    assert!(cand_minutes(m, &z_params(&vx_line(vm / 1000 - 1)), Side::Short).is_empty());
}

#[test]
fn vx_without_rv60_value_gives_no_candidate() {
    let t1 = BORN + 100;
    let mut c = z_world(t1, t1 - 3, Z_NEAR);
    // 30 empty minutes in window 60: usable returns fewer than p / 2 → no RV60, RV5 (liveness filter `nf=5`) exists
    for m in t1 - 40..t1 - 10 {
        (c.o[m], c.h[m], c.l[m], c.c[m]) = (0, 0, 0, 0);
    }
    assert_eq!(rv60_at(&c, t1 - 1), -1);
    let base = "natr_min=0 nf=5";
    assert_eq!(
        cand_minutes(c.clone(), &z_params(base), Side::Long),
        vec![t1],
        "без vx кандидат есть"
    );
    assert!(
        cand_minutes(c, &z_params(&format!("{base} vx=100")), Side::Long).is_empty(),
        "нет значения V — кандидата нет, как у `nf` / `ev`"
    );
}

#[test]
fn hour_window_passes_signal_minute_inclusive_start_exclusive_end_and_wraps() {
    // t1 = BORN + 100 → minute of the day 40 (00:40 UTC); minute `t1 − 1` — 00:39
    let t1 = BORN + 100;
    assert_eq!(t1 % 1440, 40);
    let c = z_world(t1, t1 - 3, Z_NEAR);
    let on = |line: &str| {
        cand_minutes(
            c.clone(),
            &z_params(&format!("natr_min=0 {line}")),
            Side::Long,
        )
    };
    let pass = vec![t1];
    let none: Vec<usize> = Vec::new();
    assert_eq!(on(""), pass, "окна нет");
    assert_eq!(on("hr=0 hw=1"), pass, "00:00–01:00");
    assert_eq!(on("hr=0 hw=0.5"), none, "00:00–00:30");
    assert_eq!(on("hr=0.5 hw=1"), pass, "00:30–01:30");
    assert_eq!(on("hr=0.75 hw=1"), none, "00:45–01:45");
    // bounds: the start is included, the end is excluded — by the signal minute `t`, not `t − 1`
    assert_eq!(on("hr=0.6666667 hw=1"), pass, "окно с 00:40");
    assert_eq!(on("hr=0.6833333 hw=1"), none, "окно с 00:41");
    assert_eq!(on("hr=0 hw=0.6833333"), pass, "окно [00:00; 00:41)");
    assert_eq!(on("hr=0 hw=0.6666667"), none, "окно [00:00; 00:40)");
    // wrap-around past midnight
    assert_eq!(on("hr=22 hw=4"), pass, "22:00–02:00");
    assert_eq!(on("hr=22 hw=2"), none, "22:00–24:00");
    assert_eq!(on("hr=23 hw=1.6666667"), none, "[23:00; 00:40)");
    assert_eq!(on("hr=23 hw=1.6833333"), pass, "[23:00; 00:41)");
    assert_eq!(on("hr=1 hw=23"), none, "01:00–24:00");
    // width 24 h — the whole day, the start does not matter
    assert_eq!(on("hr=5 hw=24"), pass);
    assert_eq!(on("hr=0 hw=24"), pass);
    // short — the same hour
    let m = mirror(&c, 200.0);
    let sh = |line: &str| {
        cand_minutes(
            m.clone(),
            &z_params(&format!("natr_min=0 {line}")),
            Side::Short,
        )
    };
    assert_eq!((sh("hr=22 hw=4"), sh("hr=22 hw=2")), (pass, none));
}

#[test]
fn vx_hr_hw_parse_validate_and_defaults() {
    let d = z_params("").sig;
    assert_eq!((d.vx_pm, d.hr_min, d.hw_min), (0, 0, 0));
    let p = z_params("vx=0.8 hr=22.5 hw=4").sig;
    assert_eq!((p.vx_pm, p.hr_min, p.hw_min), (800, 1350, 240));
    for bad in [
        "vx=-0.1",
        "hr=5",
        "hr=24 hw=3",
        "hr=-1 hw=3",
        "hw=24.5",
        "hw=-1",
    ] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
    for ok in ["hw=24", "hr=23.9 hw=24", "hr=0 hw=0", "vx=0.01"] {
        assert!(
            super::params::parse_variant(&format!("x {ok}")).is_ok(),
            "{ok}"
        );
    }
    // the minute engine (`signals::scan`) does not compute the three keys — rejection; disabled keys pass
    for line in ["x vx=0.8", "x hw=4", "x hr=2 hw=4"] {
        let (_, p) = super::params::parse_variant(line).expect("разбор");
        assert!(super::cli::reject_tick_only(&p, line).is_err(), "{line}");
    }
    let (_, off) = super::params::parse_variant("x vx=0 hw=0").expect("разбор");
    assert!(super::cli::reject_tick_only(&off, "x").is_ok());
    // the `params` line (Debug) with disabled keys is as before
    assert!(!sig_text(&off.sig).contains("vx_pm"));
    assert!(!sig_text(&off.sig).contains("hw_min"));
    assert!(sig_text(&p).contains("vx_pm: 800") && sig_text(&p).contains("hw_min: 240"));
}

#[test]
fn vx_hr_hw_share_level_state_and_group_equals_separate_passes() {
    let t1 = BORN + 100;
    let c = z_world(t1, t1 - 3, Z_NEAR);
    let v = rv60_at(&c, t1 - 1);
    let lines = [
        "natr_min=0".to_string(),
        vx_line((v + 999) / 1000),
        vx_line(v / 1000 - 1),
        "natr_min=0 hr=22 hw=4".to_string(),
        "natr_min=0 hr=22 hw=2".to_string(),
        "natr_min=0 vx=1000 hr=0 hw=1".to_string(),
    ];
    let ps: Vec<Params> = lines.iter().map(|l| z_params(l)).collect();
    // the level state does not depend on the three keys: all jobs are one group
    let k0 = super::tick::level_state_key(&ps[0].sig);
    assert!(ps
        .iter()
        .all(|p| super::tick::level_state_key(&p.sig) == k0));
    let s = sym(c);
    let lv = build_levels(&s, &ps[0].sig.lv, Side::Long);
    let cfgs: Vec<&super::params::SigCfg> = ps.iter().map(|p| &p.sig).collect();
    let mut outs: Vec<Vec<super::tick::Cand>> = ps.iter().map(|_| Vec::new()).collect();
    let mut fg = vec![[0u64; 4]; ps.len()];
    candidates_group(
        &s,
        &lv,
        &cfgs,
        Side::Long,
        &mut outs,
        &mut fg,
        CandOpts::default(),
    );
    for (p, o) in ps.iter().zip(&outs) {
        let mut one = Vec::new();
        candidates(&s, &lv, &p.sig, Side::Long, &mut one);
        let a: Vec<u32> = o.iter().map(|x| x.t).collect();
        let b: Vec<u32> = one.iter().map(|x| x.t).collect();
        assert_eq!(a, b);
    }
    assert_eq!(
        outs.iter().map(Vec::len).collect::<Vec<_>>(),
        vec![1, 1, 0, 1, 0, 1]
    );
}

#[test]
fn zone_from_volatility_formula_clamp_and_track() {
    let p = z_params("ev=5 ea=0.5").sig;
    assert_eq!(p.zone_e8(600_000), Some(300_000), "0,5 · 0,6 % = 0,3 %");
    assert_eq!(p.zone_e8(10_000), Some(50_000), "низ зажима el = 0,05 %");
    assert_eq!(
        p.zone_e8(5_000_000),
        Some(1_000_000),
        "верх зажима eh = 1 %"
    );
    assert_eq!(p.zone_e8(0), Some(50_000));
    assert_eq!(p.zone_e8(-1), None, "нет значения — зоны нет");
    let q = z_params("ev=5 ea=0.5 el=0.1 eh=3 track=0.5").sig;
    assert_eq!(q.zone_e8(20_000), Some(100_000));
    assert_eq!(
        q.zone_e8(5_000_000),
        Some(500_000),
        "как раньше — не шире track"
    );
    // ev = 0: the former zone `min(e, track)`, volatility is not read
    let b = z_params("").sig;
    assert_eq!(
        (b.zone_e8(-1), b.zone_e8(9_000_000)),
        (Some(300_000), Some(300_000))
    );
    assert_eq!(z_params("e=0.2 track=0.1").sig.zone_e8(1), Some(100_000));
}

#[test]
fn zone_from_volatility_drives_candidates_and_tick_signals() {
    let t1 = BORN + 100;
    let day = t1 / 1440;
    // a minute bar 0.525 % under the level: the constant zone 0.3 % gives no candidate
    let c = z_world(t1, t1 - 3, Z_FAR);
    assert!(cand_minutes(c.clone(), &z_params("natr_min=0"), Side::Long).is_empty());
    // V = 1.407 % at `t1 − 1`: zone 0.5·V = 0.7036 % — there is a candidate; 0.2·V = 0.281 % — none
    let wide = z_params("natr_min=0 ev=5 ea=0.5");
    assert_eq!(cand_minutes(c.clone(), &wide, Side::Long), vec![t1]);
    let narrow = z_params("natr_min=0 ev=5 ea=0.2");
    assert!(cand_minutes(c.clone(), &narrow, Side::Long).is_empty());
    // the move left the 5-minute window: V = 0 → zone = el (0.05 %) — no candidate; in the 15-minute window — there is one
    let old = z_world(t1, t1 - 7, Z_FAR);
    assert!(cand_minutes(old.clone(), &wide, Side::Long).is_empty());
    let wide15 = z_params("natr_min=0 ev=6 ea=0.5");
    assert_eq!(cand_minutes(old, &wide15, Side::Long), vec![t1]);
    // the signal by trades is in the same zone: 99.30 (0.725 %) is farther than the zone, 99.45 (0.575 %) — a signal
    let ticks = vec![
        tk(t1, 0, 99.25, false),
        tk(t1, 5_000, 99.30, false),
        tk(t1, 10_000, 99.45, false),
        tk(t1, 20_000, 99.50, false),
    ];
    let (sg, ctr) = ap_signals(c.clone(), &wide, Side::Long, vec![(day, ticks.clone())]);
    assert_eq!(sig_minutes(&sg), vec![t1]);
    assert_eq!(sg[0].idx, 2);
    assert!(i64::from(sg[0].dist) <= 703_614 && sg[0].dist > 570_000);
    assert_eq!(ctr.cands, 1);
    let (s0, c0) = ap_signals(c, &z_params("natr_min=0"), Side::Long, vec![(day, ticks)]);
    assert!(
        s0.is_empty() && c0.cands == 0,
        "ev = 0: зона 0,3 % — как раньше"
    );
}

#[test]
fn zone_from_volatility_mirrors_for_short() {
    let t1 = BORN + 100;
    let c = mirror(&z_world(t1, t1 - 3, Z_FAR), 200.0);
    let wide = z_params("natr_min=0 ev=5 ea=0.5");
    let got = cand_minutes(c.clone(), &wide, Side::Short);
    assert_eq!(got, vec![t1]);
    assert!(cand_minutes(c, &z_params("natr_min=0"), Side::Short).is_empty());
}

#[test]
fn tk681_keys_default_off_validate_and_stay_out_of_fingerprints() {
    let base = Params::base();
    assert!(sig_text(&base.sig).ends_with("fr_b_pm: 500 }"));
    assert_eq!((base.sig.nf, base.sig.ev, base.sig.ea_m), (0, 0, 0));
    let k0 = super::sigcache::cfg_key_text(&base.sig);
    assert!(!k0.contains("nf=") && !k0.contains("ev="));
    let p = z_params("nf=5");
    assert!(sig_text(&p.sig).ends_with(", nf: 5 }"));
    let q = z_params("ev=6 ea=0.5 el=0.1 eh=0.6");
    assert!(sig_text(&q.sig).ends_with(", ev: 6, ea_m: 500, el_pm: 100, eh_pm: 600 }"));
    let key = |line: &str| super::sigcache::cfg_key_text(&z_params(line).sig);
    let keys = [
        key(""),
        key("nf=5"),
        key("nf=6"),
        key("ev=5 ea=0.5"),
        key("ev=6 ea=0.5"),
        key("ev=5 ea=0.6"),
        key("ev=5 ea=0.5 el=0.1"),
        key("ev=5 ea=0.5 eh=0.9"),
    ];
    let distinct: std::collections::HashSet<&String> = keys.iter().collect();
    assert_eq!(distinct.len(), keys.len());
    for bad in [
        "nf=9",
        "ev=9 ea=1",
        "ev=5",
        "ea=1",
        "el=0.1",
        "eh=2",
        "ev=5 ea=1 el=2 eh=1",
        "ev=5 ea=1 el=0",
    ] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
    // the minute engine rejects the keys
    for line in ["nf=5", "ev=5 ea=1"] {
        assert!(super::cli::reject_tick_only(&z_params(line), line).is_err());
    }
    assert!(super::cli::reject_tick_only(&z_params("natr_p=5"), "").is_ok());
}

#[test]
fn sm_floor_keeps_level_stops_away_from_entry() {
    let mut ex = ex_test();
    // k = 0.25 NATR: 100.3 − 0.125 = 100.175 above the entry; sm = 0 — the former clamp «entry − 1e-8»
    ex.sl_m = 250;
    let t = || vec![(1100, 99.99, true), (1200, 99.81, true), (1300, 99.8, true)];
    let out = run_lc(t(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1100));
    assert_eq!(out.floor, [false, true]);
    // sm = 0.2 %: the stop is not closer than 99.8 — the edge: 99.81 is not a stop, 99.8 is a stop
    ex.sm_pm = 200;
    let out = run_lc(t(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.8)));
    assert_eq!(out.floor, [true, true]);
    // the shape is below the entry but closer than sm (k = 0.7 → 99.95): shifted, the former clamp would not have triggered
    ex.sl_m = 700;
    let out = run_lc(t(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.floor, [true, false]);
    // the shape farther than sm (k = 1.5 → 99.55) does not change
    ex.sl_m = 1500;
    let far = vec![(1100, 99.8, true), (1200, 99.56, true), (1300, 99.55, true)];
    let out = run_lc(far, Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.floor, [false, false]);
    // cap s: sm = 10 % is farther than the hard stop 5 % → stop 95
    ex.sl_m = 250;
    ex.sm_pm = 10_000;
    let out = run_lc(
        vec![(1100, 95.01, true), (1200, 95.0, true)],
        Side::Long,
        &ex,
        100.3,
        99.9,
    );
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(95.0)));
    // short mirrored: level 99.7, k = 0.25 → 99.825 below the entry; sm = 0.2 % → stop 100.2
    ex.sm_pm = 200;
    let t = vec![
        (1100, 100.01, false),
        (1200, 100.19, false),
        (1300, 100.2, false),
    ];
    let out = run_lc(t, Side::Short, &ex, 99.7, 99.8);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(100.2)));
    assert_eq!(out.floor, [true, true]);
}

#[test]
fn sm_floor_applies_to_nx_and_cw() {
    let mut ex = ex_test();
    // nx: k = 0.25 NATR → threshold 100.175 above the entry; sm = 0 — exit on the very first trade below the entry
    ex.nx_m = 250;
    let t = || vec![(1100, 99.99, true), (1200, 99.81, true), (1300, 99.8, true)];
    let out = run_lc(t(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::NoTouch, 1100));
    assert_eq!(out.floor, [false, true]);
    ex.sm_pm = 200;
    let out = run_lc(t(), Side::Long, &ex, 100.3, 99.9);
    assert_eq!((out.kind, out.exit_ms), (ExitKind::NoTouch, 1300));
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(99.8)));
    assert_eq!(out.floor, [true, true]);
    // cw: range 99.95–100.5 (width 0.55 ∈ [0.5; 1.5]), offset 0 → stop 99.95; sm = 0.2 % → 99.8
    let mut ex = ex_test();
    ex.cs_w = 60;
    ex.cs_lo_m = 1000;
    ex.cs_hi_m = 3000;
    let out = run_rng(t(), Side::Long, &ex, 100.3, Some((99.95, 100.5)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1200));
    assert_eq!(out.floor, [false, false]);
    ex.sm_pm = 200;
    let out = run_rng(t(), Side::Long, &ex, 100.3, Some((99.95, 100.5)));
    assert_eq!((out.kind, out.exit_ms), (ExitKind::HardStop, 1300));
    assert_eq!(out.floor, [true, false]);
}

#[test]
fn sm_key_default_off_validates_and_stays_out_of_fingerprint() {
    let base = Params::base();
    assert_eq!(base.exit.sm_pm, 0);
    assert!(!exit_text(&base.exit).contains("sm_pm"));
    let p = z_params("sl=1 sm=0.2");
    assert!(exit_text(&p.exit).ends_with(", sm_pm: 200 }"));
    for ok in ["nx=1 sm=0.2", "cw=60 cl=1 ch=3 sm=0.2"] {
        assert!(
            super::params::parse_variant(&format!("x {ok}")).is_ok(),
            "{ok}"
        );
    }
    for bad in ["sm=0.2", "sl=1 sm=-0.1"] {
        assert!(
            super::params::parse_variant(&format!("x {bad}")).is_err(),
            "{bad}"
        );
    }
    // the minute engine rejects the key
    assert!(super::cli::reject_tick_only(&z_params("sl=1 sm=0.2"), "sl=1 sm=0.2").is_err());
}

// ───────────────────────── TK-679: priority of candidates (`pr`, `pw`) ─────────────────────────

/// Three coins with the level 100.0 and a signal at minute `t1`: BBB has higher NATR(30) and 15-minute turnover, AAA has higher 60-minute turnover, CCC is between them.
fn prio_world() -> E2World {
    let mut w = natr_world(false);
    w.ex.sn_m = 0;
    w.ex.ent_w_ms = 5000;
    let t1 = w.t1;
    let coin = |name: &str, half: f64, q15: i64, q60: i64| {
        let mut c = flat(t1 + 10, 100.0);
        for m in t1 - 5..t1 + 2 {
            set(&mut c, m, 99.5, 99.5 + half, 99.5 - half, 99.5);
        }
        for m in t1 - 60..t1 {
            c.qv[m] = if m >= t1 - 15 { q15 } else { q60 };
        }
        Sym::from_cols(name, c, Vec::new())
    };
    w.syms = vec![
        coin("AAA", 0.1, 100, 1000),
        coin("BBB", 0.4, 300, 10),
        coin("CCC", 0.2, 200, 500),
    ];
    w
}

/// Portfolio by the signals of the coins of the world `prio_world`: `sigs` — (coin, signal time in ms from the start of the minute, distance to the level); `touch` — the coin
/// whose trade reached the level 800 ms after the signal. The coin's tape: the signal trade, a trade of the side after 900 ms, another at the 12th s,
/// common knockout at the 60th s.
fn prio_run(
    w: &E2World,
    port: &super::params::PortCfg,
    sigs: &[(u16, i64, u32)],
    touch: Option<u16>,
) -> super::tick::TickResult {
    let day = w.t1 / 1440;
    let mut m = HashMap::new();
    let mut v = Vec::new();
    for &(si, off, dist) in sigs {
        let mut ticks = vec![(0, 99.6, false), (off, 99.7, false)];
        if touch == Some(si) {
            ticks.push((off + 800, 100.0, false));
        }
        ticks.push((off + 900, 99.75, false));
        ticks.push((12_000, 99.8, false));
        ticks.push((60_000, 90.0, true));
        let ticks: Vec<Tick> = ticks
            .into_iter()
            .map(|(o, price, bm)| Tick::new(px(price), (w.base + o) as u32, bm))
            .collect();
        m.insert((w.syms[si as usize].name.clone(), day), Arc::new(ticks));
        v.push(TSig {
            ms: w.abs(off),
            sym: si,
            level: 0,
            dist,
            t: w.t1 as u32,
            day: day as u16,
            idx: 1,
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
        });
    }
    super::tick::sort_tsigs(&mut v);
    run_tick(
        &w.syms,
        &v,
        Side::Long,
        &w.ex,
        port,
        &MemSrc(m),
        RunOpts::default(),
    )
}

#[test]
fn prio_keys_parse_validate_default_off_and_minute_engine_rejects() {
    let (_, base) = super::params::parse_variant("x").expect("разбор");
    assert_eq!((base.port.pr, base.port.pw_ms), (0, 0));
    assert_eq!(
        super::params::parse_variant("x pr=0 pw=0")
            .expect("разбор")
            .1,
        base
    );
    let dbg = fingerprint(&base);
    assert!(
        dbg.contains("reentry: 0, busy: true }") && !dbg.contains("pr:"),
        "отпечаток параметров при выключенном приоритете прежний: {dbg}"
    );
    let (_, on) = super::params::parse_variant("x ew=5 pr=2 pw=1000").expect("разбор");
    assert_eq!((on.port.pr, on.port.pw_ms), (2, 1000));
    assert!(fingerprint(&on).contains("busy: true, pr: 2, pw_ms: 1000 }"));
    for bad in [
        "x pr=4",
        "x ew=5 pw=-1",
        "x ew=5 pw=60001",
        "x pw=1000",
        "x ew=5 mk=1 pw=1000",
        "x ew=5 ek=10 pw=1000",
        "x ew=5 xb=0.5 pw=1000",
    ] {
        assert!(super::params::parse_variant(bad).is_err(), "{bad}");
    }
    let (_, pr) = super::params::parse_variant("x pr=1").expect("разбор");
    assert!(super::cli::reject_tick_only(&pr, "x pr=1").is_err());
    assert!(super::cli::reject_tick_only(&on, "x pw").is_err());
}

#[test]
fn prio_values_come_from_closed_minutes_before_the_signal_minute() {
    use super::tick::prio_val;
    let w = prio_world();
    let (a, b) = (&w.syms[0], &w.syms[1]);
    assert!(prio_val(b, w.t1, 1) > prio_val(a, w.t1, 1), "NATR(30): BBB");
    assert_eq!(
        (prio_val(a, w.t1, 2), prio_val(b, w.t1, 2)),
        (1500, 4500),
        "15 минут"
    );
    assert_eq!(
        (prio_val(a, w.t1, 3), prio_val(b, w.t1, 3)),
        (46_500, 4950),
        "60 минут"
    );
    assert_eq!(prio_val(a, w.t1, 0), 0);
    // the signal minute is not part of the value
    let mut c = flat(w.t1 + 10, 100.0);
    c.qv[w.t1] = 777;
    set(&mut c, w.t1, 99.5, 105.0, 95.0, 99.5);
    let s = Sym::from_cols("X", c, Vec::new());
    assert_eq!(
        (
            prio_val(&s, w.t1, 1),
            prio_val(&s, w.t1, 2),
            prio_val(&s, w.t1, 3)
        ),
        (0, 0, 0)
    );
}

#[test]
fn prio_window_ranks_two_candidates_for_the_last_slot_and_delays_the_entry() {
    let w = prio_world();
    // AAA — signal at 10.0 s (closer to the level), BBB — at 10.5 s; one place, window 1 s: decision at 11.0 s, entry at 11.004 s
    let sigs = [(0u16, 10_000i64, 0u32), (1, 10_500, 5)];
    for (pr, win, changed) in [(0, 0u16, 0u64), (1, 1, 1), (2, 1, 1), (3, 0, 0)] {
        let port = port_with(&format!("ew=5 p=1 pw=1000 pr={pr}"));
        let r = prio_run(&w, &port, &sigs, None);
        assert_eq!(r.trades.len(), 1, "pr={pr}");
        let t = &r.trades[0];
        assert_eq!((t.sym, t.entry_ms), (win, w.abs(11_004)), "pr={pr}");
        assert_eq!(t.sig_ms, w.abs(sigs[win as usize].1), "pr={pr}");
        assert_eq!(
            t.entry_px,
            px(if win == 0 { 99.75 } else { 99.7 }),
            "pr={pr}: последняя сделка стороны не позже входа"
        );
        assert_eq!(r.rej, [0, 0, 0, 0, 1, 0], "pr={pr}: проигравший — потолок");
        assert_eq!(r.prio, [1, 1, changed, 1, 0, 0], "pr={pr}");
    }
    // without a window — as before: the first by time takes the place at once, the second — the cap
    for line in ["ew=5 p=1", "ew=5 p=1 pr=1"] {
        let r = prio_run(&w, &port_with(line), &sigs, None);
        let t = &r.trades[0];
        assert_eq!(
            (r.trades.len(), t.sym, t.entry_ms),
            (1, 0, w.abs(10_004)),
            "{line}"
        );
        assert_eq!((r.rej[4], r.prio), (1, [0; 6]), "{line}");
    }
}

#[test]
fn prio_window_opens_only_for_the_last_free_slot() {
    let w = prio_world();
    let sigs = [(0u16, 10_000i64, 0u32), (1, 10_200, 0), (2, 10_400, 0)];
    let r = prio_run(&w, &port_with("ew=5 p=3 pw=1000 pr=1"), &sigs, None);
    let got: Vec<(u16, i64)> = r.trades.iter().map(|t| (t.sym, t.entry_ms)).collect();
    assert_eq!(
        got,
        vec![(0, w.abs(10_004)), (1, w.abs(10_204)), (2, w.abs(11_404))],
        "два свободных места — вход сразу; последнее — через окно"
    );
    assert_eq!((r.rej, r.prio), ([0; 6], [1, 0, 0, 1, 0, 0]));
    // with the keys off the result is the same as the base's
    let (r0, r1) = (
        prio_run(&w, &port_with("ew=5 p=3"), &sigs, None),
        prio_run(&w, &port_with("ew=5 p=3 pr=0 pw=0"), &sigs, None),
    );
    assert_eq!(format!("{:?}", r0.trades), format!("{:?}", r1.trades));
    assert_eq!(r0.trades.len(), 3);
}

#[test]
fn prio_window_drops_a_candidate_whose_level_was_reached_inside_the_window() {
    let w = prio_world();
    let sigs = [(0u16, 10_000i64, 0u32), (1, 10_500, 5)];
    // window 1 s: the trade of BBB at the level (11.3 s) is after the end of the window (11.0 s), it does not interfere with the candidate
    let port = port_with("ew=5 p=1 pw=1000 pr=1");
    let r = prio_run(&w, &port, &sigs, Some(1));
    assert_eq!((r.trades.len(), r.trades[0].sym), (1, 1));
    // window 2 s: the same trade is inside (signal, T = 12.0 s] → BBB is removed, AAA takes the place
    let port = port_with("ew=5 p=1 pw=2000 pr=1");
    let r = prio_run(&w, &port, &sigs, Some(1));
    assert_eq!(r.trades.len(), 1);
    assert_eq!((r.trades[0].sym, r.trades[0].entry_ms), (0, w.abs(12_004)));
    assert_eq!(r.entry_rej, vec![(1, 0, w.abs(10_500), EntryRej::Touched)]);
    assert_eq!((r.rej, r.prio), ([0, 0, 0, 0, 0, 1], [1, 1, 1, 1, 1, 0]));
}

#[test]
fn prio_reorders_same_ms_signals_without_a_window_and_without_delay() {
    let w = prio_world();
    let sigs = [(0u16, 10_000i64, 0u32), (1, 10_000, 5)];
    for (pr, win, moved) in [(0u8, 0u16, 0u64), (1, 1, 2), (2, 1, 2), (3, 0, 0)] {
        let r = prio_run(&w, &port_with(&format!("ew=5 p=1 pr={pr}")), &sigs, None);
        assert_eq!(r.trades.len(), 1, "pr={pr}");
        assert_eq!(
            (r.trades[0].sym, r.trades[0].entry_ms),
            (win, w.abs(10_004)),
            "pr={pr}"
        );
        assert_eq!((r.rej[4], r.prio), (1, [0, 0, 0, 0, 0, moved]), "pr={pr}");
    }
}

// TK-697 (bank № 9): tests of the keys `tn` / `tno` — in a separate file
mod tn_tests;

// TK-706: move-outcome memory — in a separate file
mod memo_tests;

// TK-787 (`rp`): a touch within the signal → fill delay — in a separate file
mod rp_tests;

// ───────────────────────────── TK-683: a group of jobs with one level state ─────────────────────────────

#[test]
fn candidates_group_equals_separate_passes() {
    use super::tick::level_state_key;
    let mut c = level_world();
    // approaches to the level 100 at different depths, turnover appears from minute BORN+61, then a false breakout with a ban
    set(&mut c, BORN + 60, 99.85, 99.95, 99.84, 99.90);
    set(&mut c, BORN + 61, 99.75, 99.80, 99.70, 99.75);
    c.qv[BORN + 61] = 1_000_000_000_000;
    set(&mut c, BORN + 62, 99.55, 99.60, 99.50, 99.55);
    set(&mut c, BORN + 63, 99.85, 99.96, 99.84, 99.90);
    set(&mut c, BORN + 70, 100.00, 100.20, 99.80, 99.85);
    set(&mut c, BORN + 71, 99.85, 99.95, 99.84, 99.90);
    let s = sym(c);
    for fg_m in [0, 500] {
        let mut base = lv_params().sig;
        base.track_pm = 1000;
        base.fg_m = fg_m;
        let mut cfgs = vec![base.clone(); 9];
        cfgs[1].e_pm = 100;
        cfgs[2].e_pm = 500;
        cfgs[3].t1h_u = 1;
        cfgs[4].t24_u = 1;
        cfgs[5].natr_min_pm = 1_000_000;
        (cfgs[6].fr_h_min, cfgs[6].fr_k, cfgs[6].fr_share) = (30, 20, 50);
        cfgs[7].nf = 1;
        (cfgs[8].ev, cfgs[8].ea_m, cfgs[8].el_pm, cfgs[8].eh_pm) = (1, 1000, 50, 400);
        let key = level_state_key(&base);
        assert!(cfgs.iter().all(|x| level_state_key(x) == key));
        let lv = build_levels(&s, &base.lv, Side::Long);
        let refs: Vec<&super::params::SigCfg> = cfgs.iter().collect();
        let mut outs = vec![Vec::new(); cfgs.len()];
        let mut fgs = vec![[0u64; 4]; cfgs.len()];
        candidates_group(
            &s,
            &lv,
            &refs,
            Side::Long,
            &mut outs,
            &mut fgs,
            CandOpts::default(),
        );
        let row = |v: &[super::tick::Cand]| -> Vec<(u32, u32, i64, i64)> {
            v.iter().map(|x| (x.t, x.level, x.lp, x.far)).collect()
        };
        for (k, cfg) in cfgs.iter().enumerate() {
            let (one, fg) = cands_fg(&s, &lv, cfg, Side::Long);
            assert_eq!(row(&outs[k]), row(&one), "задание {k}, fg {fg_m}");
            assert_eq!(fgs[k], fg, "счётчики fg, задание {k}, fg {fg_m}");
        }
        assert!(!outs[0].is_empty(), "база даёт кандидатов");
        assert!(
            outs.iter().any(|o| row(o) != row(&outs[0])),
            "условия выдачи различают задания"
        );
    }
}

#[test]
fn gcd_steps_file_roundtrip() {
    use super::tick::GcdSteps;
    let ticks: Vec<Tick> = [100.0, 100.4, 100.6, 100.5, 100.55]
        .iter()
        .enumerate()
        .map(|(i, &p)| tk(3, i as u32, p, false))
        .collect();
    let s = GcdSteps::of(&ticks);
    let b = s.to_bytes();
    assert_eq!(GcdSteps::from_bytes(&b), Some(s.clone()));
    assert_eq!(
        GcdSteps::from_bytes(&b[..b.len() - 1]),
        None,
        "усечённый файл"
    );
    let mut bad = b.clone();
    bad[0] ^= 1;
    assert_eq!(GcdSteps::from_bytes(&bad), None, "чужая метка");
    assert_ne!(s, GcdSteps::default());
    let empty = GcdSteps::default();
    assert_eq!(GcdSteps::from_bytes(&empty.to_bytes()), Some(empty));
}

/// TK-683: a trade is 12 bytes; `off` and `bm` are returned as they should be, at the day edges too.
#[test]
fn tick_is_12_bytes_and_keeps_off_and_bm() {
    assert_eq!(std::mem::size_of::<Tick>(), 12);
    for off in [0, 1, 59_999, DAY_MS as u32 - 1, DAY_MS as u32] {
        for bm in [false, true] {
            for p in [i64::MIN, -1, 0, 1, 98_0000_0000, i64::MAX] {
                let t = Tick::new(p, off, bm);
                assert_eq!(({ t.px }, t.off(), t.bm()), (p, off, bm));
            }
        }
    }
    assert_ne!(Tick::new(1, 5, false), Tick::new(1, 5, true));
}

// TK-743: the order journal of a trade (`--keep-orders`) — in a separate file
mod orders_tests;

// TK-747: levels without averaging, zakol (a stab through the level), owner freshness (`lm`, `lz`, `fw`, `fz`) — in a separate file
mod owner_tests;

// TK-756: NATR squeeze (`nq`, `nr`, `nb`) instead of the absolute threshold — in a separate file
mod sq_tests;

// TK-761: consolidation at the level (`fq`, `fqb`) and a sharp approach (`ra`, `raw`) — in a separate file
mod fq_tests;

// TK-773b: sloped line on minute bars (`jw`)
mod jline_tests;

// TK-799: adaptive trail (`tw`)
mod tw_tests;

// TK-800: exit side (`xs`), top of the zone (`ez`), `rt` after a take of any lot of the position (`rd`)
mod tk800_tests;

// TK-789: protections against the 4 % stop (`lt`, `av`, `sx`)
mod tk789_tests;

// TK-808 (`gk`): first lot ladder — in a separate file
mod flot_tests;

// TK-808 (`pl`): place of the first lot inside the consolidation — in a separate file
mod place_tests;

// TK-811: weak breakout (zakol of the cascade `kc`, leg with volume `ov`, skip / mark `wm`) — in a separate file
mod weak_tests;

// TK-813: development of the sloped line — line bars `jt`, stop of the first lot `ps`, share of the second lot on line signals `jq`
mod tk813_tests;

// TK-814: shape of the line breakout — turnover of the 15 min before the breakout `jv`, line age `jn`, a rejected line = zone `e`
mod tk814_tests;

// TK-815: stretching R:R — the second lot by a stop order beyond the level `e2x`
mod tk815_tests;

// TK-825: external entries `--ext-entries` — a file row as a phase 1 signal, long and short are mirrored
mod ext_tests;

// TK-827: position management — targets and trail anchors by round numbers and levels `rnt`, `rns`, `lvs`
mod tk827_tests;

// TK-832: re-breakout after a zakol — keys `sw`, `swr`, `swd`, `swt`
mod tk832_tests;
// TK-834: exit trigger by the opposite side `xc` and the exit price at the order's arrival `xp`
mod tk834_tests;
// TK-847: coin activity filter `nc24` (aggTrades in the 24 h before the candidate minute)
mod tk847_tests;
mod tk852_tests;
// TK-936: the entry ladder `lq`
mod tk893_tests;
mod tk936_tests;
// TK-855: watched levels of the paper bot (`P42_WATCH`)
mod tk855_tests;
mod tk865_tests;
// TK-929: far-part remedies — lot 2 only (`fpl`), breakeven after X NATR (`fzb`), alt-bounce exit (`fzy`), pre-entry alt fall (`fzm`)
mod tk929_tests;
// TK-870: `fu` (a dropped candidate uses up its level) and `rm`/`rx` (maker return exit)
mod tk870_tests;
// TK-951: external entry / exit times (`xe`, `xx`, file `P42_XE`)
mod tk951_tests;
// TK-954: skip / cut lot 2 at an external moment (`xk`, `x2c`, file `P42_XE`)
mod tk954_tests;
// TK-953: lot 2 / an add-on lot at an external time (`x2`, `x2m`, `x2f`, `x2q`)
mod tk953_tests;
// TK-968: the stop to the entry price at an external moment (`xbe`)
mod tk968_tests;
// TK-985: lot 1's stop while lot 2 is pending `s1`
mod tk985_tests;
// TK-999: the stuck-position exit on a busy coin `sk`, `skf`, `sre`
mod tk999_tests;
// TK-1038: the return pause from the break `rw` and the retest re-sell `rre`
mod tk1038_tests;
// TK-1044: the external entry without the anchor gate `xea`
mod tk1044_tests;

// TK-883: the live hot-hour column (`--ftab @hot`) — the TK-874 / TK-878 tape feature from the engine's own trades.

fn hk(offs: &[u32]) -> Vec<Tick> {
    offs.iter()
        .map(|&o| Tick::new(px(100.0), o, false))
        .collect()
}

#[test]
fn hot_counts_windows_are_strictly_before_the_signal_and_cross_midnight() {
    const H: u32 = 3_600_000;
    const D: u32 = 86_400_000;
    // signal at 00:30: the 60 min window starts at 23:30 of the previous day (the print exactly there counts), the 24 h window — from 00:30 of the previous day
    let prev = hk(&[D - 2 * H, D - H + 1_800_000, D - 1]);
    let cur = hk(&[10, 1_000_000, 1_800_000, 1_800_000, 1_800_001]);
    assert_eq!(hot_counts(Some(&prev), &cur, 1_800_000), (4, 5));
    // the prints AT the signal millisecond are not counted; no previous day file: the current day only
    assert_eq!(hot_counts(None, &cur, 1_800_000), (2, 2));
    // late in the day the previous day enters the 24 h window only, from the same time of its day
    let off = 5 * H;
    let cur = hk(&[H, 4 * H + 1, 5 * H - 1, 5 * H]);
    let prev = hk(&[off - 1, off, off + 7]);
    assert_eq!(hot_counts(Some(&prev), &cur, off), (2, 5));
}

#[test]
fn hot_h3_threshold_is_inclusive_and_no_prints_is_undefined() {
    assert_eq!(hot_h3(5, 96), 1.0, "5 / (96 / 24) = 1.25 exactly: hot");
    assert_eq!(hot_h3(4, 96), 0.0);
    assert_eq!(hot_h3(0, 1000), 0.0);
    assert!(
        hot_h3(0, 0).is_nan(),
        "no print in the 24 h: undefined, the candidate passes"
    );
}

#[test]
fn live_hot_table_drops_the_hot_candidate_and_keeps_the_quiet_and_the_missing_one() {
    const S: i64 = 43_200_000; // signal at 12:00
    let day = 5usize;
    // the previous day: a print every 90 s (960); the current day before 12:00 — TEST: 100 prints before 11:00 + 240 in the last hour, OTHER: a print every 90 s (480)
    let prev: Vec<u32> = (0..960).map(|i| i * 90_000).collect();
    let mut hot: Vec<u32> = (0..100).map(|i| i * 396_000).collect();
    hot.extend((0..240).map(|i| 39_600_000 + i * 15_000 + 1));
    let quiet: Vec<u32> = (0..480).map(|i| i * 90_000).collect();
    let mut m = HashMap::new();
    for (name, today) in [("TEST", &hot), ("OTHER", &quiet)] {
        m.insert((name.to_string(), day - 1), Arc::new(hk(&prev)));
        m.insert((name.to_string(), day), Arc::new(hk(today)));
    }
    let src = MemSrc(m);
    let syms: Vec<Sym> = ["TEST", "OTHER", "GONE"]
        .iter()
        .map(|n| Sym::from_cols(n, flat(10, 100.0), Vec::new()))
        .collect();
    let mk = |s: u16, off: i64| TSig {
        ms: day as i64 * DAY_MS + off,
        sym: s,
        level: 0,
        dist: 0,
        t: (day * 1440) as u32 + (off / 60_000) as u32,
        day: day as u16,
        idx: 0,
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
    let sigs = vec![vec![mk(0, S), mk(1, S), mk(0, S), mk(1, S + 1), mk(2, S)]];
    let t = FeatTab::live_hot(&sigs, &syms, &src);
    assert_eq!(t.rows(), 4, "a key (coin, ms) once");
    let (h, a, b) = (
        t.col("h3").expect("h3"),
        t.col("n60").expect("n60"),
        t.col("nc24").expect("nc24"),
    );
    let val = |c: usize, i: usize| t.value(c, sigs[0][i].sym, sigs[0][i].ms).expect("key");
    // TEST: 240 prints in the last hour (the 100 earlier ones are before 11:00), 340 today + 480 of the previous day from 12:00 -> 240 / (820 / 24) = 7.0 -> hot
    assert_eq!((val(a, 0), val(b, 0), val(h, 0)), (240.0, 820.0, 1.0));
    // OTHER: the print at exactly 11:00 counts (40), 480 + 480 -> 40 / (960 / 24) = 1.0 -> quiet; one ms later the print at 11:00 leaves the hour (39) and the previous day's print at 12:00 leaves the 24 h window (959)
    assert_eq!((val(a, 1), val(b, 1), val(h, 1)), (40.0, 960.0, 0.0));
    assert_eq!((val(a, 3), val(b, 3), val(h, 3)), (39.0, 959.0, 0.0));
    // a coin-day without a file: no value, passes
    assert!(val(h, 4).is_nan());
    // the same decision through the skip set (`fu`): only the hot candidate is dropped (twice in the stream)
    let (set, st) = skip_set(&sigs[0], &t, h, true, 0.5);
    assert_eq!(set.len(), 1);
    assert!(set.contains(&(0, sigs[0][0].ms)));
    assert_eq!((st.cands, st.dropped, st.no_key, st.no_value), (5, 2, 0, 1));
}

// TK-885: the S1 columns of the live table (3-day rise band, size ×1,5) — TK-881 `ftab_ctx.py` definition, causal.

#[test]
fn rise3_uses_only_closed_minutes_carries_holes_and_the_band_is_inclusive() {
    let mut c = flat(6000, 100.0);
    // minute 679 = e − 4320 for a signal in minute 5000 (e = 4999); the close at 4999 is 120 → +20 % (in the band)
    c.c[679] = px(100.0);
    c.c[4999] = px(120.0);
    // the signal minute itself and the next one must not be read for the signal in minute 5000
    c.c[5000] = px(134.0);
    let s = sym(c);
    let m = |minute: i64| rise3(&s, minute * 60_000 + 30_000);
    assert_eq!(m(5000), 100.0 * (1.2 - 1.0));
    assert_eq!(rise3_s1(m(5000)), 1.0);
    // one minute later e = 5000 (134) and j = 680 (100): 34 % — above the band
    assert_eq!(m(5001), 100.0 * (1.34 - 1.0));
    assert_eq!(rise3_s1(m(5001)), 0.0);
    // not 3 days of history yet: undefined (no size-up)
    assert!(m(4000).is_nan());
    assert!(rise3_s1(m(4000)).is_nan());
    // the band edges are inclusive, outside is 0, undefined stays undefined
    assert_eq!(rise3_s1(13.5), 1.0);
    assert_eq!(rise3_s1(33.8), 1.0);
    assert_eq!(rise3_s1(13.499), 0.0);
    assert_eq!(rise3_s1(33.801), 0.0);
    assert_eq!(rise3_s1(-5.0), 0.0);
    // a hole (no trade, `o == 0`) at the last closed minute carries the last close, as `ffill` of the python table
    let mut c = flat(6000, 100.0);
    c.c[3999] = px(115.0);
    for k in 4000..5100 {
        c.o[k] = 0;
        c.h[k] = 0;
        c.l[k] = 0;
        c.c[k] = 0;
    }
    let h = sym(c);
    assert_eq!(rise3(&h, 5000 * 60_000), 100.0 * (1.15 - 1.0));
    // no bar at all before: undefined
    let mut c = flat(6000, 100.0);
    for k in 0..700 {
        c.o[k] = 0;
        c.c[k] = 0;
    }
    assert!(
        rise3(&sym(c), 5000 * 60_000).is_nan(),
        "no close at or before e − 4320"
    );
}

#[test]
fn live_table_carries_m3_and_s1_next_to_h3() {
    let mut c = flat(6000, 100.0);
    c.c[679] = px(100.0);
    c.c[4999] = px(120.0);
    let syms = vec![sym(c)];
    let day = 3usize; // minute 5000 = day 3 (4320 …) 680 min in
    let ms = 5000 * 60_000;
    let sg = TSig {
        ms,
        sym: 0,
        level: 0,
        dist: 0,
        t: 5000,
        day: day as u16,
        idx: 0,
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
    let t = FeatTab::live_hot(&[vec![sg]], &syms, &MemSrc(HashMap::new()));
    let (h, m, s1) = (
        t.col("h3").expect("h3"),
        t.col("m3").expect("m3"),
        t.col("s1").expect("s1"),
    );
    assert!(
        t.value(h, 0, ms).expect("key").is_nan(),
        "no tape file: no h3"
    );
    assert_eq!(t.value(m, 0, ms), Some(100.0 * (1.2 - 1.0)));
    assert_eq!(t.value(s1, 0, ms), Some(1.0));
}

// TK-886 (В-256): the night skip frozen into the P-42 base — the column `s0004` of the live table.

#[test]
fn night_flag_covers_00_to_0359_gmt4_and_not_0400() {
    const H: i64 = 3_600_000;
    // UTC 20:00 = 00:00 GMT+4 (night starts), 23:59:59.999 UTC = 03:59:59.999 GMT+4 (night), UTC 00:00 = 04:00 GMT+4 (not night)
    assert_eq!(night_s0004(20 * H), 1.0);
    assert_eq!(
        night_s0004(20 * H - 1),
        0.0,
        "19:59:59.999 UTC = 23:59 GMT+4 of the day before"
    );
    assert_eq!(night_s0004(24 * H - 1), 1.0);
    assert_eq!(night_s0004(24 * H), 0.0, "04:00:00.000 GMT+4 is not night");
    assert_eq!(night_s0004(12 * H), 0.0);
    // the same on any day of the window (ms counted from a UTC-midnight T0)
    for d in [0i64, 1, 7, 100] {
        assert_eq!(night_s0004(d * DAY_MS + 21 * H), 1.0);
        assert_eq!(night_s0004(d * DAY_MS + 3 * H), 0.0);
    }
    // hot OR night: night wins, otherwise `h3` (NaN passes)
    assert_eq!(hot_or_night(0.0, 1.0), 1.0);
    assert_eq!(hot_or_night(f64::NAN, 1.0), 1.0);
    assert_eq!(hot_or_night(1.0, 0.0), 1.0);
    assert_eq!(hot_or_night(0.0, 0.0), 0.0);
    assert!(hot_or_night(f64::NAN, 0.0).is_nan());
}

#[test]
fn live_night_table_needs_no_tape_and_the_skip_set_drops_only_night_signals() {
    const H: i64 = 3_600_000;
    let day = 5usize;
    // no trade day at all (MemSrc empty): `s0004` is still defined, `h3` is NaN
    let src = MemSrc(HashMap::new());
    let syms: Vec<Sym> = ["TEST", "OTHER"]
        .iter()
        .map(|n| Sym::from_cols(n, flat(10, 100.0), Vec::new()))
        .collect();
    let mk = |s: u16, off: i64| TSig {
        ms: day as i64 * DAY_MS + off,
        sym: s,
        level: 0,
        dist: 0,
        t: (day * 1440) as u32 + (off / 60_000) as u32,
        day: day as u16,
        idx: 0,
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
    // 21:30 UTC = 01:30 GMT+4 (night), 02:00 UTC = 06:00 (day), 20:00 UTC = 00:00 (night), 19:59 UTC = 23:59 (day)
    let sigs = vec![vec![
        mk(0, 21 * H + 1_800_000),
        mk(1, 2 * H),
        mk(1, 20 * H),
        mk(0, 20 * H - 60_000),
    ]];
    let t = FeatTab::live_cols(&sigs, &syms, &src, false);
    let (n, hn) = (t.col("s0004").expect("s0004"), t.col("h3n").expect("h3n"));
    let flags: Vec<f64> = sigs[0]
        .iter()
        .map(|s| t.value(n, s.sym, s.ms).expect("key"))
        .collect();
    assert_eq!(flags, vec![1.0, 0.0, 1.0, 0.0]);
    // h3n without a tape: night -> 1, the rest NaN (passes)
    assert_eq!(t.value(hn, 0, sigs[0][0].ms), Some(1.0));
    assert!(t.value(hn, 1, sigs[0][1].ms).expect("key").is_nan());
    // the skip set (`fu`): only the night signals leave the stream
    let (set, st) = skip_set(&sigs[0], &t, n, true, 0.5);
    assert_eq!(set.len(), 2);
    assert!(set.contains(&(0, sigs[0][0].ms)) && set.contains(&(1, sigs[0][2].ms)));
    assert_eq!((st.cands, st.dropped, st.no_key, st.no_value), (4, 2, 0, 0));
}
// TK-1049: funding coverage line of the run
mod tk1049_tests;

/// TK-1051: the GCD sidecar directory — the signal cache first, then the tick store, else none.
#[test]
fn gcd_dir_is_sig_cache_then_tick_store_then_none() {
    use super::sigcache::SigCacheOpts;
    use super::store::StoreOpts;
    use super::tick_cli::gcd_dir_of;
    use std::path::PathBuf;
    let st = StoreOpts {
        dir: PathBuf::from("/s/tick-store"),
        cap_gb: 1,
        min_free_gb: 1,
    };
    let sc = SigCacheOpts {
        dir: PathBuf::from("/s/sigc"),
        min_free_gb: 1,
    };
    assert_eq!(
        gcd_dir_of(Some(&sc), Some(&st)),
        Some(PathBuf::from("/s/sigc/gcd"))
    );
    assert_eq!(
        gcd_dir_of(None, Some(&st)),
        Some(PathBuf::from("/s/tick-store/gcd"))
    );
    assert_eq!(gcd_dir_of(None, None), None);
}

/// TK-1051: lookback days of the entries: `MK_TICK_DAYS` days before each entry day, distinct, early days first, never below day 0.
#[test]
fn lookback_days_are_distinct_ordered_and_clamped() {
    use super::tick::{DAY_MS, MK_TICK_DAYS};
    use super::tick_cli::lookback_days;
    let d0 = 100usize;
    let entries = vec![
        (3u16, (d0 as i64) * DAY_MS + 5),
        (3u16, (d0 as i64) * DAY_MS + 99),
        (1u16, ((d0 + 1) as i64) * DAY_MS),
        (7u16, 2 * DAY_MS + 1),
    ];
    let v = lookback_days(entries.into_iter());
    assert!(v.windows(2).all(|w| (w[0].1, w[0].0) < (w[1].1, w[1].0)));
    let c3: Vec<usize> = v.iter().filter(|p| p.0 == 3).map(|p| p.1).collect();
    assert_eq!(c3, (d0 - MK_TICK_DAYS..d0).collect::<Vec<_>>());
    let c1: Vec<usize> = v.iter().filter(|p| p.0 == 1).map(|p| p.1).collect();
    assert_eq!(c1, (d0 + 1 - MK_TICK_DAYS..d0 + 1).collect::<Vec<_>>());
    let c7: Vec<usize> = v.iter().filter(|p| p.0 == 7).map(|p| p.1).collect();
    assert_eq!(c7, vec![0, 1]);
}

/// TK-1051: only the keys that call `tick_at` ask for the prefetch.
#[test]
fn needs_tick_only_for_price_step_keys() {
    use super::tick_cli::needs_tick;
    let mut p = Params::base();
    assert!(!needs_tick(&p));
    p.exit.rm = 1;
    assert!(needs_tick(&p));
    p.exit.rm = 0;
    p.mk = 1;
    assert!(needs_tick(&p));
    p.mk = 0;
    p.exit.e2t = 3;
    assert!(needs_tick(&p));
}

/// TK-1054: lines of a `--jobs` file — two fields, comments and empty lines skipped, a repeated output directory refused.
#[test]
fn jobs_file_lines_and_refusals() {
    use super::tick_cli::parse_jobs;
    use std::path::PathBuf;
    let ok = parse_jobs("# c\n\n/v/a.txt /o/a\n/v/b.txt\t/o/b  \n").unwrap();
    assert_eq!(
        ok,
        vec![
            (PathBuf::from("/v/a.txt"), PathBuf::from("/o/a")),
            (PathBuf::from("/v/b.txt"), PathBuf::from("/o/b"))
        ]
    );
    assert!(parse_jobs("/v/a.txt\n").is_err(), "one field");
    assert!(parse_jobs("/v/a.txt /o/a /x\n").is_err(), "three fields");
    assert!(
        parse_jobs("/v/a /o/a\n/v/b /o/a\n").is_err(),
        "same out twice"
    );
    assert!(parse_jobs("# only a comment\n\n").is_err(), "no jobs");
}

/// TK-1054: `breakout tick` takes either `--variants` with `--out` (one job) or `--jobs`; any mix is refused by the parser.
#[test]
fn tick_keys_variants_out_or_jobs() {
    use super::cli::BreakoutCommand;
    use clap::Parser;
    #[derive(Parser)]
    #[command(no_binary_name = true)]
    struct Req {
        #[command(subcommand)]
        cmd: BreakoutCommand,
    }
    let base = ["tick", "--cache", "/c", "--trades", "/t"];
    let parse = |extra: &[&str]| {
        Req::try_parse_from(base.iter().chain(extra.iter()).copied()).map(|r| r.cmd)
    };
    assert!(parse(&["--variants", "v", "--out", "o"]).is_ok());
    assert!(parse(&["--jobs", "j"]).is_ok());
    assert!(parse(&[]).is_err(), "neither");
    assert!(parse(&["--variants", "v"]).is_err(), "variants without out");
    assert!(parse(&["--out", "o"]).is_err(), "out without variants");
    assert!(
        parse(&["--jobs", "j", "--out", "o"]).is_err(),
        "jobs with out"
    );
    assert!(parse(&["--jobs", "j", "--variants", "v", "--out", "o"]).is_err());
}

/// TK-1054: the call's jobs — one `--variants`/`--out` pair is one job; the `--jobs` file is read from disk.
#[test]
fn jobs_of_one_pair_or_file() {
    use super::tick_cli::jobs_of;
    use std::path::{Path, PathBuf};
    let one = jobs_of(Some("v".into()), Some("o".into()), None).unwrap();
    assert_eq!(one, vec![(PathBuf::from("v"), PathBuf::from("o"))]);
    assert!(jobs_of(None, None, None).is_err());
    let f = std::env::temp_dir().join(format!("tk1054-jobs-{}.txt", std::process::id()));
    std::fs::write(&f, "a b\nc d\n").unwrap();
    let two = jobs_of(None, None, Some(&f)).unwrap();
    let _ = std::fs::remove_file(&f);
    assert_eq!(two.len(), 2);
    assert!(jobs_of(None, None, Some(Path::new("/no/such/jobs.txt"))).is_err());
}
