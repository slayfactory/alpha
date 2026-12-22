use super::*;

fn book() -> Book {
    let mut b = [0.0; 14];
    let mut a = [0.0; 14];
    for (i, v) in b.iter_mut().enumerate() {
        *v = 1000.0 * (i as u8 + 1) as f64;
    }
    for (i, v) in a.iter_mut().enumerate() {
        *v = 500.0 * (i as u8 + 1) as f64;
    }
    Book {
        bid: 100.0,
        ask: 101.0,
        age: 0,
        sgap: 0,
        b,
        a,
    }
}

/// The bands: 0.05, 0.1, 0.2, 0.3, 0.5, ... %, cumulative.
#[test]
fn the_money_at_our_price_and_better_is_read_between_the_bands() {
    let k = book();
    assert!((within(&k.b, 0.005) - 5000.0).abs() < 1e-9);
    assert!((within(&k.b, 0.004) - 4500.0).abs() < 1e-9);
    assert!((within(&k.b, 0.5) - 14_000.0).abs() < 1e-9);
    // a buy 0.3 % under the best bid stands behind the first four bands; above the bid nobody stands before it
    assert!((resting(&k, 1, 99.7) - 4000.0).abs() < 1e-6);
    assert!(resting(&k, 1, 100.5).abs() < 1e-12);
    assert!((resting(&k, -1, 101.0 * 1.002) - 1500.0).abs() < 1e-6);
    assert!((near(&k, 1) - 5000.0).abs() < 1e-9);
    assert!((near(&k, -1) - 2500.0).abs() < 1e-9);
}
