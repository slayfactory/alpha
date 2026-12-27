//! The lots of every cell, priced as the honest look prices them, and the orders of the cells.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::{load_on_base, tsv, Pool};
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

use super::Args;

pub const DAY_MS: i64 = 86_400_000;
/// The live rule on one clock.
pub const LIVE: u32 = 3404;
/// The cell whose walked lots charge an exit without a book.
const CHARGE: u32 = 1504;
const DROPPED: &str = "LYNUSDT";
/// The share of the price under which a price step is fine.
const FINE: f64 = 0.000_1;
/// The one lot the warm book prices at 68 times its fill (`new-days-result.md`): a short of 5 June, out of every row.
const BROKEN: (&str, i64, i64) = ("BABYUSDT", 1_780_651_800_000, 1_780_651_802_000);

/// A cell: its bounce and its offset beyond the extreme, % (under zero short of it).
#[derive(Clone, Copy)]
pub struct Cell {
    pub id: u32,
    pub bounce: f64,
    pub off: f64,
}

pub fn cells(spec: &[String]) -> Result<Vec<Cell>> {
    let mut out = vec![Cell {
        id: LIVE,
        bounce: 2.0,
        off: 0.0,
    }];
    for s in spec {
        let mut f = s.split(':');
        let (Some(id), Some(bounce), Some(off)) = (f.next(), f.next(), f.next()) else {
            anyhow::bail!("--cell takes id:bounce:offset, not {s}");
        };
        out.push(Cell {
            id: id.parse()?,
            bounce: bounce.parse()?,
            off: off.parse()?,
        });
    }
    Ok(out)
}

/// One lot of a cell.
#[derive(Clone)]
pub struct Part {
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    /// the blow: with the grid, the coin and the side, the position it is a part of
    pub t_blow: i64,
    pub t_order: i64,
    pub t_in: i64,
    pub t_out: i64,
    pub p_in: f64,
    pub size: f64,
    pub net: f64,
    pub fine: bool,
    /// the price step of the day
    pub step: f64,
}

pub struct Book {
    pub cells: Vec<Cell>,
    pub lots: HashMap<u32, Vec<Part>>,
    pub first: i64,
    pub days: usize,
    pub steps: HashMap<(String, i64), f64>,
    pub said: String,
}

pub fn day_of(d: NaiveDate) -> i64 {
    d.signed_duration_since(NaiveDate::default()).num_days()
}

/// The price steps by (coin, day), from the range's contexts.
pub fn ticks(dir: &Path) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for month in std::fs::read_dir(dir.join("ctx-db"))? {
        let path = month?.path().join("ticks.tsv");
        if !path.exists() {
            continue;
        }
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            if let (Some(coin), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                out.insert((coin.to_string(), tsv::parse(day)?), tsv::parse(step)?);
            }
        }
    }
    Ok(out)
}

/// Whether the step is fine at `price`: the blow's own day of the tick file, none = not fine.
pub fn fine(steps: &HashMap<(String, i64), f64>, coin: &str, t_blow: i64, price: f64) -> bool {
    steps
        .get(&(coin.to_string(), t_blow.div_euclid(DAY_MS)))
        .is_some_and(|s| s / price < FINE)
}

pub fn read(a: &Args, cells: &[Cell]) -> Result<Book> {
    let (first, last) = (day_of(a.from), day_of(a.to));
    let pool = match (&a.charge_walk, a.charge_cell) {
        (Some(walk), Some(cell)) => Some(Pool {
            runs: a.charge_run.clone(),
            walk: walk.clone(),
            cell,
        }),
        _ => None,
    };
    let walk = a.walk.as_ref().context("--walk")?;
    let all = load_on_base(
        &a.runs,
        walk,
        &a.dir.join("list/days.tsv"),
        CHARGE,
        pool.as_ref(),
    )?;
    let steps = ticks(&a.dir)?;
    let mut lots: HashMap<u32, Vec<Part>> = cells.iter().map(|c| (c.id, Vec::new())).collect();
    let mut broken: BTreeMap<u32, usize> = BTreeMap::new();
    // lots whose coin has no price step for the day or the one before: a millionth of the price stands for it
    let mut stepless: BTreeMap<u32, usize> = BTreeMap::new();
    for l in all {
        let d = l.t_in.div_euclid(DAY_MS);
        let Some(list) = lots.get_mut(&l.cell) else {
            continue;
        };
        if l.coin == DROPPED || d < first || d > last {
            continue;
        }
        if l.coin == BROKEN.0 && l.sd < 0 && l.t_in >= BROKEN.1 && l.t_in < BROKEN.2 {
            *broken.entry(l.cell).or_default() += 1;
            continue;
        }
        let day = l.t_blow.div_euclid(DAY_MS);
        let step = steps
            .get(&(l.coin.clone(), day))
            .or_else(|| steps.get(&(l.coin.clone(), day - 1)))
            .copied()
            .unwrap_or_else(|| {
                *stepless.entry(l.cell).or_default() += 1;
                l.p_in * 1e-6
            });
        list.push(Part {
            grid: l.phase,
            fine: fine(&steps, &l.coin, l.t_blow, l.p_in),
            coin: l.coin,
            sd: l.sd,
            t_blow: l.t_blow,
            t_order: l.t_order,
            t_in: l.t_in,
            t_out: l.t_out,
            p_in: l.p_in,
            size: l.size,
            net: l.own_bps * 1e-4,
            step,
        });
    }
    let mut said = String::new();
    for c in cells {
        let n = lots.get(&c.id).map_or(0, Vec::len);
        ensure!(n > 0, "no lot of cell {}", c.id);
        let _ = writeln!(
            said,
            "cell\t{}\tbounce {}\toffset {}\tlots {n}\tbroken_out {}\tno_price_step {}",
            c.id,
            c.bounce,
            c.off,
            broken.get(&c.id).copied().unwrap_or(0),
            stepless.get(&c.id).copied().unwrap_or(0)
        );
    }
    Ok(Book {
        cells: cells.to_vec(),
        lots,
        first,
        days: usize::try_from(last - first + 1)?,
        steps,
        said,
    })
}
