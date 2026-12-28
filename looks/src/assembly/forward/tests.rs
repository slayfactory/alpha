//! TK-1125 H-619: the two ranges cannot change places, each choice reads its own range, the last evening keeps its month.

use std::collections::{BTreeSet, HashMap};

use super::{choices, forward_and_fit, month_of, prepare, stored_rows, Set, Var};
use crate::assembly::read::{Cell, Range, Read};
use crate::fastturn::load::{Cases, Meta};
use crate::fastturn::money::month;
use crate::longline::{Info, Study};
use crate::riskset::lots::{Lot, DAY_MS, HOUR_MS};

/// The first day of the synthetic lots: well past 1 February 2026.
const DAY: i64 = 20_600;

/// A listed long lot of 100 $ filled `wait` ms after its order, gone 1 s later with `net`.
fn lot(coin: &str, t_in: i64, net: f64, wait: i64) -> (Lot, Meta, Info) {
    let lot = Lot {
        grid: 0,
        coin: coin.to_string(),
        sd: 1,
        t_in,
        t_out: t_in + 1_000,
        t_arrive: t_in - wait,
        flight: 4,
        p_in: 100.0,
        p_out: 100.0 * (1.0 + net),
        how: String::new(),
        stop_px: 98.0,
        size: 100.0,
        net,
        extreme: 99.0,
        step: 0.1,
        fine: true,
        behind: Some(1.0),
        book: true,
        quals: Vec::new(),
        lim: 102.5,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    };
    let meta = Meta {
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
    };
    let info = Info {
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
        still: [None; 5],
        ticked: false,
        minutes: 0,
    };
    (lot, meta, info)
}

fn range(name: &str, first: i64, lots: Vec<(Lot, Meta, Info)>) -> Range {
    let n = lots.len();
    let mut cases = Cases {
        lots: Vec::new(),
        meta: Vec::new(),
        place: HashMap::new(),
        first,
        days: 1,
        said: String::new(),
    };
    let mut info = Vec::new();
    for (l, m, i) in lots {
        cases.lots.push(l);
        cases.meta.push(m);
        info.push(i);
    }
    Range {
        name: name.to_string(),
        cells: vec![Cell {
            id: 0,
            flight: 4,
            near: false,
            touch: false,
            study: Study { cases, info },
            reads: (0..n).map(|_| Read::default()).collect(),
            extras: Vec::new(),
            refused: (0.0, 0.0),
        }],
        gate: [0.0; 3],
        first,
        work: std::path::PathBuf::new(),
        last: 0,
    }
}

/// A winner, a small loser, then a loser of 2 $ filled after `late` ms: the 1 s order life pays only where the late lot loses.
fn three(name: &str, late_net: f64) -> Range {
    let t = |k: i64| DAY * DAY_MS + k * 10_000;
    range(
        name,
        DAY,
        vec![
            lot("AAAUSDT", t(1), 0.01, 500),
            lot("BBBUSDT", t(2), -0.005, 500),
            lot("CCCUSDT", t(3), late_net, 5_000),
        ],
    )
}

fn added(p: &super::Path) -> Vec<String> {
    p.steps.iter().map(|s| s.var.name()).collect()
}

#[test]
fn the_gate_refuses_the_two_ranges_in_each_others_place() {
    assert!(stored_rows(2_151.579, 910.71).is_ok());
    assert!(stored_rows(2_141.191, 954.2).is_ok());
    assert!(stored_rows(910.71, 2_151.579).is_err());
    assert!(stored_rows(954.2, 2_141.191).is_err());
}

#[test]
fn the_forward_is_february_july_wherever_it_stands() {
    let ranges = [
        three("2026-10-01_2026-12-18", -0.02),
        three("2026-02-01_2026-07-31", 0.02),
    ];
    let (g, f) = forward_and_fit(&ranges).unwrap();
    assert_eq!(g.name, "2026-02-01_2026-07-31");
    assert_eq!(f.name, "2026-10-01_2026-12-18");
    assert!(forward_and_fit(&ranges[..1]).is_err());
}

#[test]
fn each_choice_reads_its_own_range_only() {
    let all = [Var::Life];
    let pays = three("F", -0.02);
    // the choice on F is the lever that pays on F, the mirror takes nothing on G
    let (fit, mirror) = choices(&three("G", 0.02), &pays, &all).unwrap();
    assert_eq!(added(&fit), ["life 1 s"]);
    assert!(added(&mirror).is_empty());
    // other lots on G: the choice on F does not move by a cent
    let (other, _) = choices(&three("G", -0.02), &pays, &all).unwrap();
    assert_eq!(added(&other), added(&fit));
    assert!((other.live - fit.live).abs() < 1e-12);
    assert!((other.steps[0].score - fit.steps[0].score).abs() < 1e-12);
    // and other lots on F leave the mirror where it was
    let (_, same) = choices(&three("G", 0.02), &three("F", 0.02), &all).unwrap();
    assert!((same.live - mirror.live).abs() < 1e-12 && added(&same).is_empty());
}

#[test]
fn a_fill_in_the_ranges_last_evening_belongs_to_its_last_month() {
    let day = i64::from(
        chrono::Datelike::num_days_from_ce(&chrono::NaiveDate::from_ymd_opt(2026, 7, 31).unwrap())
            - chrono::Datelike::num_days_from_ce(
                &chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap(),
            ),
    );
    // 31 July 20:30 UTC is 1 August by GMT+4
    let t_in = day * DAY_MS + 20 * HOUR_MS + HOUR_MS / 2;
    let r = range(
        "2026-02-01_2026-07-31",
        day,
        vec![lot("KOMAUSDT", t_in, 0.02, 500)],
    );
    let cell = &r.cells[0];
    assert_eq!(month(t_in), 202_608);
    assert_eq!(month_of(&cell.study.cases, t_in), 202_607);
    let july = BTreeSet::from([202_607]);
    assert_eq!(prepare(cell, &Set::default(), Some(&july)).len(), 1);
}
