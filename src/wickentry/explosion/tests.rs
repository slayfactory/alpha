//! Hand tapes: the event, the order moved `LAT_MS` late, a refused send, the fill, the stop and the take; cutting the prints after T changes nothing before T.

use super::detect::{events, Event, FAST5, LOCK_MS, MAIN, SLOW};
use super::sim::{back, bracket, market, pullback, HALF, HOLD_MS, KILL_MS};
use crate::wickentry::newhighs::event::Tape;
use crate::wickwalk::num::f64_from_i64;

/// `(ms, price, aggressor sells)`.
fn tape(rows: &[(i64, i64, bool)]) -> Tape {
    let mut out = Tape::default();
    for &(t, p, bm) in rows {
        out.t.push(t);
        out.p.push(p);
        out.pf.push(f64_from_i64(p) / 1e8);
        out.v.push(1.0);
        out.bm.push(bm);
    }
    out
}

/// 1 000 -> 1 100 in 60 s (10 %): the event at 1 100.
fn rise() -> Vec<(i64, i64, bool)> {
    vec![
        (0, 1_000, false),
        (30_000, 1_050, false),
        (60_000, 1_100, false),
    ]
}

#[test]
fn the_event_needs_the_leg_within_the_window() {
    let t = tape(&rise());
    let e = events(&t, MAIN, 1);
    assert_eq!(e.len(), 1);
    assert_eq!((e[0].t, e[0].origin, e[0].ext), (60_000, 1_000, 1_100));
    // the low is older than 120 s: no event of 10 %; 1 100 from 1 050 is under 5 % too
    let slow = tape(&[(0, 1_000, false), (130_000, 1_100, false)]);
    assert!(events(&slow, MAIN, 1).is_empty());
    assert!(events(&slow, FAST5, 1).is_empty());
    assert!(events(&t, MAIN, -1).is_empty());
}

#[test]
fn a_fall_is_the_mirror() {
    let t = tape(&[(0, 1_100, true), (50_000, 990, true)]);
    let e = events(&t, MAIN, -1);
    assert_eq!((e.len(), e[0].origin, e[0].ext), (1, 1_100, 990));
}

#[test]
fn one_event_until_thirty_quiet_minutes() {
    let mut rows = rise();
    rows.push((61_000, 1_300, false));
    rows.push((61_000 + LOCK_MS + 1_000, 1_000, false));
    rows.push((61_000 + LOCK_MS + 2_000, 1_200, false));
    let e = events(&tape(&rows), MAIN, 1);
    assert_eq!(e.len(), 2);
    assert_eq!(e[1].origin, 1_000);
}

#[test]
fn slow_legs_are_those_not_made_in_ten_minutes() {
    let slow = tape(&[(0, 1_000, false), (700_000, 1_100, false)]);
    assert_eq!(events(&slow, SLOW, 1).len(), 1);
    let quick = tape(&[
        (0, 1_000, false),
        (700_000, 1_000, false),
        (760_000, 1_100, false),
    ]);
    assert!(events(&quick, SLOW, 1).is_empty());
}

fn ev(t: &Tape) -> Event {
    events(t, MAIN, 1)[0]
}

#[test]
fn the_order_rests_at_half_and_is_filled_by_a_sell_beyond_it() {
    let mut rows = rise();
    rows.extend([
        (61_000, 1_070, true),
        // a buyer's print under the limit fills nothing; a print at the limit does not pass it
        (62_000, 1_040, false),
        (63_000, 1_050, true),
        (64_000, 1_040, true),
    ]);
    let t = tape(&rows);
    let p = pullback(&t, &ev(&t), HALF, 1);
    let f = p.fill.expect("filled");
    assert_eq!(
        (f.price, f.ext, f.print, f.t),
        (1_050, 1_100, 1_040, 64_000)
    );
    assert_eq!(back(1_000, 1_100, HALF.stop, 1), 1_016);
    assert_eq!(p.refused, 0);
}

#[test]
fn a_new_extreme_moves_the_order_four_ms_late() {
    let mut rows = rise();
    rows.extend([
        (61_000, 1_200, false),
        // 2 ms after the new high the old limit (1 050) still stands: this print fills nothing, it is above it
        (61_002, 1_150, true),
        (61_010, 1_080, true),
    ]);
    let t = tape(&rows);
    let f = pullback(&t, &ev(&t), HALF, 1).fill.expect("filled");
    assert_eq!((f.price, f.ext, f.t), (1_100, 1_200, 61_010));
}

#[test]
fn a_send_under_the_market_is_refused_and_sent_again() {
    let mut rows = rise();
    // the price is under the limit when the first send arrives at 60 004
    rows.extend([
        (60_002, 1_040, true),
        (60_010, 1_060, false),
        (60_100, 1_080, false),
        (61_000, 1_040, true),
    ]);
    let t = tape(&rows);
    let p = pullback(&t, &ev(&t), HALF, 1);
    assert_eq!(p.refused, 1);
    assert_eq!(p.fill.map(|f| (f.price, f.t)), Some((1_050, 61_000)));
}

#[test]
fn the_order_is_taken_back_ten_minutes_after_the_last_extreme() {
    let mut rows = rise();
    rows.push((60_000 + KILL_MS + 100, 1_040, true));
    let t = tape(&rows);
    assert_eq!(pullback(&t, &ev(&t), HALF, 1).fill, None);
}

#[test]
fn the_future_changes_nothing_before_it() {
    let mut rows = rise();
    rows.extend([(61_000, 1_070, true), (64_000, 1_040, true)]);
    let whole = tape(&rows);
    let mut more = rows.clone();
    more.extend([(65_000, 2_000, false), (66_000, 500, true)]);
    let longer = tape(&more);
    assert_eq!(events(&whole, MAIN, 1)[0], events(&longer, MAIN, 1)[0]);
    let a = pullback(&whole, &ev(&whole), HALF, 1).fill;
    let b = pullback(&longer, &ev(&longer), HALF, 1).fill;
    assert_eq!(a, b);
    // and cutting after T leaves the event of T
    let cut = tape(&rows[..3]);
    assert_eq!(events(&cut, MAIN, 1), events(&whole, MAIN, 1));
}

#[test]
fn stop_take_and_time() {
    let t = tape(&[
        (0, 1_050, true),
        (10, 1_101, false),
        (20, 1_010, true),
        (30, 1_000, true),
    ]);
    let take = bracket(&t, (0, 0), 1, 1_016, Some(1_100), (HOLD_MS, "time"));
    assert_eq!((take.how, take.price), ("take", 1_100));
    // without the take: the touch at 20, the market sell arrives at 24, the next seller's print
    let stop = bracket(&t, (0, 0), 1, 1_016, None, (HOLD_MS, "time"));
    assert_eq!((stop.how, stop.price, stop.t), ("stop", 1_000, 30));
    let time = bracket(&t, (0, 0), 1, 900, None, (15, "time"));
    assert_eq!((time.how, time.t), ("time", 20));
}

#[test]
fn the_take_rests_four_ms_after_the_fill() {
    // beyond the target and back before it arrives: no take
    let back_in_time = tape(&[
        (0, 1_050, true),
        (2, 1_101, false),
        (3, 1_050, true),
        (6, 1_060, false),
    ]);
    let x = bracket(
        &back_in_time,
        (0, 0),
        1,
        1_016,
        Some(1_100),
        (HOLD_MS, "time"),
    );
    assert_eq!(x.how, "end");
    // still beyond when it arrives: the market, at the worst of our side
    let past = tape(&[(0, 1_050, true), (2, 1_101, false), (6, 1_103, true)]);
    let x = bracket(&past, (0, 0), 1, 1_016, Some(1_100), (HOLD_MS, "time"));
    assert_eq!((x.how, x.price, x.t), ("through", 1_103, 6));
}

#[test]
fn a_market_order_pays_the_worst_of_our_side_in_the_first_ms() {
    let t = tape(&[
        (5, 1_200, false),
        (8, 1_010, true),
        (8, 990, true),
        (9, 900, true),
    ]);
    assert_eq!(market(&t, 4, false), (2, 990));
    assert_eq!(market(&t, 4, true), (0, 1_200));
}
