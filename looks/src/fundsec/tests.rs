//! The fill rule and the rounding.

use super::pred::{formula, period_hours, HOUR_MS};
use super::sim::{
    exit, limit_price, market_entry, market_exit, place, round_to, Exit, Order, Placed, Position,
    Tape,
};

fn tape(rows: &[(i64, i64)]) -> Tape {
    let mut t = Tape::default();
    for &(ms, p) in rows {
        t.push(ms, p, 100.0, true);
    }
    t
}

#[test]
fn a_buy_rounds_down_a_sale_rounds_up() {
    assert_eq!(round_to(1234.7, 10, true), 1230);
    assert_eq!(round_to(1234.7, 10, false), 1240);
    assert_eq!(round_to(1230.0, 10, true), 1230);
    assert_eq!(round_to(1230.0, 10, false), 1230);
    // 1.25 rates of 1 % under 100 000: the price falls, the order buys
    assert_eq!(limit_price(100_000, 0.01, 1.25, 1, 100), 98_700);
    assert_eq!(limit_price(100_000, 0.01, 1.25, -1, 100), 101_300);
}

const BUY: Order = Order {
    side: 1,
    price: 990,
    arrive: 100,
    dead: 200,
};

#[test]
fn filled_only_by_a_print_beyond_the_price() {
    let t = tape(&[(90, 1_000), (110, 990), (150, 989)]);
    assert_eq!(place(&t, &BUY), Placed::Filled(150));
    // a touch is not a fill, and nothing after the cancel is
    let t = tape(&[(90, 1_000), (110, 990), (201, 900)]);
    assert_eq!(place(&t, &BUY), Placed::NotFilled);
    // nor a print at the moment the order arrives
    let t = tape(&[(100, 1_000), (201, 900)]);
    assert_eq!(place(&t, &BUY), Placed::NotFilled);
}

#[test]
fn post_only_refuses_a_price_already_passed() {
    let t = tape(&[(90, 989), (150, 980)]);
    assert_eq!(place(&t, &BUY), Placed::Refused);
}

#[test]
fn a_market_order_gets_the_worst_print_of_20_ms() {
    let t = tape(&[(0, 1_000), (105, 995), (120, 1_010), (126, 900)]);
    assert_eq!(market_exit(&t, 104, 1), Some(995));
    assert_eq!(market_entry(&t, 104, 1), Some(1_010));
    assert_eq!(market_exit(&t, 130, 1), Some(900));
}

fn position() -> Position {
    Position {
        side: 1,
        entry: 98_700,
        filled: 1_000,
        flight: 4,
        reference: 100_000,
        rate: 0.01,
        k: 1.25,
        step: 100,
    }
}

#[test]
fn the_take_needs_a_print_beyond_it_and_the_stop_goes_by_market() {
    let how = Exit::Take {
        level: 1.0,
        stop: Some(1.0),
    };
    // the take is 99 000: a touch does not fill it, the next print beyond does
    let t = tape(&[
        (999, 98_700),
        (1_000, 98_600),
        (2_000, 99_000),
        (3_000, 99_100),
    ]);
    let c = exit(&t, &position(), how).unwrap_or_default();
    assert!((c.net - ((99_000.0 / 98_700.0 - 1.0) * 100.0 - 0.014 - 0.014)).abs() < 1e-9);
    // the stop is 98 400 (the take's distance): it sends a market order, filled at the worst print after it arrives
    let t = tape(&[
        (1_000, 98_600),
        (2_000, 98_400),
        (2_010, 98_000),
        (3_000, 99_100),
    ]);
    let c = exit(&t, &position(), how).unwrap_or_default();
    assert!((c.net - ((98_000.0 / 98_700.0 - 1.0) * 100.0 - 0.014 - 0.035)).abs() < 1e-9);
    // a guarded exit: the stop two rates away is not touched, out by market after the time
    let guard = Exit::Guarded {
        ms: 10_000,
        rates: 2.0,
        price: super::sim::Price::Worst,
    };
    let c = exit(&t, &position(), guard).unwrap_or_default();
    assert!((c.stop - 2.0).abs() < 1e-9);
    // a take beyond the entry does not exist
    let near = Position {
        k: 1.0,
        ..position()
    };
    assert!(exit(&t, &near, how).is_none());
}

#[test]
fn a_cut_keeps_the_minutes_around_a_stamp_and_comes_back_as_written() {
    let day = 20_727 * super::DAY_MS;
    // a stamp at midnight needs the day before; its control half an hour back too
    let stamps = std::collections::BTreeMap::from([("A".to_string(), vec![day])]);
    let want = super::cut::wanted(&stamps);
    let before = want
        .get(&("A".to_string(), 20_726))
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        before.spans,
        vec![
            (day - 32 * 60_000, day - 25 * 60_000),
            (day - 2 * 60_000, day)
        ]
    );
    let own = want
        .get(&("A".to_string(), 20_727))
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        own.spans,
        vec![
            (day, day + 5 * 60_000),
            (day + 28 * 60_000, day + 35 * 60_000)
        ]
    );
    assert_eq!(own.stamps, vec![day]);
    let mut c = super::cut::Cut::default();
    c.tape.push(day + 5, 123_456, 7.25, true);
    c.tape.push(day + 9, 123_400, 0.1, false);
    c.steps.insert(day, (3, 100));
    let file = std::env::temp_dir().join(format!("fundsec-{}.cut", std::process::id()));
    super::cut::save(&file, &c).unwrap_or_default();
    let back = super::cut::load(&file).unwrap_or_default();
    assert_eq!(
        (back.tape.t, back.tape.p, back.steps),
        (c.tape.t, c.tape.p, c.steps)
    );
    assert_eq!(back.tape.v, c.tape.v);
    assert_eq!(back.tape.seller, c.tape.seller);
    let _ = std::fs::remove_file(file);
}

#[test]
fn a_rate_over_the_cap_is_cut_and_the_cap_of_a_month_comes_from_paid_rates() {
    use super::pred::{at_cap, month_caps, under, CAP_2026};
    assert!((under(-0.104, Some(CAP_2026)) + 0.02).abs() < 1e-12);
    assert!((under(0.025, Some(CAP_2026)) - 0.02).abs() < 1e-12);
    assert!((under(-0.011, Some(CAP_2026)) + 0.011).abs() < 1e-12);
    assert!(at_cap(-0.02, Some(CAP_2026)) && !at_cap(-0.019, Some(CAP_2026)));
    // 1 January 2025: three stamps on 0.75 % make it the month's cap; February's largest stands once and is none
    let jan = 20_089 * super::DAY_MS;
    let feb = jan + 31 * super::DAY_MS;
    let paid = std::collections::BTreeMap::from([
        (jan, -0.0075),
        (jan + HOUR_MS, -0.0075),
        (jan + 2 * HOUR_MS, 0.0075),
        (jan + 3 * HOUR_MS, -0.001),
        (feb, -0.012),
        (feb + HOUR_MS, -0.004),
    ]);
    let caps = month_caps(&paid);
    assert_eq!(caps.len(), 1);
    assert_eq!(caps.get("2025-01"), Some(&0.0075));
}

#[test]
fn one_deposit_takes_the_first_and_leaves_what_does_not_fit() {
    let taken = super::cells::first_come(&[
        (0, 100, 300.0),
        (1, 100, 300.0),
        (2, 100, 200.0),
        (100, 200, 500.0),
    ]);
    assert_eq!(taken, vec![true, false, true, true]);
}

#[test]
fn the_formula_and_the_period() {
    // a premium of -1 %: the interest is clamped, one eighth for a one-hour period
    assert!((formula(-0.01, 1) - (-0.0095 / 8.0)).abs() < 1e-12);
    assert!((formula(0.0001, 8) - 0.0001).abs() < 1e-12);
    let s = [0, 4 * HOUR_MS, 8 * HOUR_MS, 9 * HOUR_MS];
    assert_eq!(period_hours(&s, 0), 4);
    assert_eq!(period_hours(&s, 9 * HOUR_MS), 1);
}

#[test]
fn the_trades_cancel_and_stop() {
    use super::run::VARIANTS;
    use super::sim::{Price, EXITS};
    use super::trade::{EXIT, K, VARIANT};
    let var = VARIANTS[VARIANT];
    assert_eq!((var.shift, var.flight, var.cancel), (0, 4, 500));
    assert!((super::run::KS[K] - 1.25).abs() < 1e-12);
    let stamp = 100_000;
    let order = Order {
        side: 1,
        price: 98_700,
        arrive: stamp - 6,
        dead: stamp + var.cancel + var.flight,
    };
    // the cancel reaches the book at T + 0.504 s: a print then fills, one later does not
    let t = tape(&[(stamp - 50, 100_000), (stamp + 504, 98_600)]);
    assert_eq!(place(&t, &order), Placed::Filled(stamp + 504));
    let t = tape(&[(stamp - 50, 100_000), (stamp + 505, 98_600)]);
    assert_eq!(place(&t, &order), Placed::NotFilled);
    let how = EXITS[EXIT].1;
    assert!(matches!(
        how,
        Exit::Guarded { ms: 10_000, rates, price: Price::Worst } if (rates - 1.0).abs() < 1e-12
    ));
    // entry 98 700, one rate of 1 %: the stop is 97 700; hit, it is the only way out, the print 10 s after the fill is not used
    let t = tape(&[
        (1_000, 98_600),
        (2_000, 97_700),
        (2_010, 97_500),
        (11_004, 99_900),
    ]);
    let c = exit(&t, &position(), how).unwrap_or_default();
    assert!(c.hit);
    assert!((c.net - ((97_500.0 / 98_700.0 - 1.0) * 100.0 - 0.014 - 0.035)).abs() < 1e-9);
    // not hit: out by the clock, a fall after that changes nothing
    let t = tape(&[(1_000, 98_600), (10_000, 99_000), (12_000, 90_000)]);
    let c = exit(&t, &position(), how).unwrap_or_default();
    assert!(!c.hit);
    assert!((c.net - ((99_000.0 / 98_700.0 - 1.0) * 100.0 - 0.014 - 0.035)).abs() < 1e-9);
}

#[test]
fn the_bulk_is_the_steepest_10_ms_of_the_stamps_mean_move() {
    let stamp = 100_000;
    // a negative rate of 1 %: the price falls; a first tick at 40 ms, the fall between 300 and 305 ms
    let coin = |rows: &[(i64, i64)]| super::side::Jump {
        coin: 0,
        rate: -0.01,
        t: stamp,
        dir: -1,
        at: None,
        tape: tape(rows),
    };
    let a = coin(&[
        (stamp - 50, 100_000),
        (stamp + 40, 99_900),
        (stamp + 300, 99_600),
        (stamp + 305, 99_100),
    ]);
    let start = super::saleacct::bulk_start(&[&a]);
    // the first 10 ms that hold both prints of the fall
    assert_eq!(start, Some(295));
    // nothing to date when 1 s after T the price has not moved by 0.3 of the rate
    let flat = coin(&[(stamp - 50, 100_000), (stamp + 40, 99_900)]);
    assert_eq!(super::saleacct::bulk_start(&[&flat]), None);
}
