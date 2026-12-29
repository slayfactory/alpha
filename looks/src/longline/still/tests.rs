//! TK-1125 H-614: the minutes the still line's windows see.

use alpha::breakout::bars42::{encode_day, store_bytes};
use alpha::breakout::store::{DayTrades, QtyRaw, SrcMeta, StoreOpts, TickStore};
use alpha::breakout::tick::{LoadStat, Tick};

use super::{windows, DAY_MIN, FOUR, MINUTE};
use crate::riskset::lots::Lot;

fn lot(blow: i64) -> Lot {
    Lot {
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
    }
}

/// A store of the day before the stick's alone (99 and 101 at its end), and the lot whose stick is at minute 600 of `day`.
fn neighbour(name: &str, day: i64) -> (std::path::PathBuf, i64) {
    let mut cols = Box::new([0_i64; 5 * 1_440]);
    for (minute, price) in [(1_438, 99), (1_439, 101)] {
        cols[3 * 1_440 + minute] = price * 100_000_000;
    }
    let chunk = encode_day(&cols, 3).unwrap();
    let dir = std::env::temp_dir().join(format!("tk1125-still-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = store_bytes(&[(i32::try_from(day - 1).unwrap(), chunk)], &[]);
    std::fs::write(dir.join("AAAUSDT.m42"), file).unwrap();
    (dir, (day * DAY_MIN + 600) * MINUTE + 30_000)
}

#[test]
fn a_day_without_bars_whose_neighbour_has_them_is_read_from_the_tape() {
    // 20 600 = 2026-05-27
    let day = 20_600_i64;
    let (dir, blow) = neighbour("tape", day);
    let mut raw = QtyRaw::default();
    let mut ticks = Vec::new();
    for (minute, price) in [(500_u32, 100_i64), (599, 105)] {
        let px = price * 100_000_000;
        raw.push(price.to_string().as_bytes(), px, Some(b"1"));
        ticks.push(Tick::new(px, minute * 60_000 + 1_000, false));
    }
    let store = TickStore::open(&StoreOpts {
        dir: dir.clone(),
        cap_gb: 1,
        min_free_gb: 0,
    })
    .unwrap();
    let meta = SrcMeta {
        size: 1,
        mtime_s: 0,
        mtime_ns: 0,
    };
    let trades = DayTrades::new(ticks, raw, LoadStat::default());
    store.write("AAAUSDT", "2026-05-27", &meta, &trades);
    let got = windows(&[lot(blow)], &[blow], &dir, &dir, day - 1).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let (ranges, ticked, minutes) = got[0];
    assert!(ticked);
    assert_eq!(minutes, 2);
    assert!((ranges[FOUR].unwrap() - 0.05).abs() < 1e-12);
}

#[test]
fn a_day_that_neither_the_bars_nor_the_tape_hold_is_an_error() {
    let day = 20_600_i64;
    let (dir, blow) = neighbour("none", day);
    let got = windows(&[lot(blow)], &[blow], &dir, &dir, day - 1);
    std::fs::remove_dir_all(&dir).unwrap();
    let said = got.unwrap_err().to_string();
    assert!(
        said.contains("AAAUSDT") && said.contains("day 20600"),
        "{said}"
    );
}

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
    let l = lot(blow);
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
