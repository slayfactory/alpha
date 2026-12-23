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
