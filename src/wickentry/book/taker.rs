//! Taker entries (the entry with the blow): the entry walks the real depth of the side it takes, as the exit does, fee 3.5 bps at both ends;
//! and the size from the risk for a cell with a stop. Both are off unless asked: the walk's table is then what it was.

use anyhow::{Context, Result};
use clap::ValueEnum;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::walk::{price, Books, Lot, Status, Walked, MAKER_BPS, TAKER_BPS};
use super::Book;

/// The largest lot, $.
const DEPOSIT_USD: f64 = 500.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Entry {
    /// a resting limit: the engine's price, 1.4 bps
    #[default]
    Maker,
    /// at market: the real depth, 3.5 bps
    Taker,
}

impl Entry {
    pub fn fee_bps(self) -> f64 {
        match self {
            Entry::Maker => MAKER_BPS,
            Entry::Taker => TAKER_BPS,
        }
    }
}

/// With taker entries a lot closed by an opposite fill left at market: its closing order walks the book.
pub fn mark_netted(lots: &mut [Lot]) {
    for l in lots.iter_mut().filter(|l| l.how == 21) {
        l.taker_netted = true;
    }
}

/// Sizes every lot to `risk` $ lost at the stop of its cell with both fees, at most 500 $ and never more than was filled; the model's $
/// follow the size. The planned loss is that of the size used.
pub fn size_from_risk(
    lots: &mut [Lot],
    risk: f64,
    stop_of: impl Fn(u32) -> Option<f64>,
    entry: Entry,
) -> Result<()> {
    for l in lots {
        let stop = stop_of(l.cell).with_context(|| format!("no stop for cell {}", l.cell))?;
        let lost = stop / 100.0 + (entry.fee_bps() + TAKER_BPS) * 1e-4;
        let size = (risk / lost).min(DEPOSIT_USD).min(l.notional());
        l.size_usd = Some(size);
        l.net_usd = l.net_bps * size * 1e-4;
        l.planned = Some(size * lost);
    }
    Ok(())
}

/// The entry end of one lot, and what the book took at each end.
#[derive(Clone, Copy, Debug)]
pub struct Ends {
    pub status: Status,
    pub age: Option<i64>,
    pub px: Option<f64>,
    /// $ lost to the book against the model's price, at the entry and at the exit
    pub cost_in: Option<f64>,
    pub cost_out: Option<f64>,
}

fn at<'a>(
    books: &'a Books,
    coin: &str,
    t: i64,
    max_age_ms: i64,
) -> std::result::Result<&'a Book, (Status, Option<i64>)> {
    match books.get(coin).and_then(|m| m.get(&t)) {
        None => Err((Status::NoAnswer, None)),
        Some(None) => Err((Status::NoBook, None)),
        Some(Some(b)) if b.age > max_age_ms => Err((Status::Frozen, Some(b.age))),
        Some(Some(b)) => Ok(b),
    }
}

/// Turns the walk of the exits (`walked`, in the order of `lots`) into the walk of both ends. The lots of one position filled at one moment
/// are one order. An unknown book at either end leaves the lot with no real price; a maker exit keeps the engine's price and fee.
pub fn walk_entries(
    lots: &[Lot],
    books: &Books,
    walked: &mut [Walked],
    exit_add_ms: i64,
    max_age_ms: i64,
) -> Vec<Ends> {
    let order = |l: &Lot| {
        (
            l.file,
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.sd,
            l.t_in,
        )
    };
    let mut coins: BTreeMap<_, f64> = BTreeMap::new();
    for l in lots.iter().filter(|l| !l.zero_leg()) {
        *coins.entry(order(l)).or_insert(0.0) += l.notional() / l.p_in;
    }
    lots.iter()
        .zip(walked)
        .map(|(l, w)| {
            if l.zero_leg() {
                return Ends {
                    status: Status::ZeroLeg,
                    age: None,
                    px: None,
                    cost_in: Some(0.0),
                    cost_out: Some(0.0),
                };
            }
            let sd = f64::from(l.sd);
            let entry = at(books, &l.coin, l.t_in, max_age_ms);
            // a long buys from the asks to get in: the side an exit of a short takes
            let px_in = entry
                .ok()
                .map(|b| price(b, -l.sd, coins.get(&order(l)).copied().unwrap_or(0.0)));
            let (status, age) = match entry {
                Ok(b) => (Status::Walked, Some(b.age)),
                Err(e) => e,
            };
            let exit = if l.maker_exit() {
                Some((l.p_out, MAKER_BPS))
            } else {
                w.real.map(|r| (r.0, TAKER_BPS))
            };
            let cost = |lost_px: f64| sd * lost_px / l.p_in * l.notional();
            let ends = Ends {
                status,
                age,
                px: px_in,
                cost_in: px_in.map(|p| cost(p - l.p_in)),
                cost_out: exit.map(|(p, _)| cost(l.p_out - p)),
            };
            let net = |i: f64, o: f64, fee: f64| sd * (o - i) / l.p_in * 1e4 - TAKER_BPS - fee;
            match (px_in, exit) {
                (Some(i), Some((o, fee))) => {
                    let bps = net(i, o, fee);
                    w.status = Status::Walked;
                    w.real = Some((o, bps, l.notional() * bps * 1e-4));
                    // the lot alone at both ends
                    let alone = l.notional() / l.p_in;
                    let out_alone = if l.maker_exit() {
                        Some(l.p_out)
                    } else {
                        at(books, &l.coin, l.t_out + exit_add_ms, max_age_ms)
                            .ok()
                            .map(|b| price(b, l.sd, alone))
                    };
                    w.solo_usd = entry
                        .ok()
                        .zip(out_alone)
                        .map(|(b, o)| l.notional() * net(price(b, -l.sd, alone), o, fee) * 1e-4);
                }
                _ => {
                    // the exit's own reason stands; a known exit takes the entry's
                    if matches!(w.status, Status::Walked | Status::Maker) {
                        w.status = status;
                    }
                    w.real = None;
                    w.solo_usd = None;
                }
            }
            ends
        })
        .collect()
}

/// Cells under the size from the risk: longs and shorts apart, $ (the model's where the book is unknown) and R = $ / the planned loss.
pub fn risk_summary(lots: &[Lot], walked: &[Walked]) -> String {
    let mut by: BTreeMap<(u32, bool), (f64, f64, BTreeSet<_>)> = BTreeMap::new();
    for (l, w) in lots.iter().zip(walked).filter(|(l, _)| !l.zero_leg()) {
        let (usd, r, positions) = by.entry((l.cell, l.sd < 0)).or_default();
        let real = w.real.map_or(l.net_usd, |r| r.2);
        *usd += real;
        *r += l.planned.map_or(0.0, |p| real / p);
        positions.insert((l.file, &l.phase, &l.job, &l.coin, &l.pos));
    }
    let mut out = String::new();
    for ((cell, short), (usd, r, positions)) in by {
        let n = f64::from(u32::try_from(positions.len()).unwrap_or(u32::MAX));
        let _ = writeln!(
            out,
            "cell {cell} {}: positions {} | {usd:.2} $ | {r:.2} R | {:.3} R a position",
            if short { "short" } else { "long" },
            positions.len(),
            r / n
        );
    }
    out
}
