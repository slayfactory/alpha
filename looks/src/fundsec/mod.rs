//! TK-1127 / H-577 (`alpha-look fund-sec`): at a funding stamp with a big rate the price moves by about that rate; does a post-only
//! order laid at k rates before the stamp, on the side that takes the overshoot, pay? Only the open half of 1 October - 18 December
//! 2026 is read: 3-day blocks `OPEN` of 27. The note: `kb/task/TK-1127/funding-second.md`.

mod cells;
mod cut;
mod files;
mod ordinary;
mod pred;
mod run;
mod saleacct;
mod shut;
mod side;
mod sim;

#[cfg(test)]
mod tests;
mod trade;

use anyhow::Result;
pub use shut::FileArgs;
use std::path::PathBuf;

/// 1 October 2026 as a day since 1970; the first day of block 1.
pub const D0: i64 = 20_727;
/// the last day of the tick store that may be read (18 December 2026)
pub const LAST: i64 = 20_805;
pub const DAY_MS: i64 = 86_400_000;
const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
/// the days of the open half that have data: 13 blocks of 3 and 18 December
pub const OPEN_DAYS: f64 = 40.0;

/// Is this day in the open half.
pub fn open_day(day: i64) -> bool {
    (D0..=LAST).contains(&day) && OPEN.contains(&((day - D0) / 3 + 1))
}

#[derive(clap::Args)]
pub struct Args {
    /// `coin \t ms \t rate` of every stamp since 1 October (two files may overlap)
    #[arg(long, required_unless_present = "list")]
    rates: Vec<PathBuf>,
    /// the premium index zips
    #[arg(long)]
    premium: PathBuf,
    /// `/fapi/v1/exchangeInfo` saved to a file (price steps, used when a day has too few prints)
    #[arg(long)]
    info: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    store: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 7)]
    threads: usize,
    /// the coins' ordinary overshoot of the same size for one cell: `k,exit,min rate %[,buys]` (e.g. `1.25,10s,0.3,buys`)
    #[arg(long)]
    ordinary: Option<String>,
    /// the coin-stamps of `fund-sec-files --stage list`, in place of the premium files and the open half
    #[arg(long)]
    list: Option<PathBuf>,
    /// read the cuts of the public files in place of the tick store
    #[arg(long)]
    cuts: Option<PathBuf>,
    /// the registration of the page, `PS-<number>`: without it no day outside the open half is read
    #[arg(long)]
    prereg: Option<String>,
    /// the gate: so many coin-days with fills, cut into `--cuts` and run beside the store
    #[arg(long)]
    gate: Option<usize>,
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// the page's one trade, its word and the rows beside it (`trade.tsv`, `trade.txt`)
    #[arg(long)]
    trade: bool,
    /// only the sale with the move as an account (`sale-account.tsv`, `sale-bulk.tsv`), no order placed
    #[arg(long)]
    sale: bool,
}

pub fn run(a: &Args) -> Result<String> {
    run::run(a)
}

pub fn files_run(a: &FileArgs) -> Result<String> {
    shut::run(a)
}
