use super::*;
use alpha_rows::table::Exit;

/// A long of 100 $ filled at 100.00, no take; sold at `price` by market at `t`.
fn lot(price: f64, t: i64, limit: Option<(f64, i64)>) -> Lot {
    let net = |p: f64| (p - 100.0) / 100.0 - MAKER - TAKER * p / 100.0;
    let market = Exit { t, net: net(price) };
    let limit = limit.map_or(market, |(n, t)| Exit { t, net: n });
    Lot {
        stream: Stream::V4,
        grid: 0,
        coin: "A".to_owned(),
        sd: 1,
        send: 900,
        arrive: 904,
        fill: 1_000,
        line: true,
        size: 100.0,
        p_in: 100.0,
        price: 100.0,
        share: 0.0,
        limit,
        market,
        quals: Vec::new(),
        walk: None,
        book: true,
    }
}

const NET: fn(f64) -> f64 = |p| (p - 100.0) / 100.0 - MAKER - TAKER * p / 100.0;

fn sum(s: &Split) -> f64 {
    s.parts.iter().sum()
}

/// The prints of the exit's side: (first, last) at ms 2 000 and 2 010.
fn prints(t: i64) -> Option<(f64, f64)> {
    match t {
        2_000 => Some((101.0, 100.9)),
        2_010 => Some((101.2, 101.2)),
        _ => None,
    }
}

#[test]
fn a_colour_exits_gap_is_ms_print_and_walk_and_adds_up() {
    // the engine sells at 2 000 (first print 101.0, last 100.9) at 100.8; the reader at 2 010 at 101.15
    let (e, r) = (lot(100.8, 2_000, None), lot(101.15, 2_010, None));
    let pair = Pair {
        engine: &e,
        own: &r,
        lim: &r,
        own_at_once: false,
        touched: false,
        walked: Some(Walked {
            how: 30,
            booked: true,
        }),
    };
    let got = split(&pair, 100.0, prints);
    assert!((sum(&got) - (got.engine - got.reader)).abs() < 1e-9);
    let [_, rule, exchange, kind, ms, print, walk, charge, rwalk, missing] = got.parts;
    assert!(rule.abs() < 1e-9 && exchange == 0.0 && kind == 0.0 && charge == 0.0 && missing == 0.0);
    let usd = 100.0 * (1.0 - TAKER) / 100.0;
    assert!((ms - usd * (101.0 - 101.2)).abs() < 1e-9);
    assert!((print - usd * (100.9 - 101.0)).abs() < 1e-9);
    assert!((walk - usd * (100.8 - 100.9)).abs() < 1e-9);
    assert!((rwalk - usd * (101.2 - 101.15)).abs() < 1e-9);
    // without a book the same $ are the charge
    let none = Pair {
        walked: Some(Walked {
            how: 30,
            booked: false,
        }),
        ..pair
    };
    assert!((split(&none, 100.0, prints).parts[7] - walk).abs() < 1e-12);
}

#[test]
fn a_stop_is_split_limit_against_limit_and_the_exchanges_stop_apart() {
    // the engine: a market sale at 99.0, but its limit made -0.5 %; the reader: own sale 99.0, the exchange's stop -0.2 %
    let e = lot(99.0, 2_000, Some((-0.005, 2_100)));
    let own = lot(99.0, 2_000, None);
    let lim = lot(99.0, 2_000, Some((-0.002, 2_100)));
    let pair = Pair {
        engine: &e,
        own: &own,
        lim: &lim,
        own_at_once: false,
        touched: true,
        walked: Some(Walked {
            how: 4,
            booked: true,
        }),
    };
    let got = split(&pair, 100.0, |_| Some((99.0, 99.0)));
    assert!((sum(&got) - (got.engine - got.reader)).abs() < 1e-9);
    assert!((got.parts[1] - 100.0 * (-0.005 - NET(99.0))).abs() < 1e-9);
    assert!((got.parts[2] - 100.0 * (NET(99.0) + 0.002)).abs() < 1e-9);
    // one reader saw a stop and the other did not: the whole exit is that
    let other = Pair {
        own_at_once: false,
        touched: false,
        ..pair
    };
    let got = split(&other, 100.0, prints);
    assert!((got.parts[3] - (got.engine - got.reader)).abs() < 1e-9);
}

#[test]
fn the_price_of_a_net_share_is_read_back() {
    for sd in [1.0, -1.0] {
        let p = 101.5;
        let net = sd * (p - 100.0) / 100.0 - MAKER - TAKER * p / 100.0;
        assert!((price_of(net, 100.0, sd) - p).abs() < 1e-9);
    }
}
