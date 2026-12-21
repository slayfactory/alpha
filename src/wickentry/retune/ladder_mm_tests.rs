//! Tests of the run M-MACD tables: the family band on pure noise (PS-1444 F2), the grid neighbours, the day removed (PS-1445 (b)), the lots closed before the stop arms (PS-1445 (d)), the thesis label,
//! an end-to-end reading of a small synthetic table, the output files and the book comparison.

use super::*;
use crate::wickentry::retune::combos_tables::{FillStat, Rec};
use crate::wickentry::retune::ladder_mm::{
    book_key, boot_of, family_q95, grid_of, mx, neighbours, read_fillstat, read_pre_arm, Def, RowD,
    Table, DAY_OCT23,
};
use crate::wickentry::retune::risk::{compose, DayRow};

fn lcg(s: &mut u64) -> f64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    f64::from(u32::try_from((*s >> 40) & 0xFF_FFFF).unwrap()) / 16_777_216.0
}

fn def(
    host: u32,
    role: &str,
    combo: &str,
    setting: &str,
    x: &str,
    ls: f64,
    ln: f64,
    lr: f64,
) -> Def {
    Def {
        chunk: 0,
        id: host,
        host,
        ls,
        lk: 1.0,
        ln,
        lr,
        cap: 0.0,
        role: role.to_string(),
        combo: combo.to_string(),
        setting: setting.to_string(),
        x: x.to_string(),
    }
}

/// A row whose risk record is composed from its own days (one phase), with a flat shape for the other columns.
fn row(d: Def, days: Vec<DayRow>, cal_m: f64, pos_loss: f64) -> RowD {
    let (ret, dd) = compose(&days, 10_000.0);
    let mut r: Rec = Rec::new();
    let put = |r: &mut Rec, k: &str, v: f64| {
        r.insert(k.to_string(), vec![v]);
    };
    put(&mut r, "ret_pct", ret / 100.0);
    put(&mut r, "dd_usd", dd);
    put(&mut r, "dd_pct", dd / 100.0);
    put(&mut r, "calmar", if dd > 0.0 { ret / dd } else { 0.0 });
    for k in [
        "liq_iso2",
        "liq_iso3",
        "liq_iso5",
        "wipe_2500",
        "gap_over_15d",
    ] {
        put(&mut r, k, 0.0);
    }
    put(&mut r, "pos_months", 3.0);
    put(&mut r, "pos_weeks_pct", 90.0);
    put(&mut r, "hi_days", 40.0);
    put(&mut r, "gap_max_h", 100.0);
    put(&mut r, "peak_notional_usd", 8000.0);
    put(&mut r, "net_bps_fill", 5.0);
    r.insert("calmar_month".to_string(), vec![cal_m; 3]);
    r.insert("month_pct".to_string(), vec![10.0; 3]);
    let fs = FillStat {
        lots: 100.0,
        hash: u64::from(d.host) * 7919,
        pos_loss,
        ..FillStat::default()
    };
    let mut rd = RowD {
        def: d,
        ok: true,
        risk: vec![r],
        days: vec![days],
        fs: vec![fs],
        arm: vec![90.0],
        med: Rec::new(),
    };
    rd.med = crate::wickentry::retune::combos_tables::medians(&rd.risk);
    rd
}

fn days(seed: u64, mean: f64, sd: f64) -> Vec<DayRow> {
    let mut s = seed;
    (0..79)
        .map(|_| {
            let e = mean + sd * (lcg(&mut s) - 0.5);
            DayRow {
                e,
                up: e.max(0.0) + 1.0,
                dn: e.min(0.0) - 1.0,
                dd_in: 2.0 + lcg(&mut s),
            }
        })
        .collect()
}

fn args(draws: usize) -> LadderMmArgs {
    LadderMmArgs {
        dir: std::path::PathBuf::new(),
        cells: std::path::PathBuf::new(),
        out: std::path::PathBuf::new(),
        d0: 10_000.0,
        draws,
        block: 5,
        seed: 11,
        phases: vec![0],
        r1: 111,
        r2: 0,
    }
}

#[test]
fn the_family_band_sees_no_family_wise_beater_in_pure_noise() {
    // 83 hosts with no difference: the observed difference is noise, a draw's difference is the observed one plus noise of the same size
    let mut s = 5;
    let (mut per_host, mut family) = (0, 0);
    for _ in 0..20 {
        let obs: Vec<f64> = (0..83).map(|_| lcg(&mut s) - 0.5).collect();
        let dist: Vec<Vec<f64>> = obs
            .iter()
            .map(|o| (0..400).map(|_| o + (lcg(&mut s) - 0.5)).collect())
            .collect();
        let q95 = family_q95(&dist, &obs);
        for (o, d) in obs.iter().zip(&dist) {
            let mut v = d.clone();
            v.sort_by(f64::total_cmp);
            let lo = v[v.len() * 5 / 100];
            per_host += usize::from(*o > 0.0 && lo > 0.0);
            family += usize::from(*o > q95);
        }
    }
    // 20 tables of 83 noise hosts: the per-host rule lets several through, the family band lets through far fewer than the per-host rule
    assert!(
        per_host > 0,
        "the per-host band must clear some noise hosts"
    );
    assert!(
        family * 3 <= per_host + 2,
        "family {family} vs per-host {per_host}"
    );
}

#[test]
fn a_real_difference_is_family_wise() {
    let mut s = 9;
    let mut obs: Vec<f64> = (0..83).map(|_| lcg(&mut s) - 0.5).collect();
    obs[7] = 6.0;
    let dist: Vec<Vec<f64>> = obs
        .iter()
        .map(|o| (0..400).map(|_| o + 2.0 * (lcg(&mut s) - 0.5)).collect())
        .collect();
    let q95 = family_q95(&dist, &obs);
    assert!(obs[7] > q95);
    assert!(obs.iter().filter(|&&o| o > q95).count() == 1);
}

#[test]
fn the_grid_neighbours_are_one_step_on_one_axis() {
    let mk = |h: u32, ls: f64, lr: f64, ln: f64| def(h, "off", "-", "-", "-", ls, ln, lr);
    let hosts = [
        mk(1, 0.45, 1.1, 9.0),
        mk(2, 0.525, 1.1, 9.0),
        mk(3, 0.45, 1.15, 9.0),
        mk(4, 0.45, 1.1, 11.0),
        mk(5, 0.525, 1.15, 9.0),
        mk(6, 0.6, 1.1, 9.0),
    ];
    let cs: std::collections::BTreeMap<u32, (usize, usize, usize)> = hosts
        .iter()
        .filter_map(|d| grid_of(d).map(|c| (d.host, c)))
        .collect();
    assert_eq!(cs.len(), 6);
    assert_eq!(neighbours(&cs, 1), vec![2, 3, 4]);
    assert_eq!(neighbours(&cs, 2), vec![1, 5, 6]);
    // the centre row and the references are not grid hosts
    assert!(grid_of(&mk(0, 0.45, 1.1, 9.0)).is_none());
    assert!(grid_of(&mk(241, 0.45, 1.1, 9.0)).is_none());
    assert!(grid_of(&mk(7, 0.5, 1.1, 9.0)).is_none());
}

#[test]
fn the_calmar_without_23_oct_drops_the_one_day_cut() {
    let mut d = days(3, 8.0, 4.0);
    // day 22 alone carries a deep in-day drawdown and a loss
    d[DAY_OCT23] = DayRow {
        e: -300.0,
        up: 5.0,
        dn: -900.0,
        dd_in: 950.0,
    };
    let r = row(
        def(1, "combo", "C1", "default", "0.1", 0.6, 11.0, 1.2),
        d.clone(),
        2.0,
        10.0,
    );
    let m = mx(&r, 10_000.0);
    assert!(
        m.ex23 > 3.0 * m.calmar,
        "calmar {} ex23 {}",
        m.calmar,
        m.ex23
    );
    assert!(
        m.ex23_share > 80.0,
        "the day's share of the drawdown {}",
        m.ex23_share
    );
    // the series without the day equals compose of the other 78 days
    let kept: Vec<DayRow> = d
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != DAY_OCT23)
        .map(|(_, x)| *x)
        .collect();
    let (ret, dd) = compose(&kept, 10_000.0);
    assert!((m.ex23 - ret / dd).abs() < 1e-9);
}

#[test]
fn the_deposit_loss_is_the_position_loss_over_the_peak_divided_by_the_leverage() {
    let r = row(
        def(1, "combo", "C1", "default", "0.1", 0.6, 11.0, 1.2),
        days(3, 8.0, 4.0),
        2.0,
        400.0,
    );
    let m = mx(&r, 10_000.0);
    // peak 8 000 $: the deposit at 2x is 4 000 $, at 10x 800 $; the worst position loss 400 $
    assert!((m.dep_loss[0] - 10.0).abs() < 1e-9);
    assert!((m.dep_loss[2] - 25.0).abs() < 1e-9);
    assert!((m.dep_loss[3] - 50.0).abs() < 1e-9);
    assert!((m.dep_dd[0] - 100.0 * m.dd_usd / 4000.0).abs() < 1e-9);
}

fn tmp(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("alpha-ladder-mm-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(p.join("out")).unwrap();
    p
}

#[test]
fn the_lots_closed_before_the_stop_arms_are_counted_by_the_positions_window() {
    let pass = tmp("fills");
    let head = "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps";
    let line = |lot: u32, t_in: i64, t_out: i64, how: u8, net: f64| {
        format!("7\t0\t2026-10\t1\tAAAUSDT\t1\t{lot}\t1\t0\t0\t0\t{t_in}\t10\t10\t10\t{t_out}\t9\t{how}\t0\t{net}\t0\t0")
    };
    // A closes 5 s after the position's latest fill (3 s): before the arm (3 s + 10 s). B exits at 20 s: after it. C is a stop exit: never counted.
    let text = [
        head.to_string(),
        line(1, 0, 5_000, 0, -3.0),
        line(2, 3_000, 20_000, 0, -4.0),
        line(3, 3_000, 4_000, 4, -1.0),
    ]
    .join("\n");
    std::fs::write(pass.join("out/fills.tsv"), text).unwrap();
    let arm = read_pre_arm(&pass.join("out/fills.tsv"), 10_000).unwrap();
    assert_eq!(arm.get(&7).copied(), Some(1.0));
    let n = cmd_fillstat_test(&pass);
    assert_eq!(n, 1);
    let fs = read_fillstat(&pass.join("out/fillstat.tsv")).unwrap();
    let (f, a) = fs.get(&7).unwrap();
    assert!((f.lots - 3.0).abs() < 1e-12 && (a - 1.0).abs() < 1e-12);
    // one position: the sum of its net is -8 $, the loss 8 $
    assert!((f.pos_loss - 8.0).abs() < 1e-12, "{}", f.pos_loss);
    assert!((f.stop_n - 1.0).abs() < 1e-12);
    let _ = std::fs::remove_dir_all(&pass);
}

fn cmd_fillstat_test(pass: &std::path::Path) -> usize {
    crate::wickentry::retune::ladder_mm::cmd_fillstat(pass, 10.0).unwrap()
}

#[test]
fn the_thesis_label_follows_the_counts() {
    let cs: std::collections::BTreeMap<u32, (usize, usize, usize)> =
        [(1, (0, 0, 0)), (2, (0, 0, 1)), (3, (4, 3, 3))]
            .into_iter()
            .collect();
    let mk = |n_matter: usize, n_partly: usize, host: u32| {
        let mut v = Vec::new();
        let mut i = 0;
        for c in ["C1", "C2", "C3", "C4"] {
            for x in ["0.1", "0.3", "0.5", "0.7", "1"] {
                let l = if i < n_matter {
                    "the ladder matters"
                } else if i < n_matter + n_partly {
                    "partly"
                } else {
                    "no"
                };
                v.push((
                    c.to_string(),
                    x.to_string(),
                    l,
                    if l == "no" { None } else { Some(host) },
                ));
                i += 1;
            }
        }
        v
    };
    assert_eq!(thesis_label(&mk(20, 0, 1), &cs), "supported");
    // 12 of 20 matter, but all in the first combos (C1 - C3 = 15 slices): 3 combos, 5 X: still supported
    assert_eq!(thesis_label(&mk(12, 0, 2), &cs), "supported");
    // 11 matter: partly
    assert_eq!(thesis_label(&mk(11, 0, 1), &cs), "partly");
    // none matter, 8 partly: partly; 7 partly: not
    assert_eq!(thesis_label(&mk(0, 8, 1), &cs), "partly");
    assert_eq!(thesis_label(&mk(0, 7, 1), &cs), "not on these axes");
    // the best plateau hosts of the combos are far apart (no family): not supported
    let far: Vec<(String, String, &'static str, Option<u32>)> = mk(20, 0, 1)
        .into_iter()
        .enumerate()
        .map(|(i, mut s)| {
            s.3 = Some(if i < 5 { 1 } else { 3 });
            s
        })
        .collect();
    assert_eq!(
        thesis_label(&far, &cs),
        "supported",
        "host 3 is the family of C2 - C4"
    );
    let single: Vec<(String, String, &'static str, Option<u32>)> = mk(20, 0, 1)
        .into_iter()
        .enumerate()
        .map(|(i, mut s)| {
            s.3 = Some([1, 3, 2, 3][i / 5]);
            s
        })
        .collect();
    // C1 host 1 and C3 host 2 are one step apart (a family of two combos): supported
    assert_eq!(thesis_label(&single, &cs), "supported");
}

/// A small table: R1 = host 111, two grid hosts A (112) and B (113) that beat it on a plateau, three weaker filler hosts.
fn small_table() -> Table {
    let mut rows = Vec::new();
    let mk = |host: u32, ls: f64, ln: f64, lr: f64, seed: u64, mean: f64, cal_m: f64| {
        row(
            def(host, "combo", "C1", "default", "0.1", ls, ln, lr),
            days(seed, mean, 6.0),
            cal_m,
            100.0,
        )
    };
    rows.push(mk(111, 0.6, 11.0, 1.2, 21, 5.0, 1.0));
    rows.push(mk(112, 0.6, 13.0, 1.2, 22, 12.0, 3.0));
    rows.push(mk(113, 0.6, 15.0, 1.2, 23, 12.5, 3.0));
    for (k, h) in [300u32, 301, 302].iter().enumerate() {
        rows.push(mk(
            *h,
            0.6,
            11.0,
            1.2,
            40 + u64::try_from(k).unwrap(),
            1.0,
            0.5,
        ));
    }
    // the OFF twin of the stop rows and the combo-without-stop twin, to exercise `differs`
    rows.push(row(
        def(111, "off", "-", "-", "-", 0.6, 11.0, 1.2),
        days(21, 5.0, 6.0),
        1.0,
        100.0,
    ));
    let mut stop = row(
        def(111, "stop", "-", "-", "0.1", 0.6, 11.0, 1.2),
        days(24, 5.0, 6.0),
        1.0,
        100.0,
    );
    stop.fs[0].hash ^= 99;
    rows.push(stop);
    Table::assemble(rows, 1)
}

#[test]
fn a_plateau_of_family_wise_beaters_makes_the_slice_matter() {
    let t = small_table();
    let rd = read_all(&t, &args(300));
    assert_eq!(rd.slices.len(), 1, "only C1 X 0.1 has rows");
    let sl = &rd.slices[0];
    assert_eq!(sl.n_hosts, 6);
    assert_eq!(sl.r1_rank, 3, "A and B above R1, three fillers below");
    assert!(!sl.r1_weak);
    assert!(sl.n_beat >= 2, "beaters {}", sl.n_beat);
    let p = sl.plat.as_ref().expect("a plateau host");
    assert!(p.host == 112 || p.host == 113);
    assert!(p.fw, "the difference is far beyond the family band");
    assert_eq!(p.q4, [true; 5]);
    assert!(p.out_nov);
    assert_eq!(sl.label, "the ladder matters");
    // the edge: ln 15 is a grid edge; ln 13 is not
    if p.host == 113 {
        assert!(!sl.edge.is_empty());
    } else {
        assert!(sl.edge.is_empty());
    }
}

#[test]
fn without_a_difference_there_is_no_beater() {
    let mut rows = Vec::new();
    for (k, h) in [111u32, 112, 113, 300, 301, 302].iter().enumerate() {
        let (ln, ls) = if *h == 112 {
            (13.0, 0.6)
        } else if *h == 113 {
            (15.0, 0.6)
        } else {
            (11.0, 0.6)
        };
        rows.push(row(
            def(*h, "combo", "C1", "default", "0.1", ls, ln, 1.2),
            days(70, 5.0, 6.0),
            1.0,
            100.0,
        ));
        let _ = k;
    }
    let t = Table::assemble(rows, 1);
    let rd = read_all(&t, &args(300));
    let sl = &rd.slices[0];
    assert!(sl.n_fw <= sl.n_beat);
    // identical hosts: no beater, no family-wise beater, the label is «no»
    assert_eq!((sl.n_beat, sl.n_fw), (0, 0));
    assert_eq!(sl.label, "no");
}

#[test]
fn the_output_files_carry_every_print() {
    let t = small_table();
    let a = args(200);
    let rd = read_all(&t, &a);
    let cells = cells_tsv(&t, &rd);
    assert_eq!(cells.lines().count(), 1 + t.rows.len());
    let head_cols = cells.lines().next().unwrap().split('\t').count();
    assert!(cells
        .lines()
        .skip(1)
        .all(|l| l.split('\t').count() == head_cols));
    // the stop row (seed 24) differs from its OFF twin (seed 21)
    assert!(cells
        .lines()
        .any(|l| l.contains("\tstop\t") && l.ends_with("\t1")));
    let md = slices_md(&t, &rd, &a);
    assert!(md.contains("p0 only, not the reading"));
    assert!(md.contains("the ladder matters"));
    assert!(md.contains("Thesis label"));
    let hl = headline_md(&t, &rd, &a);
    assert!(hl.contains("R2") || hl.contains("R1"));
    assert!(hl.contains("return % at R2's DD"));
    assert!(hl.contains("without 23 Oct"));
    let cv = curves_md(&t, &rd, &a);
    assert!(cv.contains("`ln` × `lr`"));
    let st = stop_md(&t, &rd, &a);
    assert!(st.contains("Stop rows read"));
    let pick = cost_pick(&t, &rd);
    assert!(pick.starts_with("combo\tX\ttag\thost\tchunk\tid"));
    assert!(pick.contains("C1\t0.1\ttop"));
    assert!(pick.contains("R1"));
}

#[test]
fn the_book_key_changes_with_the_lots() {
    let a = row(
        def(1, "off", "-", "-", "-", 0.6, 11.0, 1.2),
        days(1, 5.0, 2.0),
        1.0,
        1.0,
    );
    let mut b = a.clone();
    assert_eq!(book_key(&a), book_key(&b));
    b.fs[0].hash ^= 1;
    assert_ne!(book_key(&a), book_key(&b));
}

#[test]
fn the_boot_composes_the_resampled_days() {
    let d = days(2, 5.0, 3.0);
    let idxs = crate::wickentry::retune::combos_tables::draws_of(79, 5, 10, 3);
    let bt = boot_of(std::slice::from_ref(&d), &idxs, 10_000.0);
    assert_eq!(bt.len(), 10);
    assert_eq!(bt[0].len(), 1);
    // the identity resample is the full series
    let ident: Vec<Vec<usize>> = vec![(0..79).collect()];
    let one = boot_of(std::slice::from_ref(&d), &ident, 10_000.0);
    assert_eq!(one[0][0], compose(&d, 10_000.0));
}

#[test]
fn the_comparison_of_books_uses_a_relative_tolerance() {
    assert!(same("1.0", "1.0"));
    assert!(same("1000000.0000000001", "1000000.0"));
    assert!(!same("1.0", "1.0001"));
    assert!(same("abc", "abc"));
    assert!(!same("abc", "abd"));
}
