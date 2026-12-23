//! `book short` (TK-1125, PS-1515): the word by its letter and the turn short of the extreme.

use super::*;

#[test]
fn a_candidate_needs_the_fine_band_the_sum_over_all_and_the_equal_sd() {
    // 2.8 SE of 28 = one SE of 10
    assert_eq!(
        word(40.0, 5.0, 80.0, 28.0, 1.0, 101.0, 100.0),
        "a candidate"
    );
    assert_eq!(
        word(30.0, 5.0, 60.0, 28.0, 1.0, 101.0, 100.0),
        "worth a row on the new days"
    );
    assert_eq!(
        word(40.0, 5.0, 80.0, 28.0, -1.0, 101.0, 100.0),
        "not told apart"
    );
    assert_eq!(
        word(40.0, 5.0, 80.0, 28.0, 1.0, 99.0, 100.0),
        "not told apart"
    );
    assert_eq!(word(-40.0, -80.0, -5.0, 28.0, 1.0, 99.0, 100.0), "below");
}

#[test]
fn the_turn_is_the_nearest_print_to_the_extreme_long_and_short() {
    let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-9);
    // a buy under a fall to 100: the nearest print 100.2 is 0.2 % short of it
    assert!(near(
        short_of_extreme(1, 100.0, [101.0, 100.2, 100.9].into_iter()),
        0.2
    ));
    // a sell over a rise to 100: 99.7 is 0.3 % short, 100.1 is beyond
    assert!(near(
        short_of_extreme(-1, 100.0, [99.0, 99.7].into_iter()),
        0.3
    ));
    assert!(near(
        short_of_extreme(-1, 100.0, [99.0, 100.1].into_iter()),
        -0.1
    ));
    assert!(short_of_extreme(1, 100.0, std::iter::empty()).is_none());
}
