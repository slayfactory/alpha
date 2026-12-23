use super::*;

fn lot(coin: &str, t_in: i64, t_out: i64, size: f64) -> Lot {
    Lot {
        cell: BASE,
        coin: coin.into(),
        sd: -1,
        t_in,
        t_out,
        size,
        p_in: 1.0,
        ..Lot::default()
    }
}

#[test]
fn a_deposit_takes_the_lots_that_find_room_grid_by_grid() {
    let a = lot("A", 10, 100, 400.0);
    let b = lot("B", 20, 30, 200.0);
    let c = lot("C", 30, 40, 100.0);
    let d = lot("D", 100, 110, 500.0);
    let mut e = lot("E", 15, 20, 500.0);
    e.phase = 250;
    let got: Vec<&str> = grant(&[&d, &c, &b, &a, &e])
        .iter()
        .map(|l| l.coin.as_str())
        .collect();
    assert_eq!(got, ["A", "C", "D", "E"]);
}

#[test]
fn episodes_match_one_to_one_the_nearest_first() {
    let base = [
        lot("A", 100_000, 0, 1.0),
        lot("A", 130_000, 0, 1.0),
        lot("B", 100_000, 0, 1.0),
    ];
    let cell = [lot("A", 129_000, 0, 1.0), lot("B", 200_000, 0, 1.0)];
    let b: Vec<&Lot> = base.iter().collect();
    let c: Vec<&Lot> = cell.iter().collect();
    assert_eq!(matched(&b, &c), [(1, 0)]);
}

#[test]
fn holm_stops_at_the_first_that_fails() {
    assert_eq!(
        holm(&[0.001, 0.04, 0.011, 0.02], 0.025),
        [true, false, false, false]
    );
    assert_eq!(holm(&[0.001, 0.012, 0.006], 0.025), [true, true, true]);
}

#[test]
fn a_fine_step_is_under_a_hundredth_of_a_percent() {
    let mut l = lot("A", FIRST_DAY * DAY_MS + 3 * DAY_MS, 0, 500.0);
    l.step = Some(0.000_09);
    l.own_bps = 100.0;
    assert!(l.in_set(Set::Fine) && !l.in_set(Set::Rest));
    assert!((l.usd() - 5.0).abs() < 1e-12 && (l.r() - 1.0).abs() < 1e-12);
    assert_eq!((l.block(), l.month()), (1, 0));
    l.step = None;
    assert!(l.in_set(Set::Rest));
}

/// A rise of 3 %, a pullback of 2.4 %, then the high is taken again: the short's order stands at 106.
fn short_at_106() -> Lot {
    let mut l = lot("A", 130_000, 0, 500.0);
    l.t_blow = 100_000;
    l.ref_price = 100.0;
    l.extreme = 106.0;
    l
}

#[test]
fn a_run_that_bounced_before_the_extreme_and_the_return_before_the_fill() {
    let l = short_at_106();
    let t = [
        60_000, 70_000, 70_500, 80_000, 100_000, 101_000, 102_000, 120_000,
    ];
    let bounced = [100.0, 100.0, 103.0, 100.5, 105.0, 106.0, 104.5, 106.0];
    let b = before(&t, &bounced, &l);
    assert!(b.bounced);
    assert!((b.back.unwrap() - 0.25).abs() < 1e-12);
    let one_run = [100.0, 100.0, 103.0, 102.5, 105.0, 106.0, 104.5, 106.0];
    assert!(!before(&t, &one_run, &l).bounced);
}

#[test]
fn the_mean_over_the_sd_of_a_day_counts_every_day() {
    let v = msd(&[1.0, 0.0, 2.0]);
    assert!((v - 1.0).abs() < 1e-12);
}

#[test]
fn a_two_by_two_system_is_solved_with_a_pivot() {
    let x = solve(vec![vec![0.0, 1.0], vec![2.0, 0.0]], vec![3.0, 4.0]).unwrap();
    assert!((x[0] - 2.0).abs() < 1e-12 && (x[1] - 3.0).abs() < 1e-12);
    assert!(solve(vec![vec![1.0, 1.0], vec![1.0, 1.0]], vec![1.0, 1.0]).is_none());
}

#[test]
fn the_parts_of_a_position_are_one_lot() {
    let mut a = lot("A", 10, 20, 100.0);
    let mut b = lot("A", 10, 30, 300.0);
    (a.own_bps, b.own_bps) = (40.0, -20.0);
    let got = merged([(1, a), (1, b)]);
    assert_eq!(got.len(), 1);
    assert!((got[0].usd() + 0.2).abs() < 1e-12);
    assert_eq!(
        (got[0].t_out, got[0].size.to_bits()),
        (30, 400.0f64.to_bits())
    );
}

#[test]
fn the_fresh_set_looks_back_only() {
    let lot = |cell: u32, coin: &str, sd: i8, t_in: i64| Lot {
        cell,
        coin: coin.into(),
        sd,
        t_in,
        blow_pct: 3.5,
        ..Lot::default()
    };
    // by hand: A follows a base lot by 10 s, B precedes one by 10 s, C has one of the other side before it, D one at the same ms
    let small = [
        lot(1701, "A", -1, 100_000),
        lot(1701, "B", -1, 100_000),
        lot(1701, "C", -1, 100_000),
        lot(1701, "D", -1, 100_000),
    ];
    let base = [
        lot(BASE, "A", -1, 90_000),
        lot(BASE, "B", -1, 110_000),
        lot(BASE, "C", 1, 90_000),
        lot(BASE, "D", -1, 100_000),
    ];
    let names = std::collections::BTreeMap::new();
    let read = Read {
        base: BASE,
        names: &names,
        cells: [
            (1701, small.iter().collect()),
            (BASE, base.iter().collect()),
        ]
        .into(),
        only: Vec::new(),
        draws: 1,
        seed: 1,
    };
    let coins = |past: bool| -> Vec<&str> {
        fresh_3_4(&read, past)
            .iter()
            .map(|l| l.coin.as_str())
            .collect()
    };
    assert_eq!(coins(true), ["B", "C"]);
    assert_eq!(coins(false), ["C"]);
}
