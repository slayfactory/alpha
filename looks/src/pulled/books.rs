//! H-542: the book of every lot between its send and the last look, from the store or fetched into memory (never written).

use super::{f, Args, Lot, HOUR_MS};
use crate::behind::fetch_hour;
use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::hour;
use alpha::wickentry::book::store::{self, Look, Stored};
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, Result};
use std::collections::BTreeMap;

/// The place of the 2 % band in a book's `b` / `a`.
const WITHIN_2: usize = 8;
const FLIGHT_MS: i64 = 4;
const CALM_MS: i64 = 60_000;
/// The last day the tape is read: 18 December 2026.
const LAST_DAY: i64 = 20_805;

/// What the books and the tape say of a lot between its send and the last look; nothing of its exit.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seen {
    /// every hour it needs came from the store
    pub stored: bool,
    /// stamps of the book after the send, up to the last look
    pub books: usize,
    /// ms from the last of them to the last look
    pub age: i64,
    /// $ between the extreme and the stop: in the book at send - 1, in the last one after it, at the lowest
    pub before_book: f64,
    pub now: f64,
    pub lowest: f64,
    /// ms after the send
    pub lowest_at: i64,
    /// $ within 2 % at send - 1 and at the last look
    pub depth_send: f64,
    pub depth_now: f64,
    /// the same band over the same span, ending a minute before the send
    pub calm: (f64, f64),
    /// the farthest the side's best price went from the extreme, %
    pub bounce: f64,
    pub best_send: f64,
    pub best_now: f64,
    /// prints after the send up to the last look, their $, and those at or beyond the extreme
    pub prints: usize,
    pub usd: f64,
    pub beyond: usize,
}

impl Default for Seen {
    fn default() -> Self {
        Self {
            stored: true,
            books: 0,
            age: -1,
            before_book: f64::NAN,
            now: f64::NAN,
            lowest: f64::NAN,
            lowest_at: -1,
            depth_send: f64::NAN,
            depth_now: f64::NAN,
            calm: (f64::NAN, f64::NAN),
            bounce: 0.0,
            best_send: f64::NAN,
            best_now: f64::NAN,
            prints: 0,
            usd: 0.0,
            beyond: 0,
        }
    }
}

/// What the books cost.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Cost {
    pub hours: usize,
    pub stored: usize,
    pub fetched: usize,
    pub absent: usize,
    pub bytes: usize,
}

/// (last look - send, the calm span's two moments)
fn moments(l: &Lot) -> (i64, i64, i64, i64) {
    let from = l.send - 1;
    let to = l.t_fill - FLIGHT_MS;
    let calm_end = l.send - CALM_MS;
    (from, to, calm_end - (to - from), calm_end)
}

/// The part of one lot that one coin-hour answers.
struct Part {
    lot: usize,
    looks: Vec<Look>,
    depth_send: Option<f64>,
    depth_now: Option<f64>,
    calm: (Option<f64>, Option<f64>),
    stored: bool,
}

fn part(stored: &Stored, i: usize, l: &Lot, hour_no: i64, from_store: bool) -> Result<Part> {
    let (from, to, c0, c1) = moments(l);
    let (start, end) = (hour_no * HOUR_MS, (hour_no + 1) * HOUR_MS - 1);
    let (a, b) = (from.max(start), to.min(end));
    let bid = l.sd > 0;
    let (lo, hi) = if bid {
        (l.stop, l.extreme)
    } else {
        (l.extreme, l.stop)
    };
    let looks = stored.band_states(a, b, bid, lo, hi)?;
    let depth = |t: i64| -> Result<Option<f64>> {
        if t.div_euclid(HOUR_MS) != hour_no || !store::covered(&stored.cover, t) {
            return Ok(None);
        }
        Ok(stored
            .answer(&[t])?
            .first()
            .and_then(|x| x.book)
            .and_then(|book| if bid { book.b } else { book.a }.get(WITHIN_2).copied()))
    };
    let calm = |t: i64| -> Result<Option<f64>> {
        // inside the send's own hour only
        if t.div_euclid(HOUR_MS) != from.div_euclid(HOUR_MS)
            || from.div_euclid(HOUR_MS) != hour_no
            || !store::covered(&stored.cover, t)
        {
            return Ok(None);
        }
        Ok(stored
            .band_states(t, t, bid, lo, hi)?
            .first()
            .map(|x| x.usd))
    };
    Ok(Part {
        lot: i,
        looks,
        depth_send: depth(from)?,
        depth_now: depth(to)?,
        calm: (calm(c0)?, calm(c1)?),
        stored: from_store,
    })
}

fn put_together(l: &Lot, parts: &mut [Part], tape: &mut CoinTape) -> Seen {
    let (from, to, _, _) = moments(l);
    let mut out = Seen::default();
    let mut looks: Vec<Look> = Vec::new();
    for p in parts.iter_mut() {
        looks.append(&mut p.looks);
        out.stored &= p.stored;
        out.depth_send = p.depth_send.unwrap_or(out.depth_send);
        out.depth_now = p.depth_now.unwrap_or(out.depth_now);
        out.calm.0 = p.calm.0.unwrap_or(out.calm.0);
        out.calm.1 = p.calm.1.unwrap_or(out.calm.1);
    }
    looks.sort_by_key(|x| x.t);
    let dir = f64::from(l.sd);
    for x in &looks {
        if x.t <= from {
            out.before_book = x.usd;
            out.best_send = x.best;
            continue;
        }
        out.books += 1;
        out.now = x.usd;
        out.best_now = x.best;
        out.age = to - x.t;
        if out.lowest.is_nan() || x.usd < out.lowest {
            out.lowest = x.usd;
            out.lowest_at = x.t - l.send;
        }
        out.bounce = out
            .bounce
            .max(dir * (x.best - l.extreme) / l.extreme * 100.0);
    }
    let (s, usd, _) = tape.slice_usd_bm(l.send + 1, to + 1, l.send);
    for (&p, &v) in s.pe8.iter().zip(&usd) {
        out.prints += 1;
        out.usd += v;
        if dir * (f(p) / 1e8 - l.extreme) <= l.extreme * 1e-9 {
            out.beyond += 1;
        }
    }
    out
}

/// Fills `seen` of every lot.
pub(super) fn read(a: &Args, lots: &mut [Lot]) -> Result<Cost> {
    let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        let (from, to, _, _) = moments(l);
        for h in from.div_euclid(HOUR_MS)..=to.div_euclid(HOUR_MS) {
            by.entry((l.coin.clone(), h)).or_default().push(i);
        }
    }
    let hours: Vec<((String, i64), Vec<usize>)> = by.into_iter().collect();
    let vendor = Client::from_env()?;
    let threads = a.threads.max(1);
    let got = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (hours, vendor, lots) = (&hours, &vendor, &*lots);
                scope.spawn(move || -> Result<(Vec<Part>, Cost)> {
                    let (mut got, mut cost) = (Vec::new(), Cost::default());
                    for ((coin, hour_no), ix) in hours.iter().skip(w).step_by(threads) {
                        cost.hours += 1;
                        let path = store::path(&a.store, coin, *hour_no)?;
                        let kept = path.exists().then(|| Stored::open(&path)).transpose()?;
                        let holds = |s: &&Stored| {
                            s.snapshot
                                && ix.iter().all(|&i| {
                                    lots.get(i).is_some_and(|l| {
                                        let (from, to, _, _) = moments(l);
                                        let start = hour_no * HOUR_MS;
                                        let end = start + HOUR_MS - 1;
                                        store::covered(&s.cover, from.max(start))
                                            && store::covered(&s.cover, to.min(end))
                                    })
                                })
                        };
                        let fresh;
                        let (stored, from_store) = if let Some(s) = kept.as_ref().filter(holds) {
                            cost.stored += 1;
                            (s, true)
                        } else {
                            match fetch_hour(vendor, coin, *hour_no)? {
                                Fetched::File(raw) => {
                                    cost.fetched += 1;
                                    cost.bytes += raw.len();
                                    let bytes =
                                        store::encode(&hour::rows(&raw)?, raw.len(), &store::ALL)?;
                                    fresh = Stored::from_bytes(bytes)?;
                                    (&fresh, false)
                                }
                                Fetched::Missing => {
                                    cost.absent += 1;
                                    continue;
                                }
                            }
                        };
                        for &i in ix {
                            if let Some(l) = lots.get(i) {
                                got.push(part(stored, i, l, *hour_no, from_store)?);
                            }
                        }
                    }
                    Ok((got, cost))
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a book reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut total = Cost::default();
    let mut parts: Vec<Vec<Part>> = lots.iter().map(|_| Vec::new()).collect();
    for (got, c) in got {
        total.hours += c.hours;
        total.stored += c.stored;
        total.fetched += c.fetched;
        total.absent += c.absent;
        total.bytes += c.bytes;
        for p in got {
            if let Some(v) = parts.get_mut(p.lot) {
                v.push(p);
            }
        }
    }
    // the tape, a coin at a time
    let mut order: Vec<usize> = (0..lots.len()).collect();
    order.sort_by(|&x, &y| {
        lots.get(x)
            .map(|l| (&l.coin, l.send))
            .cmp(&lots.get(y).map(|l| (&l.coin, l.send)))
    });
    let mut tape: Option<(String, CoinTape)> = None;
    for i in order {
        let (Some(l), Some(own)) = (lots.get_mut(i), parts.get_mut(i)) else {
            continue;
        };
        if tape.as_ref().is_none_or(|t| t.0 != l.coin) {
            tape = Some((
                l.coin.clone(),
                CoinTape::with_last_day(&a.tape, &l.coin, LAST_DAY),
            ));
        }
        if let Some((_, t)) = tape.as_mut() {
            l.seen = put_together(l, own, t);
        }
    }
    Ok(total)
}
