//! Tab-separated files: columns found by the names of the header line.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// The header of `path` and its data lines.
pub fn open(path: &Path) -> Result<(Vec<String>, std::io::Lines<BufReader<File>>)> {
    let f = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut lines = BufReader::new(f).lines();
    let head = lines
        .next()
        .with_context(|| format!("{} is empty", path.display()))??;
    Ok((head.split('\t').map(str::to_string).collect(), lines))
}

/// The places of `names` in the header.
pub fn places<const N: usize>(head: &[String], names: [&str; N]) -> Result<[usize; N]> {
    let mut out = [0; N];
    for (slot, name) in out.iter_mut().zip(names) {
        *slot = head
            .iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))?;
    }
    Ok(out)
}

/// The fields at `at` of one line.
pub fn fields<'a, const N: usize>(line: &'a str, at: &[usize; N]) -> Result<[&'a str; N]> {
    let all: Vec<&str> = line.split('\t').collect();
    let mut out = [""; N];
    for (slot, &i) in out.iter_mut().zip(at) {
        *slot = all
            .get(i)
            .copied()
            .with_context(|| format!("short line: {line}"))?;
    }
    Ok(out)
}

pub fn parse<T: std::str::FromStr>(s: &str) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    s.parse().with_context(|| format!("bad number «{s}»"))
}
