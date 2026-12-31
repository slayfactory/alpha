//! 100 000 lots against a made-up exchange that answers at random, in its own order for requests and mostly in order for answers. At the end of
//! each: position zero, every fill accounted once, and no closing order ever asked for coins another already held.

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
    orders: Vec<Resting>,
    now_ms: i64,
    bought: Qty,
    sold: Qty,
}

impl Exchange {
    fn answer(&mut self, id: OrderId, said: Said) {
        self.answers.push_back(Answer {
            id,
            stamp_ms: self.now_ms,
            said,
        });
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
                let flat = closing && self.bought == self.sold;
                self.orders.push(Resting {
                    order: o,
                    done: 0,
                    live: true,
                });
                let i = self.orders.len() - 1;
                if flat || (!calm && rng.one_in(8)) {
                    self.orders[i].live = false;
                    let said = if o.kind == Kind::Entry && rng.one_in(2) {
                        Said::Refused
                    } else {
                        Said::Rejected { code: -2022 }
                    };
                    self.answer(o.id, said);
                    return;
                }
                self.answer(o.id, Said::Accepted);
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
                }
            }
            Act::Ask { .. } => {}
            Act::Cancel { id, .. } => match self.find(id) {
                Some(i) if self.orders[i].live => self.kill(i),
                _ => {
                    let said = if rng.one_in(2) {
                        Said::Rejected { code: -2011 }
                    } else {
                        Said::Cancelled { left: 0 }
                    };
                    // "gone" with nothing left is only said of an order filled whole
                    let whole = self
                        .find(id)
                        .is_some_and(|i| self.orders[i].done == self.orders[i].order.qty);
                    let said = if whole {
                        said
                    } else {
                        Said::Rejected { code: -2011 }
                    };
                    self.answer(id, said);
                }
            },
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
}

impl Walk {
    fn now(&self) -> i64 {
        self.x.now_ms
    }

    /// What one call of the lot sent goes to the exchange, after the two promises are checked.
    fn check(&mut self, acts: &[Act]) {
        let lot = &self.b.lot;
        let closing: Qty = lot.slots.iter().skip(TAKE).map(Slot::reserved).sum();
        for a in acts {
            if let Act::Send(o) = a {
                if o.kind != Kind::Entry {
                    let early = lot.filled == 0 && o.qty == lot.plan.qty;
                    assert!(
                        early || closing <= lot.filled - lot.sold,
                        "sold twice: {closing} reserved of {}",
                        lot.filled - lot.sold
                    );
                }
            }
        }
        if lot.exit.is_some() && lot.open() > 0 {
            assert!(
                closing >= lot.open() || lot.deadline().is_some(),
                "coins left with no order and no deadline"
            );
        }
        self.x.requests.extend(acts);
    }

    fn deliver(&mut self) {
        // the stream sometimes hands two answers over the other way round
        if self.x.answers.len() > 1 && self.rng.one_in(10) {
            self.x.answers.swap(0, 1);
        }
        let Some(a) = self.x.answers.pop_front() else {
            return;
        };
        self.b.out.clear();
        let at = ns(self.now().max(a.stamp_ms));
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
        for _ in 0..400 {
            while !self.x.requests.is_empty() || !self.x.answers.is_empty() {
                self.x.request(&mut self.rng, true);
                self.deliver();
            }
            if self.b.lot.done() {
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
            self.print(THROUGH);
            self.clock();
        }
        panic!(
            "never flat: exchange {} {} lot {} {} {:?}",
            self.x.bought, self.x.sold, self.b.lot.filled, self.b.lot.sold, self.b.lot.slots
        );
    }
}

#[test]
fn every_lot_ends_flat_and_sells_nothing_twice() {
    let mut rng = Rng(0x1129_1129_1129_1129);
    let (mut held, mut stopped) = (0, 0);
    for n in 0..100_000_u32 {
        let mut plan = magma();
        plan.takes = n % 4 != 0;
        let mut b = Bench::new(plan);
        let mut x = Exchange {
            now_ms: T0,
            ..Exchange::default()
        };
        x.requests.extend(b.acts.drain(..));
        let mut w = Walk {
            b,
            x,
            rng: Rng(rng.next() | 1),
        };
        for _ in 0..60 {
            w.step();
            w.b.acts.clear();
        }
        w.settle();
        let lot = &w.b.lot;
        assert_eq!(w.x.bought, w.x.sold, "lot {n}: the exchange is not flat");
        assert_eq!((lot.filled, lot.sold), (w.x.bought, w.x.sold), "lot {n}");
        assert_eq!(lot.deadline(), None, "lot {n}");
        held += u32::from(lot.filled > 0);
        stopped += u32::from(lot.exit == Some(Exit::Stop) && lot.filled > 0);
    }
    // the walk is worth something only if lots are opened and stopped
    assert!(held > 20_000 && stopped > 5_000, "{held} {stopped}");
}
