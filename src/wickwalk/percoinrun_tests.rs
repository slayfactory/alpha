//! Tests of `percoinrun` and `percoinfit`: the cap rewrite, the NATR constant K_x, the pick bar, the eligibility of a cut by the capitals, the labels and the nulls on synthetic records.

use super::io::Cell;
use super::kernel::{NPAR, P_OFFD};
use super::percoinfit::{fit, FitInput};
use super::percoinrun::{capfile, kx, window_ok};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wickwalk-percoinrun-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// A fills file of rows `(coin id, sym, natf, cap)`.
fn fills(path: &Path, rows: &[(u32, &str, f64, f64)]) {
    let mut s = String::from("#meta phase=0 ms0=0 ms1=1 off=0 lad=1,2 base=r3\n");
    s.push_str("coin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\n");
    for (i, r) in rows.iter().enumerate() {
        let _ = writeln!(
            s,
            "{}\t{}\t1\t0\t{}\t0\t1\t{}\t{}\t1\t1\t1\t1\t1\t0\t{:?}\t{:?}",
            r.0,
            r.1,
            i,
            i,
            1000 + i,
            r.2,
            r.3
        );
    }
    fs::write(path, s).unwrap();
}

#[test]
fn capfile_takes_the_latest_fit_capital_and_keeps_the_rest() {
    let d = dir("capfile");
    fs::write(
        d.join("c1.csv"),
        "coin,capital\nAAAUSDT,1000\nBBBUSDT,500\n",
    )
    .unwrap();
    fs::write(d.join("c2.csv"), "coin,capital\nAAAUSDT,2000\n").unwrap();
    let f = d.join("fills-r3-ph0.tsv");
    fills(
        &f,
        &[
            (1, "AAAUSDT", 1.0, 111.0),
            (2, "BBBUSDT", 1.0, 222.0),
            (3, "CCCUSDT", 1.0, 333.0),
        ],
    );
    let out = d.join("out");
    capfile(
        &[
            ("m1".into(), d.join("c1.csv")),
            ("m2".into(), d.join("c2.csv")),
        ],
        &[f],
        &out,
    )
    .unwrap();
    let t = fs::read_to_string(out.join("fills-r3-ph0.tsv")).unwrap();
    let cap_of = |sym: &str| -> String {
        let l = t.lines().find(|l| l.contains(sym)).unwrap();
        l.rsplit('\t').next().unwrap().to_string()
    };
    assert_eq!(
        cap_of("AAAUSDT"),
        "2000.0",
        "the latest month with a capital wins"
    );
    assert_eq!(
        cap_of("BBBUSDT"),
        "500.0",
        "a coin with a capital in the earlier month only keeps that"
    );
    assert_eq!(
        cap_of("CCCUSDT"),
        "333.0",
        "a coin with no capital keeps its own cap"
    );
    assert!(t.starts_with("#meta"), "the meta line is kept");
}

#[test]
fn kx_is_n_over_the_sum_of_inverse_natr() {
    let d = dir("kx");
    let f = d.join("f.tsv");
    fills(
        &f,
        &[
            (1, "AAAUSDT", 2.0, 1.0),
            (1, "AAAUSDT", 4.0, 1.0),
            (2, "BBBUSDT", 0.0, 1.0),
        ],
    );
    let out = d.join("kx.tsv");
    kx(&[("r3".into(), f)], &out).unwrap();
    let t = fs::read_to_string(&out).unwrap();
    // K = 2 / (1/2 + 1/4) = 2.666...; a fill with natf 0 is not counted
    let line = t.lines().find(|l| l.starts_with("AAAUSDT")).unwrap();
    let k: f64 = line.split('\t').nth(2).unwrap().parse().unwrap();
    assert!((k - 2.0 / 0.75).abs() < 1e-12);
    assert!(!t.contains("BBBUSDT"));
}

const PARTS: [&str; 8] = [
    "r3-ph0", "r2-ph0", "r3-ph250", "r2-ph250", "r3-ph500", "r2-ph500", "r3-ph750", "r2-ph750",
];

/// One records file: the S line of every part and the lines of the given options `(option 1 – 17, gain pp, parts holding, lo)`.
fn records(path: &Path, sym: &str, n_s: usize, opts: &[(usize, f64, usize, f64)]) {
    let mut s = String::from(
        "part\tsym\topt\tcap\tdd_s\tnet_s\tn_s\tdd_o\tnet_o\tn_aff\taff\tgain_lo_pp\tgain_hi_pp\n",
    );
    for (pi, p) in PARTS.iter().enumerate() {
        let _ = writeln!(
            s,
            "{p}\t{sym}\t0\t1000.0\t100.0\t50.0\t{n_s}\t100.0\t50.0\t0\t\tNaN\tNaN"
        );
        for &(opt, gain, holding, lo) in opts {
            // the part holds when its index is below `holding`; otherwise the option does nothing
            let (dd_o, aff) = if pi < holding {
                (100.0 - gain * 10.0, "1:100;2:200")
            } else {
                (100.0, "")
            };
            let _ = writeln!(
                s,
                "{p}\t{sym}\t{opt}\t1000.0\t100.0\t50.0\t{n_s}\t{dd_o:?}\t50.0\t{}\t{aff}\t{}\t{}",
                if aff.is_empty() { 0 } else { 2 },
                if aff.is_empty() { f64::NAN } else { lo },
                if aff.is_empty() { f64::NAN } else { gain }
            );
        }
    }
    fs::write(path, s).unwrap();
}

fn merge(a: &Path, b: &Path, out: &Path) {
    let ta = fs::read_to_string(a).unwrap();
    let tb = fs::read_to_string(b).unwrap();
    fs::write(
        out,
        format!(
            "{ta}{}",
            tb.lines()
                .skip(1)
                .map(|l| format!("{l}\n"))
                .collect::<String>()
        ),
    )
    .unwrap();
}

fn input(d: &Path, fit_files: &[&Path], test: &Path, caps: Vec<BTreeSet<String>>) -> FitInput {
    FitInput {
        fit: fit_files
            .iter()
            .enumerate()
            .map(|(i, p)| (format!("fit{i}"), p.to_path_buf()))
            .collect(),
        test: ("test".into(), test.to_path_buf()),
        caps,
        draws: 20,
        min_fit: 15.0,
        min_test: 5.0,
        need_fit: 1,
        need_r: 1,
        hold_min: 5,
        out: d.join("out"),
    }
}

fn coins(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn the_pick_bar_is_5_of_the_coins_own_months_and_the_label_follows_the_test_parts() {
    let d = dir("fit");
    // coin A: L1 holds in 6 of 8 fit parts (>= 5 of 8 for one informative month) and L2 in 4 (below the bar)
    let (fa1, fa2, fa) = (d.join("fa1.tsv"), d.join("fa2.tsv"), d.join("fit.tsv"));
    records(&fa1, "AAAUSDT", 20, &[(1, 5.0, 6, 3.0), (2, 5.0, 4, 3.0)]);
    records(&fa2, "BBBUSDT", 20, &[(11, 5.0, 8, 3.0)]);
    merge(&fa1, &fa2, &fa);
    // test month: A's L1 holds in 6 parts, B's cut would hold in all 8 but cannot act (no capital in the last fit month)
    let (ta1, ta2, ta) = (d.join("ta1.tsv"), d.join("ta2.tsv"), d.join("test.tsv"));
    records(&ta1, "AAAUSDT", 20, &[(1, 5.0, 6, 3.0)]);
    records(&ta2, "BBBUSDT", 20, &[(11, 5.0, 8, 3.0)]);
    merge(&ta1, &ta2, &ta);
    // caps: [the month before the fit month, the fit month]: B had a capital before the fit month (cut acts in the fit) but not in the fit month (the test month's cut cap)
    let inp = input(
        &d,
        &[&fa],
        &ta,
        vec![coins(&["AAAUSDT", "BBBUSDT"]), coins(&["AAAUSDT"])],
    );
    fit(&inp).unwrap();
    let picks = fs::read_to_string(d.join("out/picks-test.csv")).unwrap();
    let a = picks.lines().find(|l| l.starts_with("AAAUSDT")).unwrap();
    let cols: Vec<&str> = a.split(',').collect();
    assert_eq!(
        cols[4], "L1",
        "the option over the bar is the pick, the one below it is not: {a}"
    );
    assert_eq!(cols[5], "6", "k = the parts that hold");
    let b = picks.lines().find(|l| l.starts_with("BBBUSDT")).unwrap();
    assert!(
        b.split(',').nth(4) == Some("off"),
        "a cut that cannot act in the test month is ineligible: {b}"
    );
    let table = fs::read_to_string(d.join("out/coin-table-test.csv")).unwrap();
    assert!(
        table.lines().any(|l| l.starts_with("AAAUSDT,L1,HOLDS,6,")),
        "{table}"
    );
    assert!(!table.contains("BBBUSDT"), "B is not in R");
    let labels = fs::read_to_string(d.join("out/labels-test.md")).unwrap();
    assert!(
        labels.contains("FIT-DOES-NOT-CARRY"),
        "one coin holding is below the floor of 7: {labels}"
    );
    let nl = fs::read_to_string(d.join("out/null-test.csv")).unwrap();
    assert_eq!(nl.lines().count(), 1 + 2 * 20, "two nulls, 20 draws each");
}

#[test]
fn a_coin_below_15_fills_or_with_one_affected_fill_is_not_fitted() {
    let d = dir("notfitted");
    let (f1, f2, f) = (d.join("f1.tsv"), d.join("f2.tsv"), d.join("fit.tsv"));
    records(&f1, "AAAUSDT", 10, &[(1, 5.0, 8, 3.0)]); // rule (i): 10 fills < 15
    records(&f2, "BBBUSDT", 20, &[(1, 5.0, 0, 3.0)]); // rule (ii): no affected fill
    merge(&f1, &f2, &f);
    let inp = input(
        &d,
        &[&f],
        &f,
        vec![
            coins(&["AAAUSDT", "BBBUSDT"]),
            coins(&["AAAUSDT", "BBBUSDT"]),
        ],
    );
    fit(&inp).unwrap();
    let picks = fs::read_to_string(d.join("out/picks-test.csv")).unwrap();
    for sym in ["AAAUSDT", "BBBUSDT"] {
        let l = picks.lines().find(|l| l.starts_with(sym)).unwrap();
        assert!(l.starts_with(&format!("{sym},false,")), "{l}");
        assert!(l.ends_with(",false"), "not in R: {l}");
    }
    let labels = fs::read_to_string(d.join("out/labels-test.md")).unwrap();
    assert!(labels.contains("BLIND"), "no coin of R: {labels}");
}

fn cell_with_offd(offd: f64) -> Cell {
    let mut par = [0.0f64; NPAR];
    par[P_OFFD] = offd;
    Cell {
        name: "c".into(),
        tau: 0.0,
        use_natf: false,
        par,
        onepos: false,
        t1_floor: None,
    }
}

#[test]
fn window_mode_refuses_a_cell_whose_ladder_off_time_crosses_windows() {
    // S has P_OFFD -1 (off for the rest of the window) and the plain cells 0: the windows of a coin are independent
    assert!(window_ok(&cell_with_offd(-1.0)).is_ok());
    assert!(window_ok(&cell_with_offd(0.0)).is_ok());
    // x > 0 ms is carried to the coin's later windows: the replay would differ from a whole-coin walk
    let e = window_ok(&cell_with_offd(60_000.0))
        .unwrap_err()
        .to_string();
    assert!(e.contains("P_OFFD") && e.contains("--lofo coin"), "{e}");
}

#[test]
fn the_fit_funnel_names_the_best_option_and_the_condition_that_keeps_a_coin_off() {
    let d = dir("funnel");
    // coin A: L1 holds in 4 of 8 fit parts (a share of 4/8, below the bar 5/8), the other 4 parts gain nothing
    let (fa1, fa2, fa) = (d.join("fa1.tsv"), d.join("fa2.tsv"), d.join("fit.tsv"));
    records(&fa1, "AAAUSDT", 20, &[(1, 5.0, 4, 3.0)]);
    records(&fa2, "BBBUSDT", 20, &[(1, 5.0, 8, 3.0)]);
    merge(&fa1, &fa2, &fa);
    let inp = input(
        &d,
        &[&fa],
        &fa,
        vec![
            coins(&["AAAUSDT", "BBBUSDT"]),
            coins(&["AAAUSDT", "BBBUSDT"]),
        ],
    );
    fit(&inp).unwrap();
    let csv = fs::read_to_string(d.join("out/funnel-test.csv")).unwrap();
    let a: Vec<&str> = csv
        .lines()
        .find(|l| l.starts_with("AAAUSDT"))
        .unwrap()
        .split(',')
        .collect();
    // sym,fitted,median_fit_fills,eligible_options,best_option,k,parts,share,gain_lt_1pp,money_fail,lofo_fail,limiting,reason
    assert_eq!((a[1], a[4], a[5], a[6]), ("true", "L1", "4", "8"), "{a:?}");
    assert_eq!(
        (a[7], a[8], a[9], a[10], a[11]),
        ("0.500", "4", "0", "0", "gain<1pp"),
        "{a:?}"
    );
    let b = csv.lines().find(|l| l.starts_with("BBBUSDT")).unwrap();
    assert!(
        b.contains(",L1,8,8,1.000,") && b.ends_with(",-,pick"),
        "{b}"
    );
    let md = fs::read_to_string(d.join("out/funnel-test.md")).unwrap();
    assert!(
        md.contains("| 4/8 to < 5/8 | 1 |") && md.contains("| >= 5/8 (the pick) | 1 |"),
        "{md}"
    );
    assert!(
        md.contains("(NS, not in c*)"),
        "A_fit lists NS beside the others: {md}"
    );
    // the frozen picks file is untouched by the funnel: A stays off with k 0
    let picks = fs::read_to_string(d.join("out/picks-test.csv")).unwrap();
    assert!(
        picks
            .lines()
            .any(|l| l.starts_with("AAAUSDT,true,") && l.contains(",off,0,0,")),
        "{picks}"
    );
}
