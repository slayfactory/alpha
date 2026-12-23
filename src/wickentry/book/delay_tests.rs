use super::*;

fn lot(coin: &str, t_blow: i64, size: f64) -> Lot {
    Lot {
        coin: coin.to_string(),
        sd: 1,
        t_blow,
        size,
        ..Lot::default()
    }
}

#[test]
fn a_slow_blow_takes_its_lots_from_the_slow_cell() {
    let (a, b, c) = (lot("A", 1, 1.0), lot("B", 2, 2.0), lot("B", 2, 3.0));
    let (fast, slow) = (vec![&a, &b], vec![&c]);
    let got = join(&fast, &slow, &|x| x.0 == "B");
    let sizes: Vec<f64> = got.iter().map(|l| l.size).collect();
    assert_eq!(sizes, vec![1.0, 3.0]);
    assert!(got.iter().all(|l| l.cell == JOINED));
    // a slow blow without a lot in the slow cell takes nothing
    assert_eq!(join(&fast, &[], &|x| x.0 == "B").len(), 1);
}

#[test]
fn the_crossing_is_on_the_straight_line_between_the_rows() {
    let rows = [(2, 120.0), (4, 100.0), (8, 40.0), (12, -20.0)];
    assert_eq!(crossing(&rows, 4, 50.0), Some(4.0 + 4.0 * 50.0 / 60.0));
    assert_eq!(crossing(&rows, 4, 0.0), Some(8.0 + 4.0 * 40.0 / 60.0));
    assert_eq!(crossing(&rows, 4, -30.0), None);
    assert_eq!(crossing(&rows, 4, 100.0), Some(4.0));
}

#[test]
fn the_draws_of_two_rows_are_the_same_blocks() {
    let a = row_of(4, vec![1.0, 2.0, 3.0, 4.0], 50, 1);
    let b = row_of(8, vec![2.0, 4.0, 6.0, 8.0], 50, 1);
    assert!(a
        .sums
        .iter()
        .zip(&b.sums)
        .all(|(a, b)| (2.0 * a - b).abs() < 1e-9));
}

#[test]
fn a_signal_exit_stands_on_a_bar_boundary_plus_the_delay() {
    // boundaries at 125 mod 250; a print every ms: the exit is the boundary + 4
    let v = [(125 + 4, 1), (375 + 4, 1), (1_125 + 4, 1)];
    assert_eq!(on_a_bar(&v, 4), (3, 3, 125));
    // one that is 1 ms late with a print every ms does not fit the same boundary
    let v = [(129, 1), (379, 1), (1_130, 1)];
    assert_eq!(on_a_bar(&v, 4).1, 2);
}

#[test]
fn the_cells_are_one_change_each() {
    for (cell, row, entry, exit) in CELLS {
        match row {
            "all" => assert_eq!(entry, exit, "{cell}"),
            "entry" => assert_eq!(exit, 4, "{cell}"),
            _ => assert_eq!(entry, 4, "{cell}"),
        }
    }
}
