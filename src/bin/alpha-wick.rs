//! TK-1125: the stack walker of the wick research (`alpha::wickwalk`).
//! `alpha-wick cache --fills F.tsv --out C.bin [--root <tick store>] [--threads N]` — decode the tape of every window of the fills file once (the prints from the first fill, the 1-s grid).
//! `alpha-wick walk --fills F.tsv --cache C.bin --cells CELLS.tsv --out DIR [--threads N] [--coin-cells COIN.tsv] [--watch DIR]` — walk every cell over the cached windows: `rows.f64`, `m.f64`, `cells.txt` in DIR.
//! `--coin-cells` gates the named cells with the coin levers of `src/wickwalk/coin.rs` (trade stop, stop list, shortlist) and adds `gate.f64`; `--watch` is an `alpha-wickfit watch` directory (the 24-h quote volume of the shortlist). Neither flag: the walker as it was.
//! `alpha-wick agg --fills F.tsv --walk DIR [--ctrl ctrl-live] --out T.csv` — the per-cell table (money, % exited, largest drawdown realised / at 1-s marks, in %).
//! `alpha-wick tables --runs RUNS.tsv --out DIR [--ctrl ctrl-live] [--money-floor 50]` — the tables of a set of walks (money % of the same base and phase with no stop, the largest drawdown, the share of fills stopped): `tables.csv`, `tables.md`.
//! `alpha-wick capital --runs RUNS.tsv --out DIR [--ctrl ctrl-live] [--windows WINDOWS.tsv] [--against capitals.csv]` — one capital per coin = the most `ctrl-live` positions open at one instant, the maximum over the runs, × 500 $ (`capitals.csv`, `no-capital.txt`, `against.csv`); a run dir `-` reads the exit time from the fills file's `t_out0`.
//! `alpha-wick reading --runs RUNS.tsv --null mtm-null.csv --out DIR [--ctrl ctrl-live] [--base stk-rgk0.25] [--test stk-rgk0.25-offw]` — the thesis counts a / b / c and the label L0 – L4 of the second month by the pre-registered rule (`reading.md`, `reading.csv`).
//! `alpha-wick selnull --runs RUNS.tsv --cells CELLS.tsv --out DIR [--base stk-rgk0.25] [--test stk-rgk0.25-offw] [--seeds 200] [--seed 7] [--threads N]` — the MTM selection null of a ladder-off cell (`mtm-null.csv`, `mtm-null-draws.csv`).
//! `alpha-wick blocknull --runs RUNS.tsv --cells CELLS.tsv --base S --test CELL --out DIR [--seeds 1000] [--seed 7] [--threads N] [--synthetic N,H]` — the block null of a coin-lever cell: random coin-periods of the cell's own shape over the stored rows of S (`block-null.csv`, `block-null-parts.csv`, `block-null-draws.csv`).
//! The flat formats: `src/wickwalk/io.rs`, `src/wickwalk/cache.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_walk_export.py`, `wick_walk_compare.py`.

use alpha::wickwalk::agg::run_agg;
use alpha::wickwalk::blocknull;
use alpha::wickwalk::capital;
use alpha::wickwalk::reading::{self, Names};
use alpha::wickwalk::run::{build_cache, default_root, walk, CoinOpts};
use alpha::wickwalk::selnull::{self, Params};
use alpha::wickwalk::tables::tables;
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
        /// one fills file, or several (comma list): the cache and the cells are read once, the output of file F goes to `<out>/<stem of F>/`
        #[arg(long, value_delimiter = ',')]
        fills: Vec<PathBuf>,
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
    /// the block null of a coin-lever cell over the stored rows of the base cell
    Blocknull {
        /// tab separated lines `label fills_path cache_path [walk_dir]`
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cell whose stored fills are thinned
        #[arg(long)]
        base: String,
        /// the lever cell(s) whose blocks are re-placed, comma separated (the walk dirs hold `blocks.f64`); the result of a cell is in `--out/<cell>/`
        #[arg(long)]
        test: String,
        /// lever cells of the family that are not run: each enters the family sum at the per-cell bar 0.05
        #[arg(long, default_value_t = 0)]
        unrun: usize,
        #[arg(long, default_value_t = 1000)]
        seeds: usize,
        /// draw `i` uses the pattern of `seed + i`
        #[arg(long, default_value_t = 7)]
        seed: u32,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// timing run: N pauses of H hours per coin (`N,H`) instead of the cell's blocks
        #[arg(long)]
        synthetic: Option<String>,
    },
    /// the per-cell table of a walk directory: money, % exited, largest drawdown realised and at 1-s marks (CSV)
    Agg {
        #[arg(long)]
        fills: PathBuf,
        /// the directory of one walk (`rows.f64`, `m.f64`, `cells.txt`)
        #[arg(long)]
        walk: PathBuf,
        /// the control cell: the base exit with no rule; its money is the 100 %
        #[arg(long, default_value = "ctrl-live")]
        ctrl: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// the tables of a set of walks: money % of the same base and phase with no stop, drawdowns, share of fills stopped
    Tables {
        /// tab separated lines `label base phase_ms fills_path run_dir`
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cell with no stop (the denominator of the money %)
        #[arg(long, default_value = "ctrl-live")]
        ctrl: String,
        /// money % at or above which a cell "keeps" the money of the base
        #[arg(long, default_value_t = 50.0)]
        money_floor: f64,
    },
    /// one capital per coin: the most `ctrl-live` positions open at one instant, the maximum over the runs, x 500 $; the coins with no capital counted
    Reading {
        /// tab separated lines `label base phase_ms fills_path run_dir` (the labels of the null's rows)
        #[arg(long)]
        runs: PathBuf,
        /// `mtm-null.csv` of `alpha-wick selnull` (`mtm-null-draws.csv` beside it)
        #[arg(long = "null")]
        null_csv: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "ctrl-live")]
        ctrl: String,
        #[arg(long, default_value = "stk-rgk0.25")]
        base: String,
        #[arg(long, default_value = "stk-rgk0.25-offw")]
        test: String,
    },
    Capital {
        /// tab separated lines `label base phase_ms fills_path run_dir` (`run_dir` `-`: the exit time is the fills file's `t_out0`)
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cell whose exits count (it must keep every fill)
        #[arg(long, default_value = "ctrl-live")]
        ctrl: String,
        /// the coins that have windows (a windows file, symbol in field 2, or one symbol a line): a coin with no position is counted as having no capital
        #[arg(long)]
        windows: Option<PathBuf>,
        /// a stored capitals csv (`coin,capital,...`) to print the rule against
        #[arg(long)]
        against: Option<PathBuf>,
    },
    /// the MTM selection null of a ladder-off cell: refuse as many RANDOM fills of the base cell as the test cell removes, re-walk, the largest MTM dd of every draw
    Selnull {
        /// tab separated lines `label fills_path cache_path`
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "stk-rgk0.25")]
        base: String,
        #[arg(long, default_value = "stk-rgk0.25-offw")]
        test: String,
        #[arg(long, default_value_t = 200)]
        seeds: usize,
        /// draw `i` is `Pcg64(seed + i)`
        #[arg(long, default_value_t = 7)]
        seed: u32,
        #[arg(long, default_value_t = 3)]
        threads: usize,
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
        Cmd::Agg {
            fills,
            walk,
            ctrl,
            out,
        } => run_agg(&fills, &walk, &ctrl, &out),
        Cmd::Tables {
            runs,
            out,
            ctrl,
            money_floor,
        } => tables(&runs, &out, &ctrl, money_floor),
        Cmd::Reading {
            runs,
            null_csv,
            out,
            ctrl,
            base,
            test,
        } => reading::run(
            &runs,
            &null_csv,
            &out,
            &Names {
                ctrl: &ctrl,
                base: &base,
                test: &test,
            },
        ),
        Cmd::Capital {
            runs,
            out,
            ctrl,
            windows,
            against,
        } => capital::run(&runs, &out, &ctrl, windows.as_deref(), against.as_deref()),
        Cmd::Selnull {
            runs,
            cells,
            out,
            base,
            test,
            seeds,
            seed,
            threads,
        } => selnull::run(
            &runs,
            &cells,
            &out,
            &Params {
                base,
                test,
                seeds,
                seed0: seed,
                threads,
            },
        ),
        Cmd::Blocknull {
            runs,
            cells,
            out,
            base,
            test,
            unrun,
            seeds,
            seed,
            threads,
            synthetic,
        } => {
            let synth = match synthetic {
                Some(s) => {
                    let (n, h) = s
                        .split_once(',')
                        .ok_or_else(|| anyhow::anyhow!("--synthetic N,H"))?;
                    Some((n.trim().parse::<usize>()?, h.trim().parse::<f64>()?))
                }
                None => None,
            };
            blocknull::run(
                &runs,
                &cells,
                &out,
                &blocknull::Params {
                    base,
                    tests: test
                        .split(',')
                        .filter(|t| !t.is_empty())
                        .map(str::to_string)
                        .collect(),
                    seeds,
                    seed0: seed,
                    threads,
                    synth,
                    unrun,
                },
            )
        }
    }
}
