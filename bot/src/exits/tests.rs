use super::*;
use crate::size::stop_share;
use crate::types::{Coin, E8};

mod attack;
mod attack2;
mod attack3;
mod attack4;
mod over;
mod own;
mod walk;

const T0: i64 = 1_000_000;

fn coins(c: f64) -> Qty {
    // whole tenths of a coin
    (c * 10.0).round() as i64 * (E8 / 10)
}

/// Spec 17: MAGMAUSDT short, entry 1.03479, extreme 1.0353, reference 0.98501.
fn magma() -> Plan {
    Plan {
        coin: Coin(1),
        side: Side::Short,
        px: 103_479_000,
        qty: coins(364.5),
        stop: stop_share(98_501_000, 103_530_000),
        rules: Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(1_000)),
        takes: true,
        sig_ms: T0,
    }
}

struct Bench {
    lot: Lot,
    ids: Ids,
    out: Out,
    /// Every act so far.
    acts: Vec<Act>,
    closed: Usd,
    alarms: u32,
}

impl Bench {
    fn new(plan: Plan) -> Bench {
        let mut ids = Ids::default();
        let mut out = Out::default();
        let colour = Colour::new(plan.side, i64::MAX);
        let lot = Lot::send(plan, colour, &mut ids, &mut out);
        let acts = out.acts().copied().collect();
        Bench {
            lot,
            ids,
            out,
            acts,
            closed: 0,
            alarms: 0,
        }
    }

    fn keep(&mut self) -> Vec<Act> {
        assert!(!self.out.spilt);
        let new: Vec<Act> = self.out.acts().copied().collect();
        for n in self.out.notes() {
            match n {
                Note::Closed { usd, .. } => self.closed += usd,
                Note::Alarm { .. } => self.alarms += 1,
                _ => {}
            }
        }
        self.acts.extend(&new);
        self.out.clear();
        new
    }

    fn say(&mut self, id: u32, stamp_ms: i64, said: Said) -> Vec<Act> {
        self.out.clear();
        let a = Answer {
            id: OrderId(id),
            stamp_ms,
            said,
        };
        self.lot
            .on_answer(&a, ns(stamp_ms + 4), &mut self.ids, &mut self.out);
        self.keep()
    }

    fn fill(&mut self, id: u32, stamp: i64, px: Px, qty: Qty) -> Vec<Act> {
        self.say(
            id,
            stamp,
            Said::Filled {
                px,
                qty,
                maker: id <= 2,
            },
        )
    }

    fn print(&mut self, t_ms: i64, px: Px) -> Vec<Act> {
        self.out.clear();
        let p = Print {
            coin: Coin(1),
            px,
            qty: E8,
            t_ms,
            id: 0,
            taker_buy: true,
        };
        self.lot
            .on_print(&p, ns(t_ms), &mut self.ids, &mut self.out);
        self.keep()
    }

    fn bar(&mut self, end_ms: i64, hist: f64) -> Vec<Act> {
        self.out.clear();
        let b = BarEnd {
            end_ms,
            hist: Some(hist),
        };
        self.lot
            .on_bar(&b, ns(end_ms), &mut self.ids, &mut self.out);
        self.keep()
    }

    fn clock(&mut self, ms: i64) -> Vec<Act> {
        self.out.clear();
        self.lot.on_clock(ns(ms), &mut self.ids, &mut self.out);
        self.keep()
    }
}

/// (kind, price, coins) of the sends among `acts`.
fn sends(acts: &[Act]) -> Vec<(Kind, Px, Qty)> {
    acts.iter()
        .filter_map(|a| match a {
            Act::Send(o) => Some((o.kind, o.px, o.qty)),
            Act::Cancel { .. } | Act::Ask { .. } | Act::AskPosition { .. } => None,
        })
        .collect()
}

fn cancels(acts: &[Act]) -> Vec<u32> {
    acts.iter()
        .filter_map(|a| match a {
            Act::Cancel { id, .. } => Some(id.0),
            Act::Ask { .. } | Act::AskPosition { .. } => None,
            Act::Send(_) => None,
        })
        .collect()
}

/// A print at the level, a short's: 1.03479 x 1.01276383 = 1.04799788.
const THROUGH: Px = 104_800_000;
const UNDER: Px = 104_799_000;
const STOP_PX: Px = 104_799_000;
const OURS: Px = 103_479_000;
const TAKE_PX: Px = 100_892_000;

fn filled_whole() -> Bench {
    let mut b = Bench::new(magma());
    b.say(1, T0 + 4, Said::Accepted);
    let new = b.fill(1, T0 + 7, OURS, coins(364.5));
    assert_eq!(sends(&new), [(Kind::Take, TAKE_PX, coins(121.5))]);
    b.say(2, T0 + 15, Said::Accepted);
    b
}

#[test]
fn the_traded_example() {
    let mut b = filled_whole();
    assert!(b.fill(2, T0 + 16, TAKE_PX, coins(121.5)).is_empty());
    assert!(b.print(T0 + 20, UNDER).is_empty());
    // armed by the cross, fired by the first weaker bar (11.2 - 11.3); a short reads the histogram upside down
    assert!(b.bar(T0 + 250, 1.0).is_empty());
    assert!(b.bar(T0 + 500, -5.6).is_empty());
    assert!(b.bar(T0 + 750, -190.6).is_empty());
    let out = b.bar(T0 + 1000, -186.6);
    assert_eq!(sends(&out), [(Kind::Market, 0, coins(243.0))]);
    b.fill(3, T0 + 1004, 96_846_000, coins(243.0));
    assert!(b.lot.done());
    assert_eq!(b.lot.deadline(), None);
    // +3.14 and +16.12 less fees of 0.15 (the spec's coins differ by 0.1: the exchange's step)
    assert_eq!((b.closed + E8 / 200) / (E8 / 100), 1_911);
}

#[test]
fn the_stop_is_exact_and_its_order_is_rounded_towards_the_fill() {
    let mut b = filled_whole();
    assert!(b.print(T0 + 20, UNDER).is_empty());
    let out = b.print(T0 + 21, THROUGH);
    assert_eq!(cancels(&out), [2]);
    // the take's coins are still its own
    assert_eq!(sends(&out), [(Kind::StopLimit, STOP_PX, coins(243.0))]);
    let out = b.say(2, T0 + 22, Said::Cancelled { left: coins(121.5) });
    assert_eq!(sends(&out), [(Kind::Market, 0, coins(121.5))]);
}

#[test]
fn a_long_closes_at_the_level_rounded_up() {
    let stop = StopShare { num: 1, den: 80 };
    assert_eq!(
        stop_order_px(Side::Long, 100_001_000, stop, 1_000),
        98_751_000
    );
    assert_eq!(
        stop_order_px(Side::Short, 100_001_000, stop, 1_000),
        101_251_000
    );
}

#[test]
fn the_limit_waits_100_ms_from_its_arrival_then_market() {
    let mut b = filled_whole();
    b.fill(2, T0 + 16, TAKE_PX, coins(121.5));
    b.print(T0 + 30, THROUGH);
    b.say(3, T0 + 34, Said::Accepted);
    assert_eq!(b.lot.deadline(), Some(ns(T0 + 134)));
    assert!(b.clock(T0 + 133).is_empty());
    assert_eq!(cancels(&b.clock(T0 + 134)), [3]);
    // nothing goes to market before the exchange says what the limit left
    assert!(b.print(T0 + 135, THROUGH).is_empty());
    b.fill(3, T0 + 136, STOP_PX, coins(43.0));
    let out = b.say(3, T0 + 138, Said::Cancelled { left: coins(200.0) });
    assert_eq!(sends(&out), [(Kind::Market, 0, coins(200.0))]);
    b.fill(4, T0 + 142, THROUGH, coins(200.0));
    assert!(b.lot.done());
}

#[test]
fn the_entry_lives_1_s_from_the_stamp_of_its_answer() {
    let mut b = Bench::new(magma());
    assert_eq!(b.lot.deadline(), Some(ns(T0 + 1_000)));
    b.say(1, T0 + 4, Said::Accepted);
    assert_eq!(b.lot.deadline(), Some(ns(T0 + 1_004)));
    assert!(b.clock(T0 + 1_003).is_empty());
    assert_eq!(cancels(&b.clock(T0 + 1_004)), [1]);
    b.say(1, T0 + 1_010, Said::Cancelled { left: coins(364.5) });
    assert!(b.lot.done());
    assert_eq!(b.lot.held_usd(), 0);
}

#[test]
fn a_fill_after_our_cancel_was_sent_is_a_lot() {
    let mut b = Bench::new(magma());
    b.say(1, T0 + 4, Said::Accepted);
    b.clock(T0 + 1_004);
    let out = b.fill(1, T0 + 1_006, OURS, coins(100.0));
    assert!(sends(&out).is_empty(), "the take waits for the entry's end");
    let out = b.say(1, T0 + 1_008, Said::Cancelled { left: coins(264.5) });
    assert_eq!(sends(&out), [(Kind::Take, TAKE_PX, coins(33.3))]);
}

#[test]
fn a_part_fill_then_the_cancel_and_a_late_fill_heard_after_it() {
    let mut b = Bench::new(magma());
    b.fill(1, T0 + 7, OURS, coins(100.0));
    b.clock(T0 + 1_004);
    // 40 of the 364.5 filled that we have not heard of yet: the take waits for them
    let out = b.say(1, T0 + 1_008, Said::Cancelled { left: coins(224.5) });
    assert!(sends(&out).is_empty());
    let out = b.fill(1, T0 + 1_006, OURS, coins(40.0));
    assert_eq!(sends(&out), [(Kind::Take, TAKE_PX, coins(46.6))]);
}

#[test]
fn a_take_under_5_usd_is_not_sent() {
    let mut b = Bench::new(magma());
    b.fill(1, T0 + 7, OURS, coins(14.0));
    let out = b.say(1, T0 + 1_008, Said::Cancelled { left: coins(350.5) });
    // 4.6 coins at 1.00892 = 4.64 $
    assert!(sends(&out).is_empty());
}

#[test]
fn the_stop_crossed_before_the_news_of_the_fill() {
    let mut b = Bench::new(magma());
    // prints of the send's own ms held the extreme past our price, and the order still flies at + 3: neither counts
    assert!(b.print(T0, THROUGH).is_empty());
    assert!(b.print(T0 + 3, THROUGH).is_empty());
    assert!(b.say(1, T0 + 4, Said::Accepted).is_empty());
    let out = b.print(T0 + 5, THROUGH);
    assert_eq!(cancels(&out), [1]);
    assert_eq!(sends(&out), [(Kind::StopLimit, STOP_PX, coins(364.5))]);
    // refused: we have no position yet as far as the exchange knows
    let out = b.say(2, T0 + 7, Said::Rejected { code: -2022 });
    assert!(sends(&out).is_empty());
    let out = b.fill(1, T0 + 8, OURS, coins(364.5));
    assert_eq!(sends(&out), [(Kind::StopLimit, STOP_PX, coins(364.5))]);
}

#[test]
fn the_fill_heard_before_the_refusal_of_the_early_close() {
    let mut b = Bench::new(magma());
    // heard before the news «accepted»: kept, and judged by its stamp
    assert!(b.print(T0 + 5, THROUGH).is_empty());
    let out = b.say(1, T0 + 4, Said::Accepted);
    assert_eq!(sends(&out), [(Kind::StopLimit, STOP_PX, coins(364.5))]);
    assert!(sends(&b.fill(1, T0 + 9, OURS, coins(364.5))).is_empty());
    let out = b.say(2, T0 + 7, Said::Rejected { code: -2022 });
    assert_eq!(sends(&out), [(Kind::StopLimit, STOP_PX, coins(364.5))]);
}

#[test]
fn the_take_filled_while_the_stops_limit_flies() {
    let mut b = filled_whole();
    b.print(T0 + 30, THROUGH);
    assert!(sends(&b.fill(2, T0 + 31, TAKE_PX, coins(121.5))).is_empty());
    // the cancel finds the take gone
    assert!(sends(&b.say(2, T0 + 32, Said::Rejected { code: -2011 })).is_empty());
    b.fill(3, T0 + 40, STOP_PX, coins(243.0));
    assert!(b.lot.done());
}

#[test]
fn a_refused_close_and_a_rest_go_again_until_zero() {
    let mut b = filled_whole();
    b.fill(2, T0 + 16, TAKE_PX, coins(121.5));
    b.bar(T0 + 250, 1.0);
    b.bar(T0 + 500, -1.0);
    b.bar(T0 + 750, -3.0);
    b.bar(T0 + 1000, -2.0);
    let out = b.say(3, T0 + 1004, Said::Rejected { code: -4131 });
    assert!(sends(&out).is_empty(), "after a pause");
    let out = b.clock(T0 + 1_100);
    assert_eq!(sends(&out), [(Kind::Market, 0, coins(243.0))]);
    b.fill(4, T0 + 1_104, THROUGH, coins(3.0));
    let out = b.say(4, T0 + 1_104, Said::Cancelled { left: coins(240.0) });
    assert_eq!(sends(&out), [(Kind::Market, 0, coins(240.0))]);
    b.fill(5, T0 + 1_108, THROUGH, coins(240.0));
    assert!(b.lot.done());
}

#[test]
fn a_cancel_answered_gone_after_a_full_fill() {
    for said in [Said::Cancelled { left: 0 }, Said::Rejected { code: -2011 }] {
        let mut b = Bench::new(magma());
        b.say(1, T0 + 4, Said::Accepted);
        b.clock(T0 + 1_004);
        // the answer to the cancel comes before the fill's news
        let out = b.say(1, T0 + 1_005, said);
        assert!(sends(&out).is_empty());
        let out = b.fill(1, T0 + 1_003, OURS, coins(364.5));
        assert_eq!(sends(&out), [(Kind::Take, TAKE_PX, coins(121.5))]);
        assert!(!b.lot.done());
    }
}

#[test]
fn colour_and_stop_in_one_ms_sell_once() {
    for stop_first in [true, false] {
        let mut b = filled_whole();
        b.fill(2, T0 + 16, TAKE_PX, coins(121.5));
        b.bar(T0 + 250, 1.0);
        b.bar(T0 + 500, -1.0);
        b.bar(T0 + 750, -3.0);
        let mut all = Vec::new();
        if stop_first {
            all.extend(b.print(T0 + 1000, THROUGH));
            all.extend(b.bar(T0 + 1000, -2.0));
        } else {
            all.extend(b.bar(T0 + 1000, -2.0));
            all.extend(b.print(T0 + 1000, THROUGH));
        }
        assert_eq!(sends(&all).len(), 1);
        assert_eq!(sends(&all)[0].2, coins(243.0));
    }
}

#[test]
fn two_fills_at_two_prices_keep_the_stop_of_the_first() {
    let mut b = Bench::new(magma());
    b.fill(1, T0 + 7, OURS, coins(100.0));
    // a better price for the second: the level of the first stands
    let out = b.fill(1, T0 + 8, 104_000_000, coins(264.5));
    assert_eq!(sends(&out), [(Kind::Take, TAKE_PX, coins(121.5))]);
    assert!(b.print(T0 + 20, UNDER).is_empty());
    assert_eq!(sends(&b.print(T0 + 21, THROUGH))[0].1, STOP_PX);
}

#[test]
fn a_bar_that_ended_between_the_fill_and_its_news_counts() {
    let mut b = Bench::new(magma());
    b.bar(T0 + 250, 1.0);
    b.bar(T0 + 500, -1.0);
    // the fill happened at T0 + 499, the bar of T0 + 500 is its own and crosses into our favour
    b.fill(1, T0 + 499, OURS, coins(364.5));
    b.bar(T0 + 750, -3.0);
    let out = b.bar(T0 + 1000, -2.0);
    assert!(sends(&out).iter().any(|s| s.0 == Kind::Market));
}

#[test]
fn silence_cancels_and_sells() {
    let mut b = filled_whole();
    b.out.clear();
    b.lot.flatten(ns(T0 + 50), &mut b.ids, &mut b.out);
    let out = b.keep();
    assert_eq!(cancels(&out), [2]);
    assert_eq!(sends(&out), [(Kind::Market, 0, coins(243.0))]);
    assert_eq!(b.lot.exit(), Some(Exit::Silence));
}
