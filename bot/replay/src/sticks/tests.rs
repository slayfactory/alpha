use alpha_bot::types::{Coin, Note, Side};

use super::*;

const T: i64 = 1_798_761_600_000;

/// A line as the program writes it: the note's own debug form, stamped `late_us` after the turn's ms.
fn line(coin: u16, side: Side, sig_ms: i64, late_us: i64) -> String {
    let note = Note::Stick {
        coin: Coin(coin),
        side,
        sig_ms,
        reference: 6_207_000,
        extreme: 6_447_000,
    };
    format!("{}\tnote\t{note:?}\n", sig_ms * NS_IN_MS + late_us * 1_000)
}

#[test]
fn a_made_log_gives_its_shares() {
    let log = [
        // one second with three sticks: 4.9 ms (in time), 5.0 ms (late), one not C's (late)
        line(1, Side::Long, T, 4_300),
        line(2, Side::Short, T + 100, 4_400),
        line(3, Side::Short, T + 200, 20_000),
        // a second of its own: in time
        line(1, Side::Long, T + 5_000, 1_000),
        // the other side of coin 3 is C's: late
        line(3, Side::Long, T + 9_000, 9_000),
        // too old to be sent; stamped before its turn
        line(4, Side::Long, T + 20_000, 1_500_000),
        line(5, Side::Long, T + 30_000, -200),
        "1798761600000000000\tnote\tBounce { coin: Coin(1), side: Long, sig_ms: 1798761600000 }\n"
            .to_string(),
        "1798761600000000000\tclock\tentries would be closed\n".to_string(),
    ]
    .concat();
    let ask = Ask {
        way_ns: ns_of_ms("0.6").unwrap(),
        offset_ns: 0,
        busy: 3,
        skip: skip_of(&["3:Short".to_string()]).unwrap(),
    };
    let got = count(&[log], &ask).unwrap();
    let tally = |sticks, late| Tally { sticks, late };
    assert_eq!(
        got,
        Count {
            ours: tally(5, 2),
            ours_busy: tally(2, 1),
            other: tally(1, 1),
            other_busy: tally(1, 1),
            stale: 1,
            before_turn: 1,
        }
    );
    assert!(got
        .text(&ask)
        .starts_with("C's coins: 5 sticks, 2 late = 40.0 %\n"));
}

#[test]
fn the_offset_left_is_taken_off() {
    let ask = |offset: &str| Ask {
        way_ns: ns_of_ms("0.6").unwrap(),
        offset_ns: ns_of_ms(offset).unwrap(),
        busy: 2,
        skip: Skip::new(),
    };
    let log = [line(1, Side::Long, T, 4_400)];
    assert_eq!(count(&log, &ask("0")).unwrap().ours.late, 1);
    // the bot's clock half a ms ahead: the order arrived at 4.5
    assert_eq!(count(&log, &ask("0.5")).unwrap().ours.late, 0);
    assert_eq!(ns_of_ms("-0.5").unwrap(), -500_000);
    assert_eq!(ns_of_ms("4").unwrap(), 4 * NS_IN_MS);
}
