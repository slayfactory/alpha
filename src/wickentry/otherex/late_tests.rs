//! Made-up prints: the other exchange's half, its unit, the takers behind, the two windows, the distance and the names.

use super::*;

fn tick(t: i64, sell: bool, px: f64, qty: f64) -> Tick {
    Tick { t, sell, px, qty }
}

/// Binance at 1.00 until `ref` + 1 000, then a rise: half (1.03) at 701 000, extreme 1.06.
fn blow() -> (Blow, Series) {
    let b = Blow {
        event: 1,
        coin: "1000PEPEUSDT".into(),
        dir: 1.0,
        t_ref: 700_000,
        t_send: 701_010,
        half: 701_000,
        ref_price: 1.0,
        extreme: 1.06,
        bybit_lag: 0,
    };
    let bn = Series::new([(1_000, 1.0), (701_000, 1.03), (701_005, 1.06)]);
    (b, bn)
}

/// The same asset priced per coin, not per thousand: 0.001 before, half at +20 ms.
fn prints() -> Vec<Tick> {
    vec![
        tick(1_000, false, 0.001, 5.0),
        // a buy at the old price 2 ms after Binance's half, and one at +8
        tick(701_002, false, 0.001, 100_000.0),
        tick(701_003, true, 0.001, 9_000_000.0),
        tick(701_008, false, 0.001_001, 600_000.0),
        tick(701_020, false, 0.001_031, 1.0),
        tick(701_040, false, 0.001, 1_000_000.0),
    ]
}

#[test]
fn the_unit_the_half_and_the_takers_behind() {
    let (b, bn) = blow();
    let one = evaluate(&prints(), &b, &bn, 1.0);
    assert_eq!(one.status, Status::Ok);
    assert!((one.factor - 1_000.0).abs() < 1e-9);
    assert!(one.standing.abs() < 1e-9);
    assert_eq!(one.lag, Some(20));
    // the sell is not a taker of a rise; the print at +20 is 2.8 % short of 1.06 and counts, the one at +40 too
    assert_eq!(one.takers, 4);
    assert_eq!(one.behind.len(), 4);
    // up to its half (+20, not inside): 100 $ at +2, 600.6 $ at +8
    assert!((behind_from(&one, 0, false) - 700.6).abs() < 1e-6);
    assert!((behind_from(&one, 4, false) - 600.6).abs() < 1e-6);
    assert!(behind_from(&one, 9, false).abs() < 1e-9);
    // a contract of 10 coins
    let ten = evaluate(&prints(), &b, &bn, 10.0);
    assert!((behind_from(&ten, 4, false) - 6_006.0).abs() < 1e-6);
}

#[test]
fn a_half_never_made_counts_only_in_the_second_window() {
    let (b, bn) = blow();
    let slow: Vec<Tick> = prints().into_iter().filter(|k| k.t != 701_020).collect();
    let one = evaluate(&slow, &b, &bn, 1.0);
    assert_eq!(one.lag, None);
    assert!(behind_from(&one, 0, false).abs() < 1e-9);
    assert!((behind_from(&one, 0, true) - 1_700.6).abs() < 1e-6);
}

#[test]
fn no_print_before_ref_and_another_asset() {
    let (b, bn) = blow();
    assert_eq!(
        evaluate(&prints()[1..], &b, &bn, 1.0).status,
        Status::NoBase
    );
    let other: Vec<Tick> = prints()
        .into_iter()
        .map(|mut k| {
            k.px *= 3.0;
            k
        })
        .collect();
    assert_eq!(evaluate(&other, &b, &bn, 1.0).status, Status::OtherAsset);
}

#[test]
fn the_distance_and_the_names() {
    assert_eq!(distance(&[-3, 1, 7, 7, 1, 250]), Some(1));
    assert_eq!(distance(&[-3, 100]), None);
    assert_eq!(
        candidates("okx_futures", "1000PEPEUSDT")[0],
        "PEPE-USDT-SWAP"
    );
    assert_eq!(
        candidates("hyperliquid_futures", "1000BONKUSDT")[1],
        "kBONK"
    );
    assert_eq!(candidates("bitget_futures", "BTCUSDT")[0], "BTCUSDT");
}
