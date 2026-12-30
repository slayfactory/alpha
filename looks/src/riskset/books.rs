//! The $ between a blow's extreme and our stop in the last book stamped before the send (the mark of H-540, `behind.rs`, as it is
//! computed there): a book hour the store lacks is fetched into memory and never written.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::hour;
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use anyhow::{anyhow, ensure, Result};

use super::lots::{Lot, HOUR_MS};
use crate::behind::fetch_hour;

/// A stop past this share of the best price has no mark of version 4's.
const FAR_STOP: f64 = 0.10;

/// One question of the book, the same for every lot that shares it.
#[derive(Clone, Copy, PartialEq)]
struct Ask {
    bid: bool,
    at: i64,
    extreme: f64,
    stop: f64,
}

impl Ask {
    fn of(l: &Lot) -> Self {
        Ask {
            // a short's stop lies over its entry and buys from the asks; a long's under it and sells into the bids
            bid: l.sd > 0,
            at: l.send() - 1,
            extreme: l.extreme,
            stop: l.stop_px,
        }
    }
    fn key(&self, coin: &str) -> AskKey {
        (
            coin.to_string(),
            self.bid,
            self.at,
            self.extreme.to_bits(),
            self.stop.to_bits(),
        )
    }
}

/// (a book was there, the $ unless the stop is past 10 %)
type Answer = (bool, Option<f64>);
type AskKey = (String, bool, i64, u64, u64);
/// A coin-hour and its questions.
type Hour = ((String, i64), Vec<(String, Ask)>);
/// One thread's answers, hours fetched and hours the vendor lacks.
type Part = (Vec<(AskKey, Answer)>, usize, usize);

fn answer(stored: &Stored, q: &Ask, cut: f64) -> Result<Answer> {
    let Some(book) = stored.answer(&[q.at])?.first().and_then(|a| a.book) else {
        return Ok((false, None));
    };
    let best = if q.bid { book.bid } else { book.ask };
    let sd = if q.bid { 1.0 } else { -1.0 };
    let inside = q.extreme * (1.0 + sd * 1e-9);
    let ask = |price: f64| LevelAsk {
        t: q.at,
        price,
        bid: q.bid,
    };
    let a = stored.bound_usd(&[ask(inside)])?;
    let b = stored.bound_usd(&[ask(q.stop)])?;
    let (Some(Some(to_e)), Some(Some(to_s))) = (a.first().copied(), b.first().copied()) else {
        return Ok((true, None));
    };
    let far = (q.stop / best - 1.0).abs() > cut;
    Ok((true, (!far).then(|| (to_s - to_e).max(0.0))))
}

/// Fills `behind` and `book` of every lot; returns (coin-hours asked, fetched, absent at the vendor). `stored_only` (the warm books):
/// nothing is fetched, and a moment the store does not cover stops the reading.
pub fn mark(
    lots: &mut [Lot],
    root: &Path,
    threads: usize,
    stored_only: bool,
) -> Result<(usize, usize, usize)> {
    mark_cut(lots, root, threads, stored_only, FAR_STOP)
}

/// `mark` with its own limit on the stop's distance from the best price (`INFINITY`: every lot with a book has a mark).
pub fn mark_cut(
    lots: &mut [Lot],
    root: &Path,
    threads: usize,
    stored_only: bool,
    cut: f64,
) -> Result<(usize, usize, usize)> {
    let mut by: BTreeMap<(String, i64), Vec<(String, Ask)>> = BTreeMap::new();
    let mut seen: HashMap<AskKey, ()> = HashMap::new();
    for l in lots.iter() {
        let q = Ask::of(l);
        if seen.insert(q.key(&l.coin), ()).is_none() {
            by.entry((l.coin.clone(), q.at.div_euclid(HOUR_MS)))
                .or_default()
                .push((l.coin.clone(), q));
        }
    }
    let hours: Vec<Hour> = by.into_iter().collect();
    let vendor = (!stored_only).then(Client::from_env).transpose()?;
    let threads = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (hours, vendor) = (&hours, vendor.as_ref());
                scope.spawn(move || -> Result<Part> {
                    let (mut got, mut fetched, mut absent) = (Vec::new(), 0, 0);
                    for ((coin, hour_no), asks) in hours.iter().skip(w).step_by(threads) {
                        let path = store::path(root, coin, *hour_no)?;
                        let kept = path.exists().then(|| Stored::open(&path)).transpose()?;
                        let holds =
                            |s: &&Stored| asks.iter().all(|(_, q)| store::covered(&s.cover, q.at));
                        let fresh;
                        let stored = if let Some(s) = kept.as_ref().filter(holds) {
                            s
                        } else if let Some(vendor) = vendor {
                            match fetch_hour(vendor, coin, *hour_no)? {
                                Fetched::File(raw) => {
                                    fetched += 1;
                                    let bytes =
                                        store::encode(&hour::rows(&raw)?, raw.len(), &store::ALL)?;
                                    fresh = Stored::from_bytes(bytes)?;
                                    &fresh
                                }
                                Fetched::Missing => {
                                    absent += 1;
                                    continue;
                                }
                            }
                        } else {
                            ensure!(
                                store::missing_path(&path).exists(),
                                "{coin} hour {hour_no}: the stored books do not cover an asked moment"
                            );
                            absent += 1;
                            continue;
                        };
                        for (c, q) in asks {
                            got.push((q.key(c), answer(stored, q, cut)?));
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
    let (mut answers, mut fetched, mut absent) = (HashMap::new(), 0, 0);
    for (got, f, a) in parts {
        fetched += f;
        absent += a;
        answers.extend(got);
    }
    for l in lots.iter_mut() {
        if let Some(&(book, usd)) = answers.get(&Ask::of(l).key(&l.coin)) {
            l.book = book;
            l.behind = usd;
        }
    }
    Ok((hours.len(), fetched, absent))
}

/// The book's spread (a share of the mid) at each asked moment of a coin, from the stored books only; a moment the store lacks
/// has none.
pub fn spreads(root: &Path, asks: &[(String, i64)]) -> Result<Vec<Option<f64>>> {
    let mut by: BTreeMap<(&str, i64), Vec<usize>> = BTreeMap::new();
    for (i, (coin, t)) in asks.iter().enumerate() {
        by.entry((coin.as_str(), t.div_euclid(HOUR_MS)))
            .or_default()
            .push(i);
    }
    let mut out = vec![None; asks.len()];
    for ((coin, hour_no), of) in by {
        let path = store::path(root, coin, hour_no)?;
        if !path.exists() {
            continue;
        }
        let stored = Stored::open(&path)?;
        for i in of {
            let Some(&(_, t)) = asks.get(i) else { continue };
            if !store::covered(&stored.cover, t) {
                continue;
            }
            let book = stored.answer(&[t])?.first().and_then(|a| a.book);
            if let (Some(slot), Some(b)) = (out.get_mut(i), book) {
                *slot = Some((b.ask - b.bid) / (b.ask + b.bid) * 2.0);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
