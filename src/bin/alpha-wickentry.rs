//! TK-1125: the entry engines of the wick research (`alpha::wickentry`).
//! `alpha-wickentry run --ctx DIR --out DIR [--root <tick store>] [--bases r3:0.33:0:1:0,r2:10:p15:a0.33@1] [--phases 0,250,500,750] [--threads N] [--only SYMS] [--caps CSV] [--month 2026-10-14:2026-11-13] [--cut-end]`
//! — decode the tape of every window once and write, for every (base, phase), `fills-<engine>-ph<P>.tsv` (the walker's fills format) and `windows-<engine>-ph<P>.tsv` into the out directory.
//! `alpha-wickentry grid --ctx DIR --out DIR [--phases 0,250,500,750] [--threads N] [--month FIRST:LAST]` — the whole R2 grid (17 floor-only passes + 128 gate-inside runs = 273 cells) at every phase in one pass over each window's tape: `percoin-ph<P>.tsv`, `cells.tsv`.
//! `alpha-wickentry rank --grid DIR --caps base-per-coin.csv --out DIR [--stored per-coin-all-cells-final.csv] [--choice NAME]` — the tables by cell and phase, the rank by the worst phase, the equality of phase +0 with the stored tables.
//! `alpha-wickentry retune gen|run` — the joint re-tune (SPEC `kb/task/TK-1125/retune/SPEC.md`): `gen` writes a cell file, `run` runs the cells over the calendar blocks and writes the account book (`book-schema.md`).
//! The context files: `src/wickentry/io.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_entry_export.py`, `wick_entry_compare.py`.

use alpha::wickentry::blowgate;
use alpha::wickentry::blowlist;
use alpha::wickentry::coinban;
use alpha::wickentry::coinban_tables;
use alpha::wickentry::fillreal;
use alpha::wickentry::gridrun::run_grid;
use alpha::wickentry::lagtake;
use alpha::wickentry::liquidity;
use alpha::wickentry::newhighs;
use alpha::wickentry::openint;
use alpha::wickentry::otherex;
use alpha::wickentry::rank::{rank, RankArgs};
use alpha::wickentry::retune::{
    combos_tables, driver, generate, ladder, ladder_mm, ladder_mm_cost, ladder_mm_excl,
    ladder_mm_out, macd_tables, natr, offstop_tables, two_set_tables, volcut, volcut_reduce,
    volcut_tables, GenArgs,
};
use alpha::wickentry::run::{default_root, parse_plain_base, run_lats, Month};
use alpha::wickentry::{blowmoney, whoblow, whoblow_read};
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

/// The month of every pass before the second one (`Month::DEFAULT`).
const MONTH_DEFAULT: &str = "2026-10-14:2026-11-13";

#[derive(Parser)]
#[command(name = "alpha-wickentry", about = "TK-1125: the wick entry engines")]
struct Cli {
    /// the first day the tape is read from (default 2025-12-12); an earlier one needs `--owner-word`
    #[arg(long, global = true)]
    tape_from: Option<chrono::NaiveDate>,
    /// the owner's word that opens the days before 12.12.2025, as he said it
    #[arg(long, global = true)]
    owner_word: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum RetuneCmd {
    /// write a cell file: stage 1, the pilot sample, the controls, a one-axis profile, a stage-2 region, the ring of a candidate, the stage-3 neighbourhood, a subset of ids
    Gen {
        #[arg(long)]
        axes: PathBuf,
        /// stage1 | pilot | controls | profile | region | ring | edge | neigh | subset
        #[arg(long)]
        kind: String,
        #[arg(long)]
        out: PathBuf,
        /// profile: ctrl-r3 | ctrl-r2 | ctrl-r2best | <cells.tsv>:<cell id>; region / ring / edge / neigh: <cells.tsv>:<cell id>; subset: <cells.tsv>
        #[arg(long)]
        centre: Option<String>,
        /// the group of the cells (default by kind: s1, ctrl, prof:<stage>:<id>, s2:<region>, ring:<stage>:<id>, edge:<stage>:<id>, s3:<region>)
        #[arg(long)]
        group: Option<String>,
        #[arg(long, default_value_t = 0)]
        first_id: u32,
        /// pilot: the first N entry points
        #[arg(long, default_value_t = 150)]
        pilot_ep: i32,
        /// pilot: the first N filter points
        #[arg(long, default_value_t = 2)]
        pilot_fp: i32,
        /// region / ring / neigh: the varied axes, e.g. E1,E9,K1
        #[arg(long)]
        vary: Option<String>,
        /// region / neigh: the region's label
        #[arg(long)]
        region: Option<String>,
        /// profile / ring: the stage label (`stage=` of the book) of the file that holds the centre; `ctrl` for the controls
        #[arg(long)]
        centre_stage: Option<String>,
        /// subset: a file of cell ids (whitespace separated)
        #[arg(long)]
        ids: Option<PathBuf>,
        /// edge / joint: the new values of the axes, e.g. `E1=150,180,240;E11=0;K5=0.00005` (edge: one axis at a time around the centre; joint: every combination)
        #[arg(long)]
        levels: Option<String>,
        /// edge: two axes whose new values are crossed, e.g. `E1,E11`
        #[arg(long)]
        pair: Option<String>,
        /// joint: the axis that is not moved where another axis carries a number, e.g. `E12@E11=0`
        #[arg(long)]
        collapse: Option<String>,
        /// run M: `ln` is not clipped to `12 - lk` (the cells are for a geometric ladder; append `;lr=<ratio>` to every base string)
        #[arg(long)]
        ln_wide: bool,
    },
    /// run a cell file over the calendar blocks: one book row per cell, phase and block
    Run {
        #[arg(long)]
        stage: String,
        #[arg(long)]
        cells: PathBuf,
        /// the context directories, one per block key: `<ctx-root>/<key>`
        #[arg(long)]
        ctx_root: PathBuf,
        /// `key:first-day:last-day,...` (UTC days, both inclusive)
        #[arg(long)]
        blocks: String,
        #[arg(long, value_delimiter = ',', default_values_t = [0i64, 500])]
        phases: Vec<i64>,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// the deposit D0 in $
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// counts and timings only: no book rows, no money
        #[arg(long)]
        pilot: bool,
        /// also write `positions.tsv`: one row per closed position of every (cell, phase) with the coin's NATR (3 h and 24 h, % of the price) and hour rank at its first fill (TK-1125 volatility cut-off study)
        #[arg(long)]
        dump_pos: bool,
        /// also write `marks.tsv`, `positions.tsv`, `endlots.tsv`: the drawdown of every (cell, phase, block) with every lot marked at each 1-s close and at the worst print of the second, each block (month) restarted at 0 (the book's `dd` is realised and resets at a block too)
        #[arg(long)]
        marks: bool,
        /// the tape kept after a window's end, seconds (default 600): a lot still open at its end is closed by the end of the tape (the D6 measurement)
        #[arg(long)]
        timeout_s: Option<u32>,
        /// with `--marks`: also write `fills.tsv` and `positions-all.tsv` — every lot as the engine walked it and every position with its margin label (the pages that draw the book's trades read them)
        #[arg(long)]
        dump_fills: bool,
        /// with `--dump-fills`: no `overlay-*.tsv` (≈ 50 MB a cell: a grid pass of hundreds of cells would fill the disk); the lots and positions stay
        #[arg(long)]
        no_overlays: bool,
        /// TK-1125 H-621 (`wickentry/crossed.rs`): the sends a cell of `bx=4` has refused, those the best quote crosses at their
        /// arrival: lines `coin arrive_ms sd price` under headers `# from to flight_ms` (tabs); a `bx=4` run needs it or
        /// `--crossed-first-pass`
        #[arg(long)]
        crossed_file: Option<PathBuf>,
        /// TK-1125: a `bx=4` run that has no list of its own yet (pass 1); without it a missing list, another flight or 0 sends in
        /// common with the list is an error
        #[arg(long)]
        crossed_first_pass: bool,
        /// TK-1125 liquidity ban (В-352): the `ban.tsv` of `retune coin-ban`; required by a cell with the key `cb` = k (the k-th rule of the table), ignored (never read) otherwise
        #[arg(long)]
        coin_ban_file: Option<PathBuf>,
        /// with `--dump-fills`: also write `bars.tsv`, the 0.25-s MACD series (close, macd, signal, hist) around every position's lots, from 60 s before the first entry to 60 s after the last exit (the page of the MACD combo trades draws the histogram)
        #[arg(long)]
        dump_bars: bool,
        /// TK-1125 S-part (`retune/lotdrop.rs`): the lots that are out (`coin sd rung t_in_ms`, one line each), taken out of every cell's fills before the book, the marks and the dump are made; needs `--marks`; writes `lotdrop.tsv`
        #[arg(long)]
        lot_drop_file: Option<PathBuf>,
        /// TK-1125 `ma=a` / `ma=b` (`markgate.rs`): the directories of the coins' mark rows
        #[arg(long, num_args = 1..)]
        mark_rows: Vec<PathBuf>,
    },
    /// TK-1125 NATR cut-off: the engine cells of the forms (`nlo` / `nhi`, `nsrc=3`) from the no-cut centre rows of a cell file
    NatrCells {
        #[arg(long)]
        label_cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 NATR cut-off, step 0 (iii): the ruler guard, counts only (the odd against the even minutes of the 180 candles at every position's decision minute)
    NatrGuard {
        #[arg(long, default_value = alpha::wickfit::M42_ROOT)]
        m42: PathBuf,
        #[arg(long)]
        day1: String,
        #[arg(long)]
        positions: PathBuf,
        #[arg(long)]
        cell: u32,
    },
    /// TK-1125 NATR cut-off: bins, the 44 forms, Z / Z', the seeded re-deal, leave one month out and the labels, from the `positions.tsv` of the no-cut cells and the book of the form cells
    NatrScan {
        #[arg(long)]
        label_dir: PathBuf,
        #[arg(long)]
        forms_book: Option<PathBuf>,
        /// `1000=hbest,2000=hr7,3000=ctrl1`
        #[arg(long)]
        centres: String,
        #[arg(long)]
        class: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1000)]
        redeals: usize,
        #[arg(long, default_value_t = 1125)]
        seed: u64,
        /// edges that carry «below ruler resolution» when the guard says so, e.g. `0.18,0.35,0.71` (a label, nothing is dropped)
        #[arg(long, default_value = "")]
        low_res: String,
        /// the re-deal bar, out of 1 000 (975 on class i and the open set)
        #[arg(long, default_value_t = 975)]
        bar: usize,
        /// no label word on this window set (classes ii, iii, iv): tables with Z, Z' and the re-deal count only
        #[arg(long)]
        no_label: bool,
    },
    /// TK-1125 volatility cut-off, part 2: the label tables by absolute NATR bin (positions, net, win rate, realised drawdown per month and phase; the armed windows by bin) from `retune run --dump-pos`
    VolcutLabels {
        /// the run root holding `l-<class>/{positions.tsv,windows-nat.tsv,book.tsv}`
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// `1000=hbest,2000=hr7,3000=ctrl1`
        #[arg(long)]
        cells: String,
        /// edges dropped by the ruler guard, e.g. `0.18,0.35` (none unless the guard says so)
        #[arg(long, default_value = "")]
        drop: String,
    },
    /// TK-1125 volatility cut-off, part 3: the one-axis profiles S-A / S-B / S-K5 per centre and class, the read rules and the label words, from the books `p-<class>/book.tsv`
    VolcutProfiles {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        levels: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// window classes (default `i,ii,iii,iv,open`)
        #[arg(long, value_delimiter = ',')]
        classes: Vec<String>,
    },
    /// TK-1125 volatility cut-off: the money per FINE NATR bin (step 0.25 %), the cumulative kept / thrown lines, from `l-<class>/positions.tsv` (and the engine book as a control)
    VolcutFinebins {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// `1000=hbest,2000=hr7,3000=ctrl1`
        #[arg(long)]
        cells: String,
        /// the Chronicle amendment named in the table header
        #[arg(long, default_value = "PS-1435")]
        amend: String,
    },
    /// TK-1125 volatility cut-off: positions and armed windows binned at ONE moment (the first fill, the arming), the headline shares above 1 %
    VolcutOnemoment {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// `1000=hbest,2000=hr7,3000=ctrl1`
        #[arg(long)]
        cells: String,
    },
    /// TK-1125 volatility cut-off, step 0: counts only (positions, coin-days, share of armed windows per NATR bin); the table goes to stdout, the `usd` column is never read
    VolcutStep0 {
        #[arg(long)]
        root: PathBuf,
        /// `1000=hbest,2000=hr7,3000=ctrl1`
        #[arg(long)]
        cells: String,
    },
    /// TK-1125 volatility cut-off: the compact README tables of the form scan (`summary-<class>.md`) from `forms-detail-`, `forms-` and `null-<class>.tsv`
    VolcutSummary {
        #[arg(long)]
        scan: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// window sets (default `i,open`)
        #[arg(long, value_delimiter = ',')]
        classes: Vec<String>,
    },
    /// TK-1125 volatility cut-off: tables 1 and 3 of the form scan (`table1-<class>.md`, `table3-<class>.md`) from `forms-detail-<class>.tsv` and `forms-<class>.tsv`
    VolcutNatrTables {
        #[arg(long)]
        scan: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// window sets (default `i,open,ii,iii,iv`)
        #[arg(long, value_delimiter = ',')]
        classes: Vec<String>,
    },
    /// TK-1125 volatility cut-off: the cell files of the label run and the one-axis profiles (`cells-label.tsv`, `cells-prof.tsv`, `levels.tsv`, `trials.txt`) from the base strings of the centres
    VolcutCells {
        #[arg(long)]
        out: PathBuf,
        /// `name=<cells.tsv>:<cell id>`, one per centre (e.g. `hbest=/data/tk1125/retune-h/cells-joint.tsv:2`)
        #[arg(required = true)]
        centres: Vec<String>,
    },
    /// TK-1125 run K (limit-ladder grid, impulse-extreme stop): every table of the report from the book, the reducer's scored file and the dump pass (TSV; the Python glue only formats)
    LadderTables {
        /// run K's stage dir (`cells.tsv`, `book.tsv`)
        #[arg(long)]
        edge: PathBuf,
        /// the reducer's `cells-scored.tsv` (the `edge:<id>` rows)
        #[arg(long)]
        scored: PathBuf,
        /// run J's `cells-j-scored.tsv` (cell 0 = run J's best, cell 32 = run H's best)
        #[arg(long)]
        ref_scored: PathBuf,
        /// run J's stage dir (`book.tsv`) for the equality of the re-run cells
        #[arg(long)]
        ref_edge: PathBuf,
        /// this run's cell = the reference run's cell, `0=0,1=15,4=23`
        #[arg(long, default_value = "")]
        eq: String,
        /// `k` (run K against run J), `l` (run L against run K) or `m` (run M: the tables M1 - M6 of PS-1437 / PS-1438): the names of the references and the scored file
        #[arg(long, default_value = "k")]
        run: String,
        /// the cell of `--ref-scored` that is the reference best by S (run K: 0 = run J's best; run L: 2874 = run K's best)
        #[arg(long, default_value = "0")]
        ref_best: String,
        /// the second reference cell (run K: 32 = run H's best; run L: 2901 = run K's best by S_own)
        #[arg(long, default_value = "32")]
        ref_best2: String,
        /// a second reference stage dir (run L: run K's `edge`) and its pairs `<this run's cell>=<that run's cell>`
        #[arg(long)]
        ref_edge2: Option<PathBuf>,
        #[arg(long, default_value = "")]
        eq2: String,
        /// a third reference stage dir (run M: run L's `edge`) and its pairs `<this run's cell>=<that run's cell>`
        #[arg(long)]
        ref_edge3: Option<PathBuf>,
        #[arg(long, default_value = "")]
        eq3: String,
        /// how many of the top distinct books by S go to the dump pass
        #[arg(long, default_value_t = 5)]
        dump_top: usize,
        /// the dump pass's `fills.tsv`
        #[arg(long)]
        fills: Option<PathBuf>,
        /// the cells below this id go to the dump pass (`dump-ids.txt`)
        #[arg(long, default_value_t = 51)]
        dump_first: u32,
        /// `stage wall_s cpu_s threads cells base_wall_s base_cells` (TSV with a header)
        #[arg(long)]
        speed_in: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 MACD exit, stage B: the tables of one host (`cells-<host>.tsv`, `levels-<host>.tsv`, `gates-<host>.txt`) from its four passes `<dir>/<host>-p<phase>/`
    MacdTables {
        #[arg(long)]
        host: String,
        #[arg(long)]
        dir: PathBuf,
        /// run J's `book.tsv` that the OFF row must equal, and the cell id of the host's book in it (0 H-J, 32 H-H)
        #[arg(long)]
        ref_book: Option<PathBuf>,
        #[arg(long)]
        ref_cell: Option<u32>,
        /// S of the OFF row as run J scored it
        #[arg(long)]
        ref_s: Option<f64>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
    },
    /// TK-1125 H-465: the reading of the two-setting MACD run (`gate.txt`, `two-set.md`, tables) from its four phase passes; exit code 3 = the gate failed, no labels
    TwoSetTables {
        /// `p0=DIR,p250=DIR,p500=DIR,p750=DIR`
        #[arg(long)]
        runs: String,
        #[arg(long)]
        out: PathBuf,
        /// the first UTC day of the run's blocks (default: the first block key of `marks.tsv` + `-01`)
        #[arg(long)]
        from: Option<String>,
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
        /// bootstrap draws and the block length in days
        #[arg(long, default_value_t = 2000)]
        draws: usize,
        #[arg(long, default_value_t = 5)]
        block: usize,
        #[arg(long, default_value_t = 1_125_465)]
        seed: u64,
    },
    /// TK-1125 MACD exit combos: the risk tables of the hosts (`combos-cells-<host>.tsv`, `combos.md`) from their passes `<dir>/<host>-p<phase>/`
    CombosTables {
        /// the pass roots, comma-separated (the first grid, then the second)
        #[arg(long)]
        dir: String,
        /// the hosts, comma-separated (H-J,H-H)
        #[arg(long, default_value = "H-J,H-H")]
        hosts: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
        /// bootstrap draws and the block length in days
        #[arg(long, default_value_t = 1000)]
        draws: usize,
        #[arg(long, default_value_t = 5)]
        block: usize,
        #[arg(long, default_value_t = 1_125_021)]
        seed: u64,
    },
    /// TK-1125 run M-MACD: `fills.tsv` of a pass -> `fillstat.tsv` (the lot statistics, the worst position loss, the lots closed before the stop arms), BEFORE the fills are removed
    LadderMmFillstat {
        /// the pass directory (holds `out/fills.tsv`)
        #[arg(long)]
        pass: PathBuf,
        /// the stop's grace window G in seconds
        #[arg(long, default_value_t = 10.0)]
        g_s: f64,
    },
    /// TK-1125 run M-MACD: the tables of the 84-host ladder titration (PS-1443 + amendments PS-1444 - PS-1446)
    LadderMmTables {
        /// the pass root holding `M<chunk>-p<phase>`
        #[arg(long)]
        dir: PathBuf,
        /// `cells-m-macd.tsv` of the generator
        #[arg(long)]
        cells: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
        #[arg(long, default_value_t = 1000)]
        draws: usize,
        #[arg(long, default_value_t = 5)]
        block: usize,
        #[arg(long, default_value_t = 1_125_021)]
        seed: u64,
        /// the phases read, comma-separated (0 = the provisional p0 table)
        #[arg(long, default_value = "0,250,500,750")]
        phases: String,
        /// the references: R1 (run L's best) and R2 (the run J ladder, host 0)
        #[arg(long, default_value_t = 111)]
        r1: u32,
        #[arg(long, default_value_t = 0)]
        r2: u32,
    },
    /// TK-1125 run M-MACD: the equality of PS-1443 § 2 (1) and (2)
    LadderMmEqual {
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        cells: PathBuf,
        #[arg(long, default_value = "0")]
        phases: String,
        /// run M's edge directory (`book.tsv`, `cells.tsv`)
        #[arg(long)]
        ref_m: PathBuf,
        /// the combos grid directory holding `H-J-p<phase>`
        #[arg(long)]
        ref_hj: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 run M-MACD: the cost-pass table of PS-1446 (f): the pick rows at `mt` 0 / 1 / 2 / 4 ticks, the model break-even
    LadderMmCost {
        #[arg(long)]
        dir: PathBuf,
        /// `mm-cost-pick.tsv` of `ladder-mm-tables`
        #[arg(long)]
        pick: PathBuf,
        #[arg(long, default_value = "0,250,500,750")]
        phases: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 run M-MACD: the REALIZED row of the pick rows without given coins (owner: LYNUSDT / AKEUSDT), from the passes' `positions.tsv`
    LadderMmExcl {
        #[arg(long)]
        dir: PathBuf,
        /// `mm-cost-pick.tsv` of `ladder-mm-tables`
        #[arg(long)]
        pick: PathBuf,
        /// the coins to leave out, comma-separated
        #[arg(long, default_value = "LYNUSDT,AKEUSDT")]
        coins: String,
        #[arg(long, default_value = "0,250,500,750")]
        phases: String,
        #[arg(long, default_value_t = ladder_mm_excl::D0_USD)]
        d0: f64,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 OFF + tight stop vs MACD (PS-1448, amendment 1): the row without a drop day, months, new highs, taker exits and slip against the zero-cost twin (`offstop-cells-<host>.tsv`, `offstop-pairs-<host>.tsv`, `offstop.md`)
    OffstopTables {
        /// the pass root: `<dir>/<host>-p<phase>/{cellmap.tsv, out/}`
        #[arg(long)]
        dir: PathBuf,
        #[arg(long, default_value = "H-J,H-H")]
        hosts: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 10_000.0)]
        d0: f64,
        /// the UTC day taken out of every day path
        #[arg(long, default_value = "2026-10-23")]
        drop_day: String,
        /// the UTC day of the first day row (the first block's start)
        #[arg(long, default_value = "2026-10-01")]
        first_day: String,
    },
    /// TK-1125 volatility cut-off: the UTC millisecond bounds `<first day> <first day of the next month>` of a month `YYYY-MM`
    VolcutMonthMs { month: String },
    /// TK-1125 liquidity ban (В-352): `ban.tsv` — per coin and UTC hour the median traded $ per minute over each lookback of the rules (strictly before the hour) and one 0 / 1 flag per rule (hourly or daily block, lookback, bar, wake); ex-ante only
    CoinBan {
        /// the minute store (`<SYM>.m42`)
        #[arg(long, default_value = "/data/bars/m42")]
        m42: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the first and the last UTC day of the table (ISO, both inclusive)
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        /// the rules, comma separated `name=cadence:lookback:bar[:wake]` (cadence `h` hour / `d` UTC day, lookback `90m` / `6h` / `7d`, bar and wake in $); the k-th rule is the cell key `cb=k`
        #[arg(long, default_value = alpha::wickentry::coinban::DEFAULT_RULES)]
        rules: String,
        /// coins (`BTCUSDT,...`); empty = every file of the store
        #[arg(long, value_delimiter = ',')]
        coins: Vec<String>,
        /// a file with one coin per line (added to `--coins`)
        #[arg(long)]
        coins_from: Option<PathBuf>,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
    /// TK-1125 liquidity ban (В-352): the tables of the four MACD books from one `retune run --dump-fills --marks` dump over the cells (cell id = k * 100000 + book cell, k = 0 no ban, k = the place of the rule in `ban.tsv`) and its `ban.tsv`
    CoinBanTables {
        /// the dump directory (`fills.tsv`, `book.tsv`, `marks.tsv`)
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        ban: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 liquidity labels (В-352): turnover and raggedness of the coin's prints around every lot of a `--dump-fills` layer (`lots-turnover.tsv`, `coins.tsv`, `curve.tsv`, `realism.tsv`, `tables.md`); labels only, nothing is removed
    Liquidity {
        /// the `fills.tsv` of `retune run --dump-fills`
        #[arg(long)]
        fills: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the tick store (default: the research store)
        #[arg(long)]
        root: Option<PathBuf>,
        /// the turnover bars in $ (the bars of the other measures are fixed in `liquidity::MEAS`)
        #[arg(long, value_delimiter = ',', default_value = "1000,2000,5000,10000")]
        bars: Vec<f64>,
        /// our lot's notional in $
        #[arg(long, default_value_t = 500.0)]
        lot_usd: f64,
        /// the coin of the owner's example
        #[arg(long, default_value = "LYNUSDT")]
        focus: String,
        /// the column the coins are ranked by (median over the coin's lots)
        #[arg(long, default_value = "to_5m")]
        rank_col: String,
        /// a coin enters the ranking with at least this many lots
        #[arg(long, default_value_t = 5)]
        min_lots: usize,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
    /// TK-1125 fill realism: our lot's notional against the market's traded $ at our side and price or better around every fill of a `--dump-fills` layer (`lots.tsv`, `coins.tsv`, `minutes.tsv`, `tables.md`); a measure, nothing is removed
    FillReal {
        /// the `fills.tsv` of `retune run --dump-fills`
        #[arg(long)]
        fills: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the tick store (default: the research store)
        #[arg(long)]
        root: Option<PathBuf>,
        /// cell:name of every book, in the order of the tables
        #[arg(long, default_value = "0:off,1001:stop,26:c2,52:c4")]
        books: String,
        /// our lot's notional in $
        #[arg(long, default_value_t = 500.0)]
        lot_usd: f64,
        /// the coins shown first
        #[arg(long, value_delimiter = ',', default_value = "LYNUSDT,AKEUSDT")]
        focus: Vec<String>,
        /// the coins with the largest |net| per book in `tables.md`
        #[arg(long, default_value_t = 15)]
        top: usize,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
}

#[derive(Subcommand)]
enum Cmd {
    /// TK-1125: exits priced through the vendor's real order book (`quotes`, `moments`, `walk`; `src/wickentry/book/`)
    Book {
        #[command(subcommand)]
        cmd: alpha::wickentry::book::BookCmd,
    },
    /// TK-1125, H-507: Bybit's public trade files as the engine's tape, and the blind counts (`src/wickentry/bybit/`)
    Bybit {
        #[command(subcommand)]
        cmd: alpha::wickentry::bybit::BybitCmd,
    },
    /// TK-1125: every blow of the tick store and the windows around them (`src/wickentry/blowlist.rs`)
    BlowList(blowlist::ListArgs),
    /// TK-1125, PS-1493: impulse new highs - the event table, the three entries, the tables
    NewHighs {
        #[command(subcommand)]
        cmd: newhighs::Cmd,
    },
    /// TK-1125, H-532: where the stick ends (`src/wickentry/stickend/`)
    StickEnd {
        #[command(subcommand)]
        cmd: alpha::wickentry::stickend::Cmd,
    },
    /// TK-1125, H-533: the entry along an explosion by a limit on the pullback (`src/wickentry/explosion/`)
    Explosion {
        #[command(subcommand)]
        cmd: alpha::wickentry::explosion::Cmd,
    },
    /// TK-1125: the gate of those windows against the run over the 2 h windows, counts only (`blowgate.rs`)
    BlowGate(blowgate::GateArgs),
    /// TK-1125: the lots of one cell of two runs against each other (`blowgate.rs`)
    BlowDiff(blowgate::DiffArgs),
    /// TK-1125, H-505: the $ of every blow and the stored book before it, blind counts (`src/wickentry/blowmoney.rs`)
    BlowMoney(blowmoney::Args),
    /// TK-1125, H-490: the tape marks of every blow of the lists (`src/wickentry/whoblow.rs`)
    WhoMarks(whoblow::Args),
    /// TK-1125, H-505: the open interest over every blow of the base (`openint.rs`)
    OpenInt(openint::Args),
    /// TK-1125, PS-1517: did Bybit move too when Binance had its blow (`otherex`)
    Other {
        #[command(subcommand)]
        cmd: otherex::OtherCmd,
    },
    /// TK-1125, H-512 / PS-1522: take Bybit's old price while Binance is gone (`src/wickentry/lagtake/`)
    Lagtake {
        #[command(subcommand)]
        cmd: lagtake::LagCmd,
    },
    /// TK-1125, H-490: those marks against the critic's rows
    WhoGate(whoblow::GateArgs),
    /// TK-1125, H-490: the reading of the tape marks (`whoblow_read.rs`)
    WhoRead(whoblow_read::Args),
    /// the joint re-tune of the one-position base: cell files and the account book
    Retune {
        #[command(subcommand)]
        cmd: RetuneCmd,
    },
    /// run the entry engines over the windows of a context directory
    Run {
        #[arg(long)]
        ctx: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the tick store (default `/data/p42-tk599/tick-store`)
        #[arg(long)]
        root: Option<PathBuf>,
        /// the base cells (default R0's gate cell and W10s10)
        #[arg(long, value_delimiter = ',', default_values_t = ["r3:0.33:0:1:0".to_string(), "r2:10:p15:a0.33@1".to_string()])]
        bases: Vec<String>,
        /// the grid phases in ms
        #[arg(long, value_delimiter = ',', default_values_t = [0i64, 250, 500, 750])]
        phases: Vec<i64>,
        /// the order delays in ms, one pass for all (the stored one is 4; the others get `-L<ms>` in the file tags and `lat=` in the `#meta` line); every part also writes `cross-<tag>.tsv`
        #[arg(long, value_delimiter = ',', default_values_t = [4i64])]
        lat: Vec<i64>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// only these coins (comma list)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// the coins' capital in $ (csv: coin, capital) for the `cap` column of the fills file
        #[arg(long)]
        caps: Option<PathBuf>,
        /// the month of the pass, FIRST:LAST (UTC days, both inclusive): the series of the walker, the `#meta` of the fills files
        #[arg(long, default_value = MONTH_DEFAULT, value_parser = Month::parse)]
        month: Month,
        /// drop the fills whose entry print is at or after the end of the month (they belong to the next month's pass; off = the old behaviour, byte for byte)
        #[arg(long)]
        cut_end: bool,
    },
    /// the R2 grid at every phase: per-coin money, drawdown and 1-s marks of 273 cells
    Grid {
        #[arg(long)]
        ctx: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, value_delimiter = ',', default_values_t = [0i64, 250, 500, 750])]
        phases: Vec<i64>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// the month of the pass, FIRST:LAST (UTC days, both inclusive): a fill counts when its entry lies in it
        #[arg(long, default_value = MONTH_DEFAULT, value_parser = Month::parse)]
        month: Month,
    },
    /// the tables of a grid run: by cell and phase, rank by the worst phase, equality of phase +0 with the stored tables
    Rank {
        /// the output directory of `grid`
        #[arg(long)]
        grid: PathBuf,
        /// the E1 base's capital per coin (csv: coin, capital)
        #[arg(long)]
        caps: PathBuf,
        /// the stored per-coin table of R2 (csv, decompressed)
        #[arg(long)]
        stored: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_delimiter = ',', default_values_t = [0i64, 250, 500, 750])]
        phases: Vec<i64>,
        /// the cell chosen at phase +0 (its rank by the worst phase is reported)
        #[arg(long, default_value = "grid RUN W60-f2-a0.33@5/30")]
        choice: String,
    },
}

/// The list of `--crossed-file`, read before the run.
fn load_crossed(path: Option<&std::path::Path>) -> anyhow::Result<()> {
    let Some(path) = path else {
        return Ok(());
    };
    let n = alpha::wickentry::crossed::load(path)?;
    eprintln!("crossed list: {n} sends");
    Ok(())
}

fn main() -> Result<ExitCode> {
    let cli = Cli::parse();
    alpha::wickentry::tape::open_from(cli.tape_from, cli.owner_word.as_deref())?;
    let done: Result<()> = match cli.cmd {
        Cmd::Book { cmd } => alpha::wickentry::book::run(cmd),
        Cmd::BlowList(a) => blowlist::run(&a),
        Cmd::Bybit { cmd } => alpha::wickentry::bybit::run(cmd),
        Cmd::NewHighs { cmd } => newhighs::run(&cmd),
        Cmd::StickEnd { cmd } => alpha::wickentry::stickend::run(&cmd),
        Cmd::BlowGate(a) => blowgate::run(&a),
        Cmd::Explosion { cmd } => alpha::wickentry::explosion::run(&cmd),
        Cmd::BlowDiff(a) => blowgate::diff(&a),
        Cmd::BlowMoney(a) => blowmoney::run(&a),
        Cmd::WhoMarks(a) => whoblow::run(&a),
        Cmd::OpenInt(a) => openint::run(&a),
        Cmd::WhoGate(a) => whoblow::gate(&a),
        Cmd::WhoRead(a) => whoblow_read::run(&a),
        Cmd::Other { cmd } => otherex::run(&cmd),
        Cmd::Lagtake { cmd } => lagtake::run(&cmd),
        Cmd::Retune { cmd } => match cmd {
            RetuneCmd::Gen {
                axes,
                kind,
                out,
                centre,
                group,
                first_id,
                pilot_ep,
                pilot_fp,
                vary,
                region,
                centre_stage,
                ids,
                levels,
                pair,
                collapse,
                ln_wide,
            } => {
                let n = generate(&GenArgs {
                    axes: &axes,
                    kind: &kind,
                    out: &out,
                    centre: centre.as_deref(),
                    group: group.as_deref(),
                    first_id,
                    pilot_ep,
                    pilot_fp,
                    vary: vary.as_deref(),
                    region: region.as_deref(),
                    centre_stage: centre_stage.as_deref(),
                    ids: ids.as_deref(),
                    levels: levels.as_deref(),
                    pair: pair.as_deref(),
                    collapse: collapse.as_deref(),
                    ln_wide,
                })?;
                println!("{n} cells -> {}", out.display());
                Ok(())
            }
            RetuneCmd::Run {
                stage,
                cells,
                ctx_root,
                blocks,
                phases,
                threads,
                d0,
                out,
                root,
                only,
                pilot,
                dump_pos,
                marks,
                timeout_s,
                dump_fills,
                no_overlays,
                crossed_file,
                crossed_first_pass,
                coin_ban_file,
                dump_bars,
                lot_drop_file,
                mark_rows,
            } => load_crossed(crossed_file.as_deref()).and_then(|()| {
                driver::run(&driver::RunArgs {
                    stage,
                    cells,
                    ctx_root,
                    blocks: driver::parse_blocks(&blocks)?,
                    phases,
                    threads,
                    d0,
                    out,
                    root,
                    only,
                    pilot,
                    dump_pos,
                    marks,
                    timeout_s,
                    dump_fills,
                    no_overlays,
                    coin_ban: coin_ban_file,
                    dump_bars,
                    lot_drop: lot_drop_file,
                    mark_rows,
                    crossed_first_pass,
                })
            }),
            RetuneCmd::NatrCells { label_cells, out } => natr::cmd_cells(&label_cells, &out),
            RetuneCmd::NatrGuard {
                m42,
                day1,
                positions,
                cell,
            } => {
                let g = natr::cmd_guard(&m42, &day1, &positions, cell)?;
                println!(
                    "guard cell {cell}: positions read {}, without 180 finite candles {}, relative odd-even difference: rms {:.4}, median |.| {:.4} (the ladder step is 0.41)",
                    g.n, g.missing, g.rms_rel, g.median_abs_rel
                );
                Ok(())
            }
            RetuneCmd::NatrScan {
                label_dir,
                forms_book,
                centres,
                class,
                out,
                redeals,
                seed,
                low_res,
                bar,
                no_label,
            } => natr::cmd_scan(&natr::ScanArgs {
                label_dir,
                forms_book,
                centres,
                class,
                out,
                redeals,
                seed,
                low_res,
                bar,
                give_labels: !no_label,
            }),
            RetuneCmd::VolcutLabels {
                root,
                out,
                cells,
                drop,
            } => volcut::cmd_labels(&volcut::LabelArgs {
                root,
                out,
                cells,
                drop,
            }),
            RetuneCmd::VolcutProfiles {
                root,
                levels,
                out,
                classes,
            } => volcut::cmd_profiles(&volcut::ProfArgs {
                root,
                levels,
                out,
                classes,
            }),
            RetuneCmd::VolcutFinebins {
                root,
                out,
                cells,
                amend,
            } => volcut_reduce::cmd_finebins(&volcut_reduce::FineArgs {
                root,
                out,
                cells,
                amend,
            }),
            RetuneCmd::VolcutOnemoment { root, out, cells } => {
                volcut_reduce::cmd_onemoment(&volcut_reduce::MomentArgs { root, out, cells })
            }
            RetuneCmd::VolcutStep0 { root, cells } => {
                volcut_reduce::cmd_step0(&volcut_reduce::Step0Args { root, cells })
            }
            RetuneCmd::VolcutSummary { scan, out, classes } => {
                volcut_reduce::cmd_summary(&volcut_reduce::SummaryArgs { scan, out, classes })
            }
            RetuneCmd::VolcutNatrTables { scan, out, classes } => {
                volcut_tables::cmd_natr_tables(&volcut_tables::TablesArgs { scan, out, classes })
            }
            RetuneCmd::VolcutCells { out, centres } => {
                volcut_tables::cmd_cells(&volcut_tables::CellsArgs { out, centres })
            }
            RetuneCmd::VolcutMonthMs { month } => volcut_tables::cmd_month_ms(&month),
            RetuneCmd::LadderTables {
                edge,
                scored,
                ref_scored,
                ref_edge,
                eq,
                run,
                ref_best,
                ref_best2,
                ref_edge2,
                eq2,
                ref_edge3,
                eq3,
                dump_top,
                fills,
                dump_first,
                speed_in,
                out,
            } => ladder::cmd_ladder_tables(&ladder::LadderArgs {
                edge,
                scored,
                ref_scored,
                ref_edge,
                eq,
                fills,
                dump_first,
                speed_in,
                out,
                run,
                ref_best,
                ref_best2,
                ref_edge2,
                eq2,
                ref_edge3,
                eq3,
                dump_top,
            }),
            RetuneCmd::MacdTables {
                host,
                dir,
                ref_book,
                ref_cell,
                ref_s,
                out,
                d0,
            } => macd_tables::cmd_macd_tables(&macd_tables::MacdTablesArgs {
                host,
                dir,
                ref_book,
                ref_cell,
                ref_s,
                out,
                d0,
            }),
            RetuneCmd::CombosTables {
                dir,
                hosts,
                out,
                d0,
                draws,
                block,
                seed,
            } => combos_tables::cmd_combos_tables(&combos_tables::CombosTablesArgs {
                dirs: dir.split(',').map(PathBuf::from).collect(),
                hosts: hosts.split(',').map(str::to_string).collect(),
                out,
                d0,
                draws,
                block,
                seed,
            }),
            RetuneCmd::TwoSetTables {
                runs,
                out,
                from,
                d0,
                draws,
                block,
                seed,
            } => {
                let ok = two_set_tables::cmd_two_set_tables(&two_set_tables::TwoSetArgs {
                    runs: two_set_tables::parse_runs(&runs)?,
                    out,
                    from,
                    d0,
                    draws,
                    block,
                    seed,
                })?;
                if !ok {
                    return Ok(ExitCode::from(3));
                }
                Ok(())
            }
            RetuneCmd::CoinBan {
                m42,
                out,
                from,
                to,
                rules,
                mut coins,
                coins_from,
                threads,
            } => {
                if let Some(f) = coins_from {
                    coins.extend(
                        std::fs::read_to_string(&f)?
                            .lines()
                            .map(str::trim)
                            .filter(|l| !l.is_empty())
                            .map(str::to_string),
                    );
                }
                let rules = coinban::parse_rules(&rules)?;
                let (read, missing, n) = coinban::cmd_coin_ban(&coinban::BanArgs {
                    m42,
                    out: out.clone(),
                    from,
                    to,
                    rules: rules.clone(),
                    coins,
                    threads,
                })?;
                let per: Vec<String> = rules
                    .iter()
                    .zip(&n)
                    .map(|(r, k)| format!("{} {k}", r.name))
                    .collect();
                eprintln!(
                    "coin-ban: {read} coins read, {missing} without a minute file; banned coin-hours per rule: {} -> {}",
                    per.join(" / "),
                    out.join("ban.tsv").display()
                );
                Ok(())
            }
            RetuneCmd::CoinBanTables { dir, ban, out } => {
                let n = coinban_tables::cmd_tables(&coinban_tables::TablesArgs {
                    dir,
                    ban,
                    out: out.clone(),
                })?;
                eprintln!("coin-ban-tables: {n} gate differences -> {}", out.display());
                Ok(())
            }
            RetuneCmd::LadderMmFillstat { pass, g_s } => {
                let n = ladder_mm::cmd_fillstat(&pass, g_s)?;
                println!(
                    "ladder-mm-fillstat: {n} cells -> {}",
                    pass.join("out/fillstat.tsv").display()
                );
                Ok(())
            }
            RetuneCmd::LadderMmTables {
                dir,
                cells,
                out,
                d0,
                draws,
                block,
                seed,
                phases,
                r1,
                r2,
            } => ladder_mm_out::cmd_tables(&ladder_mm::LadderMmArgs {
                dir,
                cells,
                out,
                d0,
                draws,
                block,
                seed,
                phases: phases
                    .split(',')
                    .filter_map(|p| p.trim().parse().ok())
                    .collect(),
                r1,
                r2,
            }),
            RetuneCmd::LadderMmEqual {
                dir,
                cells,
                phases,
                ref_m,
                ref_hj,
                out,
            } => {
                let s = ladder_mm_out::cmd_equal(&ladder_mm_out::EqualArgs {
                    dir,
                    cells,
                    phases: phases
                        .split(',')
                        .filter_map(|p| p.trim().parse().ok())
                        .collect(),
                    ref_m,
                    ref_hj,
                    out,
                })?;
                println!("{s}");
                Ok(())
            }
            RetuneCmd::LadderMmCost {
                dir,
                pick,
                phases,
                out,
            } => {
                let s = ladder_mm_cost::cmd_cost(&ladder_mm_cost::CostArgs {
                    dir,
                    pick,
                    phases: phases
                        .split(',')
                        .filter_map(|p| p.trim().parse().ok())
                        .collect(),
                    out,
                })?;
                println!("{s}");
                Ok(())
            }
            RetuneCmd::LadderMmExcl {
                dir,
                pick,
                coins,
                phases,
                d0,
                out,
            } => {
                let s = ladder_mm_excl::cmd_excl(&ladder_mm_excl::ExclArgs {
                    dir,
                    pick,
                    coins: coins
                        .split(',')
                        .map(|c| c.trim().to_string())
                        .filter(|c| !c.is_empty())
                        .collect(),
                    phases: phases
                        .split(',')
                        .filter_map(|p| p.trim().parse().ok())
                        .collect(),
                    d0,
                    out,
                })?;
                println!("{s}");
                Ok(())
            }
            RetuneCmd::OffstopTables {
                dir,
                hosts,
                out,
                d0,
                drop_day,
                first_day,
            } => offstop_tables::cmd_offstop_tables(&offstop_tables::OffstopTablesArgs {
                dir,
                hosts: hosts.split(',').map(str::to_string).collect(),
                out,
                d0,
                drop_day,
                first_day,
            }),
            RetuneCmd::Liquidity {
                fills,
                out,
                root,
                bars,
                lot_usd,
                focus,
                rank_col,
                min_lots,
                threads,
            } => {
                let s = liquidity::run(&liquidity::Args {
                    fills,
                    root: root.unwrap_or_else(default_root),
                    out,
                    bars,
                    lot_usd,
                    focus,
                    rank_col,
                    min_lots,
                    threads,
                })?;
                eprintln!(
                    "liquidity: {} lots, {} coins, {} lots with an unread look-back, the median notional of a lot {:.2} $, {} focus lots",
                    s.lots, s.coins, s.unread, s.notional_median, s.focus_lots
                );
                Ok(())
            }
            RetuneCmd::FillReal {
                fills,
                out,
                root,
                books,
                lot_usd,
                focus,
                top,
                threads,
            } => {
                let s = fillreal::run(&fillreal::Args {
                    fills,
                    root: root.unwrap_or_else(default_root),
                    out,
                    books: fillreal::parse_books(&books)?,
                    lot_usd,
                    focus,
                    top,
                    threads,
                })?;
                eprintln!(
                    "fill realism: {} lots, {} fills, {} netted exits, {} lots with an unread window, {} lots whose net is not lot x bps, {} coins",
                    s.lots, s.events, s.netted, s.unread, s.notional_mismatch, s.coins
                );
                Ok(())
            }
        },
        Cmd::Run {
            ctx,
            out,
            root,
            bases,
            phases,
            lat,
            threads,
            only,
            caps,
            month,
            cut_end,
        } => {
            let bs = bases
                .iter()
                .map(|b| parse_plain_base(b))
                .collect::<Result<Vec<_>>>()?;
            run_lats(
                &ctx,
                &out,
                &root.unwrap_or_else(default_root),
                &bs,
                &phases,
                &lat,
                threads,
                &only,
                caps.as_deref(),
                month,
                cut_end,
            )
        }
        Cmd::Grid {
            ctx,
            out,
            root,
            phases,
            threads,
            only,
            month,
        } => run_grid(
            &ctx,
            &out,
            &root.unwrap_or_else(default_root),
            &phases,
            threads,
            &only,
            month,
        ),
        Cmd::Rank {
            grid,
            caps,
            stored,
            out,
            phases,
            choice,
        } => rank(&RankArgs {
            grid_dir: grid,
            caps_csv: caps,
            stored_csv: stored,
            out_dir: out,
            phases,
            choice,
        }),
    };
    done?;
    Ok(ExitCode::SUCCESS)
}
