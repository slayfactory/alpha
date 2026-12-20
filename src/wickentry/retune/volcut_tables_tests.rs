//! Tests of the last reducers moved from Python (`volcut_tables.rs`): the median over the 4 phases, Python's `min` / `max` rule for an unknown value, the share of D0, tables 1 and 3 of a small scan, the same
//! tables of the committed scan against the committed files, the cell files (ids, the dedupe, the counts) and the bounds of a month. The expected strings are what the Python scripts print for the same input.

use super::volcut::Tsv;
use super::volcut_tables::{
    build_cells, cmd_cells, cmd_natr_tables, med_known, month_ms, pct_of_d0, py_max, py_min,
    read_base, set_token, table1, table3, CellsArgs, TablesArgs,
};
use std::path::PathBuf;

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("volcut-tables-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn median_of_four_phases_is_the_mean_of_the_middle_two() {
    assert_eq!(med_known(&[4.0, 1.0, 3.0, 2.0]), 2.5);
    assert_eq!(med_known(&[10.0, 30.0, 20.0, 40.0]), 25.0);
    // an odd count: the middle item; a repeated value
    assert_eq!(med_known(&[5.0, 1.0, 9.0]), 5.0);
    assert_eq!(med_known(&[7.0, 7.0, 7.0, 7.0]), 7.0);
    // the unknown phases are dropped before the median, as the script's `med` does
    assert_eq!(med_known(&[f64::NAN, 8.0, 2.0, f64::NAN]), 5.0);
    assert_eq!(med_known(&[f64::NAN, 3.0]), 3.0);
    // nothing known: unknown
    assert!(med_known(&[f64::NAN, f64::NAN]).is_nan());
    assert!(med_known(&[]).is_nan());
}

#[test]
fn min_and_max_follow_pythons_rule_for_an_unknown_value() {
    let v = [3.0, -1.5, 8.25, 0.0];
    assert_eq!(py_min(&v), -1.5);
    assert_eq!(py_max(&v), 8.25);
    assert_eq!(py_min(&[2.0]), 2.0);
    assert_eq!(py_max(&[2.0]), 2.0);
    // an unknown value that comes later never wins; one that comes first stays
    assert_eq!(py_min(&[4.0, f64::NAN, 1.0]), 1.0);
    assert_eq!(py_max(&[4.0, f64::NAN, 9.0]), 9.0);
    assert!(py_min(&[f64::NAN, 1.0, 2.0]).is_nan());
    assert!(py_max(&[f64::NAN, 1.0, 2.0]).is_nan());
    assert!(py_min(&[]).is_nan());
    assert!(py_max(&[]).is_nan());
}

#[test]
fn the_share_of_d0_divides_first_and_then_scales() {
    assert_eq!(pct_of_d0(10_000.0), 100.0);
    assert_eq!(pct_of_d0(250.0), 2.5);
    assert_eq!(pct_of_d0(-1_250.0), -12.5);
    assert_eq!(pct_of_d0(0.0), 0.0);
    // the script's order `x / D0 * 100` (not `x * 100 / D0`): the two differ in the last bit for some x
    for x in [1.0, 3.0, 7.0, 123.456, 9_999.99] {
        assert_eq!(pct_of_d0(x).to_bits(), (x / 10_000.0 * 100.0).to_bits());
    }
    assert!(pct_of_d0(f64::NAN).is_nan());
}

/// A detail file with the four phases of one form and month: the columns of table 1.
fn detail_file(dir: &std::path::Path, name: &str, s: [&str; 4]) -> Tsv {
    let mut t = String::from("# a comment line\ncentre\tform\tmonth\tphase\tkept_n\tthrown_n\tkept_net\tthrown_net\tkept_wr\tthrown_wr\tdd_whole\tdd_kept\tS_per30d\n");
    let kept_n = ["10", "12", "15", "20"];
    let kept_net = ["-100.0", "200.5", "300.0", "100.0"];
    for (ph, ((n, net), sv)) in kept_n.iter().zip(kept_net).zip(s).enumerate() {
        t.push_str(&format!(
            "hbest\t>1\t2026-10\t{ph}\t{n}\t5\t{net}\t-40.0\t55.5\t40.0\t-800\t-300\t{sv}\n"
        ));
    }
    // a month with no row for the form is skipped; another centre sorts after
    t.push_str("zz\t>1\t2026-11\t0\t1\t2\t3.0\t4.0\t50.0\t60.0\t-1\t-2\t100.0\n");
    let p = dir.join(name);
    std::fs::write(&p, t).unwrap();
    Tsv::read(&p).unwrap()
}

#[test]
fn table1_prints_the_median_phase_and_the_lowest_and_highest() {
    let dir = tmp("t1");
    let det = detail_file(&dir, "forms-detail-x.tsv", ["100", "-50", "250", "300"]);
    let md = table1("x", &det).unwrap();
    assert_eq!(
        md.first().unwrap(),
        "## Table 1, class x: his edges 0.5 / 1 / 1.5 / 2 % of the price (NATR3 at the first fill)\n"
    );
    assert!(md.contains(&"\n### centre hbest, class x\n".to_string()));
    assert!(md.contains(&"\n### centre zz, class x\n".to_string()));
    // kept_n 10 12 15 20 -> 13.5 -> "14" (round half to even like Python's `.0f`); thrown 5; net 100, 200.5, 300, 100 -> median 150.25 -> "150";
    // S in % of D0: 1.00, -0.50, 2.50, 3.00 -> median 1.75 (low -0.50, high 3.00)
    let line =
        "| >1 | Oct | 14 / 5 | 150 / -40 | 55.5 / 40.0 | -800 / -300 | 1.75 (-0.50 .. 3.00) |";
    assert!(md.contains(&line.to_string()), "{md:#?}");
    // the other form of the centre has no rows: no line
    assert!(!md.iter().any(|l| l.starts_with("| >0.5 |")));
    // one phase: the median, the lowest and the highest are that phase
    assert!(md.contains(
        &"| >1 | Nov | 1 / 2 | 3 / 4 | 50.0 / 60.0 | -1 / -2 | 1.00 (1.00 .. 1.00) |".to_string()
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn table1_keeps_an_unknown_phase_out_of_the_median() {
    let dir = tmp("t1n");
    let det = detail_file(&dir, "forms-detail-x.tsv", ["100", "nan", "300", "500"]);
    let md = table1("x", &det).unwrap();
    // S: 1.00, unknown, 3.00, 5.00 -> median 3.00; Python's min keeps the first known item, the unknown one never wins
    let line =
        "| >1 | Oct | 14 / 5 | 150 / -40 | 55.5 / 40.0 | -800 / -300 | 3.00 (1.00 .. 5.00) |";
    assert!(md.contains(&line.to_string()), "{md:#?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn table3_converts_z_to_percent_of_d0_and_keeps_the_text_columns() {
    let dir = tmp("t3");
    let head = "centre\tform\tz_ph0\tz_ph1\tz_ph2\tz_ph3\tz_med\tzp_med\tbeat_z_of\tbeat_zp_of\tnbr_min_z\ta\tb\tc\td\te\tf\tlabel_loss\tlabel_dd";
    let mut t = format!("{head}\n");
    t.push_str("1000\t>1\t100\t-50\t250\t300\t175\t0.123456\t980\t990\t-25\tY\tY\tN\tY\tY\t-\tworks better at >1\t-\n");
    t.push_str("1000\t<2\tnan\t0\t0\t0\t0\t0\t10\t20\t0\tN\tN\tN\tN\tN\t-\t-\t-\n");
    t.push_str("2000\t>1\t0\t0\t0\t0\t0\t0\t1\t2\t0\tN\tN\tN\tN\tN\t-\t-\t-\n");
    let p = dir.join("forms-x.tsv");
    std::fs::write(&p, t).unwrap();
    let md = table3("x", &Tsv::read(&p).unwrap()).unwrap();
    assert!(md.contains(&"\n### centre 1000, class x\n".to_string()));
    assert!(md.contains(&"\n### centre 2000, class x\n".to_string()));
    // 100 / 10000 * 100 = 1.00; -50 -> -0.50; the unknown phase is empty; z_med 175 -> 1.75; z' median is printed as it is (0.12); the optional ruler column is empty here
    let a = "| >1 | 1.00 / -0.50 / 2.50 / 3.00 | 1.75 | 0.12 | 980 / 990 | -0.25 | Y Y N Y Y - | works better at >1 | - |  |";
    assert!(md.contains(&a.to_string()), "{md:#?}");
    let b =
        "| <2 |  / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | 10 / 20 | 0.00 | N N N N N - | - | - |  |";
    assert!(md.contains(&b.to_string()), "{md:#?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The committed scan of the study and the committed tables written from it (the files of the working copy may end their lines with CRLF; the committed text is LF).
#[test]
fn natr_tables_of_the_committed_scan_equal_the_committed_files() {
    let root = std::path::Path::new("kb/task/TK-1125/retune/result/vol-cut");
    let out = tmp("committed");
    let classes: Vec<String> = ["i", "open", "ii", "iii", "iv"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    cmd_natr_tables(&TablesArgs {
        scan: root.join("scan"),
        out: out.clone(),
        classes: classes.clone(),
    })
    .unwrap();
    let mut equal = 0;
    for cls in &classes {
        for t in ["table1", "table3"] {
            let name = format!("{t}-{cls}.md");
            let got = std::fs::read_to_string(out.join(&name)).unwrap();
            let want = std::fs::read_to_string(root.join("tables-natr").join(&name))
                .unwrap()
                .replace("\r\n", "\n");
            assert_eq!(got, want, "{name}");
            equal += 1;
        }
    }
    assert_eq!(equal, 10, "{equal} of 10 tables equal the committed files");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn an_empty_class_list_means_the_five_classes_and_a_missing_class_is_skipped() {
    let dir = tmp("classes");
    let scan = dir.join("scan");
    std::fs::create_dir_all(&scan).unwrap();
    let out = dir.join("out");
    cmd_natr_tables(&TablesArgs {
        scan: scan.clone(),
        out: out.clone(),
        classes: vec![],
    })
    .unwrap();
    assert!(out.is_dir());
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_token_is_set_only_when_it_stands_once() {
    let base = "a=1;topn=30;rg=1.5;sf=0.0002;z=9";
    assert_eq!(
        set_token(base, "topn", "5").unwrap(),
        "a=1;topn=5;rg=1.5;sf=0.0002;z=9"
    );
    assert_eq!(
        set_token(base, "sf", "0.0001").unwrap(),
        "a=1;topn=30;rg=1.5;sf=0.0001;z=9"
    );
    // `rg=` is not matched by a longer key that starts with it
    assert_eq!(set_token("rgx=2;rg=1", "rg", "0").unwrap(), "rgx=2;rg=0");
    assert!(set_token(base, "nope", "1").is_err());
    assert!(set_token("topn=1;topn=2", "topn", "5").is_err());
}

const BASE_A: &str = "x=1;topn=30;rg=1.5;sf=0.0002";
const BASE_B: &str = "x=2;topn=10;rg=0;sf=0.0004";

#[test]
fn cell_ids_follow_the_slot_and_level_and_equal_bases_point_to_the_earlier_cell() {
    let centres = [
        (
            "hbest".to_string(),
            BASE_A.to_string(),
            "f.tsv:2".to_string(),
        ),
        (
            "hr7".to_string(),
            BASE_B.to_string(),
            "f.tsv:18".to_string(),
        ),
    ];
    let c = build_cells(&centres).unwrap();
    // label: the centres as they are, cells 1000 and 2000
    assert_eq!(
        c.label,
        [
            (1000, "label:hbest".to_string(), BASE_A.to_string()),
            (2000, "label:hr7".to_string(), BASE_B.to_string()),
        ]
    );
    let find = |cid: u32| c.prof.iter().find(|r| r.0 == cid).map(|r| r.2.clone());
    // S-A (slot 1) level 5 (j = 0): 1000 + 10 + 0 + 1; S-A level 1000 (j = 8): 1000 + 10 + 8 + 1
    assert_eq!(find(1011).unwrap(), "x=1;topn=5;rg=1.5;sf=0.0002");
    assert_eq!(find(1019).unwrap(), "x=1;topn=1000;rg=1.5;sf=0.0002");
    // S-B (slot 2) level 0 (j = 0): 1000 + 20 + 1; S-K5 (slot 3) level 0.0001 (j = 0): 1000 + 30 + 1
    assert_eq!(find(1021).unwrap(), "x=1;topn=30;rg=0;sf=0.0002");
    assert_eq!(find(1031).unwrap(), "x=1;topn=30;rg=1.5;sf=0.0001");
    // the level equal to the centre (topn 30, rg 1.5, sf 0.0002) is not run twice: it points to the centre's cell
    let lv = |cen: &str, ax: &str, l: &str| {
        c.levels
            .iter()
            .find(|x| x.centre == cen && x.axis == ax && x.level == l)
            .unwrap()
    };
    assert_eq!(lv("hbest", "S-A", "30").cell, 1000);
    assert_eq!(lv("hbest", "S-A", "30").note, "same base as cell 1000");
    assert_eq!(lv("hbest", "S-B", "1.5").cell, 1000);
    assert_eq!(lv("hbest", "S-K5", "0.0002").cell, 1000);
    assert_eq!(lv("hbest", "S-A", "5").cell, 1011);
    assert_eq!(lv("hbest", "S-A", "5").note, "");
    assert_eq!(lv("hbest", "centre", "-").note, "f.tsv:2");
    // hr7's level topn=10 is its own centre
    assert_eq!(lv("hr7", "S-A", "10").cell, 2000);
    // the second centre's level 5 is its own cell (the bases of the two centres differ in `x=`)
    assert_eq!(lv("hr7", "S-A", "5").cell, 2011);
    // counts: 2 centres, each (9 + 9 + 4) levels minus the ones equal to the centre: A has 3, B has 3 -> 2 + 2 * (22 - 3) profile rows
    assert_eq!(c.prof.len(), 2 + 2 * 19);
    assert_eq!(
        c.trials,
        "profile rows 40; distinct base strings 40; new against the three centres 38; label rows 2\n"
    );
}

#[test]
fn identical_bases_of_two_centres_keep_the_later_cell_as_the_pointer() {
    let centres = [
        ("a".to_string(), BASE_A.to_string(), "f:1".to_string()),
        ("b".to_string(), BASE_A.to_string(), "f:1".to_string()),
    ];
    let c = build_cells(&centres).unwrap();
    // the second centre's own base was seen as cell 1000, and the dict then holds 2000 for it (the script's overwrite): its levels equal to the base point to 2000
    let l = c
        .levels
        .iter()
        .find(|x| x.centre == "b" && x.axis == "S-A" && x.level == "30")
        .unwrap();
    assert_eq!(l.cell, 2000);
    // the profile rows keep both centres' rows 1000 and 2000, and the levels of `b` that equal a level of `a` point to a's cell
    let l2 = c
        .levels
        .iter()
        .find(|x| x.centre == "b" && x.axis == "S-A" && x.level == "5")
        .unwrap();
    assert_eq!(l2.cell, 1011);
}

#[test]
fn the_cell_files_are_written_with_the_scripts_headers_and_lines() {
    let dir = tmp("cells");
    let src = dir.join("cells-in.tsv");
    std::fs::write(
        &src,
        format!("# header comment\ncell\tgroup\tbase\n1\tg\t{BASE_B}\n2\tg\t{BASE_A}\n\n18\tg\t{BASE_B}\n"),
    )
    .unwrap();
    assert_eq!(read_base(&src, 2).unwrap(), BASE_A);
    assert_eq!(read_base(&src, 18).unwrap(), BASE_B);
    assert!(read_base(&src, 99).is_err());
    let out = dir.join("out");
    let p = src.display();
    cmd_cells(&CellsArgs {
        out: out.clone(),
        centres: vec![format!("hbest={p}:2"), format!("hr7={p}:18")],
    })
    .unwrap();
    let label = std::fs::read_to_string(out.join("cells-label.tsv")).unwrap();
    assert_eq!(
        label,
        format!("cell\tgroup\tbase\n1000\tlabel:hbest\t{BASE_A}\n2000\tlabel:hr7\t{BASE_B}\n")
    );
    let prof = std::fs::read_to_string(out.join("cells-prof.tsv")).unwrap();
    assert!(prof.starts_with(&format!(
        "cell\tgroup\tbase\n1000\tprof:hbest\t{BASE_A}\n1011\tprof:hbest:S-A\tx=1;topn=5;"
    )));
    let levels = std::fs::read_to_string(out.join("levels.tsv")).unwrap();
    assert!(levels.starts_with(&format!(
        "centre\taxis\tlevel\tcell\tnote\nhbest\tcentre\t-\t1000\t{p}:2\nhbest\tS-A\t5\t1011\t\n"
    )));
    assert!(levels.contains("hbest\tS-A\t30\t1000\tsame base as cell 1000\n"));
    let trials = std::fs::read_to_string(out.join("trials.txt")).unwrap();
    assert!(trials.starts_with("profile rows 40; distinct base strings 40; new against the three centres 38; label rows 2\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn month_bounds_roll_the_year_over_in_december() {
    // 2026-01-01 00:00 UTC = 1 767 225 600 s; October starts 273 days later
    assert_eq!(
        month_ms("2026-10").unwrap(),
        (1_790_812_800_000, 1_793_491_200_000)
    );
    assert_eq!(
        month_ms("2026-11").unwrap(),
        (1_793_491_200_000, 1_796_083_200_000)
    );
    assert_eq!(
        month_ms("2026-12").unwrap(),
        (1_796_083_200_000, 1_798_761_600_000)
    );
    // a leap February is 29 days
    assert_eq!(
        month_ms("2028-02").unwrap().1 - month_ms("2028-02").unwrap().0,
        29 * 86_400_000
    );
    assert_eq!(
        month_ms("2026-02").unwrap().1 - month_ms("2026-02").unwrap().0,
        28 * 86_400_000
    );
    assert!(month_ms("2026-13").is_err());
    assert!(month_ms("2026").is_err());
    assert!(month_ms("2026-00").is_err());
}

/// The three centres of the study from the committed cell files (run H's `cells-joint.tsv`, the control cells): the four files are the committed ones (the three cell files hash to `cells.sha256` of the study; the
/// `levels.tsv` names the server paths the study ran with).
#[test]
fn cell_files_of_the_committed_inputs_equal_the_committed_files() {
    let root = std::path::Path::new("kb/task/TK-1125/retune/result/vol-cut");
    let h = "kb/task/TK-1125/retune/result/run-h/cells-joint.tsv";
    let c = "kb/task/TK-1125/retune/drops-ctrl/cells.tsv";
    let out = tmp("cells-committed");
    cmd_cells(&CellsArgs {
        out: out.clone(),
        centres: vec![
            format!("hbest={h}:2"),
            format!("hr7={h}:18"),
            format!("ctrl1={c}:1"),
        ],
    })
    .unwrap();
    let mut equal = 0;
    for name in [
        "cells-label.tsv",
        "cells-prof.tsv",
        "levels.tsv",
        "trials.txt",
    ] {
        let got = std::fs::read_to_string(out.join(name))
            .unwrap()
            .replace(h, "/data/tk1125/retune-h/cells-joint.tsv")
            .replace(c, "/data/tk1125/retune/ctrl/cells.tsv");
        let want = std::fs::read_to_string(root.join(name))
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(got, want, "{name}");
        equal += 1;
    }
    assert_eq!(
        equal, 4,
        "{equal} of 4 cell files equal the committed files"
    );
    let _ = std::fs::remove_dir_all(&out);
}
