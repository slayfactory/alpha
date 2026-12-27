//! TK-1125 H-606 (`kb/task/TK-1125/step-change.md`): the price step the exchange changed. Stored lots and stored ticks, no engine run.
//! Owner: «проверь не менялся ли он внутри наших монет или у тех кого отсеяли».

pub(crate) mod bars;
mod moment;
pub(crate) mod stats;
pub(crate) mod steps;
mod tables;

use std::collections::HashMap;
use std::path::PathBuf;

use alpha::wickentry::book::{load_charged, locked, tsv, Lot, Pool};
use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

/// The live lot's cell and the cell whose walked lots say what an exit without a book is charged.
const CELL: u32 = 3404;
const CHARGE: u32 = 1504;
/// The lot of 5 June whose exit the book cannot price (`new-days-result.md`): shown apart.
const BABY: (&str, i8, i64) = ("BABYUSDT", -1, 1_780_651_800_000);
const GMT4: i64 = 4 * 3_600_000;

#[derive(clap::Args)]
pub struct Args {
    /// a range of the honest look: `sn/`, `walk-news.tsv`, `list/`, `ctx-db/`
    #[arg(long)]
    pub dir: PathBuf,
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the file the launcher writes after the owner's page passed; needed outside the seen days
    #[arg(long)]
    pub opened: Option<PathBuf>,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long, default_value = "/data/bars/m42")]
    pub bars: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 2)]
    pub threads: usize,
}

/// A live lot of the range and everything the tables ask of it.
pub struct Item<'a> {
    pub l: &'a Lot,
    pub usd: f64,
    /// fine as stored (the day before's step), with the step in force at the blow, and by K
    pub stored: bool,
    pub in_force: bool,
    pub kept: bool,
    pub range: Option<f64>,
    pub listing_day: bool,
    pub baby: bool,
}

pub struct Range<'a> {
    pub first: i64,
    pub last: i64,
    pub items: Vec<Item<'a>>,
    pub changes: &'a [steps::Change],
    pub lines: HashMap<String, steps::Line<'a>>,
    pub bars: HashMap<String, HashMap<i64, bars::Day>>,
}

pub fn month(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t + GMT4)
        .map_or_else(String::new, |d| d.format("%Y-%m").to_string())
}

pub fn date(day: i64) -> String {
    chrono::DateTime::from_timestamp_millis(day * DAY_MS)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d").to_string())
}

fn listings(path: &std::path::Path) -> Result<HashMap<String, i64>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "listing_first_ms"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, ms] = tsv::fields(&line, &at)?;
        let ms: i64 = tsv::parse(ms)?;
        if ms > 0 {
            out.insert(sym.to_string(), ms.div_euclid(DAY_MS));
        }
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    locked(a.from, a.to, a.opened.as_deref())?;
    let day_of = |d: NaiveDate| d.signed_duration_since(NaiveDate::default()).num_days();
    let (first, last) = (day_of(a.from), day_of(a.to));
    ensure!(first <= last, "no day");
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;

    let own = steps::own_days(&a.dir.join("list/days.tsv"))?;
    let changes = steps::changes(&own, &a.tape, last, a.threads)?;
    let lines = steps::lines(&own, &changes);
    let study = steps::study(&a.dir.join("ctx-db"))?;
    let listed = listings(&a.dir.join("list/coins.tsv"))?;

    let runs: Vec<PathBuf> = ["0", "500", "250", "750"]
        .iter()
        .map(|p| a.dir.join(format!("sn/p{p}")))
        .collect();
    let walk = a.dir.join("walk-news.tsv");
    let pool = Pool {
        runs: runs.clone(),
        walk: walk.clone(),
        cell: CHARGE,
    };
    let all = load_charged(&runs, &walk, &a.dir.join("list/days.tsv"), Some(&pool))?;
    let live: Vec<&Lot> = all
        .iter()
        .filter(|l| l.cell == CELL && (first..=last).contains(&l.t_in.div_euclid(DAY_MS)))
        .collect();
    ensure!(!live.is_empty(), "no lot of cell {CELL}");

    let mut bars = HashMap::new();
    for coin in own.keys() {
        bars.insert(coin.clone(), bars::days(&a.bars, coin, first - 1, last)?);
    }
    let mut items = Vec::with_capacity(live.len());
    for l in live {
        let day = l.t_blow.div_euclid(DAY_MS);
        let line = lines
            .get(&l.coin)
            .with_context(|| format!("{}: no day", l.coin))?;
        items.push(Item {
            l,
            usd: l.own_bps * l.size * 1e-4,
            stored: study
                .get(&(l.coin.clone(), day))
                .is_some_and(|&s| s > 0.0 && s / l.p_in < 0.000_1),
            in_force: steps::fine(line.at(l.t_blow), l.p_in),
            kept: steps::fine(line.kept(l.t_blow), l.p_in),
            range: bars
                .get(&l.coin)
                .and_then(|d: &HashMap<i64, bars::Day>| d.get(&(day - 1)))
                .map(|d| d.range),
            listing_day: listed.get(&l.coin) == Some(&day),
            baby: l.coin == BABY.0 && l.sd == BABY.1 && (l.t_in - BABY.2).abs() < 2_000,
        });
    }
    let range = Range {
        first,
        last,
        items,
        changes: &changes,
        lines,
        bars,
    };
    tables::write(&range, &a.out)
}
