//! TK-1125 retune (SPEC v4): the joint re-tune of the base cell `ctrl-live-onepos` over 20 axes.
//!
//! * `sobol`: the randomised Sobol sequence of the crossed screening design;
//! * `axes`: the axes file, the cells (level vectors -> base strings), the cell file, the generators of stage 1, the pilot, the controls and the one-at-a-time profiles;
//! * `book`: the account book — positions, lots and the open-notional events reduced to one row per (cell, phase, calendar block), the definitions of `wickwalk::calmonth`;
//! * `driver`: `alpha-wickentry retune run` — the windows' tape decoded once, the filter once per setting, every cell streamed into the book, the tape guard.
//!
//! `kb/task/TK-1125/retune/book-schema.md` is the output schema; `kb/task/TK-1125/retune/README.md` the record of the runs.

pub mod axes;
pub mod barsdump;
pub mod book;
pub mod combos_tables;
pub mod driver;
pub mod ladder;
pub mod ladder_mm;
pub mod ladder_mm_cost;
pub mod ladder_mm_excl;
pub mod ladder_mm_out;
pub mod lotdrop;
pub mod macd_pairs;
pub mod macd_tables;
pub mod margin;
pub mod natr;
pub mod offstop_tables;
pub mod overlay;
pub mod risk;
pub mod rr_tables;
pub mod sobol;
pub mod stageclock;
pub mod stages;
pub mod two_set_tables;
pub mod volcut;
pub mod volcut_reduce;
pub mod volcut_tables;

#[cfg(test)]
mod barsdump_tests;
#[cfg(test)]
mod ladder_tests;
#[cfg(test)]
mod lotdrop_tests;
#[cfg(test)]
mod macd_pairs_tests;
#[cfg(test)]
mod macd_tables_tests;
#[cfg(test)]
mod margin_tests;
#[cfg(test)]
mod natr_tests;
#[cfg(test)]
mod offstop_tables_tests;
#[cfg(test)]
mod pool_tests;
#[cfg(test)]
mod risk_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod two_set_tables_tests;
#[cfg(test)]
mod volcut_reduce_tests;
#[cfg(test)]
mod volcut_tables_tests;
#[cfg(test)]
mod volcut_tests;

use anyhow::{anyhow, bail, Result};
use axes::{
    control_cells, control_levels, pilot_cells, profile_cells, read_centre, stage1_cells,
    write_cells, Axes, CellRow, Centre,
};
use std::path::Path;

/// What `alpha-wickentry retune gen` reads.
pub struct GenArgs<'a> {
    pub axes: &'a Path,
    /// `stage1`, `pilot`, `controls`, `profile`, `region`, `ring`, `edge`, `joint`, `neigh`, `subset`
    pub kind: &'a str,
    pub out: &'a Path,
    /// profile: `ctrl-r3` | `ctrl-r2` | `ctrl-r2best` | `<cells.tsv>:<cell id>`; region / ring / neigh: `<cells.tsv>:<cell id>`; subset: `<cells.tsv>`
    pub centre: Option<&'a str>,
    /// the group of the cells; the default follows the kind (`s1`, `ctrl`, `prof:<stage>:<centre id>`, `s2:<region>`, `ring:<stage>:<candidate id>`, `s3:<region>`)
    pub group: Option<&'a str>,
    pub first_id: u32,
    pub pilot_ep: i32,
    pub pilot_fp: i32,
    /// region / ring / neigh: the varied axes (`E1,E9,K1,…`)
    pub vary: Option<&'a str>,
    /// region / neigh: the region's label
    pub region: Option<&'a str>,
    /// profile / ring: the stage label of the file that holds the centre (the `stage=` of its book; `ctrl` for the controls)
    pub centre_stage: Option<&'a str>,
    /// subset: the file of ids (one per line)
    pub ids: Option<&'a Path>,
    /// edge / joint: the new values, `E1=150,180,240;E11=0;K5=0.00005` (edge: one axis at a time; joint: every combination)
    pub levels: Option<&'a str>,
    /// edge: the pair of axes whose new values are crossed, `E1,E11`
    pub pair: Option<&'a str>,
    /// joint: the axis that is not moved where another axis carries a number, `E12@E11=0` (inert there)
    pub collapse: Option<&'a str>,
    /// TK-1125 run M: do not clip `ln` to `12 - lk` (the cells are for a geometric ladder: the caller appends `;lr=<ratio>`)
    pub ln_wide: bool,
}

fn need<'a>(o: Option<&'a str>, kind: &str, what: &str) -> Result<&'a str> {
    o.ok_or_else(|| anyhow!("{kind}: --{what} is needed"))
}

fn split_centre(c: &str) -> Result<(&str, u32)> {
    let (file, id) = c
        .rsplit_once(':')
        .ok_or_else(|| anyhow!("centre {c:?}: `<cells.tsv>:<cell id>`"))?;
    Ok((file, id.parse()?))
}

/// `alpha-wickentry retune gen`: write a cell file; returns the number of cells.
pub fn generate(g: &GenArgs) -> Result<usize> {
    let mut ax = Axes::read(g.axes)?;
    ax.ln_wide = g.ln_wide;
    let vary = || -> Result<Vec<usize>> { stages::parse_axes(need(g.vary, g.kind, "vary")?) };
    let rows: Vec<CellRow> = match g.kind {
        "stage1" => stage1_cells(&ax)?,
        "pilot" => pilot_cells(&stage1_cells(&ax)?, g.pilot_ep, g.pilot_fp),
        "controls" => control_cells(&ax)?,
        "profile" => {
            let c = need(g.centre, g.kind, "centre")?;
            let (centre, stage, id) = if let Some(i) = ["ctrl-r3", "ctrl-r2", "ctrl-r2best"]
                .iter()
                .position(|n| *n == c)
            {
                (
                    Centre::on_grid(control_levels(&ax, c)?),
                    "ctrl",
                    u32::try_from(i)?,
                )
            } else {
                let (file, id) = split_centre(c)?;
                let (cen, _) = read_centre(&ax, Path::new(file), id)?;
                (cen, g.centre_stage.unwrap_or("s1"), id)
            };
            let group = g
                .group
                .map_or_else(|| format!("prof:{stage}:{id}"), str::to_string);
            profile_cells(&ax, &centre, &group, g.first_id)?
        }
        "region" => {
            let (file, id) = split_centre(need(g.centre, g.kind, "centre")?)?;
            let (cen, _) = read_centre(&ax, Path::new(file), id)?;
            let group = g
                .group
                .map_or_else(|| format!("s2:{}", g.region.unwrap_or("r")), str::to_string);
            stages::region_cells(&ax, &cen, &vary()?, &group, g.first_id)?
        }
        "ring" => {
            let (file, id) = split_centre(need(g.centre, g.kind, "centre")?)?;
            let (cen, _) = read_centre(&ax, Path::new(file), id)?;
            let group = g.group.map_or_else(
                || format!("ring:{}:{id}", g.centre_stage.unwrap_or("s2")),
                str::to_string,
            );
            stages::ring_cells(&ax, &cen, &vary()?, &group, g.first_id)?
        }
        "edge" => {
            let (file, id) = split_centre(need(g.centre, g.kind, "centre")?)?;
            let (cen, _) = read_centre(&ax, Path::new(file), id)?;
            let group = g.group.map_or_else(
                || format!("edge:{}:{id}", g.centre_stage.unwrap_or("s2")),
                str::to_string,
            );
            let levels = stages::parse_levels(need(g.levels, g.kind, "levels")?)?;
            let pair = match g.pair {
                Some(p) => match stages::parse_axes(p)?.as_slice() {
                    [a, b] => Some((*a, *b)),
                    _ => bail!("edge: --pair is two axes, `E1,E11`"),
                },
                None => None,
            };
            stages::edge_cells(&ax, &cen, &levels, pair, &group, g.first_id)?
        }
        "joint" => {
            let (file, id) = split_centre(need(g.centre, g.kind, "centre")?)?;
            let (cen, _) = read_centre(&ax, Path::new(file), id)?;
            let group = g.group.map_or_else(
                || format!("joint:{}:{id}", g.centre_stage.unwrap_or("s2")),
                str::to_string,
            );
            let levels = stages::parse_levels(need(g.levels, g.kind, "levels")?)?;
            let collapse = g.collapse.map(stages::parse_collapse).transpose()?;
            stages::joint_cells(&ax, &cen, &levels, collapse, &group, g.first_id)?
        }
        "neigh" => {
            let (file, id) = split_centre(need(g.centre, g.kind, "centre")?)?;
            let group = g
                .group
                .map_or_else(|| format!("s3:{}", g.region.unwrap_or("r")), str::to_string);
            stages::neigh_cells(&ax, Path::new(file), id, &vary()?, &group, g.first_id)?
        }
        "subset" => {
            let src = need(g.centre, g.kind, "centre")?;
            let ids_path = g.ids.ok_or_else(|| anyhow!("subset: --ids is needed"))?;
            let ids: Vec<u32> = std::fs::read_to_string(ids_path)?
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            return stages::subset_file(Path::new(src), &ids, g.group.unwrap_or("s3:cal"), g.out);
        }
        other => {
            bail!("kind {other:?}: stage1, pilot, controls, profile, region, ring, edge, joint, neigh or subset")
        }
    };
    write_cells(g.out, &rows, &ax)?;
    Ok(rows.len())
}
