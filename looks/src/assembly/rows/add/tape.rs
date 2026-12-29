//! The prints and the stored books of one lot's life: the price of an order of any size at any moment of it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use alpha::wickentry::book::store::{covered, path, Stored};
use alpha::wickentry::book::{Book, HOUR_MS};
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::Result;
use sitecount::book::through_tape;

/// A book older than this is none (spec 11.4).
const MAX_AGE_MS: i64 = 2_000;

/// Prints of one slice: time, price, $, whether the buyer was the maker.
#[derive(Default)]
pub(super) struct Prints {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub usd: Vec<f64>,
    pub bm: Vec<bool>,
}

impl Prints {
    pub fn read(&mut self, tape: &mut CoinTape, from: i64, to: i64) {
        let (s, usd, bm) = tape.slice_usd_bm(from, to, from);
        self.t.clear();
        self.t.extend_from_slice(&s.t);
        self.p.clear();
        self.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
        self.usd.clear();
        self.usd.extend_from_slice(&usd);
        self.bm.clear();
        self.bm.extend_from_slice(&bm);
    }

    /// The place of the first print after `at`.
    pub fn after(&self, at: i64) -> usize {
        self.t.partition_point(|&t| t <= at)
    }

    /// The last print of any side at or before `at`.
    pub fn last(&self, at: i64) -> Option<f64> {
        self.after(at)
            .checked_sub(1)
            .and_then(|i| self.p.get(i))
            .copied()
    }

    /// The last print at or before `at` of a taker who trades our way: `buys` = a buyer; without one, of any side.
    pub fn side_at(&self, at: i64, buys: bool) -> Option<f64> {
        let upto = self.after(at);
        (0..upto)
            .rev()
            .find(|&i| self.bm.get(i).is_some_and(|&b| b != buys))
            .or_else(|| upto.checked_sub(1))
            .and_then(|i| self.p.get(i))
            .copied()
    }

    /// The first ms after `from` and before `to` with a print at `level` or past it, `sd`'s way.
    pub fn first(&self, from: i64, to: i64, level: f64, sd: f64) -> Option<i64> {
        (self.after(from)..self.t.len())
            .take_while(|&i| self.t.get(i).is_some_and(|&t| t < to))
            .find(|&i| {
                self.p
                    .get(i)
                    .is_some_and(|&p| sd * (p - level) >= -level * 1e-9)
            })
            .and_then(|i| self.t.get(i).copied())
    }

    /// A post-only limit of `want` coins at `level` (we hold `sd`), arriving at `arrive`: refused while the last print stands
    /// past it and sent again at the news of the first print back; then filled by the takers against us a whole step past it,
    /// before `cut`. The fills `(ms, coins)`.
    pub fn post(
        &self,
        sd: f64,
        level: f64,
        step: f64,
        arrive: i64,
        flight: i64,
        cut: i64,
        want: f64,
    ) -> Vec<(i64, f64)> {
        let safe = |p: f64| sd * (p - level) > -0.5 * step;
        let live = if self.last(arrive).is_some_and(safe) {
            Some(arrive)
        } else {
            (self.after(arrive)..self.t.len())
                .find(|&i| self.p.get(i).copied().is_some_and(safe))
                .and_then(|i| self.t.get(i))
                .map(|&t| t + 2 * flight)
        };
        let mut out = Vec::new();
        let Some(live) = live else {
            return out;
        };
        let mut left = want;
        for i in self.after(live - 1)..self.t.len() {
            let (Some(&t), Some(&p)) = (self.t.get(i), self.p.get(i)) else {
                break;
            };
            if t >= cut || left <= 0.0 {
                break;
            }
            // a seller takes a resting buy
            let against = self.bm.get(i).is_some_and(|&b| b == (sd > 0.0));
            if against && sd * (p - level) < -0.5 * step {
                let got = (self.usd.get(i).copied().unwrap_or(0.0) / p).min(left);
                left -= got;
                out.push((t, got));
            }
        }
        out
    }
}

/// The books of one coin, a file an hour, opened once.
pub(super) struct Books {
    store: PathBuf,
    coin: String,
    hours: HashMap<i64, Option<Stored>>,
}

impl Books {
    pub fn new(store: &Path, coin: &str) -> Self {
        Self {
            store: store.to_path_buf(),
            coin: coin.to_string(),
            hours: HashMap::new(),
        }
    }

    /// The book at `t`, where the store holds that moment and it is not too old.
    pub fn at(&mut self, t: i64) -> Result<Option<Book>> {
        let hour = t.div_euclid(HOUR_MS);
        if !self.hours.contains_key(&hour) {
            let file = path(&self.store, &self.coin, hour)?;
            let stored = file.exists().then(|| Stored::open(&file)).transpose()?;
            self.hours.insert(hour, stored);
        }
        let Some(Some(stored)) = self.hours.get(&hour) else {
            return Ok(None);
        };
        if !covered(&stored.cover, t) {
            return Ok(None);
        }
        Ok(stored
            .answer(&[t])?
            .first()
            .and_then(|a| a.book)
            .filter(|b| b.age <= MAX_AGE_MS))
    }
}

/// The mean price of a taker order of `coins`: `buy` walks the asks, else the bids; never better than the tape's print.
pub(super) fn walked(book: &Book, buy: bool, coins: f64, print: f64) -> f64 {
    through_tape(book, if buy { -1 } else { 1 }, coins, Some(print), 0.0)
}

/// What the walk of `coins` costs against the book's own top, a share >= 0: the book's depth alone, wherever the tape stands.
pub(super) fn slip(book: &Book, buy: bool, coins: f64) -> f64 {
    let top = if buy { book.ask } else { book.bid };
    let s = walked(book, buy, coins, top) / top - 1.0;
    (if buy { s } else { -s }).max(0.0)
}
