use super::*;

#[test]
fn a_wick_of_the_day_and_a_quiet_month_are_told_apart() {
    let wicks = vec![10 * DAY_MS, 50 * DAY_MS];
    assert_eq!(wick_flags(Some(&wicks), 50 * DAY_MS + 1), (true, false));
    assert_eq!(wick_flags(Some(&wicks), 55 * DAY_MS), (false, false));
    assert_eq!(wick_flags(Some(&wicks), 90 * DAY_MS), (false, true));
    assert_eq!(wick_flags(Some(&wicks), 5 * DAY_MS), (false, true));
    assert_eq!(wick_flags(None, DAY_MS), (false, true));
}

#[test]
fn the_volume_borders_are_70_in_and_850_out() {
    let at = |v: f64| {
        volume_in(&Attr {
            vol: Some(v),
            ..Attr::default()
        })
    };
    assert!(at(70e6) && at(849e6));
    assert!(!at(69.9e6) && !at(850e6));
    assert!(!volume_in(&Attr::default()));
}

#[test]
fn the_fifths_of_the_value_are_equal() {
    let mut attrs: Attrs = (0..10u32)
        .map(|i| {
            (
                (1, "0".to_string(), "A".to_string(), i64::from(i)),
                Attr {
                    natr: Some(f64::from(i)),
                    ..Attr::default()
                },
            )
        })
        .collect();
    fifths(&mut attrs, 1);
    for fifth in 1..=5 {
        assert_eq!(attrs.values().filter(|a| a.fifth == fifth).count(), 2);
    }
}

#[test]
fn the_word_goes_to_the_lowest_lower_edge() {
    let line = || vec![("word".to_string(), "-".to_string())];
    let mut lines = vec![line(), line()];
    read_word(&mut lines, &[(0, 5.0, true), (1, -1.0, false)], "yes");
    let words: Vec<&str> = lines
        .iter()
        .filter_map(|l| l.first().map(|c| c.1.as_str()))
        .collect();
    assert_eq!(words, ["-", "not told apart"]);
}
