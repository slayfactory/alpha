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
mod touch;

use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::{ensure, Context, Result};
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
    /// the run directories of the four grids (the one-clock copies, or the engine's own runs for `--stage hand`)
    #[arg(long, num_args = 1.., required = true)]
    pub runs: Vec<PathBuf>,
    /// their walked lots
    #[arg(long, required_if_eq("stage", "tables"))]
    pub walk: Option<PathBuf>,
    /// the cells: `id:bounce:offset`; the live one is 3404
    #[arg(long, num_args = 1.., required_if_eq("stage", "tables"))]
    pub cell: Vec<String>,
    /// the seen days only: the runs whose walked lots join the charge of an exit without a book
    #[arg(long, num_args = 1.., requires = "charge_walk")]
    pub charge_run: Vec<PathBuf>,
    #[arg(long, requires = "charge_cell")]
    pub charge_walk: Option<PathBuf>,
    #[arg(long, requires = "charge_run")]
    pub charge_cell: Option<u32>,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// the live row: $, lots a grid, fall; the reading stops if it is not reproduced
    #[arg(long, num_args = 3, required_if_eq("stage", "tables"))]
    pub gate: Vec<f64>,
    /// a row of two settings, one for each side: `long=ROW,short=ROW`
    #[arg(long)]
    pub mix: Vec<String>,
    /// stage `touch`: the cell of live's own orders in `blow-orders.tsv` (1504 in an engine's run, 3404 in a one-clock copy)
    #[arg(long, default_value_t = 1504)]
    pub order_cell: u32,
    /// stage `touch`: a book store with the touched arrivals warmed; without it only the touches and their tape are listed
    #[arg(long)]
    pub books: Option<PathBuf>,
    /// stage `touch`: the near limit's cell among `--cell` (its lots give a touch fill its exit; needs `--walk`)
    #[arg(long, requires = "walk")]
    pub near: Option<u32>,
    /// stage `quote`: the run's flight, ms (the same in and out)
    #[arg(long, default_value_t = 4)]
    pub flight: i64,
    /// stage `crossed`, `cell:ms`: of that cell only the sends a print goes beyond within so many ms of the arrival are judged
    /// (H-633's order lives 20 ms: no other send of it can give a lot), and only their books are warmed
    #[arg(long, num_args = 1..)]
    pub sends_within: Vec<String>,
    /// `tables`, `hand`, `touch`, `quote`, `crossed` or `refused`
    #[arg(long, default_value = "tables")]
    pub stage: String,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    #[arg(long, default_value_t = 4000)]
    pub draws: usize,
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
    [((2, 1), (7, 31)), ((8, 1), (9, 30)), ((10, 1), (12, 29))]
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
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let cells = load::cells(&a.cell)?;
    if a.stage == "hand" {
        return save("hand.txt", &near::hand(a, &cells)?);
    }
    if a.stage == "touch" {
        return touch::run(a, &cells);
    }
    if a.stage == "refused" {
        return quote::refused_by_hand(a, &cells);
    }
    if a.stage == "crossed" {
        return quote::crossed_list(a, &cells);
    }
    if a.stage == "quote" {
        return quote::run(a, &cells);
    }
    ensure!(
        a.stage == "tables",
        "stage: tables | hand | touch | quote | crossed | refused"
    );
    let book = load::read(a, &cells)?;
    let [usd, lots, fall] = a.gate.as_slice() else {
        anyhow::bail!("--gate takes $, lots, fall");
    };
    let live = rows::live_fine(&book);
    let mut gate = book.said.clone();
    let _ = writeln!(
        gate,
        "gate\tusd {:.3}\tlots {:.2}\tfall {:.3}\texpected {usd} {lots} {fall}",
        live.usd, live.trades, live.fall
    );
    print!("{gate}");
    ensure!(
        (live.usd - usd).abs() < 0.06
            && (live.trades - lots).abs() < 0.001
            && (live.fall - fall).abs() < 0.06,
        "the live row is not reproduced"
    );
    save("gate.txt", &gate)?;
    let (rows, surface) = rows::tables(&book, a)?;
    save("rows.tsv", &rows)?;
    save("surface.tsv", &surface)?;
    save("near.tsv", &near::near(a, &book)?)?;
    Ok(())
}
