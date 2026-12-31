//! The verifier's second reading (core2-attack), in the crate. Changes: `AskPosition` has its arms, and the made exchange answers it with
//! its own coins; the table of how long coins stand is asserted.

#![allow(dead_code)]
use crate::bars::Colour;
use crate::coin::Rules;
use crate::exits::{Ids, Lot, Plan};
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

fn state(filled: i64, px: Px, open: bool) -> Said {
    Said::State {
        filled: filled * E8,
        left: 0,
        px,
        open,
    }
}
fn asks(v: &[Act]) -> usize {
    v.iter().filter(|a| matches!(a, Act::Ask { .. })).count()
}

/// N1. The entry was ACCEPTED, then filled; its fill is slow. The cancel meets -2011, two questions 50 ms apart meet a wrong -2013 (a lagging query).
#[test]
fn n1_an_accepted_order_is_not_unknown() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.clock(T0 + 1_004);
    let a = b
        .say(1, T0 + 1_012, T0 + 1_008, Said::Rejected { code: -2011 })
        .1;
    assert_eq!(asks(&a), 1);
    b.say(1, T0 + 1_020, T0 + 1_016, Said::Unknown);
    let t = b.lot.deadline().unwrap() / NS_IN_MS;
    assert_eq!(asks(&b.clock(t)), 1);
    b.say(1, t + 8, t + 4, Said::Unknown);
    assert!(
        !b.lot.done(),
        "accepted by the exchange, yet done {} ms after the first -2013; held {} $",
        t + 8 - T0 - 1_020,
        b.lot.held_usd() / E8
    );
}

/// N2. ONE wrong -2013, heard twice (the copy comes after the second question).
#[test]
fn n2_one_unknown_heard_twice_is_one() {
    let mut b = B::new();
    b.clock(T0 + 1_000);
    b.say(1, T0 + 1_008, T0 + 1_004, Said::Rejected { code: -2011 });
    b.say(1, T0 + 1_016, T0 + 1_012, Said::Unknown);
    let t = b.lot.deadline().unwrap() / NS_IN_MS;
    assert_eq!(asks(&b.clock(t)), 1);
    b.say(1, t + 1, T0 + 1_012, Said::Unknown);
    assert!(!b.lot.done(), "the copy of one answer killed the order");
}

/// N3. The market close is slow at the exchange: two -2013, a second close, then the first one's fill comes and the second is refused for ever.
#[test]
fn n3_a_fill_of_an_order_thought_dead_is_counted() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
    b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
    let first = b.got();
    let Act::Send(o) = first[0] else { panic!() };
    let mut t = T0 + 1_020;
    assert_eq!(asks(&b.clock(t)), 1);
    b.say(o.id.0, t + 8, t + 4, Said::Unknown);
    t = b.lot.deadline().unwrap() / NS_IN_MS;
    b.clock(t);
    b.say(o.id.0, t + 8, t + 4, Said::Unknown);
    let (ours, acts) = b.fill(o.id.0, t + 20, t + 10, HIGH, Q);
    let after = (ours, b.lot.open() / E8, asks(&acts), b.out.notes().count());
    // the position is zero from here: every close is refused
    let (mut open, mut sent) = (acts, 0);
    let end = t + 120_000;
    t += 20;
    while t < end {
        t += 1;
        for a in std::mem::take(&mut open) {
            match a {
                Act::Send(o) => {
                    sent += 1;
                    open.extend(
                        b.say(o.id.0, t + 8, t + 4, Said::Rejected { code: -2022 })
                            .1,
                    )
                }
                Act::Ask { id, .. } => open.extend(
                    b.say(
                        id.0,
                        t + 8,
                        t + 4,
                        if id == o.id {
                            state(1_000, HIGH, false)
                        } else {
                            Said::Unknown
                        },
                    )
                    .1,
                ),
                Act::Cancel { id, .. } => {
                    open.extend(b.say(id.0, t + 8, t + 4, Said::Rejected { code: -2011 }).1)
                }
                Act::AskPosition { .. } => {
                    b.lot
                        .on_position(0, t + 4, ns(t + 4), ns(t + 8), &mut b.ids, &mut b.out);
                    open.extend(b.got());
                }
            }
        }
        if b.lot.deadline().is_some_and(|d| d <= ns(t)) {
            open.extend(b.clock(t));
        }
    }
    assert!(b.lot.done(), "the fill was heard (ours, open, questions, notes) = {after:?}; 2 min later open {} by the books, {sent} more closes, {} $ of the room held, next {:?} ms", b.lot.open() / E8, b.lot.held_usd() / E8, b.lot.deadline().map(|d| d / NS_IN_MS - t));
}

/// N4. The entry part-filled (300 heard), two wrong -2013 for its resting rest; the rest fills. The lot still lives.
#[test]
fn n4_more_coins_of_a_part_filled_entry_are_counted() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.fill(1, T0 + 10, T0 + 6, OURS, 300 * E8);
    b.clock(T0 + 1_004);
    b.clock(T0 + 2_004);
    b.say(1, T0 + 2_012, T0 + 2_008, Said::Unknown);
    let t = b.lot.deadline().unwrap() / NS_IN_MS;
    b.clock(t);
    b.say(1, t + 8, t + 4, Said::Unknown);
    let (_, acts) = b.fill(1, t + 100, t + 96, OURS, 700 * E8);
    assert_eq!(
        b.lot.open() / E8,
        1_000,
        "the fill message was heard and not counted; questions {}",
        asks(&acts)
    );
}

/// N5. A market order in 20 pieces, two of the first messages told again after 16 others: is anything counted twice while coins are still held?
#[test]
fn n5_an_old_copy_is_not_counted() {
    let mut b = B::new();
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
    b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
    b.got();
    for k in 0..18 {
        b.fill(3, T0 + 30 + k, T0 + 24, HIGH + k * 1_000, 50 * E8);
    }
    for k in 0..2 {
        b.fill(3, T0 + 60 + k, T0 + 24, HIGH + k * 1_000, 50 * E8);
    }
    assert_eq!(
        b.lot.open() / E8,
        100,
        "two old copies counted as sales; done {}",
        b.lot.done()
    );
}

/// N6. A take's third is refused as too small or the like: silence is no answer, but a refusal must not leave the lot without its stop.
#[test]
fn h1_the_stop_works_after_a_refused_take() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.fill(1, T0 + 10, T0 + 6, OURS, Q);
    b.say(2, T0 + 18, 0, Said::Rejected { code: -4164 });
    assert_eq!(kinds(&b.print(T0 + 30, LOW)), [(Kind::StopLimit, 1_000)]);
}

/// The original A6 went no further than its first print; what the lot does next on that tape.
#[test]
fn h2_a6_as_first_written_ends_in_the_limit() {
    let mut b = B::new();
    assert_eq!(kinds(&b.print(T0 + 6, LOW)), []);
    assert_eq!(
        kinds(&b.fill(1, T0 + 10, T0 + 6, OURS, 300 * E8).1),
        [(Kind::StopLimit, 300)]
    );
}

/// The total comes first with an average, its two fills at other prices after it: the coins once, the dollars exact.
#[test]
fn h3_a_total_before_its_fills() {
    for order in 0..3 {
        let mut b = B::new();
        b.fill(1, T0 + 10, T0 + 6, OURS, Q);
        b.say(2, T0 + 14, T0 + 14, Said::Cancelled { left: 333 * E8 });
        b.lot.flatten(ns(T0 + 20), &mut b.ids, &mut b.out);
        b.got();
        let mut usd = 0;
        let mut one = |b: &mut B, k: i32| {
            let said = match k {
                0 => state(1_000, 98_600_000, false),
                1 => Said::Filled {
                    px: 99_000_000,
                    qty: 600 * E8,
                    maker: false,
                },
                _ => Said::Filled {
                    px: 98_000_000,
                    qty: 400 * E8,
                    maker: false,
                },
            };
            b.lot.on_answer(
                &Answer {
                    id: OrderId(3),
                    stamp_ms: T0 + 24 + i64::from(k),
                    said,
                },
                ns(T0 + 40),
                &mut b.ids,
                &mut b.out,
            );
            for n in b.out.notes() {
                if let Note::Closed { usd: u, .. } = n {
                    usd += u;
                }
            }
            b.out.clear();
        };
        for k in [[0, 1, 2], [1, 0, 2], [2, 1, 0]][order] {
            one(&mut b, k);
        }
        assert!(b.lot.done());
        let want =
            986 * E8 - 1_000 * OURS - (986 * E8 / 1_000_000 * 350 + 1_000 * OURS / 1_000_000 * 140);
        assert!((usd - want).abs() < 1_000, "{order}: {usd} {want}");
    }
}

/// A question is out when the stop, the colour or the silence comes: the close goes at once.
#[test]
fn h4_an_open_question_holds_nothing_up() {
    for why in 0..3 {
        let mut b = B::new();
        b.say(1, T0 + 8, T0 + 4, Said::Accepted);
        b.fill(1, T0 + 10, T0 + 6, OURS, 300 * E8);
        // a copy raises the question
        assert_eq!(asks(&b.fill(1, T0 + 11, T0 + 6, OURS, 300 * E8).1), 1);
        let acts = match why {
            0 => b.print(T0 + 30, LOW),
            1 => {
                b.bar(T0 + 250, -1.0);
                b.bar(T0 + 500, 2.0);
                b.bar(T0 + 750, 1.0)
            }
            _ => {
                b.lot.flatten(ns(T0 + 30), &mut b.ids, &mut b.out);
                b.got()
            }
        };
        assert_eq!(
            kinds(&acts).iter().map(|k| k.1).sum::<i64>(),
            300,
            "{why}: {acts:?}"
        );
    }
}

/// The older word after the death, the refused question of a living order, a refusal told twice.
#[test]
fn h5_old_and_doubled_words() {
    let mut b = B::new();
    b.say(1, T0 + 8, T0 + 4, Said::Accepted);
    b.clock(T0 + 1_004);
    b.say(1, T0 + 1_010, T0 + 1_008, Said::Rejected { code: -2011 });
    b.say(1, T0 + 1_011, T0 + 1_008, Said::Rejected { code: -2011 });
    for _ in 0..5 {
        b.say(1, T0 + 1_020, 0, Said::Rejected { code: -1003 });
    }
    assert!(!b.lot.done() && b.lot.deadline().is_some());
    b.say(
        1,
        T0 + 1_030,
        T0 + 1_020,
        Said::Cancelled { left: 400 * E8 },
    );
    b.say(1, T0 + 1_031, T0 + 1_006, state(0, 0, true));
    assert!(b.lot.open() == 600 * E8 && !b.lot.done());
}

// ---- how long do coins stand with the price through the stop? ----
#[derive(Clone, Copy, PartialEq, Debug)]
enum F {
    Fine,
    Lost,
    Twice,
    Late(i64),
    No(i32),
}
struct X {
    positions: Vec<(i64, Qty, i64)>,
    now: i64,
    orders: Vec<(Order, Qty, bool)>,
    held: Qty,
    to: Vec<(i64, Act)>,
    back: Vec<(i64, Answer)>,
    sends: u32,
}
type Req = fn(&Act, i64, i64) -> F; // the act, ms since the send, ms since the cross
type Ans = fn(&Answer, i64, i64) -> F;
impl X {
    fn say(&mut self, id: OrderId, said: Said, ans: Ans, cross: i64) {
        let a = Answer {
            id,
            stamp_ms: self.now,
            said,
        };
        match ans(&a, self.now - T0, self.now - cross) {
            F::Lost => {}
            F::Late(ms) => self.back.push((self.now + 4 + ms, a)),
            F::Twice => {
                self.back.push((self.now + 4, a));
                self.back.push((self.now + 5, a));
            }
            _ => self.back.push((self.now + 4, a)),
        }
    }
    fn take(&mut self, a: Act, req: Req, ans: Ans, cross: i64, px: Px) {
        let fate = req(&a, self.now - T0, self.now - cross);
        if fate == F::Lost {
            return;
        }
        let id = match a {
            Act::Send(o) => o.id,
            Act::Cancel { id, .. } | Act::Ask { id, .. } => id,
            Act::AskPosition { .. } => {
                return self.positions.push((self.now + 8, self.held, self.now))
            }
        };
        if let F::No(code) = fate {
            return self.say(id, Said::Rejected { code }, ans, cross);
        }
        match a {
            Act::AskPosition { .. } => {}
            Act::Send(o) => {
                self.sends += 1;
                // hedge mode: a close over the position is refused whole
                if o.kind != Kind::Entry && o.qty > self.held {
                    return self.say(id, Said::Rejected { code: -2022 }, ans, cross);
                }
                self.orders.push((o, 0, true));
                let i = self.orders.len() - 1;
                if o.kind == Kind::Market {
                    self.fill(i, px, ans, cross);
                } else {
                    self.say(id, Said::Accepted, ans, cross);
                }
            }
            Act::Cancel { .. } => match self.orders.iter_mut().find(|x| x.0.id == id && x.2) {
                Some(x) => {
                    x.2 = false;
                    let left = x.0.qty - x.1;
                    self.say(id, Said::Cancelled { left }, ans, cross)
                }
                None => self.say(id, Said::Rejected { code: -2011 }, ans, cross),
            },
            Act::Ask { .. } => {
                let said = self
                    .orders
                    .iter()
                    .find(|x| x.0.id == id)
                    .map_or(Said::Unknown, |x| Said::State {
                        filled: x.1,
                        left: x.0.qty - x.1,
                        px: if x.0.px > 0 { x.0.px } else { LOW },
                        open: x.2,
                    });
                self.say(id, said, ans, cross);
            }
        }
    }
    fn fill(&mut self, i: usize, px: Px, ans: Ans, cross: i64) {
        let (o, _, live) = self.orders[i];
        if !live {
            return;
        }
        (self.orders[i].1, self.orders[i].2) = (o.qty, false);
        self.held += if o.kind == Kind::Entry { o.qty } else { -o.qty };
        self.say(
            o.id,
            Said::Filled {
                px,
                qty: o.qty,
                maker: o.kind != Kind::Market,
            },
            ans,
            cross,
        );
    }
}
/// The entry fills at T + 6, the price goes through the stop at T + `cross` and stays there. Returns ms from the cross until the exchange holds nothing.
fn stand(cross_after: i64, req: Req, ans: Ans) -> (Option<i64>, u32, String) {
    let mut b = B::new();
    let cross = T0 + cross_after;
    let entry = Order {
        id: OrderId(1),
        coin: Coin(1),
        side: Side::Long,
        kind: Kind::Entry,
        px: OURS,
        qty: Q,
        sig_ms: T0,
        at_ms: T0,
    };
    let mut x = X {
        positions: vec![],
        now: T0,
        orders: vec![],
        held: 0,
        to: vec![(T0 + 4, Act::Send(entry))],
        back: vec![],
        sends: 0,
    };
    let mut alarms: Vec<i64> = vec![];
    for t in T0..T0 + 200_000 {
        x.now = t;
        let px = if t >= cross { LOW } else { OURS };
        while let Some(i) = x.to.iter().position(|a| a.0 <= t) {
            let (_, a) = x.to.remove(i);
            x.take(a, req, ans, cross, px);
        }
        if t == T0 + 6 {
            x.fill(0, OURS, ans, cross);
        }
        if t > cross && x.held == 0 {
            return (Some(t - cross), x.sends, format!("{alarms:?}"));
        }
        let mut acts = vec![];
        while let Some(i) = x.positions.iter().position(|p| p.0 <= t) {
            let (_, qty, stamp) = x.positions.remove(i);
            b.lot
                .on_position(qty, stamp, ns(stamp), ns(t), &mut b.ids, &mut b.out);
            acts.extend(b.got());
        }
        while let Some(i) = x.back.iter().position(|a| a.0 <= t) {
            let (_, a) = x.back.remove(i);
            b.lot.on_answer(&a, ns(t), &mut b.ids, &mut b.out);
            alarms.extend(
                b.out
                    .notes()
                    .filter(|n| matches!(n, Note::Alarm { .. }))
                    .map(|_| t - cross),
            );
            acts.extend(b.got());
        }
        acts.extend(b.print(t, px));
        while b.lot.deadline().is_some_and(|d| d <= ns(t)) {
            b.lot.on_clock(ns(t), &mut b.ids, &mut b.out);
            alarms.extend(
                b.out
                    .notes()
                    .filter(|n| matches!(n, Note::Alarm { .. }))
                    .map(|_| t - cross),
            );
            acts.extend(b.got());
        }
        x.to.extend(acts.into_iter().map(|a| (t + 4, a)));
    }
    (None, x.sends, format!("{alarms:?}"))
}
fn fine(_: &Act, _: i64, _: i64) -> F {
    F::Fine
}
fn heard(_: &Answer, _: i64, _: i64) -> F {
    F::Fine
}
fn closing(a: &Act) -> bool {
    matches!(a, Act::Send(o) if o.kind != Kind::Entry && o.kind != Kind::Take)
}
fn market(a: &Act) -> bool {
    matches!(a, Act::Send(o) if o.kind == Kind::Market)
}
#[test]
fn t_how_long_coins_stand_under_the_stop() {
    let rows: Vec<(&str, i64, Req, Ans)> = vec![
        ("nothing wrong", 300, fine, heard),
        (
            "the cancel of the limit at the stop is lost",
            300,
            |a, _, c| {
                if matches!(a, Act::Cancel { id: OrderId(3), .. }) && c < 200 {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "the word that the limit is cancelled is lost",
            300,
            fine,
            |a, _, _| {
                if a.id.0 == 3 && matches!(a.said, Said::Cancelled { .. }) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
        ),
        (
            "the limit at the stop refused (-1008), heard 110 ms late",
            300,
            |a, _, c| {
                if closing(a) && c < 50 {
                    F::No(-1008)
                } else {
                    F::Fine
                }
            },
            |a, _, c| {
                if a.id.0 == 3 && c < 50 {
                    F::Late(110)
                } else {
                    F::Fine
                }
            },
        ),
        (
            "the market order never arrives",
            300,
            |a, _, c| {
                if market(a) && c < 300 {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "the entry's «accepted» and fill are lost, the cross at 50 ms",
            50,
            fine,
            |a, t, _| {
                if a.id.0 == 1 && t < 10 {
                    F::Lost
                } else {
                    F::Fine
                }
            },
        ),
        (
            "the entry's fill is lost, the cross at 50 ms",
            50,
            fine,
            |a, t, _| {
                if a.id.0 == 1 && matches!(a.said, Said::Filled { .. }) && t < 10 {
                    F::Lost
                } else {
                    F::Fine
                }
            },
        ),
        (
            "closes refused for 1 s after the cross",
            300,
            |a, _, c| {
                if closing(a) && c < 1_000 {
                    F::No(-1008)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "closes refused for 3 s",
            300,
            |a, _, c| {
                if closing(a) && c < 3_000 {
                    F::No(-1008)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "closes refused for 6 s",
            300,
            |a, _, c| {
                if closing(a) && c < 6_000 {
                    F::No(-1008)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "closes refused for 7 s",
            300,
            |a, _, c| {
                if closing(a) && c < 7_000 {
                    F::No(-1008)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "closes refused for 17 s",
            300,
            |a, _, c| {
                if closing(a) && c < 17_000 {
                    F::No(-1008)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "the exchange is away for 1 s from the cross",
            300,
            |_, _, c| {
                if (0..1_000).contains(&c) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "away for 3 s",
            300,
            |_, _, c| {
                if (0..3_000).contains(&c) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "away for 5 s",
            300,
            |_, _, c| {
                if (0..5_000).contains(&c) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "away for 10 s",
            300,
            |_, _, c| {
                if (0..10_000).contains(&c) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "away for 17 s",
            300,
            |_, _, c| {
                if (0..17_000).contains(&c) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "away for 60 s",
            300,
            |_, _, c| {
                if (0..60_000).contains(&c) {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "the market order lost, questions refused (-1003) for 10 s",
            300,
            |a, _, c| {
                if market(a) && c < 300 {
                    F::Lost
                } else if matches!(a, Act::Ask { .. }) && c < 10_000 {
                    F::No(-1003)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "the market order lost, questions always refused",
            300,
            |a, _, c| {
                if market(a) && c < 300 {
                    F::Lost
                } else if matches!(a, Act::Ask { .. }) {
                    F::No(-1003)
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        (
            "the take's cancel lost",
            300,
            |a, _, c| {
                if matches!(a, Act::Cancel { id: OrderId(2), .. }) && c < 200 {
                    F::Lost
                } else {
                    F::Fine
                }
            },
            heard,
        ),
        ("every answer told twice", 300, fine, |_, _, _| F::Twice),
        ("no answer is ever heard", 300, fine, |_, _, _| F::Lost),
    ];
    // ms from the cross within which the exchange holds nothing: its trouble's end and 1.3 s; `None` = no trouble of the exchange's ends it
    let bounds: [Option<i64>; 23] = [
        Some(200),
        Some(1_300),
        Some(1_300),
        Some(1_300),
        Some(1_600),
        Some(1_300),
        Some(1_300),
        Some(2_300),
        Some(4_300),
        Some(7_300),
        Some(8_300),
        Some(18_300),
        Some(2_300),
        Some(4_300),
        Some(6_300),
        Some(11_300),
        Some(18_300),
        Some(61_300),
        Some(11_300),
        Some(4_500),
        Some(1_300),
        Some(200),
        None,
    ];
    for ((name, cross, req, ans), bound) in rows.into_iter().zip(bounds) {
        let (ms, sends, alarms) = stand(cross, req, ans);
        println!(
            "ROW {name} | {} | orders {sends} | alarms {alarms}",
            ms.map_or("never in 200 s".into(), |m| format!("{m} ms"))
        );
        assert!(
            ms.is_some() || bound.is_none(),
            "{name}: coins left for good"
        );
        assert!(
            ms.zip(bound).is_none_or(|(ms, b)| ms <= b),
            "{name}: {ms:?} ms, {bound:?} allowed"
        );
        assert!(sends <= 80, "{name}: {sends} orders");
    }
}
