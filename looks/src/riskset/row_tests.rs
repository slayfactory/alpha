use super::row::{falls, ratio_band, wider, yes};

#[test]
fn falls_are_counted_from_one_high_to_the_next() {
    // +3, -2 (fall 2), +2 (a new high), -1, -3, +1 (fall 4), then +5 (a new high), -1 at the end
    let path = [3.0, -2.0, 2.0, -1.0, -3.0, 1.0, 5.0, -1.0];
    let exits: Vec<(i64, f64)> = (0..).zip(path).collect();
    assert_eq!(falls(&exits), vec![4.0, 2.0, 1.0]);
    assert!(falls(&[]).is_empty());
}

#[test]
fn the_ratio_of_equal_sides_is_one_in_every_draw() {
    let units = vec![((2.0, 1.0), (2.0, 1.0)), ((0.0, 3.0), (0.0, 3.0))];
    let band = ratio_band(&units);
    assert!(band.iter().all(|x| (x - 1.0).abs() < 1e-12), "{band:?}");
    let twice = vec![((4.0, 1.0), (2.0, 1.0)); 5];
    assert!(ratio_band(&twice).iter().all(|x| (x - 2.0).abs() < 1e-12));
}

#[test]
fn the_wider_band_answers_and_the_yes_asks_both() {
    assert_eq!(wider([1.2, 1.3, 1.4], [1.0, 1.3, 1.6]), [1.0, 1.3, 1.6]);
    assert!(yes(1.01, 80.0, 100.0));
    assert!(!yes(1.0, 100.0, 100.0));
    assert!(!yes(1.5, 79.0, 100.0));
}
