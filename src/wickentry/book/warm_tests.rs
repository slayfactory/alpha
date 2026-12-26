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
    let (bytes, broken) = hour.finish(&state, 0)?;
    assert_eq!(broken, 0);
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
