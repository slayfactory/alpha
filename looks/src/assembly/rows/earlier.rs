//! `--variants cell:flight:bounce` of the gaps: the cells of another bounce, and the check that they were run so.

use std::path::Path;

use alpha::wickentry::book::tsv;
use anyhow::{ensure, Context, Result};

use crate::riskset::money::GRIDS;

#[cfg(test)]
mod tests;

/// `cell:flight:bounce` of `--variants`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    pub cell: u32,
    pub flight: i64,
    pub bounce: f64,
}

impl Variant {
    pub fn parse(s: &str) -> Result<Self> {
        let mut f = s.split(':');
        let (Some(cell), Some(flight), Some(bounce), None) =
            (f.next(), f.next(), f.next(), f.next())
        else {
            anyhow::bail!("--variants {s}: cell:flight:bounce");
        };
        Ok(Self {
            cell: cell.parse().with_context(|| s.to_string())?,
            flight: flight.parse().with_context(|| s.to_string())?,
            bounce: bounce.parse().with_context(|| s.to_string())?,
        })
    }

    /// The bounce and the flight of `--variants` are what the cell of this number was run with: its keys `bb` and `bf` in
    /// `sn/p<grid>/cells.tsv` of the range's work directory, every grid.
    pub fn check(&self, work: &Path) -> Result<()> {
        for grid in GRIDS {
            self.check_cells(&work.join(format!("sn/p{grid}/cells.tsv")))?;
        }
        Ok(())
    }

    fn check_cells(&self, path: &Path) -> Result<()> {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["cell", "base"])?;
        for line in lines {
            let line = line?;
            let [cell, keys] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != self.cell {
                continue;
            }
            let key = |name: &str| -> Result<&str> {
                keys.split(';')
                    .find_map(|k| k.strip_prefix(name)?.strip_prefix('='))
                    .with_context(|| format!("cell {}: no key {name}", self.cell))
            };
            let bounce: f64 = tsv::parse(key("bb")?)?;
            let flight: i64 = tsv::parse(key("bf")?)?;
            ensure!(
                (bounce - self.bounce).abs() < 1e-9 && flight == self.flight,
                "--variants says cell {} is bounce {} % at {} ms, {} says bb={bounce} bf={flight}",
                self.cell,
                self.bounce,
                self.flight,
                path.display()
            );
            return Ok(());
        }
        anyhow::bail!("{}: no cell {}", path.display(), self.cell)
    }
}
