//! The drill's step of a lot's own stop (`--own-stop`, В-410; `kb/task/TK-1129/mechanics.md`): the whole road of form A on the
//! exchange, by the hands as the bot sends it. The stop's level is a few ticks under the entry, not the strategy's distance, so
//! that it is touched within a minute. First an entry that is not filled, then one that is; the last line is the verdict.

use super::{amount, Around, Drill, FILL_MS, LEAST_USD, POST_ONLY_PAUSE_MS, REPLY_MS, REPRICE_MS};
use crate::parse::fixed;
use alpha_bot::types::{usd_of, Kind, OrderId, OwnStop, Px, Said, Side, E8, NS_IN_MS};
use alpha_bot_hands::link::Maker;
use alpha_bot_hands::own::OwnShot;
use alpha_bot_hands::pulse::Pulse;

/// The level lies this many ticks under the entry's price, under the bid where the spread is wider: a level over the
/// last trade is refused (-2021).
const TICKS: Px = 3;
/// The entry that is not to fill lies this far under the best bid.
const FAR_BPS: Px = 300;
/// The lot: a third of it is still over the exchange's smallest order.
const SMALL_USD: i64 = 17;
/// The stream's `NEW` is waited for, and the touch of the level.
const NEW_MS: i64 = 5_000;
const TOUCH_MS: i64 = 120_000;
/// A touched limit stop has this long before the rest goes by market, as in the bot.
const LIMIT_MS: i64 = 100;

impl<M, P, A> Drill<M, P, A>
where
    M: Maker,
    M::Link: crate::live::Waited,
    P: Pulse,
    A: Around,
{
    /// The drill is this one step, with own stops of this kind.
    pub fn own_stop(&mut self, kind: OwnStop) {
        self.own = Some(kind);
    }

    pub(super) fn own_road(&mut self, kind: OwnStop) -> Result<(), String> {
        self.hands.own_stop(Some(kind));
        (self.say)(&format!(
            "own stop ({kind:?}): the level is {TICKS} ticks under the entry (under the bid if the spread is wide), not the strategy's distance"
        ));
        let ran = self.own_unfilled().and_then(|()| self.own_filled(kind));
        (self.say)(&match &ran {
            Ok(()) => "own stop: PASS".to_string(),
            Err(why) => format!("own stop: FAIL {why}"),
        });
        ran
    }

    /// An entry at `px` and the stops behind it, in one turn: (the entry, its stops).
    fn own_send(&mut self, px: Px, bid: Px) -> Result<(OrderId, Vec<OrderId>), String> {
        let level = px.min(bid) - TICKS * self.plan.tick;
        let qty = self.coins_for(self.plan.entry.min(SMALL_USD * E8), px);
        let step = self.plan.step.max(1);
        let third = qty / 3 / step * step;
        let parts = if third > 0 && usd_of(level, third) >= LEAST_USD * E8 {
            vec![third, qty - third]
        } else {
            (self.say)("own stop: a third is under the smallest order, one stop for all");
            vec![qty]
        };
        let entry = self.send(Side::Long, Kind::Entry, px, qty)?;
        let mut stops = Vec::new();
        for part in parts {
            stops.push(self.send(Side::Long, Kind::OwnStop, level, part)?);
        }
        Ok((entry, stops))
    }

    /// The exchange's `NEW` of every stop.
    fn own_taken(&mut self, stops: &[OrderId]) -> Result<(), String> {
        let taken = |d: &Self, id: OrderId| d.about(id).any(|s| s == Said::Accepted);
        self.until(NEW_MS, |d| {
            stops
                .iter()
                .all(|&id| taken(d, id) || d.refusal(id).is_some())
        });
        for &id in stops {
            if let Some(why) = self.refusal(id) {
                return Err(format!("a stop was {why}"));
            }
            if !taken(self, id) {
                return Err("no NEW of a stop in 5 s".into());
            }
        }
        Ok(())
    }

    /// Cancels what of `ids` rests and hears of it.
    fn own_off(&mut self, ids: &[OrderId]) -> Result<(), String> {
        for &id in ids {
            if self.resting(id) {
                self.cancel(id);
            }
        }
        if self.until(REPLY_MS, |d| ids.iter().all(|&id| !d.resting(id))) {
            Ok(())
        } else {
            Err("a cancel was not heard of".into())
        }
    }

    fn own_unfilled(&mut self) -> Result<(), String> {
        let (bid, _) = self.book()?;
        let (entry, stops) = self.own_send(self.down(bid - bid * FAR_BPS / 10_000), bid)?;
        self.own_taken(&stops)?;
        self.own_off(&[entry])?;
        self.own_off(&stops)?;
        if self.held(Side::Long) != 0 {
            return Err("the entry 3 % under the price was filled".into());
        }
        self.stops_gone()?;
        (self.say)("own stop: an entry not filled, its stops cancelled, none left on the exchange");
        Ok(())
    }

    fn own_filled(&mut self, kind: OwnStop) -> Result<(), String> {
        let end = self.now() + FILL_MS * NS_IN_MS;
        let (entry, stops, px) = loop {
            let (bid, ask) = self.book()?;
            let px = (ask - self.plan.tick).max(self.plan.tick);
            let (entry, stops) = self.own_send(px, bid)?;
            if self.refusal(entry).is_none() {
                self.own_taken(&stops)?;
                self.until(REPRICE_MS, |d| !d.resting(entry));
            }
            if self.held(Side::Long) != 0 {
                break (entry, stops, px);
            }
            self.own_off(&[entry])?;
            if self.held(Side::Long) != 0 {
                break (entry, stops, px);
            }
            self.own_off(&stops)?;
            if self.now() >= end {
                return Err("no entry was filled in 10 minutes: take a busier coin".into());
            }
            self.until(POST_ONLY_PAUSE_MS, |_| false);
        };
        // the entry's rest goes; the third's sale at + 2.5 % rests beside the stops, as the bot's
        if self.resting(entry) {
            self.cancel(entry);
        }
        let step = self.plan.step.max(1);
        let third = self.held(Side::Long) / 3 / step * step;
        let take_px = self.up(px + px * 250 / 10_000);
        let take = if usd_of(take_px, third) >= LEAST_USD * E8 {
            Some(self.send(Side::Long, Kind::Take, take_px, third)?)
        } else {
            None
        };
        let touched = |d: &Self| {
            stops.iter().any(|&id| {
                d.about(id)
                    .any(|s| matches!(s, Said::Triggered | Said::Filled { .. }))
            })
        };
        let over = |d: &Self| stops.iter().all(|&id| !d.resting(id));
        self.until(TOUCH_MS, |d| over(d) || touched(d));
        let was_touched = touched(self);
        if was_touched {
            let ms = if kind == OwnStop::Limit {
                LIMIT_MS
            } else {
                REPLY_MS
            };
            self.until(ms, over);
        }
        if let Some(take) = take {
            // after its answer only: a stop that has sold all has it refused (-2022), and a cancel sent before that is
            // answered -2011 and leaves the order standing in the ledger
            self.until(REPLY_MS, |d| d.about(take).next().is_some());
            self.own_off(&[take])?;
        }
        let left = self.held(Side::Long);
        self.own_off(&stops)?;
        self.own_stamps(&stops)?;
        if left != 0 {
            let rest = self.held(Side::Long);
            if rest != 0 {
                self.close(Side::Long, rest)?;
            }
            let why = if was_touched {
                "touched, and the stops did not sell it all"
            } else {
                "the level was not touched in 120 s"
            };
            return Err(format!("{why}: {} sold by the drill", amount(left)));
        }
        if !was_touched {
            return Err("the lot is gone and no stop was touched".into());
        }
        self.stops_gone()
    }

    /// Every stamp of each stop, in the exchange's ms after our send; `heard` = our clock at the news.
    fn own_stamps(&mut self, stops: &[OrderId]) -> Result<(), String> {
        let shots: Vec<OwnShot> = self
            .owns
            .iter()
            .filter(|s| stops.iter().any(|id| id.0 == s.id))
            .copied()
            .collect();
        let offset = self.plan.offset_ms;
        for s in shots {
            let sent = s.sent_ns / NS_IN_MS + offset;
            let after = |ms: i64| match ms {
                0 => "-".to_string(),
                ms => format!("+{}", ms - sent),
            };
            let heard = |ns: i64| match ns {
                0 => "-".to_string(),
                ns => after(ns / NS_IN_MS + offset),
            };
            let trades = if s.new_ms > 0 {
                self.get(&format!(
                    "/fapi/v1/aggTrades?symbol={}&startTime={}&limit=1000",
                    self.plan.symbol, s.new_ms
                ))?
            } else {
                serde_json::Value::Null
            };
            let touch = trades.as_array().into_iter().flatten().find_map(|t| {
                let px = fixed(t["p"].as_str()?.as_bytes(), &mut 0)?;
                (px <= s.level).then(|| t["T"].as_i64()).flatten()
            });
            (self.say)(&format!(
                "own stop {}: sent {sent}, NEW {} heard {}, touching print {} (no feed here: not heard), triggered {} heard {}, \
                 matched {} heard {}, cancel sent {} answered {}, {}",
                amount(s.qty),
                after(s.new_ms),
                heard(s.new_ns),
                after(touch.unwrap_or(0)),
                after(s.triggered_ms),
                heard(s.triggered_ns),
                after(s.match_ms),
                heard(s.fill_ns),
                heard(s.cancel_ns),
                heard(s.cancel_reply_ns),
                s.status,
            ));
        }
        Ok(())
    }
}
