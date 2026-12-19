//! TK-1125 trend filter, amendment A1 of PS-1424 (Chronicle PS-1425): the reading of a cell against R1, R2 and the circular shift R4 — `alpha-wick regimer4 --parts PARTS.tsv --null DIR --out DIR`.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//! Reads what `regimenull` wrote (`obs.csv`, `syms.txt`, `draws-<cell>-r1|r2.f64`) and what `regimecheck --check shift` added (`draws-<cell>-r4.f64`); writes `r4.csv` (per cell) and `r4-by-part.csv` (per cell and part).
//! The registered labels of PS-1424 are not touched: this is the second reading beside them, defined in the amendment (items 1 – 5). No verdict follows from it.

use super::num::f64_from_usize;
use super::regimelabels::{
    at, base_label, best_of_bar, f6, fmax, fmin, mean_sd, month_tier, pct, read_draws, read_part,
    worst_dd, Bars, PartIn, Tier, NEED, PP,
};
use crate::wickfit::regime::{grid, Cell as GCell};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// One cell in one part against the three controls.
#[derive(Clone, Debug, Default)]
pub(super) struct PartR4 {
    pub(super) present: bool,
    pub(super) refused: f64,
    pub(super) num: f64,
    pub(super) den: f64,
    pub(super) m_obs: f64,
    pub(super) dd_obs: f64,
    pub(super) base_dd: f64,
    /// p5 / p95 of `m_p` under R1 and under R4
    pub(super) r1_p5: f64,
    pub(super) r1_p95: f64,
    pub(super) r4_p5: f64,
    pub(super) r4_p95: f64,
    /// R2: p5 of `m_p`, p50 of the refused count
    pub(super) r2_p5: f64,
    pub(super) r2_ref50: f64,
    /// p5 of `dd_p` under R1 and under R4
    pub(super) dd_p5_r1: f64,
    pub(super) dd_p5_r4: f64,
    /// the draws' pooled money change numerators ($) under R1 and R4
    pub(super) num_d: [Vec<f64>; 2],
}

/// The counts of a cell in a month under R4 and the support of a C reading.
#[derive(Clone, Debug)]
pub(super) struct MonthR4 {
    pub(super) tier: Tier,
    pub(super) a: usize,
    pub(super) b: usize,
    pub(super) r: usize,
    pub(super) f: usize,
    pub(super) c_r4: usize,
    pub(super) c_r1: usize,
    pub(super) c_r2: usize,
    pub(super) matched: usize,
    pub(super) c_matched: usize,
    pub(super) empty: bool,
    pub(super) has: bool,
}

/// One word for the support of a C cell-month (amendment A1, item 2): the first that holds.
pub(super) fn support_word(c_r4: usize, c_r1: usize, c_r2: usize) -> &'static str {
    if c_r4 >= NEED {
        "C-R4"
    } else if c_r1 >= NEED {
        "C-R1only"
    } else if c_r2 >= NEED {
        "C-R2only"
    } else {
        "notC"
    }
}

/// A part is «matched» when R2's p50 refused count is at least half of the cell's (spec § 6).
pub(super) fn is_matched(p: &PartR4) -> bool {
    p.present && p.refused > 0.0 && p.r2_ref50 >= 0.5 * p.refused
}

/// The draws of a control reduced to the statistics of one part: `m_p`, `dd_p`, the refused count, the numerator ($).
fn reduce(rows: &[Vec<f64>], kp: &[bool], den: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let (mut m, mut dd, mut rf, mut nm) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for row in rows {
        let delta = row.get(2..).unwrap_or(&[]);
        let num: f64 = delta
            .iter()
            .zip(kp)
            .filter(|(_, k)| **k)
            .map(|(x, _)| *x)
            .sum();
        nm.push(num);
        m.push(if den > 0.0 {
            num / den * 100.0
        } else {
            f64::NAN
        });
        dd.push(at(row, 1));
        rf.push(at(row, 0));
    }
    (m, dd, rf, nm)
}

fn need_draws(null: &Path, p: &PartIn, name: &str, tag: &str) -> Result<Vec<Vec<f64>>> {
    read_draws(null, p, name, tag)?.with_context(|| {
        format!(
            "{}: no draws-{name}-{tag}.f64 (run `regimecheck --check shift` for R4)",
            p.label
        )
    })
}

/// The observed side of one cell in one part and its three controls; `None` when the part has no variant of the cell.
fn part_of(null: &Path, p: &PartIn, name: &str) -> Result<Option<PartR4>> {
    part_of_with(null, p, name, true)
}

/// As [`part_of`]; without `need_r2` the R2 draws are not read and the R2 fields stay `NaN` (spec v8 reads R1 and R4 only, R2 is not used).
pub(super) fn part_of_with(
    null: &Path,
    p: &PartIn,
    name: &str,
    need_r2: bool,
) -> Result<Option<PartR4>> {
    let Some(v) = p.vars.get(name) else {
        return Ok(None);
    };
    let kp: Vec<bool> = v.nref.iter().map(|&n| n > 0).collect();
    let den: f64 = kp
        .iter()
        .zip(&p.cap)
        .filter(|(k, _)| **k)
        .map(|(_, c)| *c)
        .sum();
    let num: f64 = (0..p.syms.len())
        .filter(|&i| kp.get(i).copied().unwrap_or(false))
        .map(|i| at(&v.net, i) - at(&p.base.net, i))
        .sum();
    let refused = f64_from_usize(v.nref.iter().sum::<usize>());
    let (m1, d1, _, n1) = reduce(&need_draws(null, p, name, "r1")?, &kp, den);
    let (m2, r2) = if need_r2 {
        let (m2, _, r2, _) = reduce(&need_draws(null, p, name, "r2")?, &kp, den);
        (m2, r2)
    } else {
        (Vec::new(), Vec::new())
    };
    let (m4, d4, r4n, n4) = reduce(&need_draws(null, p, name, "r4")?, &kp, den);
    if let Some(bad) = r4n.iter().find(|&&x| (x - refused).abs() > 0.5) {
        bail!(
            "{}: cell {name}: an R4 draw refuses {bad} fills, the cell {refused}: R4 must keep the count",
            p.label
        );
    }
    Ok(Some(PartR4 {
        present: true,
        refused,
        num,
        den,
        m_obs: if den > 0.0 {
            num / den * 100.0
        } else {
            f64::NAN
        },
        dd_obs: worst_dd(v, p),
        base_dd: worst_dd(&p.base, p),
        r1_p5: pct(&m1, 5.0),
        r1_p95: pct(&m1, 95.0),
        r4_p5: pct(&m4, 5.0),
        r4_p95: pct(&m4, 95.0),
        r2_p5: pct(&m2, 5.0),
        r2_ref50: pct(&r2, 50.0),
        dd_p5_r1: pct(&d1, 5.0),
        dd_p5_r4: pct(&d4, 5.0),
        num_d: [n1, n4],
    }))
}

/// The pooled money change of the present parts of `ps` standardised on the cell's own R1 and R4 draws: the observed z and the draws' z, per control.
pub(super) fn pooled_z(ps: &[&PartR4]) -> ([f64; 2], [Vec<f64>; 2]) {
    let present: Vec<&&PartR4> = ps.iter().filter(|p| p.present).collect();
    let den: f64 = present.iter().map(|p| p.den).sum();
    let num: f64 = present.iter().map(|p| p.num).sum();
    let obs_m = if den > 0.0 {
        num / den * 100.0
    } else {
        f64::NAN
    };
    let nd = present
        .iter()
        .flat_map(|p| p.num_d.iter().map(Vec::len))
        .min()
        .unwrap_or(0);
    let mut z_obs = [f64::NAN; 2];
    let mut z_draws: [Vec<f64>; 2] = Default::default();
    for ci in 0..2 {
        let ms: Vec<f64> = (0..nd)
            .map(|d| {
                let s: f64 = present
                    .iter()
                    .map(|p| p.num_d.get(ci).map_or(0.0, |v| at(v, d)))
                    .sum();
                if den > 0.0 {
                    s / den * 100.0
                } else {
                    f64::NAN
                }
            })
            .collect();
        let (mu, sd) = mean_sd(&ms);
        if let Some(o) = z_obs.get_mut(ci) {
            *o = if sd > 0.0 {
                (obs_m - mu) / sd
            } else {
                f64::NAN
            };
        }
        if let Some(zd) = z_draws.get_mut(ci) {
            *zd = ms
                .iter()
                .map(|x| if sd > 0.0 { (x - mu) / sd } else { f64::NAN })
                .collect();
        }
    }
    (z_obs, z_draws)
}

/// One cell: its parts, its two month readings, the pooled z of the observed cell under R1 and R4 and the draws' z.
pub(super) struct CellR4 {
    pub(super) name: String,
    pub(super) concept: String,
    pub(super) parts: Vec<PartR4>,
    pub(super) months: [MonthR4; 2],
    pub(super) z_obs: [f64; 2],
    pub(super) z_draws: [Vec<f64>; 2],
    /// per choice (one part per month): the pooled z of the observed cell and of its draws under R1 and R4
    pub(super) pairs: Vec<([f64; 2], [Vec<f64>; 2])>,
}

pub(super) fn read_cell(
    null: &Path,
    parts: &[PartIn],
    g: &GCell,
    choices: &[(usize, usize)],
) -> Result<CellR4> {
    let name = g.name.as_str();
    let mut prs: Vec<PartR4> = Vec::with_capacity(parts.len());
    for p in parts {
        prs.push(part_of(null, p, name)?.unwrap_or_default());
    }
    // the coins' rise / fall of this cell: the observed variant of each part
    let mut ud: [HashMap<&str, (usize, usize)>; 2] = [HashMap::new(), HashMap::new()];
    for p in parts {
        let (Some(v), Some(map)) = (p.vars.get(name), ud.get_mut(p.mi)) else {
            continue;
        };
        for (i, sym) in p.syms.iter().enumerate() {
            let cap = at(&p.cap, i);
            if v.nref.get(i).copied().unwrap_or(0) > 0 && cap > 0.0 {
                let d = (at(&v.net, i) - at(&p.base.net, i)) / cap * 100.0;
                let e = map.entry(sym.as_str()).or_insert((0, 0));
                e.0 += usize::from(d >= PP);
                e.1 += usize::from(d <= -PP);
            }
        }
    }
    let rf: Vec<(usize, usize)> = ud
        .iter()
        .map(|x| {
            (
                x.values().filter(|c| c.0 >= NEED).count(),
                x.values().filter(|c| c.1 >= NEED).count(),
            )
        })
        .collect();
    let mut months: Vec<MonthR4> = Vec::with_capacity(2);
    for mi in 0..2 {
        let ix: Vec<usize> = (0..parts.len())
            .filter(|&i| parts.get(i).is_some_and(|p| p.mi == mi))
            .collect();
        let pm: Vec<&PartR4> = ix.iter().filter_map(|&i| prs.get(i)).collect();
        let has = !ix.is_empty();
        let empty = has
            && (pm.iter().filter(|p| p.present && p.refused == 0.0).count() >= 4
                || pm.iter().all(|p| !p.present));
        let sel = |f: &dyn Fn(&PartR4) -> f64| -> Vec<f64> { pm.iter().map(|p| f(p)).collect() };
        let bars = Bars {
            bar: sel(&|p| fmax(p.r1_p95, p.r4_p95)),
            dd_lo: sel(&|p| fmin(p.dd_p5_r1, p.dd_p5_r4)),
            c_lo: sel(&|p| p.r4_p5),
        };
        let ok: Vec<bool> = pm.iter().map(|p| p.present && p.refused > 0.0).collect();
        let (r, f) = rf.get(mi).copied().unwrap_or((0, 0));
        let st = month_tier(
            &sel(&|p| p.m_obs),
            &sel(&|p| p.dd_obs),
            &sel(&|p| p.base_dd),
            &ok,
            &bars,
            r,
            f,
        );
        let below =
            |g: &dyn Fn(&PartR4) -> f64| pm.iter().filter(|p| p.present && p.m_obs < g(p)).count();
        let matched = pm.iter().filter(|p| is_matched(p)).count();
        months.push(MonthR4 {
            tier: st.tier,
            a: st.a,
            b: st.b,
            r,
            f,
            c_r4: st.c,
            c_r1: below(&|p| p.r1_p5),
            c_r2: below(&|p| p.r2_p5),
            matched,
            c_matched: pm
                .iter()
                .filter(|p| is_matched(p) && p.m_obs < p.r2_p5)
                .count(),
            empty,
            has,
        });
    }
    // the pooled 16-part z under R1 and R4, and the z of each choice (one part per month, amendment A3)
    let all: Vec<&PartR4> = prs.iter().collect();
    let (z_obs, z_draws) = pooled_z(&all);
    let pairs: Vec<([f64; 2], [Vec<f64>; 2])> = choices
        .iter()
        .map(|&(ia, ib)| {
            let pair: Vec<&PartR4> = [ia, ib].iter().filter_map(|&i| prs.get(i)).collect();
            pooled_z(&pair)
        })
        .collect();
    let [m0, m1] = <[MonthR4; 2]>::try_from(months).map_err(|_| anyhow::anyhow!("two months"))?;
    Ok(CellR4 {
        name: g.name.clone(),
        concept: format!("{:?}", g.kind),
        parts: prs,
        months: [m0, m1],
        z_obs,
        z_draws,
        pairs,
    })
}

fn mcols(m: &MonthR4) -> String {
    format!(
        "{},{},{},{},{},{},{},{},{},{},{},{}",
        m.tier.tag(),
        m.a,
        m.b,
        m.r,
        m.f,
        m.c_r4,
        m.c_r1,
        m.c_r2,
        m.matched,
        m.c_matched,
        support_word(m.c_r4, m.c_r1, m.c_r2),
        m.empty
    )
}

/// The run on the v5 grid (94 cells): the parts of PARTS.tsv (their labels), every cell of the grid, `r4.csv` and `r4-by-part.csv` into `out`.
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
    let mut cells: Vec<CellR4> = Vec::new();
    for g in grid_cells {
        cells.push(read_cell(null, &parts, g, &[])?);
    }
    let usable = |c: &CellR4| c.months.iter().all(|m| m.has && !m.empty);
    let bar = |ci: usize, tag: u64| -> f64 {
        let z: Vec<&[f64]> = cells
            .iter()
            .filter(|c| usable(c))
            .filter_map(|c| c.z_draws.get(ci).map(Vec::as_slice))
            .collect();
        best_of_bar(&z, tag)
    };
    // R1 keeps the tag 0 of `regimelabels` (the bar must reproduce its 3.03); R4 has its own tag
    let (bar1, bar4) = (bar(0, 0), bar(1, 2));
    fs::create_dir_all(out)?;
    let mut csv = String::from("cell,concept,L4,tier_A,a_A,b_A,r_A,f_A,c_r4_A,c_r1_A,c_r2_A,matched_A,c_matched_A,support_A,empty_A,tier_B,a_B,b_B,r_B,f_B,c_r4_B,c_r1_B,c_r2_B,matched_B,c_matched_B,support_B,empty_B,z16_r1,z16_r4,bar94_r1,bar94_r4,above_r1,above_r4\n");
    let mut bp = String::from("cell,part,present,refused,m_obs,r1_p5,r1_p95,r4_p5,r4_p95,r2_p5,r2_ref_p50,matched,dd_obs,base_dd,r1_dd_p5,r4_dd_p5\n");
    for c in &cells {
        let ab = |ci: usize, b: f64| usable(c) && c.z_obs.get(ci).is_some_and(|&z| z > b);
        {
            let [a0, a1] = &c.months;
            let label = if a0.empty || a1.empty {
                "empty"
            } else {
                base_label(a0.tier, a1.tier)
            };
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{},{},{},{}",
                c.name,
                c.concept,
                label,
                mcols(a0),
                mcols(a1),
                f6(at(&c.z_obs, 0)),
                f6(at(&c.z_obs, 1)),
                f6(bar1),
                f6(bar4),
                ab(0, bar1),
                ab(1, bar4)
            );
        }
        for (p, pr) in parts.iter().zip(&c.parts) {
            let _ = writeln!(
                bp,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                c.name,
                p.label,
                pr.present,
                pr.refused,
                f6(pr.m_obs),
                f6(pr.r1_p5),
                f6(pr.r1_p95),
                f6(pr.r4_p5),
                f6(pr.r4_p95),
                f6(pr.r2_p5),
                f6(pr.r2_ref50),
                is_matched(pr),
                f6(pr.dd_obs),
                f6(pr.base_dd),
                f6(pr.dd_p5_r1),
                f6(pr.dd_p5_r4)
            );
        }
    }
    fs::write(out.join("r4.csv"), csv)?;
    fs::write(out.join("r4-by-part.csv"), bp)?;
    println!(
        "regimer4: {} cells, {} parts; best-of bar R1 {} (tag 0), R4 {} (tag 2)",
        cells.len(),
        parts.len(),
        f6(bar1),
        f6(bar4)
    );
    Ok(())
}
