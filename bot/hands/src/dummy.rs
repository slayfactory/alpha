//! Dummies (TK-1129, `kb/task/TK-1129/dummies.md`): an order made not to fill (it can: 36 of 6 020 at 3 % away), sent at a stick the bot does not trade, to read
//! the exchange's wait between receipt and match for nothing. A `LIMIT IOC` of the smallest size, 3 % from the last print on
//! the side that cannot match, by the order connection that is not the entry's. Built and sent after every act of the core has
//! left; it is in no ledger, no brake and no row of a lot. With no `dummies` setting none of this is there.

use alpha_bot::types::{Coin, Ns, Px, Qty, Side, Usd, E8, NS_IN_MS};
use alpha_bot_net::clock::now_ns;
use alpha_bot_wire::DummyWord;

use crate::crowd::Crowd;
use crate::link::{Link, Maker};
use crate::pulse::Pulse;
use crate::{Desk, Hands, Tick, Told, Trouble};

/// The most the setting may ask for in a UTC day.
pub const CEILING: u32 = 300;
/// How far from the last print, per cent.
const FAR_PCT: i128 = 3;
/// The smallest a dummy is, if the coin asks for no more.
const LEAST_USD: Usd = 5 * E8;
/// No dummy this long after a real order of the coin.
const AFTER_REAL_NS: Ns = 1_000 * NS_IN_MS;
/// One a coin in this long.
const EVERY_NS: Ns = 10_000 * NS_IN_MS;
/// A dummy that ended with nothing is kept this long, one that filled or whose end is not known for [`EVERY_NS`]: its coin is named to the guard, and the
/// account's word of a position there is the dummy's.
const HIDE_NS: Ns = 2_000 * NS_IN_MS;
/// A dummy with no word this long is written down as it is.
const WAIT_NS: Ns = 3_000 * NS_IN_MS;
/// The most one may cost: beside `max_out_usd` 420 it stays under the guard's 505 $.
const MOST_USD: Usd = 25 * E8;
/// Half of the exchange's 300 orders in 10 s and of its 1 200 in a minute.
const HALF_TEN_S: u32 = 150;
const HALF_MINUTE: u32 = 600;
/// Dummies whose end is not yet known, at once.
const PENDING: usize = 32;
const DAY_NS: Ns = 86_400_000 * NS_IN_MS;

/// What asked for the dummy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// A 3 - 5 % stick, which is only ever written down.
    Stick,
    /// A stick that turned back and got no entry of ours.
    Bounce,
    /// A crowd of the coin's prints ([`crate::crowd`]).
    Crowd,
}

/// One line of the record of dummies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    pub coin: Coin,
    /// The position the dummy would open.
    pub side: Side,
    pub moment: Moment,
    /// Why none was sent; empty = it was.
    pub why: &'static str,
    /// The signal print's stamp, ms.
    pub sig_ms: i64,
    /// Our clock just before the write.
    pub sent_ns: Ns,
    /// The exchange's clock less ours, as the order was stamped.
    pub offset_ns: i64,
    /// The order's stamp at the exchange, ms: by the answer and by the account's stream (0 = neither told it).
    pub ack_ms: i64,
    pub stream_ms: i64,
    /// Our clock when the answer came.
    pub answer_ns: Ns,
    /// The order connection it went by.
    pub conn: u8,
    /// `expired`, `filled`, `refused` or `unanswered`; empty for one not sent.
    pub status: &'static str,
    /// The exchange's code of a refusal.
    pub code: i32,
    /// The coin's prints of the 10 ms before, joined as [`crate::crowd`] counts them; `None` with no `crowd_dummies`: no column.
    pub aggs_10ms: Option<u32>,
}

impl Shot {
    /// One nothing has happened to yet.
    pub(crate) fn new(
        coin: Coin,
        side: Side,
        moment: Moment,
        sig_ms: i64,
        aggs_10ms: Option<u32>,
    ) -> Shot {
        Shot {
            coin,
            side,
            moment,
            why: "",
            sig_ms,
            sent_ns: 0,
            offset_ns: 0,
            ack_ms: 0,
            stream_ms: 0,
            answer_ns: 0,
            conn: 0,
            status: "",
            code: 0,
            aggs_10ms,
        }
    }
}

#[derive(Clone, Copy)]
struct Pending {
    n: u32,
    shot: Shot,
    sent: Ns,
    answered: bool,
    over: bool,
    written: bool,
    filled: Qty,
    /// Of `filled`, how much the sale has been sent for.
    sold: Qty,
}

pub(crate) struct Dummies {
    most: u32,
    /// The UTC day of `used`; `None` until the first moment.
    day: Option<i64>,
    used: u32,
    /// Shut until a person starts the program again.
    pub(crate) off: bool,
    /// Refusals in a row.
    refusals: u8,
    n: u32,
    pending: [Option<Pending>; PENDING],
    /// By coin: the last dummy and the last real order, monotonic.
    last_dummy: Vec<Ns>,
    last_real: Vec<Ns>,
    offset_ns: i64,
    /// The guard is told of the coin before the order is written.
    pub(crate) name_now: bool,
    /// The setting `crowd_dummies`.
    pub(crate) crowd: Option<Crowd>,
}

const NEVER: Ns = Ns::MIN / 2;

fn mark(at: &mut Vec<Ns>, coin: Coin, now: Ns) {
    let i = usize::from(coin.0);
    if i >= at.len() {
        at.resize(i + 1, NEVER);
    }
    if let Some(to) = at.get_mut(i) {
        *to = now;
    }
}

fn since(at: &[Ns], coin: Coin, now: Ns) -> Ns {
    now.saturating_sub(at.get(usize::from(coin.0)).copied().unwrap_or(NEVER))
}

impl Dummies {
    /// No dummy of this coin in the crowd dummies' minute.
    pub(crate) fn coin_free(&self, coin: Coin, now: Ns) -> bool {
        since(&self.last_dummy, coin, now) >= crate::crowd::COIN_NS
    }

    /// Shut until a person starts the program again: a trigger dummy has filled.
    pub(crate) fn shut(&mut self) {
        self.off = true;
    }

    pub(crate) fn real(&mut self, coin: Coin, now: Ns) {
        mark(&mut self.last_real, coin, now);
    }

    /// The coins of the dummies in the air: named to the guard, which sells a position of a coin nobody named.
    pub(crate) fn coins(&self) -> impl Iterator<Item = Coin> + '_ {
        self.pending.iter().flatten().map(|p| p.shot.coin)
    }

    /// The dummy an account's word of a position here can be about: one whose end is not known, or one that has filled.
    pub(crate) fn behind(&self, coin: Coin, side: Side) -> Option<u32> {
        let mut all = self.pending.iter().flatten();
        let here = |p: &&Pending| p.shot.coin == coin && p.shot.side == side;
        all.find(|p| here(p) && (!p.over || p.filled > 0))
            .map(|p| p.n)
    }

    fn slot(&mut self, n: u32) -> Option<&mut Pending> {
        self.pending.iter_mut().flatten().find(|p| p.n == n)
    }
}

/// Price and size of a dummy of the position `side`: 3 % from `last` away from the market, on a tick, and the smallest size
/// of at least 5 $ and the coin's own least, on a step.
fn price_and_size(side: Side, last: Px, tick: Px, step: Qty, min_usd: Usd) -> Option<(Px, Qty)> {
    if last <= 0 || tick <= 0 || step <= 0 {
        return None;
    }
    let tick = i128::from(tick);
    let up = |v: i128, to: i128| (v + to - 1) / to * to;
    let px = match side {
        Side::Short => up((i128::from(last) * (100 + FAR_PCT) + 99) / 100, tick),
        Side::Long => i128::from(last) * (100 - FAR_PCT) / 100 / tick * tick,
    };
    let low = px.min(i128::from(last));
    if low <= 0 {
        return None;
    }
    let usd = i128::from(LEAST_USD.max(min_usd));
    let coins = (usd * i128::from(E8) + low - 1) / low;
    let qty = up(coins, i128::from(step));
    if qty * px.max(i128::from(last)) / i128::from(E8) > i128::from(MOST_USD) {
        return None;
    }
    Some((Px::try_from(px).ok()?, Qty::try_from(qty).ok()?))
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// The exchange's word about a dummy or the sale of one.
    pub(crate) fn dummy_heard(&mut self, word: DummyWord) {
        let Some(d) = self.dummy.as_deref_mut() else {
            return;
        };
        let (mut alarm, mut mark_ms) = (None, 0);
        match word {
            DummyWord::Reply {
                n,
                code,
                stamp_ms,
                filled,
            } => {
                let refusals = &mut d.refusals;
                *refusals = if code == 0 {
                    0
                } else {
                    refusals.saturating_add(1)
                };
                let two = *refusals >= 2 && !d.off;
                d.off |= two;
                if let Some(p) = d.slot(n) {
                    // a refusal can be a 5xx, which says nothing of the order: its end is the stream's to tell
                    (p.answered, p.over) = (true, p.over || code == 0);
                    p.shot.answer_ns = now_ns();
                    p.shot.ack_ms = stamp_ms;
                    p.shot.code = code;
                    if code != 0 {
                        p.shot.status = "refused";
                    } else if filled == 0 && p.filled == 0 {
                        p.shot.status = "expired";
                    }
                    if two {
                        alarm = Some(Trouble::DummiesOff(p.shot.coin));
                    }
                }
                self.dummy_filled(n, filled, stamp_ms);
            }
            DummyWord::Event {
                n,
                stamp_ms,
                filled,
                over,
            } => {
                if let Some(p) = d.slot(n) {
                    p.over |= over;
                    if over || p.shot.stream_ms == 0 {
                        p.shot.stream_ms = stamp_ms;
                    }
                }
                self.dummy_filled(n, filled, stamp_ms);
            }
            // the sale is a trade of ours: the next start must not take it for a stranger's
            DummyWord::Sale { stamp_ms, .. } => mark_ms = stamp_ms,
            DummyWord::SaleRefused { n, .. } => {
                alarm = d.slot(n).map(|p| Trouble::DummyStuck(p.shot.coin));
            }
        }
        if mark_ms > self.mark_ms {
            self.mark_ms = mark_ms;
            self.dirty = true;
        }
        if let Some(what) = alarm {
            self.tell(Told::Alarm(what));
        }
    }

    /// `cum` coins of dummy `n` have filled: they are to be sold, and no more are sent - after a crowd one, no more crowd ones
    /// until the next UTC day.
    pub(crate) fn dummy_filled(&mut self, n: u32, cum: Qty, stamp_ms: i64) {
        let Some(d) = self.dummy.as_deref_mut() else {
            return;
        };
        let Some(p) = d.slot(n).filter(|p| cum > p.filled) else {
            return;
        };
        let first = p.filled == 0;
        p.filled = cum;
        p.shot.status = "filled";
        let coin = p.shot.coin;
        if p.shot.moment == Moment::Crowd {
            if let Some(c) = d.crowd.as_mut() {
                c.has_filled();
            }
        } else {
            d.off = true;
            if let Some(t) = self.trigger.as_deref_mut() {
                t.off = true;
            }
        }
        self.mark_ms = self.mark_ms.max(stamp_ms);
        self.dirty = true;
        if first {
            self.tell(Told::Alarm(Trouble::DummyFilled(coin)));
        }
    }
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// The setting `dummies`: at most `most` a UTC day, `used` of which an earlier start of this day has sent. `most` 0 = none.
    pub fn dummies(&mut self, most: u32, used: u32) {
        if most > 0 {
            self.dummies_made(most, used);
        } else {
            self.desk.dummy = None;
        }
    }

    pub(crate) fn dummies_made(&mut self, most: u32, used: u32) {
        let coins = self.desk.coins.len();
        self.desk.dummy = Some(Box::new(Dummies {
            most: most.min(CEILING),
            day: None,
            used,
            off: false,
            refusals: 0,
            n: 0,
            pending: [None; PENDING],
            last_dummy: vec![NEVER; coins],
            last_real: vec![NEVER; coins],
            offset_ns: 0,
            name_now: false,
            crowd: None,
        }));
    }

    pub fn has_dummies(&self) -> bool {
        self.desk.dummy.is_some()
    }

    /// The exchange's clock less ours, for the record of dummies.
    pub fn dummy_offset(&mut self, offset_ns: i64) {
        self.desk.own.offset_ns = offset_ns;
        if let Some(d) = self.desk.dummy.as_deref_mut() {
            d.offset_ns = offset_ns;
        }
        if let Some(t) = self.desk.trigger.as_deref_mut() {
            t.offset(offset_ns);
        }
    }

    /// A stick, or a bounce with no entry of ours, on the lot's side `lot`: a dummy if all allows. `view` = the coin's last
    /// print and least order, or why the core has none for it. Called after every act of the core has left.
    pub fn dummy(
        &mut self,
        coin: Coin,
        lot: Side,
        moment: Moment,
        sig_ms: i64,
        view: Result<(Px, Usd), &'static str>,
        now: Tick,
    ) {
        let Some(d) = self.desk.dummy.as_deref() else {
            return;
        };
        // `crowd_dummies` alone: a stick sends and writes nothing
        if d.most == 0 {
            return;
        }
        let aggs = d.crowd.as_ref().map(|c| c.count(coin));
        // a falling stick (the core's long) is sold above, a rising one bought below
        let shot = Shot::new(coin, lot.other(), moment, sig_ms, aggs);
        self.take(shot, view, now);
    }

    /// Sends `shot` if all allows, else writes down why not.
    pub(crate) fn take(
        &mut self,
        mut shot: Shot,
        view: Result<(Px, Usd), &'static str>,
        now: Tick,
    ) {
        if let Err(why) = self.shoot(&mut shot, view, now) {
            shot.why = why;
            self.desk.tell(Told::Dummy(shot));
        }
    }

    fn shoot(
        &mut self,
        shot: &mut Shot,
        view: Result<(Px, Usd), &'static str>,
        now: Tick,
    ) -> Result<(), &'static str> {
        let (coin, side) = (shot.coin, shot.side);
        // a crowd one's caps and paces are asked before it is made ([`crate::crowd`])
        let stick = shot.moment != Moment::Crowd;
        let open = self.open_for_entries(now) && self.desk.tradable(coin);
        let entry = self.route(false, now.mono);
        let now_ms = self.desk.exchange_ms(now);
        let skew_ns = self.desk.skew.ms().saturating_mul(NS_IN_MS);
        let held = self.desk.ledger.open().any(|r| r.coin == coin)
            || self
                .desk
                .ledger
                .holdings()
                .any(|h| h.coin == coin && h.qty > 0);
        let under = self.desk.limits.under(now_ms, HALF_TEN_S, HALF_MINUTE);
        let Some(d) = self.desk.dummy.as_deref_mut() else {
            return Err("off");
        };
        let today = now.at.div_euclid(DAY_NS);
        if d.day.replace(today).is_some_and(|day| day != today) {
            d.used = 0;
        }
        if d.off {
            return Err("off");
        }
        if stick && d.used >= d.most {
            return Err("day cap");
        }
        let (last, min_usd) = view?;
        if held {
            return Err("lot");
        }
        if since(&d.last_real, coin, now.mono) < AFTER_REAL_NS {
            return Err("real order");
        }
        if stick && since(&d.last_dummy, coin, now.mono) < EVERY_NS {
            return Err("coin pace");
        }
        if !open {
            return Err("entries shut");
        }
        if !under {
            return Err("order limit");
        }
        let other = entry.map(|i| 1 - i).filter(|&i| {
            self.links.get(i).is_some_and(Option::is_some)
                && self
                    .desk
                    .seats
                    .get(i)
                    .is_some_and(|s| s.ready && !s.suspect(now.mono))
        });
        let other = other.ok_or("no second connection")?;
        let c = self.desk.coins.get(coin).copied().ok_or("no contract")?;
        let (px, qty) =
            price_and_size(side, last, c.tick, c.step, min_usd).ok_or("no price or too big")?;
        let free = d.pending.iter().position(Option::is_none);
        let free = free.ok_or("too many unanswered")?;
        let n = d.n.wrapping_add(1);
        let ms = u64::try_from(now_ms).unwrap_or(0);
        self.desk
            .writer
            .dummy(n, &c, side, Some(px), qty, ms, &mut self.desk.out)
            .map_err(|_| "cannot be written")?;
        shot.offset_ns = d.offset_ns.saturating_add(skew_ns);
        shot.conn = u8::try_from(other).unwrap_or(0);
        shot.status = "unanswered";
        if let Some(to) = d.pending.get_mut(free) {
            *to = Some(Pending {
                n,
                shot: *shot,
                sent: now.mono,
                answered: false,
                over: false,
                written: false,
                filled: 0,
                sold: 0,
            });
        }
        d.n = n;
        // the guard hears of the coin before a position of it can be
        d.name_now = true;
        self.desk.beat(now.mono);
        let sent_ns = now_ns();
        let link = self.links.get_mut(other).and_then(Option::as_mut);
        let done = link.is_some_and(|l| l.send(&self.desk.out).is_ok());
        let d = self.desk.dummy.as_deref_mut().ok_or("off")?;
        if !done {
            if let Some(to) = d.pending.get_mut(free) {
                *to = None;
            }
            self.drop_seat(other, now);
            return Err("write failed");
        }
        shot.sent_ns = sent_ns;
        if let Some(p) = d.slot(n) {
            p.shot.sent_ns = sent_ns;
        }
        // a crowd one is not in the sticks' count or pace: a stick's own goes first
        if stick {
            d.used += 1;
            mark(&mut d.last_dummy, coin, now.mono);
        } else if let Some(c) = d.crowd.as_mut() {
            c.sent(coin, now);
        }
        // not in the seat's waiting: an order the exchange holds over STUCK_NS would make the connection suspect, and a real entry
        // would find none
        self.desk.limits.count_one(now_ms);
        Ok(())
    }

    /// Sells what has filled, writes down what is over.
    pub(crate) fn dummy_turn(&mut self, now: Tick) {
        for i in 0..PENDING {
            let Some(d) = self.desk.dummy.as_deref() else {
                return;
            };
            let Some(p) = d.pending.get(i).copied().flatten() else {
                continue;
            };
            let mut sold = p.sold;
            if p.filled > p.sold && self.sell_dummy(&p, now) {
                sold = p.filled;
            }
            let age = now.mono.saturating_sub(p.sent);
            let write = !p.written && (p.answered && p.over || age >= WAIT_NS);
            if write {
                self.desk.tell(Told::Dummy(p.shot));
            }
            let written = p.written || write;
            // one that filled hides as long as one whose end is not known: the account's word of it may come late
            let kept = if p.over && p.filled == 0 {
                HIDE_NS
            } else {
                EVERY_NS
            };
            let free = written && p.filled <= sold && age >= kept;
            if let Some(to) = self
                .desk
                .dummy
                .as_deref_mut()
                .and_then(|d| d.pending.get_mut(i))
            {
                *to = (!free).then_some(Pending { sold, written, ..p });
            }
        }
    }

    /// The market sale of what dummy `p` filled and has not been sold; `false` = no road, tried again at the next turn.
    fn sell_dummy(&mut self, p: &Pending, now: Tick) -> bool {
        let Some(i) = self.route(true, now.mono) else {
            return false;
        };
        let Some(c) = self.desk.coins.get(p.shot.coin).copied() else {
            return false;
        };
        let now_ms = self.desk.exchange_ms(now);
        let ms = u64::try_from(now_ms).unwrap_or(0);
        let (side, qty) = (p.shot.side, p.filled.saturating_sub(p.sold));
        let written = self
            .desk
            .writer
            .dummy(p.n, &c, side, None, qty, ms, &mut self.desk.out);
        if written.is_err() {
            self.desk
                .tell(Told::Alarm(Trouble::DummyStuck(p.shot.coin)));
            // it cannot be written at all: the guard and the account's lists are left with it
            return true;
        }
        let link = self.links.get_mut(i).and_then(Option::as_mut);
        if link.is_none_or(|l| l.send(&self.desk.out).is_err()) {
            self.drop_seat(i, now);
            return false;
        }
        if let Some(seat) = self.desk.seats.get_mut(i) {
            seat.waits(b'e', p.n, now.mono);
        }
        self.desk.limits.count_one(now_ms);
        true
    }
}
