//! `book risk --fills-only` on hand fills; every number is worked out by hand. One grid, all in one 3-day block: the band is the sum itself.

use super::super::super::read::ORIGIN_MS;
use super::*;

const T0: i64 = ORIGIN_MS;

/// (cell, coin, pos, sd, t_in, t_out, how, net_bps), times in ms from `T0`
type Fill = (u32, &'static str, u32, i8, i64, i64, u8, f64);

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Cells 1, 2, 3 are the stops 1, 2 and 0.5 % of `be4-n-..-r12`. Every order is in the book 100 ms before its fill; the one of `late` 1500 ms.
fn tape(name: &str, fills: &[Fill], late: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("followtables-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut lots = String::from(
        "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n",
    );
    let mut orders = String::from(
        "cell\tphase\tjob\tcoin\tsd\tt_order_ms\tt_gone_ms\tgone\tbounce_break_ms\tfill_ext_pct\n",
    );
    for &(cell, coin, pos, sd, t_in, t_out, how, bps) in fills {
        let (t_in, t_out) = (T0 + t_in, T0 + t_out);
        let usd = bps * 500.0 * 1e-4;
        lots += &format!("{cell}\t0\tj\t{coin}\t{pos}\t1\t{sd}\t100\t{t_in}\t1.0\t{t_out}\t1.0\t{how}\t{bps}\t{usd}\t300\t-100\n");
        let ahead = if coin == late { 1500 } else { 100 };
        orders += &format!(
            "{cell}\t0\tj\t{coin}\t{sd}\t{}\t{t_in}\tfilled\t40\t-0.3\n",
            t_in - ahead
        );
    }
    std::fs::write(dir.join("fills.tsv"), lots).unwrap();
    std::fs::write(dir.join("blow-orders.tsv"), orders).unwrap();
    std::fs::write(
        dir.join("cells.tsv"),
        "cell\tcanon\n1\tbe=4;ihs=1\n2\tbe=4;ihs=2\n3\tbe=4;ihs=0.5\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("names"),
        "1\tbe4-n-s1-r12\n2\tbe4-n-s2-r12\n3\tbe4-n-s0.5-r12\n",
    )
    .unwrap();
    Dir(dir)
}

const FILLS: [Fill; 9] = [
    // 1 %: size 467.29 $, +214 bps = +10 $ = 2 R
    (1, "AAA", 1, 1, 1_000, 10_000, 30, 214.0),
    // overlaps the first: refused
    (1, "BBB", 1, -1, 2_000, 12_000, 4, -107.0),
    // the first has left at this moment: taken, -5 $ = -1 R
    (1, "CCC", 1, -1, 10_000, 11_000, 4, -107.0),
    // the netting leg and the dropped coin
    (1, "AAA", 1, -1, 10_000, 10_000, 21, 0.0),
    (1, "LYNUSDT", 1, 1, 50_000, 60_000, 30, 214.0),
    // 2 %: 241.55 $ each, both fit
    (2, "AAA", 1, 1, 1_000, 10_000, 30, 414.0),
    (2, "BBB", 1, 1, 2_000, 12_000, 30, 414.0),
    // 0.5 %: the 500 $ limit, planned loss 2.85 $; +114 bps = 5.7 $ = 2 R
    (3, "AAA", 1, 1, 1_000, 10_000, 30, 114.0),
    (3, "BBB", 1, -1, 2_000, 12_000, 4, -57.0),
];

fn read(dir: &Path, file: &str) -> Vec<HashMap<String, String>> {
    let text = std::fs::read_to_string(dir.join("out").join(file)).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
    lines
        .map(|l| {
            head.iter()
                .zip(l.split('\t'))
                .map(|(h, v)| (h.to_string(), v.to_string()))
                .collect()
        })
        .collect()
}

fn run_on(dir: &Dir, real: Vec<PathBuf>) {
    run(&Args {
        runs: vec![dir.0.clone()],
        cells: vec![dir.0.join("cells.tsv")],
        names: dir.0.join("names"),
        real,
        out: dir.0.join("out"),
        draws: 50,
        seed: 1,
        threads: 2,
    })
    .unwrap();
}

fn row<'a>(
    rows: &'a [HashMap<String, String>],
    price: &str,
    cell: &str,
    side: &str,
) -> &'a HashMap<String, String> {
    rows.iter()
        .find(|r| r["price"] == price && r["cell"] == cell && r["side"] == side)
        .unwrap()
}

#[test]
fn the_size_is_from_the_risk_and_the_loss_of_a_half_percent_stop_is_285() {
    let at = |stop: f64| size_of(stop, 1e9);
    assert!((at(1.0).0 - 467.289_719).abs() < 1e-5);
    assert!((at(2.0).0 - 241.545_894).abs() < 1e-5);
    assert_eq!(at(1.0).1, 5.0);
    assert_eq!(at(0.5).0, 500.0);
    assert!((at(0.5).1 - 2.85).abs() < 1e-12);
    // never more than was filled, the planned loss stays the row's
    assert_eq!(size_of(1.0, 100.0), (100.0, 5.0));
}

#[test]
fn one_deposit_first_come_and_r_by_side() {
    let dir = tape("account", &FILLS, "CCC");
    run_on(&dir, Vec::new());
    let cells = read(&dir.0, "cells.tsv");
    let all = row(&cells, "model", "1", "all");
    assert_eq!(all["trades"], "2.0000");
    assert_eq!(all["usd"], "5.0000");
    assert_eq!(all["lo"], "5.0000");
    assert_eq!(all["r"], "0.5000");
    assert_eq!(all["win_share"], "0.5000");
    assert_eq!(all["mean_win_usd"], "10.0000");
    assert_eq!(all["mean_loss_usd"], "-5.0000");
    assert_eq!(all["ratio_usd"], "2.0000");
    let long = row(&cells, "model", "1", "long");
    assert_eq!(
        (long["r"].as_str(), long["walk"].as_str()),
        ("2.0000", "yes")
    );
    assert_eq!(long["label"], "0: the band is above 0, its book is walked");
    let short = row(&cells, "model", "1", "short");
    assert_eq!(short["r"], "-1.0000");
    assert_eq!(short["label"], "0: refuted for this cell");
    let wide = row(&cells, "model", "2", "all");
    assert_eq!(
        (wide["trades"].as_str(), wide["usd"].as_str()),
        ("2.0000", "20.0000")
    );
    let half = row(&cells, "model", "3", "long");
    assert_eq!(
        (half["usd"].as_str(), half["r"].as_str()),
        ("5.7000", "2.0000")
    );
    let gates = read(&dir.0, "gates.tsv");
    let g = gates.iter().find(|g| g["cell"] == "1").unwrap();
    for (column, want) in [
        ("lots", "3"),
        ("lynusdt_out", "1"),
        ("netting_legs", "1"),
        ("late_1s", "1"),
        ("before_order", "0"),
        ("refused", "1"),
        ("behind_extreme", "1.0000"),
        ("bounce_break_ms_p50", "40.0000"),
    ] {
        assert_eq!(g[column], want, "{column}");
    }
    let stops = std::fs::read_to_string(dir.0.join("out/stops.tsv")).unwrap();
    assert_eq!(stops, "cell\tstop_pct\n1\t1\n2\t2\n3\t0.5\n");
}

#[test]
fn the_book_price_labels_a_main_side_and_a_cell_with_unknown_books_has_none() {
    let dir = tape("walk", &FILLS, "");
    let walk = "cell\tphase\tjob\tcoin\tpos\tlot\tstatus\treal_net_bps\n\
                1\t0\tj\tAAA\t1\t1\twalked\t-214\n\
                1\t0\tj\tBBB\t1\t1\twalked\t-107\n\
                1\t0\tj\tCCC\t1\t1\twalked\t-107\n\
                2\t0\tj\tAAA\t1\t1\tno_book\t\n\
                2\t0\tj\tBBB\t1\t1\twalked\t414\n";
    let path = dir.0.join("walk.tsv");
    std::fs::write(&path, walk).unwrap();
    run_on(&dir, vec![path]);
    let cells = read(&dir.0, "cells.tsv");
    let long = row(&cells, "real", "1", "long");
    assert_eq!(long["usd"], "-10.0000");
    assert_eq!(
        long["label"],
        "3: not visible (the whole band is below 0); only at model prices"
    );
    let other = row(&cells, "real", "2", "long");
    assert_eq!(other["unknown_share"], "0.5000");
    // cell 2 is not main: the map's label, refused for its unknown books
    assert_eq!(
        other["label"],
        "no step 2: more than 5 % of the lots have no book"
    );
    assert!(!cells
        .iter()
        .any(|r| r["price"] == "real" && r["cell"] == "3"));
}

#[test]
fn tails_stops_months_and_the_pair_with_e12() {
    let dir = tape("tails", &FILLS, "");
    // the same entries under rule P as it stands: cell 4 = the `e12` of cell 1, its long winner half as large
    let mut lots = std::fs::read_to_string(dir.0.join("fills.tsv")).unwrap();
    let add: String = lots
        .lines()
        .filter(|l| l.starts_with("1\t"))
        .map(|l| format!("4{}\n", l[1..].replace("\t214\t", "\t107\t")))
        .collect();
    lots += &add;
    std::fs::write(dir.0.join("fills.tsv"), lots).unwrap();
    std::fs::write(
        dir.0.join("cells.tsv"),
        "cell\tcanon\n1\tihs=1\n2\tihs=2\n3\tihs=0.5\n4\tihs=1\n",
    )
    .unwrap();
    std::fs::write(
        dir.0.join("names"),
        "1\tbe4-n-s1-r12\n2\tbe4-n-s2-r12\n3\tbe4-n-s0.5-r12\n4\tbe4-n-s1-e12\n",
    )
    .unwrap();
    run_on(&dir, Vec::new());
    let cells = read(&dir.0, "cells.tsv");
    let all = row(&cells, "model", "1", "all");
    for (column, want) in [
        ("loss_run", "1"),
        ("exit_macd", "1.0000"),
        ("exit_stop", "1.0000"),
        ("half_plus_trades", "1.0000"),
        ("no_best10_usd", "0.0000"),
        // 214 and -107 bps of 500 $
        ("usd_fixed500", "5.3500"),
        // 10 $ then -5 $: the fall is 5 $ = 1 % of 500 $
        ("dd_pct_worst", "1.0000"),
        ("mfe_pct_mean", "3.0000"),
    ] {
        assert_eq!(all[column], want, "{column}");
    }
    let pairs = read(&dir.0, "pair.tsv");
    let p = pairs
        .iter()
        .find(|p| p["s"] == "be4-n-s1-r12" && p["side"] == "long")
        .unwrap();
    // 2 R against 1 R on the one long entry
    assert_eq!(
        (p["pairs"].as_str(), p["diff_r"].as_str()),
        ("1.0000", "1.0000")
    );
    assert_eq!(p["e12_stands_above"], "no");
    // a best print of 3 % on 467.29 $ is 2.8 R: under 3 R
    assert_eq!(p["e12_3r_best"], "0.0000");
    let months = read(&dir.0, "months.tsv");
    let m = months
        .iter()
        .find(|m| m["cell"] == "1" && m["side"] == "all")
        .unwrap();
    assert_eq!(
        (m["month"].as_str(), m["usd"].as_str()),
        ("2026-10", "5.0000")
    );
    let trades = read(&dir.0, "trades.tsv");
    let worst = trades
        .iter()
        .find(|t| t["cell"] == "1" && t["side"] == "all" && t["end"] == "worst" && t["rank"] == "1")
        .unwrap();
    assert_eq!(
        (
            worst["coin"].as_str(),
            worst["usd"].as_str(),
            worst["exit"].as_str()
        ),
        ("CCC", "-5.0000", "stop")
    );
    let gates = read(&dir.0, "gates.tsv");
    let g = gates.iter().find(|g| g["cell"] == "1").unwrap();
    // the hand prices do not move: 0 % of price, the engine's 1.07 % after its fees
    assert_eq!(g["stopped_all"], "2");
    assert_eq!(g["loss_pct_price_all"], "0.0000");
    assert_eq!(g["loss_pct_net_model_all"], "1.0700");
}

#[test]
fn the_delay_rows_stand_beside_their_main_cell() {
    let dir = tape("delay", &FILLS, "");
    std::fs::write(
        dir.0.join("names"),
        "1\tbe4-n-s1-r12\n2\tbe4-n-s1-r12-bf150\n3\tbe4-n-s1-r12-bf300\n",
    )
    .unwrap();
    std::fs::write(
        dir.0.join("cells.tsv"),
        "cell\tcanon\n1\tihs=1\n2\tihs=1\n3\tihs=1\n",
    )
    .unwrap();
    run_on(&dir, Vec::new());
    let rows = read(&dir.0, "delay.tsv");
    let long = rows.iter().find(|r| r["side"] == "long").unwrap();
    // one long trade in cell 1: 2 R; the rows of 150 and 300 ms are the other cells' longs, 4.14 and 1.14 %
    assert_eq!(long["r_50"], "2.0000");
    assert_eq!(long["delay"], "above 0 at 300 ms too");
    let short = rows.iter().find(|r| r["side"] == "short").unwrap();
    assert_eq!(short["delay"], "not above 0 at 50 ms");
    // the delay rows are not of the map: no neighbours and no words
    let cells = read(&dir.0, "cells.tsv");
    let late = row(&cells, "model", "2", "long");
    assert_eq!(
        (late["label"].as_str(), late["neighbours"].as_str()),
        ("-", "-")
    );
    // the most inside any 1 000 ms: 10, 999, 1000 and 1001
    assert_eq!(peak(&[0, 10, 999, 1000, 1001], 1000), 4);
}

#[test]
fn the_words_of_the_protocol_in_their_order() {
    assert!(step1_word(0.1, 0.05).contains("its book is walked"));
    assert_eq!(step1_word(-1.0, 0.19), "0: refuted for this cell");
    assert_eq!(step1_word(-1.0, 0.2), "0: not visible at the model price");
    assert_eq!(step2_word(1.0, 2.0, 1.0), "1: passes 1 to 1");
    assert_eq!(
        step2_word(1.0, 2.0, 2.4),
        "1: passes 1 to 1, 1 to 2 and better"
    );
    assert_eq!(
        step2_word(1.0, 2.0, 0.9),
        "2: in plus, does not pass 1 to 1"
    );
    assert_eq!(step2_word(-1.0, 2.0, 3.0), "3: not visible");
    assert_eq!(delay_word(1.0, 0.0, 1.0), "holds only at 50 ms");
    assert_eq!(delay_word(1.0, 1.0, -1.0), "holds up to 150 ms");
    // Holm over three: 0.01, 0.04, 0.5
    let p = holm(&[2.575_829, 2.053_749, 0.674_49]);
    for (got, want) in p.iter().zip([0.03, 0.08, 0.5]) {
        assert!((got - want).abs() < 1e-5, "{got} {want}");
    }
}

#[test]
fn a_name_gives_its_parts() {
    let p = name_parts("be4-o1-s0.5-r12-bf150").unwrap();
    assert_eq!(p, ["4", "o1", "0.5", "r12", "150"]);
    assert!(name_parts("be4-o1-s1").is_err());
}
