//! Tests of the run K tables (`ladder.rs`): S recomputed from the book against the reducer's, the axes read from the base strings, the stop against its own twin, the distinct books, the rule labels, the equality of
//! re-run cells column by column, the lots per rung and the stop exits of a dump pass, the speed columns.

use super::ladder::{cmd_ladder_tables, edge_label, LadderArgs};
use std::path::{Path, PathBuf};

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ladder-tables-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const BOOK_HEAD: &str = "cell\tpart\tblock\tdays\tn_pos\tnet\tnet_pct30\tdd\tpeak_open\tfp_all\td_rs_unit\td_rs_floor\td_rs_depth\td_rs_thru\td_rs_touch\td_rs_far\td_rs_none\td_att\n";
const BASE: &str = "r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;dmax=0";

/// One book row: the money columns and the gate counters (visits = 21 + depth + att).
fn brow(
    cell: u32,
    part: u32,
    block: &str,
    pct: f64,
    peak: f64,
    fp: &str,
    depth: u32,
    att: u32,
) -> String {
    format!("{cell}\t{part}\t{block}\t31\t100\t{}\t{pct}\t5\t{peak}\t{fp}\t1\t2\t{depth}\t3\t4\t5\t6\t{att}\n", pct * 100.0)
}

/// A cell's four book rows: `pcts` = (part 0 block 0, part 0 block 1, part 1 block 0, part 1 block 1).
fn book_rows(cell: u32, pcts: [f64; 4], peak: f64, fp: &str, depth: u32, att: u32) -> String {
    let mut s = String::new();
    for (i, (p, b)) in [
        (0, "2026-10"),
        (0, "2026-11"),
        (1, "2026-10"),
        (1, "2026-11"),
    ]
    .iter()
    .enumerate()
    {
        s.push_str(&brow(cell, *p, b, pcts[i], peak, fp, depth, att));
    }
    s
}

fn scored_row(cell: u32, s: f64, lo: f64, hi: f64, flags: &str) -> String {
    let f: Vec<String> = flags.chars().map(String::from).collect();
    format!(
        "edge:{cell}\tedge\tb\t{s}\t{s}\tNovember 2026\t{lo}\t{hi}\t1000\t{}\t500\n",
        f.join("\t")
    )
}

const SCORED_HEAD: &str = "cell\tstage\tbase\tS\tS_mean\tmin_block\tband_lo\tband_hi\tnet_usd\ta\tb\tc\td\te\th\tp\tpos30_min\n";

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(name), text).unwrap();
}

fn read_tsv(dir: &Path, name: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(dir.join(name))
        .unwrap()
        .lines()
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// Four cells: 0 the centre (stop off), 1 the centre with the stop 0.1 (half of its rung-seconds gated), 2 the same book as 0 on a geometric ladder, 3 the stop 0.2 with a peak above D0.
fn fixture(tag: &str) -> (PathBuf, LadderArgs) {
    let d = tmp(tag);
    let edge = d.join("edge");
    let mut cells = String::from("cell\tgroup\tbase\tcanon\tV_E14\n");
    let b = |extra: &str| format!("{BASE};ls=0.25;lk=2;ln=10{extra}");
    let (c0, c1, c2, c3) = (
        b(""),
        b(";ihs=0.1"),
        format!("{BASE};ls=0.2;lk=2;ln=10;lr=1.4"),
        b(";ihs=0.2"),
    );
    for (i, base) in [c0, c1, c2, c3].iter().enumerate() {
        cells.push_str(&format!("{i}\tedge:k:0\t{base}\t{base}\t10\n"));
    }
    write(&edge, "cells.tsv", &cells);
    let mut book =
        String::from("# d0=10000 blocks=2026-10,2026-11 phases=0,250 stage=edge schema=3\n");
    book.push_str(BOOK_HEAD);
    book.push_str(&book_rows(0, [10.0, 20.0, 14.0, 30.0], 8000.0, "f0", 0, 29));
    book.push_str(&book_rows(
        1,
        [12.0, 25.0, 15.0, 30.0],
        8000.0,
        "f1",
        50,
        29,
    ));
    book.push_str(&book_rows(2, [8.0, 9.0, 8.0, 9.0], 9000.0, "f0", 0, 29));
    book.push_str(&book_rows(
        3,
        [9.0, 20.0, 11.0, 30.0],
        12000.0,
        "f3",
        10,
        29,
    ));
    write(&edge, "book.tsv", &book);
    // the reducer's S of every cell = the S recomputed from the book (median of the lowest blocks minus half their spread)
    let mut sc = String::from(SCORED_HEAD);
    sc.push_str(&scored_row(0, 10.0, 8.0, 10.0, "1111111"));
    sc.push_str(&scored_row(1, 12.0, 11.0, 13.0, "1111111"));
    sc.push_str(&scored_row(2, 8.0, 7.0, 9.0, "1111111"));
    sc.push_str(&scored_row(3, 9.0, 8.0, 10.0, "1111011"));
    write(&d, "cells-scored.tsv", &sc);
    let jh = "cell\tS\tband\tpeak_open_usd\tS_own\n";
    write(&d, "cells-j-scored.tsv", &format!("{jh}0\t41.8515\t2.731\t8000\t52.3144\n32\t29.0108\t3.0\t5000\t58.0216\n5\t10.0\t2.0\t8000\t12.5\n6\t12.0\t2.0\t8000\t15.0\n"));
    // run J's book: cell 5 = the rows of cell 0, cell 6 = the rows of cell 1 with one `net` that differs
    let mut jb = String::from("# d0=10000\n");
    jb.push_str(BOOK_HEAD);
    jb.push_str(&book_rows(5, [10.0, 20.0, 14.0, 30.0], 8000.0, "f0", 0, 29));
    let six = book_rows(6, [12.0, 25.0, 15.0, 30.0], 8000.0, "f1", 50, 29)
        .replacen("\t1200\t", "\t1201\t", 1);
    jb.push_str(&six);
    write(&d.join("jedge"), "book.tsv", &jb);
    let a = LadderArgs {
        edge,
        scored: d.join("cells-scored.tsv"),
        ref_scored: d.join("cells-j-scored.tsv"),
        ref_edge: d.join("jedge"),
        eq: "0=5,1=6".to_string(),
        fills: None,
        dump_first: 2,
        speed_in: None,
        out: d.join("out"),
        run: "k".to_string(),
        ref_best: "0".to_string(),
        ref_best2: "32".to_string(),
        ref_edge2: None,
        eq2: String::new(),
        ref_edge3: None,
        eq3: String::new(),
        dump_top: 5,
    };
    (d, a)
}

fn v(r: &[String]) -> Vec<&str> {
    r.iter().map(String::as_str).collect()
}

fn cell_of<'a>(t: &'a [Vec<String>], id: &str) -> &'a Vec<String> {
    t.iter()
        .skip(1)
        .find(|r| r.first().map(String::as_str) == Some(id))
        .unwrap()
}

#[test]
fn the_tables_recompute_s_read_the_axes_and_order_the_books() {
    let (_d, a) = fixture("tables");
    cmd_ladder_tables(&a).unwrap();
    let checks = read_tsv(&a.out, "checks.tsv");
    let get = |k: &str| checks.iter().find(|r| r[0].contains(k)).unwrap()[1].clone();
    assert_eq!(get("agree to 4 digits"), "yes");
    assert_eq!(get("cells in the edge stage"), "4");
    assert_eq!(get("distinct base strings"), "4");
    assert_eq!(get("distinct books"), "3");
    assert_eq!(get("eligible cells"), "3");
    assert_eq!(get("stop off and a gated"), "0");
    assert_eq!(get("stop on and a gated"), "2");
    // the axes: ls lk ln lr cap ihs; a missing `lr` / `ihs` is 0
    let sc = read_tsv(&a.out, "cells-k-scored.tsv");
    assert_eq!(
        v(&cell_of(&sc, "0")[1..7]),
        ["0.25", "2", "10", "0", "10", "0"]
    );
    assert_eq!(
        v(&cell_of(&sc, "1")[1..7]),
        ["0.25", "2", "10", "0", "10", "0.1"]
    );
    assert_eq!(
        v(&cell_of(&sc, "2")[1..7]),
        ["0.2", "2", "10", "1.4", "10", "0"]
    );
    // the best first; the peak over D0 and the own-peak score
    assert_eq!(sc[1][0], "1");
    assert_eq!(cell_of(&sc, "0")[7], "10.0000");
    assert_eq!(cell_of(&sc, "3")[14], "12000");
    // the top by S lists the distinct books of the eligible cells only: cell 1, cell 0 (cell 2 repeats the book of cell 0, cell 3 has a peak above D0)
    let top = read_tsv(&a.out, "top-s.tsv");
    let ids: Vec<&str> = top.iter().skip(1).map(|r| r[1].as_str()).collect();
    assert_eq!(ids, ["1", "0"]);
    // the stop gate: half of the rung-seconds of cell 1 (50 of 100 visits per row), none of cell 0
    assert_eq!(top[1][19], "50.00");
    assert_eq!(top[2][19], "0.00");
    // the dump pass: the cells below dump_first, the top 5 distinct, the best on the own peak, the best with a stop
    let ids = std::fs::read_to_string(a.out.join("dump-ids.txt")).unwrap();
    assert_eq!(ids.split_whitespace().collect::<Vec<_>>(), ["0", "1"]);
}

#[test]
fn the_stop_is_read_against_its_own_twin_and_the_rule_gives_a_label() {
    let (_d, a) = fixture("stop");
    cmd_ladder_tables(&a).unwrap();
    let sp = read_tsv(&a.out, "stop-pairs.tsv");
    // ihs 0.1: cell 1 against cell 0, both eligible, dS = +2; the larger band is 2, so it is not above the band
    assert_eq!(sp[1][0], "0.1");
    assert_eq!(
        v(&sp[1][1..]),
        ["1", "1", "2.00", "2.50", "1", "0", "0", "0", "0.000", "50.000"]
    );
    // ihs 0.2: cell 3 (peak above D0) against cell 0: only the off twin is eligible
    assert_eq!(sp[2][0], "0.2");
    assert_eq!(v(&sp[2][1..4]), ["1", "0", ""]);
    assert_eq!(v(&sp[2][7..9]), ["0", "1"]);
    // run J's best is 41.8515, every cell here is far below: the label is «does not improve»
    let rule = read_tsv(&a.out, "rule.tsv");
    let r2 = rule.iter().find(|r| r[0] == "rule_2").unwrap();
    assert_eq!(r2[2], "does not improve on run J's best");
    let r5 = rule.iter().find(|r| r[0] == "rule_5").unwrap();
    assert!(r5[2].contains("the stop does not"), "{r5:?}");
    // the best cell sits at the edge of the stop axis (0.2 is the highest level, 0.1 is interior), the levels table carries the counts
    let edges = read_tsv(&a.out, "edges.tsv");
    let ihs = edges.iter().find(|r| r[1] == "ihs").unwrap();
    assert_eq!(ihs[3], "0.1");
    assert_eq!(ihs[4], "interior");
    let lv = read_tsv(&a.out, "levels.tsv");
    let off = lv.iter().find(|r| r[0] == "ihs" && r[1] == "0").unwrap();
    assert_eq!(v(&off[2..5]), ["2", "2", "2"]);
}

#[test]
fn a_re_run_cell_is_compared_column_by_column_with_run_js_book() {
    let (_d, a) = fixture("eq");
    cmd_ladder_tables(&a).unwrap();
    let eq = read_tsv(&a.out, "equality.tsv");
    assert_eq!(v(&eq[1][..5]), ["edge:0", "edge:5", "4", "4", "none"]);
    assert_eq!(v(&eq[2][..4]), ["edge:1", "edge:6", "4", "3"]);
    assert_eq!(eq[2][4], "net: 1 rows, max abs diff 1.00e0");
    assert_eq!(v(&eq[1][5..]), ["10.0000", "10.0000"]);
}

#[test]
fn the_dump_pass_counts_lots_per_rung_and_the_stop_exits() {
    let (_d, mut a) = fixture("fills");
    let head = "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n";
    let lot = |cell: u32, ph: u32, coin: &str, pos: u32, rung: u32, how: u32, usd: f64| {
        format!("{cell}\t{ph}\tj\t1\t{coin}\t{pos}\t1\t1\t{rung}\t0\t0\t0\t1\t1\t1\t0\t1\t{how}\t0\t{usd}\t0\t0\n")
    };
    let mut f = String::from(head);
    for ph in 0..2 {
        // position A: a centre exit and a stopped lot; position B: a centre exit
        f.push_str(&lot(1, ph, "AAA", 1, 0, 0, 10.0));
        f.push_str(&lot(1, ph, "AAA", 1, 1, 4, -30.0));
        f.push_str(&lot(1, ph, "BBB", 2, 0, 0, 5.0));
    }
    let dir = a.out.parent().unwrap().to_path_buf();
    write(&dir, "fills.tsv", &f);
    write(&dir, "speed-in.tsv", "stage\twall_s\tcpu_s\tthreads\tcells\tbase_wall_s\tbase_cells\nengine\t200\t1000\t8\t400\t162\t241\n");
    a.fills = Some(dir.join("fills.tsv"));
    a.speed_in = Some(dir.join("speed-in.tsv"));
    cmd_ladder_tables(&a).unwrap();
    let st = read_tsv(&a.out, "stops.tsv");
    let r = cell_of(&st, "1");
    assert_eq!(v(&r[1..8]), ["0.25", "2", "10", "0", "10", "0.1", "2"]);
    // per phase: 3 lots, 2 positions, net -15, how 0 twice, how 4 once; 1 position stopped (50 %), the stop lot -30, the stopped position -20
    assert_eq!(
        v(&r[8..]),
        [
            "3.0", "2.0", "-15.0", "2.0", "0.0", "0.0", "1.0", "0.0", "1.0", "50.00", "-30.0",
            "-20.0", "-30.00"
        ]
    );
    let fr = read_tsv(&a.out, "fills-rung.tsv");
    let r = cell_of(&fr, "1");
    assert_eq!(v(&r[8..11]), ["3.0", "2.0", "1.0"]);
    assert_eq!(r[11], "");
    // a ladder of at most 12 rungs keeps the 12 rung columns of every earlier run (9 leading columns + rung0 .. rung11)
    assert_eq!(fr[0].len(), 9 + 12);
    assert_eq!(fr[0].last().map(String::as_str), Some("rung11"));
    let ru = read_tsv(&a.out, "fills-rung-usd.tsv");
    assert_eq!(v(&cell_of(&ru, "1")[9..11]), ["15.0", "-30.0"]);
    // the speed: 400 cells in 200 s = 2 cells per second, 0.5 s per cell; the base 162 s / 241 cells = 0.6722 s per cell; 1000 cpu-s over 200 s x 8 threads = 62.5 %
    let sp = read_tsv(&a.out, "speed.tsv");
    assert_eq!(
        v(&sp[1]),
        ["engine", "200.0", "400", "2.000", "0.5000", "1000.0", "62.5", "0.6722", "0.74"]
    );
}

/// Run K: `lr` 0 is the stored list, so the lowest positive ratio is the edge of the geometric levels (not «interior»); every other axis keeps the plain rule.
#[test]
fn the_lowest_geometric_ratio_is_an_edge_not_interior() {
    let lr = [0.0, 1.25, 1.4, 1.6, 2.0];
    assert_eq!(edge_label(0.0, &lr, true), "low edge");
    assert!(edge_label(1.25, &lr, true).starts_with("low edge of the geometric levels"));
    assert_eq!(edge_label(1.4, &lr, true), "interior");
    assert_eq!(edge_label(2.0, &lr, true), "high edge");
    // an axis where 0 is a plain level: 0.1 is interior
    assert_eq!(edge_label(0.1, &[0.0, 0.1, 0.2], false), "interior");
    // the stop axis of the fixture: 0.2 the highest, 0.1 interior
    assert_eq!(
        edge_label(0.15, &[0.15, 0.2, 0.225, 0.25], false),
        "low edge"
    );
}

/// Run L: the references come from run K's scored file by cell id, the equality reads two reference runs, the top books are printed with and without the rejecting bars, the thesis label follows the best's `ls` / `lr`.
#[test]
fn run_l_reads_run_ks_rows_two_equalities_the_top_without_bars_and_the_thesis_label() {
    let (d, mut a) = fixture("runl");
    let head = "cell\tS\tband\tpeak_open_usd\tS_own\tls\tlr\n";
    // run K's best by S (cell 2874: S 5, ls 0.2, lr 1.5) and by S_own (cell 2901)
    write(
        &d,
        "cells-k-scored.tsv",
        &format!(
            "{head}2874\t5.0\t1.0\t9000\t5.5556\t0.2\t1.5\n2901\t4.0\t1.0\t4500\t8.8889\t0.3\t0\n"
        ),
    );
    a.run = "l".to_string();
    a.ref_scored = d.join("cells-k-scored.tsv");
    a.ref_best = "2874".to_string();
    a.ref_best2 = "2901".to_string();
    a.ref_edge2 = Some(d.join("jedge"));
    a.eq2 = "1=6".to_string();
    a.dump_top = 1;
    cmd_ladder_tables(&a).unwrap();
    // the scored file is named after the run
    assert!(a.out.join("cells-l-scored.tsv").exists());
    assert!(!a.out.join("cells-k-scored.tsv").exists());
    // two equalities: cells 0 and 1 against the first reference dir, cell 1 again against the second, named
    let eq = read_tsv(&a.out, "equality.tsv");
    assert_eq!(v(&eq[0][..3]), ["run_l_cell", "ref_run", "ref_cell"]);
    assert_eq!(v(&eq[1][..5]), ["edge:0", "run J", "edge:5", "4", "4"]);
    assert_eq!(v(&eq[2][..5]), ["edge:1", "run J", "edge:6", "4", "3"]);
    assert_eq!(v(&eq[3][..5]), ["edge:1", "run K", "edge:6", "4", "3"]);
    // S of the reference from its own book: cell 5 = rows [10, 20, 14, 30] -> 10.0
    assert_eq!(eq[1][7], "10.0000");
    // the top by S without the bars lists the cell that peaks above D0 (3) with the bar that rejects it; the one with the bars does not
    let all = read_tsv(&a.out, "top-s-all.tsv");
    let last = all[0].len() - 1;
    assert_eq!(all[0][last], "rejected_by");
    let c3 = cell_of(&all, "3");
    assert_eq!(c3[last], "(e)");
    assert_eq!(cell_of(&all, "1")[last], "none");
    assert!(read_tsv(&a.out, "top-s.tsv")
        .iter()
        .skip(1)
        .all(|r| r[1] != "3"));
    // the reference best is run K's 2874: S 5 against the best here (12): improves by 7 over the larger band 2; ls 0.25 is above 0.2 -> past the edge
    let rule = read_tsv(&a.out, "rule.tsv");
    let r2 = rule.iter().find(|r| r[0] == "rule_2").unwrap();
    assert_eq!(r2[2], "improves on run K's best");
    let th = rule.iter().find(|r| r[0] == "rule_5_thesis").unwrap();
    assert!(th[2].starts_with("KEEPS RISING"), "{th:?}");
    assert!(rule.iter().all(|r| r[0] != "rule_5"));
    assert!(rule
        .iter()
        .any(|r| r[0] == "rule_3_vs_run_Ks_best_by_S_own"));
    // the pair tables: ls x lr, the best S per pair among the eligible cells, "-" where none passes
    let p = read_tsv(&a.out, "pair-ls-lr.tsv");
    assert_eq!(p[0][0], "ls\\lr");
    assert!(a.out.join("pair-ls-lr-all.tsv").exists() && a.out.join("pair-lk-ln.tsv").exists());
    // the dump pass takes the cells below dump_first, the top 1 and the top 3 WITHOUT the bars (cell 3 is rejected by (e))
    let ids = std::fs::read_to_string(a.out.join("dump-ids.txt")).unwrap();
    assert_eq!(ids.split_whitespace().collect::<Vec<_>>(), ["0", "1", "3"]);
    // the centre row 0 is the equality control, not a cell of the grid: the stop-off level has the one cell 2 here (the run K reading counts cell 0 too: 2)
    let lv = read_tsv(&a.out, "levels.tsv");
    let off = lv.iter().find(|r| r[0] == "ihs" && r[1] == "0").unwrap();
    assert_eq!(off[2], "1");
    // a reference best above every cell here: the label turns
    write(
        &d,
        "cells-k-scored.tsv",
        &format!("{head}2874\t50.0\t1.0\t9000\t55.5556\t0.2\t1.5\n2901\t4.0\t1.0\t4500\t8.8889\t0.3\t0\n"),
    );
    cmd_ladder_tables(&a).unwrap();
    let rule = read_tsv(&a.out, "rule.tsv");
    let th = rule.iter().find(|r| r[0] == "rule_5_thesis").unwrap();
    assert!(th[2].starts_with("TURNS"), "{th:?}");
}

/// An axis the run does not vary (the stop of run L) is «not varied», not a «low edge».
#[test]
fn an_axis_with_one_level_is_not_varied() {
    let (_d, mut a) = fixture("onelevel");
    // drop the cells with a stop: read only cells 0 and 2 (stop off)
    let cells = std::fs::read_to_string(a.edge.join("cells.tsv")).unwrap();
    let keep: Vec<&str> = cells
        .lines()
        .enumerate()
        .filter(|(i, l)| *i == 0 || !l.contains("ihs="))
        .map(|(_, l)| l)
        .collect();
    std::fs::write(a.edge.join("cells.tsv"), keep.join("\n") + "\n").unwrap();
    a.eq = String::new();
    cmd_ladder_tables(&a).unwrap();
    let edges = read_tsv(&a.out, "edges.tsv");
    let ihs = edges.iter().find(|r| r[1] == "ihs").unwrap();
    assert_eq!(ihs[4], "not varied");
}

/// Run M: a lot at rung 14 (a ladder of 15 rungs) widens the rung columns to 15 and counts it; the columns of a run without such a lot stay 12.
#[test]
fn a_wide_ladder_widens_the_rung_columns_past_twelve() {
    let (_d, mut a) = fixture("fills-wide");
    let head = "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n";
    let lot = |rung: u32, usd: f64| {
        format!(
            "1\t0\tj\t1\tAAA\t{rung}\t1\t1\t{rung}\t0\t0\t0\t1\t1\t1\t0\t1\t0\t0\t{usd}\t0\t0\n"
        )
    };
    let mut f = String::from(head);
    f.push_str(&lot(0, 10.0));
    f.push_str(&lot(14, 7.0));
    let dir = a.out.parent().unwrap().to_path_buf();
    write(&dir, "fills.tsv", &f);
    a.fills = Some(dir.join("fills.tsv"));
    cmd_ladder_tables(&a).unwrap();
    let fr = read_tsv(&a.out, "fills-rung.tsv");
    assert_eq!(fr[0].len(), 9 + 15);
    assert_eq!(fr[0].last().map(String::as_str), Some("rung14"));
    let r = cell_of(&fr, "1");
    assert_eq!((r[9].as_str(), r[23].as_str()), ("1.0", "1.0"));
    assert_eq!(r[10], "0.0", "an unused rung below the widest is a zero");
    let ru = read_tsv(&a.out, "fills-rung-usd.tsv");
    assert_eq!(cell_of(&ru, "1")[23], "7.0");
}
