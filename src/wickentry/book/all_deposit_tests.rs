use super::*;

fn sent(at: i64, gone: i64, usd: f64, lot: Option<(usize, i64)>) -> Sent {
    Sent {
        at,
        gone,
        usd,
        lots: lot.map(|(i, exit)| (i, exit, usd)).into_iter().collect(),
    }
}

#[test]
fn a_fill_without_room_takes_the_other_orders_back_a_delay_later() {
    let orders = [
        sent(0, 10, 300.0, Some((0, 100))),
        // fills 3 ms after the first: still resting
        sent(1, 13, 300.0, Some((1, 100))),
        // fills 5 ms after the first: taken back
        sent(1, 15, 300.0, Some((2, 100))),
    ];
    let r = rest(&orders, 4);
    assert!(r.taken.contains(&0) && r.taken.contains(&1) && !r.taken.contains(&2));
    assert_eq!((r.not_sent, r.taken_back), (0, 1));
}

#[test]
fn no_order_is_sent_without_room_and_an_exit_frees_it() {
    let orders = [
        sent(0, 10, 400.0, Some((0, 50))),
        sent(20, 30, 200.0, Some((1, 60))),
        sent(55, 60, 200.0, Some((2, 90))),
    ];
    let r = rest(&orders, 4);
    assert!(r.taken.contains(&0) && !r.taken.contains(&1) && r.taken.contains(&2));
    assert_eq!(r.not_sent, 1);
}

#[test]
fn a_resting_order_holds_nothing() {
    let orders = [sent(0, 40, 400.0, None), sent(1, 20, 400.0, Some((0, 100)))];
    assert!(rest(&orders, 4).taken.contains(&0));
}

#[test]
fn the_planned_size_and_the_delay() {
    assert!((planned_usd(4.0) - 5.0 / 0.0107).abs() < 1e-9);
    assert!((planned_usd(40.0) - 5.0 / 0.0507).abs() < 1e-9);
    assert_eq!(delay_of("all-be5-4ms-bx2"), Some(4));
    assert_eq!(delay_of("all-be5"), None);
}
