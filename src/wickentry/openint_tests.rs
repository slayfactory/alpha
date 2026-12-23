//! Tests by hand of `openint.rs`: a blow on the border, a missing row, a missing file, rows out of order, the day's edge, the stamp.

use super::*;

/// 2026-12-06 00:00:00 UTC, ms
const DAY: i64 = 20_793 * DAY_MS;

fn series(v: &[(i64, f64)]) -> Series {
    v.iter().map(|&(m, oi)| (DAY + m * 60_000, oi)).collect()
}

fn close(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1e-9)
}

#[test]
fn a_blow_on_the_border_belongs_to_the_interval_that_ends_there() {
    let s = series(&[(0, 100.0), (5, 110.0), (10, 99.0), (15, 99.0)]);
    // exactly on the 00:10 mark: the row of 00:10 holds it
    let m = measure(&s, DAY + 10 * 60_000, LATE);
    assert!(close(m.change, -10.0), "{m:?}");
    assert!(close(m.prev, 10.0), "{m:?}");
    assert_eq!(m.end, Some(DAY + 10 * 60_000));
    // one second after it the row of 00:10 is before the blow
    let m = measure(&s, DAY + 10 * 60_000 + 1_000, LATE);
    assert!(close(m.change, 0.0), "{m:?}");
    assert_eq!(m.end, Some(DAY + 15 * 60_000));
}

#[test]
fn a_missing_row_makes_the_interval_unknown() {
    let s = series(&[(0, 100.0), (5, 110.0), (15, 99.0), (20, 98.0)]);
    // 00:07 lies in the interval that ends at the missing row
    assert_eq!(measure(&s, DAY + 7 * 60_000, LATE), Measure::default());
    // 00:17: its own interval stands, the one before does not
    let m = measure(&s, DAY + 17 * 60_000, LATE);
    assert!(m.change.is_some() && m.prev.is_none(), "{m:?}");
    // past the last row
    assert_eq!(measure(&s, DAY + 40 * 60_000, LATE), Measure::default());
}

#[test]
fn a_missing_file_is_not_found() {
    let dir = [PathBuf::from("no-such-directory")];
    assert_eq!(file_of(&dir, "POWERUSDT", 20_793), None);
    assert_eq!(measure(&Series::new(), DAY, LATE), Measure::default());
}

#[test]
fn rows_out_of_order_are_read_by_their_stamp() {
    let csv = Csv::from_bytes(
        b"create_time,symbol,sum_open_interest,sum_open_interest_value\n\
          2026-12-06 00:25:00,X,120.0,240.0\n\
          2026-12-06 00:15:00,X,100.0,200.0\n\
          2026-12-06 00:20:00,X,90.0,180.0\n",
    );
    let rows = rows_of(&csv).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].0, DAY + 25 * 60_000);
    let mut s = Series::new();
    for r in &rows {
        s.insert(r.0, r.1);
    }
    let m = measure(&s, DAY + 17 * 60_000, LATE);
    assert!(close(m.change, -10.0), "{m:?}");
    // the critic's rule wants 13 rows of history
    assert_eq!(critic_measure(&rows, DAY + 17 * 60_000), Measure::default());
    let long: Vec<Row> = (0..40)
        .rev()
        .map(|i| (DAY + i * STEP, 100.0, 200.0))
        .collect();
    assert!(close(
        critic_measure(&long, DAY + 20 * STEP + 1_000).change,
        0.0
    ));
}

#[test]
fn the_edge_of_a_day_asks_for_the_neighbour() {
    let day = DAY / DAY_MS;
    assert_eq!(needed_days(DAY + 3 * 60_000), vec![day, day - 1]);
    assert_eq!(needed_days(DAY + 12 * 3_600_000), vec![day]);
    assert_eq!(needed_days(DAY + DAY_MS - 60_000), vec![day, day + 1]);
    // no day after 18 December is opened
    assert_eq!(
        needed_days(LAST_DAY * DAY_MS + DAY_MS - 60_000),
        vec![LAST_DAY]
    );
    // 23:57: the interval ends on the next day's 00:00 row
    let s = series(&[(1430, 100.0), (1435, 100.0), (1440, 50.0)]);
    let m = measure(&s, DAY + 1437 * 60_000, LATE);
    assert!(close(m.change, -50.0), "{m:?}");
    assert_eq!(m.end, Some(DAY + DAY_MS));
}

#[test]
fn the_stamp_is_told_by_the_mark_price() {
    // the price of minute m: a rise, so two stamps 5 min apart differ
    let price = |m: i64| 1.0 + f64_from_i64(m) * 0.001;
    let marks: Marks = (0..200).map(|m| (DAY / 60_000 + m, price(m))).collect();
    let rows = |shift: i64| -> Vec<Row> {
        (0..30)
            .map(|i| (DAY + i * STEP, 1000.0, 1000.0 * price(i * 5 + shift)))
            .collect()
    };
    assert_eq!(lag_of(&rows(0), &marks).0, Some(0));
    assert_eq!(lag_of(&rows(5), &marks).0, Some(STEP));
    // half and half: not read
    let mixed: Vec<Row> = rows(0)
        .into_iter()
        .take(15)
        .chain(rows(5).into_iter().skip(15))
        .collect();
    assert_eq!(lag_of(&mixed, &marks).0, None);
    assert_eq!(lag_of(&rows(0)[..5], &marks).0, None);
}
