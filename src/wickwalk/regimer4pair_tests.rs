//! TK-1125 trend filter, amendment A3 (PS-1427): tests of `regimer4pair` (the one-part-per-month reading).

use super::regimelabels::read_part;
use super::regimer4_tests::{parts_file, put_f64};
use super::regimer4pair::{bar_tag, choices_of, run};
use crate::wickfit::regime::grid;
use std::fs;
use std::path::Path;

/// A null dir of 16 identical parts (8 choices x 2 months): two coins of 100 $; the cell refused one fill of AAA and its money change is `net` $.
/// R1, R4 and R2 hold 21 draws of one refused fill with the first coin's money change `i - 10` $.
fn pair_dir(dir: &Path, cell: &str, net: f64) {
    let draws: Vec<Vec<f64>> = (0..21)
        .map(|i| vec![1.0, 0.0, f64::from(i) - 10.0, 0.0])
        .collect();
    for m in ["A", "B"] {
        for k in 0..8 {
            let d = dir.join(format!("{m}-{k}"));
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("syms.txt"), "AAAUSDT\nBBBUSDT\n").unwrap();
            fs::write(
                d.join("obs.csv"),
                format!("variant,sym,cap,fills,n_ref,net,dd\nbase,AAAUSDT,100,5,0,0,0\nbase,BBBUSDT,100,5,0,0,0\n{cell},AAAUSDT,100,5,1,{net},0\n{cell},BBBUSDT,100,5,0,0,0\n"),
            )
            .unwrap();
            for tag in ["r1", "r2", "r4"] {
                put_f64(&d.join(format!("draws-{cell}-{tag}.f64")), &draws);
            }
        }
    }
}

fn field(csv: &str, key: &str, col: &str) -> String {
    let head: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    let row: Vec<&str> = csv
        .lines()
        .find(|l| l.starts_with(&format!("{key},")))
        .unwrap()
        .split(',')
        .collect();
    row[head.iter().position(|h| *h == col).unwrap()].to_string()
}

#[test]
fn a_cell_above_the_bar_of_every_pair_holds_and_is_more_than_chance() {
    let dir = tempfile::tempdir().unwrap();
    let cell = grid().first().unwrap().name.clone();
    pair_dir(dir.path(), &cell, 10.0);
    let out = dir.path().join("out");
    run(&parts_file(dir.path()), dir.path(), &out).unwrap();
    let cells = fs::read_to_string(out.join("r4-pair-cells.csv")).unwrap();
    // z of the pair = 10 / 6.2 = 1.61; the bar (the p95 of the draws' z, one usable cell) = 9 / 6.2 = 1.45
    assert_eq!(field(&cells, &cell, "n_both"), "8");
    assert_eq!(field(&cells, &cell, "holds"), "true");
    let pair = fs::read_to_string(out.join("r4-pair.csv")).unwrap();
    assert_eq!(pair.lines().count(), 1 + 8);
    let bars = fs::read_to_string(out.join("r4-pair-bars.csv")).unwrap();
    assert_eq!(bars.lines().count(), 1 + 16);
    for l in bars.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        assert_eq!(f[3], "1", "{l}");
        assert_eq!(f[4], "1", "{l}");
        assert_eq!(f[5], "0.047619", "{l}");
        assert_eq!(f[9], "more than chance", "{l}");
    }
}

#[test]
fn a_cell_below_zero_is_above_no_bar() {
    let dir = tempfile::tempdir().unwrap();
    let cell = grid().first().unwrap().name.clone();
    pair_dir(dir.path(), &cell, -10.0);
    let out = dir.path().join("out");
    run(&parts_file(dir.path()), dir.path(), &out).unwrap();
    let cells = fs::read_to_string(out.join("r4-pair-cells.csv")).unwrap();
    assert_eq!(field(&cells, &cell, "n_both"), "0");
    assert_eq!(field(&cells, &cell, "holds"), "false");
    let bars = fs::read_to_string(out.join("r4-pair-bars.csv")).unwrap();
    assert!(
        bars.lines()
            .skip(1)
            .all(|l| l.ends_with("what chance gives")),
        "{bars}"
    );
}

#[test]
fn a_choice_is_one_part_per_month_and_a_missing_month_stops_the_reading() {
    let dir = tempfile::tempdir().unwrap();
    let cell = grid().first().unwrap().name.clone();
    pair_dir(dir.path(), &cell, 10.0);
    let all: Vec<_> = (0..8)
        .flat_map(|k| ["A", "B"].map(|m| read_part(dir.path(), &format!("{m}-{k}")).unwrap()))
        .collect();
    let ch = choices_of(&all).unwrap();
    assert_eq!(ch.len(), 8);
    // the pair of the key "3" holds the month A part and the month B part of that key
    let (key, a, b) = &ch[3];
    assert_eq!(key, "3");
    assert_eq!(
        (all[*a].label.as_str(), all[*b].label.as_str()),
        ("A-3", "B-3")
    );
    // month B of the key "7" missing
    let cut: Vec<_> = all.into_iter().filter(|p| p.label != "B-7").collect();
    assert!(choices_of(&cut).is_err());
    // the bar tags of the choices differ from each other and from the 16-part tags 0 and 2
    let tags: Vec<u64> = (0..8)
        .flat_map(|k| [bar_tag(k, 0), bar_tag(k, 1)])
        .collect();
    assert!(tags.iter().all(|&t| t > 2));
    assert_eq!(
        tags.iter().collect::<std::collections::HashSet<_>>().len(),
        16
    );
}
