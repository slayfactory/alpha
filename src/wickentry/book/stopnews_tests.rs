use super::{life_moves, moved_exit, parse_copies, CellCopy, Prints, Stored};

/// A long (the exit sells, `bm` true): the stop's trigger at 1001, the fill at 1000. With 4 ms of flight the run left at 1006.
const T: [i64; 7] = [1000, 1001, 1003, 1006, 1008, 1010, 1012];
const P: [f64; 7] = [100.0, 99.0, 98.5, 98.0, 99.5, 97.0, 96.0];
const BM: [bool; 7] = [true, true, true, true, false, true, true];

fn left(known: i64) -> (Option<(i64, f64)>, bool) {
    let tape = Prints {
        t: &T,
        p: &P,
        bm: &BM,
    };
    let stored = Stored {
        sd: 1.0,
        trigger: 1001,
        t_out: 1006,
        // 0.01 of slippage under the print
        p_out: 97.99,
    };
    moved_exit(&tape, stored, known, 4).expect("the trigger is a print")
}

#[test]
fn a_fill_known_by_the_trigger_changes_nothing() {
    assert_eq!(left(1000), (None, false));
    assert_eq!(left(1001), (None, false));
}

#[test]
fn a_stop_sent_at_the_news_leaves_at_the_first_print_of_its_side_after_the_flight() {
    // known at 1002: the order arrives at 1006, the print the run filled at
    assert_eq!(left(1002), (Some((1006, 98.0 - 0.01)), false));
    // known at 1004: it arrives at 1008, a buy print; the next sell stands at 1010
    assert_eq!(left(1004), (Some((1010, 97.0 - 0.01)), false));
}

/// A long bidding 100, filled by the third print of its ms (the second only touches), run's way out at 1005: a way out moved later counts
/// the later prints, one moved earlier loses them; the prints of the fill's ms before the fill are not the lot's.
#[test]
fn the_moves_are_counted_from_the_fill_to_the_way_out() {
    let tape = Prints {
        t: &[1000, 1000, 1000, 1001, 1005, 1005, 1010],
        p: &[110.0, 100.0, 99.0, 102.0, 99.5, 90.0, 105.0],
        bm: &[false, true, true, false, true, true, true],
    };
    let at = |out: i64| {
        let (mfe, mae) = life_moves(&tape, 1.0, 1000, 100.0, out).expect("a print at the way out");
        (mfe.round(), mae.round())
    };
    // the run's: the first sell print of 1005 is the way out, the print after it in that ms is not the lot's
    assert_eq!(at(1005), (200.0, -100.0));
    assert_eq!(at(1010), (500.0, -1000.0));
    assert_eq!(at(1001), (200.0, -100.0));
    assert!(life_moves(&tape, 1.0, 1000, 100.0, 1007).is_err());
}

#[test]
fn a_copy_is_four_numbers() {
    let c = parse_copies(&["3404:1504:4:4".to_string()]).expect("four numbers");
    assert_eq!(
        c,
        vec![CellCopy {
            id: 3404,
            from: 1504,
            news: 4,
            lat: 4
        }]
    );
    assert!(parse_copies(&["3404:1504:4".to_string()]).is_err());
}
