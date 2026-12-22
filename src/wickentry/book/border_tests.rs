use super::*;

#[test]
fn a_blow_of_five_is_in_its_class_and_both_lines() {
    let of = |v: f64| -> Vec<&str> {
        CLASSES
            .into_iter()
            .filter(|c| within(v, c.1, c.2))
            .map(|c| c.0)
            .collect()
    };
    assert_eq!(of(5.0), ["2.5+", "5-7", "4+", "5+"]);
    assert_eq!(of(4.999), ["2.5+", "4-5", "4+"]);
    assert_eq!(of(2.5), ["2.5+", "2.5-3"]);
}

#[test]
fn every_block_alike_gives_one_dollar_a_trade() {
    let v = ratios(&[3.0, 3.0, 3.0], &[2.0, 2.0, 2.0], 50, 7);
    assert_eq!(ends(v), (1.5, 1.5));
}

#[test]
fn the_two_coins_that_earned_the_most_leave_the_sum() {
    let by: BTreeMap<&str, f64> = [("a", 1.0), ("b", 10.0), ("c", -4.0), ("d", 5.0)]
        .into_iter()
        .collect();
    let (rest, best) = without_two(&by);
    assert!((rest + 3.0).abs() < 1e-12);
    assert_eq!(best, ["b", "d"]);
}
