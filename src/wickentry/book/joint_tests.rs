use super::*;

#[test]
fn the_word_takes_the_band_of_main_then_of_each_gain() {
    let up = (1.0, 9.0);
    assert_eq!(word(-1.0, up, up), (0, "not seen".into()));
    assert_eq!(word(1.0, up, up), (2, "both stand together".into()));
    let (rank, text) = word(1.0, (-2.0, 5.0), (-9.0, -1.0));
    assert_eq!(rank, 1);
    assert!(
        text.ends_with("border not seen apart, cancel costs"),
        "{text}"
    );
}

#[test]
fn the_row_best_on_two_months_is_read_on_the_third() {
    let by = [[10.0, 0.0, -5.0], [1.0, 1.0, 9.0], [0.0, 8.0, 0.0]];
    assert_eq!(choose(&by, 0), Some(1));
    assert_eq!(choose(&by, 2), Some(0));
    assert_eq!(choose(&by, 1), Some(1));
}

#[test]
fn a_step_of_five_in_ten_thousand_is_not_coarse() {
    assert!(!coarse_step(0.000_005, 0.01));
    assert!(coarse_step(0.000_01, 0.01));
}
