//! TK-1108 xgrid, output streaming: where the finished variants of the engine go.
//!
//! The walk produces one fixed-size [`VarOut`] per variant (trial). Nothing is written per variant as a file: the
//! records go through per-thread [`Handle`]s of one [`Sink`] into
//!   (a) a top-K by a chosen key (K up to 1e6): each handle keeps a candidate buffer pruned by `select_nth_unstable`
//!       when it reaches 2K, with a one-compare reject threshold (the K-th best key seen by the handle, raised by the
//!       K-th best key published by any other handle), merged once at the end — the result is exact and does not
//!       depend on the thread count or the order of arrival (ties on the key go to the smaller trial id);
//!   (b) an optional full dump ([`Dump`]): one memory-mapped file, columnar (a column per field, one slot per trial
//!       id, little-endian), a header with the variant grid spec ([`GridSpec`]: a trial id decodes back to the key
//!       values) and a written-bitmap (a trial pushed twice or never is a hard failure / a `complete = false` flag);
//!   (c) counters: variants seen, wall seconds, records a second ([`Stats`]).
//!
//! Hot path ([`Handle::push`]): no allocation after the buffers have grown once, no lock, no wall clock; the only
//! shared write is `fetch_max` on the reject threshold when a handle prunes (once per K records that entered).
//! Parallelism is the caller's: a handle per worker thread ([`Sink::run`] is a ready loop on `std::thread::scope`).
//!
//! Money in the record is fixed point: `FX_SCALE` units to one money unit (cents), `i32` for a month, `i64` for sums
//! over the window. [`fx`] converts from `f64` and fails hard (never saturates silently).

use std::cmp::Ordering;
use std::fs::{File, OpenOptions};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "out_tests.rs"]
mod out_tests;

/// Month buckets in a record: 16 buckets 01.08.2025 … 13.11.2026 + the 17th to 10.12 (`xgrid-table v1` window).
pub const NM: usize = 17;
/// Fixed point: `FX_SCALE` units = one unit of the caller's money measure (the walk uses % of the stake, so one
/// unit = 1e-4 %). Months fit `i32` (±214 748 units), the sums over the window `i64`.
pub const FX_SCALE: i64 = 10_000;
/// Decimals a fixed-point value prints with (`FX_SCALE = 10^DECIMALS`).
pub const DECIMALS: usize = 4;
/// Size of one record in the fixed binary encoding ([`VarOut::to_le`], the top-K file).
pub const REC_BYTES: usize = 8 + NM * 4 + 3 * (4 + 8) + 4 + 1 + 8 + 4 + 4;

/// Money (`f64`) to fixed point, rounded half away from zero (SSE2 only: no libm call). A non-finite value or one
/// outside `i32` is a bug of the caller: it panics, it is never clipped.
#[inline]
pub fn fx(v: f64) -> i32 {
    let y = v * FX_SCALE as f64;
    assert!(
        y.abs() < f64::from(i32::MAX) - 1.0,
        "fx: {v} does not fit the fixed point"
    );
    (y + 0.5f64.copysign(y)) as i32
}

/// The same for a sum over the window (`i64`).
#[inline]
pub fn fx64(v: f64) -> i64 {
    let y = v * FX_SCALE as f64;
    assert!(y.abs() < 9.0e18, "fx64: {v} does not fit the fixed point");
    (y + 0.5f64.copysign(y)) as i64
}

/// One finished record of the walk. `trial` = the first variant it stands for; `cells` = how many variants of the
/// grid share exactly these metrics (1 when nothing is merged); `net` = the net of each month bucket; the
/// `stops` / `small` / `wins` pairs = count and sum of the trades of that class over the whole window; `ntr` = trades;
/// `unres` = lots unresolved at the horizon; `worst` = the worst month net; `below0` = months with a net below 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VarOut {
    pub trial: u64,
    pub cells: u64,
    pub stops_sum: i64,
    pub small_sum: i64,
    pub wins_sum: i64,
    pub net: [i32; NM],
    pub stops_n: u32,
    pub small_n: u32,
    pub wins_n: u32,
    pub ntr: u32,
    pub unres: u32,
    pub worst: i32,
    pub below0: u8,
}

impl VarOut {
    /// From the walk's `f64` record (money in the caller's unit): `n` / `sum` are `[stop, small, win]`.
    /// `worst` and `below0` are derived here.
    pub fn from_f64(
        id: u64,
        net: &[f64; NM],
        n: [u32; 3],
        sum: [f64; 3],
        ntr: u32,
        unres: u32,
        cells: u64,
    ) -> VarOut {
        let mut v = VarOut {
            trial: id,
            cells,
            stops_sum: fx64(sum[0]),
            small_sum: fx64(sum[1]),
            wins_sum: fx64(sum[2]),
            stops_n: n[0],
            small_n: n[1],
            wins_n: n[2],
            ntr,
            unres,
            ..VarOut::default()
        };
        for (d, &x) in v.net.iter_mut().zip(net) {
            *d = fx(x);
        }
        v.fill_month_stats();
        v
    }

    /// Sets `worst` and `below0` from `net`.
    pub fn fill_month_stats(&mut self) {
        self.worst = self.net.iter().copied().min().unwrap_or(0);
        self.below0 = self.net.iter().filter(|&&x| x < 0).count() as u8;
    }

    /// Sum of the month nets (the whole window).
    #[inline]
    pub fn total(&self) -> i64 {
        self.net.iter().map(|&x| i64::from(x)).sum()
    }

    /// The fixed little-endian encoding, [`REC_BYTES`] bytes: trial, `net[0..17]`, then (n, sum) of stops, small, wins,
    /// `worst`, `below0`, `cells`, `ntr`, `unres`.
    pub fn to_le(&self) -> [u8; REC_BYTES] {
        let mut b = [0u8; REC_BYTES];
        let mut o = 0usize;
        let mut put = |x: &[u8]| {
            b[o..o + x.len()].copy_from_slice(x);
            o += x.len();
        };
        put(&self.trial.to_le_bytes());
        for v in &self.net {
            put(&v.to_le_bytes());
        }
        put(&self.stops_n.to_le_bytes());
        put(&self.stops_sum.to_le_bytes());
        put(&self.small_n.to_le_bytes());
        put(&self.small_sum.to_le_bytes());
        put(&self.wins_n.to_le_bytes());
        put(&self.wins_sum.to_le_bytes());
        put(&self.worst.to_le_bytes());
        put(&[self.below0]);
        put(&self.cells.to_le_bytes());
        put(&self.ntr.to_le_bytes());
        put(&self.unres.to_le_bytes());
        b
    }

    /// Inverse of [`VarOut::to_le`].
    pub fn from_le(b: &[u8; REC_BYTES]) -> VarOut {
        let mut o = 0usize;
        let mut take = |n: usize| {
            let s = &b[o..o + n];
            o += n;
            s
        };
        let u64_ = |s: &[u8]| u64::from_le_bytes(s.try_into().unwrap_or([0; 8]));
        let i64_ = |s: &[u8]| i64::from_le_bytes(s.try_into().unwrap_or([0; 8]));
        let u32_ = |s: &[u8]| u32::from_le_bytes(s.try_into().unwrap_or([0; 4]));
        let i32_ = |s: &[u8]| i32::from_le_bytes(s.try_into().unwrap_or([0; 4]));
        let mut v = VarOut {
            trial: u64_(take(8)),
            ..VarOut::default()
        };
        for x in &mut v.net {
            *x = i32_(take(4));
        }
        v.stops_n = u32_(take(4));
        v.stops_sum = i64_(take(8));
        v.small_n = u32_(take(4));
        v.small_sum = i64_(take(8));
        v.wins_n = u32_(take(4));
        v.wins_sum = i64_(take(8));
        v.worst = i32_(take(4));
        v.below0 = take(1)[0];
        v.cells = u64_(take(8));
        v.ntr = u32_(take(4));
        v.unres = u32_(take(4));
        v
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Keys of the top-K: higher is better.

/// The sum of the month nets over the window.
#[inline]
pub fn key_total(v: &VarOut) -> i64 {
    v.total()
}

/// The worst month net.
#[inline]
pub fn key_worst(v: &VarOut) -> i64 {
    i64::from(v.worst)
}

/// Months at or above 0 first, then the total (the total is clamped to ±2^39 units).
#[inline]
pub fn key_months_then_total(v: &VarOut) -> i64 {
    let up = NM as i64 - i64::from(v.below0);
    (up << 40) + v.total().clamp(-(1 << 39), 1 << 39)
}

/// The net of one month bucket.
pub fn key_month(m: usize) -> impl Fn(&VarOut) -> i64 + Sync + Copy {
    move |v: &VarOut| i64::from(v.net[m])
}

/// Best first: the key descending, then the trial id ascending (a total order: the same top-K on every run).
#[inline]
pub fn best_first(a: &Top, b: &Top) -> Ordering {
    b.key.cmp(&a.key).then(a.rec.trial.cmp(&b.rec.trial))
}

/// A top-K entry: the key and the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Top {
    pub key: i64,
    pub rec: VarOut,
}

// ---------------------------------------------------------------------------------------------------------------------
// The variant grid and the trial id.

/// One key of the grid: its name and its values as text, in the order of the trial numbering.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridKey {
    pub name: String,
    pub values: Vec<String>,
}

/// The variant grid. Trial id = mixed radix over `keys`: the first key is the slowest, the last the fastest
/// (`trial = Σ idx_i · stride_i`, the stride of the last key is 1).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridSpec {
    pub keys: Vec<GridKey>,
}

impl GridSpec {
    /// Number of variants; an error on an empty value list or an overflow of `u64`.
    pub fn n_trials(&self) -> Result<u64> {
        let mut n = 1u64;
        for k in &self.keys {
            ensure!(!k.values.is_empty(), "grid key `{}` has no values", k.name);
            n = n
                .checked_mul(k.values.len() as u64)
                .with_context(|| format!("grid size overflows u64 at key `{}`", k.name))?;
        }
        Ok(n)
    }

    /// The value index of every key for a trial id.
    pub fn decode(&self, trial: u64) -> Vec<usize> {
        let mut t = trial;
        let mut idx = vec![0usize; self.keys.len()];
        for (i, k) in self.keys.iter().enumerate().rev() {
            let n = k.values.len() as u64;
            idx[i] = (t % n) as usize;
            t /= n;
        }
        idx
    }

    /// `(key, value)` pairs of a trial id.
    pub fn describe(&self, trial: u64) -> Vec<(&str, &str)> {
        let idx = self.decode(trial);
        self.keys
            .iter()
            .zip(idx)
            .map(|(k, i)| (k.name.as_str(), k.values[i].as_str()))
            .collect()
    }

    /// The trial id of a value index per key.
    pub fn encode(&self, idx: &[usize]) -> u64 {
        assert_eq!(idx.len(), self.keys.len(), "encode: one index per key");
        let mut t = 0u64;
        for (k, &i) in self.keys.iter().zip(idx) {
            assert!(
                i < k.values.len(),
                "encode: index {i} out of key `{}`",
                k.name
            );
            t = t * k.values.len() as u64 + i as u64;
        }
        t
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The dump file: header, written-bitmap, columns.

const MAGIC: &[u8; 4] = b"XGO1";
const VERSION: u32 = 1;
const PAGE: usize = 4096;
const H_NTRIALS: usize = 8;
const H_NWRITTEN: usize = 16;
const H_FLAGS: usize = 24;
const H_JSONLEN: usize = 32;
const H_JSON: usize = 48;
const FLAG_COMPLETE: u32 = 1;

/// Number of columns of the dump.
pub const NCOL: usize = N8 + C4 + 1;
const C_STOPS_N: usize = NM;
const C_SMALL_N: usize = NM + 1;
const C_WINS_N: usize = NM + 2;
const C_WORST: usize = NM + 3;
const C_NTR: usize = NM + 4;
const C_UNRES: usize = NM + 5;
/// The columns below this index are 4 bytes wide; then four 8-byte columns; the last is one byte.
const C4: usize = NM + 6;
const C_STOPS_SUM: usize = C4;
const C_SMALL_SUM: usize = C4 + 1;
const C_WINS_SUM: usize = C4 + 2;
const C_CELLS: usize = C4 + 3;
const C_BELOW0: usize = C4 + 4;
const N8: usize = C_BELOW0 - C4;
const _: () = assert!(NCOL == C_BELOW0 + 1);

/// Width in bytes of column `c`.
pub fn col_width(c: usize) -> usize {
    match c {
        C_STOPS_SUM | C_SMALL_SUM | C_WINS_SUM | C_CELLS => 8,
        C_BELOW0 => 1,
        _ => 4,
    }
}

/// Name of column `c`.
pub fn col_name(c: usize) -> String {
    const N: [&str; 11] = [
        "stops_n",
        "small_n",
        "wins_n",
        "worst",
        "ntr",
        "unres",
        "stops_sum",
        "small_sum",
        "wins_sum",
        "cells",
        "below0",
    ];
    if c < NM {
        format!("net{c:02}")
    } else {
        N[c - NM].to_string()
    }
}

/// Payload bytes of one variant in the dump (the sum of the column widths, without the header and the bitmap).
pub fn payload_bytes_per_variant() -> usize {
    (0..NCOL).map(col_width).sum()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ColMeta {
    name: String,
    width: u32,
    off: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DumpMeta {
    format: String,
    version: u32,
    n_trials: u64,
    fx_scale: i64,
    nm: u32,
    bitmap_off: u64,
    cols: Vec<ColMeta>,
    spec: GridSpec,
    note: String,
}

fn align_up(x: usize) -> usize {
    x.div_ceil(PAGE) * PAGE
}

/// An owned `mmap` of a whole file (unix). Elsewhere (`cfg(not(unix))`) the same bytes sit in a page-aligned heap
/// buffer: a read map is the file read into it, a write map is zeroed and written back to the file by `flush`
/// (no hugepages, no page cache sharing; the bytes in the file are the same).
struct Map {
    ptr: *mut u8,
    len: usize,
    /// The file a write map goes back to (`flush`); `None` for a read map and for anonymous memory.
    #[cfg(not(unix))]
    file: Option<File>,
}

// SAFETY: the mapping is plain memory owned by this value; the writers touch disjoint bytes by contract (a trial id is
// pushed once: the bitmap enforces it) and the shared bitmap words are only touched through atomics.
unsafe impl Send for Map {}
unsafe impl Sync for Map {}

#[cfg(unix)]
impl Map {
    fn new(file: &File, len: usize, write: bool) -> Result<Map> {
        let prot = if write {
            libc::PROT_READ | libc::PROT_WRITE
        } else {
            libc::PROT_READ
        };
        // SAFETY: a fresh mapping of an open file; the result is checked.
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                prot,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if p == libc::MAP_FAILED {
            bail!("mmap of {len} bytes: {}", std::io::Error::last_os_error());
        }
        Ok(Map {
            ptr: p.cast::<u8>(),
            len,
        })
    }

    /// Anonymous private memory (huge pages where the kernel gives them: one fault per 2 MB, no page cache).
    fn anon(len: usize) -> Result<Map> {
        // SAFETY: a fresh anonymous mapping; the result is checked.
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if p == libc::MAP_FAILED {
            bail!(
                "anonymous mmap of {len} bytes: {}",
                std::io::Error::last_os_error()
            );
        }
        // SAFETY: the range is the mapping just made; a refusal only means no huge pages.
        unsafe {
            libc::madvise(p, len, libc::MADV_HUGEPAGE);
        }
        Ok(Map {
            ptr: p.cast::<u8>(),
            len,
        })
    }

    /// A shared mapping of a file is the file: nothing to write back.
    fn flush(&self) -> Result<()> {
        Ok(())
    }
}

#[cfg(not(unix))]
impl Map {
    fn layout(len: usize) -> Result<std::alloc::Layout> {
        match std::alloc::Layout::from_size_align(len.max(1), PAGE) {
            Ok(l) => Ok(l),
            Err(e) => bail!("a buffer of {len} bytes: {e}"),
        }
    }

    /// Zeroed, page-aligned memory (the bitmap words are touched through `AtomicU64`).
    fn zeroed(len: usize, file: Option<File>) -> Result<Map> {
        let l = Map::layout(len)?;
        // SAFETY: the layout has a non-zero size; the result is checked.
        let p = unsafe { std::alloc::alloc_zeroed(l) };
        if p.is_null() {
            bail!("allocation of {len} bytes failed");
        }
        Ok(Map { ptr: p, len, file })
    }

    /// A read map is the file read whole; a write map is zeroed memory that `flush` writes to the file.
    fn new(file: &File, len: usize, write: bool) -> Result<Map> {
        use std::io::Read;
        if write {
            return Map::zeroed(len, Some(file.try_clone()?));
        }
        let m = Map::zeroed(len, None)?;
        // SAFETY: a fresh allocation of `len` bytes that nothing else holds.
        let buf = unsafe { std::slice::from_raw_parts_mut(m.ptr, m.len) };
        let mut f = file;
        f.read_exact(buf)
            .with_context(|| format!("read of {len} bytes"))?;
        Ok(m)
    }

    fn anon(len: usize) -> Result<Map> {
        Map::zeroed(len, None)
    }

    /// Writes the bytes of a write map to its file (a shared mapping does this by itself): same bytes, same file.
    fn flush(&self) -> Result<()> {
        use std::io::{Seek, SeekFrom};
        if let Some(file) = &self.file {
            let mut f = file;
            f.seek(SeekFrom::Start(0))?;
            for part in self.bytes().chunks(1 << 28) {
                f.write_all(part)?;
            }
            f.flush()?;
        }
        Ok(())
    }
}

impl Map {
    /// Read-only view; only after every writer has finished.
    fn bytes(&self) -> &[u8] {
        // SAFETY: `ptr..ptr+len` is the live mapping; callers read only when no thread writes.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    fn rd_u64(&self, off: usize) -> u64 {
        u64::from_le_bytes(self.bytes()[off..off + 8].try_into().unwrap_or([0; 8]))
    }
}

impl Drop for Map {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            // SAFETY: the pointer and length are those of the mapping made in `new`.
            unsafe {
                libc::munmap(self.ptr.cast(), self.len);
            }
        }
        #[cfg(not(unix))]
        {
            if let Ok(l) = Map::layout(self.len) {
                // SAFETY: the pointer came from `alloc_zeroed` with this very layout.
                unsafe { std::alloc::dealloc(self.ptr, l) };
            }
        }
    }
}

/// Where the bytes of a dump sit and what its header says.
struct Layout {
    n: u64,
    json: Vec<u8>,
    bitmap_off: usize,
    off: [usize; NCOL],
    total: usize,
}

impl Layout {
    fn new(spec: &GridSpec, note: &str) -> Result<Layout> {
        let n = spec.n_trials()?;
        let nu = usize::try_from(n).context("grid does not fit usize")?;
        let mut cols = Vec::with_capacity(NCOL);
        let mut off = [0usize; NCOL];
        let n_words = nu.div_ceil(64);
        // the offsets depend on the header size and the header size on the JSON text that holds the offsets:
        // the header only grows, so the loop reaches a fixed point
        let mut header_len = PAGE;
        loop {
            let mut at = header_len;
            let bitmap_off = at;
            at += align_up(n_words * 8);
            cols.clear();
            for (c, o) in off.iter_mut().enumerate() {
                *o = at;
                at += align_up(col_width(c) * nu);
                cols.push(ColMeta {
                    name: col_name(c),
                    width: col_width(c) as u32,
                    off: *o as u64,
                });
            }
            let meta = DumpMeta {
                format: "xgrid-out v1".into(),
                version: VERSION,
                n_trials: n,
                fx_scale: FX_SCALE,
                nm: NM as u32,
                bitmap_off: bitmap_off as u64,
                cols: cols.clone(),
                spec: spec.clone(),
                note: note.to_string(),
            };
            let json = serde_json::to_vec(&meta)?;
            if align_up(H_JSON + json.len()) <= header_len {
                return Ok(Layout {
                    n,
                    json,
                    bitmap_off,
                    off,
                    total: at,
                });
            }
            header_len = align_up(H_JSON + json.len());
        }
    }
}

/// The write side of the full dump: one pre-sized memory map indexed by trial id, either a file (`create`) or
/// anonymous memory (`in_memory`, saved with `save` or read in place with `into_reader`).
pub struct Dump {
    map: Map,
    path: Option<PathBuf>,
    n: u64,
    off: [usize; NCOL],
    bitmap_off: usize,
}

impl std::fmt::Debug for Dump {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Dump {{ n: {}, bytes: {}, path: {:?} }}",
            self.n, self.map.len, self.path
        )
    }
}

impl Dump {
    /// Creates (truncates) the file for the whole grid. `note` is free text kept in the header (table, window, …).
    pub fn create(path: &Path, spec: &GridSpec, note: &str) -> Result<Dump> {
        let lay = Layout::new(spec, note)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .with_context(|| format!("create {}", path.display()))?;
        file.set_len(lay.total as u64)?;
        let map = Map::new(&file, lay.total, true)?;
        Ok(Dump::init(map, Some(path.to_path_buf()), lay))
    }

    /// The same dump in anonymous memory: no file, no page cache; the kernel hands out huge pages, so the first
    /// touch costs one fault per 2 MB instead of one per 4 KB. Read it in place with [`Dump::into_reader`] or write
    /// it out with [`Dump::save`].
    pub fn in_memory(spec: &GridSpec, note: &str) -> Result<Dump> {
        let lay = Layout::new(spec, note)?;
        let map = Map::anon(lay.total)?;
        Ok(Dump::init(map, None, lay))
    }

    fn init(map: Map, path: Option<PathBuf>, lay: Layout) -> Dump {
        let d = Dump {
            map,
            path,
            n: lay.n,
            off: lay.off,
            bitmap_off: lay.bitmap_off,
        };
        // header: written once before any worker starts
        // SAFETY: single-threaded here; `H_JSON + json.len() <= header_len <= total`.
        unsafe {
            let p = d.map.ptr;
            p.copy_from_nonoverlapping(MAGIC.as_ptr(), 4);
            p.add(4).cast::<[u8; 4]>().write(VERSION.to_le_bytes());
            p.add(H_NTRIALS)
                .cast::<[u8; 8]>()
                .write(lay.n.to_le_bytes());
            p.add(H_JSONLEN)
                .cast::<[u8; 8]>()
                .write((lay.json.len() as u64).to_le_bytes());
            p.add(H_JSON)
                .copy_from_nonoverlapping(lay.json.as_ptr(), lay.json.len());
        }
        d
    }

    /// Writes the finished dump (header, bitmap, columns) to a file in one sequential pass. Call after the sink
    /// finished (the header then carries the counters).
    pub fn save(&self, path: &Path) -> Result<u64> {
        let mut f = File::create(path).with_context(|| format!("create {}", path.display()))?;
        for part in self.map.bytes().chunks(1 << 28) {
            f.write_all(part)?;
        }
        f.flush()?;
        Ok(self.map.len as u64)
    }

    /// Reads the finished dump in place.
    pub fn into_reader(self) -> Result<DumpReader> {
        DumpReader::from_map(self.map, "in-memory dump")
    }

    /// Number of trial slots.
    pub fn n_trials(&self) -> u64 {
        self.n
    }

    /// File size in bytes.
    pub fn file_bytes(&self) -> u64 {
        self.map.len as u64
    }

    /// Faults in every page of the file for writing on `threads` threads (`MADV_POPULATE_WRITE`; a page-by-page
    /// touch where the kernel refuses it). The first touch of a file page costs a fault of a few microseconds, more
    /// than the 109 bytes of a record can pay at 1e8 records a second: call this once, before the workers start
    /// (the touch writes every byte back unchanged). Returns the seconds it took.
    pub fn prefault(&self, threads: usize) -> Result<f64> {
        let t0 = Instant::now();
        let t = threads.max(1);
        let step = align_up(self.map.len.div_ceil(t));
        let res: Vec<Result<()>> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..t)
                .map(|i| {
                    let (lo, hi) = (i * step, ((i + 1) * step).min(self.map.len));
                    s.spawn(move || self.populate(lo, hi))
                })
                .collect();
            hs.into_iter()
                .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        });
        res.into_iter().collect::<Result<Vec<()>>>()?;
        Ok(t0.elapsed().as_secs_f64())
    }

    fn populate(&self, lo: usize, hi: usize) -> Result<()> {
        if lo >= hi {
            return Ok(());
        }
        #[cfg(unix)]
        {
            // SAFETY: `lo..hi` lies inside the mapping (page-aligned start, end clamped to the length).
            let r = unsafe {
                libc::madvise(
                    self.map.ptr.add(lo).cast(),
                    hi - lo,
                    libc::MADV_POPULATE_WRITE,
                )
            };
            if r == 0 {
                return Ok(());
            }
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() != Some(libc::EINVAL) {
                bail!("madvise populate of {} bytes: {e}", hi - lo);
            }
        }
        // no populate call (or the kernel refused it): touch every page
        for off in (lo..hi).step_by(PAGE) {
            // SAFETY: in bounds; the byte is written back unchanged and no worker runs yet (contract of `prefault`).
            unsafe {
                let p = self.map.ptr.add(off);
                p.write_volatile(p.read_volatile());
            }
        }
        Ok(())
    }

    fn bit_word(&self, w: u64) -> &AtomicU64 {
        debug_assert!((w as usize) < self.n.div_ceil(64) as usize);
        // SAFETY: the bitmap region is 4096-aligned inside a page-aligned mapping (8-aligned words), in bounds by the
        // caller's `w < ceil(n/64)`; every access to these words is atomic.
        unsafe { &*(self.map.ptr.add(self.bitmap_off + w as usize * 8) as *const AtomicU64) }
    }

    /// Closes the file: the counters and the `complete` flag go into the header. Call after every handle is gone.
    fn finish(&self) -> Result<DumpInfo> {
        let words = self.n.div_ceil(64);
        let mut written = 0u64;
        for w in 0..words {
            written += u64::from(self.bit_word(w).load(Relaxed).count_ones());
        }
        let complete = written == self.n;
        // SAFETY: header bytes, no other thread alive (the sink's handles are dropped before `finish`).
        unsafe {
            let p = self.map.ptr;
            p.add(H_NWRITTEN)
                .cast::<[u8; 8]>()
                .write(written.to_le_bytes());
            let fl = if complete { FLAG_COMPLETE } else { 0 };
            p.add(H_FLAGS).cast::<[u8; 4]>().write(fl.to_le_bytes());
        }
        self.map.flush()?;
        Ok(DumpInfo {
            path: self.path.clone(),
            bytes: self.map.len as u64,
            n_trials: self.n,
            n_written: written,
            complete,
            payload_bytes_per_variant: payload_bytes_per_variant(),
        })
    }
}

/// What the dump holds after the run.
#[derive(Clone, Debug)]
pub struct DumpInfo {
    /// The file; `None` for an in-memory dump.
    pub path: Option<PathBuf>,
    pub bytes: u64,
    pub n_trials: u64,
    pub n_written: u64,
    pub complete: bool,
    pub payload_bytes_per_variant: usize,
}

/// Trials per staged block of a handle (a power of two; 16 words of the written-bitmap).
const BLK: usize = 1024;
/// Padding (in slots) between the staged columns: the columns do not all start at the same cache set.
const PAD: usize = 16;
const NO_BLOCK: u64 = u64::MAX;

/// The per-handle writer. A record is not stored into 25 distant columns of the file one by one: it goes into
/// column-major staging buffers of the block of `BLK` consecutive trials it belongs to (all in L1 / L2), and a block
/// is copied into the file once, a contiguous run per column, when the handle moves to another block, finishes, or is
/// dropped. A slot a handle did not fill is never written by it (several handles may share a block). The staging fill
/// bits are the written-bits of the file's bitmap: 16 atomic `fetch_or` per block, a trial pushed twice is a hard failure.
struct DumpW<'a> {
    d: &'a Dump,
    base: u64,
    fill: [u64; BLK / 64],
    c4: Vec<[[u8; 4]; BLK + PAD]>,
    c8: Vec<[[u8; 8]; BLK + PAD]>,
    c1: Vec<u8>,
}

impl<'a> DumpW<'a> {
    fn new(d: &'a Dump) -> Self {
        DumpW {
            d,
            base: NO_BLOCK,
            fill: [0; BLK / 64],
            c4: vec![[[0; 4]; BLK + PAD]; C4],
            c8: vec![[[0; 8]; BLK + PAD]; N8],
            c1: vec![0; BLK + PAD],
        }
    }

    #[inline]
    fn push(&mut self, r: &VarOut) {
        assert!(
            r.trial < self.d.n,
            "dump: trial {} outside 0..{}",
            r.trial,
            self.d.n
        );
        let b = r.trial & !(BLK as u64 - 1);
        if b != self.base {
            self.flush();
            self.base = b;
        }
        let i = (r.trial as usize) & (BLK - 1);
        let bit = 1u64 << (i & 63);
        assert!(
            self.fill[i >> 6] & bit == 0,
            "dump: trial {} pushed twice",
            r.trial
        );
        self.fill[i >> 6] |= bit;
        for (col, v) in self.c4.iter_mut().zip(&r.net) {
            col[i] = v.to_le_bytes();
        }
        self.c4[C_STOPS_N][i] = r.stops_n.to_le_bytes();
        self.c4[C_SMALL_N][i] = r.small_n.to_le_bytes();
        self.c4[C_WINS_N][i] = r.wins_n.to_le_bytes();
        self.c4[C_WORST][i] = r.worst.to_le_bytes();
        self.c4[C_NTR][i] = r.ntr.to_le_bytes();
        self.c4[C_UNRES][i] = r.unres.to_le_bytes();
        self.c8[0][i] = r.stops_sum.to_le_bytes();
        self.c8[1][i] = r.small_sum.to_le_bytes();
        self.c8[2][i] = r.wins_sum.to_le_bytes();
        self.c8[3][i] = r.cells.to_le_bytes();
        self.c1[i] = r.below0;
    }

    /// The staged block into the file, run by run, and its bits into the bitmap.
    fn flush(&mut self) {
        if self.base == NO_BLOCK {
            return;
        }
        let base = self.base;
        self.base = NO_BLOCK;
        let cnt = (self.d.n - base).min(BLK as u64) as usize;
        let mut i = 0;
        while i < cnt {
            let m = self.fill[i >> 6] >> (i & 63);
            if m == 0 {
                i = ((i >> 6) + 1) << 6;
                continue;
            }
            let s = i + m.trailing_zeros() as usize;
            let e = self.run_end(s).min(cnt);
            self.copy_run(base as usize + s, s, e - s);
            i = e;
        }
        for w in 0..BLK / 64 {
            let bits = std::mem::take(&mut self.fill[w]);
            if bits != 0 {
                let word = (base >> 6) + w as u64;
                let old = self.d.bit_word(word).fetch_or(bits, Relaxed);
                assert!(old & bits == 0, "dump: a trial of word {word} pushed twice");
            }
        }
    }

    /// The end of the run of filled slots that starts at `s`.
    fn run_end(&self, s: usize) -> usize {
        let mut e = s;
        while e < BLK {
            let clear = (!self.fill[e >> 6]) >> (e & 63);
            if clear != 0 {
                return e + clear.trailing_zeros() as usize;
            }
            e = ((e >> 6) + 1) << 6;
        }
        BLK
    }

    /// `len` staged slots from `s` into the file from trial `t`, column by column.
    fn copy_run(&self, t: usize, s: usize, len: usize) {
        let p = self.d.map.ptr;
        for c in 0..NCOL {
            let w = col_width(c);
            let src: &[u8] = if c < C4 {
                self.c4[c].as_flattened()
            } else if c < C_BELOW0 {
                self.c8[c - C4].as_flattened()
            } else {
                &self.c1
            };
            let src = &src[s * w..(s + len) * w];
            // SAFETY: the destination `off[c] + t*w .. + len*w` lies inside column `c` (`t + len <= n`); the slots of
            // this run were filled by this handle only (the bitmap rejects a second writer of a trial).
            unsafe {
                std::ptr::copy_nonoverlapping(src.as_ptr(), p.add(self.d.off[c] + t * w), len * w);
            }
        }
    }
}

/// The read side: opens a dump, decodes the header, gives a record or a whole column by trial id.
pub struct DumpReader {
    map: Map,
    meta: DumpMeta,
}

impl DumpReader {
    pub fn open(path: &Path) -> Result<DumpReader> {
        let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
        let len = usize::try_from(file.metadata()?.len())?;
        let map = Map::new(&file, len, false)?;
        DumpReader::from_map(map, &path.display().to_string())
    }

    fn from_map(map: Map, what: &str) -> Result<DumpReader> {
        let len = map.len;
        ensure!(len >= H_JSON, "{what}: shorter than a header");
        let b = map.bytes();
        ensure!(b[0..4] == MAGIC[..], "{what}: not an xgrid-out file");
        let ver = u32::from_le_bytes(b[4..8].try_into().unwrap_or([0; 4]));
        ensure!(ver == VERSION, "{what}: version {ver}, expected {VERSION}");
        let jl = usize::try_from(map.rd_u64(H_JSONLEN))?;
        ensure!(
            H_JSON + jl <= len,
            "header JSON runs past the end of the file"
        );
        let meta: DumpMeta = serde_json::from_slice(&b[H_JSON..H_JSON + jl])?;
        ensure!(
            meta.cols.len() == NCOL && meta.nm as usize == NM,
            "column set differs from this build"
        );
        for (c, cm) in meta.cols.iter().enumerate() {
            ensure!(
                cm.name == col_name(c) && cm.width as usize == col_width(c),
                "column {c} is `{}` ({} bytes), this build expects `{}`",
                cm.name,
                cm.width,
                col_name(c)
            );
            let end = cm.off as usize + col_width(c) * meta.n_trials as usize;
            ensure!(
                end <= len,
                "column `{}` runs past the end of the file (truncated dump)",
                cm.name
            );
        }
        ensure!(
            meta.fx_scale == FX_SCALE,
            "fixed point {} differs from {FX_SCALE}",
            meta.fx_scale
        );
        Ok(DumpReader { map, meta })
    }

    pub fn n_trials(&self) -> u64 {
        self.meta.n_trials
    }

    pub fn spec(&self) -> &GridSpec {
        &self.meta.spec
    }

    pub fn note(&self) -> &str {
        &self.meta.note
    }

    /// Trials written by the run (from the header; 0 until the sink finished).
    pub fn n_written(&self) -> u64 {
        self.map.rd_u64(H_NWRITTEN)
    }

    /// Every trial slot was written once.
    pub fn complete(&self) -> bool {
        let fl = u32::from_le_bytes(
            self.map.bytes()[H_FLAGS..H_FLAGS + 4]
                .try_into()
                .unwrap_or([0; 4]),
        );
        fl & FLAG_COMPLETE != 0
    }

    /// Whether a trial slot holds a record (the bitmap).
    pub fn is_written(&self, trial: u64) -> bool {
        let off = self.meta.bitmap_off as usize + (trial >> 6) as usize * 8;
        ((self.map.rd_u64(off) >> (trial & 63)) & 1) == 1
    }

    /// The whole column `c` as little-endian bytes (`n_trials * width`).
    pub fn col(&self, c: usize) -> &[u8] {
        let off = self.meta.cols[c].off as usize;
        &self.map.bytes()[off..off + col_width(c) * self.meta.n_trials as usize]
    }

    /// The month column `m` (little-endian `i32`, one per trial).
    pub fn net_col(&self, m: usize) -> &[u8] {
        self.col(m)
    }

    /// The `cells` column (little-endian `u64`, one per trial): the variants each record stands for.
    pub fn cells_col(&self) -> &[u8] {
        self.col(C_CELLS)
    }

    /// The record of a trial (panics outside the grid).
    pub fn get(&self, trial: u64) -> VarOut {
        assert!(
            trial < self.meta.n_trials,
            "get: trial {trial} outside the grid"
        );
        let t = trial as usize;
        let at = |c: usize, w: usize| &self.col(c)[t * w..t * w + w];
        let i32_ = |c: usize| i32::from_le_bytes(at(c, 4).try_into().unwrap_or([0; 4]));
        let u32_ = |c: usize| u32::from_le_bytes(at(c, 4).try_into().unwrap_or([0; 4]));
        let i64_ = |c: usize| i64::from_le_bytes(at(c, 8).try_into().unwrap_or([0; 8]));
        let mut v = VarOut {
            trial,
            stops_n: u32_(C_STOPS_N),
            stops_sum: i64_(C_STOPS_SUM),
            small_n: u32_(C_SMALL_N),
            small_sum: i64_(C_SMALL_SUM),
            wins_n: u32_(C_WINS_N),
            wins_sum: i64_(C_WINS_SUM),
            worst: i32_(C_WORST),
            ntr: u32_(C_NTR),
            unres: u32_(C_UNRES),
            cells: u64::from_le_bytes(at(C_CELLS, 8).try_into().unwrap_or([0; 8])),
            below0: at(C_BELOW0, 1)[0],
            ..VarOut::default()
        };
        for (m, x) in v.net.iter_mut().enumerate() {
            *x = i32_(m);
        }
        v
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The sink.

/// Counters of a finished run.
#[derive(Clone, Debug)]
pub struct Stats {
    /// Records pushed.
    pub seen: u64,
    /// Variants they stand for (the sum of `cells`).
    pub cells: u64,
    /// Seconds from `Sink::new` to `finish`.
    pub secs: f64,
    /// Records a second over that span.
    pub rec_per_s: f64,
    /// Handles merged (workers).
    pub handles: u64,
    /// Entries in the top-K result.
    pub top_len: usize,
    /// The K asked for.
    pub top_k: usize,
}

impl Stats {
    pub fn line(&self) -> String {
        format!(
            "records seen {} (standing for {} variants) in {:.3} s = {:.3e} records a second; handles {}; top-K {} of {} asked",
            self.seen, self.cells, self.secs, self.rec_per_s, self.handles, self.top_len, self.top_k
        )
    }
}

/// The result of a sink: the top-K best first, the counters, the dump summary.
#[derive(Debug)]
pub struct Out {
    pub top: Vec<Top>,
    pub stats: Stats,
    pub dump: Option<DumpInfo>,
    /// The dump itself, handed back (an in-memory one is read with `into_reader` or written with `save`).
    pub dump_data: Option<Dump>,
}

/// What a top-K candidate carries besides its key and trial id: the whole record (`VarOut`, the default) or nothing
/// (`()`: 16 bytes a candidate, the pruning moves 16 bytes instead of 128; the records of the K trials are then
/// read from the dump or walked again by the caller).
pub trait Payload: Copy + Send {
    fn of(r: &VarOut) -> Self;
    fn into_rec(self, trial: u64) -> VarOut;
}

impl Payload for VarOut {
    #[inline]
    fn of(r: &VarOut) -> Self {
        *r
    }
    fn into_rec(self, _trial: u64) -> VarOut {
        self
    }
}

impl Payload for () {
    #[inline]
    fn of(_: &VarOut) -> Self {}
    fn into_rec(self, trial: u64) -> VarOut {
        VarOut {
            trial,
            ..VarOut::default()
        }
    }
}

#[derive(Clone, Copy)]
struct Cand<P> {
    key: i64,
    trial: u64,
    p: P,
}

/// Best first: the key descending, then the trial id ascending.
#[inline]
fn cand_best_first<P>(a: &Cand<P>, b: &Cand<P>) -> Ordering {
    b.key.cmp(&a.key).then(a.trial.cmp(&b.trial))
}

/// The shared side. `K` is the key function (higher is better), monomorphised into the hot path; `P` is what a
/// candidate carries (see [`Payload`]).
pub struct Sink<K, P = VarOut> {
    key: K,
    k: usize,
    dump: Option<Dump>,
    glob_key: AtomicI64,
    seen: AtomicU64,
    cells: AtomicU64,
    handles: AtomicU64,
    pool: Mutex<Vec<Cand<P>>>,
    t0: Instant,
}

impl<K: Fn(&VarOut) -> i64 + Sync> Sink<K, VarOut> {
    /// A sink whose top-K entries carry the whole record. `top_k = 0`: no top-K (counters and the dump only).
    pub fn new(key: K, top_k: usize, dump: Option<Dump>) -> Self {
        Self::with_payload(key, top_k, dump)
    }
}

impl<K: Fn(&VarOut) -> i64 + Sync> Sink<K, ()> {
    /// A sink whose top-K entries carry the key and the trial id only (records come back with `trial` set, the rest 0).
    pub fn keys_only(key: K, top_k: usize, dump: Option<Dump>) -> Self {
        Self::with_payload(key, top_k, dump)
    }
}

impl<K: Fn(&VarOut) -> i64 + Sync, P: Payload> Sink<K, P> {
    fn with_payload(key: K, top_k: usize, dump: Option<Dump>) -> Self {
        Sink {
            key,
            k: top_k,
            dump,
            glob_key: AtomicI64::new(i64::MIN),
            seen: AtomicU64::new(0),
            cells: AtomicU64::new(0),
            handles: AtomicU64::new(0),
            pool: Mutex::new(Vec::new()),
            t0: Instant::now(),
        }
    }

    /// A per-thread handle. Cheap without a dump: the buffers are allocated by use; with a dump it owns the staging
    /// buffers of a block (about 100 KB).
    pub fn handle(&self) -> Handle<'_, K, P> {
        Handle {
            sink: self,
            k: self.k,
            seen: 0,
            cells: 0,
            cand: Vec::new(),
            loc_key: i64::MIN,
            loc_trial: u64::MAX,
            fast_key: if self.k == 0 { i64::MAX } else { i64::MIN },
            dump: self.dump.as_ref().map(DumpW::new),
        }
    }

    /// The ready parallel loop: `threads` workers take chunks `[lo, hi)` of `0..n` from one counter, each with its own
    /// handle; `f(lo, hi, handle)` pushes the variants of the chunk.
    pub fn run<F>(&self, threads: usize, n: u64, chunk: u64, f: F)
    where
        F: Fn(u64, u64, &mut Handle<'_, K, P>) + Sync,
    {
        let next = AtomicU64::new(0);
        let chunk = chunk.max(1);
        std::thread::scope(|s| {
            for _ in 0..threads.max(1) {
                s.spawn(|| {
                    let mut h = self.handle();
                    loop {
                        let lo = next.fetch_add(chunk, Relaxed);
                        if lo >= n {
                            break;
                        }
                        f(lo, (lo + chunk).min(n), &mut h);
                    }
                });
            }
        });
    }

    /// The total result. Every handle must be dropped (the borrow checker enforces it).
    pub fn finish(self) -> Result<Out> {
        let secs = self.t0.elapsed().as_secs_f64();
        let mut pool = self.pool.into_inner().unwrap_or_else(|e| e.into_inner());
        if pool.len() > self.k {
            pool.select_nth_unstable_by(self.k.saturating_sub(1), cand_best_first);
            pool.truncate(self.k);
        }
        pool.sort_unstable_by(cand_best_first);
        let top: Vec<Top> = pool
            .iter()
            .map(|c| Top {
                key: c.key,
                rec: c.p.into_rec(c.trial),
            })
            .collect();
        let seen = self.seen.load(Relaxed);
        let cells = self.cells.load(Relaxed);
        let dump = self.dump.as_ref().map(Dump::finish).transpose()?;
        Ok(Out {
            dump_data: self.dump,
            stats: Stats {
                seen,
                cells,
                secs,
                rec_per_s: seen as f64 / secs.max(1e-9),
                handles: self.handles.load(Relaxed),
                top_len: top.len(),
                top_k: self.k,
            },
            top,
            dump,
        })
    }
}

/// A per-thread input of the sink.
pub struct Handle<'a, K: Fn(&VarOut) -> i64 + Sync, P: Payload = VarOut> {
    sink: &'a Sink<K, P>,
    k: usize,
    seen: u64,
    cells: u64,
    cand: Vec<Cand<P>>,
    /// The K-th best (key, trial) of this handle's own pruned buffer.
    loc_key: i64,
    loc_trial: u64,
    /// Reject below this key: the larger of the local K-th key and the one published by the other handles.
    fast_key: i64,
    dump: Option<DumpW<'a>>,
}

impl<K: Fn(&VarOut) -> i64 + Sync, P: Payload> Handle<'_, K, P> {
    /// One variant. The common case after warm-up: one key evaluation and one compare.
    #[inline]
    pub fn push(&mut self, r: &VarOut) {
        self.seen += 1;
        self.cells += r.cells;
        if let Some(d) = self.dump.as_mut() {
            d.push(r);
        }
        if self.k != 0 {
            let key = (self.sink.key)(r);
            if key >= self.fast_key {
                self.offer(key, r);
            }
        }
    }

    #[inline(never)]
    fn offer(&mut self, key: i64, r: &VarOut) {
        if key == self.loc_key && r.trial > self.loc_trial {
            return;
        }
        self.cand.push(Cand {
            key,
            trial: r.trial,
            p: P::of(r),
        });
        if self.cand.len() >= 2 * self.k {
            self.prune();
        }
    }

    /// Keeps the best K of the buffer and raises the thresholds.
    fn prune(&mut self) {
        let k = self.k;
        if self.cand.len() > k {
            self.cand.select_nth_unstable_by(k - 1, cand_best_first);
            self.cand.truncate(k);
        }
        if self.cand.len() == k {
            let w = self.cand[k - 1];
            self.loc_key = w.key;
            self.loc_trial = w.trial;
            self.sink.glob_key.fetch_max(w.key, Relaxed);
        }
        self.fast_key = self.loc_key.max(self.sink.glob_key.load(Relaxed));
    }
}

impl<K: Fn(&VarOut) -> i64 + Sync, P: Payload> Drop for Handle<'_, K, P> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        if let Some(d) = self.dump.as_mut() {
            d.flush();
        }
        if self.k > 0 && self.cand.len() > self.k {
            self.prune();
        }
        self.sink.seen.fetch_add(self.seen, Relaxed);
        self.sink.cells.fetch_add(self.cells, Relaxed);
        self.sink.handles.fetch_add(1, Relaxed);
        if self.cand.is_empty() {
            return;
        }
        let mut pool = self.sink.pool.lock().unwrap_or_else(|e| e.into_inner());
        pool.append(&mut self.cand);
        let k = self.k;
        if pool.len() >= 2 * k {
            pool.select_nth_unstable_by(k - 1, cand_best_first);
            pool.truncate(k);
            let w = pool[k - 1];
            self.sink.glob_key.fetch_max(w.key, Relaxed);
        }
    }
}

/// Writes the top-K as fixed-size binary records ([`REC_BYTES`] each, best first). Returns the bytes written.
pub fn write_top_bin(path: &Path, top: &[Top]) -> Result<u64> {
    let mut w = std::io::BufWriter::with_capacity(1 << 20, File::create(path)?);
    for t in top {
        w.write_all(&t.rec.to_le())?;
    }
    w.flush()?;
    Ok((top.len() * REC_BYTES) as u64)
}

/// Reads a file written by [`write_top_bin`] (the keys are recomputed by the caller).
pub fn read_top_bin(path: &Path) -> Result<Vec<VarOut>> {
    let b = std::fs::read(path)?;
    ensure!(
        b.len().is_multiple_of(REC_BYTES),
        "{}: not a whole number of records",
        path.display()
    );
    Ok(b.chunks_exact(REC_BYTES)
        .map(|c| VarOut::from_le(c.try_into().unwrap_or(&[0; REC_BYTES])))
        .collect())
}
