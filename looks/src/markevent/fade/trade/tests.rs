//! The page's states on made-up tapes.

use super::super::book::Arrival;
use super::super::day::Day;
use super::super::rec::is_open;
use super::books::Books;
use super::colour::break_at;
use super::entry::{one_risk, ret, size, stop_line, Ground, Out, Pricer};
use super::tables::bound;
use super::tape::{last_moment, load, open_run};
use super::way::{stop_arrives, Exits, How, Prints};
use super::{market, Col, Result1, Row};
use crate::markevent::{DAY_MS, FIRST_DAY};
use alpha::wickentry::book::Book;
use alpha::wickentry::tape::CoinTape;

fn base() -> Exits {
    Exits {
        fill: 1_000,
        end: 1_000_000,
        ..Exits::default()
    }
}

#[test]
fn a_stop_passed_before_the_limit_stands_leaves_4_ms_after_the_news_of_the_fill() {
    assert_eq!(stop_arrives(1_002, 1_000), 1_008);
    assert_eq!(stop_arrives(1_020, 1_000), 1_024);
    let e = Exits {
        touch: Some((3, 1_002)),
        limit: Some((9, 1_030)),
        ..base()
    };
    assert_eq!(e.out(), (1_008, How::Stop));
}

#[test]
fn a_limit_passed_when_it_arrives_is_a_market_fill_then() {
    let e = Exits {
        passed: true,
        limit: Some((9, 1_030)),
        ..base()
    };
    assert_eq!(e.out(), (1_008, How::Passed));
}

#[test]
fn a_limit_passed_while_a_market_order_flies_has_closed_the_lot() {
    let e = Exits {
        colour: Some(1_100),
        limit: Some((9, 1_102)),
        ..base()
    };
    assert_eq!(e.out(), (1_102, How::Limit));
    let late = Exits {
        colour: Some(1_100),
        limit: Some((9, 1_105)),
        ..base()
    };
    assert_eq!(late.out(), (1_104, How::Colour));
    let stopped = Exits {
        touch: Some((3, 1_050)),
        limit: Some((9, 1_052)),
        ..base()
    };
    assert_eq!(stopped.out(), (1_052, How::Limit));
}

#[test]
fn in_one_ms_the_order_of_the_tape_decides() {
    let stop_first = Exits {
        touch: Some((5, 1_050)),
        limit: Some((6, 1_050)),
        ..base()
    };
    assert_eq!(stop_first.out(), (1_054, How::Stop));
    let limit_first = Exits {
        touch: Some((6, 1_050)),
        limit: Some((5, 1_050)),
        ..base()
    };
    assert_eq!(limit_first.out(), (1_050, How::Limit));
}

#[test]
fn the_limit_is_filled_only_strictly_beyond_it_once_it_stands() {
    let (t, p, usd) = (
        [1_000_i64, 1_005, 1_010, 1_020],
        [101.0, 102.0, 101.0, 101.5],
        [50.0; 4],
    );
    let prints = Prints {
        t: &t,
        p: &p,
        usd: &usd,
    };
    // a long's sell limit at 101: 102 came before it stood, 101 is not beyond
    assert_eq!(prints.through(1.0, 101.0, 1_000), Some((3, 1_020)));
    assert_eq!(prints.touch(1.0, 101.0, 1_001), Some((2, 1_010)));
}

/// A fall from 100 to 98, our lot long at 98: the stop 96, the limit about 100.116.
fn day(through_usd: f64) -> Day {
    let t = vec![
        900_i64, 1_000, 1_100, 1_346, 1_350, 1_360, 1_400, 1_500, 2_000,
    ];
    let p = vec![100.0, 99.0, 98.0, 98.0, 98.0, 98.5, 100.2, 100.3, 100.0];
    let usd = vec![
        1_000.0,
        1_000.0,
        1_000.0,
        1_000.0,
        1_000.0,
        1_000.0,
        through_usd,
        1_000.0,
        1_000.0,
    ];
    let sell = vec![true, true, true, false, false, false, false, false, false];
    Day { t, p, usd, sell }
}

fn ground(day: &Day) -> Ground<'_> {
    Ground {
        day,
        r: 100.0,
        w: -1.0,
        send: 1_346,
        fill: 1_350,
        far: 98.0,
        colour: Some(1_750),
        end: 1_000_000,
        stopped: None,
    }
}

#[test]
fn a_part_of_the_limit_is_counted_and_the_rest_waits() {
    let thin = day(100.0);
    let g = ground(&thin);
    let t = g.trade(Pricer::Prints(&thin), 1.0, false).unwrap();
    assert!((t.entry - 98.0).abs() < 1e-9);
    let stop = stop_line(100.0, 98.0, 1.0);
    assert!((stop - 96.0).abs() < 1e-9);
    assert!((t.risk - (98.0 - 96.0) / 98.0 * 100.0).abs() < 1e-9);
    assert!((t.limit - 98.0 * (1.0 + one_risk(t.risk) / 100.0)).abs() < 1e-9);
    assert_eq!(t.plan(Out::O1).out(), (1_400, How::Limit));
    assert_eq!(t.plan(Out::O2).out(), (1_754, How::Colour));
    // 100 $ and then 1 000 $ beyond: thin in its ms, filled by the time the colour's order arrives
    assert!(t.thin && (t.part - 1.0).abs() < 1e-9);
    let full = day(100_000.0);
    let t = ground(&full)
        .trade(Pricer::Prints(&full), 1.0, false)
        .unwrap();
    assert!(!t.thin);
}

#[test]
fn a_lot_left_standing_ends_with_its_open_block() {
    let e = Exits {
        end: 5_000,
        ..base()
    };
    assert_eq!(e.out(), (5_000, How::End));
    assert_eq!(open_run(FIRST_DAY), (FIRST_DAY, FIRST_DAY + 8));
    let s = FIRST_DAY * DAY_MS + 60_000;
    assert_eq!(last_moment(s, i64::MAX), (FIRST_DAY + 9) * DAY_MS - 1);
    assert_eq!(last_moment(s, s + 10), s + 9);
}

#[test]
fn the_loader_refuses_a_day_of_the_closed_half() {
    let closed = FIRST_DAY + 9;
    assert!(!is_open(closed));
    let mut tape = CoinTape::new("no-such-dir", "X");
    assert!(load(&mut tape, closed * DAY_MS, closed * DAY_MS + 1_000).is_err());
    assert!(load(&mut tape, closed * DAY_MS - 1_000, closed * DAY_MS + 1_000).is_err());
}

fn row(coin: &str, s: i64) -> Row {
    Row {
        coin: coin.to_string(),
        id: 0,
        s,
        step: 1.0,
        w: 1.0,
        r: 1.0,
        fine: true,
        push: 0.5,
        thin: true,
        quiet: false,
        others: 0,
        open: false,
        later: false,
        print10: 0.0,
        twins: Vec::new(),
        harder: Default::default(),
        tape: None,
        arr: Arrival {
            row: 0.0,
            print: 0.0,
            dist: 0.0,
        },
        at: [None, None, None, None],
    }
}

#[test]
fn two_rows_in_one_second_go_by_name_and_a_taken_coin_is_skipped() {
    let rows = [
        row("BBB", 1_000),
        row("AAA", 1_000),
        row("AAA", 3_000),
        row("CCC", 7_000),
    ];
    let refs: Vec<&Row> = rows.iter().collect();
    let value = |r: &Row| {
        Some(Result1 {
            usd: 500.0,
            ret: 0.0,
            at: r.s + 5_000,
            how: How::Colour,
            mfe: 0.0,
            mae: 0.0,
            entry: 1.0,
            exit: 1.0,
            printed: false,
        })
    };
    let (one, skipped) = bound(&refs, false, value);
    let names: Vec<(&str, i64)> = one.iter().map(|x| (x.0.coin.as_str(), x.0.s)).collect();
    assert_eq!(names, [("AAA", 1_000), ("CCC", 7_000)]);
    assert_eq!(skipped, 2);
    let (coin, skipped) = bound(&refs, true, value);
    assert_eq!((coin.len(), skipped), (3, 1));
}

#[test]
fn the_colour_breaks_at_a_bar_end_after_the_fill() {
    // flat for the warm-up, then up and back down
    let t: Vec<i64> = (0..13_000).map(|i| i * 100).collect();
    let p: Vec<f64> = t
        .iter()
        .map(|&x| match x {
            x if x < 1_200_000 => 100.0,
            x if x < 1_230_000 => 100.0 + crate::markevent::f(x - 1_200_000) / 10_000.0,
            x => 103.0 - crate::markevent::f(x - 1_230_000) / 10_000.0,
        })
        .collect();
    let (e, waited) = break_at(&t, &p, 1_199_990, 1.0, 0);
    let e = e.unwrap();
    assert_eq!(e % 250, 0);
    assert!(e > 1_200_000 && e < 1_260_000, "{e}");
    assert!(!waited);
}

#[test]
fn fees_size_and_risk() {
    assert!((ret(1.0, 100.0, 101.0, How::Limit) - 0.951).abs() < 1e-9);
    assert!((ret(-1.0, 100.0, 99.0, How::Stop) - 0.93).abs() < 1e-9);
    assert!((size(100.0, 99.0) - 5.0 / 0.0107).abs() < 1e-6);
    assert!((size(100.0, 99.9) - 500.0).abs() < 1e-9);
    assert!((one_risk(1.0) - 1.119).abs() < 1e-9);
}

/// A book 0.1 wide at `bid` with 10 000 $ within its first band on both sides.
fn book_at(bid: f64) -> Book {
    Book {
        bid,
        ask: bid + 0.1,
        age: 0,
        sgap: -1,
        b: [10_000.0; 14],
        a: [10_000.0; 14],
    }
}

/// A sweep passes our stop line at 96 while the last book is from before it: the stop's price must not be better than the tape's last
/// print, and the old book is.
#[test]
fn a_stop_in_a_sweep_is_not_paid_by_a_stale_book() {
    let day = Day {
        t: vec![1_000, 1_990, 1_995, 1_996],
        p: vec![98.0, 96.0, 95.5, 95.0],
        usd: vec![1_000.0; 4],
        sell: vec![true; 4],
    };
    let mut books = Books::new("no-store".into(), "no-scratch".into(), 1);
    books.put("X", 2_000, Some(book_at(98.0)), Some((book_at(94.9), 14)));
    let sell = |col| market(&books, "X", &day, 2_000, false, 500.0, Some(98.0), col).unwrap();
    assert!(
        sell(Col::Before).0 > 96.0,
        "the old column: better than the line"
    );
    let (word, printed) = sell(Col::After(0));
    assert!(!printed && word <= day.last(2_000), "{word}");
    let (cut, _) = sell(Col::Cut);
    assert!(cut <= day.last(2_000), "{cut}");
}

/// No book within a second of the arrival: our size in prints of our side from the arrival on, and said so.
#[test]
fn without_a_book_after_the_arrival_the_prints_price_the_order() {
    let day = Day {
        t: vec![1_990, 2_005, 2_010],
        p: vec![96.0, 95.0, 94.0],
        usd: vec![1_000.0, 250.0, 1_000.0],
        sell: vec![true; 3],
    };
    let mut books = Books::new("no-store".into(), "no-scratch".into(), 1);
    books.put(
        "X",
        2_000,
        Some(book_at(98.0)),
        Some((book_at(97.0), 1_001)),
    );
    assert!(books.after("X", 2_000).is_none());
    let (px, printed) = market(
        &books,
        "X",
        &day,
        2_000,
        false,
        500.0,
        Some(98.0),
        Col::After(0),
    )
    .unwrap();
    assert!(printed);
    assert!(
        (px - 500.0 / (250.0 / 95.0 + 250.0 / 94.0)).abs() < 1e-9,
        "{px}"
    );
}
