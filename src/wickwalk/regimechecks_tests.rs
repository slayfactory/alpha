//! TK-1125 trend filter: tests of `regimechecks` (E2, E3, E4 and the per-fill table of spec § 9 / § 7) over the walker fixture of `tests.rs` written as files (fills, cache, cells).

use super::cache::{write_header, WinCache};
use super::io::{read_cells, FillRow, FillsFile};
use super::regimechecks::{
    cells_reading_natf, e3_compare, e4_from_compare, file_rows_by_coin, first_f64_diff, kept_rows,
    m_without_empty, natf_floor, natf_keep, run_e2, run_e3, run_e4, run_perfill, split_fills, Opts,
    PartIn,
};
use super::regimeshift::run_shift;
use super::run::{walk, Causal, CoinOpts};
use super::tests::sel_fixture;
use std::fs;
use std::path::{Path, PathBuf};

/// The fixture's fills as a file (the columns the walker reads), `natf` per row.
fn fills_text(ff: &FillsFile, natf: &[f64]) -> String {
    let m = |k: &str| ff.meta.get(k).cloned().unwrap();
    let mut s = format!(
        "#meta phase=0 ms0={} ms1={} off={} lad={} base=fx\ncoin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n",
        m("ms0"),
        m("ms1"),
        m("off"),
        m("lad")
    );
    for (r, nf) in ff.rows.iter().zip(natf) {
        let sym = ff.syms.get(&r.coin).unwrap();
        s.push_str(&format!(
            "{}\t{sym}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t{}\t{}\t{nf}\t{}\n",
            r.coin,
            r.d,
            r.wend,
            r.src,
            r.rung,
            r.sd,
            r.ie,
            r.t_in,
            r.p_in,
            r.level,
            r.centre,
            r.unit,
            r.sec,
            r.cap
        ));
    }
    s
}

fn write_cache(path: &Path, cw: &[WinCache]) {
    let mut b = Vec::new();
    write_header(&mut b, u32::try_from(cw.len()).unwrap()).unwrap();
    for w in cw {
        w.encode(&mut b).unwrap();
    }
    fs::write(path, b).unwrap();
}

/// A part `P` in `dir`: fills, cache; the cells file with `ctrl-live`-like `base` (a 1 % stop) only.
fn fixture(dir: &Path, natf: &[f64]) -> (Opts, FillsFile) {
    let (ff, cw, _) = sel_fixture();
    let text = fills_text(&ff, natf);
    let (fills, cache, cells) = (dir.join("p.tsv"), dir.join("p.bin"), dir.join("cells.tsv"));
    fs::write(&fills, text).unwrap();
    write_cache(&cache, &cw);
    // name tau natf p0 .. p17: p1 = P_STOPPX = 1 (the fixture's 1 % stop)
    fs::write(
        &cells,
        format!("base\t0\t0\t0\t1.0\t{}\n", vec!["0"; 16].join("\t")),
    )
    .unwrap();
    let o = Opts {
        parts: vec![PartIn {
            label: "P".to_string(),
            fills,
            cache,
        }],
        cells,
        regime: dir.join("regime"),
        picks: Vec::new(),
        out: dir.join("out"),
        floor_q: 50,
        draws: 3,
        seed0: 7,
        threads: 1,
        base: "base".to_string(),
    };
    (o, ff)
}

const NATF: [f64; 5] = [0.001, 0.005, 0.002, 0.009, 0.004];

#[test]
fn the_floor_is_the_integer_order_statistic_and_the_keep_follows_the_walkers_rule() {
    let (mut ff, _, _) = sel_fixture();
    for (r, x) in ff.rows.iter_mut().zip(NATF) {
        r.natf = x;
    }
    // sorted 0.001 0.002 0.004 0.005 0.009: 50 % -> ceil(2.5) = 3rd, 25 % -> ceil(1.25) = 2nd, 100 % -> the 5th
    assert_eq!(natf_floor(&ff, 50), 0.004);
    assert_eq!(natf_floor(&ff, 25), 0.002);
    assert_eq!(natf_floor(&ff, 100), 0.009);
    // a fill stays unless natf < floor or NaN
    assert_eq!(natf_keep(&ff, 0.004), vec![false, true, false, true, true]);
    if let Some(r) = ff.rows.get_mut(1) {
        r.natf = f64::NAN;
    }
    assert_eq!(natf_keep(&ff, 0.004), vec![false, false, false, true, true]);
    let none = FillsFile {
        meta: ff.meta.clone(),
        syms: ff.syms.clone(),
        rows: Vec::<FillRow>::new(),
    };
    assert!(natf_floor(&none, 50).is_nan());
}

#[test]
fn the_lever_cell_reads_natf_or_the_lever_refuses_everything() {
    let t = "# c\nbase\t0\t0\t0\t1.0\nother\t0\t0\t0\n";
    assert_eq!(
        cells_reading_natf(t, "base"),
        "# c\nbase\t0\t1\t0\t1.0\nother\t0\t0\t0\n"
    );
}

#[test]
fn a_fills_file_splits_and_joins_byte_for_byte_and_a_subset_keeps_the_rows_as_they_were() {
    let (ff, _, _) = sel_fixture();
    let text = fills_text(&ff, &NATF);
    let ft = split_fills(&text).unwrap();
    assert_eq!(ft.rows.len(), 5);
    assert_eq!(ft.join(&[true; 5]), text);
    let sub = ft.join(&[true, false, true, true, false]);
    let st = split_fills(&sub).unwrap();
    assert_eq!(st.head, ft.head);
    assert_eq!(st.cols, ft.cols);
    assert_eq!(
        st.rows,
        vec![ft.rows[0].clone(), ft.rows[2].clone(), ft.rows[3].clone()]
    );
    assert_eq!(
        kept_rows(&ft, &st).unwrap(),
        vec![true, false, true, true, false]
    );
    // a row that is not in the base file is refused
    let mut foreign = st.clone();
    foreign.rows.push("x".to_string());
    assert!(kept_rows(&ft, &foreign).is_err());
}

#[test]
fn the_first_difference_of_two_f64_files_is_named_by_row_and_column() {
    let enc = |v: &[f64]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let a = enc(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(first_f64_diff(&a, &a, 3), None);
    let b = enc(&[1.0, 2.0, 3.0, 4.0, 5.5, 6.0]);
    assert_eq!(first_f64_diff(&a, &b, 3), Some((1, 1)));
    // a shorter file differs at its first missing value
    let c = enc(&[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(first_f64_diff(&a, &c, 3), Some((1, 1)));
    // NaN is compared by its bits: the same NaN is equal
    let n = enc(&[f64::NAN, 1.0]);
    assert_eq!(first_f64_diff(&n, &n, 2), None);
}

#[test]
fn m_f64_loses_only_the_coins_with_no_fill_left() {
    let row = |coin: f64, nf: f64| -> Vec<u8> {
        [0.0, coin, 1.0, 1.0, 1.0, 5.0, nf]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect()
    };
    let m: Vec<u8> = [row(1.0, 2.0), row(2.0, 0.0), row(3.0, 1.0)].concat();
    let kept: Vec<u8> = [row(1.0, 2.0), row(3.0, 1.0)].concat();
    assert_eq!(m_without_empty(&m), kept);
    assert_eq!(m_without_empty(&kept), kept);
}

#[test]
fn e3_counts_the_coin_parts_whose_money_or_drawdown_moves_by_more_than_a_cent() {
    let draw = [(10.0, 4.0), (-3.0, 2.0), (0.0, 0.0)];
    assert_eq!(e3_compare(&draw, &draw), (0, 0.0, 0, 0.0));
    let walked = [(10.004, 4.0), (-3.02, 2.5), (0.0, 0.0)];
    let (mn, mm, dn, dm) = e3_compare(&draw, &walked);
    assert_eq!((mn, dn), (1, 1));
    assert!((mm - 0.02).abs() < 1e-12 && (dm - 0.5).abs() < 1e-12);
}

#[test]
fn the_file_rows_of_a_coin_follow_the_walkers_stable_ie_order() {
    let (mut ff, _, _) = sel_fixture();
    // coin 1 (rows 0 and 1: ie 50, 300) written in the other order
    ff.rows.swap(0, 1);
    let by_coin = file_rows_by_coin(&ff);
    // coins by id: 1, 2, 3; the row of ie 50 is now the file row 1
    assert_eq!(by_coin, vec![vec![1, 0], vec![2, 3], vec![4]]);
}

#[test]
fn e4_reads_the_money_of_both_cells_per_part_from_the_onecmp_table() {
    let csv = "part,coin,cap_usd,fills_a,fills_b,stacks_a,stacks_win_a,positions_b,units_max_b,net_pct_a,net_pct_b,d_net_pp,mtm_dd_pct_a,mtm_dd_pct_b,d_mtm_dd_pp,real_dd_pct_a,real_dd_pct_b,net_usd_a,net_usd_b,d_net_usd,pos_net_usd\n\
        P1,AAA,1000,2,2,1,1,1,1,1,1,0,1,1,0,1,1,10.00,10.00,0,10\n\
        P1,BBB,1000,2,2,1,1,1,1,1,1,0,1,1,0,1,1,-4.00,-4.02,0,-4\n\
        P2,AAA,1000,2,2,1,1,1,1,1,1,0,1,1,0,1,1,3.00,3.00,0,3\n";
    let rows = e4_from_compare(csv).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].part.as_str(), rows[0].coins, rows[0].over_cent),
        ("P1", 2, 1)
    );
    assert!((rows[0].money_a - 6.0).abs() < 1e-12 && (rows[0].money_b - 5.98).abs() < 1e-12);
    assert_eq!(
        (rows[1].part.as_str(), rows[1].coins, rows[1].over_cent),
        ("P2", 1, 0)
    );
    assert!(e4_from_compare("part,coin\nP,A\n").is_err());
}

#[test]
fn e2_the_lever_walk_equals_the_file_drop_walk_and_a_plain_walk_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let (o, _) = fixture(dir.path(), &NATF);
    let r = run_e2(&o).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!((r[0].fills, r[0].refused), (5, 2));
    assert_eq!(r[0].floor, 0.004);
    assert!(r[0].equal(), "{:?}", r[0]);
    assert!(o.out.join("e2.csv").exists());
    // the comparison has teeth: the plain walk of the UNfiltered file differs from the lever walk
    let full = o.out.join("P/full");
    walk(
        std::slice::from_ref(&o.parts[0].fills),
        &o.parts[0].cache,
        &o.cells,
        &full,
        1,
        &[],
        &[],
        &CoinOpts::default(),
        &Causal::default(),
    )
    .unwrap();
    let a = fs::read(o.out.join("P/lever/rows.f64")).unwrap();
    let b = fs::read(full.join("rows.f64")).unwrap();
    assert!(first_f64_diff(&a, &b, 13).is_some());
}

/// The cell `cx` refused one of coin 1's two fills (the same fixture as `regimenull_draws_the_two_controls_into_the_right_files`).
fn write_gate(dir: &Path) {
    let rd = dir.join("regime/P");
    fs::create_dir_all(&rd).unwrap();
    fs::write(
        rd.join("gate-cx.csv"),
        "coin,sym,fills,refused,unknown,with_trend,against_trend,no_dir,edge_ref,edge_all,flips\n1,AAAUSDT,2,1,0,0,0,0,0,0,0\n2,UAIUSDT,2,0,0,0,0,0,0,0,0\n3,CCCUSDT,1,0,0,0,0,0,0,0,0\n",
    )
    .unwrap();
}

#[test]
fn e3_the_rewalk_of_a_thinned_file_equals_the_draw_of_the_null() {
    let dir = tempfile::tempdir().unwrap();
    let (mut o, _) = fixture(dir.path(), &NATF);
    write_gate(dir.path());
    o.picks = vec!["cx".to_string()];
    let rows = run_e3(&o).unwrap();
    assert_eq!(rows.len(), 3);
    for r in &rows {
        assert_eq!((r.coins, r.coins_thinned, r.removed), (3, 1, 1), "{r:?}");
        assert_eq!((r.money_over_cent, r.dd_over_cent), (0, 0), "{r:?}");
    }
    assert!(o.out.join("e3.csv").exists());
}

#[test]
fn e4_the_cells_kept_fills_walk_the_same_as_ctrl_live_and_its_onepos_twin() {
    let dir = tempfile::tempdir().unwrap();
    let (mut o, ff) = fixture(dir.path(), &NATF);
    let ft = split_fills(&fs::read_to_string(&o.parts[0].fills).unwrap()).unwrap();
    let rd = dir.path().join("regime/P");
    fs::create_dir_all(&rd).unwrap();
    fs::write(
        rd.join("fills-cx.tsv"),
        ft.join(&[true, false, true, true, true]),
    )
    .unwrap();
    assert_eq!(ff.rows.len(), 5);
    let zero = vec!["0"; 18].join("\t");
    let cells2 = dir.path().join("cells2.tsv");
    fs::write(
        &cells2,
        format!("ctrl-live\t0.0\t0\t{zero}\nctrl-live-onepos\t0.0\t0\t{zero}\tonepos\n"),
    )
    .unwrap();
    assert!(read_cells(&cells2).unwrap().iter().any(|c| c.onepos));
    o.cells = cells2;
    o.picks = vec!["cx".to_string()];
    let rows = run_e4(&o).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].part.as_str(), rows[0].coins), ("P", 3));
    assert_eq!(rows[0].over_cent, 0, "{:?}", rows[0]);
    assert!((rows[0].money_a - rows[0].money_b).abs() < 0.005);
}

#[test]
fn perfill_splits_the_stored_rows_of_every_coin_by_the_cells_verdict() {
    let dir = tempfile::tempdir().unwrap();
    let (mut o, _) = fixture(dir.path(), &NATF);
    let ft = split_fills(&fs::read_to_string(&o.parts[0].fills).unwrap()).unwrap();
    let rd: PathBuf = dir.path().join("regime/P");
    fs::create_dir_all(&rd).unwrap();
    // the cell refused coin 1's first fill (row 0)
    fs::write(
        rd.join("fills-cx.tsv"),
        ft.join(&[false, true, true, true, true]),
    )
    .unwrap();
    o.picks = vec!["cx".to_string()];
    run_perfill(&o).unwrap();
    let csv = fs::read_to_string(o.out.join("perfill.csv")).unwrap();
    let line = |sym: &str| csv.lines().find(|l| l.contains(sym)).unwrap().to_string();
    // part,cell,coin,cap_usd,ref_fills,...,kept_fills
    let f: Vec<String> = line("AAAUSDT").split(',').map(String::from).collect();
    assert_eq!(
        (f[0].as_str(), f[1].as_str(), f[3].as_str()),
        ("P", "cx", "1000")
    );
    assert_eq!((f[4].as_str(), f[7].as_str()), ("1", "1"));
    let g: Vec<String> = line("UAIUSDT").split(',').map(String::from).collect();
    assert_eq!((g[4].as_str(), g[7].as_str()), ("0", "2"));
    assert_eq!(csv.lines().count(), 4, "{csv}");
}

#[test]
fn shift_draws_keep_the_cells_refused_count_in_every_draw_and_the_other_coins_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let (mut o, _) = fixture(dir.path(), &NATF);
    write_gate(dir.path());
    let ft = split_fills(&fs::read_to_string(&o.parts[0].fills).unwrap()).unwrap();
    fs::write(
        dir.path().join("regime/P/fills-cx.tsv"),
        ft.join(&[false, true, true, true, true]),
    )
    .unwrap();
    o.draws = 6;
    run_shift(&o).unwrap();
    let b = fs::read(o.out.join("P/draws-cx-r4.f64")).unwrap();
    let v: Vec<f64> = b
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes(<[u8; 8]>::try_from(c).unwrap()))
        .collect();
    // one row per draw: refused, dd_p, delta of the 3 coins
    assert_eq!(v.len(), 6 * 5, "{v:?}");
    for row in v.chunks_exact(5) {
        assert_eq!(row[0], 1.0, "{row:?}");
        assert_eq!((row[3], row[4]), (0.0, 0.0), "{row:?}");
    }
}

#[test]
fn shift_stops_when_the_masks_refused_count_differs_from_the_gate() {
    let dir = tempfile::tempdir().unwrap();
    let (o, _) = fixture(dir.path(), &NATF);
    write_gate(dir.path()); // the gate says one refused fill of coin 1
    let ft = split_fills(&fs::read_to_string(&o.parts[0].fills).unwrap()).unwrap();
    fs::write(
        dir.path().join("regime/P/fills-cx.tsv"),
        ft.join(&[true; 5]),
    )
    .unwrap();
    let e = run_shift(&o).unwrap_err();
    assert!(format!("{e:#}").contains("gate-cx.csv says 1"), "{e:#}");
}
