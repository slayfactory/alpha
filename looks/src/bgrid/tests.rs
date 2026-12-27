use super::load::{cells, fine, Part};
use super::near::{gap, near_cols};
use super::rows::{band, limit, lot_of, quals, single};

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
fn a_distance_with_no_cell_prints_dashes_for_what_the_cell_made() {
    let v = [3.0, 0.0, 0.0, 0.0, 0.0];
    assert_eq!(near_cols(v, true), "\t3.00\t0.00\t0.00\t0.00\t0.00");
    assert_eq!(near_cols(v, false), "\t3.00\t-\t-\t-\t-");
}

#[test]
fn two_cells_on_one_blow_keep_their_own_first_ms_mark() {
    // the same blow, the near limit's order arrived later than live's and filled in its own first ms
    let live = part(1);
    let mut near = part(1);
    (near.t_order, near.t_in) = (99, 100);
    assert_eq!(
        (live.t_blow, live.coin.as_str()),
        (near.t_blow, near.coin.as_str())
    );
    assert!(!lot_of(&live, 1.0).book);
    assert!(lot_of(&near, 1.0).book);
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

#[test]
fn a_touch_counts_the_takers_at_the_price_only_and_the_near_exit_moves_by_the_price() {
    use super::touch::{at_price, moved};
    // a short's limit at 1.00: a buy under it, two prints at it (a buyer and a seller taking), then a print beyond
    let prints = [
        (1, 0.99, 10.0, false),
        (2, 1.00, 20.0, false),
        (3, 1.00, 5.0, true),
        (4, 1.01, 7.0, false),
    ];
    let r = at_price(&prints, -1, 1.00, 0.01);
    assert_eq!(
        (r.first, r.pass, r.takers),
        (Some(2), Some(4), vec![(2, 20.0)])
    );
    assert!(at_price(&prints[..1], -1, 1.00, 0.01).first.is_none());
    // the short sells 0.05 % higher than the near limit did: better by that much
    assert!((moved(0.01, -1, 1.0, 1.0005) - 0.0105).abs() < 1e-12);
    assert!((moved(0.01, 1, 1.0, 0.9995) - 0.0105).abs() < 1e-12);
}

#[test]
fn the_quote_crosses_on_what_the_prints_left() {
    use super::quote::{crosses, short_of};
    // a short's offer at 1.00: the picture's bid at 1.00 crosses it, a print under it since the picture has cleared that bid
    assert!(crosses((1.00, 1.01, 5), &[], -1, 1.00, 0.01));
    assert!(!crosses((1.00, 1.01, 5), &[(1, 0.98)], -1, 1.00, 0.01));
    assert!(!crosses((0.99, 1.00, 5), &[], -1, 1.00, 0.01));
    // a long's bid: the offer at it or under crosses
    assert!(crosses((0.99, 1.00, 5), &[], 1, 1.00, 0.01));
    assert!(!crosses((0.99, 1.00, 5), &[(1, 1.02)], 1, 1.00, 0.01));
    assert!((short_of(100.0, -1, 0.01, 0.0005) - 99.95).abs() < 1e-9);
    assert!((short_of(100.0, 1, 0.01, 0.0005) - 100.05).abs() < 1e-9);
}

#[test]
fn a_send_a_later_taker_saw_crossed_is_listed_though_the_picture_is_not_crossed() {
    use super::quote::listed;
    assert!(listed(Some(false), Some(true)));
    assert!(listed(Some(true), Some(false)));
    assert!(!listed(Some(false), Some(false)));
    assert!(!listed(None, None));
}
