//! TK-1125: the stack walker of the wick research (`alpha::wickwalk`).
//! `alpha-wick cache --fills F.tsv --out C.bin [--root <tick store>] [--threads N]` — decode the tape of every window of the fills file once (the prints from the first fill, the 1-s grid).
//! `alpha-wick walk --fills F.tsv --cache C.bin --cells CELLS.tsv --out DIR [--threads N] [--coin-cells COIN.tsv] [--watch DIR]` — walk every cell over the cached windows: `rows.f64`, `m.f64`, `cells.txt` in DIR.
//! `--coin-cells` gates the named cells with the coin levers of `src/wickwalk/coin.rs` (trade stop, stop list, shortlist) and adds `gate.f64`; `--watch` is an `alpha-wickfit watch` directory (the 24-h quote volume of the shortlist). Neither flag: the walker as it was.
//! The flat formats: `src/wickwalk/io.rs`, `src/wickwalk/cache.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_walk_export.py`, `wick_walk_compare.py`.

use alpha::wickwalk::run::{build_cache, default_root, walk, CoinOpts};
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "alpha-wick", about = "TK-1125: the wick stack walker")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// decode the tape and the 1-s grid of every window of a fills file, once
    Cache {
        #[arg(long)]
        fills: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the tick store (default `/data/p42-tk599/tick-store`)
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// only these coins (comma list)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// walk the cells over the cached windows
    Walk {
        #[arg(long)]
        fills: PathBuf,
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// only these coins (comma list)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// only these cells (comma list of names)
        #[arg(long, value_delimiter = ',')]
        only_cells: Vec<String>,
        /// the coin levers of the named cells (TAB file: name lost_n day_r pause_h bar_r r_pct floor_q24 floor_natf)
        #[arg(long)]
        coin_cells: Option<PathBuf>,
        /// an `alpha-wickfit watch` directory with `syms.txt` and `q24.f64` (needed by a cell with floor_q24 > 0)
        #[arg(long)]
        watch: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Cache {
            fills,
            out,
            root,
            threads,
            only,
        } => build_cache(
            &fills,
            &out,
            &root.unwrap_or_else(default_root),
            threads,
            &only,
        ),
        Cmd::Walk {
            fills,
            cache,
            cells,
            out,
            threads,
            only,
            only_cells,
            coin_cells,
            watch,
        } => walk(
            &fills,
            &cache,
            &cells,
            &out,
            threads,
            &only,
            &only_cells,
            &CoinOpts {
                cells: coin_cells.as_deref(),
                watch: watch.as_deref(),
            },
        ),
    }
}
