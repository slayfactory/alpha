use super::calm::blew;

#[test]
fn a_blow_is_measured_from_the_last_print_a_second_before() {
    let t = [0, 1_500, 1_600];
    let p = [1_000, 1_000, 950];
    assert!(blew(&t, &p, 1_600, 1_601, 5.0));
    assert!(!blew(&t, &p, 0, 1_600, 4.0));
}
