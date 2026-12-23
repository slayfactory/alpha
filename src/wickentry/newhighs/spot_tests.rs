use super::super::spot_stats::{corr, drawdown, ranks, residuals};
use super::{index_of, net_at, way, without_own};
use std::collections::BTreeMap;

fn part(exchange: &str, weight: &str) -> BTreeMap<String, serde_json::Value> {
    BTreeMap::from([
        ("exchange".to_string(), serde_json::Value::from(exchange)),
        ("weight".to_string(), serde_json::Value::from(weight)),
    ])
}

#[test]
fn the_own_futures_are_set_apart_and_binance_is_one_venue() {
    let x = index_of(&[
        part("binance_future", "0.4"),
        part("binance", "0.2"),
        part("binance_cross2", "0.1"),
        part("binance_alpha", "0.3"),
    ]);
    assert_eq!((x.own, x.venues), (Some(0.4), 2));
    assert!((x.alpha - 0.3).abs() < 1e-12);
}

#[test]
fn a_way_and_an_index_without_the_own_futures() {
    // a fall from 100 to 90 is 10 % of the way of the blow; a rise the same way up
    assert!((way(1, 100.0, 90.0) - 10.0).abs() < 1e-12);
    assert!((way(-1, 100.0, 110.0) - 10.0).abs() < 1e-12);
    // an index that only echoes its 0.4 of the futures has not moved
    assert!(without_own(4.0, 10.0, 0.4).abs() < 1e-12);
    assert!((net_at(-1, 100.0, 99.0) - (0.01 - 0.000_49)).abs() < 1e-12);
}

#[test]
fn ties_share_a_rank_and_a_control_is_taken_out() {
    assert_eq!(ranks(&[3.0, 1.0, 3.0, 2.0]), vec![3.5, 1.0, 3.5, 2.0]);
    // y is the control, x has nothing of its own beside it
    let c = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let x = vec![2.0, 1.0, 4.0, 3.0, 6.0, 5.0];
    let (rx, ry) = residuals(&x, &c, std::slice::from_ref(&c));
    assert!(ry.iter().all(|v| v.abs() < 1e-9));
    assert!(corr(&rx, &ry).is_none_or(|r| r.abs() < 1e-6));
}

#[test]
fn the_drawdown_is_the_deepest_fall_in_time_order() {
    let mut rows = vec![(3, -5.0), (1, 4.0), (2, -2.0), (4, 10.0)];
    assert!((drawdown(&mut rows) - 7.0).abs() < 1e-12);
}
