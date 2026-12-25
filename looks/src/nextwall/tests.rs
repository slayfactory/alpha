use super::after::{says, vote, Group, Signal};
use super::h551::scan;
use super::report::{band, word};
use super::second::{alive_end, moments, spot_index, Stick};
use super::{came, decision, expected, known, reached, same_sticks, Blow, Event, Mark, Print};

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

/// A fall of the second moment: the rows of `falling`, the touch at 100 ms.
fn stick<'a>(rows: &'a [Mark], tape: &'a [Print], end: i64) -> Stick<'a> {
    Stick {
        rows,
        tape,
        sd: 1,
        bound: 0.10,
        from: 100.0,
        t0: 0,
        touch: 104,
        end,
        weight: None,
        spot: None,
    }
}

#[test]
fn the_stick_is_alive_until_two_per_cent_back_from_its_furthest() {
    // 89 then 90.8: 2.02 % back; the buy does not count
    let tape = [
        sell(100, 90.0),
        sell(500, 89.0),
        buy(600, 95.0),
        sell(700, 90.79),
    ];
    assert_eq!(alive_end(&tape, 1, 100), 699);
    assert_eq!(alive_end(&tape[..3], 1, 100), 10_100);
}

#[test]
fn a_moment_is_every_row_received_after_the_touch_while_alive() {
    let rows = falling();
    // the walls: row 1 000 -> 87.3, row 2 000 -> 84.68, row 3 000 -> 83.8
    let tape = [
        sell(100, 91.5),
        sell(1_050, 87.3),
        sell(2_010, 84.0),
        sell(2_050, 86.0),
    ];
    let m = moments(&stick(&rows, &tape, 2_500));
    // the row of 0 was received before the touch at 104; the row of 3 000 comes after the stick, marked so
    assert_eq!(
        m.iter().map(|x| (x.k, x.t)).collect::<Vec<_>>(),
        vec![(1, 1_099), (2, 2_099), (3, 3_099)]
    );
    assert_eq!(
        m.iter().map(|x| x.alive).collect::<Vec<_>>(),
        vec![true, true, false]
    );
    let first = &m[0];
    assert_eq!(first.known.left, Some(901));
    assert!((says(Signal::Cap, first).unwrap() - 3.0).abs() < 1e-9);
    assert_eq!(says(Signal::Twin, first), None);
    assert!((first.came.0.unwrap() - 3.0).abs() < 1e-9);
    // the price 87.3 stands at the wall, 3.09 % short of the known next one (87.3 x 0.97)
    assert!(first.at_wall.abs() < 1e-9, "{}", first.at_wall);
    assert!((first.at_known.unwrap() + 3.0928).abs() < 1e-3);
    // within 1 s of the next row's stamp the stick came to 84.0: past 94.09 x 0.9 = 84.681 by 0.8 %
    assert!((first.past_next.unwrap() - 0.804).abs() < 1e-2);
    // five per cent from 100 it was at both moments
    assert!(m.iter().all(|x| x.five));
}

#[test]
fn an_event_votes_once_by_its_first_moment_that_speaks() {
    let rows = falling();
    let tape = [sell(100, 91.5)];
    let blow = Blow {
        coin: "X".into(),
        sd: 1,
        t0: 0,
        until: 1_000,
        bound: 0.10,
        from: 100.0,
    };
    let mut e = Event {
        blow,
        t: 104,
        known: None,
        came: (None, None),
        expect: None,
        new_wall: None,
        past_half: None,
        at_wall: false,
        wall: 0.0,
        moments: moments(&stick(&rows, &tape, 10_100)),
        end: 10_100,
        same_stick: false,
        five_at_touch: false,
    };
    assert_eq!(e.moments.len(), 3);
    let by = |e: &Event, s, x, k| vote(e, s, x, k, Group::All).map(|m| m.k);
    // the rows of 1 000 and 2 000 stepped 3 % (the second with 1.03 % left), the row of 3 000 did not
    assert_eq!(by(&e, Signal::Cap, 0.5, 0), Some(1));
    assert_eq!(by(&e, Signal::Cap, 0.5, 2), Some(2));
    assert_eq!(by(&e, Signal::Cap, 2.0, 2), None);
    // the twin's first is only of an event the cap never spoke of
    assert_eq!(by(&e, Signal::Twin, 0.5, 0), None);
    assert_eq!(by(&e, Signal::Twin, 0.5, 2), None);
    assert_eq!(by(&e, Signal::Twin, 0.5, 3), Some(3));
    e.moments.drain(..2);
    assert_eq!(by(&e, Signal::Twin, 0.5, 0), Some(3));
    assert_eq!(
        vote(&e, Signal::Every, 0.5, 0, Group::AtWall).map(|m| m.k),
        None
    );
    let mut two = vec![e.clone(), e.clone(), e];
    two[1].t = 10_104;
    two[2].t = 10_105;
    same_sticks(&mut two);
    assert_eq!(
        two.iter().map(|x| x.same_stick).collect::<Vec<_>>(),
        vec![false, true, false]
    );
}

#[test]
fn the_spot_sum_moves_the_index_by_the_weighted_moves() {
    assert_eq!(spot_index(100.0, &[]), None);
    let x = spot_index(100.0, &[(0.5, 10.0, 9.8), (0.25, 2.0, 2.0)]).unwrap();
    assert!((x - 99.0).abs() < 1e-9, "{x}");
}
