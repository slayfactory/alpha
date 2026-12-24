//! TK-1057: `alpha-look` — the study readers, a crate of their own, so that a new study does not recompile the `alpha` library (owner: «у нас все быстро делается?»).
//! `alpha-look fill-cap-tables --dir <dump> --out <dir>` — the tables of the TK-1125 per-lot fill cap (`fillcap_tables.rs`).
//! A new study: a module in this directory, one variant of `Cmd`, one arm of `main` (`docs/COMMANDS.md`).

mod behind;
mod fillcap_tables;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "alpha-look", about = "the study readers")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// TK-1125 per-lot fill cap: the tables of the four MACD books from one `retune run --dump-fills --marks` dump over the five rows (cell id = k * 100000 + book cell: 0 none, 1 `fs=1`, 2 `fc=100`, 3 `fc=25`, 4 `fc=100;cb=1`; `fills.tsv`, `fills-cap.tsv`, `book.tsv`, `marks.tsv`)
    FillCapTables {
        /// the dump directory
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 H-540: does the money behind a blow's extreme know that the stick still flies (`behind.rs`)
    Behind {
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
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::FillCapTables { dir, out } => {
            let n = fillcap_tables::cmd_tables(&fillcap_tables::TablesArgs {
                dir,
                out: out.clone(),
            })?;
            eprintln!("fill-cap-tables: {n} lots -> {}", out.display());
            Ok(())
        }
        Cmd::Behind {
            run,
            walk,
            mended,
            days,
            wide,
            ages,
            store,
            tape,
            out,
            threads,
        } => {
            let line = behind::run(&behind::Args {
                runs: run,
                walk,
                mended,
                days,
                wide,
                ages,
                store,
                tape,
                out,
                threads,
            })?;
            eprintln!("behind: {line}");
            Ok(())
        }
    }
}
