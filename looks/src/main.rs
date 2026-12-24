//! TK-1057: `alpha-look` — the study readers, a crate of their own, so that a new study does not recompile the `alpha` library (owner: «у нас все быстро делается?»).
//! `alpha-look fill-cap-tables --dir <dump> --out <dir>` — the tables of the TK-1125 per-lot fill cap (`fillcap_tables.rs`).
//! A new study: a module in this directory, one variant of `Cmd`, one arm of `main` (`docs/COMMANDS.md`).

mod behind;
mod clock;
mod fillcap_tables;
mod pulled;
mod spent;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "alpha-look", about = "the study readers")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Args)]
struct BehindArgs {
    /// the run directories of the four grids
    #[arg(long, num_args = 1.., required = true)]
    run: Vec<PathBuf>,
    #[arg(long)]
    walk: PathBuf,
    /// the walk with the mended exits of cells 1700 and 1701
    #[arg(long)]
    mended: PathBuf,
    #[arg(long)]
    days: PathBuf,
    /// the wide blow list (storm)
    #[arg(long)]
    wide: PathBuf,
    #[arg(long)]
    ages: PathBuf,
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 3)]
    threads: usize,
}

#[derive(clap::Args)]
struct PulledArgs {
    /// the run directories of the four grids
    #[arg(long, num_args = 1.., required = true)]
    run: Vec<PathBuf>,
    /// the walk with the mended exits of cells 1700 and 1701
    #[arg(long)]
    walk: PathBuf,
    #[arg(long)]
    days: PathBuf,
    /// `passport-marks.tsv`
    #[arg(long)]
    b_marks: PathBuf,
    /// the book store; a missing hour is fetched into memory
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 3)]
    threads: usize,
    /// join the exits to the rows of the first stage
    #[arg(long)]
    test: bool,
}

#[derive(clap::Args)]
struct SpentArgs {
    /// the run directories of the four grids
    #[arg(long, num_args = 1.., required = true)]
    run: Vec<PathBuf>,
    /// the walk with the mended exits of cells 1700 and 1701
    #[arg(long)]
    walk: PathBuf,
    #[arg(long)]
    days: PathBuf,
    /// `lots.tsv` of `behind`
    #[arg(long)]
    a_lots: PathBuf,
    /// `passport-marks.tsv`
    #[arg(long)]
    b_marks: PathBuf,
    /// the critic's stick rows, read only
    #[arg(long)]
    rows: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 3)]
    threads: usize,
}

#[derive(Subcommand)]
enum ClockCmd {
    /// the stored lots with the other ways out, as run directories
    Make {
        /// the run directories of the four grids (cell 3404)
        #[arg(long, num_args = 1.., required = true)]
        run: Vec<PathBuf>,
        /// the run directories of the re-check map (cell 1714 = 2/39/15), in the same grid order
        #[arg(long, num_args = 1.., required = true)]
        alt: Vec<PathBuf>,
        /// `lots.tsv` of every fine lot (no deposit cap)
        #[arg(long)]
        fine: PathBuf,
        #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
        ticks: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 200)]
        deals: u32,
        /// ways out in one walk
        #[arg(long, default_value_t = 52)]
        per_walk: usize,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// the reader's lots of every way out against the live one
    Read {
        #[arg(long)]
        live: PathBuf,
        #[arg(long)]
        ways: PathBuf,
        #[arg(long, default_value_t = 200)]
        deals: u32,
        #[arg(long)]
        out: PathBuf,
    },
    /// both MACDs around ten lots drawn by a hash
    Look {
        #[arg(long)]
        lots: PathBuf,
        #[arg(long)]
        clock: PathBuf,
        #[arg(long)]
        his: PathBuf,
        #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
        ticks: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

fn exit_clock(cmd: ClockCmd) -> Result<()> {
    match cmd {
        ClockCmd::Make {
            run,
            alt,
            fine,
            ticks,
            out,
            deals,
            per_walk,
            threads,
        } => {
            let gate = clock::make::run(&clock::make::Args {
                runs: run,
                alt,
                fine,
                ticks,
                out,
                deals,
                per_walk,
                threads,
            })?;
            println!(
                "lots {}; stops equal {} of {}; colour exits with their print {} of {}, a stop would fill earlier {}; excursions equal {}; a send with no later print {}; slippage {:.3} .. {:.3} bps",
                gate.lots,
                gate.stops_equal,
                gate.stops,
                gate.colour_print,
                gate.colour,
                gate.colour_late,
                gate.excursion_equal,
                gate.no_print_after,
                gate.slip_bps.0,
                gate.slip_bps.1
            );
        }
        ClockCmd::Read {
            live,
            ways,
            deals,
            out,
        } => print!(
            "{}",
            clock::read::run(&clock::read::Args {
                live,
                ways,
                deals,
                out,
            })?
        ),
        ClockCmd::Look {
            lots,
            clock,
            his,
            ticks,
            out,
        } => print!(
            "{}",
            clock::look::run(&clock::look::Args {
                lots,
                clock,
                his,
                ticks,
                out,
            })?
        ),
    }
    Ok(())
}

#[derive(Subcommand)]
enum Cmd {
    /// TK-1125 H-553: the exit by the MACD colour against a clock (`clock.rs`)
    #[command(subcommand)]
    ExitClock(ClockCmd),
    /// TK-1125 per-lot fill cap: the tables of the four MACD books from one `retune run --dump-fills --marks` dump over the five rows (cell id = k * 100000 + book cell: 0 none, 1 `fs=1`, 2 `fc=100`, 3 `fc=25`, 4 `fc=100;cb=1`; `fills.tsv`, `fills-cap.tsv`, `book.tsv`, `marks.tsv`)
    FillCapTables {
        /// the dump directory
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 H-540: does the money behind a blow's extreme know that the stick still flies (`behind.rs`)
    Behind(Box<BehindArgs>),
    /// TK-1125 H-541: does the size of the push add to the money before our stop (`spent.rs`)
    Spent(Box<SpentArgs>),
    /// TK-1125 / H-542: is the money before our stop still there when the price comes back
    Pulled(Box<PulledArgs>),
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::ExitClock(c) => exit_clock(c),
        Cmd::FillCapTables { dir, out } => {
            let n = fillcap_tables::cmd_tables(&fillcap_tables::TablesArgs {
                dir,
                out: out.clone(),
            })?;
            eprintln!("fill-cap-tables: {n} lots -> {}", out.display());
            Ok(())
        }
        Cmd::Pulled(a) => {
            let line = pulled::run(&pulled::Args {
                runs: a.run,
                walk: a.walk,
                days: a.days,
                b_marks: a.b_marks,
                store: a.store,
                tape: a.tape,
                out: a.out.clone(),
                threads: a.threads,
                test: a.test,
            })?;
            eprintln!("pulled: {line} -> {}", a.out.display());
            Ok(())
        }
        Cmd::Spent(a) => {
            let line = spent::run(&spent::Args {
                runs: a.run,
                walk: a.walk,
                days: a.days,
                a_lots: a.a_lots,
                b_marks: a.b_marks,
                rows: a.rows,
                tape: a.tape,
                out: a.out,
                threads: a.threads,
            })?;
            eprintln!("spent: {line}");
            Ok(())
        }
        Cmd::Behind(a) => {
            let line = behind::run(&behind::Args {
                runs: a.run,
                walk: a.walk,
                mended: a.mended,
                days: a.days,
                wide: a.wide,
                ages: a.ages,
                store: a.store,
                tape: a.tape,
                out: a.out,
                threads: a.threads,
            })?;
            eprintln!("behind: {line}");
            Ok(())
        }
    }
}
