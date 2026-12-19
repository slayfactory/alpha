//! TK-1125 trend filter, spec v8 § 7 steps 1 – 6a: the reading by CHOICE and the labels — `alpha-wick regimechoice`.
//!
//! Owner: «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».
//! A choice = (base, phase) = the pair of parts `A-<key>` / `B-<key>` (`regimer4pair::choices_of`). Per cell and choice the money change pooled over the two parts (draw `d` of A plus draw `d` of B), `z` against the cell's OWN
//! 500 draws under R1 and R4; the bar of a choice = the 95th percentile over `d` of the max over the NON-DEGENERATE cells of `z(π_c(d))`, one independent permutation per cell (seed `CONSTS.choice_seed`); distinct choices
//! (equal refused count and money to 1e-6 pp in both parts) are merged; `V1` / `VC` / `V0` / `VU` by ⌈0.75 k⌉; the selection split (pick on month B, read on A); the final label with the twin rule; the 181-bar with its fallback.
//! R1 and R4 only: R2 is not read (spec § 6). No average, no verdict: a label for the critic.

use super::blocknull::sm;
use super::num::f64_from_usize;
use super::regimechecks::{kept_rows, read_text, FillsText};
use super::regimeepisodes::{merged_count, runs_of};
use super::regimelabels::{at, f6, neighbours, pct, perm, read_part, worst_dd, PartIn, NEED, PP};
use super::regimer4::{part_of_with, pooled_z, PartR4};
use super::regimer4pair::choices_of;
use crate::wickfit::io::read_fills as read_base_fills;
use crate::wickfit::regime::{Cell as GCell, Kind, CONSTS};
use crate::wickfit::regimetwins::{read_twins, twin_of, Base};
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// What to run.
pub struct Opts {
    /// the parts file of `regimenull` (`label TAB fills TAB cache`)
    pub parts: PathBuf,
    /// the v6 `regimenull` output directory (`<part>/obs.csv`, `draws-<cell>-r1|r4.f64`)
    pub null: PathBuf,
    pub out: PathBuf,
    pub cells: Vec<GCell>,
    /// the `alpha-wickfit regime` output of month A and of month B (`wall.txt` for the degenerate cells; `<part>/fills-<cell>.tsv` for the episodes and the nested suffix)
    pub gate: [Option<PathBuf>; 2],
    /// `twins-A.csv` and `twins-B.csv` of `alpha-wickfit twins`
    pub twins: [Option<PathBuf>; 2],
    /// the v5 `regimenull` output directory, for the 181-bar (every v5 cell needs its draw files, else the fallback)
    pub v5_null: Option<PathBuf>,
}

/// At least this many of `k` choices: ⌈0.75 k⌉ (4 → 3, 5 → 4, 8 → 6).
pub fn ceil75(k: usize) -> usize {
    (3 * k).div_ceil(4)
}

/// The representatives of the distinct choices: a choice joins the first earlier one whose `(refused count, money change)` per part are equal (the money to 1e-6 pp).
pub fn distinct(sig: &[Vec<(f64, f64)>]) -> Vec<usize> {
    let same = |a: &[(f64, f64)], b: &[(f64, f64)]| {
        a.len() == b.len()
            && a.iter().zip(b).all(|(x, y)| {
                x.0 == y.0 && ((x.1.is_nan() && y.1.is_nan()) || (x.1 - y.1).abs() <= 1e-6)
            })
    };
    let mut reps: Vec<usize> = Vec::new();
    for (h, s) in sig.iter().enumerate() {
        if !reps.iter().any(|&r| sig.get(r).is_some_and(|t| same(s, t))) {
            reps.push(h);
        }
    }
    reps
}

/// The step-4 label from the counts over the `k` distinct choices.
pub fn step4(k: usize, n_above: usize, n_below: usize, sign_ok: bool) -> &'static str {
    if k < 4 {
        "VU"
    } else if n_above >= ceil75(k) && sign_ok {
        "V1"
    } else if n_below >= ceil75(k) {
        "VC"
    } else {
        "V0"
    }
}

/// The tag of one bar: the purpose, the choice and the control.
fn tag(purpose: u64, h: usize, ci: usize) -> u64 {
    purpose * 1000 + u64::try_from(h).unwrap_or(0) * 10 + u64::try_from(ci).unwrap_or(0)
}

/// Per draw index `d`, the max (or min) over the cells of `z_c(π_c(d))`; `z` = (the stable key of the cell, its draws), each cell read in its own permutation of the draw indices.
pub fn extremes(z: &[(u64, &[f64])], tag: u64, maximum: bool) -> Vec<f64> {
    let nd = z.iter().map(|v| v.1.len()).min().unwrap_or(0);
    let perms: Vec<Vec<usize>> = z
        .iter()
        .map(|(key, _)| perm(nd, sm(CONSTS.choice_seed ^ tag) ^ *key))
        .collect();
    (0..nd)
        .map(|d| {
            let it = z
                .iter()
                .zip(&perms)
                .filter_map(|(v, p)| p.get(d).and_then(|&k| v.1.get(k)).copied())
                .filter(|x| x.is_finite());
            if maximum {
                it.fold(f64::NEG_INFINITY, f64::max)
            } else {
                it.fold(f64::INFINITY, f64::min)
            }
        })
        .filter(|x| x.is_finite())
        .collect()
}

type Z2 = ([f64; 2], [Vec<f64>; 2]);

/// A part's base fills for the episodes: the label, the text, (coin id, `t_in`) per row, the symbol of each coin id.
type PartText = (String, FillsText, Vec<(u32, i64)>, Vec<String>);

/// One cell read from the null dir: the parts, the pooled `z` per choice and the single-month `z` of its A and B parts.
pub struct CellData {
    pub name: String,
    pub kind: Kind,
    prs: Vec<PartR4>,
    pooled: Vec<Z2>,
    za: Vec<Z2>,
    zb: Vec<Z2>,
    /// per month: the cell has parts / at least 4 of them refuse nothing, or the cell is in none
    has: [bool; 2],
    empty: [bool; 2],
}

fn read_cell_data(
    null: &Path,
    parts: &[PartIn],
    g: &GCell,
    ch: &[(String, usize, usize)],
) -> Result<CellData> {
    let mut prs: Vec<PartR4> = Vec::with_capacity(parts.len());
    for p in parts {
        prs.push(part_of_with(null, p, &g.name, false)?.unwrap_or_default());
    }
    let (mut has, mut empty) = ([false; 2], [false; 2]);
    for mi in 0..2 {
        let pm: Vec<&PartR4> = parts
            .iter()
            .zip(&prs)
            .filter(|(p, _)| p.mi == mi)
            .map(|(_, r)| r)
            .collect();
        if let (Some(h), Some(e)) = (has.get_mut(mi), empty.get_mut(mi)) {
            *h = !pm.is_empty();
            *e = *h
                && (pm.iter().filter(|p| p.present && p.refused == 0.0).count() >= 4
                    || pm.iter().all(|p| !p.present));
        }
    }
    let z_of = |ix: &[usize]| -> Z2 {
        let v: Vec<&PartR4> = ix.iter().filter_map(|&i| prs.get(i)).collect();
        pooled_z(&v)
    };
    let pooled = ch.iter().map(|c| z_of(&[c.1, c.2])).collect();
    let za = ch.iter().map(|c| z_of(&[c.1])).collect();
    let zb = ch.iter().map(|c| z_of(&[c.2])).collect();
    Ok(CellData {
        name: g.name.clone(),
        kind: g.kind,
        prs,
        pooled,
        za,
        zb,
        has,
        empty,
    })
}

/// The degenerate cells of a gate's `wall.txt` (lines `  <cell> d/n DEGENERATE`).
pub fn degenerate_cells(wall: &str) -> BTreeSet<String> {
    wall.lines()
        .filter(|l| l.trim_end().ends_with("DEGENERATE"))
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect()
}

fn sign_same(a: f64, b: f64) -> bool {
    (a > 0.0 && b > 0.0) || (a < 0.0 && b < 0.0)
}

fn median(v: &[f64]) -> f64 {
    pct(v, 50.0)
}

/// The pooled money change (pp) of the parts of the given indices: the sum of the numerators over the sum of the denominators.
fn money(prs: &[PartR4], ix: &[usize]) -> f64 {
    let (num, den) = ix
        .iter()
        .filter_map(|&i| prs.get(i))
        .filter(|p| p.present)
        .fold((0.0, 0.0), |a, p| (a.0 + p.num, a.1 + p.den));
    if den > 0.0 {
        num / den * 100.0
    } else {
        f64::NAN
    }
}

/// Everything decided for one cell.
#[derive(Default, Clone)]
struct Verdict {
    degenerate: bool,
    empty: bool,
    /// the representative choices (indices into the choices)
    reps: Vec<usize>,
    n_above: usize,
    n_above181: Option<usize>,
    n_below: usize,
    sign_ok: bool,
    l4: &'static str,
    suffix: Vec<String>,
}

struct PickRes {
    kind: Kind,
    cell: usize,
    score: f64,
    k_b: usize,
    k_a: usize,
    n_above_a: usize,
    sign_a: f64,
    sign_b: f64,
    pass: bool,
}

/// The selection split of § 7 step 6 (pick on B alone, read on A alone), with the fourth reading's fixes.
fn split(
    cells: &[CellData],
    skip: &dyn Fn(usize) -> bool,
    ch: &[(String, usize, usize)],
) -> Vec<PickRes> {
    let mut kinds: Vec<Kind> = Vec::new();
    for c in cells {
        if !kinds.contains(&c.kind) {
            kinds.push(c.kind);
        }
    }
    let sig = |c: &CellData, mi: usize| -> Vec<Vec<(f64, f64)>> {
        ch.iter()
            .map(|h| {
                let i = if mi == 0 { h.1 } else { h.2 };
                vec![(
                    c.prs.get(i).map_or(f64::NAN, |p| p.refused),
                    c.prs.get(i).map_or(f64::NAN, |p| p.m_obs),
                )]
            })
            .collect()
    };
    let mut picks: Vec<(Kind, usize, f64, usize)> = Vec::new();
    for k in &kinds {
        let mut order: Vec<usize> = (0..cells.len())
            .filter(|&i| cells.get(i).is_some_and(|c| c.kind == *k) && !skip(i))
            .collect();
        order.sort_by(|&a, &b| {
            cells
                .get(a)
                .map(|c| &c.name)
                .cmp(&cells.get(b).map(|c| &c.name))
        });
        let mut best: Option<(usize, f64, usize)> = None;
        for i in order {
            let Some(c) = cells.get(i) else { continue };
            if !c.has[1] || c.empty[1] {
                continue;
            }
            let reps = distinct(&sig(c, 1));
            let med = |ci: usize| -> f64 {
                let z: Vec<f64> = reps
                    .iter()
                    .filter_map(|&h| c.zb.get(h).and_then(|z| z.0.get(ci)).copied())
                    .collect();
                median(&z)
            };
            let score = med(0).min(med(1));
            if score.is_finite() && best.is_none_or(|b| score > b.1) {
                best = Some((i, score, reps.len()));
            }
        }
        if let Some((i, s, kb)) = best {
            picks.push((*k, i, s, kb));
        }
    }
    // month A: the best-of-picks bar per choice, from the picks' A parts
    let mut out: Vec<PickRes> = Vec::new();
    let nch = ch.len();
    let mut bar_a = vec![[f64::NAN; 2]; nch];
    for (h, b) in bar_a.iter_mut().enumerate() {
        for (ci, x) in b.iter_mut().enumerate() {
            let z: Vec<(u64, &[f64])> = picks
                .iter()
                .enumerate()
                .filter_map(|(pi, p)| {
                    cells
                        .get(p.1)
                        .and_then(|c| c.za.get(h))
                        .and_then(|z| z.1.get(ci))
                        .map(|d| (u64::try_from(pi).unwrap_or(0), d.as_slice()))
                })
                .collect();
            *x = pct(&extremes(&z, tag(4, h, ci), true), 95.0);
        }
    }
    for (kind, i, score, k_b) in picks {
        let Some(c) = cells.get(i) else { continue };
        let reps_a = distinct(&sig(c, 0));
        let above = reps_a
            .iter()
            .filter(|&&h| {
                (0..2).all(|ci| {
                    let z = c.za.get(h).and_then(|z| z.0.get(ci)).copied();
                    let b = bar_a.get(h).and_then(|b| b.get(ci)).copied();
                    matches!((z, b), (Some(z), Some(b)) if z > b)
                })
            })
            .count();
        let pa: Vec<usize> = reps_a
            .iter()
            .filter_map(|&h| ch.get(h).map(|x| x.1))
            .collect();
        let reps_b = distinct(&sig(c, 1));
        let pb: Vec<usize> = reps_b
            .iter()
            .filter_map(|&h| ch.get(h).map(|x| x.2))
            .collect();
        let (ma, mb) = (money(&c.prs, &pa), money(&c.prs, &pb));
        let k_a = reps_a.len();
        out.push(PickRes {
            kind,
            cell: i,
            score,
            k_b,
            k_a,
            n_above_a: above,
            sign_a: ma,
            sign_b: mb,
            pass: k_a >= 4 && above >= ceil75(k_a) && sign_same(ma, mb),
        });
    }
    out
}

/// The R3 / R3b comparator of a cell in a part: (`m_p`, `dd_p`), when the variant `<cell><suffix>` is in `obs.csv`.
fn comparator(p: &PartIn, pr: &PartR4, name: &str, suffix: &str) -> Option<(f64, f64)> {
    let cv = p.vars.get(&format!("{name}{suffix}"))?;
    let v = p.vars.get(name)?;
    let num: f64 = (0..p.syms.len())
        .filter(|&k| v.nref.get(k).is_some_and(|&n| n > 0))
        .map(|k| at(&cv.net, k) - at(&p.base.net, k))
        .sum();
    let m = if pr.den > 0.0 {
        num / pr.den * 100.0
    } else {
        f64::NAN
    };
    Some((m, worst_dd(cv, p)))
}

/// Coins touched, rising and falling in a month (Δ ≥ +1 pp in ≥ 6 of the parts that refuse it / ≤ −1 pp), the rest mixed.
fn coin_counts(parts: &[PartIn], name: &str, mi: usize) -> (usize, usize, usize, usize) {
    let mut ud: HashMap<&str, (usize, usize)> = HashMap::new();
    for p in parts.iter().filter(|p| p.mi == mi) {
        let Some(v) = p.vars.get(name) else { continue };
        for (i, sym) in p.syms.iter().enumerate() {
            let cap = at(&p.cap, i);
            if v.nref.get(i).copied().unwrap_or(0) > 0 && cap > 0.0 {
                let d = (at(&v.net, i) - at(&p.base.net, i)) / cap * 100.0;
                let e = ud.entry(sym.as_str()).or_insert((0, 0));
                e.0 += usize::from(d >= PP);
                e.1 += usize::from(d <= -PP);
            }
        }
    }
    let rise = ud.values().filter(|c| c.0 >= NEED).count();
    let fall = ud.values().filter(|c| c.1 >= NEED).count();
    (ud.len(), rise, fall, ud.len().saturating_sub(rise + fall))
}

/// The distinct episodes of a cell in a month and the coins behind them: the runs of refused fills per coin (`regimeepisodes::runs_of`), the intervals of the month's parts merged per coin.
fn episodes_of(cell: &str, gate: &Path, labels: &[PartText]) -> Result<(usize, usize)> {
    let mut per_coin: BTreeMap<String, Vec<(i64, i64)>> = BTreeMap::new();
    for (label, base_text, rows, syms) in labels {
        let ct = read_text(&gate.join(label).join(format!("fills-{cell}.tsv")))?;
        let kept = kept_rows(base_text, &ct)?;
        let mut by_coin: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, r) in rows.iter().enumerate() {
            by_coin.entry(r.0).or_default().push(i);
        }
        for (coin, ix) in by_coin {
            let mut order = ix;
            order.sort_by_key(|&i| (rows.get(i).map_or(0, |r| r.1), i));
            let times: Vec<i64> = order
                .iter()
                .map(|&i| rows.get(i).map_or(0, |r| r.1))
                .collect();
            let refused: Vec<bool> = order
                .iter()
                .map(|&i| !kept.get(i).copied().unwrap_or(true))
                .collect();
            let runs = runs_of(&times, &refused);
            if runs.is_empty() {
                continue;
            }
            let sym = syms
                .get(usize::try_from(coin).unwrap_or(0))
                .cloned()
                .unwrap_or_else(|| coin.to_string());
            per_coin
                .entry(sym)
                .or_default()
                .extend(runs.iter().map(|r| (r.0, r.1)));
        }
    }
    let episodes = per_coin.values().map(|iv| merged_count(iv.clone())).sum();
    Ok((episodes, per_coin.len()))
}

fn utf(x: Option<&String>) -> &str {
    x.map_or("", String::as_str)
}

/// Amendment A2 (spec v8b): the degenerate list (`--gate-a`, `--gate-b`) and the twin lists (`--twins-a`, `--twins-b`) are inputs of the registered reading, never optional: a missing one dropped the degenerate cells or the twins from the bars and labels with no message. `--v5-null` alone may fall back (spec § 6).
pub fn require_inputs(o: &Opts) -> Result<()> {
    let given = |a: &[Option<PathBuf>; 2], i: usize| a.get(i).is_some_and(Option::is_some);
    let missing: Vec<&str> = [
        ("--gate-a", given(&o.gate, 0)),
        ("--gate-b", given(&o.gate, 1)),
        ("--twins-a", given(&o.twins, 0)),
        ("--twins-b", given(&o.twins, 1)),
    ]
    .iter()
    .filter(|x| !x.1)
    .map(|x| x.0)
    .collect();
    if !missing.is_empty() {
        bail!(
            "{} missing: the degenerate cells and the twins are inputs of the registered reading (spec v8 amendment A2), not options",
            missing.join(", ")
        );
    }
    Ok(())
}

/// The registered reading: [`require_inputs`], then [`run`]. The command `alpha-wick regimechoice` calls this.
pub fn run_registered(o: &Opts) -> Result<()> {
    require_inputs(o)?;
    run(o)
}

/// The run.
pub fn run(o: &Opts) -> Result<()> {
    let text =
        fs::read_to_string(&o.parts).with_context(|| format!("read {}", o.parts.display()))?;
    let rows: Vec<Vec<String>> = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    let mut parts: Vec<PartIn> = Vec::new();
    for r in &rows {
        parts.push(read_part(&o.null, utf(r.first()))?);
    }
    if parts.is_empty() {
        bail!("no parts in {}", o.parts.display());
    }
    let ch = choices_of(&parts)?;
    if ch.len() < 2 {
        bail!(
            "{} choices: a reading by choice needs the (base, phase) pairs",
            ch.len()
        );
    }
    // the cells: a missing file stops the reading
    let mut cells: Vec<CellData> = Vec::with_capacity(o.cells.len());
    for g in &o.cells {
        cells.push(read_cell_data(&o.null, &parts, g, &ch)?);
    }
    // the degenerate cells of either month
    let mut degen: BTreeSet<String> = BTreeSet::new();
    for g in o.gate.iter().flatten() {
        let w = g.join("wall.txt");
        degen.extend(degenerate_cells(
            &fs::read_to_string(&w).with_context(|| format!("read {}", w.display()))?,
        ));
    }
    let is_degen = |i: usize| cells.get(i).is_some_and(|c| degen.contains(&c.name));
    let nch = ch.len();
    // the 87-bar per choice and control, the VC bar (R4, min), over the non-degenerate cells
    let incl: Vec<usize> = (0..cells.len()).filter(|&i| !is_degen(i)).collect();
    // amendment A1 (spec v8b): every non-degenerate cell is present in every part (its variant in `obs.csv` with its draw files); an absent pair stops the reading, its count is printed (expected 0)
    let mut absent: Vec<String> = Vec::new();
    for &i in &incl {
        if let Some(c) = cells.get(i) {
            for (pi, pr) in c.prs.iter().enumerate() {
                if !pr.present {
                    let lab = rows
                        .get(pi)
                        .and_then(|r| r.first())
                        .map_or("?", String::as_str);
                    absent.push(format!("{} in {lab}", c.name));
                }
            }
        }
    }
    println!(
        "regimechoice: {} (cell, part) absent (expected 0)",
        absent.len()
    );
    if !absent.is_empty() {
        bail!(
            "{} (cell, part) absent from obs.csv (expected 0), e.g. {}",
            absent.len(),
            absent
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        );
    }
    let mut bar = vec![[f64::NAN; 2]; nch];
    let mut lo = vec![f64::NAN; nch];
    for h in 0..nch {
        for ci in 0..2 {
            let z: Vec<(u64, &[f64])> = incl
                .iter()
                .filter_map(|&i| {
                    cells
                        .get(i)
                        .and_then(|c| c.pooled.get(h))
                        .and_then(|z| z.1.get(ci))
                        .map(|d| (u64::try_from(i).unwrap_or(0), d.as_slice()))
                })
                .collect();
            if let Some(b) = bar.get_mut(h).and_then(|b| b.get_mut(ci)) {
                *b = pct(&extremes(&z, tag(1, h, ci), true), 95.0);
            }
            if ci == 1 {
                if let Some(l) = lo.get_mut(h) {
                    *l = pct(&extremes(&z, tag(2, h, ci), false), 5.0);
                }
            }
        }
    }
    // the 181-bar: the 94 v5 draws pooled with the v6 draws; any v5 file missing -> not built
    let mut bar181: Option<Vec<[f64; 2]>> = None;
    let mut note181 = String::from("181-bar not checked (no --v5-null)");
    if let Some(v5) = &o.v5_null {
        let built: Result<Vec<CellData>> = (|| {
            let p5: Vec<PartIn> = parts
                .iter()
                .map(|p| read_part(v5, &p.label))
                .collect::<Result<_>>()?;
            crate::wickfit::regime::grid()
                .iter()
                .map(|g| read_cell_data(v5, &p5, g, &ch))
                .collect()
        })();
        match built {
            Ok(c5) => {
                let mut b = vec![[f64::NAN; 2]; nch];
                for (h, bh) in b.iter_mut().enumerate() {
                    for (ci, x) in bh.iter_mut().enumerate() {
                        let mut z: Vec<(u64, &[f64])> = incl
                            .iter()
                            .filter_map(|&i| {
                                cells
                                    .get(i)
                                    .and_then(|c| c.pooled.get(h))
                                    .and_then(|z| z.1.get(ci))
                                    .map(|d| (u64::try_from(i).unwrap_or(0), d.as_slice()))
                            })
                            .collect();
                        z.extend(c5.iter().enumerate().filter_map(|(j, c)| {
                            c.pooled
                                .get(h)
                                .and_then(|z| z.1.get(ci))
                                .map(|d| (1000 + u64::try_from(j).unwrap_or(0), d.as_slice()))
                        }));
                        *x = pct(&extremes(&z, tag(3, h, ci), true), 95.0);
                    }
                }
                bar181 = Some(b);
                note181 = format!(
                    "181-bar built over {} v6 + {} v5 cells",
                    incl.len(),
                    c5.len()
                );
            }
            Err(e) => note181 = format!("181-bar not checked (v5 files: {e:#})"),
        }
    }
    // the twins
    let mut twin_rows = Vec::new();
    for t in o.twins.iter().flatten() {
        twin_rows.push(read_twins(t)?);
    }
    let twin_refs: Vec<&[_]> = twin_rows.iter().map(Vec::as_slice).collect();
    let twins = twin_of(&twin_refs);
    // step 4 per cell
    let mut vd: Vec<Verdict> = vec![Verdict::default(); cells.len()];
    for (i, c) in cells.iter().enumerate() {
        let Some(v) = vd.get_mut(i) else { continue };
        v.degenerate = degen.contains(&c.name);
        v.empty = c.empty.iter().any(|&e| e) || c.has.iter().any(|&h| !h);
        let sig: Vec<Vec<(f64, f64)>> = ch
            .iter()
            .map(|h| {
                [h.1, h.2]
                    .iter()
                    .map(|&i| {
                        (
                            c.prs.get(i).map_or(f64::NAN, |p| p.refused),
                            c.prs.get(i).map_or(f64::NAN, |p| p.m_obs),
                        )
                    })
                    .collect()
            })
            .collect();
        v.reps = distinct(&sig);
        let above_at = |bars: &[[f64; 2]], h: usize| -> bool {
            (0..2).all(|ci| {
                let z = c.pooled.get(h).and_then(|z| z.0.get(ci)).copied();
                let b = bars.get(h).and_then(|b| b.get(ci)).copied();
                matches!((z, b), (Some(z), Some(b)) if z > b)
            })
        };
        v.n_above = v.reps.iter().filter(|&&h| above_at(&bar, h)).count();
        v.n_above181 = bar181
            .as_ref()
            .map(|b| v.reps.iter().filter(|&&h| above_at(b, h)).count());
        v.n_below = v
            .reps
            .iter()
            .filter(|&&h| {
                matches!((c.pooled.get(h).and_then(|z| z.0.get(1)), lo.get(h)),
                    (Some(&z), Some(&l)) if z < l)
            })
            .count();
        v.sign_ok = v.reps.iter().filter(|&&h| above_at(&bar, h)).all(|&h| {
            ch.get(h).is_some_and(|x| {
                sign_same(
                    c.prs.get(x.1).map_or(f64::NAN, |p| p.m_obs),
                    c.prs.get(x.2).map_or(f64::NAN, |p| p.m_obs),
                )
            })
        });
        v.l4 = if v.degenerate {
            "degenerate"
        } else if v.empty {
            "empty"
        } else {
            step4(v.reps.len(), v.n_above, v.n_below, v.sign_ok)
        };
    }
    // step 6: the picks (twin-blind) and the month-A reading
    let picks = split(&cells, &is_degen, &ch);
    let g = &o.cells;
    let is_v1 = |vd: &[Verdict], j: usize| vd.get(j).is_some_and(|v| v.l4 == "V1");
    let is_twin = |j: usize| cells.get(j).is_some_and(|c| twins.contains_key(&c.name));
    // suffixes and the final labels of the V1 cells
    let mut bases: Vec<(usize, Base)> = Vec::new();
    let mut nested_note = String::from("nested: not checked (no --gate-a / --gate-b)");
    if o.gate.iter().all(Option::is_some) {
        nested_note = String::from("nested: checked on the kept fills of the gate files");
        for (pi, r) in rows.iter().enumerate() {
            bases.push((pi, Base::of(&read_base_fills(Path::new(utf(r.get(1))))?)?));
        }
    }
    let mut finals: Vec<String> = vec![String::new(); cells.len()];
    for i in 0..cells.len() {
        let Some(c) = cells.get(i) else { continue };
        if !is_v1(&vd, i) {
            if let Some(f) = finals.get_mut(i) {
                *f = vd.get(i).map_or(String::new(), |v| v.l4.to_string());
            }
            continue;
        }
        let nb = neighbours(g, i);
        let mut suf: Vec<String> = Vec::new();
        if !nb.iter().any(|&j| is_v1(&vd, j) && !is_twin(j)) {
            suf.push("isolated".to_string());
        }
        let pick = picks.iter().find(|p| p.cell == i);
        if pick.is_some() {
            let beat = |suffix: &str, h: usize| -> Option<bool> {
                let x = ch.get(h)?;
                let mut all = true;
                for pi in [x.1, x.2] {
                    let (p, pr) = (parts.get(pi)?, c.prs.get(pi)?);
                    let (m, dd) = comparator(p, pr, &c.name, suffix)?;
                    all &= pr.m_obs > m && pr.dd_obs < dd;
                }
                Some(all)
            };
            let reps = vd.get(i).map_or(Vec::new(), |v| v.reps.clone());
            let res: Vec<(Option<bool>, Option<bool>)> = reps
                .iter()
                .map(|&h| (beat("-r3", h), beat("-r3b", h)))
                .collect();
            if res.iter().any(|r| r.0.is_none() || r.1.is_none()) {
                suf.push("R3 / R3b not run".to_string());
            } else {
                let n = res
                    .iter()
                    .filter(|r| r.0 == Some(true) && r.1 == Some(true))
                    .count();
                if n < ceil75(reps.len()) {
                    suf.push("vol-proxy".to_string());
                }
            }
        }
        for &j in &nb {
            if !is_v1(&vd, j) || is_twin(j) {
                continue;
            }
            let Some(nc) = cells.get(j) else { continue };
            if bases.is_empty() {
                break;
            }
            // c is nested in j: every fill j kept, c kept too (c refuses a subset of j's refusals), in every part; equal sets: the later cell is the nested one
            let mut sub = true;
            let mut equal = true;
            for (pi, b) in &bases {
                let (Some(r), Some(gm)) = (
                    rows.get(*pi),
                    o.gate
                        .get(parts.get(*pi).map_or(0, |p| p.mi))
                        .and_then(Option::as_ref),
                ) else {
                    sub = false;
                    break;
                };
                let lab = utf(r.first());
                let kc = b.kept(&gm.join(lab).join(format!("fills-{}.tsv", c.name)))?;
                let kn = b.kept(&gm.join(lab).join(format!("fills-{}.tsv", nc.name)))?;
                sub &= kn.iter().zip(&kc).all(|(n, c)| n <= c);
                equal &= kn == kc;
            }
            if sub && (!equal || i > j) {
                suf.push(format!("nested in {}", nc.name));
            }
        }
        let twin = twins.get(&c.name);
        let base_label = if let Some((v5, j)) = twin {
            suf.push(format!("twin of v5 {v5} (J {})", f6(*j)));
            format!("re-reading of v5 {v5}")
        } else if let Some(p) = pick {
            if p.pass {
                "V1".to_string()
            } else {
                "V1 (failed split)".to_string()
            }
        } else {
            "V1 (not split-checked)".to_string()
        };
        let v = vd.get(i).cloned().unwrap_or_default();
        let fin = match v.n_above181 {
            Some(n) if n < ceil75(v.reps.len()) => {
                "not decided (above the 87-bar only)".to_string()
            }
            Some(_) => base_label,
            None => format!("{base_label}; 181-bar not checked"),
        };
        if let Some(f) = finals.get_mut(i) {
            *f = fin;
        }
        if let Some(x) = vd.get_mut(i) {
            x.suffix = suf;
        }
    }
    // the episodes per cell and month, when the gate files are there
    let mut epi: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    if o.gate.iter().all(Option::is_some) {
        for mi in 0..2 {
            let Some(Some(gm)) = o.gate.get(mi) else {
                continue;
            };
            let all_labels: Vec<PartText> = {
                let mut v = Vec::new();
                for (pi, r) in rows.iter().enumerate() {
                    if parts.get(pi).map(|p| p.mi) != Some(mi) {
                        continue;
                    }
                    let path = PathBuf::from(utf(r.get(1)));
                    let ft = read_text(&path)?;
                    let ff = super::io::read_fills(&path)?;
                    let rr: Vec<(u32, i64)> = ff.rows.iter().map(|x| (x.coin, x.t_in)).collect();
                    let mut syms: Vec<String> = Vec::new();
                    for (k, s) in &ff.syms {
                        let ix = usize::try_from(*k).unwrap_or(0);
                        if syms.len() <= ix {
                            syms.resize(ix + 1, String::new());
                        }
                        if let Some(x) = syms.get_mut(ix) {
                            x.clone_from(s);
                        }
                    }
                    v.push((utf(r.first()).to_string(), ft, rr, syms));
                }
                v
            };
            for (i, c) in cells.iter().enumerate() {
                if is_v1(&vd, i) {
                    epi.insert((i, mi), episodes_of(&c.name, gm, &all_labels)?);
                }
            }
        }
    }
    write_files(
        o,
        &parts,
        &ch,
        &cells,
        &vd,
        &finals,
        &bar,
        &lo,
        bar181.as_deref(),
        &picks,
        &epi,
        &degen,
        &twins,
        &note181,
        &nested_note,
    )?;
    let n = |l: &str| vd.iter().filter(|v| v.l4 == l).count();
    println!(
        "regimechoice: {} cells, {} choices, V1 {} VC {} V0 {} VU {} empty {} degenerate {}; {}",
        cells.len(),
        ch.len(),
        n("V1"),
        n("VC"),
        n("V0"),
        n("VU"),
        n("empty"),
        n("degenerate"),
        note181
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_files(
    o: &Opts,
    parts: &[PartIn],
    ch: &[(String, usize, usize)],
    cells: &[CellData],
    vd: &[Verdict],
    finals: &[String],
    bar: &[[f64; 2]],
    lo: &[f64],
    bar181: Option<&[[f64; 2]]>,
    picks: &[PickRes],
    epi: &HashMap<(usize, usize), (usize, usize)>,
    degen: &BTreeSet<String>,
    twins: &BTreeMap<String, (String, f64)>,
    note181: &str,
    nested_note: &str,
) -> Result<()> {
    fs::create_dir_all(&o.out)?;
    let mut bc = String::from("choice,control,bar87,bar181,vc_lo_bar\n");
    for (h, c) in ch.iter().enumerate() {
        for (ci, name) in ["R1", "R4"].iter().enumerate() {
            let _ = writeln!(
                bc,
                "{},{name},{},{},{}",
                c.0,
                f6(bar
                    .get(h)
                    .and_then(|b| b.get(ci))
                    .copied()
                    .unwrap_or(f64::NAN)),
                f6(bar181
                    .and_then(|b| b.get(h))
                    .and_then(|b| b.get(ci))
                    .copied()
                    .unwrap_or(f64::NAN)),
                if ci == 1 {
                    f6(lo.get(h).copied().unwrap_or(f64::NAN))
                } else {
                    String::new()
                }
            );
        }
    }
    fs::write(o.out.join("choice-bars.csv"), bc)?;
    let mut zc = String::from("cell,choice,representative,refused_A,refused_B,m_A,m_B,z_r1,z_r4,above_87,above_181,below_vc\n");
    let mut cc = String::from("cell,concept,l4,final,suffix,k,above_87,above_181,below_vc,sign_ok,degenerate,empty,episodes_A,coins_A,episodes_B,coins_B\n");
    let mut pc = String::from("cell,part,present,refused,refused_share,m_obs,coins_touched_month,rise_month,fall_month,mixed_month\n");
    for (i, c) in cells.iter().enumerate() {
        let Some(v) = vd.get(i) else { continue };
        for (h, x) in ch.iter().enumerate() {
            let z = c.pooled.get(h);
            let (z1, z4) = (
                z.and_then(|z| z.0.first()).copied().unwrap_or(f64::NAN),
                z.and_then(|z| z.0.get(1)).copied().unwrap_or(f64::NAN),
            );
            let ab = |b: Option<&[[f64; 2]]>| {
                b.and_then(|b| b.get(h))
                    .is_some_and(|b| z1 > b[0] && z4 > b[1])
            };
            let (pa, pb) = (c.prs.get(x.1), c.prs.get(x.2));
            let _ = writeln!(
                zc,
                "{},{},{},{},{},{},{},{},{},{},{},{}",
                c.name,
                x.0,
                v.reps.contains(&h),
                pa.map_or(f64::NAN, |p| p.refused),
                pb.map_or(f64::NAN, |p| p.refused),
                f6(pa.map_or(f64::NAN, |p| p.m_obs)),
                f6(pb.map_or(f64::NAN, |p| p.m_obs)),
                f6(z1),
                f6(z4),
                ab(Some(bar)),
                ab(bar181),
                lo.get(h).is_some_and(|&l| z4 < l)
            );
        }
        let (e0, e1) = (epi.get(&(i, 0)), epi.get(&(i, 1)));
        let _ = writeln!(
            cc,
            "{},{:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            c.name,
            c.kind,
            v.l4,
            finals.get(i).map_or("", String::as_str),
            v.suffix.join(" | "),
            v.reps.len(),
            v.n_above,
            v.n_above181.map_or("n/a".to_string(), |n| n.to_string()),
            v.n_below,
            v.sign_ok,
            v.degenerate,
            v.empty,
            e0.map_or("n/a".to_string(), |e| e.0.to_string()),
            e0.map_or("n/a".to_string(), |e| e.1.to_string()),
            e1.map_or("n/a".to_string(), |e| e.0.to_string()),
            e1.map_or("n/a".to_string(), |e| e.1.to_string())
        );
        for (pi, p) in parts.iter().enumerate() {
            let Some(pr) = c.prs.get(pi) else { continue };
            let fills: usize = p.base.fills.iter().sum();
            let (t, r, f, m) = coin_counts(parts, &c.name, p.mi);
            let _ = writeln!(
                pc,
                "{},{},{},{},{},{},{t},{r},{f},{m}",
                c.name,
                p.label,
                pr.present,
                pr.refused,
                f6(if fills > 0 {
                    pr.refused / f64_from_usize(fills)
                } else {
                    f64::NAN
                }),
                f6(pr.m_obs)
            );
        }
    }
    fs::write(o.out.join("choice-z.csv"), zc)?;
    fs::write(o.out.join("choice-cells.csv"), cc)?;
    fs::write(o.out.join("choice-parts.csv"), pc)?;
    let mut sp = String::from("concept,pick,score_B,k_B,k_A,above_A,money_A_pp,money_B_pp,pass\n");
    for p in picks {
        let _ = writeln!(
            sp,
            "{:?},{},{},{},{},{},{},{},{}",
            p.kind,
            cells.get(p.cell).map_or("", |c| c.name.as_str()),
            f6(p.score),
            p.k_b,
            p.k_a,
            p.n_above_a,
            f6(p.sign_a),
            f6(p.sign_b),
            p.pass
        );
    }
    fs::write(o.out.join("choice-split.csv"), sp)?;
    let mut md =
        String::from("# Reading by choice (spec v8 § 7), a label for the critic, no verdict\n\n");
    let _ = writeln!(
        md,
        "{} cells, {} choices, {} parts. {note181}. {nested_note}.",
        cells.len(),
        ch.len(),
        parts.len()
    );
    let _ = writeln!(
        md,
        "Degenerate cells (out of the bar, the labels and the picks): {}.\n",
        if degen.is_empty() {
            "none read".to_string()
        } else {
            degen.iter().cloned().collect::<Vec<_>>().join(", ")
        }
    );
    let (mut new, mut re) = (Vec::new(), Vec::new());
    for (i, c) in cells.iter().enumerate() {
        let Some(f) = finals.get(i) else { continue };
        if vd.get(i).is_some_and(|v| v.l4 == "V1") {
            let line = format!(
                "{} — {f}{}",
                c.name,
                vd.get(i).map_or(String::new(), |v| if v.suffix.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", v.suffix.join(" | "))
                })
            );
            if twins.contains_key(&c.name) {
                re.push(line)
            } else {
                new.push(line)
            }
        }
    }
    let _ = writeln!(
        md,
        "V1 cells of step 4: {} new, {} re-readings of v5.\n",
        new.len(),
        re.len()
    );
    for l in new.iter().chain(&re) {
        let _ = writeln!(md, "* {l}");
    }
    fs::write(o.out.join("choice.md"), md)?;
    Ok(())
}
