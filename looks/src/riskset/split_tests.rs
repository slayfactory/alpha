//! TK-1125 H-603: the histogram's events and one lot under the plans.

use super::lots::Lot;
use super::split::{events, plans, play, Path1, Place, Plan};

/// A long lot bought at 100 at ms 0 with the price step 0.1, its stop at 98.
fn lot() -> Lot {
    Lot {
        grid: 250,
        coin: "A".to_string(),
        sd: 1,
        t_in: 1_000_000,
        t_out: 1_001_000,
        t_arrive: 1_000_000,
        flight: 4,
        p_in: 100.0,
        p_out: f64::NAN,
        how: String::new(),
        stop_px: 98.0,
        size: 100.0,
        net: 0.0,
        extreme: 98.0,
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

/// Prints `(ms after the fill, price, the buyer was the maker)`, 1 000 $ each, with W and Z2 where asked.
fn path(prints: &[(i64, f64, bool)], w: Option<i64>, z2: Option<i64>) -> Path1 {
    Path1 {
        t: prints.iter().map(|x| 1_000_000 + x.0).collect(),
        p: prints.iter().map(|x| x.1).collect(),
        bm: prints.iter().map(|x| x.2).collect(),
        usd: vec![1_000.0; prints.len()],
        z1: None,
        w: w.map(|t| 1_000_000 + t),
        z2: z2.map(|t| 1_000_000 + t),
    }
}

fn plan(parts: Vec<(f64, Place)>, rest: Place, moves: bool) -> Plan {
    Plan {
        name: String::new(),
        parts,
        rest,
        moves,
    }
}

fn dollars(x: &[(i64, f64, f64)]) -> f64 {
    x.iter().map(|p| p.2).sum()
}

#[test]
fn a_stop_before_the_bar_ends_takes_the_whole_lot() {
    let x = path(
        &[(10, 97.0, true), (20, 97.0, true), (600, 101.0, true)],
        Some(500),
        None,
    );
    let d = play(&lot(), &x, &plan(Vec::new(), Place::W, false), 100.0, 3.0);
    // sold at 97 less 2 steps of 0.1, taker fees 4.9 bps on the whole size
    let want = 100.0 * (96.8 / 100.0 - 1.0) - 100.0 * 4.9e-4;
    assert!((dollars(&d.pieces) - want).abs() < 1e-9, "{:?}", d.pieces);
}

#[test]
fn half_at_the_limit_and_the_moved_stop_saves_the_rest() {
    // a taker's buy a step past 102.5, then down through the entry, then W much later
    let prints = [
        (20, 102.6, false),
        (100, 99.9, true),
        (200, 99.9, true),
        (900, 97.0, true),
        (2_000, 97.0, true),
    ];
    let x = path(&prints, Some(1_000), None);
    let stays = play(
        &lot(),
        &x,
        &plan(vec![(0.5, Place::Pct(250))], Place::W, false),
        100.0,
        3.0,
    );
    let moved = play(
        &lot(),
        &x,
        &plan(vec![(0.5, Place::Pct(250))], Place::W, true),
        100.0,
        3.0,
    );
    let take = 0.5 * (102.5 - 100.0) - 0.5 * (102.5 + 100.0) * 1.4e-4;
    // the stored stop: triggered at 900, sold at 97 less the slip; the moved one: at 99.9, sold there
    let rest = |px: f64| 50.0 * (px / 100.0 - 1.0) - 50.0 * 4.9e-4;
    assert!(
        (dollars(&stays.pieces) - take - rest(96.8)).abs() < 1e-9,
        "{:?}",
        stays.pieces
    );
    assert!(
        (dollars(&moved.pieces) - take - rest(99.7)).abs() < 1e-9,
        "{:?}",
        moved.pieces
    );
    assert_eq!(moved.filled, [true]);
}

#[test]
fn a_part_at_w_and_the_rest_held_to_z2_says_how_long_it_waited() {
    let prints = [
        (10, 101.0, true),
        (510, 103.0, true),
        (1_510, 102.0, true),
        (1_600, 102.0, true),
    ];
    let x = path(&prints, Some(500), Some(1_500));
    let d = play(
        &lot(),
        &x,
        &plan(vec![(0.5, Place::W)], Place::Z2, false),
        100.0,
        3.0,
    );
    assert_eq!(d.waited, Some(1_010));
    assert_eq!(d.pieces.len(), 2);
}

#[test]
fn z1_is_the_cross_after_the_fill_and_w_the_first_weaker_bar() {
    // a flat warm-up, then a fall (the histogram under zero), then a rise and a turn: one print a bar, the last proves the rest
    let mut t = Vec::new();
    let mut p = Vec::new();
    let mut at = 0i64;
    let mut say = |price: f64| {
        t.push(at);
        p.push(price);
        at += 250;
    };
    (0..400).for_each(|_| say(100.0));
    (0..40).for_each(|i| say(100.0 - 0.05 * f64::from(i)));
    (0..60).for_each(|i| say(98.0 + 0.2 * f64::from(i)));
    (0..200).for_each(|i| say(110.0 - 0.3 * f64::from(i)));
    let t_in = 420 * 250;
    let (z1, w, z2) = events(&t, &p, 1.0, t_in, 0);
    let (z1, w, z2) = (z1.map(|z| z.0), w.unwrap_or(0), z2.unwrap_or(0));
    let z1 = z1.unwrap_or(i64::MAX);
    assert!(z1 > t_in && w > z1 && z2 >= w, "{z1} {w} {z2}");
}

#[test]
fn the_rows_are_one_without_a_part_and_forty_places_three_more_under_each_stop_and_six_past_the_edges(
) {
    assert_eq!(plans().len(), 1 + 2 * (10 * 4 + 3) + 3 * 2);
}

#[test]
fn a_grid_has_the_offset_its_run_was_made_with() {
    let got: Vec<i64> = [0, 250, 500, 750]
        .into_iter()
        .filter_map(|g| super::split::offset(g).ok())
        .collect();
    assert_eq!(got, [125, 187, 0, 62]);
}

#[test]
fn a_market_order_takes_the_levels_from_the_best_and_the_rest_at_the_last() {
    // 10 coins rest at 100, 20 at 99
    let levels = [(100.0, 1_000.0), (99.0, 2_980.0)];
    let (price, all) = super::exitwalk::taken(&levels, 15.0).unwrap_or((0.0, false));
    assert!(all && (price - (1_000.0 + 495.0) / 15.0).abs() < 1e-9);
    let (price, all) = super::exitwalk::taken(&levels, 40.0).unwrap_or((0.0, true));
    assert!(!all && (price - (1_000.0 + 1_980.0 + 990.0) / 40.0).abs() < 1e-9);
    assert_eq!(super::exitwalk::taken(&[], 1.0), None);
}

#[test]
fn a_level_better_than_our_print_is_gone_and_no_order_beats_it() {
    let levels = [(100.0, 1_000.0), (99.0, 2_980.0)];
    // the tape sold at 99: the 100 bid is gone
    let (price, all) = super::exitwalk::through(&levels, 10.0, true, 99.0).unwrap_or((0.0, false));
    assert!(all && (price - 99.0).abs() < 1e-9);
    // a print above the book leaves the book's own price
    let (price, _) = super::exitwalk::through(&levels, 10.0, true, 101.0).unwrap_or((0.0, false));
    assert!((price - 100.0).abs() < 1e-9);
}
