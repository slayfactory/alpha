//! Tests of `offstop_tables` (TK-1125, PS-1448 amendment 1: the acceptance checks of `--drop-day`, the tie rule, the taker slip against the zero-cost twin).

use super::combos_tables::{cmd_combos_tables, CombosTablesArgs};
use super::margin::MarginOut;
use super::offstop_tables::{
    cmd_offstop_tables, day_index, eq_ret, is_taker, pair_plan, quantile, side, slip_bps,
    without_day, Def, OffstopTablesArgs, RefKind, Side, S_STAR,
};
use super::risk::{self, compose, DayRow};
use crate::wickentry::marks::{MarkRun, PortSeries};
use std::path::Path;

fn d(e: f64, up: f64, dn: f64, dd_in: f64) -> DayRow {
    DayRow { e, up, dn, dd_in }
}

/// A path whose drawdown is one crash day (index 1).
fn crash_path() -> Vec<DayRow> {
    vec![
        d(100.0, 100.0, 0.0, 0.0),
        d(-500.0, 0.0, -600.0, 600.0),
        d(200.0, 200.0, 0.0, 0.0),
    ]
}

#[test]
fn a_drop_day_outside_the_path_leaves_it_whole_bit_for_bit() {
    let mut days = crash_path();
    for i in 0..40u32 {
        let x = f64::from(i);
        days.push(d(13.0 * x.sin(), 20.0 + x, -15.0 - x * 0.5, 7.5 + x * 0.25));
    }
    let (r, dd) = compose(&days, 10_000.0);
    for idx in [-1i64, -400, 43, 44, 1000] {
        let (rx, ddx) = without_day(&days, 10_000.0, idx);
        assert_eq!(rx.to_bits(), r.to_bits(), "return, idx {idx}");
        assert_eq!(ddx.to_bits(), dd.to_bits(), "drawdown, idx {idx}");
    }
}

#[test]
fn dropping_the_crash_day_removes_its_drawdown_and_chains_the_rest() {
    let days = crash_path();
    assert_eq!(compose(&days, 1000.0), (-200.0, 600.0));
    let idx = day_index("2026-10-01", "2026-10-02").unwrap();
    assert_eq!(idx, 1);
    assert_eq!(without_day(&days, 1000.0, idx), (300.0, 0.0));
    // dropping the first day: the crash stays, measured from the start
    assert_eq!(without_day(&days, 1000.0, 0), (-300.0, 600.0));
}

#[test]
fn the_day_index_counts_utc_days_from_the_first_block() {
    assert_eq!(day_index("2026-10-01", "2026-10-23").unwrap(), 22);
    assert_eq!(day_index("2026-10-01", "2026-12-18").unwrap(), 78);
    assert_eq!(day_index("2026-10-01", "2026-09-30").unwrap(), -1);
    assert!(day_index("2026-10-01", "2026-13-01").is_err());
}

#[test]
fn a_tie_counts_for_neither_side() {
    assert_eq!(side(1.0, 1.0 + 1e-12), Side::Tie);
    assert_eq!(side(2.0, 1.0), Side::Cell);
    assert_eq!(side(1.0, 2.0), Side::Ref);
    assert_eq!(side(f64::NAN, 1.0), Side::Na);
    // two months without a drawdown and without a gain are equal
    assert_eq!(side(f64::NEG_INFINITY, f64::NEG_INFINITY), Side::Tie);
}

#[test]
fn the_return_at_equal_drawdown_scales_the_lot_linearly() {
    // the cell: 10 % at a 5 $ drawdown; at the reference's 10 $ drawdown it is 20 %, against the reference's 8 %
    assert!((eq_ret(10.0, 5.0, 8.0, 10.0) - 12.0).abs() < 1e-12);
    assert!(eq_ret(10.0, 0.0, 8.0, 10.0).is_nan());
}

#[test]
fn the_slip_is_a_cost_against_the_position_on_either_side() {
    assert!((slip_bps(1, 100.0, 99.9) - 10.0).abs() < 1e-9);
    assert!((slip_bps(-1, 100.0, 100.1) - 10.0).abs() < 1e-9);
    assert!(slip_bps(1, 100.0, 100.1) < 0.0);
    assert!(is_taker(4) && is_taker(30) && is_taker(1) && is_taker(3));
    assert!(!is_taker(0) && !is_taker(21) && !is_taker(33));
    let v: Vec<f64> = (1..=100).map(f64::from).collect();
    assert!((quantile(&v, 0.95) - 95.0).abs() < 1e-12);
    assert!((quantile(&v, 0.5) - 50.0).abs() < 1e-12);
    assert!(quantile(&[], 0.5).is_nan());
}

fn write(p: &Path, s: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, s).unwrap();
}

/// Read a TSV into (header, rows).
fn tsv(p: &Path) -> (Vec<String>, Vec<Vec<String>>) {
    let t = std::fs::read_to_string(p).unwrap();
    let mut l = t.lines();
    let h: Vec<String> = l.next().unwrap().split('\t').map(str::to_string).collect();
    (
        h,
        l.map(|x| x.split('\t').map(str::to_string).collect())
            .collect(),
    )
}

fn get<'a>(h: &[String], r: &'a [String], c: &str) -> &'a str {
    &r[h.iter().position(|x| x == c).unwrap()]
}

/// Three rows a phase: OFF (c0), OFF + stop (c0) and the same stop at c1 (its zero-cost twin is row 1); one lot each, the c1 stop exit 0.1 % lower.
fn fixture(root: &Path) {
    for ph in [0, 250, 500, 750] {
        let dir = root.join(format!("H-T-p{ph}"));
        write(
            &dir.join("cellmap.tsv"),
            "id\trole\tcombo\tsetting\tstop\tcost\n0\toff\t-\t-\t-\tc0\n1\tstop\t-\t-\tihs=0.1;sg=10\tc0\n2\tstop\t-\t-\tihs=0.1;sg=10\tc1\n",
        );
        write(
            &dir.join("out/risk.tsv"),
            "cell\tphase\tret_pct\tdd_usd\tcalmar\thi_days\tgap_max_h\tmonth_pct\tcalmar_month\n\
             0\t0\t-2\t600\t-0.3333\t1\t48\t-2|0|0\t-0.33|nan|nan\n\
             1\t0\t3\t100\t3\t2\t24\t3|0|0\t3|nan|nan\n\
             2\t0\t2\t100\t2\t2\t24\t2|0|0\t2|nan|nan\n",
        );
        let mut days = String::from("cell\tphase\tday\te\tup\tdn\tdd_in\n");
        for (c, rows) in [
            (0, crash_path()),
            (
                1,
                vec![
                    d(100.0, 100.0, 0.0, 0.0),
                    d(-100.0, 0.0, -100.0, 100.0),
                    d(300.0, 300.0, 0.0, 0.0),
                ],
            ),
            (
                2,
                vec![
                    d(100.0, 100.0, 0.0, 0.0),
                    d(-100.0, 0.0, -100.0, 100.0),
                    d(200.0, 200.0, 0.0, 0.0),
                ],
            ),
        ] {
            for (i, x) in rows.iter().enumerate() {
                days.push_str(&format!(
                    "{c}\t{ph}\t{i}\t{}\t{}\t{}\t{}\n",
                    x.e, x.up, x.dn, x.dd_in
                ));
            }
        }
        write(&dir.join("out/risk-days.tsv"), &days);
        write(
            &dir.join("out/fills.tsv"),
            "cell\tphase\tcoin\tsd\trung\tt_in_ms\tp_out\thow\n0\t0\tAUSDT\t1\t1\t1000\t101\t0\n1\t0\tAUSDT\t1\t1\t1000\t100\t4\n2\t0\tAUSDT\t1\t1\t1000\t99.9\t4\n",
        );
    }
}

#[test]
fn the_tables_drop_the_day_pair_the_twin_and_read_one_cost_row() {
    let root = std::env::temp_dir().join(format!("offstop-tables-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    fixture(&root);
    let run = |day: &str, out: &str| {
        cmd_offstop_tables(&OffstopTablesArgs {
            dir: root.clone(),
            hosts: vec!["H-T".to_string()],
            out: root.join(out),
            d0: 1000.0,
            drop_day: day.to_string(),
            first_day: "2026-10-01".to_string(),
        })
        .unwrap();
    };
    // the crash day (index 1) dropped
    run("2026-10-02", "t1");
    let (h, rows) = tsv(&root.join("t1/offstop-cells-H-T.tsv"));
    assert_eq!(rows.len(), 3);
    let off = &rows[0];
    assert_eq!(get(&h, off, "calmar_days"), "-0.3333");
    assert_eq!(get(&h, off, "x_ret_pct"), "30.0000");
    assert_eq!(get(&h, off, "x_dd_usd"), "0.0000");
    assert_eq!(get(&h, off, "x_calmar"), "nan");
    let c1 = &rows[2];
    assert_eq!(get(&h, c1, "slip_twin"), "1");
    assert_eq!(get(&h, c1, "slip_n"), "4");
    assert_eq!(get(&h, c1, "slip_med_bps"), "10.0000");
    assert_eq!(get(&h, c1, "taker_pct"), "100.0000");
    assert_eq!(get(&h, &rows[0], "taker_n"), "0.0000");
    let (ph, prow) = tsv(&root.join("t1/offstop-pairs-H-T.tsv"));
    // one reference (OFF at c0), one cell of its cost row; c1 has no reference of its own
    assert_eq!(prow.len(), 1);
    let p = &prow[0];
    assert_eq!(get(&ph, p, "cell"), "1");
    assert_eq!(get(&ph, p, "ref_kind"), "off");
    // E: 3 % at a 100 $ drawdown scaled to OFF's 600 $ = 18 %, minus OFF's -2 % = 20 %
    assert_eq!(get(&ph, p, "e_pt_pct"), "20.0000");
    assert_eq!(get(&ph, p, "e_side"), "cell");
    assert_eq!(get(&ph, p, "months_cell"), "1");
    assert_eq!(get(&ph, p, "months_tie"), "2");
    assert_eq!(get(&ph, p, "hi_side"), "cell");
    assert_eq!(get(&ph, p, "gap_side"), "cell");
    assert_eq!(get(&ph, p, "new_highs_vs_e"), "agree");
    // a day outside the path: every x column equals the full path
    run("2026-11-30", "t2");
    let (h, rows) = tsv(&root.join("t2/offstop-cells-H-T.tsv"));
    for r in &rows {
        assert_eq!(get(&h, r, "x_calmar"), get(&h, r, "calmar_days"));
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The rows of one pass as `offstop_cells.py` writes them (amendment 1): per cost row OFF, 24 OFF + stop tails, C2 / C4 at the best and the default setting
/// without a stop, C2 / C4 best + the stop at G 5 s, X 0.1 / 0.3 %.
fn layout() -> Vec<Def> {
    let mut v = Vec::new();
    let mut push = |role: &str, combo: &str, setting: &str, stop: &str, cost: &str| {
        v.push(Def {
            id: u32::try_from(v.len()).unwrap(),
            role: role.to_string(),
            combo: combo.to_string(),
            setting: setting.to_string(),
            stop: stop.to_string(),
            cost: cost.to_string(),
        });
    };
    for cost in ["c0", "c1", "c2", "c3"] {
        push("off", "-", "-", "-", cost);
        for g in [5, 10, 30, 60] {
            for x in ["0.05", "0.1", "0.3", "0.5", "0.7", "1"] {
                push("stop", "-", "-", &format!("ihs={x};sg={g}"), cost);
            }
        }
        for setting in ["best", "default"] {
            for c in ["C2", "C4"] {
                push("combo0", c, setting, "-", cost);
            }
        }
        for c in ["C2", "C4"] {
            for st in ["ihs=0.1;sg=5", "ihs=0.3;sg=5"] {
                push("combo", c, "best", st, cost);
            }
        }
    }
    v
}

#[test]
fn the_pair_plan_holds_exactly_the_counted_comparisons() {
    let defs = layout();
    assert_eq!(defs.len(), 132);
    let plan = pair_plan(&defs);
    let n = |k: RefKind| plan.iter().filter(|p| p.2 == k).count();
    // per host: 32 rows x 4 costs against OFF, 24 tails x 4 C x 4 costs, 4 MACD + stop rows x 4 costs against each of twin, OFF + stop, S*
    assert_eq!(
        (
            n(RefKind::Off),
            n(RefKind::Macd),
            n(RefKind::Twin),
            n(RefKind::OffStop),
            n(RefKind::SStar)
        ),
        (128, 384, 16, 16, 16)
    );
    assert_eq!(plan.len(), 560, "1 120 over the two hosts");
    // every pair stays inside its cost row and never pairs a row with itself
    assert!(plan
        .iter()
        .all(|&(c, r, _)| c != r && defs[c].cost == defs[r].cost));
    // C4 best + X 0.3 % at c1: OFF, its no-stop twin, OFF + the same stop, S*
    let ci = defs
        .iter()
        .position(|d| {
            d.cost == "c1" && d.role == "combo" && d.combo == "C4" && d.stop == "ihs=0.3;sg=5"
        })
        .unwrap();
    let refs: Vec<(&str, &str, &str, &str, RefKind)> = plan
        .iter()
        .filter(|p| p.0 == ci)
        .map(|&(_, r, k)| {
            let d = &defs[r];
            (
                d.role.as_str(),
                d.combo.as_str(),
                d.setting.as_str(),
                d.stop.as_str(),
                k,
            )
        })
        .collect();
    assert_eq!(
        refs,
        vec![
            ("off", "-", "-", "-", RefKind::Off),
            ("combo0", "C4", "best", "-", RefKind::Twin),
            ("stop", "-", "-", "ihs=0.3;sg=5", RefKind::OffStop),
            ("stop", "-", "-", S_STAR, RefKind::SStar),
        ]
    );
    // a MACD row without a stop is read against OFF only; OFF against nothing
    assert_eq!(
        plan.iter().filter(|p| defs[p.0].role == "combo0").count(),
        16
    );
    assert_eq!(plan.iter().filter(|p| defs[p.0].role == "off").count(), 0);
    // S* itself is an OFF + stop row: against OFF and the 4 MACD rows (the primary)
    let s = defs
        .iter()
        .position(|d| d.cost == "c1" && d.stop == S_STAR)
        .unwrap();
    assert_eq!(plan.iter().filter(|p| p.0 == s).count(), 5);
}

fn mark_lot(coin: u16, s_in: i64, u: f64, len: usize, net: f64) -> MarkRun {
    MarkRun {
        coin,
        pos: 1,
        blk: 0,
        sd: 1.0,
        s_in,
        s_out: s_in + i64::try_from(len).unwrap(),
        u: vec![u; len],
        w: vec![u - 2.0; len],
        net_usd: net,
    }
}

/// One pass of a table view with the real writers of `risk.rs`: the cellmap text and per cell (id, the lots' net, the worst mark below the close).
fn view_pass(dir: &Path, cellmap: &str, books: &[(u32, f64, f64)]) {
    std::fs::create_dir_all(dir.join("out")).unwrap();
    std::fs::write(dir.join("cellmap.tsv"), cellmap).unwrap();
    let day = 86_400usize;
    let mut rtext = format!("{}\n", risk::HEAD);
    let mut dtext = format!("{}\n", risk::DAYS_HEAD);
    let mut ftext = String::from(
        "cell\tjob\tcoin\tpos\tsd\trung\tt_in_ms\tp_in\tp_out\thow\tnet_usd\tt_out_ms\n",
    );
    for &(id, net, dip) in books {
        let mk: Vec<MarkRun> = (0..4u16)
            .map(|c| {
                let mut r = mark_lot(c, 1_000 + i64::from(c) * 90_000, net / 2.0, 600, net);
                r.w = vec![net / 2.0 - dip * f64::from(c + 1); 600];
                r
            })
            .collect();
        let mut ps = PortSeries::new(4 * day);
        for r in &mk {
            ps.add(r);
        }
        let o = risk::label(
            &ps,
            0,
            &[(0, 2 * day), (2 * day, 4 * day)],
            10_000.0,
            &MarginOut::default(),
            &mk,
        );
        rtext.push_str(&risk::row(id, 0, mk.len(), &o));
        dtext.push_str(&risk::days_rows(id, 0, &o));
        for (i, r) in mk.iter().enumerate() {
            ftext.push_str(&format!(
                "{id}\t2026-10\tBTCUSDT\t{i}\t1\t{i}\t{}\t100\t99\t30\t{net}\t{}\n",
                r.s_in * 1000,
                r.s_out * 1000
            ));
        }
    }
    std::fs::write(dir.join("out/risk.tsv"), rtext).unwrap();
    std::fs::write(dir.join("out/risk-days.tsv"), dtext).unwrap();
    std::fs::write(dir.join("out/fills.tsv"), ftext).unwrap();
}

/// The bands of the MACD + stop rows (amendment 3, N1): in `<cost>-off` against OFF (`off_*`), its no-stop twin (`twin_*`) and OFF + the same stop (`stop_*`);
/// in `<cost>-sstar` against S* (`off_*`), with no other reference.
#[test]
fn each_macd_stop_row_gets_a_band_against_its_twin_off_stop_and_s_star() {
    let root = std::env::temp_dir().join(format!("offstop-views-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let head = "id\trole\tcombo\tsetting\tstop\n";
    let off_view = format!(
        "{head}0\toff\t-\t-\t-\n1\tstop\t-\t-\tihs=0.1;sg=5\n2\tstop\t-\t-\t{S_STAR}\n3\tcombo0\tC2\tbest\t-\n4\tcombo\tC2\tbest\tihs=0.1;sg=5\n"
    );
    let sstar_view = format!("{head}2\toff\t-\t-\t{S_STAR}\n4\tcombo\tC2\tbest\tihs=0.1;sg=5\n");
    let books = [
        (0, -60.0, 30.0),
        (1, 20.0, 6.0),
        (2, 25.0, 5.0),
        (3, 15.0, 8.0),
        (4, 18.0, 4.0),
    ];
    for (v, map) in [("c1-off", &off_view), ("c1-sstar", &sstar_view)] {
        for host in ["H-J", "H-H"] {
            for ph in [0, 250, 500, 750] {
                view_pass(&root.join(v).join(format!("{host}-p{ph}")), map, &books);
            }
        }
        cmd_combos_tables(&CombosTablesArgs {
            dirs: vec![root.join(v)],
            hosts: vec!["H-J".to_string(), "H-H".to_string()],
            out: root.join("tables").join(v),
            d0: 10_000.0,
            draws: 200,
            block: 2,
            seed: 7,
        })
        .unwrap();
    }
    let (h, rows) = tsv(&root.join("tables/c1-off/combos-cells-H-J.tsv"));
    let combo = rows.iter().find(|r| get(&h, r, "id") == "4").unwrap();
    assert_eq!(
        (
            get(&h, combo, "off_ref"),
            get(&h, combo, "stop_ref"),
            get(&h, combo, "twin_ref")
        ),
        ("0", "1", "3")
    );
    for k in ["off", "stop", "twin"] {
        let (lo, hi) = (
            get(&h, combo, &format!("{k}_eq_lo")),
            get(&h, combo, &format!("{k}_eq_hi")),
        );
        let (lo, hi) = (lo.parse::<f64>().unwrap(), hi.parse::<f64>().unwrap());
        assert!(
            lo.is_finite() && hi.is_finite() && lo <= hi,
            "{k}: {lo} {hi}"
        );
    }
    let (h, rows) = tsv(&root.join("tables/c1-sstar/combos-cells-H-J.tsv"));
    assert_eq!(rows.len(), 2);
    let combo = rows.iter().find(|r| get(&h, r, "id") == "4").unwrap();
    assert_eq!(
        (
            get(&h, combo, "off_ref"),
            get(&h, combo, "stop_ref"),
            get(&h, combo, "twin_ref")
        ),
        ("2", "-", "-")
    );
    let (lo, hi) = (
        get(&h, combo, "off_eq_lo").parse::<f64>().unwrap(),
        get(&h, combo, "off_eq_hi").parse::<f64>().unwrap(),
    );
    assert!(
        lo.is_finite() && hi.is_finite() && lo <= hi,
        "s_star: {lo} {hi}"
    );
    let _ = std::fs::remove_dir_all(&root);
}
