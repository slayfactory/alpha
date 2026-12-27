//! Is the money of a thin coin real: the $ in the book at the exit against our size, the $ traded past the limit, the step against the stop.

use std::path::Path;

use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickentry::tape::DAY_MS;
use alpha::wickwalk::tape::CoinTape;
use anyhow::Result;

use super::Study;
use crate::riskset::lots::HOUR_MS;

/// The exit side's book is read within this share of its best.
const NEAR: f64 = 0.01;
/// Prints counted past the limit: from the fill, this many ms.
const PAST: i64 = 100;

pub struct Thin {
    /// $ within 1 % of the best on the side the exit sells into, at the exit; `None` = no book
    pub depth: Option<f64>,
    /// $ traded at the entry's price or past it from the fill on; `None` = no tape
    pub past: Option<f64>,
}

fn depth(store: &Path, coin: &str, t: i64, sd: i8) -> Result<Option<f64>> {
    let path = store::path(store, coin, t.div_euclid(HOUR_MS))?;
    if !path.exists() {
        return Ok(None);
    }
    let stored = Stored::open(&path)?;
    if !store::covered(&stored.cover, t) {
        return Ok(None);
    }
    let answers = stored.answer(&[t])?;
    let Some(book) = answers.first().and_then(|a| a.book.as_ref()) else {
        return Ok(None);
    };
    // a long sells into the bids, a short buys from the asks
    let bid = sd > 0;
    let best = if bid { book.bid } else { book.ask };
    let price = if bid {
        best * (1.0 - NEAR)
    } else {
        best * (1.0 + NEAR)
    };
    let bound = stored.bound_usd(&[LevelAsk { t, price, bid }])?;
    Ok(bound.first().copied().flatten())
}

pub fn read(s: &Study, store: &Path, tape: &Path) -> Result<Vec<Thin>> {
    let last = s.cases.lots.iter().map(|l| l.t_out).max().unwrap_or(0) / DAY_MS;
    let mut order: Vec<usize> = (0..s.cases.lots.len()).collect();
    order.sort_by_key(|&i| s.cases.lots.get(i).map(|l| (l.coin.clone(), l.t_in)));
    let mut out: Vec<Thin> = s
        .cases
        .lots
        .iter()
        .map(|_| Thin {
            depth: None,
            past: None,
        })
        .collect();
    let mut of: Option<(&str, CoinTape)> = None;
    for i in order {
        let Some(l) = s.cases.lots.get(i) else {
            continue;
        };
        if of.as_ref().is_none_or(|(c, _)| *c != l.coin) {
            of = Some((&l.coin, CoinTape::with_last_day(tape, &l.coin, last + 1)));
        }
        let Some((_, coin)) = of.as_mut() else {
            continue;
        };
        let (slice, usd) = coin.slice_usd(l.t_in, l.t_in + PAST, l.t_in);
        let past = slice.ok.then(|| {
            slice
                .pe8
                .iter()
                .zip(&usd)
                .filter(|(&p, _)| {
                    let p = alpha::wickwalk::num::f64_from_i64(p) / 1e8;
                    l.sign() * (l.p_in - p) >= 0.0
                })
                .map(|(_, &v)| v)
                .sum()
        });
        if let Some(t) = out.get_mut(i) {
            // the book as it stood a ms before the exit's print
            t.depth = depth(store, &l.coin, l.t_out - 1, l.sd)?;
            t.past = past;
        }
    }
    Ok(out)
}
