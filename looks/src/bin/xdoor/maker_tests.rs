use super::*;
use crate::xtape::Tape;
use crate::{Door, Entry, Sale, OURS};
use std::collections::HashSet;

/// A long of 100 $ filled at 100.00 at 1 000, stop 1 % below, the step 0.01.
fn entry() -> Entry {
    Entry {
        sd: 1,
        send: 900,
        arrive: 904,
        fill: 1_000,
        from: 0,
        p_in: 100.0e8,
        size: 100.0,
        s: 0.01,
        still: true,
        fee_in: MAKER,
    }
}

/// (ms, price, the taker sold), `usd` $ each.
fn tape(prints: &[(i64, f64, bool)], usd: f64) -> Tape {
    let mut t = Tape::default();
    for &(ms, px, sold) in prints {
        t.t.push(ms);
        #[allow(clippy::cast_possible_truncation)]
        t.p.push((px * 1e8).round() as i64);
        t.v.push(usd);
        t.bm.push(sold);
    }
    t
}

fn sale<'a>(tape: &'a Tape, e: &'a Entry) -> Sale<'a> {
    Sale {
        tape,
        e,
        step: 1.0e6,
        decide: 10_000,
        fees: OURS,
    }
}

fn plan() -> Plan {
    Plan {
        arms: Vec::new(),
        busy: HashSet::new(),
        door: Door {
            calm: 4,
            crowd: 11,
            prints: 294,
        },
    }
}

const AT_ASK: Maker = Maker {
    ms: 100,
    nearer: 0,
    at_price: false,
};

/// The bid 101.00, the ask 101.02 before the decision at 10 000; then `after`.
fn book(after: &[(i64, f64, bool)], usd: f64) -> Tape {
    let mut prints = vec![
        (1_000, 100.0, true),
        (9_990, 101.0, true),
        (9_995, 101.02, false),
    ];
    prints.extend_from_slice(after);
    tape(&prints, usd)
}

fn px(t: &Met) -> (f64, f64) {
    (t.price / 1e8, t.rest_price / 1e8)
}

#[test]
fn the_price_is_the_last_print_of_the_meeting_taker_known_at_the_decision() {
    // a buyer's print 1 ms before the decision is not yet heard
    let t = book(&[(9_999, 101.5, false), (10_200, 101.0, true)], 1_000.0);
    let e = entry();
    let (q, price) = quote(&sale(&t, &e), 10_000).unwrap_or_else(|| unreachable!("a print"));
    assert_eq!((q, price / 1e8), (2, 101.02));
    // the spread: 101.02 against the bid's 101.00
    let s = spread(&sale(&t, &e)).unwrap_or_else(|| unreachable!("both sides"));
    assert!((s - 0.02 / 101.02).abs() < 1e-12);
}

#[test]
fn a_print_a_step_past_the_price_fills_and_one_at_it_does_not() {
    let e = entry();
    // at the price only: nothing; the rest goes by market after 100 ms + the door
    let t = book(&[(10_050, 101.02, false), (10_200, 100.9, true)], 1_000.0);
    let (left, met) = exit(&plan(), &sale(&t, &e), AT_ASK, 1_008);
    assert!(met.filled.abs() < 1e-12);
    assert_eq!(px(&met), (101.02, 100.9));
    assert!((left.exit.net - sale(&t, &e).net(100.9e8, TAKER)).abs() < 1e-12);
    // the upper bound counts that print
    let up = Maker {
        at_price: true,
        ..AT_ASK
    };
    assert!((exit(&plan(), &sale(&t, &e), up, 1_008).1.filled - 1.0).abs() < 1e-12);
    // a step past it: filled whole at our price with the maker's fee, at that print's ms
    let t = book(&[(10_050, 101.03, false)], 1_000.0);
    let (left, met) = exit(&plan(), &sale(&t, &e), AT_ASK, 1_008);
    assert!((met.filled - 1.0).abs() < 1e-12);
    assert_eq!(left.exit.t, 10_050);
    assert!((left.exit.net - sale(&t, &e).net(101.02e8, MAKER)).abs() < 1e-12);
}

#[test]
fn parts_are_filled_and_the_rest_sold_by_market() {
    let e = entry();
    // 1 coin to sell; a print of 40.412 $ at 101.03 is 0.4 of a coin
    let t = book(&[(10_050, 101.03, false), (10_200, 100.9, true)], 40.412);
    let (left, met) = exit(&plan(), &sale(&t, &e), AT_ASK, 1_008);
    assert!((met.filled - 0.4).abs() < 1e-9);
    let s = sale(&t, &e);
    let want = 0.4 * s.net(101.02e8, MAKER) + 0.6 * s.net(met.rest_price, TAKER);
    assert!((left.exit.net - want).abs() < 1e-12);
}

#[test]
fn a_price_that_would_take_is_refused_and_sold_at_once() {
    let e = entry();
    // the bid is at our price when the order arrives at 10 004
    let t = book(
        &[
            (10_002, 101.02, true),
            (10_006, 101.01, true),
            (10_020, 100.8, true),
        ],
        1_000.0,
    );
    let (left, met) = exit(&plan(), &sale(&t, &e), AT_ASK, 1_008);
    assert!(met.refused);
    // the word at 10 007, the market sale in the book at 10 011
    assert!((met.rest_price - 100.8e8).abs() < 1.0);
    assert!((left.exit.net - sale(&t, &e).net(100.8e8, TAKER)).abs() < 1e-12);
}

#[test]
fn the_stop_reached_first_acts() {
    let e = entry();
    // the stop at 99.00 is printed at 10 030, before any buyer past our price
    let t = book(
        &[
            (10_030, 99.0, true),
            (10_060, 101.03, false),
            (10_300, 98.9, true),
        ],
        1_000.0,
    );
    let (left, met) = exit(&plan(), &sale(&t, &e), AT_ASK, 1_008);
    assert!(met.stopped && met.filled.abs() < 1e-12);
    let (x, _) = plan().stop_exit(&sale(&t, &e), 10_031);
    assert_eq!(
        (left.exit.t, left.exit.net.to_bits()),
        (x.t, x.net.to_bits())
    );
}

#[test]
fn a_short_mirrors_the_long() {
    let e = Entry { sd: -1, ..entry() };
    let t = tape(
        &[
            (1_000, 100.0, false),
            (9_990, 99.0, false),
            (9_995, 98.98, true),
            (10_050, 98.97, true),
        ],
        1_000.0,
    );
    let (left, met) = exit(&plan(), &sale(&t, &e), AT_ASK, 1_008);
    assert!((met.price - 98.98e8).abs() < 1.0 && (met.filled - 1.0).abs() < 1e-12);
    assert_eq!(left.exit.t, 10_050);
}

#[test]
fn the_ceiling_fills_at_once_and_the_tallies_add_by_span_and_side() {
    let e = entry();
    let t = book(&[(10_200, 100.9, true)], 1_000.0);
    let (left, met) = ceiling(&plan(), &sale(&t, &e));
    assert_eq!(left.exit.t, 10_000);
    assert!((left.exit.net - sale(&t, &e).net(101.02e8, MAKER)).abs() < 1e-12);
    let mut one = Tally {
        lots: 1.0,
        ..Tally::default()
    };
    // against today's market sale at 101.00
    one.colour_lot(&sale(&t, &e), &met, 101.0e8);
    assert!((one.gain_bps - (2.0 + 2.1)).abs() < 1e-9);
    assert!((one.usd - 100.0).abs() < 1e-12);
    let mut by = BTreeMap::new();
    by.insert("t100\tv4\tlong".to_owned(), one);
    let text = lines("2026-03-01_2026-03-31", &by);
    let mut sums = BTreeMap::new();
    for line in text.lines() {
        add(&mut sums, line).unwrap_or_else(|e| unreachable!("{e}"));
    }
    let row = sums[&("t100\tv4\tall".to_owned(), "feb-jul")];
    assert!((row.usd - 100.0).abs() < 1e-6 && (row.colour - 1.0).abs() < 1e-12);
    assert!(sums.contains_key(&("t100\tv4\tlong".to_owned(), "year")));
}
