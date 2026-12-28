//! Tests of the one-pool pass of `retune run` (TK-1125 engine speed): the last readable day each block had in the sequential run, the loading of every block at once, the dump formatted by several threads. A job that panics, or a cell that goes missing, is a hard error of the run, never a quiet hole in the output.

use super::book::DAY_MS;
use super::driver::{
    block_last_days, catch_job, par_each, parse_blocks, plan_cells, prepare_blocks, settle_jobs,
    write_dump, write_dump_with, CellDump, CpData, DumpLot, RunArgs,
};
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickentry::engine::Fill;
use crate::wickentry::run::parse_base;
use crate::wickwalk::tape::DAY1;

fn tmp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tk1125-pool-test-{}-{name}", std::process::id()))
}

fn args(
    blocks: &str,
    ctx_root: &std::path::Path,
    out: &std::path::Path,
    threads: usize,
) -> RunArgs {
    RunArgs {
        stage: "t".to_string(),
        cells: out.join("none.tsv"),
        ctx_root: ctx_root.to_path_buf(),
        blocks: parse_blocks(blocks).unwrap(),
        phases: vec![0],
        threads,
        d0: 10_000.0,
        out: out.to_path_buf(),
        root: None,
        only: Vec::new(),
        pilot: false,
        marks: true,
        timeout_s: None,
        dump_pos: false,
        dump_fills: true,
        no_overlays: false,
        coin_ban: None,
        dump_bars: false,
        lot_drop: None,
        mark_rows: Vec::new(),
        crossed_first_pass: false,
    }
}

/// Block `k` reads `max(first, the end of blocks 0..=k)`: October still reads to 13.11 (its own end is earlier), November to the 30th, December to the 18th; a later `first` is never lowered.
#[test]
fn block_last_days_follow_the_sequential_lift_and_never_lower() {
    let b = parse_blocks(
        "2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18",
    )
    .unwrap();
    assert_eq!(block_last_days(&b, DAY1), vec![DAY1, DAY1 + 17, DAY1 + 35]);
    assert_eq!(
        block_last_days(&b, DAY1 + 40),
        vec![DAY1 + 40, DAY1 + 40, DAY1 + 40]
    );
    assert_eq!(block_last_days(&b[..1], DAY1), vec![DAY1]);
}

fn write_ctx(root: &std::path::Path, key: &str, rows: &[(u32, &str, i64, i64)]) {
    let dir = root.join(key);
    std::fs::create_dir_all(&dir).unwrap();
    let mut w = String::from("coin\tsym\tD\twend\tsrc\tdfl\n");
    for (coin, sym, d, wend) in rows {
        w.push_str(&format!("{coin}\t{sym}\t{d}\t{wend}\t0\t1.0\n"));
    }
    std::fs::write(dir.join("windows.tsv"), w).unwrap();
    std::fs::write(dir.join("tk.tsv"), "").unwrap();
    std::fs::write(dir.join("rank.tsv"), "").unwrap();
}

/// Every block is loaded; each keeps its own last readable day, and its coins are in the order of their work (the bytes of the tick files of their windows' days), the heaviest first.
#[test]
fn prepare_blocks_loads_every_block_with_its_day_and_orders_the_coins_by_work() {
    let ctx = tmp("ctx-ok");
    let tape = tmp("tape-ok");
    let out = tmp("out-ok");
    let a = args(
        "2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30",
        &ctx,
        &out,
        4,
    );
    let d0 = a.blocks[0].t_lo() + 4 * DAY_MS;
    let d1 = a.blocks[1].t_lo() + 4 * DAY_MS;
    // coin 1 = 100 bytes of tape on the day, coin 2 = 5 000, coin 3 = 900
    for (sym, size) in [("AAAUSDT", 100usize), ("BBBUSDT", 5_000), ("CCCUSDT", 900)] {
        let dir = tape.join(sym);
        std::fs::create_dir_all(&dir).unwrap();
        let name = format!("{sym}-{}.tk", date_of_day(d0.div_euclid(DAY_MS)));
        std::fs::write(dir.join(name), vec![0u8; size]).unwrap();
    }
    write_ctx(
        &ctx,
        "2026-10",
        &[
            (1, "AAAUSDT", d0, d0 + 3_600_000),
            (2, "BBBUSDT", d0, d0 + 3_600_000),
            (3, "CCCUSDT", d0, d0 + 3_600_000),
        ],
    );
    write_ctx(&ctx, "2026-11", &[(1, "AAAUSDT", d1, d1 + 3_600_000)]);
    let cells = vec![(
        7u32,
        "r3:0.33:0:1:0;np=1".to_string(),
        parse_base("r3:0.33:0:1:0;np=1").unwrap(),
    )];
    let plan = plan_cells(&cells).unwrap();
    let days = block_last_days(&a.blocks, DAY1);
    let p = prepare_blocks(&plan, &a, &tape, &days).unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!((p[0].n_wins, p[0].last_day), (3, DAY1));
    assert_eq!((p[1].n_wins, p[1].last_day), (1, DAY1 + 17));
    // the coins come back by coin number (1, 2, 3); the order puts coin 2 (5 000 bytes), coin 3 (900), coin 1 (100) first
    let names: Vec<&str> = p[0]
        .order
        .iter()
        .map(|&i| p[0].coins[i].sym.as_str())
        .collect();
    assert_eq!(names, ["BBBUSDT", "CCCUSDT", "AAAUSDT"]);
    assert!(
        p[0].weights.windows(2).all(|w| w[0] >= w[1]),
        "{:?}",
        p[0].weights
    );
}

/// A block whose window starts after its last readable day stops the run, and the run's error is the first failing block in block order, whichever loader thread finished first.
#[test]
fn prepare_blocks_reports_the_first_failing_block_in_block_order() {
    let ctx = tmp("ctx-bad");
    let tape = tmp("tape-bad");
    let out = tmp("out-bad");
    let a = args(
        "2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18",
        &ctx,
        &out,
        3,
    );
    let ok = a.blocks[0].t_lo() + 4 * DAY_MS;
    // November and December both hold a window on a day past the last readable day of their block (the 30.11. block reads to 30.11.; the windows start on 1.12. and 19.12.)
    let late_nov = a.blocks[1].t_hi() + DAY_MS;
    let late_dec = a.blocks[2].t_hi() + DAY_MS;
    write_ctx(&ctx, "2026-10", &[(1, "AAAUSDT", ok, ok + 3_600_000)]);
    write_ctx(
        &ctx,
        "2026-11",
        &[(1, "AAAUSDT", late_nov, late_nov + 3_600_000)],
    );
    write_ctx(
        &ctx,
        "2026-12",
        &[(1, "AAAUSDT", late_dec, late_dec + 3_600_000)],
    );
    let cells = vec![(
        7u32,
        "r3:0.33:0:1:0;np=1".to_string(),
        parse_base("r3:0.33:0:1:0;np=1").unwrap(),
    )];
    let plan = plan_cells(&cells).unwrap();
    let days = block_last_days(&a.blocks, DAY1);
    let e = match prepare_blocks(&plan, &a, &tape, &days) {
        Ok(_) => panic!("both late windows must stop the run"),
        Err(e) => e.to_string(),
    };
    assert!(e.contains("block 2026-11"), "{e}");
    assert!(!e.contains("2026-12"), "{e}");
}

/// The dump of several (cell, phase)s formatted by four threads is the file the one-thread loop wrote, byte for byte, and the cells follow each other in their order.
#[test]
fn dump_of_many_cells_is_the_same_for_one_thread_and_four() {
    let fill = |sd: f64, ie: usize, t_in: i64, p_in: f64, t_out: i64, p_out: f64, net: f64| Fill {
        rung: 2,
        sd,
        ie,
        t_in,
        p_in,
        level: p_in,
        centre: 1.5,
        sigma: 0.0,
        unit: 0.0,
        target: 0.0,
        sec: 0,
        kx: ie,
        t_out,
        p_out,
        how: 0,
        net,
        mfe: 4.0,
        mae: -3.0,
        nth: 0,
        share: 0.0,
        nsame: 0,
        shape: crate::wickentry::macd::Shape::NONE,
        w: 1.0,
        m_in: f64::NAN,
        parts: 0,
        r: 0.0,
    };
    let specs = [
        "r3:0.33:0:1:0;np=1",
        "r3:0.4:0:1:0;np=1",
        "r3:0.5:0:1:0;np=1",
        "r3:0.6:0:1:0;np=1",
        "r3:0.7:0:1:0;np=1",
    ];
    let cells: Vec<(u32, String, _)> = specs
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                u32::try_from(10 + i).unwrap(),
                (*s).to_string(),
                parse_base(s).unwrap(),
            )
        })
        .collect();
    let plan = plan_cells(&cells).unwrap();
    let make = || -> Vec<CpData> {
        (0..specs.len())
            .map(|c| {
                let mut g = CpData::default();
                let t0 = 1_790_000_000_000i64 + 1_000_000 * i64::try_from(c).unwrap();
                for k in 0..(2 + c) {
                    let ki = i64::try_from(k).unwrap();
                    g.fd.push(DumpLot {
                        touch: None,
                        coin: 0,
                        job: 0,
                        pos: u32::try_from(k).unwrap() + 1,
                        win_d: t0 - 500,
                        f: fill(
                            if k % 2 == 0 { 1.0 } else { -1.0 },
                            k,
                            t0 + 10_000 * ki,
                            10.0 + ki as f64,
                            t0 + 10_000 * ki + 5_000,
                            10.5,
                            3.0 * ki as f64 - 2.0,
                        ),
                    });
                }
                g
            })
            .collect()
    };
    let mut files = Vec::new();
    for threads in [1usize, 4] {
        let out = tmp(&format!("dump-{threads}"));
        std::fs::create_dir_all(&out).unwrap();
        let a = args("a:2026-10-01:2026-10-31", &out, &out, threads);
        let mut cps = make();
        write_dump(&a, &plan, &mut cps, &["AAAUSDT".to_string()]).unwrap();
        files.push((
            std::fs::read(out.join("fills.tsv")).unwrap(),
            std::fs::read(out.join("positions-all.tsv")).unwrap(),
        ));
    }
    assert_eq!(files[0], files[1]);
    let fills = String::from_utf8(files[0].0.clone()).unwrap();
    // 2 + 3 + 4 + 5 + 6 lots, the cells in the order of the plan (ids 10 .. 14)
    let ids: Vec<&str> = fills
        .lines()
        .skip(1)
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    assert_eq!(ids.len(), 20);
    // the count of cells in the files equals the count scheduled
    let distinct: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(distinct.len(), specs.len(), "{distinct:?}");
    assert!(
        ids.windows(2)
            .all(|w| w[0].parse::<u32>().unwrap() <= w[1].parse::<u32>().unwrap()),
        "{ids:?}"
    );
}

/// The panic of a job comes back as its text, whether it was raised with a literal or a formatted message; a job that does not panic gives its value.
#[test]
fn catch_job_gives_the_text_of_a_panic() {
    assert_eq!(catch_job(|| 7), Ok(7));
    assert_eq!(
        catch_job(|| -> u8 { panic!("a literal") }),
        Err("a literal".to_string())
    );
    let k = 3;
    assert_eq!(
        catch_job(|| -> u8 { panic!("formatted {k}") }),
        Err("formatted 3".to_string())
    );
}

/// The workers' results come back in item order, whatever the thread count, and as many as the items.
#[test]
fn par_each_gives_every_result_once_in_item_order() {
    for threads in [0usize, 1, 4, 64] {
        let items: Vec<u64> = (0..37).collect();
        let r = par_each(threads, items, |k| format!("job {k}"), |k, x| (k, x * x)).unwrap();
        assert_eq!(r.len(), 37, "{threads} threads");
        for (i, (k, sq)) in r.iter().enumerate() {
            assert_eq!((*k, *sq), (i, (i * i) as u64), "{threads} threads");
        }
    }
    let none: Vec<u8> = par_each(4, Vec::<u8>::new(), |k| format!("job {k}"), |_, x| x).unwrap();
    assert!(none.is_empty());
}

/// A job that panics stops the run with an error that names it and carries the panic text; no result of the others is returned as if the run were whole.
#[test]
fn par_each_panicking_job_is_a_hard_error_naming_it() {
    for threads in [1usize, 4] {
        let items: Vec<usize> = (0..40).collect();
        let r = par_each(
            threads,
            items,
            |k| format!("cell {} phase 0", 100 + k),
            |k, x| {
                assert!(k != 17, "boom in {x}");
                x
            },
        );
        let e = r
            .expect_err("a panicking job must fail the run")
            .to_string();
        assert!(
            e.contains("cell 117 phase 0: panicked: "),
            "{threads} threads: {e}"
        );
        assert!(e.contains("boom in 17"), "{threads} threads: {e}");
        assert!(e.contains("jobs failed"), "{threads} threads: {e}");
    }
}

/// The check on what the workers handed back: a missing result, a doubled one, a failed job and a dead worker are each an error; a whole set is the results in job order.
#[test]
fn settle_jobs_accepts_only_a_whole_set() {
    let ok = |k: usize| (k, Ok::<u8, String>(u8::try_from(k).unwrap()));
    assert_eq!(
        settle_jobs(vec![ok(2), ok(0), ok(1)], 3, &[]).unwrap(),
        vec![0, 1, 2]
    );
    assert!(settle_jobs::<u8>(Vec::new(), 0, &[]).unwrap().is_empty());
    let e = settle_jobs(vec![ok(0), ok(2)], 3, &[])
        .unwrap_err()
        .to_string();
    assert!(e.contains("2 of 3 jobs came back"), "{e}");
    let e = settle_jobs(vec![ok(0), ok(0), ok(1)], 3, &[])
        .unwrap_err()
        .to_string();
    assert!(e.contains("3 of 3 jobs came back"), "{e}");
    let e = settle_jobs(vec![ok(0), ok(1)], 1, &[])
        .unwrap_err()
        .to_string();
    assert!(e.contains("2 of 1 jobs came back"), "{e}");
    let bad = (
        1usize,
        Err::<u8, String>("cell 11 phase 0: panicked: x".to_string()),
    );
    let e = settle_jobs(vec![ok(0), bad, ok(2)], 3, &[])
        .unwrap_err()
        .to_string();
    assert!(
        e.contains("cell 11 phase 0: panicked: x (1 of 3 jobs failed)"),
        "{e}"
    );
    let e = settle_jobs(
        vec![ok(0), ok(1)],
        2,
        &["a worker panicked outside its job: y".to_string()],
    )
    .unwrap_err()
    .to_string();
    assert!(e.contains("outside its job: y"), "{e}");
}

/// The five cells of the dump tests: ids 10 .. 14, one phase.
fn five_cells() -> super::driver::Plan {
    let cells: Vec<(u32, String, _)> = (0..5)
        .map(|i| {
            let s = format!("r3:0.{}:0:1:0;np=1", 33 + i);
            (10 + i, s.clone(), parse_base(&s).unwrap())
        })
        .collect();
    plan_cells(&cells).unwrap()
}

/// A formatter that panics on one (cell, phase) stops the dump with an error naming that cell, and no file of the dump is written.
#[test]
fn dump_with_a_panicking_cell_fails_the_run_naming_the_cell() {
    let plan = five_cells();
    for threads in [1usize, 4] {
        let out = tmp(&format!("dump-panic-{threads}"));
        std::fs::create_dir_all(&out).unwrap();
        let a = args("a:2026-10-01:2026-10-31", &out, &out, threads);
        let mut cps: Vec<CpData> = (0..5).map(|_| CpData::default()).collect();
        let e = write_dump_with(&a, &plan, &mut cps, |k, _, _, _| {
            assert!(k != 2, "no fills for cell {k}");
            CellDump::default()
        })
        .expect_err("a panicking cell must fail the dump")
        .to_string();
        assert!(
            e.contains("cell 12 phase 0: panicked: "),
            "{threads} threads: {e}"
        );
        assert!(e.contains("no fills for cell 2"), "{threads} threads: {e}");
        assert!(
            !out.join("fills.tsv").exists(),
            "{threads} threads: a file was written"
        );
        assert!(!out.join("positions-all.tsv").exists());
    }
}

/// A full dump has one piece of text per scheduled (cell, phase), in their order, for any thread count.
#[test]
fn dump_with_every_cell_merges_as_many_cells_as_scheduled() {
    let plan = five_cells();
    for threads in [1usize, 4] {
        let out = tmp(&format!("dump-count-{threads}"));
        std::fs::create_dir_all(&out).unwrap();
        let a = args("a:2026-10-01:2026-10-31", &out, &out, threads);
        let mut cps: Vec<CpData> = (0..5).map(|_| CpData::default()).collect();
        write_dump_with(&a, &plan, &mut cps, |k, _, _, _| CellDump {
            fills: format!("piece {k}\n"),
            ..CellDump::default()
        })
        .unwrap();
        let fills = std::fs::read_to_string(out.join("fills.tsv")).unwrap();
        let pieces: Vec<&str> = fills.lines().skip(1).collect();
        assert_eq!(
            pieces,
            ["piece 0", "piece 1", "piece 2", "piece 3", "piece 4"],
            "{threads} threads"
        );
    }
}
