//! Tests of the join of the evaluator's box dumps to the walk-forward panels (TK-1110 gate G0).

use super::super::eval::dump_rec;
use super::super::select::Panel;
use super::super::walk::VarOut;
use super::*;

/// Dump records of the evaluator (money in percent of the deposit, multiples of 1e-4 so the fixed point is exact).
fn recs(n: u64) -> Vec<VarOut> {
    (0..n)
        .map(|t| {
            let mut v = VarOut {
                id: t * 5,
                cells: 1 + t % 4,
                unres: u32::try_from(t % 3).unwrap(),
                ..VarOut::default()
            };
            v.n = [
                u32::try_from(t % 7).unwrap(),
                u32::try_from(t % 5).unwrap(),
                u32::try_from(t % 11).unwrap(),
            ];
            let f = |k: i64| k as f64 / 10_000.0;
            v.sum = [f(-(t as i64) * 130), f(-(t as i64) * 17), f(t as i64 * 90)];
            for (m, x) in v.net.iter_mut().enumerate() {
                *x = f(((t * 7 + m as u64 * 13 + t * m as u64 * 3) % 601) as i64 - 300);
            }
            v
        })
        .collect()
}

/// The fixed-point month nets the join must give for a record.
fn want_net(r: &VarOut) -> [i32; NM] {
    let mut n = [0i32; NM];
    for (d, s) in n.iter_mut().zip(&r.net) {
        *d = (s * 10_000.0).round() as i32;
    }
    n
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xselect-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("dump")).unwrap();
    d
}

/// A run directory: the boxes `rs` spread over `files` dump files (round robin), `run.json` with `variants`.
fn run_dir(name: &str, rs: &[VarOut], files: usize, variants: u64) -> PathBuf {
    let d = tmp(name);
    let mut bufs = vec![Vec::new(); files];
    for (i, r) in rs.iter().enumerate() {
        dump_rec(&mut bufs[i % files], r);
    }
    for (w, b) in bufs.iter().enumerate() {
        fs::write(d.join("dump").join(format!("dump-{w}.bin")), b).unwrap();
    }
    fs::write(d.join("run.json"), format!("{{\"variants\": {variants}}}")).unwrap();
    d
}

#[test]
fn a_box_record_survives_the_dump_format() {
    for r in recs(40) {
        let mut b = Vec::new();
        dump_rec(&mut b, &r);
        assert_eq!(b.len(), DUMP_BYTES);
        let d = decode_rec(&b);
        assert_eq!(
            (d.id, d.cells, d.net, d.unres),
            (r.id, r.cells, want_net(&r), r.unres)
        );
        assert_eq!(d.n, r.n);
        let fx = |x: f64| (x * 10_000.0).round() as i64;
        assert_eq!(d.sum, [fx(r.sum[0]), fx(r.sum[1]), fx(r.sum[2])]);
    }
}

#[test]
fn the_rows_do_not_depend_on_the_file_a_box_was_written_to() {
    let rs = recs(37);
    let v: u64 = rs.iter().map(|r| r.cells).sum();
    let (a, b) = (run_dir("order-a", &rs, 1, v), run_dir("order-b", &rs, 5, v));
    let (ra, rb) = (Run::open(&a).unwrap(), Run::open(&b).unwrap());
    assert_eq!(ra.recs, rb.recs);
    assert!(ra.recs.windows(2).all(|w| w[0].id < w[1].id));
    assert_eq!(ra.variants, v);
}

#[test]
fn an_incomplete_join_is_an_error() {
    let rs = recs(10);
    let v: u64 = rs.iter().map(|r| r.cells).sum();
    let d = run_dir("short", &rs, 2, v + 1);
    let e = Run::open(&d).err().unwrap().to_string();
    assert!(e.contains("incomplete"), "{e}");
    // a dump file cut inside a box is refused
    let d = run_dir("cut", &rs, 1, v);
    let f = d.join("dump").join("dump-0.bin");
    let mut b = fs::read(&f).unwrap();
    b.pop();
    fs::write(&f, b).unwrap();
    assert!(Run::open(&d).is_err());
}

/// The panel of box records gives the walk-forward of the panel with one row per variant: the same picks' numbers,
/// the same counts above the pick, the same differences to the base (G0: a box stands for its cells).
#[test]
fn the_panel_of_boxes_equals_the_panel_of_variants() {
    let rs = recs(45);
    let v: u64 = rs.iter().map(|r| r.cells).sum();
    let d = run_dir("boxes", &rs, 3, v);
    let runs = vec![Run::open(&d).unwrap()];
    let base_id = rs[4].id;
    let pi = PanelIn {
        name: "T".into(),
        line: "K0N".into(),
        base: (0, base_id),
        runs: vec![0],
        keep: Vec::new(),
    };
    let (boxes, brow, records) = build_panel(&runs, &pi).unwrap();
    assert_eq!(records, 45);
    assert_eq!(boxes.total_cells(), v + 1, "the base cell is one more row");
    // one row per variant: a box of `c` cells becomes `c` equal rows; the base row last
    let mut rows: Vec<Vec<i32>> = Vec::new();
    for r in &rs {
        for _ in 0..r.cells {
            rows.push(want_net(r).to_vec());
        }
    }
    rows.push(want_net(&rs[4]).to_vec());
    let flat = MemPanel::from_rows(&rows);
    assert_eq!(flat.n() as u64, v + 1);
    for rule in [Rule::Total, Rule::MonthsUpThenTotal] {
        for window in [Window::Expanding, Window::Rolling(6)] {
            let mut c = WfCfg::new(12);
            c.rule = rule;
            c.window = window;
            c.min_train = 5;
            c.null_draws = 0;
            c.base_row = Some(brow);
            let a = walk_forward(&boxes, &c).unwrap();
            c.base_row = Some(flat.n() - 1);
            let b = walk_forward(&flat, &c).unwrap();
            assert_eq!(a.n_trials, b.n_trials);
            assert_eq!(a.folds.len(), b.folds.len());
            for (x, y) in a.folds.iter().zip(&b.folds) {
                assert_eq!(
                    (x.train_sum, x.test_net, x.test_above, x.delta, x.base_test),
                    (y.train_sum, y.test_net, y.test_above, y.delta, y.base_test),
                    "{rule:?} {window:?} fold {}",
                    x.fold
                );
            }
        }
    }
}

#[test]
fn the_row_tag_names_the_run_and_the_variant() {
    let t = tag_of(3, 123_456_789);
    assert_eq!(t >> 40, 3);
    assert_eq!(t & ((1 << 40) - 1), 123_456_789);
}

#[test]
fn the_read_days_labels_are_the_16_buckets_and_the_17th() {
    let l = labels17();
    assert_eq!(l.len(), NM);
    assert_eq!(
        (l[0].as_str(), l[4].as_str(), l[5].as_str(), l[15].as_str()),
        ("2025-08", "2025-12", "2026-01", "2026-11")
    );
}

#[test]
fn the_whole_reading_runs_on_a_small_join() {
    let rs = recs(60);
    let v: u64 = rs.iter().map(|r| r.cells).sum();
    let d = run_dir("whole", &rs, 2, v);
    let pf = tmp("whole-panels").join("panels.txt");
    fs::write(
        &pf,
        format!(
            "# one panel\npanel SMALL line=K0N base={}:0 runs={}\n",
            d.display(),
            d.display()
        ),
    )
    .unwrap();
    let out = tmp("whole-out");
    let mk = |threads: usize| XsOpts {
        panels: pf.clone(),
        out: out.clone(),
        draws: 20,
        seed: 1110,
        threads,
        min_train: 5,
    };
    // the run has no `entry` in run.json: the picks are named «(no source)», the numbers do not need it
    run(mk(1)).unwrap();
    let a = fs::read_to_string(out.join("summary.csv")).unwrap();
    run(mk(3)).unwrap();
    let b = fs::read_to_string(out.join("summary.csv")).unwrap();
    assert_eq!(a, b, "the report does not depend on the thread count");
    assert_eq!(a.lines().count(), 1 + PROCS.len());
    let txt = fs::read_to_string(out.join("SMALL.txt")).unwrap();
    for w in [
        "total-expanding",
        "monthsup-reversed",
        "PANEL LABEL",
        "read days",
    ] {
        assert!(txt.contains(w), "{w}:\n{txt}");
    }
    assert!(fs::read_to_string(out.join("leads.txt"))
        .unwrap()
        .contains("headline readings"));
}
