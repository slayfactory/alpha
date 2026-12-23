//! Tab-separated tables with a header, read by column name.

use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use std::path::Path;

pub struct Table {
    cols: HashMap<String, usize>,
    rows: Vec<Vec<String>>,
}

#[derive(Clone, Copy)]
pub struct Row<'a> {
    cols: &'a HashMap<String, usize>,
    cells: &'a [String],
}

pub fn parse(text: &str) -> Table {
    let mut lines = text.lines();
    let cols = lines
        .next()
        .unwrap_or("")
        .split('\t')
        .enumerate()
        .map(|(k, c)| (c.to_string(), k))
        .collect();
    let rows = lines
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    Table { cols, rows }
}

pub fn read(path: &Path) -> Result<Table> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    Ok(parse(&text))
}

impl Table {
    /// Every name of `need` is a column.
    pub fn require(&self, need: &[&str]) -> Result<()> {
        match need.iter().find(|c| !self.cols.contains_key(**c)) {
            Some(c) => Err(anyhow!("no column {c}")),
            None => Ok(()),
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        self.rows.iter().map(|r| Row {
            cols: &self.cols,
            cells: r,
        })
    }
}

impl<'a> Row<'a> {
    pub fn str(&self, name: &str) -> &'a str {
        self.cols
            .get(name)
            .and_then(|&k| self.cells.get(k))
            .map_or("", String::as_str)
    }

    /// `None` for an empty cell.
    pub fn f(&self, name: &str) -> Option<f64> {
        self.str(name).parse().ok()
    }

    pub fn i(&self, name: &str) -> i64 {
        self.str(name).parse().unwrap_or(0)
    }
}

/// A cell: empty for `None`.
pub fn opt<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or(String::new(), |x| x.to_string())
}
