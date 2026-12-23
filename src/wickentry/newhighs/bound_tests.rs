use super::*;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} {b}");
}

#[test]
fn the_bound_lies_the_blows_way_and_beyond_is_plus() {
    // a fall: a market sell stops 10 % under the mark
    close(bound_price(100.0, 0.10, 1), 90.0);
    close(beyond_pct(89.1, 100.0, 0.10, 1), 1.0);
    close(beyond_pct(90.9, 100.0, 0.10, 1), -1.0);
    // a rise: 10 % over it
    close(bound_price(100.0, 0.10, -1), 110.0);
    close(beyond_pct(111.1, 100.0, 0.10, -1), 1.0);
    // the price 60 s before comes back from the distance to it
    close(p60_of(92.0, 8.0, 1), 100.0);
    close(p60_of(108.0, 8.0, -1), 100.0);
}

#[test]
fn the_steps_and_the_two_parts_of_the_test() {
    assert_eq!(step_of(-4.0), Some(0));
    assert_eq!(step_of(-0.01), Some(15));
    assert_eq!(step_of(0.0), Some(16));
    assert_eq!(step_of(3.99), Some(31));
    assert_eq!(step_of(4.0), None);
    assert_eq!(part_of(-0.25), (1, 0));
    assert_eq!(part_of(0.25), (0, 0));
    assert_eq!(part_of(-0.5), (0, 1));
    assert_eq!(part_of(1.99), (0, 1));
    assert_eq!(part_of(2.0), (0, 0));
    // a flat density: 0.5 wide at the bound, 3 wide beside
    close(ratio(5.0, 30.0).unwrap(), 1.0);
    assert!(ratio(1.0, 0.0).is_none());
    assert!(p_of_blocks(&[(5.0, 3.0); 20]).unwrap() < 0.001);
    assert!(p_of_blocks(&[(1.0, 12.0); 20]).unwrap() > 0.99);
}

#[test]
fn a_placebo_counts_only_the_coins_of_the_other_bound() {
    assert_eq!(centre_bound("own", 0.05), Some(0.05));
    assert_eq!(centre_bound("10_on_15", 0.15), Some(0.10));
    assert_eq!(centre_bound("10_on_15", 0.10), None);
    assert_eq!(centre_bound("swap", 0.10), Some(0.15));
    assert_eq!(centre_bound("swap", 0.05), None);
    assert_eq!(centre_bound("12.5_on_all", 0.05), Some(0.125));
}

#[test]
fn candles_are_read_by_minute_past_the_header() {
    let mut out = HashMap::new();
    parse_candles(
        "open_time,open,high,low,close,volume\n120000,1.0,3.0,0.5,2.0,0\n",
        &mut out,
    );
    assert_eq!(out.len(), 1);
    let c = out.get(&2).unwrap();
    close(c.high, 3.0);
    close(c.low, 0.5);
    close(c.close, 2.0);
    assert_eq!(date(20_454), "2026-01-01");
    assert_eq!(date(20_805), "2026-12-18");
}
