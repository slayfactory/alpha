use super::*;

/// A tape that printed every price near 1 $, and a whole day before.
struct Wide;

impl Tape for Wide {
    fn range(&mut self, _: &str, _: i64, _: i64) -> Option<(i64, i64)> {
        Some((E8 / 2, 2 * E8))
    }
    fn whole_before(&mut self, _: &str, _: i64) -> Option<bool> {
        Some(true)
    }
    fn first_from(&mut self, _: &str, ms: i64) -> Option<i64> {
        Some(ms)
    }
}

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
    let r = diff(&lot(), &lot(), &mut Wide).unwrap();
    assert_eq!((r.equal, r.named.len(), r.other.len()), (3, 0, 0));
    let mut bot = lot();
    bot[1].ms += 1;
    let r = diff(&lot(), &bot, &mut Wide).unwrap();
    assert_eq!((r.equal, r.named.len(), r.other.len()), (2, 0, 1));
}

#[test]
fn price_and_coins_are_judged_to_the_step() {
    let mut bot = lot();
    bot[0].price += 499;
    bot[0].coins += E8 - 1;
    assert_eq!(diff(&lot(), &bot, &mut Wide).unwrap().equal, 3);
    bot[0].price += 1;
    // the send's line, and the fill that is no longer at its order
    assert_eq!(diff(&lot(), &bot, &mut Wide).unwrap().other.len(), 2);
}

#[test]
fn nothing_compared_is_an_error() {
    assert!(diff(&lot(), &[], &mut Wide).is_err());
    assert!(diff(&[], &[], &mut Wide).is_err());
}

fn named(engine: &[Row], bot: &[Row]) -> Vec<u8> {
    let r = diff(engine, bot, &mut Wide).unwrap();
    assert!(r.other.is_empty(), "{}", r.text(true));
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
    // 3: no room, counted: 400 $ filled and open, 200 $ more asked
    let mut no = row(RowKind::NoSend, 500, 500);
    no.flags = "noroom".to_string();
    let mut open = [row(RowKind::Send, 100, 100), row(RowKind::Fill, 105, 100)];
    open[0].coins = 400 * E8;
    open[1].coins = 400 * E8;
    let other = row(RowKind::Send, 500, 500);
    let mut asked = other.clone();
    asked.coins = 200 * E8;
    let engine = [open[0].clone(), open[1].clone(), asked.clone()];
    let bot = [open[0].clone(), open[1].clone(), no.clone()];
    assert_eq!(named(&engine, &bot), [3]);
    // the same word with 10 $ asked of a free 100 is not a name
    let mut small = asked;
    small.coins = 10 * E8;
    let engine = [open[0].clone(), open[1].clone(), small];
    let r = diff(&engine, &bot, &mut Wide).unwrap();
    assert_eq!((r.named.len(), r.other.len()), (0, 1));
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
    let mut engine = lot();
    (bot[1].coins, bot[2].coins) = (4 * E8, 4 * E8);
    (engine[1].coins, engine[2].coins) = (4 * E8, 4 * E8);
    assert_eq!(diff(&engine, &bot, &mut Wide).unwrap().equal, 3);
}

#[test]
fn a_border_the_engine_missed_is_named() {
    let mut bot = lot();
    bot[0].ms -= 2;
    bot[0].send_ms -= 2;
    bot[0].flags = "full:10.00000000 on2".to_string();
    let engine = vec![row(RowKind::Send, 100, 100)];
    let r = diff(&engine, &bot[..1], &mut Wide);
    assert!(r.is_ok_and(|r| r.other.is_empty() && named_7(&r.named)));
}

fn named_7(named: &[(u8, String)]) -> bool {
    matches!(named, [(7, _)])
}

#[test]
fn a_named_sale_is_held_to_its_fill_its_100_ms_and_the_tape() {
    let other = |engine: &[Row], bot: &[Row]| diff(engine, bot, &mut Wide).unwrap().other.len();
    let mut engine = lot();
    engine[2].ms = 113;
    let mut bot = lot();
    bot[2].ms = 110;
    assert_eq!(other(&engine, &bot), 0);
    // before its own fill, 1 % off the tape, half the coins
    for spoil in [
        |b: &mut Row| b.ms = 90,
        |b: &mut Row| b.price = 3 * E8,
        |b: &mut Row| b.coins = 5 * E8,
    ] {
        let mut bad = bot.clone();
        spoil(&mut bad[2]);
        assert!(other(&engine, &bad) > 0);
    }
    // a piece of a blended stop 5 s late
    let mut engine = lot();
    engine[2].flags = "blend".to_string();
    engine[2].ms = 6_000;
    let mut bot = lot();
    bot[2].coins = 6 * E8;
    bot[2].ms = 5_990;
    bot.push(row(RowKind::Exit, 6_000, 100));
    bot[3].coins = 4 * E8;
    assert_eq!(other(&engine, &bot), 0);
    bot[2].ms = 1_000;
    assert!(other(&engine, &bot) > 0);
    // twice the size under the engine's cut
    let mut engine = lot();
    engine[1].coins = 4 * E8;
    engine[1].flags = "cut".to_string();
    engine[2].coins = 4 * E8;
    let mut bot = lot();
    bot[1].coins = 20 * E8;
    assert!(other(&engine, &bot) > 0);
}

#[test]
fn a_cut_send_equals_itself_and_the_live_row_without_its_full_size() {
    let mut ours = row(RowKind::Send, 100, 100);
    ours.flags = "full:90.00000000".to_string();
    let mut live = ours.clone();
    live.flags = String::new();
    for bot in [ours.clone(), live] {
        let r = diff(std::slice::from_ref(&ours), &[bot], &mut NoTape).unwrap();
        assert_eq!((r.equal, r.other.len()), (1, 0));
    }
}
