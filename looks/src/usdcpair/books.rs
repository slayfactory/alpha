//! The vendor's hour files of the USDC books (the project's client and row reader), kept as they came, and their replay: one state a message, valid from its stamp to the next one's.

use super::engine::f;
use crate::behind::fetch_hour;
use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::hour;
use anyhow::{anyhow, Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const HOUR_MS: i64 = 3_600_000;

pub type Key = (String, i64);

fn raw_path(dir: &Path, coin: &str, hour: i64) -> PathBuf {
    dir.join(format!("{coin}-{hour}.raw"))
}

/// Fetch what the directory does not hold yet, 8 at once. Returns (asked, absent at the vendor, bytes held).
pub fn download(dir: &Path, hours: &[Key]) -> Result<(usize, usize, u64)> {
    std::fs::create_dir_all(dir)?;
    let todo: Vec<&Key> = hours
        .iter()
        .filter(|(c, h)| {
            !raw_path(dir, c, *h).exists()
                && !raw_path(dir, c, *h).with_extension("missing").exists()
        })
        .collect();
    if !todo.is_empty() {
        let vendor = Client::from_env()?;
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            let running: Vec<_> = (0..8)
                .map(|_| {
                    s.spawn(|| -> Result<()> {
                        loop {
                            let Some((coin, hour)) = todo
                                .get(next.fetch_add(1, Ordering::Relaxed))
                                .map(|k| (&k.0, k.1))
                            else {
                                return Ok(());
                            };
                            let path = raw_path(dir, coin, hour);
                            match fetch_hour(&vendor, coin, hour)
                                .with_context(|| format!("{coin} hour {hour}"))?
                            {
                                Fetched::File(raw) => {
                                    let part = path.with_extension("part");
                                    std::fs::write(&part, raw)?;
                                    std::fs::rename(&part, &path)?;
                                }
                                Fetched::Missing => {
                                    std::fs::write(path.with_extension("missing"), b"")?
                                }
                            }
                        }
                    })
                })
                .collect();
            running
                .into_iter()
                .try_for_each(|j| j.join().map_err(|_| anyhow!("a download thread failed"))?)
        })?;
    }
    let (mut absent, mut bytes) = (0, 0);
    for (c, h) in hours {
        match std::fs::metadata(raw_path(dir, c, *h)) {
            Ok(m) => bytes += m.len(),
            Err(_) => absent += 1,
        }
    }
    Ok((hours.len(), absent, bytes))
}

#[derive(Default)]
pub struct Book {
    /// price x 1e8 -> quantity
    bids: BTreeMap<u64, f64>,
    asks: BTreeMap<u64, f64>,
    /// stamp of the last message applied
    pub t: i64,
    /// since when the best price of the side stands: bids, asks
    pub since: [i64; 2],
    last_best: [Option<u64>; 2],
}

fn real(p: u64) -> f64 {
    f(i64::try_from(p).unwrap_or(i64::MAX)) / 1e8
}

fn scaled(m: u64, dp: u8) -> u64 {
    match 8u32.checked_sub(u32::from(dp)) {
        Some(up) => m.saturating_mul(10u64.pow(up)),
        None => m / 10u64.pow((u32::from(dp) - 8).min(19)),
    }
}

impl Book {
    pub fn best(&self, bid: bool) -> Option<f64> {
        let top = if bid {
            self.bids.last_key_value()
        } else {
            self.asks.first_key_value()
        };
        top.map(|(&p, _)| real(p))
    }

    /// $ resting on a side from its best price while `keep(price)` holds.
    pub fn usd(&self, bid: bool, keep: impl Fn(f64) -> bool) -> f64 {
        let sum = |it: &mut dyn Iterator<Item = (&u64, &f64)>| {
            it.map(|(&p, &q)| (real(p), q))
                .take_while(|x| keep(x.0))
                .map(|(p, q)| p * q)
                .sum()
        };
        if bid {
            sum(&mut self.bids.iter().rev())
        } else {
            sum(&mut self.asks.iter())
        }
    }

    /// $ within `band` (a share) of the side's best price.
    pub fn within(&self, bid: bool, band: f64) -> f64 {
        let Some(best) = self.best(bid) else {
            return 0.0;
        };
        if bid {
            self.usd(true, |p| p >= best * (1.0 - band) * (1.0 - 1e-12))
        } else {
            self.usd(false, |p| p <= best * (1.0 + band) * (1.0 + 1e-12))
        }
    }
}

/// What a coin-hour holds, told by its replay.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hour {
    pub present: bool,
    pub messages: usize,
    /// ms from the hour's start to its first snapshot
    pub snapshot_after: Option<i64>,
    /// chain breaks
    pub breaks: u32,
}

/// Every state of the coin's hours `hours` (ascending, one book running through them) in file order: `see(book, next)`, the book holding from `book.t` until `next` (`i64::MAX` for the last
/// one). States before the first snapshot are not shown. What is told of the files is that of the hour `key`.
pub fn replay(
    dir: &Path,
    key: &Key,
    hours: &[i64],
    gaps: &mut Vec<i64>,
    mut see: impl FnMut(&Book, i64),
) -> Result<Hour> {
    let mut out = Hour::default();
    let mut book = Book::default();
    let (mut have, mut stamp) = (false, i64::MIN);
    // (final update id, snapshot) of the message before
    let mut before: Option<(i64, bool)> = None;
    for &h in hours {
        let path = raw_path(dir, &key.0, h);
        if !path.exists() {
            continue;
        }
        let table =
            hour::rows(&std::fs::read(&path)?).with_context(|| path.display().to_string())?;
        let own = h == key.1;
        if own {
            out.present = true;
            out.messages = table.messages.len();
        }
        let mut start = 0usize;
        for m in &table.messages {
            let t = m.tx.max(stamp);
            if have {
                see(&book, t);
                if own && book.t >= h * HOUR_MS {
                    gaps.push(t - book.t);
                }
            }
            let snap_before = before.is_some_and(|b| b.1);
            if let Some((u, snap)) = before {
                let chained = m.pu == u || (snap && m.u >= u && m.pu <= u);
                if own && !m.snap && m.pu >= 0 && !chained {
                    out.breaks += 1;
                }
            }
            if m.snap && !snap_before {
                book.bids.clear();
                book.asks.clear();
                have = true;
                if own {
                    out.snapshot_after.get_or_insert(t - h * HOUR_MS);
                }
            }
            for l in table.levels.get(start..m.end).unwrap_or(&[]) {
                let (price, qty) = (
                    scaled(l.price, l.price_dp),
                    f(i64::try_from(l.qty).unwrap_or(i64::MAX)) / 10f64.powi(i32::from(l.qty_dp)),
                );
                let side = if l.bid {
                    &mut book.bids
                } else {
                    &mut book.asks
                };
                if qty > 0.0 {
                    side.insert(price, qty);
                } else {
                    side.remove(&price);
                }
            }
            start = m.end;
            book.t = t;
            stamp = t;
            before = Some((m.u, m.snap));
            let bests = [
                book.bids.last_key_value().map(|x| *x.0),
                book.asks.first_key_value().map(|x| *x.0),
            ];
            for ((since, last), best) in book
                .since
                .iter_mut()
                .zip(book.last_best.iter_mut())
                .zip(bests)
            {
                if *last != best {
                    *last = best;
                    *since = t;
                }
            }
        }
    }
    if have {
        see(&book, i64::MAX);
    }
    Ok(out)
}
