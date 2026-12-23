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

#[test]
fn a_store_that_does_not_cover_the_walk_stops_the_reader() {
    let dir = std::env::temp_dir().join(format!("all_coins_covered_{}", std::process::id()));
    let books = pipeline::Opts::new(dir.clone(), 1, 1, 0);
    let exits = || [("AUSDT".to_string(), DAY0 * DAY_MS)].into_iter();
    let said = covered(&books, exits()).unwrap_err().to_string();
    assert!(said.contains("does not cover the walk: 1 of 1"), "{said}");
    // an hour marked missing is covered: the source has none
    let file = store::path(&dir, "AUSDT", DAY0 * 24).unwrap();
    store::write(&store::missing_path(&file), b"").unwrap();
    covered(&books, exits()).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_arrival_of_an_order_needs_its_book_hour_as_the_walked_exit_does() {
    let dir = std::env::temp_dir().join(format!("all_coins_arrival_{}", std::process::id()));
    let books = pipeline::Opts::new(dir.clone(), 1, 1, 0);
    let (exit, arrival) = (DAY0 * DAY_MS + HOUR_MS, DAY0 * DAY_MS);
    let lots =
        || moments([("AUSDT", Some(exit), Some(arrival)), ("AUSDT", None, None)].into_iter());
    assert_eq!(lots().len(), 2);
    // the hour of the exit is there, the hour of the arrival is not
    let file = store::path(&dir, "AUSDT", DAY0 * 24 + 1).unwrap();
    store::write(&store::missing_path(&file), b"").unwrap();
    let said = covered(&books, lots().into_iter()).unwrap_err().to_string();
    assert!(said.contains("does not cover the walk: 1 of 2"), "{said}");
    assert!(said.contains(&format!("AUSDT at [{arrival}] ms")), "{said}");
    std::fs::remove_dir_all(dir).unwrap();
}
