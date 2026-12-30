//! TK-1057: `alpha-look` — the study readers, a crate of their own, so that a new study does not recompile the `alpha` library (owner: «у нас все быстро делается?»).
//! A new study: a module in this directory, one variant of `Cmd`, one arm of `main` (`docs/COMMANDS.md`).
//! The finished studies left the tree in TK-1128: `git show archive/before-clean-2026-12-30:looks/src/<path>`.

mod assembly;
mod behind;
mod bgrid;
mod exit_ahead;
mod fastturn;
mod longline;
mod riskset;
mod stepchange;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "alpha-look", about = "the study readers")]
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
enum Cmd {
    /// TK-1125 H-602: the stick that turns at once (`fastturn/`)
    FastTurn(Box<fastturn::Args>),
    /// TK-1125 H-607 / H-608: the bounce and a small grid of limits around the extreme (`bgrid/`)
    BounceGrid(Box<bgrid::Args>),
    /// TK-1125 H-601: three risk levers in one book (`riskset/`)
    RiskSet(Box<riskset::Args>),
    /// TK-1125 H-606: the price step the exchange changed (`stepchange/`)
    StepChange(Box<stepchange::Args>),
    /// TK-1125 H-610, H-611: long and short on their own coins, the assembly (`longline/`)
    LongLine(Box<longline::Args>),
    /// TK-1125 H-616: the levers in one deposit (`assembly/`)
    Assembly(Box<assembly::Args>),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    alpha::wickentry::tape::open_from(cli.tape_from, cli.owner_word.as_deref())?;
    match cli.cmd {
        Cmd::FastTurn(a) => fastturn::run(&a),
        Cmd::BounceGrid(a) => bgrid::run(&a),
        Cmd::RiskSet(a) => riskset::run(&a),
        Cmd::StepChange(a) => stepchange::run(&a),
        Cmd::LongLine(a) => longline::run(&a),
        Cmd::Assembly(a) => assembly::run(&a),
    }
}
