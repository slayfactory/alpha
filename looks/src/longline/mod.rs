//! TK-1125 H-610, H-611 (`kb/task/TK-1125/long-line.md`): long and short on their own coins, the long also outside the list on coins quiet
//! the day before, in one 500 $ deposit; the assembly with K, Z and the take of half. Stored lots, no engine run.
//! Owner: «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

pub(crate) mod deal;
mod real;
pub(crate) mod still;
mod tables;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

use crate::fastturn::load::{self, Cases, Source};
use crate::riskset::walk;
use crate::stepchange::{bars, steps};

#[derive(clap::Args)]
pub struct Args {
    /// a range of the honest look: `sn/`, `walk-news.tsv`, `list/`, `ctx-db/`
    #[arg(long)]
    pub dir: PathBuf,
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the books that cover the lots' exits
    #[arg(long)]
    pub store: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long, default_value = "/data/bars/m42")]
    pub bars: PathBuf,
    /// `usd lots fall` of live on the fine step, reproduced before any row
    #[arg(long, num_args = 3, required = true)]
    pub gate: Vec<f64>,
    #[arg(long)]
    pub out: PathBuf,
    /// an earlier range whose coarsenings are still remembered (its `list/`), and its last day
    #[arg(long, requires = "carry_to")]
    pub carry: Option<PathBuf>,
    #[arg(long)]
    pub carry_to: Option<NaiveDate>,
    #[arg(long, default_value_t = 2)]
    pub threads: usize,
    /// H-614, H-615 alone: the still line and the size by the 4-hour range, in place of the H-610 tables
    #[arg(long)]
    pub still: bool,
    /// the order's life of 1 s: `x/` runs and `walk-life.tsv` of the risk row (cell 3405)
    #[arg(long, requires = "life_store")]
    pub life: Option<PathBuf>,
    /// the books at the life's sends, for the size rule
    #[arg(long)]
    pub life_store: Option<PathBuf>,
    /// 8 ms as runs: `sn/` and `walk.tsv` (cell 3408)
    #[arg(long)]
    pub eight_run: Option<PathBuf>,
    /// 8 ms as stored lots (`lots.tsv`, `runs/`)
    #[arg(long, requires = "eight_ticks")]
    pub eight_lots: Option<PathBuf>,
    #[arg(long, num_args = 1..)]
    pub eight_ticks: Vec<PathBuf>,
    /// 19 - 25 December apart: the week book's stored lots and its `ticks.tsv`
    #[arg(long, requires = "week_ticks")]
    pub week: Option<PathBuf>,
    #[arg(long, num_args = 1..)]
    pub week_ticks: Vec<PathBuf>,
}

/// What the rules ask of a lot beside the lot itself; the same order as `Cases::lots`.
#[derive(Clone)]
pub struct Info {
    /// fine by each K, in the order of `deal::Memory`: at the blow, the evening before, and both with the earlier range's coarsenings
    pub k: [bool; 4],
    pub broken: bool,
    /// the day before: the highest minute close over the lowest less 1, and its $
    pub range: Option<f64>,
    pub vol: Option<f64>,
    /// ms from the first 5 % print to the bounce, and from the order's arrival to the fill
    pub delay: i64,
    pub wait: i64,
    pub blow_pct: f64,
    /// best and worst price of the lot's life, % of the entry
    pub mfe: f64,
    pub mae: f64,
    /// the net at the engine's exit price, a share of the size
    pub model: f64,
    /// BTC's return in the minute of the blow
    pub btc: Option<f64>,
    /// the range of the minute closes before the stick, by the windows of `still::WINDOWS`
    pub still: [Option<f64>; 5],
    /// the coin has no minute bar in the windows: its closes are the tick store's
    pub ticked: bool,
    /// the minutes with a close in the 240 before the stick's
    pub minutes: u32,
}

pub struct Study {
    pub cases: Cases,
    pub info: Vec<Info>,
}

/// Where a study's classes come from beside the lots themselves.
pub(crate) struct Ctx<'a> {
    pub dir: &'a Path,
    pub bars: &'a Path,
    pub tape: &'a Path,
    pub carry: Option<(&'a Path, NaiveDate)>,
    pub from: NaiveDate,
    pub threads: usize,
}

/// The classes of every lot: fine by each K, the day before, the windows before the stick. `floor` = the first day read.
pub(crate) fn study(mut cases: Cases, a: &Ctx<'_>, (floor, last): (i64, i64)) -> Result<Study> {
    let mut own = steps::own_days(&a.dir.join("list/days.tsv"))?;
    for days in own.values_mut() {
        days.retain(|&d, _| d >= still::floor());
    }
    let changes = steps::changes(&own, a.tape, last, a.threads)?;
    let lines = steps::lines(&own, &changes);
    // coin -> the step it had before the coarsening the earlier range ended under
    let mut carried: HashMap<String, i64> = HashMap::new();
    if let Some((dir, to)) = a.carry {
        ensure!(to < a.from, "the carried range ends before this one");
        let old = steps::own_days(&dir.join("list/days.tsv"))?;
        let end = to.signed_duration_since(NaiveDate::default()).num_days();
        let changes = steps::changes(&old, a.tape, end, a.threads)?;
        for (coin, line) in steps::lines(&old, &changes) {
            let (kept, now) = (line.kept(i64::MAX), line.at(i64::MAX));
            if kept != now && lines.get(&coin).is_some_and(|l| l.first == now) {
                carried.insert(coin, kept);
            }
        }
        println!("carried: {} coins", carried.len());
    }
    let mut days: HashMap<&str, HashMap<i64, bars::Day>> = HashMap::new();
    for lot in &cases.lots {
        if !days.contains_key(lot.coin.as_str()) {
            let read = bars::days(a.bars, &lot.coin, floor, last)?;
            days.insert(&lot.coin, read);
        }
    }
    let btc = bars::minutes(a.bars, "BTCUSDT", floor, last)?;
    let mut info = Vec::with_capacity(cases.lots.len());
    for (lot, m) in cases.lots.iter().zip(&cases.meta) {
        let day = m.t_blow.div_euclid(DAY_MS);
        let line = lines
            .get(&lot.coin)
            .with_context(|| format!("{}: no day", lot.coin))?;
        let minute = usize::try_from(m.t_blow.rem_euclid(DAY_MS) / 60_000)?;
        let at_blow = steps::fine(line.kept(m.t_blow), lot.p_in);
        let (eve, last_known) = own
            .get(&lot.coin)
            .map_or((0, 0), |d| steps::evening(d, day));
        let eve = steps::fine(eve, lot.p_in);
        // an earlier range's step counts while this range has not changed the coin's step
        let old = carried
            .get(&lot.coin)
            .is_some_and(|&k| steps::fine(k, lot.p_in));
        let blow_old = old && line.at(m.t_blow) == line.first;
        let eve_old = old && last_known == line.first;
        info.push(Info {
            k: [at_blow, eve, at_blow || blow_old, eve || eve_old],
            broken: m.broken,
            range: days
                .get(lot.coin.as_str())
                .and_then(|d| d.get(&(day - 1)))
                .map(|d| d.closes),
            vol: m.vol,
            delay: m.delay,
            wait: m.wait,
            blow_pct: m.blow_pct,
            mfe: m.mfe,
            mae: m.mae,
            model: m.tape / lot.size,
            btc: btc.get(&day).and_then(|d| d.get(minute)).copied(),
            still: [None; 5],
            ticked: false,
            minutes: 0,
        });
    }
    drop(days);
    cases.said.clear();
    let mut study = Study { cases, info };
    let blows: Vec<i64> = study.cases.meta.iter().map(|m| m.t_blow).collect();
    for (info, s) in study.info.iter_mut().zip(still::windows(
        &study.cases.lots,
        &blows,
        a.bars,
        a.tape,
        floor,
    )?) {
        (info.still, info.ticked, info.minutes) = s;
    }
    Ok(study)
}

/// The loader of the fast turn's cases, asked for nothing but the lots.
pub(crate) fn loader(a: &Args) -> crate::fastturn::Args {
    crate::fastturn::Args {
        dir: a.dir.clone(),
        from: a.from,
        to: a.to,
        flight_dir: None,
        flight_gate: Vec::new(),
        store: a.store.clone(),
        tape: a.tape.clone(),
        charge_run: Vec::new(),
        charge_walk: None,
        charge_cell: None,
        gate: Vec::new(),
        threads: a.threads,
        draws: 0,
        out: a.out.clone(),
        push: false,
        borders: None,
        rule: false,
        saw: false,
        saw_seen: None,
        slip_gaps: None,
        slip: None,
        slip_borders: None,
        stood_fills: None,
        stood: None,
    }
}

pub fn run(a: &Args) -> Result<()> {
    ensure!(
        crate::fastturn::allowed(a.from, a.to) && a.from < a.to,
        "days outside the study"
    );
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;
    let (first, last) = (load::day_of(a.from), load::day_of(a.to));
    let loader = loader(a);
    let mut cases = load::read(
        &loader,
        &Source {
            runs: load::runs_of(&a.dir),
            walk: a.dir.join("walk-news.tsv"),
            cell: load::CELL,
            flight: 4,
            books: None,
        },
    )?;
    walk::prints(&mut cases.lots, &a.tape, last + 1, a.threads)?;

    // nothing before 1 February 2026 is read: January is closed
    let floor = (first - 1).max(still::floor());
    let study = study(
        cases,
        &Ctx {
            dir: &a.dir,
            bars: &a.bars,
            tape: &a.tape,
            carry: a.carry.as_deref().zip(a.carry_to),
            from: a.from,
            threads: a.threads,
        },
        (floor, last),
    )?;
    if a.still {
        return still::run(&study, a, floor);
    }
    tables::write(&study, a)
}
