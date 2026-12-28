//! The month of a pass: the UTC days `[first day, last day]` whose entries count (`[ms0, ms1)` in ms). It was a constant of the entry engine (2026-10-14 .. 2026-11-13) and of the null pass; since TK-1125 R7 it is a parameter
//! (`--month FIRST:LAST`, ISO dates, both days inclusive; the default is the month of every earlier pass). The fills file carries it in its `#meta` line (`ms0`, `ms1`), so the walker reads it from there.

use super::num::f64_from_i64;
use super::tape::DAY_MS;
use crate::breakout::xgrid::xcols::date_of_day;
use anyhow::{anyhow, bail, Result};

/// The longest pass the series arrays are sized for, in days.
pub const MAX_DAYS: i64 = 62;

/// `[ms0, ms1)` in ms since the epoch, whole UTC days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Month {
    pub ms0: i64,
    pub ms1: i64,
}

impl Month {
    /// 2026-10-14 .. 2026-11-13 (31 days), the month of the passes before the second month.
    pub const DEFAULT: Month = Month {
        ms0: 1_791_936_000_000,
        ms1: 1_794_614_400_000,
    };

    /// The days in the month.
    pub fn days(&self) -> usize {
        usize::try_from((self.ms1 - self.ms0) / DAY_MS).unwrap_or(0)
    }

    /// `ms0` / `ms1` as the `f64` ms of the null pass.
    pub fn ms0_f(&self) -> f64 {
        f64_from_i64(self.ms0)
    }

    pub fn ms1_f(&self) -> f64 {
        f64_from_i64(self.ms1)
    }

    /// `FIRST:LAST`, ISO dates, both days inclusive (`2026-09-14:2026-10-13`).
    pub fn parse(s: &str) -> Result<Month> {
        let (a, b) = s.split_once(':').ok_or_else(|| {
            anyhow!("month {s:?}: `YYYY-MM-DD:YYYY-MM-DD` (the first and the last day, UTC)")
        })?;
        let (d0, d1) = (epoch_day(a)?, epoch_day(b)?);
        if d1 < d0 {
            bail!("month {s:?}: the last day is before the first");
        }
        if d1 - d0 + 1 > MAX_DAYS {
            bail!("month {s:?}: {} days, at most {MAX_DAYS}", d1 - d0 + 1);
        }
        Ok(Month {
            ms0: d0 * DAY_MS,
            ms1: (d1 + 1) * DAY_MS,
        })
    }
}

/// The epoch day of `YYYY-MM-DD` (the proleptic Gregorian calendar; a date that is not one is refused).
pub(crate) fn epoch_day(s: &str) -> Result<i64> {
    let mut it = s.split('-');
    let (Some(y), Some(m), Some(d), None) = (it.next(), it.next(), it.next(), it.next()) else {
        bail!("date {s:?}: `YYYY-MM-DD`");
    };
    let (y, m, d): (i64, i64, i64) = (y.parse()?, m.parse()?, d.parse()?);
    let yy = if m <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let mp = (m + 9).rem_euclid(12);
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let day = era * 146_097 + doe - 719_468;
    if date_of_day(day) != format!("{y:04}-{m:02}-{d:02}") {
        bail!("date {s:?}: not a calendar date");
    }
    Ok(day)
}
