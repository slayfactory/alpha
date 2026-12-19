//! TK-1125: the stack walker of the wick research (`alpha::wickwalk`).
//! `alpha-wick cache --fills F.tsv --out C.bin [--root <tick store>] [--threads N]` — decode the tape of every window of the fills file once (the prints from the first fill, the 1-s grid).
//! `alpha-wick walk --fills F.tsv --cache C.bin --cells CELLS.tsv --out DIR [--threads N] [--coin-cells COIN.tsv] [--watch DIR]` — walk every cell over the cached windows: `rows.f64`, `m.f64`, `cells.txt` in DIR.
//! `--coin-cells` gates the named cells with the coin levers of `src/wickwalk/coin.rs` (trade stop, stop list, shortlist) and adds `gate.f64`; `--watch` is an `alpha-wickfit watch` directory (the 24-h quote volume of the shortlist). Neither flag: the walker as it was.
//! `alpha-wick agg --fills F.tsv --walk DIR [--ctrl ctrl-live] --out T.csv` — the per-cell table (money, % exited, largest drawdown realised / at 1-s marks, in %).
//! `alpha-wick e0audit --part LABEL=FILLS.tsv:WALKDIR [--part ...] [--cell ctrl-live] --out DIR` — the count over stored rows: do the fills of one stack exit at one print and price (`e0audit.md`, `e0audit.txt`).
//! `alpha-wick onecmp --part LABEL=FILLS.tsv:WALKDIR [--part ...] [--a ctrl-live] [--b ctrl-live-onepos] --out DIR` — the two cells of one walk side by side, per fill and per coin (`compare.md`, `compare-fills.txt`, `compare-coin.csv`).
//! `alpha-wick tables --runs RUNS.tsv --out DIR [--ctrl ctrl-live] [--money-floor 50]` — the tables of a set of walks (money % of the same base and phase with no stop, the largest drawdown, the share of fills stopped): `tables.csv`, `tables.md`.
//! `alpha-wick capital --runs RUNS.tsv --out DIR [--ctrl ctrl-live] [--windows WINDOWS.tsv] [--against capitals.csv]` — one capital per coin = the most `ctrl-live` positions open at one instant, the maximum over the runs, × 500 $ (`capitals.csv`, `no-capital.txt`, `against.csv`); a run dir `-` reads the exit time from the fills file's `t_out0`.
//! `alpha-wick equity --runs RUNS.tsv --cells C1,C2 --out DIR [--cells-file CELLS.tsv] [--fills-part LABEL]` — per coin and per cell of every run: the equity series in % of the coin's capital and the metric set (trades, net %, Sharpe, drawdown, best / worst, ...), `equity.json`; `--fills-part` also writes the trades of that run as `fills-<cell>.tsv`.
//! `alpha-wick reading --runs RUNS.tsv --null mtm-null.csv --out DIR [--ctrl ctrl-live] [--base stk-rgk0.25] [--test stk-rgk0.25-offw]` — the thesis counts a / b / c and the label L0 – L4 of the second month by the pre-registered rule (`reading.md`, `reading.csv`).
//! `alpha-wick selnull --runs RUNS.tsv --cells CELLS.tsv --out DIR [--base stk-rgk0.25] [--test stk-rgk0.25-offw] [--seeds 200] [--seed 7] [--threads N]` — the MTM selection null of a ladder-off cell (`mtm-null.csv`, `mtm-null-draws.csv`).
//! `alpha-wick sizenull --runs RUNS.tsv --cells CELLS.tsv --out DIR --host ctrl-live --cell ctrl-live-natrsz [--draws 1000] [--seed 7] [--threads N] [--natr-k K] [--cut-caps CAPS.csv]` — the null of a size-lever cell (permutation of its multipliers, or a random cut at the same count per coin), one draw over all the runs (`size-null.csv`, `size-null-draws.csv`, `size-null-parts.csv`).
//! `alpha-wick sizekeys --runs RUNS.tsv --cells CELLS.tsv --out DIR --host H --cell C [--natr-k-file F]` — the pre-check of the block key: the share of the `ph0` part's fill / stack keys that the other phases of a base hold (`size-keys.csv`).
//! `alpha-wick sizeinputs --b-capitals CAPS.csv --a-fills F1,F2 --b-fills r3=F,r3=F,r2=F,... --out DIR [--step 500]` — the causal inputs of the size levers from month B: `cut-caps.csv` (B's capital per coin, the median rounded down for a coin B lacks) and `natr-k.tsv` (K per base, the phases pooled).
//! `alpha-wick sizecounts --runs RUNS.tsv --cells CELLS.tsv --out DIR --pair HOST:CELL:NAME [--pair ...]` — the observed counts of lever cells (`DIR/NAME/size-null.csv`, `size-null-parts.csv`, as `sizenull --draws 0`) read from the files of the walk, no re-walk.
//! `alpha-wick sizelabels --runs RUNS.tsv --cells CELLS.tsv --counts DIR --null-dir DIR --out DIR [--hosts stk-rgk0.25-offw,ctrl-live] [--ctrl ctrl-live]` — the label of every lever cell by the pre-registered rule (`labels.csv`, `parts.csv`, `labels.md`).
//! `alpha-wick sizemult --runs RUNS.tsv` — the coins of a `-natrsz` cell whose multiplier goes above 5 or below 0.2.
//! `sizenull` takes `--natr-k-file natr-k.tsv` (one K per base, replacing `--natr-k`), `--full` (every changed coin walked in full: the first build's path) and `--check-full` (the reuse path against a full re-walk of every coin of every draw, bit for bit).
//! `walk` takes `--natr-k K` (the NATR size constant known before the month) and `--cut-caps CAPS.csv` (`symbol,capital` of the size-cut trigger; a coin missing from it never triggers).
//! `alpha-wick blocknull --runs RUNS.tsv --cells CELLS.tsv --base S --test CELL --out DIR [--seeds 1000] [--seed 7] [--threads N] [--synthetic N,H]` — the block null of a coin-lever cell: random coin-periods of the cell's own shape over the stored rows of S (`block-null.csv`, `block-null-parts.csv`, `block-null-draws.csv`).
//! `alpha-wick msgs --ctx DIR --out DIR --label A [--root <tick store>] [--bases ..] [--phases ..] [--month FIRST:LAST] [--cut-end] [--threads N]` — the entry engine run with the order-message trace (TK-1125 gap row 14, prereg `kb/task/TK-1125/latency-msgs-prereg.md` H2): the fills files of `alpha-wickentry run` and `account.csv` / `coins.csv` / `trace.csv` (the messages of the ladder and the base exit per second, the account's peaks against the venue's counters; `src/wickentry/msgs.rs`).
//! `alpha-wick latency --spec SPEC.tsv --caps CAPS.csv --out DIR --label A [--ctrl ctrl-live] [--base-lat 4]` — the count statement of the order latency (step-0 ceiling, changed root events LOST / GAINED / EXIT-MOVED with the CROSSING flag, per coin and month): `src/wickwalk/latency.rs`.
//! `alpha-wick regimenull --parts PARTS.tsv --cells CELLS.tsv --regime DIR --walk DIR --out DIR [--pattern block|scatter|both] [--seeds 500] [--seed 7] [--threads N] [--only a,b]` — the R1 / R2 controls of the trend filter over the stored rows of the base cell and the observed side of every regime variant (`obs.csv`, `draws-<cell>-<r1|r2>.f64`).
//! `alpha-wick regimelabels --parts PARTS.tsv --null DIR --out DIR` — the labels of the trend filter cells by the registered rule (`labels.csv`, `by-part.csv`, `chance.csv`, `split.csv`, `r3.csv`, `labels.md`).
//! The flat formats: `src/wickwalk/io.rs`, `src/wickwalk/cache.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_walk_export.py`, `wick_walk_compare.py`.

use alpha::wickentry::msgs::write_report;
use alpha::wickentry::run::{parse_base, run_traced, Month};
use alpha::wickwalk::agg::run_agg;
use alpha::wickwalk::audit;
use alpha::wickwalk::blocknull;
use alpha::wickwalk::capital;
use alpha::wickwalk::equity::{self, EquityParams};
use alpha::wickwalk::latency;
use alpha::wickwalk::onecmp;
use alpha::wickwalk::reading::{self, Names};
use alpha::wickwalk::run::{build_cache, default_root, read_cut_caps, walk, Causal, CoinOpts};
use alpha::wickwalk::selnull::{self, Params};
use alpha::wickwalk::sizeinputs::{self, read_natr_k_file, InputsParams};
use alpha::wickwalk::sizelabels::{self, LabelArgs};
use alpha::wickwalk::sizenull::{self, SizeParams};
use alpha::wickwalk::tables::tables;
use alpha::wickwalk::{regimelabels, regimenull};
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
        /// the coin levers of the named cells (TAB file: name lost_n day_r pause_h bar_r r_pct floor_q24 floor_natf)
        #[arg(long)]
        coin_cells: Option<PathBuf>,
        /// an `alpha-wickfit watch` directory with `syms.txt` and `q24.f64` (needed by a cell with floor_q24 > 0)
        #[arg(long)]
        watch: Option<PathBuf>,
        /// count the exit order messages of every cell (`msgs.csv`, `msgs-coin.csv`)
        #[arg(long, default_value_t = false)]
        exit_msgs: bool,
    },
    /// the entry engine run with the order-message trace: the fills files of `alpha-wickentry run` and the messages of the ladder and the base exit against the venue's counters
    Msgs {
        /// the entry context directory (`windows.tsv`, `tk.tsv`, `rank.tsv`, `natr/`)
        #[arg(long)]
        ctx: PathBuf,
        /// the output directory: the fills files and `account.csv`, `coins.csv`, `trace.csv`
        #[arg(long)]
        out: PathBuf,
        /// the month label of the csv rows (A or B)
        #[arg(long)]
        label: String,
        /// the tick store (default `/data/p42-tk599/tick-store`)
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, value_delimiter = ',', default_values_t = ["r3:0.33:0:1:0".to_string(), "r2:10:p15:a0.33@1".to_string()])]
        bases: Vec<String>,
        #[arg(long, value_delimiter = ',', default_values_t = [0i64, 250, 500, 750])]
        phases: Vec<i64>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// the month of the pass, FIRST:LAST (UTC days, both inclusive)
        #[arg(long, default_value = "2026-10-14:2026-11-13", value_parser = Month::parse)]
        month: Month,
        /// drop the fills whose entry print is at or after the end of the month (as the stored month B run)
        #[arg(long)]
        cut_end: bool,
    },
    /// the R1 / R2 controls of the trend filter over the stored rows of the base cell, and the observed side of every regime variant (`blocknull --pattern` of the spec)
    Regimenull {
        /// tab separated lines `label fills_path cache_path`
        #[arg(long)]
        parts: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        /// the output of `alpha-wickfit regime` (`<label>/fills-<name>.tsv`, `gate-<name>.csv`, `blocks-<cell>.f64`)
        #[arg(long)]
        regime: PathBuf,
        /// the walks of the filtered fills (`<label>/fills-<name>/`)
        #[arg(long)]
        walk: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the walker cell of the filtered fills
        #[arg(long, default_value = "ctrl-live")]
        base: String,
        /// block (R2) | scatter (R1) | both
        #[arg(long, default_value = "both")]
        pattern: String,
        #[arg(long, default_value_t = 500)]
        seeds: usize,
        #[arg(long, default_value_t = 7)]
        seed: u32,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// draw only for these regime cells (default: every plain cell of a part)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// the labels of the trend filter cells by the registered rule (best-of-94, by-chance count, selection split, R3 reading)
    Regimelabels {
        /// the parts file of `regimenull` (the month of a part = the first letter of its label)
        #[arg(long)]
        parts: PathBuf,
        /// the output directory of `regimenull`
        #[arg(long)]
        null: PathBuf,
        #[arg(long)]
        out: PathBuf,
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
    /// the count over the stored rows of one cell: do the fills of one stack exit at one print and price
    E0audit {
        /// `LABEL=FILLS.tsv:WALKDIR`, one per part
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live")]
        cell: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// `ctrl-live` against its `onepos` twin over the same walk, per fill and per coin
    Onecmp {
        /// `LABEL=FILLS.tsv:WALKDIR`, one per part
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live")]
        a: String,
        #[arg(long, default_value = "ctrl-live-onepos")]
        b: String,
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
    /// the count statement of the order latency: the changed root events of every latency against the baseline, per coin and month (prereg latency-msgs § 7)
    Latency {
        /// tab separated lines `lat tag fills_path walk_dir cross_path` for every latency (the baseline included) and part
        #[arg(long)]
        spec: PathBuf,
        /// the capitals csv of `alpha-wick capital` (coin, capital)
        #[arg(long)]
        caps: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the month label of the files and csv rows (A or B)
        #[arg(long)]
        label: String,
        #[arg(long, default_value = "ctrl-live")]
        ctrl: String,
        /// the baseline latency, ms
        #[arg(long, default_value_t = 4)]
        base_lat: i64,
    },
    /// per coin equity and metrics of cells of a set of walks (`equity.json`, `fills-<cell>.tsv`)
    Equity {
        /// tab separated lines `label base phase_ms fills_path run_dir`
        #[arg(long)]
        runs: PathBuf,
        /// the cells to read, comma separated; the first is the capital cell of a coin with no stored capital
        #[arg(long, value_delimiter = ',')]
        cells: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        /// the cells file the walk ran with (needed for a rung-weight cell)
        #[arg(long)]
        cells_file: Option<PathBuf>,
        /// the run label whose trades are written as `fills-<cell>.tsv`
        #[arg(long)]
        fills_part: Option<String>,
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
    /// the observed counts of lever cells read from the files of the walk (no re-walk): one `--pair HOST:CELL:NAME` per output directory
    Sizecounts {
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        pair: Vec<String>,
    },
    /// the label of every lever cell by the pre-registered rule, from the counts, the nulls and the exposure of the walk
    Sizelabels {
        #[arg(long)]
        runs: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        counts: PathBuf,
        #[arg(long)]
        null_dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "stk-rgk0.25-offw,ctrl-live"
        )]
        hosts: Vec<String>,
        #[arg(long, default_value = "ctrl-live")]
        ctrl: String,
    },
    /// the coins of a `-natrsz` cell whose multiplier goes above 5 or below 0.2
    Sizemult {
        #[arg(long)]
        runs: PathBuf,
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
            coin_cells,
            watch,
            exit_msgs,
        } => {
            let causal = Causal {
                natr_k,
                cut_caps: cut_caps.as_deref().map(read_cut_caps).transpose()?,
                exit_msgs,
            };
            walk(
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
                &causal,
            )
        }
        Cmd::Agg {
            fills,
            walk,
            ctrl,
            out,
        } => run_agg(&fills, &walk, &ctrl, &out),
        Cmd::E0audit { parts, cell, out } => {
            let mut v = Vec::new();
            for p in &parts {
                let (label, rest) = p
                    .split_once('=')
                    .ok_or_else(|| anyhow::anyhow!("--part {p}: LABEL=FILLS:WALKDIR"))?;
                let (fills, walk) = rest
                    .rsplit_once(':')
                    .ok_or_else(|| anyhow::anyhow!("--part {p}: LABEL=FILLS:WALKDIR"))?;
                v.push((label.to_string(), fills.to_string(), walk.to_string()));
            }
            audit::run_e0audit(&v, &cell, &out)
        }
        Cmd::Onecmp { parts, a, b, out } => {
            let mut v = Vec::new();
            for p in &parts {
                let (label, rest) = p
                    .split_once('=')
                    .ok_or_else(|| anyhow::anyhow!("--part {p}: LABEL=FILLS:WALKDIR"))?;
                let (fills, walk) = rest
                    .rsplit_once(':')
                    .ok_or_else(|| anyhow::anyhow!("--part {p}: LABEL=FILLS:WALKDIR"))?;
                v.push((label.to_string(), fills.to_string(), walk.to_string()));
            }
            onecmp::run_onecmp(&v, &a, &b, &out)
        }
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
        Cmd::Latency {
            spec,
            caps,
            out,
            label,
            ctrl,
            base_lat,
        } => latency::run(&spec, &caps, &out, &label, &ctrl, base_lat),
        Cmd::Equity {
            runs,
            cells,
            out,
            cells_file,
            fills_part,
        } => equity::run(
            &runs,
            &out,
            &EquityParams {
                cells: &cells,
                cells_file: cells_file.as_deref(),
                fills_part: fills_part.as_deref(),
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
                    exit_msgs: false,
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
                    exit_msgs: false,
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
        Cmd::Sizecounts {
            runs,
            cells,
            out,
            pair,
        } => sizelabels::counts_run(&runs, &cells, &out, &pair),
        Cmd::Sizelabels {
            runs,
            cells,
            counts,
            null_dir,
            out,
            hosts,
            ctrl,
        } => sizelabels::labels_run(&LabelArgs {
            runs: &runs,
            cells: &cells,
            counts: &counts,
            null_dir: &null_dir,
            out: &out,
            hosts: &hosts,
            ctrl: &ctrl,
        }),
        Cmd::Sizemult { runs } => {
            print!("{}", sizelabels::mult_text(&runs)?);
            Ok(())
        }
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
        Cmd::Msgs {
            ctx,
            out,
            label,
            root,
            bases,
            phases,
            threads,
            only,
            month,
            cut_end,
        } => {
            let bs = bases
                .iter()
                .map(|b| parse_base(b))
                .collect::<Result<Vec<_>>>()?;
            let parts = run_traced(
                &ctx,
                &out,
                &root.unwrap_or_else(alpha::wickentry::run::default_root),
                &bs,
                &phases,
                threads,
                &only,
                None,
                month,
                cut_end,
            )?;
            write_report(&parts, &label, &out)
        }
        Cmd::Regimenull {
            parts,
            cells,
            regime,
            walk,
            out,
            base,
            pattern,
            seeds,
            seed,
            threads,
            only,
        } => regimenull::run(
            &parts,
            &cells,
            &regime,
            &walk,
            &out,
            &regimenull::Params {
                base,
                seeds,
                seed0: seed,
                threads,
                pattern: regimenull::Pattern::parse(&pattern)?,
                only,
            },
        ),
        Cmd::Regimelabels { parts, null, out } => regimelabels::run(&parts, &null, &out),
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
