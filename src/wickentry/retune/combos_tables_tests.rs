//! Tests of the combos tables: the label rule, the bootstrap draws and an end-to-end read of synthetic passes written with the real writers of `risk.rs`.

use super::*;
use crate::wickentry::marks::{MarkRun, PortSeries};
use crate::wickentry::retune::margin::MarginOut;
use crate::wickentry::retune::risk;

fn lot(coin: u16, s_in: i64, u: f64, len: usize, net: f64) -> MarkRun {
    MarkRun {
        coin,
        pos: 1,
        blk: 0,
        sd: 1.0,
        s_in,
        s_out: s_in + i64::try_from(len).unwrap(),
        u: vec![u; len],
        w: vec![u - 2.0; len],
        net_usd: net,
    }
}

#[test]
fn the_label_follows_the_rule() {
    let all = [true; 4];
    assert_eq!(label_of(1.0, B1::Better, true, 3, &all), "supports");
    // B1 holds, 2 of B2 - B5: partly; no B1, 3 of B2 - B5: partly; B1 on one host only: partly with the axes
    assert_eq!(
        label_of(1.0, B1::Better, true, 2, &[true, true, false, false]),
        "partly"
    );
    assert_eq!(
        label_of(1.0, B1::Tie, true, 3, &[true, true, true, false]),
        "partly"
    );
    assert_eq!(label_of(1.0, B1::Better, false, 3, &all), "partly");
    // a negative median return is never «supports» (the rule's literal gap: B1 with 3 - 4 axes and no positive return is «not»); B1 without any other axis is not «partly»
    assert_eq!(label_of(-1.0, B1::Better, true, 3, &all), "not");
    assert_eq!(label_of(1.0, B1::Better, true, 3, &[false; 4]), "not");
    assert_eq!(
        label_of(1.0, B1::Worse, true, 0, &[true, true, false, false]),
        "not"
    );
    // only one month better: B1 does not hold
    assert_eq!(
        label_of(1.0, B1::Better, true, 1, &[true, true, true, true]),
        "partly"
    );
}

#[test]
fn the_draws_are_deterministic_and_full_length() {
    let a = draws_of(79, 5, 50, 7);
    let b = draws_of(79, 5, 50, 7);
    assert_eq!(a, b);
    assert!(a.iter().all(|d| d.len() == 79 && d.iter().all(|&i| i < 79)));
    assert_ne!(a, draws_of(79, 5, 50, 8));
    assert!(near_blocks(&a[0]));
}

fn near_blocks(idx: &[usize]) -> bool {
    // inside a block the days run on by one (circular)
    idx.windows(2).filter(|w| (w[0] + 1) % 79 == w[1]).count() >= 79 / 2
}

#[test]
fn the_calmar_helper_handles_no_drawdown() {
    assert!((cal_of(100.0, 50.0) - 2.0).abs() < 1e-12);
    assert_eq!(cal_of(10.0, 0.0), 1e6);
    assert_eq!(cal_of(-10.0, 0.0), -1e6);
    assert_eq!(cal_of(0.0, 0.0), 0.0);
}

/// A pass directory of synthetic books: cell 0 OFF holds a lot that loses, cell 1 an OFF + stop with a stop exit (`how` 4), cell 2 a combo without a stop and cell 3 its twin with a stop that never fires (a byte copy).
fn write_pass(dir: &Path, host: &str, phase: i64) {
    let d = dir.join(format!("{host}-p{phase}"));
    std::fs::create_dir_all(d.join("out")).unwrap();
    std::fs::write(
        d.join("cellmap.tsv"),
        "id\trole\tcombo\trule\tmode\tsetting\tfast\tslow\tsig\tstop\ttail\n0\toff\t-\t-\t-\t-\t0\t0\t0\t-\t\n1\tstop\t-\t-\t-\t-\t0\t0\t0\tihs=5;sg=10\t\n2\tcombo0\tC1\tR\t1\tbest\t6\t52\t21\t-\t\n3\tcombo\tC1\tR\t1\tbest\t6\t52\t21\tihs=5;sg=10\t\n",
    )
    .unwrap();
    let day = 86_400usize;
    let mut rtext = format!("{}\n", risk::HEAD);
    let mut dtext = format!("{}\n", risk::DAYS_HEAD);
    let mut ftext = String::from(
        "cell\tjob\tcoin\tpos\tsd\trung\tt_in_ms\tp_in\tp_out\thow\tnet_usd\tt_out_ms\n",
    );
    // the cells: (id, the lots' nets, the exit kind)
    let books: [(u32, f64, u8); 4] = [(0, -80.0, 0), (1, -20.0, 4), (2, 15.0, 30), (3, 15.0, 30)];
    for (id, net, how) in books {
        let mk: Vec<MarkRun> = (0..3)
            .map(|c| lot(c, 1_000 + i64::from(c) * 100_000, net / 2.0, 600, net))
            .collect();
        let mut ps = PortSeries::new(4 * day);
        for r in &mk {
            ps.add(r);
        }
        let o = risk::label(
            &ps,
            0,
            &[(0, 2 * day), (2 * day, 4 * day)],
            10_000.0,
            &MarginOut::default(),
            &mk,
        );
        rtext.push_str(&risk::row(id, phase, mk.len(), &o));
        dtext.push_str(&risk::days_rows(id, phase, &o));
        for (i, r) in mk.iter().enumerate() {
            ftext.push_str(&format!(
                "{id}\t2026-10\tBTCUSDT\t{i}\t1\t{i}\t{}\t100\t99\t{how}\t{net}\t{}\n",
                r.s_in * 1000,
                r.s_out * 1000
            ));
        }
    }
    std::fs::write(d.join("out/risk.tsv"), rtext).unwrap();
    std::fs::write(d.join("out/risk-days.tsv"), dtext).unwrap();
    std::fs::write(d.join("out/fills.tsv"), ftext).unwrap();
}

#[test]
fn the_tables_read_the_passes_and_find_the_copy_of_the_twin() {
    let root = std::env::temp_dir().join(format!("combos-tables-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for host in ["H-J", "H-H"] {
        for ph in PHASES {
            write_pass(&root, host, ph);
        }
    }
    let out = root.join("tables");
    let a = CombosTablesArgs {
        dirs: vec![root.clone()],
        hosts: vec!["H-J".to_string(), "H-H".to_string()],
        out: out.clone(),
        d0: 10_000.0,
        draws: 200,
        block: 5,
        seed: 3,
    };
    cmd_combos_tables(&a).unwrap();
    let cells = std::fs::read_to_string(out.join("combos-cells-H-J.tsv")).unwrap();
    let head: Vec<&str> = cells.lines().next().unwrap().split('\t').collect();
    let rows: Vec<Vec<&str>> = cells
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), 4);
    assert!(
        rows.iter().all(|r| r.len() == head.len()),
        "{} vs {:?}",
        head.len(),
        rows.iter().map(Vec::len).collect::<Vec<_>>()
    );
    let col = |n: &str| head.iter().position(|c| *c == n).unwrap();
    // the copy: the combo with a stop equals its no-stop twin in all 4 phases and has no stop exits; OFF + stop has 3 stop exits
    assert_eq!(rows[3][col("same_book_as_twin")], "1");
    assert_eq!(rows[3][col("stop_binding")], "0");
    assert_eq!(rows[1][col("stop_binding")], "1");
    assert_eq!(rows[1][col("stop_exits")], "3.00");
    // OFF has no reference against itself, the combo with a stop has all three
    assert_eq!(rows[0][col("off_ref")], "-");
    assert_eq!(rows[3][col("off_ref")], "0");
    assert_eq!(rows[3][col("stop_ref")], "1");
    assert_eq!(rows[3][col("twin_ref")], "2");
    // the loss columns: OFF's lots lose 80 $ of 500 (16 %): 80 % of the margin at 5x, 160 % at 10x (a flag); the stopped lots lose 1 % of the entry price
    assert_eq!(rows[0][col("worst_lot_m5")], "80.00");
    assert_eq!(rows[0][col("worst_pos_m10")], "160.00");
    assert_eq!(
        (
            rows[0][col("pos_gt_margin_5x")],
            rows[0][col("pos_gt_margin_10x")]
        ),
        ("0", "1")
    );
    assert_eq!(rows[1][col("worst_lot_m5")], "20.00");
    assert_eq!(rows[1][col("stop_loss_med_pct")], "1.00");
    assert_eq!(rows[1][col("stop_loss_max_pct")], "1.00");
    assert_eq!(rows[3][col("pos_gt_margin_10x")], "0");
    // the drawdown axis: OFF has none against itself; the combos' drawdown (2 $) is far below OFF's (about 240 $) in every paired draw; the return at OFF's drawdown and the return without the worst day are numbers
    assert_eq!(rows[0][col("off_dd")], "-");
    assert_eq!(rows[3][col("off_dd")], "lower");
    assert_eq!(rows[3][col("off_dd_lower_pct")], "100.00");
    for c in [
        "off_eq_ret_pct",
        "off_ref_ret_pct",
        "off_cal_xw",
        "off_cal_xw_ref",
    ] {
        assert_ne!(rows[3][col(c)], "nan", "{c}");
    }
    let md = std::fs::read_to_string(out.join("combos.md")).unwrap();
    assert!(
        md.contains("### Power of B1 and the drawdown axis, vs OFF")
            && md.contains("### Drawdown axis vs OFF")
    );
    assert!(
        md.contains("### Stop tails: OFF + stop")
            && md.contains("At the same stop level, setting best")
    );
    assert!(
        md.contains("## Host H-J") && md.contains("## Host H-H") && md.contains("### Label counts")
    );
    // the book key of the copy equals its twin's
    assert_eq!(rows[2][col("book_key")], rows[3][col("book_key")]);
    let _ = std::fs::remove_dir_all(&root);
}

/// The drawdown axis (TK-1125 sabotage audit F1 / F2): the share of paired draws with a lower drawdown, the return at the reference's drawdown, the verdict at 95 % / 5 %, and the label that a $ band alone cannot call «not».
#[test]
fn the_drawdown_axis_reads_the_paired_draws_and_the_label_keeps_a_lower_drawdown() {
    let draw = |ret: f64, dd: f64| Draw {
        cal: [ret / dd; NP],
        ret: [ret; NP],
        dd: [dd; NP],
    };
    // cell 0: return 100 at a drawdown of 50 in every draw; reference 1: 200 at 150
    let boot = vec![vec![draw(100.0, 50.0); 100], vec![draw(200.0, 150.0); 100]];
    let b = dd_band(&boot, 0, 1, 10_000.0);
    assert_eq!((b.lower, b.lo, b.hi), (1.0, -100.0, -100.0));
    // 100 at the reference's drawdown of 150 is 300: 100 $ more than the reference's 200 = 1 % of the account
    assert!(
        (b.eq_lo - 1.0).abs() < 1e-12 && (b.eq_hi - 1.0).abs() < 1e-12,
        "{b:?}"
    );
    assert_eq!(DdV::of(b.lower, b.higher), DdV::Lower);
    // the other way round: the cell's drawdown is higher in every draw
    let b = dd_band(&boot, 1, 0, 10_000.0);
    assert_eq!(
        (b.lower, b.higher, DdV::of(b.lower, b.higher)),
        (0.0, 1.0, DdV::Higher)
    );
    // half of the draws lower, half higher: neither
    let mixed: Vec<Draw> = (0..100)
        .map(|i| draw(100.0, if i % 2 == 0 { 40.0 } else { 160.0 }))
        .collect();
    let b = dd_band(&[mixed, vec![draw(200.0, 100.0); 100]], 0, 1, 10_000.0);
    assert_eq!((b.lower, DdV::of(b.lower, b.higher)), (0.5, DdV::Tie));
    assert_eq!(DdV::of(0.95, 0.0), DdV::Lower);
    assert_eq!(DdV::of(0.0, 0.95), DdV::Higher);
    assert_eq!(DdV::of(0.05, 0.05), DdV::Tie);
    assert_eq!(DdV::of(f64::NAN, f64::NAN), DdV::Tie);
    // two equal books: the drawdown is neither lower nor higher in any draw, so the verdict is neither (and no label can come of it)
    let same = vec![vec![draw(100.0, 50.0); 100], vec![draw(100.0, 50.0); 100]];
    let b = dd_band(&same, 0, 1, 10_000.0);
    assert_eq!((b.lower, b.higher), (0.0, 0.0));
    assert_eq!(DdV::of(b.lower, b.higher), DdV::Tie);
    assert_eq!(
        label_dd("not", DdV::of(b.lower, b.higher), true, 1.0),
        "not"
    );
    assert_eq!(DdV::Lower.word(), "lower");
    // the label: the $ band says «not», the drawdown is lower on this host and the other one, the return is positive: dd-lower; any one missing: the rule's label
    assert_eq!(label_dd("not", DdV::Lower, true, 1.0), "dd-lower");
    assert_eq!(label_dd("not", DdV::Lower, false, 1.0), "not");
    assert_eq!(label_dd("not", DdV::Lower, true, 0.0), "not");
    assert_eq!(label_dd("not", DdV::Tie, true, 1.0), "not");
    assert_eq!(label_dd("not", DdV::Higher, true, 1.0), "not");
    assert_eq!(label_dd("partly", DdV::Lower, true, 1.0), "partly");
    assert_eq!(label_dd("supports", DdV::Lower, true, 1.0), "supports");
}

/// Rule P's labels (В-354) from `macd-shape.tsv`: only the lots whose `mx_kind` is 8 count; the mean breaks and the % of one-bar dips and of new highs over the known labels; the stop gaps as before; a file
/// of an older binary without the columns gives no P exits.
#[test]
fn shape_file_gives_rule_p_labels_per_cell() {
    let dir = std::env::temp_dir().join(format!("combos-shape-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("macd-shape.tsv");
    let head = "cell\thow\tmx_kind\tmx_stop_gap_ms\tmx_brk\tmx_brk_x1\tmx_brk_new\n";
    let rows = [
        "3\t30\t8\t\t4\t1\t1",
        "3\t30\t8\t\t2\t0\t1",
        "3\t30\t8\t\t6\t0\t",
        "3\t30\t6\t\t\t\t",
        "3\t4\t0\t120\t\t\t",
        "5\t4\t0\t40\t\t\t",
        "5\t4\t0\t60\t\t\t",
    ];
    std::fs::write(&p, format!("{head}{}\n", rows.join("\n"))).unwrap();
    let m = read_shape(&p).unwrap();
    let c3 = m.get(&3).copied().unwrap();
    assert_eq!(
        (c3.p_n, c3.p_brk, c3.gap_med, c3.gap_max),
        (3.0, 4.0, 120.0, 120.0)
    );
    assert!((c3.p_x1 - 100.0 / 3.0).abs() < 1e-9 && (c3.p_new - 100.0).abs() < 1e-9);
    let c5 = m.get(&5).copied().unwrap();
    assert_eq!((c5.p_n, c5.gap_med, c5.gap_max), (0.0, 50.0, 60.0));
    assert!(c5.p_brk.is_nan() && c5.p_x1.is_nan() && c5.p_new.is_nan());
    std::fs::write(&p, "cell\thow\tmx_stop_gap_ms\n3\t4\t10\n").unwrap();
    let old = read_shape(&p).unwrap();
    assert_eq!(old.get(&3).map(|s| (s.p_n, s.gap_med)), Some((0.0, 10.0)));
    let _ = std::fs::remove_dir_all(&dir);
}
