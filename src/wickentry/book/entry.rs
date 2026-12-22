//! `book walk --entry` and `--later-ms`: what the protocol blow-elsewhere reads from the same hours as the exits, so that a discarded hour is
//! never fetched twice. The order of a lot comes from `blow-orders.tsv` beside its fills; the book when it comes to stand (`t_order_ms`)
//! gives the $ resting at our price and better, the book of the exit the $ near the best price.

use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;

use super::store::LevelAsk;
use super::walk::{Books, Lot};
use super::{tsv, Book, BANDS_PCT};

const ORDERS_FILE: &str = "blow-orders.tsv";
/// the flight of an order (`bf=50` in every cell of the run): it rests in the book this long after it is sent
pub const FLIGHT_MS: i64 = 50;
/// "near the best price": 0.5 %, a fraction
const NEAR: f64 = 0.005;

/// The order that filled a lot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub t_order: i64,
    pub price: f64,
}

/// (file, cell, phase, job, coin, the fill's time)
type Key = (usize, u32, String, String, String, i64);

/// The order of every lot, `None` where no filled order stands for it.
pub fn orders(lots: &[Lot], fills: &[PathBuf]) -> Result<Vec<Option<Order>>> {
    let mut by: HashMap<Key, Order> = HashMap::new();
    for (file, path) in fills.iter().enumerate() {
        let (head, lines) = tsv::open(&path.with_file_name(ORDERS_FILE))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "gone",
                "t_gone_ms",
                "t_order_ms",
                "price",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, gone, t_gone, t_order, price] = tsv::fields(&line, &at)?;
            if gone != "filled" {
                continue;
            }
            by.insert(
                (
                    file,
                    tsv::parse(cell)?,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    tsv::parse(t_gone)?,
                ),
                Order {
                    t_order: tsv::parse(t_order)?,
                    price: tsv::parse(price)?,
                },
            );
        }
    }
    Ok(lots
        .iter()
        .map(|l| {
            let key = (
                l.file,
                l.cell,
                l.phase.clone(),
                l.job.clone(),
                l.coin.clone(),
                l.t_in,
            );
            by.get(&key).copied()
        })
        .collect())
}

/// $ within `frac` of one side's best price: the bands are cumulative, between two of them the money is spread evenly.
pub fn within(depth: &[f64; 14], frac: f64) -> f64 {
    let (mut near, mut below) = (0.0, 0.0);
    for (&d, pct) in depth.iter().zip(BANDS_PCT) {
        let far = pct / 100.0;
        if frac <= far {
            return below + (d - below) * ((frac - near) / (far - near)).max(0.0);
        }
        near = far;
        below = d;
    }
    below
}

/// $ resting at `price` and better for an order of side `sd` (a buy, `sd` 1, stands among the bids).
pub fn resting(book: &Book, sd: i8, price: f64) -> f64 {
    let (best, depth) = if sd > 0 {
        (book.bid, &book.b)
    } else {
        (book.ask, &book.a)
    };
    let away = f64::from(sd) * (best - price) / best;
    if away < 0.0 {
        0.0
    } else {
        within(depth, away)
    }
}

/// $ near the best price on the side the exit of a lot of side `sd` takes.
pub fn near(book: &Book, sd: i8) -> f64 {
    within(if sd > 0 { &book.b } else { &book.a }, NEAR)
}

/// What the walk knows of the levels asked: (coin, moment, price bits, among the bids) -> $.
pub type Levels = HashMap<(String, i64, u64, bool), f64>;

/// The level an order of a lot stands at when it arrives.
pub fn level(l: &Lot, o: Order) -> LevelAsk {
    LevelAsk {
        t: o.t_order + FLIGHT_MS,
        price: o.price,
        bid: l.sd > 0,
    }
}

/// Two columns more: the $ resting at exactly the order's price when it arrives, and `1` where the exit's book holds less than the lot
/// within its deepest band (10 %).
pub fn level_columns(
    levels: &Levels,
    books: &Books,
    l: &Lot,
    order: Option<Order>,
    exit_ms: Option<i64>,
    max_age_ms: i64,
) -> (String, String) {
    let at_price = order.and_then(|o| {
        let a = level(l, o);
        levels.get(&(l.coin.clone(), a.t, a.price.to_bits(), a.bid))
    });
    let deep = exit_ms
        .and_then(|t| books.get(&l.coin)?.get(&t)?.as_ref())
        .filter(|b| b.age <= max_age_ms)
        .map(|b| {
            let side = if l.sd > 0 { &b.b } else { &b.a };
            u8::from(side.last().is_some_and(|&d| d < l.notional()))
        });
    (
        at_price.map(ToString::to_string).unwrap_or_default(),
        deep.map(|v| v.to_string()).unwrap_or_default(),
    )
}

/// The two columns of a lot: empty where the book or the order is not known.
pub fn columns(
    books: &Books,
    l: &Lot,
    order: Option<Order>,
    exit_ms: Option<i64>,
    max_age_ms: i64,
) -> (String, String) {
    let at = |t: i64| {
        books
            .get(&l.coin)
            .and_then(|m| m.get(&t))
            .and_then(Option::as_ref)
            .filter(|b| b.age <= max_age_ms)
    };
    let rest = order
        .and_then(|o| Some(resting(at(o.t_order)?, l.sd, o.price)))
        .map(|v| v.to_string());
    let close = exit_ms.and_then(at).map(|b| near(b, l.sd).to_string());
    (rest.unwrap_or_default(), close.unwrap_or_default())
}

#[cfg(test)]
#[path = "entry_tests.rs"]
mod tests;
