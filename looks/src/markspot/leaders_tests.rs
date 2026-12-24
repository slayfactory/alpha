use super::*;

/// A coin with two tapes of one venue (the main pair and a cross pair) beside another venue: `err` and `turn` by tape.
fn coin(err: [f64; 3], turn: [f64; 3]) -> Lead {
    let tapes = [
        ("binance_spot", false),
        ("okx_spot", false),
        ("binance_spot", true),
    ];
    let mut l = Lead::new("XUSDT", tapes.map(|(v, c)| (v.to_string(), c)).into(), 1750);
    l.big = 100;
    l.moves_big = 1.0;
    for e in &mut l.err_big {
        *e = vec![err[0], err[1], err[2], 0.9];
    }
    l.turn = turn.to_vec();
    l
}

#[test]
fn a_hit_on_either_tape_of_the_larger_venue_is_a_hit() {
    // the main pair is the best, the cross pair has no turnover of its own
    let main = coin([0.1, 0.5, 0.3], [100.0, 50.0, f64::NAN]);
    // the cross pair is the best: still the venue of the larger turnover
    let cross = coin([0.3, 0.5, 0.1], [100.0, 50.0, f64::NAN]);
    let c = count(&[&main, &cross], 0, true);
    assert_eq!((c.top_best, c.top_known), (2, 2));
    // two venues a coin, not three tapes
    assert!((c.chance - 1.0).abs() < 1e-12);
    assert_eq!(c.by["binance_spot"], (2, 2, 2));
    assert_eq!(c.by["okx_spot"], (2, 0, 0));
}

#[test]
fn a_venue_without_a_turnover_leaves_the_coin_out_of_the_turnover_count() {
    let l = coin([0.1, 0.5, 0.3], [100.0, f64::NAN, f64::NAN]);
    let c = count(&[&l], 0, true);
    assert_eq!((c.top_known, c.top_best), (0, 0));
    assert_eq!(c.by["binance_spot"], (1, 1, 0));
}
