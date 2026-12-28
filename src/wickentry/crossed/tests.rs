use super::{check, check_hits, has, parse, Head};

/// 1 October - 18 December 2026 in days since 1970, the end outside.
const OCT: (i64, i64) = (20_727, 20_806);
const HEAD: &str = "#\t2026-10-01\t2026-12-18\t4\n";

fn head_of(text: &str) -> Head {
    parse(text).unwrap().1
}

#[test]
fn a_send_is_found_by_its_coin_arrival_side_and_price() {
    let text = format!("{HEAD}A\t2200\t1\t94\nA\t2200\t-1\t106\nA\t1000\t1\t5\nB\t3000\t1\t7\n");
    let (l, _) = parse(&text).unwrap();
    let (a, b) = (l.get("A"), l.get("B"));
    let a = a.map_or(&[][..], |v| &v[..]);
    let b = b.map_or(&[][..], |v| &v[..]);
    assert_eq!((a.len(), b.len()), (3, 1));
    assert!(has(a, 2200, 1.0, 94.0));
    assert!(has(a, 2200, -1.0, 106.0));
    // the same ms, side and price of another coin is not a refusal
    assert!(!has(b, 2200, 1.0, 94.0));
    assert!(!has(a, 2200, -1.0, 94.0));
    assert!(!has(a, 2201, 1.0, 94.0));
    assert!(!has(a, 2200, 1.0, 94.1));
}

#[test]
fn a_line_without_the_coin_is_refused() {
    assert!(parse(&format!("{HEAD}2200\t1\t94\n")).is_err());
}

#[test]
fn a_list_says_its_days_and_flights_and_one_without_them_is_refused() {
    let h = head_of(&format!("{HEAD}#\t2026-10-01\t2026-12-18\t8\nA\t1\t1\t5\n"));
    assert_eq!((h.lo, h.hi), OCT);
    assert_eq!(h.flights.into_iter().collect::<Vec<_>>(), [4, 8]);
    assert!(parse("A\t1\t1\t5\n").is_err());
    assert!(parse(&format!("{HEAD}#\t2026-02-01\t2026-07-31\t4\n")).is_err());
}

#[test]
fn a_run_without_a_list_is_an_error_unless_it_says_it_is_the_first_pass() {
    assert!(check(&[4], None, OCT, false).is_err());
    assert!(check(&[4], None, OCT, true).is_ok());
    // no cell of the rule: nothing is asked
    assert!(check(&[], None, OCT, false).is_ok());
}

#[test]
fn a_list_of_other_days_or_another_flight_is_an_error() {
    let h = head_of(HEAD);
    assert!(check(&[4], Some(&h), OCT, false).is_ok());
    assert!(check(&[4], Some(&h), (20_485, 20_666), false).is_err());
    assert!(check(&[4], Some(&h), (20_485, 20_666), true).is_err());
    assert!(check(&[8], Some(&h), OCT, false).is_err());
    assert!(check(&[4, 8], Some(&h), OCT, false).is_err());
    assert!(check(&[8], Some(&h), OCT, true).is_ok());
}

#[test]
fn a_list_none_of_whose_sends_the_run_makes_is_an_error() {
    assert!(check_hits(&[4], 0, false).is_err());
    assert!(check_hits(&[4], 1, false).is_ok());
    assert!(check_hits(&[4], 0, true).is_ok());
    assert!(check_hits(&[], 0, false).is_ok());
}
