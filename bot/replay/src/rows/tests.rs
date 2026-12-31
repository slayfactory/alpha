use super::*;

fn row(kind: RowKind, ms: i64, send_ms: i64) -> Row {
    Row {
        grid: 0,
        coin: "AUSDT".to_string(),
        side: Side::Long,
        kind,
        ms,
        price: E8,
        coins: 10 * E8,
        attempt: 1,
        send_ms,
        step: 1000,
        lot: E8,
        usd: 0,
        flags: String::new(),
    }
}

fn lot() -> Vec<Row> {
    vec![
        row(RowKind::Send, 100, 100),
        row(RowKind::Fill, 105, 100),
        row(RowKind::Exit, 120, 100),
    ]
}

#[test]
fn the_table_reads_back() {
    let mut rows = lot();
    rows[1].flags = "still cut".to_string();
    rows[2].price = 123_456_789;
    assert_eq!(read(&write(&rows)).unwrap(), rows);
}

#[test]
fn the_same_rows_are_equal_and_one_ms_is_one_difference() {
    let r = diff(&lot(), &lot()).unwrap();
    assert_eq!((r.equal, r.named.len(), r.other.len()), (3, 0, 0));
    let mut bot = lot();
    bot[1].ms += 1;
    let r = diff(&lot(), &bot).unwrap();
    assert_eq!((r.equal, r.named.len(), r.other.len()), (2, 0, 1));
}

#[test]
fn price_and_coins_are_judged_to_the_step() {
    let mut bot = lot();
    bot[0].price += 499;
    bot[0].coins += E8 - 1;
    assert_eq!(diff(&lot(), &bot).unwrap().equal, 3);
    bot[0].price += 1;
    assert_eq!(diff(&lot(), &bot).unwrap().other.len(), 1);
}

#[test]
fn nothing_compared_is_an_error() {
    assert!(diff(&lot(), &[]).is_err());
    assert!(diff(&[], &[]).is_err());
}

fn named(engine: &[Row], bot: &[Row]) -> Vec<u8> {
    let r = diff(engine, bot).unwrap();
    assert!(r.other.is_empty(), "{}", r.text());
    r.named.iter().map(|x| x.0).collect()
}

#[test]
fn the_named_differences() {
    // 1: the engine's lot cut by the prints after the fill
    let mut engine = lot();
    engine[1].coins = 4 * E8;
    engine[1].flags = "cut".to_string();
    engine[2].coins = 4 * E8;
    assert_eq!(named(&engine, &lot()), [1, 1]);
    // 2: a fill later than 1 s after arrival that the engine does not hold
    let mut bot = lot();
    bot[1].ms = 1_105;
    bot[2].ms = 1_200;
    assert_eq!(named(&lot()[..1], &bot), [2, 2]);
    // 3: no room
    let mut no = row(RowKind::NoSend, 100, 100);
    no.flags = "noroom".to_string();
    let other = row(RowKind::Send, 500, 500);
    let engine = [lot()[0].clone(), other.clone()];
    assert_eq!(named(&engine, &[no, other.clone()]), [3]);
    // 8: no book
    let mut bot = lot();
    bot[2].price += 5_000;
    bot[2].flags = "stoodin".to_string();
    assert_eq!(named(&lot(), &bot), [8]);
    // 10: the engine's second send
    let mut second = row(RowKind::Send, 130, 130);
    second.attempt = 2;
    let engine = [other.clone(), second];
    assert_eq!(named(&engine, std::slice::from_ref(&other)), [10]);
    // 11: a still lot filled after the bot's order had died
    let mut engine = lot();
    engine[1].ms = 1_200;
    engine[1].flags = "still".to_string();
    engine[2].ms = 1_300;
    assert_eq!(named(&engine, &lot()[..1]), [11, 11]);
}

#[test]
fn a_blended_stop_the_early_sale_and_the_full_size() {
    // 12: one row of the engine, two pieces of the bot
    let mut engine = lot();
    engine[2].flags = "blend".to_string();
    let mut bot = lot();
    bot[2].coins = 6 * E8;
    bot.push(row(RowKind::Exit, 130, 100));
    bot[3].coins = 4 * E8;
    assert_eq!(named(&engine, &bot), [12]);
    // 9: the bot's sale lands before the fill's news could let the engine send one
    let mut engine = lot();
    engine[2].ms = 113;
    let mut bot = lot();
    bot[2].ms = 110;
    assert_eq!(named(&engine, &bot), [9]);
    // a send is judged by its size before the book's factor
    let mut bot = lot();
    bot[0].coins = 4 * E8;
    bot[0].flags = format!("full:{}", fixed(10 * E8));
    assert_eq!(diff(&lot(), &bot).unwrap().equal, 3);
}

#[test]
fn a_border_the_engine_missed_is_named() {
    let mut bot = lot();
    bot[0].ms -= 2;
    bot[0].send_ms -= 2;
    bot[0].flags = "full:10.00000000 on2".to_string();
    let engine = vec![row(RowKind::Send, 100, 100)];
    let r = diff(&engine, &bot[..1]);
    assert!(r.is_ok_and(|r| r.other.is_empty() && named_7(&r.named)));
}

fn named_7(named: &[(u8, String)]) -> bool {
    matches!(named, [(7, _)])
}
