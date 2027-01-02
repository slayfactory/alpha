//! M9: the loop. [`Timed`] events in, [`Out`] orders out (spec 5, 7.2, 8, 12 - 15, 16A).
//!
//! **Driving it** ([`Core`]): at one `at` the answers come first, then the prints, then the clock. Clear `Out` before each event. While
//! [`Bot::deadline`] is not after the time now, give a [`Event::Clock`]: one clock event serves **one coin** (so a bar's end that many lots
//! wait for, or the flattening after a silence, never overfills `Out`), and the deadline stays in the past until all are served.
//!
//! Only the print's own coin is touched by a print. What the clock is wanted for is two short lists: the coins with a bounce waiting for 1 ms of
//! silence, and the coins with a lot. Everything is made at [`Bot::new`]; nothing allocates after it.
//!
//! The checks before a send, in this order (each a [`Note::Bounce`] with its [`Why`]): blind (silence, the warm-up, lost prints), late (16A.13),
//! not traded (16A.3 - 4), not ours (1.3, 1.6), busy (16A.6), off (15), room (16A.5), too small (16A.10).
//!
//! **Nothing is dropped silently.** A lot that is [`Lot::done`] (every order dead, the coins adding up to zero) keeps its place until a new
//! lot of its coin and side needs it: a fill heard after all counts and brings it back. Coins of an order no lot holds are an
//! [`Alarm::Orphan`] and asked about; a word about no coin is an [`Alarm::Stranger`]. The account's own word ([`Event::Position`]) goes to the
//! lot of its coin and side, or to a new one made for coins only the account knows of.
//!
//! **Blind** until this coin's 1 040 s of bars are whole (from its first print, or the first after a silence). A long on an off-list coin also
//! waits for its 240 closed minutes; a list coin does not read them.

use crate::bars::{Bars, Colour, Macd};
use crate::blow::{Blow, Bounce};
use crate::coin::{listed, toward_extreme, Rules, Still};
use crate::exits::{Exit, Ids, Lot, Plan};
use crate::size::{self, coins, fits, stop_share, Risk, StopShare};
use crate::types::{
    usd_of, Act, Alarm, Answer, Coin, Event, Note, Ns, OrderId, Out, OwnStop, Print, Px, Qty, Said,
    Side, Timed, Usd, Why, NO_COIN, NS_IN_MS,
};

/// 1.6: completed minutes before the stick's minute that a still coin needs behind it.
const STILL_MINUTES: i64 = 240;
/// The warm-up of the exit's MACD: what a coin with lost prints waits (40 x 104 bars of 0.25 s).
const WARM_MS: i64 = 1_040_000;
const MINUTE_MS: i64 = 60_000;
/// The last orders sent, to name the coin of an answer no lot holds.
const RECENT: usize = 1_024;

/// Version 4's values are the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Dollars: the 5 $ of risk, the 500 $ of one order and of the room, the deposit, border x1 / x2, flat 20 $ or the full rule.
    pub size: size::Settings,
    /// Where the 0.25-s grid starts past the quarter second (0.4: the engine's first grid is 125).
    pub bar_off_ms: i64,
    /// The clock closes a bar of a coin with a lot this long after its end, so that prints still on the road are in it (16A.11). 0 in a
    /// replay; live it is the feed's 99th percentile.
    pub bar_close_ms: i64,
    /// News older than this sends nothing (16A.13).
    pub late_ms: i64,
    /// No print of any coin for this long: cancel all, sell all, warm up again. `None` = off (a replay of a few coins).
    pub silence_ms: Option<i64>,
    /// A list order under this is not sent; 0 = only the exchange's smallest order holds.
    pub min_list: Usd,
    /// Write down the 3 - 5 % sticks (never sent).
    pub sticks: bool,
    /// Every lot's stop lies on the exchange from its entry on ([`Lot::arm`]); `None` = the bot sells at the level itself.
    pub own_stop: Option<OwnStop>,
    /// `own_stop_out`: the exchange's stop stands this far beyond the lot's level, bps.
    pub own_stop_out: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            size: size::Settings::default(),
            bar_off_ms: 125,
            bar_close_ms: 0,
            late_ms: 16,
            silence_ms: Some(1_000),
            min_list: 0,
            sticks: true,
            own_stop: None,
            own_stop_out: 0,
        }
    }
}

/// The dollars resting in the book between the extreme and the stop, for the border of 8.3; `None` = no usable book (full size, 16A.7).
pub trait Depth {
    fn behind(&mut self, coin: Coin, side: Side, extreme: Px, stop: Px, sig_ms: i64)
        -> Option<Usd>;
}

/// No depth feed: every order full.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoDepth;

impl Depth for NoDepth {
    fn behind(&mut self, _: Coin, _: Side, _: Px, _: Px, _: i64) -> Option<Usd> {
        None
    }
}

/// What the replay and the live program drive the core by.
pub trait Core {
    fn on(&mut self, t: Timed, out: &mut Out);
    /// When the core wants an [`Event::Clock`], if it does.
    fn deadline(&self) -> Option<Ns> {
        None
    }
    /// Prints of this coin were lost and no connection filled them: the coin is blind until whole again.
    fn hole(&mut self, _coin: Coin, _at: Ns) {}
    /// Why the side's lot is being sold, where it is: a reader's word for a market exit just asked.
    fn closing(&self, _coin: Coin, _side: Side) -> Option<Exit> {
        None
    }
}

struct Held {
    lot: Lot,
    /// Dollars sent and dollars of the paper count (15), for the brake.
    sent: Usd,
    paper: Usd,
    small: bool,
    /// The launch rule has counted it (15), or never will.
    counted: bool,
}

/// What makes the core refuse a send `Blind`, and how much longer: the send's own check, the census and the record ask it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blind {
    /// No print of it since the start or the last silence.
    NoPrint,
    /// Lost prints: the 1 040 s after the hole.
    Hole { left_s: i64 },
    /// The 1 040 s of bars (they close by the prints: at 0 the last is still to close).
    WarmUp { left_s: i64 },
    /// A long on a coin off the list: the 240 closed minutes.
    Minutes { left_min: i64 },
}

struct CoinState {
    rules: Rules,
    bars: Bars,
    wave: Macd,
    exit: Macd,
    blow: Blow,
    still: Still,
    /// Long, short. Boxed once at the start: a lot is large and most prints meet none, so the coins stay close together.
    lots: Box<[Option<Held>; 2]>,
    warm: bool,
    /// An id of its prints is missing.
    gap: bool,
    /// Left out of the pool by the living list (В-409): no new entry.
    out: bool,
    /// The first print of this warm-up.
    since_ms: Option<i64>,
    /// The newest unbroken run of past minutes given by [`Bot::past_closes`]: (first, last).
    past: Option<(i64, i64)>,
    blind_until_ms: i64,
    /// Behind [`Bot::epoch`] = what it knows is from before a silence.
    epoch: u32,
    pending: bool,
    active: bool,
    /// The newest print's price: what coins only the account knows of are counted at.
    last_px: Px,
    /// Why the last send of each side was refused `Blind`.
    why: [Option<Blind>; 2],
    /// How long after its end a bar is closed by the clock.
    close_ms: i64,
    /// [`CoinState::lots_due`] as of the last [`Bot::sync`]: every path that touches a lot ends there.
    due: Option<Ns>,
}

fn macds() -> (Macd, Macd) {
    (Macd::new(6, 52, 21), Macd::new(12, 104, 42))
}

impl CoinState {
    fn new(rules: Rules, set: &Settings) -> CoinState {
        let (wave, exit) = macds();
        CoinState {
            rules,
            bars: Bars::new(set.bar_off_ms),
            wave,
            exit,
            blow: if set.sticks {
                Blow::with_sticks()
            } else {
                Blow::new()
            },
            still: Still::default(),
            lots: Box::new([None, None]),
            warm: false,
            gap: false,
            out: false,
            since_ms: None,
            past: None,
            blind_until_ms: i64::MIN,
            epoch: 0,
            pending: false,
            active: false,
            due: None,
            last_px: 0,
            why: [None; 2],
            close_ms: set.bar_close_ms,
        }
    }

    /// The warm-up starts again. The lots stay: they are on their way out.
    fn forget(&mut self, set: &Settings) {
        (self.wave, self.exit) = macds();
        self.bars = Bars::new(set.bar_off_ms);
        self.blow.reset();
        self.still = Still::default();
        self.warm = false;
        self.since_ms = None;
        self.past = None;
    }

    /// The bars that the print or the clock closes go to the wave, the blow and the lots' colour.
    fn close_bars(&mut self, print: Option<&Print>, at: Ns, ids: &mut Ids, out: &mut Out) {
        let active = self.active;
        let (wave, exit, blow, lots, warm) = (
            &mut self.wave,
            &mut self.exit,
            &mut self.blow,
            &mut self.lots,
            &mut self.warm,
        );
        let closed = |end: i64, close: Px| {
            blow.on_bar(&wave.push(end, close));
            let bar = exit.push(end, close);
            *warm |= bar.hist.is_some();
            if active {
                for held in lots.iter_mut().flatten() {
                    held.lot.on_bar(&bar, at, ids, out);
                }
            }
        };
        match print {
            Some(p) => self.bars.on_print(p.t_ms, p.px, closed),
            None => self
                .bars
                .close_until(at.div_euclid(NS_IN_MS) - self.close_ms, closed),
        }
    }

    /// When the clock is wanted for this coin's lots: their own times, and the bar's end while one waits for the colour (11.4).
    fn lots_due(&self) -> Option<Ns> {
        let mut due = None;
        for held in self.lots.iter().flatten() {
            due = sooner(due, held.lot.deadline());
            if held.lot.exit().is_none() && held.lot.open() > 0 {
                let end = self.bars.next_end_ms();
                let end = end.map(|ms| ms.saturating_add(self.close_ms));
                due = sooner(due, end.map(|ms| ms.saturating_mul(NS_IN_MS)));
            }
        }
        due
    }
}

/// The side's place in the reasons of the last refusals.
fn keep(why: &mut [Option<Blind>; 2], side: Side, told: Blind) {
    let [long, short] = why;
    *(if side == Side::Short { short } else { long }) = Some(told);
}

/// Silence, lost prints, the warm-up: what holds a coin whatever is sent. `stale` = nothing of it since a silence.
fn cold(c: &CoinState, stale: bool, ms: i64) -> Option<Blind> {
    let left = |until: i64| (until - ms + 999).div_euclid(1_000).max(0);
    if ms < c.blind_until_ms {
        return Some(Blind::Hole {
            left_s: left(c.blind_until_ms),
        });
    }
    match c.since_ms {
        Some(since) if !stale && !c.warm => Some(Blind::WarmUp {
            left_s: left(since.saturating_add(WARM_MS)),
        }),
        Some(_) if !stale => None,
        _ => Some(Blind::NoPrint),
    }
}

/// 1.6: a long off the list needs its completed minutes behind it; `heard` = the first print of any coin since the last silence.
fn young(c: &CoinState, heard: Option<i64>, blow_ms: i64) -> Option<Blind> {
    let minutes = |ms: i64| ms.div_euclid(MINUTE_MS);
    let mut since = minutes(c.since_ms.unwrap_or(blow_ms));
    if let (Some((from, to)), Some(heard)) = (c.past, heard) {
        if to + 1 >= minutes(heard) {
            since = since.min(from);
        }
    }
    let behind = minutes(blow_ms) - since;
    (behind <= STILL_MINUTES).then_some(Blind::Minutes {
        left_min: STILL_MINUTES + 1 - behind,
    })
}

fn sooner(a: Option<Ns>, b: Option<Ns>) -> Option<Ns> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn drop_from(list: &mut Vec<u16>, coin: u16) {
    if let Some(i) = list.iter().position(|&c| c == coin) {
        list.swap_remove(i);
    }
}

pub struct Bot<D: Depth = NoDepth> {
    set: Settings,
    depth: D,
    coins: Vec<CoinState>,
    ids: Ids,
    recent: Box<[(OrderId, u16)]>,
    risk: Risk,
    /// Coins whose blow waits for 1 ms of silence.
    pending: Vec<u16>,
    /// Coins with a lot or a resting entry.
    active: Vec<u16>,
    /// Coins still to flatten after a silence, one a clock event.
    flat: Vec<u16>,
    flat_at: Ns,
    last_print_at: Option<Ns>,
    /// The first print of any coin since the last silence: from here on a coin with no print had no trade.
    heard_since_ms: Option<i64>,
    /// Silence: from its finding until the next print.
    silent: bool,
    epoch: u32,
    /// Silences heard since the start.
    silences: u64,
}

impl Bot<NoDepth> {
    /// `rules` of the coins in the order of their [`Coin`] index.
    pub fn new(set: Settings, rules: &[Rules]) -> Self {
        Bot::with_depth(set, rules, NoDepth)
    }
}

impl<D: Depth> Bot<D> {
    pub fn with_depth(set: Settings, rules: &[Rules], depth: D) -> Self {
        let n = rules.len().min(usize::from(u16::MAX));
        Bot {
            coins: rules
                .iter()
                .take(n)
                .map(|&r| CoinState::new(r, &set))
                .collect(),
            set,
            depth,
            ids: Ids::default(),
            recent: vec![(OrderId(0), 0); RECENT].into_boxed_slice(),
            risk: Risk::default(),
            pending: Vec::with_capacity(n),
            active: Vec::with_capacity(n),
            flat: Vec::with_capacity(n),
            flat_at: 0,
            last_print_at: None,
            heard_since_ms: None,
            silent: false,
            epoch: 0,
            silences: 0,
        }
    }

    /// The book the size is judged by (8.3).
    pub fn depth(&self) -> &D {
        &self.depth
    }

    /// The new day's list and the exchange's new file. An open lot keeps the rules it was sent with.
    pub fn set_rules(&mut self, coin: Coin, rules: Rules) {
        if let Some(c) = self.coins.get_mut(usize::from(coin.0)) {
            c.rules = rules;
        }
    }

    /// `out` = the coin is left out of the pool: no new entry of it until this is taken back. Its lots run on.
    pub fn set_out(&mut self, coin: Coin, out: bool) {
        if let Some(c) = self.coins.get_mut(usize::from(coin.0)) {
            c.out = out;
        }
    }

    pub fn is_out(&self, coin: Coin) -> bool {
        self.coins.get(usize::from(coin.0)).is_some_and(|c| c.out)
    }

    /// A coin that was not heard is again: it warms up as a new listing does. Call it only for a coin with no lot alive.
    pub fn renew(&mut self, coin: Coin) {
        let epoch = self.epoch;
        if let Some(c) = self.coins.get_mut(usize::from(coin.0)) {
            c.forget(&self.set);
            c.epoch = epoch;
            c.gap = false;
            c.pending = false;
            c.last_px = 0;
            c.why = [None; 2];
            c.blind_until_ms = i64::MIN;
            drop_from(&mut self.pending, coin.0);
        }
    }

    /// `on` = an id of the coin's prints is missing: no send of it until this is taken back.
    pub fn set_gap(&mut self, coin: Coin, on: bool) {
        if let Some(c) = self.coins.get_mut(usize::from(coin.0)) {
            c.gap = on;
        }
    }

    /// Is a lot or a resting entry of the coin alive?
    /// Why the last send of this coin and side was refused `Blind`.
    pub fn why_blind(&self, coin: Coin, side: Side) -> Option<Blind> {
        let c = self.coins.get(usize::from(coin.0))?;
        let [long, short] = c.why;
        if side == Side::Short {
            short
        } else {
            long
        }
    }

    /// What holds a long of this coin at `ms` of the exchange; `None` = nothing does (the rules aside).
    pub fn blind_at(&self, coin: Coin, ms: i64) -> Option<Blind> {
        let c = self.coins.get(usize::from(coin.0))?;
        let stale = self.silent || c.epoch != self.epoch;
        cold(c, stale, ms).or_else(|| {
            let list = listed(c.rules.step80, c.last_px);
            young(c, self.heard_since_ms, ms).filter(|_| !list)
        })
    }

    /// The rules of a place of the table; `None` = no coin has taken it yet.
    pub fn rules_of(&self, coin: Coin) -> Option<Rules> {
        let c = self.coins.get(usize::from(coin.0))?;
        (c.rules != Rules::default() || c.last_px > 0).then_some(c.rules)
    }

    /// Does the coin read past minutes (traded, off the list at its last price or with none)? `Some(true)` = it has printed.
    /// `None` = it does not.
    pub fn reads_past(&self, coin: Coin) -> Option<bool> {
        let c = self.coins.get(usize::from(coin.0))?;
        let printed = c.last_px > 0;
        let list = printed && listed(c.rules.step80, c.last_px);
        (c.rules.traded && !c.rules.foreign && !list).then_some(printed)
    }

    /// Silences heard since the start (16A.13).
    pub fn silences(&self) -> u64 {
        self.silences
    }

    /// Has any coin printed since the start or the last silence?
    pub fn heard(&self) -> bool {
        self.heard_since_ms.is_some()
    }

    /// Places of the table.
    pub fn room(&self) -> usize {
        self.coins.len()
    }

    /// A coin of the traded pool, as a dummy order asks (`bot/hands`): its last print and its least order, $.
    pub fn pooled(&self, coin: Coin) -> Option<(Px, Usd)> {
        let c = self.coins.get(usize::from(coin.0))?;
        (c.rules.traded && !c.rules.foreign && !c.out).then_some((c.last_px, c.rules.min_usd))
    }

    /// A move of `percent` or more inside the blow window as the sticks read it, as a trigger dummy asks (`bot/hands`): the
    /// lot side it offers, the reference, the furthest print and the last one. Reads only.
    pub fn blow_of(&self, coin: Coin, percent: i64) -> Option<(Side, Px, Px, Px)> {
        let c = self.coins.get(usize::from(coin.0))?;
        (c.epoch == self.epoch).then(|| c.blow.moved(percent))?
    }

    pub fn holds(&self, coin: Coin) -> bool {
        self.coins
            .get(usize::from(coin.0))
            .is_some_and(|c| c.lots.iter().flatten().any(|h| !h.lot.done()))
    }

    /// Why the lot of this coin and side is closing, for the record.
    pub fn closing(&self, coin: Coin, side: Side) -> Option<Exit> {
        let lots = &self.coins.get(usize::from(coin.0))?.lots;
        lots.get(usize::from(side == Side::Short))?
            .as_ref()?
            .lot
            .exit()
    }

    /// A coin's past closes for 1.6, `(open time of the minute, close)` in any order, 0 = a minute with no print. Minutes from
    /// that of `now_ms`, when they were asked for, on are not taken. They count as history only as far as they reach, without a
    /// hole, the minute the listening began in. Allocates; call it before or between events.
    pub fn past_closes(&mut self, coin: Coin, now_ms: i64, closes: &[(i64, Px)]) {
        let Some(c) = self.coins.get_mut(usize::from(coin.0)) else {
            return;
        };
        if c.epoch != self.epoch {
            c.forget(&self.set);
            c.epoch = self.epoch;
        }
        let running = now_ms.div_euclid(MINUTE_MS);
        let mut minutes = Vec::with_capacity(closes.len());
        for &(open_ms, close) in closes {
            let minute = open_ms.div_euclid(MINUTE_MS);
            if minute < running {
                c.still.past(minute, close);
                minutes.push(minute);
            }
        }
        if let Some((from, to)) = c.past {
            minutes.extend(from..=to);
        }
        minutes.sort_unstable();
        minutes.dedup();
        let Some(&last) = minutes.last() else {
            return;
        };
        let mut first = last;
        for &m in minutes.iter().rev() {
            if m < first - 1 {
                break;
            }
            first = m;
        }
        c.past = Some((first, last));
    }

    /// The brake and the launch rule: they live on disk (14).
    pub fn risk(&self) -> Risk {
        self.risk
    }

    pub fn set_risk(&mut self, risk: Risk) {
        self.risk = risk;
    }

    /// A result the core did not book goes to the brake (14): a sale by the guard or a resting stop, or what a restart closed.
    pub fn brake_takes(&mut self, usd: Usd) {
        self.risk.beside(&self.set.size, usd);
    }

    /// New orders are numbered after `last`: the numbers of an earlier run's orders are not used again (the hands give it at the start).
    pub fn set_last_id(&mut self, last: u32) {
        self.ids.0 = self.ids.0.max(last);
    }

    /// Is order `id` over for the core: no lot holds it alive? The hands forget an order only then.
    pub fn dead(&self, id: OrderId) -> bool {
        !self.held().any(|h| h.lot.alive(id))
    }

    /// Lots and resting entries.
    pub fn lots(&self) -> usize {
        self.held().filter(|h| !h.lot.done()).count()
    }

    /// What they take of the 500 $ (16A.5).
    pub fn held_usd(&self) -> Usd {
        self.held()
            .fold(0, |sum, h| sum.saturating_add(h.lot.held_usd()))
    }

    fn held(&self) -> impl Iterator<Item = &Held> {
        self.active
            .iter()
            .filter_map(|&c| self.coins.get(usize::from(c)))
            .flat_map(|c| c.lots.iter().flatten())
    }

    /// One event. The caller clears `out` before it.
    pub fn on(&mut self, t: &Timed, out: &mut Out) {
        match t.ev {
            Event::Answer(a) => self.answer(&a, t.at, out),
            Event::Print(p) => self.print(&p, t.at, out),
            Event::Clock => self.clock(t.at, out),
            Event::Position {
                coin,
                side,
                qty,
                stamp_ms,
                asked,
            } => self.position((coin.0, side), qty, (stamp_ms, asked), t.at, out),
        }
        for act in out.acts() {
            if let Act::Send(o) = act {
                if let Some(r) = self.recent.get_mut(o.id.0 as usize % RECENT) {
                    *r = (o.id, o.coin.0);
                }
            }
        }
    }

    pub fn deadline(&self) -> Option<Ns> {
        let mut due = self.silence_due();
        if !self.flat.is_empty() {
            due = sooner(due, Some(self.flat_at));
        }
        for &c in &self.pending {
            let c = self.coins.get(usize::from(c));
            due = sooner(due, c.and_then(|c| c.blow.deadline()));
        }
        for &c in &self.active {
            let c = self.coins.get(usize::from(c));
            due = sooner(due, c.and_then(|c| c.due));
        }
        due
    }

    /// Prints of this coin were lost: blind for a warm-up. The stop, the colour and the exits of an open lot go on.
    pub fn hole(&mut self, coin: Coin, at: Ns) {
        if let Some(c) = self.coins.get_mut(usize::from(coin.0)) {
            c.blind_until_ms = at.div_euclid(NS_IN_MS).saturating_add(WARM_MS);
        }
    }

    fn silence_due(&self) -> Option<Ns> {
        let ms = self.set.silence_ms?;
        if self.silent {
            return None;
        }
        self.last_print_at
            .map(|at| at.saturating_add(ms.saturating_mul(NS_IN_MS)))
    }

    /// 16A.13: cancel all and sell all (by the clock events that follow), then blind until each coin is warm again.
    fn hear_silence(&mut self, at: Ns) {
        if self.silence_due().is_some_and(|due| at >= due) {
            self.silent = true;
            self.silences += 1;
            self.heard_since_ms = None;
            self.epoch = self.epoch.wrapping_add(1);
            self.flat.clear();
            self.flat.extend_from_slice(&self.active);
            self.flat_at = at;
        }
    }

    fn answer(&mut self, a: &Answer, at: Ns, out: &mut Out) {
        for n in 0..self.active.len() {
            let Some(&coin) = self.active.get(n) else {
                return;
            };
            if self.answered(coin, a, at, out) {
                return;
            }
        }
        // a lot that was done and has not given up its place
        let coin = self.sent_on(a.id);
        if coin == NO_COIN || !self.answered(coin.0, a, at, out) {
            self.stranger(a, coin, at, out);
        }
    }

    /// Whether a lot of this coin holds the order.
    fn answered(&mut self, coin: u16, a: &Answer, at: Ns, out: &mut Out) -> bool {
        let Some(c) = self.coins.get_mut(usize::from(coin)) else {
            return false;
        };
        for held in c.lots.iter_mut().flatten() {
            let before = out.notes().count();
            if !held.lot.on_answer(a, at, &mut self.ids, out) {
                continue;
            }
            // closed pieces go to the brake (14)
            for note in out.notes().skip(before) {
                if let Note::Closed { usd, .. } = *note {
                    self.risk.piece(&self.set.size, usd, held.sent, held.paper);
                }
            }
            self.wake(coin);
            return true;
        }
        false
    }

    /// The coin an order of ours was sent on, while it is among the last.
    fn sent_on(&self, id: OrderId) -> Coin {
        self.recent
            .get(id.0 as usize % RECENT)
            .filter(|r| r.0 == id)
            .map_or(NO_COIN, |r| Coin(r.1))
    }

    /// A lot of this coin was touched: it may be open again.
    fn wake(&mut self, coin: u16) {
        if let Some(c) = self.coins.get_mut(usize::from(coin)) {
            if !c.active {
                c.active = true;
                self.active.push(coin);
            }
        }
        self.sync(coin);
    }

    /// The account's word about one coin and side.
    fn position(&mut self, of: (u16, Side), qty: Qty, told: (i64, Ns), at: Ns, out: &mut Out) {
        let ((coin, side), (stamp_ms, asked)) = (of, told);
        let Some(c) = self.coins.get_mut(usize::from(coin)) else {
            return;
        };
        let Some(slot) = c.lots.get_mut(usize::from(side == Side::Short)) else {
            return;
        };
        if slot.is_none() {
            if qty <= 0 {
                return;
            }
            let plan = Plan {
                coin: Coin(coin),
                side,
                px: c.last_px,
                qty: 0,
                stop: stop_share(c.last_px, c.last_px),
                rules: c.rules,
                takes: false,
                sig_ms: at.div_euclid(NS_IN_MS),
            };
            *slot = Some(Held {
                lot: Lot::orphan(plan, Colour::new(side, i64::MAX), &mut self.ids),
                sent: 0,
                paper: 0,
                small: false,
                counted: true,
            });
        }
        if let Some(held) = slot {
            held.lot
                .on_position(qty, stamp_ms, asked, at, &mut self.ids, out);
        }
        self.wake(coin);
    }

    /// An answer no lot holds: a man is told, and a fill is asked about.
    fn stranger(&self, a: &Answer, coin: Coin, at: Ns, out: &mut Out) {
        let moved = match a.said {
            Said::Filled { .. } => true,
            Said::State { filled, .. } => filled > 0,
            _ => false,
        };
        out.note(Note::Alarm {
            coin,
            what: if moved {
                Alarm::Orphan { id: a.id }
            } else {
                Alarm::Stranger { id: a.id }
            },
        });
        if matches!(a.said, Said::Filled { .. }) && coin != NO_COIN {
            out.act(Act::Ask {
                id: a.id,
                coin,
                sig_ms: at.div_euclid(NS_IN_MS),
            });
        }
    }

    fn print(&mut self, p: &Print, at: Ns, out: &mut Out) {
        self.hear_silence(at);
        self.silent = false;
        self.last_print_at = Some(at);
        let coin = p.coin.0;
        let Some(c) = self.coins.get_mut(usize::from(coin)) else {
            return;
        };
        if c.epoch != self.epoch {
            c.forget(&self.set);
            c.epoch = self.epoch;
        }
        c.since_ms.get_or_insert(p.t_ms);
        self.heard_since_ms.get_or_insert(p.t_ms);
        c.last_px = p.px;
        c.close_bars(Some(p), at, &mut self.ids, out);
        c.still.print(p.t_ms, p.px);
        if c.active {
            for held in c.lots.iter_mut().flatten() {
                held.lot.on_print(p, at, &mut self.ids, out);
            }
        }
        // the bounce belongs to the ms before this print
        let bounces = c.blow.on_print(p, at);
        let sticks = c.blow.sticks();
        self.turned(coin, bounces, sticks, at, out);
    }

    fn turned(
        &mut self,
        coin: u16,
        bounces: [Option<Bounce>; 2],
        sticks: [Option<Bounce>; 2],
        at: Ns,
        out: &mut Out,
    ) {
        for s in sticks.iter().flatten() {
            out.note(Note::Stick {
                coin: Coin(coin),
                side: s.side,
                sig_ms: s.sig_ms,
                reference: s.reference,
                extreme: s.extreme,
            });
        }
        for b in bounces.iter().flatten() {
            let sent = self.send(coin, b, at, out);
            let (entry, sized) = match sent {
                Ok((id, sized)) => (Ok(id), Some(sized)),
                Err(why) => (Err(why), None),
            };
            out.note(Note::Bounce {
                coin: Coin(coin),
                side: b.side,
                sig_ms: b.sig_ms,
                reference: b.reference,
                extreme: b.extreme,
                sent: entry,
            });
            if let Some(sized) = sized {
                out.note(sized);
            }
        }
        self.sync(coin);
    }

    /// The checks of a send and the send.
    fn send(
        &mut self,
        coin: u16,
        b: &Bounce,
        at: Ns,
        out: &mut Out,
    ) -> Result<(crate::types::OrderId, Note), Why> {
        let open = self.held_usd();
        let c = self
            .coins
            .get_mut(usize::from(coin))
            .ok_or(Why::NotTraded)?;
        if c.rules.foreign {
            return Err(Why::NotCrypto);
        }
        let k = usize::from(b.side == Side::Short);
        let stale = self.silent || c.epoch != self.epoch;
        if let Some(why) = cold(c, stale, b.sig_ms) {
            keep(&mut c.why, b.side, why);
            return Err(Why::Blind);
        }
        if c.gap {
            return Err(Why::Gap);
        }
        let age = at.saturating_sub(b.sig_ms.saturating_mul(NS_IN_MS));
        if age > self.set.late_ms.saturating_mul(NS_IN_MS) {
            return Err(Why::Late);
        }
        let rules = c.rules;
        if !rules.traded || c.out {
            return Err(Why::NotTraded);
        }
        let px = toward_extreme(b.side, b.extreme, rules.tick);
        let list = listed(rules.step80, px);
        if !list {
            if b.side != Side::Long {
                return Err(Why::NotOurs);
            }
            if let Some(why) = young(c, self.heard_since_ms, b.blow_ms) {
                keep(&mut c.why, b.side, why);
                return Err(Why::Blind);
            }
            if !c.still.quiet(b.blow_ms) {
                return Err(Why::NotOurs);
            }
        }
        let slot = c.lots.get_mut(k).ok_or(Why::Busy)?;
        if slot.as_ref().is_some_and(|h| !h.lot.done()) {
            return Err(Why::Busy);
        }
        let stop: StopShare = stop_share(b.reference, b.extreme);
        let behind = if list || self.set.size.border.stills {
            let level = i128::from(px)
                * (i128::from(stop.den) - i128::from(b.side.sign()) * i128::from(stop.num))
                / i128::from(stop.den.max(1));
            let level = Px::try_from(level).unwrap_or(px);
            self.depth
                .behind(Coin(coin), b.side, b.extreme, level, b.sig_ms)
        } else {
            None
        };
        let size =
            size::size(&self.set.size, &self.risk, b.side, list, stop, behind).ok_or(Why::Off)?;
        let qty = coins(size.sent, px, rules.lot);
        let usd = usd_of(px, qty);
        if !fits(&self.set.size, open, 0, usd) {
            return Err(Why::NoRoom);
        }
        if qty <= 0 || usd < rules.min_usd || (list && usd < self.set.min_list) {
            return Err(Why::TooSmall);
        }
        let mut colour = Colour::new(b.side, i64::MAX);
        c.exit.seed(&mut colour);
        let plan = Plan {
            coin: Coin(coin),
            side: b.side,
            px,
            qty,
            stop,
            rules,
            takes: list,
            sig_ms: b.sig_ms,
        };
        let mut lot = Lot::send(plan, colour, &mut self.ids, out);
        let id = lot.entry_id();
        if let Some(kind) = self.set.own_stop {
            lot.stand_out(self.set.own_stop_out);
            lot.arm(kind, at, &mut self.ids, out);
        }
        *slot = Some(Held {
            lot,
            sent: size.sent,
            paper: size.paper,
            small: size.small,
            counted: false,
        });
        if !c.active {
            c.active = true;
            self.active.push(coin);
        }
        let sized = Note::Sized {
            id,
            full: size.full,
            sent: size.sent,
            beside_book: size.behind,
            brake: size.brake,
        };
        Ok((id, sized))
    }

    /// One coin's work of those that are due.
    fn clock(&mut self, at: Ns, out: &mut Out) {
        self.hear_silence(at);
        if let Some(coin) = self.flat.pop() {
            if let Some(c) = self.coins.get_mut(usize::from(coin)) {
                for held in c.lots.iter_mut().flatten() {
                    held.lot.flatten(at, &mut self.ids, out);
                }
            }
            self.sync(coin);
            return;
        }
        let due = |d: Option<Ns>| d.is_some_and(|d| d <= at);
        let coins = &self.coins;
        let blow = self
            .pending
            .iter()
            .copied()
            .find(|&c| due(coins.get(usize::from(c)).and_then(|c| c.blow.deadline())));
        if let Some(coin) = blow {
            if let Some(c) = self.coins.get_mut(usize::from(coin)) {
                let bounces = c.blow.on_clock(at);
                let sticks = c.blow.sticks();
                self.turned(coin, bounces, sticks, at, out);
            }
            return;
        }
        let lot = self
            .active
            .iter()
            .copied()
            .find(|&c| due(coins.get(usize::from(c)).and_then(|c| c.due)));
        let Some(coin) = lot else {
            return;
        };
        if let Some(c) = self.coins.get_mut(usize::from(coin)) {
            c.close_bars(None, at, &mut self.ids, out);
            for held in c.lots.iter_mut().flatten() {
                held.lot.on_clock(at, &mut self.ids, out);
            }
        }
        self.sync(coin);
    }

    /// Counts the lots that are over and keeps the two lists true for this coin.
    fn sync(&mut self, coin: u16) {
        let Some(c) = self.coins.get_mut(usize::from(coin)) else {
            return;
        };
        if c.active {
            let mut open = false;
            for held in c.lots.iter_mut().flatten() {
                if !held.lot.done() {
                    open = true;
                } else if !held.counted && held.lot.filled() > 0 {
                    // 15 counts the lots that happened, not the orders
                    held.counted = true;
                    self.risk.lot(&self.set.size, held.small);
                }
            }
            if !open {
                c.active = false;
                drop_from(&mut self.active, coin);
                drop_from(&mut self.flat, coin);
            }
            c.due = c.lots_due();
        }
        let wanted = c.blow.deadline().is_some();
        if wanted != c.pending {
            c.pending = wanted;
            if wanted {
                self.pending.push(coin);
            } else {
                drop_from(&mut self.pending, coin);
            }
        }
    }
}

impl<D: Depth> Core for Bot<D> {
    fn on(&mut self, t: Timed, out: &mut Out) {
        Bot::on(self, &t, out);
    }

    fn deadline(&self) -> Option<Ns> {
        Bot::deadline(self)
    }

    fn closing(&self, coin: Coin, side: Side) -> Option<Exit> {
        Bot::closing(self, coin, side)
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        Bot::hole(self, coin, at);
    }
}

#[cfg(test)]
mod tests;
