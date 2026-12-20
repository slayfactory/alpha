//! Unit tests of the window counts (`alpha::wickwin::counts`, TK-1125 open windows): a hand-made open table, the cells of the month table, the coin table and the check against a default build.

use super::counts::{run, CountOpts};
use super::run::epoch_day;
use super::tests::tmp;
use std::fs;
use std::path::{Path, PathBuf};

const DAY: i64 = 86_400_000;

fn ms(date: &str) -> i64 {
    epoch_day(date).unwrap() * DAY
}

/// One row of an open `windows.tsv`: w coin fam id D wend status nk t_first t_last nw nb_run nw_run selmask sel_nolist sel_top20 sel_top40.
fn open_row(
    w: usize,
    coin: usize,
    fam: u8,
    d: i64,
    st: i32,
    nk: usize,
    nw: usize,
    nb: usize,
    sel: u16,
) -> String {
    format!(
        "{w}\t{coin}\t{fam}\t{w}\t{d}\t{}\t{st}\t{nk}\tnan\tnan\t{nw}\t{nb}\t9\t{sel}\t{}\t{}\t{}\n",
        d + 3_600_000,
        sel & 1,
        (sel >> 1) & 1,
        (sel >> 9) & 1
    )
}

const OPEN_HEAD: &str = "w\tcoin\tfam\tid\tD\twend\tstatus\tnk\tt_first\tt_last\tnw\tnb_run\tnw_run\tselmask\tsel_nolist\tsel_top20\tsel_top40\n";

/// (a .. i) the rows described in the test below; returns the build directory.
fn open_build(tag: &str) -> (PathBuf, PathBuf) {
    let d = tmp(tag);
    let (wins, inp) = (d.join("wins"), d.join("in"));
    fs::create_dir_all(&wins).unwrap();
    fs::create_dir_all(&inp).unwrap();
    fs::write(inp.join("syms.txt"), "AAA\nBBB\nCCC\n").unwrap();
    let mut t = String::from(OPEN_HEAD);
    t += &open_row(0, 0, 1, ms("2026-10-05"), 0, 7, 9, 10, 3); // a: kept by the stored rules
    t += &open_row(1, 0, 1, ms("2026-10-06"), 0, 7, 9, 10, 1); // b: the top-20 selector does not arm
    t += &open_row(2, 1, 1, ms("2026-10-07"), 0, 3, 3, 4, 3); // c: 3 known bursts, coin under 6 bursts
    t += &open_row(3, 1, 1, ms("2026-11-02"), -1, 1, 1, 4, 3); // d: no ladder
    t += &open_row(4, 1, 1, ms("2026-11-03"), 0, 5, 6, 4, 513); // e: top 40 and no list arm, top 20 does not
    t += &open_row(5, 0, 1, ms("2026-09-30"), 0, 6, 9, 10, 3); // f: before the range
    t += &open_row(6, 0, 1, ms("2026-12-18") + 23 * 3_600_000, 1, 8, 9, 10, 3); // g: no tape, last day of the range
    t += &open_row(7, 0, 0, ms("2026-10-05"), 0, 4, 9, 10, 0); // h: a burst window, not counted
    t += &open_row(8, 2, 1, ms("2026-12-19"), 0, 9, 9, 3, 3); // i: after the range
    fs::write(wins.join("windows.tsv"), t).unwrap();
    (d, wins)
}

fn opts(d: &Path, wins: &Path, base: Option<PathBuf>) -> CountOpts {
    CountOpts {
        wins: wins.to_path_buf(),
        inputs: d.join("in"),
        out: d.join("out"),
        from_ms: ms("2026-10-01"),
        to_ms: ms("2026-12-18") + DAY,
        base,
    }
}

fn cell(d: &Path, month: &str, kind: &str, known: &str) -> String {
    let t = fs::read_to_string(d.join("out/counts-month.tsv")).unwrap();
    let pre = format!("{month}\t{kind}\t{known}\t");
    t.lines()
        .find_map(|l| l.strip_prefix(&pre))
        .unwrap_or_else(|| panic!("no row {pre}"))
        .to_string()
}

#[test]
fn the_month_table_counts_the_armed_windows_by_known_bursts_and_by_selector() {
    let (d, wins) = open_build("counts-month");
    let text = run(&opts(&d, &wins, None)).unwrap();
    // columns: rows, no ladder, no selector, no tape, short, buffer, run, run top-20, run not top-20, run top-40, run no-list, run coin >= 6, run coin < 6, kept by the stored rules
    // October, 6+ known bursts: a, b (both run, a in the top 20, b not; both coins with 10 bursts; a is kept)
    assert_eq!(
        cell(&d, "2026-10", "bursts", "6+"),
        "2\t0\t0\t0\t0\t0\t2\t1\t1\t0\t2\t2\t0\t1"
    );
    // October, 3 known: c (runs, top 20, the coin has 4 bursts), by wicks the same window is in class 3 too
    assert_eq!(
        cell(&d, "2026-10", "bursts", "3"),
        "1\t0\t0\t0\t0\t0\t1\t1\t0\t0\t1\t0\t1\t0"
    );
    assert_eq!(
        cell(&d, "2026-10", "wicks", "3"),
        "1\t0\t0\t0\t0\t0\t1\t1\t0\t0\t1\t0\t1\t0"
    );
    assert_eq!(
        cell(&d, "2026-10", "wicks", "6+"),
        "2\t0\t0\t0\t0\t0\t2\t1\t1\t0\t2\t2\t0\t1"
    );
    // November: d has no ladder (1 known), e runs with 5 known and is outside the top 20 but inside the top 40 and the no-list selector
    assert_eq!(
        cell(&d, "2026-11", "bursts", "1"),
        "1\t1\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0"
    );
    assert_eq!(
        cell(&d, "2026-11", "bursts", "5"),
        "1\t0\t0\t0\t0\t0\t1\t0\t1\t1\t1\t0\t1\t0"
    );
    // December 1 - 18: g has no tape; f (30.09) and i (19.12) are outside the range
    assert_eq!(
        cell(&d, "2026-12", "bursts", "6+"),
        "1\t0\t0\t1\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0"
    );
    assert_eq!(
        cell(&d, "all", "bursts", "6+"),
        "3\t0\t0\t1\t0\t0\t2\t1\t1\t0\t2\t2\t0\t1"
    );
    assert!(!fs::read_to_string(d.join("out/counts-month.tsv"))
        .unwrap()
        .contains("2026-09"));
    // the head: 3 coins in the table, one with 6 or more bursts; two coins have a window that runs, one of them under 6 bursts (c, e: 2 windows, none with 6 known)
    assert!(text.contains("coins in the open build 3 "), "{text}");
    assert!(text.contains("(the stored C1) 1;"), "{text}");
    assert!(text.contains("starting in the range 2, of them with < 6 bursts over the run (added by dropping C1) 1 holding 2 runnable windows, 0 of them"), "{text}");
    // the three rules in every combination (windows that run: a, b, c, e; a and b + c in October, e in November): D7 off keeps a, b; C1 off alone adds nothing; D4 off alone adds c only if its coin had 6 bursts (it had 4)
    let r = fs::read_to_string(d.join("out/counts-rules.tsv")).unwrap();
    let want = "rules_off\t2026-10\t2026-11\t2026-12\tall\tcoins\n\
none off (the stored rules)\t1\t0\t0\t1\t1\n\
D7 off\t2\t0\t0\t2\t1\n\
C1 off\t1\t0\t0\t1\t1\n\
D4 off\t1\t0\t0\t1\t1\n\
D7 + C1 off\t2\t0\t0\t2\t1\n\
D7 + D4 off\t2\t0\t0\t2\t1\n\
C1 + D4 off\t2\t0\t0\t2\t2\n\
D7 + C1 + D4 off (open)\t3\t1\t0\t4\t2\n";
    assert_eq!(r, want);
    // the coin buckets: coin 1 (4 bursts) has two windows that run, coin 0 (10 bursts) two, one kept
    assert!(text.contains("| 4 | 1 | 1 | 2 | 1 | 0 |"), "{text}");
    assert!(text.contains("| 10 - 19 | 1 | 1 | 2 | 1 | 1 |"), "{text}");
    // the coin table
    let c = fs::read_to_string(d.join("out/counts-coin.tsv")).unwrap();
    let line = c.lines().find(|l| l.starts_with("1\tBBB\t")).unwrap();
    // coin 1: 4 bursts, 9 wicks, C1 no, 3 rows (c, d, e), 2 run; by known bursts 3 and 5; top 20 once, not once, none kept; by month 1 and 1 and 0
    assert!(
        line.starts_with("1\tBBB\t4\t9\t0\t3\t2\t0\t0\t0\t1\t0\t1\t0\t"),
        "{line}"
    );
    assert!(line.ends_with("\t1\t1\t0\t1\t1\t0"), "{line}");
    let _ = fs::remove_dir_all(&d);
}

/// frozen.tsv / skipped.tsv rows: (w, coin, D, vf or why, nk, selmask)
fn sets_file(path: &Path, why: bool, rows: &[(usize, usize, i64, i64, usize, Option<u16>)]) {
    let with_sel = rows.iter().any(|r| r.5.is_some());
    let mut t = format!(
        "w\tcoin\tD\twend\t{}\tnk{}{}\n",
        "vf",
        if why { "\twhy" } else { "" },
        if with_sel { "\tselmask" } else { "" }
    );
    for &(w, coin, d, lab, nk, sel) in rows {
        t += &format!(
            "{w}\t{coin}\t{d}\t{}\t{}\t{nk}",
            d + 3_600_000,
            if why { 0 } else { lab }
        );
        if why {
            t += &format!("\t{lab}");
        }
        if let Some(s) = sel {
            t += &format!("\t{s}");
        }
        t += "\n";
    }
    fs::write(path, t).unwrap();
}

#[test]
fn the_open_table_reduced_by_the_stored_rules_is_checked_against_a_default_build() {
    let (d, wins) = open_build("counts-base");
    let (oct5, oct6, sep30) = (ms("2026-10-05"), ms("2026-10-06"), ms("2026-09-30"));
    let (oct7, nov3) = (ms("2026-10-07"), ms("2026-11-03"));
    // the open frozen / skipped sets: a (frozen, variant 2), f (frozen, variant 1), c (frozen), b (skipped, stood aside), e (skipped, not decided); `selmask` as the last column
    sets_file(
        &wins.join("frozen.tsv"),
        false,
        &[
            (0, 0, oct5, 2, 7, Some(3)),
            (5, 0, sep30, 1, 6, Some(3)),
            (2, 1, oct7, 0, 3, Some(3)),
        ],
    );
    sets_file(
        &wins.join("skipped.tsv"),
        true,
        &[(1, 0, oct6, 0, 7, Some(1)), (4, 1, nov3, 1, 5, Some(513))],
    );
    // the default build of the same inputs: the armed rows with 6 known bursts of a coin with 6 bursts (a, b, f, g), its frozen set (a, f) and an empty skipped set
    let base = d.join("base");
    fs::create_dir_all(&base).unwrap();
    let mut t = String::from("w\tcoin\tfam\tid\tD\twend\tstatus\tnk\tt_first\tt_last\n");
    for (w, (d0, st)) in [
        (oct5, 0),
        (oct6, 0),
        (sep30, 0),
        (ms("2026-12-18") + 23 * 3_600_000, 1),
    ]
    .into_iter()
    .enumerate()
    {
        t += &format!(
            "{w}\t0\t1\t{w}\t{d0}\t{}\t{st}\t7\tnan\tnan\n",
            d0 + 3_600_000
        );
    }
    fs::write(base.join("windows.tsv"), t).unwrap();
    sets_file(
        &base.join("frozen.tsv"),
        false,
        &[(0, 0, oct5, 2, 7, None), (5, 0, sep30, 1, 6, None)],
    );
    sets_file(&base.join("skipped.tsv"), true, &[]);
    let text = run(&opts(&d, &wins, Some(base.clone()))).unwrap();
    assert!(
        text.contains("armed rows open→(nk>=6, coin>=6 bursts) 4 vs base 4: EQUAL"),
        "{text}"
    );
    assert!(
        text.contains("frozen+skipped open→(top20, nk>=6, coin>=6) 2 vs base 2: EQUAL"),
        "{text}"
    );
    // a base that differs in one decision is reported
    sets_file(
        &base.join("frozen.tsv"),
        false,
        &[(0, 0, oct5, 2, 7, None), (5, 0, sep30, 3, 6, None)],
    );
    let text = run(&opts(&d, &wins, Some(base))).unwrap();
    assert!(text.contains("vs base 2: DIFFER"), "{text}");
    // a table without the open columns is refused
    let plain = d.join("plain");
    fs::create_dir_all(&plain).unwrap();
    fs::write(
        plain.join("windows.tsv"),
        "w\tcoin\tfam\tid\tD\twend\tstatus\tnk\tt_first\tt_last\n",
    )
    .unwrap();
    assert!(run(&opts(&d, &plain, None)).is_err());
    let _ = fs::remove_dir_all(&d);
}
