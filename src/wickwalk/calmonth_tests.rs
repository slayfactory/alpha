//! Tests of the calendar-month table (`calmonth.rs`, В-347): the calendar cut, the deposit as a peak, the drawdown, перехай, Sharpe, the add-on depth.

use super::calmonth::{
    calendar_spans, civil_from_days, days_from_civil, run, span_row, Lot, Pos, Span, DAY_MS,
};
use std::fs;
use std::path::PathBuf;

fn pos(sym: &str, t_close: i64, usd: f64) -> Pos {
    Pos {
        sym: sym.to_string(),
        t_close,
        usd,
    }
}

fn lot(sym: &str, t_in: i64, t_out: i64) -> Lot {
    Lot {
        sym: sym.to_string(),
        t_in,
        t_out,
        size: 500.0,
    }
}

#[test]
fn civil_days_round_trip_and_known_dates() {
    assert_eq!(days_from_civil(1970, 1, 1), 0);
    assert_eq!(days_from_civil(2026, 11, 13), 20_770);
    for d in [-1, 0, 59, 20_434, 20_770, 20_805, 20_806] {
        let (y, m, dd) = civil_from_days(d);
        assert_eq!(days_from_civil(y, m, dd), d);
    }
}

#[test]
fn the_three_slices_are_re_cut_into_four_calendar_months() {
    // B 14.09 .. A 13.11 .. C 18.12.2026 (exclusive end 19.12)
    let lo = days_from_civil(2026, 9, 14);
    let hi = days_from_civil(2026, 12, 19);
    let sp = calendar_spans(lo, hi);
    let names: Vec<&str> = sp.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "September 14–30 2026",
            "October 2026",
            "November 2026",
            "December 1–18 2026"
        ]
    );
    assert_eq!(sp.iter().map(|s| s.hi - s.lo).sum::<i64>(), hi - lo);
    assert_eq!(sp.first().map(|s| s.key.as_str()), Some("2026-09"));
    assert!(calendar_spans(hi, lo).is_empty());
}

fn oct_span() -> Span {
    let lo = days_from_civil(2026, 10, 1);
    Span {
        key: "2026-10".into(),
        name: "first four days".into(),
        lo,
        hi: lo + 4,
    }
}

#[test]
fn a_month_row_counts_money_drawdown_streaks_and_depth() {
    let sp = oct_span();
    let t0 = sp.lo * DAY_MS;
    let h = 3_600_000;
    let pos = vec![
        pos("AAAUSDT", t0 + 12 * h, 10.0),
        pos("BBBUSDT", t0 + DAY_MS + 9 * h, -4.0),
        pos("AAAUSDT", t0 + DAY_MS + 15 * h, -3.0),
        pos("BBBUSDT", t0 + 3 * DAY_MS + 8 * h, 20.0),
        // outside the span: exits the day after it, not counted
        pos("CCCUSDT", t0 + 4 * DAY_MS + h, 99.0),
    ];
    let lots = vec![
        lot("AAAUSDT", t0 + 10 * h, t0 + 12 * h),
        lot("AAAUSDT", t0 + 11 * h, t0 + 12 * h),
        lot("BBBUSDT", t0 + 11 * h + h / 2, t0 + DAY_MS + 9 * h),
    ];
    let r = span_row(&sp, &pos, &lots, None);
    assert_eq!(r.positions, 4);
    assert_eq!(r.coins, 2);
    assert!((r.usd - 23.0).abs() < 1e-12);
    // 11:30 - 12:00 the three lots are open together
    assert!((r.deposit - 1500.0).abs() < 1e-9);
    assert!((r.pct - 100.0 * 23.0 / 1500.0).abs() < 1e-12);
    // equity 10, 6, 3, 23: the peak 10, the fall 7
    assert!((r.dd_usd - 7.0).abs() < 1e-12);
    assert!((r.dd_pct - 100.0 * 7.0 / 1500.0).abs() < 1e-12);
    assert!((r.wr - 50.0).abs() < 1e-12);
    assert_eq!(r.loss_run, 2);
    // daily 10, -7, 0, 20: highs on day 0 (1 day from the start) and on day 3 (3 days after it)
    assert_eq!(r.perehai, 3);
    assert!(!r.perehai_open);
    let mean: f64 = 23.0 / 4.0;
    let var = ((10.0 - mean) * (10.0 - mean)
        + (-7.0 - mean) * (-7.0 - mean)
        + (0.0 - mean) * (0.0 - mean)
        + (20.0 - mean) * (20.0 - mean))
        / 3.0;
    assert!((r.sharpe - mean / var.sqrt() * 365.0f64.sqrt()).abs() < 1e-9);
    assert_eq!(r.max_lots_sym, "AAAUSDT");
    assert!((r.max_lots - 2.0).abs() < 1e-12);
}

#[test]
fn an_exit_at_the_same_ms_as_an_entry_does_not_stack_and_a_losing_tail_is_open() {
    let sp = oct_span();
    let t0 = sp.lo * DAY_MS;
    let lots = vec![
        lot("XUSDT", t0 + 10, t0 + 20),
        lot("YUSDT", t0 + 20, t0 + 30),
    ];
    // one winner on day 0, then only losers: the high stays on day 0, the stretch to the month's end is open
    let pos = vec![
        pos("XUSDT", t0 + 20, 5.0),
        pos("YUSDT", t0 + DAY_MS + 5, -1.0),
        pos("XUSDT", t0 + 2 * DAY_MS + 5, -1.0),
    ];
    let r = span_row(&sp, &pos, &lots, None);
    assert!((r.deposit - 500.0).abs() < 1e-9);
    assert_eq!(r.loss_run, 2);
    assert_eq!(r.perehai, 3);
    assert!(r.perehai_open);
    // a flat series has no Sharpe
    let flat = span_row(&sp, &[], &lots, None);
    assert!(flat.sharpe.is_nan());
    assert_eq!(flat.positions, 0);
}

#[test]
fn exits_of_one_second_are_applied_together_before_the_fall_is_measured() {
    let sp = oct_span();
    let t0 = sp.lo * DAY_MS;
    // +10 and -10 in the same second: the realised equity never leaves 0 between them, so no drawdown
    let pos = vec![
        pos("AUSDT", t0 + 5_000, -10.0),
        pos("BUSDT", t0 + 5_400, 10.0),
    ];
    let r = span_row(&sp, &pos, &[], None);
    assert!(r.dd_usd.abs() < 1e-12);
}

fn group_dir(name: &str, ms0: i64, ms1: i64, eps: &[(&str, i64, f64)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!("calmonth-test-{}-{name}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    fs::write(
        d.join("equity.json"),
        format!("{{\"ms0\":{ms0}.0,\"ms1\":{ms1}.0,\"pos_usd\":500.0}}"),
    )
    .unwrap();
    let mut e = String::from("ep\tsym\tsd\tt_open\tt_close\tn_fills\tmax_size\tavg_in\tavg_out\tusd\thow\tn_forced\tn_stop\n");
    let mut f = String::from("sym\tD\tsrc\tie\tt_in\tt_out\tsd\trung\trungm\tlevel\tcentre\tp_in\tp_out\thow\tnet_bps\tusd\tmult\tmfe\tmae\tep\n");
    for (i, (sym, t_close, usd)) in eps.iter().enumerate() {
        e.push_str(&format!(
            "{i}\t{sym}\t1\t{}\t{t_close}\t1\t500\t1\t1\t{usd}\t0\t0\t0\n",
            t_close - 1000
        ));
        f.push_str(&format!(
            "{sym}\t0\t1\t{i}\t{}\t{t_close}\t1\t0\t1\t1\t1\t1\t1\t0\t0\t{usd}\t1\t0\t0\t{i}\n",
            t_close - 1000
        ));
    }
    fs::write(d.join("episodes-ctrl-live-onepos.tsv"), e).unwrap();
    fs::write(d.join("fills-ctrl-live-onepos.tsv"), f).unwrap();
    d
}

#[test]
fn the_run_joins_the_groups_and_keeps_the_position_that_exits_before_the_slice() {
    // B = 14.09 .. 13.10 with one position that exits on 13.09 (a window that opened before the slice); A starts the day after B ends
    let (sep13, sep14, oct14, nov14) = (
        days_from_civil(2026, 9, 13),
        days_from_civil(2026, 9, 14),
        days_from_civil(2026, 10, 14),
        days_from_civil(2026, 11, 14),
    );
    let b = group_dir(
        "b",
        sep14 * DAY_MS,
        oct14 * DAY_MS,
        &[
            ("AUSDT", sep13 * DAY_MS + 5_000, -55.0),
            ("AUSDT", sep14 * DAY_MS + 5_000, 10.0),
        ],
    );
    let a = group_dir(
        "a",
        oct14 * DAY_MS,
        nov14 * DAY_MS,
        &[("BUSDT", oct14 * DAY_MS + 9_000, 7.0)],
    );
    let out = std::env::temp_dir().join(format!("calmonth-test-{}-out", std::process::id()));
    run(
        &[("B".into(), b), ("A".into(), a)],
        "ctrl-live-onepos",
        &out,
        None,
    )
    .unwrap();
    let tsv = fs::read_to_string(out.join("calmonth.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = tsv
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    // September 13-30, October, November 1-13 (A ends on 13.11) and the `all days` row
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows.first().and_then(|r| r.get(1)).copied(),
        Some("September 13–30 2026")
    );
    assert_eq!(rows.first().and_then(|r| r.get(12)).copied(), Some("2"));
    let all_usd: f64 = rows
        .last()
        .and_then(|r| r.get(6))
        .and_then(|x| x.parse().ok())
        .unwrap();
    assert!((all_usd - (-55.0 + 10.0 + 7.0)).abs() < 1e-9);
}

#[test]
fn position_stats_coin_concentration_and_the_fixed_deposit() {
    let sp = oct_span();
    let t0 = sp.lo * DAY_MS;
    let h = 3_600_000;
    let pos = vec![
        pos("AAAUSDT", t0 + 12 * h, 10.0),
        pos("BBBUSDT", t0 + DAY_MS + 9 * h, -4.0),
        pos("AAAUSDT", t0 + DAY_MS + 15 * h, -3.0),
        pos("BBBUSDT", t0 + 3 * DAY_MS + 8 * h, 20.0),
    ];
    let lots = vec![
        lot("AAAUSDT", t0 + 10 * h, t0 + 12 * h),
        lot("BBBUSDT", t0 + 11 * h, t0 + 12 * h),
    ];
    // the month's own peak is 1000 $, the fixed deposit 4000 $: the % columns use the fixed one
    let r = span_row(&sp, &pos, &lots, Some(4000.0));
    assert!((r.peak - 1000.0).abs() < 1e-9);
    assert!((r.deposit - 4000.0).abs() < 1e-9);
    assert!((r.pct - 100.0 * 23.0 / 4000.0).abs() < 1e-12);
    assert!((r.dd_pct - 100.0 * 7.0 / 4000.0).abs() < 1e-12);
    assert!((r.best - 20.0).abs() < 1e-12 && (r.worst + 4.0).abs() < 1e-12);
    assert_eq!((r.n_win, r.n_loss), (2, 2));
    assert!((r.usd_win - 30.0).abs() < 1e-12 && (r.usd_loss + 7.0).abs() < 1e-12);
    assert!((r.avg_win - 15.0).abs() < 1e-12 && (r.avg_loss + 3.5).abs() < 1e-12);
    assert!((r.rr - 15.0 / 3.5).abs() < 1e-12);
    // coin nets: BBB 16, AAA 7 -> without the best coin 7, without the top 3 (only two coins) 0
    assert_eq!(r.best_coin, "BBBUSDT");
    assert!((r.no_best - 7.0).abs() < 1e-12 && (r.no_top3 - 0.0).abs() < 1e-12);
    assert!((r.no_best_pct - 100.0 * 7.0 / 4000.0).abs() < 1e-12);
    // no losing position: R:R is none
    let w = span_row(&sp, &pos[..1], &lots, None);
    assert!(w.rr.is_nan() && w.n_loss == 0);
}
