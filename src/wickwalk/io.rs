//! The flat input and output of the walker (no npz reader: the exporter `tools/p42/tk1125/wick_walk_export.py` writes TSV with shortest round-trip floats, so a float is exact on both sides).
//!
//! Fills file: line 1 `#meta key=value ...` (`phase`, `ms0`, `ms1`, `off` of the series, `lad` = the ladder multiples of the base, `base`), line 2 the column names, then one row per STORED fill (the `ctrl-live` rows of a run file):
//! `coin sym D wend src rung sd ie t_in p_in level centre sigma unit sec natf cap` (`natf` NaN = unknown, `cap` = the coin's capital in $, 0 = none).
//! Cells file: `name tau natf p0 .. p21` per line (`tau > 0`: the centre with memory `tau` seconds, `natf` 1 = the cell reads the fills' NATR, 0 = it is walked without; `p*` = the stack parameters, `kernel::P_*`); a line with only `p0 .. p17` (the Python kernel's parameters) is padded with zeros.
//! Output: `rows.f64` (little-endian `f64`, 13 columns: cell, coin, D, src, ie, then the 8 columns X of the walker with the exit index in the whole slice), `m.f64` (7 columns: cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills),
//! `cells.txt` (the names, one per line, the cell index = the line).

use super::kernel::{NPAR, NPAR_LEGACY};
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
    pub p_in: f64,
    pub level: f64,
    pub centre: f64,
    pub unit: f64,
    pub sec: i64,
    pub natf: f64,
    pub cap: f64,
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
    let (ic, isym, id, iw, is, ir, isd, iie, ip, il, ice, iu, isec, in_, icap) = (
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
    );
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
        let coin = pf(f[ic], "coin")? as u32;
        syms.insert(coin, f[isym].to_string());
        rows.push(FillRow {
            coin,
            d: pf(f[id], "D")?,
            wend: pf(f[iw], "wend")?,
            src: pf(f[is], "src")?,
            rung: pf(f[ir], "rung")?,
            sd: pf(f[isd], "sd")?,
            ie: pf(f[iie], "ie")? as usize,
            p_in: pf(f[ip], "p_in")?,
            level: pf(f[il], "level")?,
            centre: pf(f[ice], "centre")?,
            unit: pf(f[iu], "unit")?,
            sec: pf(f[isec], "sec")? as i64,
            natf: pf(f[in_], "natf")?,
            cap: pf(f[icap], "cap")?,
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
}

pub fn read_cells(path: &Path) -> Result<Vec<Cell>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for ln in text.lines() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        if f.len() != 3 + NPAR && f.len() != 3 + NPAR_LEGACY {
            bail!(
                "cells row {:?} has {} fields, expected {} or {}",
                f.first(),
                f.len(),
                3 + NPAR_LEGACY,
                3 + NPAR
            );
        }
        let mut par = [0.0; NPAR];
        for (i, p) in par.iter_mut().enumerate().take(f.len() - 3) {
            *p = pf(f[3 + i], "par")?;
        }
        out.push(Cell {
            name: f[0].to_string(),
            tau: pf(f[1], "tau")?,
            use_natf: pf(f[2], "natf")? > 0.0,
            par,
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
                .map(|v| f64::from_le_bytes([v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]]))
                .collect()
        })
        .collect())
}
