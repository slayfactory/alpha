//! TK-1125 spec v8 E8b: tests of `regimetwins` (the pooled Jaccard of the refused sets, the family map, the twin rule, the base check).

use super::regime::{cells_tsv, Cell, Kind};
use super::regimetwins::{
    family, pair_counts, read_twins, rows_csv, run, twin_of, Counts, Opts, TwinRow,
};
use std::fs;
use std::path::{Path, PathBuf};

/// Ten fills: rows 0 – 4 of AAAUSDT, rows 5 – 9 of BBBUSDT, `t_in` = 1000 + row.
fn fill_lines(rows: &[usize]) -> String {
    let mut s = String::from("#meta phase=0\nsym\tt_in\tx\n");
    for &i in rows {
        let sym = if i < 5 { "AAAUSDT" } else { "BBBUSDT" };
        s.push_str(&format!("{sym}\t{}\tx\n", 1000 + i));
    }
    s
}

fn kept_of(refused: &[usize]) -> Vec<usize> {
    (0..10).filter(|i| !refused.contains(i)).collect()
}

fn gate_csv(dir: &Path, cell: &str) {
    fs::write(
        dir.join(format!("gate-{cell}.csv")),
        "coin,sym,fills,refused\n1,AAAUSDT,5,0\n2,BBBUSDT,5,0\n",
    )
    .unwrap();
}

type PartRefused<'a> = (&'a str, &'a [(&'a str, &'a [usize])]);

/// One run dir: per part and cell the refused rows given; `cells.tsv` of the cells.
fn run_dir(dir: &Path, cells: &[Cell], refused: &[PartRefused]) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("cells.tsv"), cells_tsv(cells)).unwrap();
    for (part, per_cell) in refused {
        let pd = dir.join(part);
        fs::create_dir_all(&pd).unwrap();
        for (cell, rows) in *per_cell {
            fs::write(
                pd.join(format!("fills-{cell}.tsv")),
                fill_lines(&kept_of(rows)),
            )
            .unwrap();
            gate_csv(&pd, cell);
        }
    }
}

struct Fixture {
    _t: tempfile::TempDir,
    opts: Opts,
}

fn fixture(v5_p2_c1_w60: &[usize]) -> Fixture {
    let t = tempfile::tempdir().unwrap();
    let d = t.path().to_path_buf();
    let src: Vec<(String, PathBuf)> = ["P1", "P2"]
        .iter()
        .map(|l| {
            let f = d.join(format!("src-{l}.tsv"));
            fs::write(&f, fill_lines(&(0..10).collect::<Vec<_>>())).unwrap();
            ((*l).to_string(), f)
        })
        .collect();
    let c6 = [
        Cell::new(Kind::C1, 1, 90, 0, 0),
        Cell::new(Kind::C4, 15, 80, 50, 0),
        Cell::new(Kind::C3, 5, 70, 0, 0),
        Cell::new(Kind::K1, 15, 90, 0, 0),
    ];
    let c5 = [
        Cell::new(Kind::C1, 60, 90, 0, 0),
        Cell::new(Kind::C1, 120, 90, 0, 0),
        Cell::new(Kind::C4, 240, 90, 50, 0),
        Cell::new(Kind::C3, 60, 70, 0, 0),
    ];
    let a: &[usize] = &[0, 1, 2, 3];
    let b: &[usize] = &[0, 1];
    run_dir(
        &d.join("v6"),
        &c6,
        &[
            (
                "P1",
                &[
                    ("c1-w1-q90", a),
                    ("c4-w15-y80-e50", &[]),
                    ("c3-w5-q70", &[4]),
                    ("k1-w15-q90", a),
                ],
            ),
            (
                "P2",
                &[
                    ("c1-w1-q90", b),
                    ("c4-w15-y80-e50", &[]),
                    ("c3-w5-q70", &[]),
                    ("k1-w15-q90", b),
                ],
            ),
        ],
    );
    run_dir(
        &d.join("v5"),
        &c5,
        &[
            (
                "P1",
                &[
                    ("c1-w60-q90", a),
                    ("c1-w120-q90", b),
                    ("c4-w240-y90-e50", &[]),
                    ("c3-w60-q70", &[4]),
                ],
            ),
            (
                "P2",
                &[
                    ("c1-w60-q90", v5_p2_c1_w60),
                    ("c1-w120-q90", a),
                    ("c4-w240-y90-e50", &[]),
                    ("c3-w60-q70", &[]),
                ],
            ),
        ],
    );
    Fixture {
        opts: Opts {
            parts: src,
            parts5: Vec::new(),
            v6: d.join("v6"),
            v5: d.join("v5"),
            out: d.join("out"),
            month: "A".to_string(),
        },
        _t: t,
    }
}

fn row<'a>(rows: &'a [TwinRow], v6: &str, v5: &str) -> &'a TwinRow {
    rows.iter()
        .find(|r| r.v6 == v6 && r.v5 == v5)
        .unwrap_or_else(|| panic!("no pair {v6} / {v5}"))
}

#[test]
fn the_pooled_jaccard_of_hand_counted_pairs_and_the_family_limit() {
    let f = fixture(&[0, 1]);
    let s = run(&f.opts).unwrap();
    let rows = read_twins(&f.opts.out.join("twins-A.csv")).unwrap();
    // c1-w1-q90 refuses P1 {0,1,2,3} and P2 {0,1}: against c1-w60-q90 (the same sets) J = 6 / 6 = 1
    let r = row(&rows, "c1-w1-q90", "c1-w60-q90");
    assert_eq!(
        r.counts,
        Counts {
            a: 6,
            b: 6,
            both: 6,
            union: 6
        }
    );
    assert!((r.counts.jaccard() - 1.0).abs() < 1e-12);
    // against c1-w120-q90 (P1 {0,1}, P2 {0,1,2,3}): both = 2 + 2 = 4, union = 4 + 4 = 8, J = 0.5
    let r = row(&rows, "c1-w1-q90", "c1-w120-q90");
    assert_eq!(
        r.counts,
        Counts {
            a: 6,
            b: 6,
            both: 4,
            union: 8
        }
    );
    assert!((r.counts.jaccard() - 0.5).abs() < 1e-12);
    // a v5 cell that refuses nothing: J = 0 and the pair is «empty»
    let r = row(&rows, "c1-w1-q90", "c4-w240-y90-e50");
    assert_eq!((r.counts.a, r.counts.b, r.counts.union), (6, 0, 6));
    assert!(r.counts.empty() && r.counts.jaccard() == 0.0);
    // both sets empty: no Jaccard, empty
    let r = row(&rows, "c4-w15-y80-e50", "c4-w240-y90-e50");
    assert!(r.counts.jaccard().is_nan() && r.counts.empty());
    // the family limits the pairs: C4 only against v5 C4, C3 only against v5 C3, K1 against C1 / C2 / C4
    assert!(rows
        .iter()
        .filter(|r| r.v6 == "c4-w15-y80-e50")
        .all(|r| r.v5.starts_with("c4-")));
    assert!(rows
        .iter()
        .filter(|r| r.v6 == "c3-w5-q70")
        .all(|r| r.v5.starts_with("c3-")));
    assert_eq!(rows.iter().filter(|r| r.v6 == "k1-w15-q90").count(), 3);
    assert_eq!(s.pairs, 3 + 1 + 1 + 3);
    assert_eq!(s.v6_cells, 4);
    // twins of the month: c1-w1 and k1-w15 of c1-w60, c3-w5 of c3-w60; the empty pairs are never twins
    assert_eq!(s.twins, 3);
    assert_eq!(s.empty, 3);
    let of = twin_of(&[&rows]);
    assert_eq!(
        of.get("c1-w1-q90").map(|x| x.0.as_str()),
        Some("c1-w60-q90")
    );
    assert_eq!(
        of.get("c3-w5-q70").map(|x| x.0.as_str()),
        Some("c3-w60-q70")
    );
    assert!(!of.contains_key("c4-w15-y80-e50"));
}

#[test]
fn the_csv_reads_back_and_a_twin_needs_j_of_0_8_in_either_month() {
    let mk = |v5: &str, a: usize, b: usize, both: usize, union: usize| TwinRow {
        v6: "k1-w15-q90".to_string(),
        v5: v5.to_string(),
        counts: Counts { a, b, both, union },
    };
    let month_a = [
        mk("c1-w60-q90", 10, 10, 7, 13),
        mk("c1-w30-q90", 10, 10, 7, 13),
    ];
    let month_b = [
        mk("c1-w60-q90", 10, 10, 8, 12),
        mk("c1-w30-q90", 10, 10, 8, 10),
    ];
    // A: J = 7 / 13 = 0.538 (no twin); B: 8 / 12 = 0.667 and 8 / 10 = 0.8 (a twin, at exactly 0.8)
    assert!(twin_of(&[&month_a]).is_empty());
    let of = twin_of(&[&month_a, &month_b]);
    let (cell, j) = of.get("k1-w15-q90").unwrap();
    assert_eq!(cell, "c1-w30-q90");
    assert!((j - 0.8).abs() < 1e-12);
    // 0.79 is not a twin; an empty set is never one, whatever the Jaccard
    assert!(twin_of(&[&[mk("c1-w60-q90", 10, 10, 79, 100)]]).is_empty());
    assert!(twin_of(&[&[mk("c1-w60-q90", 0, 10, 10, 10)]]).is_empty());
    // the largest J wins, ties by the v5 cell name
    let both = [mk("c1-w60-q90", 5, 5, 9, 10), mk("c1-w30-q90", 5, 5, 9, 10)];
    assert_eq!(twin_of(&[&both]).get("k1-w15-q90").unwrap().0, "c1-w30-q90");
    // the file round trip
    let back_dir = tempfile::tempdir().unwrap();
    let p = back_dir.path().join("t.csv");
    fs::write(&p, rows_csv(&month_b)).unwrap();
    let back = read_twins(&p).unwrap();
    assert_eq!(back.len(), 2);
    assert_eq!(back.first().map(|r| r.counts), Some(month_b[0].counts));
}

#[test]
fn a_pair_counts_the_hand_case_and_the_family_map_is_the_spec() {
    // n = 10; A refuses {0,1,2,3}, B refuses {2,3,4}: both = 2, union = 5
    let ka = vec![0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
    let kb = vec![1, 1, 0, 0, 0, 1, 1, 1, 1, 1];
    assert_eq!(
        pair_counts(10, &ka, &kb),
        Counts {
            a: 4,
            b: 3,
            both: 2,
            union: 5
        }
    );
    assert_eq!(family(Kind::K2), &[Kind::C1, Kind::C2, Kind::C4]);
    assert_eq!(family(Kind::C3), &[Kind::C3]);
    assert_eq!(
        family(Kind::C8q),
        &[Kind::C8, Kind::C8q, Kind::C7, Kind::C7c]
    );
    assert!(family(Kind::C5).is_empty());
}

#[test]
fn two_runs_that_do_not_share_one_base_stop() {
    // the v5 gate file counts 6 fills of AAAUSDT, the v6 base 5
    let f = fixture(&[0, 1]);
    fs::write(
        f.opts.v5.join("P2").join("gate-c1-w60-q90.csv"),
        "coin,sym,fills,refused\n1,AAAUSDT,6,0\n2,BBBUSDT,5,0\n",
    )
    .unwrap();
    let e = run(&f.opts).unwrap_err();
    assert!(format!("{e:#}").contains("do not share one base"), "{e:#}");
    // a kept row that the base does not hold
    let g = fixture(&[0, 1]);
    let mut s = fill_lines(&kept_of(&[0, 1]));
    s.push_str("CCCUSDT\t5000\tx\n");
    fs::write(g.opts.v6.join("P1").join("fills-c1-w1-q90.tsv"), s).unwrap();
    let e = run(&g.opts).unwrap_err();
    assert!(format!("{e:#}").contains("do not share one base"), "{e:#}");
    // a v5 source file given for a part must hold the same fills
    let mut h = fixture(&[0, 1]);
    let other = h.opts.out.parent().unwrap().join("src5-P1.tsv");
    fs::write(&other, fill_lines(&(0..9).collect::<Vec<_>>())).unwrap();
    h.opts.parts5 = vec![("P1".to_string(), other)];
    let e = run(&h.opts).unwrap_err();
    assert!(format!("{e:#}").contains("not the v6 base"), "{e:#}");
}
