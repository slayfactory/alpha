use super::calm::blew;
use super::features::range_10m;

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
