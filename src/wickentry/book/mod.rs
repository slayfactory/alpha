//! TK-1125: the exits of the wick engine priced through the vendor's (CryptoHFTData) real order book of Binance futures.
//! `alpha-wickentry book quotes|moments|walk`; card `kb/task/TK-1125/book-reader.md`.
//! Owner: «я писал всё в раст» · «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом».
//!
//! The port of the Python `obq_b.py` (quotes: replay of the hour files), of the list scripts (moments) and of `bookpx.py` / `react10_real.py`
//! (walk). Prices and quantities are `f64`, parsed once from the vendor's decimal strings, as the Python reference does: a research pass, not
//! the decision path of `breakout::tick`.

pub mod fetch;
pub mod hour;
pub mod moments;
pub mod quotes;
pub mod replay;
pub mod tsv;
pub mod walk;

#[cfg(test)]
mod tests;

use anyhow::Result;
use clap::Subcommand;
use std::path::PathBuf;

/// The distances from the best price at which the standing money is summed, %.
pub const BANDS_PCT: [f64; 14] = [
    0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 7.0, 10.0,
];
pub const HOUR_MS: i64 = 3_600_000;

/// The book at one moment. `b` / `a`: the $ standing within each of `BANDS_PCT` of the best bid / ask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Book {
    pub bid: f64,
    pub ask: f64,
    /// ms since the last message
    pub age: i64,
    /// ms since the last chain break of the hour, -1 = none before the moment
    pub sgap: i64,
    pub b: [f64; 14],
    pub a: [f64; 14],
}

/// One answered moment; `book` `None` = unknown (no snapshot yet, or an empty side).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    pub t: i64,
    pub book: Option<Book>,
}

#[derive(Subcommand)]
pub enum BookCmd {
    /// download the vendor's hour files of the listed (coin, moment) pairs, replay them in memory and answer each moment
    Quotes {
        /// `coin <tab> ms UTC` (a header line is skipped)
        #[arg(long)]
        list: PathBuf,
        /// the answers: T, bid, ask, age, sgap, b0.05 .. b10, a0.05 .. a10, coin
        #[arg(long)]
        out: PathBuf,
        /// coin, hour, status, breaks, bytes (default `<out>.info`)
        #[arg(long)]
        info: Option<PathBuf>,
        #[arg(long, default_value_t = 6)]
        threads: usize,
    },
    /// the moments a stored run needs: every taker exit and the first fill of every position, without those already answered
    Moments {
        /// `fills.tsv` of `retune run --dump-fills` (several allowed)
        #[arg(long, required = true, num_args = 1..)]
        fills: Vec<PathBuf>,
        /// answer files of `book quotes`: their (coin, moment) pairs are left out
        #[arg(long, num_args = 1..)]
        have: Vec<PathBuf>,
        /// only these cells
        #[arg(long, value_delimiter = ',')]
        cells: Vec<u32>,
        /// added to the exit time of the file (the engine's `t_out_ms` already holds its 100 ms order delay)
        #[arg(long, default_value_t = 0)]
        exit_add_ms: i64,
        #[arg(long)]
        out: PathBuf,
    },
    /// every lot's exit price through the real depth (3.5 bps taker, 1.4 bps maker entry); unknown books are counted apart
    Walk {
        #[arg(long, required = true, num_args = 1..)]
        fills: Vec<PathBuf>,
        /// answer files of `book quotes`
        #[arg(long, required = true, num_args = 1..)]
        books: Vec<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_delimiter = ',')]
        cells: Vec<u32>,
        #[arg(long, default_value_t = 0)]
        exit_add_ms: i64,
        /// a book whose last message is older than this is unknown (a frozen feed)
        #[arg(long, default_value_t = walk::MAX_AGE_MS)]
        max_age_ms: i64,
    },
}

/// The dispatcher of `alpha-wickentry book`.
pub fn run(cmd: BookCmd) -> Result<()> {
    match cmd {
        BookCmd::Quotes {
            list,
            out,
            info,
            threads,
        } => quotes::run(&list, &out, info.as_deref(), threads),
        BookCmd::Moments {
            fills,
            have,
            cells,
            exit_add_ms,
            out,
        } => moments::run(&fills, &have, &cells, exit_add_ms, &out),
        BookCmd::Walk {
            fills,
            books,
            out,
            cells,
            exit_add_ms,
            max_age_ms,
        } => walk::run(&walk::Args {
            fills,
            books,
            out,
            cells,
            exit_add_ms,
            max_age_ms,
        }),
    }
}
