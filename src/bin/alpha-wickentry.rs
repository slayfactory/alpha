//! TK-1125: the entry engine of the wick research (`alpha::wickentry`), the three commands the live chain runs.
//! `alpha-wickentry blow-list` — every blow of the tick store and the windows around them (`blowlist.rs`).
//! `alpha-wickentry retune run --stage dump-site` — the cells of a cell file over the calendar blocks: the book and the lots.
//! `alpha-wickentry book warm|walk|stop-news` — the lots priced through the vendor's order book (`book/`).
//! The other commands (studies and their tables) left the tree in TK-1128: `git show archive/before-clean-2026-12-30:<path>`.

use alpha::wickentry::blowlist;
use alpha::wickentry::retune::driver;
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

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
}

#[derive(Subcommand)]
enum Cmd {
    /// TK-1125: exits priced through the vendor's real order book (`quotes`, `moments`, `walk`; `src/wickentry/book/`)
    Book {
        #[command(subcommand)]
        cmd: alpha::wickentry::book::BookCmd,
    },
    /// TK-1125: every blow of the tick store and the windows around them (`src/wickentry/blowlist.rs`)
    BlowList(blowlist::ListArgs),
    /// the joint re-tune of the one-position base: the account book of a cell file
    Retune {
        #[command(subcommand)]
        cmd: RetuneCmd,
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
        Cmd::Retune { cmd } => match cmd {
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
        },
    };
    done?;
    Ok(ExitCode::SUCCESS)
}
