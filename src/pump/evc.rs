//! Columnar hourly event files written by `tools/pump/tk965_evc.py` (zstd of `EVC1`, n, 10 × n i64 columns).

use anyhow::{bail, Context, Result};
use std::ops::Range;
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

/// Sort key of a row: exchange time, then (equal T) trades / liquidations / mark / OI before book messages — a diff stamped T
/// already contains the trades at T, so a trade at T must see the book before every diff with T ≥ its T (amendment 6).
#[inline]
pub fn key(ex: i64, kind: i64) -> i64 {
    ex * 2 + i64::from(kind == K_SNAP || kind == K_DIFF)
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

    /// Empty every column, keeping the allocations.
    pub fn clear(&mut self) {
        for c in self.cols_mut() {
            c.clear();
        }
    }

    /// Stable sort of all rows by exchange time (file order kept within one T, so one book message stays contiguous).
    /// Equal T: trades / liquidations / mark / OI before book messages (see `key`).
    pub fn sort_by_ex(&mut self) {
        let mut kv: Vec<(i64, u32)> = (0..self.len())
            .map(|i| (key(self.ex[i], self.kind[i]), i as u32))
            .collect();
        if kv.windows(2).all(|w| w[0].0 <= w[1].0) {
            return;
        }
        // (key, row) pairs are unique: the unstable sort gives exactly the stable order
        kv.sort_unstable();
        for c in self.cols_mut() {
            let v: Vec<i64> = kv.iter().map(|&(_, i)| c[i as usize]).collect();
            *c = v;
        }
    }

    /// The same stable order as `sort_by_ex`, by an LSD radix sort on the key (the file is almost sorted but not enough for
    /// the adaptive comparison sorts to be cheap); the buffers are reused between calls.
    pub fn sort_by_ex_radix(&mut self, sc: &mut SortScratch) {
        const BITS: usize = 11;
        let n = self.len();
        if n < 2 {
            return;
        }
        let (mut sorted, mut prev) = (true, i64::MIN);
        let (mut mn, mut mx) = (i64::MAX, i64::MIN);
        for i in 0..n {
            let k = key(self.ex[i], self.kind[i]);
            sorted &= k >= prev;
            prev = k;
            mn = mn.min(k);
            mx = mx.max(k);
        }
        if sorted {
            return;
        }
        sc.a.clear();
        sc.a.extend((0..n).map(|i| {
            (
                key(self.ex[i], self.kind[i]).wrapping_sub(mn) as u64,
                i as u32,
            )
        }));
        let span = mx.wrapping_sub(mn) as u64;
        let bits = 64 - span.leading_zeros() as usize;
        let passes = bits.div_ceil(BITS);
        let mut hist = vec![[0u32; 1 << BITS]; passes];
        for &(k, _) in &sc.a {
            for (p, h) in hist.iter_mut().enumerate() {
                h[((k >> (BITS * p)) & ((1 << BITS) - 1)) as usize] += 1;
            }
        }
        sc.b.clear();
        sc.b.resize(n, (0, 0));
        for (p, h) in hist.iter_mut().enumerate() {
            if h.iter().any(|&c| c as usize == n) {
                continue; // every row has this digit
            }
            let mut acc = 0u32;
            for c in h.iter_mut() {
                let t = *c;
                *c = acc;
                acc += t;
            }
            for &(k, i) in &sc.a {
                let d = ((k >> (BITS * p)) & ((1 << BITS) - 1)) as usize;
                sc.b[h[d] as usize] = (k, i);
                h[d] += 1;
            }
            std::mem::swap(&mut sc.a, &mut sc.b);
        }
        for c in self.cols_mut() {
            sc.col.clear();
            sc.col.extend(sc.a.iter().map(|&(_, i)| c[i as usize]));
            std::mem::swap(c, &mut sc.col);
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

    fn extend_range(&mut self, o: &Hour, r: Range<usize>) {
        for (a, b) in self.cols_mut().into_iter().zip(o.cols()) {
            a.extend_from_slice(&b[r.clone()]);
        }
    }

    fn push_row(&mut self, o: &Hour, i: usize) {
        for (a, b) in self.cols_mut().into_iter().zip(o.cols()) {
            a.push(b[i]);
        }
    }

    /// First row of `[lo, hi)` whose key is ≥ `k` (rows sorted by key).
    fn lower(&self, mut lo: usize, mut hi: usize, k: i64) -> usize {
        while lo < hi {
            let m = lo + (hi - lo) / 2;
            if key(self.ex[m], self.kind[m]) < k {
                lo = m + 1;
            } else {
                hi = m;
            }
        }
        lo
    }

    /// Rows with ex < cutoff form a prefix of a sorted hour.
    pub fn cut_ex(&self, cutoff: i64) -> usize {
        self.ex.partition_point(|&e| e < cutoff)
    }

    /// Append the stable merge of two key-sorted row ranges (equal keys: rows of `a` first).
    pub fn merge_into(&mut self, a: &Hour, ar: Range<usize>, b: &Hour, br: Range<usize>) {
        let mut bp = br.start;
        for i in ar {
            let p = b.lower(bp, br.end, key(a.ex[i], a.kind[i]));
            self.extend_range(b, bp..p);
            self.push_row(a, i);
            bp = p;
        }
        self.extend_range(b, bp..br.end);
    }
}

/// Reusable buffers of `Hour::sort_by_ex_radix`.
#[derive(Default)]
pub struct SortScratch {
    a: Vec<(u64, u32)>,
    b: Vec<(u64, u32)>,
    col: Vec<i64>,
}

/// One file: rows stably sorted by key, plus the receive time of its first row (file order).
pub struct SortedHour {
    pub first_ts: Option<i64>,
    pub h: Hour,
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

/// Read, decode and sort one file. The zstd stream is decoded straight into the ten columns of `h` (recycled buffers,
/// no intermediate raw copy).
pub fn read_sorted(path: &Path, mut h: Hour, sc: &mut SortScratch) -> Result<SortedHour> {
    use std::io::Read;
    let f = std::fs::File::open(path).with_context(|| format!("read {}", path.display()))?;
    let mut dec = zstd::Decoder::new(f).with_context(|| format!("zstd {}", path.display()))?;
    let ctx = || format!("zstd {}", path.display());
    let mut hd = [0u8; 12];
    dec.read_exact(&mut hd).with_context(ctx)?;
    if &hd[..4] != b"EVC1" {
        bail!("{}: not an EVC1 file", path.display());
    }
    let n = u64::from_le_bytes(hd[4..12].try_into()?) as usize;
    for c in h.cols_mut() {
        c.clear();
        c.resize(n, 0);
        // SAFETY: i64 has no padding and every bit pattern is valid; the file is little-endian like the host.
        let b = unsafe { std::slice::from_raw_parts_mut(c.as_mut_ptr().cast::<u8>(), 8 * n) };
        dec.read_exact(b).with_context(ctx)?;
    }
    let mut extra = [0u8; 1];
    if dec.read(&mut extra).with_context(ctx)? != 0 {
        bail!("{}: EVC1 longer than 12 + 80·{}", path.display(), n);
    }
    let first_ts = h.ts.first().copied();
    h.sort_by_ex_radix(sc);
    Ok(SortedHour { first_ts, h })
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
