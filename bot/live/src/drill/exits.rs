//! The drill's two exit paths that had not run on the exchange (`--stop-unfilled`, `--spare-stop`;
//! `kb/task/TK-1129/mechanics.md`). Both drive the bot's own lot ([`Lot`], `bot/src/exits.rs`) through the hands, long and then
//! short, with the smallest lot of at least [`LOT_USD`] dollars.
//!
//! - **A stop reached and not filled, then market**: the lot's own limit stop, its limit moved to the side where it cannot fill
//!   ([`super::moved_limit`]). The road: [`Lot::on_answer`] of `Triggered` (`fired`: 100 ms to the limit) → [`Lot::on_clock`]
//!   (cancel) → `cancelled` → `drive` → `close` (market).
//! - **The spare stop fires**: the hands' close-all `STOP_MARKET` of the side (`bot/hands/src/stops.rs`), [`TICKS`] ticks from
//!   the fill instead of 10 %, nothing else of the lot's acting. The road back: `Told::Position` → [`Lot::on_position`].

use super::{amount, side_name, Around, Drill, LEAST_USD};
use crate::parse::fixed;
use alpha_bot::bars::Colour;
use alpha_bot::coin::Rules;
use alpha_bot::exits::{Exit, Ids, Lot, Plan as LotPlan};
use alpha_bot::size::StopShare;
use alpha_bot::types::{
    Act, Alarm, Answer, Kind, Note, Ns, OrderId, Out, OwnStop, Px, Qty, Said, Side, E8, NS_IN_MS,
};
use alpha_bot_hands::link::Maker;
use alpha_bot_hands::pulse::Pulse;
use alpha_bot_hands::stops::STOP_BPS;
use serde_json::Value;

/// The lot: over the exchange's smallest order of 5 $ even at the stop's level.
const LOT_USD: i64 = 6;
/// The own stop's level and the spare stop's distance.
const TICKS: Px = 3;
/// The moved limit lies this many ticks beyond the level, or [`OFF_BPS`] if that is further: no bounce of 100 ms fills it.
const OFF_TICKS: Px = 10;
const OFF_BPS: Px = 20;
/// The lot must be bought within this, and then closed by the path under test within this.
const WAIT_MS: i64 = 60_000;
/// One entry's life and its cancel.
const ENTRY_MS: i64 = 10_000;

/// An exit path the drill runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    StopUnfilled,
    SpareStop,
}

impl Case {
    fn name(self) -> &'static str {
        match self {
            Case::StopUnfilled => "stop-unfilled",
            Case::SpareStop => "spare-stop",
        }
    }
}

/// An exchange's stamp and our knowledge of it, both in the exchange's ms.
#[derive(Clone, Copy)]
struct Stamp {
    at: i64,
    heard: i64,
}

/// One lot of the bot's and what has been seen of it.
struct Shot {
    lot: Lot,
    ids: Ids,
    out: Out,
    /// Answers of the drill's list read so far.
    read: usize,
    entry: OrderId,
    px: Px,
    level: Px,
    stops: Vec<OrderId>,
    /// The lot's market closes: (id, sent).
    markets: Vec<(OrderId, i64)>,
    cancels: u32,
    new_ms: Option<i64>,
    bought_ms: Option<i64>,
    triggered: Option<Stamp>,
    stop_filled: Qty,
    matched: Option<Stamp>,
    zero: Option<i64>,
    alarms: Vec<Alarm>,
    /// The record's length at the entry's send.
    mark: usize,
}

impl<M, P, A> Drill<M, P, A>
where
    M: Maker,
    M::Link: crate::live::Waited,
    P: Pulse,
    A: Around,
{
    /// The drill is these exit paths and no other step.
    pub fn exit_paths(&mut self, stop_unfilled: bool, spare_stop: bool) {
        self.exits.clear();
        if stop_unfilled {
            self.exits.push(Case::StopUnfilled);
        }
        if spare_stop {
            self.exits.push(Case::SpareStop);
        }
    }

    /// Every case on both sides, each ended flat; one line for each.
    pub(super) fn exit_road(&mut self) -> Result<(), String> {
        let mut failed = 0;
        for case in self.exits.clone() {
            for side in [Side::Long, Side::Short] {
                let ran = self.exit_shot(case, side);
                self.hands.resting_stop(Some(STOP_BPS));
                self.hands.own_stop(None);
                self.record.borrow_mut().wrong_limit = 0;
                let head = format!("{} {}", case.name(), side_name(side));
                match ran {
                    Ok(said) => (self.say)(&format!("{head}: PASS {said}")),
                    Err(why) => {
                        failed += 1;
                        (self.say)(&format!("{head}: FAIL {why}"));
                        self.settle()
                            .map_err(|left| format!("NOT FLAT, close by hand: {left}"))?;
                    }
                }
            }
        }
        match failed {
            0 => Ok(()),
            n => Err(format!("{n} exit paths failed")),
        }
    }

    /// Cancels all of the coin, closes by market what is held, and waits for no stop to be left.
    fn settle(&mut self) -> Result<(), String> {
        let tick = self.tick();
        self.hands.cancel_all(tick);
        self.until(2_000, |_| false);
        self.clean()?;
        self.stops_gone()?;
        self.alarms.clear();
        Ok(())
    }

    /// The exchange's time by our clock.
    fn exchange_ms(&self) -> i64 {
        self.now() / NS_IN_MS + self.plan.offset_ms
    }

    fn lot_now(&self) -> Ns {
        self.exchange_ms() * NS_IN_MS
    }

    fn exit_shot(&mut self, case: Case, side: Side) -> Result<String, String> {
        let end = self.now() + WAIT_MS * NS_IN_MS;
        let mut tries = 0;
        let mut shot = loop {
            let mut shot = self.enter(case, side)?;
            let entry = shot.entry;
            self.drive_lot(&mut shot, side, ENTRY_MS, |s, _| {
                s.lot.done() || (s.lot.filled() > 0 && !s.lot.alive(entry))
            });
            if shot.lot.filled() > 0 {
                break shot;
            }
            if !shot.lot.done() {
                return Err("an entry not bought did not die in 10 s".into());
            }
            if self.now() >= end {
                return Err("no entry was bought in 60 s: take a busier coin".into());
            }
            // not the same step of the price's beat again
            tries += 1;
            self.until(1_000 + tries % 7 * 3, |_| false);
        };
        let ran = self.drive_lot(&mut shot, side, WAIT_MS, |s, held| {
            s.lot.done() && held == 0
        });
        // the exchange's last words
        self.drive_lot(&mut shot, side, 1_000, |_, _| false);
        match case {
            Case::StopUnfilled => self.judge_unfilled(&shot, side, ran),
            Case::SpareStop => self.judge_spare(&shot, side, ran),
        }
    }

    /// An entry at the front of the book and what goes out with it.
    fn enter(&mut self, case: Case, side: Side) -> Result<Shot, String> {
        let (bid, ask) = self.book()?;
        let tick = self.plan.tick;
        let (px, level) = match side {
            Side::Long => {
                let px = (ask - tick).max(tick);
                (px, px.min(bid) - TICKS * tick)
            }
            Side::Short => {
                let px = bid + tick;
                (px, px.max(ask) + TICKS * tick)
            }
        };
        let step = i128::from(self.plan.step.max(1));
        let coins = i128::from(LOT_USD * E8) * i128::from(E8) / i128::from(px.max(1));
        let qty = Qty::try_from((coins + step - 1) / step * step).map_err(|e| e.to_string())?;
        let stop = match case {
            Case::StopUnfilled => StopShare {
                num: (px - level).abs(),
                den: px,
            },
            // far: the lot's own level is not to be touched
            Case::SpareStop => StopShare { num: 1, den: 20 },
        };
        let level = match case {
            Case::StopUnfilled => {
                self.hands.own_stop(Some(OwnStop::Limit));
                let off = self.up((OFF_TICKS * tick).max(px * OFF_BPS / 10_000));
                self.record.borrow_mut().wrong_limit = off;
                level
            }
            Case::SpareStop => {
                self.hands.own_stop(None);
                let far = i128::from(TICKS * tick) * 10_000;
                let bps = (far + i128::from(px) - 1) / i128::from(px.max(1));
                let bps = u32::try_from(bps.clamp(1, 9_999)).unwrap_or(1);
                self.hands.resting_stop(Some(bps));
                spare_level(px, side, bps, tick)
            }
        };
        let plan = LotPlan {
            coin: self.plan.coin,
            side,
            px,
            qty,
            stop,
            rules: Rules::new(
                tick,
                self.plan.step,
                LEAST_USD * E8,
                true,
                false,
                Some(tick),
            ),
            takes: false,
            sig_ms: self.exchange_ms(),
        };
        self.words.clear();
        let mark = self.record.borrow().messages.len();
        let mut ids = Ids(self.next_id);
        let mut out = Out::default();
        let mut lot = Lot::send(plan, Colour::new(side, i64::MAX), &mut ids, &mut out);
        if case == Case::StopUnfilled {
            lot.arm(OwnStop::Limit, self.lot_now(), &mut ids, &mut out);
        }
        let mut shot = Shot {
            entry: lot.entry_id(),
            lot,
            ids,
            out,
            read: self.answers.len(),
            px,
            level,
            stops: Vec::new(),
            markets: Vec::new(),
            cancels: 0,
            new_ms: None,
            bought_ms: None,
            triggered: None,
            stop_filled: 0,
            matched: None,
            zero: None,
            alarms: Vec::new(),
            mark,
        };
        self.carry(&mut shot);
        Ok(shot)
    }

    /// What the lot asks for goes to the hands, as the bot's own program passes it.
    fn carry(&mut self, shot: &mut Shot) {
        let acts: Vec<Act> = shot.out.acts().copied().collect();
        shot.alarms.extend(shot.out.notes().filter_map(|n| match n {
            Note::Alarm { what, .. } => Some(*what),
            _ => None,
        }));
        shot.out.clear();
        self.next_id = shot.ids.0;
        for act in acts {
            match act {
                Act::Send(o) => {
                    match o.kind {
                        Kind::OwnStop => shot.stops.push(o.id),
                        Kind::Entry => {}
                        _ => shot.markets.push((o.id, self.exchange_ms())),
                    }
                    self.sent.push(o.id);
                }
                Act::Cancel { id, .. } if shot.stops.contains(&id) => shot.cancels += 1,
                _ => {}
            }
            let tick = self.tick();
            self.hands.act(&act, tick);
        }
    }

    fn note(&self, shot: &mut Shot, a: &Answer) {
        let stamp = Stamp {
            at: a.stamp_ms,
            heard: self.exchange_ms(),
        };
        let stop = shot.stops.contains(&a.id);
        match a.said {
            Said::Accepted if stop => {
                shot.new_ms.get_or_insert(a.stamp_ms);
            }
            Said::Triggered if stop => {
                shot.triggered.get_or_insert(stamp);
            }
            Said::Filled { qty, .. } if stop => shot.stop_filled += qty,
            Said::Filled { .. } if a.id == shot.entry => {
                shot.bought_ms.get_or_insert(a.stamp_ms);
            }
            Said::Filled { .. } if shot.markets.iter().any(|m| m.0 == a.id) => {
                shot.matched.get_or_insert(stamp);
            }
            _ => {}
        }
    }

    /// The lot fed with what the exchange says and with its clock until `done` (of the shot and the coins held) or for `ms`.
    fn drive_lot(
        &mut self,
        shot: &mut Shot,
        side: Side,
        ms: i64,
        done: impl Fn(&Shot, Qty) -> bool,
    ) -> bool {
        let end = self.now() + ms * NS_IN_MS;
        loop {
            let read = shot.read;
            self.until(1, |d| d.answers.len() > read || !d.words.is_empty());
            let news = self.answers.get(read..).unwrap_or(&[]).to_vec();
            shot.read = self.answers.len();
            for a in news {
                self.note(shot, &a);
                let at = self.lot_now();
                shot.lot.on_answer(&a, at, &mut shot.ids, &mut shot.out);
                self.carry(shot);
            }
            for word in std::mem::take(&mut self.words) {
                if word.coin != self.plan.coin || word.side != side {
                    continue;
                }
                let at = self.lot_now();
                shot.lot.on_position(
                    word.qty,
                    word.stamp_ms,
                    word.asked,
                    at,
                    &mut shot.ids,
                    &mut shot.out,
                );
                self.carry(shot);
            }
            let at = self.lot_now();
            if shot.lot.deadline().is_some_and(|due| due <= at) {
                shot.lot.on_clock(at, &mut shot.ids, &mut shot.out);
                self.carry(shot);
            }
            let held = self.held(side);
            if held == 0 && shot.lot.filled() > 0 && shot.zero.is_none() {
                shot.zero = Some(self.exchange_ms());
            }
            if done(shot, held) {
                return true;
            }
            if self.now() >= end {
                return false;
            }
        }
    }

    /// The first trade at or past `level` from `since`, by the exchange's own list.
    fn print_through(&mut self, side: Side, level: Px, since: i64) -> Result<Option<i64>, String> {
        let trades = self.get(&format!(
            "/fapi/v1/aggTrades?symbol={}&startTime={since}&limit=1000",
            self.plan.symbol
        ))?;
        Ok(trades.as_array().into_iter().flatten().find_map(|t| {
            let px = fixed(t["p"].as_str()?.as_bytes(), &mut 0)?;
            let past = match side {
                Side::Long => px <= level,
                Side::Short => px >= level,
            };
            past.then(|| t["T"].as_i64()).flatten()
        }))
    }

    /// The line's stamps, each in ms after the trigger print.
    fn stamps(
        &self,
        shot: &Shot,
        print: Option<i64>,
        triggered: Option<Stamp>,
        matched: Option<Stamp>,
    ) -> String {
        let base = print.or(triggered.map(|t| t.at)).or(matched.map(|m| m.at));
        let after = |ms: Option<i64>| match (ms, base) {
            (Some(ms), Some(base)) => format!("+{}", ms - base),
            _ => "-".into(),
        };
        format!(
            "ms after the trigger print{}: triggered {} (known {}), match {}, known {}, position zero {}; \
             {} coins, entry {}, level {}",
            if print.is_some() {
                ""
            } else {
                " (not found: after the trigger)"
            },
            after(triggered.map(|t| t.at)),
            after(triggered.map(|t| t.heard)),
            after(matched.map(|m| m.at)),
            after(matched.map(|m| m.heard)),
            after(shot.zero),
            amount(shot.lot.filled()),
            amount(shot.px),
            amount(shot.level),
        )
    }

    /// Flat on both counts, no stop left, no alarm of the hands'.
    fn flat_after(&mut self) -> Result<(), String> {
        self.stops_gone()?;
        self.check().map_err(|(_, why)| why)
    }

    fn judge_unfilled(&mut self, shot: &Shot, side: Side, ran: bool) -> Result<String, String> {
        if shot.triggered.is_none() {
            return Err("the level was not touched in 60 s".into());
        }
        if shot.stop_filled > 0 {
            return Err(format!(
                "the moved limit filled {}: the market had nothing to do",
                amount(shot.stop_filled)
            ));
        }
        let Some(&(_, sent)) = shot.markets.first() else {
            return Err("the lot sent no market close".into());
        };
        if !ran {
            return Err("the lot was not sold in 60 s".into());
        }
        if shot.cancels == 0 || shot.lot.exit() != Some(Exit::Stop) {
            return Err(format!(
                "not the stop's road: exit {:?}, {} cancels of the stop",
                shot.lot.exit(),
                shot.cancels
            ));
        }
        if !shot.alarms.is_empty() {
            return Err(format!("the lot said {:?}", shot.alarms));
        }
        let since = shot.new_ms.unwrap_or_else(|| self.exchange_ms() - WAIT_MS);
        let print = self.print_through(side, shot.level, since)?;
        let waited = shot.triggered.map_or(0, |t| sent - t.at);
        let stamps = self.stamps(shot, print, shot.triggered, shot.matched);
        self.flat_after()?;
        Ok(format!("{stamps}; market sent +{waited} after the trigger"))
    }

    fn judge_spare(&mut self, shot: &Shot, side: Side, ran: bool) -> Result<String, String> {
        if !shot.markets.is_empty() {
            return Err("the lot sent a sale of its own".into());
        }
        if !ran {
            return Err("the spare stop did not sell the lot in 60 s".into());
        }
        let (triggered, matched) = self.spare_heard(shot.mark);
        if matched.is_none() {
            return Err("the lot is gone and no sale of the spare stop was heard".into());
        }
        let told = |a: &Alarm| matches!(a, Alarm::Missing { .. });
        if !shot.alarms.iter().all(told) {
            return Err(format!("the lot said {:?}", shot.alarms));
        }
        let since = shot
            .bought_ms
            .unwrap_or_else(|| self.exchange_ms() - WAIT_MS);
        let print = self.print_through(side, shot.level, since)?;
        let stamps = self.stamps(shot, print, triggered, matched);
        self.flat_after()?;
        Ok(format!("{stamps}; the bot sent no sale"))
    }

    /// (triggered, match) of a close-all stop of the coin, as the account's stream told them after `mark`.
    fn spare_heard(&self, mark: usize) -> (Option<Stamp>, Option<Stamp>) {
        let (mut triggered, mut matched) = (None, None);
        let record = self.record.borrow();
        for m in record.messages.get(mark..).unwrap_or(&[]) {
            if m.road != "stream" {
                continue;
            }
            let Ok(doc) = serde_json::from_str::<Value>(&m.text) else {
                continue;
            };
            let doc = doc.get("data").unwrap_or(&doc);
            let o = &doc["o"];
            if o["s"].as_str() != Some(self.plan.symbol.as_str()) {
                continue;
            }
            let stamp = |at: &Value| {
                at.as_i64().map(|at| Stamp {
                    at,
                    heard: m.at / NS_IN_MS + self.plan.offset_ms,
                })
            };
            let touched = matches!(o["X"].as_str(), Some("TRIGGERING" | "TRIGGERED"));
            if doc["e"] == "ALGO_UPDATE" && touched {
                triggered = triggered.or_else(|| stamp(&doc["T"]));
            }
            if o["x"] == "TRADE" && o["cp"] == true {
                matched = matched.or_else(|| stamp(&o["T"]));
            }
        }
        (triggered, matched)
    }
}

/// The spare stop's level as the hands round it: `bps` beyond the fill, to the tick towards the fill.
fn spare_level(fill: Px, side: Side, bps: u32, tick: Px) -> Px {
    let exact = i128::from(fill) * (10_000 - i128::from(side.sign()) * i128::from(bps));
    let step = 10_000 * i128::from(tick.max(1));
    let ticks = match side {
        Side::Long => (exact + step - 1) / step,
        Side::Short => exact / step,
    };
    Px::try_from(ticks * i128::from(tick.max(1))).unwrap_or(fill)
}
