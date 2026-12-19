//! Tests of `percoin`: the S counts of a part joined to its fills by occurrence (a dropped row, how 3, a key whose rows and fills differ in number), the same-price pairs, the blind check over synthetic counts, the manifest.

use super::io::write_f64;
use super::percoin::{
    blind_report, blind_rows, coin_table, entry_counts, is_pickable, median_of, part,
    pick_parts_needed, pooled_median, read_manifest, s_counts, step0_report, BlindParams, Counts,
    MonthIn, PartIn, PartOut,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A fill of a synthetic fills file: coin id and symbol, D, src, ie, side, entry time, price, exit time of the entry engine.
struct F(u32, &'static str, f64, f64, usize, f64, i64, f64, i64);

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wickwalk-percoin-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn write_fills(path: &Path, fills: &[F], with_t0: bool) {
    let mut s = String::from("#meta phase=0 ms0=0 ms1=1 off=0 lad=1,2 base=r3\n");
    s.push_str("coin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap");
    s.push_str(if with_t0 { "\tt_out0\n" } else { "\n" });
    for f in fills {
        s.push_str(&format!(
            "{}\t{}\t{}\t0\t{}\t0\t{}\t{}\t{}\t{}\t1\t1\t1\t1\t0\t0\t500",
            f.0, f.1, f.2, f.3, f.5, f.4, f.6, f.7
        ));
        s.push_str(&if with_t0 {
            format!("\t{}\n", f.8)
        } else {
            "\n".into()
        });
    }
    fs::write(path, s).unwrap();
}

/// A row of the walk: cell, coin, D, src, ie, kx, t_out, p_out, how, net, mfe, mae, cut.
fn row(cell: f64, coin: f64, d: f64, src: f64, ie: f64, t_out: f64, how: f64) -> Vec<f64> {
    vec![
        cell, coin, d, src, ie, 0.0, t_out, 1.0, how, 0.0, 0.0, 0.0, 0.0,
    ]
}

fn write_run(d: &Path, rows: &[Vec<f64>]) {
    fs::write(d.join("cells.txt"), "ctrl-live\nS\n").unwrap();
    write_f64(&d.join("rows.f64"), rows).unwrap();
}

fn part_in(name: &str, fills: &[F], rows: &[Vec<f64>], with_t0: bool) -> PartIn {
    let d = dir(name);
    let fp = d.join("fills.tsv");
    write_fills(&fp, fills, with_t0);
    write_run(&d, rows);
    PartIn {
        tag: name.to_string(),
        fills: fp,
        dir: Some(d),
    }
}

/// Coin 1: one stack of two rungs at one print (same key), one stack dropped by the ladder-off, coin 2: one stack closed at the end of the tape.
fn basic_fills() -> Vec<F> {
    vec![
        F(1, "AAAUSDT", 10.0, 0.0, 0, 1.0, 1000, 5.0, 9000),
        F(1, "AAAUSDT", 10.0, 0.0, 0, 1.0, 1000, 5.5, 9000), // the second rung of the stack: the same key, a deeper price
        F(1, "AAAUSDT", 10.0, 0.0, 1, 1.0, 2000, 6.0, 9000),
        F(2, "BBBUSDT", 11.0, 0.0, 0, -1.0, 3000, 7.0, 9000),
    ]
}

fn basic_rows() -> Vec<Vec<f64>> {
    vec![
        row(0.0, 1.0, 10.0, 0.0, 0.0, 4000.0, 0.0),
        row(0.0, 1.0, 10.0, 0.0, 0.0, 4000.0, 0.0),
        row(0.0, 1.0, 10.0, 0.0, 1.0, 4000.0, 0.0),
        row(0.0, 2.0, 11.0, 0.0, 0.0, 4000.0, 0.0),
        row(1.0, 1.0, 10.0, 0.0, 0.0, 4000.0, 0.0),
        row(1.0, 1.0, 10.0, 0.0, 0.0, 4100.0, 1.0),
        row(1.0, 1.0, 10.0, 0.0, 1.0, 4000.0, -1.0),
        row(1.0, 2.0, 11.0, 0.0, 0.0, 4000.0, 3.0),
    ]
}

#[test]
fn median_of_counts() {
    assert!((median_of(&[3, 1, 2]) - 2.0).abs() < 1e-12);
    assert!((median_of(&[8, 1, 4, 2]) - 3.0).abs() < 1e-12);
    assert!((median_of(&[]) - 0.0).abs() < 1e-12);
}

#[test]
fn s_counts_skip_the_dropped_row_and_count_how_three() {
    let p = part_in("basic", &basic_fills(), &basic_rows(), false);
    let o = part(&p, "S").unwrap();
    assert_eq!(o.rows_s, 4, "the S cell has 4 rows of its own");
    assert_eq!(
        o.fills.get("AAAUSDT"),
        Some(&2),
        "the dropped row (how -1) is not an S fill"
    );
    assert_eq!(o.fills.get("BBBUSDT"), Some(&1));
    assert_eq!(
        o.how3.get("BBBUSDT"),
        Some(&1),
        "how 3 is the end-of-tape taker"
    );
    assert!(!o.how3.contains_key("AAAUSDT"));
    assert_eq!(
        o.missing_join, 0,
        "rows and fills agree in number for every key"
    );
    assert_eq!(o.same_px_pairs_t0, None, "no t_out0 column");
}

#[test]
fn how_three_is_read_by_its_integer_part() {
    let mut rows = basic_rows();
    rows.push(row(1.0, 2.0, 11.0, 0.0, 0.0, 4000.0, 3.4));
    let mut fills = basic_fills();
    fills.push(F(2, "BBBUSDT", 11.0, 0.0, 0, -1.0, 3000, 7.0, 9000));
    let p = part_in("how3frac", &fills, &rows, false);
    let o = part(&p, "S").unwrap();
    assert_eq!(
        o.how3.get("BBBUSDT"),
        Some(&2),
        "3.4 truncates to 3, as agg.rs reads a cut cell's how"
    );
}

#[test]
fn a_key_with_fewer_rows_than_fills_is_not_exactly_joinable() {
    // the ladder-off removed one rung of the two-rung stack: one row for two fills
    let rows: Vec<Vec<f64>> = basic_rows()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| *i != 5)
        .map(|(_, r)| r)
        .collect();
    let p = part_in("nonjoin", &basic_fills(), &rows, false);
    let o = part(&p, "S").unwrap();
    assert_eq!(
        o.missing_join, 1,
        "one key (coin 1, ie 0) has 1 row for 2 fills"
    );
    assert_eq!(
        o.fills.get("AAAUSDT"),
        Some(&1),
        "the second AAA row was the dropped one, the first is an S fill"
    );
}

#[test]
fn same_price_pairs_need_the_same_side_price_and_an_open_earlier_stack() {
    // coin 1, side +1, price 5: the second fill enters (1500) before the first exits (4000): a pair; the third is at another price; the fourth is on the other side
    let fills = vec![
        F(1, "AAAUSDT", 10.0, 0.0, 0, 1.0, 1000, 5.0, 4000),
        F(1, "AAAUSDT", 10.0, 0.0, 1, 1.0, 1500, 5.0, 4000),
        F(1, "AAAUSDT", 10.0, 0.0, 2, 1.0, 1600, 6.0, 4000),
        F(1, "AAAUSDT", 10.0, 0.0, 3, -1.0, 1700, 5.0, 4000),
    ];
    let rows: Vec<Vec<f64>> = (0..4)
        .map(|i| row(1.0, 1.0, 10.0, 0.0, f64::from(i), 4000.0, 0.0))
        .collect();
    let p = part_in("pairs", &fills, &rows, true);
    let o = part(&p, "S").unwrap();
    assert_eq!(o.same_px_pairs, 1);
    assert_eq!(o.exact_pairs, 1, "every key is exactly joined");
    assert_eq!(o.same_px_pairs_t0, Some(1));
    assert_eq!(
        o.file_pairs_t0,
        Some(1),
        "the all-fills check by t_out0 sees the same pair"
    );
    // the later fill enters after the exit: no pair
    let mut later = fills_vec_with_late_entry();
    later.sort_by_key(|f| f.6);
    let p2 = part_in("pairs2", &later, &rows, true);
    assert_eq!(part(&p2, "S").unwrap().same_px_pairs, 0);
}

fn fills_vec_with_late_entry() -> Vec<F> {
    vec![
        F(1, "AAAUSDT", 10.0, 0.0, 0, 1.0, 1000, 5.0, 4000),
        F(1, "AAAUSDT", 10.0, 0.0, 1, 1.0, 4000, 5.0, 4500), // enters at the instant the earlier one exits: not open (strict)
        F(1, "AAAUSDT", 10.0, 0.0, 2, 1.0, 4600, 6.0, 5000),
        F(1, "AAAUSDT", 10.0, 0.0, 3, -1.0, 4700, 5.0, 5000),
    ]
}

fn month(label: &str, parts: Vec<PartIn>) -> MonthIn {
    MonthIn {
        label: label.to_string(),
        s: "S".to_string(),
        parts,
    }
}

#[test]
fn step0_report_has_the_v3_layout() {
    let p = part_in("rep", &basic_fills(), &basic_rows(), false);
    let m = month("A", vec![p]);
    let outs: Vec<Vec<PartOut>> = vec![vec![part(&m.parts[0], "S").unwrap()]];
    let t = step0_report(&[m], &outs);
    assert!(t.starts_with("# TK-1125 per-coin step 0a: counts of the stored S rows (no dd, no money)\n\n## Month A (S cell `S`, 1 parts)\n\n| part |"));
    assert!(t.contains("| **total** | **3** | | **1** | **0** | | | | |\n\nCoins with ≥ 1 S fill in some part: **2**."));
    assert!(t.contains("How-3 (end-of-tape taker) closes of S: **1** of 3 S fills over the parts; coins with ≥ 1: **1**; coins with how-3 ≥ 10 % of their own S fills: **1**."));
    assert!(t.contains("## Same-price pairs over exactly joined keys"));
    assert!(!t.contains("## Directions"), "directions need two months");
}

#[test]
fn directions_bound_the_readable_coins_of_two_months() {
    // month X: coin a median 20, coin b median 3; month Y: coin a median 7, coin b median 40
    let mk = |a: usize, b: usize| -> Vec<PartOut> {
        (0..8)
            .map(|_| PartOut {
                fills: BTreeMap::from([("a".to_string(), a), ("b".to_string(), b)]),
                ..PartOut::default()
            })
            .collect()
    };
    let months = [
        month("X", (0..8).map(|i| part_stub(&format!("x{i}"))).collect()),
        month("Y", (0..8).map(|i| part_stub(&format!("y{i}"))).collect()),
    ];
    let t = step0_report(&months, &[mk(20, 3), mk(7, 40)]);
    // Y -> X (fit on the later month Y, test on X): fitted by M = 15: only b (40); b has X median 3 < 5: readable 0
    assert!(
        t.contains("| Y → X | 15 (as frozen) | Y | X | 1 | 1 | 0 |"),
        "{t}"
    );
    // X -> Y: fitted: a (20); a has Y median 7 >= 5: readable 1
    assert!(
        t.contains("| X → Y | 15 (as frozen) | X | Y | 1 | 1 | 1 |"),
        "{t}"
    );
    assert!(t.contains("Coins with ≥ 1 S fill in both months: **2**."));
}

fn part_stub(tag: &str) -> PartIn {
    PartIn {
        tag: tag.to_string(),
        fills: PathBuf::new(),
        dir: None,
    }
}

fn counts(v: &[(&str, [usize; 4])]) -> Counts {
    Counts {
        n_parts: 4,
        coins: v
            .iter()
            .map(|(s, c)| ((*s).to_string(), c.to_vec()))
            .collect(),
    }
}

fn labels() -> Vec<String> {
    ["m0", "m1", "t"].iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn pooled_median_sums_the_fit_months_per_part() {
    let a = counts(&[("x", [4, 8, 2, 6])]);
    let b = counts(&[("x", [1, 1, 1, 1])]);
    // sums 5, 9, 3, 7: sorted 3 5 7 9: median 6
    assert!((pooled_median(&[&a, &b], "x") - 6.0).abs() < 1e-12);
    assert!((pooled_median(&[&a, &b], "missing") - 0.0).abs() < 1e-12);
}

#[test]
fn blind_rows_count_fitted_and_readable_coins_per_k() {
    // m0: x 9, y 9, z 1; m1: x 9, y 3, z 1; test: x 6, y 2, z 6
    let m0 = counts(&[("x", [9; 4]), ("y", [9; 4]), ("z", [1; 4])]);
    let m1 = counts(&[("x", [9; 4]), ("y", [3; 4]), ("z", [1; 4])]);
    let t = counts(&[("x", [6; 4]), ("y", [2; 4]), ("z", [6; 4])]);
    let p = BlindParams {
        min_fit: 15.0,
        min_test: 5.0,
        need_fit: 2,
        need_r: 1,
        shaved: 18.0,
    };
    let rows = blind_rows(&[&m0, &m1, &t], &labels(), 2, &p);
    assert_eq!(rows.len(), 2);
    // k = 1: fit = m1 alone: nobody reaches 15
    assert_eq!((rows[0].k, rows[0].n_fit, rows[0].r), (1, 0, 0));
    assert_eq!(rows[0].fit_first, "m1");
    assert!(!rows[0].reached);
    // k = 2: fit = m0 + m1: x 18, y 12, z 2 -> fitted: x; readable: x (test 6); z is readable but not fitted
    assert_eq!((rows[1].k, rows[1].n_fit, rows[1].r), (2, 1, 1));
    assert_eq!(
        (rows[1].fit_first.as_str(), rows[1].fit_last.as_str()),
        ("m0", "m1")
    );
    assert_eq!(rows[1].test_ge, 2, "x and z have a test median >= 5");
    assert_eq!(rows[1].n_fit_shaved, 1, "x pools 18, at the shaved bar 18");
    assert!(!rows[1].reached, "one fitted coin < need_fit 2");
    assert_eq!(
        rows[1].coverage,
        vec![0, 0, 1],
        "x has fills in both fit months"
    );
    assert_eq!(
        rows[1].r_pick, 1,
        "x has fills in every part of both months: pickable"
    );
}

#[test]
fn the_pick_bar_scales_with_the_months_a_coin_has_fills_in() {
    // 4 parts a month: the bar is ceil(5 / 8 x 4 x n_m) = 3 informative parts for one month, 5 for two
    assert_eq!(pick_parts_needed(4, 1), 3);
    assert_eq!(pick_parts_needed(4, 2), 5);
    assert_eq!(pick_parts_needed(8, 1), 5);
    assert_eq!(pick_parts_needed(8, 2), 10);
    let m0 = counts(&[("one", [0; 4]), ("two", [2, 2, 0, 0]), ("late", [0; 4])]);
    let m1 = counts(&[
        ("one", [3, 1, 1, 0]),
        ("two", [1, 1, 1, 0]),
        ("late", [0; 4]),
    ]);
    // one: fills only in m1, 3 informative parts of 3 needed: pickable; two: 2 + 3 = 5 informative parts, 5 needed: pickable
    assert!(is_pickable(&[&m0, &m1], "one"));
    assert!(is_pickable(&[&m0, &m1], "two"));
    assert!(!is_pickable(&[&m0, &m1], "late"), "no fill, no pick");
    // a one-month coin with fills in 2 of 4 parts cannot reach 3
    let thin = counts(&[("one", [9, 9, 0, 0])]);
    assert!(!is_pickable(&[&thin], "one"));
}

#[test]
fn blind_report_names_the_first_k_that_reaches_the_bar() {
    let m0 = counts(&[("x", [9; 4]), ("y", [9; 4])]);
    let m1 = counts(&[("x", [9; 4]), ("y", [9; 4])]);
    let t = counts(&[("x", [6; 4]), ("y", [6; 4])]);
    let p = BlindParams {
        need_fit: 2,
        need_r: 2,
        ..BlindParams::default()
    };
    let (md, csv) = blind_report(
        &labels(),
        &[m0, m1, t],
        &[None, None, None],
        &["t".to_string()],
        &p,
    )
    .unwrap();
    assert!(md.contains("First k that reaches the bar: **2**."), "{md}");
    assert!(md.contains("### Test month t — entries everywhere"));
    assert_eq!(csv.len(), 1);
    assert_eq!(csv[0].0, "blind-coins-t.csv");
    assert!(csv[0]
        .1
        .starts_with("coin,test_median_entries,test_median_mixed,fit_median_entries_k1,"));
    assert!(blind_report(&labels(), &[], &[], &["nope".to_string()], &p).is_err());
}

#[test]
fn entry_counts_are_the_rows_of_the_fills_files() {
    let d = dir("entries");
    let mut parts = Vec::new();
    for (i, n) in [3usize, 1].iter().enumerate() {
        let fills: Vec<F> = (0..*n)
            .map(|j| F(1, "AAAUSDT", 10.0, 0.0, j, 1.0, 1000, 5.0, 9000))
            .collect();
        let fp = d.join(format!("f{i}.tsv"));
        write_fills(&fp, &fills, false);
        parts.push(PartIn {
            tag: format!("p{i}"),
            fills: fp,
            dir: None,
        });
    }
    let c = entry_counts(&month("M", parts)).unwrap();
    assert_eq!(c.coins.get("AAAUSDT"), Some(&vec![3, 1]));
    assert_eq!(c.total(), 4);
}

#[test]
fn s_counts_follow_the_part_outputs() {
    let p = part_in("sc", &basic_fills(), &basic_rows(), false);
    let o = part(&p, "S").unwrap();
    let c = s_counts(std::slice::from_ref(&o));
    assert_eq!(c.total(), 3);
    assert_eq!(coin_table(&[o]).len(), 2);
}

#[test]
fn manifest_keeps_the_month_order_and_rejects_a_short_line() {
    let d = dir("manifest");
    let f = d.join("parts.tsv");
    fs::write(&f, "# comment\nm1\tS\tt0\t/a/f0.tsv\t/a/d0\nm1\tS\tt1\t/a/f1.tsv\t-\nm0\t-\tt0\t/b/f0.tsv\t-\n").unwrap();
    let m = read_manifest(&f).unwrap();
    assert_eq!(
        m.iter().map(|x| x.label.as_str()).collect::<Vec<_>>(),
        ["m1", "m0"]
    );
    assert_eq!(m[0].parts.len(), 2);
    assert!(m[0].parts[0].dir.is_some() && m[0].parts[1].dir.is_none());
    fs::write(&f, "m1\tS\tt0\n").unwrap();
    assert!(read_manifest(&f).is_err());
    fs::write(&f, "m1\tS\tt0\tf\t-\nm1\tT\tt1\tf\t-\n").unwrap();
    assert!(read_manifest(&f).is_err(), "a month with two S cells");
}
