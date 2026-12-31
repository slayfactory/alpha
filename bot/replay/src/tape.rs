//! The two stores, read by the engine's own readers: the tick store (a coin's day and the day before it) and the book store (spec 11.4).

use std::path::{Path, PathBuf};

use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use alpha_bot::main_loop::Depth;
use alpha_bot::sim::{Book, NoBook};
use alpha_bot::types::{Coin, Print, Px, Qty, Side, Usd};
use anyhow::{ensure, Context, Result};
use sitecount::book::through_tape;

const HOUR_MS: i64 = 3_600_000;
/// A book older than this is none (spec 11.4).
const MAX_AGE_MS: i64 = 2_000;
/// Warm-up before midnight: over the 240 minutes of the still rule, which hold the 1 040 s of the MACD.
const WARM_MS: i64 = 261 * 60_000;

/// The epoch day of `2026-04-14`. Only days the study has seen are read: 1 February - 30 December 2026. `live`: the dry run's own days,
/// 31 December on, too (step (a) sets the robot's record beside the backtest of the same day).
pub fn day_of(date: &str, live: bool) -> Result<i64> {
    let dry = live && date >= "2026-12-31";
    ensure!(
        dry || ("2026-02-01"..="2026-12-30").contains(&date),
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
    /// The day before has prints (spec 16A.3: without it the bot does not trade).
    pub whole: bool,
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
    Some(CoinDay {
        prints,
        step,
        whole: !prior.is_empty(),
        lot,
    })
}

/// The book the replay prices with; `whole` hears the size of a sent order.
pub trait Walk: Book {
    /// The coins of the side's order at the size of 8.1: what the engine walks the book with.
    fn whole(&mut self, _side: Side, _coins: Qty) {}
}

impl Walk for NoBook {}

/// Where a stop lies farther from the best price than this, the book says nothing (spec 8.3).
const FAR_STOP: f64 = 0.10;

/// One coin's books: the hour files of several stores (each holds the windows its study asked for), the last hour kept.
pub struct Books {
    dirs: Vec<PathBuf>,
    coin: String,
    hour: Option<(i64, Vec<Stored>)>,
    /// Hour files that are there and could not be read or asked.
    pub failed: usize,
    /// Moments no store holds.
    pub absent: usize,
    /// Price every market exit for the whole size of its send, long and short, as the engine does (spec 11.4), not for what is left to sell.
    pub as_engine: bool,
    size: [Qty; 2],
}

impl Books {
    pub fn new(dirs: Vec<PathBuf>, coin: &str) -> Self {
        Books {
            dirs,
            coin: coin.to_string(),
            hour: None,
            failed: 0,
            absent: 0,
            as_engine: false,
            size: [0, 0],
        }
    }

    /// The store whose windows hold the moment.
    fn at(&mut self, ms: i64) -> Option<&Stored> {
        let hour = ms.div_euclid(HOUR_MS);
        if self.hour.as_ref().is_none_or(|h| h.0 != hour) {
            let mut open = Vec::new();
            for dir in &self.dirs {
                let Ok(path) = store::path(dir, &self.coin, hour) else {
                    continue;
                };
                if path.exists() {
                    match Stored::open(&path) {
                        Ok(s) => open.push(s),
                        Err(_) => self.failed += 1,
                    }
                }
            }
            self.hour = Some((hour, open));
        }
        let found = self
            .hour
            .as_ref()
            .and_then(|h| h.1.iter().find(|s| store::covered(&s.cover, ms)));
        if found.is_none() {
            self.absent += 1;
        }
        found
    }
}

impl Walk for Books {
    fn whole(&mut self, side: Side, coins: Qty) {
        if let Some(s) = self.size.get_mut(usize::from(side == Side::Short)) {
            *s = coins;
        }
    }
}

impl Book for Books {
    fn sale(&mut self, _: Coin, side: Side, qty: Qty, at_ms: i64, tape: Px) -> Option<Px> {
        let answer = self.at(at_ms)?.answer(&[at_ms]);
        let Ok(answer) = answer else {
            self.failed += 1;
            return None;
        };
        let book = answer.into_iter().next()?.book?;
        if book.age > MAX_AGE_MS {
            return None;
        }
        let sd = if side == Side::Long { 1 } else { -1 };
        let whole = self.size.get(usize::from(side == Side::Short)).copied();
        let qty = match whole {
            Some(w) if self.as_engine => w.max(qty),
            _ => qty,
        };
        Some(e8(through_tape(
            &book,
            sd,
            real(qty),
            Some(real(tape)),
            0.0,
        )))
    }
}

/// The $ between the blow's extreme and our stop, both included, in the last book stamped before the send (spec 8.3), asked as the engine asks
/// it (`looks/src/riskset/books.rs`).
pub struct StoreDepth(pub Books);

impl StoreDepth {
    fn usd(&mut self, side: Side, extreme: Px, stop: Px, at: i64) -> Option<Usd> {
        let bid = side == Side::Long;
        let stored = self.0.at(at)?;
        let book = stored.answer(&[at]).ok()?.into_iter().next()?.book?;
        let (best, sd) = if bid {
            (book.bid, 1.0)
        } else {
            (book.ask, -1.0)
        };
        let to = |price: f64| {
            let ask = LevelAsk { t: at, price, bid };
            stored.bound_usd(&[ask]).ok()?.into_iter().next()?
        };
        let (near, far) = (to(real(extreme) * (1.0 + sd * 1e-9))?, to(real(stop))?);
        ((real(stop) / best - 1.0).abs() <= FAR_STOP).then(|| e8((far - near).max(0.0)))
    }
}

impl Depth for StoreDepth {
    fn behind(&mut self, _: Coin, side: Side, extreme: Px, stop: Px, sig_ms: i64) -> Option<Usd> {
        self.usd(side, extreme, stop, sig_ms - 1)
    }
}
