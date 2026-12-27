//! TK-1125: the exits of the wick engine priced through the vendor's (CryptoHFTData) real order book of Binance futures.
//! `alpha-wickentry book quotes|moments|walk|read|touch|touch-read`; card `kb/task/TK-1125/book-reader.md`.
//! Owner: «я писал всё в раст» · «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом».
//!
//! The port of the Python `obq_b.py` (quotes: replay of the hour files), of the list scripts (moments) and of `bookpx.py` / `react10_real.py`
//! (walk). Prices and quantities are `f64`, parsed once from the vendor's decimal strings, as the Python reference does: a research pass, not
//! the decision path of `breakout::tick`.

pub mod entry;
pub mod events;
#[cfg(test)]
mod events_tests;
pub mod fetch;
pub mod hour;
pub mod meta;
pub mod moments;
pub mod pipeline;
pub mod quotes;
pub mod read;
mod recheck;
pub use recheck::newdays::{locked, repeated};
pub use recheck::{
    grant, load, load_based, load_charged, load_on_base, slope, Days, Lot, Obs, Pool,
};
pub(crate) mod replay;
pub mod risktables;
pub mod stopat;
pub mod stophole;
pub mod stopnews;
pub mod store;
pub mod taker;
pub mod touch;
pub mod tsv;
pub mod walk;
pub mod warm;

#[cfg(test)]
mod stickshare_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod walk_rr_tests;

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
    /// fill the store: every listed coin-hour not yet in it is downloaded once and written in the compact form
    Store {
        /// `coin <tab> ms UTC`
        #[arg(long)]
        list: PathBuf,
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        /// decode / encode threads
        #[arg(long, default_value_t = 6)]
        threads: usize,
        /// downloads at once
        #[arg(long, default_value_t = 16)]
        streams: usize,
        /// minutes of the hour kept around each listed moment (half before, half after), 0 = the whole hour (about 25 GB for 2 361 hours)
        #[arg(long, default_value_t = WINDOW_MIN)]
        window_min: u32,
    },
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
        /// an hour not in the store is fetched, stored and answered in the same pass
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long, default_value_t = 16)]
        streams: usize,
        #[arg(long, default_value_t = WINDOW_MIN)]
        window_min: u32,
        /// nothing is downloaded: a moment the store lacks stays unanswered
        #[arg(long)]
        stored_only: bool,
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
        /// taker: a moment at every fill too (the entry with the blow)
        #[arg(long, value_enum, default_value_t = taker::Entry::Maker)]
        entry: taker::Entry,
        #[arg(long)]
        out: PathBuf,
    },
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
    /// the price of our size at 0 - 5 s after the stop's (or MACD exit's) order arrives, and the gate's word (`stophole.rs`)
    Stophole {
        /// the four grids' run directories with `fills.tsv`, `rr-lots.tsv`
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// the stored `book walk` table of the same fills
        #[arg(long)]
        walk: PathBuf,
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        /// `sym day step` files
        #[arg(long, num_args = 1.., required = true)]
        steps: Vec<PathBuf>,
        /// the cell's Extras: the text of its `cells.in` name after the first `;`
        #[arg(long)]
        keys: String,
        /// the offset of the MACD bars by grid (the cells' `mo`)
        #[arg(long, default_value = "0:125,250:187,500:0,750:62")]
        grid_mo: String,
        /// contracts left out
        #[arg(long, value_delimiter = ',')]
        skip: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
        #[arg(long, default_value_t = 4)]
        streams: usize,
        #[arg(long, default_value_t = WINDOW_MIN)]
        window_min: u32,
    },
    /// the reading of a run from a table of trades (the `--out` of `walk`): levels, differences to a base cell, tails, the ten worst
    Read {
        /// the `--out` tables of `book walk`
        #[arg(long, num_args = 1.., required = true)]
        walk: Vec<PathBuf>,
        /// a directory: levels, months, tails, beyond, wayback, unmatched, hold, worst (.tsv) and read.md
        #[arg(long)]
        out: PathBuf,
        /// `cell, name, base, twin` (`-` = none, several bases with `,`): the cells read, what each is compared with, its row with the 5 % stop
        #[arg(long)]
        cells: Option<PathBuf>,
        /// `first-lots.tsv` files: the reading with one resting limit on the whole account
        #[arg(long, num_args = 1..)]
        first_lots: Vec<PathBuf>,
        /// the block of the bootstrap: 3day (from 1 Oct 2026 UTC), day (GMT+4), coin-day
        #[arg(long, value_enum, default_value_t = read::Block::ThreeDay)]
        block: read::Block,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        /// `blow-orders.tsv`: the one order holds the deposit from the moment it is sent (without it a fill holds the deposit)
        #[arg(long)]
        orders: Option<PathBuf>,
        /// read the `deep_*` columns of the walk (`--exit-deeper`) instead of the normal exit
        #[arg(long)]
        deeper: bool,
        /// the widened band is the point ± this many standard errors
        #[arg(long, default_value_t = 2.93)]
        wide_se: f64,
        /// compute that factor by sup-t over the cells given (longs and shorts apart) for each grid set and set
        #[arg(long, conflicts_with = "wide_se")]
        sup_t: bool,
    },
    /// what tells a dip from an avalanche at the -1 % touch: one row a lot, level and look, the gates and the counts (`touch`)
    Touch(Box<touch::Args>),
    /// the tables of the reading of `touch.tsv`
    TouchRead(touch::read::Args),
    /// the tables of the risk run: levels, the bar, the two accounts, paired differences, wins against the share needed
    Risk {
        /// run directories with `rr-positions.tsv`, `rr-lots.tsv`, `rr-cells.tsv` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// the tables of the entry with the blow instead, from `fills.tsv` and `blow-orders.tsv` of `--run` (`followtables.rs`); takes
        /// `--cells`, `--names` (`cell <tab> name`), `--real`, `--out`, `--draws`, `--seed`, `--threads`
        #[arg(long, requires = "names", requires = "cells")]
        fills_only: bool,
        /// the engine's cells files (`canon` holds the stop `ihs`)
        #[arg(long, num_args = 1.., requires = "fills_only")]
        cells: Vec<PathBuf>,
        /// `--out` tables of `book walk` over the same fills: every table at the real price too; a (cell, grid) of a later table is taken
        /// from it alone
        #[arg(long, num_args = 1..)]
        real: Vec<PathBuf>,
        /// `cells-rr.names`: names of the cells and their neighbours in stop and target
        #[arg(long)]
        names: Option<PathBuf>,
        /// a directory: cells, months, pair, need, check (.tsv) and read.md
        #[arg(long)]
        out: PathBuf,
        /// `s,b` (ids or names): the paired difference s - b; several allowed
        #[arg(long)]
        pair: Vec<String>,
        /// cells (ids or names) read against the share of wins they need
        #[arg(long)]
        need: Vec<String>,
        /// draws of 3-day blocks, 0 = no bands
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
    /// the second model over the blows (`meta.rs`): the feature table of the events, then the planted check and the reading
    Meta {
        #[command(subcommand)]
        cmd: meta::MetaCmd,
    },
    /// each event-bar row against its base over the grids (`events.rs`): pairs, cold lots, $ with its band, the level of the largest difference
    Events {
        /// run directories with `fills.tsv` and `macd-shape.tsv`, one a grid
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `base:row,row,first-last[@flow row]` (cell ids); several allowed
        #[arg(long = "group", required = true)]
        groups: Vec<String>,
        /// the rows of one clock: the pairs on the lots warm in all of them; several allowed
        #[arg(long = "sizes")]
        sizes: Vec<String>,
        /// a cell file of the run, for the names
        #[arg(long)]
        names: Option<PathBuf>,
        /// a directory: `pair.tsv`, `level.tsv`, `counts.tsv`
        #[arg(long)]
        out: PathBuf,
        /// draws of days for the band
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        /// draws of day signs for the level, above 20 days (up to 20 every pattern is read)
        #[arg(long, default_value_t = 10_000)]
        sign_draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        /// where the days begin (default 2026-12-01 00:00 UTC)
        #[arg(long, default_value_t = 1_796_083_200_000)]
        origin_ms: i64,
    },
    /// what a late entry order costs the base line at the real book, no engine run (PS-1482 MAIN 1, `late.rs`)
    Late {
        /// run directories with `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `cells-read.tsv`: `cell <tab> name`
        #[arg(long)]
        names: PathBuf,
        /// the `--out` table of `book walk` over the same fills
        #[arg(long)]
        walk: PathBuf,
        /// a directory: line-late-res, gate, taken-back (.tsv) and summary.txt
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        main: u32,
        /// the cell read at `--five-pct` % of blow and more
        #[arg(long)]
        five: u32,
        #[arg(long, default_value_t = 5.0)]
        five_pct: f64,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
    /// TK-1125: the look at a stretch of days given as arguments: the counts before $, the three words, the full set (`newdays.rs`)
    NewDays(Box<recheck::newdays::Args>),
    /// TK-1125: store files built from the vendor's changes alone, windows around asked moments (`warm.rs`)
    Warm(warm::Args),
    /// TK-1125: two readings of the same lots side by side, lot by lot (`warm.rs`)
    WarmDiff(warm::DiffArgs),
    /// TK-1125, PS-1508: the tables of the re-check map (`recheck.rs`)
    Recheck {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        /// `{"SYM": onboard ms}`
        #[arg(long)]
        ages: PathBuf,
        /// the walk of the run with the list's cell
        #[arg(long)]
        list_walk: PathBuf,
        #[arg(long, default_value_t = 504)]
        list_cell: u32,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        /// the thin book: write the moments to ask `book quotes` and stop
        #[arg(long, conflicts_with = "thin_books")]
        thin_moments: Option<PathBuf>,
        /// the thin book: the answers to those moments; only `thin.tsv` is written
        #[arg(long)]
        thin_books: Option<PathBuf>,
    },
    /// TK-1125, H-531, PS-1539: the burst of volume (`alive`, `burst`) against the live rule's lots (`volumeburst.rs`)
    Burst {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// the marks and the counts only, no lot's money
        #[arg(long)]
        blind: bool,
    },
    /// TK-1125, H-529, PS-1535: marks of a stick that still flies, against the live rule's lots (`stillflying.rs`)
    Flying {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 3)]
        threads: usize,
    },
    /// TK-1125, H-517 .. H-524, BLIND: the coin's passport, one value a lot at the send; no R (`passport.rs`)
    Passport {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        /// directories of the daily `metrics` zips
        #[arg(long, num_args = 1.., required = true)]
        metrics: Vec<PathBuf>,
        /// directories of the daily 1-minute mark price zips
        #[arg(long, num_args = 1.., required = true)]
        mark_price: Vec<PathBuf>,
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        /// every blow of 2.5 % in 1 s of every contract
        #[arg(long)]
        blows: PathBuf,
        /// every blow of 2.5 % in up to 5 s, for `return`
        #[arg(long)]
        slow_blows: PathBuf,
        /// the tape marks of the blows of `--blows`, for `stranger` and `hand`
        #[arg(long)]
        who: PathBuf,
        /// the R step of the registered page, after the blind one
        #[arg(long)]
        read_r: bool,
        /// `{"SYM": onboard ms}`
        #[arg(long)]
        ages: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// TK-1125, H-516, PS-1528: lots by the state at the bar closes after the fill, what is left to win from there (`backinside.rs`)
    Backinside {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        /// the engine's context root with `<month>/ticks.tsv`
        #[arg(long)]
        ticks: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// TK-1125, H-491, PS-1526: a blow with no liquidation leaves at the quick MACD (`noliq.rs`); without `--money` the blind part
    Noliq {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        /// `coin sd t`: the PS-1493 events
        #[arg(long)]
        site: PathBuf,
        /// the vendor's liquidation hours
        #[arg(long)]
        liq: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 4)]
        threads: usize,
        /// read the money too (after the blind part is committed)
        #[arg(long)]
        money: bool,
    },
    /// TK-1125: the state in place of the quiet minute, cell 1504 with `bh=1` (`quiet.rs`); without `--walk` the blind part, no $
    Quiet {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        days: PathBuf,
        #[arg(long)]
        walk: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4_000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// TK-1125, PS-1524: after a stop the side waits for the exit MACD's turn, cell 1504 with `bh=2` (`turn.rs`); without `--walk` the blind part, no $
    Turn {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        days: PathBuf,
        #[arg(long)]
        walk: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4_000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// TK-1125, H-497: the delay curve of the live rule (`delay.rs`); without `--walk` the blind part, no $
    Delay {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        #[arg(long)]
        walk: Option<PathBuf>,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 6)]
        threads: usize,
    },
    /// TK-1125, H-571: the cells of the key `ma` beside the live rule (`markgate_read.rs`)
    MarkGate {
        /// the four grids' run directories of the `stop-news` pass
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        /// the directories of the mark rows
        #[arg(long = "mark-rows", num_args = 1.., required = true)]
        marks: Vec<PathBuf>,
        /// `name:id`, the live rule first
        #[arg(long = "cell", required = true)]
        cells: Vec<String>,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125, H-571: the share of the stick left beyond the fill (`stickshare.rs`)
    StickShare {
        /// the list of blows with `coin sd t0 ref`
        #[arg(long)]
        sticks: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        /// `set:name:path` of a `lots.tsv` of `book flight --lots`
        #[arg(long = "lots", required = true)]
        lots: Vec<String>,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125, H-528: the tables of the hold of the order, the key `hd` (`hold.rs`)
    Hold {
        /// the four grids' run directories of the hold pass
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        walk: PathBuf,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        /// the run directories of the delay curve, for the gate of hold 16
        #[arg(long = "gate-run", num_args = 1..)]
        gate_runs: Vec<PathBuf>,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        /// `kind:d_ms:cell`, read in place of the list of `hold.rs`
        #[arg(long = "cell")]
        cells: Vec<String>,
        /// beside every cell a row of the longs of the live rule with the cell's shorts (H-530)
        #[arg(long)]
        mix: bool,
        /// also write `hold-granted.tsv`, the lots that found room on the deposit
        #[arg(long)]
        granted: bool,
        /// beside every cell a row of live's lots on the fine step with the cell's on the coarse one, the coarse set too (H-590)
        #[arg(long)]
        by_step: bool,
        /// the books (cell ids; a mix is the cell's + 100000) laid beside the live rule in the drawdown tables
        #[arg(long, value_delimiter = ',')]
        dd: Vec<u32>,
        /// `cell:against`: the two books lot by lot, the orders refused twice, five orders beside the tape (the first pair)
        #[arg(long = "pair")]
        pairs: Vec<String>,
        /// `main:five`: the page of H-539 (blows by size, sizes, stops, worst lots, crowding, five small fills)
        #[arg(long)]
        quick: Vec<String>,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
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
    /// TK-1125, PS-1515: the order short of the extreme (`short.rs`); without `--walk` the blind gate, no $
    Short {
        /// the four grids' run directories
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `coin sym day usd step_e8`
        #[arg(long)]
        days: PathBuf,
        #[arg(long)]
        walk: Option<PathBuf>,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 6)]
        threads: usize,
    },
    /// the tables of the order in flight and of the entry delay: model price, real book, fill rule (`flight.rs`)
    Flight {
        /// run directories with `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// the `--out` table of `book walk` over the same fills; none = the model price only
        #[arg(long)]
        walk: Option<PathBuf>,
        /// the runs that hold the base cells of other delays
        #[arg(long = "base-run", num_args = 1..)]
        base_runs: Vec<PathBuf>,
        #[arg(long, num_args = 1..)]
        base_walk: Vec<PathBuf>,
        /// `cell <tab> name <tab> label <tab> base`
        #[arg(long)]
        names: PathBuf,
        /// a directory: table.tsv and kinds.tsv
        #[arg(long)]
        out: PathBuf,
        /// with `--next-ctx`: the tables of the next extreme (`next.rs`), the reader's `events.tsv`
        #[arg(long, requires = "next_ctx")]
        next_events: Option<PathBuf>,
        /// the context directory with `<block>/ticks.tsv`
        #[arg(long, requires = "next_events")]
        next_ctx: Option<PathBuf>,
        /// with the three below: the tables of the robot on every contract (`all_coins.rs`), `days.tsv`
        #[arg(long, requires_all = ["all_rank", "all_events"])]
        all_days: Option<PathBuf>,
        /// the directory with `rank.i16` and `rank-syms.txt`
        #[arg(long, requires = "all_days")]
        all_rank: Option<PathBuf>,
        /// the known wicks, `sym tk`
        #[arg(long, requires = "all_days")]
        all_events: Option<PathBuf>,
        /// the minute store
        #[arg(long, default_value = crate::wickfit::M42_ROOT)]
        m42: PathBuf,
        /// the cell of every contract and the list's cell
        #[arg(long, default_value_t = 1504)]
        all_cell: u32,
        #[arg(long, default_value_t = 504)]
        list_cell: u32,
        /// with `--all-days`: the deposit of resting orders beside today's and the choice by price step, from these `sym day step`
        #[arg(long, num_args = 1.., requires = "all_days")]
        all_resting: Vec<PathBuf>,
        #[arg(long, default_value_t = 5.0)]
        five_pct: f64,
        /// the tables by the size of the blow at the send instead (`border*.tsv`)
        #[arg(long)]
        border: bool,
        /// the joint row of PS-1489 instead (`both*.tsv`)
        #[arg(long)]
        joint: bool,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// write here the kept lots of `--lots-cell` at the real price (`lots.tsv`) and the row of its first grid (`grid0.tsv`)
        #[arg(long, requires = "lots_cell")]
        lots: Option<PathBuf>,
        #[arg(long, requires = "lots")]
        lots_cell: Option<u32>,
        /// `--lots` at our own side's price (`cut_own`) in place of the last print's
        #[arg(long, requires = "lots")]
        lots_own: bool,
        /// `--lots`: the deposit counts only the lots whose price step of the day before is under this part of the entry price
        #[arg(long, requires = "lots_ticks")]
        lots_step_under: Option<f64>,
        /// the step files of `--lots-step-under`: `sym <tab> day <tab> step`, no head
        #[arg(long, num_args = 1.., requires = "lots_step_under")]
        lots_ticks: Vec<PathBuf>,
        /// `--lots`: the $ the open lots may hold together, 1000 = leverage 2 on the 500 $ deposit
        #[arg(long, default_value_t = 500.0, requires = "lots")]
        buying_power: f64,
        /// `--lots` with sizes that follow the deposit: a lot risks this many % of it, the order at most this many times it
        #[arg(long, requires = "lots")]
        reinvest_lev: Option<f64>,
        /// `--reinvest-lev` with the deposit held at 500 $ (the gate: the engine's sizes come back)
        #[arg(long, requires = "reinvest_lev")]
        reinvest_frozen: bool,
        /// `--reinvest-lev`: no order above this many $
        #[arg(long, requires = "reinvest_lev")]
        order_ceil: Option<f64>,
        /// an exit without a book whose volume band has fewer than 30 walked lots takes the charge of all lots
        #[arg(long)]
        beyond_after: bool,
        /// an exit without a book is charged from this cell's walked lots alone, the deposit's volume bands without a floor on lots
        #[arg(long)]
        charge_cell: Option<u32>,
    },
    /// the tables of the wait before the send, both ties of the arrival ms (`wait.rs`)
    Wait {
        /// run directories with `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// the `--out` table of `book walk --cap-tape` over the same fills
        #[arg(long)]
        walk: PathBuf,
        /// `cell <tab> name <tab> label <tab> base <tab> robot <tab> entry <tab> wait <tab> tie`
        #[arg(long)]
        names: PathBuf,
        /// a directory: wait-table.tsv, wait-metrics.tsv, wait-blows.tsv, wait-choice.tsv
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = crate::wickentry::tape::ROOT)]
        tape: PathBuf,
        #[arg(long, default_value = STORE)]
        store: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// the reading of the map of the blow (PS-1476): own trades, slow trades, rings, the map, three prices (`rings.rs`)
    Rings {
        /// run directories with `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `cells-read.tsv`: `cell <tab> name`
        #[arg(long)]
        names: PathBuf,
        /// `--out` tables of `book walk` over the same fills
        #[arg(long, num_args = 1..)]
        walk: Vec<PathBuf>,
        /// $ a trade the model price is over the real one
        #[arg(long, default_value_t = 0.17)]
        gap: f64,
        /// the same for blows slower than 4 % in 1 s
        #[arg(long, default_value_t = 0.30)]
        gap_slow: f64,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
    /// the blow entry on every contract (`blow-elsewhere-prereg.md`): groups by coin, the rule of 5 % at the bounce print, costs first (`elsewhere.rs`)
    Elsewhere {
        /// run directories with `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// `cell <tab> name` with a header
        #[arg(long)]
        names: PathBuf,
        /// `--out` of `book walk --spread` over the fills of the main cell
        #[arg(long, num_args = 1..)]
        walk: Vec<PathBuf>,
        /// the context root of the old windows (`<dir>/<block>/`)
        #[arg(long)]
        old_ctx: PathBuf,
        /// `key:first-day:last-day,...`, as `retune run --blocks`
        #[arg(long)]
        blocks: String,
        /// the hour-rank bound of the engine's selector (`topn`)
        #[arg(long, default_value_t = 25)]
        topn: i64,
        /// its arming, `minutes:wicks`
        #[arg(long, default_value = "2880:0")]
        arm: String,
        /// `days.tsv` and `coins.tsv` of `blow-list`
        #[arg(long)]
        list: PathBuf,
        /// the tick store
        #[arg(long)]
        ticks: PathBuf,
        #[arg(long, default_value = "LYNUSDT")]
        exclude: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// step 0: MAIN 1 in the model less the gap of the list, no walk
        #[arg(long)]
        model_only: bool,
        /// MAIN 2 and the later sales alone: the walk holds the stopped lots
        #[arg(long, conflicts_with = "model_only")]
        stops_only: bool,
        /// the reading of the other lists (`new-list-prereg.md`): the table of known wicks, `sym <tab> tk ...` with a header
        #[arg(long, conflicts_with_all = ["model_only", "stops_only"])]
        lists: Option<PathBuf>,
        /// with `--lists`: write the fills of the listed blows, one directory a run, for `book walk`
        #[arg(long, requires = "lists")]
        walk_list: Option<PathBuf>,
    },
    /// the working line, one rule at a time (PS-1482): gates, table, MAIN 2, the timer, the map's words (`line.rs`)
    Line {
        /// run directories with `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv`, `run.json` (one a grid)
        #[arg(long = "run", num_args = 1.., required = true)]
        runs: Vec<PathBuf>,
        /// the stored runs of the map of the blow, one a grid, in the order of `--run`
        #[arg(long, num_args = 1.., required = true)]
        stored: Vec<PathBuf>,
        /// runs of the coin the main run leaves out
        #[arg(long, num_args = 1..)]
        lyn: Vec<PathBuf>,
        /// `cells-read.tsv`: `cell, name, base, twin`
        #[arg(long)]
        names: PathBuf,
        /// `--out` tables of `book walk` over the same fills
        #[arg(long, num_args = 1.., required = true)]
        walk: Vec<PathBuf>,
        /// the tick store
        #[arg(long)]
        ticks: PathBuf,
        #[arg(long, default_value = "2026-10-01")]
        first_day: String,
        #[arg(long, default_value = "2026-12-18")]
        last_day: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4000)]
        draws: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
}

/// The dispatcher of `alpha-wickentry book`.
pub fn run(cmd: BookCmd) -> Result<()> {
    match cmd {
        BookCmd::Meta { cmd } => meta::run(cmd),
        BookCmd::Events {
            runs,
            groups,
            sizes,
            names,
            out,
            draws,
            sign_draws,
            seed,
            origin_ms,
        } => events::run(&events::Args {
            runs,
            groups,
            sizes,
            names,
            out,
            draws,
            sign_draws,
            seed,
            origin_ms,
        }),
        BookCmd::Store {
            list,
            store,
            threads,
            streams,
            window_min,
        } => quotes::fill(
            &list,
            &pipeline::Opts::new(store, threads, streams, window_min),
        ),
        BookCmd::Quotes {
            list,
            out,
            info,
            store,
            threads,
            streams,
            window_min,
            stored_only,
        } => quotes::run(
            &list,
            &out,
            info.as_deref(),
            &pipeline::Opts {
                stored_only,
                ..pipeline::Opts::new(store, threads, streams, window_min)
            },
        ),
        BookCmd::Moments {
            fills,
            have,
            cells,
            exit_add_ms,
            entry,
            out,
        } => moments::run(&fills, &have, &cells, exit_add_ms, entry, &out),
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
        BookCmd::Stophole {
            runs,
            walk,
            store,
            tape,
            steps,
            keys,
            grid_mo,
            skip,
            out,
            threads,
            streams,
            window_min,
        } => stophole::run(&stophole::Args {
            runs,
            walk,
            store: pipeline::Opts::new(store, threads, streams, window_min),
            tape,
            steps,
            keys,
            grid_mo,
            skip,
            out,
            threads,
        }),
        BookCmd::Read {
            walk,
            out,
            cells,
            first_lots,
            block,
            draws,
            seed,
            orders,
            deeper,
            wide_se,
            sup_t,
        } => read::run(&read::Args {
            walk,
            out,
            cells,
            first_lots,
            block,
            draws,
            seed,
            orders,
            deeper,
            wide_se,
            sup_t,
        }),
        BookCmd::Late {
            runs,
            names,
            walk,
            out,
            main,
            five,
            five_pct,
            tape,
            store,
            draws,
            seed,
            threads,
        } => risktables::follow::rings::late::run(&risktables::follow::rings::late::LateArgs {
            runs,
            names,
            walk,
            out,
            main,
            five,
            five_pct,
            tape,
            books: pipeline::Opts::new(store, threads, 16, WINDOW_MIN),
            draws,
            seed,
            threads,
        }),
        BookCmd::NewDays(a) => recheck::newdays::run(&a),
        BookCmd::Warm(a) => warm::run(&a),
        BookCmd::WarmDiff(a) => warm::diff(&a),
        BookCmd::Recheck {
            runs,
            walk,
            days,
            ages,
            list_walk,
            list_cell,
            tape,
            out,
            draws,
            seed,
            threads,
            thin_moments,
            thin_books,
        } => recheck::run(&recheck::Args {
            runs,
            walk,
            days,
            ages,
            list_walk,
            list_cell,
            tape,
            out,
            draws,
            seed,
            threads,
            thin_moments,
            thin_books,
        }),
        BookCmd::Burst {
            runs,
            walk,
            days,
            tape,
            out,
            threads,
            blind,
        } => recheck::volumeburst::run(&recheck::volumeburst::Args {
            runs,
            walk,
            days,
            tape,
            out,
            threads,
            blind,
        }),
        BookCmd::Flying {
            runs,
            walk,
            days,
            tape,
            out,
            threads,
        } => recheck::stillflying::run(&recheck::stillflying::Args {
            runs,
            walk,
            days,
            tape,
            out,
            threads,
        }),
        BookCmd::Passport {
            runs,
            walk,
            days,
            metrics,
            mark_price,
            store,
            blows,
            slow_blows,
            who,
            ages,
            tape,
            out,
            threads,
            read_r,
        } => recheck::passport::run(&recheck::passport::Args {
            runs,
            walk,
            days,
            metrics,
            mark_price,
            store,
            blows,
            slow_blows,
            who,
            ages,
            tape,
            out,
            threads,
            read_r,
        }),
        BookCmd::Backinside {
            runs,
            walk,
            days,
            ticks,
            tape,
            out,
            draws,
            seed,
            threads,
        } => recheck::backinside::run(&recheck::backinside::Args {
            runs,
            walk,
            days,
            ticks,
            tape,
            out,
            draws,
            seed,
            threads,
        }),
        BookCmd::Noliq {
            runs,
            walk,
            days,
            site,
            liq,
            tape,
            out,
            draws,
            seed,
            threads,
            money,
        } => recheck::noliq::run(&recheck::noliq::Args {
            runs,
            walk,
            days,
            site,
            liq,
            tape,
            out,
            draws,
            seed,
            threads,
            money,
        }),
        BookCmd::Quiet {
            runs,
            days,
            walk,
            out,
            draws,
            seed,
        } => recheck::quiet::run(&recheck::quiet::Args {
            runs,
            days,
            walk,
            out,
            draws,
            seed,
        }),
        BookCmd::Turn {
            runs,
            days,
            walk,
            out,
            draws,
            seed,
        } => recheck::turn::run(&recheck::turn::Args {
            runs,
            days,
            walk,
            out,
            draws,
            seed,
        }),
        BookCmd::Delay {
            runs,
            days,
            walk,
            tape,
            out,
            draws,
            seed,
            threads,
        } => recheck::delay::run(&recheck::delay::Args {
            runs,
            days,
            walk,
            tape,
            out,
            draws,
            seed,
            threads,
        }),
        BookCmd::MarkGate {
            runs,
            walk,
            days,
            tape,
            marks,
            cells,
            threads,
            draws,
            seed,
            out,
        } => recheck::markgate_read::run(&recheck::markgate_read::Args {
            runs,
            walk,
            days,
            tape,
            marks,
            cells,
            threads,
            draws,
            seed,
            out,
        }),
        BookCmd::StickShare {
            sticks,
            tape,
            lots,
            threads,
            out,
        } => recheck::stickshare::run(&recheck::stickshare::Args {
            sticks,
            tape,
            lots,
            threads,
            out,
        }),
        BookCmd::Hold {
            runs,
            walk,
            days,
            gate_runs,
            tape,
            cells,
            mix,
            granted,
            by_step,
            dd,
            pairs,
            quick,
            threads,
            out,
            draws,
            seed,
        } => recheck::hold::run(&recheck::hold::Args {
            runs,
            walk,
            pairs: recheck::hold::parse_pairs(&pairs)?,
            quick: recheck::hold::parse_pairs(&quick)?,
            days,
            gate_runs,
            tape,
            cells: recheck::hold::parse_cells(&cells)?,
            mix,
            by_step,
            granted,
            dd,
            threads,
            out,
            draws,
            seed,
        }),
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
        BookCmd::Short {
            runs,
            days,
            walk,
            tape,
            out,
            draws,
            seed,
            threads,
        } => recheck::short::run(&recheck::short::Args {
            runs,
            days,
            walk,
            tape,
            out,
            draws,
            seed,
            threads,
        }),
        BookCmd::Flight {
            runs,
            walk,
            base_runs,
            base_walk,
            names,
            out,
            next_events,
            next_ctx,
            all_days,
            all_rank,
            all_events,
            m42,
            all_cell,
            list_cell,
            all_resting,
            five_pct,
            border,
            joint,
            tape,
            store,
            draws,
            seed,
            threads,
            lots,
            lots_cell,
            lots_own,
            lots_step_under,
            lots_ticks,
            buying_power,
            reinvest_lev,
            reinvest_frozen,
            order_ceil,
            beyond_after,
            charge_cell,
        } => risktables::follow::rings::late::flight::run(
            &risktables::follow::rings::late::flight::FlightArgs {
                runs,
                walk,
                base_runs,
                base_walk,
                names,
                out,
                next: next_events.zip(next_ctx).map(|(events, ctx)| {
                    risktables::follow::rings::late::flight::next::NextArgs { events, ctx }
                }),
                all: all_days
                    .zip(all_rank)
                    .zip(all_events)
                    .map(|((days, rank), events)| {
                        risktables::follow::rings::late::flight::all_coins::AllArgs {
                            days,
                            rank,
                            events,
                            m42,
                            cell: all_cell,
                            list: list_cell,
                            resting: all_resting,
                        }
                    }),
                five_pct,
                border,
                joint,
                tape,
                books: pipeline::Opts {
                    stored_only: true,
                    ..pipeline::Opts::new(store, threads, 16, WINDOW_MIN)
                },
                draws,
                seed,
                threads,
                lots: lots_cell.zip(lots),
                lots_own,
                lots_step_under,
                lots_ticks,
                power: buying_power,
                reinvest: reinvest_lev.map(|lev| {
                    risktables::follow::rings::late::flight::ReinvestArgs {
                        lev,
                        frozen: reinvest_frozen,
                        ceil: order_ceil.unwrap_or(f64::INFINITY),
                    }
                }),
                beyond_after,
                charge_cell,
            },
        ),
        BookCmd::Wait {
            runs,
            walk,
            names,
            out,
            tape,
            store,
            draws,
            seed,
            threads,
        } => risktables::follow::rings::late::flight::wait::run(
            &risktables::follow::rings::late::flight::FlightArgs {
                runs,
                walk: Some(walk),
                base_runs: Vec::new(),
                base_walk: Vec::new(),
                names,
                out,
                next: None,
                all: None,
                five_pct: f64::INFINITY,
                border: false,
                joint: false,
                tape,
                books: pipeline::Opts {
                    stored_only: true,
                    ..pipeline::Opts::new(store, threads, 16, WINDOW_MIN)
                },
                draws,
                seed,
                threads,
                lots: None,
                lots_own: false,
                lots_step_under: None,
                lots_ticks: Vec::new(),
                power: 500.0,
                reinvest: None,
                beyond_after: false,
                charge_cell: None,
            },
        ),
        BookCmd::Touch(a) => touch::run(&a),
        BookCmd::TouchRead(a) => touch::read::run(&a),
        BookCmd::Rings {
            runs,
            names,
            walk,
            gap,
            gap_slow,
            out,
            draws,
            seed,
            threads,
        } => risktables::follow::rings::run(&risktables::follow::rings::Args {
            runs,
            names,
            walk,
            gap,
            gap_slow,
            out,
            draws,
            seed,
            threads,
        }),
        BookCmd::Line {
            runs,
            stored,
            lyn,
            names,
            walk,
            ticks,
            first_day,
            last_day,
            out,
            draws,
            seed,
            threads,
        } => risktables::follow::rings::line::run(&risktables::follow::rings::line::Args {
            runs,
            stored,
            lyn,
            names,
            walk,
            ticks,
            first_day,
            last_day,
            out,
            draws,
            seed,
            threads,
        }),
        BookCmd::Elsewhere {
            runs,
            names,
            walk,
            old_ctx,
            blocks,
            topn,
            arm,
            list,
            ticks,
            exclude,
            out,
            draws,
            seed,
            threads,
            model_only,
            stops_only,
            lists,
            walk_list,
        } => {
            risktables::follow::rings::elsewhere::run(&risktables::follow::rings::elsewhere::Args {
                runs,
                names,
                walk,
                old_ctx,
                blocks,
                topn,
                arm,
                list,
                ticks,
                exclude,
                out,
                draws,
                seed,
                threads,
                lists,
                walk_list,
                only: match (model_only, stops_only) {
                    (true, _) => risktables::follow::rings::elsewhere::Only::Step0,
                    (_, true) => risktables::follow::rings::elsewhere::Only::Stops,
                    _ => risktables::follow::rings::elsewhere::Only::All,
                },
            })
        }
        BookCmd::Risk {
            runs,
            fills_only,
            cells,
            real,
            names,
            out,
            pair,
            need,
            draws,
            seed,
            threads,
        } => match names {
            Some(names) if fills_only => risktables::follow::run(&risktables::follow::Args {
                runs,
                cells,
                names,
                real,
                out,
                draws,
                seed,
                threads,
            }),
            names => risktables::run(&risktables::Args {
                runs,
                real,
                names,
                out,
                pairs: pair,
                need,
                draws,
                seed,
                threads,
            }),
        },
    }
}
