//! TK-965 amendment 8 policy engine tests: kernels, network gradient, hand-made paths for every order type (strict-through +
//! queue limits, trailing stop / take, liquidation on mark, death and restart, funding, fills beyond the ladder), the stretch
//! monoid, noise-after-t, merged == unmerged, the transition-closing guard.

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

use super::env::*;
use super::gemm::{gemm_nn, gemm_tn};
use super::net::{self, Net, Work, N_PARAM};
use super::sweep::{build_mf, run_arm, Arm, ArmCfg};
use super::*;
use crate::pump::label::{FEE, FEE_MAKER, LAT_NS};
use crate::pump::pass::{Decisions, Market, NF, NS_S};
use crate::pump::runs::Rng;

const TICK: f64 = 100.0;
const MID: i64 = 10_000_000; // 0.1000 in e8: every price is exact in f32
const T0: i64 = 1_700_000_000 * NS_S;

fn px_of(offset_ticks: i64) -> i64 {
    MID + offset_ticks * 100
}

/// Hand-made market builder.
#[derive(Default)]
struct B {
    trades: Vec<(i64, i64, bool, f64)>,
    ladders: Vec<(i64, i64)>,
    marks: Vec<(i64, i64)>,
    funding: Vec<(i64, f64)>,
    levels: usize,
}

impl B {
    fn new() -> Self {
        B {
            levels: 20,
            ..Default::default()
        }
    }

    /// One trade, one ladder centred on the price and one mark per second at +0.5 s; price offset `path(s)` in ticks.
    fn grid(&mut self, secs: i64, usd: f64, path: impl Fn(i64) -> i64) {
        for s in 0..secs {
            let ts = T0 + s * NS_S + NS_S / 2;
            let px = px_of(path(s));
            self.trades.push((ts, px, s % 2 == 0, usd));
            self.ladders.push((ts, px));
            self.marks.push((ts, px));
        }
    }

    fn build(mut self, dec_ts: &[i64], sigma: f32) -> (Market, Decisions) {
        self.trades.sort_by_key(|x| x.0);
        self.ladders.sort_by_key(|x| x.0);
        self.marks.sort_by_key(|x| x.0);
        let mut m = Market::default();
        for &(ts, px, buy, usd) in &self.trades {
            m.tr_ts.push(ts);
            m.tr_px.push(px);
            m.tr_buy.push(buy);
            m.tr_usd.push(usd);
        }
        m.lad_start.push(0);
        for &(ts, mid) in &self.ladders {
            for k in 1..=self.levels as i64 {
                m.lad.push([(mid + k * 100) as f32, (k * 1000) as f32]);
            }
            for k in 1..=self.levels as i64 {
                m.lad.push([(mid - k * 100) as f32, (k * 1000) as f32]);
            }
            m.lad_na.push(self.levels as u16);
            m.lad_start.push(m.lad.len() as u32);
            m.b_ts.push(ts);
            m.b_lad.push(m.lad_na.len() as u32 - 1);
        }
        for &(ts, px) in &self.marks {
            m.mk_ts.push(ts);
            m.mk_px.push(px);
        }
        m.funding = self.funding;
        m.build_sec_index();
        m.rebuild_cums();
        let n = dec_ts.len();
        let dec = Decisions {
            t: dec_ts.to_vec(),
            etype: vec![0; n],
            feat: vec![0.0; n * NF],
            sigma5: vec![sigma; n],
            ..Default::default()
        };
        (m, dec)
    }
}

fn act(expo: usize, exec: Exec, lev: u32, stop: Ord2, take: Ord2) -> Act {
    Act {
        target_usd: EXPO_GRID[expo] * BOUND_USD,
        exec,
        lev,
        stop,
        take,
        keep_size: false,
    }
}

/// The per-point flow of the sweep for one session.
fn drive(s: &mut Sess, e: &Env, acts: &[Option<Act>], log: &mut VecLog) {
    for (d, a) in acts.iter().enumerate() {
        log.d = d as u32;
        if d > 0 {
            s.scan(e, &e.win_a(d), log);
        }
        s.checkpoint(e, d, log);
        s.run_pending(e, log);
        s.scan(e, &e.win_b(d), log);
        if let Some(a) = a {
            s.act(e, d, a, log);
        }
    }
}

const IDX_1_64: usize = 11; // +1/64 of the bound
/// Its notional.
const POS: f64 = BOUND_USD / 64.0;

#[test]
fn limit_fills_only_strictly_through_and_behind_the_queue() {
    for (extra_sell_usd, expect_fill) in [(1500.0, true), (400.0, false)] {
        let mut b = B::new();
        b.grid(20, 100.0, |_| 0);
        let dec_ts = [T0 + 2 * NS_S, T0 + 15 * NS_S];
        // the limit: 0.02 σ5 = 20 ticks below p0 (the 20th bid level, $1,000 resting there)
        let probe = {
            let mut bb = B::new();
            bb.grid(20, 100.0, |_| 0);
            bb.build(&dec_ts, 0.01)
        };
        let (m0, d0) = probe;
        let e0 = Env::new(&m0, &d0, T0 + 30 * NS_S, TICK);
        let mut s0 = Sess::flat();
        s0.act(
            &e0,
            0,
            &act(IDX_1_64, Exec::Limit(0.02), 1, Ord2::None, Ord2::None),
            &mut NoLog,
        );
        assert!(s0.lim.on && s0.lim.buy);
        let lpx = s0.lim.px as i64;
        assert!((lpx - (MID - 2000)).abs() <= 200, "limit at {lpx}");
        assert_eq!(s0.lim.queue, 1000.0, "queue ahead at the 20th level");
        // trades after the order (arrival T0 + 2.004 s): touches, then a strict print
        b.trades.push((T0 + 5 * NS_S, lpx, false, 900.0)); // sell at the level: cum 900
        b.trades
            .push((T0 + 6 * NS_S, lpx, false, extra_sell_usd - 900.0)); // cum = extra
        b.trades.push((T0 + 7 * NS_S, lpx, false, 1.0)); // still only at the level: no strict print → no fill
        b.trades.push((T0 + 9 * NS_S, lpx - 100, true, 1.0)); // a print strictly through (any aggressor)
        let (m, dec) = b.build(&dec_ts, 0.01);
        let e = Env::new(&m, &dec, T0 + 30 * NS_S, TICK);
        let mut s = Sess::flat();
        let mut log = VecLog::default();
        // before the strict print nothing fills even though the queue is exhausted
        drive(
            &mut s,
            &e,
            &[
                Some(act(IDX_1_64, Exec::Limit(0.02), 1, Ord2::None, Ord2::None)),
                None,
            ],
            &mut log,
        );
        assert_eq!(log.v.len(), if expect_fill { 1 } else { 0 });
        if expect_fill {
            let f = log.v[0];
            assert_eq!(f.kind, K_LIMIT);
            assert_eq!(
                f.t,
                T0 + 9 * NS_S,
                "filled at the strict print, not at the touch"
            );
            assert_eq!(f.px, lpx as f64);
            assert!((s.vwap - lpx as f64).abs() < 1e-9);
            let usd = s.qty * lpx as f64;
            assert!(
                (f.pnl as f64 + usd * FEE_MAKER).abs() < 1e-3,
                "maker fee {} {}",
                f.pnl,
                usd * FEE_MAKER
            );
            assert!(!s.lim.on);
        } else {
            assert!(s.lim.on && s.qty == 0.0, "queue not exhausted: no fill");
        }
    }
}

/// Independent tick-by-tick replica of a long position with a trailing stop; returns (trigger ts, stop level) of the first
/// hit, the engine must exit 4 ms later.
fn brute_trailing_stop(m: &Market, from: i64, p0: f64, dist: f64, tick: f64) -> Option<(i64, f64)> {
    let mut best = p0;
    let mut lvl = (p0 * (1.0 - dist) / tick).round() * tick;
    for i in 0..m.tr_ts.len() {
        if m.tr_ts[i] <= from {
            continue;
        }
        let px = m.tr_px[i] as f64;
        if px <= lvl {
            return Some((m.tr_ts[i], lvl));
        }
        if px > best {
            best = px;
            let l = (px * (1.0 - dist) / tick).round() * tick;
            if l > lvl {
                lvl = l;
            }
        }
    }
    None
}

#[test]
fn trailing_stop_follows_the_best_price_and_fires_with_latency() {
    let mut b = B::new();
    b.grid(
        80,
        100.0,
        |s| if s < 20 { 20 * s } else { 400 - 20 * (s - 20) },
    );
    let dec_ts = [T0 + 2 * NS_S, T0 + 79 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 90 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    let stop = Ord2::New(0.1, true);
    drive(
        &mut s,
        &e,
        &[Some(act(IDX_1_64, Exec::Market, 1, stop, Ord2::None)), None],
        &mut log,
    );
    assert!(s.qty == 0.0, "the stop fired");
    let p0 = e.pts[0].p0;
    let (tt, lvl) =
        brute_trailing_stop(&m, e.pts[0].q, p0, 0.1 * 0.01, TICK).expect("brute force stop");
    let f = log.v.iter().find(|f| f.kind == K_STOP).expect("stop fill");
    // exit at trigger + 4 ms, sold at the best bid of the ladder of that moment (one tick below the mid of the last trade)
    let j = m.tr_ts.partition_point(|&x| x < tt);
    assert!(
        f.t >= tt + LAT_NS && f.t <= tt + LAT_NS + 1,
        "exit time {} trigger {}",
        f.t,
        tt
    );
    assert!(
        (f.px - (m.tr_px[j] as f64 - 100.0)).abs() < 2.0,
        "fill {} trade {}",
        f.px,
        m.tr_px[j]
    );
    assert!(f.px <= lvl + 1.0);
    // and the level really trailed: the exit is far above the initial stop
    assert!(f.px > MID as f64 * 1.002);
}

#[test]
fn fixed_take_is_a_maker_limit_strictly_through() {
    let mut b = B::new();
    b.grid(60, 300.0, |s| 20 * s);
    let dec_ts = [T0 + 2 * NS_S, T0 + 50 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 59 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    let take = Ord2::New(0.2, false); // 0.2 σ5 = 0.2 % = 200 ticks above p0
    drive(
        &mut s,
        &e,
        &[Some(act(IDX_1_64, Exec::Market, 1, Ord2::None, take)), None],
        &mut log,
    );
    let f = log.v.iter().find(|f| f.kind == K_TAKE).expect("take fill");
    let tpx = (e.pts[0].p0 * 1.002 / TICK).ceil() * TICK;
    assert_eq!(f.px, tpx);
    // the first sell-side… buy-aggressor print through the level that completes the $ behind it
    let mut cum = 0.0;
    let mut strict = false;
    let mut want = None;
    for i in 0..m.tr_ts.len() {
        if m.tr_ts[i] <= e.pts[0].q {
            continue;
        }
        let px = m.tr_px[i] as f64;
        if px >= tpx {
            if m.tr_buy[i] {
                cum += m.tr_usd[i];
            }
            if px > tpx {
                strict = true;
            }
            if strict && cum >= s.take.queue.max(0.0) + POS {
                want = Some(m.tr_ts[i]);
                break;
            }
        }
    }
    assert_eq!(Some(f.t), want);
    assert!(s.qty == 0.0 && !s.take.on && !s.stop.on);
}

#[test]
fn trailing_take_activates_in_profit_then_trails_and_exits_at_market() {
    let mut b = B::new();
    // +20 ticks a second to s = 19 (the best), then −20 ticks a second
    b.grid(
        60,
        600.0,
        |s| if s < 20 { 20 * s } else { 380 - 20 * (s - 19) },
    );
    let dec_ts = [T0 + 2 * NS_S, T0 + 58 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 59 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    // trailing take: activation 0.1 σ5 = 0.1 % above p0 in profit, callback 0.1 % from the best price since
    drive(
        &mut s,
        &e,
        &[
            Some(act(
                IDX_1_64,
                Exec::Market,
                1,
                Ord2::None,
                Ord2::New(0.1, true),
            )),
            None,
        ],
        &mut log,
    );
    assert!(s.take.on || s.qty == 0.0);
    let entry = log.v.iter().find(|f| f.kind == K_MARKET).expect("entry");
    // replica: activation print, then callback
    let dist = 0.1 * 0.01;
    let act_px = (e.pts[0].p0 * (1.0 + dist) / TICK).ceil() * TICK;
    let (mut active, mut best, mut hit) = (false, 0.0f64, None);
    for i in 0..m.tr_ts.len() {
        if m.tr_ts[i] <= e.pts[0].q {
            continue;
        }
        let px = m.tr_px[i] as f64;
        if !active {
            if px >= act_px && px > entry.px {
                active = true;
                best = px;
            }
        } else {
            if px <= best * (1.0 - dist) {
                hit = Some((m.tr_ts[i], px));
                break;
            }
            if px > best {
                best = px;
            }
        }
    }
    let (tt, tpx) = hit.expect("the replica exits");
    let f = log.v.iter().find(|f| f.kind == K_TAKE).expect("take exit");
    assert!(
        f.t >= tt + LAT_NS && f.t <= tt + LAT_NS + 1,
        "exit {} trigger {}",
        f.t,
        tt
    );
    // a market order: sold at the best bid of that moment, taker fee
    assert!((f.px - (tpx - 100.0)).abs() < 2.0, "{} {}", f.px, tpx);
    assert!(
        (f.fee as f64 - FEE * POS).abs() < 0.01,
        "taker fee {}",
        f.fee
    );
    assert!(s.qty == 0.0 && !s.take.on);
    // never active at a loss: a take whose activation level the price never reaches stays dormant
    let mut b2 = B::new();
    b2.grid(60, 600.0, |s| -10 * s);
    let (m2, dec2) = b2.build(&dec_ts, 0.01);
    let e2 = Env::new(&m2, &dec2, T0 + 59 * NS_S, TICK);
    let (mut s2, mut log2) = (Sess::flat(), VecLog::default());
    drive(
        &mut s2,
        &e2,
        &[
            Some(act(
                IDX_1_64,
                Exec::Market,
                1,
                Ord2::None,
                Ord2::New(0.1, true),
            )),
            None,
        ],
        &mut log2,
    );
    assert!(
        s2.qty > 0.0 && s2.take.on && !s2.take.act,
        "dormant at a loss"
    );
    assert!(log2.v.iter().all(|f| f.kind != K_TAKE));
}

#[test]
fn liquidation_on_the_mark_price_loses_the_margin() {
    let mut b = B::new();
    b.grid(90, 100.0, |s| -100 * s);
    let dec_ts = [T0 + 2 * NS_S, T0 + 85 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 89 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    drive(
        &mut s,
        &e,
        &[
            Some(act(IDX_1_64, Exec::Market, 20, Ord2::None, Ord2::None)),
            None,
        ],
        &mut log,
    );
    assert_eq!(s.seg.liqs, 1);
    assert_eq!(s.qty, 0.0);
    let liq = log
        .v
        .iter()
        .find(|f| f.kind == K_LIQ)
        .expect("liquidation fill");
    // the fills carry the leverage and the distance to the liquidation price (first bracket: 1 − (1 − 1/20) / (1 − 0.025) = 2.564 %)
    let entry_fill = log.v.iter().find(|f| f.kind == K_MARKET).expect("entry");
    assert_eq!(entry_fill.lev, 20);
    assert!(
        (entry_fill.liq_dist_bps - 256.41).abs() < 0.5,
        "liquidation distance {} bps",
        entry_fill.liq_dist_bps
    );
    assert_eq!((liq.lev, liq.liq_dist_bps), (20, 0.0));
    let margin = POS / 20.0;
    assert!(
        (liq.pnl as f64 + margin).abs() < 0.2,
        "liquidation loses the margin: {}",
        liq.pnl
    );
    // first mark at or below the liquidation price (first bracket: mm 2.5 %, cum 0: vwap · (1 − 1/L) / (1 − mm))
    let vwap = log.v.iter().find(|f| f.kind == K_MARKET).expect("entry").px;
    let liq_px = vwap * (1.0 - 1.0 / 20.0) / (1.0 - 0.025);
    let first = (0..m.mk_ts.len())
        .find(|&j| m.mk_ts[j] > e.pts[0].q && (m.mk_px[j] as f64) <= liq_px)
        .expect("mark crossing");
    assert_eq!(liq.t, m.mk_ts[first]);
    // amendment 12: the liquidation is the death; the new life has a fresh wallet
    assert_eq!(s.seg.deaths, 1, "the liquidation is the death");
    assert_eq!(s.seg.first_death, liq.t);
    assert_eq!(s.wal, CAPITAL_USD);
}

#[test]
fn a_drawdown_is_no_death_only_the_liquidation_is() {
    let mut b = B::new();
    b.grid(120, 100.0, |s| -100 * s);
    let dec_ts = [T0 + 2 * NS_S, T0 + 115 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 119 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    // $5,000 long (lev raised to the feasible 4): the old $300 drawdown death no longer fires (amendment 12)
    drive(
        &mut s,
        &e,
        &[Some(act(20, Exec::Market, 1, Ord2::None, Ord2::None)), None],
        &mut log,
    );
    assert!(log.v.iter().all(|f| f.kind != K_DEATH), "no drawdown death");
    assert_eq!(s.seg.deaths, s.seg.liqs, "every death is a liquidation");
    assert!(
        s.seg.lev_raised >= 1,
        "the leverage grid value 1 was raised to the feasible minimum"
    );
    let entry = log.v.iter().find(|f| f.kind == K_MARKET).expect("entry");
    assert_eq!(entry.lev, 4);
    if s.seg.liqs == 0 {
        let u = s.open_pnl(e.pts[1].last_px);
        let real: f64 = log.v.iter().map(|f| f.pnl as f64).sum();
        assert!(
            real + u < -300.0,
            "the drawdown passed $300 alive: {}",
            real + u
        );
        assert!(s.qty > 0.0);
        assert!(
            (s.wal - (CAPITAL_USD + real)).abs() < 1e-6,
            "wallet = $1,500 + realised"
        );
    }
}

#[test]
fn the_wallet_caps_the_isolated_margin() {
    let mut b = B::new();
    b.grid(40, 100.0, |_| 0);
    let dec_ts = [T0 + 2 * NS_S, T0 + 30 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 39 * NS_S, TICK);
    let mut s = Sess::flat();
    s.wal = 100.0;
    let mut log = VecLog::default();
    // $5,000 asked at 20×: margin $250 > the $100 wallet → the size is cut to $100 × 20 = $2,000
    drive(
        &mut s,
        &e,
        &[
            Some(act(20, Exec::Market, 20, Ord2::None, Ord2::None)),
            None,
        ],
        &mut log,
    );
    let entry = log.v.iter().find(|f| f.kind == K_MARKET).expect("entry");
    assert!(
        (entry.usd as f64 - 2_000.0).abs() < 5.0,
        "entry ${}",
        entry.usd
    );
    assert_eq!(entry.lev, 20);
    assert!(s.seg.lev_capped >= 1);
    assert_eq!(s.seg.deaths, 0);
}

#[test]
fn a_bust_wallet_is_a_death() {
    let mut b = B::new();
    b.grid(40, 100.0, |_| 0);
    let dec_ts = [T0 + 2 * NS_S, T0 + 30 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 39 * NS_S, TICK);
    let mut s = Sess::flat();
    s.wal = 0.2; // below $5 / 20× = $0.25
    let mut log = VecLog::default();
    drive(&mut s, &e, &[None, None], &mut log);
    assert_eq!(s.seg.deaths, 1);
    assert_eq!(s.seg.liqs, 0);
    assert_eq!(s.wal, CAPITAL_USD);
}

#[test]
fn funding_is_paid_on_the_position_at_the_settlement() {
    let mut b = B::new();
    b.grid(40, 100.0, |_| 0);
    b.funding.push((T0 + 20 * NS_S, 1e-4));
    let dec_ts = [T0 + 2 * NS_S, T0 + 30 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 39 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    drive(
        &mut s,
        &e,
        &[
            Some(act(IDX_1_64, Exec::Market, 1, Ord2::None, Ord2::None)),
            None,
        ],
        &mut log,
    );
    let pay = s.seg.kind_pnl[K_FUND as usize];
    assert!(
        (pay + POS * 1e-4).abs() < 1e-4,
        "a long pays a positive rate: {pay}"
    );
}

#[test]
fn market_beyond_the_ladder_consumes_prints_once() {
    let mut b = B::new();
    b.levels = 2; // $2,000 per side
    b.grid(60, 300.0, |_| 0);
    let dec_ts = [T0 + 2 * NS_S, T0 + 12 * NS_S, T0 + 40 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 55 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    // $2,500 buy: $2,000 from the ladder, $500 from the following buy-aggressor prints ($300 each)
    drive(
        &mut s,
        &e,
        &[
            Some(act(18, Exec::Market, 3, Ord2::None, Ord2::None)),
            None,
            None,
        ],
        &mut log,
    );
    assert!(
        (s.seg.usd_out - 500.0).abs() < 1.0,
        "outside the ladder: {}",
        s.seg.usd_out
    );
    let c1 = s.cb;
    // the second order reaches over the first one's prints
    let mut s2 = s;
    let mut log2 = VecLog::default();
    s2.act(
        &e,
        1,
        &act(20, Exec::Market, 5, Ord2::None, Ord2::None),
        &mut log2,
    );
    assert!(s2.cb.0 > c1.0, "cursor moves forward");
    assert!((s2.seg.usd_out - 1000.0).abs() < 1.0, "{}", s2.seg.usd_out);
    // total consumed per print never exceeds the print's $ (no print used twice): replay the consumption
    let used = s2.seg.usd_out;
    let avail: f64 = (0..m.tr_ts.len())
        .filter(|&i| m.tr_buy[i] && m.tr_ts[i] >= e.pts[0].q && m.tr_ts[i] <= T0 + 55 * NS_S)
        .map(|i| m.tr_usd[i])
        .sum();
    assert!(used <= avail + 1e-6);
}

#[test]
fn an_exit_that_arrives_after_the_decision_time_stays_in_flight_during_the_observation() {
    let mut b = B::new();
    b.grid(40, 100.0, |_| 0);
    // a print 2 ms before the decision at T0 + 30 s breaks the fixed stop; the market order would arrive 2 ms after it
    let tt = T0 + 30 * NS_S - 2_000_000;
    b.trades.push((tt, px_of(-300), false, 100.0));
    b.ladders.push((tt, px_of(-300)));
    let dec_ts = [T0 + 2 * NS_S, T0 + 30 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 39 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    let stop = Ord2::New(0.1, false);
    drive(
        &mut s,
        &e,
        &[Some(act(IDX_1_64, Exec::Market, 1, stop, Ord2::None))],
        &mut log,
    );
    assert!(s.qty > 0.0 && s.stop.on);
    s.scan(&e, &e.win_a(1), &mut log);
    assert!(
        s.qty > 0.0,
        "still open at the observation: the exit has not arrived"
    );
    assert_eq!(s.pend_t, tt + LAT_NS);
    let eq_before = s.seg.d_eq;
    s.checkpoint(&e, 1, &mut log);
    assert_eq!(
        s.seg.d_eq, eq_before,
        "the in-flight exit does not touch the state the policy sees"
    );
    s.run_pending(&e, &mut log);
    assert_eq!(s.qty, 0.0);
    let f = log.v.iter().find(|f| f.kind == K_STOP).expect("stop fill");
    assert_eq!(f.t, tt + LAT_NS);
}

#[test]
fn keep_leaves_the_resting_orders_and_their_trailing_best_alone() {
    let mut b = B::new();
    b.grid(30, 100.0, |s| 20 * s);
    let dec_ts = [T0 + 2 * NS_S, T0 + 12 * NS_S, T0 + 25 * NS_S];
    let (m, dec) = b.build(&dec_ts, 0.01);
    let e = Env::new(&m, &dec, T0 + 29 * NS_S, TICK);
    let mut s = Sess::flat();
    let mut log = VecLog::default();
    let a0 = act(IDX_1_64, Exec::Market, 1, Ord2::New(1.0, true), Ord2::None);
    drive(&mut s, &e, &[Some(a0)], &mut log);
    let stop0 = s.stop;
    s.scan(&e, &e.win_a(1), &mut log);
    assert!(
        s.stop.best > stop0.best && s.stop.px > stop0.px,
        "the trailing stop followed the price"
    );
    let moved = s.stop;
    s.checkpoint(&e, 1, &mut log);
    s.scan(&e, &e.win_b(1), &mut log);
    // keep everything: same exposure (no order), keep the stop, keep the (absent) take
    let keep = act(IDX_1_64, Exec::Keep, 1, Ord2::Keep, Ord2::Keep);
    s.act(&e, 1, &keep, &mut log);
    assert_eq!(s.stop.px, moved.px);
    assert_eq!(s.stop.best, moved.best);
    // a new stop replaces it (and starts from p0 again)
    s.act(
        &e,
        1,
        &act(IDX_1_64, Exec::Keep, 1, Ord2::New(1.0, true), Ord2::None),
        &mut log,
    );
    assert_eq!(s.stop.best, e.pts[1].p0);
}

#[test]
fn keyed_rnd_draws_from_the_hour_marginal() {
    use rules::{rule_action, Marginals, Rule};
    // hour 0: every dimension always uses option 2 except exposure, which always uses the last option
    let mut usage: Vec<[Vec<u64>; N_DIM]> = vec![std::array::from_fn(|d| vec![0u64; DIMS[d]])];
    for d in 0..N_DIM {
        let k = if d == 0 { DIMS[0] - 1 } else { 2 };
        usage[0][d][k] = 10;
    }
    let marg = Marginals::from_usage(&usage);
    for d in 0..200 {
        let a = rule_action(Rule::Rnd(7), d, 0.0, 0.0, 0.01, 0, Some(&marg));
        assert_eq!(a.target_usd, EXPO_GRID[20] * BOUND_USD);
        assert_eq!(a.exec, Exec::Limit(DELTA_GRID[1]));
        assert_eq!(a.lev, LEV_GRID[2]);
    }
    // keyed: the same (seed, point) gives the same draw, another seed another one
    let u1 = rules::keyed_unif(1, 5, 3);
    assert_eq!(u1, rules::keyed_unif(1, 5, 3));
    assert_ne!(u1, rules::keyed_unif(2, 5, 3));
    assert_ne!(u1, rules::keyed_unif(1, 6, 3));
}

#[test]
fn seg_composition_matches_the_whole_path() {
    // a random equity path split into pieces: observe() on the whole = then() of the pieces
    let mut r = Rng(7);
    for _ in 0..50 {
        let n = 3 + r.below(40);
        let mut eq = 0.0f64;
        let mut path = Vec::new();
        let mut cuts = vec![0usize];
        for i in 0..n {
            // marked equity = realised + open P&L: realised moves in steps, the open part wiggles
            if r.below(3) == 0 {
                eq += (r.unif() - 0.5) * 50.0;
            }
            path.push((eq, (r.unif() - 0.5) * 20.0));
            if i > 0 && r.below(6) == 0 {
                cuts.push(i);
            }
        }
        cuts.push(n);
        let mut whole = Seg::default();
        for &(re, u) in &path {
            whole.d_eq = re;
            whole.observe(re + u);
        }
        // pieces: realised relative to the piece start; the first observation of a piece is the carried open part
        let mut total = Seg::default();
        let mut base = 0.0f64;
        for w in cuts.windows(2) {
            let mut seg = Seg::default();
            for k in w[0]..w[1] {
                let (re, u) = path[k];
                seg.d_eq = re - base;
                seg.observe(re - base + u);
            }
            base = path[w[1] - 1].0;
            total = total.then(&seg);
        }
        assert!((total.d_eq - whole.d_eq).abs() < 1e-9);
        assert!(
            (total.mn - whole.mn).abs() < 1e-9,
            "{} {}",
            total.mn,
            whole.mn
        );
        assert!((total.mx - whole.mx).abs() < 1e-9);
        assert!(
            (total.maxdd - whole.maxdd).abs() < 1e-9,
            "{} {}",
            total.maxdd,
            whole.maxdd
        );
    }
}

// ───────────────────────────── kernels and network ─────────────────────────────

fn rand_vec(r: &mut Rng, n: usize) -> Vec<f32> {
    (0..n).map(|_| (r.unif() * 2.0 - 1.0) as f32).collect()
}

#[test]
fn gemm_matches_naive_and_rows_do_not_depend_on_the_batch() {
    let mut r = Rng(3);
    let (m, k, n) = (13, 34, 96);
    let a = rand_vec(&mut r, m * k);
    let b = rand_vec(&mut r, k * n);
    let mut c = vec![0f32; m * n];
    gemm_nn(m, n, k, &a, k, &b, n, &mut c, n, false);
    for i in 0..m {
        for j in 0..n {
            let want: f64 = (0..k)
                .map(|kk| a[i * k + kk] as f64 * b[kk * n + j] as f64)
                .sum();
            assert!((c[i * n + j] as f64 - want).abs() < 1e-4);
        }
    }
    // every row alone gives the same bits
    for i in 0..m {
        let mut c1 = vec![0f32; n];
        gemm_nn(1, n, k, &a[i * k..], k, &b, n, &mut c1, n, false);
        assert_eq!(&c1[..], &c[i * n..(i + 1) * n]);
    }
    // Aᵀ B
    let rows = 29;
    let a2 = rand_vec(&mut r, rows * 17);
    let b2 = rand_vec(&mut r, rows * 32);
    let mut c2 = vec![0f32; 17 * 32];
    gemm_tn(rows, 17, 32, &a2, 17, &b2, 32, &mut c2, 32, false);
    for i in 0..17 {
        for j in 0..32 {
            let want: f64 = (0..rows)
                .map(|rr| a2[rr * 17 + i] as f64 * b2[rr * 32 + j] as f64)
                .sum();
            assert!((c2[i * 32 + j] as f64 - want).abs() < 1e-4);
        }
    }
}

/// Σ_rows Σ_dims w[r][d] · Q_d(s_r, a_r,d) by the full heads.
fn weighted_q(p: &[f32], x: &[f32], m: usize, acts: &[[u8; N_DIM]], w: &[[f32; N_DIM]]) -> f64 {
    let mut wk = Work::default();
    net::forward(p, x, m, &mut wk);
    let mut tot = 0f64;
    for i in 0..m {
        let q = net::q_dims_row(&wk.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD], &acts[i]);
        for d in 0..N_DIM {
            tot += w[i][d] as f64 * q[d] as f64;
        }
    }
    tot
}

#[test]
fn network_gradient_matches_finite_differences() {
    let mut rng = Rng(11);
    let net = Net::new(&mut rng);
    let m = 6;
    let x = rand_vec(&mut rng, m * N_IN);
    let acts: Vec<[u8; N_DIM]> = (0..m)
        .map(|i| std::array::from_fn(|d| ((i * 7 + d * 3) % DIMS[d]) as u8))
        .collect();
    let w: Vec<[f32; N_DIM]> = (0..m)
        .map(|i| std::array::from_fn(|d| 0.3 + 0.1 * i as f32 - 0.07 * d as f32))
        .collect();
    let tab = net::HeadTab::new(&net.p);
    let mut wk = Work::default();
    net::trunk(&net.p, &x, m, &mut wk);
    let mut g = vec![0f32; N_PARAM];
    net::backward_gather(
        &net.p,
        &x,
        m,
        &wk,
        &tab,
        &w,
        &acts,
        &mut g,
        &mut net::Bw::default(),
    );
    let mut checked = 0;
    for _ in 0..60 {
        let k = rng.below(N_PARAM);
        if g[k] == 0.0 {
            continue;
        }
        let eps = 1e-2f32;
        let (p0, mut pp) = (net.p[k], net.p.clone());
        pp[k] = p0 + eps;
        let up = weighted_q(&pp, &x, m, &acts, &w);
        pp[k] = p0 - eps;
        let dn = weighted_q(&pp, &x, m, &acts, &w);
        let num = (up - dn) / (2.0 * eps as f64);
        assert!(
            (num - g[k] as f64).abs() < 2e-2 * (1.0 + num.abs()),
            "param {k}: numeric {num} analytic {}",
            g[k]
        );
        checked += 1;
    }
    assert!(checked > 10);
}

#[test]
fn shared_market_forward_equals_the_full_forward_bit_for_bit() {
    let mut r = Rng(5);
    let net = Net::new(&mut r);
    let m = 37;
    let mkt = rand_vec(&mut r, N_MKT);
    let mut x = rand_vec(&mut r, m * N_IN);
    for i in 0..m {
        x[i * N_IN..i * N_IN + N_MKT].copy_from_slice(&mkt);
    }
    let (mut w1, mut w2) = (Work::default(), Work::default());
    net::forward(&net.p, &x, m, &mut w1);
    net::forward_shared(&net.p, &mkt, &x, m, &mut w2);
    assert_eq!(&w1.o[..m * N_OUT_PAD], &w2.o[..m * N_OUT_PAD]);
}

#[test]
fn gather_form_of_the_heads_equals_the_full_heads() {
    let mut rng = Rng(21);
    let net = Net::new(&mut rng);
    let m = 64;
    let x = rand_vec(&mut rng, m * N_IN);
    let acts: Vec<[u8; N_DIM]> = (0..m)
        .map(|i| std::array::from_fn(|d| ((i * 5 + d * 7 + 1) % DIMS[d]) as u8))
        .collect();
    let mut w = Work::default();
    net::forward(&net.p, &x, m, &mut w);
    let tab = net::HeadTab::new(&net.p);
    let mut w2 = Work::default();
    net::trunk(&net.p, &x, m, &mut w2);
    // per-dimension Q_d
    let mut qd = Vec::new();
    tab.q_dims(&w2, &acts, m, &mut qd);
    for i in 0..m {
        let full = net::q_dims_row(&w.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD], &acts[i]);
        for d in 0..N_DIM {
            assert!(
                (qd[i][d] - full[d]).abs() < 1e-4,
                "q {i}/{d}: {} vs {}",
                qd[i][d],
                full[d]
            );
        }
    }
    // the target's mean over the dimensions
    let (mut u, mut c, mut q) = (Vec::new(), Vec::new(), vec![0f32; m]);
    tab.gather_mean(&acts, m, &mut u, &mut c);
    net::q_gather(&w2, &u, &c, m, &mut q);
    for i in 0..m {
        let want = net::q_mean_row(&w.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD], &acts[i]);
        assert!((q[i] - want).abs() < 1e-4, "mean q {i}: {} vs {want}", q[i]);
    }
}

#[test]
fn greedy_and_q_follow_the_branching_dueling_formula() {
    let mut o = vec![0f32; N_OUT_PAD];
    o[net::COL_V] = 2.0;
    o[net::HEAD_OFF[1] + 3] = 1.0; // the exec dimension: option 3 best
    let a = net::greedy(&o);
    assert_eq!(a[1], 3);
    assert_eq!(a[0], 0, "first on ties");
    // BDQ: Q_d = V + A_d[a] − mean A_d per dimension; the exec dimension: 2 + 1 − 1/13, the others: 2
    let q = net::q_dims_row(&o, &a);
    assert!((q[1] - (3.0 - 1.0 / 13.0)).abs() < 1e-6);
    assert!((q[0] - 2.0).abs() < 1e-6);
    assert!((net::q_mean_row(&o, &a) - (2.0 * 5.0 + 1.0 - 1.0 / 13.0) / 5.0).abs() < 1e-6);
}

// ───────────────────────────── sweep ─────────────────────────────

/// A 100 ms random-walk market; every price after `noise_from` comes from another generator (the noise-after-t test).
fn random_market(n_secs: i64, seed: u64, noise_from: i64, seed2: u64) -> B {
    let mut b = B::new();
    let mut r = Rng(seed);
    let mut r2 = Rng(seed2);
    let mut off = 0i64;
    for i in 0..n_secs * 10 {
        let ts = T0 + i * NS_S / 10 + 123_000;
        let rr = if ts >= noise_from { &mut r2 } else { &mut r };
        off += rr.below(7) as i64 - 3;
        let px = px_of(off);
        let buy = rr.below(2) == 1;
        let usd = 50.0 + rr.below(900) as f64;
        b.trades.push((ts, px, buy, usd));
        if i % 2 == 0 {
            b.ladders.push((ts, px));
        }
        if i % 10 == 0 {
            b.marks.push((ts, px));
        }
    }
    b
}

fn decision_times(n: usize, every_s: i64) -> Vec<i64> {
    (0..n as i64)
        .map(|k| T0 + 3 * NS_S + k * every_s * NS_S)
        .collect()
}

fn cfg(name: &str, merge: bool) -> ArmCfg {
    ArmCfg {
        name: name.to_string(),
        seed: 965,
        rule: None,
        merge,
        marg: None,
        save_weights: None,
        live_dir: None,
        force_net: true,
        init_net: None,
    }
}

fn synth(n: usize, key: u64) -> Vec<f32> {
    (0..n * N_PRED)
        .map(|i| ((rules::keyed_unif(key, i as u64, 1) - 0.5) * 6.0) as f32)
        .collect()
}

#[test]
fn observation_and_action_ignore_everything_at_or_after_t() {
    let n_dec = 40;
    let dts = decision_times(n_dec, 5);
    let d_check = 30usize;
    let t_cut = dts[d_check];
    let preds = synth(n_dec, 5);
    let mut seen: Vec<(Vec<f32>, Vec<[u8; N_DIM]>)> = Vec::new();
    for seed2 in [101u64, 202] {
        let b = random_market(400, 9, t_cut, seed2);
        let (m, dec) = b.build(&dts, 0.01);
        let e = Env::new(&m, &dec, T0 + 399 * NS_S, TICK);
        let mut arm = Arm::new(&e, &dec, &preds, &[], cfg("noise", true));
        for d in 0..d_check {
            arm.step(d);
        }
        // rows of the observation and the greedy actions at the checked point: everything before the policy acts
        arm.step(d_check);
        let rows = arm.cls.len() + 1 + arm.rolls.len();
        let xb = arm.xb[..rows * N_IN].to_vec();
        seen.push((xb, arm.greedy.clone()));
    }
    assert_eq!(seen[0].0.len(), seen[1].0.len());
    assert_eq!(
        seen[0].0, seen[1].0,
        "observation rows differ when only the data from t on differs"
    );
    assert_eq!(
        seen[0].1, seen[1].1,
        "actions differ when only the data from t on differs"
    );
}

fn market_for_sweep() -> (Market, Decisions) {
    let b = random_market(1300, 17, i64::MAX, 0);
    b.build(&decision_times(300, 4), 0.002)
}

#[test]
fn merged_and_unmerged_evaluation_are_identical() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let a = run_arm(&e, &dec, &preds, &[], cfg("merged", true), 0);
    let c = run_arm(&e, &dec, &preds, &[], cfg("plain", false), 0);
    assert_eq!(a.starts.len(), c.starts.len());
    let mut any_trade = false;
    for d in 0..a.starts.len() {
        let (x, y) = (&a.starts[d], &c.starts[d]);
        assert!(
            (x.d_eq - y.d_eq).abs() < 1e-7,
            "start {d}: {} vs {}",
            x.d_eq,
            y.d_eq
        );
        assert_eq!(
            (x.deaths, x.fills, x.trips, x.liqs),
            (y.deaths, y.fills, y.trips, y.liqs),
            "start {d}"
        );
        assert!((x.maxdd - y.maxdd).abs() < 1e-7, "start {d} maxdd");
        assert_eq!(x.first_death, y.first_death);
        any_trade |= x.fills > 0;
    }
    assert!(any_trade, "the test market must trade");
    assert!(
        a.timing.cls_steps < a.timing.unmerged_steps,
        "something merged"
    );
    // the immortal stream equals the first start of the merged chain
    assert!((a.stream_own.d_eq - a.stream_seg.d_eq).abs() < 1e-7);
    assert_eq!(a.stream_own.fills, a.stream_seg.fills);
    // the learner saw the same rollouts
    assert_eq!(a.rounds.len(), c.rounds.len());
    for (r1, r2) in a.rounds.iter().zip(&c.rounds) {
        assert_eq!(
            r1.loss.to_bits(),
            r2.loss.to_bits(),
            "round {} loss",
            r1.round
        );
    }
}

#[test]
fn transitions_closed_at_or_after_the_round_time_are_never_drawn() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let mut arm = Arm::new(&e, &dec, &preds, &[], cfg("guard", true));
    let d = 150;
    // a hand-made replay: every point has one complete slot, closing at the round point itself (not usable) …
    for p in 0..d {
        arm.p_off[p] = arm.slots.len() as u32;
        arm.p_n[p] = 1;
        arm.slots.push(slot_closing_at(d as u32));
    }
    arm.n_done = 1000;
    assert!(
        arm.train_round(d, 200, 10_000).is_none(),
        "nothing closed before t_d: no round"
    );
    // … and one point earlier (usable)
    for s in arm.slots.iter_mut() {
        s.closed_d = d as u32 - 1;
    }
    let st = arm
        .train_round(d, 200, 10_000)
        .expect("usable transitions: a round");
    assert!(st.steps >= MIN_STEPS);
}

fn slot_closing_at(d: u32) -> super::sweep::Slot {
    super::sweep::Slot::test_complete(d)
}

#[test]
fn every_closed_transition_closes_within_the_rollout_length() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let mut arm = Arm::new(&e, &dec, &preds, &[], cfg("slots", true));
    let n = 120;
    for d in 0..n {
        arm.step(d);
    }
    let mut complete = 0;
    for p in 0..n {
        for j in 0..arm.p_n[p] as usize {
            let s = &arm.slots[arm.p_off[p] as usize + j];
            if s.state != 0 {
                complete += 1;
                assert!(
                    s.closed_d as usize > p && s.closed_d as usize <= p + ROLL_LEN + 1,
                    "slot at {p} closed at {}",
                    s.closed_d
                );
            } else {
                assert!(
                    p + ROLL_LEN + 1 >= n || n - p <= ROLL_LEN + 1,
                    "an old slot is still pending"
                );
            }
        }
        assert!(arm.p_n[p] as usize <= RESERVOIR);
    }
    assert!(complete > 0);
    let _ = build_mf;
}

#[test]
fn transfer_starts_from_the_given_net_and_acts_from_the_first_point() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    // a transfer of the seed's own fresh init = the force-net arm (same net, the network acts from the first point)
    let fresh = Net::new(&mut Rng(965)).p;
    let mut c = cfg("tr", true);
    c.force_net = false;
    c.init_net = Some(std::sync::Arc::new(fresh));
    let a = run_arm(&e, &dec, &preds, &[], c, 0);
    let b = run_arm(&e, &dec, &preds, &[], cfg("fn", true), 0);
    assert_eq!(a.stream.len(), b.stream.len());
    assert!(a
        .stream
        .iter()
        .zip(&b.stream)
        .all(|(x, y)| x.t == y.t && x.px == y.px && x.usd == y.usd));
    assert_eq!(
        a.final_net, b.final_net,
        "same learning from the same start"
    );
    // a transfer of a trained net: both nets start from it, the run differs from the fresh one, learning continues
    let w = b.final_net.clone().expect("final net");
    let tcfg = || {
        let mut c = cfg("tr2", true);
        c.force_net = false;
        c.init_net = Some(std::sync::Arc::new(w.clone()));
        c
    };
    let arm = Arm::new(&e, &dec, &preds, &[], tcfg());
    assert_eq!(arm.net.p, w);
    assert_eq!(arm.target.p, w);
    drop(arm);
    let t = run_arm(&e, &dec, &preds, &[], tcfg(), 0);
    assert!(!t.rounds.is_empty(), "learning continues");
    assert_ne!(t.final_net.as_ref(), Some(&w));
    // final_net.bin round trip; a wrong size is an error
    let dir = std::env::temp_dir().join(format!("tk965-tr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("final_net.bin");
    let bytes: Vec<u8> = w.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(&f, &bytes).unwrap();
    assert_eq!(super::run::load_net(&f).unwrap(), w);
    std::fs::write(&f, &bytes[..bytes.len() - 4]).unwrap();
    assert!(super::run::load_net(&f).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn flat_before_the_first_round_and_rules_run() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let mut c = cfg("flat", true);
    c.force_net = false;
    let out = run_arm(&e, &dec, &preds, &[], c, 0);
    // the policy is flat until the first round: nothing was traded before it
    assert!(!out.rounds.is_empty(), "rounds fire at ≥ 200 closed points");
    let t_round = out.rounds[0].t;
    assert!(
        out.stream.iter().all(|f| f.t >= t_round),
        "a fill before the first round"
    );
    // a rule arm: LONG with merging equals LONG without
    let mut r1 = cfg("long", true);
    r1.rule = Some(rules::Rule::Long);
    let mut r2 = cfg("long2", false);
    r2.rule = Some(rules::Rule::Long);
    let (a, b) = (
        run_arm(&e, &dec, &preds, &[], r1, 0),
        run_arm(&e, &dec, &preds, &[], r2, 0),
    );
    for d in 0..a.starts.len() {
        assert!(
            (a.starts[d].d_eq - b.starts[d].d_eq).abs() < 1e-7,
            "start {d}"
        );
    }
    assert!(a.starts.iter().any(|s| s.fills > 0));
    let _ = (FEE, LAT_NS);
}

#[test]
fn rnd_merged_and_unmerged_evaluation_are_identical_on_three_seeds() {
    use rules::{Marginals, Rule};
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let mut r = Rng(3);
    let usage: Vec<[Vec<u64>; N_DIM]> = (0..3)
        .map(|_| std::array::from_fn(|d| (0..DIMS[d]).map(|_| 1 + r.below(20) as u64).collect()))
        .collect();
    let marg = std::sync::Arc::new(Marginals::from_usage(&usage));
    for seed in [11u64, 12, 13] {
        let mk = |merge: bool| {
            let mut c = cfg("rnd", merge);
            c.rule = Some(Rule::Rnd(seed));
            c.marg = Some(marg.clone());
            c.force_net = false;
            c
        };
        let a = run_arm(&e, &dec, &preds, &[], mk(true), 0);
        let b = run_arm(&e, &dec, &preds, &[], mk(false), 0);
        for d in 0..a.starts.len() {
            let (x, y) = (&a.starts[d], &b.starts[d]);
            assert!((x.d_eq - y.d_eq).abs() < 1e-7, "seed {seed} start {d}");
            assert_eq!(
                (x.deaths, x.fills, x.trips, x.liqs, x.first_death),
                (y.deaths, y.fills, y.trips, y.liqs, y.first_death),
                "seed {seed} start {d}"
            );
        }
        assert!(a.timing.cls_steps < a.timing.unmerged_steps);
    }
}

#[test]
fn leverage_follows_the_exchange_brackets() {
    use super::tier;
    assert_eq!(tier(4_999.0).0, 20);
    assert_eq!(
        tier(5_020.0).0,
        20,
        "slippage tolerance at the bracket limit"
    );
    assert_eq!(tier(5_100.0), (10, 0.05, 125.0));
    assert_eq!(tier(20_000.0), (5, 0.10, 625.0));
    // margin ≤ capital and leverage ≤ the bracket: $5,000 needs 4..=20, $7,500 needs 5..=10, $20,000 is infeasible (cap wins)
    assert_eq!(lev_bounds(5_000.0, CAPITAL_USD), (4, 20));
    assert_eq!(lev_bounds(5_000.0, 500.0), (10, 20));
    assert_eq!(lev_bounds(7_500.0, CAPITAL_USD), (5, 10));
    assert_eq!(lev_bounds(20_000.0, CAPITAL_USD), (5, 5));
    assert_eq!(BOUND_USD, 5_000.0);
}

/// The targets of a batch from `train_step` (read back from its buffers).
fn targets(
    net: &Net,
    target: &Net,
    x: &[f32],
    x2: &[f32],
    acts: &[[u8; N_DIM]],
    gret: &[f32],
    nstep: &[f32],
    rho: f32,
    f_level: f32,
) -> Vec<f32> {
    use super::sweep::{train_step, Batch, StepBufs};
    let mut net = net.clone();
    let tab = net::HeadTab::new(&target.p);
    let mut adam = net::Adam::new();
    let b = Batch {
        x,
        x2,
        acts,
        gret,
        nstep,
        rho,
        f_level,
    };
    let mut bufs = StepBufs::default();
    let mut tm = [0f64; 6];
    train_step(&mut net, target, &tab, &mut adam, &b, &mut bufs, &mut tm);
    bufs.y.clone()
}

/// The mean greedy BDQ value of the target net on the rows `x`.
fn mean_greedy_value(target: &Net, x: &[f32], m: usize) -> f32 {
    let mut w = Work::default();
    net::forward(&target.p, x, m, &mut w);
    let mut s = 0f64;
    for i in 0..m {
        let o = &w.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD];
        s += net::q_mean_row(o, &net::greedy(o)) as f64;
    }
    (s / m as f64) as f32
}

#[test]
fn average_reward_target_is_shift_invariant_and_a_death_resets() {
    let mut rng = Rng(31);
    let net = Net::new(&mut rng);
    let target = net.clone();
    let x = rand_vec(&mut rng, BATCH * N_IN);
    let mut x2 = rand_vec(&mut rng, BATCH * N_IN);
    // rows 3 mod 4 are deaths: their closing state is the fresh life (own state all zero), market inputs as at the death
    for i in 0..BATCH {
        if i % 4 == 3 {
            x2[i * N_IN + N_MKT..(i + 1) * N_IN].fill(0.0);
        }
    }
    let acts: Vec<[u8; N_DIM]> = (0..BATCH)
        .map(|i| std::array::from_fn(|d| ((i * 3 + d) % DIMS[d]) as u8))
        .collect();
    let gret: Vec<f32> = (0..BATCH).map(|i| 0.05 * (i % 5) as f32 - 0.1).collect();
    // n = 1, 7, 32 and (every fourth row) a death after 5 steps
    let nstep: Vec<f32> = (0..BATCH)
        .map(|i| match i % 4 {
            0 => 1.0,
            1 => 7.0,
            2 => 32.0,
            _ => 5.0,
        })
        .collect();
    let rho = 0.0123f32;
    let f_level = mean_greedy_value(&target, &x2, BATCH);
    let y0 = targets(&net, &target, &x, &x2, &acts, &gret, &nstep, rho, f_level);
    // the formula: y = Σ r − n·ρ̂ + mean_d Q_d^target(s', a*) − f_level, a* = the online net's arg-max
    let mut w = Work::default();
    net::forward(&target.p, &x2, BATCH, &mut w);
    for i in 0..BATCH {
        let o = &w.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD];
        let want = gret[i] - nstep[i] * rho + net::q_mean_row(o, &net::greedy(o)) - f_level;
        assert!((y0[i] - want).abs() < 1e-4, "row {i}: {} vs {want}", y0[i]);
    }
    // shifting all Q by c (the value column's bias) leaves every target unchanged: the level reference moves with it
    for c in [3.0f32, -17.5, 400.0] {
        let (mut net_c, mut target_c) = (net.clone(), target.clone());
        net_c.p[net::OFF_BO + net::COL_V] += c;
        target_c.p[net::OFF_BO + net::COL_V] += c;
        let f_c = mean_greedy_value(&target_c, &x2, BATCH);
        assert!(
            (f_c - (f_level + c)).abs() < 1e-3 * (1.0 + c.abs()),
            "f moves with the shift"
        );
        let y = targets(&net_c, &target_c, &x, &x2, &acts, &gret, &nstep, rho, f_c);
        for i in 0..BATCH {
            assert!(
                (y[i] - y0[i]).abs() < 2e-3 * (1.0 + c.abs()),
                "shift {c}, row {i} (n {}): {} vs {}",
                nstep[i],
                y[i],
                y0[i]
            );
        }
    }
}

#[test]
fn reference_pair_is_the_rate_of_the_returns_and_the_mean_greedy_value() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let mut arm = Arm::new(&e, &dec, &preds, &[], cfg("ref", true));
    let d = 150;
    // one closed transition at point 5 only (return 0.3 over 6 steps): every reference state is that state
    arm.p_off[5] = 0;
    arm.p_n[5] = 1;
    let mut sl = super::sweep::Slot::test_complete(d as u32 - 1);
    sl.g = 0.3;
    sl.n = 6;
    for (k, v) in sl.own.iter_mut().enumerate() {
        *v = 0.1 * k as f32 - 0.3;
    }
    arm.slots.push(sl);
    let (rho, f_level) = arm.reference(d, &mut Rng(1)).expect("reference pair");
    assert!((rho - 0.05).abs() < 1e-6, "ρ̂ = Σ returns / Σ steps: {rho}");
    let mut x = vec![0f32; N_IN];
    x[..N_MKT].copy_from_slice(&arm.mf[5 * N_MKT..6 * N_MKT]);
    x[N_MKT..].copy_from_slice(&sl.own);
    let want = mean_greedy_value(&arm.target, &x, 1);
    assert!((f_level - want).abs() < 1e-4, "{f_level} vs {want}");
    // nothing closed before the round: no reference
    arm.slots[0].closed_d = d as u32;
    assert!(arm.reference(d, &mut Rng(1)).is_none());
}

#[test]
fn calibration_gate_separates_a_calibrated_learner_from_a_drifting_one() {
    use super::sweep::{calibration_gate, CalRow};
    let row = |round: usize, q: f64, adj: f64, g: f64, rho_hat: f64, f_level: f64| {
        let n = 1000.0;
        // returns spread with sd 0.5 around g; steps 32 each
        CalRow {
            round,
            n: 1000,
            mean_q: q,
            mean_adj: adj,
            mean_g: g,
            bias: adj - g,
            sd_g: 0.5,
            rho_hat,
            f_level,
            rho: 0.0,
            se_rho: 0.002,
            sums: [
                n,
                32.0 * n,
                g * n,
                (0.25 + g * g) * n,
                g * 32.0 * n,
                1024.0 * n,
            ],
        }
    };
    let ok: Vec<CalRow> = (1..=20)
        .map(|r| row(r, 0.02 * (r % 3) as f64, 0.01, 0.0, 0.0001, 0.05))
        .collect();
    let g = calibration_gate(&ok);
    assert!(g.pass1 && g.pass2 && g.pass3 && g.pass4 && g.pass, "{g:?}");
    let drift: Vec<CalRow> = (1..=20)
        .map(|r| row(r, 0.5 * r as f64, 0.01, 0.0, 0.0001, 0.05))
        .collect();
    assert!(!calibration_gate(&drift).pass2);
    let biased: Vec<CalRow> = (1..=20)
        .map(|r| row(r, 0.0, 0.5, 0.0, 0.0001, 0.05))
        .collect();
    assert!(!calibration_gate(&biased).pass1);
    let off: Vec<CalRow> = (1..=20)
        .map(|r| row(r, 0.0, 0.0, 0.0, 0.05, 0.05))
        .collect();
    assert!(!calibration_gate(&off).pass3);
    let level: Vec<CalRow> = (1..=20)
        .map(|r| row(r, 0.0, 0.0, 0.0, 0.0001, 3.0))
        .collect();
    assert!(
        !calibration_gate(&level).pass4,
        "a level of 3 sd is not pinned"
    );
}

#[test]
fn calibration_rows_are_flushed_to_the_live_file() {
    let (m, dec) = market_for_sweep();
    let e = Env::new(&m, &dec, T0 + 1299 * NS_S, TICK);
    let preds = synth(e.n(), 9);
    let dir = std::env::temp_dir().join(format!("rl2_live_{}", std::process::id()));
    let mut c = cfg("live", true);
    c.live_dir = Some(dir.clone());
    let mut arm = Arm::new(&e, &dec, &preds, &[], c);
    for d in 0..e.n() {
        arm.step(d);
    }
    arm.flush_live(e.n() - 1);
    arm.flush_cal_rows(arm.rounds.len());
    // the stream's fills and the rounds are in the live files, one line each, in the final format
    let fills = std::fs::read_to_string(dir.join("stream_fills.csv")).expect("live fills");
    assert_eq!(fills.lines().count(), 1 + arm.slog.v.len());
    assert!(fills.starts_with(super::sweep::FILLS_HEADER.trim_end()));
    let rounds_txt = std::fs::read_to_string(dir.join("rounds.csv")).expect("live rounds");
    assert_eq!(rounds_txt.lines().count(), 1 + arm.rounds.len());
    let stats = std::fs::read_to_string(dir.join("live_stats.csv")).expect("live stats");
    assert_eq!(
        stats.lines().count(),
        1 + arm.rounds.len() + 1,
        "one snapshot per round and the one just asked for"
    );
    assert!(dir.join("usage.csv").exists());
    let txt = std::fs::read_to_string(dir.join("calib.csv")).expect("live calib.csv");
    let mut lines = txt.lines();
    assert_eq!(
        lines.next().expect("header"),
        super::sweep::CALIB_HEADER.trim_end()
    );
    let rows: Vec<&str> = lines.collect();
    assert!(!arm.rounds.is_empty());
    let want: Vec<String> = (1..=arm.rounds.len())
        .filter_map(|r| arm.cal_row(r))
        .map(|c| super::sweep::calib_line(&c))
        .collect();
    assert_eq!(rows.len(), want.len());
    for (a, b) in rows.iter().zip(&want) {
        assert_eq!(*a, b.trim_end());
    }
    let _ = std::fs::remove_dir_all(&dir);
}
