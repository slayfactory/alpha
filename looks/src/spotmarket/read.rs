//! The archive's zips (one csv each, streamed through `unzip -p`), dates, and the tables written between the steps.

use super::DAY_MS;
use anyhow::{bail, Context, Result};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

/// Every line of the zip's csv that starts with a digit (a header is skipped).
pub fn zip_lines(path: &Path, mut f: impl FnMut(&str) -> Result<()>) -> Result<()> {
    let mut child = Command::new("unzip")
        .arg("-p")
        .arg(path)
        .stdout(Stdio::piped())
        .spawn()
        .context("unzip")?;
    let out = child.stdout.take().context("no stdout")?;
    let mut r = BufReader::with_capacity(1 << 16, out);
    let mut line = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line)? == 0 {
            break;
        }
        if line.starts_with(|c: char| c.is_ascii_digit()) {
            f(line.trim_end())?;
        }
    }
    let st = child.wait()?;
    if !st.success() {
        bail!("{}: unzip {st}", path.display());
    }
    Ok(())
}

/// A stamp of the archive in microseconds: spot files are in microseconds since 2025, futures files in milliseconds.
pub fn micros(stamp: i64) -> i64 {
    if stamp < 100_000_000_000_000 {
        stamp.saturating_mul(1000)
    } else {
        stamp
    }
}

/// The prints of one day.
#[derive(Default)]
pub struct Prints {
    /// ms
    pub t: Vec<i64>,
    /// µs
    pub us: Vec<i64>,
    pub p: Vec<f64>,
    /// price x quantity
    pub v: Vec<f64>,
    /// the buyer was the maker: a sell
    pub bm: Vec<bool>,
    /// lines whose time goes back, lines whose id does not grow, stamps that were not microseconds, stamps out of the day
    pub back: u64,
    pub id_back: u64,
    pub not_us: u64,
    pub out_of_day: u64,
}

impl Prints {
    /// One `aggTrades` line: `id,price,qty,first,last,time,buyer_maker[,best]`.
    pub fn push(&mut self, line: &str, day: i64, last_id: &mut i64) -> Result<()> {
        let mut f = line.split(',');
        let mut next = || f.next().context("short aggTrades line");
        let id: i64 = next()?.parse()?;
        let price: f64 = next()?.parse()?;
        let qty: f64 = next()?.parse()?;
        next()?;
        next()?;
        let stamp: i64 = next()?.parse()?;
        let bm = next()?.eq_ignore_ascii_case("true");
        let us = micros(stamp);
        self.not_us += u64::from(us != stamp);
        let ms = us.div_euclid(1000);
        self.out_of_day += u64::from(ms.div_euclid(DAY_MS) != day);
        self.back += u64::from(self.us.last().is_some_and(|&x| us < x));
        self.id_back += u64::from(id <= *last_id);
        *last_id = id;
        self.t.push(ms);
        self.us.push(us);
        self.p.push(price);
        self.v.push(price * qty);
        self.bm.push(bm);
        Ok(())
    }

    pub fn load(path: &Path, day: i64) -> Result<Prints> {
        let mut out = Prints::default();
        let mut last = i64::MIN;
        zip_lines(path, |l| out.push(l, day, &mut last))?;
        Ok(out)
    }
}

pub fn date(day: i64) -> String {
    chrono::DateTime::from_timestamp(day * 86_400, 0)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub fn day_of(date: &str) -> Result<i64> {
    let d = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")?;
    Ok(d.and_hms_opt(0, 0, 0)
        .context("date")?
        .and_utc()
        .timestamp()
        / 86_400)
}

/// A tab table with a header line: each row as its cells.
pub fn tsv(path: &Path) -> Result<Vec<Vec<String>>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("{}", path.display()))?;
    Ok(text
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

pub fn cell(row: &[String], i: usize) -> Result<&str> {
    row.get(i)
        .map(String::as_str)
        .with_context(|| format!("no cell {i}"))
}

pub fn num<T: std::str::FromStr>(row: &[String], i: usize) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let c = cell(row, i)?;
    c.parse().with_context(|| format!("cell {i}: {c}"))
}

/// A price x 1e8, whole.
pub fn e8(price: f64) -> i64 {
    // the archive's prices have at most 8 places
    #[allow(clippy::cast_possible_truncation)]
    let v = (price * 1e8).round() as i64;
    v
}
