use std::collections::HashMap;
use std::time::Duration;

use super::fetch::{url, Fetched};
use super::quotes::{head, line, one_hour};
use super::replay::{Replay, Row};
use super::walk::{price, sums, walk, Books, Lot, Status, MAX_AGE_MS};
use super::{Answer, Book};

fn row(tx: i64, u: i64, pu: i64, snap: bool, bid: bool, price: f64, qty: f64) -> Row {
    Row {
        tx,
        u,
        pu,
        snap,
        bid,
        price,
        qty,
    }
}

/// update before the snapshot, snapshot, an update, a removed level, a tie of times and a break.
fn synthetic() -> Vec<Row> {
    vec![
        row(900, 5, 4, false, true, 99.9, 7.0),
        row(1000, 10, -1, true, true, 100.0, 2.0),
        row(1000, 10, -1, true, true, 99.0, 1.0),
        row(1000, 10, -1, true, false, 101.0, 3.0),
        row(1000, 10, -1, true, false, 103.0, 1.0),
        row(2000, 11, 10, false, true, 100.0, 0.0),
        row(2000, 11, 10, false, true, 99.5, 4.0),
        row(2000, 12, 11, false, false, 101.0, 1.0),
        row(3000, 20, 15, false, false, 102.0, 5.0),
    ]
}

fn replay(queries: &[i64]) -> (Vec<Answer>, u32) {
    let mut r = Replay::new(queries);
    for x in synthetic() {
        r.push(&x);
    }
    let out = r.finish();
    assert!(out.snapshot);
    (out.answers, out.breaks)
}

#[test]
fn replay_snapshot_update_removal_tie_and_break() {
    let (a, breaks) = replay(&[899, 999, 1000, 1999, 2000, 2500, 3000, 4000]);
    assert_eq!(breaks, 1);
    // before any message, and after the first update but before the snapshot
    assert!(a[0].book.is_none() && a[1].book.is_none());
    let snap = a[2].book.unwrap();
    assert_eq!(
        (snap.bid, snap.ask, snap.age, snap.sgap),
        (100.0, 101.0, 0, -1)
    );
    // the level from before the snapshot is gone; 99.0 is 1 % below 100
    assert_eq!(snap.b[0], 200.0);
    assert_eq!(snap.b[5], 200.0);
    assert_eq!(snap.b[6], 299.0);
    // 103 is 1.98 % above 101: the 2 % band holds it, the 1.5 % band does not
    assert_eq!(snap.a[7], 303.0);
    assert_eq!(snap.a[8], 406.0);
    assert_eq!(a[3].book.unwrap().age, 999);
    // both messages of the tie at 2000 are in: 100.0 removed, 99.5 added, 101 cut to 1
    let tie = a[4].book.unwrap();
    assert_eq!((tie.bid, tie.ask, tie.age), (99.5, 101.0, 0));
    assert_eq!(tie.b[0], 398.0);
    assert_eq!(tie.a[0], 101.0);
    assert_eq!(a[5].book.unwrap().sgap, -1);
    let brk = a[6].book.unwrap();
    assert_eq!((brk.age, brk.sgap), (0, 0));
    assert_eq!(a[7].book.unwrap().sgap, 1000);
}

#[test]
fn replay_counts_breaks_after_the_last_moment_and_without_one() {
    assert_eq!(replay(&[1500]).1, 1);
    assert_eq!(replay(&[]).1, 1);
}

#[test]
fn answer_lines_keep_the_columns_of_the_reference() {
    let (a, _) = replay(&[999, 1000]);
    let n = head().split('\t').count();
    assert_eq!(n, 5 + 28 + 1);
    assert!(head().starts_with("T\tbid\task\tage\tsgap\tb0.05\tb0.1\t"));
    assert!(head().ends_with("\ta7\ta10\tcoin"));
    for x in &a {
        assert_eq!(line(x, "X").split('\t').count(), n);
    }
}

fn book(age: i64) -> Book {
    // 100 $ within 0.05 %, 300 $ within 0.1 %, nothing more up to 10 %
    let mut depth = [300.0; 14];
    depth[0] = 100.0;
    Book {
        bid: 100.0,
        ask: 100.0,
        age,
        sgap: -1,
        b: depth,
        a: depth,
    }
}

#[test]
fn walk_two_levels() {
    // 2 coins = 200 $: 100 $ spread over 0 .. 0.05 % (mean 0.025 %), 100 $ of the 200 $ standing over 0.05 .. 0.1 % (mean 0.0625 %)
    let cost = 100.0 * 0.00025 + 100.0 * (0.0005 + 0.0005 * 0.5 / 2.0);
    let sell = price(&book(0), 1, 2.0);
    assert!((sell - 100.0 * (1.0 - cost / 200.0)).abs() < 1e-12);
    let buy = price(&book(0), -1, 2.0);
    assert!((buy - 100.0 * (1.0 + cost / 200.0)).abs() < 1e-12);
    // beyond the last band the money is priced 12 % away
    let deep = price(&book(0), 1, 4.0);
    let cost = 100.0 * 0.00025 + 200.0 * 0.00075 + 100.0 * 0.12;
    assert!((deep - 100.0 * (1.0 - cost / 400.0)).abs() < 1e-12);
}

fn lot(lot: &str, t_out: i64, how: u8) -> Lot {
    Lot {
        file: 0,
        cell: 1,
        phase: "0".into(),
        job: "j".into(),
        coin: "X".into(),
        pos: "1".into(),
        lot: lot.into(),
        sd: 1,
        rung: "0".into(),
        t_in: 0,
        p_in: 100.0,
        t_out,
        p_out: 100.0,
        how,
        // 100 $ of notional
        net_bps: -4.9,
        net_usd: -0.049,
    }
}

#[test]
fn walk_joins_the_lots_and_counts_the_unknown_apart() {
    let mut x = HashMap::new();
    x.insert(10, Some(book(MAX_AGE_MS)));
    x.insert(20, Some(book(MAX_AGE_MS + 1)));
    x.insert(30, None);
    let books: Books = HashMap::from([("X".to_string(), x)]);
    let lots = [
        lot("1", 10, 30),
        lot("2", 10, 30),
        lot("3", 20, 30),
        lot("4", 30, 4),
        lot("5", 40, 30),
        lot("6", 10, 0),
    ];
    let w = walk(&lots, &books, 0, MAX_AGE_MS);
    let st: Vec<Status> = w.iter().map(|w| w.status).collect();
    assert_eq!(
        st,
        [
            Status::Walked,
            Status::Walked,
            Status::Frozen,
            Status::NoBook,
            Status::NoAnswer,
            Status::Maker
        ]
    );
    // the two lots of 100 $ walk as one order of 2 coins, the maker lot adds nothing
    let (px, bps, usd) = w[0].real.unwrap();
    assert!((px - price(&book(0), 1, 2.0)).abs() < 1e-9);
    assert!((bps - ((px - 100.0) / 100.0 * 1e4 - 4.9)).abs() < 1e-9);
    assert!((usd - 100.0 * bps * 1e-4).abs() < 1e-12);
    assert!(w[2].real.is_none());
    let s = &sums(&lots, &w)[&1];
    assert_eq!(
        (s.lots, s.walked, s.frozen, s.no_book, s.no_answer, s.maker),
        (6, 2, 1, 1, 1, 1)
    );
    assert!((s.unknown_model + 3.0 * 0.049).abs() < 1e-12);
}

#[test]
fn a_missing_hour_has_no_rows_and_a_failure_is_tried_three_times() {
    let mut tries = 0;
    let r = one_hour(&[1], Duration::ZERO, || {
        tries += 1;
        Ok(Fetched::Missing)
    });
    assert_eq!(
        (r.status.as_str(), r.answers.len(), tries),
        ("missing", 0, 1)
    );
    assert!(!r.failed());
    let mut tries = 0;
    let r = one_hour(&[1], Duration::ZERO, || {
        tries += 1;
        Ok(Fetched::File(b"PAR1 not a file".to_vec()))
    });
    assert!(r.failed() && r.answers.is_empty());
    assert_eq!(tries, 3);
}

#[test]
fn url_of_an_hour() {
    // 2026-10-01 05:00 UTC
    let h = 1_790_830_800_000 / 3_600_000;
    assert_eq!(
        url("A币USDT", h).unwrap(),
        "https://api.cryptohftdata.com/v1/download?file=binance_futures/2026-10-01/05/A%E5%B8%81USDT_orderbook.parquet"
    );
}
