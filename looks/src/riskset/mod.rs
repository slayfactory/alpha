//! TK-1125 H-601 (`kb/task/TK-1125/risk-set.md`): three risk levers in one book - the order's life of 1 s (before the fill), the size by
//! the $ behind the extreme (on size) and a reduce-only take of 2.5 % on half of the lot (after the fill). Descriptive: no verdict word.
//! Owner: «я про новое. что снизит рисковую нагрузку».
//!
//! `--stage early` (TK-1125 H-617, `early-sign.md`): which sign is in time for the first part, counted per lot (`early.rs`).
//! `--stage read`: the eight on / off rows from the stored lots of the two books (`data.sh`: every contract, no deposit limit), the
//! books before the sends and the prints between each fill and its exit; the 500 $ rule is applied here. `--stage size-gate`: the size
//! rule alone on the lots its own page read (`behind.md`). `--stage site`: the four countings of all three levers for the page
//! (`--no-take`: of life and size alone). `--stage late`: live, LS and LST at another flight (`late.rs`).
//! `--stage row`: the row of § 4 of the frozen page (`new-days-freeze.md`, «Three risk levers in one book») on any stretch the lock
//! passes - live, LS and LST from the stored lots, or straight from the runs and walks of the launcher (`--runs ...`).

pub(crate) mod books;
mod early;
mod early_money;
#[cfg(test)]
mod early_tests;
mod exitwalk;
mod late;
pub(crate) mod lots;
pub(crate) mod money;
mod row;
#[cfg(test)]
mod row_tests;
mod site;
pub(crate) mod split;
#[cfg(test)]
mod split_tests;
#[cfg(test)]
mod tests;
pub(crate) mod walk;

use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::NaiveDate;

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    Read,
    SizeGate,
    Site,
    Late,
    Row,
    Split,
    Early,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, value_enum, default_value = "read")]
    pub stage: Stage,
    /// the base book: `lots.tsv` of `book flight --lots` and `runs/p*/blow-orders.tsv`
    #[arg(long, default_value = "/data/tk1125/risk-set/c3404")]
    pub base: PathBuf,
    /// the same of the 1 s life
    #[arg(long, default_value = "/data/tk1125/risk-set/c3405")]
    pub life: PathBuf,
    /// `site`: the 1 s life at leverage 2 (the run at `rd=1000`)
    #[arg(long)]
    pub life2: Option<PathBuf>,
    /// the stored base lots the gate compares with
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    pub stored: PathBuf,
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
    /// the book store; a missing hour is fetched into memory
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    pub store: PathBuf,
    /// first and last day of the fills read
    #[arg(long, default_value = "2026-10-01")]
    pub from: NaiveDate,
    #[arg(long, default_value = "2026-12-18")]
    pub to: NaiveDate,
    /// `size-gate`: the four run dirs of the re-check map, its mended walk and the day file; `row`: the runs of the base cell
    /// (with `--walk`, `--days`), in place of `--base`
    #[arg(long, num_args = 1..)]
    pub runs: Vec<PathBuf>,
    #[arg(long)]
    pub walk: Option<PathBuf>,
    #[arg(long)]
    pub days: Option<PathBuf>,
    /// `row`: the runs of the 1 s life and their walk, beside `--runs`
    #[arg(long, num_args = 1.., requires = "life_walk")]
    pub life_runs: Vec<PathBuf>,
    #[arg(long)]
    pub life_walk: Option<PathBuf>,
    /// `row`: the two cells on one clock
    #[arg(long, default_value_t = 3404)]
    pub base_cell: u32,
    #[arg(long, default_value_t = 3405)]
    pub life_cell: u32,
    /// `row`: an exit without a walked price is charged from the walked lots of this cell of `--runs` (`new-days-freeze.md` § 2a)
    #[arg(long, default_value_t = 1504)]
    pub charge_cell: u32,
    /// `early`: another run's walked lots that join the charge of an exit without a book, as a stored reading pooled them
    #[arg(long, requires = "pool_runs")]
    pub pool_walk: Option<PathBuf>,
    #[arg(long = "pool-run")]
    pub pool_runs: Vec<PathBuf>,
    #[arg(long, default_value_t = 504)]
    pub pool_cell: u32,
    /// `row`: a lot left out of both books, `COIN:ms of its fill` (one minute each side), and counted
    #[arg(long)]
    pub drop: Vec<String>,
    /// `split`: rows of one deposit where longs leave by one plan and shorts by another, `long|short`
    #[arg(long)]
    pub mix: Vec<String>,
    /// `split`: a row (by its name) whose market orders are also walked through the vendor's book; the hours are
    /// fetched
    #[arg(long)]
    pub walked: Vec<String>,
    /// `row`: the books of `--store` alone (the warm ones); nothing is fetched, a moment not covered stops the reading
    #[arg(long)]
    pub stored_only: bool,
    /// `row`: the file `run.sh` writes after the owner's page passed; needed outside the seen days
    #[arg(long)]
    pub opened: Option<PathBuf>,
    /// ms of the network of the runs read: the send is the arrival less it, the take stands twice it after the fill
    #[arg(long, default_value_t = lots::FLIGHT_MS)]
    pub flight_ms: i64,
    /// `site`: life and size alone (LS)
    #[arg(long)]
    pub no_take: bool,
    /// `site`: the fixed 500 $ deposit at leverage 1 alone - a stretch with no run at `rd=1000` and no `fills-cap.tsv` (no `--life2`)
    #[arg(long)]
    pub only_f1: bool,
    /// `early`: the signs that passed the count, by their names in `early-count.tsv`; with them the $ of their first parts
    #[arg(long = "sign")]
    pub signs: Vec<String>,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out).with_context(|| format!("create {}", a.out.display()))?;
    let said = match a.stage {
        Stage::Read => money::read(a)?,
        Stage::SizeGate => money::size_gate(a)?,
        Stage::Site => site::run(a)?,
        Stage::Row => row::read(a)?,
        Stage::Late => late::run(a)?,
        Stage::Split => split::run(a)?,
        Stage::Early => early::run(a)?,
    };
    print!("{said}");
    Ok(())
}
