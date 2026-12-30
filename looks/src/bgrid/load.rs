//! The cells of `--cell`, the range's days and price steps.

use std::collections::HashMap;
use std::path::Path;

use alpha::wickentry::book::tsv;
use anyhow::{Context, Result};
use chrono::NaiveDate;

pub const DAY_MS: i64 = 86_400_000;
/// The live rule on one clock.
pub const LIVE: u32 = 3404;

/// A cell of `--cell`.
#[derive(Clone, Copy)]
pub struct Cell {
    pub id: u32,
}

pub fn cells(spec: &[String]) -> Result<Vec<Cell>> {
    let mut out = vec![Cell { id: LIVE }];
    for s in spec {
        let mut f = s.split(':');
        let (Some(id), Some(bounce), Some(off)) = (f.next(), f.next(), f.next()) else {
            anyhow::bail!("--cell takes id:bounce:offset, not {s}");
        };
        bounce.parse::<f64>()?;
        off.parse::<f64>()?;
        out.push(Cell { id: id.parse()? });
    }
    Ok(out)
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
