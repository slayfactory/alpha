//! The flat input and output of the walker (no npz reader: the exporter `tools/p42/tk1125/wick_walk_export.py` writes TSV with shortest round-trip floats, so a float is exact on both sides).
//!
//! Fills file: line 1 `#meta key=value ...` (`phase`, `ms0`, `ms1`, `off` of the series, `lad` = the ladder multiples of the base, `base`), line 2 the column names, then one row per STORED fill (the `ctrl-live` rows of a run file):
//! `coin sym D wend src rung sd ie t_in p_in level centre sigma unit sec natf cap` (`natf` NaN = unknown, `cap` = the coin's capital in $, 0 = none).
//! Cells file: `name tau natf p0 .. p25` per line (`tau > 0`: the centre with memory `tau` seconds, `natf` 1 = the cell reads the fills' NATR, 0 = it is walked without; `p*` = the stack parameters, `kernel::P_*`); a line with only `p0 .. p17` (the Python kernel's parameters) or `p0 .. p21` (the stop modes) is padded with zeros; `p22 .. p25` are the size levers (`kernel::P_SCUTR` .. `P_RWT`).
//! Output: `rows.f64` (little-endian `f64`, 13 columns: cell, coin, D, src, ie, then the 8 columns X of the walker with the exit index in the whole slice), `m.f64` (7 columns: cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills),
//! `cells.txt` (the names, one per line, the cell index = the line).

use super::kernel::{NPAR, NPAR_LEGACY, NPAR_STOPS, P_RWT, P_SCUTF, P_SCUTR};
use super::num::{i64_from_f64, u32_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct FillRow {
    pub coin: u32,
    pub d: f64,
    pub wend: f64,
    pub src: f64,
    pub rung: f64,
    pub sd: f64,
    pub ie: usize,
    /// the entry print's time, ms
    pub t_in: i64,
    pub p_in: f64,
    pub level: f64,
    pub centre: f64,
    pub unit: f64,
    pub sec: i64,
    pub natf: f64,
    pub cap: f64,
    /// the base exit's time, ms (`t_out0` of an entry engine's fills file = the `ctrl-live` exit; `None` = no such column)
    pub t_out0: Option<i64>,
}

pub struct FillsFile {
    pub meta: HashMap<String, String>,
    /// coin id -> symbol
    pub syms: HashMap<u32, String>,
    pub rows: Vec<FillRow>,
}

impl FillsFile {
    pub fn meta_f64(&self, k: &str) -> Result<f64> {
        self.meta
            .get(k)
            .ok_or_else(|| anyhow!("fills file has no meta {k}"))?
            .parse::<f64>()
            .with_context(|| format!("meta {k}"))
    }
    pub fn lad(&self) -> Result<Vec<f64>> {
        self.meta
            .get("lad")
            .ok_or_else(|| anyhow!("fills file has no meta lad"))?
            .split(',')
            .map(|x| x.parse::<f64>().map_err(Into::into))
            .collect()
    }
}

fn pf(s: &str, what: &str) -> Result<f64> {
    s.parse::<f64>()
        .with_context(|| format!("float {what}: {s:?}"))
}

pub fn read_fills(path: &Path) -> Result<FillsFile> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head = lines.next().ok_or_else(|| anyhow!("empty fills file"))?;
    let mut meta = HashMap::new();
    for kv in head
        .strip_prefix("#meta")
        .ok_or_else(|| anyhow!("fills file: line 1 must start with #meta"))?
        .split_whitespace()
    {
        let (k, v) = kv.split_once('=').ok_or_else(|| anyhow!("bad meta {kv}"))?;
        meta.insert(k.to_string(), v.to_string());
    }
    let cols: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("fills file has no column line"))?
        .split('\t')
        .collect();
    let ix = |n: &str| {
        cols.iter()
            .position(|c| *c == n)
            .ok_or_else(|| anyhow!("fills file has no column {n}"))
    };
    let (ic, isym, id, iw, is, ir, isd, iie, ip, il, ice, iu, isec, in_, icap, itin) = (
        ix("coin")?,
        ix("sym")?,
        ix("D")?,
        ix("wend")?,
        ix("src")?,
        ix("rung")?,
        ix("sd")?,
        ix("ie")?,
        ix("p_in")?,
        ix("level")?,
        ix("centre")?,
        ix("unit")?,
        ix("sec")?,
        ix("natf")?,
        ix("cap")?,
        ix("t_in")?,
    );
    let iout = cols.iter().position(|c| *c == "t_out0");
    let mut syms = HashMap::new();
    let mut rows = Vec::new();
    for (n, ln) in lines.enumerate() {
        if ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        if f.len() != cols.len() {
            bail!(
                "fills row {} has {} fields, expected {}",
                n + 3,
                f.len(),
                cols.len()
            );
        }
        let fld = |i: usize, what: &str| -> Result<f64> {
            pf(
                f.get(i)
                    .copied()
                    .ok_or_else(|| anyhow!("fills row {} has no field {what}", n + 3))?,
                what,
            )
        };
        let coin = u32_from_f64(fld(ic, "coin")?);
        syms.insert(
            coin,
            f.get(isym)
                .ok_or_else(|| anyhow!("fills row {} has no field sym", n + 3))?
                .to_string(),
        );
        rows.push(FillRow {
            coin,
            d: fld(id, "D")?,
            wend: fld(iw, "wend")?,
            src: fld(is, "src")?,
            rung: fld(ir, "rung")?,
            sd: fld(isd, "sd")?,
            ie: usize_from_f64(fld(iie, "ie")?),
            t_in: i64_from_f64(fld(itin, "t_in")?),
            p_in: fld(ip, "p_in")?,
            level: fld(il, "level")?,
            centre: fld(ice, "centre")?,
            unit: fld(iu, "unit")?,
            sec: i64_from_f64(fld(isec, "sec")?),
            natf: fld(in_, "natf")?,
            cap: fld(icap, "cap")?,
            t_out0: iout
                .map(|i| fld(i, "t_out0").map(i64_from_f64))
                .transpose()?,
        });
    }
    Ok(FillsFile { meta, syms, rows })
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub name: String,
    pub tau: f64,
    pub use_natf: bool,
    pub par: [f64; NPAR],
    /// the `onepos` mode (`position.rs`): a trailing field `onepos` on the row; only the `ctrl-live` parameter row (all zero) is allowed with it
    pub onepos: bool,
    /// the T1 exit floor margin over the two maker fees, bps: a trailing field `onepos-t1m<m>` (TK-1125 `exit-and-coin/SPEC.md` T1); `None` = the base walk
    pub t1_floor: Option<f64>,
}

pub fn read_cells(path: &Path) -> Result<Vec<Cell>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for ln in text.lines() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let mut f: Vec<&str> = ln.split('\t').collect();
        // a trailing field `onepos` marks the one-position mode (`position.rs`)
        let t1_floor = match f.last().and_then(|l| l.strip_prefix("onepos-t1m")) {
            Some(m) => Some(pf(m, "t1 margin")?),
            None => None,
        };
        if t1_floor.is_some_and(|m| m < 0.0) {
            bail!(
                "cells row {:?}: the T1 margin must not be negative",
                f.first()
            );
        }
        let onepos = t1_floor.is_some() || f.last().is_some_and(|l| *l == "onepos");
        if onepos {
            f.pop();
        }
        if f.len() != 3 + NPAR && f.len() != 3 + NPAR_STOPS && f.len() != 3 + NPAR_LEGACY {
            bail!(
                "cells row {:?} has {} fields, expected {}, {} or {}",
                f.first(),
                f.len(),
                3 + NPAR_LEGACY,
                3 + NPAR_STOPS,
                3 + NPAR
            );
        }
        let [name, tau, natf, rest @ ..] = f.as_slice() else {
            bail!("cells row {:?} is too short", f.first());
        };
        let mut par = [0.0; NPAR];
        for (p, v) in par.iter_mut().zip(rest) {
            *p = pf(v, "par")?;
        }
        // the size levers: a cut fraction in (0, 1) with its trigger, a rung tilt in (-1, 1) (a weight stays positive)
        if par[P_SCUTR] < 0.0 || (par[P_SCUTR] > 0.0 && !(par[P_SCUTF] > 0.0 && par[P_SCUTF] < 1.0))
        {
            bail!("cell {name}: P_SCUTR needs P_SCUTF in (0, 1)");
        }
        if !(par[P_RWT] > -1.0 && par[P_RWT] < 1.0) {
            bail!("cell {name}: P_RWT must lie in (-1, 1)");
        }
        let tau = pf(tau, "tau")?;
        let use_natf = pf(natf, "natf")? > 0.0;
        if onepos && (tau < 0.0 || use_natf || par.iter().any(|&v| v != 0.0)) {
            bail!("cell {name}: the onepos mode takes only the ctrl-live row (natf 0, every parameter 0; tau is the exit centre's memory in seconds, 0 = the base centre)");
        }
        out.push(Cell {
            name: (*name).to_string(),
            tau,
            use_natf,
            par,
            onepos,
            t1_floor,
        });
    }
    Ok(out)
}

/// A flat little-endian `f64` matrix.
pub fn write_f64(path: &Path, rows: &[Vec<f64>]) -> Result<()> {
    let mut w = std::io::BufWriter::new(
        fs::File::create(path).with_context(|| format!("create {}", path.display()))?,
    );
    for r in rows {
        for x in r {
            w.write_all(&x.to_le_bytes())?;
        }
    }
    w.flush()?;
    Ok(())
}

/// Read a flat little-endian `f64` matrix of `ncols` columns (the files `write_f64` wrote).
pub fn read_f64(path: &Path, ncols: usize) -> Result<Vec<Vec<f64>>> {
    let b = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let w = 8 * ncols;
    if ncols == 0 || b.len() % w != 0 {
        bail!(
            "{}: {} bytes is not a whole number of rows of {ncols} f64",
            path.display(),
            b.len()
        );
    }
    Ok(b.chunks_exact(w)
        .map(|r| {
            r.chunks_exact(8)
                .map(|v| f64::from_le_bytes(v.try_into().unwrap_or([0; 8])))
                .collect()
        })
        .collect())
}
