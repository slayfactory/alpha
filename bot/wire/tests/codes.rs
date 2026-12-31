//! The table of codes, a row a code: what it means at the placing, the cancel and the question of an order, and whether it stops the bot or
//! holds the entries. Each row goes through the hearer as a reply.

mod samples;

use alpha_bot_wire::codes::{FAILED, HOLDS, STOPS};
use alpha_bot_wire::{Coins, Contract, Heard, Hearer, Symbol};
use samples::*;

/// What a reply told about order 5.
fn about(letter: char, http: u32, code: i32) -> (String, bool, bool) {
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }]);
    let (mut told, mut stop, mut hold) = (Vec::new(), false, false);
    let doc = error(&format!("{letter}5"), http, code);
    Hearer::new(START, coins).feed(doc.as_bytes(), 999, &mut |heard| match heard {
        Heard::Ask(_) => told.push("ask".to_string()),
        Heard::Answer(a) => told.push(format!("{:?}", a.said)),
        Heard::Stop(_) => stop = true,
        Heard::Hold { .. } => hold = true,
        _ => {}
    });
    assert_eq!(told.len(), 1, "{letter} {http} {code}: {told:?}");
    (told.remove(0), stop, hold)
}

/// (code, placing, cancel, question). `R` = `Rejected` with this code.
const ROWS: &[(i32, &str, &str, &str)] = &[
    (-5022, "Refused", "ask", "ask"),
    (-2011, "ask", "gone", "ask"),
    (-2013, "ask", "gone", "Unknown"),
    // not known by the exchange's own words
    (-1000, "ask", "ask", "ask"),
    (-1006, "ask", "ask", "ask"),
    (-1007, "ask", "ask", "ask"),
    (-4116, "ask", "ask", "ask"),
    // not listed
    (-1, "ask", "ask", "ask"),
    (0, "ask", "ask", "ask"),
    (-9999, "ask", "ask", "ask"),
    // stop
    (-1002, "R", "R", "ask"),
    (-1021, "R", "R", "ask"),
    (-1022, "R", "R", "ask"),
    (-2014, "R", "R", "ask"),
    (-2015, "R", "R", "ask"),
    (-2017, "R", "R", "ask"),
    (-2018, "R", "R", "ask"),
    (-2019, "R", "R", "ask"),
    (-2023, "R", "R", "ask"),
    (-4061, "R", "R", "ask"),
    (-4087, "R", "R", "ask"),
    (-4088, "R", "R", "ask"),
    (-4192, "R", "R", "ask"),
    (-4400, "R", "R", "ask"),
    // hold
    (-1003, "R", "R", "ask"),
    (-1015, "R", "R", "ask"),
    // this request was not carried out
    (-1001, "R", "R", "ask"),
    (-1008, "R", "R", "ask"),
    (-1100, "R", "R", "ask"),
    (-1101, "R", "R", "ask"),
    (-1102, "R", "R", "ask"),
    (-1103, "R", "R", "ask"),
    (-1104, "R", "R", "ask"),
    (-1105, "R", "R", "ask"),
    (-1106, "R", "R", "ask"),
    (-1111, "R", "R", "ask"),
    (-1114, "R", "R", "ask"),
    (-1115, "R", "R", "ask"),
    (-1116, "R", "R", "ask"),
    (-1117, "R", "R", "ask"),
    (-1121, "R", "R", "ask"),
    (-2010, "R", "R", "ask"),
    (-2020, "R", "R", "ask"),
    (-2021, "R", "R", "ask"),
    (-2022, "R", "R", "ask"),
    (-2025, "R", "R", "ask"),
    (-2027, "R", "R", "ask"),
    (-4003, "R", "R", "ask"),
    (-4005, "R", "R", "ask"),
    (-4013, "R", "R", "ask"),
    (-4016, "R", "R", "ask"),
    (-4024, "R", "R", "ask"),
    (-4029, "R", "R", "ask"),
    (-4030, "R", "R", "ask"),
    (-4031, "R", "R", "ask"),
    (-4056, "R", "R", "ask"),
    (-4131, "R", "R", "ask"),
    (-4164, "R", "R", "ask"),
    (-4189, "R", "R", "ask"),
    (-4401, "R", "R", "ask"),
    (-5028, "R", "R", "ask"),
];

fn said(row: &str, code: i32) -> String {
    match row {
        "R" => format!("Rejected {{ code: {code} }}"),
        "gone" => "Rejected { code: -2011 }".to_string(),
        other => other.to_string(),
    }
}

#[test]
fn every_row_of_the_table() {
    for &(code, place, cancel, question) in ROWS {
        for (letter, row) in [('n', place), ('x', cancel), ('q', question)] {
            let (told, stop, hold) = about(letter, 400, code);
            assert_eq!(told, said(row, code), "{letter} {code}");
            assert_eq!(stop, STOPS.contains(&code), "{code}");
            assert_eq!(hold, HOLDS.contains(&code), "{code}");
        }
    }
}

#[test]
fn every_listed_code_has_its_row() {
    for &code in [STOPS, HOLDS, FAILED].into_iter().flatten() {
        assert!(ROWS.iter().any(|r| r.0 == code), "{code} has no row");
    }
}

#[test]
fn a_408_or_a_5xx_is_not_known_but_for_two_named_failures() {
    for letter in ['n', 'x', 'q'] {
        for (http, code) in [
            (408, -1001),
            (408, -2019),
            (500, -1003),
            (503, -2022),
            (504, -1),
        ] {
            assert_eq!(about(letter, http, code).0, "ask", "{letter} {http} {code}");
        }
    }
    for code in [-1001, -1008] {
        assert_eq!(about('n', 503, code).0, said("R", code));
    }
}
