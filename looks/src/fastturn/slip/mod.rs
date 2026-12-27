//! H-609 (`kb/task/TK-1125/stop-slip.md`): the loss beyond the planned stop. Its three parts (`tables.rs`), the marks known at
//! the send, and the exits and sizes that answer it (`levers.rs`), on the stored lots and the walk of the stopped lots sold later.
//!
//! Owner: «а реально че стоп то выше» · «поищи как бороться с такими пидорасами как сирен»

mod gaps;
mod levers;
mod read;
mod tables;
#[cfg(test)]
mod tests;

pub use gaps::gaps;

use std::path::Path;

use anyhow::Result;

use super::load::Cases;

pub struct Ask<'a> {
    pub tape: &'a Path,
    pub store: &'a Path,
    pub walk: &'a Path,
    pub last: i64,
    pub threads: usize,
    pub borders: Option<&'a Path>,
}

/// A lot's sale by the limit at the stop (100 ms, then the market): (ms, net); `None` = the stored one.
pub fn late(c: &Cases, ask: &Ask<'_>) -> Result<Vec<Option<(i64, f64)>>> {
    let read = read::read(c, ask)?;
    Ok(levers::late(c, &read, &tables::borders(c, &read)))
}

pub fn run(c: &Cases, ask: &Ask<'_>) -> Result<Vec<(&'static str, String)>> {
    let mut read = read::read(c, ask)?;
    let borders = match ask.borders {
        Some(path) => tables::borders_read(path)?,
        None => tables::borders(c, &read),
    };
    read::spreads(c, ask.store, &mut read)?;
    let borders = tables::with_spread(c, &read, borders, ask.borders.is_none());
    let (slip, calib) = (tables::slip(c, &read), tables::calibration(c, &read));
    let marks = tables::marks(c, &read, &borders);
    let rows = levers::rows(c, &read, &borders);
    let attack = levers::attack(c, &read, &borders);
    let out = vec![
        ("slip.tsv", slip),
        ("calibration.tsv", calib),
        ("marks.tsv", marks),
        ("slip-borders.tsv", tables::borders_text(&borders)),
        ("levers.tsv", rows),
        ("attack.tsv", attack),
    ];
    Ok(out)
}
