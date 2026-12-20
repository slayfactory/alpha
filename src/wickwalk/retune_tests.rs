//! Tests of the retune reducer (`retunebook`, `retunesens`, `retunesel`, `retunereport`) on a synthetic book.

use super::calmonth::{calendar_spans, days_from_civil, span_row, Lot, Pos, Row, Span, DAY_MS};
use super::retunebook::{
    book_from_positions, compose_span, parse_date, perehai_carried, perehai_of, recovery_of,
    scan_stats, BlockStat, Caps, Ctx, PhaseStat, StatMap,
};
use super::retunereport::{run, Args};
use super::retunesel::{
    lomo, percentile, pipeline, read_cells, score_all, CellDef, Cells, Cfg, Coin3, Ring,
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
        fill_usd: true,
        wl: true,
        dd: true,
        runs: true,
        how: true,
        ovl: true,
        expo: true,
        p99: true,
        lots: true,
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

#[test]
fn compose_from_day_rows_equals_calmonth() {
    let (pos, lots) = (positions(), lots());
    let book = book_from_positions(&pos, &lots);
    let ctx = Ctx {
        caps: full_caps(),
        deposit: 10_000.0,
        lot_usd: 500.0,
    };
    let lo = day0();
    let spans = calendar_spans(lo, lo + 8);
    assert_eq!(
        spans.len(),
        2,
        "a month end splits the 8 days into two calendar months"
    );
    let mut all = spans.clone();
    all.push(Span {
        key: "all".into(),
        name: "all".into(),
        lo,
        hi: lo + 8,
    });
    for sp in &all {
        let want = span_row(sp, &pos, &lots, Some(10_000.0));
        let (got, ex) = compose_span(sp, &book, ctx);
        assert_rows_equal(&want, &got);
        assert!(ex.recovery_known);
    }
}

#[test]
fn compose_without_a_group_gives_none_not_zero() {
    let (pos, lots) = (positions(), lots());
    let book = book_from_positions(&pos, &lots);
    let mut caps = full_caps();
    caps.dd = false;
    caps.lots = false;
    let ctx = Ctx {
        caps,
        deposit: 10_000.0,
        lot_usd: 500.0,
    };
    let sp = &calendar_spans(day0(), day0() + 8)[0];
    let (r, ex) = compose_span(sp, &book, ctx);
    assert!(r.dd_usd.is_nan() && r.dd_pct.is_nan() && r.max_lots.is_nan());
    assert!(ex.depth_pct_d.is_nan());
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
    b.ties = 0.0;
    b.ovl_fills = 0.0;
    b.open_usd_s = mean_open * 86_400.0 * f64::from(i32::try_from(days).unwrap_or(0));
    b.peak = 5_000.0;
    b.p99 = 2_000.0;
    b.rows = 1;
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
        last_day: 0,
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
        last_day: 0,
    };
    let mut ph = BTreeMap::new();
    ph.insert("0".to_string(), mk([1.0, 2.0, 3.0]));
    ph.insert("500".to_string(), mk([2.0, 2.0, 4.0]));
    let s =
        super::retunesel::score_cell(&cfg(), "x", "R3", &ph, &[0, 1, 2], &Coin3::new()).unwrap();
    assert!(close(s.s, 1.0), "{}", s.s);
    assert!(close(s.s_mean, 2.0), "{}", s.s_mean);
    assert_eq!(s.min_block, 0);
    assert_eq!(s.n_phases, 2);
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
        super::retunesel::score_cell(&c, "x", "R2", &ph, &[0, 1, 2], &Coin3::new()).unwrap()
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
    let s =
        super::retunesel::score_cell(&strict, "x", "R2", &ph, &[0, 1, 2], &Coin3::new()).unwrap();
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
    let cells = Cells { axes, defs };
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

fn write_book(path: &std::path::Path, rows: &[(String, String, i64, f64, f64)]) {
    let mut t = String::from("cell\tphase\tday\tpos\tfills\tnet\twin_n\twin_usd\tloss_n\tloss_usd\tbest\tworst\thi\tlo\tdd_in\tlr_head\tlr_tail\tlr_max\thow3_fills\thow3_net\thow21_fills\thow21_net\tties\tovl_fills\topen_usd_s\tpeak_usd\tp99_usd\tmax_lots\tmax_sym\tfill_usd\n");
    for (c, p, day, pos, net) in rows {
        let (w, l) = if *net >= 0.0 {
            (*pos, 0.0)
        } else {
            (0.0, *pos)
        };
        let cols: Vec<String> = vec![
            c.clone(),
            p.clone(),
            day.to_string(),
            pos.to_string(),
            (pos * 2.0).to_string(),
            net.to_string(),
            w.to_string(),
            net.max(0.0).to_string(),
            l.to_string(),
            net.min(0.0).to_string(),
            (net / pos).to_string(),
            (net / pos).to_string(),
            net.max(0.0).to_string(),
            net.min(0.0).to_string(),
            (-net).max(0.0).to_string(),
            l.to_string(),
            l.to_string(),
            l.to_string(),
            "0".into(),
            "0".into(),
            "0".into(),
            "0".into(),
            "0".into(),
            "0".into(),
            (20.0 * 86_400.0).to_string(),
            "500".into(),
            "200".into(),
            "1".into(),
            "AAA".into(),
            (pos * 500.0).to_string(),
        ];
        t.push_str(&cols.join("\t"));
        t.push('\n');
    }
    fs::write(path, t).unwrap();
}

#[test]
fn the_book_is_read_once_and_a_day_twice_is_refused() {
    let dir = std::env::temp_dir().join(format!("retune-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let d0 = days_from_civil(2026, 10, 1);
    let rows: Vec<(String, String, i64, f64, f64)> = (0..3)
        .map(|k| ("c1".to_string(), "0".to_string(), d0 + k, 10.0, 5.0))
        .collect();
    let book = dir.join("book.tsv");
    write_book(&book, &rows);
    let spans = calendar_spans(d0, d0 + 31);
    let (st, caps, n, outside) = scan_stats(&book, &spans).unwrap();
    assert_eq!(n, 3);
    assert_eq!(outside, 0);
    assert!(caps.wl && caps.dd && caps.expo && caps.how);
    let b = &st["c1"]["0"].blocks[0];
    assert!(close(b.net, 15.0) && close(b.pos, 30.0));
    // the same day twice
    let mut dup = rows.clone();
    dup.push(("c1".to_string(), "0".to_string(), d0 + 2, 10.0, 5.0));
    write_book(&book, &dup);
    assert!(scan_stats(&book, &spans).is_err());
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_report_runs_end_to_end_and_names_every_axis() {
    let dir = std::env::temp_dir().join(format!("retune-e2e-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let d0 = days_from_civil(2026, 10, 1);
    let cells =
        "cell\tstage\tbase\tentry\tregion\tparent\tpaxis\tctrl\tfillset\tax_E1\tax_K1\tax_X\n\
        ctl-r3\tctrl\tR3\t\t\t\t\tlive-r3\tf0\t-\t1\t1\n\
        s1-a\ts1\tR2\tE1\t\t\t\t\tf1\t0\t0\t0\n\
        s1-b\ts1\tR2\tE1\t\t\t\t\tf2\t1\t1\t1\n\
        s1-c\ts1\tR3\tE2\t\t\t\t\tf3\t2\t0\t1\n\
        s1-d\ts1\tR3\tE2\t\t\t\t\tf4\t2\t1\t0\n";
    fs::write(dir.join("cells.tsv"), cells).unwrap();
    let mut rows = Vec::new();
    for (c, net) in [
        ("ctl-r3", 30.0),
        ("s1-a", 40.0),
        ("s1-b", 10.0),
        ("s1-c", 25.0),
        ("s1-d", 5.0),
    ] {
        for p in ["0", "500"] {
            for k in 0..5 {
                rows.push((c.to_string(), p.to_string(), d0 + k, 20.0, net));
            }
        }
    }
    write_book(&dir.join("book.tsv"), &rows);
    let out = dir.join("out");
    let args = Args {
        cells: dir.join("cells.tsv"),
        book: dir.join("book.tsv"),
        coin3: None,
        t2: None,
        tune: "2026-10-01..2026-10-05".into(),
        check: None,
        d0: 10_000.0,
        guard_r2: 1.0,
        guard_r3: 1.0,
        trials: 67_941,
        top: 2,
        lot_usd: 500.0,
        unknown_passes: true,
        seed_min_admitted: 1,
        cand_min_l1: 0,
        filter_axes: vec!["K1".into()],
        r3_inert: vec!["E1".into()],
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
        "distinct fill sets: 5",
    ] {
        assert!(md.contains(needle), "report lacks {needle:?}");
    }
    let scored = fs::read_to_string(out.join("cells-scored.tsv")).unwrap();
    assert_eq!(scored.lines().count(), 6, "header + 5 cells");
    let fin = fs::read_to_string(out.join("calmonth-finalists.tsv")).unwrap();
    assert!(fin.lines().count() > 3);
    let sens = fs::read_to_string(out.join("sensitivity.tsv")).unwrap();
    assert!(sens.lines().count() > 1, "{sens}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn cells_file_canonicalises_r3_and_adds_the_base_axis() {
    let dir = std::env::temp_dir().join(format!("retune-cells-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("c.tsv"),
        "cell\tstage\tbase\tax_E1\tax_K1\nx\ts1\tR3\t4\t2\ny\ts1\tR2\t4\t2\n",
    )
    .unwrap();
    let c = read_cells(&dir.join("c.tsv"), &["E1".to_string()]).unwrap();
    assert_eq!(c.axes, vec!["E1", "K1", "B0"]);
    assert_eq!(c.defs[0].ax, vec![-1, 2, 1], "R3: E1 inert, B0 = 1");
    assert_eq!(c.defs[1].ax, vec![4, 2, 0]);
    fs::remove_dir_all(&dir).ok();
}
