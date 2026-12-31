//! `book walk` on the exits tied to the risk (TK-1125), by hand: every lot is long from 100, the maker fee 1.4 bps, the taker fee 3.5.

use std::collections::HashMap;

use super::moments;
use super::taker::Entry;
use super::walk::{
    mixed_line, read_fills, sums, tape_at, targets, walk, Books, Status, Sum, MAX_AGE_MS,
    PARTS_FILE,
};
use super::Book;
use crate::wickentry::tape::yesterday;

const HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd";

fn row(lot: &str, t_out: i64, p_out: f64, how: u8, net_bps: f64, usd: f64) -> String {
    format!("1\t0\tj\tX\t1\t{lot}\t1\t0\t0\t100\t{t_out}\t{p_out}\t{how}\t{net_bps}\t{usd}")
}

/// 100 $ within 0.05 % of each side.
fn book(bid: f64, ask: f64) -> Book {
    Book {
        bid,
        ask,
        age: 0,
        sgap: -1,
        b: [100.0; 14],
        a: [100.0; 14],
    }
}

fn books(at: &[(i64, f64, f64)]) -> Books {
    let x = at.iter().map(|&(t, b, a)| (t, Some(book(b, a)))).collect();
    HashMap::from([("X".to_string(), x)])
}

fn file(dir: &std::path::Path, name: &str, head: &str, rows: &[String]) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("{head}\n{}\n", rows.join("\n"))).unwrap();
    path
}

#[test]
fn a_target_reached_is_a_maker_exit_at_its_price() {
    let dir = tempfile::tempdir().unwrap();
    // 100 $: 200 bps - 2 x 1.4 = 197.2 bps
    let fills = file(
        dir.path(),
        "fills.tsv",
        HEAD,
        &[
            row("1", 10, 102.0, 34, 197.2, 1.972),
            row("2", 20, 102.0, 34, 197.2, 1.972),
        ],
    );
    let lots = read_fills(&[fills], &[]).unwrap();
    // the first book reaches 102, the second does not
    let books = books(&[(10, 101.9, 102.5), (20, 101.5, 101.6)]);
    let w = walk(&lots, &books, 0, MAX_AGE_MS);
    assert!(w
        .iter()
        .all(|w| w.status == Status::Maker && w.real.is_none()));
    let s = &sums(&lots, &w)[&1];
    assert!((s.maker_model - 3.944).abs() < 1e-12);
    let t = targets(&lots, &books, MAX_AGE_MS);
    let first = t[0].unwrap();
    assert!((first.rest_bps - 0.5 / 102.0 * 1e4).abs() < 1e-9);
    assert!(first.take_bps < 0.0);
    assert!(t[1].unwrap().rest_bps < 0.0);
    let need = moments::need(&lots, 100, Entry::Maker);
    // the fill's moment for the position, the targets' own moments without the exit delay
    let got: Vec<i64> = need.iter().map(|m| m.1).collect();
    assert_eq!(got, [0, 10, 20]);
}

#[test]
fn half_at_the_target_and_the_rest_at_the_stop_are_two_exits() {
    let dir = tempfile::tempdir().unwrap();
    // the engine's one row: (102 + 99) / 2, 0.5 x 197.2 + 0.5 x (-104.9) = 46.15 bps; lot 2 is a target of the same cell
    let blended = [
        row("1", 30, 100.5, 4, 46.15, 0.4615),
        row("2", 10, 102.0, 34, 197.2, 1.972),
    ];
    let fills = file(dir.path(), "fills.tsv", HEAD, &blended);
    let books = books(&[(30, 99.0, 99.0), (10, 102.0, 102.1)]);

    // without the parts the lot has no real price, and the cell says so
    let lots = read_fills(std::slice::from_ref(&fills), &[]).unwrap();
    let w = walk(&lots, &books, 0, MAX_AGE_MS);
    assert_eq!((w[0].status, w[1].status), (Status::Mixed, Status::Maker));
    let s = &sums(&lots, &w)[&1];
    assert_eq!(s.mixed, 1);
    assert!((s.unknown_model - 0.4615).abs() < 1e-12);

    let head = format!("{HEAD}\tsize_usd");
    let parts = [
        format!("{}\t50", row("1", 10, 102.0, 34, 197.2, 0.986)),
        format!("{}\t50", row("1", 30, 99.0, 4, -104.9, -0.5245)),
    ];
    file(dir.path(), PARTS_FILE, &head, &parts);
    let lots = read_fills(&[fills], &[]).unwrap();
    assert_eq!(lots.len(), 3);
    assert!(lots.iter().take(2).all(|l| l.lot == "1"));
    let w = walk(&lots, &books, 0, MAX_AGE_MS);
    assert_eq!((w[0].status, w[1].status), (Status::Maker, Status::Walked));
    // the stop's half: 0.5 coins sell 49.5 $ into the 100 $ over 0 .. 0.05 %: mean 0.012375 % under 99
    let (px, bps, usd) = w[1].real.unwrap();
    assert!((px - 99.0 * (1.0 - 0.000_123_75)).abs() < 1e-9);
    assert!((bps + 106.125_125).abs() < 1e-6);
    assert!((usd + 0.530_625_625).abs() < 1e-8);
    // the lot: the target's half as it is, the stop's half through the book
    assert!((lots[0].net_usd + usd - 0.455_374_375).abs() < 1e-8);
}

#[test]
fn a_target_split_by_the_cap_is_two_maker_exits() {
    let dir = tempfile::tempdir().unwrap();
    let fills = file(
        dir.path(),
        "fills.tsv",
        HEAD,
        &[row("1", 20, 102.0, 34, 197.2, 1.972)],
    );
    let head = format!("{HEAD}\tsize_usd");
    let parts = |second: f64| {
        [
            format!("{}\t30", row("1", 10, 102.0, 34, 197.2, 0.5916)),
            format!(
                "{}\t{second}",
                row("1", 20, 102.0, 34, 197.2, second * 197.2e-4)
            ),
        ]
    };
    file(dir.path(), PARTS_FILE, &head, &parts(70.0));
    let lots = read_fills(std::slice::from_ref(&fills), &[]).unwrap();
    let sizes: Vec<(i64, f64)> = lots.iter().map(|l| (l.t_out, l.notional())).collect();
    assert_eq!(sizes, [(10, 30.0), (20, 70.0)]);
    let w = walk(&lots, &Books::new(), 0, MAX_AGE_MS);
    assert!(w.iter().all(|w| w.status == Status::Maker));
    assert!((sums(&lots, &w)[&1].maker_model - 1.972).abs() < 1e-12);
    // parts that do not make up the lot stop the run
    file(dir.path(), PARTS_FILE, &head, &parts(60.0));
    assert!(read_fills(&[fills], &[]).is_err());
}

#[test]
fn a_moved_stop_walks_the_book() {
    let dir = tempfile::tempdir().unwrap();
    // left at 100.0 by the moved stop: -4.9 bps in the model
    let fills = file(
        dir.path(),
        "fills.tsv",
        HEAD,
        &[row("1", 10, 100.0, 39, -4.9, -0.049)],
    );
    let lots = read_fills(&[fills], &[]).unwrap();
    let w = walk(&lots, &books(&[(10, 100.0, 100.0)]), 0, MAX_AGE_MS);
    assert_eq!(w[0].status, Status::Walked);
    // 1 coin = 100 $ takes the whole band: mean 0.025 % under 100 = 2.5 bps more
    let (px, bps, _) = w[0].real.unwrap();
    assert!((px - 99.975).abs() < 1e-9);
    assert!((bps + 7.4).abs() < 1e-9);
    assert_eq!(targets(&lots, &Books::new(), MAX_AGE_MS), [None]);
}

#[test]
fn parts_without_a_size_or_off_the_blended_price_stop_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let fills = file(
        dir.path(),
        "fills.tsv",
        HEAD,
        &[row("1", 30, 100.5, 4, 46.15, 0.4615)],
    );
    let parts = |stop: f64| {
        [
            row("1", 10, 102.0, 34, 197.2, 0.986),
            row("1", 30, stop, 4, -104.9, -0.5245),
        ]
    };
    file(dir.path(), PARTS_FILE, HEAD, &parts(99.0));
    let err = read_fills(std::slice::from_ref(&fills), &[]).unwrap_err();
    assert!(format!("{err:#}").contains("no column size_usd"), "{err:#}");
    let head = format!("{HEAD}\tsize_usd");
    let sized = |stop: f64| parts(stop).map(|r| format!("{r}\t50"));
    file(dir.path(), PARTS_FILE, &head, &sized(99.001));
    let err = read_fills(std::slice::from_ref(&fills), &[]).unwrap_err();
    assert!(format!("{err:#}").contains("blend to the price"), "{err:#}");
    file(dir.path(), PARTS_FILE, &head, &sized(99.0));
    assert_eq!(read_fills(&[fills], &[]).unwrap().len(), 2);
}

#[test]
fn a_cell_has_no_result_only_above_the_limit_of_unknown_exits() {
    let sum = |walked, frozen, mixed| Sum {
        walked,
        frozen,
        mixed,
        ..Sum::default()
    };
    // 11 of 211 = 5.21 %; 3 of 250 = 1.2 %
    let over = mixed_line(7, &sum(200, 7, 4));
    assert!(over.contains("unknown exits 11 of 211 (5.21 %): NO real-book result"));
    let under = mixed_line(7, &sum(247, 0, 3));
    assert!(
        under.ends_with("unknown exits 3 of 250 (1.20 %)"),
        "{under}"
    );
}

#[test]
fn a_book_at_the_level_is_not_short_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let fills = file(
        dir.path(),
        "fills.tsv",
        HEAD,
        &[row("1", 10, 102.0, 34, 197.2, 1.972)],
    );
    let lots = read_fills(&[fills], &[]).unwrap();
    // the ask one float step under the level
    let books = books(&[(10, 101.9, 102.0 - 1.5e-14)]);
    let t = targets(&lots, &books, MAX_AGE_MS)[0].unwrap();
    assert!(t.rest_bps < 0.0 && t.rest_bps > -1e-6);
}

/// The error of `tape_at` on a taker exit of coin X at `t_out`, over an empty tick store.
fn no_print(t_out: i64) -> String {
    let dir = tempfile::tempdir().unwrap();
    let fills = file(
        dir.path(),
        "fills.tsv",
        HEAD,
        &[row("1", t_out, 99.0, 4, -100.0, -5.0)],
    );
    let lots = read_fills(&[fills], &[]).unwrap();
    match tape_at(&lots, 0, dir.path()) {
        Ok(_) => String::new(),
        Err(e) => e.to_string(),
    }
}

fn date(day: i64) -> String {
    let from = chrono::NaiveDate::default();
    (from + chrono::Duration::days(day)).to_string()
}

#[test]
fn an_exit_after_the_last_tape_day_stops_the_walk_with_its_coin_and_day() {
    let last = yesterday();
    let e = no_print((last + 1) * 86_400_000 + 1);
    let want = format!("X: an exit on {}, after {}", date(last + 1), date(last));
    assert!(e.contains(&want), "{e}");
}

#[test]
fn an_exit_without_its_days_tape_file_stops_the_walk_with_its_coin_and_day() {
    let last = yesterday();
    let e = no_print(last * 86_400_000 + 1);
    let want = format!("X: no tape of {}", date(last));
    assert!(e.contains(&want), "{e}");
}
