use super::super::wall_stream::{coin_day, hours_of, Marks};
use super::met;
use crate::wickentry::book::hour::{e8_of, MarkRow};

fn row(t: i64, mark: f64) -> MarkRow {
    MarkRow {
        t,
        received_ns: 0,
        mark: crate::wickwalk::num::i64_from_f64(mark * 1e8),
        index: 0,
    }
}

fn marks(rows: &[MarkRow]) -> Marks {
    let mut m = Marks::default();
    m.add(rows);
    m
}

#[test]
fn a_price_string_is_read_to_1e8() {
    assert_eq!(e8_of(b"0.13201212").unwrap(), 13_201_212);
    assert_eq!(e8_of(b"42.5").unwrap(), 4_250_000_000);
    assert_eq!(e8_of(b"0.000000123456").unwrap(), 12);
}

#[test]
fn the_row_of_a_print_is_the_last_one_known_by_its_stamp_and_the_lag() {
    // a fall with a 10 % bound: the wall of the first row is 90, of the second 81
    let m = marks(&[row(1_000, 100.0), row(2_000, 90.0)]);
    let prints = [(2_050, 85.0)];
    // stamp + 0: the second row is known, 85 is before its wall of 81
    assert!(met(&prints, &m, 0, 0.10, 1).max_d.unwrap() < 0.0);
    // stamp + 90: only the first row is known, 85 lies past 90
    let late = met(&prints, &m, 90, 0.10, 1);
    assert!((late.max_d.unwrap() - 5.0 / 0.9).abs() < 1e-9);
    assert_eq!((late.over, late.age_ms), (1, 1_050));
}

#[test]
fn a_level_is_reached_and_then_left_one_per_cent_further() {
    let m = marks(&[row(0, 100.0)]);
    // a rise, the wall 110: -1 % is 108.9, reached by 109; 1 % on = 109.989, met by 110
    let prints = [(10, 105.0), (20, 109.0), (30, 110.01)];
    let x = met(&prints, &m, 0, 0.10, -1);
    assert_eq!(x.levels[2], Some((false, true)));
    // the wall itself is reached by the last print, nothing after it
    assert_eq!(x.levels[3], Some((false, false)));
    assert_eq!(x.levels[4], None);
    assert_eq!(x.over, 0);
    // there at the first print
    assert!(met(&prints[1..], &m, 0, 0.10, -1).levels[2].unwrap().0);
}

#[test]
fn a_stale_row_draws_no_wall() {
    let m = marks(&[row(0, 100.0)]);
    assert_eq!(met(&[(60_000, 50.0)], &m, 0, 0.10, 1).with_wall, 0);
}

#[test]
fn a_blow_at_an_edge_of_the_hour_asks_the_hour_beside_it() {
    let h = 100 * 3_600_000;
    assert_eq!(hours_of(h + 60_000), vec![100, 99]);
    assert_eq!(hours_of(h + 1_800_000), vec![100]);
    assert_eq!(hours_of(h + 3_500_000), vec![100, 101]);
}

#[test]
fn the_kept_file_comes_back_as_written() {
    let dir = std::env::temp_dir().join(format!("wall-marks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut m = marks(&[row(2_000, 90.0), row(1_000, 100.0), row(1_000, 100.0)]);
    m.hours.insert(7, true);
    m.hours.insert(8, false);
    m.save(&dir, "XUSDT").unwrap();
    assert_eq!(Marks::load(&dir, "XUSDT").unwrap(), m);
    assert_eq!(m.t, vec![1_000, 2_000]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        coin_day("XUSDT-1m-2026-12-09.csv"),
        Some(("XUSDT".to_string(), 20_796))
    );
}

#[test]
fn a_resting_limit_is_met_by_a_print_that_comes_to_it_and_not_by_the_wall() {
    use super::super::wall_touch::touches;
    // a rise, the wall 110 by the only row; the levels -1 % = 108.9 and the wall itself
    let m = marks(&[row(0, 100.0)]);
    let t = [100, 200, 2_000, 2_500, 3_000];
    let p = [105.0, 105.0, 105.0, 109.0, 110.01];
    let (mut last, mut out) = ([[i64::MIN / 2; 8]; 2], Vec::new());
    touches(&t, &p, &m, 0.10, 0, 10_000, &mut last, &mut out);
    let got: Vec<usize> = out.iter().map(|x| x.level).collect();
    // -3 (106.7), -2 (107.8), -1.5, -1 by the print at 109; -0.5 and 0 by the one at 110
    assert_eq!(got, vec![0, 1, 2, 3, 4, 5]);
    // 109 stands 3.8 % over the price a second before it: both signals at that print, 500 ms before the wall
    assert_eq!(out[5].after, [Some(500), Some(500)]);
    assert!((out[5].r[0] + 0.009_09).abs() < 1e-4, "{}", out[5].r[0]);
}
