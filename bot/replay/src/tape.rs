//! The two stores, read by the engine's own readers: the tick store (a coin's day and the day before it) and the book store (spec 11.4).

use std::path::{Path, PathBuf};

use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::book::store::{self, Stored};
use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use alpha_bot::sim::Book;
use alpha_bot::types::{Coin, Print, Px, Qty, Side};
use anyhow::{ensure, Context, Result};
use sitecount::book::through_tape;

const HOUR_MS: i64 = 3_600_000;
/// A book older than this is none (spec 11.4).
const MAX_AGE_MS: i64 = 2_000;
/// Warm-up before midnight: the 240 minutes of the still rule and one more, which holds the 1 040 s of the MACD.
const WARM_MS: i64 = 241 * 60_000;

/// The epoch day of `2026-04-14`. Only days the study has seen are read: 1 February - 30 December 2026.
pub fn day_of(date: &str) -> Result<i64> {
    ensure!(
        ("2026-02-01"..="2026-12-30").contains(&date),
        "{date}: a closed day"
    );
    let d = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").context("not a date")?;
    let epoch = chrono::NaiveDate::default();
    Ok((d - epoch).num_days())
}

/// The contracts of the tick store, in the order of their names: a coin's index is its place.
pub fn coins(store: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(store).with_context(|| format!("{}", store.display()))? {
        let e = e?;
        if e.path().is_dir() {
            out.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    out.sort();
    Ok(out)
}

pub struct CoinDay {
    /// From the warm-up before the day's midnight to the day's end.
    pub prints: Vec<Print>,
    /// The price step of the day before (spec 1.1, 1.2), of the day itself where there is none.
    pub step: Px,
    /// The coarsest quantity every print of the two days is a multiple of.
    pub lot: Qty,
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "1e-8 fixed point of a price or a quantity, far inside f64"
)]
pub fn e8(v: f64) -> i64 {
    (v * 1e8).round() as i64
}

#[allow(
    clippy::cast_precision_loss,
    reason = "a price or a quantity in 1e-8, far inside f64"
)]
pub fn real(v: i64) -> f64 {
    v as f64 / 1e8
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// `None`: the coin has no print of that day.
pub fn load(tape: &Path, sym: &str, id: Coin, day: i64) -> Option<CoinDay> {
    let (before, start) = ((day - 1) * DAY_MS, day * DAY_MS);
    let mut source = CoinTape::with_last_day(tape, sym, day);
    let (s, usd, bm) = source.slice_usd_bm(before, start + DAY_MS, start);
    let split = s.t.partition_point(|&t| t < start);
    if split == s.t.len() {
        return None;
    }
    let prior = s.pe8.get(..split).unwrap_or_default();
    let step = if prior.is_empty() {
        grid_step(s.pe8.get(split..).unwrap_or_default())
    } else {
        grid_step(prior)
    };
    let mut lot = 0;
    let mut prints = Vec::new();
    for (n, (((&t_ms, &px), &usd), &bm)) in s.t.iter().zip(&s.pe8).zip(&usd).zip(&bm).enumerate() {
        // The store keeps `price x quantity`; a quantity has at most five decimals.
        let qty = (e8(usd / real(px)) + 500).div_euclid(1_000) * 1_000;
        lot = gcd(lot, qty);
        if t_ms >= start - WARM_MS {
            prints.push(Print {
                coin: id,
                px,
                qty,
                t_ms,
                id: n as u64,
                taker_buy: !bm,
            });
        }
    }
    Some(CoinDay { prints, step, lot })
}

/// One coin's books: the hour files of the store, the last one kept.
pub struct StoreBook {
    dir: Option<PathBuf>,
    coin: String,
    hour: Option<(i64, Option<Stored>)>,
    /// Hours that are there and could not be read or asked.
    pub failed: usize,
}

impl StoreBook {
    pub fn new(dir: Option<PathBuf>, coin: &str) -> Self {
        StoreBook {
            dir,
            coin: coin.to_string(),
            hour: None,
            failed: 0,
        }
    }

    fn open(&mut self, hour: i64) -> Option<&Stored> {
        if self.hour.as_ref().is_none_or(|h| h.0 != hour) {
            let path = store::path(self.dir.as_ref()?, &self.coin, hour).ok()?;
            let file = path.exists().then(|| Stored::open(&path));
            if matches!(file, Some(Err(_))) {
                self.failed += 1;
            }
            self.hour = Some((hour, file.and_then(Result::ok)));
        }
        self.hour.as_ref().and_then(|h| h.1.as_ref())
    }
}

impl Book for StoreBook {
    fn sale(&mut self, _: Coin, side: Side, qty: Qty, at_ms: i64, tape: Px) -> Option<Px> {
        let answer = self.open(at_ms.div_euclid(HOUR_MS))?.answer(&[at_ms]);
        let Ok(answer) = answer else {
            self.failed += 1;
            return None;
        };
        let book = answer.into_iter().next()?.book?;
        if book.age > MAX_AGE_MS {
            return None;
        }
        let sd = if side == Side::Long { 1 } else { -1 };
        Some(e8(through_tape(
            &book,
            sd,
            real(qty),
            Some(real(tape)),
            0.0,
        )))
    }
}
