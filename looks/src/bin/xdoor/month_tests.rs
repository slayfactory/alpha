use super::*;
use alpha_rows::table::Exit;

/// A 500 $ lot of one coin that closes `t + 1` at `net` a $.
fn lot(net: f64, walk: Option<Walk>) -> Lot {
    let exit = Exit { t: 11, net };
    Lot {
        stream: Stream::V4,
        grid: 0,
        coin: "X".to_owned(),
        sd: 1,
        send: 0,
        arrive: 4,
        fill: 10,
        line: true,
        size: 500.0,
        p_in: 1.0,
        price: 1.0,
        share: 0.0,
        limit: exit,
        market: exit,
        quals: Vec::new(),
        walk,
        book: true,
    }
}

fn open(l: &Lot, t: i64) -> Open<'_> {
    Open {
        t,
        lot: l,
        brake: 1.0,
    }
}

#[test]
fn compounding_grows_the_order_and_a_larger_one_is_held_by_its_ceiling() {
    let walk = Walk {
        cap: 750.0,
        knots: vec![(500.0, 0.1), (750.0, 0.08), (2_000.0, 0.05)],
    };
    let l = lot(0.1, Some(walk));
    let two = [open(&l, 10), open(&l, 20)];
    // 500 $ twice: 50 $ each
    let m = walk_of_test(&two, Mode::Fixed(1.0));
    assert!((m.usd - 100.0).abs() < 1e-9, "{}", m.usd);
    // the second order is 1.1 x: 550 $ at the walk's 0.096
    let m = walk_of_test(&two, Mode::Grow(1.0));
    assert!((m.usd - (50.0 + 550.0 * 0.096)).abs() < 1e-6, "{}", m.usd);
    // four times asked, 750 $ trade against it
    let m = walk_of_test(&two, Mode::Fixed(4.0));
    assert!((m.sent - 1_500.0).abs() < 1e-9 && (m.asked - 4_000.0).abs() < 1e-9);
}

#[test]
fn a_loss_at_leverage_takes_the_account_and_the_spare_stop_is_seen() {
    let l = lot(-0.2, None);
    let m = walk_of_test(&[open(&l, 10), open(&l, 20)], Mode::Fixed(1.0));
    assert!((m.usd + 200.0).abs() < 1e-9 && (m.fall - 0.4).abs() < 1e-9);
    assert!(!m.halved && !m.lost && !m.spare_half);
    // a lot with no walk of its own is not grown: ten times asked is 500 $ sent
    let m = walk_of_test(&[open(&l, 10)], Mode::Grow(10.0));
    assert_eq!((m.held, m.clamped), (1, 0));
    assert!((m.sent - 500.0).abs() < 1e-9);
}

fn walk_of_test(opens: &[Open<'_>], mode: Mode) -> Month {
    walk(opens, mode)
}

#[test]
fn a_stick_takes_no_walk_of_another_stream_and_keeps_its_own_order() {
    let walk = Walk {
        cap: 2_000.0,
        knots: vec![(500.0, 0.1), (2_000.0, 0.05)],
    };
    let mut w: Walks = HashMap::new();
    w.insert(("X".to_owned(), 1, 0), vec![(0, Stream::V4, walk)]);
    let mut stick = lot(0.1, None);
    stick.stream = Stream::S;
    stick.size = 400.0;
    assert!(walk_of(&w, &stick).is_none());
    assert!(walk_of(&w, &lot(0.1, None)).is_some());
    // the row's order is 300 $ of the lot's 400: twice the deposit's asks leave it there, half of them halve it
    let o = [Open {
        t: 10,
        lot: &stick,
        brake: 0.75,
    }];
    let m = walk_of_test(&o, Mode::Fixed(2.0));
    assert!((m.sent - 300.0).abs() < 1e-9 && m.held == 1, "{}", m.sent);
    let m = walk_of_test(&o, Mode::Fixed(0.5));
    assert!((m.sent - 150.0).abs() < 1e-9, "{}", m.sent);
}
