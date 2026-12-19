//! Tests of `sizelabels`: the counts read from the walk's matrices, the label order of prereg § 11, the Python-style number text, and the counts → labels path on a small synthetic walk.

use super::io::{FillRow, FillsFile};
use super::kernel::{NPAR, P_SCUTF, P_SCUTR};
use super::run::Causal;
use super::sizelabels::{
    conds, label_of, labels_run, pair_part, py_repr, walk_part, LabelArgs, NullSum, PartPair,
    StatRow, WalkPart,
};
use super::sizenull::{block, counts, write_block, Kind, SizeParams};
use std::collections::HashMap;
use std::fs;

fn fill(coin: u32, cap: f64) -> FillRow {
    FillRow {
        coin,
        d: 0.0,
        wend: 0.0,
        src: 0.0,
        rung: 0.0,
        sd: 1.0,
        ie: 0,
        t_in: 0,
        p_in: 1.0,
        level: 1.0,
        centre: 1.0,
        unit: 1.0,
        sec: 0,
        natf: 0.0,
        cap,
        t_out0: None,
    }
}

/// Seven coins: 1 – 6 ordinary (the capital of coin 3 is 2 000 $, the others 1 000 $), coin 7 is UAIUSDT.
fn fills_file() -> FillsFile {
    let mut syms = HashMap::new();
    let mut rows = Vec::new();
    for c in 1..=7u32 {
        syms.insert(
            c,
            if c == 7 {
                "UAIUSDT".to_string()
            } else {
                format!("C{c}USDT")
            },
        );
        // two rows of a coin: the capital is the FIRST row's
        rows.push(fill(c, if c == 3 { 2000.0 } else { 1000.0 }));
        rows.push(fill(c, 123.0));
    }
    FillsFile {
        meta: HashMap::new(),
        syms,
        rows,
    }
}

fn m_row(cell: f64, coin: f64, dd: f64) -> Vec<f64> {
    vec![cell, coin, dd, 0.0, 0.0, 0.0, 1.0]
}

fn row(cell: f64, coin: f64, net: f64) -> Vec<f64> {
    let mut r = vec![0.0; 13];
    r[0] = cell;
    r[1] = coin;
    r[9] = net;
    r
}

/// host: dd % [10, 9, 8, 8, 7, 6 | UAI 30], cell: [5, 9.5, 5, 4, 7, 5 | UAI 20]; host money ex-UAI 4.5 $, cell 6.0 $.
fn walk(label: &str, cut: usize) -> WalkPart {
    walk_named(label, cut, "host", "cell")
}

fn walk_named(label: &str, cut: usize, host_name: &str, cell_name: &str) -> WalkPart {
    let names = vec![host_name.to_string(), cell_name.to_string()];
    let host = [100.0, 90.0, 160.0, 80.0, 70.0, 60.0, 300.0];
    let cell = [50.0, 95.0, 100.0, 40.0, 70.0, 50.0, 200.0];
    let mut m = Vec::new();
    for (i, (h, c)) in host.iter().zip(&cell).enumerate() {
        let coin = f64::from(u32::try_from(i + 1).unwrap());
        m.push(m_row(0.0, coin, *h));
        m.push(m_row(1.0, coin, *c));
    }
    let rows = vec![
        row(0.0, 1.0, 100.0),
        row(0.0, 1.0, -50.0),
        row(0.0, 2.0, 40.0),
        row(0.0, 7.0, 200.0),
        row(1.0, 1.0, 90.0),
        row(1.0, 2.0, 30.0),
        row(1.0, 7.0, 50.0),
    ];
    let mut cs = HashMap::new();
    cs.insert(cell_name.to_string(), cut);
    walk_part(label, &fills_file(), &names, &m, &rows, cs).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn counts_of_a_pair_from_the_matrices() {
    let r = pair_part(&walk("r3-ph0", 12), "host", "cell").unwrap();
    assert!(close(r.host.stat.all, 30.0) && close(r.host.stat.ex, 10.0));
    assert!(close(r.host.stat.w5, 42.0), "w5 {}", r.host.stat.w5);
    assert!(
        close(r.host.money_ex, 4.5),
        "UAI left out: {}",
        r.host.money_ex
    );
    // the capital of a coin is its FIRST row's: coin 3 has 2 000 $, so 160 $ is 8 %
    assert!(close(r.observed.stat.all, 20.0) && close(r.observed.stat.ex, 9.5));
    assert!(close(r.observed.stat.w5, 31.5), "w5 {}", r.observed.stat.w5);
    assert!(close(r.observed.money_ex, 6.0));
    // of the host's five largest (coins 1, 2, 3, 4, 5; the tie at 8 % by index): lower at coins 1, 3, 4
    assert_eq!((r.observed.low, r.observed.low_mat), (3, 3));
    // the frozen rule counts the part; the material rule does not (`ex` is lower by 0.5 pp, not by 1 pp)
    assert!(counts(&r.host, &r.observed, false));
    assert!(!counts(&r.host, &r.observed, true));
    assert_eq!(r.cut_target, 12);
    assert!(pair_part(&walk("r3-ph0", 0), "host", "nope").is_err());
}

#[test]
fn money_sums_the_rows_of_a_coin_in_file_order() {
    // 100 bps and -50 bps of 500 $: the same sums `selnull::cell_of` adds
    let w = walk("r3-ph0", 0);
    let r = pair_part(&w, "host", "cell").unwrap();
    let want: f64 = (500.0 * 100.0 / 1e4 + 500.0 * -50.0 / 1e4) + 500.0 * 40.0 / 1e4;
    assert_eq!(r.host.money_ex.to_bits(), want.to_bits());
}

fn pp(dd_lower: bool, money_ok: bool, carriers: bool) -> PartPair {
    let host = StatRow {
        dd_all: 20.0,
        dd_ex: 20.0,
        w5: 80.0,
        money: 100.0,
        low5: 0.0,
        low5_mat: 0.0,
    };
    let cell = StatRow {
        dd_all: if dd_lower { 15.0 } else { 25.0 },
        dd_ex: if dd_lower { 15.0 } else { 25.0 },
        w5: 60.0,
        money: if money_ok { 95.0 } else { 50.0 },
        low5: if carriers { 5.0 } else { 0.0 },
        low5_mat: if carriers { 5.0 } else { 0.0 },
    };
    PartPair { host, cell }
}

fn bases() -> Vec<String> {
    ["r3", "r3", "r3", "r3", "r2", "r2", "r2", "r2"]
        .map(str::to_string)
        .to_vec()
}

/// Eight parts: the first `n` hold the three flags, the rest nothing.
fn eight(n: usize, flags: (bool, bool, bool)) -> Vec<PartPair> {
    (0..8)
        .map(|i| {
            if i < n {
                pp(flags.0, flags.1, flags.2)
            } else {
                pp(false, false, false)
            }
        })
        .collect()
}

fn lab(parts: &[PartPair], expo: f64, q: Option<f64>) -> &'static str {
    let null = q.map(|q_c| NullSum {
        q_c,
        q_c1: q_c,
        q_mat: q_c,
        n_ge: 0,
        draws: 1000,
    });
    label_of("0", parts, &bases(), expo, null.as_ref()).0
}

#[test]
fn the_first_label_that_applies() {
    let all = eight(8, (true, true, true));
    assert_eq!(lab(&all, 0.85, None), "LESS-SIZE");
    assert_eq!(lab(&all, 1.2, None), "MORE-SIZE");
    assert_eq!(lab(&all, 1.0, Some(0.001)), "SIGNAL-BY-COUNT");
    assert_eq!(lab(&all, 1.0, Some(0.01)), "NULL-NOMINAL");
    assert_eq!(lab(&all, 1.0, Some(0.2)), "COUNT-ONLY");
    assert_eq!(lab(&all, 1.0, None), "COUNT-ONLY");
    // 5 parts that count, all in base r3 (4) and r2 (1): not a signal by count whatever q is
    let five = eight(5, (true, true, true));
    assert_eq!(lab(&five, 1.0, Some(0.001)), "COUNT-ONLY");
    // dd lower in 6 parts, money fails in all of them
    let bought = eight(6, (true, false, true));
    assert_eq!(lab(&bought, 1.0, None), "DD-BOUGHT-WITH-MONEY");
    // dd lower in 5, money fails in 3 of them only
    let mixed: Vec<PartPair> = (0..8)
        .map(|i| match i {
            0..=1 => pp(true, true, true),
            2..=4 => pp(true, false, true),
            _ => pp(false, false, false),
        })
        .collect();
    assert_eq!(lab(&mixed, 1.0, None), "MIXED");
    // dd and money in 6 parts, the carriers fail in 4 of them (k = 2)
    let few: Vec<PartPair> = (0..8)
        .map(|i| match i {
            0..=1 => pp(true, true, true),
            2..=5 => pp(true, true, false),
            _ => pp(false, false, false),
        })
        .collect();
    assert_eq!(lab(&few, 1.0, None), "CARRIED-BY-FEW");
    assert_eq!(
        lab(&eight(2, (true, true, true)), 1.0, None),
        "NO-DD-EFFECT"
    );
}

#[test]
fn the_count_of_sizenull_is_compared_with_the_rule() {
    let two = eight(2, (true, true, true));
    let (_, d) = label_of("2", &two, &bases(), 1.0, None);
    assert_eq!((d.k, d.mismatch.as_str()), (2, ""));
    let (_, d) = label_of("3", &two, &bases(), 1.0, None);
    assert_eq!(d.mismatch, "sizenull k_cell 3 vs glue 2");
}

#[test]
fn material_conditions_need_a_margin() {
    let h = StatRow {
        dd_all: 20.0,
        dd_ex: 20.0,
        w5: 80.0,
        money: 100.0,
        low5: 0.0,
        low5_mat: 0.0,
    };
    let c = StatRow {
        dd_all: 19.5,
        dd_ex: 19.5,
        w5: 70.0,
        money: 95.0,
        low5: 4.0,
        low5_mat: 2.0,
    };
    assert!(conds(&h, &c, false).all());
    let m = conds(&h, &c, true);
    assert!(!m.dd && m.money && !m.carriers, "{m:?}");
}

#[test]
fn numbers_print_as_python_prints_them() {
    for (x, want) in [
        (20.0, "20.0"),
        (65.77685, "65.77685"),
        (2074.1, "2074.1"),
        (0.0001, "0.0001"),
        (1e-7, "1e-07"),
        (1.5e-5, "1.5e-05"),
        (1e16, "1e+16"),
        (-0.0, "-0.0"),
        (f64::NAN, "nan"),
    ] {
        assert_eq!(py_repr(x), want);
    }
}

/// The counts of a cut cell written as `sizenull --draws 0` writes them (by `write_block`), then read back into the labels.
#[test]
fn counts_to_labels_on_two_parts() {
    let dir = std::env::temp_dir().join(format!("sizelabels-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let cname = "ctrl-live-scut1-f0.25";
    let p = SizeParams {
        host: "ctrl-live".to_string(),
        cell: cname.to_string(),
        draws: 0,
        seed0: 7,
        threads: 1,
        causal: Causal {
            natr_k: None,
            cut_caps: None,
            exit_msgs: false,
        },
        natr_k_by_base: HashMap::new(),
        full: false,
        check_full: false,
    };
    let parts: Vec<_> = ["r3-ph0", "r2-ph0"]
        .iter()
        .map(|l| pair_part(&walk_named(l, 7, "ctrl-live", cname), "ctrl-live", cname).unwrap())
        .collect();
    let cdir = dir.join("counts").join(cname);
    fs::create_dir_all(&cdir).unwrap();
    write_block(&cdir, &p, Kind::Cut, &parts, &block(&p, &parts)).unwrap();
    // size.tsv of the two runs: the cell holds 80 % of the host's $-seconds
    let mut runs = String::new();
    for l in ["r3-ph0", "r2-ph0"] {
        let rd = dir.join("out").join(l);
        fs::create_dir_all(&rd).unwrap();
        fs::write(
            rd.join("size.tsv"),
            format!("cell\tfills\tdollar_seconds\nctrl-live\t10\t1000\n{cname}\t10\t800\n"),
        )
        .unwrap();
        runs.push_str(&format!(
            "{l}\t{}\t0\tnofills.tsv\t{}\n",
            &l[..2],
            rd.display()
        ));
    }
    fs::write(dir.join("runs.tsv"), runs).unwrap();
    let mut par = vec!["0".to_string(); NPAR];
    par[P_SCUTR] = "1".to_string();
    par[P_SCUTF] = "0.25".to_string();
    let cells = format!(
        "ctrl-live\t0.0\t0\t{}\n{cname}\t0.0\t0\t{}\n",
        vec!["0"; NPAR].join("\t"),
        par.join("\t")
    );
    fs::write(dir.join("cells.tsv"), cells).unwrap();
    labels_run(&LabelArgs {
        runs: &dir.join("runs.tsv"),
        cells: &dir.join("cells.tsv"),
        counts: &dir.join("counts"),
        null_dir: &dir.join("null"),
        out: &dir.join("labels"),
        hosts: &["ctrl-live".to_string()],
        ctrl: "ctrl-live",
    })
    .unwrap();
    let csv = fs::read_to_string(dir.join("labels").join("labels.csv")).unwrap();
    let line = csv.lines().nth(1).unwrap();
    let f: Vec<&str> = line.split(',').collect();
    // both parts count by the frozen rule (k 2), none by the material rule (k_mat 0), exposure 0.8 < 0.9: the label is LESS-SIZE whatever the count
    assert_eq!(
        &f[..8],
        &[cname, "ctrl-live", "LESS-SIZE", "2", "2", "0", "1", "1"]
    );
    assert_eq!(f.get(22), Some(&"0.8000"));
    let md = fs::read_to_string(dir.join("labels").join("labels.md")).unwrap();
    assert!(md.contains("| not nulled |"), "{md}");
    assert!(
        md.ends_with("sizenull-vs-glue count mismatches: 0.\n"),
        "{md}"
    );
    let pcsv = fs::read_to_string(dir.join("labels").join("parts.csv")).unwrap();
    assert!(
        pcsv.contains(",r3-ph0,30.0,20.0,10.0,9.5,42.0,31.5,4.5,6.0,3,1,1,1"),
        "{pcsv}"
    );
    let _ = fs::remove_dir_all(&dir);
}
