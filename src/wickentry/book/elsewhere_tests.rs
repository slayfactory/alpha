//! `book elsewhere`, one rule a test.

use super::*;

/// A fall of 4 % at 10 s (the blow), a print at 96.5, then 94 (deeper), the bounce print at 96, and after the order another fall to 90.
const T: [i64; 7] = [0, 9_000, 10_000, 10_100, 10_200, 10_300, 10_340];
const P: [f64; 7] = [100.0, 100.0, 96.0, 96.5, 94.0, 96.0, 90.0];

fn stamp() -> Stamp {
    Stamp {
        t_blow: 10_000,
        t_bounce: 10_300,
        t_order: 10_350,
        ref_p: 100.0,
    }
}

#[test]
fn the_mark_of_the_rule_stops_at_the_bounce_print() {
    let m = mark(&T, &P, 1_000, &stamp(), 1.0).unwrap();
    assert!((m.ref_p - 100.0).abs() < 1e-9);
    // 94 against 100 one second back; the 90 came after the bounce
    assert!((m.at_bounce - 6.0).abs() < 1e-9, "{}", m.at_bounce);
    assert!((m.at_order - 10.0).abs() < 1e-9, "{}", m.at_order);
    // a tape without the blow print gives none
    let s = Stamp {
        t_blow: 10_050,
        ..stamp()
    };
    assert!(mark(&T, &P, 1_000, &s, 1.0).is_none());
}

fn item(fill: &Fill, max1s: f64) -> Item<'_> {
    Item {
        fill,
        mark: Some(Mark {
            at_order: max1s,
            at_bounce: max1s,
            ref_p: 1.0,
        }),
        traded: None,
        group: "N",
        band: NO_FILE,
        step: None,
        booked: Booked::default(),
        real: 0.0,
        known: false,
        young: false,
        beside_listed: false,
    }
}

fn fill(coin: &str, t_in: i64, net: f64) -> Fill {
    Fill {
        cell: 12,
        trade: Trade {
            phase: "0".into(),
            job: "j".into(),
            coin: coin.into(),
            pos: "0".into(),
            lot: "1".into(),
            sd: 1,
            t_in,
            t_out: t_in + 1000,
            how: 30,
            p_in: 1.0,
            p_out: 1.0,
            filled: 500.0,
            mfe: 0.0,
            mae: 0.0,
            size: 500.0,
            planned: 5.0,
            partial: false,
            net,
            real: net,
            deep: net,
            unknown: false,
            taken: false,
        },
        blow: 0.0,
        max1s: 0.0,
        walk: None,
        stamp: Stamp::default(),
    }
}

#[test]
fn the_rule_takes_five_and_more_and_the_controls_stand_apart() {
    let f = fill("A", 0, 0.0);
    let sets = |v: f64| {
        SETS.into_iter()
            .filter(|s| item(&f, v).in_set(s))
            .collect::<Vec<_>>()
    };
    assert_eq!(sets(5.0), ["rule", "all"]);
    assert_eq!(sets(4.999), ["all", "4to5"]);
    assert_eq!(sets(4.0), ["all", "4to5"]);
    assert_eq!(sets(3.999), ["all", "under4"]);
}

/// Two 500 $ lots at once: the account of the set takes the first; a set without it takes the second.
#[test]
fn every_set_has_its_own_account_at_its_own_price() {
    let (a, b) = (fill("A", 0, 0.01), fill("B", 500, 0.02));
    let (a, mut b) = (item(&a, 6.0), item(&b, 6.0));
    b.real = -0.01;
    let both = account(&[&b, &a], false, None);
    let taken: Vec<(&str, bool)> = both
        .iter()
        .map(|h| (h.fill.trade.coin.as_str(), h.fill.trade.taken))
        .collect();
    assert_eq!(taken, [("A", true), ("B", false)]);
    let alone = account(&[&b], true, None);
    assert!(alone[0].fill.trade.taken && alone[0].fill.trade.unknown);
    assert!((alone[0].fill.trade.net + 0.01).abs() < 1e-12);
    assert!((alone[0].item.real + 0.01).abs() < 1e-12);
}

#[test]
fn a_volume_band_holds_its_lower_edge_and_a_band_without_walked_lots_takes_the_mean_of_all() {
    assert_eq!(band_of(Some(4_999_999.0)), "under 5M");
    assert_eq!(band_of(Some(5e6)), "5-20M");
    assert_eq!(band_of(Some(70e6)), "70-850M");
    assert_eq!(band_of(Some(850e6)), "over 850M");
    assert_eq!(band_of(None), NO_FILE);
    // the worst quarter: two of five, one of two
    let (by, all) = band_gaps(&[
        ("5-20M", 0.002),
        ("5-20M", 0.005),
        ("5-20M", 0.001),
        ("5-20M", 0.004),
        ("5-20M", 0.003),
        ("20-70M", 0.001),
        ("20-70M", 0.006),
    ]);
    assert!((by["5-20M"] - 0.0045).abs() < 1e-12);
    assert!((by["20-70M"] - 0.006).abs() < 1e-12);
    assert!((all - 0.0055).abs() < 1e-12);
    assert!(!by.contains_key("under 5M"));
}

#[test]
fn the_fourth_of_december_is_cut_by_the_gmt_date_and_its_event_by_the_minutes() {
    let at = |day: i64, h: i64, m: i64| day * DAY_MS + (h * 60 + m) * 60_000;
    let [(_, day), (_, event)] = WITHOUT;
    // 22:50 GMT of 4 December is 02:50 of the 5th at GMT+4
    assert!(day(at(DEC_4, 22, 50)) && event(at(DEC_4, 22, 50)));
    // 21:30 GMT of the 3rd is already the 4th at GMT+4
    assert!(!day(at(DEC_4 - 1, 21, 30)) && !event(at(DEC_4 - 1, 21, 30)));
    assert!(day(at(DEC_4, 1, 0)) && !event(at(DEC_4, 1, 0)));
    assert!(event(at(DEC_4, 22, 46)) && event(at(DEC_4, 23, 10) + 59_999));
    assert!(!event(at(DEC_4, 22, 46) - 1) && !event(at(DEC_4, 23, 11)));
}

#[test]
fn a_step_band_holds_its_lower_edge() {
    assert_eq!(step_band(Some(0.000_099)), "step under 0.01%");
    // 0.00001 over 0.1 is a float below 0.0001
    assert_eq!(step_band(Some(0.000_01 / 0.1)), "step 0.01-0.03%");
    assert_eq!(step_band(Some(0.000_3)), "step 0.03-0.1%");
    assert_eq!(step_band(Some(0.001)), "step 0.1% and more");
    assert_eq!(step_band(None), NO_FILE);
}

#[test]
fn a_listed_blow_beside_is_another_coin_within_a_minute() {
    let blows = vec![(100_000, "A".to_string()), (200_000, "B".to_string())];
    assert!(beside(&blows, 160_000, "B"));
    assert!(!beside(&blows, 160_001, "B"));
    assert!(beside(&blows, 40_000, "B"));
    assert!(!beside(&blows, 100_000, "A"));
}

/// The whole reading on hand files. AAA fills inside its old window while ranked (I), BBB a coin of an old window outside it (H), CCC in no
/// window (N). The tick store is empty: the marks fall back to the orders' own. CCC has no book: it takes the gap of its volume band, 40 bps
/// measured on AAA.
#[test]
fn groups_costs_and_the_price_of_a_lot_without_a_book() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    let t0 = crate::wickentry::book::read::ORIGIN_MS;
    let mut fills = String::from(
        "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n",
    );
    let mut orders = String::from(
        "cell\tphase\tjob\tcoin\tsd\tt_gone_ms\tgone\tprice\tblow_pct\tmax1s_pct\tt_blow_ms\tt_bounce_ms\tt_order_ms\tref_price\n",
    );
    // (coin, pos, fill time from the start of October)
    for (coin, pos, t) in [
        ("AAA", 1, 60_000),
        ("BBB", 2, 7_200_000),
        ("CCC", 3, 120_000),
        // in no window, filled on 4 December
        ("DDD", 4, DEC_4 * DAY_MS + 3_600_000 - t0),
    ] {
        let t = t0 + t;
        // AAA leaves by its stop: the one lot of the later sale
        let how = if coin == "AAA" { 4 } else { 30 };
        fills += &format!(
            "12\t0\tj\t{coin}\t{pos}\t1\t1\t100\t{t}\t2.0\t{}\t2.0\t{how}\t100\t5\t300\t-100\n",
            t + 1000
        );
        orders += &format!(
            "12\t0\tj\t{coin}\t1\t{t}\tfilled\t2.0\t6\t6\t{}\t{}\t{}\t2.1\n",
            t - 300,
            t - 200,
            t - 150
        );
    }
    // the twin's fills: CCC's own (both cells hold it) and one of BBB that only the twin has
    for (coin, pos, t) in [("CCC", 5, 120_000), ("BBB", 6, 9_000_000)] {
        let t = t0 + t;
        fills += &format!(
            "61\t0\tj\t{coin}\t{pos}\t1\t1\t100\t{t}\t2.0\t{}\t2.0\t30\t100\t5\t300\t-100\n",
            t + 1000
        );
        orders += &format!(
            "61\t0\tj\t{coin}\t1\t{t}\tfilled\t2.0\t6\t6\t{}\t{}\t{}\t2.1\n",
            t - 300,
            t - 200,
            t - 150
        );
    }
    std::fs::create_dir_all(at("run")).unwrap();
    std::fs::write(at("run").join("fills.tsv"), fills).unwrap();
    std::fs::write(at("run").join("blow-orders.tsv"), orders).unwrap();
    std::fs::write(
        at("names"),
        "cell\tname\n12\tq-be4-w1000\n61\tq-be5-w1000-bb2\n",
    )
    .unwrap();
    std::fs::write(
        at("walk.tsv"),
        "cell\tphase\tjob\tcoin\tpos\tlot\tstatus\treal_net_bps\tspread_bps\ttouch_ms\ts100_model_bps\ts100_real_bps\ts100_signal\ts250_model_bps\ts250_real_bps\ts250_signal\tage\tlater_status\tlater_real_bps\tlater_age\n12\t0\tj\tAAA\t1\t1\twalked\t60\t8\t900\t-200\t-190\t0\t-210\t-230\t1\t20\twalked\t-300\t170\n",
    )
    .unwrap();
    let ctx = at("ctx").join("2026-10");
    std::fs::create_dir_all(&ctx).unwrap();
    std::fs::write(
        ctx.join("windows.tsv"),
        format!(
            "coin\tsym\tD\twend\tsrc\tdfl\n1\tAAA\t{t0}\t{0}\t1\t0\n2\tBBB\t{t0}\t{0}\t1\t0\n",
            t0 + 3_600_000
        ),
    )
    .unwrap();
    std::fs::write(ctx.join("tk.tsv"), "").unwrap();
    let ranked = vec!["1"; 9_000].join(",");
    std::fs::write(
        ctx.join("rank.tsv"),
        format!("AAA\t{ranked}\nBBB\t{ranked}\n"),
    )
    .unwrap();
    std::fs::create_dir_all(at("list")).unwrap();
    let day = t0 / DAY_MS - 1;
    // the day of the blows: AAA's step is 0.01 % of its price 2.0, CCC's 0.1 %
    let today = (t0 + 59_700) / DAY_MS;
    std::fs::write(
        at("list").join("days.tsv"),
        format!(
            "coin\tsym\tday\tusd\tstep_e8\n1\tAAA\t{day}\t1000000\t0\n3\tCCC\t{day}\t2000000\t0\n1\tAAA\t{today}\t1\t20000\n3\tCCC\t{today}\t1\t200000\n"
        ),
    )
    .unwrap();
    std::fs::write(
        at("list").join("coins.tsv"),
        format!("coin\tsym\tlisting_first_ms\n3\tCCC\t{t0}\n"),
    )
    .unwrap();
    let args = |only, walk: Vec<PathBuf>, out| Args {
        runs: vec![at("run")],
        names: at("names"),
        walk,
        old_ctx: at("ctx"),
        blocks: "2026-10:2026-10-01:2026-10-31".into(),
        topn: 25,
        arm: "2880:0".into(),
        list: at("list"),
        ticks: at("ticks"),
        exclude: "LYNUSDT".into(),
        out,
        draws: 50,
        seed: 1,
        threads: 2,
        only,
        lists: None,
        walk_list: None,
    };
    // step 0 needs no walk: the model of O less 0.17 $ a trade, 15 - 3 x 0.17
    run(&args(Only::Step0, Vec::new(), at("zero"))).unwrap();
    let step0 = std::fs::read_to_string(at("zero").join("step0.tsv")).unwrap();
    for line in [
        "q-be4-w1000\tO\t3.0000\t3.0000\t14.4900\t5.0000",
        "q-be5-w1000-bb2\tO\t2.0000\t2.0000\t9.6600\t5.0000",
        "only q-be5-w1000-bb2\tO\t1.0000\t1.0000\t4.8300\t5.0000",
    ] {
        assert!(step0.lines().any(|l| l == line), "{line} in {step0}");
    }
    assert!(!at("zero").join("main.tsv").exists());
    run(&args(Only::All, vec![at("walk.tsv")], at("out"))).unwrap();
    let read = |file: &str| -> Vec<HashMap<String, String>> {
        let text = std::fs::read_to_string(at("out").join(file)).unwrap();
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
    };
    let main = read("main.tsv");
    let row_of = |group: &str, price: &str, days: &str| {
        main.iter()
            .find(|r| {
                r["group"] == group
                    && r["price"] == price
                    && r["side"] == "all"
                    && r["days"] == days
                    && r["account"] == "order"
            })
            .unwrap()
    };
    let row = |group: &str, price: &str| row_of(group, price, "all");
    // O = BBB, CCC and DDD in one account; without 4 December DDD is out of it
    // DDD is filled at 01:00 GMT of 4 December: out without the day, in without the evening's event alone
    for (days, trades, usd) in [
        ("all", "3.0000", 15.0),
        ("without 4 Dec", "2.0000", 10.0),
        ("without 4 Dec 22:46-23:10", "3.0000", 15.0),
    ] {
        let r = row_of("O", "model", days);
        assert_eq!(r["trades"], trades, "{days}");
        assert!(
            (r["usd"].parse::<f64>().unwrap() - usd).abs() < 1e-3,
            "{days}"
        );
    }
    for (group, known, counted, real, model) in [
        ("I", "100.0000", "yes", 3.0, 5.0),
        ("N", "0.0000", "not counted", 6.0, 10.0),
    ] {
        let r = row(group, "real");
        assert!(
            (r["usd"].parse::<f64>().unwrap() - real).abs() < 1e-3,
            "{group}"
        );
        assert_eq!(
            (r["known_pct"].as_str(), r["counted"].as_str()),
            (known, counted)
        );
        assert!((row(group, "model")["usd"].parse::<f64>().unwrap() - model).abs() < 1e-3);
    }
    assert_eq!(row("H", "model")["trades"], "1.0000");
    // 0.15 s later the book of AAA pays 40 bps of 500 $ less
    let later = read("later.tsv");
    let sold = later
        .iter()
        .find(|r| {
            r["group"] == "I" && r["at_ms"] == "250" && r["side"] == "all" && r["part"] == "all"
        })
        .unwrap();
    for (column, value) in [
        ("lots", "1.0000"),
        ("diff_usd", "-2.0000"),
        ("mean_usd", "-11.5000"),
        ("fell_on_pct", "100.0000"),
        ("signal_first", "1.0000"),
        ("known_pct", "100.0000"),
    ] {
        assert_eq!(sold[column], value, "{column}");
    }
    assert!(later
        .iter()
        .any(|r| r["part"] == "touch later" && r["group"] == "I" && r["lots"] == "1.0000"));
    // the price step: CCC stands on the last edge (inside it), 2 % of bounce are 20 steps and the stop of a quarter of 6 % is 15
    let by_step = read("steps.tsv");
    let step = |group: &str, band: &str| {
        by_step
            .iter()
            .find(|r| r["group"] == group && r["step"] == band)
            .unwrap()
    };
    let coarse = step("O", "step 0.1% and more");
    for (column, value) in [
        ("fills", "1"),
        ("trades", "1.0000"),
        ("usd", "3.0000"),
        ("model_usd", "5.0000"),
        ("bounce_steps_median", "20.0000"),
        ("stop_steps_median", "15.0000"),
    ] {
        assert_eq!(coarse[column], value, "{column}");
    }
    // AAA: 8 bps of spread on a step of 1 bps
    assert_eq!(
        step("I", "step 0.01-0.03%")["spread_steps_median"],
        "8.0000"
    );
    let answers = read("answers.tsv");
    let without = answers
        .iter()
        .find(|r| r["row"] == "O without step 0.1% and more" && r["price"] == "model")
        .unwrap();
    assert_eq!(without["trades"], "2.0000");
    // CCC is the one coarse fill; BBB and DDD have no step and are in neither
    for (row, trades) in [
        ("O under step 0.03%", "0.0000"),
        ("O on step 0.03% and more", "1.0000"),
    ] {
        let r = answers
            .iter()
            .find(|r| r["row"] == row && r["price"] == "real")
            .unwrap();
        assert_eq!(r["trades"], trades, "{row}");
    }
    // MAIN 2 on the stop of AAA: -300 bps 0.15 s later against 60 at the exit, both from the book row 170 ms old then, 20 ms at the exit
    let main2 = read("main2.tsv");
    let pair = main2
        .iter()
        .find(|r| r["cell"] == "q-be4-w1000" && r["group"] == "I" && r["side"] == "all")
        .unwrap();
    for (column, value) in [
        ("lots", "1.0000"),
        ("same_row", "1.0000"),
        ("diff_usd", "-18.0000"),
    ] {
        assert_eq!(pair[column], value, "{column}");
    }
    let costs = read("costs.tsv");
    let cost = costs
        .iter()
        .find(|r| r["group"] == "I" && r["volume"] == "under 5M")
        .unwrap();
    assert_eq!(cost["gap_bps_mean"], "40.0000");
    assert_eq!(cost["spread_bps_mean"], "8.0000");
    let splits = read("splits.tsv");
    let young = splits
        .iter()
        .find(|r| {
            r["group"] == "N"
                && r["part"] == "on a listing under a day"
                && r["price"] == "model"
                && r["side"] == "all"
        })
        .unwrap();
    assert_eq!(young["trades"], "1.0000");
}
