//! The stored tables beside the run: the verifier's price per row, the critic's row signs and spot tapes, the index's weights and the
//! thirteen sticks. No row of a closed day is taken.

use super::open_only;
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub type Key = (String, i64);

pub struct Paths {
    /// the verifier's `raw.tsv` (`R` lines: every row x stop x way out, every reading)
    pub theirs: PathBuf,
    /// the critic's `sign.tsv`
    pub signs: PathBuf,
    /// the critic's `spot.tsv`
    pub spot: PathBuf,
    /// `mark-spot/sources.tsv`: the venues' weights in the index
    pub weights: PathBuf,
}

#[derive(Clone, Copy)]
pub struct Sign {
    pub f60: f64,
    pub irow: f64,
}

pub struct Inputs {
    /// `(stop, row)`: the verifier's $ with the limit moved with the entry, first book after the arrival
    pub theirs: HashMap<(usize, Key), f64>,
    pub signs: HashMap<Key, Sign>,
    /// the spot's own way over 60 s by the send, %, weighted by the venues in the index
    pub spot: HashMap<Key, f64>,
}

/// The verifier's next-wall record, § 2: the 13 sticks still within 2 % of the wall at a held row (`next-wall-verify/e.txt`).
pub const STICKS: [Key13; 13] = [
    ("AGTUSDT", 1_790_996_013_099),
    ("NMRUSDT", 1_791_286_588_100),
    ("RSRUSDT", 1_791_780_852_099),
    ("GTCUSDT", 1_791_799_203_099),
    ("CTUSDT", 1_792_395_603_099),
    ("BMTUSDT", 1_792_809_304_099),
    ("NILUSDT", 1_793_086_205_099),
    ("HAEDALUSDT", 1_795_748_457_099),
    ("SAPIENUSDT", 1_796_628_605_101),
    ("HEIUSDT", 1_796_803_579_099),
    ("IOTXUSDT", 1_796_816_404_099),
    ("LUMIAUSDT", 1_797_434_237_099),
    ("NOTUSDT", 1_797_474_611_100),
];
pub type Key13 = (&'static str, i64);

pub fn stick_days() -> HashSet<(String, i64)> {
    STICKS
        .iter()
        .map(|&(c, t)| (c.to_string(), t.div_euclid(crate::markevent::DAY_MS)))
        .collect()
}

/// A table with a header: its columns by name.
struct Table {
    head: Vec<String>,
    lines: Vec<Vec<String>>,
}

impl Table {
    fn read(path: &Path) -> Result<Table> {
        let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
        let mut lines = text.lines();
        let split = |l: &str| l.split('\t').map(str::to_string).collect::<Vec<_>>();
        let head = split(lines.next().context("an empty table")?);
        Ok(Table {
            head,
            lines: lines.map(split).collect(),
        })
    }

    fn col(&self, name: &str) -> Result<usize> {
        self.head
            .iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))
    }
}

fn get(line: &[String], at: usize) -> Result<&str> {
    line.get(at).map(String::as_str).context("a short line")
}

fn number(line: &[String], at: usize) -> Result<f64> {
    Ok(get(line, at)?.parse()?)
}

/// The columns of an `R` line: stop 6th, size 8th, the reading «first book after + 0, limit moved» 19th.
const R_COIN: usize = 1;
const R_STAMP: usize = 2;
const R_STOP: usize = 4;
const R_OUT: usize = 5;
const R_USD: usize = 7;
const R_MOVED_A0: usize = 18;

/// One `R` line of the verifier's table: `(stop, row, $)` for the O1 lines of 1 and 2 pushes.
pub fn their_line(line: &str) -> Result<Option<(usize, Key, f64)>> {
    let f: Vec<String> = line.split('\t').map(str::to_string).collect();
    if f.first().map(String::as_str) != Some("R") || get(&f, R_OUT)? != "O1" {
        return Ok(None);
    }
    let stop = match get(&f, R_STOP)? {
        "1" => super::ONE,
        "2" => super::TWO,
        _ => return Ok(None),
    };
    let key = (get(&f, R_COIN)?.to_string(), get(&f, R_STAMP)?.parse()?);
    let money = number(&f, R_USD)? * number(&f, R_MOVED_A0)? / 100.0;
    Ok(Some((stop, key, money)))
}

pub(super) fn theirs(path: &Path) -> Result<HashMap<(usize, Key), f64>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = HashMap::new();
    for line in text.lines() {
        if let Some((stop, key, money)) = their_line(line)? {
            open_only(std::iter::once(key.1))?;
            out.insert((stop, key), money);
        }
    }
    Ok(out)
}

fn signs(path: &Path) -> Result<HashMap<Key, Sign>> {
    let t = Table::read(path)?;
    let (coin, s, f60, irow) = (t.col("coin")?, t.col("s")?, t.col("f60")?, t.col("irow")?);
    let mut out = HashMap::new();
    for l in &t.lines {
        let key = (get(l, coin)?.to_string(), get(l, s)?.parse()?);
        open_only(std::iter::once(key.1))?;
        let sign = Sign {
            f60: number(l, f60)?,
            irow: number(l, irow)?,
        };
        out.insert(key, sign);
    }
    Ok(out)
}

/// The weighted spot's way by row: venue rows with both ways known, a row only with 0.01 of weight or more on tape.
fn spot(path: &Path, weights: &Path) -> Result<HashMap<Key, f64>> {
    let w = Table::read(weights)?;
    let (coin, venue, weight) = (w.col("coin")?, w.col("venue")?, w.col("weight")?);
    let mut by: HashMap<(String, String), f64> = HashMap::new();
    for l in &w.lines {
        if get(l, venue)? != "-" {
            *by.entry((get(l, coin)?.to_string(), get(l, venue)?.to_string()))
                .or_default() += number(l, weight)?;
        }
    }
    let t = Table::read(path)?;
    let (coin, s, venue) = (t.col("coin")?, t.col("s")?, t.col("venue")?);
    let (way, lag) = (t.col("sp60")?, t.col("sp60lag")?);
    let mut sums: HashMap<Key, (f64, f64)> = HashMap::new();
    for l in &t.lines {
        let name = get(l, coin)?.to_string();
        let Some(&wt) = by.get(&(name.clone(), get(l, venue)?.to_string())) else {
            continue;
        };
        let (x, y) = (number(l, way), number(l, lag));
        let (Ok(x), Ok(y)) = (x, y) else { continue };
        if x.is_finite() && y.is_finite() {
            let key = (name, get(l, s)?.parse()?);
            open_only(std::iter::once(key.1))?;
            let e = sums.entry(key).or_default();
            e.0 += wt * x;
            e.1 += wt;
        }
    }
    Ok(sums
        .into_iter()
        .filter(|x| x.1 .1 >= 0.01)
        .map(|(k, (a, b))| (k, a / b))
        .collect())
}

pub fn read(p: &Paths) -> Result<Inputs> {
    Ok(Inputs {
        theirs: theirs(&p.theirs)?,
        signs: signs(&p.signs)?,
        spot: spot(&p.spot, &p.weights)?,
    })
}
