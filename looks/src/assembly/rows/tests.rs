//! TK-1125 H-616: which lots the risk set takes - the 1 s life, and the line's lots outside it.

use super::{prepare, risk_list, Row, LIVE};
use crate::assembly::read::{Cell, Read};
use crate::fastturn::load::{Cases, Meta};
use crate::longline::still::FOUR;
use crate::longline::{Info, Study};
use crate::riskset::lots::{Lot, DAY_MS};

/// A long lot of 100 $ with 1 $ behind it in the book: the size rule cuts it wherever it applies.
fn lot(coin: &str, fine: bool) -> Lot {
    let t_in = 20_600 * DAY_MS;
    Lot {
        grid: 0,
        coin: coin.to_string(),
        sd: 1,
        t_in,
        t_out: t_in + 1_000,
        t_arrive: t_in,
        flight: 4,
        p_in: 100.0,
        p_out: 101.0,
        how: String::new(),
        stop_px: 98.0,
        size: 100.0,
        net: 0.01,
        extreme: 99.0,
        step: 0.1,
        fine,
        behind: Some(1.0),
        book: true,
        quals: Vec::new(),
        lim: 102.5,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    }
}

fn meta(wait: i64) -> Meta {
    Meta {
        delay: 0,
        wait,
        t_blow: 0,
        blow_pct: 5.0,
        vol: None,
        how: 30,
        mfe: 0.0,
        mae: 0.0,
        tape: 0.0,
        worst: 0.0,
        pre: 0,
        repeated: false,
        past1: false,
        past10: false,
        broken: false,
        stick: 0,
    }
}

/// `calm` = the range of the 4 hours before the stick.
fn info(wait: i64, calm: f64) -> Info {
    let mut still = [None; 5];
    still[FOUR] = Some(calm);
    Info {
        k: [false; 4],
        broken: false,
        range: None,
        vol: None,
        delay: 0,
        wait,
        blow_pct: 5.0,
        mfe: 0.0,
        mae: 0.0,
        model: 0.0,
        btc: None,
        still,
        ticked: false,
        minutes: 0,
    }
}

/// Two lots of the list filled 1 000 and 1 001 ms after the order, and one outside it that stood still and filled after 5 s.
fn cell() -> Cell {
    let lots = vec![
        lot("AAAUSDT", true),
        lot("BBBUSDT", true),
        lot("CCCUSDT", false),
    ];
    let waits = [1_000, 1_001, 5_000];
    Cell {
        id: 0,
        flight: 4,
        near: false,
        touch: false,
        study: Study {
            cases: Cases {
                lots,
                meta: waits.iter().map(|&w| meta(w)).collect(),
                place: std::collections::HashMap::new(),
                first: 20_600,
                days: 1,
                said: String::new(),
            },
            info: waits.iter().map(|&w| info(w, 0.05)).collect(),
        },
        reads: (0..3).map(|_| Read::default()).collect(),
        extras: Vec::new(),
        refused: (0.0, 0.0),
    }
}

fn coins(row: &Row) -> Vec<String> {
    prepare(&cell(), row, true)
        .iter()
        .map(|p| p.lot.coin.clone())
        .collect()
}

fn named(name: &str) -> Row {
    risk_list().into_iter().find(|r| r.name == name).unwrap()
}

#[test]
fn the_risk_set_takes_a_lot_filled_within_1_s_of_its_order() {
    assert_eq!(coins(&LIVE), ["AAAUSDT", "BBBUSDT"]);
    assert_eq!(coins(&named("A0 risk set")), ["AAAUSDT"]);
}

#[test]
fn the_lines_lots_stay_outside_the_risk_set() {
    let c = cell();
    let out = prepare(&c, &named("A: line"), true);
    let of: Vec<_> = out.iter().map(|p| p.lot.coin.as_str()).collect();
    assert_eq!(of, ["AAAUSDT", "CCCUSDT"]);
    // the list's lot has the size by the book and the part at 2.5 %; the line's lot has neither, however late it filled
    assert!(out[0].size < 100.0 && out[0].take.is_some());
    assert!((out[1].size - 100.0).abs() < 1e-12 && out[1].take.is_none());
    assert_eq!(
        coins(&named("beside: A2, the line under the risk set")),
        ["AAAUSDT"]
    );
}
