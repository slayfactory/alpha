//! TK-1125: the exits of the wick engine priced through the vendor's (CryptoHFTData) real order book of Binance futures.
//! `alpha-wickentry book warm|walk|stop-news`; card `kb/task/TK-1125/book-reader.md`.
//! Owner: «я писал всё в раст» · «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом».
//!
//! The port of the Python `obq_b.py` (quotes: replay of the hour files), of the list scripts (moments) and of `bookpx.py` / `react10_real.py`
//! (walk). Prices and quantities are `f64`, parsed once from the vendor's decimal strings, as the Python reference does: a research pass, not
//! the decision path of `breakout::tick`.

pub mod entry;
pub mod fetch;
pub mod hour;
pub mod meta;
pub mod moments;
pub mod pipeline;
pub mod quotes;
pub mod read;
mod recheck;
pub use recheck::grant;
pub use recheck::load;
pub use recheck::load_based;
pub use recheck::load_charged;
pub use recheck::load_on_base;
pub use recheck::newdays::{locked, repeated};
pub use recheck::Days;
pub use recheck::Lot;
pub use recheck::Pool;
#[cfg(test)]
pub(crate) mod replay;
pub mod risktables;
pub mod stopat;
pub mod stopnews;
pub mod store;
pub mod taker;
pub mod tsv;
pub mod walk;
pub mod warm;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod walk_rr_tests;

use anyhow::Result;
use clap::Subcommand;
use std::path::PathBuf;

pub use sitecount::book::{Book, BANDS_PCT};
pub const HOUR_MS: i64 = 3_600_000;

/// One answered moment; `book` `None` = unknown (no snapshot yet, or an empty side).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    pub t: i64,
    pub book: Option<Book>,
}

/// The $ of the levels (best first) that lie within each band, `inside(price, band as a fraction)`; summed from the best level outward.
pub(crate) fn within(
    mut levels: impl Iterator<Item = (f64, f64)>,
    inside: impl Fn(f64, f64) -> bool,
) -> [f64; 14] {
    let mut out = [0.0; 14];
    let mut cum = 0.0;
    let mut level = levels.next();
    for (slot, pct) in out.iter_mut().zip(BANDS_PCT) {
        let x = pct / 100.0;
        while let Some((p, q)) = level {
            if !inside(p, x) {
                break;
            }
            cum += p * q;
            level = levels.next();
        }
        *slot = cum;
    }
    out
}

/// The minutes of an hour kept around an asked moment when not said (whole hours do not fit srv's disk).
pub const WINDOW_MIN: u32 = 15;
/// Where the store lies when not said.
pub const STORE: &str = "/data/tk1125/book-store";

#[derive(Subcommand)]
// the flags of a reader, parsed once a process: the size of a variant does not matter
#[allow(clippy::large_enum_variant)]
pub enum BookCmd {
    /// every lot's exit price through the real depth (3.5 bps taker, 1.4 bps maker entry); unknown books are counted apart
    Walk {
        #[arg(long, required = true, num_args = 1..)]
        fills: Vec<PathBuf>,
        /// answer files of `book quotes`; moments not in them are answered from `--store`
        #[arg(long, num_args = 1..)]
        books: Vec<PathBuf>,
        /// the book store (missing hours are fetched into it)
        #[arg(long)]
        store: Option<PathBuf>,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long, default_value_t = 16)]
        streams: usize,
        #[arg(long, default_value_t = WINDOW_MIN)]
        window_min: u32,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_delimiter = ',')]
        cells: Vec<u32>,
        #[arg(long, default_value_t = 0)]
        exit_add_ms: i64,
        /// a book whose last message is older than this is unknown (a frozen feed)
        #[arg(long, default_value_t = walk::MAX_AGE_MS)]
        max_age_ms: i64,
        /// a taking exit cannot do better than the tape's last print: the book's levels beyond it are gone. On by default,
        /// `--no-cap-tape` is the walk without it
        #[arg(long)]
        no_cap_tape: bool,
        /// the price itself capped at the last print of our own side newer than the book (without one, the last print)
        #[arg(long)]
        cap_own: bool,
        /// an exit with any of its $ priced past the 10 % band takes the price of the first book after the moment, never better than our
        /// own side's print; adds the column `beyond_after`
        #[arg(long)]
        beyond_after: bool,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        /// taker: the entry walks the real depth of the side it takes, 3.5 bps at both ends
        #[arg(long, value_enum, default_value_t = taker::Entry::Maker)]
        entry: taker::Entry,
        /// $ a lot may lose at its stop: every lot is sized to it (stop % and both fees), at most 500 $; adds the column R
        #[arg(long)]
        risk: Option<f64>,
        /// the stop of all the cells, % (with `--risk`)
        #[arg(long, requires = "risk")]
        stop_pct: Option<f64>,
        /// the stop of each cell, from the columns `cell` and `stop_pct` of this table (with `--risk`)
        #[arg(long, requires = "risk")]
        stops: Option<PathBuf>,
        /// beside the normal exit, one that stands this many $ deeper in the book: columns deep_*
        #[arg(long)]
        exit_deeper: Option<f64>,
        /// with `--store`: nothing is downloaded, an hour or window the store lacks is unknown
        #[arg(long, requires = "store")]
        stored_only: bool,
        /// with `--store`: an hour the store lacks is fetched, answered from memory and never written
        #[arg(long, requires = "store", conflicts_with = "stored_only")]
        discard: bool,
        /// one more column, `spread_bps`: the spread of the book the exit walked
        #[arg(long)]
        spread: bool,
        /// price every stop exit (`how` 4) again, sold these ms after the trigger print, beside the walk's own row
        #[arg(long, value_delimiter = ',', requires_all = ["ticks", "signal"])]
        stop_at: Vec<i64>,
        /// the tick store, for `--stop-at`
        #[arg(long)]
        ticks: Option<PathBuf>,
        /// the run's signal and order delay, as its Extras keys (`mx=1;mr=P;...;ml=100`), for `--stop-at`
        #[arg(long)]
        signal: Option<String>,
        /// the offset of the MACD bars by grid (the cells' `mo`), over the one of `--signal`
        #[arg(long, default_value = "0:125,250:187,500:0,750:62")]
        grid_mo: String,
        /// the columns `entry_rest_usd` and `near_usd` of each lot (`blow-orders.tsv` beside its fills)
        #[arg(long)]
        entry_cols: bool,
        /// write beside the walk what prices each exit at any size (`walk::Quote`): needs `--beyond-after`
        #[arg(long)]
        quotes: Option<PathBuf>,
        /// price every stopped lot again through the book this many ms after its exit (columns `later_*`)
        #[arg(long)]
        later_ms: Option<i64>,
        /// only the lots with this `how`
        #[arg(long)]
        only_how: Option<u8>,
        /// count the coin-hours the store lacks and stop: nothing is fetched or written
        #[arg(long, requires = "store")]
        count_only: bool,
    },
    /// TK-1125: store files built from the vendor's changes alone, windows around asked moments (`warm.rs`)
    Warm(warm::Args),
    /// TK-1125, H-536: the run directories again with no stop sent before the news of the fill (`stopnews.rs`); no money printed
    StopNews {
        /// the four grids' run directories with `fills.tsv` and `macd-shape.tsv`
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `id:from:news_ms:lat_ms`: cell `from`'s rows written as cell `id`
        #[arg(long = "cell", required = true)]
        cells: Vec<String>,
        /// the tick store
        #[arg(long)]
        ticks: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
}

/// The dispatcher of `alpha-wickentry book`.
pub fn run(cmd: BookCmd) -> Result<()> {
    match cmd {
        BookCmd::Walk {
            fills,
            books,
            store,
            threads,
            streams,
            window_min,
            out,
            cells,
            exit_add_ms,
            max_age_ms,
            no_cap_tape,
            cap_own,
            beyond_after,
            tape,
            entry,
            risk,
            stop_pct,
            stops,
            exit_deeper,
            stored_only,
            discard,
            spread,
            stop_at,
            ticks,
            signal,
            grid_mo,
            entry_cols,
            later_ms,
            only_how,
            count_only,
            quotes,
        } => walk::run(&walk::Args {
            fills,
            books,
            spread,
            entry_cols,
            later_ms,
            only_how,
            count_only,
            quotes,
            later: match (ticks, signal) {
                (Some(ticks), Some(signal)) if !stop_at.is_empty() => Some(stopat::Req {
                    at: stop_at,
                    ticks,
                    signal: stopat::signal_cfg(&signal)?,
                    offsets: stopat::offsets(&grid_mo)?,
                    threads,
                }),
                _ => None,
            },
            store: store.map(|s| pipeline::Opts {
                stored_only,
                discard,
                ..pipeline::Opts::new(s, threads, streams, window_min)
            }),
            out,
            cells,
            exit_add_ms,
            max_age_ms,
            entry,
            risk,
            stop_pct,
            stops,
            exit_deeper,
            cap_tape: (!no_cap_tape).then_some(tape),
            cap_own,
            beyond_after,
        }),
        BookCmd::Warm(a) => warm::run(&a),
        BookCmd::StopNews {
            runs,
            cells,
            ticks,
            out,
            threads,
        } => stopnews::run(&stopnews::Args {
            runs,
            copies: stopnews::parse_copies(&cells)?,
            ticks,
            out,
            threads,
        }),
    }
}
