use super::net::{window, Query, Trade, PAGE};
use super::*;

/// The endpoint as it answers: a window gives its first 1 000 trades, `fromId` the 1 000 from it.
fn answer(all: &[Trade], q: Query) -> Vec<Trade> {
    all.iter()
        .filter(|x| match q {
            Query::Window(a, b) => x.t >= a && x.t <= b,
            Query::From(id) => x.id >= id,
            Query::Last(t) => x.t <= t,
        })
        .take(PAGE)
        .copied()
        .collect()
}

fn trades(n: i64) -> Vec<Trade> {
    (1..=n)
        .map(|id| Trade {
            id,
            t: id * 10,
            p: 1.0,
            q: 1.0,
        })
        .collect()
}

#[test]
fn a_page_cut_at_the_limit_is_seen_and_read_to_the_end() {
    let all = trades(2_600);
    // trades 1 ..= 2 500 are inside the window
    let (rows, pages) = window(|q| Ok(answer(&all, q)), 0, 25_000).unwrap();
    assert_eq!((rows.len(), pages), (2_500, 3));
    assert_eq!(rows.last().map(|x| x.id), Some(2_500));
    let (rows, pages) = window(|q| Ok(answer(&all, q)), 0, 9_000).unwrap();
    assert_eq!((rows.len(), pages), (900, 1));
}

#[test]
fn a_trade_after_the_asked_moment_is_never_used() {
    let px = [(100, 1.0), (200, 2.0), (300, 3.0)];
    assert_eq!(last_at(&px, 299), Some((2.0, 99)));
    assert_eq!(last_at(&px, 99), None);
    assert!(!traded(&px, 200, 299));
    assert!(traded(&px, 199, 200));
    assert_eq!(
        crate::markspot::read::live(&px.to_vec(), 250),
        Some(2.0),
        "the reader's own price at a moment is not a later one"
    );
}

#[test]
fn a_closed_half_day_is_refused() {
    let day = |d: i64| OCT1_MS + d * DAY_MS + 3_600_000;
    // 1 - 9 October are blocks 1 - 3, open; 10 - 12 October is block 4, closed
    assert!(require_open(day(0)).is_ok() && require_open(day(8)).is_ok());
    assert!(require_open(day(9)).is_err() && require_open(day(11)).is_err());
    assert!(require_open(day(12)).is_ok());
    // past 18 December the block 27 goes on by the count, the study's days end with the data
    assert!(!is_open(OCT1_MS - 1));
    assert_eq!((block_of(day(75)), block_of(day(78))), (26, 27));
}

#[test]
fn a_part_symbol_gives_its_base_quote_and_multiple() {
    let p = |s| part_symbol(s).map(|x| (x.1, x.2, x.3));
    assert_eq!(p("4USDT"), Some(("4".into(), "USDT", 1.0)));
    assert_eq!(
        p("COAIUSDC*uindex(USDCUSDT)"),
        Some(("COAI".into(), "USDC", 1.0))
    );
    assert_eq!(p("XUSDT*1000"), Some(("X".into(), "USDT", 1000.0)));
}

#[test]
fn the_first_print_five_percent_away_is_the_blows_way_only() {
    let t = [1, 2, 3, 4];
    let p = [100.0, 94.0, 104.9, 105.2];
    assert_eq!(turn::first_beyond(&t, &p, 100.0, 1.0).map(|x| x.0), Some(4));
    assert_eq!(
        turn::first_beyond(&t, &p, 100.0, -1.0).map(|x| x.0),
        Some(2)
    );
}
