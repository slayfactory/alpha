//! `quiet.rs`: the time since the blow before, and the lots kept, new and lost.

use std::collections::{BTreeSet, HashMap};

use super::super::Lot;
use super::{since, split, Blows};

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
