use super::*;
use crate::types::E8;

const C: Coin = Coin(3);
/// 0.001 $.
const STEP: Px = E8 / 1000;

fn px(v: f64) -> Px {
    (v * 1e8).round() as Px
}

fn coins(v: f64) -> Qty {
    (v * 1e8).round() as Qty
}

fn order(id: u32, side: Side, kind: Kind, price: f64, qty: f64, sig_ms: i64) -> Act {
    Act::Send(Order {
        id: OrderId(id),
        coin: C,
        side,
        kind,
        px: px(price),
        qty: coins(qty),
        sig_ms,
        at_ms: sig_ms,
    })
}

fn cancel(id: u32, sig_ms: i64) -> Act {
    Act::Cancel {
        id: OrderId(id),
        coin: C,
        sig_ms,
    }
}

/// A sim that holds 10 coins of each side, for the orders that close.
fn sim() -> Sim<NoBook> {
    let mut s = Sim::new(Road::default(), NoBook, Vec::new());
    s.set_step(C, STEP);
    s.hold(C, Side::Long, coins(10.0));
    s.hold(C, Side::Short, coins(10.0));
    s
}

/// Prints of one ms: (price, coins, the taker bought).
fn ms<B: Book>(s: &mut Sim<B>, t_ms: i64, prints: &[(f64, f64, bool)]) {
    let v: Vec<Print> = prints
        .iter()
        .map(|&(p, q, taker_buy)| Print {
            coin: C,
            px: px(p),
            qty: coins(q),
            t_ms,
            id: 0,
            taker_buy,
        })
        .collect();
    s.tape(&v);
}

/// (id, stamp, said) of all that is waiting to be heard.
fn said<B: Book>(s: &mut Sim<B>) -> Vec<(u32, i64, Said)> {
    let mut out = Vec::new();
    while let Some(t) = s.hear() {
        let Event::Answer(a) = t.ev else {
            continue;
        };
        assert_eq!(t.at, (a.stamp_ms + s.road.news_ms) * NS_IN_MS);
        out.push((a.id.0, a.stamp_ms, a.said));
    }
    out
}

fn filled(price: f64, qty: f64, maker: bool) -> Said {
    Said::Filled {
        px: px(price),
        qty: coins(qty),
        maker,
    }
}

fn cancelled(left: f64) -> Said {
    Said::Cancelled { left: coins(left) }
}

const UNKNOWN: Said = Said::Rejected {
    code: UNKNOWN_ORDER,
};

#[test]
fn entry_is_not_filled_by_the_arrivals_own_ms() {
    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::Entry, 1.0, 10.0, 100));
    ms(&mut s, 104, &[(0.9, 50.0, false)]);
    assert_eq!(said(&mut s), [(1, 104, Said::Accepted)]);
    ms(&mut s, 105, &[(0.999, 0.1, false)]);
    assert_eq!(said(&mut s), [(1, 105, filled(1.0, 10.0, true))]);
    assert_eq!(s.open(), 0);
}

#[test]
fn entry_needs_a_print_beyond_and_a_taker_at_the_price() {
    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::Entry, 1.0, 10.0, 100));
    said(&mut s);
    ms(&mut s, 105, &[(1.0, 9.0, false)]); // a touch
    ms(&mut s, 106, &[(0.99, 9.0, true)]); // beyond, but only buyers
    ms(&mut s, 107, &[(0.99, 9.0, true), (1.001, 9.0, false)]); // the seller is above us
    assert_eq!(said(&mut s), []);
    // beyond by a buyer's print, met by a seller at our own price
    ms(&mut s, 108, &[(1.0, 1.0, false), (0.999, 1.0, true)]);
    assert_eq!(said(&mut s), [(1, 108, filled(1.0, 10.0, true))]);
}

#[test]
fn a_listed_send_is_refused() {
    let mut s = Sim::new(Road::default(), NoBook, vec![(C, Side::Long, 100)]);
    s.act(&order(1, Side::Long, Kind::Entry, 1.0, 10.0, 100));
    s.act(&order(2, Side::Short, Kind::Entry, 1.0, 10.0, 100));
    assert_eq!(
        said(&mut s),
        [(1, 104, Said::Refused), (2, 104, Said::Accepted)]
    );
    assert_eq!(s.open(), 1);
}

#[test]
fn a_cancel_loses_to_a_fill_up_to_its_arrival() {
    let mut s = sim();
    s.act(&order(1, Side::Short, Kind::Entry, 1.0, 10.0, 100));
    s.act(&cancel(1, 200));
    said(&mut s);
    ms(&mut s, 204, &[(1.001, 1.0, true)]);
    assert_eq!(
        said(&mut s),
        [(1, 204, filled(1.0, 10.0, true)), (1, 204, UNKNOWN)]
    );
}

#[test]
fn a_cancel_that_is_through_ends_the_order() {
    let mut s = sim();
    s.act(&order(1, Side::Short, Kind::Entry, 1.0, 10.0, 100));
    s.act(&cancel(1, 200));
    assert_eq!(s.deadline(), Some(205));
    said(&mut s);
    s.advance(204);
    assert_eq!(said(&mut s), []);
    ms(&mut s, 205, &[(1.001, 1.0, true)]);
    assert_eq!(said(&mut s), [(1, 204, cancelled(10.0))]);
    s.act(&cancel(1, 300));
    assert_eq!(said(&mut s), [(1, 304, UNKNOWN)]);
}

#[test]
fn a_take_fills_a_whole_step_past_up_to_the_takers_coins() {
    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::Take, 1.0, 10.0, 100));
    said(&mut s);
    ms(&mut s, 103, &[(1.001, 50.0, true)]); // before it stands
    ms(&mut s, 104, &[(1.0009, 50.0, true), (1.001, 50.0, false)]); // short of a step; a seller
    assert_eq!(said(&mut s), []);
    ms(&mut s, 104, &[(1.001, 3.0, true), (1.002, 1.0, true)]);
    ms(&mut s, 105, &[(1.001, 50.0, true)]);
    assert_eq!(
        said(&mut s),
        [
            (1, 104, filled(1.0, 4.0, true)),
            (1, 105, filled(1.0, 6.0, true))
        ]
    );
}

#[test]
fn the_stops_limit_keeps_its_arrival_ms_and_not_its_cancels() {
    let mut s = sim();
    // closes a short: a buy at 1.0, filled by sellers at 0.999 and under
    s.act(&order(1, Side::Short, Kind::StopLimit, 1.0, 10.0, 100));
    s.act(&cancel(1, 200));
    said(&mut s);
    ms(&mut s, 104, &[(1.01, 1.0, true), (0.999, 2.0, false)]);
    ms(&mut s, 203, &[(0.999, 3.0, false)]);
    ms(&mut s, 204, &[(0.999, 3.0, false)]);
    assert_eq!(
        said(&mut s),
        [
            (1, 104, filled(1.0, 2.0, true)),
            (1, 203, filled(1.0, 3.0, true)),
            (1, 204, cancelled(5.0))
        ]
    );
}

#[test]
fn the_stops_limit_takes_at_once_only_two_steps_inside_the_level() {
    // closes a long: a sale at the level 1.0; the seller's print two steps worse must still be at 1.0
    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::StopLimit, 1.0, 10.0, 100));
    said(&mut s);
    ms(&mut s, 104, &[(1.001, 1.0, false)]);
    assert_eq!(said(&mut s), []);
    ms(&mut s, 105, &[(1.5, 1.0, false)]); // judged once, at the arrival
    assert_eq!(said(&mut s), []);

    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::StopLimit, 1.0, 10.0, 100));
    said(&mut s);
    ms(&mut s, 104, &[(1.002, 1.0, false)]);
    assert_eq!(said(&mut s), [(1, 104, filled(1.002, 10.0, false))]);
    assert_eq!(s.stood_in(), [OrderId(1)]);
}

#[test]
fn a_market_order_takes_the_first_ms_with_a_print_of_its_side() {
    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::Market, 0.0, 10.0, 100));
    ms(&mut s, 103, &[(0.9, 1.0, false)]);
    ms(&mut s, 104, &[(0.95, 1.0, true)]);
    assert_eq!(said(&mut s), []);
    ms(
        &mut s,
        110,
        &[(0.93, 1.0, false), (0.92, 1.0, false), (0.99, 1.0, true)],
    );
    assert_eq!(said(&mut s), [(1, 110, filled(0.92, 10.0, false))]);
    assert_eq!(s.stood_in(), [OrderId(1)]);
    // a market order cannot be cancelled: its fill is the only answer, and after it the order is unknown
    let mut s = sim();
    s.act(&order(2, Side::Long, Kind::Market, 0.0, 10.0, 200));
    s.act(&cancel(2, 200));
    assert_eq!(said(&mut s), []);
    ms(&mut s, 300, &[(0.9, 1.0, false)]);
    s.act(&cancel(2, 300));
    assert_eq!(
        said(&mut s),
        [(2, 300, filled(0.9, 10.0, false)), (2, 304, UNKNOWN)]
    );
}

#[test]
fn a_question_gets_the_orders_state() {
    let ask = |id| Act::Ask {
        id: OrderId(id),
        coin: C,
        sig_ms: 200,
    };
    let mut s = sim();
    s.act(&order(1, Side::Long, Kind::Take, 1.0, 10.0, 100));
    ms(&mut s, 150, &[(1.002, 4.0, true)]);
    said(&mut s);
    s.act(&ask(1));
    s.act(&ask(2));
    let state = |open| Said::State {
        filled: coins(4.0),
        left: coins(6.0),
        px: px(1.0),
        open,
    };
    assert_eq!(
        said(&mut s),
        [(1, 204, state(true)), (2, 204, Said::Unknown)]
    );
    s.act(&cancel(1, 200));
    s.advance(300);
    said(&mut s);
    s.act(&ask(1));
    assert_eq!(said(&mut s), [(1, 204, state(false))]);
}

struct Flat(Px);

impl Book for Flat {
    fn sale(&mut self, _: Coin, _: Side, _: Qty, _: i64, _: Px) -> Option<Px> {
        Some(self.0)
    }
}

#[test]
fn the_book_never_pays_better_than_the_print() {
    for (side, book, got) in [
        (Side::Long, 0.9, 0.9),
        (Side::Long, 1.1, 1.0),
        (Side::Short, 1.1, 1.1),
        (Side::Short, 0.9, 1.0),
    ] {
        let mut s = Sim::new(Road::default(), Flat(px(book)), Vec::new());
        s.hold(C, side, coins(10.0));
        s.act(&order(1, side, Kind::Market, 0.0, 10.0, 100));
        ms(&mut s, 104, &[(1.0, 1.0, side == Side::Short)]);
        assert_eq!(said(&mut s), [(1, 104, filled(got, 10.0, false))]);
        assert!(s.stood_in().is_empty());
    }
}

#[test]
fn an_exit_with_no_step_is_loud() {
    let mut s = Sim::new(Road::default(), NoBook, Vec::new());
    s.hold(C, Side::Long, coins(10.0));
    s.act(&order(1, Side::Long, Kind::Take, 1.0, 10.0, 100));
    ms(&mut s, 104, &[(2.0, 1.0, true)]);
    assert!(s.broken);
}

#[test]
fn a_close_needs_a_position_and_takes_no_more_than_it() {
    let mut s = Sim::new(Road::default(), NoBook, Vec::new());
    s.set_step(C, STEP);
    s.act(&order(1, Side::Long, Kind::StopLimit, 1.0, 10.0, 100));
    ms(&mut s, 104, &[(1.01, 50.0, true)]);
    assert_eq!(
        said(&mut s),
        [
            (1, 104, Said::Accepted),
            (1, 104, Said::Rejected { code: REDUCE_ONLY })
        ]
    );
    assert_eq!(s.open(), 0);
    s.hold(C, Side::Long, coins(4.0));
    s.act(&order(2, Side::Long, Kind::Market, 0.0, 10.0, 200));
    ms(&mut s, 204, &[(0.99, 1.0, false)]);
    assert_eq!(
        said(&mut s),
        [(2, 204, filled(0.99, 4.0, false)), (2, 204, cancelled(6.0))]
    );
    assert_eq!(s.open(), 0);
}

/// Spec 17: MAGMAUSDT short, 28 December 2026. Times in ms from 17:42:52.000; step 0.00001.
#[test]
fn the_traded_example() {
    let mut s = Sim::new(Road::default(), Flat(px(0.96846)), Vec::new());
    s.set_step(C, E8 / 100_000);
    // sent at .197: a sell at 1.0353 less 0.05 %
    s.act(&order(1, Side::Short, Kind::Entry, 1.03479, 364.6, 1_197));
    ms(&mut s, 1_198, &[(1.0406, 100.0, true)]); // on the road
    ms(&mut s, 1_201, &[(1.0413, 100.0, true)]); // the arrival's own ms
    assert_eq!(said(&mut s), [(1, 1_201, Said::Accepted)]);
    ms(&mut s, 1_204, &[(1.04338, 100.0, true)]);
    assert_eq!(said(&mut s), [(1, 1_204, filled(1.03479, 364.6, true))]);
    // the take, sent at the news of the fill: a third at 2.5 %
    s.act(&order(2, Side::Short, Kind::Take, 1.00892, 121.5, 1_208));
    ms(&mut s, 1_212, &[(1.00187, 500.0, false)]);
    assert_eq!(
        said(&mut s),
        [
            (2, 1_212, Said::Accepted),
            (2, 1_212, filled(1.00892, 121.5, true))
        ]
    );
    // the colour exit at the bar's end 17:43:00.375
    s.act(&order(3, Side::Short, Kind::Market, 0.0, 243.1, 8_375));
    ms(
        &mut s,
        8_379,
        &[(0.96586, 10.0, true), (0.96611, 10.0, true)],
    );
    assert_eq!(said(&mut s), [(3, 8_379, filled(0.96846, 243.1, false))]);
    assert_eq!(s.open(), 0);
    assert!(!s.broken);
}
