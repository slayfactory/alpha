use super::calm::{blew, group};
use super::features::range_10m;
use super::Order;
use std::collections::BTreeMap;

fn order(grid: u32, t_send: i64, price: i64) -> Order {
    Order {
        grid,
        coin: "A".to_string(),
        sd: -1,
        t_blow: t_send - 4,
        t_send,
        t_fill: t_send + 1,
        ext: price,
        ref_p: 1_000_000_000,
        max1s: 5.0,
        resent: false,
        price,
        blow_pct: 5.5,
    }
}

#[test]
fn the_grids_of_one_blow_are_one_blow_and_the_step_is_over_the_order_price() {
    // 1e-4 over 11.0 is 0.0009 %, over 0.5 it is 0.02 %
    let ticks = BTreeMap::from([
        (("A".to_string(), -1i64), 1e-4),
        (("A".to_string(), 0i64), 1.0),
    ]);
    let all = vec![
        order(250, 10_900, 1_100_000_000),
        order(0, 10_000, 1_100_000_000),
        order(0, 11_600, 1_100_000_000),
        order(500, 90_000, 50_000_000),
    ];
    let blows = group(all, &ticks);
    let lots: Vec<usize> = blows.iter().map(|b| b.lots.len()).collect();
    assert_eq!(lots, [2, 1, 1]);
    let fine: Vec<Option<bool>> = blows.iter().map(|b| b.fine).collect();
    assert_eq!(fine, [Some(true), Some(true), Some(false)]);
    // the step of the day before is the one that counts, the day's own stands beside
    let own: Vec<Option<bool>> = blows.iter().map(|b| b.fine_day).collect();
    assert_eq!(own, [Some(false), Some(false), Some(false)]);
}

#[test]
fn the_range_of_ten_minutes_ends_at_the_print_given() {
    let t = [0, 1_000, 300_000, 601_000, 602_000];
    let p = [100, 200, 120, 150, 900];
    assert_eq!(range_10m(&t, &p, 3), Some(25.0));
    assert_eq!(range_10m(&t, &p, 1), None);
}

#[test]
fn a_blow_is_measured_from_the_last_print_a_second_before() {
    let t = [0, 1_500, 1_600];
    let p = [1_000, 1_000, 950];
    assert!(blew(&t, &p, 1_600, 1_601, 5.0));
    assert!(!blew(&t, &p, 0, 1_600, 4.0));
}
