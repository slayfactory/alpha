//! The queue rule's fill, on made-up takers.

use super::*;

#[test]
fn takers_between_the_picture_and_the_arrival_come_off_the_queue() {
    // 30 $ before the picture's moment are in it already; 40 $ after it have eaten from it
    let t = touch(&[(985, 30.0), (995, 40.0)], &[]);
    assert_eq!(t.ahead(), Some(60.0));
}

#[test]
fn the_queue_and_our_size_must_be_traded_past() {
    // ahead 60, our 20: takers of exactly 80 $ do not fill us, one $ more does
    let t = touch(&[(995, 40.0)], &[(1_001, 80.0), (1_002, 1.0)]);
    assert_eq!(t.eaten(20.0, false), Some(1_002));
    assert_eq!(
        touch(&[(995, 40.0)], &[(1_001, 80.0)]).eaten(20.0, false),
        None
    );
    // the picture's $ as they are: 120 to trade, 81 do not
    assert_eq!(t.eaten(20.0, true), None);
}
