//! The cell generators of the later stages (SPEC § 2): stage 2 (the local grid of one region), the ring of a candidate (§ 6.3), the 3^k neighbourhood of a centre for stage 3, and the subset of a cell file (the calibration sample).
//!
//! The inputs that come from the reducer (the six axes of a region, its centre cell, the candidates, the ids of the calibration sample) are arguments; nothing here reads a result.
//!
//! Our reading of "5 finer levels (centre ±1 and ±2 half-steps of stage 1; an axis with ≤ 5 levels enters with ALL its levels)": a numeric axis with more than 5 levels has the half-step lattice
//! of its list (the levels and the midpoints of neighbours); the five lattice points centred on the region's stage-1 level (the window shifted at the ends of the list) are the finer levels. An axis with
//! a non-numeric level (E2's `none`) takes the five consecutive list levels centred on the centre. The integer axes (E1 the window in minutes, E9 the top-N, E14 the cap) round a midpoint to the nearest integer
//! (half up) and drop a repeated value, so such an axis can have fewer than five levels.

use super::axes::{
    read_centre, Axes, CellRow, Centre, Levels, B0, E1, E14, E2, E4, E9, NAMES, N_AXES,
};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashSet;
use std::path::Path;

fn nm(a: usize) -> &'static str {
    NAMES.get(a).copied().unwrap_or("?")
}

fn lvl(lv: &Levels, a: usize) -> i32 {
    lv.get(a).copied().unwrap_or(0)
}

fn set_lvl(lv: &mut Levels, a: usize, l: i32) {
    if let Some(slot) = lv.get_mut(a) {
        *slot = l;
    }
}

/// The axes whose values are integers in the base string.
const INT_AXES: [usize; 3] = [E1, E9, E14];

fn fmt_num(x: f64) -> String {
    let t = format!("{x:.9}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() || t == "-" {
        "0".to_string()
    } else {
        t.to_string()
    }
}

/// The value texts of an axis in a region around its stage-1 level `centre`, with the nearest stage-1 level of each (`L_`).
pub fn fine_levels(ax: &Axes, axis: usize, centre: i32) -> Result<Vec<(i32, String)>> {
    let list = ax.values.get(axis).ok_or_else(|| anyhow!("axis {axis}"))?;
    let n = list.len();
    let c = usize::try_from(centre).map_err(|_| anyhow!("axis {}: level {centre}", nm(axis)))?;
    if c >= n {
        bail!("axis {}: level {c} of {n}", nm(axis));
    }
    let all = |a: usize, b: usize| -> Result<Vec<(i32, String)>> {
        (a..b)
            .map(|i| Ok((i32::try_from(i)?, list.get(i).cloned().unwrap_or_default())))
            .collect()
    };
    if n <= 5 {
        return all(0, n);
    }
    let nums: Vec<f64> = list.iter().filter_map(|v| v.parse::<f64>().ok()).collect();
    if nums.len() != n {
        let start = c.saturating_sub(2).min(n - 5);
        return all(start, start + 5);
    }
    // the half-step lattice: 2n - 1 points, the even ones are the list
    let m = 2 * n - 1;
    let start = (2 * c).saturating_sub(2).min(m - 5);
    let int_axis = INT_AXES.contains(&axis);
    let mut out: Vec<(i32, String)> = Vec::new();
    for j in start..start + 5 {
        let (lvl, text) = if j % 2 == 0 {
            (j / 2, list.get(j / 2).cloned().unwrap_or_default())
        } else {
            let (a, b) = (
                nums.get(j / 2).copied().unwrap_or(0.0),
                nums.get(j / 2 + 1).copied().unwrap_or(0.0),
            );
            let mid = (a + b) / 2.0;
            let t = if int_axis {
                format!("{}", (mid + 0.5).floor())
            } else {
                fmt_num(mid)
            };
            (j / 2, t)
        };
        if !out.iter().any(|(_, t)| *t == text) {
            out.push((i32::try_from(lvl)?, text));
        }
    }
    Ok(out)
}

/// The stage-1 level nearest to a value text (an exact text first, then the nearest number, ties the lower level); `fallback` when neither applies.
pub fn nearest_level(ax: &Axes, axis: usize, text: &str, fallback: i32) -> i32 {
    let Some(list) = ax.values.get(axis) else {
        return fallback;
    };
    if let Some(i) = list.iter().position(|v| v == text) {
        return i32::try_from(i).unwrap_or(fallback);
    }
    let Ok(x) = text.parse::<f64>() else {
        return fallback;
    };
    let mut best: Option<(f64, usize)> = None;
    for (i, v) in list.iter().enumerate() {
        if let Ok(y) = v.parse::<f64>() {
            let d = (x - y).abs();
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, i));
            }
        }
    }
    best.and_then(|(_, i)| i32::try_from(i).ok())
        .unwrap_or(fallback)
}

/// The axis indices of a comma list of axis names (`E1,E9,K1`).
pub fn parse_axes(list: &str) -> Result<Vec<usize>> {
    let mut out: Vec<usize> = Vec::new();
    for n in list.split(',').filter(|x| !x.is_empty()) {
        let i = NAMES
            .iter()
            .position(|x| *x == n.trim())
            .ok_or_else(|| anyhow!("unknown axis {n:?} (B0, E1 … E16, K1 … K5)"))?;
        if out.contains(&i) {
            bail!("axis {n} twice");
        }
        out.push(i);
    }
    Ok(out)
}

/// A cell from level indices and the text values that replace the list's on some axes; the inert coordinates of an R3 cell are dropped.
fn make(ax: &Axes, lv: &Levels, ov: &[(usize, String)], group: &str) -> Result<CellRow> {
    let r3 = ax.value(B0, lvl(lv, B0)).is_ok_and(|v| v == "r3");
    let mut ov: Vec<(usize, String)> = ov.to_vec();
    if r3 {
        ov.retain(|(x, _)| ![E1, E2, E4].contains(x));
    }
    Ok(CellRow {
        id: 0,
        group: group.to_string(),
        base: ax.base_spec_ov(lv, &ov)?,
        ep: -1,
        fpt: -1,
        lv: ax.mark_inert(lv),
        name: String::new(),
        ov,
    })
}

/// A list of rows without the repeated base strings, numbered from `first_id`.
fn numbered(rows: Vec<CellRow>, first_id: u32) -> Result<Vec<CellRow>> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<CellRow> = Vec::new();
    for r in rows {
        if seen.insert(r.base.clone()) {
            out.push(CellRow {
                id: first_id + u32::try_from(out.len())?,
                ..r
            });
        }
    }
    Ok(out)
}

/// Stage 2: the full grid of the finer levels of the `vary` axes around `centre` (a stage-1 cell), the other axes at the centre's values.
/// Under an R3 centre the axes E1 / E2 / E4 can only be varied together with B0 (they are inert on R3).
pub fn region_cells(
    ax: &Axes,
    centre: &Centre,
    vary: &[usize],
    group: &str,
    first_id: u32,
) -> Result<Vec<CellRow>> {
    if vary.is_empty() {
        bail!("region: no axes to vary");
    }
    let c = centre.with_live_r2(ax)?;
    let r3 = ax.value(B0, lvl(&centre.lv, B0)).is_ok_and(|v| v == "r3");
    if r3 && !vary.contains(&B0) && vary.iter().any(|a| [E1, E2, E4].contains(a)) {
        bail!("region: the centre is an R3 cell, E1 / E2 / E4 are inert on it (vary B0 too, or leave them out)");
    }
    // the finer levels of every varied axis (B0: both)
    let mut lists: Vec<(usize, Vec<(i32, String)>)> = Vec::new();
    for &a in vary {
        let l = if a == B0 {
            (0..ax.n_levels(B0))
                .map(|i| Ok((i32::try_from(i)?, ax.value(B0, i32::try_from(i)?)?)))
                .collect::<Result<Vec<_>>>()?
        } else {
            fine_levels(ax, a, lvl(&c.lv, a))?
        };
        lists.push((a, l));
    }
    let mut rows: Vec<CellRow> = Vec::new();
    let mut idx = vec![0usize; lists.len()];
    loop {
        let mut lv = c.lv;
        let mut ov: Vec<(usize, String)> =
            c.ov.iter()
                .filter(|(x, _)| !vary.contains(x))
                .cloned()
                .collect();
        for ((a, l), &i) in lists.iter().zip(&idx) {
            let (level, text) = l.get(i).ok_or_else(|| anyhow!("region: level index"))?;
            set_lvl(&mut lv, *a, *level);
            if *a != B0 && ax.value(*a, *level).ok().as_deref() != Some(text.as_str()) {
                ov.push((*a, text.clone()));
            }
        }
        rows.push(make(ax, &lv, &ov, group)?);
        // the next combination (the last axis runs fastest)
        if !advance(&mut idx, &lists) {
            return numbered(rows, first_id);
        }
    }
}

/// The next combination of the Cartesian product (the last axis runs fastest); false when the product is done.
fn advance(idx: &mut [usize], lists: &[(usize, Vec<(i32, String)>)]) -> bool {
    for (i, (_, l)) in idx.iter_mut().zip(lists).rev() {
        *i += 1;
        if *i < l.len() {
            return true;
        }
        *i = 0;
    }
    false
}

/// The ring of a candidate (SPEC § 6.3): every axis NOT in `vary` one stage-1 level up and down, the others at the candidate's values (the finer values of the varied axes kept).
/// B0 counts as an axis with a neighbour (the other base kind); E1 / E2 / E4 of an R3 candidate are inert and left out.
pub fn ring_cells(
    ax: &Axes,
    cand: &Centre,
    vary: &[usize],
    group: &str,
    first_id: u32,
) -> Result<Vec<CellRow>> {
    let c = cand.with_live_r2(ax)?;
    let r3 = ax.value(B0, lvl(&cand.lv, B0)).is_ok_and(|v| v == "r3");
    let own = make(ax, &cand.lv, &cand.ov, group)?.base;
    let mut rows: Vec<CellRow> = Vec::new();
    for a in 0..N_AXES {
        if vary.contains(&a) || (r3 && [E1, E2, E4].contains(&a)) {
            continue;
        }
        for d in [-1i32, 1] {
            let l = lvl(&c.lv, a) + d;
            if l < 0 || usize::try_from(l).is_ok_and(|x| x >= ax.n_levels(a)) {
                continue;
            }
            let mut lv = c.lv;
            set_lvl(&mut lv, a, l);
            let row = make(ax, &lv, &c.ov, group)?;
            if row.base != own {
                rows.push(row);
            }
        }
    }
    numbered(rows, first_id)
}

/// The value lists of `--levels`: `E1=150,180,240;E11=0;K5=0.00005` (axis = value texts that the base string carries; every text is a number, B0 is not an axis of it).
pub fn parse_levels(spec: &str) -> Result<Vec<(usize, Vec<String>)>> {
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    for part in spec.split(';').map(str::trim).filter(|x| !x.is_empty()) {
        let (name, vals) = part
            .split_once('=')
            .ok_or_else(|| anyhow!("levels {part:?}: `AXIS=v1,v2,…`"))?;
        let a = parse_axes(name)?
            .first()
            .copied()
            .ok_or_else(|| anyhow!("levels {part:?}: no axis"))?;
        if a == B0 {
            bail!("levels: B0 has no numeric level");
        }
        if out.iter().any(|(x, _)| *x == a) {
            bail!("levels: axis {name} twice");
        }
        let v: Vec<String> = vals
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        if v.is_empty() || v.iter().any(|t| t.parse::<f64>().is_err()) {
            bail!("levels {part:?}: numbers only");
        }
        out.push((a, v));
    }
    if out.is_empty() {
        bail!("levels: nothing to vary");
    }
    Ok(out)
}

/// Run F (TK-1125): the cells that move ONE axis of a centre to a value BEYOND the stage-1 list (or anywhere the caller names), the other axes at the centre's own values (its finer values kept).
/// Row 0 is the centre itself (the equality control: its book rows must equal the stored ones), then every (axis, value) of `levels` in the order given, then for `pair = (a, b)` the cross product of the
/// NEW values of both axes (the single-axis cells are not repeated). The axes E1 / E2 / E4 are inert under an R3 centre and left out there (a pair that holds one of them is left out too).
pub fn edge_cells(
    ax: &Axes,
    cand: &Centre,
    levels: &[(usize, Vec<String>)],
    pair: Option<(usize, usize)>,
    group: &str,
    first_id: u32,
) -> Result<Vec<CellRow>> {
    let c = cand.clone();
    let r3 = ax.value(B0, lvl(&c.lv, B0)).is_ok_and(|v| v == "r3");
    let inert = |a: usize| r3 && [E1, E2, E4].contains(&a);
    let values_of = |a: usize| -> Result<&Vec<String>> {
        levels
            .iter()
            .find(|(x, _)| *x == a)
            .map(|(_, v)| v)
            .ok_or_else(|| anyhow!("pair: axis {} is not in the levels", nm(a)))
    };
    // the centre with some axes moved to the value texts
    let with = |moves: &[(usize, &str)]| -> Result<CellRow> {
        let mut lv = c.lv;
        let mut ov: Vec<(usize, String)> =
            c.ov.iter()
                .filter(|(x, _)| !moves.iter().any(|(a, _)| a == x))
                .cloned()
                .collect();
        for &(a, t) in moves {
            set_lvl(&mut lv, a, nearest_level(ax, a, t, lvl(&c.lv, a)));
            ov.push((a, t.to_string()));
        }
        make(ax, &lv, &ov, group)
    };
    let mut rows: Vec<CellRow> = vec![make(ax, &c.lv, &c.ov, group)?];
    for (a, vals) in levels {
        if inert(*a) {
            continue;
        }
        for t in vals {
            rows.push(with(&[(*a, t.as_str())])?);
        }
    }
    if let Some((a, b)) = pair {
        if a == b {
            bail!("pair: two different axes");
        }
        if !inert(a) && !inert(b) {
            for ta in values_of(a)? {
                for tb in values_of(b)? {
                    rows.push(with(&[(a, ta.as_str()), (b, tb.as_str())])?);
                }
            }
        }
    }
    numbered(rows, first_id)
}

/// `--collapse E12@E11=0`: where axis `b` carries the number `v`, axis `a` is inert and is NOT moved (its values would repeat one fill set).
pub fn parse_collapse(spec: &str) -> Result<(usize, usize, f64)> {
    let bad = || anyhow!("collapse {spec:?}: `AXIS@AXIS=number`, e.g. `E12@E11=0`");
    let (ab, v) = spec.split_once('=').ok_or_else(bad)?;
    let (a, b) = ab.split_once('@').ok_or_else(bad)?;
    let one = |n: &str| -> Result<usize> { parse_axes(n)?.first().copied().ok_or_else(bad) };
    Ok((one(a.trim())?, one(b.trim())?, v.trim().parse::<f64>()?))
}

/// Run H (TK-1125): the FULL PRODUCT of the value lists `levels` around one centre (the other axes at the centre's own values, its finer values kept), the order of `levels` as given, the last axis fastest.
/// Row 0 is the centre itself (the equality control). `collapse = (a, b, v)`: in the cells where axis `b` carries the number `v`, axis `a` is left at the centre's value (it is inert there, so the cells
/// would only repeat one fill set under another base string); the axes E1 / E2 / E4 are inert under an R3 centre and left out. The product is refused above 100 000 cells.
pub fn joint_cells(
    ax: &Axes,
    cand: &Centre,
    levels: &[(usize, Vec<String>)],
    collapse: Option<(usize, usize, f64)>,
    group: &str,
    first_id: u32,
) -> Result<Vec<CellRow>> {
    let c = cand.clone();
    let r3 = ax.value(B0, lvl(&c.lv, B0)).is_ok_and(|v| v == "r3");
    let lists: Vec<&(usize, Vec<String>)> = levels
        .iter()
        .filter(|(a, _)| !(r3 && [E1, E2, E4].contains(a)))
        .collect();
    if lists.is_empty() {
        bail!("joint: nothing to vary");
    }
    if let Some((a, b, _)) = collapse {
        if a == b || !lists.iter().any(|(x, _)| *x == a) || !lists.iter().any(|(x, _)| *x == b) {
            bail!("joint: --collapse names two different axes that are both in the levels");
        }
    }
    let total = lists
        .iter()
        .try_fold(1usize, |p, (_, v)| p.checked_mul(v.len()))
        .filter(|n| *n <= 100_000)
        .ok_or_else(|| anyhow!("joint: the product is above 100 000 cells"))?;
    let mut rows: Vec<CellRow> = vec![make(ax, &c.lv, &c.ov, group)?];
    let mut idx = vec![0usize; lists.len()];
    for _ in 0..total {
        let texts: Vec<(usize, &str)> = lists
            .iter()
            .zip(&idx)
            .filter_map(|((a, v), &i)| v.get(i).map(|t| (*a, t.as_str())))
            .collect();
        // the collapsed axis stays at the centre; of its values only the first index runs, once
        let off = collapse.is_some_and(|(a, b, v)| {
            texts
                .iter()
                .any(|(x, t)| *x == b && t.parse::<f64>().is_ok_and(|n| n.to_bits() == v.to_bits()))
                && texts.iter().any(|(x, _)| *x == a)
        });
        let first_of_a = collapse
            .is_none_or(|(a, _, _)| lists.iter().zip(&idx).all(|((x, _), &i)| *x != a || i == 0));
        if !off || first_of_a {
            let moves: Vec<(usize, &str)> = texts
                .iter()
                .copied()
                .filter(|(x, _)| !(off && collapse.is_some_and(|(a, _, _)| *x == a)))
                .collect();
            let mut lv = c.lv;
            let mut ov: Vec<(usize, String)> =
                c.ov.iter()
                    .filter(|(x, _)| !moves.iter().any(|(a, _)| a == x))
                    .cloned()
                    .collect();
            for &(a, t) in &moves {
                set_lvl(&mut lv, a, nearest_level(ax, a, t, lvl(&c.lv, a)));
                ov.push((a, t.to_string()));
            }
            rows.push(make(ax, &lv, &ov, group)?);
        }
        let lens: Vec<usize> = lists.iter().map(|(_, v)| v.len()).collect();
        let mut k = idx.len();
        while k > 0 {
            k -= 1;
            if let (Some(i), Some(&n)) = (idx.get_mut(k), lens.get(k)) {
                *i += 1;
                if *i < n {
                    break;
                }
                *i = 0;
            }
        }
    }
    numbered(rows, first_id)
}

/// The distinct values of the `vary` axes among the cells of one group of a cell file, in value order (numeric when the axis is numeric, else by level).
fn region_values(
    ax: &Axes,
    path: &Path,
    group: &str,
    vary: &[usize],
) -> Result<Vec<Vec<(i32, String)>>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("empty cell file"))?
        .split('\t')
        .collect();
    let pos = |n: &str| head.iter().position(|h| *h == n);
    let ig = pos("group").ok_or_else(|| anyhow!("no column group"))?;
    let cols: Vec<(usize, usize)> = vary
        .iter()
        .map(|&a| {
            let n = nm(a);
            Ok((
                pos(&format!("L_{n}")).ok_or_else(|| anyhow!("no column L_{n}"))?,
                pos(&format!("V_{n}")).ok_or_else(|| anyhow!("no column V_{n}"))?,
            ))
        })
        .collect::<Result<_>>()?;
    let mut sets: Vec<Vec<(i32, String)>> = vec![Vec::new(); vary.len()];
    for ln in lines {
        let f: Vec<&str> = ln.split('\t').collect();
        if f.get(ig).copied() != Some(group) {
            continue;
        }
        for (k, &(cl, cv)) in cols.iter().enumerate() {
            let l: i32 = f.get(cl).copied().unwrap_or("").parse().unwrap_or(-1);
            let v = f.get(cv).copied().unwrap_or("").to_string();
            if l >= 0 && !v.is_empty() {
                if let Some(s) = sets.get_mut(k) {
                    if !s.iter().any(|(_, t)| *t == v) {
                        s.push((l, v));
                    }
                }
            }
        }
    }
    for (k, s) in sets.iter_mut().enumerate() {
        let a = vary.get(k).copied().unwrap_or(0);
        let numeric = s.iter().all(|(_, t)| t.parse::<f64>().is_ok());
        if numeric
            && ax
                .values
                .get(a)
                .is_some_and(|l| l.iter().all(|t| t.parse::<f64>().is_ok()))
        {
            s.sort_by(|x, y| {
                let (p, q) = (
                    x.1.parse::<f64>().unwrap_or(0.0),
                    y.1.parse::<f64>().unwrap_or(0.0),
                );
                p.total_cmp(&q)
            });
        } else {
            s.sort_by_key(|x| x.0);
        }
    }
    Ok(sets)
}

/// Stage 3: the 3^k neighbourhood of a stage-2 centre: every varied axis at the centre's value and the next lower and higher value of the region's grid; the others as the centre.
pub fn neigh_cells(
    ax: &Axes,
    s2_cells: &Path,
    centre_id: u32,
    vary: &[usize],
    group: &str,
    first_id: u32,
) -> Result<Vec<CellRow>> {
    let (cen, cgroup) = read_centre(ax, s2_cells, centre_id)?;
    let sets = region_values(ax, s2_cells, &cgroup, vary)?;
    let mut lists: Vec<(usize, Vec<(i32, String)>)> = Vec::new();
    for (k, &a) in vary.iter().enumerate() {
        let set = sets.get(k).ok_or_else(|| anyhow!("axis set"))?;
        let own = cen
            .ov
            .iter()
            .find(|(x, _)| *x == a)
            .map(|(_, t)| t.clone())
            .or_else(|| ax.value(a, lvl(&cen.lv, a)).ok())
            .unwrap_or_default();
        let p = set.iter().position(|(_, t)| *t == own).ok_or_else(|| {
            anyhow!(
                "axis {}: the centre's value {own:?} is not in the region",
                nm(a)
            )
        })?;
        let lo = p.saturating_sub(1);
        lists.push((
            a,
            set.get(lo..(p + 2).min(set.len())).unwrap_or(&[]).to_vec(),
        ));
    }
    let mut rows: Vec<CellRow> = Vec::new();
    let mut idx = vec![0usize; lists.len()];
    loop {
        let mut lv = cen.lv;
        let mut ov: Vec<(usize, String)> = cen
            .ov
            .iter()
            .filter(|(x, _)| !vary.contains(x))
            .cloned()
            .collect();
        for ((a, l), &i) in lists.iter().zip(&idx) {
            let (_, text) = l.get(i).ok_or_else(|| anyhow!("neigh: index"))?;
            let level = nearest_level(ax, *a, text, lvl(&cen.lv, *a));
            set_lvl(&mut lv, *a, level);
            if ax.value(*a, level).ok().as_deref() != Some(text.as_str()) {
                ov.push((*a, text.clone()));
            }
        }
        rows.push(make(ax, &lv, &ov, group)?);
        if !advance(&mut idx, &lists) {
            return numbered(rows, first_id);
        }
    }
}

/// The rows of a cell file whose ids are in `ids` (the calibration sample of stage 3), written to `out` under a new group; the ids and every other column are kept.
pub fn subset_file(src: &Path, ids: &[u32], group: &str, out: &Path) -> Result<usize> {
    let text = std::fs::read_to_string(src).with_context(|| format!("read {}", src.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head = lines.next().ok_or_else(|| anyhow!("empty cell file"))?;
    let cols: Vec<&str> = head.split('\t').collect();
    let ic = cols
        .iter()
        .position(|h| *h == "cell")
        .ok_or_else(|| anyhow!("no column cell"))?;
    let ig = cols
        .iter()
        .position(|h| *h == "group")
        .ok_or_else(|| anyhow!("no column group"))?;
    let want: HashSet<u32> = ids.iter().copied().collect();
    let mut s = format!("{head}\n");
    let mut n = 0usize;
    for ln in lines {
        let mut f: Vec<String> = ln.split('\t').map(str::to_string).collect();
        let keep = f
            .get(ic)
            .and_then(|x| x.parse::<u32>().ok())
            .is_some_and(|id| want.contains(&id));
        if keep {
            if let Some(g) = f.get_mut(ig) {
                *g = group.to_string();
            }
            s.push_str(&f.join("\t"));
            s.push('\n');
            n += 1;
        }
    }
    if n != want.len() {
        bail!(
            "subset: {} ids asked, {n} found in {}",
            want.len(),
            src.display()
        );
    }
    std::fs::write(out, s).with_context(|| format!("write {}", out.display()))?;
    Ok(n)
}
