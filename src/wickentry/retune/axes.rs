//! The 20 axes of the retune (`kb/task/TK-1125/retune/axes.tsv`), the cells they make (a level vector -> a base string `parse_base` reads) and the cell file (`cells.tsv`, `book-schema.md`).
//!
//! A cell is a vector of 20 level indices. `-1` marks an axis that is inert on the cell (E1, E2, E4 on an R3 cell: the engine fixes them), `-2` an off-grid value (the live R2's own p15 floor on E2). The base string of a cell always
//! carries `np=1` (SPEC § 4.4: the walker reference is `onepos`) and every extras key, so a cell file is read back without the axes file.

use crate::wickentry::run::{parse_base, Base};
use crate::wickwalk::num::f64_from_usize;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;

pub const N_AXES: usize = 20;
pub const NAMES: [&str; N_AXES] = [
    "B0", "E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9", "E11", "E12", "E13", "E14", "E16",
    "K1", "K2", "K3", "K4", "K5",
];
/// The axis positions the generators use.
pub const B0: usize = 0;
pub const E1: usize = 1;
pub const E2: usize = 2;
pub const E3: usize = 3;
pub const E4: usize = 4;
pub const E5: usize = 5;
pub const E6: usize = 6;
pub const E7: usize = 7;
pub const E8: usize = 8;
pub const E9: usize = 9;
pub const E11: usize = 10;
pub const E12: usize = 11;
pub const E13: usize = 12;
pub const E14: usize = 13;
pub const E16: usize = 14;
pub const K1: usize = 15;
pub const K2: usize = 16;
pub const K3: usize = 17;
pub const K4: usize = 18;
pub const K5: usize = 19;

/// A cell as 20 level indices (see the module doc for the negative marks).
pub type Levels = [i32; N_AXES];

pub struct Axes {
    pub seed_entry: u64,
    pub seed_filter: u64,
    pub n_entry: usize,
    pub n_filter: usize,
    pub phases_stage1: Vec<i64>,
    /// the level values of every axis, as the base string carries them
    pub values: Vec<Vec<String>>,
    /// TK-1125 run M (`gen --ln-wide`): `ln` is not clipped to `12 - lk`; the caller appends `lr` (a geometric ladder) to every base string, the rung count then reads up to `LN_MAX_GEO`. Off = every earlier run.
    pub ln_wide: bool,
}

impl Axes {
    pub fn read(path: &Path) -> Result<Axes> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        Axes::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Axes> {
        let (mut se, mut sf, mut ne, mut nf) = (None, None, None, None);
        let mut phases = vec![0i64, 500];
        let mut values: Vec<Option<Vec<String>>> = vec![None; N_AXES];
        let mut in_table = false;
        for ln in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = ln.split('\t').collect();
            if f.first() == Some(&"axis") {
                in_table = true;
                continue;
            }
            if in_table {
                let [name, _group, levels] = f.as_slice() else {
                    bail!("axes: a table row needs axis, group, levels: {ln:?}");
                };
                let i = NAMES
                    .iter()
                    .position(|n| n == name)
                    .ok_or_else(|| anyhow!("axes: unknown axis {name:?}"))?;
                if let Some(slot) = values.get_mut(i) {
                    *slot = Some(levels.split(',').map(str::to_string).collect());
                }
                continue;
            }
            let [k, v] = f.as_slice() else {
                bail!("axes: a setting is key<TAB>value: {ln:?}");
            };
            match *k {
                "seed_entry" => se = Some(v.parse::<u64>()?),
                "seed_filter" => sf = Some(v.parse::<u64>()?),
                "n_entry" => ne = Some(v.parse::<usize>()?),
                "n_filter" => nf = Some(v.parse::<usize>()?),
                "phases_stage1" => {
                    phases = v
                        .split(',')
                        .map(str::parse::<i64>)
                        .collect::<Result<Vec<_>, _>>()?;
                }
                _ => bail!("axes: unknown setting {k:?}"),
            }
        }
        let values = values
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                v.ok_or_else(|| anyhow!("axes: no row for {}", NAMES.get(i).unwrap_or(&"?")))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Axes {
            seed_entry: se.ok_or_else(|| anyhow!("axes: no seed_entry"))?,
            seed_filter: sf.ok_or_else(|| anyhow!("axes: no seed_filter"))?,
            n_entry: ne.ok_or_else(|| anyhow!("axes: no n_entry"))?,
            n_filter: nf.ok_or_else(|| anyhow!("axes: no n_filter"))?,
            phases_stage1: phases,
            values,
            ln_wide: false,
        })
    }

    /// The value text of a level; `-2` on E2 is the live floor `p15`.
    pub fn value(&self, axis: usize, level: i32) -> Result<String> {
        if level == -2 && axis == E2 {
            return Ok("p15".to_string());
        }
        let l = usize::try_from(level)
            .map_err(|_| anyhow!("axis {}: level {level}", NAMES.get(axis).unwrap_or(&"?")))?;
        self.values
            .get(axis)
            .and_then(|v| v.get(l))
            .cloned()
            .ok_or_else(|| anyhow!("axis {}: no level {level}", NAMES.get(axis).unwrap_or(&"?")))
    }

    /// `base_spec` with value texts that replace the level's value on some axes (the finer levels of stage 2).
    pub fn base_spec_ov(&self, lv: &Levels, ov: &[(usize, String)]) -> Result<String> {
        let g = |a: usize| lv.get(a).copied().unwrap_or(0);
        let val = |a: usize| -> Result<String> {
            match ov.iter().find(|(x, _)| *x == a) {
                Some((_, t)) => Ok(t.clone()),
                None => self.value(a, g(a)),
            }
        };
        let numv = |a: usize| -> Result<f64> {
            let v = val(a)?;
            v.parse::<f64>()
                .with_context(|| format!("axis {}: {v:?}", NAMES.get(a).unwrap_or(&"?")))
        };
        let b0 = self.value(B0, g(B0))?;
        let th = val(E3)?;
        let cap = val(E14)?;
        let re = val(E16)?;
        let amin = val(E12)?;
        let ak = val(E11)?;
        let core = match b0.as_str() {
            "r3" => format!("r3:{th}:{cap}:1:{re}:{amin}:{ak}"),
            "r2" => format!(
                "r2:{}:{}:a{th}@{}:{cap}:1:{re}:{amin}:{ak}",
                val(E1)?,
                val(E2)?,
                val(E4)?
            ),
            other => bail!("axis B0: {other:?} is not r3 / r2"),
        };
        let kg = numv(K1)?;
        let f = numv(K2)?;
        let taux = if f.to_bits() == 1.0f64.to_bits() {
            0.0
        } else {
            1.0 / (f * kg)
        };
        let lk = numv(E8)?;
        let ln = if self.ln_wide {
            numv(E7)?
        } else {
            numv(E7)?.min(12.0 - lk)
        };
        let mut s = core;
        let _ = write!(
            s,
            ";np=1;kg={kg};cl={};nw={};sf={};taux={taux};topn={};rg={};dmax={};ls={};lk={lk};ln={ln}",
            val(K3)?,
            val(K4)?,
            val(K5)?,
            val(E9)?,
            val(E13)?,
            val(E5)?,
            val(E6)?,
        );
        // a wide ladder is only valid with a ratio: it is checked with a probe `lr`, the caller appends the real one
        let probe = if self.ln_wide {
            format!("{s};lr=2")
        } else {
            s.clone()
        };
        parse_base(&probe).with_context(|| format!("the base string {s:?} does not parse"))?;
        Ok(s)
    }
}

/// The levels of a named control; the live R2's floor is the coin's own p15 (`-2` on E2). Every other coordinate sits on a level of the axes file.
pub fn control_levels(ax: &Axes, name: &str) -> Result<Levels> {
    let find = |axis: usize, val: &str| -> Result<i32> {
        let l = ax
            .values
            .get(axis)
            .and_then(|v| v.iter().position(|x| x == val))
            .ok_or_else(|| {
                anyhow!(
                    "control {name}: axis {} has no level {val:?}",
                    NAMES.get(axis).unwrap_or(&"?")
                )
            })?;
        Ok(i32::try_from(l)?)
    };
    let mut lv: Levels = [0; N_AXES];
    let common = [
        (E3, "0.33"),
        (E5, "0"),
        (E6, "1"),
        (E7, "10"),
        (E8, "0"),
        (E9, "20"),
        (E11, "1"),
        (E12, "1440"),
        (E13, "1.5"),
        (E14, "0"),
        (E16, "0"),
        (K1, "0.05"),
        (K2, "1"),
        (K3, "4"),
        (K4, "1800"),
        (K5, "0.0002"),
    ];
    for (a, v) in common {
        if let Some(slot) = lv.get_mut(a) {
            *slot = find(a, v)?;
        }
    }
    let (b0, e1, e2, e4) = match name {
        "ctrl-r3" => ("r3", "10", "none", "1"),
        "ctrl-r2" => ("r2", "10", "p15", "1"),
        "ctrl-r2best" => ("r2", "60", "2", "0"),
        _ => bail!("control {name:?}: ctrl-r3, ctrl-r2 or ctrl-r2best"),
    };
    lv[B0] = find(B0, b0)?;
    lv[E1] = find(E1, e1)?;
    lv[E2] = if e2 == "p15" { -2 } else { find(E2, e2)? };
    lv[E4] = find(E4, e4)?;
    Ok(lv)
}

/// The cells of a cell file for the driver: id and base string (every base must parse and carry `np=1`).
pub fn read_cells(path: &Path) -> Result<Vec<(u32, String, Base)>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let ic = head
        .iter()
        .position(|h| *h == "cell")
        .ok_or_else(|| anyhow!("{}: no column cell", path.display()))?;
    let ib = head
        .iter()
        .position(|h| *h == "base")
        .ok_or_else(|| anyhow!("{}: no column base", path.display()))?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for ln in lines {
        let f: Vec<&str> = ln.split('\t').collect();
        let id: u32 = f.get(ic).ok_or_else(|| anyhow!("a short row"))?.parse()?;
        let base = (*f.get(ib).ok_or_else(|| anyhow!("a short row"))?).to_string();
        if !seen.insert(id) {
            bail!("{}: cell {id} twice", path.display());
        }
        let b = parse_base(&base).with_context(|| format!("cell {id}: base {base:?}"))?;
        if !b.extras().np {
            bail!("cell {id}: the base {base:?} has no np=1 (SPEC § 4.4: every retune base carries it)");
        }
        out.push((id, base, b));
    }
    Ok(out)
}

/// Fraction `a / b` as `f64` (reports).
pub fn frac(a: usize, b: usize) -> f64 {
    f64_from_usize(a) / f64_from_usize(b.max(1))
}
