//! The stored tables, each column taken by its name; no $ column is read. A stamp of a closed day is dropped and counted.

use super::super::super::rec::{in_days, is_open};
use super::Args;
use crate::markevent::DAY_MS;
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// A row of rule 1, fine step, open half.
#[derive(Clone, Debug)]
pub struct Stored {
    pub coin: String,
    pub s: i64,
    pub held: bool,
}

/// One blow of the live strategy, or one of its sends: when it was sent and which way the run goes.
#[derive(Clone, Debug)]
pub struct Send {
    pub coin: String,
    pub at: i64,
    pub way: f64,
}

/// One venue of a coin's index: its spot tape and weight.
#[derive(Clone, Debug)]
pub struct Venue {
    pub venue: String,
    pub symbol: String,
    pub weight: f64,
}

pub struct Inputs {
    pub stored: Vec<Stored>,
    pub blows: Vec<Send>,
    pub sends: Vec<Send>,
    /// blows and sends of closed days, not read
    pub shut: usize,
    pub venues: BTreeMap<String, Vec<Venue>>,
}

/// Whether the day of this stamp may be read.
pub fn open_stamp(s: i64) -> bool {
    let d = s.div_euclid(DAY_MS);
    in_days(d) && is_open(d)
}

/// A table with a header: the wanted columns of every line, in the order asked.
pub fn columns(text: &str, names: &[&str]) -> Result<Vec<Vec<String>>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .context("an empty table")?
        .split('\t')
        .collect();
    let mut at = Vec::with_capacity(names.len());
    for name in names {
        let Some(i) = head.iter().position(|h| h == name) else {
            bail!("no column {name}");
        };
        at.push(i);
    }
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            at.iter()
                .map(|&i| f.get(i).map(|x| (*x).to_string()).context("a short line"))
                .collect()
        })
        .collect()
}

fn table(path: &Path, names: &[&str]) -> Result<Vec<Vec<String>>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    columns(&text, names).with_context(|| path.display().to_string())
}

fn stored(path: &Path) -> Result<Vec<Stored>> {
    table(path, &["coin", "s", "held"])?
        .into_iter()
        .map(|f| {
            let s: i64 = f[1].parse()?;
            anyhow::ensure!(open_stamp(s), "a stored row of a closed day: {s}");
            Ok(Stored {
                coin: f[0].clone(),
                s,
                held: f[2] == "1",
            })
        })
        .collect()
}

/// The blows of the live strategy: one a (coin, side, blow), sent at its first order; the run goes from the reference to the extreme.
pub fn blows(rows: &[Vec<String>]) -> Result<(Vec<Send>, usize)> {
    let mut by: BTreeMap<(String, String, i64), (i64, f64)> = BTreeMap::new();
    for f in rows {
        let blow: i64 = f[2].parse()?;
        let order: i64 = f[3].parse()?;
        let way = (f[5].parse::<f64>()? - f[4].parse::<f64>()?).signum();
        let e = by
            .entry((f[0].clone(), f[1].clone(), blow))
            .or_insert((order, way));
        if order > 0 && (order < e.0 || e.0 <= 0) {
            e.0 = order;
        }
    }
    let all = by.len();
    let open: Vec<Send> = by
        .into_iter()
        .filter(|(k, (at, _))| *at > 0 && open_stamp(k.2) && open_stamp(*at))
        .map(|((coin, ..), (at, way))| Send { coin, at, way })
        .collect();
    let shut = all - open.len();
    Ok((open, shut))
}

/// The sends of the live strategy's lots of phase 0: one a (coin, side, arrival). `sd` 1 = we buy, against a fall.
pub fn sends(rows: &[Vec<String>]) -> Result<(Vec<Send>, usize)> {
    let mut by: BTreeSet<(String, i64, i64)> = BTreeSet::new();
    for f in rows.iter().filter(|f| f[0] == "0") {
        by.insert((f[1].clone(), f[3].parse()?, f[2].parse()?));
    }
    let all = by.len();
    let open: Vec<Send> = by
        .into_iter()
        .filter(|k| open_stamp(k.1))
        .map(|(coin, at, sd)| Send {
            coin,
            at,
            way: if sd > 0 { -1.0 } else { 1.0 },
        })
        .collect();
    let shut = all - open.len();
    Ok((open, shut))
}

/// The venues of each coin's index that have a spot tape; a futures venue is none.
fn venues(path: &Path) -> Result<BTreeMap<String, Vec<Venue>>> {
    let mut by: HashMap<(String, String), (String, f64)> = HashMap::new();
    for f in table(path, &["coin", "venue", "venue_symbol", "weight"])? {
        if f[1] == "-" || f[1].contains("fut") {
            continue;
        }
        let e = by
            .entry((f[0].clone(), f[1].clone()))
            .or_insert_with(|| (f[2].clone(), 0.0));
        e.1 += f[3].parse().unwrap_or(0.0);
    }
    let mut out: BTreeMap<String, Vec<Venue>> = BTreeMap::new();
    for ((coin, venue), (symbol, weight)) in by {
        out.entry(coin).or_default().push(Venue {
            venue,
            symbol,
            weight,
        });
    }
    for v in out.values_mut() {
        v.sort_by(|a, b| a.venue.cmp(&b.venue));
    }
    Ok(out)
}

pub fn read(a: &Args) -> Result<Inputs> {
    let orders = table(
        &a.orders,
        &[
            "coin",
            "sd",
            "t_blow_ms",
            "t_order_ms",
            "ref_price",
            "extreme",
        ],
    )?;
    let lots = table(&a.lots, &["phase", "coin", "sd", "t_arrive_ms"])?;
    let (blows, shut_blows) = blows(&orders)?;
    let (sends, shut_sends) = sends(&lots)?;
    Ok(Inputs {
        stored: stored(&a.rows)?,
        blows,
        sends,
        shut: shut_blows + shut_sends,
        venues: venues(&a.weights)?,
    })
}
