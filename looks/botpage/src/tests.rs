use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::chart::{self, jobs, AFTER_MS, BEFORE_MS, WARM_MS};
use crate::tape::joined;

use crate::report::{day_ms, Folder, State};
use crate::run::DAY_MS;
use crate::{report, Days};

/// A folder of the test's own.
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("botpage-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn add(dir: &Path, name: &str, text: &str) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(name))
        .unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

/// 2027-01-01 00:00 UTC.
const DAY: i64 = 1_798_761_600_000;

fn row(coin: &str, side: i32, kind: &str, ms: i64, px: &str, qty: &str, send: i64) -> String {
    tagged(coin, side, kind, ms, px, qty, send, "0.00000000", "")
}

#[allow(clippy::too_many_arguments)]
fn tagged(
    coin: &str,
    side: i32,
    kind: &str,
    ms: i64,
    px: &str,
    qty: &str,
    send: i64,
    usd: &str,
    flags: &str,
) -> String {
    format!(
        "0\t{coin}\t{side}\t{kind}\t{ms}\t{px}\t{qty}\t1\t{send}\t0.00001000\t1.00000000\t{usd}\t{flags}\n"
    )
}

/// A long of 100 coins at 2: a take of 40 at 2.1, the rest at the stop at 1.9.
fn lot(coin: &str, send: i64) -> String {
    [
        row(coin, 1, "send", send, "2.00000000", "100.00000000", send),
        row(
            coin,
            1,
            "fill",
            send + 5,
            "2.00000000",
            "100.00000000",
            send,
        ),
        tagged(
            coin,
            1,
            "exit",
            send + 10,
            "2.10000000",
            "40.00000000",
            send,
            "3.90000000",
            "take",
        ),
        tagged(
            coin,
            1,
            "exit",
            send + 20,
            "1.90000000",
            "60.00000000",
            send,
            "-6.10000000",
            "market stop",
        ),
    ]
    .concat()
}

fn read(d: &Path, money: bool, now: i64) -> Value {
    let mut folder = Folder::new(d);
    folder.refresh().unwrap();
    let state = folder.state();
    report(
        &folder.run,
        state.as_ref(),
        money,
        500.0,
        now,
        &Days::default(),
    )
}

#[test]
fn a_day_of_the_names_is_its_utc_midnight() {
    assert_eq!(day_ms("1970-01-01"), Some(0));
    assert_eq!(day_ms("2027-01-01"), Some(DAY));
    assert_eq!(day_ms("2026-12-31"), Some(DAY - DAY_MS));
    assert_eq!(day_ms("steps"), None);
}

#[test]
fn each_row_kind_is_read_as_what_it_says() {
    let d = dir("kinds");
    let s = DAY + 1_000;
    let mut text = String::from(
        "grid\tcoin\tside\tkind\tms\tprice\tcoins\tattempt\tsend_ms\tstep\tlot\tusd\tflags\n",
    );
    text += &lot("AAAUSDT", s);
    // unfilled, refused and held entries; a mark of the dry run
    for (coin, kind, flags) in [
        ("BUSDT", "unfilled", ""),
        ("CUSDT", "refused", "-5022"),
        ("DUSDT", "held", "clock"),
    ] {
        text += &row(
            coin,
            -1,
            "send",
            s + 100,
            "1.00000000",
            "10.00000000",
            s + 100,
        );
        text += &tagged(
            coin,
            -1,
            kind,
            s + 200,
            "1.00000000",
            "10.00000000",
            s + 100,
            "0.00000000",
            flags,
        );
    }
    text += &row(
        "EUSDT",
        1,
        "send",
        s + 300,
        "1.00000000",
        "10.00000000",
        s + 300,
    );
    text += &row(
        "EUSDT",
        1,
        "would",
        s + 301,
        "1.00000000",
        "10.00000000",
        s + 300,
    );
    text += &row(
        "EUSDT",
        1,
        "fill",
        s + 302,
        "1.00000000",
        "10.00000000",
        s + 300,
    );
    // a take that did not fill closes nothing and misses nothing
    text += &tagged(
        "EUSDT",
        1,
        "unfilled",
        s + 400,
        "1.10000000",
        "3.00000000",
        s + 300,
        "0.00000000",
        "take",
    );
    // sold by the resting stop: a short of 10 at 1, out at 1.2
    text += &row(
        "FUSDT",
        -1,
        "send",
        s + 500,
        "1.00000000",
        "10.00000000",
        s + 500,
    );
    text += &row(
        "FUSDT",
        -1,
        "fill",
        s + 501,
        "1.00000000",
        "10.00000000",
        s + 500,
    );
    text += &tagged(
        "FUSDT",
        -1,
        "sold",
        s + 600,
        "1.20000000",
        "10.00000000",
        s + 500,
        "-2.00100000",
        "stop",
    );
    add(&d, "rows-2027-01-01.tsv", &text);
    let j = read(&d, false, s + 1_000);

    assert_eq!(j["orders"]["sent"], 6);
    assert_eq!(j["orders"]["filled"], 3);
    assert_eq!(j["orders"]["missed"], 3);
    assert_eq!(j["n"], 2);
    assert_eq!(j["wins"], 0);
    assert_eq!(j["total"], -4.2); // 3.90 - 6.10 - 2.001
    assert_eq!(j["open"].as_array().unwrap().len(), 1);
    assert_eq!(j["open"][0]["coin"], "EUSDT");
    let stop = &j["trades"][0];
    assert_eq!(stop["how"], "стоп на бирже");
    let first = &j["trades"][1];
    assert_eq!(first["how"], "тейк + стоп");
    assert_eq!(first["usd"], 200.0);
    assert_eq!(first["in_px"], 2.0);
    assert_eq!(first["out_px"], 1.98);
    // by prices -2.00, the rows say -2.20
    assert_eq!(first["fee"], 0.2);
    assert_eq!(first["net"], -2.2);
}

#[test]
fn a_half_written_line_waits_for_its_end() {
    let d = dir("torn");
    let all = lot("AAAUSDT", DAY + 1_000);
    let cut = all.len() - 30;
    add(&d, "rows-2027-01-01.tsv", &all[..cut]);
    let mut folder = Folder::new(&d);
    folder.refresh().unwrap();
    let now = DAY + 5_000;
    let half = report(&folder.run, None, false, 500.0, now, &Days::default());
    assert_eq!(half["n"], 0);
    assert_eq!(half["open"][0]["taken"], 3.9);
    add(&d, "rows-2027-01-01.tsv", &all[cut..]);
    folder.refresh().unwrap();
    folder.refresh().unwrap();
    let whole = report(&folder.run, None, false, 500.0, now, &Days::default());
    assert_eq!(whole["n"], 1);
    assert_eq!(whole["total"], -2.2, "every piece once");

    // written anew and shorter: read again from its start
    std::fs::write(
        d.join("rows-2027-01-01.tsv"),
        lot("BUSDT", DAY + 9_000)
            .lines()
            .next()
            .unwrap()
            .to_string()
            + "\n",
    )
    .unwrap();
    folder.refresh().unwrap();
    let anew = report(&folder.run, None, false, 500.0, now, &Days::default());
    assert_eq!(anew["n"], 0);
    assert_eq!(anew["orders"]["sent"], 1);
}

#[test]
fn the_day_turns_at_gmt4_and_a_lot_lives_over_utc_midnight() {
    let d = dir("midnight");
    let send = DAY - 2_000;
    add(
        &d,
        "rows-2026-12-31.tsv",
        &lot("AAAUSDT", send)
            .lines()
            .take(2)
            .collect::<Vec<_>>()
            .join("\n"),
    );
    add(&d, "rows-2026-12-31.tsv", "\n");
    add(
        &d,
        "minutes-2026-12-31.tsv",
        "minute_utc\tprints\n23:59\t1\n",
    );
    let mut folder = Folder::new(&d);
    folder.refresh().unwrap();
    assert_eq!(folder.run.last_minute_ms, DAY);
    // its exits are written into the file of the send's day
    for line in lot("AAAUSDT", send).lines().skip(2) {
        add(&d, "rows-2026-12-31.tsv", &format!("{line}\n"));
    }
    add(
        &d,
        "minutes-2027-01-01.tsv",
        "minute_utc\tprints\n00:00\t1\n",
    );
    folder.refresh().unwrap();
    let j = report(
        &folder.run,
        None,
        false,
        500.0,
        DAY + 61_000,
        &Days::default(),
    );
    assert_eq!(j["alive"], true);
    // 31.12 23:59 UTC is 1.01 in GMT+4
    assert_eq!(j["today"], -2.2);
    assert_eq!(j["orders"]["sent"], 1);
    assert_eq!(j["fall"], 2.2);
    assert_eq!(j["fall_pct"], 0.44);
    assert_eq!(j["account"], 497.8);
    let later = report(
        &folder.run,
        None,
        false,
        500.0,
        DAY + 30 * 3_600_000,
        &Days::default(),
    );
    assert_eq!(later["today"], 0.0);
    assert_eq!(later["total"], -2.2);
    assert_eq!(later["alive"], false);
}

#[test]
fn a_restart_in_the_middle_of_a_trade() {
    let d = dir("restart");
    let s = DAY + 1_000;
    let open = lot("AAAUSDT", s)
        .lines()
        .take(2)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    add(&d, "rows-2027-01-01.tsv", &open);
    let start = (s + 60_000) * 1_000_000;
    add(
        &d,
        "events-2027-01-01.log",
        &format!("{start}\tstart\tpid 2\n"),
    );

    // without money the lot is gone with the program
    let dry = read(&d, false, s + 120_000);
    assert_eq!(dry["open"].as_array().unwrap().len(), 0);
    assert_eq!(dry["trades"][0]["how"], "оборвана перезапуском");
    assert!(dry["trades"][0]["net"].is_null());
    assert_eq!(dry["n"], 0);

    // with money the state holds it, and the new program closes it with no send of its own
    add(&d, "state.txt", "alpha-bot state 2\nrun 2 1798761700000 0\nheld AAAUSDT long 10000000000 20000000000\nend 0\n");
    let held = read(&d, true, s + 120_000);
    assert_eq!(held["open"][0]["usd"], 200.0);
    assert_eq!(held["open"][0]["since_ms"], s + 5);
    add(
        &d,
        "rows-2027-01-01.tsv",
        &tagged(
            "AAAUSDT",
            1,
            "exit",
            s + 61_000,
            "2.20000000",
            "100.00000000",
            0,
            "19.80000000",
            "market restart",
        ),
    );
    std::fs::write(
        d.join("state.txt"),
        "alpha-bot state 2\nrun 2 1798761800000 0\nend 0\n",
    )
    .unwrap();
    let closed = read(&d, true, s + 120_000);
    assert_eq!(closed["open"].as_array().unwrap().len(), 0);
    assert_eq!(closed["n"], 1);
    assert_eq!(closed["total"], 19.8);
    assert_eq!(closed["trades"][0]["how"], "после перезапуска");
}

#[test]
fn a_torn_state_file_is_not_taken() {
    assert!(State::parse("alpha-bot state 2\nheld A long 1 1\n").is_none());
    assert!(State::parse("alpha-bot state 2\nend 0").is_none());
    assert_eq!(State::parse("run 1 2 3\nend 0\n").unwrap().written_ms, 2);
}

#[test]
fn the_stop_is_the_bots_own_rule_and_alarms_are_words() {
    let d = dir("stop");
    let s = DAY + 1_000;
    add(
        &d,
        "rows-2027-01-01.tsv",
        &(lot("AAAUSDT", s)
            .lines()
            .take(2)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"),
    );
    // a blow of 8 % down: the stop is a quarter of it, 2 %
    let ns = s * 1_000_000;
    add(&d, "events-2027-01-01.log", &format!("{ns}\tnote\tBounce {{ coin: Coin(1), side: Long, sig_ms: {s}, reference: 216000000, extreme: 198720000, sent: Ok(OrderId(7)) }}\n{ns}\talarm\tNotOurs\n{ns}\talarm\tNotOurs\n"));
    add(&d, "ticks-2027-01-01.tsv", "AAAUSDT\t100000\n");
    let j = read(&d, false, s + 1_000);
    assert_eq!(j["open"][0]["stop"], 1.96);
    assert_eq!(j["alarms"][0]["n"], 2);
    assert!(j["alarms"][0]["text"]
        .as_str()
        .unwrap()
        .starts_with("на счету сделки"));
}

#[test]
fn a_compared_day_marks_the_trades_the_backtest_has() {
    let d = dir("days");
    let s = DAY + 1_000;
    let rows = lot("AAAUSDT", s) + &lot("BUSDT", s + 500);
    add(&d, "rows-2027-01-01.tsv", &rows);
    let cmp = dir("days-cmp");
    let day = cmp.join("2027-01-01");
    std::fs::create_dir_all(&day).unwrap();
    add(&day, "live.txt", "record of 2027-01-01: the program ran 280 of 1440 minutes, 3 starts\n== live vs engine\nbacktest sends 5, live sends 2, equal 2, refused alike 0\nunexplained: 9\n== live vs replay\nbacktest sends 3, live sends 2, equal 1, refused alike 0\nnamed: 1\nunexplained: 0\n");
    assert!(Days::read(&cmp).0.is_empty(), "not finished");
    add(&day, "live.txt", "STEP (a) STOPS: none\n");
    add(&day, "bot.tsv", &lot("AAAUSDT", s));
    // the backtest's own rows close the same lot at other prices: its $ are these
    add(
        &day,
        "engine.tsv",
        &lot("AAAUSDT", s).replace("2.10000000", "2.20000000"),
    );
    let mut folder = Folder::new(&d);
    folder.refresh().unwrap();
    let j = report(
        &folder.run,
        None,
        false,
        500.0,
        s + 1_000,
        &Days::read(&cmp),
    );
    let c = &j["days"][0];
    assert_eq!(
        (c["bot_sends"].as_i64(), c["bt_sends"].as_i64()),
        (Some(2), Some(3))
    );
    assert_eq!(
        (
            c["equal"].as_i64(),
            c["named"].as_i64(),
            c["unexplained"].as_i64()
        ),
        (Some(1), Some(1), Some(0))
    );
    assert_eq!(c["ran_minutes"], 280);
    assert_eq!(
        (c["bot_usd"].as_f64(), c["bt_usd"].as_f64()),
        (Some(-4.0), Some(2.0))
    );
    assert_eq!(c["both"], 1);
    assert_eq!(
        (c["both_bot_usd"].as_f64(), c["both_bt_usd"].as_f64()),
        (Some(-2.0), Some(2.0))
    );
    assert_eq!(c["preliminary"], true);
    let bt: Vec<_> = j["trades"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["coin"].clone(), t["bt"].clone()))
        .collect();
    assert!(bt.contains(&("AAAUSDT".into(), true.into())));
    assert!(bt.contains(&("BUSDT".into(), false.into())));
}

/// Prints every 100 ms from before the warm-up to after the window, ids in a row.
fn prints(send: i64) -> Vec<(u64, crate::tape::Print)> {
    let from = send - BEFORE_MS - WARM_MS;
    (0..(BEFORE_MS + WARM_MS + AFTER_MS) / 100 + 10)
        .map(|i| {
            let print = crate::tape::Print {
                ms: from + i * 100,
                px: 200_000_000 + (i % 40) * 10_000,
                qty: 500_000_000,
                sell: i % 2 == 0,
            };
            (u64::try_from(i).unwrap(), print)
        })
        .collect()
}

/// A compared day whose backtest has `engine` and whose comparison gives `down` as the reason of `COINUSDT`'s send.
fn compared_day(name: &str, engine: &str, send: i64) -> Days {
    let d = dir(name);
    let day = d.join("2027-01-01");
    std::fs::create_dir_all(&day).unwrap();
    let live = format!(
        "== live vs engine\nnot listening: 1\n  down: 1\n    COINUSDT long ms {send} price 2.0\n\nSTEP (a) HOLDS\n"
    );
    add(&day, "live.txt", &live);
    add(&day, "bot.tsv", "");
    add(&day, "engine.tsv", engine);
    Days::read(&d)
}

#[test]
fn a_chart_with_both_trades_says_their_differences_in_each_order() {
    let send = DAY + 3_600_000;
    let mut run = crate::Run::default();
    lot("COINUSDT", send).lines().for_each(|l| run.row(l));
    // the backtest: 250 coins at 2, filled 3 ms sooner, all sold at 2.04
    let engine = [
        row(
            "COINUSDT",
            1,
            "send",
            send,
            "2.00000000",
            "250.00000000",
            send,
        ),
        row(
            "COINUSDT",
            1,
            "fill",
            send + 2,
            "2.00000000",
            "250.00000000",
            send,
        ),
        row(
            "COINUSDT",
            1,
            "exit",
            send + 30,
            "2.04000000",
            "250.00000000",
            send,
        ),
    ]
    .concat();
    let days = compared_day("both", &engine, send);
    let jobs = jobs("live", &run, &days);
    assert_eq!(jobs.len(), 1);
    let (p, gaps) = joined(&prints(send));
    let j = chart::file(&jobs[0], &p, &gaps, send + 600_000);
    assert_eq!(j["bot"]["buys"][0][0], send + 5);
    assert_eq!(j["bot"]["sales"][0][2], "тейк");
    assert_eq!(j["bt"]["sales"][0][1], 2.04);
    assert_eq!(j["diff"]["in_ms"], 3);
    assert_eq!(j["diff"]["out_ms"], -10);
    // -2 $ of the bot's 200 $ order, +10 $ of the backtest's 500 $
    assert_eq!(j["diff"]["bot"], -1.0);
    assert_eq!(j["diff"]["bt"], 2.0);
    assert!(j["h"]["v"].as_array().unwrap().len() > 400);
    assert!(j["gaps"].as_array().unwrap().is_empty());
}

#[test]
fn a_chart_of_one_side_carries_its_reason() {
    let send = DAY + 3_600_000;
    let mut run = crate::Run::default();
    lot("COINUSDT", send).lines().for_each(|l| run.row(l));
    // the day is not compared: the bot's trade alone, no word of a backtest
    let alone = jobs("live", &run, &Days::default());
    let (p, gaps) = joined(&prints(send));
    let j = chart::file(&alone[0], &p, &gaps, send + 600_000);
    assert_eq!(j["compared"], false);
    assert!(j["bt"].is_null() && j["why"].is_null() && j["diff"].is_null());
    // the backtest's trade while the bot was down
    let engine = lot("COINUSDT", send);
    let days = compared_day("one", &engine, send);
    let only = jobs("live", &crate::Run::default(), &days);
    assert_eq!(only.len(), 1);
    let j = chart::file(&only[0], &p, &gaps, send + 600_000);
    assert!(j["bot"].is_null());
    assert_eq!(j["why"], "бот в это время был выключен");
    // and the day's row names it, to be opened
    let page = report(&crate::Run::default(), None, true, 100.0, send, &days);
    assert_eq!(page["days"][0]["bt_only"][0]["c"], only[0].name());
    // the bot's trade the backtest does not have
    let days = compared_day("theirs", "", send);
    let mine = jobs("live", &run, &days);
    assert_eq!(mine[0].why.as_deref(), Some("бот в это время был выключен"));
}

#[test]
fn a_window_with_a_hole_says_where() {
    let send = DAY + 3_600_000;
    let mut run = crate::Run::default();
    lot("COINUSDT", send).lines().for_each(|l| run.row(l));
    let mut rows = prints(send);
    let (a, b) = (send + 1_000, send + 9_000);
    rows.retain(|r| r.1.ms <= a || r.1.ms >= b);
    let (p, gaps) = joined(&rows);
    assert_eq!(gaps, vec![(a, b)]);
    let jobs = jobs("live", &run, &Days::default());
    let j = chart::file(&jobs[0], &p, &gaps, send + 600_000);
    assert_eq!(j["gaps"][0][1], b);
    let ms: i64 = j["t"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .sum();
    // the deltas add up to the last print inside the window
    assert_eq!(ms + j["from"].as_i64().unwrap(), send + AFTER_MS);
}

#[test]
fn a_lot_no_row_closes_has_an_end_on_its_chart() {
    let send = DAY + 3_600_000;
    let mut run = crate::Run::default();
    let text = lot("COINUSDT", send);
    text.lines()
        .filter(|l| !l.contains("\texit\t"))
        .for_each(|l| run.row(l));
    let jobs = jobs("dry", &run, &Days::default());
    let (one, two) = (send + 86_400_000, send + 2 * 86_400_000);
    assert_eq!(jobs[0].window(one), jobs[0].window(two));
}

#[test]
fn the_backtests_exits_are_named_though_its_rows_name_none() {
    let send = DAY + 3_600_000;
    let exit = |ms: i64, flags: &str| {
        tagged(
            "COINUSDT",
            1,
            "exit",
            ms,
            "2.04000000",
            "100.00000000",
            send,
            "0.00000000",
            flags,
        )
    };
    let engine = [
        row(
            "COINUSDT",
            1,
            "send",
            send,
            "2.00000000",
            "200.00000000",
            send,
        ),
        row(
            "COINUSDT",
            1,
            "fill",
            send + 2,
            "2.00000000",
            "200.00000000",
            send,
        ),
        exit(send + 100, ""),
        exit(send + 900, "blend"),
    ]
    .join("\n");
    let days = compared_day("exits", &engine, send);
    let only = jobs("live", &crate::Run::default(), &days);
    let (p, gaps) = joined(&prints(send));
    let j = chart::file(&only[0], &p, &gaps, send + 600_000);
    assert_eq!(j["bt"]["sales"][0][2], "тейк");
    assert_eq!(j["bt"]["sales"][1][2], "стоп");
}

#[test]
fn the_days_dollars_of_the_backtest_stand_on_the_bots_order() {
    let d = dir("orders");
    let s = DAY + 1_000;
    add(&d, "rows-2027-01-01.tsv", &lot("AAAUSDT", s));
    let cmp = dir("orders-cmp");
    let day = cmp.join("2027-01-01");
    std::fs::create_dir_all(&day).unwrap();
    add(&day, "live.txt", "STEP (a) HOLDS\n");
    add(&day, "bot.tsv", "");
    // the backtest: the same trade ten times the size
    let ten = lot("AAAUSDT", s)
        .replace("\t100.00000000\t", "\t1000.00000000\t")
        .replace("\t40.00000000\t", "\t400.00000000\t")
        .replace("\t60.00000000\t", "\t600.00000000\t");
    add(&day, "engine.tsv", &ten);
    let mut folder = Folder::new(&d);
    folder.refresh().unwrap();
    let j = report(
        &folder.run,
        None,
        false,
        500.0,
        s + 1_000,
        &Days::read(&cmp),
    );
    let c = &j["days"][0];
    assert_eq!(c["both_bt_usd"].as_f64(), c["both_bot_usd"].as_f64());
    assert_eq!(c["bt_usd"].as_f64(), c["bot_usd"].as_f64());
}

/// The bot's count of its coins: a line `(seconds after midnight, open, warm-up left, hole left)` of 486.
fn census(d: &Path, sec: i64, open: i64, warm: i64, hole: i64) {
    let line = format!(
        "{}000000\tcoins\tCensus {{ coins: 486, not_traded: 5, no_print: 0, hole: 0, hole_left_s: {hole}, warm_up: {}, warm_up_left_s: {warm}, minutes: 0, minutes_left: 0, open: {open}, silences: 0 }}\n",
        DAY + sec * 1000,
        486 - open,
    );
    add(d, "events-2027-01-01.log", &line);
}

#[test]
fn the_page_is_told_how_many_coins_can_trade() {
    let d = dir("census");
    add(
        &d,
        "minutes-2027-01-01.tsv",
        "minute_utc\tprints\n00:10\t1\n",
    );
    let at = |sec: i64| read(&d, true, DAY + sec * 1000);
    // no line: not known, never open
    assert_eq!(at(600)["coins"], Value::Null);
    // warm-up: the seconds left run down with the reader's clock
    census(&d, 600, 0, 276, 0);
    assert_eq!(
        at(610)["coins"],
        serde_json::json!({"open": 0, "of": 486, "left_s": 266})
    );
    // part open, the longest wait is a hole's
    census(&d, 660, 428, 36, 90);
    assert_eq!(
        at(660)["coins"],
        serde_json::json!({"open": 428, "of": 486, "left_s": 90})
    );
    census(&d, 720, 486, 0, 0);
    assert_eq!(at(725)["coins"]["open"], 486);
    // an old count says nothing of now; a dead program stays dead whatever it counted
    assert_eq!(at(900)["coins"], Value::Null);
    assert_eq!(at(900)["alive"], false);
    // a count from before the last start is the run before's
    add(
        &d,
        "events-2027-01-01.log",
        &format!("{}000000\tstart\tpid 1\n", DAY + 730_000),
    );
    assert_eq!(at(735)["coins"], Value::Null);
    let _ = std::fs::remove_dir_all(&d);
}
