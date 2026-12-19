//! TK-1125 trend filter, amendment A1 of PS-1424 (Chronicle PS-1425): the control R4, the circular shift of the refused mask — `alpha-wick regimecheck --check shift`.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//! Per cell, part and coin with a refused fill: the coin's stored base rows in ENTRY-TIME order, the cell's refused flags along that order rotated by a shift of (draw, coin, part) only. The count of refused fills is kept exactly, the runs are kept
//! (size-matched AND clustered, the two things R1 and R2 each lack). The stored rows are thinned, nothing is walked. Output: `<out>/<part>/draws-<cell>-r4.f64`, the row format of the R1 / R2 draws of `regimenull`
//! (`refused, dd_p, delta $ of coin 0, 1, ...`), so that `regimer4` reads it beside them.

use super::blocknull::{coin_dd_ix, fnv, part_base, sm, FillM, PartBase};
use super::cache;
use super::io::{read_cells, read_fills};
use super::num::f64_from_usize;
use super::regimechecks::{file_rows_by_coin, kept_rows, read_text, Opts};
use super::regimenull::gate_counts;
use super::selnull::par_map;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

/// The salt of R4 (R1 and R2 have `0x5EED_0001` / `0x5EED_0002`).
const SALT_R4: u64 = 0x5EED_0004;

/// The shift of one (draw, coin, part): uniform on `0..n` (0 when `n` is 0).
pub fn shift_of(seed: u64, coin_key: u64, part_h: u64, n: usize) -> usize {
    let h = sm(sm(sm(seed ^ SALT_R4) ^ coin_key) ^ part_h);
    usize::try_from(h % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
}

/// The positions of a coin's stored fills in entry-time order (`t_in`, ties by the position in the list).
pub(super) fn entry_order(fills: &[FillM]) -> Vec<usize> {
    let mut o: Vec<usize> = (0..fills.len()).collect();
    o.sort_by_key(|&i| (fills.get(i).map_or(0, |f| f.t_in), i));
    o
}

/// The refused flags of a draw by the position in the coin's list: the flags along `order` rotated by `s` (the flag at order position `j` is the original flag at `(j + n - s) mod n`).
pub fn shifted_refused(refused: &[bool], order: &[usize], s: usize) -> Vec<bool> {
    let n = order.len();
    let along: Vec<bool> = order
        .iter()
        .map(|&i| refused.get(i).copied().unwrap_or(false))
        .collect();
    let mut out = vec![false; refused.len()];
    for (j, &i) in order.iter().enumerate() {
        let src = (j + n - s % n.max(1)) % n.max(1);
        if let (Some(x), Some(&f)) = (out.get_mut(i), along.get(src)) {
            *x = f;
        }
    }
    out
}

/// The cells of a part's regime dir the run draws for: `picks`, or every plain variant (`fills-<cell>.tsv`, not an `-r3` / `-r3b` comparator), sorted.
fn plain_cells(dir: &Path, picks: &[String]) -> Result<Vec<String>> {
    if !picks.is_empty() {
        return Ok(picks.to_vec());
    }
    let mut v: Vec<String> = fs::read_dir(dir)
        .with_context(|| format!("read dir {}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            e.file_name()
                .to_string_lossy()
                .strip_prefix("fills-")
                .and_then(|r| r.strip_suffix(".tsv"))
                .map(str::to_string)
        })
        .filter(|n| !n.ends_with("-r3") && !n.ends_with("-r3b"))
        .collect();
    v.sort();
    Ok(v)
}

/// R4 for every part of `o.parts`: `o.draws` draws per cell, written into `o.out/<part>/`.
pub fn run_shift(o: &Opts) -> Result<()> {
    let t0 = Instant::now();
    let cells = read_cells(&o.cells)?;
    let base_cell = cells
        .iter()
        .find(|c| c.name == o.base)
        .ok_or_else(|| anyhow!("cell {} is not in {}", o.base, o.cells.display()))?;
    let mut part_draws = 0usize;
    for p in &o.parts {
        let ff = read_fills(&p.fills)?;
        let ft = read_text(&p.fills)?;
        let cw = cache::read_all(
            &mut fs::File::open(&p.cache).with_context(|| format!("open {}", p.cache.display()))?,
        )?;
        let PartBase {
            works,
            built,
            ns_series,
            ..
        } = part_base(&ff, &cw, base_cell, o.threads)?;
        let n = works.len();
        let frows = file_rows_by_coin(&ff);
        for (i, (cm, _)) in built.iter().enumerate() {
            let have = frows.get(i).map_or(0, Vec::len);
            if have != cm.fills.len() {
                bail!(
                    "{}: coin {}: the base cell kept {} of {have} fills; the mapping of stored rows to file rows needs the base cell to drop none",
                    p.label,
                    cm.sym,
                    cm.fills.len()
                );
            }
        }
        let sym_ix: HashMap<&str, usize> = works
            .iter()
            .enumerate()
            .map(|(i, w)| (w.sym.as_str(), i))
            .collect();
        let rdir = o.regime.join(&p.label);
        let names = plain_cells(&rdir, &o.picks)?;
        // per cell and coin: the refused flags by the position in the coin's list (loud: the count equals the gate's)
        let mut masks: Vec<Vec<Vec<bool>>> = Vec::with_capacity(names.len());
        for cell in &names {
            let ct = read_text(&rdir.join(format!("fills-{cell}.tsv")))?;
            let kept = kept_rows(&ft, &ct)?;
            let cnt = gate_counts(&rdir.join(format!("gate-{cell}.csv")), &sym_ix, n)?;
            let mut per_coin: Vec<Vec<bool>> = Vec::with_capacity(n);
            for (i, (cm, _)) in built.iter().enumerate() {
                let m: Vec<bool> = (0..cm.fills.len())
                    .map(|ix| {
                        !frows
                            .get(i)
                            .and_then(|f| f.get(ix))
                            .and_then(|&row| kept.get(row))
                            .copied()
                            .unwrap_or(true)
                    })
                    .collect();
                let k = m.iter().filter(|&&r| r).count();
                let g = cnt.get(i).map_or(0, |c| c.1);
                if k != g {
                    bail!(
                        "{}: cell {cell}: coin {}: the file refused {k} fills, gate-{cell}.csv says {g}",
                        p.label,
                        cm.sym
                    );
                }
                per_coin.push(m);
            }
            masks.push(per_coin);
        }
        let orders: Vec<Vec<usize>> = built.iter().map(|(cm, _)| entry_order(&cm.fills)).collect();
        let uai_cap: Vec<(bool, f64)> = built.iter().map(|b| (b.0.uai, b.0.cap_pct)).collect();
        let part_h = fnv(&p.label);
        let width = 2 + n;
        // one draw: for every cell a row `refused, dd_p, delta $ of every coin`
        let rows: Vec<Vec<f64>> = par_map(o.draws, o.threads, ns_series, |d, su, ss| {
            let seed = u64::from(o.seed0.wrapping_add(u32::try_from(d).unwrap_or(0)));
            let shifts: Vec<usize> = built
                .iter()
                .map(|(cm, _)| shift_of(seed, cm.key, part_h, cm.fills.len()))
                .collect();
            let mut v: Vec<f64> = Vec::with_capacity(names.len() * width);
            for cm_masks in &masks {
                let (mut refused, mut worst) = (0usize, 0.0f64);
                let mut delta: Vec<f64> = Vec::with_capacity(n);
                for (i, (cm, base)) in built.iter().enumerate() {
                    let m = cm_masks.get(i).map_or(&[][..], Vec::as_slice);
                    let k = m.iter().filter(|&&r| r).count();
                    let (dd, money) = if k == 0 {
                        (base.dd, base.money)
                    } else {
                        let ord = orders.get(i).map_or(&[][..], Vec::as_slice);
                        let s = shifts.get(i).copied().unwrap_or(0);
                        let rd = shifted_refused(m, ord, s);
                        let c = coin_dd_ix(
                            &cm.fills,
                            |ix, _| !rd.get(ix).copied().unwrap_or(false),
                            su,
                            ss,
                        );
                        refused += k;
                        (c.dd, c.money)
                    };
                    delta.push(money - base.money);
                    if let Some(&(uai, cap)) = uai_cap.get(i) {
                        if !uai && cap > 0.0 {
                            worst = worst.max(dd / cap * 100.0);
                        }
                    }
                }
                v.push(f64_from_usize(refused));
                v.push(worst);
                v.extend(delta);
            }
            v
        });
        let pdir = o.out.join(&p.label);
        fs::create_dir_all(&pdir)?;
        for (ci, cell) in names.iter().enumerate() {
            let mut b: Vec<u8> = Vec::with_capacity(rows.len() * width * 8);
            for row in &rows {
                for x in row.iter().skip(ci * width).take(width) {
                    b.extend_from_slice(&x.to_le_bytes());
                }
            }
            fs::write(pdir.join(format!("draws-{cell}-r4.f64")), b)?;
        }
        part_draws += names.len() * o.draws;
        eprintln!(
            "shift {}: {} cells x {} draws",
            p.label,
            names.len(),
            o.draws
        );
    }
    let wall = t0.elapsed().as_secs_f64();
    println!(
        "{{\"stage\":\"regimeshift-run\",\"parts\":{},\"part_draws\":{part_draws},\"threads\":{},\"wall_s\":{wall:.2},\"part_draws_per_s\":{:.0}}}",
        o.parts.len(),
        o.threads,
        f64_from_usize(part_draws) / wall.max(1e-9)
    );
    Ok(())
}
