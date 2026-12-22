//! `book events`: the pairs, the cold lots, the cuts and the level of the largest difference on hand-made lots.

use super::events::{day_of, dense, group, largest, p_of, pair, quantile, scaled, Key, Lot, Lots};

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
        loss_s: 0.5,
        bars5: None,
        sig_s: None,
    }
}

/// Two grids: lots 1 and 2 shared, lot 3 cold in the row, lot 4 the base's alone, lot 5 the row's alone.
fn cells() -> (Lots, Lots) {
    let base: Lots = [
        (key(0, 1, 1), lot(0, 2.0, 30, false)),
        (key(1, -1, 2), lot(DAY, -4.0, 4, false)),
        (key(0, 1, 3), lot(0, 7.0, 30, false)),
        (key(0, 1, 4), lot(0, 100.0, 30, false)),
    ]
    .into();
    let row: Lots = [
        (key(0, 1, 1), lot(0, 5.0, 30, false)),
        (key(1, -1, 2), lot(DAY, -2.0, 30, false)),
        (key(0, 1, 3), lot(0, -50.0, 4, true)),
        (key(0, 1, 5), lot(0, 1.0, 30, false)),
    ]
    .into();
    (base, row)
}

#[test]
fn the_pair_is_the_shared_warm_lots_and_the_sums_are_over_the_grids() {
    let (base, row) = cells();
    let days = [day_of(0, 0), day_of(DAY, 0)];
    assert_eq!(days, [0, 1]);
    let x = pair(&base, &row, 0, &|_| true, 2, &days, 0);
    assert_eq!((x.shared, x.cold), (3, 1));
    // a third of the shared lots is cold: not counted
    assert!(!x.counted());
    assert_eq!((x.usd, x.diff()), ([-1.0, 1.5], 2.5));
    assert_eq!(x.all, [52.5, -23.0]);
    // lot 4 is the base's alone: one lot and 100 $, over two grids
    assert_eq!(x.unpaired, [0.5, 50.0]);
    assert_eq!(x.by_day, [1.5, 1.0]);
    assert_eq!(x.per_trade, [-1.0, 1.5]);
    assert_eq!(
        (x.wins, x.secs, x.loss_s, x.stop),
        ([0.5, 0.5], [[2.0; 2]; 3], [[0.5; 2]; 3], [0.5, 0.0])
    );
    assert_eq!((x.win_loss, x.mean_loss), ([0.5, 2.5], [-4.0, -2.0]));
    assert_eq!(x.worst, [-4.0, -2.0]);
    let long = pair(&base, &row, 1, &|_| true, 2, &days, 0);
    assert_eq!((long.shared, long.cold, long.diff()), (2, 1, 1.5));
    let one = pair(&base, &row, 0, &|k| k.5 == "2", 2, &days, 0);
    assert_eq!((one.shared, one.diff(), one.unpaired), (1, 1.0, [0.0, 0.0]));
}

#[test]
fn the_dense_quarter_is_the_lots_with_most_bars_of_the_flow_row() {
    let (base, _) = cells();
    let flow: Lots = base
        .iter()
        .zip([3, 9, 1, 2])
        .map(|((k, l), n)| {
            (
                k.clone(),
                Lot {
                    bars5: Some(n),
                    ..*l
                },
            )
        })
        .collect();
    let thick = dense(&base, &flow);
    assert_eq!(thick.len(), 1);
    assert!(flow
        .iter()
        .filter(|(k, _)| thick.contains(*k))
        .all(|(_, l)| l.bars5 == Some(9)));
    assert_eq!(quantile(vec![4.0, 1.0, 2.0, 3.0], 0.5), 2.5);
    assert_eq!(quantile(vec![4.0, 1.0, 2.0, 3.0], 0.25), 1.75);
    assert_eq!(quantile(vec![7.0], 0.75), 7.0);
}

#[test]
fn a_base_against_itself_is_zero_and_every_pattern_reaches_it() {
    let (base, _) = cells();
    let x = pair(&base, &base, 0, &|_| true, 2, &[0, 1], 0);
    assert!(x.counted());
    assert_eq!((x.diff(), x.by_day.clone()), (0.0, vec![0.0, 0.0]));
    let max = largest(&[scaled(&x.by_day)], 100, 7);
    assert_eq!((max.len(), p_of(&max, 0.0, true)), (4, 1.0));
}

#[test]
fn the_largest_takes_one_sign_per_day_for_every_row_in_units_of_its_own_error() {
    // the second row is the first one's mirror, a thousand times larger: in its own error it is the same size
    let (a, b): ([f64; 2], [f64; 2]) = ([3.0, 4.0], [-3000.0, -4000.0]);
    assert_eq!(scaled(&a), [0.6, 0.8]);
    let max = largest(&[scaled(&a), scaled(&b)], 1_000, 1125);
    // all four patterns: |+-0.6 +-0.8| = 0.2, 0.2, 1.4, 1.4
    assert_eq!(max.len(), 4);
    for (got, want) in max.iter().zip([0.2, 0.2, 1.4, 1.4]) {
        assert!((got - want).abs() < 1e-12, "{max:?}");
    }
    assert_eq!(p_of(&max, max[2], true), 0.5);
    // above 20 days the patterns are drawn
    let long = vec![scaled(&[1.0; 21])];
    assert_eq!(largest(&long, 500, 1).len(), 500);
    assert_eq!(
        group("12:101-103,7").unwrap(),
        (12, vec![101, 102, 103, 7], None)
    );
    assert_eq!(group("12:101@105").unwrap(), (12, vec![101], Some(105)));
}
