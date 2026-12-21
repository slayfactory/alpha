//! Tests of the stage-B tables of the MACD exit (`macd_tables.rs`): S of SPEC § 5, the exit kinds, the split of the lots against the OFF row, the sums of a cell at one phase and the whole command on four synthetic passes.

use super::macd_tables::{
    cell_phase, cmd_macd_tables, kind_of, lot_stats, month_pct, score_s, Blk, Lot, MacdTablesArgs,
    BLOCKS, PHASES,
};
use std::collections::HashMap;
use std::path::PathBuf;

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("macd-tables-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn s_is_the_median_of_the_block_minima_less_half_their_spread() {
    // four phases, the min over blocks of m: 10 12 14 16 -> median 13, spread 6 -> S = 13 - 3
    assert_eq!(score_s(&[10.0, 12.0, 14.0, 16.0]), 10.0);
    assert_eq!(score_s(&[5.0, 5.0, 5.0, 5.0]), 5.0);
    // m(p, b) = 100 net 30 / days / D0: 600 $ in 31 days on 10 000 $
    let m = month_pct(600.0, 31.0, 10_000.0);
    assert!((m - 5.806_451_612_903_226).abs() < 1e-12);
}

#[test]
fn the_exit_kinds_follow_the_how_codes() {
    assert_eq!(kind_of(0), 0);
    assert_eq!(kind_of(1), 0);
    assert_eq!(kind_of(3), 1);
    assert_eq!(kind_of(21), 2);
    assert_eq!(kind_of(30), 3);
    assert_eq!(kind_of(33), 3);
    assert_eq!(kind_of(9), 4);
}

fn lot(coin: u32, sd: i8, t: i64, net: f64, how: u8) -> Lot {
    Lot {
        key: (coin, sd, t, 0),
        net,
        how,
        hold_s: 0.0,
    }
}

#[test]
fn the_lots_split_into_common_new_and_lost_against_the_off_row() {
    let off: HashMap<_, _> = [
        lot(1, -1, 100, 10.0, 0),
        lot(1, 1, 200, -4.0, 3),
        lot(2, -1, 300, 6.0, 0),
    ]
    .iter()
    .map(|l| (l.key, l.net))
    .collect();
    let cell = [
        lot(1, -1, 100, 7.0, 30), // common, the exit changed it by -3
        lot(3, 1, 400, 2.0, 30),  // new
        lot(3, 1, 500, 1.0, 21),  // new
    ];
    let s = lot_stats(&cell, &off);
    assert_eq!((s.common_n, s.new_n, s.lost_n), (1.0, 2.0, 2.0));
    assert_eq!((s.common_net, s.common_off_net), (7.0, 10.0));
    assert_eq!((s.new_net, s.lost_off_net), (3.0, 2.0));
    assert_eq!((s.kind_n[3], s.kind_n[2]), (2.0, 1.0));
    assert_eq!((s.side_n[0], s.side_n[1]), (1.0, 2.0));
    assert_eq!(s.sum_net, 10.0);
}

fn blk(net: f64, days: f64, n_pos: f64, peak: f64, fp: &str) -> Blk {
    Blk {
        days,
        n_pos,
        n_fills: n_pos * 2.0,
        net,
        peak_open: peak,
        mean_open: 1000.0,
        n_end: 1.0,
        end_net: 5.0,
        fp_in: fp.to_string(),
        fp_all: fp.to_string(),
        ..Blk::default()
    }
}

#[test]
fn a_cell_phase_sums_its_three_blocks_and_needs_all_three() {
    let (a, b, c) = (
        blk(300.0, 31.0, 100.0, 4_000.0, "a"),
        blk(-50.0, 30.0, 90.0, 6_000.0, "b"),
        blk(200.0, 18.0, 60.0, 5_000.0, "c"),
    );
    let cp = cell_phase(&[Some(&a), Some(&b), Some(&c)], Some(100.0), 10_000.0);
    assert!(cp.have);
    assert_eq!((cp.net, cp.n_pos, cp.n_fills), (450.0, 250.0, 500.0));
    assert_eq!((cp.peak, cp.min_block_net), (6_000.0, -50.0));
    assert!((cp.pos30_min - 90.0).abs() < 1e-9);
    assert_eq!(cp.no3, 350.0);
    assert!((cp.per_k - 450.0).abs() < 1e-9);
    assert_eq!(cp.fp_in, "a,b,c,");
    // a missing block: bar (p)
    assert!(!cell_phase(&[Some(&a), None, Some(&c)], None, 10_000.0).have);
}

#[test]
fn the_command_reads_four_passes_and_writes_the_three_files() {
    let root = tmp("cmd");
    for ph in PHASES {
        let d = root.join(format!("H-X-p{ph}"));
        let o = d.join("out");
        std::fs::create_dir_all(&o).unwrap();
        std::fs::write(
            d.join("cellmap.tsv"),
            "id\trole\tkind\trule\tmode\tintrabar\tfast\tslow\tsig\ttimer_k\ttarget_pct\tpre\ttail\n\
             0\toff\t-\t-\t0\t0\t0\t0\t0\t-1\t-\t0\t\n\
             1\tlattice\tm\tR\t1\t0\t2\t39\t15\t-1\t-\t1\t;mx=1\n\
             2\ttimer\tt\t-\t1\t0\t0\t0\t0\t3\t-\t0\t;mx=1\n",
        )
        .unwrap();
        let mut book = String::from("# d0=10000\ncell\tpart\tblock\tdays\tn_pos\tn_fills\tnet\tdd_pct\tn_end\tend_net\tn_netted\tnetted_net\tpeak_open\tmean_open\tfp_in\tfp_all\n");
        for (id, net) in [(0u32, 100.0), (1, 40.0), (2, 70.0)] {
            for (b, days) in BLOCKS.iter().zip([31.0, 30.0, 18.0]) {
                book.push_str(&format!(
                    "{id}\t{ph}\t{b}\t{days}\t120\t240\t{net}\t1\t0\t0\t0\t0\t5000\t1000\t{id}{b}\t{id}{b}\n"
                ));
            }
        }
        std::fs::write(o.join("book.tsv"), book).unwrap();
        std::fs::write(
            o.join("coin3.tsv"),
            "cell\tphase\tspan\tcoins\tc1_sym\tc1_net\tc2_sym\tc2_net\tc3_sym\tc3_net\n0\t0\ttune\t3\tA\t10\tB\t5\tC\t1\n",
        )
        .unwrap();
        let mut f = String::from("cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n");
        for (id, how) in [(0u32, 0u8), (1, 30), (2, 31)] {
            for t in [100, 200] {
                f.push_str(&format!(
                    "{id}\t{ph}\tj\t1\tAAA\t1\t1\t-1\t0\t1\t0\t{t}\t1\t1\t1\t{}\t1\t{how}\t0\t10\t0\t0\n",
                    t + 5
                ));
            }
        }
        std::fs::write(o.join("fills.tsv"), f).unwrap();
    }
    let out = root.join("tables");
    cmd_macd_tables(&MacdTablesArgs {
        host: "H-X".into(),
        dir: root.clone(),
        ref_book: None,
        ref_cell: None,
        ref_s: None,
        out: out.clone(),
        d0: 10_000.0,
    })
    .unwrap();
    let cells = std::fs::read_to_string(out.join("cells-H-X.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = cells.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), 4);
    let w = rows[0].len();
    assert!(rows.iter().all(|r| r.len() == w));
    let col = |n: &str| rows[0].iter().position(|c| *c == n).unwrap();
    // OFF: 3 blocks x 100 $ = 300; the cell 1: 3 x 40 = 120 = 40 % of OFF; the timer 70 x 3 = 210
    assert_eq!(rows[1][col("net")], "300.00");
    assert_eq!(rows[2][col("net")], "120.00");
    assert_eq!(rows[2][col("share_of_off_pct")], "40.00");
    assert_eq!(rows[3][col("net")], "210.00");
    // the cell 1 is below OFF in every month: X-f fails; the best baseline of mode 1 is the timer (cell 2)
    assert_eq!(rows[2][col("xf")], "0");
    assert_eq!(rows[2][col("best_base_id")], "2");
    // all lots are common with the OFF row (same keys): nothing new, nothing lost
    assert_eq!(rows[2][col("common_n")], "2.0");
    assert_eq!(rows[2][col("new_n")], "0.0");
    assert_eq!(rows[2][col("sig_n")], "2.0");
    assert_eq!(rows[1][col("take_n")], "2.0");
    assert!(out.join("levels-H-X.tsv").exists() && out.join("gates-H-X.txt").exists());
    // the paired table: 3 cells x (4 phases + the median) rows and the header; the cell 1 pairs both of its lots with OFF's
    let pairs = std::fs::read_to_string(out.join("pairs-H-X.tsv")).unwrap();
    let prow: Vec<Vec<&str>> = pairs.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(prow.len(), 1 + 3 * 5);
    let pc = |n: &str| prow[0].iter().position(|c| *c == n).unwrap();
    assert_eq!(prow[6][pc("id")], "1");
    assert_eq!(prow[6][pc("paired_n")], "2.0");
    assert_eq!(prow[6][pc("diff")], "0.00");
    let gates = std::fs::read_to_string(out.join("gates-H-X.txt")).unwrap();
    assert!(gates.contains("OFF H-X"));
}
