//! The stored lots of a book (`book flight --lots`) beside the orders that made them.

use std::collections::HashMap;
use std::path::Path;

use alpha::wickentry::book::{load_charged, tsv, Lot as Recheck, Pool};
use anyhow::{ensure, Context, Result};
use std::path::PathBuf;

pub const DAY_MS: i64 = 86_400_000;
pub const HOUR_MS: i64 = 3_600_000;
pub const DROPPED: &str = "LYNUSDT";

/// (grid, coin, side, fill) -> the stop's distance, % of the entry price
pub type Stops = HashMap<(u32, String, i8, i64), f64>;

#[derive(Clone, Debug)]
pub struct Lot {
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    pub t_in: i64,
    pub t_out: i64,
    /// when the entry order arrived (its send + the flight)
    pub t_arrive: i64,
    /// ms of the network, each way: the run's clock
    pub flight: i64,
    pub p_in: f64,
    /// the stored exit's price and way out
    pub p_out: f64,
    pub how: String,
    pub stop_px: f64,
    pub size: f64,
    /// the stored result, a share of the size, fees in
    pub net: f64,
    pub extreme: f64,
    pub step: f64,
    pub fine: bool,
    /// the $ between the extreme and the stop in the last book before the send; `None` = no book, or the stop past 10 %
    pub behind: Option<f64>,
    pub book: bool,
    /// prints that may fill the take: (ms, coins), in time, up to the exit's fill
    pub quals: Vec<(i64, f64)>,
    pub lim: f64,
    /// the prints of the position's life where the price changes: (ms, price)
    pub path: Vec<(i64, f64)>,
    pub mfe_r: f64,
    pub mae_r: f64,
}

impl Lot {
    pub fn sign(&self) -> f64 {
        f64::from(self.sd)
    }
    pub fn send(&self) -> i64 {
        self.t_arrive - self.flight
    }
    /// The stop's distance, a share of the entry price.
    pub fn stop_share(&self) -> f64 {
        (self.stop_px / self.p_in - 1.0).abs()
    }
}

fn side(s: &str) -> Result<i8> {
    Ok(tsv::parse::<i8>(s)?.signum())
}

/// The stops of a cell's lots, `rr-lots.tsv` of its runs.
pub fn stops(runs: &[PathBuf], cell: u32) -> Result<Stops> {
    let mut out = Stops::new();
    for run in runs {
        let (head, lines) = tsv::open(&run.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "r_pct"])?;
        for line in lines {
            let line = line?;
            let [c, phase, coin, sd, t_in, r] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? == cell {
                let key = (
                    tsv::parse(phase)?,
                    coin.to_string(),
                    side(sd)?,
                    tsv::parse(t_in)?,
                );
                out.insert(key, tsv::parse(r)?);
            }
        }
    }
    Ok(out)
}
