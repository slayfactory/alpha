use super::parts::{favorable, fills};
use super::turns::{clean, edge, group_of, level, quals, sawed, turns_at, turns_of, Prints, MAIN};
use crate::riskset::lots::Lot;

fn path(p: &[f64]) -> impl Iterator<Item = (i64, f64)> + '_ {
    p.iter()
        .enumerate()
        .map(|(i, &p)| (i64::try_from(i).unwrap_or(0), p))
}

#[test]
fn a_turn_is_a_step_back_after_the_first_leg() {
    assert_eq!(turns_of(path(&[100.0, 103.0, 106.0]), 0.005), 0);
    // up, then back: the stick that flew without a step back
    assert_eq!(turns_of(path(&[100.0, 103.0, 106.0, 103.8]), 0.005), 1);
    // a step back under the size is none
    assert_eq!(
        turns_of(path(&[100.0, 103.0, 102.6, 106.0, 103.8]), 0.005),
        1
    );
    // two teeth
    assert_eq!(
        turns_of(path(&[100.0, 103.0, 101.0, 106.0, 103.8]), 0.005),
        3
    );
    // the leg down first: the same count
    assert_eq!(turns_of(path(&[100.0, 97.0, 99.0]), 0.005), 1);
}

#[test]
fn groups_and_marks() {
    assert_eq!([0, 1, 3, 7, 19, 20].map(group_of), [0, 1, 2, 3, 4, 5]);
    assert!(clean(1) && !clean(0) && !clean(2));
    assert!(sawed(4) && !sawed(3));
}

/// A short: the stick goes up to 106 at 40 ms, steps back to 103, a new sweep to 107, the bounce to 104 at 80 ms, and on.
fn saw() -> Prints {
    let rows: [(i64, f64, f64, bool); 9] = [
        (0, 100.0, 10.0, false),
        (20, 106.0, 10.0, false),
        (40, 103.0, 10.0, true),
        (60, 107.0, 10.0, false),
        (80, 104.0, 10.0, true),
        (90, 103.9, 10.0, true),
        (100, 103.9, 10.0, false),
        (110, 103.5, 312.0, true),
        (120, 103.0, 312.0, true),
    ];
    let mut x = Prints::default();
    for (t, p, usd, bm) in rows {
        x.t.push(t);
        x.p.push(p);
        x.usd.push(usd);
        x.bm.push(bm);
    }
    x
}

#[test]
fn only_the_prints_up_to_the_send_count() {
    let x = saw();
    let turns = turns_at(&x, -1, 0, 80);
    // 100 -> 106 -> 103 -> 107 -> 104: three turns by the send; the later prints are not known
    assert_eq!(turns[MAIN.0][MAIN.1][MAIN.2], 3);
}

#[test]
fn the_edge_is_the_bounce_low_and_half_way_rounds_to_the_profit() {
    let x = saw();
    assert_eq!(edge(&x, -1, 0, 80), Some(104.0));
    assert_eq!(edge(&x, -1, 0, 60), None);
    assert_eq!(level(107.0, 104.0, false, -1, 0.1), Some(104.0));
    assert_eq!(
        level(107.0, 103.9, true, -1, 0.1).map(|p| p < 105.5),
        Some(true)
    );
    assert_eq!(level(100.0, 101.0, false, -1, 0.1), None);
}

#[test]
fn a_take_is_filled_only_by_the_other_side_strictly_beyond() {
    let x = saw();
    // a buy at 103.9: the 103.9 prints do not fill it, the taker buy at 103.9 neither
    let q = quals(&x, -1, 103.9, 0.1, 81, 200, 4.0);
    assert_eq!(q.first().map(|q| q.0), Some(110));
    // the coins wanted stop the list
    assert_eq!(q.len(), 2);
    let q = quals(&x, -1, 103.9, 0.1, 81, 115, 100.0);
    assert_eq!(q.len(), 1);
}

/// The kept prints fill a part exactly as all the prints do, at any price.
#[test]
fn the_kept_prints_fill_a_part_as_all_of_them_do() {
    let x = saw();
    let l = Lot {
        grid: 0,
        coin: String::new(),
        sd: -1,
        t_in: 81,
        t_out: 200,
        t_arrive: 0,
        flight: 4,
        p_in: 104.0,
        p_out: 104.0,
        how: String::new(),
        stop_px: 110.0,
        size: 100.0,
        net: 0.0,
        extreme: 107.0,
        step: 0.1,
        fine: true,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: 0.0,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    };
    let kept = favorable(&x, &l, 81, 4.0);
    for price in [103.9, 103.5, 103.0] {
        assert_eq!(
            fills(&kept, &l, price, 4.0),
            quals(&x, -1, price, 0.1, 81, 200, 4.0)
        );
    }
}
