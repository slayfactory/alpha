use super::exits::{close, Out, Prints};
use super::machine::{price_of, End, Ends, Machine, Order, Tape};
use super::VARIANTS;
use crate::wickentry::newhighs::wall_stream::Marks;

const E8: i64 = 100_000_000;
/// 0.01 in 1e8 units
const TICK: i64 = 1_000_000;

struct Never;

impl Ends for Never {
    fn wave(&mut self, _: usize, _: i8) -> i64 {
        i64::MAX
    }
    fn exit(&mut self, _: usize, _: i8) -> i64 {
        i64::MAX
    }
}

fn marks(rows: &[(i64, f64)]) -> Marks {
    Marks {
        t: rows.iter().map(|x| x.0).collect(),
        mark: rows.iter().map(|x| px(x.1)).collect(),
        index: rows.iter().map(|x| px(x.1)).collect(),
        ..Marks::default()
    }
}

#[allow(clippy::cast_possible_truncation)]
fn px(x: f64) -> i64 {
    (x * 1e8).round() as i64
}

/// The orders of the main variant (true wall 15 %, 1.5 % before it) over a hand tape; the sell's price on a mark of 100 is 113.27.
fn run(prints: &[(i64, f64)], rows: &[(i64, f64)]) -> Vec<Order> {
    let marks = marks(rows);
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<i64> = prints.iter().map(|x| px(x.1)).collect();
    let mut bounds = vec![None; VARIANTS];
    if let Some(x) = bounds.first_mut() {
        *x = Some(0.15);
    }
    let mut m = Machine::new(&marks, bounds);
    m.run(
        Tape {
            t: &t,
            p: &p,
            tick: TICK,
        },
        0,
        100_000,
        &mut Never,
    );
    m.finish(100_000);
    m.done
}

#[test]
fn the_price_stands_before_the_wall_and_rounds_away_from_it() {
    // upper wall 115, 1.5 % before it 113.275 -> 113.27; lower wall 85, 86.275 -> 86.28
    assert_eq!(price_of(100 * E8, 0.15, 0.015, -1, TICK).0, px(113.27));
    assert_eq!(price_of(100 * E8, 0.15, 0.015, 1, TICK).0, px(86.28));
}

#[test]
fn an_order_is_refused_when_the_price_is_there() {
    let got = run(&[(1_000, 100.0), (2_500, 113.5)], &[(2_000, 100.0)]);
    assert_eq!(got.len(), 1);
    assert_eq!(
        got.first().map(|o| (o.end, o.end_t)),
        Some((End::Refused, 2_504))
    );
}

#[test]
fn an_order_moves_only_after_the_move_arrives() {
    let rows = [(2_000, 100.0), (3_000, 101.0)];
    // the row of 3 000 is known at 3 095 and the move arrives at 3 099
    let early = run(&[(1_000, 100.0), (2_500, 101.5), (3_098, 113.3)], &rows);
    assert_eq!(
        early.first().map(|o| (o.end, o.price)),
        Some((End::Filled, px(113.27)))
    );
    let late = run(&[(1_000, 100.0), (2_500, 101.5), (3_100, 113.3)], &rows);
    assert_eq!(
        late.first().map(|o| (o.end, o.price, o.moves)),
        Some((End::Resting, px(114.40), 1))
    );
}

#[test]
fn no_row_is_used_before_its_stamp_and_95_ms() {
    // the row of 2 406 is known at 2 501, one ms after the arming
    let got = run(
        &[(1_000, 100.0), (2_500, 101.5)],
        &[(2_000, 100.0), (2_406, 200.0)],
    );
    assert_eq!(got.first().map(|o| o.arm_mark), Some(100 * E8));
}

#[test]
fn a_print_at_the_price_is_not_a_fill() {
    let got = run(
        &[(1_000, 100.0), (2_500, 101.5), (2_600, 113.27)],
        &[(2_000, 100.0)],
    );
    assert_eq!(
        got.first().map(|o| (o.end, o.at_price)),
        Some((End::Resting, true))
    );
    let past = run(
        &[
            (1_000, 100.0),
            (2_500, 101.5),
            (2_600, 113.27),
            (2_700, 113.28),
        ],
        &[(2_000, 100.0)],
    );
    assert_eq!(
        past.first().map(|o| (o.end, o.fill_px)),
        Some((End::Filled, px(113.28)))
    );
}

#[test]
fn one_order_a_coin_and_side() {
    // the move stands, falls back and stands again while the first order rests
    let got = run(
        &[
            (1_000, 100.0),
            (2_500, 101.5),
            (4_000, 100.0),
            (6_000, 101.6),
        ],
        &[(2_000, 100.0)],
    );
    assert_eq!(got.iter().filter(|o| o.sd == -1).count(), 1);
}

/// A long lot filled on print 0 at 100 ms; the prints after it, each with "did it hit the bid".
fn closing(prints: &[(i64, f64, bool)], stop: f64, macd: i64, target: Option<f64>) -> Out {
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<i64> = prints.iter().map(|x| px(x.1)).collect();
    let bm: Vec<bool> = prints.iter().map(|x| x.2).collect();
    let x = Prints {
        t: &t,
        p: &p,
        bm: &bm,
    };
    close(&x, 0, 1, px(stop), macd, target.map(px))
}

#[test]
fn nothing_of_ours_stands_before_the_fill_is_known_and_our_order_has_flown() {
    // the stop is touched 1 ms after the fill: sent when the fill is known (104), there at 108
    let got = closing(
        &[
            (100, 100.0, true),
            (101, 97.0, true),
            (107, 96.0, true),
            (108, 96.5, false),
            (109, 95.5, true),
        ],
        98.0,
        i64::MAX,
        None,
    );
    assert_eq!(
        (got.how, got.t_dec, got.t_out, got.px),
        ("stop", 101, 109, px(95.5))
    );
}

#[test]
fn an_exit_fills_on_our_own_side_from_its_arrival() {
    // the bar closes at 250: there at 254; the lift of the ask at 254 is not ours
    let got = closing(
        &[
            (100, 100.0, true),
            (253, 101.0, true),
            (254, 101.5, false),
            (255, 101.2, true),
        ],
        98.0,
        250,
        None,
    );
    assert_eq!((got.how, got.t_out, got.px), ("macd", 255, px(101.2)));
}

#[test]
fn the_target_needs_a_print_beyond_it() {
    let prints = [
        (100, 100.0, true),
        (105, 103.0, false),
        (200, 102.0, false),
        (300, 102.5, false),
    ];
    // a print beyond before the order stands (108), a print at the price, then one beyond
    let got = closing(&prints, 98.0, 150, Some(102.0));
    assert_eq!((got.how, got.t_out, got.px), ("target", 300, px(102.0)));
}

/// The main order over a hand tape under another timing and arming limit, the messages kept.
fn run_as(
    prints: &[(i64, f64)],
    rows: &[(i64, f64)],
    known: i64,
    flight: i64,
    within: Option<f64>,
) -> (Vec<Order>, Vec<(i64, u8, u8)>) {
    let marks = marks(rows);
    let t: Vec<i64> = prints.iter().map(|x| x.0).collect();
    let p: Vec<i64> = prints.iter().map(|x| px(x.1)).collect();
    let mut bounds = vec![None; VARIANTS];
    if let Some(x) = bounds.first_mut() {
        *x = Some(0.15);
    }
    let mut m = Machine::new(&marks, bounds)
        .timed(known, flight)
        .armed_within(within)
        .logged();
    let tape = Tape {
        t: &t,
        p: &p,
        tick: TICK,
    };
    m.run(tape, 0, 100_000, &mut Never);
    m.finish(100_000);
    let log = m.wire.log.take().unwrap_or_default();
    (m.done, log)
}

#[test]
fn a_slower_message_is_there_later_and_every_one_is_logged() {
    let prints = [(0, 100.0), (2_000, 101.5), (2_050, 114.0)];
    let rows = [(1_000, 100.0)];
    // 4 ms: resting from 2 004, filled by the print of 2 050
    let (done, log) = run_as(&prints, &rows, 95, 4, None);
    assert_eq!(done.first().map(|o| o.end), Some(End::Filled));
    assert_eq!(log, vec![(2_000, 0, 0)]);
    // 100 ms: not there yet at 2 050
    let (done, _) = run_as(&prints, &rows, 95, 100, None);
    assert_ne!(done.first().map(|o| o.end), Some(End::Filled));
}

#[test]
fn far_from_the_wall_nothing_is_armed() {
    // the wall of a mark of 100 is 115: the print of 101.5 stands 11.7 % from it
    let prints = [(0, 100.0), (2_000, 101.5), (2_050, 114.0)];
    let rows = [(1_000, 100.0)];
    let (done, log) = run_as(&prints, &rows, 95, 4, Some(0.03));
    assert!(done.iter().all(|o| o.arm_t != 2_000));
    assert!(log.iter().all(|m| m.0 != 2_000));
}

#[test]
fn the_price_step_is_taken_from_earlier_prints_only() {
    let t = vec![0, 10, 20];
    let p = vec![1_000, 1_005, 1_001];
    // the day before trades on 100: today's finer print does not make its own order's step finer
    assert_eq!(super::held::steps(&t, &p, 0, 100), vec![100, 100, 100]);
    // no day before and too few prints of today: no step is known
    assert_eq!(super::held::steps(&t, &p, 0, 0), vec![0, 0, 0]);
}
