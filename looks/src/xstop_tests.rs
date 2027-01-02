//! Made prints: the trigger, -2021, a level never reached, the cancel.

use super::*;

/// A long blow on the step 1: the reference 100_000, then the prints (ms, price); the 5 % print is the second.
fn made(prints: &[(i64, i64)]) -> (Tape, Blow) {
    let mut tape = Tape::default();
    for &(t, p) in [(0, 100_000)].iter().chain(prints) {
        tape.t.push(t);
        tape.p.push(p);
        tape.v.push(1_000.0);
        tape.bm.push(true);
    }
    (tape, Blow { sd: 1, i: 1, j: 0 })
}

fn stick(tape: &Tape, b: Blow) -> Stick<'_> {
    Stick {
        tape,
        b,
        rp: 100_000.0,
        step: 1,
        still: false,
        coin: "X",
        ends: HashMap::new(),
        exits: HashMap::new(),
    }
}

#[test]
fn the_stop_fires_at_the_touching_print_and_not_before_it_is_alive() {
    // 5 % at 2000 ms, the new extreme at 2001, 2 % back from it at 2030
    let (tape, b) = made(&[
        (2_000, 95_000),
        (2_001, 94_000),
        (2_030, 95_880),
        (2_031, 95_880),
    ]);
    let v = bounce(&tape, b).unwrap();
    assert_eq!((v.t, v.ext, v.ext_ms), (2_030, 94_000, 2_001));
    // alive 7 ms after its print: the order of the first extreme was cancelled by the second's (sent at 2010, the spacing)
    let (t, o) = plain(&tape, b, v, 7).unwrap();
    assert_eq!((t, o.ext), (2_030, 94_000));
    // the bounce comes 2 ms after the extreme: the second order is not alive and the first's trigger is not touched
    let (tape, b) = made(&[(2_000, 95_000), (2_020, 94_000), (2_022, 95_880)]);
    let v = bounce(&tape, b).unwrap();
    assert!(plain(&tape, b, v, 7).is_none());
}

#[test]
fn a_trigger_at_or_behind_the_price_is_refused() {
    // sent at 1900 at a 4 % fall; the price is over the trigger (96 900) before the order is taken at 1907: refused,
    // and sent again at 1910; that one fires at 2030
    let (tape, b) = made(&[
        (1_900, 96_000),
        (1_903, 96_950),
        (1_910, 96_000),
        (2_000, 95_000),
        (2_030, 96_900),
    ]);
    let b = Blow { i: 4, ..b };
    let v = bounce(&tape, b).unwrap();
    let mut st = stick(&tape, b);
    let rests = ahead(&mut st, v, 10, 0, 7, 4);
    assert!(rests.iter().all(|r| r.fired == 2_030));
    let first = rests.first().unwrap();
    assert_eq!((first.src, first.d), ("reached", 50));
}

#[test]
fn a_level_never_reached_rests_under_the_extreme_and_is_cancelled() {
    // the fall stops at 4 %, comes back over the 5 % level's trigger (96 900), then falls through the level
    let (tape, b) = made(&[
        (1_900, 96_000),
        (1_950, 96_950),
        (1_990, 97_000),
        (2_000, 95_000),
        (2_005, 94_900),
        (2_100, 96_900),
    ]);
    let b = Blow { i: 4, ..b };
    let v = bounce(&tape, b).unwrap();
    let mut st = stick(&tape, b);
    let rests = ahead(&mut st, v, 10, 0, 7, 4);
    let first = rests.first().unwrap();
    assert_eq!((first.src, first.d, first.fired), ("unreached", 50, 1_950));
    assert_eq!(first.cancel, 1_957);
    // it would fill at 2000, after the cancel
    assert!(first.fill.is_some_and(|(ms, _)| ms > first.cancel));
}

#[test]
fn the_robot_sends_on_the_rolling_reference_and_counts_a_fall_that_never_blows() {
    // a 4 % fall that comes back: level 5 is sent, never reached, fired on the way up and dropped
    let (tape, _) = made(&[(1_900, 96_000), (1_950, 96_950), (3_500, 97_000)]);
    let mut blocks = HashMap::new();
    let mut out = Out::default();
    xrobot::day(
        "X",
        &tape,
        (0, tape.t.len()),
        1,
        &[],
        |_| true,
        &mut blocks,
        &mut out,
    );
    assert!(out.sent.get(&(10, 7)).is_some_and(|s| s.contains(&1_900)));
    assert!(out
        .said
        .keys()
        .any(|k| k.starts_with("fall\t10-7\tlong\tnoblow")));
    // no print reaches the level: no lot
    assert!(out.lots.is_empty());
}
