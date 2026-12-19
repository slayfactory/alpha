//! TK-1125 spec v8 § 7: tests of `regimechoice` (a planted effect, pure noise, equal choices, a degenerate cell, a twin pick, the pure rules).

use super::blocknull::sm;
use super::regimechoice::{
    ceil75, degenerate_cells, distinct, require_inputs, run, run_registered, step4, Opts,
};
use super::regimer4_tests::put_f64;
use crate::wickfit::regime::{Cell, Kind};
use std::fs;
use std::path::{Path, PathBuf};

const COINS: [&str; 4] = ["AAAUSDT", "BBBUSDT", "CCCUSDT", "DDDUSDT"];

fn u(seed: u64, k: &str, i: u64) -> f64 {
    let h = k.bytes().fold(seed, |a, b| sm(a ^ u64::from(b)));
    (sm(h ^ i) % 2001) as f64 / 100.0 - 10.0
}

/// What a cell does in a part: `Plant` gives every coin 30 $ (+0.5 $ a choice index unless `flat`), `Noise` a random delta.
#[derive(Clone, Copy)]
enum Eff {
    Plant { flat: bool },
    Noise,
}

fn labels() -> Vec<(String, usize)> {
    let mut v = Vec::new();
    for m in ["A", "B"] {
        for (bi, b) in ["r2", "r3"].iter().enumerate() {
            for ph in 0..4 {
                v.push((format!("{m}-{b}-ph{ph}"), bi * 4 + ph));
            }
        }
    }
    v
}

fn write_null(dir: &Path, seed: u64, cells: &[(&str, Eff)]) -> PathBuf {
    let mut pf = String::new();
    for (label, h) in labels() {
        let d = dir.join(&label);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("syms.txt"), COINS.join("\n") + "\n").unwrap();
        let mut obs = String::from("variant,sym,cap,fills,n_ref,net,dd\n");
        for s in COINS {
            obs.push_str(&format!("base,{s},1000,5,0,0,5\n"));
        }
        for (cell, eff) in cells {
            for (ci, s) in COINS.iter().enumerate() {
                let net = match eff {
                    Eff::Plant { flat } => 30.0 + if *flat { 0.0 } else { 0.5 * h as f64 },
                    Eff::Noise => u(seed, &format!("{label}{cell}obs"), ci as u64),
                };
                obs.push_str(&format!("{cell},{s},1000,5,1,{net},5\n"));
            }
            for tg in ["r1", "r4"] {
                let rows: Vec<Vec<f64>> = (0..500u64)
                    .map(|dr| {
                        let mut r = vec![4.0, 0.0];
                        for ci in 0..4u64 {
                            r.push(u(seed, &format!("{label}{cell}{tg}"), dr * 4 + ci));
                        }
                        r
                    })
                    .collect();
                put_f64(&d.join(format!("draws-{cell}-{tg}.f64")), &rows);
            }
        }
        fs::write(d.join("obs.csv"), obs).unwrap();
        pf.push_str(&format!("{label}\tf\tc\n"));
    }
    let f = dir.join("parts.tsv");
    fs::write(&f, pf).unwrap();
    f
}

fn cell(name: &str) -> Cell {
    let w: usize = name
        .split('-')
        .nth(1)
        .unwrap()
        .trim_start_matches('w')
        .parse()
        .unwrap();
    Cell::new(Kind::C1, w, 90, 0, 0)
}

fn opts(dir: &Path, parts: PathBuf, names: &[&str], out: &str) -> Opts {
    Opts {
        parts,
        null: dir.to_path_buf(),
        out: dir.join(out),
        cells: names.iter().map(|n| cell(n)).collect(),
        gate: [None, None],
        twins: [None, None],
        v5_null: None,
    }
}

/// The csv line of a cell: (l4, final, k).
fn read(out: &Path, name: &str) -> (String, String, String) {
    let t = fs::read_to_string(out.join("choice-cells.csv")).unwrap();
    let l = t
        .lines()
        .find(|l| l.starts_with(&format!("{name},")))
        .unwrap();
    let f: Vec<&str> = l.split(',').collect();
    (f[2].to_string(), f[3].to_string(), f[5].to_string())
}

#[test]
fn a_planted_effect_is_v1_and_passes_the_split_while_noise_cells_are_not() {
    let t = tempfile::tempdir().unwrap();
    let cells = [
        ("c1-w1-q90", Eff::Noise),
        ("c1-w5-q90", Eff::Noise),
        ("c1-w15-q90", Eff::Plant { flat: false }),
    ];
    let parts = write_null(t.path(), 7, &cells);
    let names: Vec<&str> = cells.iter().map(|c| c.0).collect();
    run(&opts(t.path(), parts, &names, "o")).unwrap();
    let out = t.path().join("o");
    let (l4, fin, k) = read(&out, "c1-w15-q90");
    assert_eq!(
        (l4.as_str(), fin.as_str(), k.as_str()),
        ("V1", "V1; 181-bar not checked", "8")
    );
    for n in ["c1-w1-q90", "c1-w5-q90"] {
        assert_ne!(read(&out, n).0, "V1", "{n}");
    }
    let sp = fs::read_to_string(out.join("choice-split.csv")).unwrap();
    assert!(
        sp.lines()
            .any(|l| l.contains("c1-w15-q90") && l.ends_with(",true")),
        "{sp}"
    );
}

#[test]
fn pure_noise_never_reaches_v1_in_many_seeds() {
    for seed in 0..12u64 {
        let t = tempfile::tempdir().unwrap();
        let cells = [
            ("c1-w1-q90", Eff::Noise),
            ("c1-w5-q90", Eff::Noise),
            ("c1-w15-q90", Eff::Noise),
            ("c1-w30-q90", Eff::Noise),
        ];
        let parts = write_null(t.path(), seed, &cells);
        let names: Vec<&str> = cells.iter().map(|c| c.0).collect();
        run(&opts(t.path(), parts, &names, "o")).unwrap();
        for n in &names {
            assert_ne!(read(&t.path().join("o"), n).0, "V1", "seed {seed} {n}");
        }
    }
}

#[test]
fn equal_choices_are_merged_and_the_cell_is_vu() {
    let t = tempfile::tempdir().unwrap();
    let cells = [
        ("c1-w1-q90", Eff::Noise),
        ("c1-w15-q90", Eff::Plant { flat: true }),
    ];
    let parts = write_null(t.path(), 3, &cells);
    run(&opts(t.path(), parts, &["c1-w1-q90", "c1-w15-q90"], "o")).unwrap();
    let (l4, _, k) = read(&t.path().join("o"), "c1-w15-q90");
    assert_eq!((l4.as_str(), k.as_str()), ("VU", "1"));
}

#[test]
fn a_degenerate_cell_has_no_label_and_is_out_of_the_bar() {
    let t = tempfile::tempdir().unwrap();
    let cells = [
        ("c1-w1-q90", Eff::Noise),
        ("c1-w5-q90", Eff::Noise),
        ("c1-w15-q90", Eff::Plant { flat: false }),
    ];
    let parts = write_null(t.path(), 5, &cells);
    let gate = t.path().join("gate");
    fs::create_dir_all(&gate).unwrap();
    fs::write(
        gate.join("wall.txt"),
        "degenerate cells:\n  c1-w15-q90 12/50 DEGENERATE\n  c1-w5-q90 1/50\n",
    )
    .unwrap();
    let mut o = opts(
        t.path(),
        parts.clone(),
        &["c1-w1-q90", "c1-w5-q90", "c1-w15-q90"],
        "with",
    );
    o.gate = [Some(gate), None];
    run(&o).unwrap();
    let (l4, _, _) = read(&t.path().join("with"), "c1-w15-q90");
    assert_eq!(l4, "degenerate");
    // the bars equal those of the run that never had the cell (the planted cell is the last: the other cells keep their permutations)
    run(&opts(
        t.path(),
        parts,
        &["c1-w1-q90", "c1-w5-q90"],
        "without",
    ))
    .unwrap();
    let bars = |d: &str| fs::read_to_string(t.path().join(d).join("choice-bars.csv")).unwrap();
    assert_eq!(bars("with"), bars("without"));
}

#[test]
fn a_twin_pick_reads_as_a_re_reading_never_as_v1() {
    let t = tempfile::tempdir().unwrap();
    let cells = [
        ("c1-w1-q90", Eff::Noise),
        ("c1-w15-q90", Eff::Plant { flat: false }),
    ];
    let parts = write_null(t.path(), 9, &cells);
    let tw = t.path().join("twins-A.csv");
    fs::write(
        &tw,
        "v6_cell,v5_cell,refused_v6,refused_v5,both,union,jaccard,empty\nc1-w15-q90,c1-w60-q90,10,10,9,10,0.900000,false\n",
    )
    .unwrap();
    let mut o = opts(t.path(), parts, &["c1-w1-q90", "c1-w15-q90"], "o");
    o.twins = [Some(tw), None];
    run(&o).unwrap();
    let (l4, fin, _) = read(&t.path().join("o"), "c1-w15-q90");
    assert_eq!(l4, "V1");
    assert!(fin.starts_with("re-reading of v5 c1-w60-q90"), "{fin}");
}

#[test]
fn the_pure_rules_ceil_distinct_step4_and_the_degenerate_list() {
    assert_eq!([4, 5, 6, 7, 8].map(ceil75), [3, 4, 5, 6, 6]);
    // two choices equal in both parts merge; one money change 2e-6 apart does not
    let s = |r: f64, m: f64| vec![(r, m), (r, m)];
    assert_eq!(
        distinct(&[s(3.0, 1.0), s(3.0, 1.0), s(3.0, 1.0 + 2e-6), s(4.0, 1.0)]),
        vec![0, 2, 3]
    );
    assert_eq!(step4(3, 3, 0, true), "VU");
    assert_eq!(step4(8, 6, 0, true), "V1");
    assert_eq!(step4(8, 5, 0, true), "V0");
    assert_eq!(step4(8, 6, 0, false), "V0");
    assert_eq!(step4(8, 0, 6, true), "VC");
    let w = "x\n  c1-w1-q90 5/50 DEGENERATE\n  c2-w5-lo70-hi90 2/50\n  k1-w1-q90 9/60 DEGENERATE\n";
    assert_eq!(
        degenerate_cells(w).into_iter().collect::<Vec<_>>(),
        vec!["c1-w1-q90", "k1-w1-q90"]
    );
}

#[test]
fn a_cell_absent_from_a_part_stops_the_reading_amendment_a1() {
    let t = tempfile::tempdir().unwrap();
    let cells = [
        ("c1-w1-q90", Eff::Noise),
        ("c1-w15-q90", Eff::Plant { flat: false }),
    ];
    let parts = write_null(t.path(), 4, &cells);
    // drop one cell's rows from one part's obs.csv: the cell is absent there
    let obs = t.path().join("A-r2-ph0").join("obs.csv");
    let kept: Vec<String> = fs::read_to_string(&obs)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with("c1-w15-q90,"))
        .map(str::to_string)
        .collect();
    fs::write(&obs, kept.join("\n") + "\n").unwrap();
    let e = run(&opts(t.path(), parts, &["c1-w1-q90", "c1-w15-q90"], "o")).unwrap_err();
    let msg = format!("{e:#}");
    assert!(
        msg.contains("1 (cell, part) absent") && msg.contains("c1-w15-q90 in A-r2-ph0"),
        "{msg}"
    );
}

#[test]
fn the_registered_reading_needs_the_gate_and_the_twin_inputs_amendment_a2() {
    let t = tempfile::tempdir().unwrap();
    let cells = [("c1-w1-q90", Eff::Noise), ("c1-w15-q90", Eff::Noise)];
    let parts = write_null(t.path(), 6, &cells);
    let mut o = opts(t.path(), parts, &["c1-w1-q90", "c1-w15-q90"], "o");
    // none given: all four are named and nothing is written
    let msg = format!("{:#}", run_registered(&o).unwrap_err());
    for a in ["--gate-a", "--gate-b", "--twins-a", "--twins-b"] {
        assert!(msg.contains(a), "{msg}");
    }
    assert!(!t.path().join("o").exists());
    // one missing: only that one is named
    let some = |n: &str| Some(t.path().join(n));
    o.gate = [some("ga"), some("gb")];
    o.twins = [some("ta"), None];
    let msg = format!("{:#}", require_inputs(&o).unwrap_err());
    assert!(
        msg.contains("--twins-b") && !msg.contains("--gate-a") && !msg.contains("--twins-a"),
        "{msg}"
    );
    // all four given: the check passes (the files are read later)
    o.twins = [some("ta"), some("tb")];
    assert!(require_inputs(&o).is_ok());
}
