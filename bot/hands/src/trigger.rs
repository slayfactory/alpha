//! Trigger dummies (TK-1129, `kb/task/TK-1129/dummies.md`): a conditional `STOP` with a limit that cannot fill, sent when a coin
//! falls (rises) [`BLOW_PCT`] % inside the blow window, to read how long the exchange takes from the touching print to the
//! order it makes of the stop. The trigger is [`TRIG_PCT`] % back from the furthest print, the limit [`FAR_PCT`] % beyond that
//! print, `IOC`: when it triggers there is nothing at its price and it expires. The position it names is the side of the lot
//! the bot would take. It is in no ledger, no brake and no row. With no `trigger_dummies` setting none of this is there.

use alpha_bot::types::{Coin, Ns, Px, Qty, Side, Usd, E8, NS_IN_MS};
use alpha_bot_net::clock::now_ns;
use alpha_bot_wire::recover::{self, TriggerDummy};
use alpha_bot_wire::{AlgoState, ClientId, TrigWord};

use crate::link::{Link, Maker};
use crate::pulse::Pulse;
use crate::{Desk, Hands, Tick, Told, Trouble};

/// The most the setting may ask for in a UTC day.
pub const CEILING: u32 = 200;
/// The move inside the blow window that sends one, per cent.
pub const BLOW_PCT: i64 = 4;
/// The trigger: this far back from the furthest print, per cent.
const TRIG_PCT: i128 = 2;
/// The limit: this far beyond the furthest print, per cent.
const FAR_PCT: i128 = 3;
/// A trigger must be this many ticks beyond the last print.
const ROOM_TICKS: i128 = 2;
const LEAST_USD: Usd = 5 * E8;
const MOST_USD: Usd = 25 * E8;
/// One a coin in this long, and no trigger this long after a real order of it.
const EVERY_NS: Ns = 60_000 * NS_IN_MS;
const AFTER_REAL_NS: Ns = 1_000 * NS_IN_MS;
/// Not triggered by then: cancelled.
const CANCEL_NS: Ns = 2_000 * NS_IN_MS;
/// Cancels of one at most: at 2, 4, 6, 8 and 10 s.
const CANCELS: u8 = 5;
/// One whose end is not known by then is written down as it is: 10 s past the cancel.
const WAIT_NS: Ns = CANCEL_NS + 10_000 * NS_IN_MS;
/// One whose end is known is kept this long: its coin is named to the guard.
const HIDE_NS: Ns = 2_000 * NS_IN_MS;
const HALF_TEN_S: u32 = 150;
const HALF_MINUTE: u32 = 600;
/// Alive at once, over all coins; one alive a coin.
const PENDING: usize = 8;
const DAY_NS: Ns = 86_400_000 * NS_IN_MS;
/// The numbers of trigger dummies start here: a sale's reply names its number, and the ordinary dummies count from 1.
pub const FIRST: u32 = 1 << 24;
/// The exchange's «would immediately trigger»: the print moved past it on the way. It is no fault of ours.
const AT_ONCE: i32 = -2021;
/// «The client id is used»: the lane's second try of one whose first had no answer and was taken.
const TWICE: i32 = -4116;
/// One that filled hides as long as this: the account's word of it may come late.
const HIDE_FILLED_NS: Ns = 10_000 * NS_IN_MS;

/// Is `key` of the lane's a trigger dummy's? Its number (the countdowns and the time's question have their high bits).
pub(crate) fn is_key(key: u32) -> bool {
    (FIRST..crate::own::KEY).contains(&key)
}

/// A coin that has moved [`BLOW_PCT`] % inside the blow window.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    /// The side of the lot the move offers: [`Side::Long`] = the price fell.
    pub side: Side,
    pub reference: Px,
    /// The furthest print so far.
    pub extreme: Px,
    pub last: Px,
    pub min_usd: Usd,
}

/// One line of the record of trigger dummies. Times `*_ms` are the exchange's, `*_ns` ours (`offset_ns` between them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrigShot {
    pub coin: u16,
    /// 0 = the lot side long (a fall), 1 = short.
    pub short: bool,
    /// The move from the reference to the furthest print when it was sent, bps.
    pub blow_bps: i64,
    /// Why none was sent; empty = it was.
    pub why: &'static str,
    /// `sent` at the send, then `expired`, `filled`, `refused`, `canceled`, `rejected`, `unanswered`.
    pub status: &'static str,
    /// The print that made it, ms.
    pub sig_ms: i64,
    pub sent_ns: Ns,
    pub offset_ns: i64,
    pub trigger: Px,
    pub limit: Px,
    pub qty: Qty,
    /// When the answer to the placing came (the lane tells no stamp of the exchange's).
    pub reply_ns: Ns,
    /// `ALGO_UPDATE` `NEW` and `TRIGGERED`.
    pub new_ms: i64,
    pub new_ns: Ns,
    pub triggered_ms: i64,
    pub triggered_ns: Ns,
    /// The first event of the order it became (its stamp in the matching engine), and its `EXPIRED`.
    pub order_ms: i64,
    pub expired_ms: i64,
    pub expired_ns: Ns,
    /// The exchange's code of a refusal; of the cancel's.
    pub code: i32,
    pub cancel_code: i32,
}

#[derive(Clone, Copy)]
struct Pending {
    n: u32,
    shot: TrigShot,
    sent: Ns,
    triggered: bool,
    /// Cancels sent: one without an answer, or refused, is sent again [`CANCEL_NS`] later.
    cancels: u8,
    /// A real order of the coin, or a foreign position: cancel it now.
    cancel_now: bool,
    /// Its end is known, since when.
    over: Option<Ns>,
    written: bool,
    filled: Qty,
    sold: Qty,
}

impl Pending {
    fn side(&self) -> Side {
        if self.shot.short {
            Side::Short
        } else {
            Side::Long
        }
    }

    fn coin(&self) -> Coin {
        Coin(self.shot.coin)
    }

    fn end(&mut self, status: &'static str, now: Ns) {
        if self.over.is_none() {
            self.shot.status = status;
            self.over = Some(now);
        }
    }
}

pub(crate) struct Triggers {
    most: u32,
    day: Option<i64>,
    used: u32,
    /// Shut until a person starts the program again.
    pub(crate) off: bool,
    refusals: u8,
    n: u32,
    pending: [Option<Pending>; PENDING],
    /// By coin: the last try and the last real order, monotonic.
    last_try: Vec<Ns>,
    last_real: Vec<Ns>,
    offset_ns: i64,
    pub(crate) name_now: bool,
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

impl Triggers {
    pub(crate) fn real(&mut self, coin: Coin, sent: bool, now: Ns) {
        mark(&mut self.last_real, coin, now);
        if sent {
            for p in self.pending.iter_mut().flatten() {
                p.cancel_now |= p.coin() == coin && p.over.is_none();
            }
        }
    }

    /// The coins of the triggers in the air: named to the guard.
    pub(crate) fn coins(&self) -> impl Iterator<Item = Coin> + '_ {
        self.pending.iter().flatten().map(Pending::coin)
    }

    pub(crate) fn offset(&mut self, ns: i64) {
        self.offset_ns = ns;
    }

    /// The trigger a position of `coin` and `side` is the doing of: one that has filled, or has triggered and is not known over.
    pub(crate) fn mine(&self, coin: Coin, side: Side) -> Option<u32> {
        let mut all = self.pending.iter().flatten();
        all.find(|p| {
            p.coin() == coin
                && p.side() == side
                && (p.filled > 0 || p.triggered && p.over.is_none())
        })
        .map(|p| p.n)
    }

    /// A position of `coin` and `side` that is nobody's of ours while a trigger that has not triggered is alive there: someone
    /// else's lot. The trigger dummies are off, and this one is cancelled.
    pub(crate) fn foreign(&mut self, coin: Coin, side: Side) -> bool {
        let mut any = false;
        for p in self.pending.iter_mut().flatten() {
            if p.coin() == coin && p.side() == side && p.over.is_none() && !p.triggered {
                p.cancel_now = true;
                any = true;
            }
        }
        let first = any && !self.off;
        self.off |= any;
        first
    }

    fn slot(&mut self, n: u32) -> Option<&mut Pending> {
        self.pending.iter_mut().flatten().find(|p| p.n == n)
    }
}

fn round_down(v: i128, to: i128) -> i128 {
    v / to * to
}

fn round_up(v: i128, to: i128) -> i128 {
    (v + to - 1) / to * to
}

/// `(trigger, limit)` of the lot side `side`, or why there is none.
fn prices(side: Side, last: Px, extreme: Px, tick: Px) -> Result<(Px, Px), &'static str> {
    let (last, extreme, tick) = (i128::from(last), i128::from(extreme), i128::from(tick));
    if last <= 0 || extreme <= 0 || tick <= 0 {
        return Err("no price or too big");
    }
    let (trigger, limit, room) = match side {
        Side::Long => {
            let trigger = round_up((extreme * (100 + TRIG_PCT) + 99) / 100, tick);
            let limit = round_down(extreme * (100 - FAR_PCT) / 100, tick);
            (trigger, limit, trigger >= last + ROOM_TICKS * tick)
        }
        Side::Short => {
            let trigger = round_down(extreme * (100 - TRIG_PCT) / 100, tick);
            let limit = round_up((extreme * (100 + FAR_PCT) + 99) / 100, tick);
            (trigger, limit, trigger <= last - ROOM_TICKS * tick)
        }
    };
    if !room {
        return Err("trigger too near");
    }
    if trigger <= 0 || limit <= 0 {
        return Err("no price or too big");
    }
    let to = |v: i128| Px::try_from(v).map_err(|_| "no price or too big");
    Ok((to(trigger)?, to(limit)?))
}

/// The smallest size of at least 5 $ and the coin's own least at the lowest of the prices, at most 25 $ at the highest.
fn size(prices: [Px; 3], step: Qty, min_usd: Usd) -> Option<Qty> {
    let low = i128::from(prices.into_iter().min()?);
    let high = i128::from(prices.into_iter().max()?);
    if low <= 0 || step <= 0 {
        return None;
    }
    let usd = i128::from(LEAST_USD.max(min_usd));
    let qty = round_up((usd * i128::from(E8) + low - 1) / low, i128::from(step));
    if qty * high / i128::from(E8) > i128::from(MOST_USD) {
        return None;
    }
    Qty::try_from(qty).ok()
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// The exchange's word about a trigger dummy.
    pub(crate) fn trigger_heard(&mut self, word: TrigWord) {
        let at = self.turn_at;
        let Some(t) = self.trigger.as_deref_mut() else {
            return;
        };
        let heard = now_ns();
        match word {
            TrigWord::Algo { n, state, stamp_ms } => {
                if let Some(p) = t.slot(n) {
                    match state {
                        AlgoState::New => {
                            (p.shot.new_ms, p.shot.new_ns) = (stamp_ms, heard);
                        }
                        AlgoState::Triggering | AlgoState::Triggered => {
                            p.triggered = true;
                            if p.shot.triggered_ms == 0 || state == AlgoState::Triggered {
                                (p.shot.triggered_ms, p.shot.triggered_ns) = (stamp_ms, heard);
                            }
                        }
                        AlgoState::Canceled if !p.triggered => p.end("canceled", at),
                        AlgoState::Expired if !p.triggered => p.end("expired by the exchange", at),
                        AlgoState::Rejected => p.end("rejected", at),
                        // the order it became tells the end
                        AlgoState::Canceled | AlgoState::Expired | AlgoState::Finished => {}
                    }
                }
            }
            TrigWord::Order {
                n,
                stamp_ms,
                filled,
                over,
                expired,
            } => {
                if let Some(p) = t.slot(n) {
                    p.triggered = true;
                    if p.shot.order_ms == 0 {
                        p.shot.order_ms = stamp_ms;
                    }
                    if expired {
                        (p.shot.expired_ms, p.shot.expired_ns) = (stamp_ms, heard);
                    }
                    if over {
                        p.end(if filled > 0 { "filled" } else { "expired" }, at);
                    }
                }
                self.trigger_filled(n, filled, stamp_ms);
            }
        }
    }

    /// The exchange's answer to a trigger dummy's `POST` or `DELETE` on the lane; `status` 0 = none came, a 5xx
    /// says nothing of the order: the stream tells, and the cancel goes all the same.
    pub(crate) fn trigger_answered(&mut self, n: u32, post: bool, status: u16, code: i64) {
        let at = self.turn_at;
        let code = i32::try_from(code).unwrap_or(0);
        let Some(t) = self.trigger.as_deref_mut() else {
            return;
        };
        if status == 0 || status >= 500 {
            return;
        }
        let taken = status == 200 || post && code == TWICE;
        if post {
            if taken {
                t.refusals = 0;
            } else if code != AT_ONCE {
                t.refusals = t.refusals.saturating_add(1);
            }
        }
        let two = t.refusals >= 2 && !t.off;
        t.off |= two;
        let Some(p) = t.slot(n) else {
            return;
        };
        let coin = p.coin();
        if post {
            p.shot.reply_ns = now_ns();
            if !taken {
                p.shot.code = code;
                p.end("refused", at);
            }
        } else {
            p.shot.cancel_code = if taken { 0 } else { code };
            // a cancel of one that has triggered is refused: its order tells the end
            if taken && !p.triggered {
                p.end("canceled", at);
            }
        }
        if two {
            self.tell(Told::Alarm(Trouble::DummiesOff(coin)));
        }
    }

    /// `cum` coins of trigger `n` have filled: they are to be sold, and no more dummies of either kind are sent.
    pub(crate) fn trigger_filled(&mut self, n: u32, cum: Qty, stamp_ms: i64) {
        let Some(t) = self.trigger.as_deref_mut() else {
            return;
        };
        let Some(p) = t.slot(n).filter(|p| cum > p.filled) else {
            return;
        };
        let first = p.filled == 0;
        p.filled = cum;
        p.shot.status = "filled";
        let coin = p.coin();
        t.off = true;
        if let Some(d) = self.dummy.as_deref_mut() {
            d.shut();
        }
        self.mark_ms = self.mark_ms.max(stamp_ms);
        self.dirty = true;
        if first {
            self.tell(Told::Alarm(Trouble::DummyFilled(coin)));
        }
    }

    /// The sale of what a trigger filled was refused.
    pub(crate) fn trigger_sale_refused(&mut self, n: u32) {
        let coin = self
            .trigger
            .as_deref_mut()
            .and_then(|t| t.slot(n).map(|p| p.coin()));
        if let Some(coin) = coin {
            self.tell(Told::Alarm(Trouble::DummyStuck(coin)));
        }
    }
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// The setting `trigger_dummies`: at most `most` a UTC day, `used` of which an earlier start of this day sent. 0 = none.
    pub fn trigger_dummies(&mut self, most: u32, used: u32) {
        let coins = self.desk.coins.len();
        self.desk.trigger = (most > 0).then(|| {
            Box::new(Triggers {
                most: most.min(CEILING),
                day: None,
                used,
                off: false,
                refusals: 0,
                n: FIRST,
                pending: [None; PENDING],
                last_try: vec![NEVER; coins],
                last_real: vec![NEVER; coins],
                offset_ns: 0,
                name_now: false,
            })
        });
    }

    /// May a move of `coin` be looked at: the setting is there and the coin had none tried for a minute.
    pub fn trigger_due(&self, coin: Coin, now: Tick) -> bool {
        self.desk
            .trigger
            .as_deref()
            .is_some_and(|t| since(&t.last_try, coin, now.mono) >= EVERY_NS)
    }

    /// A coin that has moved: a trigger dummy if all allows. Called after every act of the core has left.
    pub fn trigger(&mut self, coin: Coin, fall: Fall, sig_ms: i64, now: Tick) {
        let Some(t) = self.desk.trigger.as_deref_mut() else {
            return;
        };
        mark(&mut t.last_try, coin, now.mono);
        let far = (i128::from(fall.reference) - i128::from(fall.extreme)).unsigned_abs();
        let bps = far * 10_000 / u128::from(fall.reference.unsigned_abs().max(1));
        let mut shot = TrigShot {
            coin: coin.0,
            short: fall.side == Side::Short,
            blow_bps: i64::try_from(bps).unwrap_or(0),
            sig_ms,
            status: "",
            ..TrigShot::default()
        };
        if let Err(why) = self.shoot_trigger(&mut shot, fall, now) {
            shot.why = why;
        }
        self.desk.tell(Told::Trigger(shot));
    }

    fn shoot_trigger(
        &mut self,
        shot: &mut TrigShot,
        fall: Fall,
        now: Tick,
    ) -> Result<(), &'static str> {
        let (coin, side) = (Coin(shot.coin), fall.side);
        let open = self.open_for_entries(now) && self.desk.tradable(coin);
        // the exchange has asked to be left alone: the stops wait too
        let paused = now.mono < self.desk.rest_until;
        let now_ms = self.desk.exchange_ms(now);
        let skew_ns = self.desk.skew.ms().saturating_mul(NS_IN_MS);
        let ledger = &self.desk.ledger;
        let held = ledger.coins(coin, side) != 0
            || ledger.open().any(|r| r.coin == coin && r.side == side)
            || self
                .desk
                .leftovers
                .iter()
                .flatten()
                .any(|l| l.0 == coin && l.1 == side);
        let under = self.desk.limits.under(now_ms, HALF_TEN_S, HALF_MINUTE);
        let Some(t) = self.desk.trigger.as_deref_mut() else {
            return Err("off");
        };
        let today = now.at.div_euclid(DAY_NS);
        if t.day.replace(today).is_some_and(|day| day != today) {
            t.used = 0;
        }
        if t.off {
            return Err("off");
        }
        if t.used >= t.most {
            return Err("day cap");
        }
        if held {
            return Err("lot");
        }
        if since(&t.last_real, coin, now.mono) < AFTER_REAL_NS {
            return Err("real order");
        }
        if t.pending.iter().flatten().any(|p| p.coin() == coin) {
            return Err("one alive");
        }
        if !open {
            return Err("entries shut");
        }
        if !under {
            return Err("order limit");
        }
        if paused {
            return Err("paused");
        }
        let c = self.desk.coins.get(coin).copied().ok_or("no contract")?;
        let (trigger, limit) = prices(side, fall.last, fall.extreme, c.tick)?;
        let qty =
            size([fall.last, trigger, limit], c.step, fall.min_usd).ok_or("no price or too big")?;
        let free = t.pending.iter().position(Option::is_none);
        let free = free.ok_or("too many alive")?;
        let n = t.n.wrapping_add(1).max(FIRST);
        shot.offset_ns = t.offset_ns.saturating_add(skew_ns);
        shot.status = "sent";
        (shot.trigger, shot.limit, shot.qty) = (trigger, limit, qty);
        t.n = n;
        // the guard hears of the coin before a position of it can be
        t.name_now = true;
        if let Some(to) = t.pending.get_mut(free) {
            *to = Some(Pending {
                n,
                shot: *shot,
                sent: now.mono,
                triggered: false,
                cancels: 0,
                cancel_now: false,
                over: None,
                written: false,
                filled: 0,
                sold: 0,
            });
        }
        // the guard is told first, then the request goes to the lane of what rests, as the resting stop does
        self.desk.beat(now.mono);
        let id = ClientId {
            start: self.desk.writer.start(),
            n,
        };
        let order = TriggerDummy {
            symbol: &c.symbol,
            side,
            trigger,
            limit,
            qty,
            price_places: alpha_bot_wire::num::decimals(c.tick),
            qty_places: alpha_bot_wire::num::decimals(c.step),
            id,
        };
        self.desk
            .on_lane(|w, out| recover::trigger_dummy(w, &order, out));
        let sent_ns = now_ns();
        let done = self.desk.send_rest(true, n, now);
        let t = self.desk.trigger.as_deref_mut().ok_or("off")?;
        if !done {
            if let Some(to) = t.pending.get_mut(free) {
                *to = None;
            }
            return Err("lane full");
        }
        shot.sent_ns = sent_ns;
        if let Some(p) = t.slot(n) {
            p.shot.sent_ns = sent_ns;
        }
        t.used += 1;
        // an algo order counts in the order limits
        self.desk.limits.count_one(now_ms);
        Ok(())
    }

    /// Cancels what has not triggered in time, sells what has filled, writes down what is over.
    pub(crate) fn trigger_turn(&mut self, now: Tick) {
        for i in 0..PENDING {
            let Some(t) = self.desk.trigger.as_deref() else {
                return;
            };
            let Some(mut p) = t.pending.get(i).copied().flatten() else {
                continue;
            };
            if p.filled > p.sold && self.sell_trigger(&p, now) {
                p.sold = p.filled;
            }
            let age = now.mono.saturating_sub(p.sent);
            let due = CANCEL_NS * (1 + Ns::from(p.cancels));
            if !p.triggered
                && p.over.is_none()
                && p.cancels < CANCELS
                && now.mono >= self.desk.rest_until
                && (p.cancel_now || age >= due)
                && self.cancel_trigger(&p, now)
            {
                (p.cancels, p.cancel_now) = (p.cancels + 1, false);
            }
            if !p.written && (p.over.is_some() || age >= WAIT_NS) {
                if p.over.is_none() {
                    p.shot.status = "unanswered";
                }
                self.desk.tell(Told::Trigger(p.shot));
                p.written = true;
            }
            let hidden = if p.filled > 0 {
                HIDE_FILLED_NS
            } else {
                HIDE_NS
            };
            let kept = p
                .over
                .map_or(age >= WAIT_NS, |at| now.mono.saturating_sub(at) >= hidden);
            let free = p.written && p.filled <= p.sold && kept;
            let to = self.desk.trigger.as_deref_mut();
            if let Some(to) = to.and_then(|t| t.pending.get_mut(i)) {
                *to = (!free).then_some(p);
            }
        }
    }

    /// `false` = not taken now, tried again at the next turn.
    fn cancel_trigger(&mut self, p: &Pending, now: Tick) -> bool {
        let id = ClientId {
            start: self.desk.writer.start(),
            n: p.n,
        };
        self.desk
            .on_lane(|w, out| recover::cancel_trigger_dummy(w, id, out));
        self.desk.send_rest(false, p.n, now)
    }

    /// The market sale of what trigger `p` filled and has not been sold.
    fn sell_trigger(&mut self, p: &Pending, now: Tick) -> bool {
        let Some(i) = self.route(true, now.mono) else {
            return false;
        };
        let Some(c) = self.desk.coins.get(p.coin()).copied() else {
            return false;
        };
        let now_ms = self.desk.exchange_ms(now);
        let ms = u64::try_from(now_ms).unwrap_or(0);
        let qty = p.filled.saturating_sub(p.sold);
        let written = self
            .desk
            .writer
            .dummy(p.n, &c, p.side(), None, qty, ms, &mut self.desk.out);
        if written.is_err() {
            self.desk.tell(Told::Alarm(Trouble::DummyStuck(p.coin())));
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
