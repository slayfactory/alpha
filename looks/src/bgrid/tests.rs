use super::rows::band;

#[test]
fn a_band_of_nothing_drawn_is_that_nothing() {
    let (lo, hi) = band(&[1.0, 1.0, 1.0], 50);
    assert_eq!((lo, hi), (3.0, 3.0));
}

#[test]
fn a_send_a_later_taker_saw_crossed_is_listed_though_the_picture_is_not_crossed() {
    use super::quote::listed;
    assert!(listed(Some(false), Some(true)));
    assert!(listed(Some(true), Some(false)));
    assert!(!listed(Some(false), Some(false)));
    assert!(!listed(None, None));
}
