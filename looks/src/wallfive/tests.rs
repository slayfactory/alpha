use super::five::{borders, events, gap, holm, last_coef, Lot, Order};
use super::wall::{walk, Clock, Print};
use super::Mark;

/// A fall (our side is a buy): the wall of a mark of 100 and a bound of 10 % is 90.
fn row(t: i64, mark: f64) -> Mark {
    Mark {
        t,
        mark,
        index: mark,
    }
}

fn sell(t: i64, p: f64) -> Print {
    Print { t, p, bm: true }
}

fn buy(t: i64, p: f64) -> Print {
    Print { t, p, bm: false }
}

const ROWS: [(i64, f64); 3] = [(0, 100.0), (1_000, 98.0), (2_000, 96.0)];

fn rows() -> Vec<Mark> {
    ROWS.iter().map(|&(t, m)| row(t, m)).collect()
}

#[test]
fn only_the_sticks_own_side_is_read() {
    // a buy 3 % up is the spread of a rush, not a turn; the sell 0.6 % past the wall comes after the row that allows it
    let tape = [sell(100, 90.0), buy(200, 92.7), sell(1_100, 89.4)];
    let h = walk(&tape, &rows(), 1, (100, 1_100), 0.10, 0.0).expect("touched");
    assert_eq!((h.kind, h.after_turn), (1, false));
    assert!(h.max_turn < 1e-9, "{}", h.max_turn);
    assert_eq!(h.clock, Clock::After(100));
}

#[test]
fn a_pass_after_a_turn_is_kind_two() {
    let tape = [sell(100, 90.0), sell(400, 91.9), sell(1_200, 89.0)];
    let h = walk(&tape, &rows(), 1, (100, 1_100), 0.10, 0.0).expect("touched");
    assert_eq!((h.kind, h.after_turn, h.gate), (2, true, 2));
}

#[test]
fn a_pass_before_the_next_row_is_out_of_the_clock() {
    let tape = [sell(100, 90.0), sell(900, 89.0)];
    let h = walk(&tape, &rows(), 1, (100, 1_100), 0.10, 0.0).expect("touched");
    assert_eq!(h.clock, Clock::BeforeRow);
    // a price step of 1.0 (1.1 % of the old wall) makes the same print no pass at all
    let coarse = walk(&tape, &rows(), 1, (100, 1_100), 0.10, 1.1).expect("touched");
    assert_eq!(coarse.clock, Clock::NoPass);
}

#[test]
fn a_print_far_from_the_wall_is_no_touch_and_a_rise_mirrors_a_fall() {
    assert!(walk(&[sell(100, 90.2)], &rows(), 1, (100, 1_100), 0.10, 0.0).is_none());
    // a rise: buyers, the wall above
    let h = walk(
        &[buy(100, 110.0), buy(300, 107.5)],
        &rows(),
        -1,
        (100, 1_100),
        0.10,
        0.0,
    )
    .expect("touched");
    assert_eq!(h.kind, 2);
}

#[test]
fn the_gap_is_plus_the_sticks_way() {
    assert!((gap(95.0, 100.0, 1) - 5.0).abs() < 1e-9);
    assert!((gap(105.0, 100.0, -1) - 5.0).abs() < 1e-9);
    assert!((gap(105.0, 100.0, 1) + 5.0).abs() < 1e-9);
}

#[test]
fn the_borders_next_to_five_are_left_out() {
    let b = borders();
    assert_eq!(b.len(), 16);
    assert!(b.iter().all(|x| (x - 5.0).abs() > 0.5));
    assert_eq!((b.first(), b.last()), (Some(&3.0), Some(&8.0)));
}

#[test]
fn one_event_over_four_grids() {
    let order = |grid| Order {
        grid,
        coin: "A".into(),
        sd: 1,
        t_blow: 7,
        send: 10 + i64::try_from(grid).expect("small"),
        t_order: 14,
        price: 1.0,
        reference: 1.1,
        blow: 4.0,
    };
    let lot = |grid, usd| Lot {
        grid,
        t_in: 20,
        p_in: 1.0,
        usd,
        mae: 0.0,
        beyond: 0.0,
    };
    let v = events(vec![
        (order(2), lot(2, 5.0)),
        (order(0), lot(0, -5.0)),
        (order(3), lot(3, 15.0)),
        (order(1), lot(1, 5.0)),
    ]);
    assert_eq!(v.len(), 1);
    let (first, lots) = v.into_iter().next().expect("one");
    assert_eq!((first.grid, lots.len()), (0, 4));
    let e = super::five::Event {
        order: first,
        lots,
        gap: None,
        gap_before: None,
        weight: 0,
        fine: false,
    };
    // 20 $ over four grids of 5 $ a lot = 1 R
    assert!((e.r() - 1.0).abs() < 1e-9);
}

#[test]
fn a_column_already_held_is_dropped_and_holm_splits_the_level() {
    // y = 1 + 2 x over x = 0, 1, 2 with a column equal to the constant between them
    let x = [[1.0, 1.0, 0.0], [1.0, 1.0, 1.0], [1.0, 1.0, 2.0]];
    let xtx: Vec<Vec<f64>> = (0..3)
        .map(|i| {
            (0..3)
                .map(|j| {
                    x.iter()
                        .map(|r| r.get(i).expect("i") * r.get(j).expect("j"))
                        .sum()
                })
                .collect()
        })
        .collect();
    let xty: Vec<f64> = (0..3)
        .map(|i| {
            x.iter()
                .zip([1.0, 3.0, 5.0])
                .map(|(r, y)| r.get(i).expect("i") * y)
                .sum()
        })
        .collect();
    assert!((last_coef(&xtx, &xty) - 2.0).abs() < 1e-9);
    assert_eq!(holm(0.01, 0.04), (0.025, 0.05));
    assert_eq!(holm(0.04, 0.03), (0.025, 0.025));
}
