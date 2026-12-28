use super::*;

fn level(price: u64, qty: u64, bid: bool) -> Level {
    Level {
        price,
        price_dp: 0,
        qty,
        qty_dp: 0,
        bid,
    }
}

fn msg(tx: i64, u: i64, rows: &[Level]) -> Msg<'_> {
    Msg {
        tx,
        u,
        pu: u - 1,
        clear: false,
        rows,
    }
}

/// A level older than the warm-up is not in the window's book; one changed inside it is; a change inside the window is replayed.
#[test]
fn a_window_holds_the_warm_book_and_its_own_changes() -> Result<()> {
    let mut state = State::default();
    let mut hour = Hour::new(vec![(10_000, 12_000)], Some(5_000));
    let old = [level(90, 1, true), level(110, 1, false)];
    hour.feed(&mut state, &msg(1_000, 1, &old));
    let fresh = [level(100, 2, true), level(101, 3, false)];
    hour.feed(&mut state, &msg(6_000, 2, &fresh));
    let inside = [level(100, 7, true)];
    hour.feed(&mut state, &msg(11_000, 3, &inside));
    let (bytes, marks) = hour.finish(&state, 0)?;
    assert!(
        marks.iter().all(|m| !m.broke && m.dropped == 0),
        "{marks:?}"
    );
    let s = store::Stored::from_bytes(bytes)?;
    let answers = s.answer(&[10_500, 11_500])?;
    let books: Vec<_> = answers.iter().map(|a| a.book).collect();
    let [Some(before), Some(after)] = books.as_slice() else {
        bail!("two books");
    };
    assert!((before.bid - 100.0).abs() < 1e-9 && (before.ask - 101.0).abs() < 1e-9);
    // 1 % of 100 $ holds the fresh level alone: 90 is older than the warm-up
    let near = |b: &super::super::Book| b.b.last().copied().unwrap_or(f64::NAN);
    assert!((near(before) - 200.0).abs() < 1e-9, "{}", near(before));
    assert!((near(after) - 700.0).abs() < 1e-9, "{}", near(after));
    Ok(())
}

/// Two windows of one hour: the second starts from a cleared book, so a level removed between them is gone.
#[test]
fn a_later_window_starts_from_a_clear_book() -> Result<()> {
    let mut state = State::default();
    let mut hour = Hour::new(vec![(10_000, 11_000), (30_000, 31_000)], Some(60_000));
    let first = [
        level(100, 2, true),
        level(99, 5, true),
        level(101, 3, false),
    ];
    hour.feed(&mut state, &msg(5_000, 1, &first));
    let gone = [level(99, 0, true)];
    hour.feed(&mut state, &msg(20_000, 2, &gone));
    let (bytes, _) = hour.finish(&state, 0)?;
    let s = store::Stored::from_bytes(bytes)?;
    let answers = s.answer(&[10_500, 30_500])?;
    let near: Vec<f64> = answers
        .iter()
        .filter_map(|a| a.book)
        .filter_map(|b| b.b.last().copied())
        .collect();
    assert_eq!(near.len(), 2);
    assert!((near.first().copied().unwrap_or(0.0) - 695.0).abs() < 1e-9);
    assert!((near.get(1).copied().unwrap_or(0.0) - 200.0).abs() < 1e-9);
    Ok(())
}

#[test]
fn windows_join_and_split_at_the_hour() {
    let m: BTreeSet<i64> = [1_000, 2_000, HOUR_MS - 500].into_iter().collect();
    let w = windows(&m, 100, 2_000);
    assert_eq!(
        w.get(&0),
        Some(&vec![(900, 4_000), (HOUR_MS - 600, HOUR_MS - 1)])
    );
    assert_eq!(w.get(&1), Some(&vec![(HOUR_MS, HOUR_MS + 1_500)]));
}

/// A level deleted while the vendor was not listening stays in the state and crosses the book: the one changed longer ago is dropped,
/// in a warm book only; the window is marked.
#[test]
fn a_crossed_warm_book_loses_the_older_of_the_two() -> Result<()> {
    let mut state = State::default();
    let mut hour = Hour::new(vec![(10_000, 11_000)], Some(60_000));
    let first = [level(100, 1, true), level(101, 4, false)];
    hour.feed(&mut state, &msg(1_000, 1, &first));
    let gone = [level(99, 1, true), level(95, 9, false)];
    hour.feed(&mut state, &msg(2_000, 2, &gone));
    // a break: the update numbers 3 .. 8 were not heard, in which the ask of 95 left and the price rose
    let after = [level(100, 2, true)];
    hour.feed(&mut state, &msg(8_000, 9, &after));
    let (bytes, marks) = hour.finish(&state, 0)?;
    assert_eq!(
        marks,
        vec![Mark {
            lo: 10_000,
            hi: 11_000,
            broke: true,
            dropped: 1
        }]
    );
    let s = store::Stored::from_bytes(bytes)?;
    let answers = s.answer(&[10_500])?;
    let Some(book) = answers.first().and_then(|a| a.book) else {
        bail!("a book");
    };
    assert!((book.bid - 100.0).abs() < 1e-9 && (book.ask - 101.0).abs() < 1e-9);
    assert_eq!(state.book(i64::MIN).1, 0);
    assert_eq!(read_marks_of(&marks)?, marks);
    Ok(())
}

fn read_marks_of(marks: &[Mark]) -> Result<Vec<Mark>> {
    let path = std::env::temp_dir().join(format!("warm-marks-{}.warm", std::process::id()));
    std::fs::write(&path, marks_text(marks))?;
    let got = read_marks(&path);
    std::fs::remove_file(&path)?;
    got
}

#[test]
fn an_hour_of_a_closed_day_is_refused() {
    let at =
        |hour: i64| BTreeMap::from([("AAAUSDT".to_string(), BTreeMap::from([(hour, vec![])]))]);
    assert!(closed(&at(20_434 * 24), 20_434).is_ok());
    assert!(closed(&at(20_434 * 24 - 1), 20_434).is_err());
}
