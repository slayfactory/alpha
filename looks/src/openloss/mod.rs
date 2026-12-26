//! TK-1125 / H-600, `open-loss.md`: live's open lots taken together. `blind` counts what is open at once (no result read);
//! `read` marks every open lot at every print of its coin and tries a cap on the lots of one side.

mod blind;
mod mark;
mod read;
mod rules;
mod walk;

use std::path::PathBuf;

use anyhow::Result;

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Stage {
    /// counts of lots open at once and of orders resting; no result read
    Blind,
    /// the marked deposit, the crowd's lot and the cap
    Read,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    stage: Stage,
    #[arg(long, default_value = "/data/tk1125/exit-ahead/out/orders.tsv")]
    orders: PathBuf,
    /// the store of the prints (the live one by default)
    #[arg(long)]
    ticks: Option<PathBuf>,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 4)]
    threads: usize,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let book = rules::Book::load(&a.orders)?;
    match a.stage {
        Stage::Blind => blind::run(&book, &a.out),
        Stage::Read => read::run(&book, a),
    }
}
