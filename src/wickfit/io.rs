//! The walker's fills file (`wickwalk::io`, written by `tools/p42/tk1125/wick_walk_export.py`) read as text, its `natf` column recomputed from the minute store, and the file written again.
//!
//! Line 1 `#meta key=value ...` (`phase` = the ms offset of the 1-s grid, `wick_p5.PHASE`), line 2 the column names, then one tab-separated row per stored fill.
//! `natf` = the coin's NATR at the fill's decision second (`wick_p5.natr_at`); the walker reads it only when a cell has a NATR stop / take. Every other column is kept as the exact text it was.
//! A `natf` that the Rust value equals bit for bit keeps its original text, so a file that was right comes back byte for byte (`cmp` is the equality check); a different value is written with the shortest round-trip text.

use super::natr::{coin_natr, natr_at, w0_of};
use crate::wickwalk::num::i64_from_f64;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub struct Fills {
    pub head: String,
    pub cols: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub phase: i64,
}

impl Fills {
    pub fn col(&self, name: &str) -> Result<usize> {
        self.cols
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| anyhow!("fills file has no column {name}"))
    }
}

pub fn read_fills(path: &Path) -> Result<Fills> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head = lines
        .next()
        .ok_or_else(|| anyhow!("empty fills file"))?
        .to_string();
    let meta = head
        .strip_prefix("#meta")
        .ok_or_else(|| anyhow!("fills file: line 1 must start with #meta"))?;
    let mut phase = None;
    for kv in meta.split_whitespace() {
        if let Some(v) = kv.strip_prefix("phase=") {
            phase = Some(v.parse::<i64>().with_context(|| format!("meta {kv}"))?);
        }
    }
    let phase = phase.ok_or_else(|| anyhow!("fills file has no meta phase"))?;
    let cols: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("fills file has no column line"))?
        .split('\t')
        .map(str::to_string)
        .collect();
    let mut rows = Vec::new();
    for (n, ln) in lines.enumerate() {
        if ln.is_empty() {
            continue;
        }
        let f: Vec<String> = ln.split('\t').map(str::to_string).collect();
        if f.len() != cols.len() {
            bail!(
                "fills row {} has {} fields, expected {}",
                n + 3,
                f.len(),
                cols.len()
            );
        }
        rows.push(f);
    }
    Ok(Fills {
        head,
        cols,
        rows,
        phase,
    })
}

fn pf(s: &str, what: &str) -> Result<f64> {
    s.parse::<f64>()
        .with_context(|| format!("float {what}: {s:?}"))
}

/// The NATR of every fill row from the minute store `m42` (one series per distinct coin, `threads` workers).
pub fn recompute_natf(f: &Fills, m42: &Path, threads: usize) -> Result<Vec<f64>> {
    let (isym, id, isec) = (f.col("sym")?, f.col("D")?, f.col("sec")?);
    let mut syms: Vec<&str> = f
        .rows
        .iter()
        .filter_map(|r| r.get(isym).map(String::as_str))
        .collect();
    syms.sort_unstable();
    syms.dedup();
    let next = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<Vec<f32>>>> = Mutex::new((0..syms.len()).map(|_| None).collect());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&sym) = syms.get(i) else {
                    break;
                };
                match coin_natr(m42, sym) {
                    Ok(v) => {
                        if let Ok(mut g) = slots.lock() {
                            if let Some(slot) = g.get_mut(i) {
                                *slot = Some(v);
                            }
                        }
                    }
                    Err(e) => {
                        if let Ok(mut g) = err.lock() {
                            g.get_or_insert(e);
                        }
                        break;
                    }
                }
            });
        }
    });
    if let Ok(mut g) = err.lock() {
        if let Some(e) = g.take() {
            return Err(e);
        }
    }
    let slots = slots.into_inner().unwrap_or_default();
    let by_sym: HashMap<&str, &Vec<f32>> = syms
        .iter()
        .zip(slots.iter())
        .filter_map(|(s, v)| v.as_ref().map(|v| (*s, v)))
        .collect();
    let mut out = Vec::with_capacity(f.rows.len());
    for r in &f.rows {
        let (Some(sym), Some(d), Some(sec)) = (r.get(isym), r.get(id), r.get(isec)) else {
            bail!("fills row is shorter than the column list");
        };
        let natr = by_sym
            .get(sym.as_str())
            .ok_or_else(|| anyhow!("no NATR series for {sym}"))?;
        let w0 = w0_of(pf(d, "D")?, f.phase);
        let sec = i64_from_f64(pf(sec, "sec")?);
        out.push(natr_at(natr, w0, sec));
    }
    Ok(out)
}

/// What the recomputed column differs by from the stored one.
#[derive(Debug, Default)]
pub struct Diff {
    pub rows: usize,
    pub coins: usize,
    /// rows whose bits differ (NaN equals NaN)
    pub n_diff: usize,
    /// rows where one side is NaN and the other is not
    pub n_nan_mismatch: usize,
    pub n_nan_old: usize,
    pub n_nan_new: usize,
    pub max_abs: f64,
    pub max_rel: f64,
}

pub fn compare(old: &[f64], new: &[f64], coins: usize) -> Diff {
    let mut d = Diff {
        rows: old.len(),
        coins,
        ..Diff::default()
    };
    for (&a, &b) in old.iter().zip(new) {
        d.n_nan_old += usize::from(a.is_nan());
        d.n_nan_new += usize::from(b.is_nan());
        if a.is_nan() != b.is_nan() {
            d.n_nan_mismatch += 1;
            d.n_diff += 1;
        } else if !a.is_nan() && a.to_bits() != b.to_bits() {
            d.n_diff += 1;
            let ad = (a - b).abs();
            d.max_abs = d.max_abs.max(ad);
            if a != 0.0 {
                d.max_rel = d.max_rel.max(ad / a.abs());
            }
        }
    }
    d
}

/// The `natf` text of a value: `nan`, or the shortest text that reads back to the same double.
fn natf_text(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x}")
    }
}

/// The file with the `natf` column replaced by `natf` (a row whose stored value is already equal keeps its text); returns the number of rows whose text changed.
pub fn write_fills(f: &Fills, natf: &[f64], out: &Path) -> Result<usize> {
    let inat = f.col("natf")?;
    let mut s = String::with_capacity(64 * f.rows.len());
    s.push_str(&f.head);
    s.push('\n');
    s.push_str(&f.cols.join("\t"));
    s.push('\n');
    let mut changed = 0;
    for (r, &v) in f.rows.iter().zip(natf) {
        let old = r.get(inat).and_then(|x| x.parse::<f64>().ok());
        let same = old.is_some_and(|o| o.to_bits() == v.to_bits() || (o.is_nan() && v.is_nan()));
        for (k, x) in r.iter().enumerate() {
            if k > 0 {
                s.push('\t');
            }
            if k == inat && !same {
                s.push_str(&natf_text(v));
            } else {
                s.push_str(x);
            }
        }
        changed += usize::from(!same);
        s.push('\n');
    }
    fs::write(out, s).with_context(|| format!("write {}", out.display()))?;
    Ok(changed)
}

/// `recompute_natf` + `compare` + `write_fills` in one call: the file at `out` (when given) is the walker's input with the NATR from the minute store.
pub fn rewrite_natf(
    fills: &Path,
    out: Option<&Path>,
    m42: &Path,
    threads: usize,
) -> Result<(Diff, usize)> {
    let f = read_fills(fills)?;
    let new = recompute_natf(&f, m42, threads)?;
    let inat = f.col("natf")?;
    let old: Vec<f64> = f
        .rows
        .iter()
        .map(|r| {
            pf(
                r.get(inat)
                    .ok_or_else(|| anyhow!("fills row is shorter than the column list"))?,
                "natf",
            )
        })
        .collect::<Result<_>>()?;
    let isym = f.col("sym")?;
    let mut coins: Vec<&str> = f
        .rows
        .iter()
        .filter_map(|r| r.get(isym).map(String::as_str))
        .collect();
    coins.sort_unstable();
    coins.dedup();
    let d = compare(&old, &new, coins.len());
    let changed = match out {
        Some(o) => write_fills(&f, &new, o)?,
        None => 0,
    };
    Ok((d, changed))
}
