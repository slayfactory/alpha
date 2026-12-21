//! Tests of the one-pool pass of `retune run` (TK-1125 engine speed): the last readable day each block had in the sequential run, the loading of every block at once, the dump formatted by several threads.

use super::book::DAY_MS;
use super::driver::{
    block_last_days, parse_blocks, plan_cells, prepare_blocks, write_dump, CpData, DumpLot, RunArgs,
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
        dump_bars: false,
        coin_ban: None,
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
    assert!(
        ids.windows(2)
            .all(|w| w[0].parse::<u32>().unwrap() <= w[1].parse::<u32>().unwrap()),
        "{ids:?}"
    );
}
