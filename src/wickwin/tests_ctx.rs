//! Unit tests of the context exporter (`alpha::wickwin::ctx`, the Rust port of `wick_entry_export.py ctx`). The reference lines are printed by the Python exporter's own arithmetic (`known_mask`, `ladder_of`, `np.percentile(d, 15.0)`, `repr`) with
//! numpy 2.2.6 on the same small tables; the byte equality on the stored A / B contexts is `tools/p42/tk1125/ctx_gate.sh` (srv).

use super::ctx::{coin_floor, run, CtxOpts, MS0_A, MS1_A};
use super::tests::{tmp, write_m42};
use super::windows::Span;
use crate::wickfit::bars::{natr_window, read_minutes_into_span, Minutes};
use crate::wickfit::DAY0;
use crate::wickwalk::sizelabels::py_repr;
use std::fs;
use std::path::{Path, PathBuf};

const BURSTS: [(u32, f64, &str); 15] = [
    (0, 100_000.0, "2.5"),
    (0, 300_000.0, "3.1"),
    (0, 500_000.0, "NaN"),
    (0, 900_000.0, "0"),
    (0, 1_500_000.0, "4.2"),
    (0, 1_900_000.0, "2.2"),
    (0, 2_500_000.0, "5.5"),
    (0, 3_000_000.0, "3.3"),
    (0, 3_600_000.0, "6.1"),
    (1, 100_000.0, "0.00001234"),
    (1, 200_000.0, "0.00002"),
    (1, 300_000.0, "0.00003"),
    (1, 400_000.0, "0.0000456"),
    (1, 500_000.0, "0.000067"),
    (1, 600_000.0, "0.0001"),
];

/// The inputs of the two coins `AAA` (nine bursts, three wicks, a rank row) and `BBB` (six bursts, no wick, no rank row), the frozen and skipped sets, the rank table of 24 hours (`DAY0` is the last day).
fn fixture(tag: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let d = tmp(tag);
    let (inp, wins, m42, out) = (d.join("in"), d.join("wins"), d.join("m42"), d.join("out"));
    for p in [&inp, &wins, &m42] {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(inp.join("syms.txt"), "AAA\nBBB\n").unwrap();
    let mut a = String::from("coin\tt_first\tt_last\tdepth_sig\tcls\n");
    for (c, t, dep) in BURSTS {
        a += &format!("{c}\t{}\t{t}\t{dep}\tNaN\n", t - 1000.0);
    }
    fs::write(inp.join("attrs.tsv"), a).unwrap();
    fs::write(
        inp.join("events.tsv"),
        "sym\ttk\ttx\thalf\tside\nAAA\t120000\t100000\t1.5\t1\nAAA\t180000\t150000\tNaN\t-1\nAAA\t600000\t550000\t30\t1\n",
    )
    .unwrap();
    fs::write(inp.join("rank-syms.txt"), "AAA\n").unwrap();
    let rank: Vec<u8> = (0i16..24).flat_map(i16::to_le_bytes).collect();
    fs::write(inp.join("rank.i16"), rank).unwrap();
    fs::write(
        wins.join("frozen.tsv"),
        "w\tcoin\tD\twend\tvf\tnk\n0\t0\t4900000\t5500000\t1\t9\n1\t0\t2800000\t3400000\t1\t5\n2\t0\t7000000\t7600000\t1\t9\n3\t1\t2000000\t2600000\t1\t6\n",
    )
    .unwrap();
    fs::write(
        wins.join("skipped.tsv"),
        "w\tcoin\tD\twend\tvf\tnk\twhy\n0\t0\t1600000\t2200000\t0\t2\t2\n1\t0\t300000\t900000\t0\t0\t0\n2\t1\t1100000\t1700000\t0\t0\t1\n",
    )
    .unwrap();
    write_m42(&m42, "AAA", 3);
    (inp, wins, m42, out)
}

fn opts(f: &(PathBuf, PathBuf, PathBuf, PathBuf), only: &[&str]) -> CtxOpts {
    CtxOpts {
        inputs: f.0.clone(),
        rank_dir: None,
        wins: f.1.clone(),
        m42: f.2.clone(),
        span: Span::new(DAY0),
        ms0: 1_000_000,
        ms1: 6_000_000,
        only: only.iter().map(ToString::to_string).collect(),
        threads: 2,
        out: f.3.clone(),
        natr_look: crate::wickfit::LOOK,
        natr_dir: "natr".to_string(),
    }
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap()
}

#[test]
fn the_files_are_the_python_exporters() {
    let f = fixture("ctx-eq");
    let s = run(&opts(&f, &[])).unwrap();
    assert_eq!((s.coins, s.windows, s.natr_files), (2, 5, 1));
    // windows with wend > 1 000 000 and D < 6 000 000: the window ending at 900 000 and the one starting at 7 000 000 are out; a coin's windows by D; src 0 frozen, 1 + why skipped
    assert_eq!(
        read(&f.3.join("windows.tsv")),
        "coin\tsym\tD\twend\tsrc\tdfl\n0\tAAA\t1600000\t2200000\t3\tnan\n0\tAAA\t2800000\t3400000\t0\t2.68\n0\tAAA\t4900000\t5500000\t0\t2.47\n1\tBBB\t1100000\t1700000\t2\tnan\n1\tBBB\t2000000\t2600000\t0\t1.8085e-05\n"
    );
    assert_eq!(
        read(&f.3.join("tk.tsv")),
        "AAA\t120000,180000,600000\nBBB\t\n"
    );
    let ramp: Vec<String> = (0..24).map(|x| x.to_string()).collect();
    let zeros = vec!["0"; 24];
    assert_eq!(
        read(&f.3.join("rank.tsv")),
        format!("AAA\t{}\nBBB\t{}\n", ramp.join(","), zeros.join(","))
    );
    // the NATR of the coin with a minute file: the days DAY0 - 1 and DAY0, 1 440 values of f32 from the second day
    let mut m = Minutes::with_len(2 * 1440);
    assert!(read_minutes_into_span(&f.2.join("AAA.m42"), &mut m, DAY0).unwrap());
    let want: Vec<u8> = natr_window(&m)
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect();
    assert_eq!(want.len(), 1440 * 4);
    assert_eq!(fs::read(f.3.join("natr/AAA.f32")).unwrap(), want);
    assert!(!f.3.join("natr/BBB.f32").exists());
}

#[test]
fn only_keeps_the_named_coins() {
    let f = fixture("ctx-only");
    let s = run(&opts(&f, &["BBB"])).unwrap();
    assert_eq!((s.coins, s.windows, s.natr_files), (1, 2, 0));
    assert_eq!(read(&f.3.join("tk.tsv")), "BBB\t\n");
}

#[test]
fn a_window_in_both_sets_stops_the_export() {
    let f = fixture("ctx-dup");
    fs::write(
        f.1.join("skipped.tsv"),
        "w\tcoin\tD\twend\tvf\tnk\twhy\n0\t0\t2800000\t3400000\t0\t0\t0\n",
    )
    .unwrap();
    let e = run(&opts(&f, &[])).err().unwrap().to_string();
    assert!(e.contains("both sets"), "{e}");
}

#[test]
fn a_rank_table_of_another_length_stops_the_export() {
    let f = fixture("ctx-rank");
    let mut o = opts(&f, &[]);
    o.span = Span::new(DAY0 + 1);
    let e = run(&o).err().unwrap().to_string();
    assert!(e.contains("48"), "{e}");
}

#[test]
fn the_floor_is_the_15_percent_quantile_of_the_finite_positive_depths() {
    // np.percentile([2.5, 3.1, 4.2], 15.0) = 2.68; NaN, 0 and -1 are not depths; nothing left = NaN
    let a = coin_floor(&[2.5, f64::NAN, 3.1, 0.0, 4.2, -1.0]);
    assert!((a - 2.68).abs() < 1e-12, "{a}");
    assert!(coin_floor(&[f64::NAN, 0.0]).is_nan());
}

#[test]
fn the_month_defaults_are_the_a_month() {
    // 2026-10-14 00:00 UTC and 2026-11-14 00:00 UTC
    assert_eq!(MS0_A, 1_791_936_000_000);
    assert_eq!(MS1_A - MS0_A, 31 * 86_400_000);
}

#[test]
fn the_open_selector_columns_go_to_a_sidecar_and_windows_tsv_stays() {
    let plain = fixture("ctx-open-a");
    run(&opts(&plain, &[])).unwrap();
    assert!(!plain.3.join("windows-open.tsv").exists());
    // the same sets with a `selmask` column (the open build's files): tk.tsv and rank.tsv are byte for byte the same, windows.tsv differs only where the open variant computes a floor from fewer than MINKNOWN bursts (below)
    let f = fixture("ctx-open-b");
    for (file, sels) in [
        ("frozen.tsv", ["3", "1", "3", "2"].as_slice()),
        ("skipped.tsv", ["0", "1", "3"].as_slice()),
    ] {
        let text = read(&f.1.join(file));
        let mut out = String::new();
        for (k, l) in text.lines().enumerate() {
            let add = if k == 0 { "selmask" } else { sels[k - 1] };
            out += &format!("{l}\t{add}\n");
        }
        fs::write(f.1.join(file), out).unwrap();
    }
    let s = run(&opts(&f, &[])).unwrap();
    assert_eq!((s.coins, s.windows), (2, 5));
    // tk.tsv and rank.tsv are the same; windows.tsv differs only on the one row with 2 - 4 known bursts and a ladder (below), which the open variant gives a floor
    for name in ["tk.tsv", "rank.tsv"] {
        assert_eq!(read(&f.3.join(name)), read(&plain.3.join(name)), "{name}");
    }
    let (pl, op) = (
        read(&plain.3.join("windows.tsv")),
        read(&f.3.join("windows.tsv")),
    );
    let diff: Vec<(&str, &str)> = pl.lines().zip(op.lines()).filter(|(a, b)| a != b).collect();
    assert_eq!(pl.lines().count(), op.lines().count());
    // AAA at D = 1 600 000: known bursts 2.5 and 3.1 (nk 2): the stored rule says nan (fewer than MINKNOWN), the open variant the 15 % quantile of the two
    let want = format!(
        "0\tAAA\t1600000\t2200000\t3\t{}",
        py_repr(coin_floor(&[2.5, 3.1]))
    );
    assert_eq!(
        diff,
        vec![("0\tAAA\t1600000\t2200000\t3\tnan", want.as_str())]
    );
    // the sidecar, in the row order of windows.tsv: known bursts at D, catalogue wicks before D, the selector mask, the finite positive depths the floor comes from (AAA at 2 800 000: 5 known, a NaN and a zero among them, 3 depths; 0 = no floor: BBB at 1 100 000 has no known burst)
    assert_eq!(
        read(&f.3.join("windows-open.tsv")),
        "coin\tsym\tD\twend\tnk\tnw\tselmask\tfl_n\n0\tAAA\t1600000\t2200000\t2\t3\t0\t2\n0\tAAA\t2800000\t3400000\t5\t3\t1\t3\n0\tAAA\t4900000\t5500000\t9\t3\t3\t7\n1\tBBB\t1100000\t1700000\t0\t0\t3\t0\n1\tBBB\t2000000\t2600000\t6\t0\t2\t6\n"
    );
}
