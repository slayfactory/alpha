//! M7: the stored tape as an exchange. [`Act`]s in, [`Answer`]s out, each with the time the bot hears it (`kb/task/TK-1125/spec.md` 6, 7, 9A,
//! 10.2, 11.4; 16A.12).
//!
//! - Arrival = the order's `sig_ms` + `order_ms`; an answer is heard at its stamp + `news_ms`.
//! - Entry (post-only): refused only if its send is on the given list (spec 6.3 is the engine's first pass, no book rule here). The prints of the
//!   arrival's ms cannot fill it. Filled whole at its own price by the first later ms that holds a print beyond the price and a print of the taker
//!   who meets it at the price or better for us (7.1).
//! - Take and the stop's limit: filled by the other side's takers a whole step past the price, up to their coins, the arrival's ms included.
//!   A stop's limit that arrives while the market is still at its level or better takes at once (9A).
//! - Market: the first print of its side at or after the arrival, priced by the [`Book`] in that ms and never better than the last such print;
//!   with no book the print itself stands in and the order is marked ([`Sim::stood_in`]).
//! - Reduce only (hedge mode): a closing order that finds no position is refused ([`REDUCE_ONLY`], 16A.11); what it asks over the position
//!   expires with the fill that empties it.
//! - A cancel loses to every fill of a print up to its arrival; the stop's limit's window ends before that ms (9A), the others' includes it
//!   (12.1).
//!
//! The caller gives the prints of one coin and one millisecond at a time ([`Sim::tape`]), in the order of time, and calls [`Sim::advance`] when a
//! [`Sim::deadline`] comes with no print. Takers are not shared between orders: one lot a coin and side (16A.6) keeps them on different sides.

use crate::types::{Act, Answer, Coin, Event, Kind, Order, OrderId, Print, Px, Qty, Said, Side};
use crate::types::{Timed, NS_IN_MS};

/// The exchange's code for a cancel of an order it does not hold.
pub const UNKNOWN_ORDER: i32 = -2011;
/// The exchange's code for a closing order with nothing to close.
pub const REDUCE_ONLY: i32 = -2022;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Road {
    pub order_ms: i64,
    pub news_ms: i64,
}

impl Default for Road {
    fn default() -> Self {
        Road {
            order_ms: 4,
            news_ms: 4,
        }
    }
}

/// The book at a moment (spec 11.4).
pub trait Book {
    /// The average price of a market order that closes `qty` coins of a `side` position in the millisecond `at_ms`, `tape` being the last print
    /// of that side in that millisecond. `None` = no usable book.
    fn sale(&mut self, coin: Coin, side: Side, qty: Qty, at_ms: i64, tape: Px) -> Option<Px>;
}

/// No book at all: every market order takes the print's price.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoBook;

impl Book for NoBook {
    fn sale(&mut self, _: Coin, _: Side, _: Qty, _: i64, _: Px) -> Option<Px> {
        None
    }
}

/// One refused send: the coin, the side and the send's `sig_ms` (spec 6.3).
pub type Refusal = (Coin, Side, i64);

#[derive(Clone, Copy, Debug)]
struct Live {
    o: Order,
    arrival: i64,
    left: Qty,
    cancel: Option<i64>,
    /// The stop's limit has been looked at for taking at once.
    judged: bool,
}

impl Live {
    /// May a print of `ms` still fill this order?
    fn meets(&self, ms: i64) -> bool {
        let arrived = match self.o.kind {
            Kind::Entry => ms > self.arrival,
            _ => ms >= self.arrival,
        };
        arrived && self.cancel.is_none_or(|c| ms < closes_at(self.o.kind, c))
    }
}

/// The first millisecond whose prints a cancel that arrives at `c` keeps out.
const fn closes_at(kind: Kind, c: i64) -> i64 {
    match kind {
        Kind::StopLimit => c,
        _ => c + 1,
    }
}

pub struct Sim<B> {
    pub road: Road,
    pub book: B,
    refused: Vec<Refusal>,
    /// The price step of each coin, by its index; 0 = not set.
    steps: Vec<Px>,
    live: Vec<Live>,
    /// Answers not yet heard, the latest first.
    heard: Vec<Timed>,
    /// What is held of each coin, long and short.
    held: Vec<[Qty; 2]>,
    stood_in: Vec<OrderId>,
    /// Every order sent: (id, coins, filled, price x coins), for [`Act::Ask`].
    book_of: Vec<(OrderId, Qty, Qty, i128)>,
    /// An exit came for a coin with no step: the run is not to be trusted.
    pub broken: bool,
}

impl<B: Book> Sim<B> {
    pub fn new(road: Road, book: B, mut refused: Vec<Refusal>) -> Self {
        refused.sort_unstable_by_key(|&(c, s, ms)| (c, s == Side::Short, ms));
        Sim {
            road,
            book,
            refused,
            steps: Vec::new(),
            live: Vec::with_capacity(64),
            heard: Vec::with_capacity(64),
            held: Vec::new(),
            stood_in: Vec::new(),
            book_of: Vec::new(),
            broken: false,
        }
    }

    pub fn set_step(&mut self, coin: Coin, step: Px) {
        let i = usize::from(coin.0);
        if self.steps.len() <= i {
            self.steps.resize(i + 1, 0);
        }
        if let Some(s) = self.steps.get_mut(i) {
            *s = step;
        }
    }

    /// A position that stands before the first order.
    pub fn hold(&mut self, coin: Coin, side: Side, qty: Qty) {
        if let Some(h) = self.holding(coin, side) {
            *h = qty;
        }
    }

    fn holding(&mut self, coin: Coin, side: Side) -> Option<&mut Qty> {
        let i = usize::from(coin.0);
        if self.held.len() <= i {
            self.held.resize(i + 1, [0, 0]);
        }
        self.held
            .get_mut(i)
            .and_then(|h| h.get_mut(usize::from(side == Side::Short)))
    }

    /// The market orders priced by the print for want of a book.
    pub fn stood_in(&self) -> &[OrderId] {
        &self.stood_in
    }

    /// The orders the exchange still holds.
    pub fn open(&self) -> usize {
        self.live.len()
    }

    pub fn act(&mut self, act: &Act) {
        match *act {
            Act::Send(o) => self.send(o),
            // the replay has no account apart from the orders
            Act::AskPosition { .. } => {}
            Act::Ask { id, sig_ms, .. } => {
                let said = self.state(id);
                self.say(id, sig_ms + self.road.order_ms, said);
            }
            Act::Cancel { id, sig_ms, .. } => {
                let at = sig_ms + self.road.order_ms;
                match self.live.iter_mut().find(|l| l.o.id == id) {
                    // A market order is done when it lands: the tape only has not shown yet at what price. Its fill is the answer.
                    Some(l) if l.o.kind == Kind::Market => {}
                    Some(l) => l.cancel = Some(l.cancel.map_or(at, |c| c.min(at))),
                    None => self.say(
                        id,
                        at,
                        Said::Rejected {
                            code: UNKNOWN_ORDER,
                        },
                    ),
                }
            }
        }
    }

    /// The exchange's word about one order: an order it never got is unknown; a refused one is closed with nothing.
    fn state(&self, id: OrderId) -> Said {
        let Some(&(_, qty, filled, cost)) = self.book_of.iter().rev().find(|o| o.0 == id) else {
            return Said::Unknown;
        };
        let px = cost / i128::from(filled.max(1));
        Said::State {
            filled,
            left: qty - filled,
            px: Px::try_from(px).unwrap_or(0),
            open: self.live.iter().any(|l| l.o.id == id),
        }
    }

    fn send(&mut self, o: Order) {
        self.book_of.push((o.id, o.qty, 0, 0));
        let arrival = o.sig_ms + self.road.order_ms;
        if o.kind == Kind::Entry {
            let key = (o.coin, o.side == Side::Short, o.sig_ms);
            let listed = self
                .refused
                .binary_search_by_key(&key, |&(c, s, ms)| (c, s == Side::Short, ms));
            if listed.is_ok() {
                self.say(o.id, arrival, Said::Refused);
                return;
            }
        }
        if o.kind != Kind::Market {
            self.say(o.id, arrival, Said::Accepted);
        }
        self.live.push(Live {
            o,
            arrival,
            left: o.qty,
            cancel: None,
            judged: false,
        });
    }

    fn say(&mut self, id: OrderId, stamp_ms: i64, said: Said) {
        let at = (stamp_ms + self.road.news_ms) * NS_IN_MS;
        // Behind every answer heard no later than this one: equal times keep the order of saying.
        let i = self.heard.partition_point(|t| t.at > at);
        let answer = Answer { id, stamp_ms, said };
        self.heard.insert(
            i,
            Timed {
                at,
                ev: Event::Answer(answer),
            },
        );
    }

    /// When the next answer is heard.
    pub fn next_heard(&self) -> Option<i64> {
        self.heard.last().map(|t| t.at)
    }

    pub fn hear(&mut self) -> Option<Timed> {
        self.heard.pop()
    }

    /// The millisecond at which [`Sim::advance`] has something to say without a print.
    pub fn deadline(&self) -> Option<i64> {
        self.live
            .iter()
            .filter_map(|l| l.cancel.map(|c| closes_at(l.o.kind, c)))
            .min()
    }

    /// Every print before `ms` has been given: the cancels that are through are answered.
    pub fn advance(&mut self, ms: i64) {
        loop {
            let due = self
                .live
                .iter()
                .enumerate()
                .filter_map(|(i, l)| l.cancel.map(|c| (c, closes_at(l.o.kind, c), i)))
                .filter(|&(_, closes, _)| closes <= ms)
                .min_by_key(|&(c, _, _)| c);
            let Some((c, _, i)) = due else {
                return;
            };
            let l = self.live.remove(i);
            self.say(l.o.id, c, Said::Cancelled { left: l.left });
        }
    }

    /// All the prints of one coin in one millisecond.
    pub fn tape(&mut self, prints: &[Print]) {
        let Some(&Print { coin, t_ms, .. }) = prints.first() else {
            return;
        };
        self.advance(t_ms);
        let step = self.steps.get(usize::from(coin.0)).copied().unwrap_or(0);
        let mut i = 0;
        while let Some(&l) = self.live.get(i) {
            let done = l.o.coin == coin && l.meets(t_ms) && self.meet(i, l, t_ms, step, prints);
            if done {
                let gone = self.live.remove(i);
                if let Some(c) = gone.cancel {
                    self.say(
                        gone.o.id,
                        c,
                        Said::Rejected {
                            code: UNKNOWN_ORDER,
                        },
                    );
                }
            } else {
                i += 1;
            }
        }
    }

    /// The order at `i` meets the prints of a millisecond. True = nothing of it is left.
    fn meet(&mut self, i: usize, l: Live, ms: i64, step: Px, prints: &[Print]) -> bool {
        let Order {
            id, coin, side, px, ..
        } = l.o;
        if l.o.kind != Kind::Entry && self.holding(coin, side).is_none_or(|h| *h <= 0) {
            self.say(id, l.arrival, Said::Rejected { code: REDUCE_ONLY });
            return true;
        }
        match l.o.kind {
            Kind::Entry => {
                let beyond = prints.iter().any(|p| side.worse(p.px, px));
                // The taker who meets a buy is a seller.
                let met = prints
                    .iter()
                    .any(|p| p.taker_buy != (side == Side::Long) && !side.worse(px, p.px));
                if !(beyond && met) {
                    return false;
                }
                self.fill(i, l, ms, px, l.left, true)
            }
            Kind::Market => match exit_print(prints, side) {
                Some(tape) => self.market(i, l, ms, tape),
                None => false,
            },
            // no replay runs with an own stop
            Kind::OwnStop => false,
            Kind::Take | Kind::StopLimit => {
                if step <= 0 {
                    self.broken = true;
                    return false;
                }
                if l.o.kind == Kind::StopLimit && !l.judged {
                    if let Some(tape) = first_exit_print(prints, side) {
                        if self.takes_at_once(l, ms, step, tape) {
                            let last = exit_print(prints, side).unwrap_or(tape);
                            return self.market(i, l, ms, last);
                        }
                        self.judge(i);
                    }
                }
                let past = px + side.sign() * step;
                let coins = prints
                    .iter()
                    .filter(|p| p.taker_buy == (side == Side::Long) && !side.worse(p.px, past))
                    .fold(0, |sum: Qty, p| sum.saturating_add(p.qty))
                    .min(l.left);
                if coins <= 0 {
                    return false;
                }
                self.judge(i);
                self.fill(i, l, ms, px, coins, true)
            }
        }
    }

    /// 9A: the exit's print two steps worse and the book's price are both at the level or better.
    fn takes_at_once(&mut self, l: Live, ms: i64, step: Px, tape: Px) -> bool {
        let Order { coin, side, px, .. } = l.o;
        if side.worse(tape - side.sign() * 2 * step, px) {
            return false;
        }
        self.book
            .sale(coin, side, l.left, ms, tape)
            .is_none_or(|b| !side.worse(b, px))
    }

    fn judge(&mut self, i: usize) {
        if let Some(l) = self.live.get_mut(i) {
            l.judged = true;
        }
    }

    fn market(&mut self, i: usize, l: Live, ms: i64, tape: Px) -> bool {
        let Order { id, coin, side, .. } = l.o;
        let px = match self.book.sale(coin, side, l.left, ms, tape) {
            // Never better than the print.
            Some(b) if side.worse(b, tape) => b,
            Some(_) => tape,
            None => {
                self.stood_in.push(id);
                tape
            }
        };
        self.fill(i, l, ms, px, l.left, false)
    }

    fn fill(&mut self, i: usize, l: Live, ms: i64, px: Px, qty: Qty, maker: bool) -> bool {
        let Order { id, coin, side, .. } = l.o;
        let entry = l.o.kind == Kind::Entry;
        let mut qty = qty;
        let mut emptied = false;
        if let Some(h) = self.holding(coin, side) {
            if entry {
                *h = h.saturating_add(qty);
            } else {
                qty = qty.min(*h);
                *h -= qty;
                emptied = *h <= 0;
            }
        }
        self.say(id, ms, Said::Filled { px, qty, maker });
        if let Some(o) = self.book_of.iter_mut().rev().find(|o| o.0 == id) {
            o.2 += qty;
            o.3 += i128::from(px) * i128::from(qty);
        }
        let Some(held) = self.live.get_mut(i) else {
            return false;
        };
        held.left -= qty;
        let left = held.left;
        if emptied && left > 0 {
            self.say(id, ms, Said::Cancelled { left });
            return true;
        }
        left <= 0
    }
}

/// The last print of the side a closing market order takes (a long is sold to sellers' prints).
fn exit_print(prints: &[Print], side: Side) -> Option<Px> {
    prints
        .iter()
        .rev()
        .find(|p| p.taker_buy != (side == Side::Long))
        .map(|p| p.px)
}

fn first_exit_print(prints: &[Print], side: Side) -> Option<Px> {
    prints
        .iter()
        .find(|p| p.taker_buy != (side == Side::Long))
        .map(|p| p.px)
}

#[cfg(test)]
mod tests;
