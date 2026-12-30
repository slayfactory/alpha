//! `book new-days` (TK-1125, `kb/task/TK-1125/new-days-freeze.md`): the look at a stretch of days given as arguments. § 5 counts (`--stage
//! counts`, no $), then § 3's three words in their order, the owner's full set of every cell named and the rows of § 4 that need only the
//! stored lots. Lots, prices, the charge of an exit without a book and the deposit are `book recheck`'s. The one date built in is the
//! lock: days outside the seen ones are read only with `--opened`, the file `run.sh` writes after the owner's page passed.
//!
//! Owner: «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть»

use anyhow::{ensure, Context, Result};
use chrono::{Datelike, NaiveDate};

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::wickentry::book::meta::calm::blew;

/// § 3: a move of 4 % from 600 s to 1.5 s before the blow makes it a repeated one.
const MOVE_4: f64 = 4.0;
const REPEAT_FROM_MS: i64 = 600_000;
const REPEAT_TO_MS: i64 = 1_500;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the grids' run directories (`fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv`, `cells.tsv`)
    #[arg(long = "run", num_args = 1.., required = true)]
    pub runs: Vec<PathBuf>,
    #[arg(long)]
    pub walk: PathBuf,
    /// `days.tsv` of `blow-list`
    #[arg(long)]
    pub days: PathBuf,
    /// `sym <tab> day <tab> step` of the day before (`ctx-db/*/ticks.tsv`)
    #[arg(long, num_args = 1.., required = true)]
    pub ticks: Vec<PathBuf>,
    /// the answers of `book quotes` at 1 s before every blow of the base cell
    #[arg(long)]
    pub books: PathBuf,
    #[arg(long, default_value = crate::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// first and last day, UTC, `YYYY-MM-DD`
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the live cell
    #[arg(long, default_value_t = 1504)]
    pub cell: u32,
    /// `counts` (§ 5, no $) or `read`
    #[arg(long, value_parser = ["counts", "read"])]
    pub stage: String,
    /// the share of blows with the last print outside the vendor's best bid / ask on the seen days (`outside_share` of their counts)
    #[arg(long)]
    pub outside_seen: Option<f64>,
    /// run directories of a stored cell whose walked lots join the live cell's in the charge of an exit without a book (the stored
    /// reading of the seen days pooled the list's cell 504 there); left out on any other days
    #[arg(long, num_args = 1.., requires = "charge_walk")]
    pub charge_run: Vec<PathBuf>,
    #[arg(long, requires = "charge_cell")]
    pub charge_walk: Option<PathBuf>,
    #[arg(long, requires = "charge_run")]
    pub charge_cell: Option<u32>,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4000)]
    pub draws: usize,
    #[arg(long, default_value_t = 1)]
    pub seed: u64,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    /// the file `run.sh` writes after the owner's page passed: its one line is «<from> <to>»; needed outside the seen days
    #[arg(long)]
    pub opened: Option<PathBuf>,
    /// the words are printed as rows: every reading beside the one of § 2 (§ 4)
    #[arg(long)]
    pub rows: bool,
    /// one row a lot of the live cell, for `book warm-diff`
    #[arg(long)]
    pub dump_lots: Option<PathBuf>,
    /// `book warm --broken`: the blows whose book stands on a warm-up with a break of the update numbers
    #[arg(long)]
    pub broken: Option<PathBuf>,
}

/// The seen days: 1 October - 18 December 2026.
const SEEN: [(i32, u32, u32); 2] = [(2026, 10, 1), (2026, 12, 18)];

/// Refuses days outside the seen ones without the opening of the same two dates.
pub fn locked(from: NaiveDate, to: NaiveDate, opened: Option<&Path>) -> Result<()> {
    let [a, b] = SEEN.map(|(y, m, d)| NaiveDate::from_ymd_opt(y, m, d));
    if a.is_some_and(|a| from >= a) && b.is_some_and(|b| to <= b) {
        return Ok(());
    }
    let text = opened
        .map(std::fs::read_to_string)
        .transpose()
        .context("--opened")?;
    ensure!(
        text.is_some_and(|t| t.trim() == format!("{from} {to}")),
        "REFUSED: {from} .. {to} leaves the seen days and is not opened (--opened)"
    );
    Ok(())
}

/// § 3 word 3: whether the blow of `t0` is a repeated one - a move of 4 % from 600 s to 1.5 s before it (`t` ms, `p` e8).
pub fn repeated(t: &[i64], p: &[i64], t0: i64) -> bool {
    blew(t, p, t0 - REPEAT_FROM_MS, t0 - REPEAT_TO_MS, MOVE_4)
}

const FULL: &str = "cell\tset\tside\tusd\tlo\thi\tpct_of_500\treinvest_usd\treinvest_dd_pct\ttrades\tusd_trade\tr_trade\twon\tmean_win_usd\tmean_loss_usd\twin_loss\tprofit_factor\tlosses_over_wins\tdd\tdd_pct\tsharpe\tworst_usd\tloss_row\tmfe_pct_median\tmae_pct_median\tweeks_below_zero\tmonths_above_zero\tmonths";

#[cfg(test)]
#[path = "newdays_tests.rs"]
mod tests;
