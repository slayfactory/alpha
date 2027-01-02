use super::*;
use crate::rows;

const DAY: std::ops::Range<i64> = 0..86_400_000;

/// A row of one lot of ABCUSDT long sent at ms 1000.
fn row(kind: &str, ms: i64, price: &str, coins: &str, flags: &str) -> String {
    format!("0\tABCUSDT\t1\t{kind}\t{ms}\t{price}\t{coins}\t1\t1000\t0.00001000\t1.00000000\t0.00000000\t{flags}\n")
}

fn table(lines: &[String]) -> Vec<Row> {
    let text = format!("{}\n{}", rows::HEAD, lines.concat());
    rows::read(&text).unwrap()
}

fn lot(fill_ms: i64, fill: &str, take: &str, rest_ms: i64, rest: &str) -> Vec<Row> {
    table(&[
        row("send", 1000, "1.00000000", "30.00000000", ""),
        row("fill", fill_ms, fill, "30.00000000", ""),
        row("exit", 1100, "1.01000000", "10.00000000", take),
        row("exit", rest_ms, "0.99000000", "20.00000000", rest),
    ])
}

fn only(live: &[Row], engine: &[Row], replay: &[Row]) -> BTreeSet<Kind> {
    let all = pairs(live, engine, replay, DAY);
    assert_eq!(all.len(), 1);
    differences(&all[0].1, &all[0].2)
}

#[test]
fn the_engines_last_part_takes_its_name_from_the_replay() {
    let engine = lot(1004, "1.00000000", "", 1200, "");
    let replay = lot(1004, "1.00000000", "take", 1200, "market colour");
    let live = lot(1013, "1.00000000", "take", 1210, "market colour");
    assert_eq!(only(&live, &engine, &replay), BTreeSet::new());
    let stopped = lot(1013, "1.00000000", "take", 1210, "market stop");
    assert_eq!(
        only(&stopped, &engine, &replay),
        BTreeSet::from([Kind::Exit])
    );
}

#[test]
fn an_own_stop_has_its_own_name_and_price_and_time_are_counted() {
    let engine = lot(1004, "1.00000000", "", 1200, "blend");
    let live = lot(1060, "1.00100000", "take", 1200, "own stop");
    assert_eq!(
        only(&live, &engine, &[]),
        BTreeSet::from([Kind::Price, Kind::Time, Kind::OwnStop])
    );
}

#[test]
fn a_fill_on_one_side_alone() {
    let engine = lot(1004, "1.00000000", "", 1200, "blend");
    let unfilled = table(&[
        row("send", 1000, "1.00000000", "30.00000000", ""),
        row("unfilled", 2005, "1.00000000", "30.00000000", ""),
    ]);
    assert_eq!(
        only(&unfilled, &engine, &[]),
        BTreeSet::from([Kind::ThereNotHere])
    );
    assert_eq!(
        only(&engine, &unfilled, &[]),
        BTreeSet::from([Kind::HereNotThere])
    );
    let none = Reasons::new();
    let s = text(&unfilled, &[], &[], DAY, &none);
    assert!(s.contains("orders 1, equal 0"), "{s}");
    assert!(s.contains("sent here, not there: 1"), "{s}");
    // an order of the backtest alone is listed where it filled, with the comparison's reason
    let s = text(&[], &unfilled, &[], DAY, &none);
    assert!(s.contains("orders 0, equal 0"), "{s}");
    let why = Reasons::from([(
        "ABCUSDT long ms 1000".to_string(),
        ("down".to_string(), true),
    )]);
    let s = text(&[], &engine, &[], DAY, &why);
    assert!(s.contains("sent here no (down), there yes"), "{s}");
    assert!(s.contains("not listening: 1"), "{s}");
}

#[test]
fn an_order_here_alone_and_a_part_of_a_fill_are_not_equal() {
    let engine = lot(1004, "1.00000000", "", 1200, "blend");
    let unfilled = table(&[
        row("send", 1000, "1.00000000", "30.00000000", ""),
        row("unfilled", 2005, "1.00000000", "30.00000000", ""),
    ]);
    assert_eq!(
        only(&unfilled, &[], &[]),
        BTreeSet::from([Kind::SentHereNotThere])
    );
    let half = table(&[
        row("send", 1000, "1.00000000", "30.00000000", ""),
        row("fill", 1004, "1.00000000", "14.00000000", ""),
        row("exit", 1100, "1.01000000", "5.00000000", "take"),
        row("exit", 1200, "0.99000000", "9.00000000", "limit"),
    ]);
    assert_eq!(only(&half, &engine, &[]), BTreeSet::from([Kind::Part]));
}

#[test]
fn a_restart_or_the_guard_is_another_exit_though_the_backtests_has_no_name() {
    let engine = lot(1004, "1.00000000", "", 1200, "");
    for sold in ["market restart", "guard", "market silence"] {
        let live = lot(1004, "1.00000000", "take", 1200, sold);
        assert_eq!(
            only(&live, &engine, &[]),
            BTreeSet::from([Kind::Exit]),
            "{sold}"
        );
    }
    let stopped = lot(1004, "1.00000000", "take", 1200, "market colour");
    assert_eq!(only(&stopped, &engine, &[]), BTreeSet::new());
}
