use std::collections::HashMap;

use super::fetch::{self, url};
use super::hour::{decimal, Dec, Raw, Table};
use super::quotes::{head, line};
use super::read;
use super::replay::{Replay, Row};
use super::walk::{
    beyond_after, deeper, price, sums, through_tape, walk, walk_capped, Books, Lot, Status, Walked,
    MAX_AGE_MS,
};
use super::{moments, pipeline, store, taker, Answer, Book};
use crate::wickentry::retune::natr::Rng;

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
        mfe_bps: 10.0,
        mae_bps: -10.0,
        size_usd: None,
        taker_netted: false,
        planned: None,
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

fn dec(v: f64) -> Dec {
    decimal(format!("{v}").as_bytes()).unwrap()
}

fn raw(r: &Row) -> Raw {
    Raw {
        tx: r.tx,
        u: r.u,
        pu: r.pu,
        snap: r.snap,
        bid: r.bid,
        price: dec(r.price),
        qty: dec(r.qty),
    }
}

fn table(rows: &[Row]) -> Table {
    let mut t = Table::default();
    for r in rows {
        t.push(&raw(r));
    }
    t
}

/// The rows through the store file and back.
fn stored(rows: &[Row], queries: &[i64]) -> (Vec<Answer>, u32, bool) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("X").join("h.bk");
    store::write(&path, &store::encode(&table(rows), 7, &store::ALL).unwrap()).unwrap();
    let s = store::Stored::open(&path).unwrap();
    assert_eq!(s.vendor_bytes, 7);
    (s.answer(queries).unwrap(), s.breaks(), s.snapshot)
}

#[test]
fn the_store_tells_what_rests_at_exactly_a_price() {
    let row = |tx, u, snap, bid, price, qty| Row {
        tx,
        u,
        pu: -1,
        snap,
        bid,
        price,
        qty,
    };
    let rows = [
        row(1_000, 1, true, true, 1.0, 5.0),
        row(1_000, 1, true, true, 0.9, 2.0),
        row(1_000, 1, true, false, 1.1, 3.0),
        row(2_000, 2, false, true, 1.0, 0.0),
    ];
    let bytes = store::encode(&table(&rows), 7, &store::ALL).unwrap();
    let s = store::Stored::from_bytes(bytes).unwrap();
    let ask = |t, price, bid| store::LevelAsk { t, price, bid };
    let got = s
        .level_usd(&[
            ask(999, 1.0, true),
            ask(1_500, 1.0, true),
            ask(1_500, 0.9, true),
            ask(1_500, 0.95, true),
            ask(1_500, 1.000_01, true),
            ask(1_500, 1.1, false),
            ask(1_500, 1.1, true),
            ask(2_500, 1.0, true),
        ])
        .unwrap();
    let want = [
        None,
        Some(5.0),
        Some(1.8),
        Some(0.0),
        Some(0.0),
        Some(3.3),
        Some(0.0),
        Some(0.0),
    ];
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert_eq!(g.is_some(), w.is_some(), "{i}");
        assert!(
            (g.unwrap_or(0.0) - w.unwrap_or(0.0)).abs() < 1e-9,
            "{i}: {g:?}"
        );
    }
}

#[test]
fn the_store_answers_as_the_replay_on_the_synthetic_hour() {
    let q = [899, 999, 1000, 1999, 2000, 2500, 3000, 4000];
    let (want, breaks) = replay(&q);
    assert_eq!(stored(&synthetic(), &q), (want, breaks, true));
}

/// Many messages (several segments), ties, removals, snapshots and breaks.
fn random_hour(n: usize) -> Vec<Row> {
    let mut rng = Rng(5);
    let (mut t, mut u, mut rows) = (1_000_i64, 100_i64, Vec::new());
    while rows.len() < n {
        t += i64::try_from(rng.below(3)).unwrap();
        u += 1;
        let snap = rng.below(3000) == 0 || rows.is_empty();
        let pu = if rng.below(500) == 0 { u - 5 } else { u - 1 };
        let size = if snap { 400 } else { 1 + rng.below(40) };
        for k in 0..size {
            let bid = if snap { k % 2 == 0 } else { rng.below(2) == 0 };
            let wide = if rng.below(20) == 0 { 4000 } else { 300 };
            let away = i64::try_from(rng.below(wide)).unwrap();
            let tick = if bid {
                100_000 - 1 - away
            } else {
                100_000 + away
            };
            let lots = if rng.below(4) == 0 && !snap {
                0
            } else {
                1 + rng.below(90_000)
            };
            rows.push(row(
                t,
                u,
                if snap { -1 } else { pu },
                snap,
                bid,
                format!("{}.{:05}", tick / 100_000, tick % 100_000)
                    .parse()
                    .unwrap(),
                format!("{}.{:03}", lots / 1000, lots % 1000)
                    .parse()
                    .unwrap(),
            ));
        }
    }
    rows
}

#[test]
fn the_store_answers_as_the_replay_over_many_segments() {
    let rows = random_hour(120_000);
    let last = rows.last().unwrap().tx;
    let mut rng = Rng(9);
    let mut q: Vec<i64> = (0..400)
        .map(|_| 990 + i64::try_from(rng.below(usize::try_from(last).unwrap())).unwrap())
        .collect();
    q.sort_unstable();
    q.dedup();
    let mut r = Replay::new(&q);
    for x in &rows {
        r.push(x);
    }
    let want = r.finish();
    let (got, breaks, snapshot) = stored(&rows, &q);
    assert!(want.breaks > 0 && snapshot);
    assert_eq!((got, breaks), (want.answers, want.breaks));
}

#[test]
fn a_cut_or_changed_store_file_is_loud() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("h.bk");
    let good = store::encode(&table(&synthetic()), 1, &store::ALL).unwrap();
    store::write(&path, &good[..good.len() - 1]).unwrap();
    assert!(store::Stored::open(&path).is_err());
    let mut bad = good.clone();
    *bad.last_mut().unwrap() ^= 1;
    store::write(&path, &bad).unwrap();
    let s = store::Stored::open(&path).unwrap();
    assert!(s.answer(&[3000]).is_err());
}

#[test]
fn a_missing_hour_has_no_rows_and_is_marked() {
    let dir = tempfile::tempdir().unwrap();
    let opts = pipeline::Opts::new(dir.path().to_path_buf(), 2, 1, 15);
    let jobs = pipeline::jobs([("X".to_string(), 500_000, 1_800_000_000_001)].into_iter());
    let path = store::path(&opts.store, "X", 500_000).unwrap();
    store::write(&store::missing_path(&path), b"").unwrap();
    // nothing is fetched: no key is needed
    let pass = pipeline::pass(&jobs, &opts).unwrap();
    assert_eq!(pass.fetched, 0);
    assert_eq!(pass.hours[0].status, "missing");
    assert!(pass.hours[0].answers.is_empty() && pass.check().is_ok());
}

/// `--stored-only`: a window the file lacks and an hour with no file stay unanswered; nothing is downloaded or written.
#[test]
fn stored_only_never_downloads() {
    let dir = tempfile::tempdir().unwrap();
    let opts = pipeline::Opts {
        stored_only: true,
        ..pipeline::Opts::new(dir.path().to_path_buf(), 2, 1, 15)
    };
    let have = store::path(&opts.store, "X", 500_000).unwrap();
    let bytes = store::encode(&table(&synthetic()), 7, &[(0, 1_200)]).unwrap();
    store::write(&have, &bytes).unwrap();
    let jobs = pipeline::jobs(
        [
            ("X".to_string(), 500_000, 1_000),
            ("X".to_string(), 500_000, 2_000),
            ("Y".to_string(), 500_000, 1_000),
        ]
        .into_iter(),
    );
    let pass = pipeline::pass(&jobs, &opts).unwrap();
    assert_eq!(pass.fetched, 0);
    let answered: Vec<i64> = pass.hours[0].answers.iter().map(|a| a.t).collect();
    assert_eq!(answered, [1_000]);
    assert_eq!(pass.hours[1].status, "missing");
    assert!(pass.check().is_ok());
    let lacking = store::path(&opts.store, "Y", 500_000).unwrap();
    assert!(!lacking.exists() && !store::missing_path(&lacking).exists());
}

#[test]
fn decimals() {
    assert_eq!(decimal(b"0.02581700").unwrap(), Dec { m: 25_817, dp: 6 });
    assert_eq!(decimal(b"1200").unwrap(), Dec { m: 1200, dp: 0 });
    assert_eq!(decimal(b"10.50").unwrap(), Dec { m: 105, dp: 1 });
    assert_eq!(decimal(b"0.000").unwrap(), Dec { m: 0, dp: 0 });
    assert!(decimal(b"1e-5").is_err() && decimal(b"-1").is_err() && decimal(b".").is_err());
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

fn read_row(
    coin: &str,
    pos: &str,
    rung: &str,
    sd: i8,
    t_in: i64,
    p_in: f64,
    t_out: i64,
    usd: f64,
) -> read::Row {
    read::Row {
        file: "0".into(),
        cell: 1,
        phase: "0".into(),
        job: "j".into(),
        coin: coin.into(),
        pos: pos.into(),
        sd,
        rung: rung.into(),
        t_in,
        p_in,
        t_out,
        notional: 500.0,
        known: true,
        maker: false,
        model: usd,
        real: usd,
        solo: usd,
        mfe_bps: 100.0,
        mae_bps: -50.0,
        how: 30,
    }
}

#[test]
fn reading_positions_and_one_order_at_a_time() {
    let rows = [
        read_row("A", "1", "1", 1, 1000, 99.0, 5000, 1.0),
        read_row("A", "1", "0", 1, 1000, 100.0, 4000, 2.0),
        // inside the first trade of the one-order deposit, then after it left but within the 100 ms
        read_row("B", "1", "0", -1, 2000, 10.0, 3000, -4.0),
        read_row("C", "1", "0", 1, 4050, 10.0, 6000, 8.0),
        read_row("D", "1", "0", 1, 4101, 10.0, 6000, 16.0),
    ];
    let (positions, first) = read::trades(&rows);
    assert_eq!(positions.len(), 4);
    let a = &positions[0];
    assert_eq!((a.lots, a.t_out, a.real), (2, 5000, 3.0));
    // the first lot of A is the nearest rung (the higher price of a long)
    assert_eq!((first[0].rung.as_str(), first[0].real), ("0", 2.0));
    let (one, offered) = read::one_order(&first, None);
    let coins: Vec<&str> = one.iter().map(|t| t.coin.as_str()).collect();
    assert_eq!(coins, ["A", "D"]);
    assert_eq!(offered[&1], 4);
    // an order sent before A's fill and never filled holds the deposit
    let order = |coin: &str, sent, gone| read::Order {
        cell: 1,
        phase: "0".into(),
        job: "j".into(),
        coin: coin.into(),
        sd: 1,
        rung: "0".into(),
        sent,
        gone,
    };
    let (one, offered) = read::one_order(
        &first,
        Some(&[order("Z", 500, 4200), order("A", 900, 1000)]),
    );
    assert!(one.is_empty());
    assert_eq!(offered[&1], 2);
}

#[test]
fn reading_quantile_interval_drawdown() {
    assert_eq!(read::quantile(&[0.0, 1.0, 2.0, 3.0], 500), 1.5);
    assert_eq!(read::quantile(&[5.0], 25), 5.0);
    assert_eq!(read::boot(&[2.0; 7], 100, 1), (14.0, 14.0, 0.0));
    let rows = [
        read_row("A", "1", "0", 1, 1, 1.0, 10, 5.0),
        read_row("B", "1", "0", 1, 2, 1.0, 20, -7.0),
        read_row("C", "1", "0", 1, 3, 1.0, 30, 1.0),
    ];
    let (t, _) = read::trades(&rows);
    let refs: Vec<&read::Trade> = t.iter().collect();
    assert_eq!(read::drawdown(&refs), (7.0, 20));
    // +1 %, -1.4 %, +0.2 % of 500 $
    let w = read::wins(&refs);
    assert!((w[0] - 200.0 / 3.0).abs() < 1e-9 && (w[1] - 0.6).abs() < 1e-12);
    assert!((w[2] + 1.4).abs() < 1e-12 && (w[3] - 0.6 / 1.4).abs() < 1e-12);
}

#[test]
fn one_deposit_holds_small_positions_at_once() {
    let mut rows = [
        read_row("A", "1", "0", 1, 1000, 1.0, 9000, 1.0),
        read_row("B", "1", "0", 1, 2000, 1.0, 9000, 1.0),
        read_row("C", "1", "0", 1, 3000, 1.0, 9000, 1.0),
        read_row("D", "1", "0", 1, 9101, 1.0, 9500, 1.0),
    ];
    for r in &mut rows {
        r.notional = 250.0;
    }
    let (_, first) = read::trades(&rows);
    let (one, _) = read::one_order(&first, None);
    let coins: Vec<&str> = one.iter().map(|t| t.coin.as_str()).collect();
    assert_eq!(coins, ["A", "B", "D"]);
}

#[test]
fn the_size_column_of_the_fills_wins() {
    let mut l = lot("1", 10, 30);
    assert!((l.notional() - 100.0).abs() < 1e-9);
    l.size_usd = Some(40.0);
    assert_eq!(l.notional(), 40.0);
}

/// Windows of an hour: the moments inside them are answered as by the whole hour, the others are refused.
#[test]
fn windows_answer_as_the_whole_hour() {
    let mut rows = random_hour(60_000);
    // a quiet stretch without messages, to put a window into
    for r in &mut rows[30_000..] {
        r.tx += 20_000;
    }
    let last = rows.last().unwrap().tx;
    let gap = rows[29_999].tx;
    let cover = store::join(vec![
        (0, 1_200),
        (3_000, 3_500),
        (gap + 5_000, gap + 6_000),
        (last - 300, last + 900),
    ]);
    let q: Vec<i64> = cover
        .iter()
        .flat_map(|&(lo, hi)| (lo.max(900)..=hi).step_by(7).chain([hi]))
        .collect();
    let mut r = Replay::new(&q);
    for x in &rows {
        r.push(x);
    }
    let want = r.finish();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("h.bk");
    store::write(&path, &store::encode(&table(&rows), 7, &cover).unwrap()).unwrap();
    let s = store::Stored::open(&path).unwrap();
    assert_eq!(s.answer(&q).unwrap(), want.answers);
    assert!(s.answer(&[2_000]).is_err());
    assert_eq!(s.cover, cover);
}

#[test]
fn spans_join() {
    assert_eq!(
        store::join(vec![(5, 9), (0, 2), (10, 11), (3, 3)]),
        [(0, 3), (5, 11)]
    );
    assert!(store::covered(&[(0, 3), (5, 11)], 11) && !store::covered(&[(0, 3), (5, 11)], 4));
}

/// A vendor hour of 5 000 rows as parquet: (the file, prices, quantities).
fn vendor_file() -> anyhow::Result<(Vec<u8>, Vec<String>, Vec<String>)> {
    use parquet::data_type::{ByteArray, ByteArrayType, Int64Type};
    use parquet::file::properties::WriterProperties;
    use parquet::file::writer::SerializedFileWriter;
    use parquet::schema::parser::parse_message_type;
    use std::sync::Arc;

    let schema = Arc::new(parse_message_type(
        "message hour {
            optional int64 event_time; optional int64 transaction_time; required binary event_type (UTF8);
            optional int64 final_update_id; optional int64 prev_final_update_id; optional int64 last_update_id;
            required binary side (UTF8); required binary price (UTF8); required binary quantity (UTF8); }",
    )?);
    let n: i64 = 5000;
    let price: Vec<String> = (0..n)
        .map(|i| format!("{}.{:02}", 100 + i % 7, i % 100))
        .collect();
    // every quantity is its own: the dictionary overflows and the column goes on in plain pages
    let qty: Vec<String> = (0..n).map(|i| format!("{i}.5")).collect();
    let props = WriterProperties::builder()
        .set_dictionary_page_size_limit(2048)
        .set_data_page_size_limit(1024)
        .set_write_batch_size(64)
        .build();
    let mut file = Vec::new();
    let mut w = SerializedFileWriter::new(&mut file, schema, Arc::new(props))?;
    let mut rg = w.next_row_group()?;
    let mut col = 0;
    while let Some(mut c) = rg.next_column()? {
        let ints = |f: &dyn Fn(i64) -> Option<i64>| {
            let defs: Vec<i16> = (0..n).map(|i| i16::from(f(i).is_some())).collect();
            ((0..n).filter_map(f).collect::<Vec<i64>>(), defs)
        };
        let words = |f: &dyn Fn(usize) -> ByteArray| (0..qty.len()).map(f).collect::<Vec<_>>();
        let text = |v: Option<&String>| ByteArray::from(v.map_or("", String::as_str));
        let numbers = match col {
            0 => Some(ints(&|i| Some(i + 7))),
            1 => Some(ints(&|i| (i != 0).then_some(i))),
            3 => Some(ints(&|i| Some(i / 10))),
            4 => Some(ints(&|i| Some(i / 10 - 1))),
            5 => Some(ints(&|_| None)),
            _ => None,
        };
        if let Some((values, defs)) = numbers {
            c.typed::<Int64Type>()
                .write_batch(&values, Some(&defs), None)?;
        } else {
            let values = match col {
                2 => words(&|i| ByteArray::from(if i < 100 { "snapshot" } else { "update" })),
                6 => words(&|i| ByteArray::from(if i % 3 == 0 { "bid" } else { "ask" })),
                7 => words(&|i| text(price.get(i))),
                _ => words(&|i| text(qty.get(i))),
            };
            c.typed::<ByteArrayType>()
                .write_batch(&values, None, None)?;
        }
        c.close()?;
        col += 1;
    }
    rg.close()?;
    w.close()?;
    Ok((file, price, qty))
}

/// Rows written as the vendor writes them: strings in dictionary pages that fall back to plain ones, a time column with a hole.
#[test]
fn parquet_hour_dictionary_and_plain_pages() -> anyhow::Result<()> {
    let (file, price, qty) = vendor_file()?;
    let t = super::hour::rows(&file)?;
    assert_eq!(t.levels.len(), 5000);
    let first = t.messages.first().map(|m| (m.tx, m.u, m.pu, m.snap, m.end));
    // the first row has no transaction time: the event time stands in
    assert_eq!(first, Some((7, 0, -1, true, 10)));
    let value =
        |m: u64, dp: u8| f64::from(u32::try_from(m).unwrap_or(0)) / 10f64.powi(i32::from(dp));
    for (i, l) in t.levels.iter().enumerate() {
        assert_eq!(l.bid, i % 3 == 0);
        let want = price.get(i).map_or(Ok(0.0), |s| s.parse::<f64>())?;
        assert!((value(l.price, l.price_dp) - want).abs() < 1e-9);
        let want = qty.get(i).map_or(Ok(0.0), |s| s.parse::<f64>())?;
        assert!((value(l.qty, l.qty_dp) - want).abs() < 1e-9);
    }
    Ok(())
}

/// A book of 100 / 101 with the given $ inside every band of both sides.
fn flat(deep: f64) -> Book {
    Book {
        bid: 100.0,
        ask: 101.0,
        age: 0,
        sgap: -1,
        b: [deep; 14],
        a: [deep; 14],
    }
}

/// One lot of `sd`, filled at 0 and out at 10 (both at 100 by the engine), through the books of the two moments.
fn both_ends(sd: i8, entry: Option<Book>, exit: Book) -> (Vec<Lot>, Vec<Walked>, Vec<taker::Ends>) {
    let mut l = lot("1", 10, 30);
    l.sd = sd;
    let lots = vec![l];
    let books: Books = HashMap::from([(
        "X".to_string(),
        HashMap::from([(0, entry), (10, Some(exit))]),
    )]);
    let mut w = walk(&lots, &books, 0, MAX_AGE_MS);
    let e = taker::walk_entries(&lots, &books, &mut w, 0, MAX_AGE_MS);
    (lots, w, e)
}

#[test]
fn taker_entry_buys_the_ask_and_sells_the_bid() {
    // a long of 100 $: in at the ask 101, out at the bid 100, 7 bps of fees
    let (_, w, e) = both_ends(1, Some(flat(1e9)), flat(1e9));
    let (w, e) = (w.first().copied(), e.first().copied());
    let (w, e) = (w.map(|w| (w.status, w.real, w.solo_usd)), e);
    assert!(matches!(w, Some((Status::Walked, Some(_), Some(_)))));
    let (out, bps, usd) = w.and_then(|w| w.1).unwrap_or((0.0, 0.0, 0.0));
    let solo = w.and_then(|w| w.2).unwrap_or(0.0);
    assert!((out - 100.0).abs() < 1e-6 && (bps + 107.0).abs() < 1e-4);
    assert!((usd + 1.07).abs() < 1e-6 && (solo - usd).abs() < 1e-9);
    let e = e.map(|e| {
        (
            e.px.unwrap_or(0.0),
            e.cost_in.unwrap_or(9.0),
            e.cost_out.unwrap_or(9.0),
        )
    });
    assert!(e.is_some_and(|(px, i, o)| (px - 101.0).abs() < 1e-6
        && (i - 1.0).abs() < 1e-6
        && o.abs() < 1e-6));
    // a short: in at the bid, out at the ask
    let (_, w, e) = both_ends(-1, Some(flat(1e9)), flat(1e9));
    assert!(w
        .first()
        .and_then(|w| w.real)
        .is_some_and(|r| (r.1 + 107.0).abs() < 1e-4));
    assert!(e
        .first()
        .is_some_and(|e| e.cost_in.is_some_and(|c| c.abs() < 1e-6)
            && e.cost_out.is_some_and(|c| (c - 1.0).abs() < 1e-6)));
}

#[test]
fn taker_entry_walks_a_thin_book_and_counts_an_unknown_one() {
    // 101 $ of coins into 50.5 $ of asks: the rest is priced 12 % away
    let (_, w, e) = both_ends(1, Some(flat(50.5)), flat(1e9));
    let px = e.first().and_then(|e| e.px).unwrap_or(0.0);
    let cost = 50.5 * 0.00025 + 50.5 * 0.12;
    assert!((px - 101.0 * (1.0 + cost / 101.0)).abs() < 1e-9);
    assert_eq!(w.first().map(|w| w.status), Some(Status::Walked));
    // no book at the entry only: apart, the model's price kept
    let (lots, w, e) = both_ends(1, None, flat(1e9));
    assert_eq!(
        w.first().map(|w| (w.status, w.real, w.solo_usd)),
        Some((Status::NoBook, None, None))
    );
    assert!(e.first().is_some_and(|e| e.status == Status::NoBook
        && e.cost_in.is_none()
        && e.cost_out.is_some()));
    assert_eq!(
        sums(&lots, &w).get(&1).map(|s| (s.no_book, s.walked)),
        Some((1, 0))
    );
}

#[test]
fn the_size_from_the_risk_is_capped_and_scales_the_model() {
    // a lot of 500 $ (a net of 0 reads as a full lot), a part fill of 100 $
    let mut full = lot("1", 10, 30);
    full.size_usd = Some(500.0);
    let mut lots = vec![full, lot("2", 10, 30)];
    // 5 $ at a 2 % stop and 7 bps of fees
    taker::size_from_risk(&mut lots, 5.0, |_| Some(2.0), taker::Entry::Taker).ok();
    let size = 5.0 / 0.0207;
    let got: Vec<(f64, f64)> = lots
        .iter()
        .map(|l| (l.notional(), l.planned.unwrap_or(0.0)))
        .collect();
    let want = [(size, 5.0), (100.0, 100.0 * 0.0207)];
    assert!(got
        .iter()
        .zip(want)
        .all(|(g, w)| (g.0 - w.0).abs() < 1e-9 && (g.1 - w.1).abs() < 1e-9));
    assert!(lots
        .iter()
        .all(|l| (l.net_usd - l.net_bps * l.notional() * 1e-4).abs() < 1e-12));
    // the 500 $ limit cuts the size of a 0.5 % stop: the planned loss is 2.85 $
    let mut capped = lot("3", 10, 30);
    capped.size_usd = Some(500.0);
    let mut lots = vec![capped];
    taker::size_from_risk(&mut lots, 5.0, |_| Some(0.5), taker::Entry::Taker).ok();
    assert!(lots
        .first()
        .and_then(|l| l.planned)
        .is_some_and(|p| (p - 2.85).abs() < 1e-9));
    assert!(taker::size_from_risk(&mut lots, 5.0, |_| None, taker::Entry::Maker).is_err());
}

#[test]
fn a_netted_pair_pays_two_taker_fees_and_one_depth_at_each_end() {
    // a long filled at 0 and closed at 10 by the opposite fill, whose own leg is filled and gone at 10
    let mut long = lot("1", 10, 21);
    long.t_in = 0;
    let mut leg = lot("2", 10, 21);
    leg.t_in = 10;
    leg.sd = -1;
    let mut lots = vec![long, leg];
    taker::mark_netted(&mut lots);
    let books: Books = HashMap::from([(
        "X".to_string(),
        HashMap::from([(0, Some(flat(1e9))), (10, Some(flat(1e9)))]),
    )]);
    let mut w = walk(&lots, &books, 0, MAX_AGE_MS);
    let e = taker::walk_entries(&lots, &books, &mut w, 0, MAX_AGE_MS);
    let got: Vec<(Status, f64)> = w
        .iter()
        .map(|w| (w.status, w.real.map_or(f64::NAN, |r| r.1)))
        .collect();
    // in at the ask, out at the bid, 7 bps; the leg is nothing
    assert!(matches!(got.first(), Some((Status::Walked, b)) if (b + 107.0).abs() < 1e-4));
    assert!(matches!(got.get(1), Some((Status::ZeroLeg, b)) if b.abs() < 1e-12));
    assert!(e
        .get(1)
        .is_some_and(|e| e.status == Status::ZeroLeg && e.px.is_none()));
    assert_eq!(moments::need(&lots, 0, taker::Entry::Taker).len(), 2);
}

#[test]
fn the_deeper_exit_and_the_key() {
    let lots = vec![lot("1", 10, 30)];
    // 100 $ of coins into bands of 100 $: nothing ahead stays in the first band, 500 $ ahead is beyond the last
    let books: Books = HashMap::from([("X".to_string(), HashMap::from([(10, Some(flat(100.0)))]))]);
    let w = walk(&lots, &books, 0, MAX_AGE_MS);
    let d = deeper(&lots, &books, &w, 500.0, 0, &[]);
    let normal = w.first().and_then(|w| w.real).map_or(0.0, |r| r.0);
    assert!((normal - 100.0 * (1.0 - 0.00025)).abs() < 1e-9);
    assert!(d
        .first()
        .and_then(|d| *d)
        .is_some_and(|d| (d.0 - 88.0).abs() < 1e-9
            && d.2 < w.first().and_then(|w| w.real).map_or(0.0, |r| r.2)));
    let from = reqwest::Url::parse("https://api.example.com/v1/x").ok();
    let carries = |to: &str| {
        from.as_ref()
            .zip(reqwest::Url::parse(to).ok().as_ref())
            .is_some_and(|(f, t)| fetch::carries_key(f, t))
    };
    assert!(carries("https://api.example.com/other"));
    assert!(!carries("https://files.example.com/other"));
    assert!(!carries("http://api.example.com/other"));
    assert!(!carries("https://api.example.com:8443/other"));
    // a value that is not text is never shown
    #[cfg(unix)]
    let bad = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![b's', 0xff, b'x'])
    };
    #[cfg(windows)]
    let bad = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[u16::from(b's'), 0xD800, u16::from(b'x')])
    };
    let said = fetch::key_from(Some(bad)).map_or_else(|e| format!("{e:#}"), |_| String::new());
    assert_eq!(said, "CRYPTOHFTDATA_API_KEY is not set or not text");
}

#[test]
fn sup_t_of_one_row_is_its_own_quantile_and_grows_with_rows() {
    let rows: Vec<Vec<f64>> = (0..8)
        .map(|k| {
            (0..40)
                .map(|i| f64::from((i * (k + 3)) % 11) - 5.0)
                .collect()
        })
        .collect();
    let one = read::sup_t(rows.get(..1).unwrap_or(&[]), 2000, 1);
    let all = read::sup_t(&rows, 2000, 1);
    assert!(one > 1.5 && one < 2.5 && all > one);
}

#[test]
fn a_twin_keeps_the_rungs_filled_in_one_millisecond_apart() {
    let mut rows = [
        read_row("A", "1", "0", 1, 1000, 100.0, 4000, -3.0),
        read_row("A", "1", "1", 1, 1000, 99.0, 4000, -9.0),
    ];
    for r in &mut rows {
        r.how = 4;
    }
    let exits = read::twin_exits(&rows);
    assert_eq!(exits.len(), 2);
    assert_eq!(exits.get(&(1, "0", "A", 1, 1000, "0")), Some(&(-3.0, true)));
    assert_eq!(exits.get(&(1, "0", "A", 1, 1000, "1")), Some(&(-9.0, true)));
    // +2 $ against -1 $ and -3 $
    let rows = [
        read_row("A", "1", "0", 1, 1, 1.0, 10, 2.0),
        read_row("B", "1", "0", 1, 2, 1.0, 20, -1.0),
        read_row("C", "1", "0", 1, 3, 1.0, 30, -3.0),
    ];
    let (t, _) = read::trades(&rows);
    let refs: Vec<&read::Trade> = t.iter().collect();
    assert_eq!(read::ratio_usd(&refs), 1.0);
}

#[test]
fn a_book_older_than_a_falling_tape_sells_at_the_tape_and_under_it_never_at_the_bids_above() {
    // best bid 100; $1 000 within 1 % of it, $3 000 within 2 %; the tape has since printed 99
    let mut b = [0.0; 14];
    for (slot, pct) in b.iter_mut().zip(crate::wickentry::book::BANDS_PCT) {
        *slot = if pct <= 1.0 {
            1_000.0 * pct
        } else {
            1_000.0 + 2_000.0 * (pct - 1.0).min(1.0)
        };
    }
    let book = Book {
        bid: 100.0,
        ask: 100.1,
        age: 224,
        sgap: -1,
        b,
        a: b,
    };
    // the $ above 99 (1 000) are gone: $ 500 walk the next 500, 99.0 down to 98.75, on average 98.875
    let px = through_tape(&book, 1, 5.0, Some(99.0), 0.0);
    assert!((px - 98.875).abs() < 1e-9, "{px}");
    // the tape at or above the best bid: the book as it is
    assert!((through_tape(&book, 1, 5.0, Some(100.0), 0.0) - price(&book, 1, 5.0)).abs() < 1e-12);
    assert!((through_tape(&book, 1, 5.0, None, 0.0) - price(&book, 1, 5.0)).abs() < 1e-12);
    // a buy: the tape rose above the stale asks
    let px = through_tape(&book, -1, 5.0, Some(101.2), 0.0);
    assert!(px >= 101.2, "{px}");
}

/// `--discard`: a fetched hour is answered from memory as the stored one is, and nothing is written, not even the `missing` mark.
#[test]
fn a_discarded_hour_answers_as_the_stored_one_and_writes_nothing() -> anyhow::Result<()> {
    let (file, ..) = vendor_file()?;
    let jobs = pipeline::jobs(
        [
            ("X".to_string(), 500_000, 200),
            ("X".to_string(), 500_000, 450),
        ]
        .into_iter(),
    );
    let job = &jobs[0];
    let kept = tempfile::tempdir()?;
    let opts = pipeline::Opts::new(kept.path().to_path_buf(), 1, 1, 0);
    let path = store::path(&opts.store, "X", 500_000)?;
    let stored = pipeline::ingest(job, &path, fetch::Fetched::File(file.clone()), &opts)?;
    assert!(path.exists());
    let none = tempfile::tempdir()?;
    let opts = pipeline::Opts {
        discard: true,
        ..pipeline::Opts::new(none.path().to_path_buf(), 1, 1, 0)
    };
    let path = store::path(&opts.store, "X", 500_000)?;
    let thrown = pipeline::ingest(job, &path, fetch::Fetched::File(file), &opts)?;
    assert_eq!(thrown.answers, stored.answers);
    assert!(thrown.answers.iter().any(|a| a.book.is_some()));
    let gone = pipeline::ingest(job, &path, fetch::Fetched::Missing, &opts)?;
    assert_eq!(gone.status, "missing");
    assert_eq!(std::fs::read_dir(none.path())?.count(), 0);
    Ok(())
}

mod noliq {
    use crate::wickentry::book::recheck::noliq::{fires, mark, Mark, L_MS};
    use crate::wickentry::newhighs::liq::Liq;

    fn liq(sell: bool, trade: i64, recv: i64) -> Liq {
        Liq {
            sell,
            trade,
            recv,
            usd: 1.0,
        }
    }

    #[test]
    fn a_row_received_after_the_decision_does_not_count() {
        let rows = [liq(true, 5_000, 6_500)];
        let any = [6_500];
        assert_eq!(mark(&rows, &any, 1, 4_000, 6_000, 6_400), Mark::Silent);
        assert_eq!(mark(&rows, &any, 1, 4_000, 6_000, 6_500), Mark::Has);
    }

    #[test]
    fn the_other_side_and_outside_the_window_do_not_count() {
        // a long's blow runs down: its liquidations are SELLs
        let rows = [liq(false, 5_000, 6_100), liq(true, 3_999, 5_100)];
        let any = [5_100, 6_100];
        assert_eq!(mark(&rows, &any, 1, 4_000, 6_000, 7_200), Mark::None);
        assert_eq!(mark(&rows, &any, -1, 4_000, 6_000, 7_200), Mark::Has);
    }

    #[test]
    fn a_silent_feed_is_not_none() {
        assert_eq!(mark(&[], &[], 1, 0, 100, 100_000), Mark::Silent);
        assert_eq!(mark(&[], &[40_000], 1, 0, 100, 100_000), Mark::Silent);
        assert_eq!(mark(&[], &[40_001], 1, 0, 100, 100_000), Mark::None);
        assert_eq!(mark(&[], &[100_001], 1, 0, 100, 100_000), Mark::Silent);
    }

    #[test]
    fn a_break_before_fill_plus_l_or_after_the_slow_exit_does_not_fire() {
        assert!(!fires(1_000, 1_000 + L_MS - 1, 9_000));
        assert!(fires(1_000, 1_000 + L_MS, 9_000));
        assert!(!fires(1_000, 9_000, 9_000));
        assert!(!fires(1_000, 9_001, 9_000));
    }
}

mod backinside {
    use crate::wickentry::book::recheck::backinside::{
        close_of, exit_print, longest_run, net_bps, state, BAR_MS,
    };

    #[test]
    fn the_closes_follow_the_fill_on_the_rules_own_grid() {
        // bars end at 250 n + 125
        assert_eq!(close_of(1_000, 1), 1_125);
        assert_eq!(close_of(1_125, 1), 1_375);
        assert_eq!(close_of(1_124, 3), 1_125 + 2 * BAR_MS);
    }

    #[test]
    fn the_state_reads_no_print_at_or_after_the_close() {
        // a long's lot: the blow ran down, beyond = under the extreme
        let (t, p) = ([10, 20, 30], [100.0, 99.0, 90.0]);
        assert_eq!(state(&t, &p, 20, 1, 100.0, 4.0), Some(0));
        assert_eq!(state(&t, &p, 21, 1, 100.0, 4.0), Some(1));
        assert_eq!(state(&t, &p, 30, 1, 100.0, 4.0), Some(1));
        assert_eq!(state(&t, &p, 31, 1, 100.0, 4.0), Some(2));
        assert_eq!(state(&t, &p, 10, 1, 100.0, 4.0), None);
        // a short's lot: beyond = over the extreme
        assert_eq!(state(&t, &p, 31, -1, 100.0, 4.0), Some(0));
    }

    #[test]
    fn the_exit_meets_its_own_side_only() {
        let (t, bm) = ([10, 20, 20, 30], [true, false, true, false]);
        assert_eq!(exit_print(&t, &bm, 11, 1), Some(2));
        assert_eq!(exit_print(&t, &bm, 11, -1), Some(1));
        assert_eq!(exit_print(&t, &bm, 21, 1), None);
    }

    #[test]
    fn the_slip_and_the_fees_are_against_the_lot() {
        let long = net_bps(1, 100.0, 101.0, 0.01);
        let short = net_bps(-1, 100.0, 99.0, 0.01);
        assert!((long - (98.0 - 4.9)).abs() < 1e-9);
        assert!((short - (98.0 - 4.9)).abs() < 1e-9);
    }

    #[test]
    fn a_direction_needs_neighbouring_moments() {
        assert_eq!(longest_run(&[true, true, false, true]), 2);
        assert_eq!(longest_run(&[false, true, true, true]), 3);
    }
}

mod passport {
    use crate::wickentry::book::recheck::passport::{
        between_share, crowd_of, day_ranks, distance, ended_before, give_back, hand_of, heal_of,
        held, load_of, memory_of, order_sizes, rank_corr, storm_of, Gave, Point, Snap, BACK_MS,
        PUBLISHED_MS,
    };

    fn snap(t: i64, oi: f64, price: f64, ratio: f64) -> Snap {
        Snap {
            t,
            oi,
            usd: oi * price,
            ratio,
        }
    }

    #[test]
    fn load_reads_only_published_snapshots_of_the_14_days() {
        let send = BACK_MS + 10_000;
        let s = [
            snap(9_999, 1.0, 1.0, 1.0),
            snap(20_000, 50.0, 2.0, 1.0),
            snap(30_000, 200.0, 1.0, 1.0),
            snap(40_000, 150.0, 1.5, 1.0),
            snap(send - PUBLISHED_MS + 1, 900.0, 3.0, 1.0),
        ];
        let x = load_of(&s, send, 1.0);
        assert_eq!((x.load.v, x.unload.v), (Some(3.0), Some(0.75)));
        assert_eq!(x.load.seen, 40_000);
        // since the low (price 2) the price fell to 1.5: against a blow up; over the whole window (first price 2) too
        assert_eq!(
            (x.with, x.alone, x.rise),
            (Some(false), Some(false), Some(-0.25))
        );
        assert_eq!(load_of(&s, send, -1.0).with, Some(true));
    }

    #[test]
    fn a_crowd_of_longs_is_squeezed_by_a_fall() {
        let s = [
            snap(1, 1.0, 1.0, 1.0),
            snap(2, 1.0, 1.0, 1.0),
            snap(3, 1.0, 1.0, 2.0),
        ];
        let send = 3 + PUBLISHED_MS;
        assert!(crowd_of(&s, send, -1.0).v.is_some_and(|v| v > 0.0));
        assert!(crowd_of(&s, send, 1.0).v.is_some_and(|v| v < 0.0));
    }

    #[test]
    fn memory_takes_only_lots_closed_before_the_send() {
        let closed = [(10, 1.0), (20, 2.0), (30, 3.0), (100, -90.0)];
        assert_eq!(memory_of(&closed, 100).v, Some(2.0));
        assert_eq!(memory_of(&closed, 100).seen, 30);
        assert_eq!(memory_of(&closed, 30).v, None);
    }

    #[test]
    fn storm_counts_other_contracts_of_the_minute_before() {
        let all = [
            (1, "A"),
            (100_000, "B"),
            (100_001, "B"),
            (100_002, "OWN"),
            (100_003, "C"),
            (100_010, "D"),
        ];
        assert_eq!(storm_of(&all, "OWN", 100_010).v, Some(2.0));
    }

    #[test]
    fn what_a_blow_gives_back_is_read_after_its_furthest_print() {
        // from 100 up to 110, back to 104: 6 of 10; the print before the top is not an answer
        assert_eq!(
            give_back(&[105.0, 101.0, 110.0, 104.0, 108.0], 100.0, 1.0),
            Some(0.6)
        );
        assert_eq!(give_back(&[95.0, 90.0, 95.0], 100.0, -1.0), Some(0.5));
        assert_eq!(give_back(&[99.0], 100.0, 1.0), None);
    }

    #[test]
    fn only_blows_whose_10_seconds_ended_are_earlier() {
        let g = |t| Gave { t, share: 0.0 };
        let v = [g(0), g(BACK_MS), g(BACK_MS + 5_000)];
        assert_eq!(ended_before(&v, BACK_MS + 10_001).len(), 1);
        assert_eq!(ended_before(&v, BACK_MS + 20_000).len(), 2);
    }

    #[test]
    fn hand_heal_distance_and_orders() {
        let earlier = [5i64, 7].into_iter().collect();
        assert_eq!(hand_of(&[5, 6, 7, 7], &earlier), Some(0.75));
        assert_eq!(hand_of(&[], &earlier), None);
        assert_eq!(
            heal_of(100.0, &[(50, 10.0), (100, 50.0), (200, 99.0)]),
            Some(100)
        );
        assert_eq!(heal_of(100.0, &[(50, 10.0)]), Some(60_000));
        assert_eq!(distance(5.0, &[1.0, 2.0, 3.0]), Some(3.0));
        assert_eq!(distance(5.0, &[2.0, 2.0, 2.0]), None);
        let p = [(5, 1.0, 1.0), (5, 2.0, 2.0), (6, 3.0, 3.0)];
        assert_eq!(order_sizes(&p), vec![30_000, 30_000]);
    }

    #[test]
    fn the_slope_is_read_inside_each_side() {
        // two sides at different levels; inside each R rises by 2 a unit of the rank
        let p = |side, x: f64, y| Point {
            cluster: 0,
            side,
            x,
            z: 0.0,
            y,
        };
        let v = [
            p(0, 0.25, 5.0),
            p(0, 0.75, 6.0),
            p(1, 0.25, -5.0),
            p(1, 0.75, -4.0),
        ];
        assert!((held(&v, &[1.0], false).0 - 2.0).abs() < 1e-12);
    }

    #[test]
    fn the_blind_tables_statistics() {
        assert!((rank_corr(&[(1.0, 10.0), (2.0, 20.0), (3.0, 30.0)]) - 1.0).abs() < 1e-12);
        assert!(
            (between_share(&[("A", 1.0), ("A", 1.0), ("B", 3.0), ("B", 3.0)]) - 1.0).abs() < 1e-12
        );
        // two days at different levels: inside each the order is the same, a day alone says nothing
        let r = day_ranks(&[(1, 1.0, 1.0), (1, 2.0, 2.0), (2, 9.0, 0.0)]);
        assert_eq!(r, vec![(-0.25, -0.25), (0.25, 0.25), (0.0, 0.0)]);
    }
}

mod flying {
    use crate::wickentry::book::recheck::stillflying::{
        borders, held_slope, of_order, read_sent, stick, Print, Sent,
    };

    fn print(t: i64, p: f64, with: bool) -> Print {
        Print {
            t,
            p,
            usd: 100.0,
            with,
        }
    }

    #[test]
    fn a_stick_made_in_one_ms_has_a_gap_of_1_ms() {
        let p = [
            print(10, 101.0, true),
            print(10, 105.0, true),
            print(10, 110.0, true),
            print(34, 108.0, false),
        ];
        let s = stick(&p, 10, 100.0, 110.0, 1.0, 34).unwrap();
        assert_eq!((s.age, s.gap, s.pace), (24, 1.0, 24.0));
        assert!((s.share - 0.2).abs() < 1e-12);
        assert!((s.turn - 100.0 / 300.0).abs() < 1e-12);
    }

    #[test]
    fn no_print_after_the_peak_is_no_turn_and_no_bounce() {
        // new extremes beyond half of the move at 12, 14 and 20 ms: gaps 2 and 6
        let p = [
            print(10, 104.0, true),
            print(12, 106.0, true),
            print(14, 107.0, true),
            print(20, 110.0, true),
            print(21, 90.0, false),
        ];
        let s = stick(&p, 10, 100.0, 110.0, 1.0, 20).unwrap();
        assert_eq!(
            (s.age, s.gap, s.pace, s.turn, s.share),
            (0, 4.0, 0.0, 0.0, 0.0)
        );
        assert!((s.last - 1.5).abs() < 1e-12);
        // the peak is not reached before the send: no marks
        assert!(stick(&p, 10, 100.0, 110.0, 1.0, 19).is_none());
    }

    #[test]
    fn a_stick_down_reads_the_same() {
        let p = [
            print(5, 95.0, true),
            print(6, 90.0, true),
            print(9, 92.0, false),
        ];
        let s = stick(&p, 5, 100.0, 90.0, -1.0, 9).unwrap();
        assert_eq!((s.age, s.pace), (3, 3.0));
        assert!((s.share - 0.2).abs() < 1e-12);
    }

    #[test]
    fn the_stick_starts_after_the_reference_print_not_at_t_blow() {
        // reference 100 at or before 1 000 ms; new extremes beyond half of the move at 1 500 and 1 502, the peak before `t_blow` 2 000
        let p = [
            print(1_000, 100.0, true),
            print(1_500, 104.0, true),
            print(1_502, 106.0, true),
            print(2_000, 105.5, true),
        ];
        let order = Sent {
            sd: -1,
            t_blow: 2_000,
            t_order: 2_004,
            ref_price: 100.0,
            extreme: 106.0,
            ..Sent::default()
        };
        let s = of_order(&p, &order).unwrap();
        assert_eq!((s.age, s.gap, s.pace), (498, 2.0, 249.0));
        // read from `t_blow` the peak is not there at all
        assert!(stick(&p, 2_000, 100.0, 106.0, 1.0, 2_000).is_none());
    }

    #[test]
    fn a_refused_order_before_is_read_from_the_orders_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("blow-orders.tsv");
        std::fs::write(
            &path,
            "cell\tphase\tcoin\tsd\tt_blow_ms\tt_order_ms\tgone\tref_price\textreme\trejected\n\
             1700\t0\tA\t-1\t100\t128\tfilled\t1\t1.1\t2\n\
             1700\t0\tA\t-1\t500\t0\tnot sent\t1\t1.1\t0\n\
             1700\t0\tB\t1\t900\t940\twave\t1\t0.9\t0\n",
        )
        .unwrap();
        let sent = read_sent(&path).unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!((sent[0].refused, sent[0].filled), (2, true));
        assert!(!sent[1].filled);
    }

    #[test]
    fn thirds_and_the_held_slope() {
        assert_eq!(borders(&[6.0, 1.0, 5.0, 2.0, 4.0, 3.0]), (2.0, 4.0));
        // two cells at different levels, inside each R rises by 1 a unit of x
        let rows = [
            (0, 0, 0.0, 5.0),
            (0, 0, 1.0, 6.0),
            (0, 1, 0.0, -5.0),
            (0, 1, 1.0, -4.0),
        ];
        assert!((held_slope(&rows, 2, &[1.0]) - 1.0).abs() < 1e-12);
    }
}

mod burst {
    use crate::wickentry::book::recheck::stillflying::Print;
    use crate::wickentry::book::recheck::volumeburst::{at_once, marks, slopes, taken_back, Marks};

    fn print(t: i64, p: f64, usd: f64, with: bool) -> Print {
        Print { t, p, usd, with }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    fn up(p: &[Print], send: i64, end: i64) -> Marks {
        marks(p, 100, 100.0, 110.0, 1.0, send, end).unwrap()
    }

    #[test]
    fn a_stick_made_in_one_ms_is_1_ms_long_and_read_over_10() {
        let p = [
            print(100, 101.0, 50.0, true),
            print(100, 106.0, 100.0, true),
            print(100, 110.0, 100.0, true),
            print(105, 108.0, 400.0, false),
        ];
        let m = up(&p, 104, 105);
        assert_eq!((m.len, m.d, m.prints), (1, 10, 2));
        // the print under half of the way is in the blow and not in the stick
        assert!(close(m.usd, 200.0) && close(m.blow_side, 250.0) && close(m.blow_both, 250.0));
        // (95, 105] holds the three prints of the side: 250 over 10 ms x 200 a ms
        assert!(close(m.alive, 0.125));
        assert!(close(m.alive_count, 0.15));
        assert!(close(m.back, 2.0));
        assert!(m.peak_at);
        assert_eq!((m.read_over_t, m.read_over_send), (0, -4));
    }

    #[test]
    fn a_fill_within_4_ms_of_the_arrival_is_at_once() {
        assert!(at_once(1_000, 1_000));
        assert!(at_once(1_004, 1_000));
        assert!(!at_once(1_005, 1_000));
    }

    #[test]
    fn a_print_at_the_moment_t_is_read_and_one_after_it_is_not() {
        let p = [
            print(100, 110.0, 100.0, true),
            print(130, 109.0, 30.0, true),
            print(131, 109.0, 1_000.0, true),
        ];
        let m = up(&p, 104, 130);
        assert!(close(m.alive, 30.0 / 1_000.0));
        assert_eq!(m.read_over_t, 0);
        // between the stick leaving the window at 110 and T the window is empty
        assert!(close(m.alive_min, 0.0));
        assert!(taken_back(m.alive_min, 0.0) && taken_back(m.alive_min, 0.05));
        assert!(!taken_back(0.3, 0.2) && !taken_back(0.2, 0.2) && taken_back(0.19, 0.2));
        assert!(!taken_back(0.01, 0.0));
    }

    #[test]
    fn the_least_alive_is_taken_where_a_print_leaves_the_window() {
        // the stick leaves at 110; the next print comes at 112 and is gone at 122
        let p = [
            print(100, 110.0, 100.0, true),
            print(112, 109.0, 500.0, true),
        ];
        let m = up(&p, 104, 112);
        assert!(close(m.alive_min, 0.0));
        let m = up(&p, 104, 109);
        assert!(close(m.alive_min, 0.1));
    }

    #[test]
    fn two_prints_in_one_ms_on_both_sides_of_the_extreme() {
        // the stick stops at the extreme's print in tape order: the one after it in the same ms is not of the stick
        let p = [
            print(100, 108.0, 100.0, true),
            print(120, 110.0, 100.0, true),
            print(120, 109.0, 70.0, false),
            print(120, 110.0, 40.0, true),
        ];
        let m = up(&p, 121, 121);
        assert_eq!((m.len, m.d, m.prints), (20, 20, 2));
        assert!(close(m.usd, 200.0) && close(m.back, 0.35));
        // (101, 121] holds the two prints of the side at 120: 140 over 20 ms x 10 a ms
        assert!(close(m.alive, 0.7));
        assert!(close(m.blow_side, 240.0) && close(m.blow_both, 310.0));
    }

    #[test]
    fn a_stick_that_falls_reads_the_same() {
        let p = [
            print(100, 99.0, 10.0, true),
            print(102, 94.0, 100.0, true),
            print(103, 96.0, 25.0, false),
            print(106, 90.0, 100.0, true),
            print(108, 92.0, 50.0, false),
        ];
        let m = marks(&p, 100, 100.0, 90.0, -1.0, 108, 108).unwrap();
        assert_eq!((m.len, m.d, m.prints), (4, 10, 2));
        assert!(close(m.usd, 200.0) && close(m.back, 0.25));
        // (98, 108] holds 210 $ of the side, over 10 ms x 50 a ms
        assert!(close(m.alive, 0.42));
        // the extreme is not reached before the send: no marks
        assert!(marks(&p, 100, 100.0, 90.0, -1.0, 105, 105).is_none());
    }

    #[test]
    fn the_largest_10_ms_before_the_extreme_is_past() {
        let p = [
            print(100, 106.0, 900.0, true),
            print(150, 110.0, 100.0, true),
        ];
        assert!(!up(&p, 150, 150).peak_at);
    }

    #[test]
    fn two_slopes_at_once_hold_each_other() {
        // y = 2 a - b + the cell's level
        let rows: Vec<(usize, usize, f64, f64, f64)> = [
            (0, 0, 0.0, 0.0),
            (0, 0, 1.0, 0.0),
            (0, 0, 0.0, 1.0),
            (0, 1, 1.0, 1.0),
            (0, 1, 0.5, 0.0),
        ]
        .iter()
        .map(|&(d, c, a, b)| (d, c, a, b, 2.0 * a - b + if c == 0 { 7.0 } else { -3.0 }))
        .collect();
        let s = slopes(&rows, 2, &[1.0]);
        assert!(close(s.0, 2.0) && close(s.1, -1.0));
    }
}

#[test]
fn exit_past_the_last_band_takes_the_first_book_after_the_moment() {
    let flat = |bid: f64, age: i64| Book {
        bid,
        ask: bid + 1.0,
        b: [1000.0; 14],
        a: [1000.0; 14],
        age,
        ..book(age)
    };
    // the book is stale at 100, the tape printed at 111: past the 10 % band, a buy is priced 12 % off the stale ask
    let books: Books =
        HashMap::from([("X".to_string(), HashMap::from([(10, Some(flat(99.0, 14)))]))]);
    let mut short = lot("1", 10, 30);
    short.sd = -1;
    let lots = [short];
    let caps = [Some(111.0)];
    let mut w = walk_capped(&lots, &books, 0, MAX_AGE_MS, &caps);
    let old = w[0].real.unwrap().0;
    assert!((old - 112.0).abs() < 1e-9, "{old}");
    let after = HashMap::from([(("X".to_string(), 10), (3, flat(110.5, 0)))]);
    let marks = beyond_after(&lots, &books, &mut w, &caps, &caps, &after, 0);
    assert_eq!(marks, [true]);
    // the book after asks 111.5, a little above the print
    let px = w[0].real.unwrap().0;
    assert!(
        (px - price(&flat(110.5, 0), -1, 1.0)).abs() < 1e-9 && px >= 111.0,
        "{px}"
    );
    // no book after: the old price; a print past the BEYOND price is the price already
    let mut w = walk_capped(&lots, &books, 0, MAX_AGE_MS, &caps);
    assert_eq!(
        beyond_after(&lots, &books, &mut w, &caps, &caps, &HashMap::new(), 0),
        [false]
    );
    let far = [Some(120.0)];
    let mut w = walk_capped(&lots, &books, 0, MAX_AGE_MS, &far);
    assert_eq!(
        beyond_after(&lots, &books, &mut w, &far, &far, &after, 0),
        [false]
    );
    assert!((w[0].real.unwrap().0 - 120.0).abs() < 1e-9);
}
