//! The flat files of the events stages: TSV with shortest round-trip floats (a float is exact on both sides, as `wickentry::io`), `syms.txt` one symbol a line.
//! Floats are written with Rust's `{}` (shortest representation that parses back to the same double; NaN as `nan`, infinities as `inf` / `-inf`), integers as integers.

use super::Cand;
use anyhow::{bail, Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// One float as the files carry it.
pub fn fmt_f(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else if x == f64::INFINITY {
        "inf".to_string()
    } else if x == f64::NEG_INFINITY {
        "-inf".to_string()
    } else {
        format!("{x}")
    }
}

pub fn write_lines(path: &Path, lines: &[String]) -> Result<()> {
    let mut s = lines.join("\n");
    s.push('\n');
    fs::write(path, s).with_context(|| path.display().to_string())
}

pub fn read_lines(path: &Path) -> Result<Vec<String>> {
    let s = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    Ok(s.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// A table of floats: a header line of names, then one row per line, TAB separated.
pub fn write_matrix(path: &Path, cols: &[&str], rows: &[Vec<f64>]) -> Result<()> {
    let mut s = cols.join("\t");
    s.push('\n');
    for r in rows {
        for (k, &x) in r.iter().enumerate() {
            if k > 0 {
                s.push('\t');
            }
            s.push_str(&fmt_f(x));
        }
        s.push('\n');
    }
    fs::write(path, s).with_context(|| path.display().to_string())
}

/// The table back: (names, rows).
pub fn read_matrix(path: &Path) -> Result<(Vec<String>, Vec<Vec<f64>>)> {
    let s = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut it = s.lines();
    let head: Vec<String> = it
        .next()
        .context("empty table")?
        .split('\t')
        .map(str::to_string)
        .collect();
    let mut rows = Vec::new();
    for (n, line) in it.enumerate() {
        if line.is_empty() {
            continue;
        }
        let r: Result<Vec<f64>> = line
            .split('\t')
            .map(|c| {
                c.parse::<f64>()
                    .with_context(|| format!("{}: row {} cell {c:?}", path.display(), n + 2))
            })
            .collect();
        let r = r?;
        if r.len() != head.len() {
            bail!(
                "{}: row {} has {} cells, the header {}",
                path.display(),
                n + 2,
                r.len(),
                head.len()
            );
        }
        rows.push(r);
    }
    Ok((head, rows))
}

/// The columns of `candidates.tsv`.
pub const CAND_COLS: [&str; 17] = [
    "coin", "side", "i", "depth", "z", "share", "wb", "natr", "q", "q60", "ret", "pc", "px", "lo",
    "hi", "op", "rank",
];

pub fn write_cands(path: &Path, cands: &[Cand]) -> Result<()> {
    let mut s = CAND_COLS.join("\t");
    s.push('\n');
    for c in cands {
        let _ = write!(s, "{}\t{}\t{}", c.coin, c.side, c.i);
        for x in [
            c.depth, c.z, c.share, c.wb, c.natr, c.q, c.q60, c.ret, c.pc, c.px, c.lo, c.hi, c.op,
            c.rank,
        ] {
            s.push('\t');
            s.push_str(&fmt_f(x));
        }
        s.push('\n');
    }
    fs::write(path, s).with_context(|| path.display().to_string())
}

pub fn read_cands(path: &Path) -> Result<Vec<Cand>> {
    let (head, rows) = read_matrix(path)?;
    if head.iter().map(String::as_str).ne(CAND_COLS) {
        bail!("{}: not a candidates table", path.display());
    }
    Ok(rows
        .iter()
        .map(|r| {
            let g = |k: usize| r.get(k).copied().unwrap_or(f64::NAN);
            Cand {
                coin: crate::wickwalk::num::usize_from_f64(g(0)),
                side: if g(1) > 0.0 { 1 } else { -1 },
                i: crate::wickwalk::num::i64_from_f64(g(2)),
                depth: g(3),
                z: g(4),
                share: g(5),
                wb: g(6),
                natr: g(7),
                q: g(8),
                q60: g(9),
                ret: g(10),
                pc: g(11),
                px: g(12),
                lo: g(13),
                hi: g(14),
                op: g(15),
                rank: g(16),
            }
        })
        .collect())
}
