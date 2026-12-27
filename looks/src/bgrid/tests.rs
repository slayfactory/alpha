use super::load::{cells, fine, Part};
use super::near::gap;
use super::rows::{band, limit, quals, single};

#[test]
fn a_short_waits_above_and_a_long_below() {
    // our short sells at 100 above the market: the best print is the highest one
    assert!((gap(&[98.0, 99.5, 99.0], -1, 100.0).unwrap() - 0.005).abs() < 1e-12);
    // our long buys at 100 under the market: the best print is the lowest one
    assert!((gap(&[102.0, 100.3, 101.0], 1, 100.0).unwrap() - 0.003).abs() < 1e-12);
    // past the price is no gap
    assert_eq!(gap(&[101.0], -1, 100.0), Some(0.0));
    assert_eq!(gap(&[99.0], 1, 100.0), Some(0.0));
    assert_eq!(gap(&[], 1, 100.0), None);
}

fn part(sd: i8) -> Part {
    Part {
        grid: 0,
        coin: "AAAUSDT".to_string(),
        sd,
        t_blow: 0,
        t_order: 90,
        t_in: 100,
        t_out: 200,
        p_in: 100.0,
        size: 100.0,
        net: 0.0,
        fine: true,
        step: 0.1,
    }
}

#[test]
fn the_take_stands_our_way_and_fills_a_step_past() {
    assert!((limit(100.0, 1, 0.1, 0.01) - 101.0).abs() < 1e-9);
    assert!((limit(100.0, -1, 0.1, 0.01) - 99.0).abs() < 1e-9);
    let p = part(1);
    let prints = [
        // too early: under two flights after the fill
        (107, 102.0, 1020.0, false),
        // at the limit, not past it
        (110, 101.0, 1010.0, false),
        // a taker's sell does not take our sell
        (111, 102.0, 1020.0, true),
        (112, 101.1, 202.2, false),
        // the exit's own ms
        (200, 102.0, 1020.0, false),
    ];
    let got = quals(&p, 101.0, &prints);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, 112);
    assert!((got[0].1 - 2.0).abs() < 1e-9);
}

#[test]
fn a_step_is_fine_on_the_blow_own_day_only() {
    let mut steps = std::collections::HashMap::new();
    steps.insert(("AAAUSDT".to_string(), 0), 0.001);
    assert!(fine(&steps, "AAAUSDT", 5, 100.0));
    assert!(!fine(&steps, "AAAUSDT", 5, 1.0));
    assert!(!fine(&steps, "BBBUSDT", 5, 100.0));
}

#[test]
fn the_cells_and_their_names() {
    let got = cells(&["7001:1.5:-0.3".to_string()]).unwrap();
    assert_eq!((got.len(), got[0].id, got[1].id), (2, 3404, 7001));
    assert_eq!(single(got[1].bounce, got[1].off), "b1.5o-0.3");
    assert!(cells(&["7001:1".to_string()]).is_err());
}

#[test]
fn a_band_of_nothing_drawn_is_that_nothing() {
    let (lo, hi) = band(&[1.0, 1.0, 1.0], 50);
    assert_eq!((lo, hi), (3.0, 3.0));
}
