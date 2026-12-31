//! 100 000 lots against a made-up exchange that answers at random: answers lost, doubled, later than a second, out of order; cancels of live
//! orders refused; a send that lives told as `-1006` / `-1007`; one question in 10 about a living or finished order answered «no such order»;
//! a close over the position refused whole (hedge mode); the account's word asked and polled; prints inside the flight. At the end of each:
//! position zero by the **exchange's** own count, the lot done, at most 20 orders a lot.

use std::collections::VecDeque;

use super::*;

/// xorshift64*.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

struct Resting {
    order: Order,
    done: Qty,
    live: bool,
}

#[derive(Default)]
struct Exchange {
    requests: VecDeque<Act>,
    answers: VecDeque<Answer>,
    /// Answers held back past a second: (when they go on, the answer).
    late: Vec<(i64, Answer)>,
    orders: Vec<Resting>,
    /// The account's word on its way: (heard at, coins, asked); one in 12 is lost, one in 12 is 1.5 s late.
    positions: VecDeque<(i64, Qty, i64)>,
    /// The account: 0 never speaks, 1 when asked, 2 also every 2 s.
    account: u32,
    next_poll: i64,
    now_ms: i64,
    bought: Qty,
    sold: Qty,
    /// The stream is faulty.
    faults: bool,
    rng: u64,
}

impl Exchange {
    fn chance(&mut self, n: u64) -> bool {
        let mut r = Rng(self.rng | 1);
        let hit = r.one_in(n);
        self.rng = r.0;
        hit
    }

    fn answer(&mut self, id: OrderId, said: Said) {
        let a = Answer {
            id,
            stamp_ms: self.now_ms,
            said,
        };
        if self.faults {
            if self.chance(12) {
                return;
            }
            if self.chance(12) {
                self.answers.push_back(a);
            }
            if self.chance(12) {
                let after = 1_000 + i64::from(self.chance(2)) * 1_500;
                return self.late.push((self.now_ms + after, a));
            }
        }
        let ahead = matches!(a.said, Said::Cancelled { .. } | Said::State { .. }) && self.chance(2);
        let first = |f: &Answer| f.id == id && matches!(f.said, Said::Filled { .. });
        match self.answers.iter().position(first).filter(|_| ahead) {
            Some(i) => self.answers.insert(i, a),
            None => self.answers.push_back(a),
        }
    }

    fn position(&mut self) {
        if self.account == 0 || (self.faults && self.chance(12)) {
            return;
        }
        let after = if self.faults && self.chance(12) {
            1_500
        } else {
            0
        };
        self.positions
            .push_back((self.now_ms + after, self.bought - self.sold, self.now_ms));
    }

    fn find(&self, id: OrderId) -> Option<usize> {
        self.orders.iter().position(|o| o.order.id == id)
    }

    /// Up to `want` coins of order `i` trade; a closing one only as far as the position goes.
    fn trade(&mut self, i: usize, want: Qty) {
        let o = &self.orders[i];
        if !o.live {
            return;
        }
        let (id, entry, market) = (
            o.order.id,
            o.order.kind == Kind::Entry,
            o.order.kind == Kind::Market,
        );
        let mut qty = want.min(o.order.qty - o.done);
        if !entry {
            qty = qty.min(self.bought - self.sold);
        }
        let px = if o.order.px > 0 { o.order.px } else { OURS };
        if qty > 0 {
            self.orders[i].done += qty;
            if entry {
                self.bought += qty;
            } else {
                self.sold += qty;
            }
            self.answer(
                id,
                Said::Filled {
                    px,
                    qty,
                    maker: !market,
                },
            );
        }
        let o = &self.orders[i];
        if o.done >= o.order.qty {
            self.orders[i].live = false;
        }
    }

    fn kill(&mut self, i: usize) {
        let o = &mut self.orders[i];
        o.live = false;
        let (id, left) = (o.order.id, o.order.qty - o.done);
        self.answer(id, Said::Cancelled { left });
    }

    fn request(&mut self, rng: &mut Rng, calm: bool) {
        let Some(act) = self.requests.pop_front() else {
            return;
        };
        match act {
            Act::Send(o) => {
                let closing = o.kind != Kind::Entry;
                let over = closing && o.qty > self.bought - self.sold;
                // a refused send leaves no order behind
                if over || (!calm && rng.one_in(12)) {
                    let said = if o.kind == Kind::Entry && rng.one_in(2) {
                        Said::Refused
                    } else {
                        Said::Rejected { code: -2022 }
                    };
                    self.answer(o.id, said);
                    return;
                }
                self.orders.push(Resting {
                    order: o,
                    done: 0,
                    live: true,
                });
                let i = self.orders.len() - 1;
                let no_status = !calm && rng.one_in(12);
                if no_status {
                    let code = if rng.one_in(2) { -1006 } else { -1007 };
                    self.answer(o.id, Said::Rejected { code });
                }
                if o.kind == Kind::Market {
                    let part = if calm || !rng.one_in(3) {
                        o.qty
                    } else {
                        step(rng, o.qty)
                    };
                    self.trade(i, part);
                    if self.orders[i].live {
                        self.kill(i);
                    }
                } else if !no_status {
                    self.answer(o.id, Said::Accepted);
                }
            }
            Act::AskPosition { .. } => {
                if calm || !rng.one_in(16) {
                    self.position();
                }
            }
            Act::Ask { id, .. } => {
                if !calm && rng.one_in(16) {
                    return self.answer(id, Said::Rejected { code: -1003 });
                }
                let said = match self.find(id).filter(|_| calm || !rng.one_in(10)) {
                    Some(i) => {
                        let o = &self.orders[i];
                        Said::State {
                            filled: o.done,
                            left: o.order.qty - o.done,
                            px: if o.order.px > 0 { o.order.px } else { OURS },
                            open: o.live,
                        }
                    }
                    None => Said::Unknown,
                };
                self.answer(id, said);
            }
            Act::Cancel { id, .. } => {
                if !calm && rng.one_in(8) {
                    let code = if rng.one_in(2) { -2011 } else { -1003 };
                    return self.answer(id, Said::Rejected { code });
                }
                match self.find(id) {
                    Some(i) if self.orders[i].live => self.kill(i),
                    _ => self.answer(id, Said::Rejected { code: -2011 }),
                }
            }
        }
    }
}

/// Some whole tenths of a coin, one at least, `of` at most.
fn step(rng: &mut Rng, of: Qty) -> Qty {
    let tenths = (of / (E8 / 10)).max(1);
    (1 + rng.below(u64::try_from(tenths).unwrap()) as i64) * (E8 / 10)
}

struct Walk {
    b: Bench,
    x: Exchange,
    rng: Rng,
    sends: u32,
}

impl Walk {
    fn now(&self) -> i64 {
        self.x.now_ms
    }

    /// What one call of the lot sent goes to the exchange, after the two promises are checked.
    fn check(&mut self, acts: &[Act]) {
        let lot = &self.b.lot;
        for a in acts {
            if matches!(a, Act::Send(_)) {
                self.sends += 1;
            }
            self.x.requests.push_back(*a);
        }
        assert!(self.x.sold <= self.x.bought, "sold over the position");
        if lot.open() > 0 && lot.exit.is_some() {
            assert!(
                lot.deadline().is_some()
                    || lot.slots.iter().skip(TAKE).map(Slot::reserved).sum::<Qty>() >= lot.open(),
                "coins left with no order and no deadline"
            );
        }
    }

    /// The account's word to the lot.
    fn told(&mut self) {
        let now = self.x.now_ms;
        let due = self.x.positions.iter().position(|w| w.0 <= now);
        let Some((_, qty, asked)) = due.and_then(|i| self.x.positions.remove(i)) else {
            return;
        };
        self.b.out.clear();
        let at = ns(self.now().max(asked));
        self.b
            .lot
            .on_position(qty, asked, ns(asked), at, &mut self.b.ids, &mut self.b.out);
        let acts = self.b.keep();
        self.check(&acts);
    }

    fn deliver(&mut self) {
        let now = self.now();
        if self.x.account == 2 && now >= self.x.next_poll {
            self.x.next_poll = now + 2_000;
            self.x.position();
        }
        self.told();
        while let Some(i) = self.x.late.iter().position(|l| l.0 <= now) {
            let (_, a) = self.x.late.swap_remove(i);
            self.x.answers.push_back(a);
        }
        // the stream sometimes hands answers over out of their order
        let n = self.x.answers.len().min(3) as u64;
        if n > 1 && self.x.faults && self.rng.one_in(5) {
            self.x.answers.swap(0, self.rng.below(n) as usize);
        }
        let Some(a) = self.x.answers.pop_front() else {
            return;
        };
        self.b.out.clear();
        let at = ns(now.max(a.stamp_ms));
        self.b
            .lot
            .on_answer(&a, at, &mut self.b.ids, &mut self.b.out);
        let acts = self.b.keep();
        self.check(&acts);
    }

    fn print(&mut self, px: Px) {
        let acts = self.b.print(self.x.now_ms, px);
        self.check(&acts);
    }

    fn clock(&mut self) {
        if self.b.lot.deadline().is_some_and(|d| d <= ns(self.now())) {
            let acts = self.b.clock(self.x.now_ms);
            self.check(&acts);
        }
    }

    fn step(&mut self) {
        self.x.now_ms += self.rng.below(3) as i64;
        match self.rng.below(16) {
            0..=4 => self.x.request(&mut self.rng, false),
            5..=9 => self.deliver(),
            10 => {
                if !self.x.orders.is_empty() {
                    let i = self.rng.below(self.x.orders.len() as u64) as usize;
                    let want = step(&mut self.rng, self.x.orders[i].order.qty);
                    self.x.trade(i, want);
                }
            }
            11 => {
                let px = if self.rng.one_in(6) { THROUGH } else { OURS };
                self.print(px);
            }
            12 => {
                let hist = self.rng.below(9) as f64 - 4.0;
                let end = self.x.now_ms;
                let acts = self.b.bar(end, hist);
                self.check(&acts);
            }
            13 => {
                self.x.now_ms += self.rng.below(1_200) as i64;
            }
            14 if self.rng.one_in(20) => {
                self.b.out.clear();
                self.b
                    .lot
                    .flatten(ns(self.x.now_ms), &mut self.b.ids, &mut self.b.out);
                let acts = self.b.keep();
                self.check(&acts);
            }
            _ => {}
        }
        self.clock();
    }

    /// Nothing fails any more: everything asked for is done and every resting order fills or leaves.
    fn settle(&mut self) {
        self.x.faults = false;
        for _ in 0..400 {
            while !self.x.requests.is_empty() || !self.x.answers.is_empty() {
                self.x.request(&mut self.rng, true);
                self.deliver();
            }
            if self.b.lot.done() && self.x.late.is_empty() && self.x.bought == self.x.sold {
                return;
            }
            self.x.now_ms += 200;
            for i in 0..self.x.orders.len() {
                let o = &self.x.orders[i];
                if o.live && o.order.kind != Kind::Entry {
                    let all = o.order.qty;
                    self.x.trade(i, all);
                }
            }
            self.deliver();
            self.print(THROUGH);
            self.clock();
        }
        panic!(
            "never flat: exchange {} {} lot {} {} done {} {:?}",
            self.x.bought,
            self.x.sold,
            self.b.lot.filled,
            self.b.lot.sold,
            self.b.lot.done(),
            self.b.lot.slots
        );
    }
}

fn walk_of(rng: &mut Rng, takes: bool) -> Walk {
    let mut plan = magma();
    plan.takes = takes;
    let mut b = Bench::new(plan);
    let mut x = Exchange {
        now_ms: T0,
        faults: true,
        rng: rng.next(),
        account: (rng.next() % 3) as u32,
        ..Exchange::default()
    };
    x.requests.extend(b.acts.drain(..));
    Walk {
        b,
        x,
        rng: Rng(rng.next() | 1),
        sends: 1,
    }
}

#[test]
fn every_lot_ends_flat_and_sells_nothing_twice() {
    let mut rng = Rng(0x1129_1129_1129_1129);
    let (mut held, mut stopped, mut most) = (0, 0, 0);
    for n in 0..100_000_u32 {
        let mut w = walk_of(&mut rng, n % 4 != 0);
        for _ in 0..60 {
            w.step();
            w.b.acts.clear();
        }
        // a third of the lots with an account that never speaks, a third that answers, a third polled too
        w.settle();
        let lot = &w.b.lot;
        assert_eq!(w.x.bought, w.x.sold, "lot {n}: the exchange is not flat");
        assert!(lot.done() && lot.open() == 0, "lot {n}");
        assert_eq!(lot.deadline(), None, "lot {n}");
        assert!(w.sends <= 20, "lot {n}: {} orders", w.sends);
        most = most.max(w.sends);
        held += u32::from(lot.filled > 0);
        stopped += u32::from(lot.exit == Some(Exit::Stop) && lot.filled > 0);
    }
    println!("held {held}, stopped {stopped}, most orders {most}");
    // the walk is worth something only if lots are opened and stopped
    assert!(held > 20_000 && stopped > 5_000, "{held} {stopped}");
}

/// The answers stop for good in the middle of a lot: its coins are not forgotten, the alarm is raised, the orders do not pile up.
#[test]
fn an_exchange_that_never_answers_again() {
    let mut rng = Rng(0x0404);
    let (mut with_coins, mut alarmed) = (0, 0);
    for n in 0..2_000_u32 {
        let mut w = walk_of(&mut rng, n % 4 != 0);
        w.x.faults = false;
        for _ in 0..rng.below(40) {
            w.step();
            w.b.acts.clear();
        }
        let held = w.x.bought - w.x.sold;
        // from here nothing comes back; an hour of clock and prints
        let done_before = w.b.lot.done();
        let mut alarm = false;
        for _ in 0..4_000 {
            w.x.now_ms += 900;
            w.print(THROUGH);
            alarm |= w.b.alarms > 0;
            w.clock();
            alarm |= w.b.alarms > 0;
            w.b.acts.clear();
        }
        assert!(w.sends <= 20, "lot {n}: {} orders", w.sends);
        if !done_before {
            assert!(!w.b.lot.done(), "lot {n}: forgotten, {held} held");
            assert!(w.b.lot.deadline().is_some(), "lot {n}: asleep");
            assert!(alarm, "lot {n}: nobody told {:?}", w.b.lot.slots);
            alarmed += 1;
            with_coins += u32::from(held > 0);
        }
    }
    assert!(with_coins > 100 && alarmed > 500, "{with_coins} {alarmed}");
}
