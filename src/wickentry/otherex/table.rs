//! A tab-separated table read whole, by column name.

use anyhow::{Context, Result};
use std::path::Path;
use std::str::FromStr;

pub struct Table {
    head: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn read(path: &Path) -> Result<Table> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let mut lines = text.lines();
        let head = lines
            .next()
            .with_context(|| format!("{}: empty", path.display()))?
            .split('\t')
            .map(String::from)
            .collect();
        let rows = lines
            .filter(|l| !l.is_empty())
            .map(|l| l.split('\t').map(String::from).collect())
            .collect();
        Ok(Table { head, rows })
    }

    /// The places of the named columns.
    pub fn places<const N: usize>(&self, names: [&str; N]) -> Result<[usize; N]> {
        let mut out = [0; N];
        for (slot, name) in out.iter_mut().zip(names) {
            *slot = self
                .head
                .iter()
                .position(|h| h == name)
                .with_context(|| format!("no column {name}"))?;
        }
        Ok(out)
    }
}

/// Field `i` of a row, parsed.
pub fn get<T: FromStr>(row: &[String], i: usize) -> Result<T>
where
    T::Err: std::fmt::Display,
{
    let s = row
        .get(i)
        .with_context(|| format!("a row without field {i}"))?;
    s.parse()
        .map_err(|e| anyhow::anyhow!("field {i} `{s}`: {e}"))
}

pub fn text(row: &[String], i: usize) -> Result<&str> {
    row.get(i)
        .map(String::as_str)
        .with_context(|| format!("a row without field {i}"))
}

/// Write `head` and `lines` as one file.
pub fn write(path: &Path, head: &str, lines: &[String]) -> Result<()> {
    let mut out =
        String::with_capacity(head.len() + lines.iter().map(|l| l.len() + 1).sum::<usize>());
    out.push_str(head);
    out.push('\n');
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    std::fs::write(path, out).with_context(|| format!("write {}", path.display()))
}
