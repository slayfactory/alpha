//! TK-1125: the stack walker of the wick research (`alpha::wickwalk`).
//! `alpha-wick cache --fills F.tsv --out C.bin [--root <tick store>] [--threads N]` — decode the tape of every window of the fills file once (the prints from the first fill, the 1-s grid).
//! `alpha-wick walk --fills F.tsv --cache C.bin --cells CELLS.tsv --out DIR [--threads N] [--coin-cells COIN.tsv] [--watch DIR]` — walk every cell over the cached windows: `rows.f64`, `m.f64`, `cells.txt` in DIR.
//! `--coin-cells` gates the named cells with the coin levers of `src/wickwalk/coin.rs` (trade stop, stop list, shortlist) and adds `gate.f64`; `--watch` is an `alpha-wickfit watch` directory (the 24-h quote volume of the shortlist). Neither flag: the walker as it was.
//! `alpha-wick agg --fills F.tsv --walk DIR [--ctrl ctrl-live] --out T.csv` — the per-cell table (money, % exited, largest drawdown realised / at 1-s marks, in %).
//! `alpha-wick e0audit --part LABEL=FILLS.tsv:WALKDIR [--part ...] [--cell ctrl-live] --out DIR` — the count over stored rows: do the fills of one stack exit at one print and price (`e0audit.md`, `e0audit.txt`).
//! `alpha-wick exitt1 --part LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR [--part ...] [--cell ctrl-live-onepos] [--m 0,5,10] --out DIR` — the T1 cells' rows with the carry of never-returning positions, against the base, with R1' (В-345; run only after the critic's reading).
//! `alpha-wick exittape --part LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR [--part ...] [--cell ctrl-live-onepos] [--m 0,5,10] [--root <tick store>] [--threads N] [--depths 2,4,8,16,32,64] --out DIR` — the raw-tape read of the T1 positions the cache cannot judge: open, lifted by a later window's centre, crossed in a gap (`exittape-rows.tsv`, `exittape-check.txt`; В-345, critic F4); with `--depths` also the descriptive fire count of a depth stop (`exitdepth-fires-count.{tsv,md}`, `exitdepth-fires-legs.tsv`, `exitdepth-fires.tsv`, `exitdepth-fires-check.txt`; no money).
//! `alpha-wick exitdepth --rows exittape-rows.tsv --base A=positions-A.tsv [--base B=positions-B.tsv] [--depths 2,4,8,16,32,64,100] --out DIR` — the descriptive count of the depth-stop grid over stored files: carried legs and base positions that reach each adverse depth (`exitdepth-count.tsv`, `.md`; no money; В-345).
//! `alpha-wick exitaudit --part LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR [--part ...] [--cell ctrl-live-onepos] --out DIR` — descriptive counts over the stored one-position walks (exit below the entry, fall, Kalman distance, coin character; В-345).
//! `alpha-wick calmonth --group LABEL=EQUITYDIR [--group ...] [--cell ctrl-live-onepos] --out DIR` — the CALENDAR-month table of the one-position walks (В-347): deposit = peak open notional, month %, DD, WR, Sharpe, losses in a row, positions, coins, add-on depth, перехай (`calmonth.md`, `calmonth.tsv`).
//! `alpha-wick retune-report --cells CELLS.tsv[,…] --book BOOK.tsv[,…] [--live ID,…] [--coin3 COIN3.tsv] [--tune 2026-10-01..2026-12-18] [--check A..B] [--d0 10000] --out DIR` — the reducer of the retune grid (TK-1125, spec § 4.4 item 4, § 5, § 6): sensitivity of S to every axis, the seed score, the plateau and the ring, the admission guards (a) – (h), the leave-one-month-out and the calendar-month tables of the finalists and the controls (`retune-report.md`, `calmonth-finalists.tsv`, `cells-scored.tsv`, `sensitivity.tsv`, `stage2-seeds.tsv`, `rings-to-run.tsv`).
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
//! `alpha-wick percoin step0 --parts PARTS.tsv --out step0.md` — the per-coin protocol's step 0a, counts only: the S fills per coin of the stored walks, the how-3 closes, the same-price pairs, the rule-(i) bounds of two directions (`src/wickwalk/percoin.rs`; PARTS.tsv = `month s_cell tag fills run_dir` per line).
//! `alpha-wick percoin blind --parts PARTS.tsv --test L1[,L2] --out DIR [--min-fit 15 --min-test 5 --need-fit 20 --need-r 10 --shaved 15.5]` — step 0b: per test month and per number k of fit months before it, the coins fitted by the pooled rule (i) and the readable coins, from the entry fills (counts only; `step0b-counts.md`, `blind-coins-<month>.csv`).
//! `alpha-wick blocknull --runs RUNS.tsv --cells CELLS.tsv --base S --test CELL --out DIR [--seeds 1000] [--seed 7] [--threads N] [--synthetic N,H]` — the block null of a coin-lever cell: random coin-periods of the cell's own shape over the stored rows of S (`block-null.csv`, `block-null-parts.csv`, `block-null-draws.csv`).
//! `alpha-wick msgs --ctx DIR --out DIR --label A [--root <tick store>] [--bases ..] [--phases ..] [--month FIRST:LAST] [--cut-end] [--threads N]` — the entry engine run with the order-message trace (TK-1125 gap row 14, prereg `kb/task/TK-1125/latency-msgs-prereg.md` H2): the fills files of `alpha-wickentry run` and `account.csv` / `coins.csv` / `trace.csv` (the messages of the ladder and the base exit per second, the account's peaks against the venue's counters; `src/wickentry/msgs.rs`).
//! `alpha-wick latency --spec SPEC.tsv --caps CAPS.csv --out DIR --label A [--ctrl ctrl-live] [--base-lat 4]` — the count statement of the order latency (step-0 ceiling, changed root events LOST / GAINED / EXIT-MOVED with the CROSSING flag, per coin and month): `src/wickwalk/latency.rs`.
//! `alpha-wick regimenull --parts PARTS.tsv --cells CELLS.tsv --regime DIR --walk DIR --out DIR [--pattern block|scatter|both] [--seeds 500] [--seed 7] [--threads N] [--only a,b]` — the R1 / R2 controls of the trend filter over the stored rows of the base cell and the observed side of every regime variant (`obs.csv`, `draws-<cell>-<r1|r2>.f64`).
//! `alpha-wick regimecheck --check e2|e3|e4|perfill|shift --parts PARTS.tsv --cells CELLS.tsv [--regime DIR] [--picks a,b] --out DIR [--floor-q 25] [--draws 3] [--seed 7] [--threads N] [--base ctrl-live]` — the checks of the trend filter that run the walker (spec § 9 E2, E3, E4) and the per-fill table of § 7 (`src/wickwalk/regimechecks.rs`); `--check shift --draws 500 --out NULLDIR` draws R4, the circular shift of the refused mask (amendment A1, PS-1425: `src/wickwalk/regimeshift.rs`).
//! `alpha-wick regimer4 --parts PARTS.tsv --null DIR --out DIR [--grid v5|v6]` — the reading of every cell against R1, R2 and R4 (`r4.csv`, `r4-by-part.csv`: `src/wickwalk/regimer4.rs`).
//! `alpha-wick regimer4pair --parts PARTS.tsv --null DIR --out DIR [--grid v5|v6]` — the one-part-per-month reading (amendment A3, PS-1427: `r4-pair.csv`, `r4-pair-cells.csv`, `r4-pair-bars.csv`, `r4-pair.md`; `src/wickwalk/regimer4pair.rs`).
//! `alpha-wick regimecheck --check episodes --picks CELL,CELL ...` — the episodes (runs of refused fills) of the picks per coin and month (amendment A3 item 9: `src/wickwalk/regimeepisodes.rs`).
//! `alpha-wick regimechoice --parts PARTS.tsv --null DIR --out DIR [--grid v6] --gate-a DIR --gate-b DIR --twins-a CSV --twins-b CSV [--v5-null DIR]` (the four are required: amendment A2) — spec v8 § 7 steps 1 – 6a: the reading by choice (base, phase), the bars over the non-degenerate cells, the labels, the split, the final label (`choice-*.csv`, `choice.md`: `src/wickwalk/regimechoice.rs`).
//! `alpha-wick regimelabels --parts PARTS.tsv --null DIR --out DIR [--grid v5|v6]` — the labels of the trend filter cells by the registered rule (`labels.csv`, `by-part.csv`, `chance.csv`, `split.csv`, `r3.csv`, `labels.md`).
//! The flat formats: `src/wickwalk/io.rs`, `src/wickwalk/cache.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_walk_export.py`, `wick_walk_compare.py`.

use alpha::wickentry::filter::FilterParams;
use alpha::wickentry::msgs::write_report;
use alpha::wickentry::run::{parse_plain_base, run_traced, Month};
use alpha::wickfit::regime::grid_named;
use alpha::wickwalk::agg::run_agg;
use alpha::wickwalk::audit;
use alpha::wickwalk::blocknull;
use alpha::wickwalk::calmonth;
use alpha::wickwalk::capital;
use alpha::wickwalk::equity::{self, EquityParams};
use alpha::wickwalk::exitaudit;
use alpha::wickwalk::exitdepth;
use alpha::wickwalk::exitt1;
use alpha::wickwalk::exittape;
use alpha::wickwalk::fastcmp;
use alpha::wickwalk::latency;
use alpha::wickwalk::onecmp;
use alpha::wickwalk::percoin;
use alpha::wickwalk::percoineq;
use alpha::wickwalk::percoinfit;
use alpha::wickwalk::percoinrun;
use alpha::wickwalk::reading::{self, Names};
use alpha::wickwalk::retunereport;
use alpha::wickwalk::run::{build_cache_fp, default_root, read_cut_caps, walk, Causal, CoinOpts};
use alpha::wickwalk::selnull::{self, Params};
use alpha::wickwalk::sizeinputs::{self, read_natr_k_file, InputsParams};
use alpha::wickwalk::sizelabels::{self, LabelArgs};
use alpha::wickwalk::sizenull::{self, SizeParams};
use alpha::wickwalk::tables::tables;
use alpha::wickwalk::{exitmae, exitr1p, exitworst};
use alpha::wickwalk::{
    regimechecks, regimechoice, regimeepisodes, regimelabels, regimenull, regimer4, regimer4pair,
    regimeshift,
};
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
enum PercoinCmd {
    /// step 0a: the S counts per coin of the stored walks (the report of `kb/task/TK-1125/per-coin/step0a.md`)
    Step0 {
        /// tab separated lines `month s_cell tag fills_path run_dir`
        #[arg(long)]
        parts: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// step 0b: the blind check by entry fills over earlier months
    /// rewrite the `cap` column of fills files to the coin's capital of its latest fit month (`v6 § 6.2`)
    Capfile {
        /// `label=capitals.csv` of the fit months, in time order, comma separated
        #[arg(long)]
        caps: String,
        /// the fills files, comma separated
        #[arg(long)]
        fills: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// E7: the rows with how 3 (the forced close at the end of the tape) of every cell of the walk directories
    How3 {
        /// walk directories, comma separated
        #[arg(long)]
        dirs: String,
    },
    /// E1 / E2: the named cells of two walk directories equal bit for bit (rows and m.f64)
    Cellcmp {
        #[arg(long)]
        a: PathBuf,
        #[arg(long)]
        b: PathBuf,
        /// cell names, comma separated
        #[arg(long)]
        cells: String,
        /// coin ids of the fills file to compare (default all), comma separated
        #[arg(long, default_value = "")]
        only: String,
    },
    /// `equity-<test>.csv`: the realised equity of S, of every coin's pick and of c* per coin and base, from two `equity` outputs
    Equitycsv {
        #[arg(long)]
        eq_a: PathBuf,
        #[arg(long)]
        eq_g: PathBuf,
        #[arg(long)]
        coin_table: PathBuf,
        #[arg(long, default_value = "off")]
        cstar: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// the NATR size constant K_x of every coin and base from the fit months' fills
    Kx {
        /// `base=fills path`, comma separated
        #[arg(long)]
        files: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// per part, coin and option: the observed dd and net, the affected fills, the leave-one-fill-out range (re-walks)
    Records {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        kx: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// `window` (default): a leave-one-fill-out re-walks only the window of the removed fill and replays the others; `coin`: the whole coin re-walked (the first version)
        #[arg(long, default_value = "window")]
        lofo: String,
    },
    /// the exactness and the speed of the window replay against the whole-coin re-walk, one part (and some coins): diff in $ and wall
    LofoCheck {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        kx: PathBuf,
        /// the coins (symbols, comma separated); all coins of the part when empty
        #[arg(long, default_value = "")]
        sym: String,
        /// at most this many removed fills per coin and cell
        #[arg(long, default_value_t = 1000)]
        limit: usize,
    },
    /// the fit, the frozen picks, the labels and both nulls of one test month, from the records of `records`
    Fit {
        /// `label=records.tsv` of the fit months in time order, comma separated
        #[arg(long)]
        fit: String,
        /// `label=records.tsv` of the test month
        #[arg(long)]
        test: String,
        /// `capitals.csv` of the month before the first fit month and of every fit month, in time order, comma separated
        #[arg(long)]
        caps: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1000)]
        draws: usize,
        #[arg(long, default_value_t = 15.0)]
        min_fit: f64,
        #[arg(long, default_value_t = 5.0)]
        min_test: f64,
        #[arg(long, default_value_t = 20)]
        need_fit: usize,
        #[arg(long, default_value_t = 10)]
        need_r: usize,
        /// parts of the 8 that decide HOLDS / WORSE
        #[arg(long, default_value_t = 5)]
        hold_min: usize,
    },
    Blind {
        /// tab separated lines `month s_cell tag fills_path run_dir` (months in time order; `-` = no S cell / no run dir)
        #[arg(long)]
        parts: PathBuf,
        /// the test months (comma list of month labels)
        #[arg(long)]
        test: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 15.0)]
        min_fit: f64,
        #[arg(long, default_value_t = 5.0)]
        min_test: f64,
        #[arg(long, default_value_t = 20)]
        need_fit: usize,
        #[arg(long, default_value_t = 10)]
        need_r: usize,
        /// a second fit bar for the entry bound (the S fills are fewer than the entries)
        #[arg(long, default_value_t = 15.5)]
        shaved: f64,
    },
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
        /// the filter of the base the fills were made with (the retune, TK-1125): gain per second, innovation clip in sigma, sigma window in s, sigma floor as a share of the price; the stored filter is 0.05 / 4 / 1800 / 0.0002
        #[arg(long, default_value_t = 0.05)]
        kg: f64,
        #[arg(long, default_value_t = 4.0)]
        cl: f64,
        #[arg(long, default_value_t = 1800)]
        nw: usize,
        #[arg(long, default_value_t = 2e-4)]
        sf: f64,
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
    /// the trend filter checks that run the walker (E2, E3, E4) and the per-fill table
    Regimecheck {
        /// e2 | e3 | e4 | perfill | shift
        #[arg(long)]
        check: String,
        /// `label <TAB> fills <TAB> cache` per line (the base fills of the parts)
        #[arg(long)]
        parts: PathBuf,
        /// the walker's cells file (e2, e3, perfill: the base cell; e4: `ctrl-live` and `ctrl-live-onepos`)
        #[arg(long)]
        cells: PathBuf,
        /// the `alpha-wickfit regime` output of the month (e3, e4, perfill)
        #[arg(long)]
        regime: Option<PathBuf>,
        /// the regime cells the check runs for
        #[arg(long, value_delimiter = ',')]
        picks: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        /// e2: the natf floor is this percent order statistic of the part
        #[arg(long, default_value_t = 25)]
        floor_q: usize,
        /// e3: R1 draws per part and cell
        #[arg(long, default_value_t = 3)]
        draws: usize,
        #[arg(long, default_value_t = 7)]
        seed: u32,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        #[arg(long, default_value = "ctrl-live")]
        base: String,
    },
    /// the reading of every trend filter cell against R1, R2 and the circular shift R4 (amendment A1, PS-1425)
    Regimer4 {
        /// the parts file of `regimenull`
        #[arg(long)]
        parts: PathBuf,
        /// the `regimenull` output directory, with the `draws-<cell>-r4.f64` files of `regimecheck --check shift`
        #[arg(long)]
        null: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cells read: `v5` (94 cells, the default) or `v6` (87 cells, spec v8)
        #[arg(long, default_value = "v5")]
        grid: String,
    },
    /// the one-part-per-month reading of every cell: z of the pair (A, B) of each (base, phase) choice against the R1 and R4 draws and the best-of-94 bars (amendment A3, PS-1427)
    Regimer4pair {
        /// the parts file of `regimenull`
        #[arg(long)]
        parts: PathBuf,
        /// the `regimenull` output directory, with the `draws-<cell>-r1|r4.f64` files
        #[arg(long)]
        null: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cells read: `v5` (94 cells, the default) or `v6` (87 cells, spec v8)
        #[arg(long, default_value = "v5")]
        grid: String,
    },
    /// spec v8 § 7 steps 1 – 6a: the reading by choice (base, phase) and the labels of the v6 cells
    Regimechoice {
        /// the parts file of `regimenull` (`label TAB fills TAB cache`)
        #[arg(long)]
        parts: PathBuf,
        /// the v6 `regimenull` output directory (R1 and R4 draws; R2 is not read)
        #[arg(long)]
        null: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the cells read: `v6` (87 cells, the default) or `v5`
        #[arg(long, default_value = "v6")]
        grid: String,
        /// the `alpha-wickfit regime` output of month A (`wall.txt` degenerate cells, the fills files for episodes and nested); REQUIRED with `--gate-b`, `--twins-a`, `--twins-b` (amendment A2: the command stops when one is missing)
        #[arg(long)]
        gate_a: Option<PathBuf>,
        #[arg(long)]
        gate_b: Option<PathBuf>,
        /// `twins-A.csv` / `twins-B.csv` of `alpha-wickfit twins`
        #[arg(long)]
        twins_a: Option<PathBuf>,
        #[arg(long)]
        twins_b: Option<PathBuf>,
        /// the v5 `regimenull` output directory for the 181-bar (missing files: «181-bar not checked»)
        #[arg(long)]
        v5_null: Option<PathBuf>,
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
        /// the cells labelled: `v5` (94 cells, the default) or `v6` (87 cells, spec v8)
        #[arg(long, default_value = "v5")]
        grid: String,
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
    /// the calendar-month table of the run groups of `equity` (B, A, C joined and re-cut by the calendar month, В-347)
    Calmonth {
        /// `LABEL=EQUITYDIR` (the output directory of `alpha-wick equity --fills-part <label>`), one per month slice
        #[arg(long = "group")]
        groups: Vec<String>,
        #[arg(long, default_value = "ctrl-live-onepos")]
        cell: String,
        #[arg(long)]
        out: PathBuf,
        /// the deposit in $ of the % columns, one for all rows (default: the run's peak open notional)
        #[arg(long)]
        deposit: Option<f64>,
    },
    /// the reducer of the retune grid (TK-1125, spec `kb/task/TK-1125/retune/SPEC.md` § 4.4 item 4): one pass over the driver's block book, the selection of § 6, the sensitivity to every axis, the calendar-month tables of § 5
    RetuneReport {
        /// `cells.tsv` of each stage (comma-separated, the same order as --book): the driver's cell list (`book-schema.md`: cell, group, base, canon, ep, fpt, L_<axis>, V_<axis>; optional `name` of a control)
        #[arg(long, value_delimiter = ',', required = true)]
        cells: Vec<PathBuf>,
        /// `book.tsv` of each stage: one row per (cell, part, calendar block), `daily` net $ by exit day; with several stages a cell id is `<stage>:<id>`, the stage = the book's header `stage=`
        #[arg(long, value_delimiter = ',', required = true)]
        book: Vec<PathBuf>,
        /// cell ids (`<stage>:<id>` with several stages) to read as the live control of their base kind (without it: a `name` column containing «live», else the first `ctrl` cell of the kind, said in the report)
        #[arg(long, value_delimiter = ',')]
        live: Vec<String>,
        /// `coin3.tsv`: the best three coins and the coins traded per (cell, phase, span)
        #[arg(long)]
        coin3: Option<PathBuf>,
        /// the tune blocks, both ends inclusive
        #[arg(long, default_value = "2026-10-01..2026-12-18")]
        tune: String,
        /// the check months (stage 3), both ends inclusive
        #[arg(long)]
        check: Option<String>,
        /// the fixed deposit in $ (SPEC § 5: 10 000)
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
        /// the guard of § 6.1 (h) for R2, net $ per 1 000 $ of mean open notional; without it: 0.9 × the median over the parts of the book's live R2 control (computed by the reducer)
        #[arg(long)]
        guard_r2: Option<f64>,
        /// the same for R3
        #[arg(long)]
        guard_r3: Option<f64>,
        /// the trial count of the registration
        #[arg(long, default_value_t = 67_941)]
        trials: usize,
        /// the top admitted cells per stage that get a calendar-month table
        #[arg(long, default_value_t = 5)]
        top: usize,
        /// the base lot in $ (the pyramid depth in % of D0)
        #[arg(long, default_value_t = 500.0)]
        lot_usd: f64,
        /// a condition that the book cannot compute passes instead of failing the cell
        #[arg(long)]
        unknown_passes: bool,
        #[arg(long, default_value_t = 25)]
        seed_min_admitted: usize,
        /// the least L1 distance in levels between two carried candidates of one region (0 = no spacing rule, as the spec)
        #[arg(long, default_value_t = 0)]
        cand_min_l1: i32,
        #[arg(long, value_delimiter = ',', default_value = "K1,K2,K3,K4,K5")]
        filter_axes: Vec<String>,
        /// the axes whose level is ignored on an R3 cell
        #[arg(long, value_delimiter = ',', default_value = "E1,E2,E4")]
        r3_inert: Vec<String>,
        /// bar (b) of § 6.1: positions per 30 days in every tune block of every phase (registered 100; 0 = (b) never rejects, `pos30_min` / `pos30_med` stay columns of `cells-scored.tsv`)
        #[arg(long, default_value_t = 100.0)]
        min_pos_per30: f64,
        /// give the first N stage-2 candidates in plateau order (the ones that qualify first) a calendar-month table
        #[arg(long, default_value_t = 0)]
        top_plateau: usize,
        /// give every cell of these stages (`stage=` of the book, e.g. `edge`) a calendar-month table; no effect on the selection
        #[arg(long, value_delimiter = ',')]
        finalist_stage: Vec<String>,
        #[arg(long)]
        out: PathBuf,
    },
    /// the retune's equality gate (F1): the entry engine's built-in exit against the `onepos` walker, per fill, per coin and per position
    Fastcmp {
        /// `LABEL=ENGINE_FILLS.tsv:WALKDIR`, one per part
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live-onepos")]
        cell: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// the stored one-position walks, descriptive: exit below the average entry, fall from the first fill, distance from the Kalman centre, coin character (В-345)
    Exitaudit {
        /// `LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR`, one per part (month)
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live-onepos")]
        cell: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// the depth-stop grid, descriptive: how many carried legs / base positions reach each adverse depth, from stored files (no money, no walk; В-345)
    Exitdepth {
        /// `exittape-rows.tsv` of `alpha-wick exittape`
        #[arg(long)]
        rows: PathBuf,
        /// `MONTH=positions.tsv` of the stored base positions (`positions-A.tsv`), one per month
        #[arg(long = "base")]
        base: Vec<String>,
        /// adverse depths, % of the average entry price
        #[arg(long, value_delimiter = ',', default_value = "2,4,8,16,32,64,100")]
        depths: Vec<f64>,
        #[arg(long)]
        out: PathBuf,
    },
    /// T1 (exit floor at the average entry plus fees): the T1 cells' rows with the carry of the never-returning positions, against the base, with R1' (В-345)
    Exitt1 {
        /// `LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR`, one per part (month); the dir holds `episodes-<cell>.tsv` / `fills-<cell>.tsv` of the base and of `<cell>-t1m<m>`
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live-onepos")]
        cell: String,
        /// the floor margins, bps over the two maker fees (the spec grid: 0,5,10)
        #[arg(long, value_delimiter = ',', default_value = "0,5,10")]
        m: Vec<i64>,
        #[arg(long)]
        out: PathBuf,
    },
    /// T1 raw-tape read: the carried positions that are open, lifted by a later centre or crossed in a gap, read again on the tick store (first floor print, mark at the month end; В-345, critic F4)
    Exittape {
        /// `LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR`, one per part (month), as for `exitt1`
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live-onepos")]
        cell: String,
        #[arg(long, value_delimiter = ',', default_value = "0,5,10")]
        m: Vec<i64>,
        /// the tick store
        #[arg(long, default_value = "/data/p42-tk599/tick-store")]
        root: PathBuf,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// adverse depths, % from the average entry, ascending: also writes the descriptive fire count (`exitdepth-fires-*`; no money)
        #[arg(long, value_delimiter = ',')]
        depths: Vec<f64>,
        #[arg(long)]
        out: PathBuf,
    },
    /// F4 (c): the R1′ control of `exitt1` with its carried legs walked on the raw tick store, redrawn with the stored draws (`exitr1p-parts.tsv`, `exitr1p-carried.tsv`, `exitr1p-z.tsv`, `exitr1p-check.txt`)
    Exitr1p {
        /// `LABEL=FILLS.tsv:CACHE.bin:EQUITYDIR`, one per part (month), as for `exitt1`
        #[arg(long = "part")]
        parts: Vec<String>,
        #[arg(long, default_value = "ctrl-live-onepos")]
        cell: String,
        #[arg(long, value_delimiter = ',', default_value = "0,5,10")]
        m: Vec<i64>,
        /// the tick store
        #[arg(long, default_value = "/data/p42-tk599/tick-store")]
        root: PathBuf,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// the stored `exitt1.csv` (T1's change on the cache, z, bar, R1′ mean)
        #[arg(long)]
        t1_csv: PathBuf,
        /// `exittape-sums.tsv` (T1's change on the tape)
        #[arg(long)]
        tape_sums: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// the worst drawdown of listed carried positions in time: worst mark, minutes beyond the notional, the largest adverse move in 1 / 2 / 5 / 10 / 60 min (`exitmae.tsv`)
    Exitmae {
        /// `worst-positions.tsv`: month, sym, side, lots, avg_in, t_close, real_t_end
        #[arg(long)]
        list: PathBuf,
        /// the tick store
        #[arg(long, default_value = "/data/p42-tk599/tick-store")]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// the worst-mark split of the tape gain (positions beyond their notional, their coins, QUSDT) and the month tables of README 6.9 (`worst-split.tsv`, `worst-positions.tsv`, `worst-split.md`, `exitr1p-tables.md`)
    Exitworst {
        /// `exittape-rows.tsv`
        #[arg(long)]
        rows: PathBuf,
        /// the stored `exitt1.csv`
        #[arg(long)]
        t1_csv: PathBuf,
        /// the stored `exitt1-coins.tsv`
        #[arg(long)]
        coins: PathBuf,
        /// the directory of the `exitr1p-*.tsv` files
        #[arg(long)]
        f4c: PathBuf,
        /// `exitmae.tsv`
        #[arg(long)]
        mae: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// where `exitr1p-tables.md` goes
        #[arg(long)]
        f4c_out: PathBuf,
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
    /// the per-coin protocol, counts only (no walk, no dd, no money)
    Percoin {
        #[command(subcommand)]
        what: PercoinCmd,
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
            kg,
            cl,
            nw,
            sf,
        } => build_cache_fp(
            &fills,
            &out,
            &root.unwrap_or_else(default_root),
            threads,
            &only,
            &FilterParams {
                kg,
                cl,
                nw,
                sfloor: sf,
            },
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
        Cmd::Fastcmp { parts, cell, out } => {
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
            fastcmp::run_fastcmp(&v, &cell, &out)
        }
        Cmd::Exitdepth {
            rows,
            base,
            depths,
            out,
        } => {
            let mut v = Vec::new();
            for b in &base {
                let (month, path) = b
                    .split_once('=')
                    .ok_or_else(|| anyhow::anyhow!("--base {b}: MONTH=positions.tsv"))?;
                v.push((month.to_string(), path.to_string()));
            }
            exitdepth::run_exitdepth(&rows, &v, &depths, &out)
        }
        Cmd::Calmonth {
            groups,
            cell,
            out,
            deposit,
        } => {
            let mut v = Vec::new();
            for g in &groups {
                let (label, dir) = g
                    .split_once('=')
                    .ok_or_else(|| anyhow::anyhow!("--group {g}: LABEL=EQUITYDIR"))?;
                v.push((label.to_string(), PathBuf::from(dir)));
            }
            calmonth::run(&v, &cell, &out, deposit)
        }
        Cmd::RetuneReport {
            cells,
            book,
            live,
            coin3,
            tune,
            check,
            d0,
            guard_r2,
            guard_r3,
            trials,
            top,
            lot_usd,
            unknown_passes,
            seed_min_admitted,
            cand_min_l1,
            filter_axes,
            r3_inert,
            min_pos_per30,
            top_plateau,
            finalist_stage,
            out,
        } => retunereport::run(&retunereport::Args {
            cells,
            book,
            live,
            coin3,
            tune,
            check,
            d0,
            guard_r2,
            guard_r3,
            trials,
            top,
            lot_usd,
            unknown_passes,
            seed_min_admitted,
            cand_min_l1,
            filter_axes,
            r3_inert,
            min_pos_per30,
            top_plateau,
            finalist_stages: finalist_stage,
            out,
        }),
        Cmd::Exitaudit { parts, cell, out } => {
            let mut v = Vec::new();
            for p in &parts {
                let bad = || anyhow::anyhow!("--part {p}: LABEL=FILLS:CACHE:EQUITYDIR");
                let (label, rest) = p.split_once('=').ok_or_else(bad)?;
                let mut it = rest.splitn(3, ':');
                let (Some(f), Some(c), Some(e)) = (it.next(), it.next(), it.next()) else {
                    return Err(bad());
                };
                v.push((
                    label.to_string(),
                    f.to_string(),
                    c.to_string(),
                    e.to_string(),
                ));
            }
            exitaudit::run_exitaudit(&v, &cell, &out)
        }
        Cmd::Exitt1 {
            parts,
            cell,
            m,
            out,
        } => {
            let mut v = Vec::new();
            for p in &parts {
                let bad = || anyhow::anyhow!("--part {p}: LABEL=FILLS:CACHE:EQUITYDIR");
                let (label, rest) = p.split_once('=').ok_or_else(bad)?;
                let mut it = rest.splitn(3, ':');
                let (Some(f), Some(c), Some(e)) = (it.next(), it.next(), it.next()) else {
                    return Err(bad());
                };
                v.push((
                    label.to_string(),
                    f.to_string(),
                    c.to_string(),
                    e.to_string(),
                ));
            }
            exitt1::run_exitt1(&v, &cell, &m, &out)
        }
        Cmd::Exittape {
            parts,
            cell,
            m,
            root,
            threads,
            depths,
            out,
        } => {
            anyhow::ensure!(
                depths.iter().zip(depths.iter().skip(1)).all(|(a, b)| a < b),
                "--depths must be ascending"
            );
            let mut v = Vec::new();
            for p in &parts {
                let bad = || anyhow::anyhow!("--part {p}: LABEL=FILLS:CACHE:EQUITYDIR");
                let (label, rest) = p.split_once('=').ok_or_else(bad)?;
                let mut it = rest.splitn(3, ':');
                let (Some(f), Some(c), Some(e)) = (it.next(), it.next(), it.next()) else {
                    return Err(bad());
                };
                v.push((
                    label.to_string(),
                    f.to_string(),
                    c.to_string(),
                    e.to_string(),
                ));
            }
            exittape::run_exittape(&v, &cell, &m, &root, threads, &depths, &out)
        }
        Cmd::Exitr1p {
            parts,
            cell,
            m,
            root,
            threads,
            t1_csv,
            tape_sums,
            out,
        } => {
            let mut v = Vec::new();
            for p in &parts {
                let bad = || anyhow::anyhow!("--part {p}: LABEL=FILLS:CACHE:EQUITYDIR");
                let (label, rest) = p.split_once('=').ok_or_else(bad)?;
                let mut it = rest.splitn(3, ':');
                let (Some(f), Some(c), Some(e)) = (it.next(), it.next(), it.next()) else {
                    return Err(bad());
                };
                v.push((
                    label.to_string(),
                    f.to_string(),
                    c.to_string(),
                    e.to_string(),
                ));
            }
            exitr1p::run_exitr1p(&v, &cell, &m, &root, threads, &t1_csv, &tape_sums, &out)
        }
        Cmd::Exitmae { list, root, out } => exitmae::run_exitmae(&list, &root, &out),
        Cmd::Exitworst {
            rows,
            t1_csv,
            coins,
            f4c,
            mae,
            out,
            f4c_out,
        } => exitworst::run_exitworst(&rows, &t1_csv, &coins, &f4c, &mae, &out, &f4c_out),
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
        Cmd::Percoin { what } => match what {
            PercoinCmd::Capfile { caps, fills, out } => {
                let caps: Vec<(String, PathBuf)> = caps
                    .split(',')
                    .filter_map(|x| x.split_once('='))
                    .map(|(a, b)| (a.to_string(), PathBuf::from(b)))
                    .collect();
                let fills: Vec<PathBuf> = fills
                    .split(',')
                    .filter(|x| !x.is_empty())
                    .map(PathBuf::from)
                    .collect();
                percoinrun::capfile(&caps, &fills, &out)
            }
            PercoinCmd::How3 { dirs } => {
                let dirs: Vec<PathBuf> = dirs
                    .split(',')
                    .filter(|x| !x.is_empty())
                    .map(PathBuf::from)
                    .collect();
                if percoinrun::how3(&dirs)? > 0 {
                    anyhow::bail!("E7: a how-3 close was found, the run stops (S' route of the protocol, § 7)");
                }
                Ok(())
            }
            PercoinCmd::Cellcmp { a, b, cells, only } => {
                let only: Vec<u32> = only.split(',').filter_map(|x| x.parse().ok()).collect();
                let cells: Vec<String> = cells
                    .split(',')
                    .filter(|x| !x.is_empty())
                    .map(str::to_string)
                    .collect();
                if percoinrun::cellcmp(&a, &b, &cells, &only)? > 0 {
                    anyhow::bail!("a control cell differs (E1 / E2): stop");
                }
                Ok(())
            }
            PercoinCmd::Equitycsv {
                eq_a,
                eq_g,
                coin_table,
                cstar,
                out,
            } => percoineq::equity_csv(&eq_a, &eq_g, &coin_table, &cstar, &out),
            PercoinCmd::Kx { files, out } => {
                let files: Vec<(String, PathBuf)> = files
                    .split(',')
                    .filter_map(|x| x.split_once('='))
                    .map(|(a, b)| (a.to_string(), PathBuf::from(b)))
                    .collect();
                percoinrun::kx(&files, &out)
            }
            PercoinCmd::Records {
                manifest,
                kx,
                out,
                threads,
                lofo,
            } => percoinrun::records(&manifest, &kx, &out, threads, lofo != "coin"),
            PercoinCmd::LofoCheck {
                manifest,
                kx,
                sym,
                limit,
            } => percoinrun::lofo_check(&manifest, &kx, &sym, limit),
            PercoinCmd::Fit {
                fit,
                test,
                caps,
                out,
                draws,
                min_fit,
                min_test,
                need_fit,
                need_r,
                hold_min,
            } => {
                let pairs = |s: &str| -> Vec<(String, PathBuf)> {
                    s.split(',')
                        .filter_map(|x| x.split_once('='))
                        .map(|(a, b)| (a.to_string(), PathBuf::from(b)))
                        .collect()
                };
                let test = pairs(&test)
                    .into_iter()
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--test label=records.tsv"))?;
                let mut cap_sets = Vec::new();
                for c in caps.split(',').filter(|c| !c.is_empty()) {
                    cap_sets.push(percoinfit::read_cap_coins(&PathBuf::from(c))?);
                }
                percoinfit::fit(&percoinfit::FitInput {
                    fit: pairs(&fit),
                    test,
                    caps: cap_sets,
                    draws,
                    min_fit,
                    min_test,
                    need_fit,
                    need_r,
                    hold_min,
                    out,
                })
            }
            PercoinCmd::Step0 { parts, out } => percoin::step0(&parts, &out),
            PercoinCmd::Blind {
                parts,
                test,
                out,
                min_fit,
                min_test,
                need_fit,
                need_r,
                shaved,
            } => {
                let tests: Vec<String> = test
                    .split(',')
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
                    .collect();
                percoin::blind(
                    &parts,
                    &tests,
                    &out,
                    &percoin::BlindParams {
                        min_fit,
                        min_test,
                        need_fit,
                        need_r,
                        shaved,
                    },
                )
            }
        },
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
                .map(|b| parse_plain_base(b))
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
        Cmd::Regimecheck {
            check,
            parts,
            cells,
            regime,
            picks,
            out,
            floor_q,
            draws,
            seed,
            threads,
            base,
        } => {
            let o = regimechecks::Opts {
                parts: regimechecks::read_parts(&parts)?,
                cells,
                regime: regime.unwrap_or_default(),
                picks,
                out,
                floor_q,
                draws,
                seed0: seed,
                threads,
                base,
            };
            std::fs::create_dir_all(&o.out)?;
            match check.as_str() {
                "e2" => regimechecks::run_e2(&o).map(|_| ()),
                "e3" => regimechecks::run_e3(&o).map(|_| ()),
                "e4" => regimechecks::run_e4(&o).map(|_| ()),
                "perfill" => regimechecks::run_perfill(&o),
                "shift" => regimeshift::run_shift(&o),
                "episodes" => regimeepisodes::run_episodes(&o),
                _ => anyhow::bail!(
                    "--check: e2 | e3 | e4 | perfill | shift | episodes, got {check:?}"
                ),
            }
        }
        Cmd::Regimechoice {
            parts,
            null,
            out,
            grid,
            gate_a,
            gate_b,
            twins_a,
            twins_b,
            v5_null,
        } => regimechoice::run_registered(&regimechoice::Opts {
            parts,
            null,
            out,
            cells: grid_named(&grid).map_err(|e| anyhow::anyhow!(e))?,
            gate: [gate_a, gate_b],
            twins: [twins_a, twins_b],
            v5_null,
        }),
        Cmd::Regimelabels {
            parts,
            null,
            out,
            grid,
        } => regimelabels::run_cells(
            &parts,
            &null,
            &out,
            &grid_named(&grid).map_err(|e| anyhow::anyhow!(e))?,
        ),
        Cmd::Regimer4 {
            parts,
            null,
            out,
            grid,
        } => regimer4::run_cells(
            &parts,
            &null,
            &out,
            &grid_named(&grid).map_err(|e| anyhow::anyhow!(e))?,
        ),
        Cmd::Regimer4pair {
            parts,
            null,
            out,
            grid,
        } => regimer4pair::run_cells(
            &parts,
            &null,
            &out,
            &grid_named(&grid).map_err(|e| anyhow::anyhow!(e))?,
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
