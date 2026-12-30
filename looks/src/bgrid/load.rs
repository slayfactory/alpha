//! The lots of every cell, priced as the honest look prices them, and the orders of the cells.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::{load_on_base, tsv, Pool};
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

use super::Args;

pub const DAY_MS: i64 = 86_400_000;
/// The live rule on one clock.
pub const LIVE: u32 = 3404;
/// The share of the price under which a price step is fine.
const FINE: f64 = 0.000_1;

/// A cell: its bounce and its offset beyond the extreme, % (under zero short of it).
#[derive(Clone, Copy)]
pub struct Cell {
    pub id: u32,
    pub bounce: f64,
    pub off: f64,
}

pub fn cells(spec: &[String]) -> Result<Vec<Cell>> {
    let mut out = vec![Cell {
        id: LIVE,
        bounce: 2.0,
        off: 0.0,
    }];
    for s in spec {
        let mut f = s.split(':');
        let (Some(id), Some(bounce), Some(off)) = (f.next(), f.next(), f.next()) else {
            anyhow::bail!("--cell takes id:bounce:offset, not {s}");
        };
        out.push(Cell {
            id: id.parse()?,
            bounce: bounce.parse()?,
            off: off.parse()?,
        });
    }
    Ok(out)
}

/// One lot of a cell.
#[derive(Clone)]
pub struct Part {
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    /// the blow: with the grid, the coin and the side, the position it is a part of
    pub t_blow: i64,
    pub t_order: i64,
    pub t_in: i64,
    pub t_out: i64,
    pub p_in: f64,
    pub size: f64,
    pub net: f64,
    pub fine: bool,
    /// the price step of the day
    pub step: f64,
}

pub fn day_of(d: NaiveDate) -> i64 {
    d.signed_duration_since(NaiveDate::default()).num_days()
}

/// The price steps by (coin, day), from the range's contexts.
pub fn ticks(dir: &Path) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for month in std::fs::read_dir(dir.join("ctx-db"))? {
        let path = month?.path().join("ticks.tsv");
        if !path.exists() {
            continue;
        }
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            if let (Some(coin), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                out.insert((coin.to_string(), tsv::parse(day)?), tsv::parse(step)?);
            }
        }
    }
    Ok(out)
}

/// Whether the step is fine at `price`: the blow's own day of the tick file, none = not fine.
pub fn fine(steps: &HashMap<(String, i64), f64>, coin: &str, t_blow: i64, price: f64) -> bool {
    steps
        .get(&(coin.to_string(), t_blow.div_euclid(DAY_MS)))
        .is_some_and(|s| s / price < FINE)
}
