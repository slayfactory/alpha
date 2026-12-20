//! The tape of one coin from the tick store over a CHOSEN day range: the same rules as `wickwalk::tape::CoinTape` (`coin_fit.CoinTape.day` / `levers.CoinTape2.slice2`), but the last readable day is a parameter, because the
//! walker's `DAY1` is the fixed 13.11.2026 of the stored months A and B ("the day after is never read") and month C needs the days up to 13.12.2026.
//! A day outside `[day0, day1]` is missing; a missing or unreadable day makes a slice incomplete (`ok = false`) when the day ends after `need_a`; no day at all gives an empty slice.

use crate::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use std::path::PathBuf;

pub const DAY_MS: i64 = 86_400_000;

/// The days of one coin, decoded on demand; the days older than `d - 3` are dropped when a later day is asked (`coin_fit.CoinTape.day`).
pub struct WinTape {
    root: PathBuf,
    sym: String,
    day0: i64,
    day1: i64,
    days: Vec<(i64, Option<Day>)>,
}

/// The prints of `[a, b)` (`t` ms, `pe8` price x1e8) and whether every day of the span from `need_a` on was readable.
pub struct Slice {
    pub t: Vec<i64>,
    pub pe8: Vec<i64>,
    pub ok: bool,
}

impl WinTape {
    pub fn new(root: impl Into<PathBuf>, sym: &str, day0: i64, day1: i64) -> WinTape {
        WinTape {
            root: root.into(),
            sym: sym.to_string(),
            day0,
            day1,
            days: Vec::new(),
        }
    }

    fn day(&mut self, d: i64) -> Option<&Day> {
        if d < self.day0 || d > self.day1 {
            return None;
        }
        if !self.days.iter().any(|(x, _)| *x == d) {
            let date = date_of_day(d);
            let path = self
                .root
                .join(&self.sym)
                .join(format!("{}-{}.tk", self.sym, date));
            let r = if path.exists() {
                read_day_file(&path, d)
            } else {
                None
            };
            self.days.retain(|(x, _)| *x >= d - 3);
            self.days.push((d, r));
        }
        self.days
            .iter()
            .find(|(x, _)| *x == d)
            .and_then(|(_, r)| r.as_ref())
    }

    /// `slice2(a, b, need_a)`: the prints with `a <= t < b` over every day the span touches.
    pub fn slice(&mut self, a: i64, b: i64, need_a: i64) -> Slice {
        let mut t = Vec::new();
        let mut pe8 = Vec::new();
        let mut ok = true;
        let mut any = false;
        for d in a.div_euclid(DAY_MS)..=(b - 1).div_euclid(DAY_MS) {
            match self.day(d) {
                None => {
                    if d * DAY_MS + DAY_MS > need_a {
                        ok = false;
                    }
                }
                Some(x) => {
                    any = true;
                    let i = x.t.partition_point(|&v| v < a);
                    let j = x.t.partition_point(|&v| v < b);
                    t.extend_from_slice(x.t.get(i..j).unwrap_or(&[]));
                    pe8.extend_from_slice(x.p.get(i..j).unwrap_or(&[]));
                }
            }
        }
        if !any {
            return Slice {
                t: Vec::new(),
                pe8: Vec::new(),
                ok: false,
            };
        }
        Slice { t, pe8, ok }
    }
}
