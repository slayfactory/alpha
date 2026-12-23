use super::*;

fn msg(t: i64, u: i64, snap: bool, levels: &[(bool, f64, f64)]) -> (i64, Vec<Row>) {
    let rows = levels
        .iter()
        .map(|&(bid, price, qty)| Row {
            tx: t,
            u,
            pu: -1,
            snap,
            bid,
            price,
            qty,
        })
        .collect();
    (t, rows)
}

fn tape() -> Vec<(i64, Vec<Row>)> {
    vec![
        msg(1_000, 1, true, &[(true, 100.0, 1.0), (false, 101.0, 1.0)]),
        // the bid is taken and a lower one stands
        msg(1_020, 2, false, &[(true, 100.0, 0.0), (true, 99.0, 5.0)]),
        msg(1_040, 3, false, &[(true, 99.5, 5.0)]),
    ]
}

#[test]
fn the_two_states_are_the_one_at_or_before_and_the_first_after() {
    let got = around_of(&tape(), &[1_020, 1_025, 999, 1_040]);
    let bid = |b: Option<Book>| b.map(|b| b.bid);
    let at = |t: i64| got.get(&t).copied().unwrap_or_default();
    // a message stamped at the arrival belongs to the state before it
    assert_eq!(
        (bid(at(1_020).last), bid(at(1_020).first)),
        (Some(99.0), Some(99.5))
    );
    assert_eq!(at(1_020).wait, Some(20));
    assert_eq!(at(1_025).last.map(|b| b.age), Some(5));
    assert_eq!(at(1_025).wait, Some(15));
    // nothing is known before the snapshot, and nothing comes after the last message
    assert_eq!((bid(at(999).last), bid(at(999).first)), (None, Some(100.0)));
    assert_eq!((bid(at(1_040).first), at(1_040).wait), (None, None));
}

#[test]
fn the_worse_price_is_the_lower_sale_and_the_higher_purchase() {
    assert_eq!(worse(1, 99.0, 99.5), 99.0);
    assert_eq!(worse(-1, 99.0, 99.5), 99.5);
}

#[test]
fn a_size_past_the_shown_depth_is_not_held() {
    let got = around_of(&tape(), &[1_000]);
    let book = got.get(&1_000).and_then(|t| t.last);
    let Some(book) = book else {
        panic!("no book");
    };
    assert!(holds(&book, 1, 1.0));
    assert!(!holds(&book, 1, 1.01));
}

#[test]
fn an_hour_with_changes_only_goes_back_to_the_last_snapshot() {
    let base = (FIRST_DAY + 40) * 24;
    let message = |snap: bool, tx: i64| crate::wickentry::book::hour::Message {
        tx,
        u: 1,
        pu: -1,
        snap,
        end: 0,
    };
    let mut asked = Vec::new();
    let mut have = |h: i64| {
        asked.push(h);
        let mut table = Hour::default();
        table.messages.push(message(h == base - 2, h * HOUR_MS));
        Ok(first_snapshot(&table))
    };
    let got = chain(&mut have, base * HOUR_MS + 5);
    assert_eq!(got.ok(), Some((base - 2, base)));
    assert_eq!(asked, [base, base - 1, base - 2]);
}
