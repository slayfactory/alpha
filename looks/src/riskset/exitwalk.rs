//! A market order walked through the vendor's book at the ms it reaches it (TK-1125 H-603: the exit's price is the engine's print
//! and 2 ticks; here it is what the levels would have given). An hour the store does not cover is fetched into memory and never written.

use std::collections::BTreeMap;
use std::path::Path;

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::hour;
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use anyhow::{anyhow, Result};

use super::lots::HOUR_MS;
use crate::behind::fetch_hour;

#[derive(Clone, Debug)]
pub(super) struct Order {
    pub(super) coin: String,
    pub(super) at: i64,
    /// it sells into the bids
    pub(super) sell: bool,
    pub(super) coins: f64,
    pub(super) step: f64,
    /// our own side's print of the exit: a stale level cannot pay what the tape no longer does (the project's `through_tape`)
    pub(super) print: f64,
}

/// (the average price, the levels asked held all of it); none = no book at the moment
pub(super) type Price = Option<(f64, bool)>;

/// Steps from the best price asked: every one to 50, then every tenth to 500.
fn offsets() -> impl Iterator<Item = u32> {
    (0..=50).chain((60..=500).step_by(10))
}

/// The average price of `coins` taken level by level: `(price, $ resting from the best to it)`, the best first. What the levels do
/// not hold goes at the last one.
pub(super) fn taken(levels: &[(f64, f64)], coins: f64) -> Price {
    let (mut left, mut paid, mut before, mut last) = (coins, 0.0, 0.0, None);
    for &(price, usd) in levels {
        let got = ((usd - before) / price).max(0.0).min(left);
        before = usd;
        left -= got;
        paid += got * price;
        last = Some(price);
        if left <= coins * 1e-9 {
            break;
        }
    }
    let all = left <= coins * 1e-9;
    last.map(|p| ((paid + left * p) / coins, all))
}

/// `taken` of the levels no better than our side's print (bids above it for a sale, asks below it for a buy are gone), never better
/// than the print; all gone = the print.
pub(super) fn through(levels: &[(f64, f64)], coins: f64, sell: bool, print: f64) -> Price {
    let better = |p: f64| {
        if sell {
            p > print * (1.0 + 1e-12)
        } else {
            p < print * (1.0 - 1e-12)
        }
    };
    let gone = levels
        .iter()
        .take_while(|l| better(l.0))
        .last()
        .map_or(0.0, |l| l.1);
    let left: Vec<(f64, f64)> = levels
        .iter()
        .skip_while(|l| better(l.0))
        .map(|&(p, usd)| (p, usd - gone))
        .collect();
    let Some((px, all)) = taken(&left, coins) else {
        return Some((print, false));
    };
    Some((if sell { px.min(print) } else { px.max(print) }, all))
}

fn one(stored: &Stored, q: &Order) -> Result<Price> {
    let Some(book) = stored.answer(&[q.at])?.first().and_then(|a| a.book) else {
        return Ok(None);
    };
    let best = if q.sell { book.bid } else { book.ask };
    let way = if q.sell { -1.0 } else { 1.0 };
    let prices: Vec<f64> = offsets()
        .map(|k| best + way * f64::from(k) * q.step)
        .filter(|&p| p > 0.0)
        .collect();
    let asks: Vec<LevelAsk> = prices
        .iter()
        .map(|&price| LevelAsk {
            t: q.at,
            price,
            bid: q.sell,
        })
        .collect();
    let mut levels = Vec::with_capacity(prices.len());
    for (&price, usd) in prices.iter().zip(stored.bound_usd(&asks)?) {
        let Some(usd) = usd else {
            return Ok(None);
        };
        levels.push((price, usd));
    }
    if levels.is_empty() {
        return Ok(None);
    }
    Ok(through(&levels, q.coins, q.sell, q.print))
}

/// The price of every order, a coin-hour after a coin-hour: (prices, coin-hours, fetched, absent at the vendor).
pub(super) fn prices(
    orders: &[Order],
    root: &Path,
    threads: usize,
) -> Result<(Vec<Price>, usize, usize, usize)> {
    let mut by: BTreeMap<(&str, i64), Vec<usize>> = BTreeMap::new();
    for (i, q) in orders.iter().enumerate() {
        by.entry((q.coin.as_str(), q.at.div_euclid(HOUR_MS)))
            .or_default()
            .push(i);
    }
    let hours: Vec<((&str, i64), Vec<usize>)> = by.into_iter().collect();
    let vendor = Client::from_env()?;
    let threads = threads.max(1);
    type Part = (Vec<(usize, Price)>, usize, usize);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (hours, vendor) = (&hours, &vendor);
                scope.spawn(move || -> Result<Part> {
                    let (mut got, mut fetched, mut absent) = (Vec::new(), 0, 0);
                    for ((coin, hour_no), list) in hours.iter().skip(w).step_by(threads) {
                        // the store's hour where its windows cover every order, else the vendor's whole hour (the days before
                        // 15.09 have no snapshot in it: their books come from a warmed store)
                        let path = store::path(root, coin, *hour_no)?;
                        let kept = path.exists().then(|| Stored::open(&path)).transpose()?;
                        let holds = |s: &Stored| {
                            list.iter().all(|&i| {
                                orders
                                    .get(i)
                                    .is_some_and(|q| store::covered(&s.cover, q.at))
                            })
                        };
                        let stored = match kept.filter(holds) {
                            Some(s) => s,
                            None => match fetch_hour(vendor, coin, *hour_no)? {
                                Fetched::File(raw) => {
                                    fetched += 1;
                                    Stored::from_bytes(store::encode(
                                        &hour::rows(&raw)?,
                                        raw.len(),
                                        &store::ALL,
                                    )?)?
                                }
                                Fetched::Missing => {
                                    absent += 1;
                                    continue;
                                }
                            },
                        };
                        for &i in list {
                            if let Some(q) = orders.get(i) {
                                got.push((i, one(&stored, q)?));
                            }
                        }
                    }
                    Ok((got, fetched, absent))
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a book reader failed"))?)
            .collect::<Result<Vec<Part>>>()
    })?;
    let mut out = vec![None; orders.len()];
    let (mut fetched, mut absent) = (0, 0);
    for (got, f, a) in parts {
        fetched += f;
        absent += a;
        for (i, p) in got {
            if let Some(x) = out.get_mut(i) {
                *x = p;
            }
        }
    }
    Ok((out, hours.len(), fetched, absent))
}
