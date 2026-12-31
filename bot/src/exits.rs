//! M6: one lot from the send to position zero (spec 9 - 11, 12, 16A.9 - .13).
//!
//! The entry and every order that closes it live in fixed slots. A closing order "reserves" its coins until the exchange has said what became
//! of them, so the coins that may still be sold are `filled - sold - reserved`: the same coins never go out twice, and coins that nothing
//! reserves go out again. After an exit is decided (stop, colour, silence) nothing else is ever opened or taken.

use crate::bars::Colour;
use crate::coin::{lots, take_px, tick_down, tick_up, Rules};
use crate::size::StopShare;
use crate::types::{
    usd_of, Act, Answer, BarEnd, Coin, Kind, Note, Ns, Order, OrderId, Out, Print, Px, Qty, Said,
    Side, Usd, NS_IN_MS,
};

/// The entry's life from the exchange's stamp of its answer (16A.9).
const ENTRY_LIFE_MS: i64 = 1_000;
/// The limit at the stop waits this long from its arrival (16A.12).
const STOP_WAIT_MS: i64 = 100;
/// An order or a cancel that nothing has answered is asked about again; the entry's fills announced and not heard are given up.
const ASK_MS: i64 = 1_000;
/// The pause before coins that the exchange would not take go out again.
const AGAIN_MS: i64 = 50;
/// After this many refused cancels there is no such order.
const GONE_TRIES: u8 = 3;
/// Binance's fees, millionths.
const MAKER_PPM: i128 = 140;
const TAKER_PPM: i128 = 350;

/// 0 = the entry, 1 = the take, the rest close.
const SLOTS: usize = 8;
const ENTRY: usize = 0;
const TAKE: usize = 1;

/// The bot's own order numbers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ids(pub u32);

impl Ids {
    pub fn take(&mut self) -> OrderId {
        self.0 = self.0.wrapping_add(1);
        OrderId(self.0)
    }
}

/// What a lot is made with at the send.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub coin: Coin,
    /// Of the position.
    pub side: Side,
    /// The entry's price.
    pub px: Px,
    pub qty: Qty,
    /// The stop's distance, fixed at the send from the extreme (9.1).
    pub stop: StopShare,
    pub rules: Rules,
    /// A third is taken at +2.5 %: list lots only (10).
    pub takes: bool,
    /// The judged ms of the bounce.
    pub sig_ms: i64,
}

/// Why the lot is closing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Stop,
    Colour,
    /// All connections silent (16A.13).
    Silence,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    id: OrderId,
    kind: Kind,
    qty: Qty,
    /// Heard filled.
    done: Qty,
    /// The exchange has said the order is dead, with so many coins unfilled.
    left: Option<Qty>,
    cancelled: bool,
    refused_cancels: u8,
    due: Option<Ns>,
}

const EMPTY: Slot = Slot {
    id: OrderId(0),
    kind: Kind::Entry,
    qty: 0,
    done: 0,
    left: Some(0),
    cancelled: false,
    refused_cancels: 0,
    due: None,
};

impl Slot {
    /// Coins this order may still move, or has moved without our having heard.
    fn reserved(&self) -> Qty {
        (self.qty - self.done - self.left.unwrap_or(0)).max(0)
    }

    fn live(&self) -> bool {
        self.left.is_none() && self.done < self.qty
    }

    /// The exchange says it is gone with what has not been heard filled unfilled.
    fn dead_of(&mut self, at: Ns, left: Qty) {
        self.left = Some(left);
        // A closing order's unheard fills are waited for: its coins are gone, and its slot must not be given away before they are counted.
        self.due =
            (self.kind == Kind::Entry && self.reserved() > 0).then(|| at + ASK_MS * NS_IN_MS);
    }
}

fn ns(ms: i64) -> Ns {
    ms.saturating_mul(NS_IN_MS)
}

/// The price of the order at the stop (16A.12): the level `fill x (den -/+ num) / den` rounded to `tickSize` towards the fill.
fn stop_order_px(side: Side, fill: Px, stop: StopShare, tick: Px) -> Px {
    let den = i128::from(stop.den);
    let x = i128::from(fill) * (den - i128::from(side.sign()) * i128::from(stop.num));
    match side {
        Side::Long => tick_up(x, den, tick),
        Side::Short => tick_down(x, den, tick),
    }
}

/// An open lot, or an entry that may become one.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    plan: Plan,
    slots: [Slot; SLOTS],
    filled: Qty,
    /// Sum of price x coins of the entry's fills.
    cost: i128,
    sold: Qty,
    /// The first fill's price and stamp; 0 before the news.
    first_px: Px,
    first_ms: i64,
    exit: Option<Exit>,
    /// The stop fired before any news of a fill and the close went for the whole order.
    guessed: bool,
    /// The limit at the stop has stood (or was refused with coins open): what is left goes to market.
    limit_spent: bool,
    take_sent: bool,
    /// Nothing is sent again before this.
    retry: Option<Ns>,
    colour: Colour,
    /// The colour before the newest bar, and that bar: the news of a fill comes after it.
    before: Colour,
    newest: Option<BarEnd>,
}

impl Lot {
    /// Sends the entry. `colour` = `Colour::new(side, i64::MAX)`, seeded by the 12/104/42 MACD.
    pub fn send(plan: Plan, colour: Colour, ids: &mut Ids, out: &mut Out) -> Lot {
        let id = ids.take();
        let mut slots = [EMPTY; SLOTS];
        if let Some(s) = slots.get_mut(ENTRY) {
            *s = Slot {
                id,
                kind: Kind::Entry,
                qty: plan.qty,
                left: None,
                due: Some(ns(plan.sig_ms + ENTRY_LIFE_MS)),
                ..EMPTY
            };
        }
        out.act(Act::Send(Order {
            id,
            coin: plan.coin,
            side: plan.side,
            kind: Kind::Entry,
            px: plan.px,
            qty: plan.qty,
            sig_ms: plan.sig_ms,
        }));
        Lot {
            plan,
            slots,
            filled: 0,
            cost: 0,
            sold: 0,
            first_px: 0,
            first_ms: 0,
            exit: None,
            guessed: false,
            limit_spent: false,
            take_sent: false,
            retry: None,
            colour,
            before: colour,
            newest: None,
        }
    }

    pub fn coin(&self) -> Coin {
        self.plan.coin
    }

    pub fn side(&self) -> Side {
        self.plan.side
    }

    pub fn entry_id(&self) -> OrderId {
        self.slot(ENTRY).id
    }

    /// Coins the entry has bought, as far as we have heard.
    pub fn filled(&self) -> Qty {
        self.filled
    }

    /// Coins held, as far as we have heard.
    pub fn open(&self) -> Qty {
        (self.filled - self.sold).max(0)
    }

    pub fn exit(&self) -> Option<Exit> {
        self.exit
    }

    /// Position zero and nothing of ours left at the exchange.
    pub fn done(&self) -> bool {
        self.filled <= self.sold && self.slots.iter().all(|s| s.reserved() == 0)
    }

    /// What the lot takes of the 500 $ (16A.5): the coins held at their price and the entry's resting rest.
    pub fn held_usd(&self) -> Usd {
        let resting = self.slot(ENTRY).reserved();
        usd_of(self.average(), self.open()).saturating_add(usd_of(self.plan.px, resting))
    }

    /// When the clock is wanted.
    pub fn deadline(&self) -> Option<Ns> {
        self.slots
            .iter()
            .filter_map(|s| s.due)
            .chain(self.retry)
            .min()
    }

    /// Returns whether the order was one of this lot's.
    pub fn on_answer(&mut self, a: &Answer, at: Ns, ids: &mut Ids, out: &mut Out) -> bool {
        let Some(i) = self
            .slots
            .iter()
            .position(|s| s.id == a.id && s.id != EMPTY.id)
        else {
            return false;
        };
        let filled = self.filled;
        let first_ms = self.first_ms;
        let Some(slot) = self.slots.get_mut(i) else {
            return false;
        };
        match a.said {
            Said::Accepted => {
                if slot.live() && !slot.cancelled {
                    match slot.kind {
                        Kind::Entry => slot.due = Some(ns(a.stamp_ms + ENTRY_LIFE_MS)),
                        Kind::StopLimit => slot.due = Some(ns(a.stamp_ms + STOP_WAIT_MS)),
                        Kind::Take => slot.due = None,
                        Kind::Market => {}
                    }
                }
                self.limit_spent |= slot.kind == Kind::StopLimit;
            }
            Said::Filled { px, qty, maker } => {
                slot.done = slot.done.saturating_add(qty);
                if slot.reserved() == 0 {
                    slot.due = None;
                }
                self.limit_spent |= slot.kind == Kind::StopLimit;
                let (id, kind) = (slot.id, slot.kind);
                if kind == Kind::Entry {
                    self.bought(px, qty, a.stamp_ms);
                } else {
                    self.closed(id, px, qty, maker, out);
                }
            }
            Said::Cancelled { left } => {
                if slot.left.is_none() {
                    // gone by itself with nothing taken: not at once again
                    if !slot.cancelled
                        && slot.done == 0
                        && matches!(slot.kind, Kind::Market | Kind::StopLimit)
                    {
                        self.retry = Some(at + AGAIN_MS * NS_IN_MS);
                    }
                    slot.dead_of(at, left);
                }
            }
            Said::Refused => {
                if slot.left.is_none() {
                    slot.dead_of(at, slot.qty - slot.done);
                }
            }
            // TK-1129: the questions are not asked yet
            Said::State { .. } | Said::Unknown => {}
            Said::Rejected { .. } => {
                if slot.reserved() == 0 || slot.left.is_some() {
                    // the answer to a cancel of an order that is over
                } else if slot.cancelled {
                    slot.refused_cancels = slot.refused_cancels.saturating_add(1);
                    if slot.refused_cancels >= GONE_TRIES {
                        slot.dead_of(at, slot.qty - slot.done);
                    } else {
                        slot.due = Some(at + AGAIN_MS * NS_IN_MS);
                    }
                } else {
                    slot.dead_of(at, slot.qty - slot.done);
                    // Refused before the fill: the same close goes again at once at the fill's message (16A.11). Refused with coins
                    // open: after a pause, and the limit at the stop is not tried twice.
                    if matches!(slot.kind, Kind::Market | Kind::StopLimit)
                        && filled > 0
                        && a.stamp_ms > first_ms
                    {
                        self.retry = Some(at + AGAIN_MS * NS_IN_MS);
                        self.limit_spent |= slot.kind == Kind::StopLimit;
                    }
                }
            }
        }
        self.drive(at, at.div_euclid(NS_IN_MS), ids, out);
        true
    }

    /// The stop (9.3, 16A.11): from the first print after the send, on our price until the fill's own is known.
    pub fn on_print(&mut self, p: &Print, at: Ns, ids: &mut Ids, out: &mut Out) {
        if p.coin != self.plan.coin || self.exit.is_some() || p.t_ms <= self.plan.sig_ms {
            return;
        }
        let may_hold = self.open() > 0 || (self.filled == 0 && self.slot(ENTRY).reserved() > 0);
        let base = if self.first_px > 0 {
            self.first_px
        } else {
            self.plan.px
        };
        let (num, den) = (
            i128::from(self.plan.stop.num),
            i128::from(self.plan.stop.den),
        );
        let level = i128::from(base) * (den - i128::from(self.plan.side.sign()) * num);
        let through = i128::from(p.px) * den;
        let hit = match self.plan.side {
            Side::Long => through <= level,
            Side::Short => through >= level,
        };
        if may_hold && hit {
            self.exit = Some(Exit::Stop);
            self.drive(at, p.t_ms, ids, out);
        }
    }

    /// A closed bar of 12/104/42 of this coin (11).
    pub fn on_bar(&mut self, bar: &BarEnd, at: Ns, ids: &mut Ids, out: &mut Out) {
        self.before = self.colour;
        self.newest = Some(*bar);
        if self.colour.on_bar(bar) && self.exit.is_none() && self.open() > 0 {
            self.exit = Some(Exit::Colour);
            self.drive(at, bar.end_ms, ids, out);
        }
    }

    pub fn on_clock(&mut self, at: Ns, ids: &mut Ids, out: &mut Out) {
        let coin = self.plan.coin;
        for s in &mut self.slots {
            if s.due.is_none_or(|due| due > at) {
                continue;
            }
            s.due = None;
            if s.reserved() == 0 {
                continue;
            }
            if s.left.is_some() {
                // the entry's fills announced and never heard
                s.left = Some(s.qty - s.done);
            } else {
                out.act(Act::Cancel {
                    id: s.id,
                    coin,
                    sig_ms: at.div_euclid(NS_IN_MS),
                });
                s.cancelled = true;
                s.due = Some(at + ASK_MS * NS_IN_MS);
            }
        }
        if self.retry.is_some_and(|r| r <= at) {
            self.retry = None;
        }
        self.drive(at, at.div_euclid(NS_IN_MS), ids, out);
    }

    /// Cancel all, sell all (16A.13).
    pub fn flatten(&mut self, at: Ns, ids: &mut Ids, out: &mut Out) {
        if !self.done() {
            self.exit.get_or_insert(Exit::Silence);
            self.drive(at, at.div_euclid(NS_IN_MS), ids, out);
        }
    }

    fn slot(&self, i: usize) -> &Slot {
        self.slots.get(i).unwrap_or(&EMPTY)
    }

    fn average(&self) -> Px {
        if self.filled > 0 {
            i64::try_from(self.cost / i128::from(self.filled)).unwrap_or(self.plan.px)
        } else {
            self.plan.px
        }
    }

    fn bought(&mut self, px: Px, qty: Qty, stamp_ms: i64) {
        self.filled = self.filled.saturating_add(qty);
        self.cost += i128::from(px) * i128::from(qty);
        self.retry = None;
        if self.first_px > 0 {
            return;
        }
        self.first_px = px;
        self.first_ms = stamp_ms;
        match self.newest {
            Some(bar) if bar.end_ms > stamp_ms => {
                self.colour = self.before;
                self.colour.from_ms = stamp_ms;
                self.colour.on_bar(&bar);
            }
            _ => self.colour.from_ms = stamp_ms,
        }
    }

    /// A closed piece, both fees in.
    fn closed(&mut self, exit: OrderId, px: Px, qty: Qty, maker: bool, out: &mut Out) {
        self.sold = self.sold.saturating_add(qty);
        let entry_usd = i128::from(usd_of(self.average(), qty));
        let exit_usd = i128::from(usd_of(px, qty));
        let fee = if maker { MAKER_PPM } else { TAKER_PPM };
        let net = i128::from(self.plan.side.sign()) * (exit_usd - entry_usd)
            - (exit_usd * fee + entry_usd * MAKER_PPM) / 1_000_000;
        out.note(Note::Closed {
            entry: self.slot(ENTRY).id,
            exit,
            qty,
            px,
            usd: i64::try_from(net).unwrap_or(0),
        });
    }

    fn cancel(&mut self, i: usize, at: Ns, sig_ms: i64, out: &mut Out) {
        let coin = self.plan.coin;
        if let Some(s) = self.slots.get_mut(i) {
            if s.live() && !s.cancelled {
                out.act(Act::Cancel {
                    id: s.id,
                    coin,
                    sig_ms,
                });
                s.cancelled = true;
                s.due = Some(at + ASK_MS * NS_IN_MS);
            }
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one order's own fields, used in this file only"
    )]
    fn put(
        &mut self,
        i: usize,
        kind: Kind,
        px: Px,
        qty: Qty,
        due: Option<Ns>,
        sig_ms: i64,
        ids: &mut Ids,
        out: &mut Out,
    ) {
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        *s = Slot {
            id: ids.take(),
            kind,
            qty,
            left: None,
            due,
            ..EMPTY
        };
        out.act(Act::Send(Order {
            id: s.id,
            coin: self.plan.coin,
            side: self.plan.side,
            kind,
            px,
            qty,
            sig_ms,
        }));
    }

    /// What the state asks for now: nothing here depends on which event brought it.
    fn drive(&mut self, at: Ns, sig_ms: i64, ids: &mut Ids, out: &mut Out) {
        let entry = *self.slot(ENTRY);
        let entry_over = entry.reserved() == 0;
        if let Some(why) = self.exit {
            // every exit first cancels the entry's rest and the take
            self.cancel(ENTRY, at, sig_ms, out);
            self.cancel(TAKE, at, sig_ms, out);
            if self.retry.is_none_or(|r| r <= at) {
                self.close(why, at, sig_ms, ids, out);
            }
        } else if entry_over && self.open() > 0 && self.plan.takes && !self.take_sent {
            self.take_sent = true;
            let rules = self.plan.rules;
            let qty = lots(self.filled / 3, rules.lot);
            let px = take_px(self.plan.side, self.first_px, rules.tick);
            if qty > 0 && usd_of(px, qty) >= rules.min_usd {
                let due = Some(at + ASK_MS * NS_IN_MS);
                self.put(TAKE, Kind::Take, px, qty, due, sig_ms, ids, out);
            }
        }
        if entry_over && self.filled <= self.sold {
            for i in TAKE..SLOTS {
                self.cancel(i, at, sig_ms, out);
            }
        }
    }

    /// The coins that nothing reserves go out.
    fn close(&mut self, why: Exit, at: Ns, sig_ms: i64, ids: &mut Ids, out: &mut Out) {
        let reserved: Qty = self.slots.iter().skip(TAKE).map(Slot::reserved).sum();
        let entry = self.slot(ENTRY);
        // the stop crossed before the news of the fill: the close goes for the whole order
        let guess = why == Exit::Stop && self.filled == 0 && !self.guessed && entry.reserved() > 0;
        let qty = if guess {
            entry.qty
        } else {
            self.filled - self.sold - reserved
        };
        if qty <= 0 {
            return;
        }
        let standing = self
            .slots
            .iter()
            .any(|s| s.kind == Kind::StopLimit && s.reserved() > 0);
        let Some(free) = (TAKE + 1..SLOTS).find(|&i| self.slot(i).reserved() == 0) else {
            self.retry = Some(at + AGAIN_MS * NS_IN_MS);
            return;
        };
        self.guessed |= guess;
        if why == Exit::Stop && !self.limit_spent && !standing {
            let base = if self.first_px > 0 {
                self.first_px
            } else {
                self.plan.px
            };
            let px = stop_order_px(self.plan.side, base, self.plan.stop, self.plan.rules.tick);
            let due = Some(ns(sig_ms + STOP_WAIT_MS));
            self.put(free, Kind::StopLimit, px, qty, due, sig_ms, ids, out);
        } else {
            let due = Some(at + ASK_MS * NS_IN_MS);
            self.put(free, Kind::Market, 0, qty, due, sig_ms, ids, out);
        }
    }
}

#[cfg(test)]
mod tests;
