//! TK-1125 H-617: the signs of the histogram, the event bars and the give-back.

use super::early::{event_bars, event_reach, give_back, Turns};

/// Closes one bar each, read from the first; the bar's end is its number.
fn read(closes: &[f64], sd: f64, live_from: usize) -> Turns {
    let mut turns = Turns::new((2, 5, 3), sd);
    for (i, &c) in closes.iter().enumerate() {
        turns.push(c, i >= live_from, i64::try_from(i).unwrap());
    }
    turns
}

#[test]
fn the_turn_needs_a_growing_bar_first_and_reads_both_sides_alike() {
    // a long: the price falls (h against us and falling: no turn), flashes back (h grows), gives way (the turn)
    let closes = [100.0, 99.0, 98.0, 97.0, 96.0, 98.0, 99.0, 99.0, 98.0, 97.0];
    let long = read(&closes, 1.0, 3);
    let turn = long.turn.expect("a turn");
    assert!(turn > 5, "no turn while the price only fell: {turn}");
    let cross = long.zero.expect("a cross");
    assert!(cross <= turn);
    let mirrored: Vec<f64> = closes.iter().map(|c| 200.0 - c).collect();
    let short = read(&mirrored, -1.0, 3);
    assert_eq!((short.turn, short.zero), (long.turn, long.zero));
}

#[test]
fn bars_before_the_fill_give_no_sign() {
    let closes = [100.0, 99.0, 101.0, 102.0, 100.0, 99.0, 98.0, 97.0];
    let early = read(&closes, 1.0, 0);
    let late = read(&closes, 1.0, 6);
    assert!(early.turn.is_some_and(|t| t < 6));
    assert!(late.turn.is_none() && late.zero.is_none());
}

#[test]
fn an_event_bar_holds_so_many_prints_and_the_grid_places_the_fill_in_it() {
    assert_eq!(event_reach(0, 20), 520 * 20);
    assert_eq!(event_reach(750, 20), 520 * 20 + 15);
    let first = event_reach(500, 4);
    let t: Vec<i64> = (0..first + 400)
        .map(|i| i64::try_from(i).unwrap())
        .collect();
    // flat, then a rise from the fill and a fall
    let p: Vec<f64> = (0..first + 400)
        .map(|i| {
            let k = i64::try_from(i).unwrap() - i64::try_from(first).unwrap();
            100.0
                + f64::from(i32::try_from(k.clamp(0, 100) - (k - 100).clamp(0, 300)).unwrap())
                    * 0.01
        })
        .collect();
    let turns = event_bars(&t, &p, first, 500, 1.0, 4, i64::MAX);
    let zero = turns.zero.expect("a cross");
    let turn = turns.turn.expect("a turn");
    // a sign is known at the last print of its bar: two prints of the fill's bar stand before the fill
    let fill = i64::try_from(first).unwrap();
    assert_eq!((zero - fill - 1).rem_euclid(4), 0);
    assert!(zero >= fill && turn > zero);
    assert!(event_bars(&t, &p, first, 500, 1.0, 4, fill).turn.is_none());
}

#[test]
fn the_give_back_stands_only_from_its_arm() {
    let t = [0, 1, 2, 3, 4, 5];
    let p = [100.0, 100.8, 100.4, 101.2, 100.9, 100.6];
    let at = |share, arm| give_back(&t, &p, 0, (1.0, 100.0), (share, arm), 100);
    // +0.8 % never arms at 1 %; +1.2 % does, and half of it is back at +0.6 %
    assert_eq!(at(0.5, 0.01), Some(5));
    assert_eq!(at(0.2, 0.01), Some(4));
    assert_eq!(at(0.5, 0.015), None);
    assert_eq!(give_back(&t, &p, 0, (1.0, 100.0), (0.5, 0.01), 4), None);
}
