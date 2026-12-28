//! One read of the tape around each lot: the flying label, the signs at fill + w, the two new orders of each w.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};

use super::super::super::read::{Cell, Range};
use super::super::super::Args;
use super::super::Prep;
use super::{EXITS, MARKS};
use crate::fastturn::saw::turns::{quals, Prints};
use crate::riskset::money::GRIDS;

/// The signs, in the order of [`Measure::signs`].
pub(super) const SIGNS: [&str; 9] = [
    "prints_beyond",
    "usd_beyond_over_fill",
    "distance_beyond",
    "prints_our_side",
    "ms_between_prints",
    "share_of_second",
    "still_coin",
    "usd_our_side_over_fill",
    "usd_printed_after",
];
/// The place of the distance in [`SIGNS`]: the price itself.
pub(super) const DISTANCE: usize = 2;
/// The flying lot goes on by over this share of the stick within 1 s of the fill.
const QUARTER: f64 = 0.25;
/// $ of coins the lists of prints go up to: a lot is at most 500 $ and the 10 % share needs ten times it.
const ENOUGH_USD: f64 = 5_500.0;

#[derive(Default, Clone)]
pub(super) struct Order {
    pub price: f64,
    /// prints strictly beyond the price from the order's arrival to the stored exit: (ms, coins)
    pub quals: Vec<(i64, f64)>,
    /// the last print at the arrival was already beyond the price
    pub crossing: bool,
    /// the last print of a taker against us at the arrival stood beyond the price: the best there, a plain limit takes it at once
    pub takes: bool,
}

#[derive(Default, Clone)]
pub(super) struct Measure {
    pub flying: bool,
    pub signs: [[f64; SIGNS.len()]; MARKS.len()],
    pub orders: [[Order; EXITS.len()]; MARKS.len()],
}

/// A limit on the price step, never nearer than asked.
fn on_step(price: f64, step: f64, sd: i8) -> f64 {
    let steps = price / step;
    let whole = if sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * step
}

/// (grid, coin, side, the entry order's arrival) -> the blow's reference price
type Refs = HashMap<(u32, String, i8, i64), f64>;

fn refs(work: &Path, cell: u32) -> Result<Refs> {
    let mut out = Refs::new();
    for g in GRIDS {
        let (head, lines) = tsv::open(&work.join(format!("sn/p{g}/blow-orders.tsv")))?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "coin", "sd", "t_order_ms", "ref_price"],
        )?;
        for line in lines {
            let line = line?;
            let [c, grid, coin, sd, t, price] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            out.insert(
                (
                    tsv::parse(grid)?,
                    coin.to_string(),
                    tsv::parse::<i8>(sd)?.signum(),
                    tsv::parse(t)?,
                ),
                tsv::parse(price)?,
            );
        }
    }
    Ok(out)
}

fn one(x: &Prints, p: &Prep, reference: f64) -> Measure {
    let l = &p.lot;
    let sd = f64::from(l.sd);
    let half = 0.5 * l.step;
    let stick = (l.p_in / reference - 1.0).abs();
    // against us: a taker who pushes the price on (a seller under our long)
    let against = |i: usize| x.bm.get(i).is_some_and(|&b| b == (l.sd > 0));
    let at = |i: usize| x.p.get(i).copied().unwrap_or(l.p_in);
    let usd = |i: usize| x.usd.get(i).copied().unwrap_or(0.0);
    let furthest = |a: usize, b: usize| {
        (a..b)
            .map(|i| sd * (l.p_in - at(i)) / l.p_in)
            .fold(0.0, f64::max)
    };
    let (fill, fill_end) = x.span(l.t_in, l.t_in);
    let usd_fill: f64 = (fill..fill_end)
        .filter(|&i| against(i))
        .map(usd)
        .sum::<f64>()
        .max(1.0);
    let go = furthest(fill, x.span(l.t_in, l.t_in + 1_000).1);
    let mut out = Measure {
        flying: go / (stick + go) > QUARTER,
        ..Measure::default()
    };
    for (w, &mark) in MARKS.iter().enumerate() {
        let end = x.span(l.t_in, l.t_in + mark).1;
        let mut beyond = (0_u32, 0.0_f64);
        let mut ours = (0_u32, 0.0_f64);
        let mut after = 0.0;
        for i in fill..end {
            if !against(i) {
                ours = (ours.0 + 1, ours.1 + usd(i));
            } else if sd * (l.p_in - at(i)) > half {
                beyond = (beyond.0 + 1, beyond.1 + usd(i));
            }
            if x.t.get(i).is_some_and(|&t| t > l.t_in) {
                after += usd(i);
            }
        }
        let (second, _) = x.span(l.t_in + mark - 999, l.t_in + mark);
        let last: f64 = (second..end).map(usd).sum::<f64>().max(1.0);
        let d = furthest(fill, end);
        let prints = f64::from(u32::try_from(end.saturating_sub(fill).max(1)).unwrap_or(u32::MAX));
        let signs = [
            f64::from(beyond.0),
            beyond.1 / usd_fill,
            d / (stick + d),
            f64::from(ours.0),
            f64_from_i64(mark) / prints,
            after / last,
            f64::from(u8::from(p.line)),
            ours.1 / usd_fill,
            after,
        ];
        if let Some(s) = out.signs.get_mut(w) {
            *s = signs;
        }
        let arrival = l.t_in + mark + 2 * l.flight;
        let worst = l.p_in * (1.0 - sd * d);
        let prices = [l.p_in, on_step((l.p_in + worst) / 2.0, l.step, l.sd)];
        let upto = x.span(i64::MIN, arrival).1;
        let now = upto.checked_sub(1).map(at);
        let best = (0..upto).rev().find(|&i| against(i)).map(at);
        if let Some(orders) = out.orders.get_mut(w) {
            for (o, price) in orders.iter_mut().zip(prices) {
                *o = Order {
                    price,
                    quals: quals(x, l.sd, price, l.step, arrival, l.t_out, ENOUGH_USD / price),
                    crossing: now.is_some_and(|q| sd * (q - price) > half),
                    takes: best.is_some_and(|q| sd * (q - price) > half),
                };
            }
        }
    }
    out
}

/// Every lot of `preps` in its order.
pub(super) fn measures(a: &Args, r: &Range, cell: &Cell, preps: &[Prep]) -> Result<Vec<Measure>> {
    let id = super::super::super::CELLS
        .iter()
        .find(|c| c.0 == cell.flight)
        .map(|c| if cell.near { c.2 } else { c.1 })
        .context("cell of the flight")?;
    let refs = refs(&r.work, id)?;
    let missing = preps
        .iter()
        .filter(|p| {
            !refs.contains_key(&(
                p.lot.grid,
                p.lot.coin.clone(),
                p.lot.sd.signum(),
                p.lot.t_arrive,
            ))
        })
        .count();
    ensure!(
        missing == 0,
        "cell {id}: {missing} lots without their order's ref_price"
    );
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, p) in preps.iter().enumerate() {
        by.entry(p.lot.coin.as_str()).or_default().push(i);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let end = (r.last + 1) * DAY_MS;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, refs) = (&coins, &refs);
                scope.spawn(move || {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, r.last);
                        let mut list = list.clone();
                        list.sort_by_key(|&i| preps.get(i).map_or(0, |p| p.lot.t_in));
                        for i in list {
                            let Some(p) = preps.get(i) else { continue };
                            let l = &p.lot;
                            let from = l.t_in - 1_000;
                            let to = (l.t_out.max(l.t_in + 1_000) + 1).min(end);
                            let (s, usd, bm) = tape.slice_usd_bm(from, to, from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            let key = (l.grid, l.coin.clone(), l.sd.signum(), l.t_arrive);
                            let reference = refs.get(&key).copied().unwrap_or(l.p_in);
                            got.push((i, one(&x, p, reference)));
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![Measure::default(); preps.len()];
    for (i, m) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = m;
        }
    }
    Ok(out)
}
