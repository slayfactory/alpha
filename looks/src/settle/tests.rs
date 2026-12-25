use super::play::Event;
use super::sim::{
    block_price, laid, market, run, running, Bar, Cfg, Clock, Close, Data, Print, MIN,
};
use super::word::{read, t_95, Word};

fn print(t: i64, p: f64, q: f64, bm: bool) -> Print {
    Print { t, p, q, bm }
}

fn bars(n: i64, price: f64) -> Vec<Bar> {
    (0..n)
        .map(|k| Bar {
            t: k * MIN,
            o: price,
            h: price,
            l: price,
            c: price,
        })
        .collect()
}

/// An end at minute 60, the average over 30: the index and the mark flat at 100, entry at minute 29.
fn data(mut extra: Vec<Print>) -> Data {
    let mut prints = vec![
        print(29 * MIN, 101.0, 50.0, false),
        print(29 * MIN + 500, 99.0, 50.0, true),
    ];
    prints.append(&mut extra);
    prints.sort_by_key(|p| p.t);
    Data {
        prints,
        index: bars(61, 100.0),
        mark: bars(61, 100.0),
        funding: vec![],
    }
}

const CFG: Cfg = Cfg {
    x: 0.05,
    down: 0.90,
    up: 1.10,
    reject: false,
    start_min: 30,
    leg_usd: 1_000.0,
    long: true,
    short: true,
    lone: None,
};
const CLOCK: Clock = Clock {
    entry: 29 * MIN,
    end: 60 * MIN,
    window: 30,
};

fn close_to(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} against {b}");
}

#[test]
fn entry_takes_the_worst_print_of_its_own_side() {
    let p = [
        print(0, 10.0, 1.0, false),
        print(10, 11.0, 1.0, false),
        print(20, 9.0, 1.0, true),
    ];
    assert_eq!(market(&p, 0, true), Some((11.0, 0)));
    assert_eq!(market(&p, 0, false), Some((9.0, 0)));
    assert_eq!(market(&p, 5_000, true), None);
    // the first later print of the side, 3 s late
    let late = [print(3_500, 12.0, 1.0, false)];
    assert_eq!(market(&late, 0, true), Some((12.0, 3)));
}

#[test]
fn a_limit_fills_only_strictly_beyond_and_no_more_than_the_print() {
    let at = |p: f64, q: f64| data(vec![print(31 * MIN + 2_000, p, q, false)]);
    let touched = run(&at(105.0, 100.0), &CFG, &CLOCK, Close::At(100.0)).expect("run");
    close_to(touched.up_frac, 0.0);
    // qty 10 a leg: a print of 4 fills 0.4 of the long at 105
    let part = run(&at(106.0, 4.0), &CFG, &CLOCK, Close::At(100.0)).expect("run");
    close_to(part.up_frac, 0.4);
    close_to(part.up_beyond, 424.0);
    // long 4 x (105 - 101) + 6 x (100 - 101), short 10 x (99 - 100)
    let fees = 2_000.0 * 0.000_35 + 420.0 * 0.000_14 + 1_600.0 * 0.000_35;
    close_to(part.pnl, 16.0 - 6.0 - 10.0 - fees);
}

#[test]
fn the_first_second_of_an_order_does_not_fill() {
    let early = data(vec![print(31 * MIN + 500, 120.0, 100.0, false)]);
    let o = run(&early, &CFG, &CLOCK, Close::At(100.0)).expect("run");
    close_to(o.up_frac, 0.0);
}

#[test]
fn an_order_past_its_own_bound_is_moved_or_rejected_on_one_side_only() {
    // the mark at 100, the index at 130: a sell at 136.5 stands (only under 90 is stopped), a buy at 123.5 is past 110
    let mut d = data(vec![
        print(31 * MIN + 2_000, 140.0, 100.0, false),
        print(31 * MIN + 3_000, 105.0, 100.0, true),
    ]);
    d.index = bars(61, 130.0);
    let go = |cfg| run(&d, &cfg, &CLOCK, Close::At(130.0)).expect("run");
    let moved = go(CFG);
    let rejected = go(Cfg {
        reject: true,
        ..CFG
    });
    close_to(rejected.up_frac, 1.0);
    close_to(rejected.dn_frac, 0.0);
    // moved onto the bound, the buy fills at 110
    close_to(moved.dn_frac, 1.0);
    assert!(moved.pnl > rejected.pnl && moved.on_bound > 0);
    // a wider own bound leaves the buy where it was: no print under 105 is under it
    let wide = go(Cfg { up: 1.25, ..CFG });
    assert_eq!(wide.on_bound, 0);
}

#[test]
fn a_sell_print_above_the_buy_print_books_both_at_the_middle() {
    let mut d = data(vec![]);
    d.prints = vec![
        print(29 * MIN, 99.0, 50.0, false),
        print(29 * MIN + 500, 101.0, 50.0, true),
    ];
    let o = run(&d, &CFG, &CLOCK, Close::At(100.0)).expect("run");
    close_to(o.entry_long, 100.0);
    close_to(o.entry_short, 100.0);
}

#[test]
fn a_leg_left_alone_moves_the_other_limit_to_its_own_distance() {
    // the sell at 105 fills; the next minute a print of 98.5: past 99 (1 % off F), not past 95
    let d = data(vec![
        print(31 * MIN + 2_000, 106.0, 100.0, false),
        print(32 * MIN + 2_000, 98.5, 100.0, true),
    ]);
    let go = |lone| run(&d, &Cfg { lone, ..CFG }, &CLOCK, Close::At(100.0)).expect("run");
    close_to(go(None).dn_frac, 0.0);
    close_to(go(Some(0.01)).dn_frac, 1.0);
}

#[test]
fn the_profit_splits_into_distance_entry_and_the_run() {
    let d = data(vec![print(31 * MIN + 2_000, 106.0, 100.0, false)]);
    let o = run(&d, &CFG, &CLOCK, Close::At(103.0)).expect("run");
    let fees = 2_000.0 * 0.000_35 + 1_050.0 * 0.000_14 + 1_030.0 * 0.000_35;
    // 10 coins sold 5 over F = 100; the entry paid 2 of spread; the short settled 3 above F
    close_to(o.dist, 50.0);
    close_to(o.costs, -20.0 - fees);
    close_to(o.pnl - o.dist - o.costs, -30.0);
}

#[test]
fn limits_laid_before_the_ban_stay_and_each_fill_is_held() {
    // the index runs to 130 after the orders are laid at 105 / 95: they do not move
    let mut d = data(vec![print(40 * MIN, 106.0, 100.0, false)]);
    for b in d.index.iter_mut().filter(|b| b.t >= 31 * MIN) {
        (b.o, b.c) = (130.0, 130.0);
    }
    let o = laid(&d, &CFG, &CLOCK, 102.0).expect("laid");
    close_to(o.up_frac, 1.0);
    close_to(o.dn_frac, 0.0);
    // 10 coins sold at 105, settled at 102
    close_to(o.pnl, 30.0 - 1_050.0 * 0.000_14 - 1_020.0 * 0.000_35);
}

#[test]
fn an_early_entry_never_precedes_the_post_and_an_unlisted_bound_is_15() {
    let bounds = std::collections::BTreeMap::from([("AAAUSDT".to_string(), (0.75, 1.25))]);
    let e = Event::new(&bounds, "AAA", 1_000 * MIN, 1_200 * MIN, 1_230 * MIN, 30);
    assert_eq!((e.bound, e.listed), ((0.75, 1.25), true));
    let other = Event::new(&bounds, "BBB", 0, MIN, 2 * MIN, 30);
    assert_eq!((other.bound, other.listed), ((0.85, 1.15), false));
    assert_eq!(e.entry(30), 1_199 * MIN);
}

#[test]
fn the_word_asks_for_the_sum_without_the_best_and_the_mean_over_its_error() {
    assert!((t_95(47) - 1.678).abs() < 0.001 && (t_95(35) - 1.690).abs() < 0.001);
    let word = |v: &[f64]| read(v).expect("two bets").word;
    assert_eq!(word(&[10.0, 12.0, 9.0, 11.0]), Word::Pays);
    assert_eq!(word(&[-10.0, -12.0, -9.0, -11.0]), Word::DoesNotPay);
    // one bet carries the sum
    assert_eq!(word(&[100.0, -1.0, -2.0, -1.0]), Word::NotShown);
    // the sum without the best is above zero, the mean over its error is not: both are asked for
    assert_eq!(word(&[10.0, 10.0, 10.0, -15.0]), Word::NotShown);
    assert!(read(&[1.0]).is_none());
}

#[test]
fn f_uses_closed_minutes_only() {
    let mut index = bars(61, 100.0);
    for b in index.iter_mut().filter(|b| b.t >= 45 * MIN) {
        (b.o, b.h, b.l, b.c) = (200.0, 200.0, 200.0, 200.0);
    }
    close_to(running(&index, 45 * MIN, &CLOCK).expect("f"), 100.0);
    // one minute of 200 closed: 15 of 30 at 100, 1 at 200 known, 14 at the current 200
    close_to(running(&index, 46 * MIN, &CLOCK).expect("f"), 150.0);
}

#[test]
fn the_settlement_price_is_the_largest_block_after_the_end() {
    let p = [
        print(5, 1.0, 99.0, false),
        print(10, 2.0, 1.0, false),
        print(11, 3.0, 5.0, true),
    ];
    assert_eq!(block_price(&p, 10), Some(3.0));
    assert_eq!(block_price(&p, 12), None);
}

#[test]
fn a_post_gives_each_contract_its_own_moment() {
    let u = crate::notices::parse::Universe::new(["AAAUSDT", "BBBUSDT", "CCCUSDT"]);
    let at = |s: &str| crate::notices::parse::stamp_at(s).expect("stamp");
    let release = at("2024-05-06 05:00");
    let text = "Binance Futures will close all positions and conduct an automatic settlement on the AAAUSDT perpetual contract at 2024-05-13 09:00 (UTC), and BBBUSDT and CCCUSDT perpetual contracts at 2024-05-14 09:00 (UTC).\n\
                Users are not allowed to open new positions for the aforementioned contract(s) as below:\n\
                2024-05-14 08:30 (UTC): BBBUSDT and CCCUSDT perpetual contracts";
    let got: Vec<(String, i64, Option<i64>)> = super::past::found(&u, release, "t", text)
        .into_iter()
        .map(|f| (f.coin, f.settle, f.ban))
        .collect();
    let (end, ban) = (at("2024-05-14 09:00"), Some(at("2024-05-14 08:30")));
    assert_eq!(
        got,
        vec![
            ("AAAUSDT".to_string(), at("2024-05-13 09:00"), None),
            ("BBBUSDT".to_string(), end, ban),
            ("CCCUSDT".to_string(), end, ban),
        ]
    );
}
