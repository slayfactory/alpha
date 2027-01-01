//! The trial day's one count for the variant C (`docs/research/reviews/tk1125-critic-2027-01-01-new-variant.md`): of the 3 - 5 %
//! sticks the bot only writes down (`note Stick`), how many an order of ours would have reached 5 ms after the turn or later.
//!
//! Arrival = the bot's stamp - the ms of the turn + the order's own way - the clock's remaining error. **The bot's stamp is already
//! on the exchange's clock** (`alpha-bot-live` stamps its clock + the offset it measured), so `offset` is only what is still left of
//! it, not the `clock offset` of `run.log`: 0 unless that error is measured.
//!
//! The log does not say which coins C trades: it names a coin by its number and holds neither the day's step (the list) nor the
//! still window. The coins C would not trade are told by hand.

use std::collections::{BTreeMap, BTreeSet};

use alpha_bot::types::{Side, NS_IN_MS};
use anyhow::{ensure, Context, Result};

use crate::live::{after, number, price};

/// An arrival this long after the turn, or longer, is late: the backtest's 4 ms road no longer holds.
const LATE_NS: i64 = 5 * NS_IN_MS;
/// A turn older than this at the bot's stamp is not sent (spec 12.1).
const STALE_NS: i64 = 1_000 * NS_IN_MS;

/// A time written in ms, with a sign and a point or without, as ns (to 1 ns: `price` reads 1e-8).
pub fn ns_of_ms(text: &str) -> Result<i64> {
    let (sign, digits) = text.strip_prefix('-').map_or((1, text), |d| (-1, d));
    // `price` takes a text with no point as a number of 1e-8 already
    let pointed = if digits.contains('.') {
        digits.to_string()
    } else {
        format!("{digits}.0")
    };
    Ok(price(&pointed)?.saturating_mul(sign) / 100)
}

/// A coin's number, or `number:Long` | `number:Short` for one side of it.
pub type Skip = BTreeSet<(u16, Option<bool>)>;

pub fn skip_of(words: &[String]) -> Result<Skip> {
    words
        .iter()
        .map(|w| {
            let (coin, side) = w
                .split_once(':')
                .map_or((w.as_str(), None), |x| (x.0, Some(x.1)));
            let long = match side {
                None => None,
                Some("Long") => Some(true),
                Some("Short") => Some(false),
                Some(other) => anyhow::bail!("side {other}"),
            };
            Ok((coin.parse().with_context(|| w.clone())?, long))
        })
        .collect()
}

pub struct Ask {
    /// The order's own way to the exchange.
    pub way_ns: i64,
    /// What is left of the bot's clock minus the exchange's.
    pub offset_ns: i64,
    /// So many sticks in one second of the exchange, or more, make it a busy one.
    pub busy: usize,
    /// The sticks C would not trade.
    pub skip: Skip,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub sticks: usize,
    pub late: usize,
}

impl Tally {
    fn add(&mut self, late: bool) {
        self.sticks = self.sticks.saturating_add(1);
        self.late = self.late.saturating_add(usize::from(late));
    }

    fn text(&self) -> String {
        let n = self.sticks;
        if n == 0 {
            return "0 sticks".to_string();
        }
        let tenths = self.late.saturating_mul(1_000).saturating_add(n / 2) / n;
        format!(
            "{n} sticks, {} late = {}.{} %",
            self.late,
            tenths / 10,
            tenths % 10
        )
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Count {
    /// C's sticks: all, and those of busy seconds.
    pub ours: Tally,
    pub ours_busy: Tally,
    /// The sticks told by hand as not C's.
    pub other: Tally,
    pub other_busy: Tally,
    /// Too old to be sent: in no tally above.
    pub stale: usize,
    /// Stamped before the turn's ms began: the clock is wrong by at least that.
    pub before_turn: usize,
}

impl Count {
    pub fn text(&self, ask: &Ask) -> String {
        format!(
            "C's coins: {}\n  in seconds with {} sticks or more: {}\nnot C's (told by hand, {} entries): {}\n  in busy seconds: {}\n\
             older than 1 s, not sent, not counted: {}\nstamped before their turn (clock error): {}\n",
            self.ours.text(),
            ask.busy,
            self.ours_busy.text(),
            ask.skip.len(),
            self.other.text(),
            self.other_busy.text(),
            self.stale,
            self.before_turn,
        )
    }
}

/// `events` = the texts of `events-DATE.log`.
pub fn count(events: &[String], ask: &Ask) -> Result<Count> {
    // (coin, long, the turn's ms, the stamp)
    let mut all = Vec::new();
    for line in events.iter().flat_map(|t| t.lines()) {
        let mut words = line.splitn(3, '\t');
        let (Some(ns), Some("note"), Some(note)) = (words.next(), words.next(), words.next())
        else {
            continue;
        };
        if !note.starts_with("Stick {") {
            continue;
        }
        let coin = u16::try_from(number(note, "Coin(")?)?;
        let side = after(note, "side: ").context("a stick with no side")?;
        ensure!(
            side == format!("{:?}", Side::Long) || side == format!("{:?}", Side::Short),
            "side {side}"
        );
        let long = side == format!("{:?}", Side::Long);
        let ns: i64 = ns.parse().with_context(|| line.to_string())?;
        all.push((coin, long, number(note, "sig_ms: ")?, ns));
    }
    let mut seconds = BTreeMap::<i64, usize>::new();
    for &(_, _, sig_ms, _) in &all {
        *seconds.entry(sig_ms.div_euclid(1_000)).or_default() += 1;
    }
    let mut out = Count::default();
    for (coin, long, sig_ms, ns) in all {
        let age = ns.saturating_sub(sig_ms.saturating_mul(NS_IN_MS));
        if age > STALE_NS {
            out.stale += 1;
            continue;
        }
        let heard = age.saturating_sub(ask.offset_ns);
        out.before_turn += usize::from(heard < 0);
        let late = heard.saturating_add(ask.way_ns) >= LATE_NS;
        let busy = seconds
            .get(&sig_ms.div_euclid(1_000))
            .is_some_and(|&n| n >= ask.busy);
        let skip = ask.skip.contains(&(coin, None)) || ask.skip.contains(&(coin, Some(long)));
        let (every, crowded) = if skip {
            (&mut out.other, &mut out.other_busy)
        } else {
            (&mut out.ours, &mut out.ours_busy)
        };
        every.add(late);
        if busy {
            crowded.add(late);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
