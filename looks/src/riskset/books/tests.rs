//! TK-1125 H-616: the moment the size rule reads the book at.

use super::Ask;
use crate::riskset::lots::Lot;

#[test]
fn the_book_is_read_1_ms_before_the_send() {
    // the order arrived at 2 004 ms after 4 ms of flight: it was sent at 2 000, the size is decided on the book of 1 999
    let l = Lot {
        grid: 0,
        coin: "AAAUSDT".to_string(),
        sd: 1,
        t_in: 2_500,
        t_out: 3_000,
        t_arrive: 2_004,
        flight: 4,
        p_in: 100.0,
        p_out: 101.0,
        how: String::new(),
        stop_px: 98.0,
        size: 100.0,
        net: 0.01,
        extreme: 99.0,
        step: 0.1,
        fine: true,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: f64::NAN,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    };
    assert_eq!(Ask::of(&l).at, 1_999);
}
