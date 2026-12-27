//! TK-1125 H-618 (`kb/task/TK-1125/build-or-leave.md`): a stick that builds and a stick that leaves. Every stick of 5 % and more of
//! the stored blow lists, read on minute bars, the daily open-interest files and the funding rows; the stored lots of the live cell
//! read by the same marks. The marks, the tables and the reading rule stand on the page. No engine run.
//! Owner: «когда лонг пробивает это с большей вероятностью набор» · «когда шорт пробивает с большей вероятностью выход».

mod data;
mod funding;
mod lots;
mod marks;
mod stats;
mod tables;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use alpha::wickentry::tape::DAY_MS;
use anyhow::{Context, Result};
use chrono::NaiveDate;

#[derive(clap::Args)]
pub struct Args {
    /// 1 February - 31 July: the blow list (`blows.tsv`), the ticks by month, the range of the stored lots
    #[arg(long)]
    pub feb_list: PathBuf,
    #[arg(long)]
    pub feb_ticks: PathBuf,
    #[arg(long)]
    pub feb_lots: PathBuf,
    /// 1 October - 25 December, the same three
    #[arg(long)]
    pub oct_list: PathBuf,
    #[arg(long)]
    pub oct_ticks: PathBuf,
    #[arg(long)]
    pub oct_lots: PathBuf,
    /// directories of the daily metrics files
    #[arg(long, num_args = 1.., required = true)]
    pub metrics: Vec<PathBuf>,
    /// `<SYM>.json` of the index constituents
    #[arg(long)]
    pub spot: PathBuf,
    /// directories of the monthly public funding files
    #[arg(long, num_args = 1.., required = true)]
    pub funds: Vec<PathBuf>,
    /// today's `fundingInfo.json`
    #[arg(long)]
    pub caps: PathBuf,
    #[arg(long, default_value = "/data/bars/m42")]
    pub bars: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long, default_value_t = 2)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
    /// list the metrics files the directories lack and stop: no number is read
    #[arg(long)]
    pub need: bool,
}

/// One seen range: the days read at all (`floor ..= last`), and the first day whose sticks count.
pub struct Span {
    pub name: &'static str,
    pub floor: i64,
    pub first: i64,
    pub last: i64,
    pub list: PathBuf,
    pub ticks: PathBuf,
    pub lots: PathBuf,
    /// the last day of the stored lots
    pub lots_last: i64,
}

fn day(m: u32, d: u32) -> Result<i64> {
    let at = NaiveDate::from_ymd_opt(2026, m, d).context("a day")?;
    Ok(at.signed_duration_since(NaiveDate::default()).num_days())
}

fn spans(a: &Args) -> Result<[Span; 2]> {
    Ok([
        Span {
            name: "feb-jul",
            floor: day(2, 1)?,
            first: day(2, 2)?,
            last: day(7, 31)?,
            list: a.feb_list.clone(),
            ticks: a.feb_ticks.clone(),
            lots: a.feb_lots.clone(),
            lots_last: day(7, 31)?,
        },
        Span {
            name: "oct-dec",
            floor: day(10, 1)?,
            first: day(10, 2)?,
            last: day(12, 25)?,
            list: a.oct_list.clone(),
            ticks: a.oct_ticks.clone(),
            lots: a.oct_lots.clone(),
            lots_last: day(12, 18)?,
        },
    ])
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;
    let spot = data::spot(&a.spot)?;
    let caps = data::caps(&a.caps)?;
    let mut books = Vec::new();
    let mut all = marks::Study::default();
    let mut need: BTreeSet<(String, i64)> = BTreeSet::new();
    for (k, span) in spans(a)?.iter().enumerate() {
        let blows = data::blows(&span.list, span.first * DAY_MS, (span.last + 1) * DAY_MS)?;
        let (lots, cases) = lots::read(a, span)?;
        books.push(cases);
        let ticks = data::ticks(&span.ticks)?;
        let mut coins: BTreeMap<String, marks::Coin> = BTreeMap::new();
        for b in blows {
            coins.entry(b.sym.clone()).or_default().blows.push(b);
        }
        for l in lots {
            coins.entry(l.sym.clone()).or_default().lots.push(l);
        }
        coins.remove("LYNUSDT");
        let mut part = marks::read(a, span, k, coins, &ticks, &spot, &caps)?;
        // coin-days are numbered over both ranges
        let before = all.days.len();
        for d in &mut part.days {
            d.day += before;
        }
        need.extend(part.need.iter().cloned());
        all.add(part);
        println!("{}: done", span.name);
    }
    if a.need {
        let mut text = String::from("sym\tday\n");
        for (sym, d) in &need {
            text.push_str(sym);
            text.push('\t');
            text.push_str(&alpha::breakout::feat::pdcompat::date_str(*d));
            text.push('\n');
        }
        std::fs::write(a.out.join("need.tsv"), text)?;
        println!(
            "metrics files to fetch: {}; sticks {}, lots {}",
            need.len(),
            all.sticks.len(),
            all.lots.len()
        );
        return Ok(());
    }
    tables::write(&all, &books, &a.out)
}
