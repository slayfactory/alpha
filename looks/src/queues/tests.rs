use std::collections::HashMap;

use alpha_rows::table::{Exit, Lot, Stream};

use super::lots::{busy, class};
use super::sends::{event_of, named, near, news, others, row, Tape};
use super::tapes::{Kind, Line, Print};
use super::{pct, quantile};

fn print(coin: u32, t: i64, late_ms: i64) -> Print {
    Print {
        coin,
        t,
        e: t,
        a: (t + late_ms) * 1_000,
    }
}

fn kind_of(line: &Line, coin: u32, t: i64) -> Kind {
    line.kind(coin, t, &line.ms[&(coin, t)])
}

#[test]
fn a_later_trade_of_another_coin_heard_first_is_overtaking() {
    // coin 0's print of ms 100 comes at 140, after coin 1's of ms 120: coin 0 was still unsent
    let line = Line::new(&[print(1, 99, 2), print(1, 120, 2), print(0, 100, 40)]);
    assert_eq!(kind_of(&line, 0, 100), Kind::Overtaken(20));
    assert_eq!(kind_of(&line, 1, 120), Kind::Alone);
}

#[test]
fn a_stream_that_stands_has_the_later_trades_behind() {
    // nothing came first; coin 1's later trade waits behind coin 0's print
    let line = Line::new(&[print(0, 100, 40), print(1, 110, 31)]);
    assert_eq!(kind_of(&line, 0, 100), Kind::Stood);
    // the coin's own later print is no witness
    let own = Line::new(&[print(0, 100, 40), print(0, 110, 31)]);
    assert_eq!(kind_of(&own, 0, 100), Kind::Alone);
}

#[test]
fn an_overtaker_is_found_behind_the_coins_own_later_trade() {
    // coin 0's own later trade is the latest heard; coin 1's, later than the late print, came before too
    let line = Line::new(&[print(1, 105, 2), print(0, 130, 2), print(0, 100, 40)]);
    assert_eq!(kind_of(&line, 0, 100), Kind::Overtaken(5));
}

#[test]
fn the_crowd_is_the_coins_own_prints_of_24_ms() {
    let line = Line::new(&[
        print(0, 100, 2),
        print(0, 123, 2),
        print(1, 123, 2),
        print(0, 124, 2),
    ]);
    assert_eq!(line.crowd(0, 123), 2);
    assert_eq!(line.crowd(0, 124), 2);
}

#[test]
fn a_day_file_is_named_and_read() {
    assert_eq!(
        named("trades-1000CATUSDT-20759.csv.gz"),
        Some(("1000CATUSDT".to_owned(), 20_759))
    );
    assert_eq!(named("book_ticker-X-1.csv.gz"), None);
    let line = "binance-futures,AUSDT,1793594220522000,1793594220525416,1,buy,0.1,2";
    assert_eq!(row(line), Some((1_793_594_220_522, 1_793_594_220_525_416)));
    assert_eq!(row("exchange,symbol,timestamp,local_timestamp,id"), None);
    assert!(near(&[1_000], 960) && near(&[1_000], 1_400));
    assert!(!near(&[1_000], 959) && !near(&[1_000], 1_401));
}

#[test]
fn the_news_of_a_send_and_what_the_others_did() {
    let own: Tape = vec![(100, 103_000), (120, 150_000)];
    assert_eq!(news(&own, 123), Some((120, 150_000)));
    assert_eq!(news(&own, 144), None);
    let day = HashMap::from([
        ("A".to_owned(), own),
        // one of the same ms on time, one later trade heard first, one heard after
        (
            "B".to_owned(),
            vec![(121, 123_000), (130, 133_000), (135, 160_000)],
        ),
    ]);
    let o = others(&day, "A", (120, 150_000));
    assert_eq!((o.same_ms, o.before, o.behind), (vec![2.0], 1, 1));
}

#[test]
fn the_event_time_is_the_raw_messages_own() {
    let text = "2026-11-02T04:37:00.5Z {\"stream\":\"a@trade\",\"data\":{\"E\":12,\"T\":10}}\n\
2026-11-02T04:37:00.5Z {\"stream\":\"a@bookTicker\",\"data\":{\"E\":99,\"T\":10}}\n";
    assert_eq!(event_of(text, 10).map(|x| x.0), Some(12));
    assert_eq!(event_of(text, 11), None);
}

fn lot(coin: &str, send: i64) -> Lot {
    let exit = Exit {
        t: send + 1_000,
        net: 0.01,
    };
    Lot {
        stream: Stream::V4,
        grid: 0,
        coin: coin.to_owned(),
        sd: 1,
        send,
        arrive: send + 4,
        fill: send + 5,
        line: false,
        size: 100.0,
        p_in: 1.0,
        price: 1.0,
        share: 0.0,
        limit: exit,
        market: exit,
        quals: Vec::new(),
        walk: None,
        book: true,
    }
}

#[test]
fn a_busy_minute_counts_coins_not_lots() {
    let lots = [
        lot("A", 60_000),
        lot("A", 61_000),
        lot("B", 62_000),
        lot("A", 120_000),
    ];
    assert_eq!(
        busy(lots.iter(), 2).into_iter().collect::<Vec<_>>(),
        vec![1]
    );
    assert!(busy(lots.iter(), 3).is_empty());
}

#[test]
fn the_classes_and_the_quantiles() {
    assert_eq!(
        [class(3.9), class(4.0), class(8.0), class(400.0)],
        [0, 1, 3, 4]
    );
    assert!((quantile(&[1.0, 2.0, 4.0], 0.75) - 3.0).abs() < 1e-9);
    assert!((pct(1, 4) - 25.0).abs() < 1e-9);
    assert!(quantile(&[], 0.5).is_nan());
}

#[test]
fn the_silence_is_the_longest_gap_of_the_time_asked() {
    let line = Line::new(&[print(0, 100, 2), print(0, 105, 2), print(1, 110, 30)]);
    // arrivals at 102, 107 and 140 ms: of 104 .. 134 ms the longest empty stretch is 27 ms
    let share = line.silence(104_000, 134_000).unwrap();
    assert!((share - 0.9).abs() < 1e-9);
    assert!(line.silence(104_000, 105_000).is_none());
}
