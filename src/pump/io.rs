//! Binary tables shared with Python (`tools/pump/tk965_fit.py`): little-endian, column-major.
//! decisions.bin: b"DEC1", u64 n, u64 nf, t i64[n], etype u8[n], sigma5 f32[n], feat f32[n·nf] (row-major).
//! labels.bin: b"LAB1", u64 n, u64 n_models (= 90 templates × 2 sides, model = 2·template + side, side 0 = long), then per
//! model: net_usd f32[n], r_usd f32[n], last_ns i64[n], kind u8[n] (no outcome: net NaN, last i64::MAX).
//! mlabels.bin (amendment 8 market labels, `pump mlabels`): b"MLB1", u32 0, u64 n, u64 n_labels (= 11, order `mlabel::ML_NAMES`),
//! then close i64[n_labels][n] (ns; i64::MAX = censored), val f32[n_labels][n] (σ5 units; NaN = censored), flags u8[n]
//! (bit 0: p0 = last trade, bit 1: no trade before the next decision, bit 2: no price). Header 24 bytes, so every block is
//! aligned to its element size.
//! preds.bin (written by Python): b"PRD1", u64 n, u64 n_models, pred f32[n_models·n] (NaN = no fit < t).

use super::label::Outcome;
use super::mlabel::{MLabels, N_ML};
use super::pass::Decisions;
use anyhow::{bail, Result};
use std::io::Write;
use std::path::Path;

trait Le: Copy {
    fn le(self, out: &mut Vec<u8>);
}
impl Le for i64 {
    fn le(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl Le for f32 {
    fn le(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl Le for u8 {
    fn le(self, out: &mut Vec<u8>) {
        out.push(self);
    }
}

fn put<T: Le>(w: &mut impl Write, v: &[T]) -> Result<()> {
    let mut b = Vec::with_capacity(v.len() * 8);
    for &x in v {
        x.le(&mut b);
    }
    w.write_all(&b)?;
    Ok(())
}

pub fn write_decisions(path: &Path, d: &Decisions, nf: usize) -> Result<()> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(path)?);
    w.write_all(b"DEC1")?;
    w.write_all(&(d.t.len() as u64).to_le_bytes())?;
    w.write_all(&(nf as u64).to_le_bytes())?;
    put(&mut w, &d.t)?;
    put(&mut w, &d.etype)?;
    put(&mut w, &d.sigma5)?;
    put(&mut w, &d.feat)?;
    Ok(())
}

/// `outs[model][decision]`.
pub fn write_labels(path: &Path, outs: &[Vec<Option<Outcome>>]) -> Result<()> {
    let n = outs.first().map(|v| v.len()).unwrap_or(0);
    let mut w = std::io::BufWriter::new(std::fs::File::create(path)?);
    w.write_all(b"LAB1")?;
    w.write_all(&(n as u64).to_le_bytes())?;
    w.write_all(&(outs.len() as u64).to_le_bytes())?;
    for v in outs {
        let net: Vec<f32> = v
            .iter()
            .map(|o| o.map(|o| o.net_usd).unwrap_or(f32::NAN))
            .collect();
        let r: Vec<f32> = v
            .iter()
            .map(|o| o.map(|o| o.r_usd).unwrap_or(f32::NAN))
            .collect();
        let last: Vec<i64> = v
            .iter()
            .map(|o| o.map(|o| o.last_ns).unwrap_or(i64::MAX))
            .collect();
        let kind: Vec<u8> = v.iter().map(|o| o.map(|o| o.kind).unwrap_or(0)).collect();
        put(&mut w, &net)?;
        put(&mut w, &r)?;
        put(&mut w, &last)?;
        put(&mut w, &kind)?;
    }
    Ok(())
}

pub fn write_mlabels(path: &Path, o: &MLabels) -> Result<()> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(path)?);
    w.write_all(b"MLB1")?;
    w.write_all(&0u32.to_le_bytes())?;
    w.write_all(&(o.n as u64).to_le_bytes())?;
    w.write_all(&(N_ML as u64).to_le_bytes())?;
    for c in &o.close {
        put(&mut w, c)?;
    }
    for v in &o.val {
        put(&mut w, v)?;
    }
    put(&mut w, &o.flags)?;
    Ok(())
}

/// → (n_models, preds[model][decision]).
pub fn read_preds(path: &Path, n: usize) -> Result<Vec<Vec<f32>>> {
    let b = std::fs::read(path)?;
    if b.len() < 20 || &b[..4] != b"PRD1" {
        bail!("{}: not PRD1", path.display());
    }
    let nn = u64::from_le_bytes(b[4..12].try_into()?) as usize;
    let nm = u64::from_le_bytes(b[12..20].try_into()?) as usize;
    if nn != n || b.len() != 20 + 4 * nn * nm {
        bail!(
            "{}: n {} (expected {}), models {}, len {}",
            path.display(),
            nn,
            n,
            nm,
            b.len()
        );
    }
    Ok((0..nm)
        .map(|k| {
            b[20 + 4 * k * n..20 + 4 * (k + 1) * n]
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes(c.try_into().expect("4 bytes")))
                .collect()
        })
        .collect())
}
