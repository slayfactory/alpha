//! The loader of this study: prints of the open half only. A day of the closed half is refused.

use super::super::day::Day;
use super::super::rec::{in_days, is_open};
use super::colour::WARM_MS;
use crate::markevent::{DAY_MS, HOUR_MS};
use alpha::wickentry::tape::CoinTape;
use anyhow::{ensure, Result};

/// The first and the last day of the open block (or blocks in a row) around `day`.
pub fn open_run(day: i64) -> (i64, i64) {
    let (mut a, mut b) = (day, day);
    while in_days(a - 1) && is_open(a - 1) {
        a -= 1;
    }
    while in_days(b + 1) && is_open(b + 1) {
        b += 1;
    }
    (a, b)
}

/// The prints of `[a, b)`; an error when any of its days is not of the open half.
pub fn load(tape: &mut CoinTape, a: i64, b: i64) -> Result<Day> {
    for d in a.div_euclid(DAY_MS)..=(b - 1).div_euclid(DAY_MS) {
        ensure!(in_days(d) && is_open(d), "day {d} is not of the open half");
    }
    let (slice, usd, sell) = tape.slice_usd_bm(a, b, a);
    Ok(Day {
        t: slice.t,
        p: slice
            .pe8
            .iter()
            .map(|&x| crate::markevent::f(x) / 1e8)
            .collect(),
        usd,
        sell,
    })
}

/// The last moment a lot of the row of `s` may stand: before the next closed day, or before the delisting's last half hour.
pub fn last_moment(s: i64, closing_from: i64) -> i64 {
    let (_, last) = open_run(s.div_euclid(DAY_MS));
    ((last + 1) * DAY_MS).min(closing_from) - 1
}

/// The prints of one row's lots: the averages' warm-up (cut at a closed day) and what follows.
pub struct Window {
    pub day: Day,
    /// the prints are loaded up to here
    pub to: i64,
    pub end: i64,
    /// the warm-up would have reached into a closed day
    pub cold: bool,
}

impl Window {
    pub fn open(tape: &mut CoinTape, s: i64, closing_from: i64) -> Result<Window> {
        let (first, _) = open_run(s.div_euclid(DAY_MS));
        let from = (s - WARM_MS).max(first * DAY_MS);
        let end = last_moment(s, closing_from);
        let to = (s + HOUR_MS).min(end + 1);
        Ok(Window {
            day: load(tape, from, to)?,
            to,
            end,
            cold: s - WARM_MS < first * DAY_MS,
        })
    }

    pub fn whole(&self) -> bool {
        self.to > self.end
    }

    /// Twice as far past the row, to the lot's last moment at most.
    pub fn longer(&mut self, tape: &mut CoinTape, s: i64) -> Result<()> {
        let from = self.day.t.first().map_or(self.to, |&t| t).min(self.to);
        let (first, _) = open_run(s.div_euclid(DAY_MS));
        let from = from.min((s - WARM_MS).max(first * DAY_MS));
        self.to = (s + 2 * (self.to - s)).min(self.end + 1);
        self.day = load(tape, from, self.to)?;
        Ok(())
    }

    /// The last print of a tape that stops: none for an hour before the lot's last moment.
    pub fn stopped(&self) -> Option<i64> {
        let last = *self.day.t.last()?;
        (self.whole() && last < self.end - HOUR_MS).then_some(last)
    }
}
