//! `book elsewhere --lists`, one rule a test.

use super::*;
use crate::wickentry::book::{pipeline, read::ORIGIN_MS};

const HOUR: i64 = 3_600_000;

fn table(dir: &Path, file: &str) -> Vec<HashMap<String, String>> {
    let text = std::fs::read_to_string(dir.join(file)).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    lines
        .map(|l| {
            head.iter()
                .zip(l.split('\t'))
                .map(|(k, v)| ((*k).to_string(), v.to_string()))
                .collect()
        })
        .collect()
}

/// A context of one block: AAA and BBB with one hour of window from `from`.
fn context(root: &Path, from: i64) {
    let ctx = root.join("2026-10");
    std::fs::create_dir_all(&ctx).unwrap();
    let to = from + HOUR;
    std::fs::write(
        ctx.join("windows.tsv"),
        format!("coin\tsym\tD\twend\tsrc\tdfl\n1\tAAA\t{from}\t{to}\t1\t0\n2\tBBB\t{from}\t{to}\t1\t0\n"),
    )
    .unwrap();
    std::fs::write(ctx.join("tk.tsv"), "").unwrap();
    let ranked = vec!["1"; 9_000].join(",");
    std::fs::write(
        ctx.join("rank.tsv"),
        format!("AAA\t{ranked}\nBBB\t{ranked}\n"),
    )
    .unwrap();
}

#[test]
fn a_flag_is_read_from_the_wicks_known_at_the_blow() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("events.tsv");
    let wick = 100 * DAY_MS;
    // out of order, as the table is by coin and not by time
    std::fs::write(
        &p,
        format!(
            "sym\ttk\ttx\nBBB\t{wick}\t0\nBBB\t{}\t0\n",
            wick - 40 * DAY_MS
        ),
    )
    .unwrap();
    let w = Wicks::read(&p).unwrap();
    let at = |t: i64| w.flags("BBB", t, false);
    // A: at the wick and 24 h after it still, a moment later not
    assert!(at(wick).a && at(wick + DAY_MS).a);
    assert!(!at(wick + DAY_MS + 1).a);
    // a wick after the blow is not known: the one 40 days ago is the last, B
    assert_eq!(
        at(wick - 1),
        Flags {
            old: false,
            a: false,
            b: true
        }
    );
    // B: 30 days after the wick not yet, a moment later yes; a coin without a wick ever
    assert!(!at(wick + NO_WICK_MS).b);
    assert!(at(wick + NO_WICK_MS + 1).b);
    assert!(w.flags("ZZZ", wick, false).b);
}

#[test]
fn a_list_is_the_flags_it_names() {
    let f = |old, a, b| Flags { old, a, b };
    let on = |x: Flags| -> Vec<&str> { LISTS.into_iter().filter(|l| x.on(l)).collect() };
    assert_eq!(on(f(false, true, false)), ["A", "added A", "added"]);
    assert_eq!(on(f(true, true, false)), ["old", "A"]);
    assert_eq!(on(f(false, false, true)), ["B", "added B", "added"]);
    assert_eq!(on(f(true, false, true)), ["old", "B"]);
    assert_eq!(on(f(false, false, false)), ["C"]);
    assert_eq!(on(f(true, false, false)), ["old"]);
}

/// The `.tk` day of a coin with one print at `t`, price x 1e8 `px`, a thousand coins.
fn one_print(root: &Path, sym: &str, t: i64, px: i64) {
    let day = t.div_euclid(DAY_MS);
    let off = u32::try_from(t - day * DAY_MS).unwrap();
    let raw = crate::breakout::store::encode(&[crate::breakout::tick::Tick::new(px, off, false)])
        .unwrap();
    let a = zstd::bulk::compress(&raw, 3).unwrap();
    let q = zstd::bulk::compress(&[1_u8], 3).unwrap();
    let mut file = vec![0_u8; 96];
    let size = |v: &[u8]| u32::try_from(v.len()).unwrap().to_le_bytes();
    for (at, x) in [
        (0, b"TK42".to_vec()),
        (
            4,
            crate::breakout::store::STORE_VERSION.to_le_bytes().to_vec(),
        ),
        (28, 1_u32.to_le_bytes().to_vec()),
        (64, size(&raw).to_vec()),
        (68, size(&a).to_vec()),
        (76, 3_u32.to_le_bytes().to_vec()),
        // the quantity step: with the 3 decimals at byte 76, a thousand coins
        (80, 1_000_000_u64.to_le_bytes().to_vec()),
        (88, 1_u32.to_le_bytes().to_vec()),
        (92, size(&q).to_vec()),
    ] {
        for (slot, byte) in file.iter_mut().skip(at).zip(x) {
            *slot = byte;
        }
    }
    file.extend(a);
    file.extend(q);
    let coin = root.join(sym);
    std::fs::create_dir_all(&coin).unwrap();
    let date = crate::breakout::xgrid::xcols::date_of_day(day);
    std::fs::write(coin.join(format!("{sym}-{date}.tk")), file).unwrap();
}

#[test]
fn the_lists_their_counts_and_the_fills_for_the_walk() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    let t0 = ORIGIN_MS;
    let dec4 = DEC_4 * DAY_MS + HOUR - t0;
    let mut fills = String::from(
        "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n",
    );
    let mut orders = String::from(
        "cell\tphase\tjob\tcoin\tsd\tt_gone_ms\tgone\tprice\tblow_pct\tmax1s_pct\tt_blow_ms\tt_bounce_ms\tt_order_ms\tref_price\n",
    );
    for (cell, coin, pos, t) in [
        (12, "AAA", 1, 60_000),
        (12, "BBB", 2, 2 * HOUR),
        (12, "CCC", 3, 120_000),
        (12, "DDD", 4, dec4),
        // on no list: a window in the 30 days, no wick
        (12, "AAA", 7, 10 * HOUR),
        // the twin's: CCC's own and one of BBB that only the twin has
        (61, "CCC", 5, 120_000),
        (61, "BBB", 6, 9_000_000),
    ] {
        let t = t0 + t;
        fills += &format!(
            "{cell}\t0\t2026-10\t{coin}\t{pos}\t1\t1\t100\t{t}\t2.0\t{}\t2.0\t30\t100\t5\t300\t-100\n",
            t + 1000
        );
        orders += &format!(
            "{cell}\t0\t2026-10\t{coin}\t1\t{t}\tfilled\t2.0\t6\t6\t{}\t{}\t{}\t2.1\n",
            t - 300,
            t - 200,
            t - 150
        );
    }
    // taken away by the second MACD, and it holds the deposit when BBB's order is sent
    let t = t0 + 2 * HOUR;
    orders += &format!(
        "12\t0\t2026-10\tBBB\t1\t{}\twave\t2.0\t6\t6\t{}\t{}\t{}\t2.1\n",
        t + 500,
        t - 2_000,
        t - 1_500,
        t - 1_000
    );
    std::fs::create_dir_all(at("p0")).unwrap();
    std::fs::write(at("p0").join("fills.tsv"), fills).unwrap();
    std::fs::write(at("p0").join("blow-orders.tsv"), orders).unwrap();
    std::fs::write(
        at("names"),
        "cell\tname\n12\tq-be4-w1000\n61\tq-be5-w1000-bb2\n",
    )
    .unwrap();
    context(&at("ctx"), t0);
    // BBB's wick an hour in; AAA's four days back, CCC's two; DDD has none
    std::fs::write(
        at("events.tsv"),
        format!(
            "sym\ttk\nBBB\t{}\nAAA\t{}\nCCC\t{}\n",
            t0 + HOUR,
            t0 - 4 * DAY_MS,
            t0 - 2 * DAY_MS
        ),
    )
    .unwrap();
    std::fs::create_dir_all(at("list")).unwrap();
    // DDD's last day file is 4 December, the run goes on to the 17th
    std::fs::write(
        at("list").join("days.tsv"),
        format!("coin\tsym\tday\tusd\tstep_e8\n4\tDDD\t{DEC_4}\t1\t0\n"),
    )
    .unwrap();
    std::fs::write(
        at("list").join("coins.tsv"),
        "coin\tsym\tlisting_first_ms\n",
    )
    .unwrap();
    let mut args = Args {
        runs: vec![at("p0")],
        names: at("names"),
        walk: Vec::new(),
        old_ctx: at("ctx"),
        blocks: "2026-10:2026-10-20:2026-12-18".into(),
        topn: 25,
        arm: "2880:0".into(),
        list: at("list"),
        ticks: at("ticks"),
        exclude: "LYNUSDT".into(),
        out: at("out"),
        draws: 50,
        seed: 1,
        threads: 2,
        only: Only::All,
        lists: Some(at("events.tsv")),
        walk_list: Some(at("walk")),
    };
    run(&args).unwrap();
    let out = at("out");
    let check = table(&out, "lists-check.tsv");
    for (list, fills, trades, usd) in [
        ("old", "1.0000", "1.0000", "5.0000"),
        ("A", "1.0000", "0.0000", "0.0000"),
        ("B", "1.0000", "1.0000", "5.0000"),
        ("added A", "1.0000", "0.0000", "0.0000"),
        ("added B", "1.0000", "1.0000", "5.0000"),
        ("added", "2.0000", "1.0000", "5.0000"),
        ("C", "2.0000", "2.0000", "10.0000"),
    ] {
        let r = check
            .iter()
            .find(|r| r["cell"] == "q-be4-w1000" && r["list"] == list && r["mark"] == "bounce")
            .unwrap();
        assert_eq!(
            (r["fills"].as_str(), r["trades"].as_str(), r["usd"].as_str()),
            (fills, trades, usd),
            "{list}"
        );
    }
    let rules = table(&out, "lists-rules.tsv");
    for (rule, orders, fills) in [
        ("5 % within 1 s", "0.0000", "0.0000"),
        ("a known wick in 24 h (A)", "4.0000", "4.0000"),
        ("no known wick in 30 days (B)", "5.0000", "4.0000"),
        ("A or B", "3.0000", "3.0000"),
        ("the engine's arming (old)", "5.0000", "4.0000"),
        ("order taken away by the second MACD", "1.0000", "-"),
        (
            "the first order takes the deposit, list added",
            "1.0000",
            "1.0000",
        ),
        (
            "one blow a coin and side a minute (base: the twin)",
            "-",
            "1.0000",
        ),
    ] {
        let r = rules
            .iter()
            .find(|r| r["cell"] == "q-be4-w1000" && r["rule"] == rule)
            .unwrap();
        assert_eq!(
            (r["orders_removed"].as_str(), r["fills_removed"].as_str()),
            (orders, fills),
            "{rule}"
        );
    }
    let answers = table(&out, "lists-answers.tsv");
    assert!(answers.iter().all(|r| r["price"] == "model"));
    let added = |days: &str| {
        answers
            .iter()
            .find(|r| {
                r["cell"] == "q-be4-w1000"
                    && r["list"] == "added"
                    && r["fills"] == "all"
                    && r["days"] == days
            })
            .unwrap()["trades"]
            .clone()
    };
    assert_eq!(added("all"), "1.0000");
    assert_eq!(added("without a contract's last 72 h"), "0.0000");
    assert_eq!(added("a contract's last 72 h alone"), "1.0000");
    // the fills of the old list, A and B; the three of C only are left out
    let walked = std::fs::read_to_string(at("walk").join("p0").join("fills.tsv")).unwrap();
    let pos: Vec<&str> = walked
        .lines()
        .skip(1)
        .filter_map(|l| l.split('\t').nth(4))
        .collect();
    assert_eq!(pos, ["1", "2", "4", "6"]);

    // the same with a walk (every exit walked at the model's result): the accounts that reinvest
    let mut walk = String::from("cell\tphase\tjob\tcoin\tpos\tlot\tstatus\treal_net_bps\n");
    for (cell, coin, pos) in [
        (12, "AAA", 1),
        (12, "BBB", 2),
        (12, "CCC", 3),
        (12, "DDD", 4),
        (12, "AAA", 7),
        (61, "CCC", 5),
        (61, "BBB", 6),
    ] {
        walk += &format!("{cell}\t0\t2026-10\t{coin}\t{pos}\t1\twalked\t100\n");
    }
    std::fs::write(at("walk.tsv"), walk).unwrap();
    // one print under AAA's buy at 2.0, 10 ms after its order arrives (`t_order_ms`), far above the lot: the only print of the tape
    one_print(&at("ticks"), "AAA", t0 + 60_000 - 140, 199_000_000);
    args.walk = vec![at("walk.tsv")];
    run(&args).unwrap();
    let reinvested = table(&out, "lists-reinvest.tsv");
    let row = |grid: &str| {
        reinvested
            .iter()
            .find(|r| {
                r["cell"] == "q-be4-w1000"
                    && r["list"] == "added"
                    && r["fills"] == "all"
                    && r["side"] == "all"
                    && r["grid"] == grid
            })
            .unwrap()
    };
    // two lots of 1 % each, apart in time: 500 x 1.01 x 1.01
    for grid in ["0", "4 grids / 4", "lowest grid", "highest grid"] {
        let r = row(grid);
        assert_eq!(
            (
                r["trades"].as_str(),
                r["end_usd"].as_str(),
                r["win_pct"].as_str()
            ),
            ("2.0000", "510.0500", "100.0000"),
            "{grid}"
        );
    }
    // that print is the old list's one lot filled: counted from the arrival, not 50 ms after it
    let filled = table(&out, "lists-fill.tsv");
    let old = filled
        .iter()
        .find(|r| r["cell"] == "q-be4-w1000" && r["list"] == "old")
        .unwrap();
    assert_eq!(old["filled_pct"], "100.0000", "{old:?}");
    assert!(table(&out, "lists-displaced.tsv")
        .iter()
        .any(|r| r["cell"] == "q-be4-w1000" && r["list"] == "added"));
}

#[test]
fn the_prints_are_counted_from_the_arrival_to_the_end_beyond_the_price_and_at_it() {
    let t = [99, 100, 150, 200, 201];
    let p = [9.0, 10.0, 9.9, 10.1, 9.0];
    let usd = [1.0, 2.0, 4.0, 8.0, 16.0];
    // a buy at 10: the 9.9 is beyond, the 10.1 is neither; a sale: the other way round
    let buy = printed(&t, &p, &usd, (100, 200), 10.0, 1.0);
    assert_eq!(
        buy,
        Printed {
            beyond: 4.0,
            at: 2.0
        }
    );
    let sale = printed(&t, &p, &usd, (100, 200), 10.0, -1.0);
    assert_eq!(
        sale,
        Printed {
            beyond: 8.0,
            at: 2.0
        }
    );
}

#[test]
fn a_fill_needs_the_lot_beyond_the_price_or_the_queue_and_the_lot_at_it() {
    let pr = |beyond, at| Some(Printed { beyond, at });
    let by = |x, rest| fill_by(x, rest, 500.0);
    assert_eq!(by(pr(500.0, 0.0), None), FillBy::Filled);
    assert_eq!(by(pr(499.0, 0.0), None), FillBy::Unknown);
    assert_eq!(by(pr(0.0, 1_500.0), Some(1_000.0)), FillBy::Filled);
    assert_eq!(by(pr(0.0, 1_499.0), Some(1_000.0)), FillBy::Part);
    assert_eq!(by(pr(499.0, 0.0), Some(1_000.0)), FillBy::Part);
    assert_eq!(by(pr(0.0, 1_000.0), Some(1_000.0)), FillBy::Not);
    assert_eq!(by(None, Some(0.0)), FillBy::Unknown);
}

#[test]
fn the_parts_of_the_cost_add_up_and_a_lot_the_rule_does_not_fill_is_the_entry() {
    let (model, real) = ((5.0, 1.0), Some((2.0, 0.4)));
    let usd = |fill, how| PARTS.map(|(_, p)| p.pair(fill, how, model, real).map(|x| x.0));
    // whole, stops, signal, entry
    let stop = usd(FillBy::Filled, HOW_STOP);
    assert_eq!(stop, [Some(-3.0), Some(-3.0), Some(0.0), Some(0.0)]);
    let signal = usd(FillBy::Filled, 30);
    assert_eq!(signal, [Some(-3.0), Some(0.0), Some(-3.0), Some(0.0)]);
    for fill in [FillBy::Part, FillBy::Not] {
        assert_eq!(
            usd(fill, 30),
            [Some(-5.0), Some(0.0), Some(0.0), Some(-5.0)]
        );
    }
    assert_eq!(usd(FillBy::Unknown, 30), [None; 4]);
    // a filled lot without a book has no pair
    assert_eq!(Part::Whole.pair(FillBy::Filled, 30, model, None), None);
}

#[test]
fn every_dollar_column_has_its_percent_of_the_deposit_beside() {
    let mut l = Line::new();
    put(&mut l, "cell", "x");
    put(&mut l, "usd", "25.0000");
    put(&mut l, "lo", "-5.0000");
    put(&mut l, "r", "0.5000");
    put(&mut l, "worst_usd", "-");
    let mut lines = vec![l];
    percent(&mut lines);
    let got: Vec<(&str, &str)> = lines[0]
        .iter()
        .map(|c| (c.0.as_str(), c.1.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("cell", "x"),
            ("usd", "25.0000"),
            ("usd_pct", "5.0000"),
            ("lo", "-5.0000"),
            ("lo_pct", "-1.0000"),
            ("r", "0.5000"),
            ("worst_usd", "-"),
        ]
    );
}

#[test]
fn a_trade_is_sized_by_the_deposit_booked_at_its_fill() {
    // 10 October, 10 November, 10 December 2026, GMT
    let day = |d: i64| d * DAY_MS;
    let (oct, nov, dec) = (day(20_736), day(20_767), day(20_797));
    let trades = [
        (oct, oct + 10, 50.0),
        // filled while the first is open: sized by 500
        (oct + 5, nov, 100.0),
        // filled after the first was booked (550), before the second: 1.1 times, booked in December
        (oct + 15, dec, -100.0),
    ];
    let got = reinvest(&trades, &[202_610, 202_611, 202_612]);
    assert!((got.end - 540.0).abs() < 1e-9, "{got:?}");
    for (at, want) in got.at_month.iter().zip([550.0, 650.0, 540.0]) {
        assert!((at - want).abs() < 1e-9, "{got:?}");
    }
    assert!(
        (got.drawdown_pct - 110.0 / 650.0 * 100.0).abs() < 1e-9,
        "{got:?}"
    );
}

#[test]
fn the_daily_returns_have_every_day_of_the_window() {
    let day = |d: i64| d * DAY_MS;
    // two exits on the second day, one past the last day, none on the first and third
    let booked = [
        (day(101), 50.0),
        (day(101) + 1, -10.0),
        (day(104) + 7, 27.0),
    ];
    let got = daily_returns(&booked, (100, 103));
    let want = [0.0, 40.0 / 500.0, 0.0, 27.0 / 540.0];
    assert_eq!(got.len(), want.len());
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() < 1e-12, "{got:?}");
    }
    // mean 0.0325, sample deviation of the four: sharpe over 365 days a year
    let avg = 0.13 / 4.0;
    let var = [0.0, 0.08, 0.0, 0.05]
        .iter()
        .map(|r| (r - avg) * (r - avg))
        .sum::<f64>()
        / 3.0;
    assert!((sharpe(&got) - avg / var.sqrt() * 365.0_f64.sqrt()).abs() < 1e-9);
}

#[test]
fn the_metrics_of_an_account_by_hand() {
    let day = |d: i64| d * DAY_MS;
    let trade = |t_in: i64, t_out: i64, net: f64, mfe: f64, mae: f64| Trade {
        phase: "0".into(),
        job: "j".into(),
        coin: "AAA".into(),
        pos: "1".into(),
        lot: "1".into(),
        sd: 1,
        t_in,
        t_out,
        how: 1,
        p_in: 1.0,
        p_out: 1.0,
        filled: 500.0,
        mfe,
        mae,
        size: 500.0,
        planned: 10.0,
        partial: false,
        net,
        real: net,
        deep: net,
        unknown: false,
        taken: true,
    };
    // $50 on the first day, then -25 sized by 550 the same day, then -25 sized by 522.5 the next
    let trades = [
        trade(day(100), day(100) + 10_000, 0.1, 0.02, -0.01),
        trade(day(100) + 20_000, day(100) + 30_000, -0.05, 0.01, -0.02),
        trade(day(101), day(101) + 4_000, -0.05, 0.03, -0.03),
    ];
    let of: Vec<&Trade> = trades.iter().collect();
    let grid: Vec<(i64, i64, f64)> = of
        .iter()
        .map(|t| (t.t_in, t.t_out, t.usd(Price::Model)))
        .collect();
    let r = reinvest(&grid, &[]);
    let got: HashMap<&str, f64> = metrics(&grid, &of, &r, (100, 101)).into_iter().collect();
    for (name, want) in [
        ("win_pct", 100.0 / 3.0),
        ("mean_win_pct", 10.0),
        ("mean_loss_pct", -5.0),
        ("win_loss", 2.0),
        ("profit_factor", 50.0 / 53.625),
        ("sharpe", sharpe(&[0.045, -0.05])),
        ("worst_pct", -5.0),
        ("mfe_pct_median", 2.0),
        ("mae_pct_median", -2.0),
        ("days_plus", 1.0),
        ("days_minus", 1.0),
        ("loss_run", 2.0),
        ("hold_s_median", 10.0),
    ] {
        assert!((got[name] - want).abs() < 1e-9, "{name}: {got:?}");
    }
}

#[test]
fn a_lot_one_account_takes_and_the_other_refuses_is_counted_once_a_grid() {
    let alone = [(1, 5.0), (2, -3.0), (3, 1.0)];
    assert_eq!(only_in(&alone, &[(2, -3.0)], 2), (1.0, 3.0));
    assert_eq!(only_in(&[(2, -3.0)], &alone, 2), (0.0, 0.0));
}

#[test]
fn the_last_72_h_are_the_three_days_up_to_a_contracts_last_file() {
    assert!(in_last_days(100, 200, 100) && in_last_days(100, 200, 98));
    assert!(!in_last_days(100, 200, 97));
    // a contract whose files go on to the run's last day has no last days
    assert!(!in_last_days(200, 200, 200));
}

#[test]
fn a_count_of_missing_hours_leaves_out_the_stored_and_the_marked() {
    let dir = tempfile::tempdir().unwrap();
    let opts = pipeline::Opts::new(dir.path().to_path_buf(), 1, 1, 0);
    let jobs = pipeline::jobs([("AAA".to_string(), 0, 0), ("BBB".to_string(), 0, 0)].into_iter());
    assert_eq!(pipeline::missing(&jobs, &opts).unwrap(), 2);
    let stored = crate::wickentry::book::store::path(dir.path(), "AAA", 0).unwrap();
    let marker = crate::wickentry::book::store::missing_path(&stored);
    std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
    std::fs::write(marker, "").unwrap();
    assert_eq!(pipeline::missing(&jobs, &opts).unwrap(), 1);
}
