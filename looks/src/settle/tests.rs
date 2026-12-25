use super::sim::{
    block_price, market, run, running, Bar, Cfg, Clock, Close, Data, Filter, Print, MIN,
};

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
    filter: Filter::Both,
    bound: Some(0.10),
    start_min: 30,
    leg_usd: 1_000.0,
    long: true,
    short: true,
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
    assert_eq!(market(&p, 0, true), Some((11.0, false)));
    assert_eq!(market(&p, 0, false), Some((9.0, false)));
    assert_eq!(market(&p, 5_000, true), None);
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
fn a_limit_outside_the_bound_and_the_first_second_do_not_fill() {
    let d = data(vec![print(31 * MIN + 2_000, 120.0, 100.0, false)]);
    let wide = Cfg { x: 0.12, ..CFG };
    close_to(
        run(&d, &wide, &CLOCK, Close::At(100.0))
            .expect("run")
            .up_frac,
        0.0,
    );
    let free = Cfg {
        bound: None,
        ..wide
    };
    close_to(
        run(&d, &free, &CLOCK, Close::At(100.0))
            .expect("run")
            .up_frac,
        1.0,
    );
    let early = data(vec![print(31 * MIN + 500, 120.0, 100.0, false)]);
    close_to(
        run(&early, &CFG, &CLOCK, Close::At(100.0))
            .expect("run")
            .up_frac,
        0.0,
    );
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

#[test]
fn the_documented_filter_stops_one_side_only() {
    // the mark at 100, the index at 130: a sell at 136.5 stands (only under 90 is stopped), a buy at 123.5 is past 110
    let mut d = data(vec![
        print(31 * MIN + 2_000, 140.0, 100.0, false),
        print(31 * MIN + 3_000, 105.0, 100.0, true),
    ]);
    d.index = bars(61, 130.0);
    let go = |filter| run(&d, &Cfg { filter, ..CFG }, &CLOCK, Close::At(130.0)).expect("run");
    let (both, one, cap) = (go(Filter::Both), go(Filter::OneSided), go(Filter::Clamp));
    close_to(both.up_frac + both.dn_frac, 0.0);
    close_to(one.up_frac, 1.0);
    close_to(one.dn_frac, 0.0);
    // moved onto the bound, the buy fills at 110
    close_to(cap.dn_frac, 1.0);
    assert!(cap.pnl > one.pnl);
}
