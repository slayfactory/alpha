//! The page's borders: the held row, the first row after it, the draw by coin-hours, the closed half.

use super::super::super::book::Arrival;
use super::super::tables::Rng;
use super::super::way::How;
use super::super::{Result1, Row};
use super::stats::{coin_hour, deal, diff, fifths, inside, Lot};
use super::tables::after_held;
use super::{inputs, is_held, open_only, Val};
use crate::markevent::{DAY_MS, FIRST_DAY, HOUR_MS};

#[test]
fn a_step_is_held_within_five_thousandths_of_three() {
    assert!(!is_held(2.994));
    assert!(is_held(2.995));
    assert!(is_held(3.005));
    assert!(!is_held(3.006));
    assert!(is_held(-3.0));
    assert!(!is_held(-2.994));
}

fn row(coin: &str, s: i64, w: f64) -> Row {
    Row {
        coin: coin.to_string(),
        id: 0,
        s,
        step: 1.0,
        w,
        r: 1.0,
        fine: true,
        push: 0.5,
        thin: true,
        quiet: false,
        others: 0,
        open: false,
        later: false,
        print10: 0.0,
        twins: Vec::new(),
        harder: Default::default(),
        tape: None,
        arr: Arrival {
            row: 0.0,
            print: 0.0,
            dist: 0.0,
        },
        at: [None, None, None, None],
    }
}

fn val(row: &Row, held: bool) -> Val<'_> {
    let lot = Result1 {
        usd: 500.0,
        ret: 0.0,
        at: 0,
        how: How::Stop,
        mfe: 0.0,
        mae: 0.0,
        entry: 1.0,
        exit: 1.0,
        printed: false,
    };
    Val {
        row,
        held,
        ours: lot,
        ours2: lot,
        theirs: None,
        theirs2: None,
        f60: None,
        irow: None,
        spot: None,
        named: false,
    }
}

#[test]
fn the_first_row_after_a_held_one_is_the_same_way_not_held_and_once() {
    let rows = [
        row("AAA", 1_000, 1.0),
        row("AAA", 2_000, 1.0),
        row("AAA", 2_500, -1.0),
        row("AAA", 3_000, 1.0),
        row("AAA", 4_000, 1.0),
        row("BBB", 1_500, 1.0),
        row("CCC", 1_000, 1.0),
        row("CCC", 20_000, 1.0),
    ];
    // two held rows of AAA both lead to the row of 3 000; CCC's next one is past 10 s
    let held = [true, true, false, false, false, false, true, false];
    let v: Vec<Val<'_>> = rows.iter().zip(held).map(|(r, h)| val(r, h)).collect();
    let (with, next) = after_held(&v, 10_000);
    assert_eq!(with, 2);
    let got: Vec<(&str, i64)> = next
        .iter()
        .map(|x| (x.row.coin.as_str(), x.row.s))
        .collect();
    assert_eq!(got, vec![("AAA", 3_000)]);
    let (with, next) = after_held(&v, 60_000);
    assert_eq!((with, next.len()), (3, 2));
}

#[test]
fn a_deal_takes_whole_coin_hours_and_as_many_lots() {
    assert_eq!(coin_hour("A", HOUR_MS - 1), ("A".to_string(), 0));
    assert_eq!(coin_hour("A", HOUR_MS), ("A".to_string(), 1));
    let sizes = [5, 1, 3, 1, 1, 7, 1, 1, 1, 1];
    let mut r = Rng(1);
    let mut seen = vec![false; sizes.len()];
    for _ in 0..200 {
        let out = deal(&sizes, 6, &mut r);
        let taken: usize = sizes.iter().zip(&out).filter(|x| *x.1).map(|x| *x.0).sum();
        // singletons enough to fill up: exactly as many, and a group is never cut
        assert_eq!(taken, 6);
        for (s, o) in seen.iter_mut().zip(out) {
            *s |= o;
        }
    }
    // the group of 7 is larger than the target and is never taken, every other one sometimes is
    assert_eq!(seen.iter().filter(|x| **x).count(), sizes.len() - 1);
}

#[test]
fn a_closed_day_is_refused() {
    let open = FIRST_DAY * DAY_MS;
    // block 4 = days 9..12 from 1 October: closed
    let closed = (FIRST_DAY + 9) * DAY_MS;
    assert!(open_only([open].into_iter()).is_ok());
    assert!(open_only([open, closed].into_iter()).is_err());
    let line = format!("R\tAAA\t{closed}\t1\t1\tO1\t1\t500\t1\t1\t1\t1\t1\tx\t0\t0\t0\t0\t2.0\t0");
    let got = inputs::their_line(&line).ok().flatten();
    assert_eq!(got.map(|x| (x.0, x.2)), Some((super::ONE, 10.0)));
    // and the file's reader refuses it
    let path = std::env::temp_dir().join(format!("tk1125-held-{}.tsv", std::process::id()));
    assert!(std::fs::write(&path, &line).is_ok());
    assert!(inputs::theirs(&path).is_err());
    assert!(std::fs::remove_file(&path).is_ok());
}

#[test]
fn held_less_others_and_inside_fifths() {
    let lot = |usd, held, k: i64| Lot::new(usd, held, "A", k * DAY_MS * 3 + FIRST_DAY * DAY_MS);
    let lots: Vec<Lot> = (0..10)
        .map(|k| lot(if k % 2 == 0 { 1.0 } else { 3.0 }, k % 2 == 0, k))
        .collect();
    let d = diff(&lots);
    assert!((d.d + 2.0).abs() < 1e-12 && (d.hi + 2.0).abs() < 1e-12);
    assert_eq!((d.held, d.other), (5, 5));
    let q = fifths(&[5.0, 1.0, 4.0, 2.0, 3.0, 6.0, 10.0, 7.0, 9.0, 8.0]);
    assert_eq!(q, vec![2, 0, 1, 0, 1, 2, 4, 3, 4, 3]);
    let (all, each) = inside(&lots, &[0, 0, 1, 1, 2, 2, 3, 3, 4, 4]);
    assert!((all + 2.0).abs() < 1e-12);
    assert_eq!(each.len(), 5);
}
