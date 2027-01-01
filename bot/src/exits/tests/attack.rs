//! The verifier's attacks on the lot and the blow (`tk1129-verifier-2026-12-31-core.md`): each test states what a safe lot does.
//! Two changes to the text as written: an `Ask` in A4 meets silence, and A6 hears «accepted» before its print (the stop arms by it).
use crate::bars::Colour;
use crate::coin::Rules;
use crate::exits::{Exit, Ids, Lot, Plan};
use crate::size::stop_share;
use crate::types::*;

const T0: i64 = 1_798_479_773_197;
const Q: Qty = 1_000 * E8;
/// Long at 1.0005, extreme 1.0, reference 1.06: the stop is 1.415 % away, about 0.98634.
const OURS: Px = 100_050_000;
const LOW: Px = 98_000_000;
const HIGH: Px = 101_000_000;

struct B {
    lot: Lot,
    ids: Ids,
    out: Out,
}
fn ns(ms: i64) -> Ns {
    ms * NS_IN_MS
}
fn plan() -> Plan {
    let rules = Rules::new(1_000, E8, 5 * E8, true, false, Some(1_000));
    Plan {
        coin: Coin(1),
        side: Side::Long,
        px: OURS,
        qty: Q,
        stop: stop_share(106_000_000, 100_000_000),
        rules,
        takes: true,
        sig_ms: T0,
    }
}
impl B {
    fn new() -> B {
        let (mut ids, mut out) = (Ids::default(), Out::default());
        let lot = Lot::send(
            plan(),
            Colour::new(Side::Long, i64::MAX),
            &mut ids,
            &mut out,
        );
        out.clear();
        B { lot, ids, out }
    }
    fn got(&mut self) -> Vec<Act> {
        let v = self.out.acts().copied().collect();
        self.out.clear();
        v
    }
    fn say(&mut self, id: u32, at: i64, stamp: i64, said: Said) -> (bool, Vec<Act>) {
        let ours = self.lot.on_answer(
            &Answer {
                id: OrderId(id),
                stamp_ms: stamp,
                said,
            },
            ns(at),
            &mut self.ids,
            &mut self.out,
        );
        (ours, self.got())
    }
    fn fill(&mut self, id: u32, at: i64, stamp: i64, px: Px, qty: Qty) -> (bool, Vec<Act>) {
        self.say(
            id,
            at,
            stamp,
            Said::Filled {
                px,
                qty,
                maker: true,
            },
        )
    }
    fn print(&mut self, ms: i64, px: Px) -> Vec<Act> {
        let p = Print {
            coin: Coin(1),
            px,
            qty: E8,
            t_ms: ms,
            id: 0,
            taker_buy: false,
        };
        self.lot.on_print(&p, ns(ms), &mut self.ids, &mut self.out);
        self.got()
    }
    fn clock(&mut self, ms: i64) -> Vec<Act> {
        self.lot.on_clock(ns(ms), &mut self.ids, &mut self.out);
        self.got()
    }
    fn bar(&mut self, end: i64, hist: f64) -> Vec<Act> {
        self.lot.on_bar(
            &BarEnd {
                end_ms: end,
                hist: Some(hist),
            },
            ns(end),
            &mut self.ids,
            &mut self.out,
        );
        self.got()
    }
}
fn kinds(v: &[Act]) -> Vec<(Kind, Qty)> {
    v.iter()
        .filter_map(|a| {
            if let Act::Send(o) = a {
                Some((o.kind, o.qty / E8))
            } else {
                None
            }
        })
        .collect()
}

/// A1. The entry filled at 999 ms, its message is slow; the cancel meets a filled order (-2011) three times.
#[test]
fn a1_the_lot_is_not_done_while_a_filled_entry_is_unheard() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    let mut t = T0 + 1_004;
    assert_eq!(b.clock(t).len(), 1);
    for _ in 0..3 {
        t += 4;
        b.say(1, t, t, Said::Rejected { code: -2011 });
        t += 50;
        b.clock(t);
    }
    let gone_after = t - (T0 + 1_004);
    let done = b.lot.done();
    let (_, acts) = b.fill(1, t + 100, T0 + 1_003, OURS, Q);
    assert!(!done, "done {gone_after} ms after the first cancel; the fill came later: open {} deadline {:?} acts {acts:?}", b.lot.open() / E8, b.lot.deadline());
}

/// A2. The cancel is refused three times for a reason that says nothing of the order (-1003 too many requests).
#[test]
fn a2_a_resting_entry_is_not_forgotten_when_cancels_are_throttled() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    let mut t = T0 + 1_004;
    b.clock(t);
    for _ in 0..3 {
        t += 4;
        b.say(1, t, t, Said::Rejected { code: -1003 });
        t += 50;
        b.clock(t);
    }
    assert!(
        !b.lot.done(),
        "the order still rests at the exchange, the lot is done, held {} $",
        b.lot.held_usd() / E8
    );
}

/// A3. The exchange says «cancelled, 400 left»: 600 were bought. Their message is over 1 s late.
#[test]
fn a3_coins_the_exchange_announced_are_not_given_up() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.clock(T0 + 1_004);
    b.say(
        1,
        T0 + 1_010,
        T0 + 1_008,
        Said::Cancelled { left: 400 * E8 },
    );
    assert!(!b.lot.done());
    let acts = b.clock(T0 + 2_010);
    assert!(
        !b.lot.done(),
        "600 coins are held at the exchange, the lot is done, acts {acts:?}"
    );
}

/// A4. The market order filled, its message is lost: how many orders go out in the next minute?
#[test]
fn a4_a_lost_fill_does_not_send_orders_without_end() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Accepted);
    b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
    let mut open: Vec<Act> = b.got();
    let (mut sent, mut t) = (0, T0 + 20);
    let mut late = None;
    while t < T0 + 60_000 {
        t += 1;
        let acts = std::mem::take(&mut open);
        for a in acts {
            let (id, code) = match a {
                Act::Send(o) => {
                    sent += 1;
                    (o.id, -2022)
                }
                Act::Cancel { id, .. } => (id, -2011),
                Act::Ask { .. } | Act::AskPosition { .. } => continue,
            };
            // the take is cancelled, the first market order (id 3) is silent, everything after it is refused: the position is zero
            if id.0 == 2 {
                open.extend(b.say(2, t, t, Said::Cancelled { left: 333 * E8 }).1);
            } else if !(id.0 == 3 && matches!(a, Act::Send(_))) {
                open.extend(b.say(id.0, t, t, Said::Rejected { code }).1);
            }
        }
        if b.lot.deadline().is_some_and(|d| d <= ns(t)) {
            open.extend(b.clock(t));
        }
        if t == T0 + 2_000 {
            late = Some(b.fill(3, t, T0 + 24, HIGH, 667 * E8).0);
        }
    }
    // one each 2 s, the longest a close waits for the account that never answers here: a refused one costs nothing
    assert!(
        sent <= 31,
        "{sent} orders in a minute, the late fill known: {late:?}, open {}",
        b.lot.open() / E8
    );
}

/// A5. A closing order is over with a fill that is never heard.
#[test]
fn a5_a_closing_order_with_a_lost_part_has_a_deadline() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
    b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
    b.got();
    b.fill(3, T0 + 28, T0 + 24, HIGH, 600 * E8);
    b.say(3, T0 + 29, T0 + 24, Said::Cancelled { left: 0 });
    assert!(
        b.lot.done() || b.lot.deadline().is_some(),
        "open {} no order, no deadline, held {} $ of the room for ever",
        b.lot.open() / E8,
        b.lot.held_usd() / E8
    );
}

/// A6. A part of the entry filled, the stop crossed before the news: the close of the whole is refused after that part.
#[test]
fn a6_a_part_filled_lot_still_gets_its_limit_at_the_stop() {
    let mut b = B::new();
    b.say(1, T0 + 5, T0 + 4, Said::Accepted);
    assert_eq!(kinds(&b.print(T0 + 6, LOW)), [(Kind::StopLimit, 1_000)]);
    let (_, now) = b.fill(1, T0 + 10, T0 + 6, OURS, 300 * E8);
    let (_, then) = b.say(2, T0 + 14, T0 + 10, Said::Rejected { code: -2022 });
    let late = b.clock(T0 + 64);
    assert_eq!(
        kinds(&then),
        [(Kind::StopLimit, 300)],
        "at the fill {:?}, at the refusal {:?}, 50 ms later {:?}",
        kinds(&now),
        kinds(&then),
        kinds(&late)
    );
}

/// A7. The price is through the level while the entry still flies (2 ms after the send, the order arrives at 4).
#[test]
fn a7_a_print_before_the_arrival_stops_nothing() {
    let mut b = B::new();
    let acts = b.print(T0 + 2, LOW);
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    assert_eq!(
        b.lot.exit(),
        None,
        "stopped by a print that could not fill us: {:?}, cancels {}",
        kinds(&acts),
        acts.iter()
            .filter(|a| matches!(a, Act::Cancel { .. }))
            .count()
    );
}

/// A8. The news of the fill is 600 ms late; the cross into our favour ended the bar after the fill, the next bars are heard before the news.
#[test]
fn a8_the_cross_is_not_lost_when_two_bars_end_before_the_news() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.bar(T0, -1.0);
    b.bar(T0 + 250, 1.0);
    b.bar(T0 + 500, 2.0);
    b.fill(1, T0 + 610, T0 + 10, OURS, Q);
    b.bar(T0 + 750, 3.0);
    let acts = b.bar(T0 + 1_000, 2.5);
    assert_eq!(
        b.lot.exit(),
        Some(Exit::Colour),
        "no colour exit, acts {acts:?}"
    );
}

/// A9. The limit at the stop: «cancelled» is heard before «accepted».
#[test]
fn a9_the_limit_at_the_stop_is_tried_once() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
    assert_eq!(kinds(&b.print(T0 + 20, LOW)), [(Kind::StopLimit, 1_000)]);
    b.clock(T0 + 120);
    let (_, acts) = b.say(3, T0 + 128, T0 + 124, Said::Cancelled { left: Q });
    assert_eq!(kinds(&acts), [(Kind::Market, 1_000)]);
}

/// A10. «Cancelled, 400 left» heard, its fill not yet, the price through the level: the close is for the 600 that were bought.
#[test]
fn a10_the_early_close_is_not_for_coins_the_exchange_said_were_not_bought() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.clock(T0 + 1_004);
    b.say(
        1,
        T0 + 1_010,
        T0 + 1_008,
        Said::Cancelled { left: 400 * E8 },
    );
    assert_eq!(kinds(&b.print(T0 + 1_012, LOW)), [(Kind::StopLimit, 600)]);
}

/// A11. The take filled whole, its message slow, the cancel refused three times: its coins go out a second time.
#[test]
fn a11_the_takes_coins_are_not_sold_twice() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Accepted);
    let mut sent: Vec<(Kind, Qty)> = kinds(&b.print(T0 + 20, LOW));
    let mut t = T0 + 24;
    for _ in 0..3 {
        sent.extend(kinds(&b.say(2, t, t, Said::Rejected { code: -2011 }).1));
        t += 50;
        if t < T0 + 120 {
            sent.extend(kinds(&b.clock(t)));
        }
    }
    let all: Qty = sent.iter().map(|x| x.1).sum();
    assert!(
        all + 333 <= 1_000,
        "closing orders {sent:?} beside the 333 the take has sold"
    );
}

/// A12. A close refused for good (over the largest market order, -4005): what changes between the tries?
#[test]
fn a12_a_close_refused_for_good_is_not_repeated_unchanged() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
    b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
    let mut open = b.got();
    let (mut t, mut n, mut last) = (T0 + 20, 0, vec![]);
    while t < T0 + 10_000 {
        t += 1;
        for a in std::mem::take(&mut open) {
            if let Act::Send(o) = a {
                n += 1;
                last.push((o.kind, o.qty / E8));
                open.extend(b.say(o.id.0, t, t, Said::Rejected { code: -4005 }).1);
            }
        }
        if b.lot.deadline().is_some_and(|d| d <= ns(t)) {
            open.extend(b.clock(t));
        }
    }
    last.dedup();
    assert!(
        n < 20 || last.len() > 1,
        "{n} equal orders in 10 s: {last:?}, 1 000 coins open, no flag"
    );
}

/// A13. The same refusals with no stamp (an API error carries none): is there still a pause?
#[test]
fn a13_a_refusal_without_a_stamp_still_waits() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
    b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
    let mut open = b.got();
    let mut n = 0;
    for t in (T0 + 28..T0 + 1_028).step_by(8) {
        for a in std::mem::take(&mut open) {
            if let Act::Send(o) = a {
                n += 1;
                open.extend(b.say(o.id.0, t, 0, Said::Rejected { code: -2022 }).1);
            }
        }
        if b.lot.deadline().is_some_and(|d| d <= ns(t)) {
            open.extend(b.clock(t));
        }
    }
    assert!(n <= 21, "{n} orders in 1 s, one each round trip of 8 ms");
}

/// B1. A blow that still waits 61 s later and a second one: which reference does the bounce carry? (No bar is fed: the wave stays alive.)
#[test]
fn b1_the_older_blow_is_the_one_that_sends() {
    use crate::blow::Blow;
    let mut b = Blow::new();
    let tape = [
        (0, 100.0),
        (1_000, 95.0),
        (61_000, 95.5),
        (62_001, 90.0),
        (62_050, 91.9),
    ];
    let mut got = None;
    for (t, p) in tape {
        let p = Print {
            coin: Coin(1),
            px: (p * 1e8) as i64,
            qty: E8,
            t_ms: T0 + t,
            id: 0,
            taker_buy: false,
        };
        for x in b.on_print(&p, ns(T0 + t)).into_iter().flatten() {
            got = Some(x);
        }
    }
    for x in b.on_clock(ns(T0 + 62_051)).into_iter().flatten() {
        got = Some(x);
    }
    let x = got.expect("a bounce");
    let set = crate::size::Settings::default();
    let of = |r: i64| {
        let s = stop_share(r, x.extreme);
        (
            s.num as f64 / s.den as f64 * 100.0,
            crate::size::full_usd(&set, s) / E8,
        )
    };
    assert_eq!(
        x.reference,
        100 * E8,
        "the bot sends the new blow's: stop % and $ {:?}; the older one's {:?}",
        of(x.reference),
        of(100 * E8)
    );
}

/// Control of A1 - A3: the same cancel, the fill heard in time. This one must pass.
#[test]
fn c1_a_fill_heard_after_two_refused_cancels_is_a_lot() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.clock(T0 + 1_004);
    for t in [T0 + 1_008, T0 + 1_062] {
        b.say(1, t, t, Said::Rejected { code: -2011 });
        b.clock(t + 50);
    }
    let (ours, acts) = b.fill(1, T0 + 1_115, T0 + 1_003, OURS, Q);
    assert!(ours && !b.lot.done());
    assert_eq!(kinds(&acts), [(Kind::Take, 333)]);
}

/// Control of A4 and A7: a print through the level after the fill, every answer in time. This one must pass.
#[test]
fn c2_a_stop_with_answers_in_time_ends_in_three_orders() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Accepted);
    assert_eq!(kinds(&b.print(T0 + 20, LOW)), [(Kind::StopLimit, 667)]);
    assert_eq!(
        kinds(
            &b.say(2, T0 + 28, T0 + 24, Said::Cancelled { left: 333 * E8 })
                .1
        ),
        [(Kind::Market, 333)]
    );
    b.fill(4, T0 + 36, T0 + 32, LOW, 333 * E8);
    b.fill(3, T0 + 40, T0 + 36, LOW, 667 * E8);
    assert!(b.lot.done() && b.lot.deadline().is_none());
}
