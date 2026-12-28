//! TK-1125 H-614: the minutes the still line's windows see.

use alpha::breakout::bars42::{encode_day, store_bytes};

use super::{windows, DAY_MIN, FOUR, MINUTE};
use crate::riskset::lots::Lot;

#[test]
fn a_window_ends_before_the_sticks_minute() {
    let day = 20_600_i64;
    let mut cols = Box::new([0_i64; 5 * 1_440]);
    // the closes are the fourth column: 61 minutes before the stick at 90, the hour before at 100 and 101, its own at 130
    for (minute, price) in [(539, 90), (540, 100), (599, 101), (600, 130)] {
        cols[3 * 1_440 + minute] = price * 100_000_000;
    }
    let chunk = encode_day(&cols, 3).unwrap();
    let dir = std::env::temp_dir().join(format!("tk1125-still-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = store_bytes(&[(i32::try_from(day).unwrap(), chunk)], &[]);
    std::fs::write(dir.join("AAAUSDT.m42"), file).unwrap();
    let blow = (day * DAY_MIN + 600) * MINUTE + 30_000;
    let l = Lot {
        grid: 0,
        coin: "AAAUSDT".to_string(),
        sd: 1,
        t_in: blow + 10,
        t_out: blow + 1_000,
        t_arrive: blow + 5,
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
    // the bars hold the coin, so the tape is not read
    let got = windows(&[l], &[blow], &dir, &dir, day).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let (ranges, ticked, minutes) = got[0];
    // 539, 540 and 599 of the day, the hour before and the minute 61 back; its own is past the window
    assert_eq!(minutes, 3);
    assert!(!ticked);
    assert!((ranges[0].unwrap() - 0.01).abs() < 1e-12);
    assert!((ranges[FOUR].unwrap() - 11.0 / 90.0).abs() < 1e-12);
}
