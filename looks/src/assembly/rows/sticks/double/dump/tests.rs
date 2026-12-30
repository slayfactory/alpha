//! A planted stop of a stick into an empty book: charged in one table set, at its exit's print in the other.

use std::collections::HashMap;

use super::super::Streams;
use super::{lots, still_short, Items};
use crate::assembly::read::{Cell, Empty, Read};
use crate::assembly::rows::Prep;
use crate::fastturn::load::Cases;
use crate::longline::{Info, Study};
use crate::riskset::lots::Lot;

/// A long stick's lot of 300 $ whose stop's limit left a rest to the market.
fn prep() -> Prep {
    Prep {
        at: 0,
        line: true,
        stick: true,
        size: 300.0,
        take: None,
        lot: Lot {
            grid: 0,
            coin: "AAAUSDT".to_string(),
            sd: 1,
            t_in: 1_000,
            t_out: 1_500,
            t_arrive: 996,
            flight: 4,
            p_in: 100.0,
            p_out: 97.0,
            how: String::new(),
            stop_px: 98.0,
            size: 300.0,
            net: -0.02,
            extreme: 99.0,
            step: 0.1,
            fine: false,
            behind: None,
            book: true,
            quals: Vec::new(),
            lim: f64::NAN,
            path: Vec::new(),
            mfe_r: 0.0,
            mae_r: 0.0,
        },
    }
}

fn empty(at_print: f64) -> Option<Empty> {
    Some(Empty {
        at: 1_500,
        price: 1.0,
        print: 97.0,
        at_print,
        against: true,
    })
}

fn cell(reads: Vec<Read>, info: Vec<Info>) -> Cell {
    Cell {
        id: 0,
        flight: 4,
        near: false,
        touch: false,
        study: Study {
            cases: Cases {
                lots: Vec::new(),
                meta: Vec::new(),
                place: HashMap::new(),
                first: 20_600,
                days: 1,
                said: String::new(),
            },
            info,
        },
        reads,
        extras: Vec::new(),
        refused: (0.0, 0.0),
    }
}

fn streams<'a>(cell: &'a Cell) -> Streams<'a> {
    Streams {
        flight: 4,
        v4: Vec::new(),
        s: Vec::new(),
        c: vec![prep()],
        s_long: Vec::new(),
        c_long: Vec::new(),
        waits: HashMap::from([(0, 5)]),
        cell,
        sticks: cell,
    }
}

#[test]
fn a_sticks_stop_into_an_empty_book_is_lost_whole_in_one_set_and_at_its_print_in_the_other() {
    let read = Read {
        stop: Some((1_600, -0.025)),
        empty_stored: empty(-0.05),
        empty_rest: empty(-0.03),
        ..Read::default()
    };
    let cell = cell(vec![read], Vec::new());
    let (f, now, items) = (streams(&cell), streams(&cell), Items::new());
    for (worst, limit, market) in [(true, -1.0, -1.0), (false, -0.03, -0.05)] {
        let (out, faults) = lots(&f, &now, &items, worst).unwrap();
        let [lot] = out.as_slice() else {
            panic!("one lot");
        };
        assert!(
            (lot.limit.net - limit).abs() < 1e-12,
            "{worst} {}",
            lot.limit.net
        );
        assert!((lot.market.net - market).abs() < 1e-12, "{worst}");
        assert!(lot.book && faults.len() == 1 && faults[0].empty);
    }
    assert!(still_short(&f).is_empty());
}
