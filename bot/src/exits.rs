//! M6: one lot from the send to position zero (spec 9 - 11, 12, 16A.9 - .13).
//!
//! The entry and every order that closes it live in fixed slots. A closing order "reserves" its coins until the exchange has said what became
//! of them, so the coins that may still be sold are `filled - sold - reserved`: the same coins never go out twice, and coins that nothing
//! reserves go out again. After an exit is decided (stop, colour, silence) nothing else is ever opened or taken.
//!
//! **An order is dead only** by fills that add up, `Cancelled { left }`, `State { open: false }`, `Refused` (or a refusal of the send itself),
//! or, for an order the exchange has never said a good word about, `Unknown` to two questions 3 s apart, the first 1 s or more after the send
//! (an answer older than its question is a copy). A refused cancel kills nothing. Whatever stays in doubt is asked about ([`Act::Ask`]):
//! answers may be lost, doubled, late or out of order.
//!
//! **A fill heard always counts**, whatever was thought of its order: the coins are open again and get their stop and their close. A done lot
//! keeps its order numbers, so the loop keeps it until another lot needs its place. **One count an order:** the larger of the sum of its
//! fill messages and the largest total the exchange told; only its growth moves the lot, and it is never taken back. A closing slot taken by a
//! new order leaves its count behind (the last 16), so a fill told and heard afterwards is not counted again. A fill message equal to one of
//! the last 64 (order, stamp, price, coins) is not counted and the order is asked about. An entry called dead by our own reading (`Unknown`)
//! of which a fill, `Cancelled` or `State` then speaks has its coins at once, with `Alarm::Mismatch`.
//!
//! **A close goes again** without the old one's death when the exchange says it does not know it, or 3 s without a good word and the question
//! refused or unanswered: in hedge mode the exchange refuses a close over the position, so it cannot oversell (`-2022` = «ask the position»).
//! **At most 80 closing orders a minute** a lot: 20 freely, then one a second. No pause of an exit is longer than 1 s; a good answer sets every
//! pause back to zero. **A close or a cancel refused for the exchange's overload** (`-1008`) waits for no pause ([`OVERLOADED`]);
//! an entry refused never goes again.
//!
//! **The account's word** ([`Lot::on_position`]) counts only if the lot heard and sent nothing since its question was written and no order
//! is alive or in doubt. One that differs from our books is believed when two such words, asked at least 500 ms apart, say the same number:
//! coins more are closed by market, coins less are cut. The stream's word (no question) never acts: it only starts the asking. While they
//! differ it is asked again, a stop sells the larger number of a word that counts, and past a second a man is told. The exchange's stamp of
//! a position is the row's last change, not the time of asking. Coins told before the coin's first print take their price from that print.
//!
//! **The own stop** (`own_stop`, В-410; [`Lot::arm`]): with the entry leave two conditional orders at the level, a third and two thirds of
//! the coins, closing orders like any other: they reserve their coins. Until the exchange has said it took one, the lot's own sale at the
//! level stays as it was and the stop is cancelled when it goes. One that stands is waited for [`OWN_STOP_WAIT_MS`] after the print through
//! the level, then cancelled and what it frees goes by market. The third goes once the take is full; every other exit cancels both and
//! sells at once: the lot is its side's only one (16A.6), so a double sale is refused by the exchange. One the exchange drops with
//! nothing sold goes out again once, at the first news of a fill.
//!
//! **The stop stood out** (`own_stop_out`, [`Lot::stand_out`]): the two orders stand that far beyond the level, against a run and a
//! dead line. At the level the lot sells as if there were none: they reserve nothing of it and are cancelled once its own sales have
//! sold it, so one whose sale is refused or never arrives is still covered. Both sell only what is held; `-2022` is then expected.
//!
//! **The stop** (9.3, 16A.11) is armed by prints after the entry's arrival: the stamp of «accepted», else of a fill. A print through the level
//! heard before that news is kept (its ms) and judged by it.

use crate::bars::Colour;
use crate::coin::{lots, take_px, tick_down, tick_up, Rules};
use crate::size::StopShare;
use crate::types::{
    usd_of, Act, Alarm, Answer, BarEnd, Coin, Kind, Note, Ns, Order, OrderId, Out, OwnStop, Print,
    Px, Qty, Said, Side, Usd, NS_IN_MS,
};

/// The entry's life from the exchange's stamp of its answer (16A.9).
const ENTRY_LIFE_MS: i64 = 1_000;
/// The limit at the stop waits this long from its arrival (16A.12).
const STOP_WAIT_MS: i64 = 100;
/// An own stop that stands is waited for this long after the print through its level, before it is cancelled and its coins are sold; its
/// cancel is waited for as long again. In a calm market the word of an order came 3 - 10 ms after its stamp; a rush is not measured.
pub const OWN_STOP_WAIT_MS: i64 = 60;
/// An order, a cancel or a fill announced that nothing has answered is asked about; a question unanswered is asked again.
const ASK_MS: i64 = 1_000;
/// The questions about an order given up for another; the newest of those is still asked every [`ASK_MS`], so that the exchange's return is
/// heard at once.
const STALE_ASK_MS: i64 = 10_000;
/// A close without a good word this long, its question refused or unanswered, is given up and goes again.
const GIVE_UP_MS: i64 = 3_000;
/// Two `Unknown`s that kill an order never heard of are to questions this far apart.
const UNKNOWN_APART_MS: i64 = 3_000;
/// A close refused as over the position waits this long at most for the account's word, then goes again: a refused close costs
/// nothing, a lot with no close standing may.
const OVER_WAIT_MS: i64 = 2_000;
/// A close whose end is never told raises the alarm again this often: the lot holds its room meanwhile. So do words that go on
/// differing and closes refused as over.
const NAG_MS: i64 = 60_000;
/// The first pause after a refusal; it doubles up to [`AGAIN_MAX_MS`].
const AGAIN_MS: i64 = 50;
const AGAIN_MAX_MS: i64 = 1_000;
/// Closing orders a minute that go without the 1 s between them; with the rest of the minute at one a second, 80 at most.
const FAST_CLOSES: u32 = 20;
const MINUTE_MS: i64 = 60_000;
/// While the account's words differ from our books it is asked this often, and past this long a man is told.
const WORD_MS: i64 = 1_000;
/// The two words that are believed were asked at least this far apart.
const APART_MS: i64 = 500;
/// The refusal or the unanswered question that raises the alarm.
const ALARM_AT: u8 = 3;
/// A cancel of an order the exchange does not hold (it may be filled).
const UNKNOWN_ORDER: i32 = -2011;
/// A close over the position, refused whole (hedge mode).
const OVER_POSITION: i32 = -2022;
/// A close under the exchange's least order: refused as long as it stands, so it is tried rarely.
const BELOW_LEAST: i32 = -4164;
const LEAST_AGAIN_MS: i64 = 10_000;
/// Refusals that say nothing of the order: it may stand.
const NO_STATUS: [i32; 2] = [-1006, -1007];
/// A request refused for the exchange's overload: not carried out. By the documentation, not measured: reduce-only and close-position
/// orders are exempt from it (ours name the position's side, as hedge mode asks).
pub const OVERLOADED: i32 = -1008;
/// A close or a cancel refused so goes again at once this many times in a row, then this often: a lot makes at most 20 closes in
/// its first 1.5 s and 30 in 10 s, so ten lots at once stay inside the account's 300 orders in 10 s.
const OVERLOAD_AT_ONCE: u8 = 5;
const OVERLOAD_AGAIN_MS: i64 = 100;
/// A print through a resting entry's price has filled it: with no word of the fill this long after, the order is asked about.
const SILENT_MS: i64 = 100;
/// Binance's fees, millionths.
const MAKER_PPM: i128 = 140;
const TAKER_PPM: i128 = 350;

/// 0 = the entry, 1 = the take, the rest close.
const SLOTS: usize = 8;
const ENTRY: usize = 0;
const TAKE: usize = 1;
/// The closed bars kept for a fill's news that comes late (4 s).
const BARS: usize = 16;
/// The fill messages kept to know a copy.
const SEEN: usize = 64;
/// The numbers of closing orders whose slot another took: their late fills still take coins off.
const GONE: usize = 16;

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
    /// Coins of the fill messages heard, and their price x coins.
    heard: Qty,
    heard_cost: i128,
    /// The exchange's own total and its price.
    known: Qty,
    known_px: Px,
    /// What we count filled, and its price x coins.
    done: Qty,
    cost: i128,
    /// Filled in all, once the exchange has said the order is dead.
    end: Option<Qty>,
    /// A `State` has been heard.
    told: bool,
    accepted: bool,
    cancelled: bool,
    /// A cancel is out and not answered.
    cancel_out: bool,
    /// The cancel was refused and goes again.
    recancel: bool,
    asking: bool,
    /// A close sent before any news of a fill.
    guess: bool,
    /// Questions unanswered in a row, cancels refused, `Unknown`s about an order the exchange had spoken of.
    fails: u8,
    refusals: u8,
    doubted: u8,
    /// The question's time and the answer's stamp of the first `Unknown` that counts.
    unknown: Option<(Ns, i64)>,
    /// A close given up for another: its coins go out again.
    stale: bool,
    /// An own stop that has been touched.
    fired: bool,
    /// Dead by our own reading, not by the exchange's figures: a fill heard brings it back.
    inferred: bool,
    /// The last good word about it (the send before any).
    word_at: Ns,
    sent_at: Ns,
    asked_at: Ns,
    /// When a man was last told that a close's end is still not known.
    nagged: Ns,
    /// When the order is cancelled: the entry's life, the wait of the limit at the stop.
    life: Option<Ns>,
    /// When the next question or cancel goes for what is in doubt.
    due: Option<Ns>,
}

const EMPTY: Slot = Slot {
    id: OrderId(0),
    kind: Kind::Entry,
    qty: 0,
    heard: 0,
    heard_cost: 0,
    known: 0,
    known_px: 0,
    done: 0,
    cost: 0,
    end: Some(0),
    told: false,
    accepted: false,
    cancelled: false,
    cancel_out: false,
    recancel: false,
    asking: false,
    guess: false,
    fails: 0,
    refusals: 0,
    doubted: 0,
    unknown: None,
    stale: false,
    fired: false,
    inferred: false,
    word_at: 0,
    sent_at: 0,
    asked_at: 0,
    nagged: 0,
    life: None,
    due: None,
};

impl Slot {
    /// Everything it will ever move is counted.
    fn settled(&self) -> bool {
        self.done >= self.end.unwrap_or(self.qty)
    }

    /// Coins this order may still move, or has moved without our having heard.
    fn reserved(&self) -> Qty {
        (self.end.unwrap_or(self.qty) - self.done).max(0)
    }

    /// It may rest or fly at the exchange.
    fn live(&self) -> bool {
        self.end.is_none() && self.done < self.qty
    }

    /// Every filled coin has a price from the exchange.
    fn priced(&self) -> bool {
        self.told || self.heard >= self.end.unwrap_or(self.qty)
    }

    /// Something about it is still to be learned.
    fn in_doubt(&self) -> bool {
        !self.settled() || (self.kind == Kind::Entry && self.done > 0 && !self.priced())
    }

    fn closes(&self) -> bool {
        matches!(self.kind, Kind::Market | Kind::StopLimit)
    }

    /// An own stop that rests on the exchange, untouched: nothing of it is on the way.
    fn standing(&self) -> bool {
        self.kind == Kind::OwnStop
            && self.live()
            && self.accepted
            && !self.cancelled
            && !self.fired
            && self.done == 0
    }

    /// The exchange has spoken of it: accepted, filled or stated. `Unknown` no longer kills it.
    fn heard_of(&self) -> bool {
        self.accepted || self.told || self.heard > 0 || self.known > 0
    }
}

fn ns(ms: i64) -> Ns {
    ms.saturating_mul(NS_IN_MS)
}

fn overload_pause(refused: u8) -> Ns {
    if refused <= OVERLOAD_AT_ONCE {
        0
    } else {
        ns(OVERLOAD_AGAIN_MS)
    }
}

/// 50 ms doubled to 1 s.
fn pause(refused: u8) -> Ns {
    let doubled = AGAIN_MS << u32::from(refused.saturating_sub(1).min(5));
    ns(doubled.min(AGAIN_MAX_MS))
}

/// The price of the order at the stop (16A.12): the level `fill x (den -/+ num) / den` rounded to `tickSize` towards the fill.
pub fn stop_order_px(side: Side, fill: Px, stop: StopShare, tick: Px) -> Px {
    let den = i128::from(stop.den);
    let x = i128::from(fill) * (den - i128::from(side.sign()) * i128::from(stop.num));
    match side {
        Side::Long => tick_up(x, den, tick),
        Side::Short => tick_down(x, den, tick),
    }
}

const NO_BAR: BarEnd = BarEnd {
    end_ms: i64::MIN,
    hist: None,
};

/// The account's word that differs from our books.
#[derive(Clone, Copy, Debug)]
struct Word {
    qty: Qty,
    /// Our clock when its question was written; `None`: that word did not count, and only keeps us asking.
    asked: Option<Ns>,
    /// Since when the words have differed, when it is asked again, and whether a man was told.
    since: Ns,
    due: Ns,
    told: bool,
    nagged: Ns,
}

/// What is kept of a closing order whose slot another took: a fill told and not yet heard is not counted again.
#[derive(Clone, Copy, Debug)]
struct Gone {
    id: OrderId,
    qty: Qty,
    heard: Qty,
    done: Qty,
}

const NOT_GONE: Gone = Gone {
    id: OrderId(0),
    qty: 0,
    heard: 0,
    done: 0,
};

/// An open lot, or an entry that may become one.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    plan: Plan,
    slots: [Slot; SLOTS],
    filled: Qty,
    /// Sum of price x coins of the entry's fills.
    cost: i128,
    sold: Qty,
    /// The first fill's price; 0 before the news.
    first_px: Px,
    /// The entry's arrival, once heard, and the newest print through the level heard before or after it.
    arrived: Option<i64>,
    hit_ms: i64,
    /// The fill's millisecond, and whether a fill message said it.
    fill_ms: Option<i64>,
    fill_heard: bool,
    exit: Option<Exit>,
    /// The stop fired before any news of a fill and the close went for the whole order.
    guessed: bool,
    /// The limit at the stop has stood (or was refused with coins open): what is left goes to market.
    limit_spent: bool,
    take_sent: bool,
    /// A print through the resting entry has had its question.
    swept_asked: bool,
    /// The cancels refused in the minute from `cancel_from`.
    cancel_from: Ns,
    cancels_refused: u32,
    /// Nothing is sent again before this; closes refused in a row.
    retry: Option<Ns>,
    close_fails: u8,
    /// A close was refused as over the position, and the account has not spoken since; the closes wait for it until
    /// `over_until`.
    over: bool,
    over_until: Option<Ns>,
    /// When a man was last told of closes refused.
    refused_told: Option<Ns>,
    /// Closing orders of the current minute, and the last one's time.
    minute_from: Ns,
    minute_closes: u32,
    last_close: Ns,
    /// Coins the account's word took off our books, and put on them; its stamps. A fill not after the stamp is already in the word.
    cut: Qty,
    cut_ms: i64,
    added: Qty,
    added_ms: i64,
    word: Option<Word>,
    /// When the lot last heard of an order or sent one: a word asked before that does not count.
    stir: Ns,
    gone: [Gone; GONE],
    n_gone: usize,
    /// The colour from the fill's bar, the colour as it was at the send, the last bars, and whether it has said «leave».
    colour: Colour,
    base: Colour,
    bars: [BarEnd; BARS],
    n_bars: usize,
    colour_fired: bool,
    seen: [(OrderId, i64, Px, Qty); SEEN],
    n_seen: usize,
    /// The lot's own stops, if it has them ([`Lot::arm`]); the id of the third's; the coins of those the exchange dropped with
    /// nothing sold, and whether that one has gone out again.
    own: Option<OwnStop>,
    /// How far beyond the level they stand, bps; 0 = at it.
    out_bps: u32,
    third: OrderId,
    lost: [Qty; 2],
    restopped: [bool; 2],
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
                end: None,
                sent_at: ns(plan.sig_ms),
                life: Some(ns(plan.sig_ms + ENTRY_LIFE_MS)),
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
            at_ms: plan.sig_ms,
        }));
        Lot {
            plan,
            slots,
            filled: 0,
            cost: 0,
            sold: 0,
            first_px: 0,
            arrived: None,
            hit_ms: i64::MIN,
            fill_ms: None,
            fill_heard: false,
            exit: None,
            guessed: false,
            limit_spent: false,
            take_sent: false,
            swept_asked: false,
            cancel_from: Ns::MIN / 2,
            cancels_refused: 0,
            retry: None,
            close_fails: 0,
            over: false,
            over_until: None,
            refused_told: None,
            minute_from: 0,
            minute_closes: 0,
            last_close: 0,
            cut: 0,
            cut_ms: i64::MIN,
            added: 0,
            added_ms: i64::MIN,
            word: None,
            stir: 0,
            gone: [NOT_GONE; GONE],
            n_gone: 0,
            colour,
            base: colour,
            bars: [NO_BAR; BARS],
            n_bars: 0,
            colour_fired: false,
            seen: [(OrderId(0), 0, 0, 0); SEEN],
            n_seen: 0,
            own: None,
            out_bps: 0,
            third: OrderId(0),
            lost: [0; 2],
            restopped: [false; 2],
        }
    }

    /// The lot's own stops, sent behind its entry: at the level our price gives, a third and two thirds of the coins; one of all
    /// of them where a third is under the exchange's least order.
    pub fn arm(&mut self, kind: OwnStop, at: Ns, ids: &mut Ids, out: &mut Out) {
        self.own = Some(kind);
        let (qty, rules) = (self.plan.qty, self.plan.rules);
        let third = lots(qty / 3, rules.lot);
        let parts = if third > 0 && usd_of(self.level(), third) >= rules.min_usd {
            [third, qty - third]
        } else {
            [0, qty]
        };
        for (k, part) in parts.into_iter().enumerate() {
            self.put_stop(k, part, at, ids, out);
        }
    }

    /// The own stops of this lot stand `bps` beyond its level (before [`Lot::arm`]).
    pub fn stand_out(&mut self, bps: u32) {
        self.out_bps = bps;
    }

    /// Where an own stop stands: the level, or `out_bps` beyond it on a whole tick.
    fn stand_px(&self) -> Px {
        let (level, side, tick) = (self.level(), self.plan.side, self.plan.rules.tick);
        if self.out_bps == 0 {
            return level;
        }
        let x = i128::from(level) * (10_000 - i128::from(side.sign()) * i128::from(self.out_bps));
        match side {
            Side::Long => tick_down(x, 10_000, tick),
            Side::Short => tick_up(x, 10_000, tick),
        }
    }

    /// The lot is leaving by its stop with the own stops stood out: they are beside the sale, not a part of it.
    fn beside(&self) -> bool {
        self.out_bps > 0 && self.exit == Some(Exit::Stop)
    }

    /// The price of an own stop: the level our own price gives, known at the send.
    fn level(&self) -> Px {
        let (side, tick) = (self.plan.side, self.plan.rules.tick);
        stop_order_px(side, self.plan.px, self.plan.stop, tick)
    }

    /// Part `k` (0 = the third) of the own stop.
    fn put_stop(&mut self, k: usize, qty: Qty, at: Ns, ids: &mut Ids, out: &mut Out) {
        if qty <= 0 {
            return;
        }
        let Some(i) = self.free_slot() else {
            return;
        };
        let sig_ms = at.div_euclid(NS_IN_MS);
        self.put(i, Kind::OwnStop, self.stand_px(), qty, at, sig_ms, ids, out);
        if k == 0 {
            self.third = self.slot(i).id;
        }
    }

    /// The exchange has dropped an own stop that had sold nothing and that we had not cancelled.
    fn lose_stop(&mut self, i: usize) {
        let s = *self.slot(i);
        if s.kind != Kind::OwnStop || s.cancelled || s.done > 0 || (s.fired && self.filled > 0) {
            return;
        }
        let k = usize::from(s.id != self.third);
        if let Some(lost) = self.lost.get_mut(k) {
            *lost = s.qty;
        }
    }

    /// The lost stops go out again, once each, with a fill heard and no exit on.
    fn restop(&mut self, at: Ns, ids: &mut Ids, out: &mut Out) {
        if self.filled == 0 || self.exit.is_some() {
            return;
        }
        for k in 0..2 {
            let qty = self.lost.get(k).copied().unwrap_or(0);
            if qty == 0 || self.restopped.get(k) != Some(&false) {
                continue;
            }
            if let Some(done) = self.restopped.get_mut(k) {
                *done = true;
            }
            self.put_stop(k, qty, at, ids, out);
        }
    }

    /// Own stop `i` is cancelled and its coins are free to go at once.
    fn drop_stop(&mut self, i: usize, at: Ns, sig_ms: i64, out: &mut Out) {
        if let Some(s) = self.slots.get_mut(i) {
            s.stale = true;
        }
        self.cancel(i, at, sig_ms, out);
    }

    /// What an exit makes of the own stops: for the level those the exchange has taken are waited for, every other one and every
    /// one for any other exit is dropped.
    fn leave_stops(&mut self, why: Exit, at: Ns, sig_ms: i64, out: &mut Out) {
        // stood out, they stay until the lot's own sales have sold it (`drive`'s last cancel)
        if self.beside() {
            return;
        }
        for i in TAKE + 1..SLOTS {
            let s = *self.slot(i);
            if s.kind != Kind::OwnStop || !s.live() || s.stale {
                continue;
            }
            if why != Exit::Stop || !(s.accepted || s.fired) {
                self.drop_stop(i, at, sig_ms, out);
            } else if !s.fired && !s.cancelled && s.life.is_none() {
                if let Some(s) = self.slots.get_mut(i) {
                    (s.life, s.due) = (Some(at + ns(OWN_STOP_WAIT_MS)), None);
                }
            }
        }
    }

    /// Own stop `i` has been touched, by the exchange's stamp `stamp_ms`.
    fn fired(&mut self, i: usize, stamp_ms: i64, at: Ns) {
        // stood out, the lot's own sale does not wait for the limit at the further level
        let limit = self.own == Some(OwnStop::Limit) && self.out_bps == 0;
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        if s.kind != Kind::OwnStop || s.fired || !s.live() {
            return;
        }
        (s.fired, s.accepted, s.word_at) = (true, true, at);
        if !s.cancelled {
            // the limit at the level waits from the trigger (9A); a market order is asked about if nothing comes
            (s.life, s.due) = if limit {
                (Some(ns(stamp_ms + STOP_WAIT_MS)), None)
            } else {
                (None, Some(at + ns(ASK_MS)))
            };
        }
        if self.filled > 0 {
            self.stopped_out();
        }
    }

    /// Coins are held and the exchange has acted at the level: the lot is leaving, and what is left goes by market.
    fn stopped_out(&mut self) {
        self.limit_spent = true;
        self.exit.get_or_insert(Exit::Stop);
    }

    /// A lot of no send: coins of a coin and side that only the account knows of. [`Lot::on_position`] gives it its coins.
    /// `plan.qty` = 0; `plan.px` = the price they are counted at.
    pub fn orphan(plan: Plan, colour: Colour, ids: &mut Ids) -> Lot {
        let mut nothing = Out::default();
        let mut lot = Lot::send(plan, colour, ids, &mut nothing);
        lot.slots = [EMPTY; SLOTS];
        lot.exit = Some(Exit::Silence);
        lot
    }

    /// The account's word: `qty` coins of this coin and side, asked for at our `asked` (0: told by the stream, no question). A word counts
    /// only if the lot heard and sent nothing since its question and no order is alive or in doubt. Two such words of the same number,
    /// asked at least [`APART_MS`] apart, are believed. The exchange's stamp is the time of the row's last change: it orders nothing here.
    pub fn on_position(
        &mut self,
        qty: Qty,
        stamp_ms: i64,
        asked: Ns,
        at: Ns,
        ids: &mut Ids,
        out: &mut Out,
    ) {
        let (open, quiet) = (self.open(), self.quiet());
        let counts = asked > 0 && asked >= self.stir && quiet;
        if counts && qty >= open {
            self.over = false;
        }
        if qty == open {
            if counts {
                self.word = None;
            }
        } else if counts {
            match self.word {
                Some(w) if w.qty == qty && w.asked.is_some_and(|first| first >= self.stir) => {
                    if w.asked.is_some_and(|first| asked - first >= ns(APART_MS)) {
                        self.word = None;
                        self.take_word(w, stamp_ms, at, ids, out);
                    }
                }
                was => {
                    self.word = Some(Word {
                        qty,
                        asked: Some(asked),
                        since: was.map_or(at, |w| w.since),
                        due: (asked + ns(APART_MS)).max(at),
                        told: was.is_some_and(|w| w.told),
                        nagged: was.map_or(at, |w| w.nagged),
                    });
                }
            }
        } else if let Some(w) = self.word.as_mut() {
            if w.asked.is_none() {
                w.qty = qty;
            }
        } else {
            // thrown away, and asked again; the stream's word starts the questions
            self.word = Some(Word {
                qty,
                asked: None,
                since: at,
                due: at + ns(if asked > 0 { APART_MS } else { WORD_MS }),
                told: false,
                nagged: at,
            });
            // whatever is in doubt may explain it
            for i in 0..SLOTS {
                let s = self.slot(i);
                if s.live() && !s.asking && !s.standing() {
                    self.ask(i, at, out);
                }
            }
            if asked <= 0 {
                self.ask_position(at, out);
            }
        }
        self.drive(at, at.div_euclid(NS_IN_MS), ids, out);
    }

    /// No order of the lot is alive or in doubt: nothing on its way can change what the account holds.
    fn quiet(&self) -> bool {
        self.slots
            .iter()
            .all(|s| s.standing() || !s.live() && !s.in_doubt())
    }

    /// Two words say it: the books are wrong.
    fn take_word(&mut self, w: Word, stamp_ms: i64, at: Ns, ids: &mut Ids, out: &mut Out) {
        let (open, side, qty, told) = (self.open(), self.plan.side, w.qty, w.told);
        if qty > open && self.too_soon(at).is_some() {
            // the sale of the extra is a close too: the word waits its turn
            let due = self.last_close + ns(AGAIN_MAX_MS);
            self.word = Some(Word { due, ..w });
            return;
        }
        if qty > open {
            let more = qty - open;
            // the books are set to the word, however far below nothing they had gone
            self.filled = self.sold + self.cut + qty;
            self.cost += i128::from(self.plan.px) * i128::from(more);
            (self.added, self.added_ms) = (self.added.saturating_add(more), stamp_ms);
            if self.first_px == 0 {
                self.first_px = self.plan.px;
            }
            self.take_sent = true;
            if !told {
                self.alarm(Alarm::Extra { side, qty: more }, out);
            }
            let sig_ms = at.div_euclid(NS_IN_MS);
            self.cancel(ENTRY, at, sig_ms, out);
            // with an exit on, `drive` sells them with the rest
            if self.exit.is_none() {
                match self.free_slot() {
                    Some(i) => {
                        self.one_close(at);
                        self.put(i, Kind::Market, 0, more, at, sig_ms, ids, out);
                    }
                    None => self.exit = Some(Exit::Silence),
                }
            }
        } else {
            let less = open - qty;
            self.cut = self.filled - self.sold - qty;
            self.cut_ms = stamp_ms;
            if !told {
                self.alarm(Alarm::Missing { side, qty: less }, out);
            }
        }
    }

    /// The words differ and have not been confirmed: ask again, and past a second tell a man.
    fn word_due(&mut self, at: Ns, out: &mut Out) {
        let open = self.open();
        let Some(w) = self.word.as_mut() else {
            return;
        };
        if w.due > at {
            return;
        }
        w.due = at + ns(WORD_MS);
        let late = at - w.since >= ns(WORD_MS) && (!w.told || at - w.nagged >= ns(NAG_MS));
        if late {
            (w.told, w.nagged) = (true, at);
        }
        let (qty, side) = (w.qty, self.plan.side);
        self.ask_position(at, out);
        if late {
            let what = if qty > open {
                Alarm::Extra {
                    side,
                    qty: qty - open,
                }
            } else {
                Alarm::Missing {
                    side,
                    qty: open - qty,
                }
            };
            self.alarm(what, out);
        }
    }

    /// The coins of a differing word that counts and that nothing has outdated.
    fn word_qty(&self) -> Qty {
        self.word
            .filter(|w| w.asked.is_some_and(|asked| asked >= self.stir))
            .map_or(0, |w| w.qty)
    }

    /// What a stop has to sell: the larger of our books and the account's word.
    fn guarded(&self) -> Qty {
        if self.exit == Some(Exit::Stop) {
            self.open().max(self.word_qty())
        } else {
            self.open()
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
        (self.filled - self.sold - self.cut).max(0)
    }

    pub fn exit(&self) -> Option<Exit> {
        self.exit
    }

    /// Is order `id` still one of the lot's, not dead by the exchange's word?
    pub fn alive(&self, id: OrderId) -> bool {
        self.slots
            .iter()
            .any(|s| s.id == id && (s.live() || s.in_doubt()))
    }

    /// Position zero and every order dead: the slot is free.
    pub fn done(&self) -> bool {
        self.open() == 0 && self.word.is_none() && self.slots.iter().all(|s| s.reserved() == 0)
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
            .flat_map(|s| [s.life, s.due])
            .flatten()
            .chain(self.retry)
            .chain(self.over_until.filter(|_| !self.done()))
            .chain(self.word.map(|w| w.due))
            .min()
    }

    /// Returns whether the order was one of this lot's.
    pub fn on_answer(&mut self, a: &Answer, at: Ns, ids: &mut Ids, out: &mut Out) -> bool {
        let Some(i) = self
            .slots
            .iter()
            .position(|s| s.id == a.id && s.id != EMPTY.id)
        else {
            return self.late(a, at, ids, out);
        };
        if !matches!(a.said, Said::Refused | Said::Rejected { .. }) {
            self.heard_again(at);
        }
        self.stir = self.stir.max(at);
        match a.said {
            Said::Accepted => self.accepted(i, a.stamp_ms, at),
            Said::Filled { px, qty, maker } => self.fill(i, a.stamp_ms, px, qty, maker, at, out),
            Said::Cancelled { left } => self.cancelled(i, a.stamp_ms, left, at, out),
            Said::State {
                filled, px, open, ..
            } => self.state(i, a.stamp_ms, filled, px, open, at, out),
            Said::Refused => self.dead_unsent(i, 0, at, out),
            Said::Rejected { code } => self.rejected(i, code, at, out),
            Said::Unknown => self.unknown(i, a.stamp_ms, at, out),
            Said::Triggered => self.fired(i, a.stamp_ms, at),
        }
        self.word_agrees();
        self.drive(at, at.div_euclid(NS_IN_MS), ids, out);
        true
    }

    /// Our books have come to the differing word: nothing left to ask.
    fn word_agrees(&mut self) {
        let open = self.open();
        self.word = self.word.filter(|w| w.qty != open);
    }

    /// An answer about a closing order whose slot another took: its count is kept, and only its growth moves the lot.
    fn late(&mut self, a: &Answer, at: Ns, ids: &mut Ids, out: &mut Out) -> bool {
        let Some(k) = self
            .gone
            .iter()
            .position(|g| g.id == a.id && a.id != EMPTY.id)
        else {
            return false;
        };
        let Some(mut g) = self.gone.get(k).copied() else {
            return false;
        };
        self.stir = self.stir.max(at);
        let (total, px, maker) = match a.said {
            Said::Filled { px, qty, maker } => {
                if self.copy(a.id, a.stamp_ms, px, qty) {
                    return true;
                }
                g.heard = g.heard.saturating_add(qty);
                (g.heard, px, maker)
            }
            Said::State { filled, px, .. } => (filled, px, false),
            Said::Cancelled { left } => (g.qty - left, self.average(), false),
            _ => return true,
        };
        let more = total.min(g.qty) - g.done;
        if more > 0 {
            g.done += more;
            let stamp = if matches!(a.said, Said::Filled { .. }) {
                a.stamp_ms
            } else {
                i64::MIN
            };
            self.closed(a.id, px, more, maker, stamp, out);
            self.word_agrees();
        }
        if let Some(slot) = self.gone.get_mut(k) {
            *slot = g;
        }
        self.drive(at, at.div_euclid(NS_IN_MS), ids, out);
        true
    }

    /// The exchange answers again: every pause goes back to zero.
    fn heard_again(&mut self, at: Ns) {
        if self.close_fails > 0 {
            (self.close_fails, self.retry) = (0, None);
        }
        for s in &mut self.slots {
            if (s.fails > 0 || s.refusals > 0) && s.due.is_some() {
                // a question just sent keeps its second
                s.due = Some(if s.asking {
                    at.max(s.asked_at + ns(ASK_MS))
                } else {
                    at
                });
            }
            (s.fails, s.refusals) = (0, 0);
        }
    }

    /// Is this fill message one already heard? A new one is remembered.
    fn copy(&mut self, id: OrderId, stamp_ms: i64, px: Px, qty: Qty) -> bool {
        let key = (id, stamp_ms, px, qty);
        if self.seen.iter().take(self.n_seen).any(|k| *k == key) {
            return true;
        }
        if let Some(k) = self.seen.get_mut(self.n_seen % SEEN) {
            *k = key;
        }
        self.n_seen = self.n_seen.saturating_add(1);
        false
    }

    /// The stop (9.3, 16A.11): from the first print after the arrival, on our price until the fill's own is known.
    pub fn on_print(&mut self, p: &Print, at: Ns, ids: &mut Ids, out: &mut Out) {
        if p.coin == self.plan.coin && self.plan.px == 0 {
            // coins told before the coin's first print: this is their price
            self.plan.px = p.px;
            self.first_px = p.px;
            self.cost = i128::from(p.px) * i128::from(self.filled);
        }
        if p.coin == self.plan.coin {
            self.swept(p, at);
        }
        if p.coin != self.plan.coin || self.exit.is_some() || p.t_ms <= self.plan.sig_ms {
            return;
        }
        let base = self.stop_base();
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
        if !hit {
            return;
        }
        self.hit_ms = self.hit_ms.max(p.t_ms);
        self.stop_if_hit();
        if self.exit.is_some() {
            self.drive(at, p.t_ms, ids, out);
        }
    }

    /// A print strictly through the price of the resting entry: it has been bought, whatever the account's stream says. Asked
    /// about once, if no word has come by then.
    fn swept(&mut self, p: &Print, at: Ns) {
        let (side, px) = (self.plan.side, self.plan.px);
        let through = match side {
            Side::Long => p.px < px,
            Side::Short => p.px > px,
        };
        let rested = self.arrived.is_some_and(|ms| p.t_ms > ms);
        let Some(s) = self.slots.get_mut(ENTRY) else {
            return;
        };
        if through && rested && !self.swept_asked && s.live() && !s.cancelled && !s.asking {
            self.swept_asked = true;
            s.due = Some(at + ns(SILENT_MS));
        }
    }

    /// A closed bar of 12/104/42 of this coin (11).
    pub fn on_bar(&mut self, bar: &BarEnd, at: Ns, ids: &mut Ids, out: &mut Out) {
        let k = self.n_bars % BARS;
        if let Some(slot) = self.bars.get_mut(k) {
            if self.n_bars >= BARS {
                self.base.on_bar(slot);
            }
            *slot = *bar;
        }
        self.n_bars = self.n_bars.wrapping_add(1);
        if self.fill_ms.is_some() && self.colour.on_bar(bar) {
            self.colour_fired = true;
        }
        if self.colour_fired && self.exit.is_none() && self.open() > 0 {
            self.drive(at, bar.end_ms, ids, out);
        }
    }

    pub fn on_clock(&mut self, at: Ns, ids: &mut Ids, out: &mut Out) {
        for i in 0..SLOTS {
            let sig_ms = at.div_euclid(NS_IN_MS);
            if self.slot(i).life.is_some_and(|t| t <= at) {
                let mut stop = None;
                if let Some(s) = self.slots.get_mut(i) {
                    s.life = None;
                    stop = (s.kind == Kind::OwnStop).then_some(s.cancelled);
                }
                match stop {
                    // the wait for its cancel is over too: the coins go out beside it, and the exchange refuses what is over
                    Some(true) => self.drop_stop(i, at, sig_ms, out),
                    Some(false) => {
                        self.limit_spent = true;
                        self.cancel(i, at, sig_ms, out);
                        if let Some(s) = self.slots.get_mut(i) {
                            s.life = s.cancel_out.then_some(at + ns(OWN_STOP_WAIT_MS));
                        }
                    }
                    None => self.cancel(i, at, sig_ms, out),
                }
            }
            let Some(s) = self.slots.get_mut(i) else {
                continue;
            };
            if s.due.is_none_or(|due| due > at) {
                continue;
            }
            s.due = None;
            let s = *s;
            if !s.in_doubt() {
                continue;
            }
            if s.kind == Kind::OwnStop && s.cancelled && !s.fired && s.live() {
                // cancelled again until the exchange confirms
                if let Some(s) = self.slots.get_mut(i) {
                    s.asking = false;
                }
                self.send_cancel(i, at, sig_ms, out);
            } else if s.asking {
                self.unanswered(i, at, out);
                self.ask(i, at, out);
            } else if s.recancel && s.live() {
                self.send_cancel(i, at, sig_ms, out);
            } else {
                self.ask(i, at, out);
            }
        }
        if self.retry.is_some_and(|r| r <= at) {
            self.retry = None;
        }
        if self.over_until.is_some_and(|t| t <= at) {
            self.over_until = None;
        }
        self.word_due(at, out);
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

    fn stop_base(&self) -> Px {
        if self.first_px > 0 {
            self.first_px
        } else {
            self.plan.px
        }
    }

    fn alarm(&self, what: Alarm, out: &mut Out) {
        out.note(Note::Alarm {
            coin: self.plan.coin,
            what,
        });
    }

    /// A kept print through the level after the arrival stops the lot.
    fn stop_if_hit(&mut self) {
        let may_hold = self.open() > 0
            || self.word_qty() > 0
            || (self.filled == 0 && self.slot(ENTRY).reserved() > 0);
        if self.exit.is_none() && may_hold && self.arrived.is_some_and(|a| self.hit_ms > a) {
            self.exit = Some(Exit::Stop);
        }
    }

    /// The entry was at the exchange by `ms`.
    fn arrive(&mut self, ms: i64) {
        self.arrived = Some(self.arrived.map_or(ms, |a| a.min(ms)));
        self.stop_if_hit();
    }

    /// The fill's millisecond: the colour is read again over all the bars kept.
    fn fill_at(&mut self, ms: i64, heard: bool) {
        let better = match self.fill_ms {
            None => true,
            Some(was) => heard && (!self.fill_heard || ms < was),
        };
        if !better {
            return;
        }
        self.fill_ms = Some(ms);
        self.fill_heard = heard;
        let mut colour = self.base;
        colour.from_ms = ms;
        let mut fired = false;
        for k in self.n_bars.saturating_sub(BARS)..self.n_bars {
            if let Some(bar) = self.bars.get(k % BARS) {
                fired |= colour.on_bar(bar);
            }
        }
        self.colour = colour;
        self.colour_fired = fired;
    }

    /// Entry coins learned from the exchange's total, not from a fill: any print after the send may stop them.
    fn bought_unheard(&mut self) {
        if self.filled == 0 {
            return;
        }
        if self.arrived.is_none() {
            self.arrive(self.plan.sig_ms);
        }
        self.stop_if_hit();
        let ms = self.arrived.unwrap_or(self.plan.sig_ms);
        self.fill_at(ms, false);
    }

    /// Counts what the fills heard and the exchange's total say of order `i`.
    fn count(&mut self, i: usize, stamp_ms: i64, maker: bool, out: &mut Out) {
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        let new = s.heard.max(s.known).min(s.qty).max(0);
        let over = s.end.is_some_and(|end| new > end);
        if over {
            // heard beyond the exchange's own figure: the coins are real
            s.end = Some(new);
        }
        let (id, kind, was) = (s.id, s.kind, s.done);
        if new > was {
            let average = if s.known >= s.heard {
                i128::from(s.known_px)
            } else {
                s.heard_cost / i128::from(s.heard.max(1))
            };
            let delta = i128::from(new - was);
            let mut px = (average * i128::from(new) - s.cost) / delta;
            if px <= 0 {
                px = average;
            }
            s.done = new;
            s.cost += px * delta;
            let px = i64::try_from(px).unwrap_or(self.plan.px);
            if kind == Kind::Entry {
                self.bought(px, new - was, stamp_ms);
            } else {
                self.closed(id, px, new - was, maker, stamp_ms, out);
            }
        }
        if over {
            self.alarm(Alarm::Mismatch { id }, out);
        }
    }

    fn bought(&mut self, px: Px, qty: Qty, stamp_ms: i64) {
        if stamp_ms <= self.added_ms {
            // the account's word had them already
            let had = self.added.min(qty);
            self.added -= had;
            self.filled -= had;
            self.cost -= i128::from(self.plan.px) * i128::from(had);
        }
        self.filled = self.filled.saturating_add(qty);
        self.cost += i128::from(px) * i128::from(qty);
        self.retry = None;
        if self.first_px == 0 {
            self.first_px = px;
        }
    }

    /// A closed piece, both fees in.
    fn closed(
        &mut self,
        exit: OrderId,
        px: Px,
        qty: Qty,
        maker: bool,
        stamp_ms: i64,
        out: &mut Out,
    ) {
        // a count learned without its fill message has no time of the trade: the word's cut stands
        if stamp_ms != i64::MIN && stamp_ms <= self.cut_ms {
            self.cut -= self.cut.min(qty);
        }
        self.sold = self.sold.saturating_add(qty);
        // coins with no price yet count as sold at their own: the fees alone
        let entry = self.average();
        let entry = if entry > 0 { entry } else { px };
        let entry_usd = i128::from(usd_of(entry, qty));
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

    fn accepted(&mut self, i: usize, stamp_ms: i64, at: Ns) {
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        let kind = s.kind;
        if s.live() {
            s.accepted = true;
            // an own stop dropped stays dropped
            (s.stale, s.word_at) = (s.stale && kind == Kind::OwnStop, at);
            if !s.cancelled {
                match kind {
                    Kind::Entry => s.life = Some(ns(stamp_ms + ENTRY_LIFE_MS)),
                    Kind::StopLimit => s.life = Some(ns(stamp_ms + STOP_WAIT_MS)),
                    Kind::Take => (s.asking, s.due) = (false, None),
                    Kind::OwnStop if !s.fired => (s.asking, s.due) = (false, None),
                    Kind::Market | Kind::OwnStop => s.due = Some(at + ns(ASK_MS)),
                }
            }
        }
        self.limit_spent |= kind == Kind::StopLimit;
        if kind == Kind::Entry {
            self.arrive(stamp_ms);
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one fill's own fields, used in this file only"
    )]
    fn fill(
        &mut self,
        i: usize,
        stamp_ms: i64,
        px: Px,
        qty: Qty,
        maker: bool,
        at: Ns,
        out: &mut Out,
    ) {
        let id = self.slot(i).id;
        if self.copy(id, stamp_ms, px, qty) {
            // a copy, or a twin: the exchange's total will say
            if self.slot(i).in_doubt() && !self.slot(i).asking {
                self.ask(i, at, out);
            }
            return;
        }
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        let back = s.inferred;
        if back {
            // thought dead: it lived, and may live still
            (s.end, s.inferred, s.cancelled) = (None, false, false);
        }
        s.heard = s.heard.saturating_add(qty);
        s.heard_cost += i128::from(px) * i128::from(qty);
        let kind = s.kind;
        (s.accepted, s.word_at) = (true, at);
        s.stale &= kind == Kind::OwnStop;
        if back && kind == Kind::Entry {
            self.alarm(Alarm::Mismatch { id }, out);
        }
        self.limit_spent |= kind == Kind::StopLimit;
        if kind == Kind::OwnStop {
            self.fired(i, stamp_ms, at);
        }
        self.count(i, stamp_ms, maker, out);
        if kind == Kind::OwnStop {
            self.stopped_out();
        }
        if kind == Kind::Entry {
            self.fill_at(stamp_ms, true);
            // the print that filled us is after the arrival
            self.arrive(stamp_ms - 1);
            if back {
                self.cancel(i, at, at.div_euclid(NS_IN_MS), out);
            }
        }
        if let Some(s) = self.slots.get_mut(i) {
            if !s.in_doubt() {
                (s.life, s.due, s.asking) = (None, None, false);
            }
        }
    }

    fn cancelled(&mut self, i: usize, stamp_ms: i64, left: Qty, at: Ns, out: &mut Out) {
        let px = self.plan.px;
        if self.slot(i).end.is_none() && left >= self.slot(i).qty {
            self.lose_stop(i);
        }
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        let kind = s.kind;
        // called dead by our own reading: the exchange's figure still counts
        let back = s.inferred;
        if s.end.is_some() && !back {
            return;
        }
        let told = (s.qty - left).max(0);
        let end = told.max(s.done);
        let (id, wrong) = (s.id, told < s.done || (back && told > s.done));
        // gone by itself with nothing taken: not at once again
        let by_itself = !back && !s.cancelled && end == 0 && s.closes();
        (s.end, s.inferred) = (Some(end), false);
        (s.cancel_out, s.recancel, s.asking) = (false, false, false);
        (s.life, s.due) = (None, None);
        if kind == Kind::Entry {
            // post-only: its coins can only have been bought at our price
            s.known = s.known.max(end);
            s.known_px = px;
        }
        self.limit_spent |= kind == Kind::StopLimit;
        if wrong {
            self.alarm(Alarm::Mismatch { id }, out);
        }
        // learned without its fill message
        self.count(i, i64::MIN, true, out);
        if kind == Kind::Entry {
            self.bought_unheard();
            self.fill_stamp_bound(stamp_ms);
        }
        if by_itself {
            self.close_refused(i, 0, at, out);
        }
    }

    /// A fill learned without its message was not after the order's death.
    fn fill_stamp_bound(&mut self, dead_ms: i64) {
        if !self.fill_heard && self.fill_ms.is_some_and(|f| f > dead_ms) {
            self.fill_ms = Some(dead_ms);
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the exchange's own fields, used in this file only"
    )]
    fn state(
        &mut self,
        i: usize,
        stamp_ms: i64,
        filled: Qty,
        px: Px,
        open: bool,
        at: Ns,
        out: &mut Out,
    ) {
        let entry_life = ns(self.plan.sig_ms + ENTRY_LIFE_MS);
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        let taken =
            s.kind == Kind::Market || s.kind == Kind::OwnStop && self.own == Some(OwnStop::Market);
        let (id, kind, maker) = (s.id, s.kind, !taken);
        // called dead by our own reading, and the exchange now states coins of it, or that it stands
        let returned = s.inferred && (open || filled > 0);
        let back = s.inferred && open;
        if back {
            (s.end, s.cancelled) = (None, false);
        }
        let under = !open && filled < s.done;
        (s.asking, s.told, s.inferred) = (false, true, false);
        if open {
            (s.stale, s.word_at) = (false, at);
        }
        if filled > 0 && filled >= s.known {
            (s.known, s.known_px) = (filled, px);
        }
        if !open {
            s.end = Some(filled.max(s.done));
            (s.cancel_out, s.recancel) = (false, false);
            (s.life, s.due) = (None, None);
        } else if s.end.is_none() {
            s.accepted = true;
            if s.cancelled {
                // it still stands: the cancel was refused, or lost
                s.recancel = true;
                s.due = Some(at + pause(s.refusals));
            } else {
                match kind {
                    Kind::Entry => s.life = s.life.or(Some(entry_life.max(at))),
                    Kind::StopLimit => s.life = s.life.or(Some(at + ns(STOP_WAIT_MS))),
                    Kind::Take => s.due = None,
                    Kind::OwnStop if !s.fired => s.due = None,
                    Kind::Market | Kind::OwnStop => s.due = Some(at + ns(ASK_MS)),
                }
            }
        }
        self.limit_spent |= kind == Kind::StopLimit;
        if under || (returned && kind == Kind::Entry) {
            self.alarm(Alarm::Mismatch { id }, out);
        }
        self.count(i, i64::MIN, maker, out);
        if kind == Kind::Entry {
            // it was there, and when is unheard: any print after the send may stop it
            if self.arrived.is_none() {
                self.arrive(self.plan.sig_ms);
            }
            self.bought_unheard();
            self.fill_stamp_bound(stamp_ms);
        }
    }

    /// The order was never there, or is refused for good: nothing of it will fill.
    fn dead_unsent(&mut self, i: usize, code: i32, at: Ns, out: &mut Out) {
        if self.slot(i).end.is_none() {
            self.lose_stop(i);
        }
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        if s.end.is_some() {
            return;
        }
        s.end = Some(s.done);
        s.inferred = true;
        (s.cancel_out, s.recancel, s.asking) = (false, false, false);
        (s.life, s.due) = (None, None);
        // one already given up for another is no new refusal
        if s.closes() && !s.stale {
            self.close_refused(i, code, at, out);
        }
    }

    /// A close that the exchange would not take, or let go unsold: again, with a growing pause.
    fn close_refused(&mut self, i: usize, code: i32, at: Ns, out: &mut Out) {
        let s = *self.slot(i);
        // sent before any news of a fill: expected; at once, at the fill's message (16A.11)
        if s.guess {
            return;
        }
        // the exchange's stop and the lot's own sale have both gone for the same coins
        let twice = code == OVER_POSITION
            && self.out_bps > 0
            && self
                .slots
                .iter()
                .any(|o| o.kind == Kind::OwnStop && o.id != EMPTY.id && (o.live() || o.done > 0));
        if !twice {
            self.close_fails = self.close_fails.saturating_add(1);
        }
        let wait = if code == BELOW_LEAST {
            ns(LEAST_AGAIN_MS)
        } else if code == OVERLOADED {
            overload_pause(self.close_fails)
        } else {
            pause(self.close_fails)
        };
        self.retry = Some(at + wait);
        self.limit_spent |= s.kind == Kind::StopLimit;
        let due = self.refused_told.is_none_or(|t| at - t >= ns(NAG_MS));
        if !twice && self.close_fails >= ALARM_AT && due {
            self.refused_told = Some(at);
            self.alarm(Alarm::Refused { id: s.id, code }, out);
        }
        if code == OVER_POSITION {
            // not a loss: we may hold less than our books say
            self.over = true;
            self.over_until = Some(at + ns(OVER_WAIT_MS));
            self.ask_position(at, out);
        }
    }

    fn ask_position(&self, at: Ns, out: &mut Out) {
        out.act(Act::AskPosition {
            coin: self.plan.coin,
            side: self.plan.side,
            sig_ms: at.div_euclid(NS_IN_MS),
        });
    }

    /// The exchange refused something about order `i`: the cancel, the question, or the send itself. It kills only an order of which the send
    /// is the one thing that can have been refused; after a question or a cancel the refusal may be a late copy of theirs.
    fn rejected(&mut self, i: usize, code: i32, at: Ns, out: &mut Out) {
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        if !s.in_doubt() {
            return;
        }
        // the hands' word that the stop never left: it may come after the cancel that the refused entry made
        if s.kind == Kind::OwnStop && !s.accepted && matches!(code, 0 | -1015) {
            return self.dead_unsent(i, code, at, out);
        }
        let id = s.id;
        if s.cancel_out && s.end.is_none() {
            s.cancel_out = false;
            s.refusals = s.refusals.saturating_add(1);
            let third = s.refusals == ALARM_AT;
            if code == UNKNOWN_ORDER {
                // an own stop that is not there has fired, or is gone: the exchange's word of it is waited for
                if s.kind == Kind::OwnStop {
                    s.life = None;
                }
                if !s.asking {
                    self.ask(i, at, out);
                }
            } else {
                // a lot's refused cancels are paced as its closes: 20 in a minute freely, then one a second
                if at - self.cancel_from >= ns(MINUTE_MS) {
                    (self.cancel_from, self.cancels_refused) = (at, 0);
                }
                self.cancels_refused = self.cancels_refused.saturating_add(1);
                let spent = self.cancels_refused > FAST_CLOSES;
                if code == OVERLOADED && s.refusals <= OVERLOAD_AT_ONCE && !spent {
                    self.send_cancel(i, at, at.div_euclid(NS_IN_MS), out);
                } else {
                    s.recancel = true;
                    let wait = if spent {
                        ns(AGAIN_MAX_MS)
                    } else if code == OVERLOADED {
                        overload_pause(s.refusals)
                    } else {
                        pause(s.refusals)
                    };
                    s.due = Some(at + wait);
                }
            }
            if third {
                self.alarm(Alarm::Refused { id, code }, out);
            }
        } else if s.asking {
            self.unanswered(i, at, out);
        } else if !s.accepted && !s.cancelled && s.asked_at == 0 && s.done == 0 && s.end.is_none() {
            // nothing but the send has been said to the exchange: the refusal can only be its
            if NO_STATUS.contains(&code) {
                self.ask(i, at, out);
            } else {
                self.dead_unsent(i, code, at, out);
            }
        }
    }

    /// A question that got no answer, or a refusal for one.
    fn unanswered(&mut self, i: usize, at: Ns, out: &mut Out) {
        let pause = self.ask_pause(i);
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        s.asking = false;
        s.fails = s.fails.saturating_add(1);
        if s.closes() && at - s.word_at >= ns(GIVE_UP_MS) {
            s.stale = true;
            self.limit_spent |= s.kind == Kind::StopLimit;
        }
        s.due = Some(at + pause);
        let (id, third) = (s.id, s.fails == ALARM_AT);
        if third {
            self.alarm(Alarm::Silent { id }, out);
        }
        if self.over {
            self.ask_position(at, out);
        }
    }

    /// The exchange knows no such order. It kills only one it never spoke of, and only twice, 3 s apart.
    fn unknown(&mut self, i: usize, stamp_ms: i64, at: Ns, out: &mut Out) {
        let pause = self.ask_pause(i);
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        // older than the question: a copy of an earlier answer
        if !s.asking || stamp_ms < s.asked_at.div_euclid(NS_IN_MS) {
            return;
        }
        s.asking = false;
        let ripe = s.sent_at + ns(ASK_MS);
        if s.heard_of() {
            s.doubted = s.doubted.saturating_add(1);
            if s.closes() && at - s.word_at >= ns(GIVE_UP_MS) {
                s.stale = true;
            }
            s.due = Some(at + pause);
            let (id, third) = (s.id, s.doubted == ALARM_AT);
            if third {
                self.alarm(Alarm::Silent { id }, out);
            }
            return;
        }
        if s.asked_at < ripe {
            s.due = Some(ripe.max(at + ns(AGAIN_MS)));
            return;
        }
        if s.closes() {
            s.stale = true;
            self.limit_spent |= s.kind == Kind::StopLimit;
        }
        match s.unknown {
            Some((asked, stamp))
                if s.asked_at >= asked + ns(UNKNOWN_APART_MS)
                    && stamp != stamp_ms
                    && s.end.is_none() =>
            {
                self.dead_unsent(i, 0, at, out);
            }
            first => {
                s.unknown = first.or(Some((s.asked_at, stamp_ms)));
                s.due = Some(at + ns(ASK_MS));
            }
        }
    }

    fn ask(&mut self, i: usize, at: Ns, out: &mut Out) {
        let (coin, pause) = (self.plan.coin, self.ask_pause(i));
        let s = self.slot(i);
        let (id, quiet_since) = (s.id, s.sent_at.max(s.nagged));
        if s.closes() && !s.settled() && at - quiet_since >= ns(NAG_MS) {
            self.alarm(Alarm::Silent { id }, out);
            if let Some(s) = self.slots.get_mut(i) {
                s.nagged = at;
            }
        }
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        out.act(Act::Ask {
            id: s.id,
            coin,
            sig_ms: at.div_euclid(NS_IN_MS),
        });
        (s.asking, s.asked_at, s.due) = (true, at, Some(at + pause));
    }

    fn send_cancel(&mut self, i: usize, at: Ns, sig_ms: i64, out: &mut Out) {
        let coin = self.plan.coin;
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        out.act(Act::Cancel {
            id: s.id,
            coin,
            sig_ms,
        });
        (s.cancelled, s.cancel_out, s.recancel) = (true, true, false);
        (s.life, s.due) = (None, Some(at + ns(ASK_MS)));
    }

    fn cancel(&mut self, i: usize, at: Ns, sig_ms: i64, out: &mut Out) {
        if self.slot(i).live() && !self.slot(i).cancelled {
            self.send_cancel(i, at, sig_ms, out);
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
        at: Ns,
        sig_ms: i64,
        ids: &mut Ids,
        out: &mut Out,
    ) {
        let guess = self.filled == 0;
        // the limit at the stop waits from its send until its arrival says otherwise; the others are asked about if nothing answers
        let (life, due) = if kind == Kind::StopLimit {
            (Some(ns(sig_ms + STOP_WAIT_MS)), None)
        } else {
            (None, Some(at + ns(ASK_MS)))
        };
        let old = *self.slot(i);
        if old.id != EMPTY.id && (old.closes() || old.kind == Kind::OwnStop) {
            if let Some(g) = self.gone.get_mut(self.n_gone % GONE) {
                *g = Gone {
                    id: old.id,
                    qty: old.qty,
                    heard: old.heard,
                    done: old.done,
                };
            }
            self.n_gone = self.n_gone.wrapping_add(1);
        }
        // an order between two words: the second confirms nothing
        self.stir = self.stir.max(at);
        let Some(s) = self.slots.get_mut(i) else {
            return;
        };
        *s = Slot {
            id: ids.take(),
            kind,
            qty,
            end: None,
            guess,
            sent_at: at,
            word_at: at,
            life,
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
            at_ms: at.div_euclid(NS_IN_MS),
        }));
    }

    /// What the state asks for now: nothing here depends on which event brought it.
    fn drive(&mut self, at: Ns, sig_ms: i64, ids: &mut Ids, out: &mut Out) {
        if self.colour_fired && self.exit.is_none() && self.open() > 0 {
            self.exit = Some(Exit::Colour);
        }
        let entry = *self.slot(ENTRY);
        let entry_over = entry.reserved() == 0;
        if self.own.is_some() {
            // the third is sold: its stop goes, the two thirds' stands
            let take = self.slot(TAKE);
            if take.kind == Kind::Take && take.qty > 0 && take.done >= take.qty {
                let third = self.third;
                let live = |s: &Slot| s.id == third && s.live() && !s.stale;
                if let Some(i) = self.slots.iter().position(live) {
                    self.drop_stop(i, at, sig_ms, out);
                }
            }
            self.restop(at, ids, out);
        }
        if let Some(why) = self.exit {
            // every exit first cancels the entry's rest and the take
            self.cancel(ENTRY, at, sig_ms, out);
            self.cancel(TAKE, at, sig_ms, out);
            self.leave_stops(why, at, sig_ms, out);
            if self.retry.is_none_or(|r| r <= at) {
                self.close(why, at, sig_ms, ids, out);
            }
        } else if entry_over
            && entry.priced()
            && self.open() > 0
            && self.plan.takes
            && !self.take_sent
        {
            self.take_sent = true;
            let rules = self.plan.rules;
            let qty = lots(self.filled / 3, rules.lot);
            let px = take_px(self.plan.side, self.first_px, rules.tick);
            if qty > 0 && usd_of(px, qty) >= rules.min_usd {
                self.put(TAKE, Kind::Take, px, qty, at, sig_ms, ids, out);
            }
        }
        if entry_over && self.guarded() == 0 {
            for i in TAKE..SLOTS {
                self.cancel(i, at, sig_ms, out);
            }
        }
        // whatever is in doubt and not merely resting has its time
        for i in 0..SLOTS {
            let pause = self.ask_pause(i);
            let Some(s) = self.slots.get_mut(i) else {
                continue;
            };
            let resting =
                s.kind == Kind::Take && s.accepted && !s.cancelled && s.live() || s.standing();
            if !s.in_doubt() {
                (s.life, s.due, s.asking) = (None, None, false);
            } else if s.due.is_none() && s.life.is_none() && !resting {
                s.due = Some(at + pause);
            }
        }
        // dead and adding up to zero: nothing more is asked
        if self.done() {
            self.retry = None;
            for s in &mut self.slots {
                (s.life, s.due) = (None, None);
            }
        }
    }

    /// How long after a question about order `i` the next one goes.
    fn ask_pause(&self, i: usize) -> Ns {
        let s = self.slot(i);
        let older = s.stale && self.slots.iter().any(|o| o.stale && o.sent_at > s.sent_at);
        ns(if older { STALE_ASK_MS } else { ASK_MS })
    }

    /// A closing slot to take: an empty one; else the oldest dead one whose two counts agree, one the exchange spoke for before one
    /// called dead by us; else one given up that the exchange does not know.
    fn free_slot(&self) -> Option<usize> {
        let closing = || TAKE + 1..SLOTS;
        closing()
            .filter(|&i| self.slot(i).reserved() == 0)
            .min_by_key(|&i| {
                let s = self.slot(i);
                (s.id != EMPTY.id, s.inferred, s.heard < s.done, s.id.0)
            })
            .or_else(|| closing().find(|&i| self.slot(i).stale && self.slot(i).unknown.is_some()))
    }

    /// The minute's free closes are spent: when the next may go.
    fn too_soon(&mut self, at: Ns) -> Option<Ns> {
        if at - self.minute_from >= ns(MINUTE_MS) {
            (self.minute_from, self.minute_closes) = (at, 0);
        }
        let next = self.last_close + ns(AGAIN_MAX_MS);
        (self.minute_closes >= FAST_CLOSES && at < next).then_some(next)
    }

    fn one_close(&mut self, at: Ns) {
        self.minute_closes = self.minute_closes.saturating_add(1);
        self.last_close = at;
    }

    /// The coins that nothing reserves go out.
    fn close(&mut self, why: Exit, at: Ns, sig_ms: i64, ids: &mut Ids, out: &mut Out) {
        let beside = self.beside();
        let reserved: Qty = self
            .slots
            .iter()
            .skip(TAKE)
            .filter(|s| !(s.stale || beside && s.kind == Kind::OwnStop))
            .map(Slot::reserved)
            .sum();
        let entry = self.slot(ENTRY);
        // the stop crossed before the news of the fill: the close goes for the whole order
        let guess = why == Exit::Stop && self.filled == 0 && !self.guessed && entry.reserved() > 0;
        let qty = if guess {
            entry.qty - reserved
        } else {
            self.guarded() - reserved
        };
        if qty <= 0 {
            return;
        }
        if let Some(next) = self.too_soon(at) {
            self.retry = Some(next);
            return;
        }
        // refused as over the position: an order in doubt has likely sold these coins, and its fate or the account's word comes first.
        // A word that differs is waited for: closes sent on would keep it from ever being believed (coins closed by no order of
        // ours, as by the stop that rests on the exchange). The wait ends by itself: the lists may answer nothing for minutes
        let doubt = || {
            let sells = |s: &Slot| s.closes() || s.kind == Kind::OwnStop;
            self.slots.iter().any(|s| sells(s) && s.reserved() > 0)
        };
        let waits = self.over_until.is_some_and(|t| at < t);
        if self.over && waits && (self.word.is_some() || doubt()) {
            return;
        }
        let standing = self
            .slots
            .iter()
            .any(|s| s.kind == Kind::StopLimit && !s.stale && s.reserved() > 0);
        let Some(free) = self.free_slot() else {
            self.retry = Some(at + ns(AGAIN_MAX_MS));
            return;
        };
        self.guessed |= guess;
        self.one_close(at);
        if why == Exit::Stop && !self.limit_spent && !standing {
            let base = self.stop_base();
            let px = stop_order_px(self.plan.side, base, self.plan.stop, self.plan.rules.tick);
            self.put(free, Kind::StopLimit, px, qty, at, sig_ms, ids, out);
        } else {
            self.put(free, Kind::Market, 0, qty, at, sig_ms, ids, out);
        }
    }
}

#[cfg(test)]
mod tests;
