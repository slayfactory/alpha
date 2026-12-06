//! П-42 tests: pivot without look-ahead, entry before the breakout, order within the minute bar (worst), taker/maker «strictly
//! through», funding, daily revaluation. Synthetic minute bars on the cache grid (minute 0 = 2026-09-01 00:00 UTC).

use super::data::{parse_dec, Cols, Fund, Sym, HALF_DAYS, START_DAY, START_MIN};
use super::levels::{build_levels, build_levels_tracked};
use super::params::Params;
use super::portfolio::settle;
use super::signals::{scan, Sig, SigCtr};
use super::trade::{simulate, ExitKind, Leg, TradeOut, NOTIONAL_U};
use super::Side;

pub(super) fn px(x: f64) -> i64 {
    (x * 1e8).round() as i64
}

pub(super) fn flat(upto: usize, price: f64) -> Cols {
    let mut c = Cols::new();
    for m in 0..upto {
        c.o[m] = px(price);
        c.h[m] = px(price);
        c.l[m] = px(price);
        c.c[m] = px(price);
    }
    c
}

pub(super) fn set(c: &mut Cols, m: usize, o: f64, h: f64, l: f64, cl: f64) {
    c.o[m] = px(o);
    c.h[m] = px(h);
    c.l[m] = px(l);
    c.c[m] = px(cl);
}

pub(super) fn sym(c: Cols) -> Sym {
    Sym::from_cols("TEST", c, Vec::new())
}

#[test]
fn decimal_parse_exact() {
    assert_eq!(parse_dec(b"83576.80", 8), Some(8_357_680_000_000));
    assert_eq!(parse_dec(b"0.00001234", 8), Some(1234));
    assert_eq!(parse_dec(b"-0.00008482", 8), Some(-8482));
    assert_eq!(parse_dec(b"13835811.75180", 5), Some(1_383_581_175_180));
    assert_eq!(parse_dec(b"1790812800000", 0), Some(1_790_812_800_000));
}

/// World with a level: hourly bars `HB + i` with maxima H, pivots on bars 1 and 5 (width k = 1), the level
/// 100.025, born at the close of bar 6 → minute `(HB + 7) * 60`.
pub(super) const HB: usize = 400;
pub(super) const BORN: usize = (HB + 7) * 60;
const _: () = assert!(BORN > START_MIN);

pub(super) fn level_world() -> Cols {
    let mut c = flat(HB * 60 + 3000, 90.0);
    let hs = [99.0, 100.0, 99.0, 98.0, 99.0, 100.05, 99.0, 98.5];
    for (i, h) in hs.iter().enumerate() {
        let b = (HB + i) * 60;
        let close = h - 0.4;
        for m in b..b + 60 {
            set(&mut c, m, close, close, close, close);
        }
        set(&mut c, b, close, *h, h - 0.5, close);
    }
    c
}

pub(super) fn lv_params() -> Params {
    let mut p = Params::base();
    p.sig.lv.k = 1;
    p.sig.lv.d_pm = 300;
    p.sig.natr_min_pm = 0;
    p.sig.t1h_u = 0;
    p
}

#[test]
fn pivot_level_no_lookahead() {
    let p = lv_params();
    let s = sym(level_world());
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    assert_eq!(lv.len(), 1, "один уровень из двух пивотов");
    assert_eq!(
        lv[0].born as usize, BORN,
        "известен только после закрытия бара k=1 справа от 2-го пивота"
    );
    assert_eq!(
        lv[0].segs[0].1,
        px(100.025),
        "цена уровня — среднее пивотов"
    );
    // everything after the birth minute is replaced with garbage: the birth and the price do not change (the future is not read)
    let mut c = level_world();
    for m in BORN..BORN + 2000 {
        set(&mut c, m, 50.0, 200.0, 10.0, 77.0);
    }
    let lv2 = build_levels(&sym(c), &p.sig.lv, Side::Long);
    assert_eq!(lv2[0].born, lv[0].born);
    assert_eq!(lv2[0].segs[0], lv[0].segs[0]);
    // without a bar to the right of the second pivot (a hole) there is no level
    let mut c = level_world();
    for m in (HB + 6) * 60..(HB + 7) * 60 {
        c.o[m] = 0;
        c.h[m] = 0;
        c.l[m] = 0;
        c.c[m] = 0;
    }
    assert!(build_levels(&sym(c), &p.sig.lv, Side::Long).is_empty());
}

/// TK-908: the levels dump writes exactly the levels of `build_levels` (one row per price version, born / end / price as built).
#[test]
fn levels_dump_rows_equal_build_levels() {
    let p = lv_params();
    let s = sym(level_world());
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut out = String::new();
    super::cli::levels_csv("TEST", &lv, &mut out);
    let rows: Vec<&str> = out.lines().collect();
    assert_eq!(rows.len(), lv.iter().map(|l| l.segs.len()).sum::<usize>());
    assert_eq!(
        rows[0],
        format!(
            "TEST,0,{},{},{},{}",
            lv[0].born,
            lv[0].end,
            lv[0].segs[0].0,
            px(100.025)
        )
    );
}

#[test]
fn tracked_levels_log_members_without_changing_levels() {
    let p = lv_params();
    let s = sym(level_world());
    let plain = build_levels(&s, &p.sig.lv, Side::Long);
    let tr = build_levels_tracked(&s, &p.sig.lv, Side::Long, true);
    assert_eq!(plain.len(), tr.len());
    for (a, b) in plain.iter().zip(&tr) {
        assert_eq!((a.born, a.end, a.first_bar), (b.born, b.end, b.first_bar));
        assert_eq!(a.segs, b.segs);
        assert!(a.mem.is_empty());
        assert_eq!(b.mem.len(), b.segs.len(), "журнал членов — по версии цены");
        for (seg, m) in b.segs.iter().zip(&b.mem) {
            let mean = m.iter().map(|x| x.1).sum::<i64>() / m.len() as i64;
            assert_eq!(seg.1, mean, "цена уровня — среднее членов");
        }
    }
    let mut m0 = tr[0].mem[0].clone();
    m0.sort_unstable();
    assert_eq!(
        m0,
        vec![(HB as u32 + 1, px(100.0)), (HB as u32 + 5, px(100.05))]
    );
}

#[test]
fn level_killed_by_hourly_close_beyond() {
    let p = lv_params();
    let mut c = level_world();
    // the hourly bar closed above the level: a true breakout — the level is spent from the minute after the bar's close
    let b = (HB + 9) * 60;
    for m in b..b + 60 {
        set(&mut c, m, 101.0, 101.0, 101.0, 101.0);
    }
    let lv = build_levels(&sym(c), &p.sig.lv, Side::Long);
    assert_eq!(lv[0].end as usize, (HB + 10) * 60);
}

pub(super) fn run_scan(c: Cols, p: &Params) -> (Vec<Sig>, SigCtr) {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut out = Vec::new();
    let mut ctr = SigCtr::default();
    scan(&s, 0, &lv, &p.sig, Side::Long, &mut out, &mut ctr);
    (out, ctr)
}

#[test]
fn entry_before_break_only() {
    let mut p = lv_params();
    p.sig.r_min = 0; // after the cross in the test the price goes to 90 (flat minute bars) — this is not a false breakout
    let mut c = level_world();
    let t1 = BORN + 100;
    set(&mut c, t1, 99.85, 99.95, 99.84, 99.90); // green, within 0.3 %, below the level → signal
    set(&mut c, t1 + 10, 99.90, 100.10, 99.90, 100.00); // crossed the level in this minute bar → no trade
    set(&mut c, t1 + 40, 99.95, 99.96, 99.80, 99.85); // red → no
    set(&mut c, t1 + 50, 99.40, 99.60, 99.40, 99.55); // green, but farther than 0.3 % (0.47 %) → no
    set(&mut c, t1 + 60, 99.80, 100.02, 99.80, 100.01); // high below the level 100.025, green, 0.015 % → signal
    let (sigs, ctr) = run_scan(c, &p);
    let ts: Vec<u32> = sigs.iter().map(|s| s.t).collect();
    assert_eq!(ts, vec![t1 as u32, (t1 + 60) as u32]);
    assert_eq!(
        ctr.levels_crossed,
        [1, 0],
        "пересечение засчитано, пропуска нет: сигнал до него был"
    );
    assert_eq!(ctr.levels_skipped, [0, 0]);
}

#[test]
fn skip_counter_when_crossed_without_signal() {
    let p = lv_params();
    let mut c = level_world();
    set(&mut c, BORN + 50, 99.90, 100.10, 99.90, 100.00);
    let (sigs, ctr) = run_scan(c, &p);
    assert!(sigs.is_empty());
    assert_eq!(ctr.levels_crossed, [1, 0]);
    assert_eq!(ctr.levels_skipped, [1, 0]);
}

#[test]
fn false_breakout_forbids_level_forever() {
    let mut p = lv_params();
    let mk = || {
        let mut c = level_world();
        // cross and return with a close deeper than f = 0.1 % (below 99.925) → the level is banned
        set(&mut c, BORN + 50, 100.00, 100.20, 99.80, 99.85);
        // a green minute bar in the zone 3 hours later — outside the window r, but the ban is permanent
        set(&mut c, BORN + 200, 99.85, 99.95, 99.84, 99.90);
        c
    };
    assert!(run_scan(mk(), &p).0.is_empty());
    p.sig.ban = false;
    assert_eq!(
        run_scan(mk(), &p).0.len(),
        1,
        "без запрета тот же уровень торгуется"
    );
}

fn ex_nos() -> super::params::ExitCfg {
    let mut e = Params::base().exit;
    e.slip_bps = 0;
    e
}

const T: usize = 24_500;
const NATR: i64 = 500_000; // 0.5 % → 1 NATR = 0.5 at entry 100

fn trade_world() -> Cols {
    flat(30_000, 100.0)
}

fn sim(c: Cols, side: Side, ex: &super::params::ExitCfg) -> TradeOut {
    let s = sym(c);
    simulate(&s, side, T, NATR, ex, None).expect("исход")
}

#[test]
fn entry_minute_stop_first_beats_take() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 101.2, 94.0, 100.0); // both take 1 (100.5) and stop 95 — in the entry minute bar the stop goes first
    let tr = sim(c, Side::Long, &ex_nos());
    assert_eq!(tr.kind, ExitKind::HardStop);
    assert_eq!(tr.legs.len(), 1);
    assert_eq!(tr.legs[0].px, px(95.0));
    assert_eq!(tr.takes, 0);
}

#[test]
fn take_is_strictly_through_and_stop_touches() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 100.5, 99.9, 100.1); // high == take price → not filled
    set(&mut c, T + 2, 100.1, 100.5 + 1e-8, 100.05, 100.1); // one unit higher → filled
    set(&mut c, T + 3, 100.1, 100.2, 100.0, 100.05); // low == stop (breakeven already on → stop at 100): a touch → exit
    let tr = sim(c, Side::Long, &ex_nos());
    assert_eq!(tr.takes, 1);
    assert_eq!(tr.legs[0].min as usize, T + 2);
    assert_eq!(tr.legs[0].px, px(100.5));
    assert!(tr.legs[0].maker);
    assert_eq!(tr.exit_min as usize, T + 3);
    assert_eq!(tr.kind, ExitKind::BreakEven);
}

#[test]
fn take_and_breakeven_same_minute_breakeven_wins() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 100.2, 99.9, 100.1);
    set(&mut c, T + 2, 100.2, 100.6, 99.9, 100.0); // first take (100.5) and the touch of the entry in one minute bar
    let tr = sim(c, Side::Long, &ex_nos());
    assert_eq!(tr.takes, 1, "тейк исполнен");
    assert_eq!(
        tr.kind,
        ExitKind::BreakEven,
        "остаток ушёл по безубытку в той же минутке"
    );
    assert_eq!(tr.exit_min as usize, T + 2);
    assert_eq!(tr.legs.last().map(|l| l.px), Some(px(100.0)));
}

#[test]
fn breakeven_uses_previous_minute_state() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 100.2, 99.9, 100.1);
    set(&mut c, T + 2, 100.3, 100.6, 100.2, 100.5); // first take, the entry is not touched
    set(&mut c, T + 3, 100.1, 100.2, 99.5, 99.8); // stop = entry (the state of the previous minute bar), the price went down
    let tr = sim(c, Side::Long, &ex_nos());
    assert_eq!(tr.takes, 1);
    assert_eq!(
        (tr.kind, tr.exit_min as usize),
        (ExitKind::BreakEven, T + 3)
    );
    assert_eq!(tr.legs.last().map(|l| l.px), Some(px(100.0)));
}

#[test]
fn gap_through_stop_fills_at_open() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 100.1, 99.9, 100.0);
    set(&mut c, T + 2, 94.0, 94.5, 93.0, 93.5); // gap below the stop 95 → at the open
    let tr = sim(c, Side::Long, &ex_nos());
    assert_eq!(tr.kind, ExitKind::HardStop);
    assert!(tr.at_open);
    assert_eq!(tr.legs.last().map(|l| l.px), Some(px(94.0)));
}

#[test]
fn trail_arms_then_exits_on_next_minute() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 100.2, 99.9, 100.1);
    set(&mut c, T + 2, 100.1, 101.2, 100.05, 101.0); // 2 NATR = 1.0 passed → trail 101.2 − 1.0 = 100.2; take 1 filled
    set(&mut c, T + 3, 101.0, 101.0, 100.1, 100.3); // low below the trail 100.2 → exit by the trail
    let tr = sim(c, Side::Long, &ex_nos());
    assert_eq!((tr.kind, tr.exit_min as usize), (ExitKind::Trail, T + 3));
    assert_eq!(tr.legs.last().map(|l| l.px), Some(px(100.2)));
}

#[test]
fn taker_slippage_and_short_mirror() {
    let mut c = trade_world();
    set(&mut c, T + 1, 100.0, 100.1, 99.9, 100.0);
    set(&mut c, T + 2, 100.0, 105.5, 99.9, 105.4); // short: stop 5 % = 105.0 (+ slippage at entry)
    let ex = Params::base().exit; // slip 1 bp
    let tr = sim(c, Side::Short, &ex);
    // short entry: a sell order at open 100 with slippage 1 bp downward = 99.99
    assert_eq!(tr.entry_px, px(99.99));
    assert_eq!(tr.kind, ExitKind::HardStop);
    // stop = 99.99 · 1.05 = 104.9895; the taker buys 1 bp higher: 104.9895 · 1.0001
    let stop = (px(99.99) as i128 * 105 / 100) as i64;
    let fill = stop + (stop as i128 / 10_000) as i64;
    assert_eq!(tr.legs.last().map(|l| l.px), Some(fill));
}

fn mk_trade(entry: usize, exit: usize, exit_px: f64, at_open: bool) -> TradeOut {
    TradeOut {
        entry_min: entry as u32,
        entry_px: px(100.0),
        legs: vec![Leg {
            min: exit as u32,
            px: px(exit_px),
            u: NOTIONAL_U,
            maker: false,
        }],
        exit_min: exit as u32,
        kind: ExitKind::Forced,
        at_open,
        takes: 0,
    }
}

#[test]
fn funding_only_when_held_strictly_through() {
    let base = START_MIN + 100;
    let mut c = flat(START_MIN + 3000, 100.0);
    c.c[base + 49] = px(100.0);
    let fund = |min: usize| Fund {
        min: min as u32,
        rate_e8: 10_000, // 0,0001
        mark: px(100.0),
    };
    let s = Sym::from_cols("T", c, vec![fund(base), fund(base + 50), fund(base + 100)]);
    let tr = mk_trade(base, base + 100, 100.0, false);
    // the payment in the entry minute bar is not «strictly through»; in the exit minute bar (not by a gap) — it is paid
    let long = settle(&s, Side::Long, &tr);
    assert!(
        (long.funding - (-0.05 * 2.0)).abs() < 1e-9,
        "лонг платит 2 выплаты по 0,05: {}",
        long.funding
    );
    let short = settle(&s, Side::Short, &tr);
    assert!((short.funding - 0.10).abs() < 1e-9, "шорт получает");
    let gap = settle(&s, Side::Long, &mk_trade(base, base + 100, 100.0, true));
    assert!(
        (gap.funding - (-0.05)).abs() < 1e-9,
        "выход гэпом по открытию минуты выплаты — выплаты нет"
    );
}

fn fee_taker(n: f64) -> f64 {
    n * 3.5 * 0.9 / 1e4
}

#[test]
fn daily_mtm_splits_and_sums_to_total() {
    // entry 15.09 23:00 UTC (day 0), exit 16.09 01:00 (day 1); the mark at 00:00 — the close of 23:59
    let e = (START_DAY + 1) * 1440 - 60;
    let x = (START_DAY + 1) * 1440 + 60;
    let mut c = flat(START_MIN + 4000, 100.0);
    c.c[(START_DAY + 1) * 1440 - 1] = px(101.0);
    let s = sym(c);
    let tr = mk_trade(e, x, 102.0, false);
    let st = settle(&s, Side::Long, &tr);
    let entry_fee = fee_taker(500.0);
    let exit_fee = fee_taker(500.0 * 1.02);
    let total = 10.0 - entry_fee - exit_fee;
    assert_eq!(st.daily.len(), 2);
    assert!(
        (st.daily[0].1 - (5.0 - entry_fee)).abs() < 1e-6,
        "день 0: переоценка 500·1 % и комиссия входа"
    );
    assert!(
        (st.daily[0].1 + st.daily[1].1 - total).abs() < 1e-9,
        "сумма по суткам = итог сделки"
    );
    assert_eq!((st.daily[0].0, st.daily[1].0), (0, 1));
}

#[test]
fn trade_across_half_boundary_stays_in_entry_half() {
    let last_a = START_DAY + HALF_DAYS - 1;
    let e = (last_a + 1) * 1440 - 60;
    let x = (last_a + 1) * 1440 + 60;
    let c = flat((last_a + 3) * 1440, 100.0);
    let s = sym(c);
    let st = settle(&s, Side::Long, &mk_trade(e, x, 100.0, false));
    assert!(
        st.daily.iter().all(|(d, _)| *d == HALF_DAYS - 1),
        "всё в последних сутках A: {:?}",
        st.daily
    );
}

// ───────────────────────────── §13.11: option `pk` ─────────────────────────────

/// World for `pk`: bars `HB + i` — (maximum, close); the bar's minimum = maximum − 0.5; the other bars — 90.
pub(super) fn bars_world(spec: &[(f64, f64)]) -> Cols {
    let mut c = flat(HB * 60 + 3000, 90.0);
    for (i, (h, close)) in spec.iter().enumerate() {
        let b = (HB + i) * 60;
        for m in b..b + 60 {
            set(&mut c, m, *close, *close, *close, *close);
        }
        set(&mut c, b, *close, *h, h - 0.5, *close);
    }
    c
}

pub(super) fn pk_params() -> Params {
    let mut p = lv_params();
    p.sig.lv.pk = true;
    p
}

/// Mirror of the world for a short: price → `k − цена`, high ↔ low; holes stay holes.
pub(super) fn mirror(c: &Cols, k: f64) -> Cols {
    let mut m = Cols::new();
    for i in 0..c.o.len() {
        if c.o[i] == 0 {
            continue;
        }
        m.o[i] = px(k) - c.o[i];
        m.h[i] = px(k) - c.l[i];
        m.l[i] = px(k) - c.h[i];
        m.c[i] = px(k) - c.c[i];
        m.qv[i] = c.qv[i];
    }
    m
}

#[test]
fn pk_blocks_birth_when_pierced_between_first_pivot_and_birth() {
    // pivots — bars 1 (100.00) and 7 (100.05), level 100.025, pierce limit 100.225; bars 3–4 — a pair with an equal
    // maximum 100.30 (not a pivot), closes below the level: without `pk` the check of the pierce closes does not see it
    let spec = [
        (99.0, 98.6),
        (100.0, 99.6),
        (99.0, 98.6),
        (100.30, 99.9),
        (100.30, 99.9),
        (98.0, 97.6),
        (98.5, 98.1),
        (100.05, 99.65),
        (98.0, 97.6),
        (98.0, 97.6),
    ];
    let off = build_levels(&sym(bars_world(&spec)), &lv_params().sig.lv, Side::Long);
    assert_eq!(off.len(), 1, "без pk уровень рождается");
    assert_eq!(off[0].born as usize, (HB + 9) * 60);
    let on = build_levels(&sym(bars_world(&spec)), &pk_params().sig.lv, Side::Long);
    assert!(
        on.is_empty(),
        "pk: прокол 0,27 % > τ до рождения — уровня нет"
    );
    let mut ok = spec;
    ok[3].0 = 100.22; // 0,195 % < τ
    ok[4].0 = 100.22;
    let on = build_levels(&sym(bars_world(&ok)), &pk_params().sig.lv, Side::Long);
    assert_eq!(on.len(), 1, "прокол в пределах τ уровень не убивает");
    // short — mirrored
    let mc = mirror(&bars_world(&spec), 200.0);
    assert_eq!(
        build_levels(&sym(mc.clone()), &lv_params().sig.lv, Side::Short).len(),
        1
    );
    assert!(build_levels(&sym(mc), &pk_params().sig.lv, Side::Short).is_empty());
}

#[test]
fn pk_rechecks_history_when_pivot_joins() {
    // pivots 1 (100.00), 6 (100.10) → level 100.05 (limit 100.2501), the pair of bars 3–4 with maximum 100.24 passes;
    // the 3rd pivot (bar 9, 99.85) joins, the level price 99.983 (limit 100.183): the pierce 100.24 — a violation
    let spec = [
        (99.0, 98.6),
        (100.0, 99.6),
        (98.5, 98.1),
        (100.24, 99.9),
        (100.24, 99.9),
        (98.0, 97.6),
        (100.10, 99.7),
        (98.0, 97.6),
        (98.0, 97.6),
        (99.85, 99.45),
        (98.0, 97.6),
        (98.0, 97.6),
    ];
    // window L = 90 d > the grid (80 d, v20): until the end of the data nobody drops out
    let mut p0 = lv_params();
    p0.sig.lv.l_days = 90;
    let mut p1 = pk_params();
    p1.sig.lv.l_days = 90;
    let off = build_levels(&sym(bars_world(&spec)), &p0.sig.lv, Side::Long);
    assert_eq!(off.len(), 1);
    assert_eq!(
        off[0].segs.len(),
        2,
        "присоединение 3-го пивота: вторая версия цены"
    );
    assert_eq!(off[0].end, u32::MAX, "без pk уровень жив");
    let on = build_levels(&sym(bars_world(&spec)), &p1.sig.lv, Side::Long);
    assert_eq!(
        on.len(),
        1,
        "при рождении (цена 100,05) прокол 100,24 допустим"
    );
    assert_eq!(
        on[0].end as usize,
        (HB + 11) * 60,
        "присоединение пивота пересчитало предел по новой цене: уровень умер"
    );
}

#[test]
fn pk_rechecks_history_when_member_expires() {
    // window L = 1 d; pivots 1 (100.30), 6 (100.10), 13 (99.95): at joining (price 100.117, limit 100.317) the pierce
    // 100.24 (pair of bars 9–10) is forgiven; at bar 25 pivot 1 drops out → price 100.025 (limit 100.225): the pierce — a violation
    let mut spec = vec![(98.0, 97.6); 31];
    spec[0] = (99.0, 98.6);
    spec[1] = (100.30, 99.9);
    spec[2] = (98.5, 98.1);
    spec[6] = (100.10, 99.7);
    spec[9] = (100.24, 99.9);
    spec[10] = (100.24, 99.9);
    spec[13] = (99.95, 99.55);
    let mut p = lv_params();
    p.sig.lv.l_days = 1;
    let off = build_levels(&sym(bars_world(&spec)), &p.sig.lv, Side::Long);
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].segs.len(), 3, "рождение, присоединение, выпадение");
    assert_eq!(
        off[0].end as usize,
        (HB + 31) * 60,
        "без pk уровень живёт до выпадения пивота 6 (остаётся 1 < N)"
    );
    p.sig.lv.pk = true;
    let on = build_levels(&sym(bars_world(&spec)), &p.sig.lv, Side::Long);
    assert_eq!(on.len(), 1);
    assert_eq!(on[0].segs.len(), 3);
    assert_eq!(
        on[0].end as usize,
        (HB + 26) * 60,
        "выпадение пивота 1 сдвинуло цену вниз: прокол 100,24 теперь нарушение"
    );
}

/// TK-594 (§13.20): without `P42_T0` the grid starts 2026-09-01 — the v20 behavior does not change.
#[test]
fn grid_start_default_is_sep_01() {
    if std::env::var_os("P42_T0").is_some() {
        return;
    }
    assert_eq!(super::data::t0_ms(), super::data::T0_MS);
    assert_eq!(super::data::day_string(0), "2026-09-01");
    assert_eq!(super::data::day_string(14), "2026-09-15");
}

/// TK-683: `par_map_wide` — no more than `threads` workers compute at the same time, the result is in input order; a waiter (`pause`) gives its permit
/// away, the work inside the wait (`Paused::work`) is again under a permit.
#[test]
fn par_map_wide_limits_running_workers() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    let (run, peak, waiting, peak_wait) = (
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    );
    let busy = |ms: u64| {
        peak.fetch_max(run.fetch_add(1, SeqCst) + 1, SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(ms));
        run.fetch_sub(1, SeqCst);
    };
    let items: Vec<usize> = (0..24).collect();
    let out = super::par_map_wide(&items, 8, 2, |&i| {
        busy(2);
        {
            let paused = super::pause(i);
            peak_wait.fetch_max(waiting.fetch_add(1, SeqCst) + 1, SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(10));
            waiting.fetch_sub(1, SeqCst);
            paused.work(|| busy(1));
        }
        i * 2
    });
    assert_eq!(out, items.iter().map(|i| i * 2).collect::<Vec<_>>());
    assert!(
        peak.load(SeqCst) <= 2,
        "считали одновременно {}",
        peak.load(SeqCst)
    );
    assert!(
        peak_wait.load(SeqCst) > 2,
        "ждали одновременно {}",
        peak_wait.load(SeqCst)
    );
    // without `wide` and outside worker threads `pause` is a dummy
    super::pause(0).work(|| ());
    assert_eq!(super::par_map_wide(&items, 2, 2, |&i| i + 1)[23], 24);
}

/// TK-683: the permit goes first to the waiter of the smaller day, on a tie — the one who stood in line earlier.
#[test]
fn par_map_wide_serves_lowest_day_first() {
    let order = std::sync::Mutex::new(Vec::new());
    let ready = std::sync::atomic::AtomicUsize::new(0);
    let items: Vec<usize> = vec![0, 5, 3, 9, 1, 7];
    super::par_map_wide(&items, items.len(), 1, |&day| {
        {
            // all workers give the permit away and gather here; they take it back one at a time
            let _paused = super::pause(day);
            ready.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            while ready.load(std::sync::atomic::Ordering::SeqCst) < items.len() {
                std::thread::yield_now();
            }
        }
        // whoever took the permit holds it until the others get in the queue
        std::thread::sleep(std::time::Duration::from_millis(100));
        order.lock().expect("order").push(day);
    });
    let got = order.into_inner().expect("order");
    // first goes the one who got the permit free; the rest — in ascending day order
    assert!(got[1..].windows(2).all(|w| w[0] < w[1]), "{got:?}");
}

/// TK-899 (В-258): a daily klines link whose file is gone stops `convert` with an error (no `.b42` without that day); a plain file converts.
#[cfg(unix)]
#[test]
fn convert_fails_on_dangling_day_link() {
    use super::data::{convert, day_string};
    let day = day_string(START_DAY);
    let t0 = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
        .expect("day")
        .and_hms_opt(0, 0, 0)
        .expect("hms")
        .and_utc()
        .timestamp_millis();
    let mut csv = String::from("open_time,open,high,low,close,volume,close_time,quote_volume,count,taker_buy_volume,taker_buy_quote_volume,ignore
");
    for m in 0..5i64 {
        let ot = t0 + m * 60_000;
        csv += &format!(
            "{ot},1.{m}0,1.{m}5,0.9{m},1.{m}1,10,{},12.34567,3,4,5,0
",
            ot + 59_999
        );
    }
    let run = |dangling: bool| {
        let tmp = tempfile::tempdir().expect("tmp");
        let dir = tmp.path().join("src").join("AAAUSDT");
        std::fs::create_dir_all(&dir).expect("mkdir");
        let real = tmp.path().join("real.csv");
        std::fs::write(&real, &csv).expect("write");
        std::os::unix::fs::symlink(&real, dir.join(format!("{day}.csv"))).expect("link");
        if dangling {
            std::fs::remove_file(&real).expect("rm");
        }
        let out = tmp.path().join("out");
        let r = convert(&tmp.path().join("src"), &out, 1);
        (
            r.map(|st| st.iter().map(|s| s.rows).sum::<usize>()),
            out.join("AAAUSDT.b42").exists(),
        )
    };
    let (ok, b42) = run(false);
    assert_eq!(ok.expect("convert"), 5);
    assert!(b42);
    let (bad, b42) = run(true);
    assert!(bad.is_err(), "a dangling day link must stop convert");
    assert!(!b42);
}

/// TK-913: `parse_day` reads futures ms and spot µs `open_time` (by value) into the same minute; the header is skipped and counted,
/// a garbage line and an out-of-grid row are counted (not dropped silently), a malformed digit-led row is an error.
#[test]
fn parse_day_ms_us_header_garbage() {
    use super::data::{parse_day, t0_ms, to_ms, Cols, DayStat, US_FROM};
    let t0 = t0_ms();
    let ms = t0 + 3 * 60_000;
    let us = (t0 + 5 * 60_000) * 1000;
    assert_eq!(to_ms(ms), ms);
    assert_eq!(to_ms(us), t0 + 5 * 60_000);
    assert_eq!(to_ms(US_FROM - 1), US_FROM - 1);
    assert_eq!(to_ms(us + 999), t0 + 5 * 60_000);
    let futures = format!(
        "{ms},1.10,1.20,1.00,1.15,10,{},12.34567,3,4,5,0",
        ms + 59_999
    );
    let spot = format!(
        "{us},2.10,2.20,2.00,2.15,20,{},23.45678,7,8,9,0",
        us + 59_999_999
    );
    let header = "open_time,open,high,low,close,volume,close_time,quote_volume,count,taker_buy_volume,taker_buy_quote_volume,ignore";
    let garbage = "<html>oops</html>";
    let late = format!("{},1,1,1,1,1,0,1,0,0,0,0", (t0 + 200 * 86_400_000) * 1000);
    let buf = format!("{header}\r\n{futures}\r\n{garbage}\n{spot}\n{late}\n\n");
    let mut cols = Cols::new();
    let st = parse_day(buf.as_bytes(), &mut cols).expect("parse");
    assert_eq!(
        st,
        DayStat {
            rows: 2,
            header: 1,
            bad: 1,
            out_of_grid: 1,
            first_skipped: Some(garbage.to_string()),
        }
    );
    assert_eq!(st.skipped(), 2);
    assert_eq!(
        (cols.o[3], cols.h[3], cols.l[3], cols.c[3], cols.qv[3]),
        (
            110_000_000,
            120_000_000,
            100_000_000,
            115_000_000,
            1_234_567
        )
    );
    assert_eq!(
        (cols.o[5], cols.h[5], cols.l[5], cols.c[5], cols.qv[5]),
        (
            210_000_000,
            220_000_000,
            200_000_000,
            215_000_000,
            2_345_678
        )
    );
    let filled = cols.o.iter().filter(|&&x| x != 0).count();
    assert_eq!(filled, 2);
    // a µs row lands in the same minute as the ms row of the same instant
    let mut a = Cols::new();
    let mut b = Cols::new();
    let one = |t: i64| format!("{t},1.5,1.6,1.4,1.55,1,0,9.5,1,0,0,0\n");
    parse_day(one(ms).as_bytes(), &mut a).expect("ms");
    parse_day(one(ms * 1000).as_bytes(), &mut b).expect("us");
    assert_eq!((a.o, a.h, a.l, a.c, a.qv), (b.o, b.h, b.l, b.c, b.qv));
    // a digit-led row that does not parse — an error, not a skip
    assert!(parse_day(b"123,1,2\n", &mut Cols::new()).is_err());
    assert!(parse_day(format!("{ms},x,1,1,1,1,0,1\n").as_bytes(), &mut Cols::new()).is_err());
}
