//! TK-1125 trend filter, amendment A3 (PS-1427) item 9: tests of the episodes count.

use super::regimeepisodes::{merged_count, runs_of};

#[test]
fn a_run_is_consecutive_refused_fills_with_no_kept_fill_between() {
    let t = [10, 20, 30, 40, 50, 60, 70];
    let r = [true, true, false, true, false, false, true];
    assert_eq!(runs_of(&t, &r), vec![(10, 20, 2), (40, 40, 1), (70, 70, 1)]);
    assert!(runs_of(&t, &[false; 7]).is_empty());
    assert_eq!(runs_of(&t, &[true; 7]), vec![(10, 70, 7)]);
    assert!(runs_of(&[], &[]).is_empty());
}

#[test]
fn overlapping_run_intervals_of_the_parts_are_one_episode() {
    // three parts see the same wick with shifted entries, a second wick far later
    let iv = vec![
        (100, 200),
        (150, 260),
        (90, 120),
        (1000, 1010),
        (1005, 1020),
    ];
    assert_eq!(merged_count(iv), 2);
    // touching at one instant counts as one, a gap of one ms as two
    assert_eq!(merged_count(vec![(1, 5), (5, 9)]), 1);
    assert_eq!(merged_count(vec![(1, 5), (6, 9)]), 2);
    assert_eq!(merged_count(vec![]), 0);
}
