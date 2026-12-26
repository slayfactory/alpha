use super::*;

/// A long blow: down to 90, back, a new low of 89, back, then under it.
#[test]
fn the_smaller_bounce_is_first_at_another_extreme_and_leads_at_the_live_one() {
    let t = [0, 1, 3, 5, 9, 20];
    let p = [90.0, 90.6, 89.0, 89.95, 90.8, 88.9];
    let found = follow(&t, &p, 0, 90.0, 1.0);
    assert_eq!(
        found.first[0],
        Some(First {
            t: 1,
            broke: Some(3)
        })
    );
    assert_eq!(found.same, [Some(5), Some(5), Some(9), Some(9)]);
    assert_eq!(found.hit, Some(20));
}

/// `br=w`: a millisecond that ends in a new low is no bounce print.
#[test]
fn a_millisecond_with_a_new_extreme_is_not_a_bounce_print() {
    let t = [0, 1, 1, 2];
    let p = [90.0, 92.0, 89.0, 89.5];
    let found = follow(&t, &p, 0, 90.0, 1.0);
    assert_eq!(found.same, [None; 4]);
    assert_eq!(found.first[0], Some(First { t: 2, broke: None }));
}

#[test]
fn quartiles_take_the_rank_rounded_down() {
    assert_eq!(quartiles(vec![5, 1, 2, 4, 3]), "2 / 3 / 4");
    assert_eq!(quartiles(Vec::new()), "-");
}
