//! `book stick-share`: the tip of a stick.

use super::recheck::stickshare::tip;

#[test]
fn the_tip_runs_until_half_of_the_way_has_come_back() {
    // a fall from 100: we are filled at 95, it goes to 90, comes back to 95.1 (over half of 10) and only then falls further
    let prints = [
        (0, 95.0),
        (10, 92.0),
        (20, 93.0),
        (30, 90.0),
        (40, 95.1),
        (50, 80.0),
    ];
    assert!((tip(&prints, -1.0, 100.0, 95.0, 0.5) - 90.0).abs() < 1e-9);
    // the whole way has not come back at 95.1: the stick runs on to 80
    assert!((tip(&prints, -1.0, 100.0, 95.0, 1.0) - 80.0).abs() < 1e-9);
    // a print more than 60 s after the fill's is not read
    let late = [(0, 95.0), (60_001, 80.0)];
    assert!((tip(&late, -1.0, 100.0, 95.0, 0.5) - 95.0).abs() < 1e-9);
}
