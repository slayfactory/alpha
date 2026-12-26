//! The tape of every lot between its fill and its end: the last price of the side it would go out to, over its own price.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{ensure, Result};

use super::rules::{Book, Lot, DEC18};

/// `(t, price over the lot's price)` at the fill and at every change after it, the end's ms left to the stored result.
pub struct Mark {
    pub path: Vec<(i64, f64)>,
    /// a print strictly through our price at the fill's ms
    pub through: bool,
}

/// (coin, long, t_in, t_out, price bits)
type Key = (String, bool, i64, i64, u64);

fn key(l: &Lot) -> Key {
    (l.coin.clone(), l.long(), l.t_in, l.t_out, l.price.to_bits())
}

pub struct Marks {
    by: BTreeMap<Key, Mark>,
    /// prints read
    pub prints: usize,
}

impl Marks {
    pub fn of(&self, l: &Lot) -> Option<&Mark> {
        self.by.get(&key(l))
    }
}

fn one(tape: &mut CoinTape, k: &Key) -> (Mark, usize) {
    let &(_, long, t_in, t_out, bits) = k;
    let price = f64::from_bits(bits);
    let (s, _, bm) = tape.slice_usd_bm(t_in, t_out.max(t_in) + 1, t_in);
    let sd = if long { 1.0 } else { -1.0 };
    // a long goes out by selling (a print whose buyer was the maker), a short by buying
    let mut path = vec![(t_in, 1.0)];
    let (mut through, mut read) = (false, 0);
    for ((&t, &pe8), &sale) in s.t.iter().zip(&s.pe8).zip(&bm) {
        read += 1;
        if sale != long {
            continue;
        }
        let r = f64_from_i64(pe8) * 1e-8 / price;
        if t == t_in && sd * (r - 1.0) < -1e-9 {
            through = true;
        }
        if t >= t_out && t > t_in {
            continue;
        }
        match path.last_mut() {
            // the fill's ms: the first print of our side replaces our own price
            Some(last) if path_is_fill(*last, t_in) && t == t_in => path.push((t, r)),
            Some(last) if last.1.to_bits() == r.to_bits() => {}
            _ => path.push((t, r)),
        }
    }
    (Mark { path, through }, read)
}

fn path_is_fill(last: (i64, f64), t_in: i64) -> bool {
    last.0 == t_in && last.1.to_bits() == 1.0_f64.to_bits()
}

/// Every lot's path, the coins dealt to `threads`.
pub fn load(book: &Book, ticks: &Path, threads: usize) -> Result<Marks> {
    let mut coins: BTreeMap<&str, std::collections::BTreeSet<Key>> = BTreeMap::new();
    for l in book.grids.iter().flat_map(|g| &g.lots) {
        coins.entry(&l.coin).or_default().insert(key(l));
    }
    let coins: Vec<_> = coins.into_iter().collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new((BTreeMap::new(), 0usize));
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                while let Some((coin, lots)) = coins.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut tape = CoinTape::with_last_day(ticks, coin, DEC18);
                    let got: Vec<_> = lots
                        .iter()
                        .map(|k| (k.clone(), one(&mut tape, k)))
                        .collect();
                    if let Ok(mut d) = done.lock() {
                        for (k, (m, n)) in got {
                            d.0.insert(k, m);
                            d.1 += n;
                        }
                    }
                }
            });
        }
    });
    let (by, prints) = done
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a reader thread died"))?;
    ensure!(prints > 0, "no print read from {}", ticks.display());
    Ok(Marks { by, prints })
}
