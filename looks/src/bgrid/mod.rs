//! TK-1125 H-607 / H-608 (`kb/task/TK-1125/bounce-grid.md`): the engine's cells of a smaller and a larger bounce and of a limit
//! short of or beyond the extreme, summed into grids on one 500 $ deposit (`rows.rs`), the live orders that the price turned just
//! before (`near.rs`), and two blows of the prints by hand (`near.rs`). Stored runs and walk only.
//!
//! Owner: «поэкспериментируй с вот этими 2 процентами» · «раскидывать сетку маленькую например 03-05-07 со входом заранее» ·
//! «мы ищем взлом а не опровержение предыдущей версии»

mod load;
mod near;
pub(crate) mod quote;
pub(crate) mod rows;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use anyhow::{ensure, Result};
use chrono::NaiveDate;

#[derive(clap::Args)]
pub struct Args {
    /// the directory of a range of the new-days launcher: `list/days.tsv`, `ctx-db/`
    #[arg(long)]
    pub dir: PathBuf,
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the run directories of the four grids (the one-clock copies)
    #[arg(long, num_args = 1.., required = true)]
    pub runs: Vec<PathBuf>,
    /// the cells: `id:bounce:offset`; the live one is 3404
    #[arg(long, num_args = 1..)]
    pub cell: Vec<String>,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// the book store with the arrivals of `moments.tsv` warmed; without it only the moments are written
    #[arg(long)]
    pub books: Option<PathBuf>,
    /// stage `crossed`, `cell:ms`: of that cell only the sends a print goes beyond within so many ms of the arrival are judged
    /// (H-633's order lives 20 ms: no other send of it can give a lot), and only their books are warmed
    #[arg(long, num_args = 1..)]
    pub sends_within: Vec<String>,
    /// `crossed`, the one stage left (it must be given)
    #[arg(long)]
    pub stage: String,
    #[arg(long)]
    pub out: PathBuf,
}

/// A day the study may read: 1 February - 31 July and 1 October - 29 December 2026 (19 - 25 open by В-380,
/// 26 - 28 by В-399, 29 by В-400, August and September by В-389 and В-402).
fn allowed(from: NaiveDate, to: NaiveDate) -> bool {
    if crate::fastturn::opened(from, to, alpha::wickentry::tape::first_readable_day()) {
        return true;
    }
    let day = |m, d| NaiveDate::from_ymd_opt(2026, m, d);
    [((2, 1), (7, 31)), ((8, 1), (9, 30)), ((10, 1), (12, 30))]
        .iter()
        .any(|&((m0, d0), (m1, d1))| {
            day(m0, d0).is_some_and(|a| from >= a) && day(m1, d1).is_some_and(|b| to <= b)
        })
}

pub fn run(a: &Args) -> Result<()> {
    ensure!(
        allowed(a.from, a.to) && a.from < a.to,
        "days outside the study"
    );
    std::fs::create_dir_all(&a.out)?;
    let cells = load::cells(&a.cell)?;
    ensure!(a.stage == "crossed", "stage: crossed");
    quote::crossed_list(a, &cells)
}
