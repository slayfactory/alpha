//! TK-1125 retune (SPEC v4): the joint re-tune of the base cell `ctrl-live-onepos` over 20 axes.
//!
//! * `sobol`: the randomised Sobol sequence of the crossed screening design;
//! * `axes`: the axes file, the cells (level vectors -> base strings), the cell file, the generators of stage 1, the pilot, the controls and the one-at-a-time profiles;
//! * `book`: the account book — positions, lots and the open-notional events reduced to one row per (cell, phase, calendar block), the definitions of `wickwalk::calmonth`;
//! * `driver`: `alpha-wickentry retune run` — the windows' tape decoded once, the filter once per setting, every cell streamed into the book, the tape guard.
//!
//! `kb/task/TK-1125/retune/book-schema.md` is the output schema; `kb/task/TK-1125/retune/README.md` the record of the runs.

pub mod axes;
pub mod book;
pub mod driver;
pub mod sobol;

#[cfg(test)]
mod tests;

use anyhow::{anyhow, bail, Result};
use axes::{
    control_cells, control_levels, pilot_cells, profile_cells, read_levels, stage1_cells,
    write_cells, Axes, CellRow,
};
use std::path::Path;

/// `alpha-wickentry retune gen`: write a cell file. `kind`: `stage1`, `pilot` (the first `pilot_ep` entry points on the first `pilot_fp` filter points), `controls`, `profile` (around `centre`: `ctrl-r3`, `ctrl-r2`, `ctrl-r2best` or `<cells.tsv>:<cell id>`).
#[allow(clippy::too_many_arguments)]
pub fn generate(
    axes_path: &Path,
    kind: &str,
    out: &Path,
    centre: Option<&str>,
    group: Option<&str>,
    first_id: u32,
    pilot_ep: i32,
    pilot_fp: i32,
) -> Result<usize> {
    let ax = Axes::read(axes_path)?;
    let rows: Vec<CellRow> = match kind {
        "stage1" => stage1_cells(&ax)?,
        "pilot" => pilot_cells(&stage1_cells(&ax)?, pilot_ep, pilot_fp),
        "controls" => control_cells(&ax)?,
        "profile" => {
            let c = centre.ok_or_else(|| {
                anyhow!("profile: --centre ctrl-r3 | ctrl-r2 | ctrl-r2best | <cells.tsv>:<cell id>")
            })?;
            let lv = if c.starts_with("ctrl-") {
                control_levels(&ax, c)?
            } else {
                let (file, id) = c
                    .rsplit_once(':')
                    .ok_or_else(|| anyhow!("centre {c:?}: `<cells.tsv>:<cell id>`"))?;
                read_levels(Path::new(file), id.parse()?)?
            };
            profile_cells(&ax, &lv, group.unwrap_or("prof"), first_id)?
        }
        other => bail!("kind {other:?}: stage1, pilot, controls or profile"),
    };
    write_cells(out, &rows, &ax)?;
    Ok(rows.len())
}
