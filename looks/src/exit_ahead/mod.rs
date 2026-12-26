//! TK-1125 H-581: can the losing lots of the live stick strategy be cut by an exit that already stands when the entry fills. Seen days
//! only (1.10 - 18.12.2026): a candidate, never a proof. Owner: «так давай заново. мы щас ищем взлом для вот этой стратегии где купить
//! в конце палки так чтобы ебало себе не сломать если что».
//!
//! Stages: `orders` (every entry order of the live cell, filled or not, beside its lot), `days` (the coin-days the raw-trade check
//! needs), `cut` (the raw trades of one coin-day inside those orders' windows, from stdin), `run` (the rows), `show` (lots print by
//! print).

pub(crate) mod orders;
mod prints;
mod show;
mod sim;
mod tables;

use std::path::PathBuf;

use anyhow::Result;

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Stage {
    Orders,
    Days,
    Cut,
    Run,
    Show,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub stage: Stage,
    /// the directory of `p0` .. `p750`, the live cell's stored dump
    #[arg(long, default_value = "/data/tk1125/exit-ahead/in/x1")]
    pub runs: PathBuf,
    /// `lots.tsv` of the live strategy
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    pub lots: PathBuf,
    /// the price steps: `coin <tab> day <tab> step`
    #[arg(
        long,
        num_args = 1..,
        default_values = [
            "/data/tk1125/blow-elsewhere/ctx/2026-10/ticks.tsv",
            "/data/tk1125/blow-elsewhere/ctx/2026-11/ticks.tsv",
            "/data/tk1125/blow-elsewhere/ctx/2026-12/ticks.tsv",
        ]
    )]
    pub ticks: Vec<PathBuf>,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// the cut raw trades; given = the prints come from here, not from the tick store
    #[arg(long)]
    pub raw: Option<PathBuf>,
    #[arg(long, default_value = "/data/tk1125/exit-ahead/out")]
    pub out: PathBuf,
    /// `cut`: the coin of the CSV on stdin
    #[arg(long)]
    pub coin: Option<String>,
    /// `cut`: its UTC day since 1970
    #[arg(long)]
    pub day: Option<i64>,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let said = match a.stage {
        Stage::Orders => orders::make(a)?,
        Stage::Days => prints::days(a)?,
        Stage::Cut => prints::cut(a)?,
        Stage::Run => tables::run(a)?,
        Stage::Show => show::run(a)?,
    };
    print!("{said}");
    Ok(())
}
