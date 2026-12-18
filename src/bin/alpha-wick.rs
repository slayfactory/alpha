//! TK-1125: the stack walker of the wick research (`alpha::wickwalk`).
//! `alpha-wick cache --fills F.tsv --out C.bin [--root <tick store>] [--threads N]` — decode the tape of every window of the fills file once (the prints from the first fill, the 1-s grid).
//! `alpha-wick walk --fills F.tsv --cache C.bin --cells CELLS.tsv --out DIR [--threads N]` — walk every cell over the cached windows: `rows.f64`, `m.f64`, `cells.txt` in DIR.
//! `alpha-wick agg --fills F.tsv --walk DIR [--ctrl ctrl-live] --out T.csv` — the per-cell table (money, % exited, largest drawdown realised / at 1-s marks, in %).
//! `alpha-wick tables --runs RUNS.tsv --out DIR [--ctrl ctrl-live] [--money-floor 50]` — the tables of a set of walks (money % of the same base and phase with no stop, the largest drawdown, the share of fills stopped): `tables.csv`, `tables.md`.
//! `alpha-wick selnull --runs RUNS.tsv --cells CELLS.tsv --out DIR [--base stk-rgk0.25] [--test stk-rgk0.25-offw] [--seeds 200] [--seed 7] [--threads N]` — the MTM selection null of a ladder-off cell (`mtm-null.csv`, `mtm-null-draws.csv`).
//! `alpha-wick sizenull --runs RUNS.tsv --cells CELLS.tsv --out DIR --host ctrl-live --cell ctrl-live-natrsz [--draws 1000] [--seed 7] [--threads N] [--natr-k K] [--cut-caps CAPS.csv]` — the null of a size-lever cell (permutation of its multipliers, or a random cut at the same count per coin), one draw over all the runs (`size-null.csv`, `size-null-draws.csv`, `size-null-parts.csv`).
//! `alpha-wick sizekeys --runs RUNS.tsv --cells CELLS.tsv --out DIR --host H --cell C [--natr-k-file F]` — the pre-check of the block key: the share of the `ph0` part's fill / stack keys that the other phases of a base hold (`size-keys.csv`).
//! `alpha-wick sizeinputs --b-capitals CAPS.csv --a-fills F1,F2 --b-fills r3=F,r3=F,r2=F,... --out DIR [--step 500]` — the causal inputs of the size levers from month B: `cut-caps.csv` (B's capital per coin, the median rounded down for a coin B lacks) and `natr-k.tsv` (K per base, the phases pooled).
//! `sizenull` takes `--natr-k-file natr-k.tsv` (one K per base, replacing `--natr-k`), `--full` (every changed coin walked in full: the first build's path) and `--check-full` (the reuse path against a full re-walk of every coin of every draw, bit for bit).
//! `walk` takes `--natr-k K` (the NATR size constant known before the month) and `--cut-caps CAPS.csv` (`symbol,capital` of the size-cut trigger; a coin missing from it never triggers).
//! The flat formats: `src/wickwalk/io.rs`, `src/wickwalk/cache.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_walk_export.py`, `wick_walk_compare.py`.

use alpha::wickwalk::agg::run_agg;
use alpha::wickwalk::run::{build_cache, default_root, read_cut_caps, walk, Causal};
use alpha::wickwalk::selnull::{self, Params};
use alpha::wickwalk::sizeinputs::{self, read_natr_k_file, InputsParams};
use alpha::wickwalk::sizenull::{self, SizeParams};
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
        /// the constant K of the NATR size, known before the month (default: computed over the fills file)
        #[arg(long)]
        natr_k: Option<f64>,
        /// `symbol,capital` of the size-cut trigger, known before the month (default: the capital of the fills file)
        #[arg(long)]
        cut_caps: Option<PathBuf>,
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
    /// the null of a size-lever cell against its host: ONE draw over all the runs; a NATR / rung-weight cell permutes its multipliers, a size-cut cell is cut at random at the same count per coin
    Sizenull {
        /// tab separated lines `label fills_path cache_path`
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cell the lever sits on
        #[arg(long)]
        host: String,
        /// the lever cell
        #[arg(long)]
        cell: String,
        #[arg(long, default_value_t = 1000)]
        draws: usize,
        /// draw `i` is `Pcg64(seed + i)`, the same in every run
        #[arg(long, default_value_t = 7)]
        seed: u32,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// the constant K the cell was walked with (default: over the fills file of each run)
        #[arg(long)]
        natr_k: Option<f64>,
        /// the capital file the cell was walked with (`symbol,capital`)
        #[arg(long)]
        cut_caps: Option<PathBuf>,
        /// `base<TAB>K` per base (`natr-k.tsv` of `sizeinputs`): the K of the parts of each base, replacing `--natr-k`
        #[arg(long)]
        natr_k_file: Option<PathBuf>,
        /// walk every changed coin in full, window after window (no reuse of the host's windows)
        #[arg(long)]
        full: bool,
        /// walk both ways and compare every (draw, coin) bit for bit against a full re-walk of ALL coins (slow: for the equivalence check)
        #[arg(long)]
        check_full: bool,
    },
    /// the pre-check of the block key of `sizenull`: the share of the `ph0` part's keys that the other phase parts of a base hold, next to the share of fills the phases share by coin and entry time
    Sizekeys {
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        host: String,
        #[arg(long)]
        cell: String,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        #[arg(long)]
        natr_k: Option<f64>,
        #[arg(long)]
        natr_k_file: Option<PathBuf>,
        #[arg(long)]
        cut_caps: Option<PathBuf>,
    },
    /// the causal inputs of the size levers from month B: the cut capital per coin of the month under test and the NATR size constant K per base
    Sizeinputs {
        /// month B's capital file (`coin,capital,...`)
        #[arg(long)]
        b_capitals: PathBuf,
        /// the fills files of the month under test (its coins)
        #[arg(long, value_delimiter = ',')]
        a_fills: Vec<PathBuf>,
        /// `base=fills file` of month B, the four phases of a base are four entries with the same base
        #[arg(long, value_delimiter = ',')]
        b_fills: Vec<String>,
        #[arg(long, default_value_t = 500.0)]
        step: f64,
        #[arg(long)]
        out: PathBuf,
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
            natr_k,
            cut_caps,
        } => {
            let causal = Causal {
                natr_k,
                cut_caps: cut_caps.as_deref().map(read_cut_caps).transpose()?,
            };
            walk(
                &fills,
                &cache,
                &cells,
                &out,
                threads,
                &only,
                &only_cells,
                &causal,
            )
        }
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
        Cmd::Sizenull {
            runs,
            cells,
            out,
            host,
            cell,
            draws,
            seed,
            threads,
            natr_k,
            cut_caps,
            natr_k_file,
            full,
            check_full,
        } => sizenull::run(
            &runs,
            &cells,
            &out,
            &SizeParams {
                host,
                cell,
                draws,
                seed0: seed,
                threads,
                causal: Causal {
                    natr_k,
                    cut_caps: cut_caps.as_deref().map(read_cut_caps).transpose()?,
                },
                natr_k_by_base: natr_k_file
                    .as_deref()
                    .map(read_natr_k_file)
                    .transpose()?
                    .unwrap_or_default(),
                full,
                check_full,
            },
        ),
        Cmd::Sizekeys {
            runs,
            cells,
            out,
            host,
            cell,
            threads,
            natr_k,
            natr_k_file,
            cut_caps,
        } => sizenull::key_check(
            &runs,
            &cells,
            &out,
            &SizeParams {
                host,
                cell,
                draws: 0,
                seed0: 7,
                threads,
                causal: Causal {
                    natr_k,
                    cut_caps: cut_caps.as_deref().map(read_cut_caps).transpose()?,
                },
                natr_k_by_base: natr_k_file
                    .as_deref()
                    .map(read_natr_k_file)
                    .transpose()?
                    .unwrap_or_default(),
                full: false,
                check_full: false,
            },
        ),
        Cmd::Sizeinputs {
            b_capitals,
            a_fills,
            b_fills,
            step,
            out,
        } => {
            let mut bf = Vec::new();
            for x in &b_fills {
                let Some((base, path)) = x.split_once('=') else {
                    anyhow::bail!("--b-fills entry {x:?}: expected base=path");
                };
                bf.push((base.to_string(), PathBuf::from(path)));
            }
            sizeinputs::run(&InputsParams {
                b_capitals,
                a_fills,
                b_fills: bf,
                step,
                out,
            })
        }
    }
}
