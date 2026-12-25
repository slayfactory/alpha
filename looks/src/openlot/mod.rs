//! TK-1125 / H-572 (`kb/task/TK-1125/mark-open-lot.md`): the open lot and the mark - loss cuts and later exits over the stored lots of
//! the live cell, each against a control by the futures' own move. `make` writes the ways out as run directories and counts, blind;
//! the stored walk and reader price them (`tools/p42/tk1125/mark_open_lot.sh`); `read` sets them against live; `hand` draws lots.

mod hand;
pub mod make;
pub mod read;
pub mod rules;
pub mod signal;
mod third;

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use anyhow::Result;
use rules::{Cell, Signal, CELLS};

pub const LIVE_ID: u32 = 3404;

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Stage {
    Make,
    Read,
    Hand,
    Third,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    stage: Stage,
    /// the run directories of the live cell, one a grid (`make`)
    #[arg(long, num_args = 1..)]
    pub runs: Vec<PathBuf>,
    /// `lots.tsv` of the live cell at the fine step (`make`)
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    pub fine: PathBuf,
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    pub marks: PathBuf,
    #[arg(long, default_value = "/dev/shm/tk1125-mev-mark")]
    pub more: PathBuf,
    /// the sticks' starts (`third`)
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    sticks: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub ticks: PathBuf,
    /// the priced ways out, `ways/<name>/<fine|every>/` (`read`, `hand`)
    #[arg(long)]
    ways: Option<PathBuf>,
    /// `make` and `hand`: the directory of the ways; `read`: of the tables
    #[arg(long)]
    pub out: PathBuf,
    /// where `read` and `hand` write
    #[arg(long)]
    tables: Option<PathBuf>,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

/// The ways out: live, the six cells by the mark's rows, the same six by the futures' move (`c...`).
fn variants() -> Vec<(String, Option<(Cell, Signal)>)> {
    let mut v = vec![("live".to_string(), None)];
    v.extend(
        CELLS
            .iter()
            .map(|&c| (c.name().to_string(), Some((c, Signal::Mark)))),
    );
    v.extend(
        CELLS
            .iter()
            .map(|&c| (format!("c{}", c.name()), Some((c, Signal::Futures)))),
    );
    v
}

pub fn run(a: &Args) -> Result<()> {
    let ways = a.ways.clone().unwrap_or_else(|| a.out.clone());
    let tables = a.tables.clone().unwrap_or_else(|| a.out.clone());
    let said = match a.stage {
        Stage::Make => make::run(a)?,
        Stage::Read => read::run(&ways, &tables)?,
        Stage::Hand => hand::run(a, &ways, &tables)?,
        Stage::Third => third::run(&ways, &a.sticks, &a.ticks, &tables)?,
    };
    println!("{said}");
    Ok(())
}
