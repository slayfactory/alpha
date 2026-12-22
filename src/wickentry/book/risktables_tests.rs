//! `book risk` on one hand tape of five positions; every number below is worked out by hand. R is 5 $ for every one of them: a stop of 1.951 % (and
//! 0.049 % of fees) at 250 $, or of 0.951 % at 500 $.

use super::*;

const T0: i64 = ORIGIN_MS;

/// (coin, side, t_in, t_out, r_pct, end, size, mfe_r, mae_r, net_usd, granted, touched -1 R, touched +1 R)
type Tape = (
    &'static str,
    &'static str,
    i64,
    i64,
    f64,
    &'static str,
    f64,
    f64,
    f64,
    f64,
    f64,
    bool,
    bool,
);

/// the base: stop, break in plus, target (refused by the account), break in plus, stop (cut to half)
#[rustfmt::skip]
const BASE: [Tape; 5] = [
    ("AAA", "long", 1_000, 10_000, 1.951, "stop", 250.0, 0.2, -1.0, -5.0, 1.0, true, false),
    ("BBB", "short", 2_000, 20_000, 1.951, "macd_after", 250.0, 0.8, -0.3, 2.5, 1.0, false, false),
    ("CCC", "long", 3_000, 5_000, 1.951, "target", 250.0, 2.5, -0.2, 10.0, 0.0, false, true),
    ("DDD", "long", 12_000, 30_000, 1.951, "macd_after", 250.0, 4.5, -0.4, 20.0, 1.0, false, true),
    ("EEE", "short", 25_000, 40_000, 0.951, "stop", 500.0, 0.1, -1.2, -5.5, 0.5, true, false),
];

/// the led cell over the same fills
#[rustfmt::skip]
const LED: [Tape; 5] = [
    ("AAA", "long", 1_000, 10_000, 1.951, "stop_moved", 250.0, 0.2, -0.5, -2.0, 1.0, false, false),
    ("BBB", "short", 2_000, 25_000, 1.951, "macd_minus", 250.0, 1.5, -0.3, 6.0, 1.0, false, false),
    ("CCC", "long", 3_000, 4_000, 1.951, "stop_moved", 250.0, 2.5, -0.2, 1.0, 0.0, false, true),
    ("DDD", "long", 12_000, 28_000, 1.951, "stop_moved", 250.0, 4.5, -0.4, 4.0, 1.0, false, true),
    ("EEE", "short", 25_000, 40_000, 0.951, "stop", 500.0, 0.1, -1.2, -5.5, 0.5, true, false),
];

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tape(name: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("risktables-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut pos = String::from("cell\tphase\tjob\tcoin\tpos\tside\tr_pct\tend\tsize_usd\tmfe_r\tmae_r\tnet_usd\tgranted\tt_m1_ms\tt_m05_ms\tt_back0_ms\tt_p05_ms\tt_p1_ms\tt_p2_ms\tt_p3_ms\n");
    let mut lots = String::from("cell\tphase\tjob\tcoin\tpos\tt_in_ms\tt_out_ms\n");
    for (cell, list) in [(1, &LED), (2, &BASE)] {
        for &(coin, side, t_in, t_out, r, end, size, mfe, mae, net, share, m1, p1) in list {
            let mark = |hit: bool| if hit { "7" } else { "" };
            let _ = writeln!(
                pos,
                "{cell}\t0\tj\t{coin}\t1\t{side}\t{r}\t{end}\t{size}\t{mfe}\t{mae}\t{net}\t{share}\t{}\t\t\t\t{}\t\t",
                mark(m1),
                mark(p1)
            );
            let _ = writeln!(
                lots,
                "{cell}\t0\tj\t{coin}\t1\t{}\t{}",
                T0 + t_in,
                T0 + t_out
            );
        }
    }
    let cells = "cell\tphase\taccount\tside\tmonth\ttrades\twins\tnet_usd\topen_end\topen_end_usd\trefused\tcut\tplanned_q\n\
        2\t0\tplanned\tall\tall\t5\t3\t22.00\t0\t0.00\t0\t0\t1\n\
        2\t0\tcapped\tall\tall\t4\t2\t14.75\t0\t0.00\t1\t1\t1\n\
        2\t0\tcapped\tshort\t2026-10\t2\t1\t-0.25\t0\t0.00\t0\t1\t1\n\
        1\t0\tplanned\tall\tall\t5\t3\t3.50\t0\t0.00\t0\t0\t1\n";
    // the stop of AAA in two parts: one walked at -3, one with no book (the model's -2.5 stays)
    let walk = "cell\tphase\tjob\tcoin\tpos\tstatus\treal_net_usd\tnet_usd\n\
        2\t0\tj\tAAA\t1\twalked\t-3\t-2.5\n\
        2\t0\tj\tAAA\t1\tno_book\t\t-2.5\n\
        2\t0\tj\tBBB\t1\tmaker\t\t2.5\n";
    let names = "cell\tname\tentry\tform\tstop\tK\tmacd\tsteps\n\
        1\tled\tblow\ts\t1%\t-\t12/104/42\t-\n\
        2\tbase\tblow\tb\t1%\t-\t12/104/42\t-\n";
    for (file, text) in [
        ("rr-positions.tsv", pos.as_str()),
        ("rr-lots.tsv", &lots),
        ("rr-cells.tsv", cells),
        ("walk.tsv", walk),
        ("names.tsv", names),
    ] {
        std::fs::write(dir.join(file), text).unwrap();
    }
    Dir(dir)
}

fn args(dir: &Dir, real: bool) -> Args {
    Args {
        runs: vec![dir.0.clone()],
        real: if real {
            vec![dir.0.join("walk.tsv")]
        } else {
            Vec::new()
        },
        names: Some(dir.0.join("names.tsv")),
        out: dir.0.join("out"),
        pairs: vec!["led,base".to_string()],
        need: vec!["2".to_string()],
        draws: 0,
        seed: 1,
        threads: 2,
    }
}

/// The row of `file` whose columns hold the given values, as column -> value.
fn row(dir: &Dir, file: &str, keys: &[(&str, &str)]) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(dir.0.join("out").join(file)).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
    lines
        .map(|l| {
            head.iter()
                .zip(l.split('\t'))
                .map(|(h, v)| ((*h).to_string(), v.to_string()))
                .collect::<BTreeMap<_, _>>()
        })
        .find(|r| keys.iter().all(|(k, v)| r[*k] == *v))
        .unwrap()
}

fn check(got: &BTreeMap<String, String>, want: &[(&str, &str)]) {
    for (k, v) in want {
        assert_eq!(got[*k], *v, "column {k}");
    }
}

#[test]
fn every_column_of_a_hand_tape() {
    let dir = tape("levels");
    run(&args(&dir, false)).unwrap();
    let base = |account: &str, side: &str| {
        row(
            &dir,
            "cells.tsv",
            &[("cell", "2"), ("account", account), ("side", side)],
        )
    };
    let all = base("planned", "all");
    let want = [
        ("name", "base"),
        ("price", "model"),
        ("usd", "22.0000"),
        ("lo", "-"),
        ("hi", "-"),
        ("se28", "-"),
        ("trades", "5.0000"),
        ("refused", "0.0000"),
        ("cut", "0.0000"),
        ("open_end", "0.0000"),
        ("open_end_usd", "0.0000"),
        ("win_share", "0.6000"),
        ("mean_win_usd", "10.8333"),
        ("mean_loss_usd", "-5.2500"),
        ("ratio_usd", "2.0635"),
        ("mean_win_r", "2.1667"),
        ("mean_loss_r", "-1.0500"),
        ("ratio_r", "2.0635"),
        ("lost_1r_or_worse", "2.0000"),
        ("lost_half_to_1r", "0.0000"),
        ("lost_under_half_r", "0.0000"),
        ("won_0_1r", "1.0000"),
        ("won_1_2r", "1.0000"),
        ("won_2_3r", "0.0000"),
        ("won_3_5r", "1.0000"),
        ("won_5r", "0.0000"),
        ("mfe_r_mean", "1.6200"),
        ("mfe_r_median", "0.8000"),
        ("mfe_r_p95", "4.1000"),
        ("mae_r_mean", "-0.6200"),
        ("mae_r_median", "-0.4000"),
        ("mae_r_p95", "-1.1600"),
        ("mae_r_worst", "-1.2000"),
        ("hold_win_mean_s", "12.6667"),
        ("hold_win_median_s", "18.0000"),
        ("hold_win_p95_s", "18.0000"),
        ("hold_win_longest_s", "18.0000"),
        ("hold_loss_mean_s", "12.0000"),
        ("hold_loss_median_s", "12.0000"),
        ("hold_loss_p95_s", "14.7000"),
        ("hold_loss_longest_s", "15.0000"),
        ("stops", "2.0000"),
        ("stop_dep_model_mean", "1.0500"),
        ("stop_dep_model_worst", "1.1000"),
        ("stop_dep_real_mean", "1.0500"),
        ("stop_dep_real_worst", "1.1000"),
        ("exits", "0"),
        ("unknown_exits", "0"),
        ("unknown_share", "-"),
        ("no_best3coins_usd", "-10.5000"),
        ("best10_usd", "22.0000"),
        ("best10_share", "1.0000"),
        ("no_best10_usd", "0.0000"),
        ("dd_usd_mean", "5.5000"),
        ("dd_usd_worst", "5.5000"),
        ("wide_lo", "-"),
        ("wide_hi", "-"),
        ("neighbours", "-"),
        ("bar_wide", "0"),
        ("bar_ratio", "1"),
        ("bar_no_best3", "0"),
        ("bar_neighbours", "0"),
        ("real_label", "-"),
        ("passes", "0"),
    ];
    check(&all, &want);
    // and no column is left unchecked
    assert_eq!(all.len(), want.len() + ["account", "cell", "side"].len());
    check(
        &base("planned", "long"),
        &[("usd", "25.0000"), ("trades", "3.0000")],
    );
    check(
        &base("planned", "short"),
        &[("usd", "-3.0000"), ("trades", "2.0000")],
    );
    // CCC finds nothing left of the 500 $, EEE half of its size
    check(
        &base("capped", "all"),
        &[
            ("usd", "14.7500"),
            ("trades", "4.0000"),
            ("refused", "1.0000"),
            ("cut", "1.0000"),
            ("stop_dep_model_mean", "0.7750"),
            ("mean_loss_r", "-1.0500"),
        ],
    );
    check(&base("capped", "long"), &[("usd", "15.0000")]);
    check(&base("capped", "short"), &[("usd", "-0.2500")]);
    // the engine's rows agree, the shares equal `granted`
    assert_eq!(
        std::fs::read_to_string(dir.0.join("out/check.tsv")).unwrap(),
        ""
    );
    let md = std::fs::read_to_string(dir.0.join("out/read.md")).unwrap();
    assert!(md.contains("4 rows of rr-cells.tsv, 0 differ"), "{md}");
    assert!(md.contains("`granted`: 0 of 10"), "{md}");
    let month = row(
        &dir,
        "months.tsv",
        &[("cell", "2"), ("account", "planned"), ("side", "all")],
    );
    check(&month, &[("month", "2026-10"), ("usd", "22.0000")]);
}

#[test]
fn the_four_lines_add_up_to_the_paired_difference() {
    let dir = tape("pair");
    run(&args(&dir, false)).unwrap();
    let l = row(&dir, "pair.tsv", &[("account", "planned"), ("side", "all")]);
    check(
        &l,
        &[
            ("s", "1"),
            ("b", "2"),
            ("only_s", "0.0000"),
            ("only_b", "0.0000"),
            ("differ", "4.0000"),
            ("pairs", "5.0000"),
            ("diff_usd", "-18.5000"),
            ("stop_smaller_n", "1.0000"),
            ("stop_smaller_usd", "3.0000"),
            ("plus_held_n", "1.0000"),
            ("plus_held_usd", "3.5000"),
            ("winner_shaken_n", "2.0000"),
            ("winner_shaken_usd", "-25.0000"),
            ("rest_n", "1.0000"),
            ("rest_usd", "0.0000"),
            ("b_3r_cut_below_1r_n", "1.0000"),
            ("b_3r_cut_below_1r_usd", "-16.0000"),
            ("s_touch_m1", "0.2000"),
            ("b_touch_m1", "0.4000"),
            ("s_touch_p1", "0.4000"),
            ("b_touch_p1", "0.4000"),
            ("b_touch_back0", "0.0000"),
        ],
    );
    let sum: f64 = PAIR_LINES
        .iter()
        .map(|n| l[&format!("{n}_usd")].parse::<f64>().unwrap())
        .sum();
    assert!((sum - -18.5).abs() < 1e-9);
    let md = std::fs::read_to_string(dir.0.join("out/read.md")).unwrap();
    assert!(
        md.contains("- 1 - 2, planned model all: 2.8 SE - $, trades that differ 4.0000 of 5.0000"),
        "{md}"
    );
    // MAIN 3 of the base: a = 1.05 - 1, the one target made 2 R
    let need = row(&dir, "need.tsv", &[("account", "planned"), ("side", "all")]);
    check(
        &need,
        &[
            ("k", "2.0000"),
            ("win_share", "0.6000"),
            ("needed_share", "0.3443"),
            ("a_r", "0.0500"),
            ("w_r", "0.0000"),
            ("stops", "2.0000"),
            ("targets", "1.0000"),
            ("other_ends", "2.0000"),
        ],
    );
}

#[test]
fn the_real_price_sums_the_parts_and_keeps_the_model_where_the_book_is_unknown() {
    let dir = tape("real");
    run(&args(&dir, true)).unwrap();
    let l = row(
        &dir,
        "cells.tsv",
        &[
            ("cell", "2"),
            ("account", "planned"),
            ("price", "real"),
            ("side", "all"),
        ],
    );
    // AAA: -3 walked and -2.5 kept; the three exits of AAA and BBB, three positions the walk lacks
    check(
        &l,
        &[
            ("usd", "21.5000"),
            ("stop_dep_model_mean", "1.0500"),
            ("stop_dep_real_mean", "1.1000"),
            ("exits", "6"),
            ("unknown_exits", "4"),
            // over 5 %: the numbers stand, no label and no bar
            ("real_label", "no"),
            ("passes", ""),
        ],
    );
    let md = std::fs::read_to_string(dir.0.join("out/read.md")).unwrap();
    assert!(md.contains("FAILED"), "{md}");
    assert!(md.contains("positions the walk lacks 8"), "{md}");
    assert!(md.contains("without a real-book label: 2 of 2"), "{md}");
}

#[test]
fn a_cell_of_a_later_walk_table_is_taken_from_it_alone() {
    let dir = tape("second");
    // the second pass: AAA of the base in one `mixed` row (no price of its own) and BBB walked
    let second = "cell\tphase\tjob\tcoin\tpos\tstatus\treal_net_usd\tnet_usd\n\
        2\t0\tj\tAAA\t1\tmixed\t\t-5\n\
        2\t0\tj\tBBB\t1\twalked\t1.5\t2.5\n";
    std::fs::write(dir.0.join("second.tsv"), second).unwrap();
    let mut a = args(&dir, true);
    a.real.push(dir.0.join("second.tsv"));
    run(&a).unwrap();
    let l = row(
        &dir,
        "cells.tsv",
        &[
            ("cell", "2"),
            ("account", "planned"),
            ("price", "real"),
            ("side", "all"),
        ],
    );
    // AAA keeps the model's -5 (mixed = unknown), BBB 1.5; the first table's -5.5 of AAA is gone
    check(
        &l,
        &[("usd", "21.0000"), ("exits", "5"), ("unknown_exits", "4")],
    );
    let md = std::fs::read_to_string(dir.0.join("out/read.md")).unwrap();
    assert!(
        md.contains(
            "1 (cell, grid) are in two walk tables and are taken from the later one alone, cells 2"
        ),
        "{md}"
    );
}

#[test]
fn a_pair_that_is_not_the_same_set_says_so_first() {
    let mut l = Line::new();
    for (k, v) in [
        ("account", "planned"),
        ("price", "model"),
        ("side", "all"),
        ("only_s", "1.0000"),
        ("only_b", "0.0000"),
        ("only_usd", "-5.5000"),
    ] {
        put(&mut l, k, v);
    }
    assert!(pair_sentence(&l).starts_with(
        "planned model all: NOT the same set: only in s 1.0000, only in b 0.0000 (their -5.5000 $"
    ));
}

#[test]
fn neighbours_are_one_step_of_the_stop_or_of_the_target() {
    let name = |form: &str, stop: &str, k: &str| Name {
        name: String::new(),
        entry: "blow".into(),
        form: form.into(),
        stop: stop.into(),
        k: k.into(),
        macd: "6/52/21".into(),
        steps: "-".into(),
    };
    let names: BTreeMap<u32, Name> = [
        (0, name("t", "0.5%", "2")),
        (1, name("t", "0.7%", "2")),
        (2, name("t", "1%", "2")),
        (3, name("t", "1.5%", "2")),
        (4, name("t", "1%", "1.5")),
        (5, name("t", "1%", "3")),
        (6, name("m", "1%", "2")),
        (7, name("t", "0.15 x move, 0.3..2%", "2")),
        (8, name("t", "0.25 x move, 0.3..2%", "2")),
        (9, name("t", "5%", "2")),
    ]
    .into();
    assert_eq!(neighbours(&names, 2), [1, 3, 4, 5]);
    assert_eq!(neighbours(&names, 0), [1]);
    // the 5 % control is no neighbour; a share of the move is next to a share of the move
    assert_eq!(neighbours(&names, 3), [2]);
    assert_eq!(neighbours(&names, 7), [8]);
}

#[test]
fn a_position_one_cell_alone_has_stands_in_the_difference_and_in_rest() {
    let dir = tape("alone");
    let data = load(&args(&dir, false)).unwrap();
    // the base without EEE: its 5.5 $ of loss are no longer the base's
    let mut base = data.cells[&2].clone();
    base.pop();
    let ctx = Ctx {
        grids: 1.0,
        first: 0,
        blocks: 1,
        draws: 0,
        seed: 1,
    };
    let view = View {
        capped: false,
        real: false,
    };
    let l: BTreeMap<String, String> = pair(&ctx, &data.cells[&1], &base, ("all", 0), view)
        .into_iter()
        .collect();
    check(
        &l,
        &[
            ("only_s", "1.0000"),
            ("only_b", "0.0000"),
            ("only_usd", "-5.5000"),
            ("pairs", "4.0000"),
            ("diff_usd", "-24.0000"),
            ("rest_n", "1.0000"),
            ("rest_usd", "-5.5000"),
        ],
    );
}

#[test]
fn a_net_printed_as_zero_keeps_the_side_of_zero_the_engine_saw() {
    for (printed, share) in [("0.0000", "0.6000"), ("-0.0000", "0.4000")] {
        let dir = tape(&format!("zero{share}"));
        let path = dir.0.join("rr-positions.tsv");
        let text = std::fs::read_to_string(&path).unwrap();
        // BBB of the base
        let text = text.replace("-0.3\t2.5\t", &format!("-0.3\t{printed}\t"));
        std::fs::write(&path, text).unwrap();
        run(&args(&dir, false)).unwrap();
        let l = row(
            &dir,
            "cells.tsv",
            &[("cell", "2"), ("account", "planned"), ("side", "all")],
        );
        check(&l, &[("win_share", share), ("usd", "19.5000")]);
    }
}
