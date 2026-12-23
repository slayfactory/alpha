//! `quiet.rs`: the time since the blow before, and the lots kept, new and lost.

use std::collections::{BTreeSet, HashMap};

use super::super::delay::Order;
use super::super::Lot;
use super::{
    chain_row, chains, end_of, key, new_blows, since, split, Blows, Key, Left, BASE, STATE,
};

fn lot(t: i64) -> Lot {
    Lot {
        coin: "A".into(),
        sd: 1,
        t_blow: t,
        t_in: t,
        ..Lot::default()
    }
}

#[test]
fn a_lot_is_placed_by_the_time_from_the_blow_before_its_own() {
    let mut blows: Blows = HashMap::new();
    blows.insert(
        (0, "A".into(), 1),
        BTreeSet::from([1_000, 15_999, 30_999, 90_999, 200_000]),
    );
    for (t, row) in [
        (1_000, "first"),
        (15_999, "under_15s"),
        (30_999, "15_to_60s"),
        (90_999, "15_to_60s"),
        (200_000, "over_60s"),
    ] {
        assert_eq!(since(&blows, &lot(t)), row, "{t}");
    }
    // the other side has its own blows
    let sell = Lot {
        sd: -1,
        ..lot(15_999)
    };
    assert_eq!(since(&blows, &sell), "first");
}

#[test]
fn the_lots_split_into_kept_new_and_lost() {
    let (a, b, c) = (lot(0), lot(1_000_000), lot(2_000_000));
    let [kept, new, lost, was] = split(&[&a, &b], &[&a, &c]);
    let at = |v: &[&Lot]| v.iter().map(|l| l.t_in).collect::<Vec<_>>();
    assert_eq!(
        (at(&kept), at(&new), at(&lost), at(&was)),
        (vec![0], vec![2_000_000], vec![1_000_000], vec![0])
    );
}

fn order(cell: u32, t_blow: i64, extreme: f64, filled: bool, t_gone: i64) -> Order {
    Order {
        cell,
        phase: 0,
        job: "j".into(),
        coin: "A".into(),
        sd: 1,
        t_blow,
        t_send: t_blow,
        t_order: t_blow,
        t_gone,
        filled,
        rejected: 0,
        price: extreme,
        gone: if filled { "filled" } else { "wave" }.into(),
        extreme,
        t_ref: t_blow - 1_000,
        t_end: 0,
    }
}

#[test]
fn a_chain_is_the_lots_of_blows_under_a_minute_after_the_last_end() {
    // lots of 1 000 (left at 5 000) and of 20 000 are one chain with the given-up order between them; 200 000 stands alone
    let orders = [
        order(STATE, 1_000, 95.0, true, 2_000),
        order(STATE, 6_000, 90.0, false, 9_000),
        order(STATE, 20_000, 91.0, true, 21_000),
        order(STATE, 200_000, 80.0, true, 201_000),
        order(BASE, 1_000, 95.0, true, 2_000),
    ];
    let mut left = Left::new();
    left.insert(key(&orders[0]), ("stop".into(), 5_000));
    left.insert(key(&orders[2]), ("macd".into(), 22_000));
    assert_eq!(end_of(&orders[0], &left), 5_004);
    assert_eq!(end_of(&orders[1], &left), 9_000);
    let r: HashMap<Key, f64> = [(0, -4.0), (2, -2.0), (3, 1.0)]
        .iter()
        .map(|&(i, x)| (key(&orders[i]), x))
        .collect();
    let c = chains(&orders, STATE, &left, &r);
    assert_eq!(c, [vec![-4.0, -2.0]]);
    let (n, lots, longest, worst, under) = chain_row(&c);
    assert_eq!((n, lots, longest, worst, under), (0.25, 0.5, 2, -6.0, 0.25));
    // the three blows the base has no order for, where they stand and what ended the side before
    let new: Vec<(i64, &str, &str)> = new_blows(&orders, &left)
        .iter()
        .map(|x| (x.0.t_blow, x.1, x.2))
        .collect();
    assert_eq!(
        new,
        [
            (6_000, "beyond", "stop"),
            (20_000, "within", "given_up"),
            (200_000, "beyond", "exit")
        ]
    );
}
