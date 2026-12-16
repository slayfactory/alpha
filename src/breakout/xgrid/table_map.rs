//! TK-1108 part T: the mapped table — `xtable.xm`, the fixed-layout form of one table that the evaluator opens without a copy or a parse.
//!
//! The old `xtable.bin` is a packed record stream (a lot row is 68 bytes with `i64`s at offset 4): reading it is a file copy, a field-by-field parse of every row and, per lot, the derivation of the
//! lot index (`index.rs`) — 2–8 s of every run on the 16 windows of the benches, more than the sweep. `xtable.xm` holds the same rows in their in-memory layout (`repr(C)`, every section at a
//! 64-byte offset of a page-aligned mapping) and the lot index already derived; a table is then a header check and a slice per column. The mapping is shared by every clone of the table and
//! unmapped when the last column goes. Elsewhere than unix, or when `mmap` is refused, the same bytes are read into a page-aligned heap buffer (no parse, no derive).
//!
//! ```text
//! header (512 bytes, little-endian)   magic "XGM1" | u32 version | u64 layout print | u64 fnv(xtable.json) | u64 len(xtable.bin) | u64 probe(xtable.bin) | u64 mtime(xtable.bin) in ns | u64 file len | 8 × (u64 offset, u64 count)
//! sections (in this order)            SIG 72 B | LOT 72 B | TICK 48 B | FUND 24 B | lot index descriptors 200 B | arena u32 | arena i64 | arena (i64, i32 + 4 zero bytes) 16 B
//! descriptor of a lot                 12 × (u64 element offset, u64 count) into the arenas — hd, rord | hp, smin, rb, nd, smin.l1, smin.l2, nd.l1, nd.l2, rp | rpo — then u32 t_ord, u32 0
//! ```
//!
//! A map is used only while it belongs to its sources: the header carries the hash of `xtable.json`, the size and the modification time (ns) of `xtable.bin` and a probe of it (head, tail, three inner blocks; a sample, so the time is what catches a rewrite in place by a binary that does not know the map), the version of
//! this format and a print of the layout (row sizes and offsets, byte order, the `(i64, i32)` tuple, and what `LotIdx::build` makes of a fixed tape). Any mismatch is a hard refusal that names
//! the repair (`breakout xmap --table <dir>`); a corrupt file (a section out of the file, a lot range out of its section) is refused too, never read. No `unsafe` reads a byte that was not
//! checked: every `Col` slice is bounds- and alignment-checked against the mapping that owns it. Not covered: a file truncated or rewritten in place by another process while it is mapped.

use super::super::index::{Hier, LotIdx};
use super::super::parwrite;
use super::{
    build_idx, build_idx_with, enc_fund, enc_rows, enc_sig, enc_tick, Fnd, Lot, Meta, Sig, Table,
    XTick,
};
use anyhow::{bail, ensure, Context, Result};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::mem::{align_of, offset_of, size_of};
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

#[cfg(unix)]
use std::os::unix::io::AsRawFd;

pub const MAP_FILE: &str = "xtable.xm";
const MAGIC: [u8; 4] = *b"XGM1";
/// Bump when the file layout changes (the layout print covers the row types, the tuple and `LotIdx::build`).
pub const MAP_VERSION: u32 = 2;
const HDR: usize = 512;
const ALIGN: u64 = 64;
const NSEC: usize = 8;
const DESC_BYTES: usize = 200;
const NARR: usize = 12;

// The rows are read out of the file as they are: their in-memory layout is part of the format, and the compiler checks it here.
const _: () = {
    assert!(size_of::<Sig>() == 72 && align_of::<Sig>() == 8);
    assert!(offset_of!(Sig, sig_ms) == 0 && offset_of!(Sig, lp) == 8);
    assert!(offset_of!(Sig, unit_tp) == 16 && offset_of!(Sig, unit_tr) == 24);
    assert!(offset_of!(Sig, ref_net) == 32 && offset_of!(Sig, ref_exit_ms) == 40);
    assert!(offset_of!(Sig, level) == 48 && offset_of!(Sig, lot_lo) == 52);
    assert!(offset_of!(Sig, kid) == 56 && offset_of!(Sig, ent_day) == 60);
    assert!(offset_of!(Sig, sym) == 64 && offset_of!(Sig, flags) == 66);
    assert!(offset_of!(Sig, ref_kind) == 68);
    assert!(size_of::<Lot>() == 72 && align_of::<Lot>() == 8);
    assert!(offset_of!(Lot, present) == 0 && offset_of!(Lot, imm) == 1);
    assert!(offset_of!(Lot, eod) == 2 && offset_of!(Lot, pre) == 3);
    assert!(offset_of!(Lot, entry_ms) == 8 && offset_of!(Lot, p0) == 16);
    assert!(offset_of!(Lot, e) == 24 && offset_of!(Lot, trig_ms) == 32);
    assert!(offset_of!(Lot, last_ms) == 40 && offset_of!(Lot, last_p) == 48);
    assert!(offset_of!(Lot, tick_lo) == 56 && offset_of!(Lot, tick_hi) == 60);
    assert!(offset_of!(Lot, fund_lo) == 64 && offset_of!(Lot, fund_hi) == 68);
    assert!(size_of::<XTick>() == 48 && align_of::<XTick>() == 8);
    assert!(offset_of!(XTick, seq) == 0 && offset_of!(XTick, kind) == 4);
    assert!(offset_of!(XTick, ms) == 8 && offset_of!(XTick, p) == 16);
    assert!(offset_of!(XTick, xseq) == 24 && offset_of!(XTick, xms) == 32);
    assert!(offset_of!(XTick, xp) == 40);
    assert!(size_of::<Fnd>() == 24 && align_of::<Fnd>() == 8);
    assert!(offset_of!(Fnd, ms) == 0 && offset_of!(Fnd, rate_e8) == 8);
    assert!(offset_of!(Fnd, mark) == 16);
};

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// Col: a column of a table — a heap vector or a slice of a mapping
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A column of a table: dereferences to a slice either way. A heap column is a vector (a table being built); a mapped column is a checked range of a [`MapBuf`] that it keeps alive, and
/// cloning it shares the mapping. A mutation of a mapped column (`push`, `DerefMut`, `vec_mut`) first copies it to the heap. The slice is read through a stored pointer and length: no branch per access.
pub struct Col<T> {
    ptr: *const T,
    len: usize,
    /// The storage of a heap column (`ptr` / `len` are its buffer and length); empty for a mapped one.
    own: Vec<T>,
    map: Option<Arc<MapBuf>>,
}

// SAFETY: a `Col` is a vector or a read-only range of a mapping that is plain memory owned by the `Arc`; sharing and sending it is as safe as for `Vec<T>` / `Arc<[T]>`.
unsafe impl<T: Send> Send for Col<T> {}
unsafe impl<T: Sync> Sync for Col<T> {}

impl<T> Col<T> {
    pub fn new() -> Col<T> {
        Col::from_vec(Vec::new())
    }

    pub fn from_vec(mut own: Vec<T>) -> Col<T> {
        Col {
            ptr: own.as_mut_ptr(),
            len: own.len(),
            own,
            map: None,
        }
    }

    /// A range of a mapping: `ptr..ptr + len` must lie inside it and be aligned (the callers check).
    fn mapped(map: Arc<MapBuf>, ptr: *const T, len: usize) -> Col<T> {
        Col {
            ptr,
            len,
            own: Vec::new(),
            map: Some(map),
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: a heap column: `ptr` / `len` are those of `own` (every mutator calls `sync`); a mapped one: the range was bounds- and alignment-checked against the mapping that `map` keeps
        // alive, and every bit pattern of the row types is a valid value (integers and `f64` only).
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    pub fn is_mapped(&self) -> bool {
        self.map.is_some()
    }

    fn sync(&mut self) {
        self.ptr = self.own.as_mut_ptr();
        self.len = self.own.len();
    }

    /// A sub-range of a mapped column, sharing the mapping; `None` for a heap column or a range outside this one.
    pub(super) fn sub(&self, off: u64, n: u64) -> Option<Col<T>> {
        let m = self.map.as_ref()?;
        let end = off.checked_add(n)?;
        if end > self.len as u64 {
            return None;
        }
        // SAFETY: `off <= len`, so the pointer stays inside this column's range (or one past it).
        let ptr = unsafe { self.ptr.add(off as usize) };
        Some(Col::mapped(m.clone(), ptr, n as usize))
    }
}

impl<T: Clone> Col<T> {
    /// The vector of this column; a mapped column is copied to the heap first. The pointer is re-synced by the callers (`push`, `VecMut`).
    fn own_mut(&mut self) -> &mut Vec<T> {
        if self.map.is_some() {
            let v = self.as_slice().to_vec();
            self.own = v;
            self.map = None;
            self.sync();
        }
        &mut self.own
    }

    pub fn push(&mut self, x: T) {
        self.own_mut().push(x);
        self.sync();
    }

    pub fn extend_from_slice(&mut self, s: &[T]) {
        self.own_mut().extend_from_slice(s);
        self.sync();
    }

    /// The column as `&mut Vec<T>` (copied to the heap first when mapped); the column is consistent again when the guard drops.
    pub fn vec_mut(&mut self) -> VecMut<'_, T> {
        self.own_mut();
        VecMut(self)
    }

    pub fn into_vec(self) -> Vec<T> {
        if self.map.is_some() {
            self.as_slice().to_vec()
        } else {
            self.own
        }
    }
}

/// `&mut Vec<T>` over a column; re-syncs the column's slice when dropped.
pub struct VecMut<'a, T>(&'a mut Col<T>);

impl<T> Deref for VecMut<'_, T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        &self.0.own
    }
}

impl<T> DerefMut for VecMut<'_, T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        &mut self.0.own
    }
}

impl<T> Drop for VecMut<'_, T> {
    fn drop(&mut self) {
        self.0.sync();
    }
}

impl<T> Deref for Col<T> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T: Clone> DerefMut for Col<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.own_mut();
        // SAFETY: a heap column now (`own_mut`), `ptr` / `len` are those of `own`; the borrow is unique through `&mut self`.
        unsafe { std::slice::from_raw_parts_mut(self.ptr as *mut T, self.len) }
    }
}

impl<T> Default for Col<T> {
    fn default() -> Col<T> {
        Col::new()
    }
}

impl<T: Clone> Clone for Col<T> {
    fn clone(&self) -> Col<T> {
        match &self.map {
            Some(m) => Col::mapped(m.clone(), self.ptr, self.len),
            None => Col::from_vec(self.own.clone()),
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Col<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.as_slice()).finish()
    }
}

impl<T> From<Vec<T>> for Col<T> {
    fn from(v: Vec<T>) -> Col<T> {
        Col::from_vec(v)
    }
}

impl<T> FromIterator<T> for Col<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Col<T> {
        Col::from_vec(it.into_iter().collect())
    }
}

impl<'a, T> IntoIterator for &'a Col<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<T> AsRef<[T]> for Col<T> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T: PartialEq> PartialEq for Col<T> {
    fn eq(&self, o: &Col<T>) -> bool {
        self.as_slice() == o.as_slice()
    }
}

impl<T: PartialEq> PartialEq<Vec<T>> for Col<T> {
    fn eq(&self, o: &Vec<T>) -> bool {
        self.as_slice() == o.as_slice()
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// MapBuf: the bytes of a file, mapped (unix) or in a page-aligned heap buffer
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------

const PAGE: usize = 4096;

/// The whole `xtable.xm` as read-only, page-aligned bytes: an `mmap` (unix) or a heap buffer filled by a read (`read_heap`, the fallback elsewhere and when the map is refused).
pub struct MapBuf {
    ptr: *mut u8,
    len: usize,
    /// Whether the buffer is a heap allocation (read in `Drop` where a mapping can exist, on unix; elsewhere every buffer is a heap one).
    #[cfg_attr(not(unix), allow(dead_code))]
    heap: bool,
}

// SAFETY: plain memory owned by this value, read-only after construction.
unsafe impl Send for MapBuf {}
unsafe impl Sync for MapBuf {}

impl MapBuf {
    /// The file mapped read-only and private (unix); a heap read elsewhere.
    pub fn open(file: &File, len: usize) -> Result<MapBuf> {
        #[cfg(unix)]
        {
            MapBuf::map(file, len)
        }
        #[cfg(not(unix))]
        {
            MapBuf::read_heap(file, len)
        }
    }

    #[cfg(unix)]
    fn map(file: &File, len: usize) -> Result<MapBuf> {
        ensure!(len > 0, "mmap of an empty file");
        // SAFETY: a fresh read-only private mapping of an open file; the result is checked.
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_PRIVATE,
                file.as_raw_fd(),
                0,
            )
        };
        if p == libc::MAP_FAILED {
            bail!("mmap of {len} bytes: {}", std::io::Error::last_os_error());
        }
        prefetch(p, len);
        Ok(MapBuf {
            ptr: p.cast::<u8>(),
            len,
            heap: false,
        })
    }

    fn layout(len: usize) -> Result<std::alloc::Layout> {
        match std::alloc::Layout::from_size_align(len.max(1), PAGE) {
            Ok(l) => Ok(l),
            Err(e) => bail!("a buffer of {len} bytes: {e}"),
        }
    }

    /// The file read whole into a page-aligned heap buffer.
    pub fn read_heap(file: &File, len: usize) -> Result<MapBuf> {
        let l = MapBuf::layout(len)?;
        // SAFETY: the layout has a non-zero size; the result is checked.
        let p = unsafe { std::alloc::alloc_zeroed(l) };
        if p.is_null() {
            bail!("allocation of {len} bytes failed");
        }
        let m = MapBuf {
            ptr: p,
            len,
            heap: true,
        };
        // SAFETY: a fresh allocation of `len` bytes that nothing else holds.
        let buf = unsafe { std::slice::from_raw_parts_mut(m.ptr, m.len) };
        let mut f = file;
        f.seek(SeekFrom::Start(0))?;
        f.read_exact(buf)
            .with_context(|| format!("read of {len} bytes"))?;
        Ok(m)
    }

    pub fn bytes(&self) -> &[u8] {
        // SAFETY: `ptr..ptr + len` is the live mapping / buffer, read-only.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

/// A mapping whose pages are not in the page cache (a table not read for a while) is read in at once, here, in the opening thread: the 16 windows of a run are opened by 8 threads, so the disk
/// sees several sequential streams; the lazy faults of the sweep read the same bytes one by one (E, 1.8 GB, `perf` minor faults 24 k: cold wall 3.0–3.4 s lazy against 2.3–2.7 s read in). A mapping
/// that is in the cache is left lazy: mapping all of its pages costs about 0.3 s of page-table work (E, 8 threads) that the sweep does not need (it touches at most about 40 % of the file: 12 k extra
/// minor faults of 64 KB at most). `mincore` on a sample says which — 128 places of 4 pages, not the whole range (the whole range cost 0.1 s of every warm open); where it fails the pages are taken
/// as present.
#[cfg(unix)]
fn prefetch(p: *mut libc::c_void, len: usize) {
    // SAFETY: `sysconf` has no preconditions.
    let page = match unsafe { libc::sysconf(libc::_SC_PAGESIZE) } {
        n if n > 0 => n as usize,
        _ => PAGE,
    };
    let pages = len.div_ceil(page);
    let (mut seen, mut absent) = (0usize, 0usize);
    for k in 0..128usize {
        let first = pages * k / 128;
        let n = 4.min(pages - first);
        let mut v = [0u8; 4];
        // SAFETY: the range `first..first + n` (pages) is inside the mapping `p..p + len`, `v` has a byte for each of its (at most 4) pages.
        let rc = unsafe {
            libc::mincore(
                p.cast::<u8>().add(first * page).cast(),
                n * page,
                v.as_mut_ptr().cast(),
            )
        };
        if rc != 0 {
            return;
        }
        seen += n;
        absent += v[..n].iter().filter(|&&b| b & 1 == 0).count();
    }
    if absent * 10 <= seen {
        return;
    }
    // MADV_POPULATE_READ (Linux 5.14, 22): read the pages in and map them; older kernels refuse it and get the asynchronous read-ahead
    #[cfg(target_os = "linux")]
    {
        // SAFETY: the range is the mapping; a refusal is handled below.
        if unsafe { libc::madvise(p, len, 22) } == 0 {
            return;
        }
    }
    // SAFETY: the range is the mapping just made; a refusal only means no read-ahead.
    unsafe {
        libc::madvise(p, len, libc::MADV_WILLNEED);
    }
}

impl Drop for MapBuf {
    fn drop(&mut self) {
        #[cfg(unix)]
        if !self.heap {
            // SAFETY: the pointer and length are those of the mapping made in `map`.
            unsafe {
                libc::munmap(self.ptr.cast(), self.len);
            }
            return;
        }
        if let Ok(l) = MapBuf::layout(self.len) {
            // SAFETY: the pointer came from `alloc_zeroed` with this very layout.
            unsafe { std::alloc::dealloc(self.ptr, l) };
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// identity: the hashes that tie a map to its sources and to this code
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------

fn fnv(mut h: u64, b: &[u8]) -> u64 {
    for &x in b {
        h ^= u64::from(x);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

/// What a map is tied to in `xtable.bin`: the size, a probe (the first and the last 64 KB and three inner blocks of 4 KB; a sample) and the modification time in ns since the epoch. The probe misses
/// a change between its blocks; the time catches a rewrite in place by any writer that leaves `xtable.xm` standing (a binary built before the map existed), so a map is used only while the bin
/// is the file it was made from, byte for byte as far as the sample sees and untouched since by the clock of the file system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BinKey {
    len: u64,
    probe: u64,
    mtime_ns: u64,
}

/// The key of `xtable.bin`; `None` when the file is not there (a table kept as a map alone).
pub(super) fn bin_key(path: &Path) -> Result<Option<BinKey>> {
    let mut f = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| path.display().to_string()),
    };
    let md = f.metadata()?;
    let len = md.len();
    let mtime_ns = md
        .modified()
        .ok()
        .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .with_context(|| format!("{}: no modification time to tie a map to", path.display()))?;
    let mut h = fnv(FNV0, &len.to_le_bytes());
    let mut at = |o: u64, n: u64, h: &mut u64| -> Result<()> {
        let n = n.min(len.saturating_sub(o));
        let mut b = vec![0u8; n as usize];
        f.seek(SeekFrom::Start(o))?;
        f.read_exact(&mut b)?;
        *h = fnv(*h, &b);
        Ok(())
    };
    at(0, 65_536, &mut h)?;
    at(len.saturating_sub(65_536), 65_536, &mut h)?;
    if len > 1 << 20 {
        for k in 1..4 {
            at(len / 4 * k, 4096, &mut h)?;
        }
    }
    Ok(Some(BinKey {
        len,
        probe: h,
        mtime_ns,
    }))
}

fn tuple_ok() -> bool {
    let t: (i64, i32) = (0, 0);
    let base = std::ptr::addr_of!(t) as usize;
    let (a, b) = (
        std::ptr::addr_of!(t.0) as usize - base,
        std::ptr::addr_of!(t.1) as usize - base,
    );
    size_of::<(i64, i32)>() == 16 && align_of::<(i64, i32)>() == 8 && a == 0 && b == 8
}

/// A print of what `LotIdx::build` makes of a fixed tape (every kind of tick): a change of the index's meaning changes the print, so a map written by older code is refused.
pub fn idx_print() -> u64 {
    let lot = Lot {
        present: 1,
        p0: 1000,
        ..Lot::default()
    };
    let mut ticks = Vec::new();
    let mut p = 1000i64;
    let mut s = 0x9e37_79b9u64;
    for i in 0..300u32 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let step = ((s >> 33) % 21) as i64 - 10;
        p += step * 3;
        let kind = match (s >> 20) % 7 {
            0 => 1u8,
            1 => 4,
            2 => 5,
            _ => 2,
        };
        ticks.push(XTick {
            seq: i,
            kind,
            ms: i64::from(i) * 7,
            p,
            xseq: i + 1,
            xms: i64::from(i) * 7 + 3,
            xp: p - 1,
        });
    }
    let ix = LotIdx::build(&lot, &ticks);
    let LotIdx {
        hd,
        hp,
        smin,
        rb,
        nd,
        h_smin,
        h_nd,
        rord,
        rp,
        rpo,
        t_ord,
    } = &ix;
    let mut h = FNV0;
    for c in [hp, smin, rb, nd, rp] {
        for x in c.iter() {
            h = fnv(h, &x.to_le_bytes());
        }
    }
    for c in [hd, rord] {
        for x in c.iter() {
            h = fnv(h, &x.to_le_bytes());
        }
    }
    for (p, o) in rpo.iter() {
        h = fnv(h, &p.to_le_bytes());
        h = fnv(h, &o.to_le_bytes());
    }
    for hr in [h_smin, h_nd] {
        let (a, b) = hr.parts();
        for x in a.iter().chain(b.iter()) {
            h = fnv(h, &x.to_le_bytes());
        }
    }
    fnv(h, &t_ord.to_le_bytes())
}

/// The layout print of this build: format version, row sizes, byte order, the tuple, the meaning of the lot index.
fn layout_print() -> u64 {
    let mut h = FNV0;
    for x in [
        u64::from(MAP_VERSION),
        size_of::<Sig>() as u64,
        size_of::<Lot>() as u64,
        size_of::<XTick>() as u64,
        size_of::<Fnd>() as u64,
        size_of::<(i64, i32)>() as u64,
        u64::from(cfg!(target_endian = "little")),
        idx_print(),
    ] {
        h = fnv(h, &x.to_le_bytes());
    }
    h
}

/// Whether this build can use a map at all: little-endian (the file is) and the layout of the `(i64, i32)` pairs is the one the file holds.
fn supported() -> bool {
    cfg!(target_endian = "little") && tuple_ok()
}

fn off_by_env() -> bool {
    matches!(std::env::var("P42_XMAP").as_deref(), Ok("0") | Ok("off"))
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// header
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
struct Hdr {
    layout: u64,
    json_hash: u64,
    bin_len: u64,
    bin_probe: u64,
    bin_mtime_ns: u64,
    file_len: u64,
    /// (offset, count) of SIG, LOT, TICK, FUND, descriptors, arena u32, arena i64, arena (i64, i32).
    sec: [(u64, u64); NSEC],
}

impl Hdr {
    fn encode(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(HDR);
        b.extend_from_slice(&MAGIC);
        b.extend_from_slice(&MAP_VERSION.to_le_bytes());
        for v in [
            self.layout,
            self.json_hash,
            self.bin_len,
            self.bin_probe,
            self.bin_mtime_ns,
            self.file_len,
        ] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for (o, n) in self.sec {
            b.extend_from_slice(&o.to_le_bytes());
            b.extend_from_slice(&n.to_le_bytes());
        }
        b.resize(HDR, 0);
        b
    }

    fn decode(b: &[u8]) -> Result<(u32, Hdr)> {
        ensure!(
            b.len() >= HDR,
            "shorter than its header ({} bytes)",
            b.len()
        );
        ensure!(b[0..4] == MAGIC, "not an xgrid map (magic)");
        let u64_at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]));
        let ver = u32::from_le_bytes(b[4..8].try_into().unwrap_or([0; 4]));
        let mut h = Hdr {
            layout: u64_at(8),
            json_hash: u64_at(16),
            bin_len: u64_at(24),
            bin_probe: u64_at(32),
            bin_mtime_ns: u64_at(40),
            file_len: u64_at(48),
            sec: [(0, 0); NSEC],
        };
        for (k, s) in h.sec.iter_mut().enumerate() {
            *s = (u64_at(56 + 16 * k), u64_at(64 + 16 * k));
        }
        Ok((ver, h))
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// writer
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------

fn up(x: u64) -> u64 {
    x.div_ceil(ALIGN) * ALIGN
}

/// Where the arrays of one lot's index sit in the arenas.
#[derive(Clone, Copy, Default)]
struct Desc {
    a: [(u64, u64); NARR],
    t_ord: u32,
}

fn alloc(n: &mut [u64; 3], d: &mut Desc, slot: usize, arena: usize, len: usize) {
    d.a[slot] = (n[arena], len as u64);
    n[arena] += len as u64;
}

/// `xtable.xm` of `t` into `dir`, tied to the `xtable.json` bytes `json` and to the `xtable.bin` that is in `dir` now; the lot index is derived from the rows (`build_idx`). Written to a
/// temporary file and renamed, so a map is either whole or absent. Returns its size.
pub fn write_map(dir: &Path, t: &Table, json: &[u8]) -> Result<u64> {
    write_map_with(dir, t, json, 1)
}

/// `write_map` with `threads` workers (`parwrite.rs`): the same bytes for any number.
pub fn write_map_with(dir: &Path, t: &Table, json: &[u8], threads: usize) -> Result<u64> {
    let key = bin_key(&dir.join("xtable.bin"))?;
    write_map_keyed_with(dir, t, json, key, threads)
}

/// `write_map` tied to the key of `xtable.bin` taken by the caller before it read the rows, so a bin rewritten while the map is made leaves a map that is refused, not one that pairs old rows with a new bin.
pub(super) fn write_map_keyed(
    dir: &Path,
    t: &Table,
    json: &[u8],
    key: Option<BinKey>,
) -> Result<u64> {
    write_map_keyed_with(dir, t, json, key, 1)
}

pub(super) fn write_map_keyed_with(
    dir: &Path,
    t: &Table,
    json: &[u8],
    key: Option<BinKey>,
    threads: usize,
) -> Result<u64> {
    write_map_cfg(dir, t, json, key, &parwrite::Cfg::of(threads))
}

/// `write_map_keyed_with` with the piece size and the thread limit given (the tests cut the file into many small pieces).
pub(super) fn write_map_cfg(
    dir: &Path,
    t: &Table,
    json: &[u8],
    key: Option<BinKey>,
    cfg: &parwrite::Cfg,
) -> Result<u64> {
    let (threads, piece) = (cfg.threads, cfg.piece);
    if !supported() {
        return Ok(0);
    }
    // always derived here, never taken from `t.idx`: a table whose rows changed after its `derive` must not put a stale index into a file
    let t_idx = std::time::Instant::now();
    let min_ticks = if cfg.par_min == 0 { 0 } else { 1 << 16 };
    let idx_v = build_idx_with(&t.lots, &t.ticks, (threads, min_ticks));
    if super::xtimes() {
        eprintln!(
            "xtimes map: lot index {:.3} s",
            t_idx.elapsed().as_secs_f64()
        );
    }
    let idx: &[LotIdx] = &idx_v;
    // the descriptors and the sizes of the three arenas
    let mut n = [0u64; 3];
    let mut descs = Vec::with_capacity(idx.len());
    for ix in idx {
        let LotIdx {
            hd,
            hp,
            smin,
            rb,
            nd,
            h_smin,
            h_nd,
            rord,
            rp,
            rpo,
            t_ord,
        } = ix;
        let ((s1, s2), (n1, n2)) = (h_smin.parts(), h_nd.parts());
        let mut d = Desc {
            t_ord: *t_ord,
            ..Desc::default()
        };
        alloc(&mut n, &mut d, 0, 0, hd.len());
        alloc(&mut n, &mut d, 1, 0, rord.len());
        for (slot, len) in [
            hp.len(),
            smin.len(),
            rb.len(),
            nd.len(),
            s1.len(),
            s2.len(),
            n1.len(),
            n2.len(),
            rp.len(),
        ]
        .into_iter()
        .enumerate()
        {
            alloc(&mut n, &mut d, 2 + slot, 1, len);
        }
        alloc(&mut n, &mut d, 11, 2, rpo.len());
        descs.push(d);
    }
    // the sections
    let counts = [
        t.sigs.len() as u64,
        t.lots.len() as u64,
        t.ticks.len() as u64,
        t.fund.len() as u64,
        descs.len() as u64,
        n[0],
        n[1],
        n[2],
    ];
    let sizes = [
        size_of::<Sig>() as u64,
        size_of::<Lot>() as u64,
        size_of::<XTick>() as u64,
        size_of::<Fnd>() as u64,
        DESC_BYTES as u64,
        4,
        8,
        16,
    ];
    let mut hd_ = Hdr {
        layout: layout_print(),
        json_hash: fnv(FNV0, json),
        ..Hdr::default()
    };
    let Some(key) = key else {
        bail!(
            "{}: xtable.bin is not there to tie the map to",
            dir.display()
        );
    };
    hd_.bin_len = key.len;
    hd_.bin_probe = key.probe;
    hd_.bin_mtime_ns = key.mtime_ns;
    let mut off = HDR as u64;
    for (sec, (&c, z)) in hd_.sec.iter_mut().zip(counts.iter().zip(sizes)) {
        *sec = (off, c);
        off = up(off + c * z);
    }
    hd_.file_len = off;
    let tmp = dir.join(format!("{MAP_FILE}.tmp{}", std::process::id()));
    let t_w = std::time::Instant::now();
    let r = (|| -> Result<()> {
        let f = File::create(&tmp)?;
        f.set_len(hd_.file_len)?;
        let hdr = hd_.encode();
        // the pieces (`parwrite.rs`): the header; the signal rows, lots, ticks, funding rows and descriptors, each cut into runs of rows; the three arenas, each cut into runs of whole lots. The gaps between the
        // sections are holes of the file (zeros), as the padding of the old sequential writer.
        let mut pieces = vec![parwrite::Piece {
            off: 0,
            len: hdr.len(),
        }];
        let mut jobs: Vec<Job> = vec![Job::Head];
        for (kind, sec, size) in [
            (Rows::Sig, 0, size_of::<Sig>()),
            (Rows::Lot, 1, size_of::<Lot>()),
            (Rows::Tick, 2, size_of::<XTick>()),
            (Rows::Fund, 3, size_of::<Fnd>()),
            (Rows::Desc, 4, DESC_BYTES),
        ] {
            let (off, n) = hd_.sec[sec];
            for (p, first, k) in parwrite::cut(off, n as usize, size, piece) {
                pieces.push(p);
                jobs.push(Job::Rows(kind, first, first + k));
            }
        }
        // arena `a` holds, for lot `k`, the arrays of slots `slots[a]` one after another, from element `descs[k].a[slots[a].0].0`
        for (a, (first_slot, last_slot, esz)) in
            [(0usize, 1usize, 4usize), (2, 10, 8), (11, 11, 16)]
                .into_iter()
                .enumerate()
        {
            let at = |k: usize| descs[k].a[first_slot].0;
            let len = |k: usize| {
                (first_slot..=last_slot)
                    .map(|s| descs[k].a[s].1)
                    .sum::<u64>()
            };
            let base = hd_.sec[5 + a].0;
            let (mut k0, mut elems) = (0usize, 0u64);
            for k in 0..descs.len() {
                elems += len(k);
                if (elems as usize) * esz >= piece || k + 1 == descs.len() {
                    if elems > 0 {
                        pieces.push(parwrite::Piece {
                            off: base + at(k0) * esz as u64,
                            len: elems as usize * esz,
                        });
                        jobs.push(Job::Arena(a, k0, k + 1));
                    }
                    (k0, elems) = (k + 1, 0);
                }
            }
        }
        let fill = |i: usize, b: &mut [u8]| match jobs[i] {
            Job::Head => b.copy_from_slice(&hdr),
            Job::Rows(kind, lo, hi) => match kind {
                Rows::Sig => enc_rows(b, &t.sigs[lo..hi], size_of::<Sig>(), enc_sig),
                Rows::Lot => enc_rows(b, &t.lots[lo..hi], size_of::<Lot>(), enc_lot_map),
                Rows::Tick => enc_rows(b, &t.ticks[lo..hi], size_of::<XTick>(), enc_tick),
                Rows::Fund => enc_rows(b, &t.fund[lo..hi], size_of::<Fnd>(), enc_fund),
                Rows::Desc => enc_rows(b, &descs[lo..hi], DESC_BYTES, enc_desc),
            },
            Job::Arena(a, k0, k1) => enc_arena(b, a, &idx[k0..k1]),
        };
        parwrite::write_pieces(&f, &pieces, cfg, &fill)?;
        Ok(())
    })();
    if let Err(e) = r {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("{}: writing {MAP_FILE}", dir.display()));
    }
    fs::rename(&tmp, dir.join(MAP_FILE))
        .with_context(|| format!("{}: installing {MAP_FILE}", dir.display()))?;
    if super::xtimes() {
        eprintln!(
            "xtimes map: file {:.3} s ({} bytes, {threads} threads)",
            t_w.elapsed().as_secs_f64(),
            hd_.file_len
        );
    }
    Ok(hd_.file_len)
}

#[derive(Clone, Copy)]
enum Rows {
    Sig,
    Lot,
    Tick,
    Fund,
    Desc,
}

/// What one piece of the map file holds: the header, a run `[lo, hi)` of the rows of a section, or the arrays of the lots `[k0, k1)` in arena `a`.
#[derive(Clone, Copy)]
enum Job {
    Head,
    Rows(Rows, usize, usize),
    Arena(usize, usize, usize),
}

/// A lot of the mapped table: its in-memory layout (`size_of::<Lot>()` bytes, the four flags padded to eight).
fn enc_lot_map(l: &Lot, o: &mut [u8]) {
    o[0..4].copy_from_slice(&[l.present, l.imm, l.eod, l.pre]);
    for (i, v) in [l.entry_ms, l.p0, l.e, l.trig_ms, l.last_ms, l.last_p]
        .into_iter()
        .enumerate()
    {
        o[8 + 8 * i..16 + 8 * i].copy_from_slice(&v.to_le_bytes());
    }
    for (i, v) in [l.tick_lo, l.tick_hi, l.fund_lo, l.fund_hi]
        .into_iter()
        .enumerate()
    {
        o[56 + 4 * i..60 + 4 * i].copy_from_slice(&v.to_le_bytes());
    }
}

fn enc_desc(d: &Desc, o: &mut [u8]) {
    for (i, (a, c)) in d.a.iter().enumerate() {
        o[16 * i..16 * i + 8].copy_from_slice(&a.to_le_bytes());
        o[16 * i + 8..16 * i + 16].copy_from_slice(&c.to_le_bytes());
    }
    o[16 * NARR..16 * NARR + 4].copy_from_slice(&d.t_ord.to_le_bytes());
}

/// The arrays of the lots `idx` in arena `a` (0: `u32` heads and R ordinals; 1: the `i64` columns; 2: the `(i64, i32)` R heads, padded to 16), one lot after another.
fn enc_arena(b: &mut [u8], a: usize, idx: &[LotIdx]) {
    let mut at = 0usize;
    let mut put = |x: &[u8]| {
        b[at..at + x.len()].copy_from_slice(x);
        at += x.len();
    };
    for ix in idx {
        match a {
            0 => {
                for c in [&ix.hd, &ix.rord] {
                    for x in c.iter() {
                        put(&x.to_le_bytes());
                    }
                }
            }
            1 => {
                let ((s1, s2), (n1, n2)) = (ix.h_smin.parts(), ix.h_nd.parts());
                for c in [&ix.hp, &ix.smin, &ix.rb, &ix.nd, s1, s2, n1, n2, &ix.rp] {
                    for x in c.iter() {
                        put(&x.to_le_bytes());
                    }
                }
            }
            _ => {
                for (p, o) in ix.rpo.iter() {
                    put(&p.to_le_bytes());
                    put(&o.to_le_bytes());
                    put(&[0, 0, 0, 0]);
                }
            }
        }
    }
}

/// Removes the map of `dir` (a table is being rewritten); nothing to do when there is none.
pub fn remove_map(dir: &Path) -> Result<()> {
    match fs::remove_file(dir.join(MAP_FILE)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("{}: removing {MAP_FILE}", dir.display())),
    }
}

/// The writer before TK-1115 (one thread, a buffered writer, every byte in file order), kept as the reference the tests compare the piece writer with: the bytes of the map file of `t` for `json`.
#[cfg(test)]
pub(super) fn map_image_ref(t: &Table, json: &[u8], key: BinKey) -> Vec<u8> {
    struct WRef {
        f: Vec<u8>,
        pos: u64,
    }
    impl WRef {
        fn put(&mut self, b: &[u8]) -> std::io::Result<()> {
            self.f.extend_from_slice(b);
            self.pos += b.len() as u64;
            Ok(())
        }
        fn pad_to(&mut self, to: u64) -> std::io::Result<()> {
            while self.pos < to {
                self.put(&[0])?;
            }
            Ok(())
        }
    }
    let idx_v = build_idx(&t.lots, &t.ticks);
    let idx: &[LotIdx] = &idx_v;
    let mut n = [0u64; 3];
    let mut descs = Vec::with_capacity(idx.len());
    for ix in idx {
        let LotIdx {
            hd,
            hp,
            smin,
            rb,
            nd,
            h_smin,
            h_nd,
            rord,
            rp,
            rpo,
            t_ord,
        } = ix;
        let ((s1, s2), (n1, n2)) = (h_smin.parts(), h_nd.parts());
        let mut d = Desc {
            t_ord: *t_ord,
            ..Desc::default()
        };
        alloc(&mut n, &mut d, 0, 0, hd.len());
        alloc(&mut n, &mut d, 1, 0, rord.len());
        for (slot, len) in [
            hp.len(),
            smin.len(),
            rb.len(),
            nd.len(),
            s1.len(),
            s2.len(),
            n1.len(),
            n2.len(),
            rp.len(),
        ]
        .into_iter()
        .enumerate()
        {
            alloc(&mut n, &mut d, 2 + slot, 1, len);
        }
        alloc(&mut n, &mut d, 11, 2, rpo.len());
        descs.push(d);
    }
    let counts = [
        t.sigs.len() as u64,
        t.lots.len() as u64,
        t.ticks.len() as u64,
        t.fund.len() as u64,
        descs.len() as u64,
        n[0],
        n[1],
        n[2],
    ];
    let sizes = [
        size_of::<Sig>() as u64,
        size_of::<Lot>() as u64,
        size_of::<XTick>() as u64,
        size_of::<Fnd>() as u64,
        DESC_BYTES as u64,
        4,
        8,
        16,
    ];
    let mut hd_ = Hdr {
        layout: layout_print(),
        json_hash: fnv(FNV0, json),
        ..Hdr::default()
    };
    hd_.bin_len = key.len;
    hd_.bin_probe = key.probe;
    hd_.bin_mtime_ns = key.mtime_ns;
    let mut off = HDR as u64;
    for (sec, (&c, z)) in hd_.sec.iter_mut().zip(counts.iter().zip(sizes)) {
        *sec = (off, c);
        off = up(off + c * z);
    }
    hd_.file_len = off;
    let r = (|| -> Result<Vec<u8>> {
        let mut w = WRef {
            f: Vec::new(),
            pos: 0,
        };
        w.put(&hd_.encode())?;
        w.pad_to(hd_.sec[0].0)?;
        for s in t.sigs.iter() {
            w.put(&s.sig_ms.to_le_bytes())?;
            w.put(&s.lp.to_le_bytes())?;
            w.put(&s.unit_tp.to_le_bytes())?;
            w.put(&s.unit_tr.to_le_bytes())?;
            w.put(&s.ref_net.to_le_bytes())?;
            w.put(&s.ref_exit_ms.to_le_bytes())?;
            w.put(&s.level.to_le_bytes())?;
            w.put(&s.lot_lo.to_le_bytes())?;
            w.put(&s.kid.to_le_bytes())?;
            w.put(&s.ent_day.to_le_bytes())?;
            w.put(&s.sym.to_le_bytes())?;
            w.put(&s.flags.to_le_bytes())?;
            w.put(&[s.ref_kind, 0, 0, 0])?;
        }
        w.pad_to(hd_.sec[1].0)?;
        for l in t.lots.iter() {
            w.put(&[l.present, l.imm, l.eod, l.pre, 0, 0, 0, 0])?;
            for v in [l.entry_ms, l.p0, l.e, l.trig_ms, l.last_ms, l.last_p] {
                w.put(&v.to_le_bytes())?;
            }
            for v in [l.tick_lo, l.tick_hi, l.fund_lo, l.fund_hi] {
                w.put(&v.to_le_bytes())?;
            }
        }
        w.pad_to(hd_.sec[2].0)?;
        for k in t.ticks.iter() {
            w.put(&k.seq.to_le_bytes())?;
            w.put(&[k.kind, 0, 0, 0])?;
            w.put(&k.ms.to_le_bytes())?;
            w.put(&k.p.to_le_bytes())?;
            w.put(&k.xseq.to_le_bytes())?;
            w.put(&[0, 0, 0, 0])?;
            w.put(&k.xms.to_le_bytes())?;
            w.put(&k.xp.to_le_bytes())?;
        }
        w.pad_to(hd_.sec[3].0)?;
        for f in t.fund.iter() {
            w.put(&f.ms.to_le_bytes())?;
            w.put(&f.rate_e8.to_le_bytes())?;
            w.put(&f.mark.to_le_bytes())?;
        }
        w.pad_to(hd_.sec[4].0)?;
        for d in &descs {
            for (o, c) in d.a {
                w.put(&o.to_le_bytes())?;
                w.put(&c.to_le_bytes())?;
            }
            w.put(&d.t_ord.to_le_bytes())?;
            w.put(&[0, 0, 0, 0])?;
        }
        w.pad_to(hd_.sec[5].0)?;
        for ix in idx {
            for c in [&ix.hd, &ix.rord] {
                for x in c.iter() {
                    w.put(&x.to_le_bytes())?;
                }
            }
        }
        w.pad_to(hd_.sec[6].0)?;
        for ix in idx {
            let ((s1, s2), (n1, n2)) = (ix.h_smin.parts(), ix.h_nd.parts());
            for c in [&ix.hp, &ix.smin, &ix.rb, &ix.nd, s1, s2, n1, n2, &ix.rp] {
                for x in c.iter() {
                    w.put(&x.to_le_bytes())?;
                }
            }
        }
        w.pad_to(hd_.sec[7].0)?;
        for ix in idx {
            for (p, o) in ix.rpo.iter() {
                w.put(&p.to_le_bytes())?;
                w.put(&o.to_le_bytes())?;
                w.put(&[0, 0, 0, 0])?;
            }
        }
        w.pad_to(hd_.file_len)?;
        ensure!(
            w.pos == hd_.file_len,
            "map writer: {} bytes, planned {}",
            w.pos,
            hd_.file_len
        );
        Ok(w.f)
    })();
    r.unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// reader
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------

fn section<T>(buf: &Arc<MapBuf>, (off, n): (u64, u64), what: &str) -> Result<Col<T>> {
    let sz = size_of::<T>() as u64;
    let end = n
        .checked_mul(sz)
        .and_then(|b| off.checked_add(b))
        .with_context(|| format!("section {what}: size overflow"))?;
    ensure!(
        end <= buf.len as u64,
        "section {what}: {off}+{n}×{sz} runs past the file ({} bytes)",
        buf.len
    );
    ensure!(
        off % align_of::<T>() as u64 == 0,
        "section {what}: offset {off} is not aligned to {}",
        align_of::<T>()
    );
    // SAFETY: `off + n × size <= len` was checked, so the pointer is inside the mapping; the base is page-aligned and `off` is a multiple of the alignment of `T`.
    let ptr = unsafe { buf.ptr.add(off as usize) }.cast::<T>();
    Ok(Col::mapped(buf.clone(), ptr, n as usize))
}

/// The map of `dir`, as a table, when there is one that belongs to the sources (`meta` / `json` are those of `xtable.json`). `Ok(None)`: no map, the map is switched off (`P42_XMAP=0`) or this
/// build cannot use one. `Err`: a map that does not belong to its sources or to this code (stale), or a corrupt one — refused, never used.
pub fn open(dir: &Path, meta: &Meta, json: &[u8]) -> Result<Option<Table>> {
    open_with(dir, meta, json, false)
}

/// `open`, with `heap` forcing the read-into-heap form (the fallback of other platforms; the tests run it on this one).
pub fn open_with(dir: &Path, meta: &Meta, json: &[u8], heap: bool) -> Result<Option<Table>> {
    if off_by_env() || !supported() {
        return Ok(None);
    }
    let path = dir.join(MAP_FILE);
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| path.display().to_string()),
    };
    let len = file.metadata()?.len() as usize;
    let repair = format!(
        "convert it again: `alpha breakout xmap --table {}`",
        dir.display()
    );
    let made = if heap {
        MapBuf::read_heap(&file, len)
    } else {
        MapBuf::open(&file, len).or_else(|_| MapBuf::read_heap(&file, len))
    };
    let buf = Arc::new(made.with_context(|| path.display().to_string())?);
    let (ver, h) =
        Hdr::decode(buf.bytes()).with_context(|| format!("{}: {repair}", path.display()))?;
    if ver != MAP_VERSION {
        bail!(
            "{}: map version {ver}, this build reads {MAP_VERSION}; {repair}",
            path.display()
        );
    }
    if h.layout != layout_print() {
        bail!(
            "{}: the map was written by code with another layout or lot index; {repair}",
            path.display()
        );
    }
    if h.json_hash != fnv(FNV0, json) {
        bail!(
            "{}: stale map (xtable.json is not the one it was made from); {repair}",
            path.display()
        );
    }
    if let Some(k) = bin_key(&dir.join("xtable.bin"))? {
        if (k.len, k.probe) != (h.bin_len, h.bin_probe) {
            bail!(
                "{}: stale map (xtable.bin is not the one it was made from: {} bytes against {}); {repair}",
                path.display(),
                k.len,
                h.bin_len
            );
        }
        if k.mtime_ns != h.bin_mtime_ns {
            bail!(
                "{}: stale map (xtable.bin was written again after the map was made: modified at {} ns, the map was made from the file of {} ns); {repair}",
                path.display(),
                k.mtime_ns,
                h.bin_mtime_ns
            );
        }
    }
    if h.file_len != len as u64 {
        bail!(
            "{}: the map is {len} bytes, its header says {}; {repair}",
            path.display(),
            h.file_len
        );
    }
    let ctx = || format!("{}: {repair}", path.display());
    // the row tables are a few thousand rows: copied out of the map; the ticks and the index arrays are the mapped columns
    let sigs = section::<Sig>(&buf, h.sec[0], "sig")
        .with_context(ctx)?
        .to_vec();
    let lots = section::<Lot>(&buf, h.sec[1], "lot")
        .with_context(ctx)?
        .to_vec();
    let ticks = section::<XTick>(&buf, h.sec[2], "tick").with_context(ctx)?;
    let fund = section::<Fnd>(&buf, h.sec[3], "fund")
        .with_context(ctx)?
        .to_vec();
    let a32 = section::<u32>(&buf, h.sec[5], "arena u32").with_context(ctx)?;
    let a64 = section::<i64>(&buf, h.sec[6], "arena i64").with_context(ctx)?;
    let a128 = section::<(i64, i32)>(&buf, h.sec[7], "arena pairs").with_context(ctx)?;
    // the lot ranges the kernels slice with
    for (i, l) in lots.iter().enumerate() {
        if l.present != 0 {
            ensure!(
                l.tick_lo <= l.tick_hi
                    && u64::from(l.tick_hi) <= ticks.len() as u64
                    && l.fund_lo <= l.fund_hi
                    && u64::from(l.fund_hi) <= fund.len() as u64,
                "{}: lot {i} has a range outside the ticks / funding rows; {repair}",
                path.display()
            );
        }
    }
    // the index descriptors
    let (doff, dn) = h.sec[4];
    ensure!(
        dn == lots.len() as u64,
        "{}: {dn} index descriptors for {} lots; {repair}",
        path.display(),
        lots.len()
    );
    let db =
        section::<u8>(&buf, (doff, dn * DESC_BYTES as u64), "descriptors").with_context(ctx)?;
    let mut idx = Vec::with_capacity(lots.len());
    for i in 0..lots.len() {
        let rec = &db[i * DESC_BYTES..(i + 1) * DESC_BYTES];
        let u = |o: usize| u64::from_le_bytes(rec[o..o + 8].try_into().unwrap_or([0; 8]));
        let a = |k: usize| (u(16 * k), u(16 * k + 8));
        let t_ord = u32::from_le_bytes(rec[192..196].try_into().unwrap_or([0; 4]));
        let bad = || {
            format!(
                "{}: index of lot {i} is outside its arena; {repair}",
                path.display()
            )
        };
        let c32 = |k: usize| {
            let (o, n) = a(k);
            a32.sub(o, n).with_context(bad)
        };
        let c64 = |k: usize| {
            let (o, n) = a(k);
            a64.sub(o, n).with_context(bad)
        };
        let (o, n) = a(11);
        idx.push(LotIdx {
            hd: c32(0)?,
            rord: c32(1)?,
            hp: c64(2)?,
            smin: c64(3)?,
            rb: c64(4)?,
            nd: c64(5)?,
            h_smin: Hier::from_parts(c64(6)?, c64(7)?),
            h_nd: Hier::from_parts(c64(8)?, c64(9)?),
            rp: c64(10)?,
            rpo: a128.sub(o, n).with_context(bad)?,
            t_ord,
        });
    }
    Ok(Some(Table {
        idx,
        meta: meta.clone(),
        sigs,
        lots,
        ticks,
        fund,
    }))
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------------
// converter (`breakout xmap`)
// ---------------------------------------------------------------------------------------------------------------------------------------------------------------

/// What `convert` did to one directory.
#[derive(Debug)]
pub enum Conv {
    /// A map that belongs to its sources was there already.
    Fresh,
    /// The map was (re)written: its size in bytes, and why (`absent` / the refusal text of the old one).
    Written(u64, String),
    /// This build cannot use maps (big-endian, other tuple layout): nothing written.
    Unsupported,
}

/// The old files of `dir` into `xtable.xm`. A map that is there and belongs to the sources is left as it is unless `force`; a stale or corrupt one is replaced.
pub fn convert(dir: &Path, force: bool) -> Result<Conv> {
    if !supported() {
        return Ok(Conv::Unsupported);
    }
    let json = fs::read(dir.join("xtable.json")).with_context(|| dir.display().to_string())?;
    let meta: Meta = serde_json::from_slice(&json)?;
    let why = match open_with(dir, &meta, &json, false) {
        Ok(Some(_)) if !force => return Ok(Conv::Fresh),
        Ok(Some(_)) => "forced".to_string(),
        Ok(None) => "absent".to_string(),
        Err(e) => format!("{e:#}"),
    };
    let bin = dir.join("xtable.bin");
    let key = bin_key(&bin)?;
    let t = Table::parse_bin(dir, meta)?;
    let n = write_map_keyed(dir, &t, &json, key)?;
    Ok(Conv::Written(n, why))
}

/// Deep comparison of two tables: every column and the lot index, row by row. `Err` names the first difference. (Rows with a NaN compare by their bits.)
pub fn same(a: &Table, b: &Table) -> Result<()> {
    ensure!(
        a.sigs.len() == b.sigs.len()
            && a.lots.len() == b.lots.len()
            && a.ticks.len() == b.ticks.len()
            && a.fund.len() == b.fund.len()
            && a.idx.len() == b.idx.len(),
        "column lengths differ"
    );
    for (i, (x, y)) in a.sigs.iter().zip(b.sigs.iter()).enumerate() {
        ensure!(
            x.ref_net.to_bits() == y.ref_net.to_bits() && format!("{x:?}") == format!("{y:?}"),
            "sig {i} differs"
        );
    }
    for (i, (x, y)) in a.lots.iter().zip(b.lots.iter()).enumerate() {
        ensure!(format!("{x:?}") == format!("{y:?}"), "lot {i} differs");
    }
    ensure!(a.ticks.as_slice() == b.ticks.as_slice(), "ticks differ");
    ensure!(
        a.fund.as_slice() == b.fund.as_slice(),
        "funding rows differ"
    );
    for (i, (x, y)) in a.idx.iter().zip(b.idx.iter()).enumerate() {
        let (xs, ys) = (x.h_smin.parts(), y.h_smin.parts());
        let (xn, yn) = (x.h_nd.parts(), y.h_nd.parts());
        ensure!(
            x.hd == y.hd
                && x.hp == y.hp
                && x.smin == y.smin
                && x.rb == y.rb
                && x.nd == y.nd
                && x.rord == y.rord
                && x.rp == y.rp
                && x.rpo == y.rpo
                && x.t_ord == y.t_ord
                && xs.0 == ys.0
                && xs.1 == ys.1
                && xn.0 == yn.0
                && xn.1 == yn.1,
            "lot index {i} differs"
        );
    }
    Ok(())
}

/// Options of `breakout xmap`.
pub struct XmOpts {
    pub tables: Vec<PathBuf>,
    pub threads: usize,
    /// Rewrite maps that are fresh too.
    pub force: bool,
    /// After converting, open every map and compare it with the old files, row by row.
    pub check: bool,
}

/// `breakout xmap --table <dir>…`: converts table directories (a batch directory — one with `xbatch.json` — converts its `super/` table) to the mapped format, `threads` at a time.
pub fn run(o: XmOpts) -> Result<()> {
    let dirs: Vec<PathBuf> = o
        .tables
        .iter()
        .map(|d| {
            if d.join("xbatch.json").exists() {
                d.join("super")
            } else {
                d.clone()
            }
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let fails = std::sync::Mutex::new(Vec::<String>::new());
    std::thread::scope(|sc| {
        for _ in 0..o.threads.max(1).min(dirs.len().max(1)) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(d) = dirs.get(i) else {
                    break;
                };
                let t0 = Instant::now();
                let r = convert(d, o.force).and_then(|c| {
                    let checked = if o.check && !matches!(c, Conv::Unsupported) {
                        let json = fs::read(d.join("xtable.json"))?;
                        let meta: Meta = serde_json::from_slice(&json)?;
                        let m = open_with(d, &meta, &json, false)?.context("no map to check")?;
                        let old = Table::read_bin(d, meta)?;
                        same(&m, &old).with_context(|| {
                            format!("{}: map and old files differ", d.display())
                        })?;
                        " checked equal to the old files"
                    } else {
                        ""
                    };
                    Ok((c, checked))
                });
                match r {
                    Ok((c, checked)) => eprintln!(
                        "xmap {}: {c:?} in {:.2} s{checked}",
                        d.display(),
                        t0.elapsed().as_secs_f64()
                    ),
                    Err(e) => {
                        let msg = format!("{}: {e:#}", d.display());
                        eprintln!("xmap FAILED {msg}");
                        if let Ok(mut g) = fails.lock() {
                            g.push(msg);
                        }
                    }
                }
            });
        }
    });
    let fails = fails.into_inner().unwrap_or_default();
    if !fails.is_empty() {
        bail!(
            "xmap: {} of {} tables failed: {}",
            fails.len(),
            dirs.len(),
            fails.join("; ")
        );
    }
    Ok(())
}
