//! The prints between a fill and its exit: which may fill the take, the way the price went, and the excursions.

use std::collections::BTreeMap;
use std::path::Path;

use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Result};

use super::lots::Lot;

/// The take: this share of the price our way, on half of the lot.
pub const TAKE: f64 = 0.025;

fn limit(l: &Lot) -> f64 {
    let steps = l.p_in * (1.0 + l.sign() * TAKE) / l.step;
    let whole = if l.sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * l.step
}

/// One print: (ms, price, $, the buyer was the maker).
type Print = (i64, f64, f64, bool);

pub(super) fn read_one(l: &mut Lot, prints: &[Print]) {
    l.lim = limit(l);
    // the take is sent at the news of the fill (fill + d) and flies d: it stands from fill + 2 d
    let stop = l.stop_share();
    let (mut best, mut worst, mut last) = (0.0_f64, 0.0_f64, l.p_in);
    l.quals.clear();
    l.path.clear();
    for &(t, p, usd, bm) in prints {
        if t <= l.t_in || t > l.t_out {
            continue;
        }
        let way = l.sign() * (p / l.p_in - 1.0);
        best = best.max(way);
        worst = worst.min(way);
        if t < l.t_out {
            if p.to_bits() != last.to_bits() {
                l.path.push((t, p));
                last = p;
            }
            // our sell (buy for a short lot) is filled by a taker of the other side, a whole price step past it
            let beyond = l.sign() * (p - l.lim) >= l.step * (1.0 - 1e-6);
            if t >= l.t_in + 2 * l.flight && bm == (l.sd < 0) && beyond {
                l.quals.push((t, usd / p));
            }
        }
    }
    l.mfe_r = best / stop;
    l.mae_r = worst / stop;
}

/// Reads the prints of every lot, a coin after a coin, from the tick store.
pub fn prints(lots: &mut [Lot], tape: &Path, last_day: i64, threads: usize) -> Result<()> {
    let mut by: BTreeMap<String, Vec<&mut Lot>> = BTreeMap::new();
    for l in lots.iter_mut() {
        by.entry(l.coin.clone()).or_default().push(l);
    }
    let mut groups: Vec<Vec<(String, Vec<&mut Lot>)>> =
        (0..threads.max(1)).map(|_| Vec::new()).collect();
    let n = groups.len();
    for (i, (coin, mut v)) in by.into_iter().enumerate() {
        v.sort_by_key(|l| l.t_in);
        if let Some(g) = groups.get_mut(i % n) {
            g.push((coin, v));
        }
    }
    std::thread::scope(|scope| {
        let running: Vec<_> = groups
            .into_iter()
            .map(|group| {
                scope.spawn(move || {
                    let mut x: Vec<Print> = Vec::new();
                    for (coin, list) in group {
                        let mut source = CoinTape::with_last_day(tape, &coin, last_day);
                        for l in list {
                            let from = l.t_in - 1_000;
                            let (s, usd, bm) = source.slice_usd_bm(from, l.t_out + 1_000, from);
                            x.clear();
                            x.extend(s.t.iter().zip(&s.pe8).zip(usd.iter().zip(&bm)).map(
                                |((&t, &pe8), (&usd, &bm))| (t, f64_from_i64(pe8) / 1e8, usd, bm),
                            ));
                            read_one(l, &x);
                        }
                    }
                })
            })
            .collect();
        running
            .into_iter()
            .try_for_each(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
    })
}
