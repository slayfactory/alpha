//! TK-1127 / H-565: is the index's «Binance Alpha» part the price of the token's pool on the chain. Stages: `pool-rough` (minute candles of the pool),
//! `pool-exact` (the pool's own swap events). The vendor's index rows of three free days; no lot, no $, no forecast.

mod attack;
mod data;
mod event;
mod exact;
mod rough;

#[cfg(test)]
mod tests;

use super::alpha::net::FREE_DAYS;
use super::Args;
use anyhow::{Context, Result};
use std::collections::BTreeMap;

/// Relative difference under which two prices are the same.
pub const EQUAL: f64 = 1e-6;

/// How a pool tells its price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `Sync(reserve0, reserve1)` of a constant-product pair
    V2,
    /// `Swap` of a concentrated-liquidity pool: the square root of the price after it
    V3,
    /// the same, told by PancakeSwap Infinity's one manager with the pool's id
    Infinity,
}

/// A pool read. All tokens of these pools have 18 decimals.
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    /// the coin in the index (without `USDT`)
    pub coin: &'static str,
    pub name: &'static str,
    /// the pool's address, or its id at Infinity
    pub id: &'static str,
    pub kind: Kind,
    pub token: &'static str,
    pub quote: &'static str,
    /// the quote is BNB: the price in USD is the price x Binance's BNB index
    pub bnb: bool,
}

pub const WBNB: &str = "0xbb4cdb9cbd36b01bd1cbaebf2de08d9173bc095c";
pub const USDT: &str = "0x55d398326f99059ff775485246999027b3197955";

/// Rows of one coin of the vendor's free days: the parts' prices at the row's own stamp.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub day: usize,
    pub t: i64,
    pub alpha: Option<f64>,
    pub dex: Option<f64>,
    pub fut: Option<f64>,
    pub gate: Option<f64>,
    pub mexc: Option<f64>,
}

/// coin -> its rows, by stamp.
pub fn rows(a: &Args, coins: &[&str]) -> Result<BTreeMap<String, Vec<Row>>> {
    let mut out: BTreeMap<String, Vec<Row>> = Default::default();
    for (day, &ms) in FREE_DAYS.iter().enumerate() {
        let date = chrono::DateTime::from_timestamp_millis(ms)
            .context("day")?
            .format("%Y-%m-%d")
            .to_string();
        let path = a.work.join(format!("tardis-{date}.zst"));
        let text = zstd::stream::decode_all(
            std::fs::File::open(&path).with_context(|| path.display().to_string())?,
        )?;
        for line in String::from_utf8(text)?.lines() {
            let Some((_, json)) = line.split_once(' ') else {
                continue;
            };
            let j: serde_json::Value = serde_json::from_str(json).context("row")?;
            let data = &j["data"];
            let (Some(sym), Some(t), Some(list)) = (
                data["symbol"].as_str(),
                data["time"].as_i64(),
                data["constituents"].as_array(),
            ) else {
                continue;
            };
            let Some(coin) = sym.strip_suffix("USDT").filter(|c| coins.contains(c)) else {
                continue;
            };
            let part = |exchange: &str| {
                list.iter()
                    .find(|c| c["exchange"] == exchange)
                    .and_then(|c| c["price"].as_str()?.parse::<f64>().ok())
            };
            out.entry(coin.to_string()).or_default().push(Row {
                day,
                t,
                alpha: part(super::alpha::ALPHA),
                dex: part("pancakeswapV3"),
                fut: part(super::FUT),
                gate: part("gateio"),
                mexc: part("mexc"),
            });
        }
    }
    for v in out.values_mut() {
        v.sort_by_key(|r| r.t);
    }
    Ok(out)
}

/// The differences of one comparison, row by row.
#[derive(Default, Clone)]
pub struct Cell {
    err: Vec<f64>,
}

impl Cell {
    pub fn add(&mut self, ours: f64, theirs: f64) {
        self.err.push((ours / theirs - 1.0).abs());
    }

    pub fn n(&self) -> usize {
        self.err.len()
    }

    /// Share of the rows with a difference under `bar`, of 100.
    pub fn under(&self, bar: f64) -> f64 {
        100.0 * self.err.iter().filter(|&&e| e < bar).count() as f64 / self.n().max(1) as f64
    }

    /// The difference at the share `p` of the rows, %.
    pub fn q(&self, p: f64) -> f64 {
        let mut v = self.err.clone();
        v.sort_by(f64::total_cmp);
        v.get((v.len().saturating_sub(1) as f64 * p) as usize)
            .map_or(f64::NAN, |x| x * 100.0)
    }

    /// rows, equal, within 0.01 %, within 0.1 %, median %, p90 %
    pub fn line(&self) -> String {
        format!(
            "{}\t{:.1}\t{:.1}\t{:.1}\t{:.4}\t{:.4}",
            self.n(),
            self.under(EQUAL),
            self.under(1e-4),
            self.under(1e-3),
            self.q(0.5),
            self.q(0.9)
        )
    }
}

pub const HEAD: &str =
    "rows\tequal (1e-6) of 100\twithin 0.01 %\twithin 0.1 %\tdifference % p50\tp90";

pub fn write(a: &Args, name: &str, text: &str) -> Result<()> {
    std::fs::create_dir_all(&a.dex_out)?;
    std::fs::write(a.dex_out.join(name), text)?;
    Ok(())
}

pub fn run(a: &Args) -> Result<bool> {
    match a.stage.as_str() {
        "pool-rough" => rough::run(a)?,
        "pool-exact" => exact::run(a)?,
        _ => return Ok(false),
    }
    Ok(true)
}
