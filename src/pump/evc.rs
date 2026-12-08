//! Columnar hourly event files written by `tools/pump/tk965_evc.py` (zstd of `EVC1`, n, 10 × n i64 columns).

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

pub const K_SNAP: i64 = 0;
pub const K_DIFF: i64 = 1;
pub const K_TRADE: i64 = 2;
pub const K_LIQ: i64 = 3;
pub const K_OI: i64 = 4;
pub const K_MARK: i64 = 5;

/// One hour of the stream, sorted by receive time (`ts`).
#[derive(Debug, Default, Clone)]
pub struct Hour {
    pub ts: Vec<i64>,
    pub ex: Vec<i64>,
    pub kind: Vec<i64>,
    pub side: Vec<i64>,
    pub px: Vec<i64>,
    pub qty: Vec<i64>,
    pub u: Vec<i64>,
    pub pu: Vec<i64>,
    pub aux: Vec<i64>,
    pub aux2: Vec<i64>,
}

impl Hour {
    pub fn len(&self) -> usize {
        self.ts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ts.is_empty()
    }

    fn cols_mut(&mut self) -> [&mut Vec<i64>; 10] {
        [
            &mut self.ts,
            &mut self.ex,
            &mut self.kind,
            &mut self.side,
            &mut self.px,
            &mut self.qty,
            &mut self.u,
            &mut self.pu,
            &mut self.aux,
            &mut self.aux2,
        ]
    }

    fn cols(&self) -> [&Vec<i64>; 10] {
        [
            &self.ts, &self.ex, &self.kind, &self.side, &self.px, &self.qty, &self.u, &self.pu,
            &self.aux, &self.aux2,
        ]
    }

    pub fn append(&mut self, o: &Hour) {
        for (a, b) in self.cols_mut().into_iter().zip(o.cols()) {
            a.extend_from_slice(b);
        }
    }

    /// Stable sort of all rows by exchange time (file order kept within one T, so one book message stays contiguous).
    pub fn sort_by_ex(&mut self) {
        let mut idx: Vec<usize> = (0..self.len()).collect();
        // equal T: trades / liquidations / mark / OI before book messages — a diff stamped T already contains the
        // trades at T, so a trade at T must see the book before every diff with T ≥ its T (amendment 6)
        let rank = |k: i64| i64::from(k == K_SNAP || k == K_DIFF);
        idx.sort_by_key(|&i| (self.ex[i], rank(self.kind[i])));
        for c in self.cols_mut() {
            let v: Vec<i64> = idx.iter().map(|&i| c[i]).collect();
            *c = v;
        }
    }

    /// (rows with ex < cutoff, the rest), both in the original order.
    pub fn split_by_ex(self, cutoff: i64) -> (Hour, Hour) {
        let (mut a, mut b) = (Hour::default(), Hour::default());
        for i in 0..self.len() {
            let dst = if self.ex[i] < cutoff { &mut a } else { &mut b };
            for (d, s) in dst.cols_mut().into_iter().zip(self.cols()) {
                d.push(s[i]);
            }
        }
        (a, b)
    }
}

pub fn decode(raw: &[u8]) -> Result<Hour> {
    if raw.len() < 12 || &raw[..4] != b"EVC1" {
        bail!("not an EVC1 file");
    }
    let n = u64::from_le_bytes(raw[4..12].try_into()?) as usize;
    if raw.len() != 12 + 10 * 8 * n {
        bail!("EVC1 length {} != 12 + 80·{}", raw.len(), n);
    }
    let col = |k: usize| -> Vec<i64> {
        let s = 12 + k * 8 * n;
        raw[s..s + 8 * n]
            .chunks_exact(8)
            .map(|c| i64::from_le_bytes(c.try_into().expect("8 bytes")))
            .collect()
    };
    Ok(Hour {
        ts: col(0),
        ex: col(1),
        kind: col(2),
        side: col(3),
        px: col(4),
        qty: col(5),
        u: col(6),
        pu: col(7),
        aux: col(8),
        aux2: col(9),
    })
}

pub fn read_hour(path: &Path) -> Result<Hour> {
    let comp = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let raw = zstd::decode_all(&comp[..]).with_context(|| format!("zstd {}", path.display()))?;
    decode(&raw)
}

/// `<dir>/*.evc.zst`, sorted by name (= by hour).
pub fn list_hours(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with(".evc.zst"))
        .collect();
    v.sort();
    Ok(v)
}
