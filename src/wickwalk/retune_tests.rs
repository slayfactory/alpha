//! Tests of the retune reducer (`retunebook`, `retunesens`, `retunesel`, `retunereport`) on a synthetic book.

use super::calmonth::{
    calendar_spans, days_from_civil, pct_per30, render, span_row, Lot, Pos, Row, Span, DAY_MS,
};
use super::retunebook::{
    block_from_positions, compose_blocks, parse_date, perehai_carried, perehai_of, recovery_of,
    scan_stats, BlockRow, BlockStat, Caps, Ctx, PhaseStat, StatMap,
};
use super::retunereport::{drops_md, run, Args};
use super::retunesel::{
    control_guards, lomo, merge_cells, percentile, pipeline, read_cells, score_all, CellDef, Cells,
    Cfg, Coin3, Ring,
};
use super::retunesens::sensitivity;
use std::collections::BTreeMap;
use std::fs;

fn close(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn full_caps() -> Caps {
    Caps {
        fills: true,
        wl: true,
        dd: true,
        runs: true,
        how: true,
        ovl: true,
        expo: true,
        p99: true,
        lots: true,
        coin: true,
        bps: true,
        daily: true,
        fp: true,
    }
}

fn day0() -> i64 {
    days_from_civil(2026, 10, 28)
}

fn positions() -> Vec<Pos> {
    // seven days over a month end; losses cross midnight (day 1 ends with two, day 2 starts with three), exits of one second together, a zero-net position, an empty day
    let d = day0() * DAY_MS;
    let mk = |day: i64, sec: i64, ms: i64, sym: &str, usd: f64| Pos {
        sym: sym.to_string(),
        t_close: d + day * DAY_MS + sec * 1000 + ms,
        usd,
    };
    vec![
        mk(0, 100, 0, "AAA", 12.0),
        mk(0, 200, 0, "BBB", -3.0),
        mk(1, 50, 0, "AAA", 7.0),
        mk(1, 80_000, 0, "CCC", -5.0),
        mk(1, 80_001, 0, "BBB", -2.0),
        mk(2, 10, 0, "AAA", -4.0),
        mk(2, 10, 500, "CCC", -1.0),
        mk(2, 3_000, 0, "BBB", -6.0),
        mk(2, 3_001, 0, "AAA", 0.0),
        mk(2, 3_002, 0, "AAA", 9.0),
        mk(4, 5, 0, "CCC", -20.0),
        mk(4, 6, 0, "AAA", 30.0),
        mk(4, 6, 0, "BBB", -10.0),
        mk(5, 40_000, 0, "AAA", 4.0),
        mk(6, 99, 0, "CCC", 2.0),
    ]
}

fn lots() -> Vec<Lot> {
    let d = day0() * DAY_MS;
    let mk = |sym: &str, a: i64, b: i64, size: f64| Lot {
        sym: sym.to_string(),
        t_in: d + a,
        t_out: d + b,
        size,
    };
    vec![
        mk("AAA", 0, 150_000, 500.0),
        mk("AAA", 20_000, DAY_MS + 90_000_000, 500.0),
        mk("AAA", 30_000, 100_000, 1000.0),
        mk("BBB", 10_000_000, 3 * DAY_MS, 500.0),
        mk("CCC", 2 * DAY_MS, 4 * DAY_MS + 7_000, 500.0),
        mk("CCC", 4 * DAY_MS - 5_000, 6 * DAY_MS, 500.0),
    ]
}

fn assert_rows_equal(a: &Row, b: &Row) {
    assert_eq!(a.positions, b.positions, "positions {}", a.name);
    assert!(close(a.usd, b.usd), "usd {} {} {}", a.name, a.usd, b.usd);
    assert!(close(a.pct, b.pct), "pct {}", a.name);
    assert!(
        close(a.dd_usd, b.dd_usd),
        "dd {} {} {}",
        a.name,
        a.dd_usd,
        b.dd_usd
    );
    assert!(close(a.dd_pct, b.dd_pct), "dd% {}", a.name);
    assert!(close(a.wr, b.wr), "wr {}", a.name);
    assert!(
        close(a.sharpe, b.sharpe),
        "sharpe {} {} {}",
        a.name,
        a.sharpe,
        b.sharpe
    );
    assert_eq!(a.loss_run, b.loss_run, "loss run {}", a.name);
    assert_eq!(
        (a.perehai, a.perehai_open),
        (b.perehai, b.perehai_open),
        "perehai {}",
        a.name
    );
    assert!(
        close(a.best, b.best) && close(a.worst, b.worst),
        "best / worst {}",
        a.name
    );
    assert_eq!(
        (a.n_win, a.n_loss),
        (b.n_win, b.n_loss),
        "wins / losses {}",
        a.name
    );
    assert!(
        close(a.usd_win, b.usd_win) && close(a.usd_loss, b.usd_loss),
        "win $ {}",
        a.name
    );
    assert!(
        close(a.avg_win, b.avg_win) && close(a.avg_loss, b.avg_loss),
        "avg {}",
        a.name
    );
    assert!(close(a.rr, b.rr), "rr {}", a.name);
    assert!(
        close(a.peak, b.peak),
        "peak {} {} {}",
        a.name,
        a.peak,
        b.peak
    );
    assert!(
        close(a.max_lots, b.max_lots),
        "max lots {} {} {}",
        a.name,
        a.max_lots,
        b.max_lots
    );
    assert_eq!(a.max_lots_sym, b.max_lots_sym, "max lots coin {}", a.name);
}

fn month_blocks(pos: &[Pos], lots: &[Lot]) -> (Vec<Span>, Vec<BlockRow>) {
    let lo = day0();
    let spans = calendar_spans(lo, lo + 8);
    let rows = spans
        .iter()
        .map(|sp| block_from_positions("c", "0", sp, pos, lots, 10_000.0))
        .collect();
    (spans, rows)
}

fn ctx_full() -> Ctx {
    Ctx {
        caps: full_caps(),
        deposit: 10_000.0,
        lot_usd: 500.0,
    }
}

#[test]
fn a_calendar_month_from_its_block_equals_calmonth() {
    let (pos, lots) = (positions(), lots());
    let (spans, rows) = month_blocks(&pos, &lots);
    assert_eq!(
        spans.len(),
        2,
        "a month end splits the 8 days into two calendar months"
    );
    for (sp, b) in spans.iter().zip(rows.iter()) {
        let want = span_row(sp, &pos, &lots, Some(10_000.0));
        let (got, ex) = compose_blocks(sp, &[b], ctx_full());
        assert_rows_equal(&want, &got);
        assert_eq!(want.coins, got.coins, "coins {}", sp.name);
        assert_eq!(want.best_coin, got.best_coin, "best coin {}", sp.name);
        assert!(close(want.no_top3, got.no_top3), "no top3 {}", sp.name);
        assert!(ex.recovery_known);
    }
}

#[test]
fn the_partial_month_shows_the_per_30_day_percent_next_to_the_month_percent() {
    // December 1-18: 18 days, net 540 $ on D0 = 10 000 -> month 5.40 %, per 30 days 100 * 540 * 30 / 18 / 10 000 = 9.00 %
    let d1 = days_from_civil(2026, 12, 1);
    let spans = calendar_spans(d1, d1 + 18);
    assert_eq!(spans.len(), 1);
    let mut dec = brow("c", "0", "2026-12", 18, 100.0, 540.0, "x");
    dec.daily = vec![30.0; 18];
    let (row, _) = compose_blocks(&spans[0], &[&dec], ctx_full());
    assert_eq!(row.days, 18);
    assert!(close(row.pct, 5.4), "month % {}", row.pct);
    assert!(
        close(pct_per30(&row), 9.0),
        "per 30 days {}",
        pct_per30(&row)
    );
    // a 30-day month: the two percents are equal; a 31-day month: net 310 $ -> 3.10 % and 3.00 % per 30 days
    let thirty = Row {
        days: 30,
        usd: 300.0,
        deposit: 10_000.0,
        pct: 3.0,
        ..Row::default()
    };
    assert!(close(pct_per30(&thirty), thirty.pct));
    let thirty_one = Row {
        days: 31,
        usd: 310.0,
        pct: 3.1,
        ..thirty.clone()
    };
    assert!(close(pct_per30(&thirty_one), 3.0));
    // the rendered table (the finalists' tables use it) has the column beside the month %
    let (md, tsv) = render(&[thirty_one, row]);
    assert!(
        md.contains("| month % of deposit | % per 30 days |"),
        "{md}"
    );
    assert!(
        md.contains("| 5.40% | 9.00% |"),
        "FAILED the 18-day row: {md}"
    );
    assert!(
        md.contains("| 3.10% | 3.00% |"),
        "FAILED the 31-day row: {md}"
    );
    assert!(tsv.lines().next().unwrap().ends_with("\tpct30"));
    assert!(tsv.lines().nth(2).unwrap().ends_with("\t9.0000"), "{tsv}");
}

#[test]
fn consecutive_blocks_pool_exactly_where_the_book_allows() {
    let (pos, lots) = (positions(), lots());
    let (spans, rows) = month_blocks(&pos, &lots);
    let lo = day0();
    let all = Span {
        key: "all".into(),
        name: "all".into(),
        lo,
        hi: lo + 8,
    };
    let want = span_row(&all, &pos, &lots, Some(10_000.0));
    let members: Vec<&BlockRow> = rows.iter().collect();
    let (got, _) = compose_blocks(&all, &members, ctx_full());
    // exact: sums, extremes, the daily-based numbers, the peaks
    assert_eq!(want.positions, got.positions);
    assert!(close(want.usd, got.usd) && close(want.pct, got.pct) && close(want.wr, got.wr));
    assert_eq!((want.n_win, want.n_loss), (got.n_win, got.n_loss));
    assert!(close(want.avg_win, got.avg_win) && close(want.avg_loss, got.avg_loss));
    assert!(close(want.rr, got.rr));
    assert!(close(want.best, got.best) && close(want.worst, got.worst));
    assert!(
        close(want.sharpe, got.sharpe),
        "sharpe {} {}",
        want.sharpe,
        got.sharpe
    );
    assert_eq!(
        (want.perehai, want.perehai_open),
        (got.perehai, got.perehai_open)
    );
    assert!(close(want.peak, got.peak) && close(want.max_lots, got.max_lots));
    // lower bounds: the drawdown and the losing run of the concatenation are never above the continuous ones
    let block_dd = rows.iter().map(|b| b.dd).fold(0.0f64, f64::max);
    assert!(got.dd_usd >= block_dd - 1e-9 && got.dd_usd <= want.dd_usd + 1e-9);
    assert!(got.loss_run <= want.loss_run);
    assert_eq!(spans.len(), 2);
}

#[test]
fn compose_without_a_group_gives_none_not_zero() {
    let (pos, lots) = (positions(), lots());
    let (spans, rows) = month_blocks(&pos, &lots);
    let mut caps = full_caps();
    caps.dd = false;
    caps.lots = false;
    caps.daily = false;
    let ctx = Ctx {
        caps,
        deposit: 10_000.0,
        lot_usd: 500.0,
    };
    let (r, ex) = compose_blocks(&spans[0], &[&rows[0]], ctx);
    assert!(r.dd_usd.is_nan() && r.dd_pct.is_nan() && r.max_lots.is_nan());
    assert!(ex.depth_pct_d.is_nan() && !ex.recovery_known);
    assert!(r.pct.is_finite());
}

#[test]
fn perehai_carried_over_months_and_recovery() {
    // 6 days: +1, -1, -1, +3 | +0, -2 ; the high runs across the two 3-day months
    let daily = [1.0, -1.0, -1.0, 3.0, 0.0, -2.0];
    let cuts = [(0usize, 3usize), (3, 6)];
    let c = perehai_carried(&daily, &cuts);
    // month 1: highs at day 0 (from -1: 1) and none after: the open stretch 0 -> 2 = 2
    assert_eq!(c.first().copied(), Some((2, true)));
    // month 2: the high at day 3 is new (cum 2 > 1): from max(prev high 0, a-1 = 2) = 2 -> 3 = 1, then days 4, 5 open: 5 - 3 = 2
    assert_eq!(c.get(1).copied(), Some((2, true)));
    // restart at the month start (calmonth's rule) for month 2 alone: the first day is a new high from the start 0
    assert_eq!(perehai_of(&daily[3..]), (2, true));
    // recovery: the deepest daily-close fall is at day 2 (cum -1 from high 1), no new high until day 3 (cum 2 > 1): 1 day
    assert_eq!(recovery_of(&daily), (1, false, true));
    assert_eq!(recovery_of(&[1.0, -1.0, -1.0]), (0, true, true));
}

#[test]
fn percentile_and_dates() {
    assert!(close(percentile(&[1.0, 2.0, 3.0, 4.0, 5.0], 25.0), 2.0));
    assert!(close(
        percentile(&[8.0, 8.0, 8.0, 8.0, 9.0, 9.0, 9.0, 9.0, 10.0], 25.0),
        8.0
    ));
    assert_eq!(
        parse_date("2026-12-18").ok(),
        Some(days_from_civil(2026, 12, 18))
    );
    assert!(parse_date("2026-13-01").is_err());
}

#[test]
fn sensitivity_orders_axes_and_finds_the_interaction() {
    // full factorial 4 x 4 x 4 x 3: S = 3 x0 + x1 (+ nothing from x2, x3)
    let mut levels: Vec<Vec<i32>> = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..3 {
                    for _ in 0..3 {
                        levels.push(vec![a, b, c, d]);
                    }
                }
            }
        }
    }
    let rows: Vec<(&[i32], f64)> = levels
        .iter()
        .map(|l| (l.as_slice(), 3.0 * f64::from(l[0]) + f64::from(l[1])))
        .collect();
    let s = sensitivity(&rows, &[0, 1, 2, 3], 5);
    let e: Vec<f64> = s.axes.iter().map(|a| a.eta2).collect();
    assert!(close(e[0], 0.9) && close(e[1], 0.1), "{e:?}");
    assert!(e[2].abs() < 1e-12 && e[3].abs() < 1e-12);
    assert!(s.axes[0].tree > s.axes[1].tree && s.axes[1].tree > s.axes[2].tree);
    assert!(s.axes[0].beta.abs() > s.axes[1].beta.abs());
    assert!(close(s.lin_r2_main, 1.0));
    // an interaction: S = x0 * x1 (centred), nothing else
    let rows2: Vec<(&[i32], f64)> = levels
        .iter()
        .map(|l| {
            (
                l.as_slice(),
                (f64::from(l[0]) - 1.5) * (f64::from(l[1]) - 1.5),
            )
        })
        .collect();
    let s2 = sensitivity(&rows2, &[0, 1, 2, 3], 3);
    let top = s2.pairs.first().map(|p| (p.a, p.b));
    assert_eq!(top, Some((0, 1)));
    assert!(
        s2.axes[0].eta2 < 1e-9,
        "the one-hot effect of a pure interaction is 0"
    );
    assert!(s2.lin_r2 > 0.99 && s2.lin_r2_main < 0.01);
}

fn block(days: i64, pos: f64, net: f64, mean_open: f64) -> BlockStat {
    let mut b = BlockStat::new(days);
    b.pos = pos;
    b.fills = pos * 2.0;
    b.net = net;
    b.how3_fills = 0.0;
    b.how3_net = 0.0;
    b.how21_fills = 0.0;
    b.how21_net = 0.0;
    b.ovl_fills = 0.0;
    b.open_usd_s = mean_open * 86_400.0 * f64::from(i32::try_from(days).unwrap_or(0));
    b.peak = 5_000.0;
    b.p99 = 2_000.0;
    b.rows = 1;
    // the coin columns are absent in these tests (admission (c) is `n/a` without a coin3 row)
    b.no_top3 = f64::NAN;
    b.coins = f64::NAN;
    b
}

/// A phase whose three tune blocks (31, 30, 18 days) each have the per-30-day month % `m` on D0 = 10 000 and the given mean open notional.
fn phase_with(m: f64, mean_open: f64) -> PhaseStat {
    let nets: Vec<f64> = [31i64, 30, 18]
        .iter()
        .map(|d| m * f64::from(i32::try_from(*d).unwrap_or(0)) * 10_000.0 / 3_000.0)
        .collect();
    PhaseStat {
        blocks: [31i64, 30, 18]
            .iter()
            .zip(nets.iter())
            .map(|(d, n)| block(*d, 200.0, *n, mean_open))
            .collect(),
    }
}

fn cfg() -> Cfg {
    let mut c = Cfg::spec(10_000.0, 189_319.0, 197_350.0);
    c.unknown_passes = true; // no coin3 in these tests
    c
}

fn stat_one(m: f64, mean_open: f64) -> BTreeMap<String, PhaseStat> {
    let mut b = BTreeMap::new();
    b.insert("0".to_string(), phase_with(m, mean_open));
    b.insert("500".to_string(), phase_with(m * 0.9, mean_open));
    b
}

#[test]
fn score_is_the_worst_block_with_the_phase_penalty() {
    // two phases; blocks' m per phase: [1, 2, 3] and [2, 2, 4] -> mins 1 and 2 -> S = 1.5 - 0.5 * 1 = 1.0; the mean score: means 2 and 8/3 -> 2.3333 - 0.3333 = 2.0
    let mk = |ms: [f64; 3]| PhaseStat {
        blocks: [31i64, 30, 18]
            .iter()
            .zip(ms.iter())
            .map(|(d, m)| {
                block(
                    *d,
                    500.0,
                    m * f64::from(i32::try_from(*d).unwrap_or(0)) * 10_000.0 / 3_000.0,
                    20.0,
                )
            })
            .collect(),
    };
    let mut ph = BTreeMap::new();
    ph.insert("0".to_string(), mk([1.0, 2.0, 3.0]));
    ph.insert("500".to_string(), mk([2.0, 2.0, 4.0]));
    let s = super::retunesel::score_cell(&cfg(), "x", "R3", &ph, &[], &[0, 1, 2], &Coin3::new())
        .unwrap();
    assert!(close(s.s, 1.0), "{}", s.s);
    assert!(close(s.s_mean, 2.0), "{}", s.s_mean);
    assert_eq!(s.min_block, 0);
    assert_eq!(s.n_phases, 2);
}

#[test]
fn a_cell_missing_a_header_phase_fails_p_and_gets_the_range_penalty() {
    let c = cfg();
    let want: Vec<String> = ["0", "500"].iter().map(|s| (*s).to_string()).collect();
    // both phases: p holds, S = median(20, 18) - 1 = 18
    let full = super::retunesel::score_cell(
        &c,
        "x",
        "R3",
        &stat_one(20.0, 20.0),
        &want,
        &[0, 1, 2],
        &Coin3::new(),
    )
    .unwrap();
    assert_eq!(full.adm.p, Some(true));
    assert!(full.adm.ok && close(full.s, 18.0), "{}", full.s);
    // the part 500 has no rows: p fails, the cell is not admitted, and the missing phase counts as a phase with no position (m = 0),
    // so S = median(20, 0) - 0.5 * 20 = 0, not the 20 of the one phase it has
    let mut one = stat_one(20.0, 20.0);
    one.remove("500");
    let part = super::retunesel::score_cell(&c, "x", "R3", &one, &want, &[0, 1, 2], &Coin3::new())
        .unwrap();
    assert_eq!(part.adm.p, Some(false));
    assert!(
        !part.adm.ok,
        "a cell with a missing phase must not be admitted"
    );
    assert!(
        close(part.s, 0.0) && close(part.s_mean, 0.0),
        "{} {}",
        part.s,
        part.s_mean
    );
    assert_eq!(part.n_phases, 1);
    assert!(
        part.m_med.iter().all(|m| close(*m, 10.0)),
        "{:?}",
        part.m_med
    );
    // a header with no `phases=` cannot be checked: p is n/a and (unknown_passes off) does not admit
    let mut strict = cfg();
    strict.unknown_passes = false;
    let none = super::retunesel::score_cell(
        &strict,
        "x",
        "R3",
        &stat_one(20.0, 20.0),
        &[],
        &[0, 1, 2],
        &Coin3::new(),
    )
    .unwrap();
    assert_eq!(none.adm.p, None);
}

/// В-339: the guard (h) is computed by the reducer from the book's own control rows. The input is the per-block rows of `v4/t2_exposure.tsv` (the Python run's output, now history): the mean open notional of a block is
/// recovered as net × 1 000 ÷ ratio (exact to 1e-5, the file rounds the notional to 0.1 $), the pooled ratio and the median over the parts are then the reducer's own.
#[test]
fn guard_h_is_computed_from_the_control_rows_and_reproduces_the_v4_values() {
    let text = include_str!("../../kb/task/TK-1125/retune/v4/t2_exposure.tsv");
    let days = [("Oct", 31i64), ("Nov", 30), ("Dec", 18)];
    let mut stats: StatMap = BTreeMap::new();
    let mut stored: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for l in text.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        let (net, ratio): (f64, f64) = (c[4].parse().unwrap(), c[6].parse().unwrap());
        if c[2] == "pooled" {
            stored.entry(c[1].to_string()).or_default().push(ratio);
            continue;
        }
        let d = days.iter().find(|x| x.0 == c[2]).unwrap().1;
        stats
            .entry(format!("ctl-{}", c[1]))
            .or_default()
            .entry(c[0].to_string())
            .or_insert_with(|| PhaseStat { blocks: Vec::new() })
            .blocks
            .push(block(d, 200.0, net, net * 1000.0 / ratio));
    }
    let mut r3 = cd("ctl-R3", "ctrl", "R3", "", "", &[]);
    r3.ctrl = "live-r3".into();
    let mut r2 = cd("ctl-R2", "ctrl", "R2", "", "", &[]);
    r2.ctrl = "live-r2".into();
    let cells = Cells {
        defs: vec![r3, r2],
        ..Cells::default()
    };
    let g = control_guards(&cfg(), &cells, &stats, &[0, 1, 2]);
    assert_eq!(g.len(), 2);
    for (kind, want) in [("R3", 197_350.0), ("R2", 189_319.0)] {
        let c = g.iter().find(|c| c.base == kind).unwrap();
        assert_eq!(c.parts.len(), 4, "{kind}: 4 phases of the control");
        assert!(
            close(c.guard.round(), want),
            "{kind}: guard {} is not {want}",
            c.guard
        );
        // against the stored pooled column of the Python run: parts and 0.9 × the median agree to well under 1 unit of ~2e5
        let st = &stored[kind];
        for ((_, r), s) in c.parts.iter().zip(st.iter()) {
            assert!((r - s).abs() < 1.0, "{kind}: part ratio {r} vs stored {s}");
        }
        assert!(
            (c.guard - 0.9 * super::retunesel::median(st)).abs() < 1.0,
            "{kind}: {}",
            c.guard
        );
    }
    // a book with no live control of a kind gives no guard for it, and (h) is n/a rather than a failure
    let none = control_guards(&cfg(), &Cells::default(), &stats, &[0, 1, 2]);
    assert!(none.is_empty());
    let mut nan_cfg = cfg();
    nan_cfg.guard_r3 = f64::NAN;
    let s = super::retunesel::score_cell(
        &nan_cfg,
        "x",
        "R3",
        &stat_one(20.0, 20.0),
        &[],
        &[0, 1, 2],
        &Coin3::new(),
    )
    .unwrap();
    assert_eq!(s.adm.h, None);
}

#[test]
fn a_cell_that_wins_only_by_exposure_fails_guard_h() {
    // the control: m = 20 % per 30 days on D0 = 10 000 and 20 $ mean open notional: pooled net 5 267 $ / 20 = 263 333 per 1 000 $ (guard R3 197 350)
    let c = cfg();
    let control = super::retunesel::score_cell(
        &c,
        "ctl",
        "R3",
        &stat_one(20.0, 20.0),
        &[],
        &[0, 1, 2],
        &Coin3::new(),
    )
    .unwrap();
    // the exposure cell: twice the score, but 5 times the mean open notional -> the ratio falls below the guard although m is higher
    let heavy = super::retunesel::score_cell(
        &c,
        "heavy",
        "R3",
        &stat_one(40.0, 100.0),
        &[],
        &[0, 1, 2],
        &Coin3::new(),
    )
    .unwrap();
    assert!(heavy.s > control.s);
    assert_eq!(control.adm.h, Some(true), "ratio {}", control.ratio);
    assert_eq!(heavy.adm.h, Some(false), "ratio {}", heavy.ratio);
    assert!(control.adm.ok && !heavy.adm.ok);
    // the same cell on R2 is read against the R2 guard
    assert!(heavy.ratio < c.guard_r2 && heavy.ratio < c.guard_r3);
}

#[test]
fn each_admission_condition_can_fail_alone() {
    let c = cfg();
    let base = |f: &dyn Fn(&mut PhaseStat)| {
        let mut ph = stat_one(20.0, 20.0);
        for p in ph.values_mut() {
            f(p);
        }
        super::retunesel::score_cell(&c, "x", "R2", &ph, &[], &[0, 1, 2], &Coin3::new()).unwrap()
    };
    assert!(base(&|_| {}).adm.ok);
    // (a) a block below zero
    let a = base(&|p| {
        if let Some(b) = p.blocks.get_mut(1) {
            b.net = -1.0;
        }
    });
    assert_eq!(a.adm.a, Some(false));
    assert!(!a.adm.ok);
    // (b) too few positions: 100 per 30 days is 60 for 18 days
    let b = base(&|p| {
        if let Some(x) = p.blocks.get_mut(2) {
            x.pos = 59.0;
        }
    });
    assert_eq!(b.adm.b, Some(false));
    // 60 is enough
    let b2 = base(&|p| {
        if let Some(x) = p.blocks.get_mut(2) {
            x.pos = 60.0;
        }
    });
    assert_eq!(b2.adm.b, Some(true));
    // (d) end-of-tape exits above 5 % of the fills, and above 10 % of |net| in $
    let d1 = base(&|p| {
        for x in &mut p.blocks {
            x.how3_fills = x.fills * 0.06;
        }
    });
    assert_eq!(d1.adm.d, Some(false));
    let d2 = base(&|p| {
        for x in &mut p.blocks {
            x.how3_fills = 1.0;
            x.how3_net = x.net * 0.2;
        }
    });
    assert_eq!(d2.adm.d, Some(false));
    // (e) the peak above D0
    let e = base(&|p| {
        if let Some(x) = p.blocks.get_mut(0) {
            x.peak = 10_000.5;
        }
    });
    assert_eq!(e.adm.e, Some(false));
    // (f) the windows-not-joined mark is not a bar
    let f = base(&|p| {
        for x in &mut p.blocks {
            x.ovl_fills = x.fills * 0.05;
        }
    });
    assert_eq!(f.adm.f_flag, Some(true));
    assert!(f.adm.ok);
    // an absent column is n/a, and with unknown_passes off it does not admit
    let mut strict = cfg();
    strict.unknown_passes = false;
    let ph = stat_one(20.0, 20.0);
    let s = super::retunesel::score_cell(&strict, "x", "R2", &ph, &[], &[0, 1, 2], &Coin3::new())
        .unwrap();
    assert_eq!(s.adm.c, None);
    assert!(!s.adm.ok);
}

fn cd(id: &str, stage: &str, base: &str, entry: &str, region: &str, ax: &[i32]) -> CellDef {
    CellDef {
        id: id.into(),
        stage: stage.into(),
        base: base.into(),
        entry: entry.into(),
        region: region.into(),
        ax: ax.to_vec(),
        ..CellDef::default()
    }
}

#[test]
fn seeds_plateau_ring_and_the_spike_test() {
    let axes: Vec<String> = ["A", "B", "K1"].iter().map(|s| (*s).to_string()).collect();
    let mut defs: Vec<CellDef> = Vec::new();
    let mut stats: StatMap = BTreeMap::new();
    let mut put = |d: CellDef, m: f64, defs: &mut Vec<CellDef>| {
        stats.insert(d.id.clone(), stat_one(m, 1.0));
        defs.push(d);
    };
    // stage 1: entry E1 (strong) and E2 (weak), 4 filter points each; the seed needs 3 admitted
    for k in 0..4 {
        put(
            cd(&format!("e1-{k}"), "s1", "R2", "E1", "", &[0, 0, k]),
            8.0 + f64::from(k),
            &mut defs,
        );
        put(
            cd(&format!("e2-{k}"), "s1", "R2", "E2", "", &[3, 3, k]),
            2.0 + f64::from(k),
            &mut defs,
        );
    }
    // stage 2: a 5 x 5 region on A and B, S = 10 - L1 distance from (2, 2), a spike of 50 at (3, 3)
    for a in 0..5 {
        for b in 0..5 {
            let s = if (a, b) == (3, 3) {
                50.0
            } else {
                10.0 - f64::from((a - 2i32).abs() + (b - 2i32).abs())
            };
            put(
                cd(&format!("g{a}{b}"), "s2", "R2", "", "REG", &[a, b, 1]),
                s,
                &mut defs,
            );
        }
    }
    // the ring of g22: four cells with S 3, 4, 5, 6 -> p25 3.75 > 0
    for (k, s) in [3.0, 4.0, 5.0, 6.0].iter().enumerate() {
        let mut d = cd(&format!("r{k}"), "ring", "R2", "", "", &[2, 2, 1]);
        d.parent = "g22".into();
        put(d, *s, &mut defs);
    }
    let cells = Cells {
        axes,
        defs,
        ..Cells::default()
    };
    let mut c = cfg();
    c.seed_min_admitted = 3;
    let sc = score_all(&c, &cells, &stats, &[0, 1, 2], &Coin3::new());
    let pl = pipeline(&c, &cells, &sc);
    // seeds: E1 ranks first (median of 8, 9, 10, 11 minus the phase penalty), both qualify, E1 is picked; E2 is 3 levels away on A and B (L1 6 levels) -> picked too
    assert_eq!(pl.seeds.first().map(|s| s.entry.as_str()), Some("E1"));
    assert!(pl.seeds.iter().all(|s| s.n == 4 && s.admitted == 4));
    assert_eq!(pl.seeds.iter().filter(|s| s.picked).count(), 2);
    // stage 2: the interior 3 x 3 cells are candidates
    assert_eq!(pl.cands.len(), 9);
    let cand = |id: &str| {
        pl.cands
            .iter()
            .find(|x| cells.defs.get(x.cell).is_some_and(|d| d.id == id))
            .unwrap()
    };
    assert!(
        !cand("g33").spike_ok && !cand("g33").qualifies,
        "own S 50 against 1.5 x the median of its block"
    );
    assert!(cand("g22").spike_ok && cand("g22").qualifies);
    assert_eq!(cand("g22").block_n, 9);
    // the ring was run only for g22 and is positive -> g22 is carried (the others have no ring)
    assert!(matches!(cand("g22").ring, Ring::Positive(p, 4) if close(p, 3.375)));
    assert_eq!(cand("g21").ring, Ring::NotRun);
    assert!(cand("g22").carried);
    assert_eq!(pl.cands.iter().filter(|x| x.carried).count(), 1);
}

#[test]
fn leave_one_month_out_reads_the_left_out_block() {
    // one entry of 4 cells whose block 2 (the 18-day block) is weak: with that block left out the S rises, and the left-out value is the weak block's
    let mut defs = Vec::new();
    let mut stats: StatMap = BTreeMap::new();
    for k in 0..4 {
        let mut ph = BTreeMap::new();
        let mut p = phase_with(10.0, 1.0);
        if let Some(b) = p.blocks.get_mut(2) {
            b.net = 0.0;
        }
        ph.insert("0".to_string(), p);
        let d = cd(&format!("c{k}"), "s1", "R2", "E", "", &[k, 0]);
        stats.insert(d.id.clone(), ph);
        defs.push(d);
    }
    let mut ctl = cd("ctl", "ctrl", "R2", "", "", &[0, 0]);
    ctl.ctrl = "live-r2".into();
    stats.insert("ctl".into(), stat_one(10.0, 1.0));
    defs.push(ctl);
    let cells = Cells {
        axes: vec!["A".into(), "B".into()],
        defs,
        ..Cells::default()
    };
    let mut c = cfg();
    c.seed_min_admitted = 1;
    // the 18-day block with net 0 fails admission (b) only when positions are too few; here it passes, so the weak block lowers S in the full run
    let full = score_all(&c, &cells, &stats, &[0, 1, 2], &Coin3::new());
    assert!(full
        .first()
        .and_then(|x| x.as_ref())
        .is_some_and(|s| close(s.s, 0.0) && s.min_block == 2));
    let l = lomo(&c, &cells, &stats, &[0, 1, 2], &Coin3::new(), 5);
    let out = l
        .iter()
        .find(|x| x.left_out == 2 && x.what == "seed centre")
        .unwrap();
    assert!(
        close(out.s_in, 10.0),
        "S on the two other blocks: {}",
        out.s_in
    );
    assert!(
        close(out.out_pct, 0.0),
        "the left-out block is the weak one: {}",
        out.out_pct
    );
    assert!(l.iter().any(|x| x.what.starts_with("control")));
}

/// One synthetic (cell, part, block) of the book: `n` positions, `net` $ spread evenly over the `days`, a fill-set fingerprint.
fn brow(cell: &str, part: &str, block: &str, days: i64, n: f64, net: f64, fp: &str) -> BlockRow {
    let mut b = BlockRow::zero(cell, part, block, days);
    let d = f64::from(i32::try_from(days).unwrap_or(1));
    b.n_pos = n;
    b.n_fills = 2.0 * n;
    b.coins = 12.0;
    b.net = net;
    b.dd = net.min(0.0).abs() + 5.0;
    let (w, l) = if net >= 0.0 { (n, 0.0) } else { (0.0, n) };
    b.n_win = w;
    b.usd_win = net.max(0.0);
    b.n_loss = l;
    b.usd_loss = net.min(0.0);
    b.best = net / n;
    b.worst = net / n;
    b.loss_run = l;
    b.sharpe = 1.0;
    b.best_coin = "AAA".into();
    b.no_best = net * 0.5;
    b.no_top3 = net * 0.2;
    b.peak_open = 5_000.0;
    b.mean_open = 20.0;
    b.p99_open = 200.0;
    b.max_lots = 1.0;
    b.max_lots_coin = "AAA".into();
    b.net_bps_fill = 1.0;
    b.fp_in = fp.into();
    b.daily = vec![net / d; usize::try_from(days).unwrap_or(0)];
    b
}

const BOOK_HEAD: &str = "cell\tpart\tblock\tdays\tn_pos\tn_fills\tcoins\tnet\tdd\tn_win\tusd_win\tn_loss\tusd_loss\tbest\tworst\tloss_run\tsharpe\tbest_coin\tno_best\tno_top3\tpeak_open\tmean_open\tp99_open\tmax_lots\tmax_lots_coin\tn_end\tend_net\tn_netted\tnetted_net\tn_ov\tnet_bps_fill\tfp_in\tdaily\n";

fn write_book(path: &std::path::Path, head: &str, rows: &[BlockRow]) {
    let mut t = format!("{head}\n{BOOK_HEAD}");
    for r in rows {
        let cols: Vec<String> = vec![
            r.cell.clone(),
            r.part.clone(),
            r.block.clone(),
            r.days.to_string(),
            r.n_pos.to_string(),
            r.n_fills.to_string(),
            r.coins.to_string(),
            r.net.to_string(),
            r.dd.to_string(),
            r.n_win.to_string(),
            r.usd_win.to_string(),
            r.n_loss.to_string(),
            r.usd_loss.to_string(),
            r.best.to_string(),
            r.worst.to_string(),
            r.loss_run.to_string(),
            r.sharpe.to_string(),
            r.best_coin.clone(),
            r.no_best.to_string(),
            r.no_top3.to_string(),
            r.peak_open.to_string(),
            r.mean_open.to_string(),
            r.p99_open.to_string(),
            r.max_lots.to_string(),
            r.max_lots_coin.clone(),
            "0".into(),
            "0".into(),
            "0".into(),
            "0".into(),
            "0".into(),
            r.net_bps_fill.to_string(),
            r.fp_in.clone(),
            r.daily
                .iter()
                .map(|x| format!("{x:.4}"))
                .collect::<Vec<_>>()
                .join(","),
        ];
        t.push_str(&cols.join("\t"));
        t.push('\n');
    }
    fs::write(path, t).unwrap();
}

fn tmp(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("retune-{tag}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

const HEAD1: &str = "# d0=10000 blocks=2026-10 phases=0,500 stage=s1";

#[test]
fn the_book_is_read_once_a_block_twice_is_refused_and_a_wrong_days_too() {
    let dir = tmp("book");
    let d0 = days_from_civil(2026, 10, 1);
    let rows = vec![
        brow("c1", "0", "2026-10", 31, 100.0, 310.0, "aa"),
        brow("c1", "500", "2026-10", 31, 120.0, 620.0, "bb"),
        brow("c1", "0", "2026-11", 30, 100.0, 300.0, "cc"),
    ];
    let book = dir.join("book.tsv");
    write_book(&book, HEAD1, &rows);
    let spans = calendar_spans(d0, d0 + 31);
    let sc = scan_stats(&book, &spans, "").unwrap();
    assert_eq!(sc.rows, 3);
    assert_eq!(sc.outside, 1, "November is in no span");
    assert!(sc.caps.wl && sc.caps.dd && sc.caps.expo && sc.caps.how && sc.caps.daily && sc.caps.fp);
    assert_eq!(sc.meta.stage, "s1");
    assert!((sc.meta.d0 - 10_000.0).abs() < 1e-9);
    let b = &sc.stats["c1"]["0"].blocks[0];
    assert!(close(b.net, 310.0) && close(b.pos, 100.0) && b.rows == 1);
    assert!(close(b.mean_open(), 20.0));
    assert_eq!(sc.missing, 0);
    assert_eq!(
        sc.book_phases,
        vec![(String::new(), vec!["0".to_string(), "500".to_string()])]
    );
    assert_eq!(sc.fillsets.len(), 1, "one cell, one fill-set hash");
    // the same (cell, part, block) twice
    let mut dup = rows.clone();
    dup.push(brow("c1", "0", "2026-10", 31, 100.0, 310.0, "aa"));
    write_book(&book, HEAD1, &dup);
    assert!(scan_stats(&book, &spans, "").is_err());
    // a block whose `days` is not the span's
    write_book(
        &book,
        HEAD1,
        &[brow("c1", "0", "2026-10", 30, 100.0, 300.0, "aa")],
    );
    assert!(scan_stats(&book, &spans, "").is_err());
    // Σ daily is not net
    let mut bad = brow("c1", "0", "2026-10", 31, 100.0, 310.0, "aa");
    bad.daily = vec![1.0; 31];
    write_book(&book, HEAD1, &[bad]);
    assert!(super::retunebook::scan_blocks(&book, "", &|_, _| true).is_err());
    fs::remove_dir_all(&dir).ok();
}

fn cells_text(rows: &[&str]) -> String {
    let mut t = String::from(
        "cell\tgroup\tbase\tcanon\tep\tfpt\tname\tL_E1\tV_E1\tL_K1\tV_K1\tL_B0\tV_B0\n",
    );
    for r in rows {
        t.push_str(r);
        t.push('\n');
    }
    t
}

/// V2 (verifier RETURN on run H): `alpha-wickentry retune gen --kind joint` without `--group` writes `joint:<stage>:<id>`; the reducer read only `edge:` and refused it.
#[test]
fn the_default_joint_group_is_read_as_the_edge_stage() {
    let dir = tmp("joint-group");
    let rows = [
        "0\tjoint:s2:3916\tr2:75:2.5;np=1\tr2:75\t-1\t-1\t\t6\t75\t0\t0.035\t1\tr2",
        "1\tedge:s2:3916\tr2:120:2.5;np=1\tr2:120\t-1\t-1\t\t8\t120\t0\t0.035\t1\tr2",
    ];
    fs::write(dir.join("cells.tsv"), cells_text(&rows)).unwrap();
    let c = read_cells(&dir.join("cells.tsv"), &[], "").unwrap();
    assert_eq!(
        c.defs.iter().map(|d| d.stage.as_str()).collect::<Vec<_>>(),
        ["edge", "edge"]
    );
    // a group of no known kind is still refused, and the message names `joint`
    fs::write(
        dir.join("bad.tsv"),
        cells_text(&["0\tjoin:s2:1\tr2:75:2.5;np=1\tr2:75\t-1\t-1\t\t6\t75\t0\t0.035\t1\tr2"]),
    )
    .unwrap();
    let e = read_cells(&dir.join("bad.tsv"), &[], "")
        .unwrap_err()
        .to_string();
    assert!(e.contains("joint:<centre>"), "{e}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_report_runs_end_to_end_and_names_every_axis() {
    let dir = tmp("e2e");
    let cells = cells_text(&[
        "1\tctrl\tr3:0.33:2:1:1;np=1\tr3:0.33:2:1:1\t-1\t-1\tlive-r3\t-2\t\t1\t0.05\t0\tr3",
        "2\ts1\tr2:10:p15:a0.33@1;np=1\tr2:10\t0\t0\t\t0\t5\t0\t0.025\t1\tr2",
        "3\ts1\tr2:10:p15:a0.33@1;np=1\tr2:10b\t0\t1\t\t1\t10\t1\t0.035\t1\tr2",
        "4\ts1\tr3:0.33:2:1:1;np=1\tr3:0.33b\t1\t0\t\t-1\t\t0\t0.025\t0\tr3",
        "5\ts1\tr3:0.33:2:1:1;np=1\tr3:0.33c\t1\t1\t\t-1\t\t1\t0.035\t0\tr3",
    ]);
    fs::write(dir.join("cells.tsv"), cells).unwrap();
    let mut rows = Vec::new();
    for (c, net, fp) in [
        ("1", 30.0, "f1"),
        ("2", 40.0, "f2"),
        ("3", 10.0, "f3"),
        ("4", 25.0, "f4"),
        ("5", 5.0, "f5"),
    ] {
        for p in ["0", "500"] {
            // cell 5 has no rows for the part 500 although the header lists it
            if c == "5" && p == "500" {
                continue;
            }
            rows.push(brow(c, p, "2026-10", 5, 100.0, net * 5.0, fp));
        }
    }
    write_book(
        &dir.join("book.tsv"),
        "# d0=10000 blocks=2026-10 phases=0,500 stage=s1",
        &rows,
    );
    let out = dir.join("out");
    let args = Args {
        cells: vec![dir.join("cells.tsv")],
        book: vec![dir.join("book.tsv")],
        live: vec![],
        coin3: None,
        tune: "2026-10-01..2026-10-05".into(),
        check: None,
        d0: 10_000.0,
        guard_r2: Some(1.0),
        guard_r3: Some(1.0),
        trials: 67_941,
        top: 2,
        lot_usd: 500.0,
        unknown_passes: true,
        seed_min_admitted: 1,
        cand_min_l1: 0,
        filter_axes: vec!["K1".into()],
        r3_inert: vec!["E1".into()],
        min_pos_per30: 100.0,
        top_plateau: 0,
        finalist_stages: Vec::new(),
        out: out.clone(),
    };
    run(&args).unwrap();
    let md = fs::read_to_string(out.join("retune-report.md")).unwrap();
    for needle in [
        "## 3. Sensitivity",
        "October 1–5 2026",
        "live-r3",
        "## 7. Leave-one-month-out",
        "67941",
        "distinct fill sets (hash of the `fp_in` series) among the tune cells: 5",
        "distinct `canon` strings (the same trial counted once): 5",
    ] {
        // one line, with FAILED in it: the build host's test filter prints only such lines
        assert!(
            md.contains(needle),
            "FAILED report lacks {needle:?}: {}",
            md.replace('\n', " / ")
        );
    }
    let scored = fs::read_to_string(out.join("cells-scored.tsv")).unwrap();
    assert_eq!(
        scored.lines().count(),
        6,
        "FAILED header + 5 cells: {}",
        scored.replace('\n', " / ")
    );
    // the missing-phase condition (p): only the cell without its part 500 fails it
    let col_p = scored
        .lines()
        .next()
        .unwrap()
        .split('\t')
        .position(|h| h == "p")
        .unwrap();
    let p_of = |id: &str| {
        scored
            .lines()
            .find(|l| l.split('\t').next() == Some(id))
            .map(|l| l.split('\t').nth(col_p).unwrap_or("?").to_string())
    };
    assert_eq!(
        p_of("5").as_deref(),
        Some("0"),
        "FAILED cell 5 lacks a phase: {scored}"
    );
    assert_eq!(
        p_of("4").as_deref(),
        Some("1"),
        "FAILED cell 4 has both phases: {scored}"
    );
    assert!(
        md.contains("fail (p) a phase of the header missing"),
        "FAILED funnel column p"
    );
    let fin = fs::read_to_string(out.join("calmonth-finalists.tsv")).unwrap();
    assert!(fin.lines().count() > 3, "FAILED finalists: {fin}");
    let sens = fs::read_to_string(out.join("sensitivity.tsv")).unwrap();
    assert!(sens.lines().count() > 1, "FAILED sensitivity: {sens}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn cells_file_reads_the_driver_schema() {
    let dir = tmp("cells");
    fs::write(
        dir.join("c.tsv"),
        cells_text(&[
            "7\ts1\tr3:0.33:2:1:1;np=1\tk\t3\t4\t\t4\t20\t2\t0.05\t0\tr3",
            "8\ts1\tr2:10:p15:a0.33@1;np=1\tk2\t3\t5\t\t4\t20\t2\t0.05\t1\tr2",
            "9\tctrl\tr2:10:p15:a0.33@1\tk3\t-1\t-1\t\t-2\t\t-2\t\t-2\t",
        ]),
    )
    .unwrap();
    let c = read_cells(&dir.join("c.tsv"), &["E1".to_string()], "").unwrap();
    assert_eq!(c.axes, vec!["E1", "K1", "B0"]);
    assert_eq!(c.defs[0].base, "R3");
    assert_eq!(c.defs[0].base_full, "r3:0.33:2:1:1;np=1");
    assert_eq!(
        c.defs[0].ax,
        vec![-1, 2, 0],
        "R3: E1 inert, B0 = 0 (levels r3,r2)"
    );
    assert_eq!(c.defs[0].entry, "3");
    assert_eq!(c.defs[1].ax, vec![4, 2, 1]);
    assert_eq!(c.defs[2].stage, "ctrl");
    assert_eq!(
        c.defs[2].ctrl, "ctrl-9",
        "a control without a name column gets ctrl-<id>"
    );
    assert_eq!(c.defs[2].entry, "");
    assert_eq!(
        c.defs[2].ax,
        vec![-1, -1, 1],
        "off the grid (-2) is read as inert"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn two_stage_files_are_namespaced_profiles_find_their_axis_and_stage_two_gets_a_fine_coordinate() {
    let dir = tmp("two");
    fs::write(
        dir.join("a.tsv"),
        cells_text(&["5\ts1\tr2:10:p15:a0.33@1;np=1\tk\t0\t0\t\t2\t10\t1\t0.035\t1\tr2"]),
    )
    .unwrap();
    fs::write(
        dir.join("b.tsv"),
        cells_text(&[
            "5\tprof:5\tr2:5:p15:a0.33@1;np=1\tk1\t-1\t-1\t\t0\t5\t1\t0.035\t1\tr2",
            "2\tprof:5\tr2:10:p15:a0.33@1;np=1\tk2\t-1\t-1\t\t2\t10\t2\t0.07\t1\tr2",
            "3\tprof:99\tr2:10:p15:a0.33@1;np=1\tk3\t-1\t-1\t\t2\t10\t0\t0.025\t1\tr2",
            "10\ts2:A\tr2:10:p15:a0.33@1;np=1\tk4\t-1\t-1\t\t3\t8\t1\t0.03\t1\tr2",
            "11\ts2:A\tr2:10:p15:a0.33@1;np=1\tk5\t-1\t-1\t\t3\t9\t1\t0.03\t1\tr2",
            "12\ts2:A\tr2:10:p15:a0.33@1;np=1\tk6\t-1\t-1\t\t3\t12.5\t1\t0.03\t1\tr2",
        ]),
    )
    .unwrap();
    let a = read_cells(&dir.join("a.tsv"), &[], "s1:").unwrap();
    let b = read_cells(&dir.join("b.tsv"), &[], "s1b:").unwrap();
    let c = merge_cells(vec![a, b]);
    let ids: Vec<&str> = c.defs.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids[0], "s1:5");
    assert_eq!(
        ids[1], "s1b:5",
        "a profile id that equals its centre id (ids are per stage)"
    );
    // the profile cells point at the centre of the OTHER file; the varied axis is the one that differs
    assert_eq!(c.defs[1].parent, "s1:5");
    assert_eq!(c.defs[1].paxis, "E1");
    assert_eq!(c.defs[2].paxis, "K1");
    // `prof:99` names no cell: no axis, said in the notes
    assert_eq!(c.defs[3].paxis, "");
    assert!(
        c.notes.iter().any(|n| n.contains("1 profile cell")),
        "{:?}",
        c.notes
    );
    // stage 2: the dense rank of the value inside the region (8, 9, 12.5 -> 0, 1, 2) on the axis that varies
    let e1 = c.axes.iter().position(|x| x == "E1").unwrap();
    let k1 = c.axes.iter().position(|x| x == "K1").unwrap();
    let coords: Vec<i32> = c.defs[4..].iter().map(|d| d.ax[e1]).collect();
    assert_eq!(coords, vec![0, 1, 2]);
    assert!(c.defs[4..]
        .iter()
        .all(|d| d.ax[k1] == 1 && d.stage == "s2" && d.region == "A"));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn admission_c_reads_the_books_no_top3_when_there_is_no_coin3_row() {
    let cfg = cfg();
    let mk = |no_top3: f64| {
        let mut ph = phase_with(2.0, 20_000.0);
        for b in &mut ph.blocks {
            b.no_top3 = no_top3;
            b.coins = 9.0;
        }
        let mut m = BTreeMap::new();
        m.insert("0".to_string(), ph);
        m
    };
    let ok =
        super::retunesel::score_cell(&cfg, "x", "R2", &mk(10.0), &[], &[0, 1, 2], &Coin3::new())
            .unwrap();
    assert_eq!(ok.adm.c, Some(true));
    assert!(
        close(ok.coins, 9.0),
        "coins traded = the most coins of one block"
    );
    let bad =
        super::retunesel::score_cell(&cfg, "x", "R2", &mk(-10.0), &[], &[0, 1, 2], &Coin3::new())
            .unwrap();
    assert_eq!(bad.adm.c, Some(false));
}

#[test]
fn the_refusal_counters_are_read_by_name_and_a_book_without_them_says_so() {
    use super::retunebook::{scan_blocks, DROP_COLS};
    // the reader's names are the writer's, in the writer's order
    assert_eq!(
        DROP_COLS.as_slice(),
        crate::wickentry::drops::DROP_COLUMNS,
        "reducer and driver disagree on the counter columns"
    );
    let dir = tmp("drops");
    let book = dir.join("book.tsv");
    let rows = vec![
        brow("c1", "0", "2026-10", 31, 100.0, 310.0, "aa"),
        brow("c1", "0", "2026-11", 30, 100.0, 300.0, "cc"),
    ];
    write_book(&book, HEAD1, &rows);
    let v2 = scan_blocks(&book, "", &|_, _| true).unwrap();
    assert!(v2.values().flatten().all(|r| r.drops.is_none()));
    let tune = vec!["2026-10".to_string(), "2026-11".to_string()];
    let txt = drops_md(&v2[&("c1".to_string(), "0".to_string())], &tune, "0");
    assert!(txt.contains("not in this book (schema < 3"), "{txt}");
    // the same book with the v3 columns appended: Oct att 200 / gate 50 / filled 100, Nov att 100 / gate 10 / filled 80
    let set = |n: &str, v: f64, row: &mut Vec<f64>| {
        row[DROP_COLS.iter().position(|c| *c == n).unwrap()] = v;
    };
    let mut oct = vec![0.0; DROP_COLS.len()];
    let mut nov = vec![0.0; DROP_COLS.len()];
    for (n, a, b) in [
        ("d_calls", 40.0, 30.0),
        ("d_st5_rg", 4.0, 3.0),
        ("d_sel_s", 1000.0, 500.0),
        ("d_rg_s", 250.0, 100.0),
        ("d_sh_s", 150.0, 40.0),
        ("d_arm_s", 600.0, 360.0),
        ("d_rs_touch", 20.0, 10.0),
        ("d_rs_far", 700.0, 300.0),
        ("d_rs_none", 30.0, 10.0),
        ("d_sel_pr", 400.0, 200.0),
        ("d_rg_pr", 100.0, 40.0),
        ("d_sh_pr", 60.0, 20.0),
        ("d_arm_pr", 240.0, 140.0),
        ("d_att", 200.0, 100.0),
        ("d_rej_gate", 50.0, 10.0),
        ("d_rej_price", 50.0, 10.0),
        ("d_acc", 100.0, 80.0),
        ("d_dead_gate", 50.0, 10.0),
        ("d_spent", 100.0, 80.0),
    ] {
        set(n, a, &mut oct);
        set(n, b, &mut nov);
    }
    let text = fs::read_to_string(&book).unwrap();
    let mut out = String::new();
    for l in text.lines() {
        out.push_str(l);
        if l.starts_with('#') {
        } else if l.starts_with("cell\t") {
            out.push('\t');
            out.push_str(&DROP_COLS.join("\t"));
        } else {
            let v = if l.contains("2026-10") { &oct } else { &nov };
            for x in v {
                out.push_str(&format!("\t{x}"));
            }
        }
        out.push('\n');
    }
    fs::write(&book, out).unwrap();
    let v3 = scan_blocks(&book, "", &|_, _| true).unwrap();
    let rr = &v3[&("c1".to_string(), "0".to_string())];
    assert_eq!(rr.len(), 2);
    assert_eq!(rr[0].drops.as_ref().unwrap(), &oct);
    // the money columns are read as before
    assert!(close(rr[0].net, 310.0) && close(rr[1].net, 300.0));
    let txt = drops_md(rr, &tune, "0");
    // pooled: attempts 300; gate refusals 60 = 20.0 % of them; filled 180 = 60.0 %; the share mask 190 of (1500 - 350) = 16.5 %
    assert!(txt.contains("| fill attempts | 200 | 100 | 300 |"), "{txt}");
    assert!(txt.contains("60 (20.0 %)"), "{txt}");
    assert!(txt.contains("180 (60.0 %)"), "{txt}");
    assert!(txt.contains("190 (16.5 %)"), "{txt}");
    // the rung-seconds with a print are the sum of the eight outcomes: Oct 20 + 700 + 30 + 200 = 950
    assert!(
        txt.contains("| rung-seconds with a print (the lines below) | 950 |"),
        "{txt}"
    );
    // the print-holding funnel names its own base: 600 of the 1 500 selector seconds hold a print; F3 140 of 600 = 23.3 %, F4 80 of (600 - 140) = 17.4 %, armed 380 of 600 = 63.3 %
    assert!(txt.contains("600 (40.0 %)"), "{txt}");
    assert!(
        txt.contains("refused by the 1-s range gate (F3) — of selector seconds that hold a print")
            && txt.contains("140 (23.3 %)"),
        "{txt}"
    );
    assert!(
        txt.contains("80 (17.4 %)") && txt.contains("380 (63.3 %)"),
        "{txt}"
    );
    assert!(
        txt.contains("refused by the 1-s range gate (F3) — of all selector seconds"),
        "{txt}"
    );
    // a zero base is n/a, never a division
    assert!(txt.contains("0 (n/a)") || txt.contains("(0.0 %)"), "{txt}");
}
