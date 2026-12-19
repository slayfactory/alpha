//! TK-1125 trend filter: the labels of `kb/task/TK-1125/trend-filter/SPEC.md` § 5 and § 8, decided by code, from the observed side and the draws of `regimenull` (`alpha-wick regimelabels`).
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//! `alpha-wick regimelabels --parts PARTS.tsv --null DIR --out DIR` (the parts file and DIR of `regimenull`; the month of a part = the first letter of its label, `A-...` / `B-...`).
//! A label is a direction, not a closure; the coordinator states no verdict from it (the critic first).
//!
//! What it reads and writes:
//! * per cell and part: `m_p` (pooled money change of the coins the cell refused a fill of, pp of their capital), `dd_p` (the worst coin's MTM drawdown ex-UAIUSDT, % of its capital), the refused count, against the R1 / R2 draws (`by-part.csv`);
//! * per cell and month: `a_M`, `b_M`, `r_M`, `f_M`, the sign p, the tier H0 / H1 / H2 / C (§ 8), then the cell label T0 – T3, TX, TC and its suffixes (`labels.csv`);
//! * the best-of-94 bar (§ 5 (2): an INDEPENDENT permutation of the draw indices per cell, seed `PERM_SEED`), the by-chance count of labels (§ 5 (5), `chance.csv`), the selection split (§ 5, `split.csv`), the R3 / R3b reading (§ 6, `r3.csv`).
//!
//! Choices the spec leaves open, made here and printed in `labels.md`: a neighbour of a cell = a cell of the same concept that differs in exactly ONE of (`w`, `q1`, `q2`, `s`) by one step of that coordinate's sorted values;
//! `vol-proxy` when the cell does not beat R3 (and R3b where it was run) on ≥ 6 parts in EITHER month it has them; the label `TC` = no H1 / H2 in either month and `C` in at least one; the observed label count and the chance count both count `T1` + `T2` + `T3`.

use super::blocknull::{read_f64, sm};
use super::num::f64_from_usize;
use crate::wickfit::regime::{grid, Cell as GCell, Kind};
use crate::wicknull::stats::percentile_sorted;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The seed of the per-cell permutations of the best-of bars (§ 5 (2)).
pub const PERM_SEED: u64 = 0x7E57_0094;
/// Parts of a month that must agree (6 of 8).
pub const NEED: usize = 6;
/// A coin rises / falls by at least this many percentage points of its capital in a part.
pub(super) const PP: f64 = 1.0;

/// The tier of a cell in a month (§ 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    H0,
    H1,
    H2,
    C,
}

impl Tier {
    pub fn tag(self) -> &'static str {
        match self {
            Tier::H0 => "H0",
            Tier::H1 => "H1",
            Tier::H2 => "H2",
            Tier::C => "C",
        }
    }
}

/// The counts and the tier of one cell in one month.
#[derive(Clone, Copy, Debug)]
pub struct MonthStat {
    pub tier: Tier,
    pub a: usize,
    pub b: usize,
    pub c: usize,
    pub r: usize,
    pub f: usize,
    pub p: f64,
}

/// The bars of one month, per part.
#[derive(Clone, Debug, Default)]
pub struct Bars {
    /// `bar_p` = max(R1 p95, R2 p95) of `m_p`
    pub bar: Vec<f64>,
    /// min(R1 p5, R2 p5) of `dd_p`
    pub dd_lo: Vec<f64>,
    /// R2 p5 of `m_p`
    pub c_lo: Vec<f64>,
}

/// The exact two-sided sign p on (r, f) when r + f ≥ 8, else NaN («too few coins»).
pub fn sign_p(r: usize, f: usize) -> f64 {
    let n = r + f;
    if n < 8 {
        return f64::NAN;
    }
    let (mut c, mut sum) = (1.0f64, 0.0f64);
    for i in 0..=r.min(f) {
        sum += c;
        c = c * f64_from_usize(n - i) / f64_from_usize(i + 1);
    }
    (2.0 * sum / 2f64.powf(f64_from_usize(n))).min(1.0)
}

pub(super) fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// The tier of a cell (or of a draw read as a cell) in a month; `ok[i]` = the part counts (not empty, not size-unmatched).
pub fn month_tier(
    m: &[f64],
    dd: &[f64],
    base_dd: &[f64],
    ok: &[bool],
    bars: &Bars,
    r: usize,
    f: usize,
) -> MonthStat {
    let (mut a, mut b, mut c) = (0usize, 0usize, 0usize);
    for i in 0..m.len() {
        let good = ok.get(i).copied().unwrap_or(false);
        let (mi, di) = (at(m, i), at(dd, i));
        if good && mi > at(&bars.bar, i) {
            a += 1;
        }
        if good && di < at(base_dd, i) && di < at(&bars.dd_lo, i) {
            b += 1;
        }
        if mi < at(&bars.c_lo, i) {
            c += 1;
        }
    }
    let p = sign_p(r, f);
    let tier = if a >= NEED && b >= NEED && r >= 2 * f && p <= 0.05 {
        Tier::H2
    } else if (a >= NEED || b >= NEED) && r > f {
        Tier::H1
    } else if c >= NEED {
        Tier::C
    } else {
        Tier::H0
    };
    MonthStat {
        tier,
        a,
        b,
        c,
        r,
        f,
        p,
    }
}

/// The cell label of the two months (§ 8) without suffixes.
pub fn base_label(x: Tier, y: Tier) -> &'static str {
    let hi = |t: Tier| matches!(t, Tier::H1 | Tier::H2);
    if x == Tier::H2 && y == Tier::H2 {
        "T3"
    } else if (hi(x) && y == Tier::C) || (hi(y) && x == Tier::C) {
        "TX"
    } else if x == Tier::H2 || y == Tier::H2 {
        "T2"
    } else if x == Tier::H1 || y == Tier::H1 {
        "T1"
    } else if x == Tier::C || y == Tier::C {
        "TC"
    } else {
        "T0"
    }
}

fn is_t123(l: &str) -> bool {
    matches!(l, "T1" | "T2" | "T3")
}

/// The reading of the by-chance count (§ 5 (5)): ≤ the chance mean = chance, > the chance p95 = more than chance, between = not decided.
pub fn chance_reading(obs: f64, mean: f64, p95: f64) -> &'static str {
    if obs <= mean {
        "what chance gives"
    } else if obs > p95 {
        "more than chance"
    } else {
        "not decided"
    }
}

/// The grid neighbours of cell `i`: the same concept, exactly one of (`w`, `q1`, `q2`, `s`) one step apart.
pub fn neighbours(g: &[GCell], i: usize) -> Vec<usize> {
    let Some(c) = g.get(i) else {
        return Vec::new();
    };
    let same: Vec<&GCell> = g.iter().filter(|x| x.kind == c.kind).collect();
    let coord = |x: &GCell, k: usize| -> usize {
        match k {
            0 => x.w,
            1 => x.q1 as usize,
            2 => x.q2 as usize,
            _ => x.s as usize,
        }
    };
    let steps: Vec<Vec<usize>> = (0..4)
        .map(|k| {
            let mut v: Vec<usize> = same.iter().map(|x| coord(x, k)).collect();
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();
    let pos = |k: usize, x: &GCell| {
        steps
            .get(k)
            .and_then(|v| v.iter().position(|&y| y == coord(x, k)))
    };
    g.iter()
        .enumerate()
        .filter(|(j, x)| {
            *j != i
                && x.kind == c.kind
                && (0..4)
                    .filter(|&k| coord(x, k) != coord(c, k))
                    .map(|k| match (pos(k, x), pos(k, c)) {
                        (Some(a), Some(b)) => a.abs_diff(b) == 1,
                        _ => false,
                    })
                    .collect::<Vec<bool>>()
                    == [true]
        })
        .map(|(j, _)| j)
        .collect()
}

/// A permutation of `0..n` (Fisher-Yates over splitmix64) of a seed.
pub fn perm(n: usize, seed: u64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = usize::try_from(
            sm(seed ^ u64::try_from(i).unwrap_or(0)) % u64::try_from(i + 1).unwrap_or(1),
        )
        .unwrap_or(0);
        v.swap(i, j);
    }
    v
}

/// The independent permutation of the draw indices of each cell (§ 5 (2)), a function of the tag and the cell's position only.
fn cell_perms(ncells: usize, nd: usize, tag: u64) -> Vec<Vec<usize>> {
    (0..ncells)
        .map(|c| perm(nd, sm(PERM_SEED ^ tag) ^ u64::try_from(c).unwrap_or(0)))
        .collect()
}

/// The 95th percentile over the draws of the largest `z` over the cells, each cell read in its own permutation of the draw indices.
pub fn best_of_bar(z: &[&[f64]], tag: u64) -> f64 {
    let nd = z.iter().map(|v| v.len()).min().unwrap_or(0);
    let perms = cell_perms(z.len(), nd, tag);
    let mut mx: Vec<f64> = (0..nd)
        .map(|d| {
            z.iter()
                .zip(&perms)
                .filter_map(|(v, p)| p.get(d).and_then(|&k| v.get(k)).copied())
                .filter(|x| x.is_finite())
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .filter(|x| x.is_finite())
        .collect();
    mx.sort_by(f64::total_cmp);
    percentile_sorted(&mx, 95.0)
}

/// Per draw index, the number of cells whose `z` (read in the cell's own permutation, as `best_of_bar` reads it) exceeds `bar`: the by-chance count of cells above the bar (amendment A3).
pub fn best_of_counts(z: &[&[f64]], tag: u64, bar: f64) -> Vec<usize> {
    let nd = z.iter().map(|v| v.len()).min().unwrap_or(0);
    let perms = cell_perms(z.len(), nd, tag);
    (0..nd)
        .map(|d| {
            z.iter()
                .zip(&perms)
                .filter_map(|(v, p)| p.get(d).and_then(|&k| v.get(k)).copied())
                .filter(|x| x.is_finite() && *x > bar)
                .count()
        })
        .collect()
}

pub(super) fn pct(v: &[f64], p: f64) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(f64::total_cmp);
    percentile_sorted(&s, p)
}

pub(super) fn fmax(a: f64, b: f64) -> f64 {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => f64::NAN,
        (true, false) => b,
        (false, true) => a,
        _ => a.max(b),
    }
}

pub(super) fn fmin(a: f64, b: f64) -> f64 {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => f64::NAN,
        (true, false) => b,
        (false, true) => a,
        _ => a.min(b),
    }
}

pub(super) fn mean_sd(v: &[f64]) -> (f64, f64) {
    let x: Vec<f64> = v.iter().copied().filter(|a| a.is_finite()).collect();
    if x.len() < 2 {
        return (f64::NAN, f64::NAN);
    }
    let n = f64_from_usize(x.len());
    let m = x.iter().sum::<f64>() / n;
    (
        m,
        (x.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / (n - 1.0)).sqrt(),
    )
}

// ---------------------------------------------------------------------------------------------------------------- the files

pub(super) struct VarObs {
    /// the variant's fills per coin (the `fills` column of `obs.csv`)
    pub(super) fills: Vec<usize>,
    pub(super) nref: Vec<usize>,
    pub(super) net: Vec<f64>,
    pub(super) dd: Vec<f64>,
}

pub(super) struct PartIn {
    pub(super) label: String,
    pub(super) mi: usize,
    pub(super) syms: Vec<String>,
    pub(super) cap: Vec<f64>,
    pub(super) uai: Vec<bool>,
    pub(super) base: VarObs,
    pub(super) vars: HashMap<String, VarObs>,
}

pub(super) fn worst_dd(v: &VarObs, p: &PartIn) -> f64 {
    let mut w = 0.0f64;
    for (i, d) in v.dd.iter().enumerate() {
        let cap = at(&p.cap, i);
        if !p.uai.get(i).copied().unwrap_or(false) && cap > 0.0 {
            w = w.max(d / cap * 100.0);
        }
    }
    w
}

pub(super) fn read_part(null: &Path, label: &str) -> Result<PartIn> {
    let dir = null.join(label);
    let syms: Vec<String> = fs::read_to_string(dir.join("syms.txt"))
        .with_context(|| format!("read {}/syms.txt", dir.display()))?
        .lines()
        .map(str::to_string)
        .collect();
    let ix: HashMap<&str, usize> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i))
        .collect();
    let n = syms.len();
    let mut cap = vec![f64::NAN; n];
    let mut vars: HashMap<String, VarObs> = HashMap::new();
    let text = fs::read_to_string(dir.join("obs.csv"))
        .with_context(|| format!("read {}/obs.csv", dir.display()))?;
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        let [v, sym, c, fl, nr, net, dd] = f.as_slice() else {
            bail!("{}/obs.csv: bad line {l:?}", dir.display());
        };
        let Some(&i) = ix.get(sym) else {
            continue;
        };
        let e = vars.entry((*v).to_string()).or_insert_with(|| VarObs {
            fills: vec![0; n],
            nref: vec![0; n],
            net: vec![0.0; n],
            dd: vec![0.0; n],
        });
        if let Some(x) = cap.get_mut(i) {
            *x = c.parse().unwrap_or(f64::NAN);
        }
        if let Some(x) = e.fills.get_mut(i) {
            *x = fl.parse().unwrap_or(0);
        }
        if let (Some(a), Some(b), Some(d)) = (e.nref.get_mut(i), e.net.get_mut(i), e.dd.get_mut(i))
        {
            *a = nr.parse().unwrap_or(0);
            *b = net.parse().unwrap_or(0.0);
            *d = dd.parse().unwrap_or(0.0);
        }
    }
    let base = vars
        .remove("base")
        .ok_or_else(|| anyhow!("{}/obs.csv has no base rows", dir.display()))?;
    let uai = syms.iter().map(|s| s == "UAIUSDT").collect();
    let mi = match label.chars().next() {
        Some('A') => 0,
        Some('B') => 1,
        _ => bail!("part label {label:?}: the month is its first letter, A or B"),
    };
    Ok(PartIn {
        label: label.to_string(),
        mi,
        syms,
        cap,
        uai,
        base,
        vars,
    })
}

/// The draws of a (part, cell, control): one row per draw `refused, dd_p, delta $ per coin`.
pub(super) fn read_draws(
    null: &Path,
    p: &PartIn,
    cell: &str,
    tag: &str,
) -> Result<Option<Vec<Vec<f64>>>> {
    let f = null.join(&p.label).join(format!("draws-{cell}-{tag}.f64"));
    if !f.exists() {
        return Ok(None);
    }
    Ok(Some(read_f64(&f, 2 + p.syms.len())?))
}

// ---------------------------------------------------------------------------------------------------------------- one cell

/// One cell in one part: the observed side and the bars.
#[derive(Clone, Debug, Default)]
pub struct PartRes {
    pub label: String,
    pub month: usize,
    pub present: bool,
    pub k_coins: usize,
    pub refused: f64,
    pub m_obs: f64,
    pub dd_obs: f64,
    pub base_dd: f64,
    pub bar: f64,
    pub dd_lo: f64,
    pub c_lo: f64,
    pub r1_p95: f64,
    pub r2_p95: f64,
    pub r2_ref: [f64; 3],
    pub unmatched: bool,
    pub ok: bool,
    pub num: f64,
    pub den: f64,
}

struct CellRes {
    name: String,
    kind: Kind,
    parts: Vec<PartRes>,
    stat: [MonthStat; 2],
    empty: [bool; 2],
    has_month: [bool; 2],
    /// z of the pooled money change: [month A, month B, both] x [R1, R2]: observed and the draws
    z_obs: [[f64; 2]; 3],
    z_draws: [[Vec<f64>; 2]; 3],
    /// per control, per draw: this cell reads T1 / T2 / T3 as a draw
    chance: [Vec<bool>; 2],
    /// R3 / R3b: [month][variant] -> (parts beating, parts compared), None = not run
    r3: [[Option<(usize, usize)>; 2]; 2],
}

fn blank_stat() -> MonthStat {
    MonthStat {
        tier: Tier::H0,
        a: 0,
        b: 0,
        c: 0,
        r: 0,
        f: 0,
        p: f64::NAN,
    }
}

struct Ctx<'a> {
    null: &'a Path,
    parts: &'a [PartIn],
    /// per month, the global coin index of a symbol
    gcoin: [HashMap<String, usize>; 2],
}

fn cell_res(cx: &Ctx, g: &GCell) -> Result<CellRes> {
    let name = g.name.as_str();
    let np = cx.parts.len();
    let mut parts: Vec<PartRes> = Vec::with_capacity(np);
    let nomap: HashMap<String, usize> = HashMap::new();
    // the observed side per part and the draws reduced to the statistics
    let mut dm: [Vec<Vec<f64>>; 2] = [vec![Vec::new(); np], vec![Vec::new(); np]]; // [ctl][part][draw] m_p
    let mut dd: [Vec<Vec<f64>>; 2] = [vec![Vec::new(); np], vec![Vec::new(); np]];
    let mut dr: [Vec<Vec<f64>>; 2] = [vec![Vec::new(); np], vec![Vec::new(); np]];
    let mut dnum: [Vec<Vec<f64>>; 2] = [vec![Vec::new(); np], vec![Vec::new(); np]];
    let nd = {
        let mut best = usize::MAX;
        for p in cx.parts {
            for tag in ["r1", "r2"] {
                if let Some(r) = read_draws(cx.null, p, name, tag)? {
                    best = best.min(r.len());
                }
            }
        }
        if best == usize::MAX {
            0
        } else {
            best
        }
    };
    // per month, per control, per draw: rise / fall counters over the global coins
    let gsz = [cx.gcoin[0].len(), cx.gcoin[1].len()];
    let mut up: [[Vec<u8>; 2]; 2] = [
        [vec![0; nd * gsz[0]], vec![0; nd * gsz[0]]],
        [vec![0; nd * gsz[1]], vec![0; nd * gsz[1]]],
    ];
    let mut dn = up.clone();
    let mut obs_up = [vec![0u8; gsz[0]], vec![0u8; gsz[1]]];
    let mut obs_dn = obs_up.clone();
    for (pi, p) in cx.parts.iter().enumerate() {
        let mut pr = PartRes {
            label: p.label.clone(),
            month: p.mi,
            ..PartRes::default()
        };
        let Some(v) = p.vars.get(name) else {
            parts.push(pr);
            continue;
        };
        pr.present = true;
        let kp: Vec<bool> = v.nref.iter().map(|&n| n > 0).collect();
        pr.k_coins = kp.iter().filter(|&&k| k).count();
        pr.refused = f64_from_usize(v.nref.iter().sum::<usize>());
        pr.den = kp
            .iter()
            .zip(&p.cap)
            .filter(|(k, _)| **k)
            .map(|(_, c)| *c)
            .sum();
        pr.num = (0..p.syms.len())
            .filter(|&i| kp.get(i).copied().unwrap_or(false))
            .map(|i| at(&v.net, i) - at(&p.base.net, i))
            .sum();
        pr.m_obs = if pr.den > 0.0 {
            pr.num / pr.den * 100.0
        } else {
            f64::NAN
        };
        pr.dd_obs = worst_dd(v, p);
        pr.base_dd = worst_dd(&p.base, p);
        let gm = cx.gcoin.get(p.mi).unwrap_or(&nomap);
        let gs = gsz.get(p.mi).copied().unwrap_or(0);
        for (i, sym) in p.syms.iter().enumerate() {
            if !kp.get(i).copied().unwrap_or(false) {
                continue;
            }
            let cap = at(&p.cap, i);
            if let (Some(&gi), true) = (gm.get(sym), cap > 0.0) {
                let d = (at(&v.net, i) - at(&p.base.net, i)) / cap * 100.0;
                if d >= PP {
                    if let Some(x) = obs_up.get_mut(p.mi).and_then(|a| a.get_mut(gi)) {
                        *x += 1;
                    }
                }
                if d <= -PP {
                    if let Some(x) = obs_dn.get_mut(p.mi).and_then(|a| a.get_mut(gi)) {
                        *x += 1;
                    }
                }
            }
        }
        for (ci, tag) in ["r1", "r2"].into_iter().enumerate() {
            let Some(rows) = read_draws(cx.null, p, name, tag)? else {
                continue;
            };
            for (d, row) in rows.iter().take(nd).enumerate() {
                let delta = row.get(2..).unwrap_or(&[]);
                let num: f64 = delta
                    .iter()
                    .zip(&kp)
                    .filter(|(_, k)| **k)
                    .map(|(x, _)| *x)
                    .sum();
                if let Some(x) = dnum.get_mut(ci).and_then(|a| a.get_mut(pi)) {
                    x.push(num);
                }
                if let Some(x) = dm.get_mut(ci).and_then(|a| a.get_mut(pi)) {
                    x.push(if pr.den > 0.0 {
                        num / pr.den * 100.0
                    } else {
                        f64::NAN
                    });
                }
                if let Some(x) = dd.get_mut(ci).and_then(|a| a.get_mut(pi)) {
                    x.push(at(row, 1));
                }
                if let Some(x) = dr.get_mut(ci).and_then(|a| a.get_mut(pi)) {
                    x.push(at(row, 0));
                }
                for (i, sym) in p.syms.iter().enumerate() {
                    let cap = at(&p.cap, i);
                    if !kp.get(i).copied().unwrap_or(false) || cap <= 0.0 {
                        continue;
                    }
                    if let Some(&gi) = gm.get(sym) {
                        let dpp = at(delta, i) / cap * 100.0;
                        let k = d * gs + gi;
                        if dpp >= PP {
                            if let Some(x) = up
                                .get_mut(p.mi)
                                .and_then(|a| a.get_mut(ci))
                                .and_then(|a| a.get_mut(k))
                            {
                                *x += 1;
                            }
                        }
                        if dpp <= -PP {
                            if let Some(x) = dn
                                .get_mut(p.mi)
                                .and_then(|a| a.get_mut(ci))
                                .and_then(|a| a.get_mut(k))
                            {
                                *x += 1;
                            }
                        }
                    }
                }
            }
        }
        // the bars of this part
        let (m1, m2) = (
            dm[0].get(pi).map_or(&[][..], |v| v.as_slice()),
            dm[1].get(pi).map_or(&[][..], |v| v.as_slice()),
        );
        let (d1, d2) = (
            dd[0].get(pi).map_or(&[][..], |v| v.as_slice()),
            dd[1].get(pi).map_or(&[][..], |v| v.as_slice()),
        );
        let r2 = dr[1].get(pi).map_or(&[][..], |v| v.as_slice());
        pr.r1_p95 = pct(m1, 95.0);
        pr.r2_p95 = pct(m2, 95.0);
        pr.bar = fmax(pr.r1_p95, pr.r2_p95);
        pr.dd_lo = fmin(pct(d1, 5.0), pct(d2, 5.0));
        pr.c_lo = pct(m2, 5.0);
        pr.r2_ref = [pct(r2, 5.0), pct(r2, 50.0), pct(r2, 95.0)];
        pr.unmatched = pr.r2_ref[1] < 0.5 * pr.refused;
        pr.ok = pr.refused > 0.0 && !pr.unmatched;
        parts.push(pr);
    }
    // the months
    let months: Vec<Vec<usize>> = (0..2)
        .map(|m| {
            (0..np)
                .filter(|&i| cx.parts.get(i).is_some_and(|p| p.mi == m))
                .collect()
        })
        .collect();
    let mut stat = [blank_stat(), blank_stat()];
    let mut empty = [false; 2];
    let mut has_month = [false; 2];
    let rf = |u: &[u8], d: &[u8]| -> (usize, usize) {
        (
            u.iter().filter(|&&x| usize::from(x) >= NEED).count(),
            d.iter().filter(|&&x| usize::from(x) >= NEED).count(),
        )
    };
    let sel = |ix: &[usize], f: &dyn Fn(&PartRes) -> f64| -> Vec<f64> {
        ix.iter()
            .map(|&i| parts.get(i).map_or(f64::NAN, f))
            .collect()
    };
    let mut chance_cnt: [Vec<usize>; 2] = [vec![0; nd], vec![0; nd]];
    let mut chance_t: [Vec<[Tier; 2]>; 2] = [vec![[Tier::H0; 2]; nd], vec![[Tier::H0; 2]; nd]];
    for (mi, ix) in months.iter().enumerate() {
        if let Some(x) = has_month.get_mut(mi) {
            *x = !ix.is_empty();
        }
        if ix.is_empty() {
            continue;
        }
        let pm: Vec<&PartRes> = ix.iter().filter_map(|&i| parts.get(i)).collect();
        if let Some(x) = empty.get_mut(mi) {
            *x = pm.iter().filter(|p| p.present && p.refused == 0.0).count() >= 4
                || pm.iter().all(|p| !p.present);
        }
        let bars = Bars {
            bar: sel(ix, &|p| p.bar),
            dd_lo: sel(ix, &|p| p.dd_lo),
            c_lo: sel(ix, &|p| p.c_lo),
        };
        let okv: Vec<bool> = pm.iter().map(|p| p.ok).collect();
        let base_dd = sel(ix, &|p| p.base_dd);
        let (r, f) = rf(
            obs_up.get(mi).map_or(&[][..], |v| v.as_slice()),
            obs_dn.get(mi).map_or(&[][..], |v| v.as_slice()),
        );
        let st = month_tier(
            &sel(ix, &|p| p.m_obs),
            &sel(ix, &|p| p.dd_obs),
            &base_dd,
            &okv,
            &bars,
            r,
            f,
        );
        if let Some(s) = stat.get_mut(mi) {
            *s = st;
        }
        // a draw read as a cell of this month
        for ci in 0..2 {
            for d in 0..nd {
                let m: Vec<f64> = ix
                    .iter()
                    .map(|&i| {
                        dm.get(ci)
                            .and_then(|a| a.get(i))
                            .map_or(f64::NAN, |v| at(v, d))
                    })
                    .collect();
                let dv: Vec<f64> = ix
                    .iter()
                    .map(|&i| {
                        dd.get(ci)
                            .and_then(|a| a.get(i))
                            .map_or(f64::NAN, |v| at(v, d))
                    })
                    .collect();
                let gs = gsz.get(mi).copied().unwrap_or(0);
                let lo = d * gs;
                let (u, w) = (
                    up.get(mi)
                        .and_then(|a| a.get(ci))
                        .and_then(|a| a.get(lo..lo + gs))
                        .unwrap_or(&[]),
                    dn.get(mi)
                        .and_then(|a| a.get(ci))
                        .and_then(|a| a.get(lo..lo + gs))
                        .unwrap_or(&[]),
                );
                let (rr, ff) = rf(u, w);
                let t = month_tier(&m, &dv, &base_dd, &okv, &bars, rr, ff).tier;
                if let Some(x) = chance_t
                    .get_mut(ci)
                    .and_then(|a| a.get_mut(d))
                    .and_then(|a| a.get_mut(mi))
                {
                    *x = t;
                }
            }
        }
    }
    for ci in 0..2 {
        for d in 0..nd {
            if let Some(t) = chance_t.get(ci).and_then(|a| a.get(d)) {
                let both = has_month[0] && has_month[1];
                if both && !empty[0] && !empty[1] && is_t123(base_label(t[0], t[1])) {
                    if let Some(x) = chance_cnt.get_mut(ci).and_then(|a| a.get_mut(d)) {
                        *x += 1;
                    }
                }
            }
        }
    }
    // z of the pooled money change: months A, B and both
    let mut z_obs = [[f64::NAN; 2]; 3];
    let mut z_draws: [[Vec<f64>; 2]; 3] = Default::default();
    let groups: [Vec<usize>; 3] = [
        months.first().cloned().unwrap_or_default(),
        months.get(1).cloned().unwrap_or_default(),
        (0..np).collect(),
    ];
    for (gi, ix) in groups.iter().enumerate() {
        let den: f64 = ix
            .iter()
            .filter_map(|&i| parts.get(i))
            .filter(|p| p.present)
            .map(|p| p.den)
            .sum();
        let num: f64 = ix
            .iter()
            .filter_map(|&i| parts.get(i))
            .filter(|p| p.present)
            .map(|p| p.num)
            .sum();
        let obs_m = if den > 0.0 {
            num / den * 100.0
        } else {
            f64::NAN
        };
        for ci in 0..2 {
            let ms: Vec<f64> = (0..nd)
                .map(|d| {
                    let s: f64 = ix
                        .iter()
                        .filter(|&&i| parts.get(i).is_some_and(|p| p.present))
                        .map(|&i| {
                            dnum.get(ci)
                                .and_then(|a| a.get(i))
                                .map_or(0.0, |v| at(v, d))
                        })
                        .sum();
                    if den > 0.0 {
                        s / den * 100.0
                    } else {
                        f64::NAN
                    }
                })
                .collect();
            let (mu, sd) = mean_sd(&ms);
            if let Some(o) = z_obs.get_mut(gi).and_then(|a| a.get_mut(ci)) {
                *o = if sd > 0.0 {
                    (obs_m - mu) / sd
                } else {
                    f64::NAN
                };
            }
            if let Some(zd) = z_draws.get_mut(gi).and_then(|a| a.get_mut(ci)) {
                *zd = ms
                    .iter()
                    .map(|x| if sd > 0.0 { (x - mu) / sd } else { f64::NAN })
                    .collect();
            }
        }
    }
    // R3 / R3b: parts where the cell beats the comparator in m_p AND dd_p
    let mut r3: [[Option<(usize, usize)>; 2]; 2] = [[None; 2]; 2];
    for (vi, suf) in ["-r3", "-r3b"].into_iter().enumerate() {
        let cname = format!("{name}{suf}");
        for (mi, ix) in months.iter().enumerate() {
            let (mut beat, mut cmp) = (0usize, 0usize);
            for &i in ix {
                let (Some(p), Some(pr)) = (cx.parts.get(i), parts.get(i)) else {
                    continue;
                };
                let Some(cv) = p.vars.get(&cname) else {
                    continue;
                };
                if !pr.present || pr.refused == 0.0 {
                    continue;
                }
                let kp: Vec<bool> = p
                    .vars
                    .get(name)
                    .map_or(Vec::new(), |v| v.nref.iter().map(|&n| n > 0).collect());
                let num: f64 = (0..p.syms.len())
                    .filter(|&k| kp.get(k).copied().unwrap_or(false))
                    .map(|k| at(&cv.net, k) - at(&p.base.net, k))
                    .sum();
                let m_c = if pr.den > 0.0 {
                    num / pr.den * 100.0
                } else {
                    f64::NAN
                };
                cmp += 1;
                if pr.m_obs > m_c && pr.dd_obs < worst_dd(cv, p) {
                    beat += 1;
                }
            }
            if cmp > 0 {
                if let Some(x) = r3.get_mut(mi).and_then(|a| a.get_mut(vi)) {
                    *x = Some((beat, cmp));
                }
            }
        }
    }
    let chance = [
        chance_cnt[0].iter().map(|&c| c > 0).collect::<Vec<bool>>(),
        chance_cnt[1].iter().map(|&c| c > 0).collect::<Vec<bool>>(),
    ];
    Ok(CellRes {
        name: g.name.clone(),
        kind: g.kind,
        parts,
        stat,
        empty,
        has_month,
        z_obs,
        z_draws,
        chance,
        r3,
    })
}

// ---------------------------------------------------------------------------------------------------------------- the run

/// The pooled money change (pp of the refused coins' capital) of a cell over the parts of one month.
fn pooled(c: &CellRes, month: usize) -> f64 {
    let (n, d) = c
        .parts
        .iter()
        .filter(|p| p.present && p.month == month)
        .fold((0.0, 0.0), |s, p| (s.0 + p.num, s.1 + p.den));
    if d > 0.0 {
        n / d * 100.0
    } else {
        f64::NAN
    }
}

pub(super) fn f6(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.6}")
    } else {
        String::from("NaN")
    }
}

/// The run on the v5 grid (94 cells): read the parts, label every cell of the grid, write the files.
pub fn run(parts_path: &Path, null: &Path, out: &Path) -> Result<()> {
    run_cells(parts_path, null, out, &grid())
}

/// The run on the cells given (`--grid v5|v6` of the command): the same reading, the cells are the only parameter.
pub fn run_cells(parts_path: &Path, null: &Path, out: &Path, grid_cells: &[GCell]) -> Result<()> {
    let text =
        fs::read_to_string(parts_path).with_context(|| format!("read {}", parts_path.display()))?;
    let mut parts: Vec<PartIn> = Vec::new();
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let label = ln.split('\t').next().unwrap_or("");
        parts.push(read_part(null, label)?);
    }
    if parts.is_empty() {
        bail!("no parts in {}", parts_path.display());
    }
    let mut gcoin: [HashMap<String, usize>; 2] = [HashMap::new(), HashMap::new()];
    for p in &parts {
        for s in &p.syms {
            let m = gcoin.get_mut(p.mi);
            if let Some(m) = m {
                let n = m.len();
                m.entry(s.clone()).or_insert(n);
            }
        }
    }
    let cx = Ctx {
        null,
        parts: &parts,
        gcoin,
    };
    let g = grid_cells;
    let mut cells: Vec<CellRes> = Vec::with_capacity(g.len());
    for c in g {
        cells.push(cell_res(&cx, c)?);
    }
    fs::create_dir_all(out)?;
    // the best-of-94 bar of the 16 parts, per control (§ 5 (2))
    let usable = |c: &CellRes| !c.empty[0] && !c.empty[1] && c.has_month[0] && c.has_month[1];
    let bar94: Vec<f64> = (0..2)
        .map(|ci| {
            let z: Vec<&[f64]> = cells
                .iter()
                .filter(|c| usable(c))
                .filter_map(|c| c.z_draws.get(2).and_then(|a| a.get(ci)).map(Vec::as_slice))
                .collect();
            best_of_bar(&z, u64::try_from(ci).unwrap_or(0))
        })
        .collect();
    let grid_wide: Vec<bool> = cells
        .iter()
        .map(|c| {
            usable(c)
                && (0..2).all(|ci| {
                    c.z_obs
                        .get(2)
                        .and_then(|a| a.get(ci))
                        .is_some_and(|&z| z > bar94.get(ci).copied().unwrap_or(f64::NAN))
                })
        })
        .collect();
    // the selection split: month B picks one cell per concept, month A reads only those
    let mut picks: Vec<usize> = Vec::new();
    let kinds: Vec<Kind> = {
        let mut k: Vec<Kind> = Vec::new();
        for c in &cells {
            if !k.contains(&c.kind) {
                k.push(c.kind);
            }
        }
        k
    };
    for k in &kinds {
        let best = cells
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == *k && !c.empty[1] && c.has_month[1])
            .map(|(i, c)| {
                (
                    i,
                    fmin(
                        c.z_obs.get(1).map_or(f64::NAN, |a| at(a, 0)),
                        c.z_obs.get(1).map_or(f64::NAN, |a| at(a, 1)),
                    ),
                )
            })
            .filter(|(_, z)| z.is_finite())
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = best {
            picks.push(i);
        }
    }
    let bar_a: Vec<f64> = (0..2)
        .map(|ci| {
            let z: Vec<&[f64]> = picks
                .iter()
                .filter_map(|&i| cells.get(i))
                .filter_map(|c| c.z_draws.first().and_then(|a| a.get(ci)).map(Vec::as_slice))
                .collect();
            best_of_bar(&z, 100 + u64::try_from(ci).unwrap_or(0))
        })
        .collect();
    let mut split = String::from(
        "concept,cell,z_B_r1,z_B_r2,z_A_r1,z_A_r2,bar_A_r1,bar_A_r2,m_A_sign_equals_m_B,passes\n",
    );
    let ba0 = bar_a.first().copied().unwrap_or(f64::NAN);
    let ba1 = bar_a.get(1).copied().unwrap_or(f64::NAN);
    for &i in &picks {
        let Some(c) = cells.get(i) else {
            continue;
        };
        let za = c.z_obs.first().copied().unwrap_or([f64::NAN; 2]);
        let zb = c.z_obs.get(1).copied().unwrap_or([f64::NAN; 2]);
        let sign_ok = {
            let (ma, mb) = (pooled(c, 0), pooled(c, 1));
            ma.is_finite() && mb.is_finite() && (ma > 0.0) == (mb > 0.0)
        };
        let pass = za.iter().zip(&bar_a).all(|(z, b)| z > b) && sign_ok;
        let _ = writeln!(
            split,
            "{:?},{},{},{},{},{},{},{},{},{}",
            c.kind,
            c.name,
            f6(zb[0]),
            f6(zb[1]),
            f6(za[0]),
            f6(za[1]),
            f6(ba0),
            f6(ba1),
            sign_ok,
            pass
        );
    }
    fs::write(out.join("split.csv"), split)?;
    // the labels
    let base: Vec<&'static str> = cells
        .iter()
        .map(|c| {
            if c.empty[0] || c.empty[1] {
                "empty"
            } else {
                base_label(c.stat[0].tier, c.stat[1].tier)
            }
        })
        .collect();
    let mut lab = String::from("cell,concept,tier_A,tier_B,a_A,b_A,r_A,f_A,p_A,a_B,b_B,r_B,f_B,p_B,z16_r1,z16_r2,grid_wide,isolated,vol_proxy,label\n");
    let mut nlab = 0usize;
    let mut final_labels: Vec<String> = Vec::new();
    for (i, c) in cells.iter().enumerate() {
        let b = base.get(i).copied().unwrap_or("empty");
        let mut label = String::from(b);
        let nb = neighbours(&g, i);
        let isolated = is_t123(b) && !nb.iter().any(|&j| base.get(j).is_some_and(|l| is_t123(l)));
        if isolated {
            label.push_str(" isolated");
        }
        let gw = grid_wide.get(i).copied().unwrap_or(false);
        if gw {
            label.push_str(" grid-wide");
        }
        let vol =
            c.r3.iter()
                .flatten()
                .flatten()
                .any(|&(beat, cmp)| cmp > 0 && beat < NEED);
        if vol {
            label.push_str(" vol-proxy");
        }
        if c.kind == Kind::C2 {
            label.push_str(" (diagnostic band of C1)");
        }
        if is_t123(b) {
            nlab += 1;
        }
        let (sa, sb) = (c.stat[0], c.stat[1]);
        let _ = writeln!(
            lab,
            "{},{:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{gw},{isolated},{vol},{label}",
            c.name,
            c.kind,
            sa.tier.tag(),
            sb.tier.tag(),
            sa.a,
            sa.b,
            sa.r,
            sa.f,
            f6(sa.p),
            sb.a,
            sb.b,
            sb.r,
            sb.f,
            f6(sb.p),
            f6(c.z_obs[2][0]),
            f6(c.z_obs[2][1])
        );
        final_labels.push(label);
    }
    fs::write(out.join("labels.csv"), lab)?;
    // by part
    let mut bp = String::from("cell,part,month,k_coins,refused,m_obs,bar_p,r1_p95,r2_p95,dd_obs,base_dd,dd_lo,c_lo,r2_ref_p5,r2_ref_p50,r2_ref_p95,unmatched\n");
    for c in &cells {
        for p in c.parts.iter().filter(|p| p.present) {
            let _ = writeln!(
                bp,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                c.name,
                p.label,
                if p.month == 0 { "A" } else { "B" },
                p.k_coins,
                p.refused,
                f6(p.m_obs),
                f6(p.bar),
                f6(p.r1_p95),
                f6(p.r2_p95),
                f6(p.dd_obs),
                f6(p.base_dd),
                f6(p.dd_lo),
                f6(p.c_lo),
                f6(p.r2_ref[0]),
                f6(p.r2_ref[1]),
                f6(p.r2_ref[2]),
                p.unmatched
            );
        }
    }
    fs::write(out.join("by-part.csv"), bp)?;
    // R3 / R3b
    let mut r3 =
        String::from("cell,month,comparator,parts_beating,parts_compared,reads_as_trend_filter\n");
    for c in &cells {
        for (mi, m) in ["A", "B"].into_iter().enumerate() {
            for (vi, v) in ["R3", "R3b"].into_iter().enumerate() {
                if let Some((beat, cmp)) = c.r3.get(mi).and_then(|a| a.get(vi)).copied().flatten() {
                    let _ = writeln!(r3, "{},{m},{v},{beat},{cmp},{}", c.name, beat >= NEED);
                }
            }
        }
    }
    fs::write(out.join("r3.csv"), r3)?;
    // the by-chance count
    // a cell without draw files («empty», or left out by `--only`) has no draw-grid column: it never carries a label in a draw, so it does not cut the grid length
    let nd = cells
        .iter()
        .flat_map(|c| c.chance.iter().map(Vec::len))
        .filter(|&n| n > 0)
        .min()
        .unwrap_or(0);
    let counts: Vec<Vec<f64>> = (0..2)
        .map(|ci| {
            (0..nd)
                .map(|d| {
                    f64_from_usize(
                        cells
                            .iter()
                            .filter(|c| {
                                c.chance
                                    .get(ci)
                                    .and_then(|a| a.get(d))
                                    .copied()
                                    .unwrap_or(false)
                            })
                            .count(),
                    )
                })
                .collect()
        })
        .collect();
    let stats: Vec<(f64, f64)> = counts
        .iter()
        .map(|v| (mean_sd(v).0, pct(v, 95.0)))
        .collect();
    let chance_mean = fmax(
        stats.first().map_or(f64::NAN, |s| s.0),
        stats.get(1).map_or(f64::NAN, |s| s.0),
    );
    let chance_p95 = fmax(
        stats.first().map_or(f64::NAN, |s| s.1),
        stats.get(1).map_or(f64::NAN, |s| s.1),
    );
    let obs_count = f64_from_usize(nlab);
    let reading = chance_reading(obs_count, chance_mean, chance_p95);
    let mut ch = String::from("control,draw_grids,mean,p95\n");
    for (ci, tag) in ["R1", "R2"].into_iter().enumerate() {
        let (m, p) = stats.get(ci).copied().unwrap_or((f64::NAN, f64::NAN));
        let _ = writeln!(ch, "{tag},{nd},{},{}", f6(m), f6(p));
    }
    let _ = writeln!(ch, "chance,{nd},{},{}", f6(chance_mean), f6(chance_p95));
    let _ = writeln!(ch, "observed,1,{obs_count},");
    let _ = writeln!(ch, "reading,,{reading},");
    fs::write(out.join("chance.csv"), ch)?;
    // the text summary
    let mut md = String::new();
    let _ = writeln!(
        md,
        "# TK-1125 trend filter: labels by code (a direction, not a verdict; the critic first)\n"
    );
    let _ = writeln!(md, "Parts {} ({}), cells {}, draws per control {nd}. Best-of-94 bar of the pooled money change (z): R1 {}, R2 {}.", parts.len(), parts.iter().map(|p| p.label.as_str()).collect::<Vec<_>>().join(" "), cells.len(), f6(bar94.first().copied().unwrap_or(f64::NAN)), f6(bar94.get(1).copied().unwrap_or(f64::NAN)));
    let _ = writeln!(md, "Observed T1 + T2 + T3: {nlab}; by chance: mean {}, p95 {} (the larger of R1 and R2 each) -> **{reading}**.", f6(chance_mean), f6(chance_p95));
    let _ = writeln!(
        md,
        "Selection split picks (month B, the largest min z over R1 / R2, per concept): {}.",
        picks
            .iter()
            .filter_map(|&i| cells.get(i))
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(md, "\n| label | cells |\n|---|---|");
    let mut tally: Vec<(String, usize)> = Vec::new();
    for l in &final_labels {
        let key = l.split(' ').next().unwrap_or("").to_string();
        match tally.iter_mut().find(|t| t.0 == key) {
            Some(t) => t.1 += 1,
            None => tally.push((key, 1)),
        }
    }
    tally.sort();
    for (k, n) in tally {
        let _ = writeln!(md, "| {k} | {n} |");
    }
    fs::write(out.join("labels.md"), md)?;
    println!(
        "{{\"stage\":\"regimelabels\",\"parts\":{},\"cells\":{},\"draws\":{nd},\"labels_t123\":{nlab},\"chance_mean\":{},\"chance_p95\":{},\"reading\":\"{reading}\"}}",
        parts.len(),
        cells.len(),
        f6(chance_mean),
        f6(chance_p95)
    );
    Ok(())
}
