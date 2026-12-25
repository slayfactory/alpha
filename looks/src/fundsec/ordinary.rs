//! The control of one cell: the same coins' ordinary overshoot of the same size. The order is laid at the same distance in % every
//! 10 s of the stamp days, away from any stamp of the coin, with the same life and the same exit.

use super::sim::{exit, limit_price, place, Order, Placed, Position, Tape, EXITS};
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{bail, Context, Result};

const GRID_MS: i64 = 10_000;
/// no point this close to a stamp of the coin
const CLEAR_MS: i64 = 120_000;

#[derive(Clone, Copy)]
pub struct Ask {
    k: f64,
    exit: usize,
    min_rate: f64,
    /// only the stamps whose order buys
    buys: bool,
}

impl Ask {
    pub fn parse(s: &str) -> Result<Ask> {
        let mut c = s.split(',');
        let k = c.next().context("k")?.parse()?;
        let name = c.next().context("exit")?;
        let Some(exit) = EXITS.iter().position(|e| e.0 == name) else {
            bail!("no exit {name}");
        };
        let min_rate: f64 = c.next().context("min rate %")?.parse()?;
        Ok(Ask {
            k,
            exit,
            min_rate: min_rate / 100.0,
            buys: c.next() == Some("buys"),
        })
    }
}

/// One filled ordinary order.
pub struct Row {
    pub net: f64,
}

/// The day of the stamp `t`: an order of the stamp's own distance, sent on the grid.
pub fn day(
    tape: &Tape,
    ask: &Ask,
    t: i64,
    rate: f64,
    stamps: &[i64],
    step: i64,
    out: &mut Vec<Row>,
) {
    let a = rate.abs();
    if a < ask.min_rate || (ask.buys && rate > 0.0) {
        return;
    }
    let side = if rate < 0.0 { 1 } else { -1 };
    let start = t - t.rem_euclid(super::DAY_MS);
    let mut free = start + 60_000;
    let mut g = free;
    while g < start + super::DAY_MS - 70_000 {
        let at = g;
        g += GRID_MS;
        let near = stamps.partition_point(|&s| s < at - CLEAR_MS);
        if at < free || stamps.get(near).is_some_and(|&s| s <= at + CLEAR_MS) {
            continue;
        }
        let Some(reference) = super::run::reference(tape, at) else {
            continue;
        };
        let price = limit_price(reference, a, ask.k, side, step);
        let order = Order {
            side,
            price,
            arrive: at - 6,
            dead: at + 5_004,
        };
        let Placed::Filled(filled) = place(tape, &order) else {
            continue;
        };
        let x = Position {
            side,
            entry: price,
            filled,
            flight: 4,
            reference,
            rate: a,
            k: ask.k,
            step,
        };
        free = filled + 70_000;
        if let Some(c) = EXITS.get(ask.exit).and_then(|e| exit(tape, &x, e.1)) {
            out.push(Row { net: c.net });
        }
    }
}

pub fn table(rows: &[Row]) -> String {
    let n = f64_from_usize(rows.len().max(1));
    let sum: f64 = rows.iter().map(|r| r.net).sum();
    let won = rows.iter().filter(|r| r.net > 0.0).count();
    let worst = rows.iter().map(|r| r.net).fold(0.0_f64, f64::min);
    format!(
        "fills\twon_pct\tmean_pct\tworst_pct\n{}\t{:.1}\t{:.3}\t{:.2}\n",
        rows.len(),
        100.0 * f64_from_usize(won) / n,
        sum / n,
        worst
    )
}
