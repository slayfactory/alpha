//! `book events`: the pairs, the cold lots and the level of the largest difference on hand-made lots.

use super::events::{block_of, group, largest, p_of, pair, Key, Lot, Lots};

const DAY: i64 = 86_400_000;

fn key(grid: usize, side: i8, ie: u32) -> Key {
    (
        grid,
        "2026-12".into(),
        "X".into(),
        side,
        "1".into(),
        ie.to_string(),
        "0".into(),
    )
}

fn lot(t_in: i64, usd: f64, how: u8, cold: bool) -> Lot {
    Lot {
        t_in,
        t_out: t_in + 2_000,
        how,
        usd,
        mfe: 10.0,
        mae: -5.0,
        cold,
    }
}

/// Two grids: lots 1 and 2 shared, lot 3 cold in the row, lot 4 the base's alone, lot 5 the row's alone.
fn cells() -> (Lots, Lots) {
    let base: Lots = [
        (key(0, 1, 1), lot(0, 2.0, 30, false)),
        (key(1, -1, 2), lot(3 * DAY, -4.0, 4, false)),
        (key(0, 1, 3), lot(0, 7.0, 30, false)),
        (key(0, 1, 4), lot(0, 100.0, 30, false)),
    ]
    .into();
    let row: Lots = [
        (key(0, 1, 1), lot(0, 5.0, 30, false)),
        (key(1, -1, 2), lot(3 * DAY, -2.0, 30, false)),
        (key(0, 1, 3), lot(0, -50.0, 4, true)),
        (key(0, 1, 5), lot(0, 1.0, 30, false)),
    ]
    .into();
    (base, row)
}

#[test]
fn the_pair_is_the_shared_warm_lots_and_the_sums_are_over_the_grids() {
    let (base, row) = cells();
    let blocks = [block_of(0, 0), block_of(3 * DAY, 0)];
    assert_eq!(blocks, [0, 1]);
    let x = pair(&base, &row, 0, 2, &blocks, 0);
    assert_eq!((x.shared, x.cold), (3, 1));
    // a third of the shared lots is cold: not counted
    assert!(!x.counted());
    assert_eq!((x.usd, x.diff()), ([-1.0, 1.5], 2.5));
    assert_eq!(x.all, [52.5, -23.0]);
    assert_eq!(x.by_block, [1.5, 1.0]);
    assert_eq!(x.per_trade, [-1.0, 1.5]);
    assert_eq!(
        (x.wins, x.secs, x.stop),
        ([0.5, 0.5], [2.0, 2.0], [0.5, 0.0])
    );
    assert_eq!(x.win_loss, [0.5, 2.5]);
    let long = pair(&base, &row, 1, 2, &blocks, 0);
    assert_eq!((long.shared, long.cold, long.diff()), (2, 1, 1.5));
}

#[test]
fn a_base_against_itself_is_zero_and_no_draw_beats_it() {
    let (base, _) = cells();
    let blocks = [0, 1];
    let x = pair(&base, &base, 0, 2, &blocks, 0);
    assert!(x.counted());
    assert_eq!((x.diff(), x.by_block.clone()), (0.0, vec![0.0, 0.0]));
    let max = largest(&[&x.by_block], 100, 7);
    assert_eq!(p_of(&max, x.diff()), 1.0);
}

#[test]
fn the_largest_of_signed_blocks_takes_one_sign_per_block_for_every_row() {
    // the second row is the first one's mirror: whatever the signs, the largest is the absolute value of the first
    let (a, b): ([f64; 2], [f64; 2]) = ([1.0, 2.0], [-1.0, -2.0]);
    let max = largest(&[&a, &b], 1_000, 1125);
    assert!(max.iter().all(|&m| m == 1.0 || m == 3.0));
    // |+-1 +-2| = 3 in half of the draws
    let share = p_of(&max, 3.0);
    assert!((0.4..0.6).contains(&share), "{share}");
    assert_eq!(group("12:101-103,7").unwrap(), (12, vec![101, 102, 103, 7]));
}
