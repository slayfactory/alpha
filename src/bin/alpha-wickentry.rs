//! TK-1125: the entry engines of the wick research (`alpha::wickentry`).
//! `alpha-wickentry run --ctx DIR --out DIR [--root <tick store>] [--bases r3:0.33:0:1:0,r2:10:p15:a0.33@1] [--phases 0,250,500,750] [--threads N] [--only SYMS] [--caps CSV]`
//! — decode the tape of every window once and write, for every (base, phase), `fills-<engine>-ph<P>.tsv` (the walker's fills format) and `windows-<engine>-ph<P>.tsv` into the out directory.
//! The context files: `src/wickentry/io.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_entry_export.py`, `wick_entry_compare.py`.

use alpha::wickentry::run::{default_root, parse_base, run};
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "alpha-wickentry", about = "TK-1125: the wick entry engines")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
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
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// only these coins (comma list)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// the coins' capital in $ (csv: coin, capital) for the `cap` column of the fills file
        #[arg(long)]
        caps: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Run {
            ctx,
            out,
            root,
            bases,
            phases,
            threads,
            only,
            caps,
        } => {
            let bs = bases
                .iter()
                .map(|b| parse_base(b))
                .collect::<Result<Vec<_>>>()?;
            run(
                &ctx,
                &out,
                &root.unwrap_or_else(default_root),
                &bs,
                &phases,
                threads,
                &only,
                caps.as_deref(),
            )
        }
    }
}
