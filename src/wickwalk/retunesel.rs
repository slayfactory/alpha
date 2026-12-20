//! TK-1125 retune reducer, part 3 (SPEC § 5 – § 6): the score S, the admission guards (a) – (h), the seed score, the plateau, the ring and the leave-one-month-out of the whole selection.
//!
//! Owner: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «обязательно прогоняй не по одному гиперпараметру а по много сразу тоже».
//! Everything reads the block sums of `retunebook::scan_stats` (one pass over the book): no day row is kept here. The readings of the spec that the text leaves open are named in the doc of the function
//! that takes them (ours, flagged in `report.md`): a – e hold in EVERY phase of the cell («all phases of the stage»), (h) reads the median over the cell's phases (the control's guard is 0.9 × the median of ITS phases),
//! the lower median is «the 16th of 32», a half-step is half a level of stage 1.

use super::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use super::retunebook::{parse_num, PhaseStat, StatMap};
use super::retunesens::{sensitivity, SRow, Sens};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

/// One cell of the grid (a row of `cells.tsv`, `book-schema.md`).
#[derive(Clone, Debug, Default)]
pub struct CellDef {
    pub id: String,
    /// `s1` | `s1b` | `s2` | `ring` | `s3` | `ctrl`, from the driver's `group` (`s1`, `prof:<centre>`, `s2:<region>`, `ring:<candidate>`, `s3:…`, `ctrl`)
    pub stage: String,
    /// the base KIND, `R2` | `R3` (the prefix of the driver's base string)
    pub base: String,
    /// the driver's full base string (`r3:0.33:2:1:0;np=1`)
    pub base_full: String,
    /// the driver's `canon` (equal = the same trial)
    pub canon: String,
    /// the entry-point index (`ep`) of a stage-1 cell, empty outside the crossed design
    pub entry: String,
    pub region: String,
    pub parent: String,
    pub paxis: String,
    pub ctrl: String,
    /// the hash of the cell's fill set, put in by the report from the book's `fp_in`
    pub fillset: String,
    /// the parts (phases) the book header of this cell's stage lists (`phases=`), put in by the report; a cell with fewer fails admission (p)
    pub want_phases: Vec<String>,
    /// level per axis in `Cells::axes` order; -1 = the axis is inert (or off the grid) for this cell; a stage-2 cell holds the FINE coordinate (the rank of its value inside the region)
    pub ax: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct Cells {
    pub axes: Vec<String>,
    pub defs: Vec<CellDef>,
    /// what the reader could not resolve (a profile whose centre is not in the file, …); printed on top of the report
    pub notes: Vec<String>,
}

fn split_tsv(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::trim).collect())
        .collect()
}

fn col_of(head: &[&str], name: &str) -> Option<usize> {
    head.iter().position(|h| *h == name)
}

/// `group` → (stage, tail). The groups of `alpha-wickentry retune gen`: `joint:<stage>:<id>` (the default group of `--kind joint`) belongs to the stage `edge`, like `edge:…`.
fn split_group(g: &str, ctx: &dyn Fn() -> String) -> Result<(String, String)> {
    let (k, t) = g.split_once(':').unwrap_or((g, ""));
    let stage = match k {
        "s1" | "ctrl" | "s2" | "s3" | "ring" | "edge" => k,
        "prof" => "s1b",
        "joint" => "edge",
        _ => bail!(
            "{}: group {g:?} (s1, ctrl, prof:<centre>, s2:<region>, ring:<candidate>, edge:<centre>, joint:<centre>, s3:…)",
            ctx()
        ),
    };
    Ok((stage.to_string(), t.to_string()))
}

/// The base KIND of the driver's base string (`r3:…` / `r2:…`; a plain `R2` / `R3` is read too).
fn base_kind(b: &str) -> Option<&'static str> {
    let k = b
        .split([':', ';'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match k.as_str() {
        "r3" => Some("R3"),
        "r2" => Some("R2"),
        _ => None,
    }
}

/// `cells.tsv` of the driver: `cell group base [canon ep fpt name|ctrl]` + `L_<axis>` (level index, -1 inert, -2 off the grid) + `V_<axis>` (the level's value). `prefix` goes before every cell id
/// (and before the `parent` of a profile / ring cell that is in the same file). The base kind axis `B0` is set from the base string (R3 = 0, R2 = 1: the levels `r3,r2` of `axes.tsv`) and added when the file
/// has no `L_B0`; the axes named in `r3_inert` get -1 on an R3 cell. Stage-2 cells hold the fine coordinate of every axis that varies inside their region, as the dense rank of `V_<axis>`.
pub fn read_cells(path: &Path, r3_inert: &[String], prefix: &str) -> Result<Cells> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let rows = split_tsv(&text);
    let (head, body) = rows
        .split_first()
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?;
    let need =
        |n: &str| col_of(head, n).ok_or_else(|| anyhow!("{}: no column {n}", path.display()));
    let (c_id, c_group, c_base) = (need("cell")?, need("group")?, need("base")?);
    let (c_canon, c_ep) = (col_of(head, "canon"), col_of(head, "ep"));
    let c_name = col_of(head, "name").or_else(|| col_of(head, "ctrl"));
    let l_cols: Vec<(usize, String, Option<usize>)> = head
        .iter()
        .enumerate()
        .filter_map(|(i, h)| {
            h.strip_prefix("L_")
                .map(|n| (i, n.to_string(), col_of(head, &format!("V_{n}"))))
        })
        .collect();
    let mut axes: Vec<String> = l_cols.iter().map(|c| c.1.clone()).collect();
    let has_b0 = axes.iter().any(|a| a == "B0");
    if !has_b0 {
        axes.push("B0".to_string());
    }
    let b0_ix = axes.iter().position(|a| a == "B0").unwrap_or(0);
    let inert: Vec<usize> = axes
        .iter()
        .enumerate()
        .filter(|(_, a)| r3_inert.contains(a))
        .map(|(i, _)| i)
        .collect();
    let mut defs: Vec<CellDef> = Vec::with_capacity(body.len());
    // stage-2 values of the axes by region, to rank
    let mut vals: BTreeMap<(String, usize), Vec<(usize, f64)>> = BTreeMap::new();
    for (n, r) in body.iter().enumerate() {
        let g = |i: Option<usize>| i.and_then(|k| r.get(k)).copied().unwrap_or("");
        let ctx = || format!("{} row {}", path.display(), n + 2);
        let id = g(Some(c_id));
        if id.is_empty() {
            bail!("{}: a row has no cell id", ctx());
        }
        let (stage, tail) = split_group(g(Some(c_group)), &ctx)?;
        let base_full = g(Some(c_base)).to_string();
        let kind = base_kind(&base_full)
            .ok_or_else(|| anyhow!("{}: base {base_full:?} is neither r3:… nor r2:…", ctx()))?;
        let ep = parse_num(g(c_ep)).unwrap_or(f64::NAN);
        let mut d = CellDef {
            id: format!("{prefix}{id}"),
            stage: stage.clone(),
            base: kind.to_string(),
            base_full,
            canon: g(c_canon).to_string(),
            entry: if ep >= 0.0 {
                format!("{ep:.0}")
            } else {
                String::new()
            },
            ctrl: if stage == "ctrl" {
                g(c_name).to_string()
            } else {
                String::new()
            },
            ax: vec![-1; axes.len()],
            ..CellDef::default()
        };
        match stage.as_str() {
            "s2" | "s3" => d.region = tail,
            // the raw text of the group: resolved against the other stage files by `merge_cells`
            "s1b" | "ring" | "edge" => d.parent = tail,
            _ => {}
        }
        if stage == "ctrl" && d.ctrl.is_empty() {
            d.ctrl = format!("ctrl-{id}");
        }
        for (k, (i, _, vcol)) in l_cols.iter().enumerate() {
            let s = g(Some(*i));
            let v = if s.is_empty() || s == "-" {
                -1
            } else {
                s.parse::<i32>()
                    .with_context(|| format!("{}: axis level {s:?}", ctx()))?
                    .max(-1)
            };
            if let Some(slot) = d.ax.get_mut(k) {
                *slot = v;
            }
            if stage == "s2" {
                if let Ok(x) = parse_num(g(*vcol)) {
                    if !x.is_nan() {
                        vals.entry((d.region.clone(), k))
                            .or_default()
                            .push((defs.len(), x));
                    }
                }
            }
        }
        if let Some(slot) = d.ax.get_mut(b0_ix) {
            *slot = i32::from(kind == "R2");
        }
        if kind == "R3" {
            for &i in &inert {
                if let Some(slot) = d.ax.get_mut(i) {
                    *slot = -1;
                }
            }
        }
        defs.push(d);
    }
    // the fine coordinate of a stage-2 cell: the dense rank of its value among the distinct values of its region (an axis that does not vary in the region keeps its level)
    for ((_, k), v) in &vals {
        let mut distinct: Vec<f64> = v.iter().map(|x| x.1).collect();
        distinct.sort_by(f64::total_cmp);
        distinct.dedup_by(|a, b| a.total_cmp(b).is_eq());
        if distinct.len() < 2 {
            continue;
        }
        for (di, x) in v {
            let rank = distinct
                .iter()
                .position(|y| y.total_cmp(x).is_eq())
                .unwrap_or(0);
            if let Some(slot) = defs.get_mut(*di).and_then(|d| d.ax.get_mut(*k)) {
                *slot = i32::try_from(rank).unwrap_or(i32::MAX);
            }
        }
    }
    let mut seen: HashMap<&str, ()> = HashMap::new();
    for d in &defs {
        if seen.insert(d.id.as_str(), ()).is_some() {
            bail!("{}: cell {} twice", path.display(), d.id);
        }
    }
    Ok(Cells {
        axes,
        defs,
        notes: Vec::new(),
    })
}

/// The axis a profile cell varies = the one axis on which it differs from its centre (`prof:<centre>`); a centre that is not in the file leaves `paxis` empty and a note.
pub fn resolve_profiles(cells: &mut Cells) {
    let index: HashMap<String, usize> = cells
        .defs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.clone(), i))
        .collect();
    let mut notes: Vec<String> = Vec::new();
    let mut unresolved = 0usize;
    let mut paxes: Vec<(usize, String)> = Vec::new();
    for (i, d) in cells.defs.iter().enumerate() {
        if d.stage != "s1b" {
            continue;
        }
        let centre = index.get(&d.parent).and_then(|&j| cells.defs.get(j));
        let diff: Vec<usize> = match centre {
            Some(c) => (0..cells.axes.len())
                .filter(|&a| d.ax.get(a) != c.ax.get(a))
                .collect(),
            None => Vec::new(),
        };
        match diff.as_slice() {
            [a] => {
                if let Some(n) = cells.axes.get(*a) {
                    paxes.push((i, n.clone()));
                }
            }
            _ => unresolved += 1,
        }
    }
    for (i, n) in paxes {
        if let Some(d) = cells.defs.get_mut(i) {
            d.paxis = n;
        }
    }
    if unresolved > 0 {
        notes.push(format!(
            "{unresolved} profile cell(s) (`prof:<centre>`) have no resolvable varied axis (the centre is not a cell of the same file, or the cell differs from it on ≠ 1 axes): left out of § 5"
        ));
    }
    cells.notes.extend(notes);
}

/// The cells of several stage files as one set (axes by name; ids already carry their `prefix`); a `parent` that names no cell of its own file but exactly one cell of another is pointed at it.
pub fn merge_cells(parts: Vec<Cells>) -> Cells {
    let mut axes: Vec<String> = Vec::new();
    for p in &parts {
        for a in &p.axes {
            if !axes.contains(a) {
                axes.push(a.clone());
            }
        }
    }
    let mut out = Cells {
        axes: axes.clone(),
        defs: Vec::new(),
        notes: Vec::new(),
    };
    for p in parts {
        let map: Vec<usize> = p
            .axes
            .iter()
            .map(|a| axes.iter().position(|x| x == a).unwrap_or(0))
            .collect();
        for mut d in p.defs {
            let mut ax = vec![-1; axes.len()];
            for (k, v) in d.ax.iter().enumerate() {
                if let Some(slot) = map.get(k).and_then(|&t| ax.get_mut(t)) {
                    *slot = *v;
                }
            }
            d.ax = ax;
            out.defs.push(d);
        }
        out.notes.extend(p.notes);
    }
    // a `parent` (the text after `prof:` / `ring:`) names a cell of a stage file: `<stage>:<id>` as it stands, or a plain id. The plain ids of two stages collide, so a plain id is looked up among the
    // cells that can be a centre / candidate (`prof`: s1, ctrl, s2; `ring`: s2) of every file first, and only when that is not one cell the own file's id is taken
    let ids: HashMap<String, usize> = out
        .defs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.clone(), i))
        .collect();
    let mut fixes: Vec<(usize, String)> = Vec::new();
    let mut ambiguous: Vec<String> = Vec::new();
    for (i, d) in out.defs.iter().enumerate() {
        if d.parent.is_empty() {
            continue;
        }
        let tail = d.parent.clone();
        let own =
            d.id.rsplit_once(':')
                .map(|(a, _)| format!("{a}:"))
                .unwrap_or_default();
        let kinds: &[&str] = if d.stage == "ring" || d.stage == "edge" {
            &["s2"]
        } else {
            &["s1", "ctrl", "s2"]
        };
        let hits: Vec<&CellDef> = out
            .defs
            .iter()
            .filter(|c| {
                kinds.contains(&c.stage.as_str())
                    && (c.id == tail || c.id.ends_with(&format!(":{tail}")))
            })
            .collect();
        let own_id = format!("{own}{tail}");
        let resolved = if tail.contains(':') && ids.contains_key(&tail) {
            tail.clone()
        } else if let [one] = hits.as_slice() {
            one.id.clone()
        } else {
            if hits.len() > 1 {
                ambiguous.push(tail.clone());
            }
            own_id
        };
        fixes.push((i, resolved));
    }
    for (i, p) in fixes {
        if let Some(d) = out.defs.get_mut(i) {
            d.parent = p;
        }
    }
    ambiguous.sort();
    ambiguous.dedup();
    if !ambiguous.is_empty() {
        out.notes.push(format!(
            "the centre / candidate id(s) {} of `prof:` / `ring:` match cells of several stage files: write `prof:<stage>:<id>` (the stage = the book's `stage=`); the own file's cell is taken meanwhile",
            ambiguous.join(", ")
        ));
    }
    resolve_profiles(&mut out);
    out
}

/// The best coins of a (cell, phase, span): the count of coins traded and the net of the three best.
#[derive(Clone, Debug)]
pub struct C3 {
    pub coins: f64,
    pub top1: f64,
    pub top1_sym: String,
    pub top3: f64,
}

pub type Coin3 = HashMap<(String, String, String), C3>;

/// `coin3.tsv`: `cell phase span coins c1_sym c1_net c2_sym c2_net c3_sym c3_net`; `span` is a calendar key (`2026-10`) or `tune` (all tune blocks together). A missing 2nd / 3rd coin is 0.
pub fn read_coin3(path: &Path) -> Result<Coin3> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let rows = split_tsv(&text);
    let (head, body) = rows
        .split_first()
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?;
    let need =
        |n: &str| col_of(head, n).ok_or_else(|| anyhow!("{}: no column {n}", path.display()));
    let (c_cell, c_ph, c_sp, c_n) = (need("cell")?, need("phase")?, need("span")?, need("coins")?);
    let (c1s, c1n, c2n, c3n) = (
        need("c1_sym")?,
        need("c1_net")?,
        need("c2_net")?,
        need("c3_net")?,
    );
    let mut out = Coin3::new();
    for r in body {
        let g = |i: usize| r.get(i).copied().unwrap_or("");
        let n = |i: usize| parse_num(g(i)).map(|v| if v.is_nan() { 0.0 } else { v });
        let (t1, t2, t3) = (n(c1n)?, n(c2n)?, n(c3n)?);
        out.insert(
            (
                g(c_cell).to_string(),
                g(c_ph).to_string(),
                g(c_sp).to_string(),
            ),
            C3 {
                coins: parse_num(g(c_n))?,
                top1: t1,
                top1_sym: g(c1s).to_string(),
                top3: t1 + t2 + t3,
            },
        );
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct Cfg {
    pub d0: f64,
    pub guard_r2: f64,
    pub guard_r3: f64,
    pub min_pos_per30: f64,
    pub how3_share_max: f64,
    pub how3_net_max: f64,
    pub ovl_flag: f64,
    pub unknown_passes: bool,
    pub seed_min_admitted: usize,
    pub seed_max: usize,
    pub seed_l1_half: f64,
    pub block_full: f64,
    pub spike: f64,
    pub carry_max: usize,
    pub cand_min_l1: i32,
    pub filter_axes: Vec<String>,
    pub max_filter_in_six: usize,
}

impl Cfg {
    pub fn spec(d0: f64, guard_r2: f64, guard_r3: f64) -> Cfg {
        Cfg {
            d0,
            guard_r2,
            guard_r3,
            min_pos_per30: 100.0,
            how3_share_max: 5.0,
            how3_net_max: 10.0,
            ovl_flag: 2.0,
            unknown_passes: false,
            seed_min_admitted: 25,
            seed_max: 3,
            seed_l1_half: 3.0,
            block_full: 0.9,
            spike: 1.5,
            carry_max: 3,
            cand_min_l1: 0,
            filter_axes: ["K1", "K2", "K3", "K4", "K5"].map(String::from).to_vec(),
            max_filter_in_six: 2,
        }
    }
}

/// The admission conditions of § 6.1; `None` = not computable from the book (an absent column or file).
#[derive(Clone, Debug, Default)]
pub struct Adm {
    pub a: Option<bool>,
    pub b: Option<bool>,
    pub c: Option<bool>,
    pub d: Option<bool>,
    pub e: Option<bool>,
    pub h: Option<bool>,
    /// (p): every phase the book header lists has rows for the cell (`None` = the header lists none, so it cannot be checked)
    pub p: Option<bool>,
    /// (f): more than 2 % of the fills lie in a coin's overlapping windows (a mark, not a bar)
    pub f_flag: Option<bool>,
    pub ok: bool,
}

#[derive(Clone, Debug)]
pub struct Scored {
    pub s: f64,
    pub s_mean: f64,
    /// median over phases of m(p, b) per tune block (the block order of `tune`)
    pub m_med: Vec<f64>,
    /// the index (in `tune`) of the block with the lowest `m_med`
    pub min_block: usize,
    /// lowest / highest over phases of the per-phase minimum over blocks
    pub band: (f64, f64),
    pub n_phases: usize,
    /// net $ per 1 000 $ of mean open notional pooled over the tune blocks, median over phases
    pub ratio: f64,
    pub netted_pct: f64,
    pub coins: f64,
    pub net: f64,
    /// positions per 30 days of every (phase, tune block) of the cell: the lowest and the median (bar (b) reads the lowest; printed whatever the bar is)
    pub pos30_min: f64,
    pub pos30_med: f64,
    pub adm: Adm,
}

pub fn median(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n == 0 {
        return f64::NAN;
    }
    let hi = s.get(n / 2).copied().unwrap_or(f64::NAN);
    if n % 2 == 1 {
        hi
    } else {
        (hi + s.get(n / 2 - 1).copied().unwrap_or(f64::NAN)) / 2.0
    }
}

/// The `q`-th percentile (0 – 100) with linear interpolation between the order statistics (numpy's default).
pub fn percentile(v: &[f64], q: f64) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    if s.is_empty() {
        return f64::NAN;
    }
    let pos = q / 100.0 * f64_from_usize(s.len() - 1);
    let lo = usize_from_f64(pos.floor());
    let frac = pos - pos.floor();
    let a = s.get(lo).copied().unwrap_or(f64::NAN);
    let b = s.get(lo + 1).copied().unwrap_or(a);
    a + (b - a) * frac
}

fn all_phases(v: &[Option<bool>]) -> Option<bool> {
    if v.contains(&Some(false)) {
        Some(false)
    } else if v.is_empty() || v.contains(&None) {
        None
    } else {
        Some(true)
    }
}

fn known(ok: bool, x: f64) -> Option<bool> {
    if x.is_nan() {
        None
    } else {
        Some(ok)
    }
}

struct PhaseOut {
    m: Vec<f64>,
    /// positions per 30 days of each tune block
    pos30: Vec<f64>,
    a: Option<bool>,
    b: Option<bool>,
    c: Option<bool>,
    d: Option<bool>,
    e: Option<bool>,
    ovl_pct: f64,
    ratio: f64,
    netted_pct: f64,
    net: f64,
}

fn phase_out(
    cfg: &Cfg,
    cell: &str,
    phase: &str,
    ps: &PhaseStat,
    tune: &[usize],
    coin3: &Coin3,
) -> Option<PhaseOut> {
    let bl: Vec<&super::retunebook::BlockStat> =
        tune.iter().filter_map(|&i| ps.blocks.get(i)).collect();
    if bl.len() != tune.len() || bl.is_empty() {
        return None;
    }
    let m: Vec<f64> = bl
        .iter()
        .map(|b| 100.0 * b.net * 30.0 / (f64_from_i64(b.days.max(1)) * cfg.d0))
        .collect();
    let sum =
        |f: &dyn Fn(&super::retunebook::BlockStat) -> f64| bl.iter().map(|b| f(b)).sum::<f64>();
    let pos30: Vec<f64> = bl
        .iter()
        .map(|b| b.pos * 30.0 / f64_from_i64(b.days.max(1)))
        .collect();
    let (pos_ok, a_ok) = (
        bl.iter()
            .all(|b| b.pos * 30.0 >= cfg.min_pos_per30 * f64_from_i64(b.days)),
        bl.iter().all(|b| b.net >= 0.0),
    );
    let net = sum(&|b| b.net);
    let (fills, h3f, h3n, ovl, h21f) = (
        sum(&|b| b.fills),
        sum(&|b| b.how3_fills),
        sum(&|b| b.how3_net),
        sum(&|b| b.ovl_fills),
        sum(&|b| b.how21_fills),
    );
    let (open_s, days) = (
        sum(&|b| b.open_usd_s),
        bl.iter().map(|b| b.days).sum::<i64>(),
    );
    let peak = bl.iter().fold(0.0f64, |acc, b| {
        if acc.is_nan() || b.peak.is_nan() {
            f64::NAN
        } else {
            acc.max(b.peak)
        }
    });
    let mean_open = open_s / (86_400.0 * f64_from_i64(days.max(1)));
    let d_ok = h3f <= cfg.how3_share_max / 100.0 * fills
        && (h3n.abs() <= cfg.how3_net_max / 100.0 * net.abs());
    // (c): the pooled `coin3` row when it is given; else the sum over the tune blocks of the book's own `no_top3` (net without the block's three best coins) — never above the pooled number, so a pass is a pass
    let nt3 = sum(&|b| b.no_top3);
    let c = match coin3.get(&(cell.to_string(), phase.to_string(), "tune".to_string())) {
        Some(c) => Some(net - c.top3 >= 0.0),
        None => known(nt3 >= 0.0, nt3),
    };
    Some(PhaseOut {
        m,
        pos30,
        a: Some(a_ok),
        b: Some(pos_ok),
        c,
        d: known(d_ok, h3f + h3n + fills),
        e: known(peak <= cfg.d0 + 1e-9, peak),
        ovl_pct: if fills > 0.0 {
            100.0 * ovl / fills
        } else {
            f64::NAN
        },
        ratio: if mean_open > 0.0 {
            1000.0 * net / mean_open
        } else {
            f64::NAN
        },
        netted_pct: if fills > 0.0 {
            100.0 * h21f / fills
        } else {
            f64::NAN
        },
        net,
    })
}

/// The score and the admission of one cell over the tune blocks `tune` (indices into the spans of the book).
///
/// S = median over phases of (the lowest of the blocks' m(p, b)) − ½ (the largest − the smallest of that lowest over phases), m(p, b) = block net per 30 days in % of D0 (§ 6.2, H6: per day × 30
/// for every block, the 18-day block too). S_mean is the v2 score (the mean over the blocks instead of the lowest). (h): the median over phases of the pooled net per 1 000 $ of mean open notional ≥ the
/// same-base guard.
pub fn score_cell(
    cfg: &Cfg,
    id: &str,
    base: &str,
    phases: &BTreeMap<String, PhaseStat>,
    want: &[String],
    tune: &[usize],
    coin3: &Coin3,
) -> Option<Scored> {
    let named: Vec<(&String, PhaseOut)> = phases
        .iter()
        .filter_map(|(ph, ps)| phase_out(cfg, id, ph, ps, tune, coin3).map(|o| (ph, o)))
        .collect();
    // a phase the header lists and the cell has no rows for is read as a phase with no position (m = 0 in every block, so the ½-range penalty sees it) and the cell fails (p)
    let missing = want
        .iter()
        .filter(|w| !named.iter().any(|(ph, _)| ph == w))
        .count();
    let outs: Vec<PhaseOut> = named.into_iter().map(|x| x.1).collect();
    if outs.is_empty() || cfg.d0 <= 0.0 {
        return None;
    }
    let all_pos30: Vec<f64> = outs.iter().flat_map(|o| o.pos30.iter().copied()).collect();
    let mut mins: Vec<f64> = outs
        .iter()
        .map(|o| o.m.iter().copied().fold(f64::INFINITY, f64::min))
        .collect();
    let mut means: Vec<f64> = outs
        .iter()
        .map(|o| o.m.iter().sum::<f64>() / f64_from_usize(o.m.len()))
        .collect();
    mins.extend(std::iter::repeat_n(0.0, missing));
    means.extend(std::iter::repeat_n(0.0, missing));
    let range = |v: &[f64]| {
        v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - v.iter().copied().fold(f64::INFINITY, f64::min)
    };
    let s = median(&mins) - 0.5 * range(&mins);
    let s_mean = median(&means) - 0.5 * range(&means);
    let m_med: Vec<f64> = (0..tune.len())
        .map(|b| {
            median(
                &outs
                    .iter()
                    .filter_map(|o| o.m.get(b).copied())
                    .chain(std::iter::repeat_n(0.0, missing))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let min_block = m_med
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |x| x.0);
    let ratio = median(&outs.iter().map(|o| o.ratio).collect::<Vec<_>>());
    let guard = if base == "R3" {
        cfg.guard_r3
    } else {
        cfg.guard_r2
    };
    let tri =
        |f: &dyn Fn(&PhaseOut) -> Option<bool>| all_phases(&outs.iter().map(f).collect::<Vec<_>>());
    let mut adm = Adm {
        a: tri(&|o| o.a),
        b: tri(&|o| o.b),
        c: tri(&|o| o.c),
        d: tri(&|o| o.d),
        e: tri(&|o| o.e),
        h: if guard.is_nan() {
            None
        } else {
            known(ratio >= guard, ratio)
        },
        p: if want.is_empty() {
            None
        } else {
            Some(missing == 0)
        },
        f_flag: known(
            median(&outs.iter().map(|o| o.ovl_pct).collect::<Vec<_>>()) > cfg.ovl_flag,
            median(&outs.iter().map(|o| o.ovl_pct).collect::<Vec<_>>()),
        ),
        ok: false,
    };
    let pass = |t: Option<bool>| t == Some(true) || (t.is_none() && cfg.unknown_passes);
    adm.ok = [adm.a, adm.b, adm.c, adm.d, adm.e, adm.h, adm.p]
        .iter()
        .all(|t| pass(*t));
    // coins traded: the pooled `coin3` row, else the most coins of one tune block (a lower bound)
    let max_coins = phases.values().next().map_or(f64::NAN, |ps| {
        tune.iter()
            .filter_map(|&i| ps.blocks.get(i))
            .fold(0.0f64, |a, b| {
                if a.is_nan() || b.coins.is_nan() {
                    f64::NAN
                } else {
                    a.max(b.coins)
                }
            })
    });
    let coins = coin3
        .get(&(
            id.to_string(),
            phases.keys().next().cloned().unwrap_or_default(),
            "tune".to_string(),
        ))
        .map_or(max_coins, |c| c.coins);
    Some(Scored {
        s,
        s_mean,
        m_med,
        min_block,
        band: (
            mins.iter().copied().fold(f64::INFINITY, f64::min),
            mins.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        ),
        n_phases: outs.len(),
        ratio,
        netted_pct: median(&outs.iter().map(|o| o.netted_pct).collect::<Vec<_>>()),
        coins,
        net: median(&outs.iter().map(|o| o.net).collect::<Vec<_>>()),
        pos30_min: all_pos30.iter().copied().fold(f64::INFINITY, f64::min),
        pos30_med: median(&all_pos30),
        adm,
    })
}

/// The share of the same-base live control's median that the exposure guard (h) asks for (SPEC § 6.1 (h), H3: ours).
pub const GUARD_SHARE: f64 = 0.9;

/// The guard (h) of one base kind, computed from the book's own rows of its live control (В-339: the numbers of `v4/t2_exposure.tsv`, made by the Python `v4_t2t3.py t2`, are superseded by this).
#[derive(Clone, Debug)]
pub struct ControlGuard {
    pub base: String,
    pub cell: String,
    /// per part of the control: Σ net ÷ (Σ mean_open × days ÷ Σ days ÷ 1 000) over the tune blocks = net $ per 1 000 $ of mean open notional
    pub parts: Vec<(String, f64)>,
    pub median: f64,
    /// `GUARD_SHARE` × the median over the parts
    pub guard: f64,
}

/// For each base kind (`R3`, `R2`) that has a live control cell: the net $ per 1 000 $ of mean open notional of each of its parts (pooled over the tune blocks), their median and the guard. A kind without a live control, or without rows, is absent.
pub fn control_guards(
    cfg: &Cfg,
    cells: &Cells,
    stats: &StatMap,
    tune: &[usize],
) -> Vec<ControlGuard> {
    let coin3 = Coin3::new();
    ["R3", "R2"]
        .iter()
        .filter_map(|kind| {
            let d = cells.defs.iter().find(|d| {
                d.stage == "ctrl" && d.base == *kind && d.ctrl.to_lowercase().contains("live")
            })?;
            let parts: Vec<(String, f64)> = stats
                .get(&d.id)?
                .iter()
                .filter_map(|(p, ps)| {
                    phase_out(cfg, &d.id, p, ps, tune, &coin3).map(|o| (p.clone(), o.ratio))
                })
                .collect();
            let median = median(&parts.iter().map(|x| x.1).collect::<Vec<_>>());
            (!median.is_nan()).then(|| ControlGuard {
                base: (*kind).to_string(),
                cell: d.id.clone(),
                parts,
                median,
                guard: GUARD_SHARE * median,
            })
        })
        .collect()
}

/// Scores every cell of `cells` that has rows in the book; the result is aligned with `cells.defs`.
pub fn score_all(
    cfg: &Cfg,
    cells: &Cells,
    stats: &StatMap,
    tune: &[usize],
    coin3: &Coin3,
) -> Vec<Option<Scored>> {
    cells
        .defs
        .iter()
        .map(|d| {
            stats
                .get(&d.id)
                .and_then(|ph| score_cell(cfg, &d.id, &d.base, ph, &d.want_phases, tune, coin3))
        })
        .collect()
}

/// A seed = one entry point of stage 1 (§ 6.3, H2).
#[derive(Clone, Debug)]
pub struct Seed {
    pub entry: String,
    pub base: String,
    pub n: usize,
    pub admitted: usize,
    pub score: f64,
    pub centre: usize,
    pub centre_s: f64,
    pub qualifies: bool,
    pub picked: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ring {
    NotRun,
    Positive(f64, usize),
    NotPositive(f64, usize),
}

/// A stage-2 candidate: a cell with a full 3^k block.
#[derive(Clone, Debug)]
pub struct Cand {
    pub cell: usize,
    pub region: String,
    pub s: f64,
    pub plateau: f64,
    pub block_n: usize,
    pub block_adm_pct: f64,
    pub block_med: f64,
    pub spike_ok: bool,
    pub qualifies: bool,
    pub ring: Ring,
    pub carried: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Pipeline {
    pub six_all: Vec<usize>,
    pub six_r3: Vec<usize>,
    pub skipped_filter: Vec<usize>,
    pub sens_all: Sens,
    pub sens_r2: Sens,
    pub sens_r3: Sens,
    pub seeds: Vec<Seed>,
    pub cands: Vec<Cand>,
    pub incomplete_blocks: usize,
}

fn inert_axes(cells: &Cells, base_has: &dyn Fn(&CellDef) -> bool) -> Vec<usize> {
    (0..cells.axes.len())
        .filter(|&a| {
            cells
                .defs
                .iter()
                .filter(|d| base_has(d))
                .all(|d| d.ax.get(a).copied().unwrap_or(-1) < 0)
        })
        .collect()
}

/// The six most important axes by the one-hot effect `eta2`; at most `max_filter` filter axes among them (F5b), the others skipped in the order of importance.
fn pick_six(cells: &Cells, cfg: &Cfg, sens: &Sens, extra: &Sens) -> (Vec<usize>, Vec<usize>) {
    let mut rank: Vec<(usize, f64)> = sens
        .axes
        .iter()
        .map(|a| (a.axis, a.eta2))
        .chain(
            extra
                .axes
                .iter()
                .filter(|e| !sens.axes.iter().any(|a| a.axis == e.axis))
                .map(|e| (e.axis, e.eta2)),
        )
        .collect();
    rank.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let (mut six, mut skipped, mut nf) = (Vec::new(), Vec::new(), 0usize);
    for (ax, _) in rank {
        let is_f = cells
            .axes
            .get(ax)
            .is_some_and(|n| cfg.filter_axes.contains(n));
        if six.len() >= 6 {
            break;
        }
        if is_f && nf >= cfg.max_filter_in_six {
            skipped.push(ax);
            continue;
        }
        nf += usize::from(is_f);
        six.push(ax);
    }
    (six, skipped)
}

fn l1_levels(a: &CellDef, b: &CellDef, axes: &[usize]) -> i32 {
    axes.iter()
        .map(|&x| (a.ax.get(x).copied().unwrap_or(0) - b.ax.get(x).copied().unwrap_or(0)).abs())
        .sum()
}

/// Stage 1: the seeds; stage 2: the plateau candidates; the rings are read when stage `ring` cells exist. `scored` is aligned with `cells.defs`.
pub fn pipeline(cfg: &Cfg, cells: &Cells, scored: &[Option<Scored>]) -> Pipeline {
    let mut out = Pipeline::default();
    let st = |d: &CellDef, s: &str| d.stage == s;
    // sensitivity over the stage-1 cells
    let rows: Vec<(usize, SRow)> = cells
        .defs
        .iter()
        .enumerate()
        .filter(|(_, d)| st(d, "s1"))
        .filter_map(|(i, d)| {
            let s = scored.get(i)?.as_ref()?;
            Some((i, (d.ax.as_slice(), s.s)))
        })
        .collect();
    let all_rows: Vec<SRow> = rows.iter().map(|r| r.1).collect();
    let by_base = |b: &str| -> Vec<SRow> {
        rows.iter()
            .filter(|(i, _)| cells.defs.get(*i).is_some_and(|d| d.base == b))
            .map(|r| r.1)
            .collect()
    };
    let r2_rows = by_base("R2");
    let r3_rows = by_base("R3");
    let inert_r3 = inert_axes(cells, &|d| d.base == "R3");
    let n_ax = cells.axes.len();
    let active_all: Vec<usize> = (0..n_ax).filter(|a| !inert_r3.contains(a)).collect();
    let non_const = |rs: &[SRow]| -> Vec<usize> {
        (0..n_ax)
            .filter(|&a| {
                let lv: Vec<i32> = rs
                    .iter()
                    .map(|r| r.0.get(a).copied().unwrap_or(-1))
                    .collect();
                lv.iter().any(|&x| x >= 0)
                    && lv.iter().any(|&x| x != lv.first().copied().unwrap_or(-1))
            })
            .collect()
    };
    let ax_all: Vec<usize> = non_const(&all_rows)
        .into_iter()
        .filter(|a| active_all.contains(a))
        .collect();
    out.sens_all = sensitivity(&all_rows, &ax_all, 20);
    out.sens_r2 = sensitivity(&r2_rows, &non_const(&r2_rows), 20);
    out.sens_r3 = sensitivity(&r3_rows, &non_const(&r3_rows), 20);
    let (six, skipped) = pick_six(cells, cfg, &out.sens_all, &out.sens_r2);
    out.six_all = six;
    out.skipped_filter = skipped;
    out.six_r3 = pick_six(cells, cfg, &out.sens_r3, &Sens::default()).0;
    // seeds
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, d) in cells.defs.iter().enumerate() {
        if st(d, "s1") && scored.get(i).is_some_and(Option::is_some) {
            groups.entry(d.entry.clone()).or_default().push(i);
        }
    }
    let s_of = |i: usize| {
        scored
            .get(i)
            .and_then(|x| x.as_ref())
            .map_or(f64::NAN, |s| s.s)
    };
    for (entry, idx) in &groups {
        let mut by_s: Vec<usize> = idx.clone();
        by_s.sort_by(|&a, &b| s_of(a).total_cmp(&s_of(b)));
        let centre = by_s.get((by_s.len().max(1) - 1) / 2).copied().unwrap_or(0);
        let admitted = idx
            .iter()
            .filter(|&&i| {
                scored
                    .get(i)
                    .and_then(|x| x.as_ref())
                    .is_some_and(|s| s.adm.ok)
            })
            .count();
        out.seeds.push(Seed {
            entry: entry.clone(),
            base: cells
                .defs
                .get(centre)
                .map(|d| d.base.clone())
                .unwrap_or_default(),
            n: idx.len(),
            admitted,
            score: median(&idx.iter().map(|&i| s_of(i)).collect::<Vec<_>>()),
            centre,
            centre_s: s_of(centre),
            qualifies: admitted >= cfg.seed_min_admitted,
            picked: false,
        });
    }
    out.seeds
        .sort_by(|a, b| b.score.total_cmp(&a.score).then(a.entry.cmp(&b.entry)));
    let mut picked: Vec<usize> = Vec::new();
    for k in 0..out.seeds.len() {
        let Some(sd) = out.seeds.get(k) else { continue };
        if !sd.qualifies || picked.len() >= cfg.seed_max {
            continue;
        }
        let six = if sd.base == "R3" {
            &out.six_r3
        } else {
            &out.six_all
        };
        let far = picked.iter().all(|&p| {
            let (Some(o), Some(a), Some(b)) = (
                out.seeds.get(p),
                cells.defs.get(sd.centre),
                out.seeds.get(p).and_then(|o| cells.defs.get(o.centre)),
            ) else {
                return true;
            };
            o.base != sd.base || 2.0 * f64::from(l1_levels(a, b, six)) >= cfg.seed_l1_half
        });
        if far {
            picked.push(k);
        }
    }
    for k in picked {
        if let Some(sd) = out.seeds.get_mut(k) {
            sd.picked = true;
        }
    }
    plateau(cfg, cells, scored, &mut out);
    out
}

/// Packs the stage-2 coordinates of a cell (4 bits per varying axis) into one key.
fn pack(d: &CellDef, vary: &[usize]) -> Option<u64> {
    let mut k = 0u64;
    for &a in vary {
        let v = u64::try_from(d.ax.get(a).copied()?).ok()?;
        if v > 14 {
            return None;
        }
        k = (k << 4) | v;
    }
    Some(k)
}

fn plateau(cfg: &Cfg, cells: &Cells, scored: &[Option<Scored>], out: &mut Pipeline) {
    let mut regions: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, d) in cells.defs.iter().enumerate() {
        if d.stage == "s2" {
            regions.entry(d.region.clone()).or_default().push(i);
        }
    }
    // the rings: stage `ring` cells by their candidate
    let mut rings: HashMap<&str, Vec<f64>> = HashMap::new();
    for (i, d) in cells.defs.iter().enumerate() {
        if d.stage == "ring" {
            if let Some(s) = scored.get(i).and_then(|x| x.as_ref()) {
                rings.entry(d.parent.as_str()).or_default().push(s.s);
            }
        }
    }
    for (region, idx) in &regions {
        let vary: Vec<usize> = (0..cells.axes.len())
            .filter(|&a| {
                let lv: Vec<i32> = idx
                    .iter()
                    .filter_map(|&i| cells.defs.get(i).and_then(|d| d.ax.get(a).copied()))
                    .collect();
                lv.iter().min() != lv.iter().max()
            })
            .collect();
        let k = vary.len();
        if k == 0 || k > 15 {
            continue;
        }
        let mut map: HashMap<u64, usize> = HashMap::new();
        let mut max_c = vec![0i32; k];
        for &i in idx {
            let Some(d) = cells.defs.get(i) else { continue };
            if let Some(key) = pack(d, &vary) {
                map.insert(key, i);
            }
            for (m, &a) in max_c.iter_mut().zip(vary.iter()) {
                *m = (*m).max(d.ax.get(a).copied().unwrap_or(0));
            }
        }
        let s_of = |i: usize| scored.get(i).and_then(|x| x.as_ref());
        for &i in idx {
            let Some(d) = cells.defs.get(i) else { continue };
            let Some(me) = s_of(i) else { continue };
            let interior = vary
                .iter()
                .zip(max_c.iter())
                .all(|(&a, &m)| d.ax.get(a).copied().is_some_and(|c| c >= 1 && c < m));
            let Some(key) = pack(d, &vary) else { continue };
            if !interior {
                continue;
            }
            let mut keys = vec![key];
            for dim in 0..k {
                let w = 1u64 << (4 * (k - 1 - dim));
                keys = keys.iter().flat_map(|&kk| [kk - w, kk, kk + w]).collect();
            }
            let block: Vec<Option<&Scored>> = keys
                .iter()
                .map(|kk| map.get(kk).and_then(|&j| s_of(j)))
                .collect();
            if block.iter().any(Option::is_none) {
                out.incomplete_blocks += 1;
                continue;
            }
            let ss: Vec<f64> = block.iter().flatten().map(|s| s.s).collect();
            let n_adm = block.iter().flatten().filter(|s| s.adm.ok).count();
            let adm_pct = 100.0 * f64_from_usize(n_adm) / f64_from_usize(ss.len());
            let (plateau, med) = (percentile(&ss, 25.0), median(&ss));
            let spike_ok = me.s <= cfg.spike * med;
            let qualifies = adm_pct >= 100.0 * cfg.block_full && plateau > 0.0 && spike_ok;
            let ring = match rings.get(d.id.as_str()) {
                None => Ring::NotRun,
                Some(v) => {
                    let p = percentile(v, 25.0);
                    if p > 0.0 {
                        Ring::Positive(p, v.len())
                    } else {
                        Ring::NotPositive(p, v.len())
                    }
                }
            };
            out.cands.push(Cand {
                cell: i,
                region: region.clone(),
                s: me.s,
                plateau,
                block_n: ss.len(),
                block_adm_pct: adm_pct,
                block_med: med,
                spike_ok,
                qualifies,
                ring,
                carried: false,
            });
        }
    }
    out.cands
        .sort_by(|a, b| b.plateau.total_cmp(&a.plateau).then(a.cell.cmp(&b.cell)));
    // carried: in plateau order the qualifying candidates whose ring is positive, at most `carry_max`, at least `cand_min_l1` levels apart inside one region (0 = no spacing rule, the spec has none)
    let mut taken: Vec<usize> = Vec::new();
    for k in 0..out.cands.len() {
        let Some(c) = out.cands.get(k) else { continue };
        if taken.len() >= cfg.carry_max || !c.qualifies || !matches!(c.ring, Ring::Positive(..)) {
            continue;
        }
        let far = taken.iter().all(|&t| {
            let (Some(o), Some(a), Some(b)) = (
                out.cands.get(t),
                cells.defs.get(c.cell),
                out.cands.get(t).and_then(|o| cells.defs.get(o.cell)),
            ) else {
                return true;
            };
            o.region != c.region
                || l1_levels(a, b, &(0..cells.axes.len()).collect::<Vec<_>>()) >= cfg.cand_min_l1
        });
        if far {
            taken.push(k);
        }
    }
    for k in taken {
        if let Some(c) = out.cands.get_mut(k) {
            c.carried = true;
        }
    }
}

/// One-at-a-time profile of a centre: its S per level of one axis (stage `s1b`: `parent` = the centre, `paxis` = the axis).
#[derive(Clone, Debug)]
pub struct Profile {
    pub centre: String,
    pub axis: String,
    pub points: Vec<(i32, f64, bool)>,
}

pub fn profiles(cells: &Cells, scored: &[Option<Scored>]) -> Vec<Profile> {
    let mut m: BTreeMap<(String, String), Vec<(i32, f64, bool)>> = BTreeMap::new();
    for (i, d) in cells.defs.iter().enumerate() {
        if d.stage != "s1b" {
            continue;
        }
        let Some(s) = scored.get(i).and_then(|x| x.as_ref()) else {
            continue;
        };
        let Some(ax) = cells.axes.iter().position(|a| *a == d.paxis) else {
            continue;
        };
        let lv = d.ax.get(ax).copied().unwrap_or(-1);
        m.entry((d.parent.clone(), d.paxis.clone()))
            .or_default()
            .push((lv, s.s, s.adm.ok));
    }
    m.into_iter()
        .map(|((centre, axis), mut points)| {
            points.sort_by_key(|p| p.0);
            Profile {
                centre,
                axis,
                points,
            }
        })
        .collect()
}

/// A leave-one-month-out line: the pipeline with the block `left_out` removed picked `cell`; `s_in` is its S on the remaining blocks, `out_pct` its median-over-phases m on the left-out block.
#[derive(Clone, Debug)]
pub struct Lomo {
    pub left_out: usize,
    pub what: String,
    pub cell: usize,
    pub s_in: f64,
    pub out_pct: f64,
}

/// The leave-one-month-out of the whole selection: for every tune block, S and the admission are recomputed on the other blocks, the seeds and the plateau are redone, the block is read.
/// Returns the picks (the top `top` seeds' centres, and the top candidates when stage 2 exists) and the controls, each with the left-out value.
pub fn lomo(
    cfg: &Cfg,
    cells: &Cells,
    stats: &StatMap,
    tune: &[usize],
    coin3: &Coin3,
    top: usize,
) -> Vec<Lomo> {
    let mut out = Vec::new();
    for (k, &b_out) in tune.iter().enumerate() {
        let keep: Vec<usize> = tune.iter().copied().filter(|&b| b != b_out).collect();
        let sc = score_all(cfg, cells, stats, &keep, coin3);
        let left = score_all(cfg, cells, stats, &[b_out], coin3);
        let read = |i: usize| {
            left.get(i)
                .and_then(|x| x.as_ref())
                .and_then(|s| s.m_med.first().copied())
                .unwrap_or(f64::NAN)
        };
        let s_in = |i: usize| sc.get(i).and_then(|x| x.as_ref()).map_or(f64::NAN, |s| s.s);
        let pl = pipeline(cfg, cells, &sc);
        let seed_picks: Vec<usize> = pl
            .seeds
            .iter()
            .filter(|s| s.qualifies)
            .take(top)
            .map(|s| s.centre)
            .collect();
        let cand_picks: Vec<usize> = pl
            .cands
            .iter()
            .filter(|c| c.qualifies)
            .take(top)
            .map(|c| c.cell)
            .collect();
        for (what, picks) in [
            ("seed centre", seed_picks),
            ("stage-2 candidate", cand_picks),
        ] {
            for cell in picks {
                out.push(Lomo {
                    left_out: k,
                    what: what.to_string(),
                    cell,
                    s_in: s_in(cell),
                    out_pct: read(cell),
                });
            }
        }
        for (i, d) in cells.defs.iter().enumerate() {
            if !d.ctrl.is_empty() {
                out.push(Lomo {
                    left_out: k,
                    what: format!("control {} ({})", d.ctrl, d.base),
                    cell: i,
                    s_in: s_in(i),
                    out_pct: read(i),
                });
            }
        }
    }
    out
}
