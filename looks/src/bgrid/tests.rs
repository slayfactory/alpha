use super::load::cells;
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

#[test]
fn the_quote_crosses_on_what_the_prints_left() {
    use super::quote::crosses;
    // a short's offer at 1.00: the picture's bid at 1.00 crosses it, a print under it since the picture has cleared that bid
    assert!(crosses((1.00, 1.01, 5), &[], -1, 1.00, 0.01));
    assert!(!crosses((1.00, 1.01, 5), &[(1, 0.98)], -1, 1.00, 0.01));
    assert!(!crosses((0.99, 1.00, 5), &[], -1, 1.00, 0.01));
    // a long's bid: the offer at it or under crosses
    assert!(crosses((0.99, 1.00, 5), &[], 1, 1.00, 0.01));
    assert!(!crosses((0.99, 1.00, 5), &[(1, 1.02)], 1, 1.00, 0.01));
}

#[test]
fn the_cells_of_cell_stand_behind_live_s() {
    let got = cells(&["7001:1.5:-0.3".to_string()]).unwrap();
    assert_eq!((got.len(), got[0].id, got[1].id), (2, 3404, 7001));
    assert!(cells(&["7001:1".to_string()]).is_err());
}
