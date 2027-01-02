use super::*;

/// The rows after the head, each cut at the tabs.
fn rows(text: &str) -> Vec<Vec<String>> {
    assert_eq!(text.lines().next(), Some(HEAD));
    text.lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// `print`, `road` and `queue`.
fn road(row: &[String]) -> [&str; 3] {
    [5, 11, 12].map(|i| row[i].as_str())
}

/// The first trade with money, MAGMAUSDT on 1.01.2027: the orders as the exchange gave them, a few of the prints of each ms.
#[test]
fn the_first_trade() {
    let t = table(
        include_str!("real/sends-2027-01-01.tsv"),
        include_str!("real/events-2027-01-01.log"),
        include_str!("real/orders-2027-01-01.jsonl"),
        "",
    )
    .unwrap();
    let r = rows(&t);
    assert_eq!(r.len(), 2);
    assert_eq!(road(&r[0]), ["0", "2", "8-11"]);
    assert_eq!(road(&r[1]), ["22", "2", "6"]);
    assert_eq!(r[0][6..11], ["2.74", "2", "10", "13", "-"]);
    assert_eq!(r[1][6..8], ["25.14", "24"]);
    assert_eq!(r[1][9..11], ["30", "32.78"]);
}

const BASE: i64 = 1_800_000_000_000;

fn print_row(coin: &str, t: i64, px: &str, id: u64, taker_buy: u8) -> String {
    let heard = (BASE + t + 3) * 1_000_000;
    format!(
        "p\t1\t{coin}\t{}\t{heard}\t0\t{px}\t100000000\t{id}\t{taker_buy}\n",
        BASE + t
    )
}

fn order_line(
    id: u32,
    side: &str,
    tif: &str,
    status: &str,
    px: &str,
    done: &str,
    t: [i64; 2],
) -> String {
    let avg = if done == "0" { "0" } else { px };
    format!(
        r#"{{"symbol":"AUSDT","clientOrderId":"r1800000000-{id}","side":"{side}","positionSide":"SHORT","timeInForce":"{tif}","status":"{status}","price":"{px}","avgPrice":"{avg}","executedQty":"{done}","time":{},"updateTime":{}}}"#,
        BASE + t[0],
        BASE + t[1],
    ) + "\n"
}

/// A short side: an entry never filled, cancelled after a second; a post-only one refused; prints of another coin count for none.
#[test]
fn a_made_day_of_entries_that_did_not_fill() {
    let mut sends = format!(
        "send\t1\tAUSDT\t{BASE}\t{}\tShort\n",
        (BASE + 4) * 1_000_000
    );
    // our sale at 2: a taker's buy above it says we were not in the book; at it, or a taker's sale, says nothing
    sends += &print_row("AUSDT", 40, "210000000", 1, 1);
    sends += &print_row("AUSDT", 60, "200000000", 2, 1);
    sends += &print_row("AUSDT", 70, "210000000", 3, 0);
    sends += &print_row("BUSDT", 80, "900000000", 4, 1);
    let orders = order_line(1, "SELL", "GTX", "CANCELED", "2.00000000", "0", [5, 1005])
        + &order_line(2, "SELL", "GTX", "EXPIRED", "2.00000000", "0", [20, 27]);
    let r = rows(&table(&sends, "", &orders, "").unwrap());
    assert_eq!(road(&r[0]), ["0", "5", "35-"]);
    assert_eq!(r[0][8..10], ["40", "-"]);
    // refused by the book's side: met at once
    assert_eq!(road(&r[1]), ["0", "20", "7"]);
}

/// A print through the stop before the entry was filled did not ask for the sale; a take has no print that asked for it.
#[test]
fn a_stop_is_read_from_the_fill_on_and_a_take_has_no_print() {
    let mut sends = format!(
        "send\t1\tAUSDT\t{BASE}\t{}\tShort\n",
        (BASE + 4) * 1_000_000
    );
    sends += &print_row("AUSDT", 6, "204000000", 1, 1);
    sends += &print_row("AUSDT", 13, "200000000", 2, 1);
    sends += &print_row("AUSDT", 40, "203000000", 3, 1);
    let orders = order_line(1, "SELL", "GTX", "FILLED", "2.00000000", "1", [2, 13])
        + &order_line(2, "BUY", "GTC", "NEW", "1.95000000", "0", [16, 16])
        + &order_line(3, "BUY", "GTC", "FILLED", "2.03000000", "1", [42, 48]);
    let r = rows(&table(&sends, "", &orders, "").unwrap());
    assert_eq!(road(&r[1]), ["-", "-", "0-"]);
    assert_eq!(road(&r[2]), ["40", "2", "0-6"]);
}
