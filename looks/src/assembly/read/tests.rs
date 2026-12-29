//! TK-1125 H-616: the limit at the stop, and a stopped lot without a crossing print.

use std::collections::BTreeMap;

use super::{asked_sales, empty_book, faults, stop_limit, Read, Walked, MAKER, TAKER};
use crate::fastturn::saw::turns::Prints;
use crate::riskset::lots::Lot;

/// A long lot of 100 $ bought at 100 at 1 000 ms, price step 0.1, stop 98, the stored exit a loss of 2 % at 1 500 ms.
fn lot() -> Lot {
    Lot {
        grid: 0,
        coin: "AAAUSDT".to_string(),
        sd: 1,
        t_in: 1_000,
        t_out: 1_500,
        t_arrive: 1_000,
        flight: 4,
        p_in: 100.0,
        p_out: 97.0,
        how: String::new(),
        stop_px: 98.0,
        size: 100.0,
        net: -0.02,
        extreme: 99.0,
        step: 0.1,
        fine: true,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: f64::NAN,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    }
}

/// The stop's print at 1 200 ms, then a taker's buy of 1 000 $ a step beyond the stop at `at`.
fn tape(at: i64) -> Prints {
    Prints {
        t: vec![1_200, at],
        p: vec![98.0, 98.1],
        usd: vec![1_000.0, 1_000.0],
        bm: vec![true, false],
    }
}

/// The exit under the limit at the stop at 4 ms of flight; the walk sells at 4 ms for -2.1 % and at 108 ms for -2.5 %.
fn exit(x: &Prints) -> Read {
    let walked = Walked {
        p_out: 97.0,
        sales: BTreeMap::from([(4, (1_204, -0.021)), (108, (1_312, -0.025))]),
        ..Walked::default()
    };
    let mut out = Read::default();
    stop_limit(x, &lot(), 4, Some(&walked), false, &mut out);
    out
}

#[test]
fn the_limit_stands_from_the_trigger_and_the_flight_for_100_ms() {
    // the trigger is the stop's print at 1 200 ms: the limit stands from 1 204 up to 1 304
    let at_limit = (0.98 - 1.0) - MAKER - MAKER * 0.98;
    for inside in [1_204, 1_303] {
        let out = exit(&tape(inside));
        let (t, net) = out.stop.unwrap();
        assert!(out.filled);
        assert_eq!(t, inside);
        assert!((net - at_limit).abs() < 1e-12);
    }
    // a print before it arrives or after the wait leaves the market order: the walk's sale at 100 + 2 x 4 ms
    for outside in [1_203, 1_304] {
        let out = exit(&tape(outside));
        let (t, net) = out.stop.unwrap();
        assert!(!out.filled);
        assert_eq!(t, 1_312);
        assert!((net - (-0.02 - 0.025 + 0.021)).abs() < 1e-12);
    }
}

#[test]
fn a_stopped_lot_without_a_crossing_print_is_counted() {
    let none = Prints {
        t: vec![1_200],
        p: vec![98.1],
        usd: vec![1_000.0],
        bm: vec![true],
    };
    let out = exit(&none);
    assert!(out.no_crossing);
    assert!(out.stop.is_none());
    assert!(!exit(&tape(1_204)).no_crossing);
}

#[test]
fn how_far_the_book_stood_is_read_from_the_sales_own_net_not_the_last_trade() {
    // the walk's book: 97 at the send, 97.5 at the arrival; its `p_out` (the engine's last trade) says 96
    let net = |price: f64| price / 100.0 - 1.0 - MAKER - TAKER;
    let walked = Walked {
        p_out: 96.0,
        sales: BTreeMap::from([
            (0, (1_200, net(97.0))),
            (4, (1_204, net(97.5))),
            (8, (1_208, net(97.0))),
            (108, (1_312, -0.025)),
        ]),
        ..Walked::default()
    };
    let mut out = Read::default();
    stop_limit(&tape(1_204), &lot(), 4, Some(&walked), false, &mut out);
    let g = out.gone.unwrap();
    // the stop is 2 below the entry: 98.0 and 98.1 printed, the book 97 and 97.5
    for (got, want) in g.past.iter().zip([0.0, -0.05, 0.5, 0.25]) {
        assert!((got - want).abs() < 1e-9, "{:?}", g.past);
    }
    assert_eq!(g.late.0, 1_208);
    assert!((g.late.1 - (-0.02 + net(97.0) - net(97.5))).abs() < 1e-12);
}

/// The one reading of the page and of the size plan: a waiting part's prints are not cut at any $.
#[test]
fn the_prints_are_read_past_20_000_dollars() {
    let big = Lot {
        size: 50_000.0,
        ..lot()
    };
    // four taker's buys of 15 000 $ each beyond the stop, all inside the wait
    let x = Prints {
        t: vec![1_200, 1_210, 1_211, 1_212, 1_213],
        p: vec![98.0, 98.1, 98.1, 98.1, 98.1],
        usd: vec![1_000.0, 15_000.0, 15_000.0, 15_000.0, 15_000.0],
        bm: vec![true, false, false, false, false],
    };
    let walked = Walked {
        p_out: 97.0,
        sales: BTreeMap::from([(4, (1_204, -0.021)), (108, (1_312, -0.025))]),
        ..Walked::default()
    };
    let mut out = Read::default();
    stop_limit(&x, &big, 4, Some(&walked), false, &mut out);
    assert_eq!((out.limit.map(|m| m.len()), out.filled), (Some(4), true));
}

/// `clean-2025` «Empty book»: more than twice, or less than half, the exit's print; dearer is against a short, cheaper a long.
#[test]
fn a_sale_far_from_the_exits_print_is_into_an_empty_book() {
    let long = lot();
    let short = Lot { sd: -1, ..lot() };
    let net = |l: &Lot, price: f64| f64::from(l.sd) * (price / l.p_in - 1.0) - MAKER - TAKER;
    for l in [&long, &short] {
        for near in [199.9, 50.1] {
            assert!(empty_book(l, 0, net(l, near), 100.0).is_none());
        }
        for (far, against) in [(200.1, l.sd < 0), (49.9, l.sd > 0)] {
            let e = empty_book(l, 0, net(l, far), 100.0).unwrap();
            assert_eq!(e.against, against);
            assert!((e.price - far).abs() < 1e-9 && (e.at_print - net(l, 100.0)).abs() < 1e-12);
        }
    }
}

/// The later sale of a resting limit is held against the last print before its ms; a filled limit sells into no book.
#[test]
fn the_sale_a_set_takes_carries_its_own_empty_book() {
    let l = lot();
    let walked = Walked {
        p_out: 100.0 * (1.0 + l.net + MAKER + TAKER),
        sales: BTreeMap::from([(4, (1_204, -0.021)), (108, (1_312, -0.7))]),
        status: "no_book".to_string(),
    };
    let mut out = Read {
        rest: 1 << 1,
        stops: vec![None, Some((1_312, -0.7)), Some((1_250, -0.02))],
        ..Read::default()
    };
    faults(&tape(1_204), &l, 4, 4, Some(&walked), &mut out);
    let later = out.empty(Some(1)).unwrap();
    assert!(later.at == 1_312 && later.against && out.exit_no_book);
    // the stored sale is at its print; a set with the stored exit and a filled limit see no empty book
    assert!(
        out.empty(None).is_none() && out.empty(Some(0)).is_none() && out.empty(Some(2)).is_none()
    );
    // no set's limit left a rest: the later sale is nobody's
    let mut out = Read::default();
    faults(&tape(1_204), &l, 4, 4, Some(&walked), &mut out);
    assert!(out.empty_rest.is_none() && out.open.is_none());
}

#[test]
fn a_lot_with_no_exit_is_sold_at_the_last_print_with_the_takers_fee() {
    let l = lot();
    let mut out = Read::default();
    let x = tape(1_204);
    faults(&x, &l, 3, 4, None, &mut out);
    let p =
        *x.p.iter()
            .zip(&x.t)
            .rfind(|(_, &t)| t <= l.t_out)
            .unwrap()
            .0;
    let want = f64::from(l.sd) * (p / l.p_in - 1.0) - MAKER - TAKER * p / l.p_in;
    assert!((out.open.unwrap() - want).abs() < 1e-12);
}

/// The long lot charged at `book` while the engine's last trade said `print`; the walk's later sales as in `exit`.
fn charged(print: f64, book: f64, x: &Prints) -> Read {
    let lot = Lot {
        net: book / 100.0 - 1.0 - MAKER - TAKER,
        ..lot()
    };
    let walked = Walked {
        p_out: print,
        sales: BTreeMap::from([(4, (1_204, -0.021)), (108, (1_312, -0.025))]),
        ..Walked::default()
    };
    let mut out = Read::default();
    stop_limit(x, &lot, 4, Some(&walked), false, &mut out);
    out
}

#[test]
fn the_limit_takes_at_its_arrival_only_if_the_print_and_the_book_are_both_at_it() {
    // both at the stop of 98 or better: the stored exit stands, nothing rests
    for (print, book) in [(98.5, 98.5), (98.0, 98.0)] {
        let out = charged(print, book, &tape(1_204));
        assert!(out.stop.is_none() && out.limit.is_none(), "{print} {book}");
    }
    // the print better and the book worse, the print worse and the book better, both worse: it rests and fills at the limit
    let at_limit = (0.98 - 1.0) - MAKER - MAKER * 0.98;
    for (print, book) in [(98.5, 97.0), (97.0, 98.5), (97.0, 97.0)] {
        let out = charged(print, book, &tape(1_204));
        assert!(out.filled, "{print} {book}");
        assert!((out.stop.unwrap().1 - at_limit).abs() < 1e-12);
    }
}

#[test]
fn a_print_short_of_the_lot_fills_its_share_and_the_market_the_rest() {
    // the lot is one coin; a taker's buy of 49.05 $ at 98.1 is half a coin
    let x = Prints {
        usd: vec![1_000.0, 49.05],
        ..tape(1_204)
    };
    let out = charged(98.5, 97.0, &x);
    let at_limit = (0.98 - 1.0) - MAKER - MAKER * 0.98;
    let market = (0.97 - 1.0 - MAKER - TAKER) - 0.025 + 0.021;
    let (t, net) = out.stop.unwrap();
    assert!(!out.filled);
    assert_eq!(t, 1_312);
    assert!((net - 0.5 * (at_limit + market)).abs() < 1e-12);
}

/// The page's counter may fill less of the limit than the engine's size did: what it then sells at market is the walk's sale after
/// the wait, not the limit's own price, even where the engine's order filled whole.
#[test]
fn the_page_gets_the_walks_later_sale_and_never_the_limits_price() {
    let out = exit(&tape(1_204));
    assert!(out.filled);
    let r = out.rested.expect("a limit");
    assert_eq!((r.t, r.walked, r.at_once), (1_312, true, false));
    assert!((r.net - (-0.02 - 0.025 + 0.021)).abs() < 1e-12, "{}", r.net);
    // no later sale: the worse of the stored exit (-2 %) and its print at 97
    let walked = Walked {
        p_out: 97.0,
        sales: BTreeMap::new(),
        ..Walked::default()
    };
    let mut none = Read::default();
    stop_limit(&tape(1_204), &lot(), 4, Some(&walked), false, &mut none);
    let r = none.rested.expect("a limit");
    assert!(!r.walked);
    assert!(
        (r.net - (-0.03 - 0.000_14 - 0.000_35)).abs() < 1e-12,
        "{}",
        r.net
    );
    // both at the stop: nothing rests for the engine, the page still has the limit for a larger order
    let at_once = charged(98.5, 98.5, &tape(1_204));
    assert!(at_once.rested.is_some_and(|r| r.at_once));
}

#[test]
fn a_colour_exit_read_at_a_later_delay_sells_at_that_moments_print() {
    let l = lot();
    let x = tape(l.t_out);
    let read = Read::default();
    let got = |g: i64| super::tail::test_exit(&x, &l, 30, 4, &read, g);
    let same = got(4).unwrap();
    assert_eq!(same.t, l.t_out);
    assert!((same.net - l.net).abs() < 1e-12);
    let later = got(8).unwrap();
    assert_eq!(later.t, l.t_out + 4);
}

#[test]
fn the_far_stop_stands_from_the_fill_and_two_roads() {
    // filled at 1 000, the stop 1.5 distances away is 97: the print at 1 004 is before it stands, the one at 1 008 is not
    let x = Prints {
        t: vec![1_004, 1_008],
        p: vec![96.5, 96.8],
        usd: vec![1_000.0, 1_000.0],
        bm: vec![true, true],
    };
    let (t, _) = super::tail::far(&x, &lot(), 1.5, 0.0, 4).expect("fired");
    assert_eq!(t, 1_008);
    assert!(super::tail::far(&x, &lot(), 1.5, 0.0, 7).is_none());
}

#[test]
fn every_flight_asks_its_own_two_sales() {
    let all = |_| true;
    // 7 ms: its sales at 7 and 114 are asked even of a walk without them, which is then an error and not the stored exit
    let none = asked_sales(&[7], (true, false), |_| false);
    assert_eq!(none, [7, 114]);
    let clean = asked_sales(&[7], (true, false), all);
    assert_eq!(
        clean,
        [0, 1, 4, 7, 8, 14, 16, 28, 36, 108, 114, 116, 508, 516]
    );
    // the table of every variant asks all of its stops, held or not
    let table = asked_sales(&[4], (true, true), |_| false);
    assert_eq!(table, [0, 1, 4, 8, 16, 28, 36, 108, 116, 508, 516]);
    let beside = asked_sales(&[4], (false, false), all);
    assert_eq!(beside, [0, 4, 8, 108]);
}
