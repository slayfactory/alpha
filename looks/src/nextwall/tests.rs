use super::h551::scan;
use super::report::{band, word};
use super::{came, decision, expected, known, reached, Mark, Print};

fn row(t: i64, mark: f64, index: f64) -> Mark {
    Mark { t, mark, index }
}

fn sell(t: i64, p: f64) -> Print {
    Print { t, p, bm: true }
}

fn buy(t: i64, p: f64) -> Print {
    Print { t, p, bm: false }
}

/// A fall: the second row holds the mark at -3 % with the index 4 % further down; two more rows catch up.
fn falling() -> Vec<Mark> {
    vec![
        row(0, 100.0, 100.0),
        row(1_000, 97.0, 93.12),
        row(2_000, 94.09, 93.12),
        row(3_000, 93.12, 93.12),
    ]
}

#[test]
fn the_decision_is_the_first_own_print_within_two_per_cent_plus_4_ms() {
    // the wall of the first row with a bound of 10 % is 90: 2 % short of it is 91.8
    let tape = [
        sell(50, 92.0),
        buy(60, 90.0),
        sell(70, 91.79),
        sell(80, 90.0),
    ];
    assert_eq!(decision(&tape, &falling(), 1, (0, 900), 0.10), Some(74));
    // before the blow and after its extreme nothing is read
    assert_eq!(decision(&tape, &falling(), 1, (75, 900), 0.10), Some(84));
    assert_eq!(decision(&tape, &falling(), 1, (0, 60), 0.10), None);
    // a row older than 1.5 s is no wall
    assert_eq!(
        decision(&[sell(9_000, 80.0)], &falling(), 1, (0, 9_999), 0.10),
        None
    );
}

#[test]
fn the_cap_is_told_only_from_a_row_already_received() {
    let rows = falling();
    // the row of 1 000 arrives at 1 095
    assert!(known(&rows, 1_094, -1.0).is_none_or(|k| k.r == 0 && k.a.is_none()));
    let k = known(&rows, 1_095, -1.0).expect("received");
    assert_eq!((k.r, k.capped, k.left), (1, true, Some(905)));
    // index 4 % under the mark: one row at least 3 %, two at least 4 %
    let (one, two) = k.a.expect("told");
    assert!(
        (one - 3.0).abs() < 1e-9 && (two - 4.0).abs() < 1e-9,
        "{one} {two}"
    );
    // the other way: nothing
    assert!(known(&rows, 1_095, 1.0).expect("received").a.is_none());
    // after the next stamp, before its arrival, the time left is past
    assert_eq!(known(&rows, 2_050, -1.0).expect("received").left, Some(-50));
    let (first, second) = came(&rows, 1, -1.0);
    assert!((first.unwrap() - 3.0).abs() < 1e-9);
    assert!((second.unwrap() - 3.9999999).abs() < 1e-5);
}

#[test]
fn a_held_mark_with_the_index_behind_tells_nothing() {
    let rows = [row(0, 100.0, 100.0), row(1_000, 97.0, 98.0)];
    let k = known(&rows, 1_100, -1.0).expect("received");
    assert!(k.capped && k.a.is_none());
}

#[test]
fn an_index_step_of_five_is_b() {
    let rows = [row(0, 100.0, 100.0), row(1_000, 99.0, 95.0)];
    let k = known(&rows, 1_100, -1.0).expect("received");
    assert!(k.b && !k.capped);
}

#[test]
fn futures_alone_expect_their_weight_of_the_move() {
    let rows = [row(0, 100.0, 100.0), row(1_000, 100.0, 100.0)];
    // the futures fell 2 % under an unchanged index, weight a half: 1 %
    let x = expected(&rows, 1, 0.5, (98.0, 100.0), -1.0).expect("told");
    assert!((x - 1.0).abs() < 1e-9, "{x}");
}

#[test]
fn the_reach_is_the_own_side_within_ten_seconds() {
    let tape = [buy(200, 80.0), sell(300, 89.5), sell(20_000, 80.0)];
    assert!(reached(&tape, 1, 100, 89.5));
    assert!(!reached(&tape, 1, 100, 89.0));
}

#[test]
fn chains_and_what_the_cap_tells() {
    let rows = [
        row(0, 100.0, 100.0),
        row(1_000, 97.0, 95.0),
        row(2_000, 94.09, 90.25),
        row(3_000, 92.0, 90.25),
    ];
    let (found, chains) = scan("X", &rows);
    assert_eq!((found.len(), chains), (2, vec![2]));
    assert!(found.iter().all(|x| x.told));
    assert!((found[0].index.unwrap() - 5.0).abs() < 1e-9);
    assert!(found[1].index.unwrap().abs() < 1e-9);
}

#[test]
fn the_bar() {
    assert!(word(39, 100.0).starts_with("too rare: 39"));
    assert!(word(0, 100.0).contains("no number of months"));
    assert!(word(40, 90.0).starts_with("worth a page"));
    assert!(word(40, 89.0).starts_with("does not come"));
    assert_eq!(band(&[]), "- (0 of 0)");
}
