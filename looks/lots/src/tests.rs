//! A hand-made table of one range: what the deposit takes, what a row's keys change and the table's own text.

use std::io::BufReader;
use std::sync::Arc;

use crate::blows;
use crate::deal::Held;
use crate::mark::{after, both, cause, join, marks, word, Pairing, Sides, Word};
use crate::measure::{against, book, extra, month, rests, room, trades, Rests};
use crate::report::{check_sends, gate, read, table};
use crate::roads::{of, Ground, DAY_MS};
use crate::spec::{file, parse, Road};
use crate::table::{level, Exit, Lot, Sends, Sent, Stream, Table, Walk};

/// 2 February 2026, days since 1970.
const FIRST: i64 = 20_486;

fn at(ms: i64) -> i64 {
    FIRST * DAY_MS + ms
}

/// A long order of 200 $ at price 1 on grid 0, sent at `ms`, filled 1 ms after it arrived, that leaves 1 s later for `net`.
fn lot(stream: Stream, coin: &str, ms: i64, net: f64) -> Lot {
    let exit = Exit {
        t: at(ms + 1_000),
        net,
    };
    Lot {
        stream,
        grid: 0,
        coin: coin.to_owned(),
        sd: 1,
        send: at(ms),
        arrive: at(ms + 4),
        fill: at(ms + 5),
        line: stream == Stream::C,
        size: 200.0,
        p_in: 1.0,
        price: 1.0,
        share: 0.0,
        limit: exit,
        market: Exit {
            net: net * 2.0,
            ..exit
        },
        quals: Vec::new(),
        walk: None,
        book: true,
    }
}

fn one(lots: Vec<Lot>) -> Vec<Ground> {
    Ground::of(vec![Table {
        ground: "2026-02-01_2026-07-31".to_owned(),
        first: FIRST,
        days: 30,
        flight: 4,
        lots,
        books: true,
    }])
    .unwrap()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The $ the four grids make (one grid holds them all here), the lots taken.
fn made(g: &[Ground], row: &str) -> (f64, usize) {
    let spec = parse(row).unwrap();
    let g = &g[0];
    let set = g.candidates(&spec).unwrap();
    let b = book(g, &spec, &set[0], &[]);
    let v = trades(&b, &room(&spec));
    (v.iter().map(|t| t.pnl).sum(), v.len())
}

#[test]
fn the_text_of_a_table_reads_back() {
    let mut a = lot(Stream::V4, "AAA", 0, -0.0123);
    a.share = 0.333_333_333_333_333_3;
    a.quals = vec![(at(10), 12.5), (at(11), 0.1)];
    a.walk = Some(Walk {
        cap: 431.25,
        knots: vec![(25.0, -0.001), (200.0, -0.004)],
    });
    let t = one(vec![a, lot(Stream::C, "BBB", 5_000, 0.02)])
        .remove(0)
        .flights
        .remove(&4)
        .unwrap();
    let back = Table::parse(BufReader::new(t.text().as_bytes())).unwrap();
    assert_eq!(back, t);
    // without the column a table reads as before, and says that it does not mark
    let mut old = t.clone();
    old.books = false;
    let back = Table::parse(BufReader::new(old.text().as_bytes())).unwrap();
    assert_eq!(back, old);
}

#[test]
fn a_lot_sent_with_no_picture_of_the_book_is_left_out_on_asking() {
    let mut dark = lot(Stream::V4, "BBB", 10_000, 0.02);
    dark.book = false;
    let g = one(vec![lot(Stream::V4, "AAA", 0, 0.01), dark]);
    assert_eq!(made(&g, "v4").1, 2);
    assert_eq!(made(&g, "v4 blind=drop").1, 1);
    let mut g = g;
    g[0].flights.get_mut(&4).unwrap().books = false;
    assert!(g[0].candidates(&parse("v4 blind=drop").unwrap()).is_err());
}

#[test]
fn the_take_sells_by_the_prints_and_the_rest_leaves_at_the_exit() {
    let mut a = lot(Stream::V4, "AAA", 0, 0.01);
    (a.share, a.price) = (0.5, 1.1);
    a.quals = vec![(at(10), 30.0), (at(20), 500.0), (at(30), 500.0)];
    let p = a.pieces(200.0, false);
    // 100 coins of the take: 30 at the first print, 70 at the second; 100 $ at the exit
    assert_eq!(p.len(), 3);
    assert!(near(p[0].freed, 30.0) && near(p[1].freed, 70.0) && near(p[2].freed, 100.0));
    assert!(near(p[0].pnl, 30.0 * 0.1 - 30.0 * 2.1 * 1.4e-4));
    assert!(near(p[2].pnl, 1.0));
    assert!(near(a.pieces(200.0, true)[2].pnl, 2.0));
}

#[test]
fn the_room_holds_only_so_much() {
    // three orders of 200 $ open at once: 500 $ takes two, 1 000 $ three
    let g = one(vec![
        lot(Stream::V4, "AAA", 0, 0.01),
        lot(Stream::V4, "BBB", 10, 0.01),
        lot(Stream::V4, "CCC", 20, 0.01),
    ]);
    assert_eq!(made(&g, "v4").1, 2);
    assert_eq!(made(&g, "v4 room=1000").1, 3);
}

#[test]
fn the_brake_halves_after_a_fall_of_four_percent() {
    // 200 $ lose 12 % = 24 $, 4.8 % of the deposit: the next order is half
    let g = one(vec![
        lot(Stream::V4, "AAA", 0, -0.12),
        lot(Stream::V4, "BBB", 5_000, 0.01),
    ]);
    assert!(near(made(&g, "v4").0, -24.0 + 1.0));
    assert!(near(made(&g, "v4 brake=off").0, -24.0 + 2.0));
    assert!(near(made(&g, "v4 marks=10,2").0, -24.0 + 2.0));
}

#[test]
fn the_sticks_are_held_apart_capped_and_live_as_long_as_the_row_says() {
    let mut slow = lot(Stream::S, "CCC", 20_000, 0.01);
    slow.fill = slow.arrive + 30;
    let g = one(vec![
        lot(Stream::V4, "AAA", 0, 0.01),
        // on version 4's coin and side while it is open
        lot(Stream::S, "AAA", 10, 0.01),
        lot(Stream::C, "BBB", 10_000, 0.01),
        slow,
    ]);
    assert_eq!(made(&g, "v4").1, 1);
    assert_eq!(made(&g, "set").1, 1);
    assert_eq!(made(&g, "d4").1, 2);
    assert_eq!(made(&g, "d4 life=40").1, 3);
    assert!(near(made(&g, "d4 life=40 caps=100").0, 2.0 + 1.0 + 1.0));
    let spec = parse("d4 life=40").unwrap();
    let kept = of(&g[0].flights[&4], &spec);
    let streams: Vec<Stream> = kept.iter().map(|l| l.stream).collect();
    assert_eq!(streams, [Stream::V4, Stream::S, Stream::S, Stream::C]);
    assert_eq!(made(&g, "d4 drop=BBB").1, 1);
}

#[test]
fn the_larger_order_goes_while_calm_and_pays_the_walk() {
    let mut a = lot(Stream::V4, "AAA", 0, 0.01);
    a.walk = Some(Walk {
        cap: 1_000.0,
        knots: vec![(200.0, -0.001), (400.0, -0.003)],
    });
    let g = one(vec![a.clone()]);
    // 400 $ at 1 % less the walk's extra 0.2 % of the order
    assert!(near(made(&g, "v4 big=2").0, 4.0 - 0.8));
    assert!(near(made(&g, "v4 big=2 bigmax=300").0, 3.0 - 0.3));
    let (size, _) = a.larger(2.0, 300.0, false);
    assert!(near(size, 300.0));
    a.walk = None;
    assert!(near(a.larger(2.0, 500.0, false).0, 200.0));
    assert_eq!(level(1.5), 150);
}

#[test]
fn the_stresses_miss_what_they_say() {
    let lots: Vec<Lot> = (0..4)
        .map(|i| lot(Stream::V4, &format!("C{i}"), i64::from(i) * 5_000, 0.01))
        .collect();
    let g = one(lots);
    assert_eq!(made(&g, "v4 first=1").1, 0);
    let spec = parse("v4 missed=50").unwrap();
    let sets = g[0].candidates(&spec).unwrap();
    assert!(sets.len() == 200 && sets.iter().all(|s| s.len() == 2));
}

#[test]
fn a_row_is_read_from_its_words() {
    let s = parse("f, still 250: f caps=500,250 road=life:0.6 coin=4,-8 stop=now").unwrap();
    assert_eq!(s.name, "f, still 250 [send]");
    assert!(s.s && s.c && s.market && near(s.room, 1_000.0) && s.big == Some(2.0));
    assert_eq!(
        (s.road, s.coin),
        (Road::Life(0.6), Some((14_400_000, -8.0)))
    );
    assert_eq!(
        parse("v4 road=life:1.5").unwrap().name,
        "v4 road=life:1.5 [send]"
    );
    assert_eq!(parse("d4: d4 judge=fill").unwrap().name, "d4 [fill]");
    assert_eq!(file("# rows\nd4\n\nf under=2 # why\n").unwrap().len(), 2);
    assert!(parse("d4 nothing=1").is_err() && parse("g").is_err());
}

#[test]
fn a_row_has_its_months_sides_and_worst_lots() {
    let mut b = lot(Stream::V4, "BBB", 40 * DAY_MS, -0.05);
    b.sd = -1;
    let g = one(vec![lot(Stream::V4, "AAA", 0, 0.01), b]);
    assert_eq!((month(at(0)), month(at(40 * DAY_MS))), (202_602, 202_603));
    let spec = parse("v4").unwrap();
    let r = read(&g[0], &spec, 2).unwrap();
    let [all, long, short] = r.measure.sides;
    assert!(near(all.usd, -2.0) && near(long.usd, 0.5) && near(short.usd, -2.5));
    assert!(near(all.fall, 2.5) && near(all.won, 50.0) && near(all.reward, 0.2));
    assert_eq!(r.measure.months[0].len(), 2);
    assert_eq!(r.measure.worst[0].coin, "BBB");
    assert!(r.bad[0] > 0.0);
    let text = table(&g, &[spec], 2, false).unwrap();
    assert!(text.contains("month\t2026-02-01_2026-07-31\tv4 [send]\tshort\t202603\t"));
    let (lines, met) = gate(&g, 2).unwrap();
    assert!(!met && lines.contains("MISS"));
}

#[test]
fn ranges_joined_hold_one_deposit_and_one_brake_and_skip_the_days_between() {
    let range = |name: &str, first: i64, lots: Vec<Lot>| Table {
        ground: name.to_owned(),
        first,
        days: 30,
        flight: 4,
        lots,
        books: true,
    };
    let day = |mut l: Lot, days: i64| {
        let ms = days * DAY_MS;
        (l.send, l.arrive, l.fill) = (l.send + ms, l.arrive + ms, l.fill + ms);
        (l.limit.t, l.market.t) = (l.limit.t + ms, l.market.t + ms);
        l
    };
    // the loss of the first range halves the first order of the second, 40 days later
    let grounds = Ground::of(vec![
        range(
            "2026-02-01_2026-03-02",
            FIRST,
            vec![lot(Stream::V4, "AAA", 0, -0.12)],
        ),
        range(
            "2026-03-13_2026-04-11",
            FIRST + 40,
            vec![day(lot(Stream::V4, "BBB", 0, 0.01), 40)],
        ),
    ])
    .unwrap();
    let g = vec![Ground::join(grounds).unwrap()];
    assert_eq!(g[0].name, "2026-02-01_2026-04-11 one deposit");
    assert_eq!(g[0].days, 60);
    assert_eq!(g[0].day(at(40 * DAY_MS)), 30);
    assert_eq!(g[0].gap(at(40 * DAY_MS)), 10 * DAY_MS);
    assert_eq!(g[0].gap(at(0)), 0);
    assert!(near(made(&g, "v4").0, -24.0 + 1.0));
}

/// A row the program must refuse, with the words of its error: the values a table does not hold must not come back as numbers.
macro_rules! refused {
    ($($name:ident: $row:expr => $said:expr;)*) => {$(
        #[test]
        fn $name() {
            let e = format!("{:#}", parse($row).unwrap_err());
            assert!(e.contains($said), "{e}");
        }
    )*};
}

refused! {
    big_over_the_tables: "f big=8" => "big= takes";
    big_under_zero: "f big=-2" => "big= takes";
    big_between_steps: "f big=1.005" => "big= takes";
    life_under_zero: "f life=-5" => "life= takes";
    life_over_the_tables: "f life=61" => "life= takes";
    first_over_the_lives: "f first=100" => "first= takes";
    first_under_zero: "f first=-1" => "first= takes";
    missed_over_all: "f missed=150" => "missed= takes";
    missed_not_a_number: "f missed=nan" => "missed= takes";
    missed_as_in_life: "f missed=50 road=life:0.6" => "missed= goes";
    caps_not_a_number: "f caps=nan" => "caps=$";
    caps_of_zero: "f caps=300,0" => "caps=$";
    room_under_zero: "f room=-500" => "room= takes";
    room_infinite: "f room=inf" => "room= takes";
    bigmax_of_zero: "f bigmax=0" => "bigmax= takes";
    under_of_zero: "f under=0" => "under= takes";
    under_without_a_brake: "f brake=off under=100" => "brake=off has no fall";
    larger_order_without_a_brake: "f brake=off" => "brake=off has no fall";
    under_without_a_larger_order: "d4 under=2" => "under= and bigmax=";
    marks_beside_no_brake: "d4 brake=off marks=4,2" => "marks= and brake=off";
    marks_off_above_on: "d4 marks=2,4" => "marks=half_on";
    marks_under_zero: "d4 marks=4,-2" => "marks=half_on";
    marks_quarter_under_half: "d4 marks=4,2,3,2" => "marks=half_on";
    coin_of_no_hours: "d4 coin=0,-8" => "coin=off";
    coin_over_zero: "d4 coin=4,8" => "coin=off";
    road_of_no_table: "f road=5" => "road=3|4|6|8";
    road_way_under_zero: "f road=life:-1" => "road=3|4|6|8";
    road_way_not_a_number: "f road=life:nan" => "road=3|4|6|8";
    drop_of_nothing: "f drop=" => "drop=COIN";
    life_without_sticks: "v4 life=40" => "life= and caps= are the sticks";
    caps_without_sticks: "caps=300" => "life= and caps= are the sticks";
    a_presets_name_without_it: "f: caps=300" => "a preset's name";
    a_presets_name_over_another: "F: v4" => "a preset's name";
    a_presets_name_alone: "d4:" => "a preset's name";
    a_longer_name_without_its_preset: "f, wide: big=2" => "write `f, wide: f ...`";
    a_longer_name_over_another_preset: "D4 40: f life=40" => "a preset's name";
    judge_at_another_moment: "v4 judge=exit" => "judge=send|fill";
    apart_without_sticks: "v4 apart=off" => "apart= is the sticks";
    a_key_given_twice: "f life=30 life=40" => "life= is given twice";
    a_still_cap_without_still_sticks: "set caps=300,250" => "cap of the still sticks";
}

#[test]
fn a_coin_no_table_holds() {
    let g = one(vec![lot(Stream::V4, "TACUSDT", 0, 0.01)]);
    let e = table(&g, &[parse("v4 drop=TACUSD").unwrap()], 1, false).unwrap_err();
    assert!(e.to_string().contains("drop=TACUSD: no table"), "{e}");
    assert!(table(&g, &[parse("v4 drop=TACUSDT").unwrap()], 1, false).is_ok());
}

#[test]
fn the_edges_of_what_a_key_takes() {
    for row in [
        "f: f caps=300",
        "f, wide: f big=2",
        "fast: caps=300 streams=v4,s",
        "set caps=300",
        "f life=60 first=60 big=4 bigmax=none",
        "f life=1 first=0 big=0.01 under=100 missed=100",
        "d4 brake=off",
        "f brake=off big=off",
        "d4 marks=4,4 coin=1,0 room=none road=life:0",
    ] {
        assert!(parse(row).is_ok(), "{row}");
    }
}

#[test]
fn a_cut_day_is_left_out_by_the_fill_and_a_false_day_is_refused() {
    // 2 February 2026 is FIRST; the second lot is filled a day later
    let day = DAY_MS;
    let g = one(vec![
        lot(Stream::V4, "AAA", 0, 0.01),
        lot(Stream::V4, "BBB", day, 0.02),
    ]);
    assert_eq!(made(&g, "v4").1, 2);
    assert_eq!(made(&g, "v4 cut=2026-02-03").1, 1);
    assert_eq!(made(&g, "v4 cut=2026-02-02,2026-02-03").1, 0);
    assert_eq!(parse("v4 cut=1970-01-02").unwrap().cut, vec![1]);
    assert_eq!(parse("v4 cut=2025-10-10").unwrap().cut, vec![20_371]);
    assert!(parse("v4 cut=2025-02-29").is_err());
    assert!(parse("v4 cut=2025-10").is_err());
}

#[test]
fn the_marks_say_their_words() {
    assert_eq!(word(8_621.0, 4_362.0, 7.17), Word::Near);
    assert_eq!(word(8_724.0, 4_362.0, 7.17), Word::Twice);
    assert_eq!(word(5_300.0, 4_000.0, 11.0), Word::Keep);
    assert_eq!(word(5_300.0, 4_000.0, 11.01), Word::No);
    assert_eq!(word(4_399.0, 4_000.0, 7.0), Word::No);
    // x 1.15: neither no nor keep
    assert_eq!(word(4_600.0, 4_000.0, 7.0), Word::Between);
    // x 1.5, but only 200 $ over
    assert_eq!(word(600.0, 400.0, 7.0), Word::Between);
    // a base under 300 $ has no ratio, and no near or twice
    assert_eq!(word(100.0, 200.0, 7.0), Word::No);
    assert_eq!(word(-100.0, -500.0, 7.0), Word::No);
    assert_eq!(word(700.0, -100.0, 7.0), Word::Keep);
    assert_eq!(word(700.0, 100.0, 7.0), Word::Keep);
    assert_eq!(word(400.0, 200.0, 7.0), Word::Between);
    assert_eq!(word(700.0, 100.0, 11.01), Word::No);
    assert_eq!(cause(4_399.0, 4_000.0, 7.0), "under version 4 x 1.1");
    assert_eq!(cause(9_000.0, 4_000.0, 11.2), "fall over 11 %");
    // October: the weaker word, and one that does not hold is «too few days»
    assert_eq!(both(Word::Twice, Word::Keep), Word::Keep);
    assert_eq!(both(Word::Keep, Word::Between), Word::Between);
    assert_eq!(both(Word::No, Word::Twice), Word::No);
    assert_eq!(both(Word::Between, Word::No), Word::Between);
    // two readings of the tables: both keep or better, both no, else too few days
    assert_eq!(join(Word::Near, Word::Keep), Word::Keep);
    assert_eq!(join(Word::No, Word::No), Word::No);
    assert_eq!(join(Word::Keep, Word::No), Word::Between);
    assert_eq!(join(Word::No, Word::Keep), Word::Between);
    assert_eq!(join(Word::No, Word::Between), Word::Between);
}

#[test]
fn the_sentence_after_a_word_parts_a_small_fall_from_the_reward() {
    let at = |fall: f64, bad: f64, reward: f64| Sides {
        fall,
        bad,
        reward,
        base_reward: 1.87,
        ..Sides::default()
    };
    let say = |v: &[(&str, Sides)]| {
        let v: Vec<(String, Sides)> = v.iter().map(|x| (x.0.to_owned(), x.1)).collect();
        after(&v)
    };
    let small = say(&[("a", at(6.73, 7.24, 1.64))]);
    assert!(
        small.starts_with("more $ at a small fall, risk / reward 1.64 against version 4's 1.87"),
        "{small}"
    );
    let small = say(&[("a", at(2.0, 2.0, 1.7))]);
    assert!(small.starts_with("more $ at a small fall"), "{small}");
    // the reading that missed by most is named, not the first one
    let large = say(&[("a", at(2.0, 2.0, 1.9)), ("b", at(9.0, 7.0, 1.64))]);
    assert!(
        large.starts_with("more $, the fall is not small: fall over 8.5 % on b; fall 9.00"),
        "{large}"
    );
    assert!(say(&[("a", at(8.6, 7.0, 2.0))]).starts_with("more $, the fall is not small"));
    let bad = say(&[("a", at(8.5, 9.01, 2.0))]);
    assert!(bad.contains("bad case over 9 % on a"), "{bad}");
    let pass = say(&[("a", at(8.5, 9.0, 1.8)), ("b", at(2.0, 2.0, 2.5))]);
    assert!(pass.starts_with("a pass: fall 8.50"), "{pass}");
}

#[test]
fn a_word_holds_over_every_reading_it_is_made_of() {
    // the stick is all the row has over version 4; it was sent with no picture of the book
    let mut stick = lot(Stream::C, "BBB", 10_000, 2.0);
    stick.book = false;
    let g = one(vec![lot(Stream::V4, "AAA", 0, 0.5), stick]);
    let specs = [parse("C: d4").unwrap(), parse("four: v4").unwrap()];
    let pair = [Pairing::parse("C [send]|four [send]").unwrap()];
    let out = marks(&g, None, &specs, &pair, 1).unwrap();
    // with every lot 125 $ against version 4's 25 $, a base under 300 $ and 100 $ over: too few; without the stick: no
    assert!(
        out.contains("\tall lots\tC [send]\tfour [send]\tusd 125.0\tbase 25.0"),
        "{out}"
    );
    assert!(
        out.contains("\tpictured\tC [send]\tfour [send]\tusd 25.0\tbase 25.0"),
        "{out}"
    );
    assert!(
        out.contains("word\t2026-02-01_2026-07-31\tC [send]\ttoo few days\n"),
        "{out}"
    );
}

/// A lot that leaves at `out` ms.
fn until(mut l: Lot, out: i64) -> Lot {
    (l.limit.t, l.market.t) = (at(out), at(out));
    l
}

#[test]
fn a_stick_stopped_out_between_the_send_and_the_fill_still_refuses() {
    // the stick is open when version 4's order is sent at 100 and gone by its fill at 105
    let g = one(vec![
        until(lot(Stream::S, "AAA", 0, -0.02), 102),
        lot(Stream::V4, "AAA", 100, 0.01),
    ]);
    assert_eq!(made(&g, "set").1, 1);
    assert_eq!(made(&g, "set judge=fill").1, 2);
    // the other rule a robot can keep: version 4 goes beside its coin's stick
    assert_eq!(made(&g, "set apart=off").1, 2);
}

#[test]
fn the_room_is_judged_at_the_send() {
    // full at the send of the third order, free at its fill
    let g = one(vec![
        until(lot(Stream::V4, "AAA", 0, 0.01), 102),
        lot(Stream::V4, "BBB", 10, 0.01),
        lot(Stream::V4, "CCC", 100, 0.01),
    ]);
    assert_eq!(made(&g, "v4 room=400").1, 2);
    assert_eq!(made(&g, "v4 room=400 judge=fill").1, 3);
}

#[test]
fn an_order_once_sent_is_not_taken_back() {
    // sent first and filled last: it holds the room from its send
    let mut slow = lot(Stream::V4, "AAA", 100, 0.01);
    slow.fill = at(130);
    let fast = lot(Stream::V4, "BBB", 101, 0.02);
    let g = one(vec![slow.clone(), fast]);
    assert!(near(made(&g, "v4 room=200").0, 2.0));
    assert!(near(made(&g, "v4 room=200 judge=fill").0, 4.0));
    // and the coin's stick sent and filled in between does not take its place
    let mut early = lot(Stream::S, "AAA", 101, 0.02);
    early.fill = at(106);
    let g = one(vec![slow, early]);
    assert!(near(made(&g, "set").0, 2.0));
    assert!(near(made(&g, "set judge=fill").0, 4.0));
}

#[test]
fn orders_of_one_ms_go_version_4_first() {
    let g = one(vec![
        lot(Stream::S, "AAA", 0, 0.02),
        lot(Stream::V4, "AAA", 0, 0.01),
    ]);
    assert!(near(made(&g, "set").0, 2.0));
}

#[test]
fn the_extra_measures_of_a_row() {
    // twelve sticks a minute apart and more, the last two lose
    let lots: Vec<Lot> = (0..12)
        .map(|i| {
            let net = if i < 10 { 0.01 } else { -0.005 };
            let coin = if i == 0 { "AAA" } else { "BBB" };
            lot(Stream::V4, coin, i * 100_000, net)
        })
        .collect();
    let g = one(lots);
    let spec = parse("v4").unwrap();
    let set = g[0].candidates(&spec).unwrap();
    let x = extra(&[book(&g[0], &spec, &set[0], &[])], &room(&spec));
    // one grid holds all, the four are averaged
    assert_eq!(x.losing_run, 2);
    assert!(near(x.without_ten_sticks, -0.5) && near(x.without_best_coin, 0.5));
    assert!(near(x.most_out, 200.0));
}

#[test]
fn a_row_beside_version_4_names_why_a_lot_was_left() {
    // a stick holds AAA long while version 4 sends on it; two sticks of 200 $ leave no room of 500 $ for CCC
    let mut a = lot(Stream::S, "AAA", 0, 0.01);
    a.limit.t = at(60_000);
    let mut b = lot(Stream::S, "BBB", 10, 0.01);
    b.limit.t = at(60_000);
    let g = one(vec![
        a,
        b,
        lot(Stream::V4, "AAA", 100, 0.02),
        lot(Stream::V4, "CCC", 200, 0.03),
    ]);
    let g = &g[0];
    let books: Vec<_> = ["v4", "set"]
        .iter()
        .map(|r| {
            let spec = parse(r).unwrap();
            let set = g.candidates(&spec).unwrap();
            (book(g, &spec, &set[0], &[]), room(&spec))
        })
        .collect();
    let months = against(&books[0].0, &books[0].1, &books[1].0, &books[1].1);
    let x = months.values().next().unwrap();
    assert!(near(x.base, (4.0 + 6.0) / 4.0));
    assert!(near(x.coin, 4.0 / 4.0));
    assert!(near(x.full, 6.0 / 4.0));
    assert!(near(x.sticks, 4.0 / 4.0));
    assert!(near(
        x.row,
        x.base - x.coin - x.full + x.resized + x.gained + x.sticks
    ));
}

/// A long order of 200 $ sent at `ms` and not filled: the engine takes it away 3 s later.
fn sent(stream: Stream, coin: &str, ms: i64) -> Sent {
    Sent {
        stream,
        grid: 0,
        coin: coin.to_owned(),
        sd: 1,
        send: at(ms),
        arrive: at(ms + 4),
        gone: at(ms + 3_000),
        filled: false,
        line: false,
        size: 200.0,
    }
}

fn with_sent(lots: Vec<Lot>, orders: Vec<Sent>) -> Vec<Ground> {
    let mut g = one(lots);
    let sends = Sends {
        ground: "2026-02-01_2026-07-31".to_owned(),
        flight: 4,
        orders,
    };
    let back = Sends::parse(BufReader::new(sends.text().as_bytes())).unwrap();
    assert_eq!(back, sends);
    Ground::with_sends(&mut g, vec![back]).unwrap();
    g
}

/// [`made`] with the unfilled orders in, and what they met.
fn made_resting(g: &[Ground], row: &str) -> (f64, usize, Rests) {
    let spec = parse(row).unwrap();
    let g = &g[0];
    let set = g.candidates(&spec).unwrap();
    let rest = g.unfilled(&spec, &set[0]).unwrap();
    let b = book(g, &spec, &set[0], &rest);
    let v = trades(&b, &room(&spec));
    (
        v.iter().map(|t| t.pnl).sum(),
        v.len(),
        rests(&b, &room(&spec)),
    )
}

#[test]
fn an_unfilled_order_holds_its_room_until_it_is_gone() {
    // two unfilled orders of 200 $ rest; 500 $ has no room for a third until 1 s and the cancel's way after their arrival
    let orders = vec![sent(Stream::V4, "AAA", 0), sent(Stream::V4, "BBB", 10)];
    let lot_at = |ms| with_sent(vec![lot(Stream::V4, "CCC", ms, 0.01)], orders.clone());
    let (_, n, x) = made_resting(&lot_at(100), "v4 resting=on");
    assert_eq!(n, 0);
    assert!(near(x.full[0], 0.25) && near(x.full[1], 0.0));
    assert_eq!(made(&lot_at(100), "v4").1, 1);
    // on a list coin the order is gone 1 s after it arrived, and the cancel takes 4 ms
    assert_eq!(made_resting(&lot_at(1_007), "v4 resting=on").1, 0);
    assert_eq!(made_resting(&lot_at(1_018), "v4 resting=on").1, 1);
    // however long its wave lived
    let long = orders
        .iter()
        .map(|o| Sent {
            gone: o.arrive + 5_000,
            ..o.clone()
        })
        .collect();
    let g = with_sent(vec![lot(Stream::V4, "CCC", 1_018, 0.01)], long);
    assert_eq!(made_resting(&g, "v4 resting=on").1, 1);
    // on a still coin it stands to the end of its wave
    let still: Vec<Sent> = orders
        .iter()
        .map(|o| Sent {
            line: true,
            ..o.clone()
        })
        .collect();
    let g = with_sent(vec![lot(Stream::V4, "CCC", 2_000, 0.01)], still);
    assert_eq!(made_resting(&g, "v4 resting=on").1, 0);
    // an unfilled stick: its life and the cancel's way
    let sticks = vec![sent(Stream::S, "AAA", 0), sent(Stream::S, "BBB", 0)];
    let g = |ms| with_sent(vec![lot(Stream::V4, "CCC", ms, 0.01)], sticks.clone());
    assert_eq!(made_resting(&g(47), "set life=40 resting=on").1, 0);
    assert_eq!(made_resting(&g(49), "set life=40 resting=on").1, 1);
    // version 4 alone sends no stick
    assert_eq!(made_resting(&g(10), "v4 resting=on").1, 1);
}

#[test]
fn what_a_row_leaves_out_holds_no_room_either() {
    // AAA and BBB fill and leave a minute later: 400 of 500 $ are held, and CCC has no room
    let held = |coin, ms| {
        let mut l = lot(Stream::V4, coin, ms, 0.01);
        l.limit.t = at(60_000);
        l
    };
    let filled = |coin, ms| Sent {
        filled: true,
        ..sent(Stream::V4, coin, ms)
    };
    let mut dark = held("BBB", 10);
    dark.book = false;
    let g = with_sent(
        vec![held("AAA", 0), dark, lot(Stream::V4, "CCC", 20, 0.01)],
        vec![filled("AAA", 0), filled("BBB", 10), filled("CCC", 20)],
    );
    assert_eq!(made_resting(&g, "v4 resting=on").1, 2);
    // BBB's lot has no picture of the book: it is left out, and its order does not come back as an unfilled one
    let (_, n, x) = made_resting(&g, "v4 resting=on blind=drop");
    assert_eq!((n, x.full), (2, [0.0, 0.0]));
    // cut=: the day's lots are gone with their orders, and the never-filled order sent on that day too
    let day = 86_400_000;
    let mut late = held("EEE", day + 20);
    late.limit.t = at(day + 60_000);
    let g = with_sent(
        vec![held("AAA", 0), held("BBB", 10), late],
        vec![
            filled("AAA", 0),
            filled("BBB", 10),
            sent(Stream::V4, "CCC", 20),
            sent(Stream::V4, "DDD", day),
            filled("EEE", day + 20),
        ],
    );
    let spec = parse("v4 resting=on cut=2026-02-02").unwrap();
    let set = g[0].candidates(&spec).unwrap();
    let rest = g[0].unfilled(&spec, &set[0]).unwrap();
    let coins: Vec<&str> = rest.iter().map(|l| l.coin.as_str()).collect();
    assert_eq!((set[0].len(), coins), (1, vec!["DDD"]));
}

#[test]
fn a_version_4_signal_meets_a_resting_stick() {
    // a stick on AAA rests from 0 to its fill at 30 ms; version 4 signals on AAA at 10 ms
    let mut stick = lot(Stream::S, "AAA", 0, 0.05);
    stick.fill = at(30);
    let g = with_sent(
        vec![stick.clone(), lot(Stream::V4, "AAA", 10, 0.01)],
        Vec::new(),
    );
    let (usd, n, x) = made_resting(&g, "set life=40 resting=on");
    assert_eq!((n, x.coin[0] > 0.0, x.cancelled), (1, true, 0.0));
    assert!(near(usd, 10.0) && near(x.meets, 0.25));
    // cancelled: the stick's lot is gone, version 4 goes
    let (usd, n, x) = made_resting(&g, "set life=40 resting=on rests=cancel");
    assert_eq!(n, 1);
    assert!(near(usd, 2.0) && near(x.cancelled, 0.25));
    // the stick fills within the cancel's way: it fills all the same and version 4 is refused
    stick.fill = at(14);
    let g = with_sent(vec![stick, lot(Stream::V4, "AAA", 10, 0.01)], Vec::new());
    let (usd, n, x) = made_resting(&g, "set life=40 resting=on rests=cancel");
    assert_eq!((n, x.cancelled), (1, 0.0));
    assert!(near(usd, 10.0));
    // a stick that never fills is cancelled too, and frees its coin
    let g = with_sent(
        vec![lot(Stream::V4, "AAA", 10, 0.01)],
        vec![sent(Stream::S, "AAA", 0)],
    );
    assert_eq!(made_resting(&g, "set life=40 resting=on").1, 0);
    assert_eq!(made_resting(&g, "set life=40 resting=on rests=cancel").1, 1);
}

#[test]
fn a_cancelled_sticks_dollars_stay_until_the_cancel_has_arrived() {
    // 200 $ of another coin and 200 $ of the resting stick: version 4's 200 $ do not fit 500 $, and nothing is cancelled
    let mut other = lot(Stream::V4, "BBB", 0, 0.01);
    other.limit.t = at(60_000);
    let mut stick = lot(Stream::S, "AAA", 1, 0.05);
    stick.fill = at(40);
    let g = with_sent(
        vec![other, stick, lot(Stream::V4, "AAA", 10, 0.01)],
        Vec::new(),
    );
    let (_, n, x) = made_resting(&g, "set life=40 resting=on rests=cancel");
    assert_eq!((n, x.cancelled), (2, 0.0));
    assert!(near(x.full[0], 0.25));
}

#[test]
fn resting_off_reads_as_without_the_sent_orders() {
    let lots = vec![
        lot(Stream::V4, "AAA", 0, 0.01),
        lot(Stream::S, "BBB", 10, -0.01),
    ];
    let spec = parse("set").unwrap();
    let plain = table(&one(lots.clone()), std::slice::from_ref(&spec), 1, true).unwrap();
    let g = with_sent(lots, vec![sent(Stream::V4, "CCC", 0)]);
    let with = table(&g, std::slice::from_ref(&spec), 1, true).unwrap();
    assert_eq!(plain, with);
}

#[test]
fn the_resting_keys_say_what_they_need() {
    assert!(parse("set rests=cancel").is_err());
    assert!(parse("set resting=on judge=fill").is_err());
    assert!(parse("set resting=on missed=50").is_err());
    assert!(parse("set resting=on road=life:0.6").is_err());
    assert!(parse("set resting=on apart=off").is_err());
    assert!(parse("set resting=on rests=cancel").is_ok());
    let g = one(vec![lot(Stream::V4, "AAA", 0, 0.01)]);
    let spec = parse("v4 resting=on").unwrap();
    assert!(table(&g, std::slice::from_ref(&spec), 1, false).is_err());
}

#[test]
fn the_sent_orders_are_checked_against_the_lots() {
    let a = lot(Stream::V4, "AAA", 0, 0.01);
    let order = Sent {
        gone: a.fill,
        filled: true,
        ..sent(Stream::V4, "AAA", 0)
    };
    let (_, met) = check_sends(&with_sent(vec![a.clone()], vec![order.clone()]));
    assert!(met);
    // a lot without its order, a fill at another moment, a filled order without its lot: each is named
    let (_, met) = check_sends(&with_sent(
        vec![a.clone()],
        vec![sent(Stream::V4, "BBB", 0)],
    ));
    assert!(!met);
    let late = Sent {
        gone: a.fill + 1,
        ..order.clone()
    };
    assert!(!check_sends(&with_sent(vec![a.clone()], vec![late])).1);
    let extra_order = Sent {
        coin: "CCC".to_owned(),
        ..order.clone()
    };
    assert!(
        !check_sends(&with_sent(
            vec![a.clone()],
            vec![order.clone(), extra_order]
        ))
        .1
    );
    // version 4 on a list coin filled after its 1 s life is a sent order and no lot; on a still coin it is one
    let late_fill = |line| Sent {
        coin: "CCC".to_owned(),
        gone: order.arrive + 5_000,
        line,
        ..order.clone()
    };
    let list = vec![order.clone(), late_fill(false)];
    assert!(check_sends(&with_sent(vec![a.clone()], list)).1);
    let still = vec![order.clone(), late_fill(true)];
    assert!(!check_sends(&with_sent(vec![a], still)).1);
}

/// The same ground with these blows: (stream, coin, send ms, blow %).
fn with_blows(mut g: Vec<Ground>, list: &[(Stream, &str, i64, f64)]) -> Vec<Ground> {
    let blows = list
        .iter()
        .map(|&(s, coin, ms, blow)| (blows::key(&lot(s, coin, ms, 0.0)), blow))
        .collect();
    g[0].blows = Arc::new(blows);
    g
}

#[test]
fn version_4_beside_a_stick_is_cut_to_the_room_left() {
    let g = one(vec![
        lot(Stream::S, "AAA", 0, 0.0),
        lot(Stream::V4, "AAA", 100, 0.01),
    ]);
    // without the key the coin is the stick's
    assert_eq!(made(&g, "set life=40").1, 1);
    let (usd, n) = made(&g, "set life=40 room=500 beside=room");
    assert!(n == 2 && near(usd, 2.0));
    let (usd, n) = made(&g, "set life=40 room=300 beside=room");
    assert!(n == 2 && near(usd, 1.0));
    // the smallest order is 5 $
    let (usd, n) = made(&g, "set life=40 room=205 beside=room");
    assert!(n == 2 && near(usd, 0.05));
    assert_eq!(made(&g, "set life=40 room=204 beside=room").1, 1);
}

#[test]
fn the_pair_risks_no_more_than_version_4_alone() {
    let lots = vec![
        lot(Stream::S, "AAA", 0, 0.0),
        lot(Stream::V4, "AAA", 100, 0.01),
    ];
    let row = "set life=40 room=1000 beside=pair";
    let of = |stick: f64, own: f64| {
        let g = with_blows(
            one(lots.clone()),
            &[(Stream::S, "AAA", 0, stick), (Stream::V4, "AAA", 100, own)],
        );
        made(&g, row)
    };
    // 200 $ at a stop of 2 % alone; the stick holds 200 $ at 1 %, which leaves 100 $
    let (usd, n) = of(4.0, 8.0);
    assert!(n == 2 && near(usd, 1.0));
    // a stick of the same stop leaves nothing
    assert_eq!(of(8.0, 8.0).1, 1);
    // a stop is at most 5 %: (200 * 5 - 200 * 1) / 5 = 160 $
    let (usd, n) = of(4.0, 40.0);
    assert!(n == 2 && near(usd, 1.6));
}

#[test]
fn a_stick_and_version_4_on_one_coin_are_two_lots_counted_apart() {
    let mut other_side = lot(Stream::V4, "AAA", 400, 0.01);
    other_side.sd = -1;
    let g = one(vec![
        lot(Stream::S, "AAA", 0, 0.0),
        lot(Stream::V4, "AAA", 100, 0.01),
        lot(Stream::S, "AAA", 200, 0.01),
        lot(Stream::V4, "AAA", 300, 0.01),
        other_side,
    ]);
    // a second stick is refused while either is out; every version 4 order beside the stick is cut; the other side is not beside
    let (usd, n) = made(&g, "set life=40 room=600 beside=room");
    assert!(n == 3 && near(usd, 2.0 + 2.0));
    let (usd, n) = made(&g, "set life=40 room=500 beside=room");
    assert!(n == 3 && near(usd, 2.0 + 1.0));
    let (usd, n) = made(&g, "set life=40 room=1000 beside=room");
    assert!(n == 4 && near(usd, 6.0));
}

#[test]
fn version_4_goes_beside_a_resting_stick_and_both_hold_the_room() {
    // a stick of 200 $ that never fills rests from 0 to 40 ms and the cancel's way
    let g = with_sent(
        vec![lot(Stream::V4, "AAA", 10, 0.01)],
        vec![sent(Stream::S, "AAA", 0)],
    );
    assert_eq!(made_resting(&g, "set life=40 resting=on").1, 0);
    let g = with_blows(g, &[]);
    let (usd, n, _) = made_resting(&g, "set life=40 room=300 resting=on beside=room");
    assert!(n == 1 && near(usd, 1.0));
}

#[test]
fn an_added_lot_says_what_the_stick_was_doing() {
    let held = |stick: Lot, own: Lot, stop_of: f64| {
        let g = with_blows(
            one(vec![stick, own]),
            &[(Stream::S, "AAA", 0, stop_of * 4.0)],
        );
        let spec = parse("set life=40 beside=room").unwrap();
        let set = g[0].candidates(&spec).unwrap();
        let b = book(&g[0], &spec, &set[0], &[]);
        let v = trades(&b, &room(&spec));
        v.iter()
            .filter_map(|t| t.beside.map(|a| a.held))
            .collect::<Vec<_>>()
    };
    let stick = lot(Stream::S, "AAA", 0, 0.0);
    let mut own = lot(Stream::V4, "AAA", 100, 0.01);
    assert_eq!(held(stick.clone(), own.clone(), 1.0), [Held::Open]);
    // version 4's price 2 % under the stick's, past its stop of 1 %
    own.p_in = 0.98;
    assert_eq!(held(stick.clone(), own, 1.0), [Held::Fired]);
    let early = lot(Stream::V4, "AAA", 2, 0.01);
    assert_eq!(held(stick, early, 1.0), [Held::Resting]);
}

#[test]
fn beside_is_read_at_the_send_only_and_its_blows_are_the_lists() {
    assert!(parse("set beside=room judge=fill").is_err());
    assert!(parse("set beside=room apart=off").is_err());
    assert!(parse("set resting=on rests=cancel beside=room").is_err());
    assert!(parse("f beside=room").is_err());
    let g = one(vec![lot(Stream::V4, "AAA", 0, 0.01)]);
    // the pair is sized by the blows and stops without them; the room left is not
    let spec = [parse("set beside=pair").unwrap()];
    assert!(table(&g, &spec, 1, false).is_err());
    let spec = [parse("set beside=room").unwrap()];
    assert!(table(&g, &spec, 1, false).is_ok());
    let list = "cell\tcoin\tsd\tt_bounce_ms\tgone\tblow_pct\n\
8504\tAAA\t1\t7\tfilled\t12.5\n8704\tAAA\t1\t7\tnot sent\t4\n1504\tAAA\t1\t8\tfilled\t9\n8703\tBBB\t-1\t9\tgone\t4\n";
    let mut got = blows::Blows::new();
    blows::add(BufReader::new(list.as_bytes()), 250, &mut got).unwrap();
    assert_eq!(got.len(), 2);
    assert!(near(got[&(false, 250, "AAA".to_owned(), 1, 7)], 12.5));
    assert!(near(got[&(true, 250, "BBB".to_owned(), -1, 9)], 4.0));
}

#[test]
fn the_rows_say_what_went_beside_a_stick_and_what_was_known_at_its_send() {
    let g = with_blows(
        one(vec![
            lot(Stream::S, "AAA", 0, -0.01),
            lot(Stream::V4, "AAA", 100, 0.01),
        ]),
        &[(Stream::S, "AAA", 0, 4.2), (Stream::V4, "AAA", 100, 6.0)],
    );
    let spec = [parse("set life=40 beside=room").unwrap()];
    let text = table(&g, &spec, 1, true).unwrap();
    let cells = |kind: &str| {
        text.lines()
            .find(|l| l.split('\t').next() == Some(kind))
            .map(|l| l.split('\t').skip(3).collect::<Vec<_>>().join(" "))
    };
    // one grid of the four holds the lots: a quarter of each
    assert_eq!(cells("beside").as_deref(), Some("0.2 0.5 0.0 0.5"));
    assert_eq!(
        cells("beside-sent").as_deref(),
        Some("list 4-4.5 0.2 0.2 -0.5 0.0")
    );
}

#[test]
fn the_ten_best_added_sticks_are_of_the_same_quarter_as_the_sum() {
    let coins = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"];
    let mut lots = Vec::new();
    for (ms, coin) in (0..).step_by(2_000).zip(coins) {
        lots.push(lot(Stream::S, coin, ms, 0.0));
        lots.push(lot(Stream::V4, coin, ms + 100, 0.01));
    }
    let spec = [parse("set life=40 beside=room").unwrap()];
    let text = table(&one(lots), &spec, 1, true).unwrap();
    let line = text.lines().find(|l| l.starts_with("beside\t")).unwrap();
    // eleven added lots of 2 $ on one grid of the four: 5.5 $, the ten best 5 $
    assert!(line.ends_with("\t2.8\t5.5\t0.0\t5.0"), "{line}");
}

#[test]
fn a_busy_minute_takes_the_slow_lot_or_loses_its_winners() {
    let table = |flight, lots| Table {
        ground: "2026-02-01_2026-07-31".to_owned(),
        first: FIRST,
        days: 30,
        flight,
        lots,
        books: true,
    };
    // two coins send in the first minute, one in the third
    let fast = vec![
        lot(Stream::V4, "AAA", 0, 0.01),
        lot(Stream::V4, "BBB", 2_000, -0.01),
        lot(Stream::V4, "CCC", 150_000, 0.01),
    ];
    let slow = vec![
        lot(Stream::V4, "AAA", 0, 0.002),
        lot(Stream::V4, "BBB", 2_000, -0.02),
        lot(Stream::V4, "CCC", 150_000, -0.03),
    ];
    let g = Ground::of(vec![table(4, fast), table(8, slow)]).unwrap();
    // 200 $ a lot
    let (all, n) = made(&g, "v4 brake=off");
    assert!(near(all, 2.0) && n == 3);
    // the first minute's two at 8 ms, the third minute's at 4 ms
    let (at_8, n) = made(&g, "v4 brake=off busy=2:8");
    assert!(near(at_8, 0.4 - 4.0 + 2.0) && n == 3);
    // its winner gone, its loser kept
    let (won, n) = made(&g, "v4 brake=off busy=2:won");
    assert!(near(won, -2.0 + 2.0) && n == 2);
    assert!(parse("v4 busy=2:won resting=on").is_err());
    assert!(parse("v4 busy=0:8").is_err());
}
