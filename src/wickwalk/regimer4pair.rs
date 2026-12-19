//! TK-1125 trend filter, amendment A3 of PS-1425 (Chronicle PS-1427): the one-part-per-month reading — `alpha-wick regimer4pair --parts PARTS.tsv --null DIR --out DIR`.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//! The stored R1 and R4 draws are keyed by the part label, so the draws of the 16 parts are independent while the observed `r2` / `r3` parts and the four phases of a month hold the same fills: a 16-part z is inflated.
//! A choice = the pair (`A-<base>-<phase>`, `B-<base>-<phase>`), one part per month. Per choice and control (R1, R4): the z of the pair standardised on the cell's own draws of the pair, the best-of-94 bar of that statistic
//! (`regimelabels::best_of_bar`, a tag of its own), the count of cells above the bar by chance (`best_of_counts`). A cell «holds» when it is above both bars in >= 6 of the choices.
//! `n_both` is a robustness count over choices that share fills, not a probability. A direction, not a verdict.

use super::num::f64_from_usize;
use super::regimelabels::{
    best_of_bar, best_of_counts, chance_reading, f6, mean_sd, pct, read_part, PartIn, NEED,
};
use super::regimer4::{read_cell, CellR4};
use crate::wickfit::regime::{grid, Cell as GCell};
use anyhow::{bail, Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The bar tag of choice `k` and control `ci`; 0 and 2 belong to the 16-part bars of `regimelabels` and `regimer4`.
pub(super) fn bar_tag(k: usize, ci: usize) -> u64 {
    16 + 2 * u64::try_from(k).unwrap_or(0) + u64::try_from(ci).unwrap_or(0)
}

/// The choices of a parts list: the part labels `A-<key>` and `B-<key>` with the same key, in the order of the keys' first appearance.
pub(super) fn choices_of(parts: &[PartIn]) -> Result<Vec<(String, usize, usize)>> {
    let mut keys: Vec<String> = Vec::new();
    for p in parts {
        let k = p.label.split_once('-').map_or("", |x| x.1).to_string();
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    let mut out = Vec::with_capacity(keys.len());
    for k in keys {
        let find = |mi: usize| {
            parts
                .iter()
                .position(|p| p.mi == mi && p.label.split_once('-').map_or("", |x| x.1) == k)
        };
        let (Some(a), Some(b)) = (find(0), find(1)) else {
            bail!("choice {k:?}: needs one part of month A and one of month B");
        };
        out.push((k, a, b));
    }
    Ok(out)
}

/// `n_both` >= this many choices: the cell holds.
pub(super) const HOLD: usize = NEED;

fn usable(c: &CellR4) -> bool {
    c.months.iter().all(|m| m.has && !m.empty)
}

struct BarRow {
    choice: String,
    control: &'static str,
    bar: f64,
    n_usable: usize,
    obs_above: usize,
    mean: f64,
    p95: f64,
    ge1: f64,
    ge2: f64,
    reading: &'static str,
}

/// The run on the v5 grid (94 cells): `r4-pair.csv` (cell x choice), `r4-pair-cells.csv`, `r4-pair-bars.csv`, `r4-pair.md` into `out`.
pub fn run(parts_path: &Path, null: &Path, out: &Path) -> Result<()> {
    run_cells(parts_path, null, out, &grid())
}

/// The run on the cells given (`--grid v5|v6` of the command).
pub fn run_cells(parts_path: &Path, null: &Path, out: &Path, grid_cells: &[GCell]) -> Result<()> {
    let text =
        fs::read_to_string(parts_path).with_context(|| format!("read {}", parts_path.display()))?;
    let mut parts: Vec<PartIn> = Vec::new();
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        parts.push(read_part(null, ln.split('\t').next().unwrap_or(""))?);
    }
    if parts.is_empty() {
        bail!("no parts in {}", parts_path.display());
    }
    let ch = choices_of(&parts)?;
    let ix: Vec<(usize, usize)> = ch.iter().map(|c| (c.1, c.2)).collect();
    let mut cells: Vec<CellR4> = Vec::new();
    for g in grid_cells {
        cells.push(read_cell(null, &parts, g, &ix)?);
    }
    let us: Vec<&CellR4> = cells.iter().filter(|c| usable(c)).collect();
    // the 16-part bars again (the same tags as `regimer4`), to name the cells above the R1 bar of the 16 parts
    let bar16 = |ci: usize, tag: u64| -> f64 {
        let z: Vec<&[f64]> = us
            .iter()
            .filter_map(|c| c.z_draws.get(ci).map(Vec::as_slice))
            .collect();
        best_of_bar(&z, tag)
    };
    let (b16_r1, b16_r4) = (bar16(0, 0), bar16(1, 2));
    // per choice and control: the bar, the observed count above it and the count by chance
    let mut bars: Vec<[f64; 2]> = Vec::with_capacity(ch.len());
    let mut rows: Vec<BarRow> = Vec::new();
    for (k, c) in ch.iter().enumerate() {
        let mut bk = [f64::NAN; 2];
        for (ci, tag_name) in ["R1", "R4"].into_iter().enumerate() {
            let z: Vec<&[f64]> = us
                .iter()
                .filter_map(|x| x.pairs.get(k).and_then(|p| p.1.get(ci)).map(Vec::as_slice))
                .collect();
            let bar = best_of_bar(&z, bar_tag(k, ci));
            if let Some(x) = bk.get_mut(ci) {
                *x = bar;
            }
            let counts: Vec<f64> = best_of_counts(&z, bar_tag(k, ci), bar)
                .into_iter()
                .map(f64_from_usize)
                .collect();
            let n = f64_from_usize(counts.len().max(1));
            let obs = us
                .iter()
                .filter(|x| {
                    x.pairs
                        .get(k)
                        .is_some_and(|p| p.0.get(ci).is_some_and(|&v| v > bar))
                })
                .count();
            let (mean, p95) = (mean_sd(&counts).0, pct(&counts, 95.0));
            rows.push(BarRow {
                choice: c.0.clone(),
                control: tag_name,
                bar,
                n_usable: us.len(),
                obs_above: obs,
                mean,
                p95,
                ge1: f64_from_usize(counts.iter().filter(|&&x| x >= 1.0).count()) / n,
                ge2: f64_from_usize(counts.iter().filter(|&&x| x >= 2.0).count()) / n,
                reading: chance_reading(f64_from_usize(obs), mean, p95),
            });
        }
        bars.push(bk);
    }
    fs::create_dir_all(out)?;
    let mut bc = String::from(
        "choice,control,bar,usable_cells,observed_above,chance_mean,chance_p95,share_ge1,share_ge2,reading\n",
    );
    for r in &rows {
        let _ = writeln!(
            bc,
            "{},{},{},{},{},{},{},{},{},{}",
            r.choice,
            r.control,
            f6(r.bar),
            r.n_usable,
            r.obs_above,
            f6(r.mean),
            f6(r.p95),
            f6(r.ge1),
            f6(r.ge2),
            r.reading
        );
    }
    fs::write(out.join("r4-pair-bars.csv"), bc)?;
    let mut pc = String::from("cell,choice,z_r1,z_r4,bar_r1,bar_r4,above_r1,above_r4,above_both\n");
    let mut cc = String::from(
        "cell,concept,usable,z16_r1,z16_r4,above_r1_16,above_r4_16,n_above_r1,n_above_r4,n_both,holds\n",
    );
    let mut summary: Vec<(String, bool, f64, f64, usize, usize, usize)> = Vec::new();
    for c in &cells {
        let (mut n1, mut n4, mut nb) = (0usize, 0usize, 0usize);
        if usable(c) {
            for (k, ch_k) in ch.iter().enumerate() {
                let (z, bk) = (c.pairs.get(k), bars.get(k));
                let (Some(z), Some(bk)) = (z, bk) else {
                    continue;
                };
                let (z1, z4) = (
                    z.0.first().copied().unwrap_or(f64::NAN),
                    z.0.get(1).copied().unwrap_or(f64::NAN),
                );
                let (b1, b4) = (
                    bk.first().copied().unwrap_or(f64::NAN),
                    bk.get(1).copied().unwrap_or(f64::NAN),
                );
                let (a1, a4) = (z1 > b1, z4 > b4);
                n1 += usize::from(a1);
                n4 += usize::from(a4);
                nb += usize::from(a1 && a4);
                let _ = writeln!(
                    pc,
                    "{},{},{},{},{},{},{},{},{}",
                    c.name,
                    ch_k.0,
                    f6(z1),
                    f6(z4),
                    f6(b1),
                    f6(b4),
                    a1,
                    a4,
                    a1 && a4
                );
            }
        }
        let (z1, z4) = (
            c.z_obs.first().copied().unwrap_or(f64::NAN),
            c.z_obs.get(1).copied().unwrap_or(f64::NAN),
        );
        let u = usable(c);
        let _ = writeln!(
            cc,
            "{},{},{u},{},{},{},{},{n1},{n4},{nb},{}",
            c.name,
            c.concept,
            f6(z1),
            f6(z4),
            u && z1 > b16_r1,
            u && z4 > b16_r4,
            u && nb >= HOLD
        );
        if u {
            summary.push((c.name.clone(), z1 > b16_r1, z1, z4, n1, n4, nb));
        }
    }
    fs::write(out.join("r4-pair.csv"), pc)?;
    fs::write(out.join("r4-pair-cells.csv"), cc)?;
    let mut md = String::new();
    let _ = writeln!(
        md,
        "# One part per month (amendment A3, PS-1427)\n\n{} choices, {} usable cells; 16-part bars R1 {} / R4 {} (tags 0 / 2).\n",
        ch.len(),
        us.len(),
        f6(b16_r1),
        f6(b16_r4)
    );
    let _ = writeln!(md, "| choice | control | bar | cells above (observed) | chance mean | chance p95 | share >= 1 | reading |\n|---|---|---|---|---|---|---|---|");
    for r in &rows {
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            r.choice,
            r.control,
            f6(r.bar),
            r.obs_above,
            f6(r.mean),
            f6(r.p95),
            f6(r.ge1),
            r.reading
        );
    }
    let mut hold: Vec<&(String, bool, f64, f64, usize, usize, usize)> =
        summary.iter().filter(|s| s.6 >= HOLD).collect();
    hold.sort_by(|a, b| b.6.cmp(&a.6).then(a.0.cmp(&b.0)));
    let _ = writeln!(
        md,
        "\nCells that hold (above both bars in >= {HOLD} of {} choices): {}.\n",
        ch.len(),
        hold.len()
    );
    let _ = writeln!(md, "| cell | above the 16-part R1 bar | z16 R1 | z16 R4 | choices above R1 | above R4 | above both |\n|---|---|---|---|---|---|---|");
    let mut shown: Vec<&(String, bool, f64, f64, usize, usize, usize)> = summary
        .iter()
        .filter(|s| s.1 || s.6 > 0 || s.0.starts_with("c4-w240"))
        .collect();
    shown.sort_by(|a, b| b.6.cmp(&a.6).then(a.0.cmp(&b.0)));
    for s in shown {
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} |",
            s.0,
            s.1,
            f6(s.2),
            f6(s.3),
            s.4,
            s.5,
            s.6
        );
    }
    fs::write(out.join("r4-pair.md"), md)?;
    println!(
        "regimer4pair: {} cells ({} usable), {} choices; 16-part bars R1 {} R4 {}; holding cells {}",
        cells.len(),
        us.len(),
        ch.len(),
        f6(b16_r1),
        f6(b16_r4),
        hold.len()
    );
    Ok(())
}
