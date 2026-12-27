//! TK-1125 H-601: the take's walk and the 500 $ rule with a taken half.

use super::lots::Lot;
use super::{late, money, row, walk};

/// A long lot bought at 100 with the price step 0.1: the take is a sell at 102.5, one clock of 4 ms.
fn lot(coin: &str, t_in: i64, size: f64) -> Lot {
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
        size,
        net: 0.01,
        extreme: 99.0,
        step: 0.1,
        fine: false,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: f64::NAN,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    }
}

/// The ms of the prints that may fill the take among `prints`: (ms, price, $, the buyer was the maker).
fn filling(prints: &[(i64, f64, f64, bool)]) -> Vec<i64> {
    let mut l = lot("A", 1_000, 100.0);
    walk::read_one(&mut l, prints);
    l.quals.iter().map(|q| q.0).collect()
}

#[test]
fn a_print_a_step_beyond_fills_and_a_print_at_the_price_does_not() {
    assert_eq!(filling(&[(1_100, 102.6, 50.0, false)]), [1_100]);
    assert!(filling(&[(1_100, 102.5, 50.0, false)]).is_empty());
    // the same price, but a taker's sell: it does not take our sell
    assert!(filling(&[(1_100, 102.6, 50.0, true)]).is_empty());
}

#[test]
fn a_print_before_the_take_arrives_does_not_fill() {
    // sent at fill + 4 ms, it stands from fill + 8 ms
    assert!(filling(&[(1_007, 103.0, 50.0, false)]).is_empty());
    assert_eq!(filling(&[(1_008, 103.0, 50.0, false)]), [1_008]);
}

#[test]
fn a_taken_half_frees_its_dollars_at_the_take() {
    let mut first = lot("A", 1_000, 400.0);
    walk::read_one(&mut first, &[(1_100, 103.0, 10_000.0, false)]);
    let before = lot("B", 1_050, 150.0);
    let after = lot("C", 1_200, 250.0);
    let held = |take: bool| -> Vec<String> {
        let trades = [&first, &before, &after]
            .into_iter()
            .filter_map(|l| money::trade(l, false, take, 0))
            .collect();
        money::granted(trades)
            .iter()
            .map(|t| t.l.coin.clone())
            .collect()
    };
    // 400 $ stand until the exit: 150 and 250 more do not fit under 500 $
    assert_eq!(held(false), ["A"]);
    // the half is out at 1 100 ms: 200 $ stand, the lot of 250 $ fits, the lot before the take still does not
    assert_eq!(held(true), ["A", "C"]);
}

#[test]
fn a_lot_named_is_left_out_within_its_minute_and_of_its_coin() {
    let named = row::drops(&["A:100000".to_string()]).unwrap_or_default();
    assert!(row::is_dropped(&named, &lot("A", 159_999, 100.0)));
    assert!(!row::is_dropped(&named, &lot("A", 160_000, 100.0)));
    assert!(!row::is_dropped(&named, &lot("B", 100_000, 100.0)));
    assert!(row::drops(&["A".to_string()]).is_err());
}

#[test]
fn the_dollars_go_to_the_month_they_close_in_a_grid_a_quarter() {
    // 31 January 2026 and 1 February, in the study day of GMT+4: 20:00 UTC starts the next
    let jan = 1_769_817_600_000; // 2026-01-31 00:00 UTC
    let a = lot("A", jan, 100.0);
    let b = lot("B", jan + 20 * 3_600_000, 100.0);
    let v: Vec<_> = [&a, &b]
        .into_iter()
        .filter_map(|l| money::trade(l, false, false, 0))
        .collect();
    let said = late::months(&v.iter().collect::<Vec<_>>());
    let got: Vec<(&str, f64)> = said.iter().map(|(m, u)| (m.as_str(), *u)).collect();
    assert_eq!(got, [("2026-01", 0.25), ("2026-02", 0.25)]);
}
