//! COPY of `src/wickwalk/tape.rs` of branch t3/stack-walker-rust-port (commit 612a8d367), byte for byte below this header: the tape slicer with the Python rules of `coin_fit.CoinTape.slice` and the `tick_of` of the coin.
//! It is copied, not imported, because the walker module is not on this branch (and is not edited here); once both branches are on master the copy is replaced by `use crate::wickwalk::tape`.
//! The tape of one coin from the tick store, with the Python rules of `coin_fit.CoinTape.slice` / `levers.CoinTape2.slice2`: days 12.12.2025 – 13.11.2026 only (a day outside is missing and "the day after is never read"),
//! a missing or unreadable day makes the slice incomplete (`ok = false`) when the day ends after `need_a`, no day at all gives an empty slice. The decoder is the proven `.tk` reader of the engine (`xgrid::xcols::read_day_file`,
//! the port of `ev_tape.read_day_file`).

use crate::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use std::path::PathBuf;

pub const DAY_MS: i64 = 86_400_000;
/// 2025-12-12 (`coin_fit.FIRST_DATE`) as an epoch day.
pub const DAY0: i64 = 20_434;
/// 2026-11-13 (`coin_fit.LAST_DATE`) as an epoch day: the day after is never read.
pub const DAY1: i64 = 20_770;
/// The tick store of the research (`coin_fit.ROOT`).
pub const ROOT: &str = "/data/p42-tk599/tick-store";

/// The days of one coin, decoded on demand; the days older than `d - 3` are dropped when a later day is asked (`coin_fit.CoinTape.day`).
pub struct CoinTape {
    root: PathBuf,
    sym: String,
    days: Vec<(i64, Option<Day>)>,
}

/// The prints of `[a, b)` (`t` ms, `pe8` price ×1e8) and whether every day of the span from `need_a` on was readable.
pub struct Slice {
    pub t: Vec<i64>,
    pub pe8: Vec<i64>,
    pub ok: bool,
}

impl CoinTape {
    pub fn new(root: impl Into<PathBuf>, sym: &str) -> CoinTape {
        CoinTape {
            root: root.into(),
            sym: sym.to_string(),
            days: Vec::new(),
        }
    }

    fn day(&mut self, d: i64) -> Option<&Day> {
        if !(DAY0..=DAY1).contains(&d) {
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
                    t.extend_from_slice(&x.t[i..j]);
                    pe8.extend_from_slice(&x.p[i..j]);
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

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// `coin_fit.tick_of`: the gcd of the differences of the distinct prices among the first 200 000 prints of `pe8` (price ×1e8), as a price; `1e-8` when fewer than two distinct prices.
pub fn tick_of(pe8: &[i64]) -> f64 {
    let mut u: Vec<i64> = pe8[..pe8.len().min(200_000)].to_vec();
    u.sort_unstable();
    u.dedup();
    if u.len() < 2 {
        return 1e-8;
    }
    let g = u.windows(2).map(|w| w[1] - w[0]).fold(0i64, gcd);
    g.max(1) as f64 / 1e8
}
