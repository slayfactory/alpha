//! Tests of the TK-1111 nulls (`xnull.rs`): known answers of the small statistics.

use super::*;

#[test]
fn holm_known_answer() {
    // sorted 0.005, 0.01, 0.03, 0.04 -> x4, x3, x2, x1 = 0.02, 0.03, 0.06, 0.04 -> running maximum 0.02, 0.03, 0.06, 0.06
    let h = holm(&[0.01, 0.04, 0.03, 0.005]);
    let want = [0.03, 0.06, 0.06, 0.02];
    for (a, b) in h.iter().zip(want) {
        assert!((a - b).abs() < 1e-12, "{h:?}");
    }
    assert!(holm(&[]).is_empty());
    assert!((holm(&[0.01, 0.7])[1] - 0.7).abs() < 1e-12);
}

#[test]
fn normal_distribution_function() {
    assert!((phi(0.0) - 0.5).abs() < 1e-7);
    assert!((phi(1.6449) - 0.95).abs() < 1e-4);
    assert!((phi(-1.96) - 0.025).abs() < 1e-4);
}

#[test]
fn exact_flip_known_answers() {
    // sums over the four patterns of [3, 1]: 4, 2, -2, -4; the real one (4) is reached by one
    assert!((exact_flip_p(&[3, 1]) - 0.25).abs() < 1e-12);
    assert!((exact_flip_p(&[1, 1, 1]) - 0.125).abs() < 1e-12);
    // a zero fold flips to itself: both patterns of the other fold are counted twice
    assert!((exact_flip_p(&[0, 5]) - 0.5).abs() < 1e-12);
    assert!(exact_flip_p(&[]).is_nan());
}

#[test]
fn rank_z_known_answers() {
    // eleven uniform ranks all at 0.5: z = 0; twelve ranks at 0: (0 - 6) / sqrt(1)
    assert!(rank_z(&[0.5; 11]).abs() < 1e-12);
    assert!((rank_z(&[0.0; 12]) + 6.0).abs() < 1e-12);
    assert!(rank_z(&[]).is_nan());
}

#[test]
fn the_registered_procedures_come_first() {
    let p = procs();
    let names: Vec<&str> = p.iter().take(4).map(|x| x.name).collect();
    assert_eq!(
        names,
        [
            "total-expanding",
            "monthsup-expanding",
            "total-reversed",
            "monthsup-reversed"
        ]
    );
    assert!(p
        .iter()
        .all(|x| x.family != "registered" || x.cap.is_none()));
    assert_eq!(p.iter().filter(|x| x.family == "strata").count(), 6);
}
