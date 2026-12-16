//! TK-1116 part K: the per-signal cube — flat files that a feature reads instead of decoding the raw ticks again (record `docs/research/reviews/tk1108-turbo-critic-idea2answer-2026-12-16.md`, row K).
//!
//! The producer (`xcols::build_with`) decodes the coin's ticks for every signal anyway; behind `--cube <dir>` the same pass also writes, per table (window) `<dir>/<window>/` and per table set `<dir>/btc/`:
//! * `path_{last,hi,lo}.bin` (`i64` price e8), `path_{sell,buy}.bin` (`f32` notional of the taker-sell / taker-buy prints of the bin), `path_cnt.bin` (`u32` prints): the **1-s path** of the 24 h after the
//!   entry, `[rows, 86400]`. Bin k = the prints with age in (k s, k+1 s] from the entry (`xcols::build_path`); `last` / `hi` / `lo` are the producer's own arrays (the scratch of `compute`), the flows are the
//!   same f64 sums rounded to `f32` and the run stops when their running sum is not bit-equal to the producer's (`c0`). A bin after the end of the path (isolation line) is 0, `rows.bin` has the length.
//! * `pre_{h,l,c}.bin` (`i64`), `pre_{sell,buy}.bin` (`f32`), `pre_cnt.bin` (`u32`): the **1-min bars** before the entry, `[rows, 1439]`, whole minutes `[(m_ent-1439+k)·60 s, +60 s)` ending at the start of the
//!   entry minute (1439, not 1440: the span the producer reads starts at `ent - 24 h`, so the 1440th bar would be partial). An empty bar carries the last close, as the producer's bars. The last bar ends after the
//!   signal in a row with `F_PRE_AFTER_SIG` (the entry minute starts after `sig_ms`: the producer's `ref_after_sig`).
//! * `pre1s_{last,hi,lo}.bin` (`i64`), `pre1s_{sell,buy}.bin` (`f32`), `pre1s_cnt.bin` (`u32`): the **1-s bins of the 60 minutes before the signal**, `[rows, 3600]`, bin k = the prints in
//!   `[sig_ms - 3600 s + k s, + 1 s)` — anchored at `sig_ms`, not at the entry, the last bin ends at the signal (a print at `sig_ms` itself is left out: nothing here may be known only at the signal). Known at
//!   the signal (class `signal`): the detail finer than a minute that a pre-signal feature needs (`F_PRE1S_OK` = every day of the hour was readable).
//! * `tk_t.bin` (`u32`), `xs_t.bin` (`u32`), `xs_p.bin` (`i64` price e8): the **fill index** — per row the distinct ms (offset from the entry) of every print after the entry (`tk`, the trigger lookup) and of the
//!   exit-side prints (first print of each ms: its price) up to the end of the span the producer reads (`ent + 25 h`); rows are concatenated, `rows.bin` has the offset and length of each. `fill_at` is
//!   `xcols::fire_fill` on the index: trigger = first print not earlier than the moment, order `latx` later, fill = first exit-side print not earlier than that.
//! * `rows.bin`: one 88-byte record per table row (`RowRec`), the keys, the flags and the offsets; `cube.json`: the meta and the list of arrays with dtype and shape (numpy: `np.memmap(file, dtype, 'r', shape=shape)`).
//! * `btc/btc_close.bin` (`i64` `[ndays, 1440]`), `btc/btc_have.bin` (`u8`), `btc/btc.json`: BTCUSDT minute closes of every day any table of the set needed, as one file (a process adds its days to it; one
//!   process at a time).
//!
//! All integers little-endian, every array a flat file with a fixed shape: numpy maps it, Rust can map it (the offsets are element offsets, every file starts on an element boundary). The default pass is unchanged:
//! nothing here runs without `--cube`, and the producer's `xcols.bin` is byte-equal with and without it (md5 gate on a stored table set).
//!
//! No look-ahead is decided here: the bins of the path are known only after the entry (class `entry` / `fire`), the pre bars before it (class `signal`, except the last bar of an `F_PRE_AFTER_SIG` row).

use super::table::Sig;
use super::xcols::{
    self, rows_key, BtcTab, Cfg, Scratch, SigIn, SigNotes, Span, CHECKED_AGAINST_ENGINE, SCAN_MS,
};
use crate::breakout::store::free_bytes;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[cfg(test)]
#[path = "cube_tests.rs"]
mod tests;

pub const FORMAT: &str = "xcube v1";
const MIN: i64 = 60_000;
const DAY: i64 = 86_400_000;
/// Width of a path bin.
pub const BIN_MS: i64 = 1000;
/// Bins of the 1-s path (24 h).
pub const N_BINS: usize = (SCAN_MS / BIN_MS) as usize;
/// Whole minutes before the entry minute.
pub const PRE_BARS: usize = 1439;
/// 1-s bins of the hour before the signal.
pub const PRE1S_BINS: usize = 3600;
pub const REC_BYTES: usize = 88;
/// Free space that must stay on the disk after a cube is written (the cube is refused when free < its size + this).
pub const RESERVE_BYTES: u64 = 10 << 30;
/// The fill index of one lot row, bytes: measured 2.6 MB a lot row on average and 3.6 MB on the busiest window of the u16 set (`tk_t` 4 B + `xs_t` 4 B + `xs_p` 8 B per print ms); the check takes 4 MB.
pub const INDEX_BYTES_PER_LOT: u64 = 4 << 20;

/// Bytes the cube of a table with `lots` lot rows takes: the planes of the path, the 1-min bars and the 1-s bins before the signal (36 bytes a bin; a row without a lot is a hole in a sparse file) plus the index estimate.
pub fn cube_bytes(lots: u64) -> u64 {
    lots * ((N_BINS + PRE_BARS + PRE1S_BINS) as u64 * 36 + INDEX_BYTES_PER_LOT)
}

/// Refuse a cube that leaves less than `reserve` (`RESERVE_BYTES`) free: `free` bytes on the disk, `need` = `cube_bytes`.
pub fn check_free(free: u64, need: u64, reserve: u64) -> Result<()> {
    if free < need.saturating_add(reserve) {
        bail!(
            "cube: {:.1} GB free, the cube needs about {:.1} GB and {:.0} GB must stay free: refused",
            free as f64 / 1e9,
            need as f64 / 1e9,
            reserve as f64 / 1e9
        );
    }
    Ok(())
}

/// The row has a lot 1 (a path); a row without one is all zero.
pub const F_LOT: u32 = 1;
/// Every day of the pre-bar range was readable in the tick store.
pub const F_PRE24_OK: u32 = 2;
/// The last pre bar ends after `sig_ms` (the entry minute starts after the signal).
pub const F_PRE_AFTER_SIG: u32 = 4;
/// The producer's own reference (the 15 minutes before the entry minute) was readable (`SigNotes::missing_days` false).
pub const F_REF_OK: u32 = 8;
/// Every day of the hour before the signal (the `pre1s_*` planes) was readable.
pub const F_PRE1S_OK: u32 = 16;

/// The packed record of one table row (`rows.bin`, 88 bytes, numpy dtype in `CubeMeta::rec_fields`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowRec {
    /// Epoch ms of the signal / of lot 1's entry; `e8` = the fill price of lot 1 (real price e8); `p0` = the producer's first print at or before the entry.
    pub sig_ms: i64,
    pub ent_ms: i64,
    pub e8: i64,
    pub p0: i64,
    /// Epoch ms where the last pre bar ends (the start of the entry minute).
    pub pre_end_ms: i64,
    /// Index into `CubeMeta::syms`.
    pub sym: u32,
    /// Bins of the path that hold data (< `N_BINS` only at the isolation line).
    pub n_bins: u32,
    pub flags: u32,
    pub tk_off: u64,
    pub tk_n: u64,
    pub xs_off: u64,
    pub xs_n: u64,
}

/// `(name, numpy dtype)` of the fields of a `RowRec`, in file order.
pub fn rec_fields() -> Vec<(String, String)> {
    let f = |n: &str, d: &str| (n.to_string(), d.to_string());
    vec![
        f("sig_ms", "<i8"),
        f("ent_ms", "<i8"),
        f("e8", "<i8"),
        f("p0", "<i8"),
        f("pre_end_ms", "<i8"),
        f("sym", "<u4"),
        f("n_bins", "<u4"),
        f("flags", "<u4"),
        f("rsv", "<u4"),
        f("tk_off", "<u8"),
        f("tk_n", "<u8"),
        f("xs_off", "<u8"),
        f("xs_n", "<u8"),
    ]
}

impl RowRec {
    fn put(&self, out: &mut Vec<u8>) {
        for v in [self.sig_ms, self.ent_ms, self.e8, self.p0, self.pre_end_ms] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in [self.sym, self.n_bins, self.flags, 0u32] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in [self.tk_off, self.tk_n, self.xs_off, self.xs_n] {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }

    pub fn from_bytes(b: &[u8]) -> RowRec {
        let i8_at = |o: usize| i64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]));
        let u4_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap_or([0; 4]));
        let u8_at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]));
        RowRec {
            sig_ms: i8_at(0),
            ent_ms: i8_at(8),
            e8: i8_at(16),
            p0: i8_at(24),
            pre_end_ms: i8_at(32),
            sym: u4_at(40),
            n_bins: u4_at(44),
            flags: u4_at(48),
            tk_off: u8_at(56),
            tk_n: u8_at(64),
            xs_off: u8_at(72),
            xs_n: u8_at(80),
        }
    }
}

/// One array of the cube: the file, the numpy dtype and the shape.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ArrSpec {
    pub name: String,
    pub file: String,
    pub dtype: String,
    pub shape: Vec<u64>,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CubeMeta {
    pub format: String,
    pub window: String,
    pub rows: usize,
    /// `xcols::rows_key` of the table: the cube, the table and its `xcols` are the same rows in the same order.
    pub rows_key: String,
    pub syms: Vec<String>,
    pub t0_epoch_ms: i64,
    pub latx_ms: i64,
    pub x_side: bool,
    pub horizon_ms: i64,
    pub bin_ms: i64,
    pub n_bins: usize,
    pub pre_bars: usize,
    pub pre_step_ms: i64,
    #[serde(default)]
    pub pre1s_bins: usize,
    pub scan_ms: i64,
    pub rec_bytes: usize,
    pub rec_fields: Vec<(String, String)>,
    pub arrays: Vec<ArrSpec>,
    /// Elements of `tk_t.bin` / `xs_t.bin` (= `xs_p.bin`).
    pub tk_len: u64,
    pub xs_len: u64,
    pub rows_with_lot: usize,
    pub build_s: f64,
    pub notes: Vec<String>,
}

fn arr(name: &str, dtype: &str, shape: &[u64], note: &str) -> ArrSpec {
    ArrSpec {
        name: name.to_string(),
        file: format!("{name}.bin"),
        dtype: dtype.to_string(),
        shape: shape.to_vec(),
        note: note.to_string(),
    }
}

fn arrays(rows: usize, tk_len: u64, xs_len: u64) -> Vec<ArrSpec> {
    let (r, nb, pb, sb) = (
        rows as u64,
        N_BINS as u64,
        PRE_BARS as u64,
        PRE1S_BINS as u64,
    );
    vec![
        arr("rows", "rec", &[r], "one RowRec per table row (rec_fields)"),
        arr("path_last", "<i8", &[r, nb], "1-s path: last print price e8 of the bin (the previous one when empty)"),
        arr("path_hi", "<i8", &[r, nb], "1-s path: highest print price e8 of the bin (= last when empty)"),
        arr("path_lo", "<i8", &[r, nb], "1-s path: lowest print price e8 of the bin (= last when empty)"),
        arr("path_sell", "<f4", &[r, nb], "1-s path: taker-sell notional (is_buyer_maker prints), f32 of the f64 sum"),
        arr("path_buy", "<f4", &[r, nb], "1-s path: taker-buy notional"),
        arr("path_cnt", "<u4", &[r, nb], "1-s path: prints"),
        arr("pre_h", "<i8", &[r, pb], "1-min bars before the entry minute: high"),
        arr("pre_l", "<i8", &[r, pb], "1-min bars: low"),
        arr("pre_c", "<i8", &[r, pb], "1-min bars: close (carried over an empty bar)"),
        arr("pre_sell", "<f4", &[r, pb], "1-min bars: taker-sell notional"),
        arr("pre_buy", "<f4", &[r, pb], "1-min bars: taker-buy notional"),
        arr("pre_cnt", "<u4", &[r, pb], "1-min bars: prints"),
        arr("pre1s_last", "<i8", &[r, sb], "1-s bins of the 60 min before sig_ms (anchored at the signal, the last bin ends at it): last print price e8 (carried over an empty bin)"),
        arr("pre1s_hi", "<i8", &[r, sb], "pre1s: highest print price e8"),
        arr("pre1s_lo", "<i8", &[r, sb], "pre1s: lowest print price e8"),
        arr("pre1s_sell", "<f4", &[r, sb], "pre1s: taker-sell notional"),
        arr("pre1s_buy", "<f4", &[r, sb], "pre1s: taker-buy notional"),
        arr("pre1s_cnt", "<u4", &[r, sb], "pre1s: prints"),
        arr("tk_t", "<u4", &[tk_len], "fill index: distinct ms offsets from the entry of the prints after it, rows concatenated (rows.tk_off, rows.tk_n)"),
        arr("xs_t", "<u4", &[xs_len], "fill index: ms offsets of the exit-side prints (the first print of each ms), rows concatenated (rows.xs_off, rows.xs_n)"),
        arr("xs_p", "<i8", &[xs_len], "fill index: price e8 of that exit-side print"),
    ]
}

// ───────────────────────────── positional file access ─────────────────────────────

#[cfg(unix)]
fn write_at(f: &File, buf: &[u8], off: u64) -> std::io::Result<()> {
    use std::os::unix::fs::FileExt;
    f.write_all_at(buf, off)
}

#[cfg(windows)]
fn write_at(f: &File, mut buf: &[u8], mut off: u64) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = f.seek_write(buf, off)?;
        buf = &buf[n..];
        off += n as u64;
    }
    Ok(())
}

#[cfg(unix)]
fn read_at(f: &File, buf: &mut [u8], off: u64) -> std::io::Result<()> {
    use std::os::unix::fs::FileExt;
    f.read_exact_at(buf, off)
}

#[cfg(windows)]
fn read_at(f: &File, mut buf: &mut [u8], mut off: u64) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = f.seek_read(buf, off)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        let rest = std::mem::take(&mut buf);
        buf = &mut rest[n..];
        off += n as u64;
    }
    Ok(())
}

fn le_i64(out: &mut Vec<u8>, xs: &[i64]) {
    out.clear();
    for x in xs {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

fn le_u32(out: &mut Vec<u8>, xs: &[u32]) {
    out.clear();
    for x in xs {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

fn le_f32(out: &mut Vec<u8>, xs: &[f32]) {
    out.clear();
    for x in xs {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

fn create_file(path: &Path, len: u64) -> Result<File> {
    let f = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .with_context(|| format!("cube: create {}", path.display()))?;
    f.set_len(len)?;
    Ok(f)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

// ───────────────────────────── the writer ─────────────────────────────

struct Planes {
    last: File,
    hi: File,
    lo: File,
    sell: File,
    buy: File,
    cnt: File,
    ph: File,
    pl: File,
    pc: File,
    psell: File,
    pbuy: File,
    pcnt: File,
    s_last: File,
    s_hi: File,
    s_lo: File,
    s_sell: File,
    s_buy: File,
    s_cnt: File,
    tk: File,
    xs_t: File,
    xs_p: File,
}

/// The buffers of one worker thread (reused from row to row).
#[derive(Default)]
pub struct CubeScratch {
    b: Vec<u8>,
    sell: Vec<f32>,
    buy: Vec<f32>,
    cnt: Vec<u32>,
    ph: Vec<i64>,
    pl: Vec<i64>,
    pc: Vec<i64>,
    tk: Vec<u32>,
    xs_t: Vec<u32>,
    xs_p: Vec<i64>,
}

/// Writes the cube of one table while the producer computes its rows (`xcols::build_with`): `row` from the worker threads in any order, `finish` once.
pub struct CubeWriter {
    root: PathBuf,
    dir: PathBuf,
    meta: CubeMeta,
    cfg: Cfg,
    f: Planes,
    tk_n: AtomicU64,
    xs_n: AtomicU64,
    recs: Mutex<Vec<RowRec>>,
    err: Mutex<Option<String>>,
    t_start: Instant,
    /// `P42_CUBE_VERIFY=1`: every row's 1-min bars and 1-s bins before the signal are compared with the producer's own `xcols::agg` on the same grid (exact), the run stops on a difference. Off by default (one more pass over the span).
    verify: bool,
    /// Rows whose bars passed that comparison (printed by `finish` when `verify` is on).
    verified: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl CubeWriter {
    /// Create `<root>/<window>/` (the files of the planes, sized and zero) for the rows `sigs`; `ins` = the producer's per-row inputs (`None` = no lot).
    /// Refused when the disk would keep less than `RESERVE_BYTES` free after the cube (`cube_bytes`).
    pub fn create(
        root: &Path,
        window: &str,
        syms: &[String],
        sigs: &[Sig],
        cfg: &Cfg,
        ins: &[Option<SigIn>],
    ) -> Result<CubeWriter> {
        Self::create_keeping(root, window, syms, sigs, cfg, ins, RESERVE_BYTES)
    }

    /// `create` with the free space to keep as a parameter (the unit tests write small cubes on a disk that may be nearly full).
    pub fn create_keeping(
        root: &Path,
        window: &str,
        syms: &[String],
        sigs: &[Sig],
        cfg: &Cfg,
        ins: &[Option<SigIn>],
        reserve: u64,
    ) -> Result<CubeWriter> {
        if window.is_empty()
            || !window
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
            || window.starts_with('.')
        {
            bail!(
                "cube: the window name {window:?} is not a directory name (letters, digits, `_-.`)"
            );
        }
        if sigs.len() != ins.len() {
            bail!(
                "cube: {} rows but {} producer inputs",
                sigs.len(),
                ins.len()
            );
        }
        let dir = root.join(window);
        fs::create_dir_all(&dir)?;
        if let Some(free) = free_bytes(&dir) {
            check_free(
                free,
                cube_bytes(ins.iter().flatten().count() as u64),
                reserve,
            )?;
        }
        let _ = fs::remove_file(dir.join("cube.json")); // a half-written cube must not be read
        let rows = sigs.len();
        let (r, nb, pb, sb) = (
            rows as u64,
            N_BINS as u64,
            PRE_BARS as u64,
            PRE1S_BINS as u64,
        );
        let mk =
            |n: &str, w: u64, cols: u64| create_file(&dir.join(format!("{n}.bin")), r * cols * w);
        let f = Planes {
            last: mk("path_last", 8, nb)?,
            hi: mk("path_hi", 8, nb)?,
            lo: mk("path_lo", 8, nb)?,
            sell: mk("path_sell", 4, nb)?,
            buy: mk("path_buy", 4, nb)?,
            cnt: mk("path_cnt", 4, nb)?,
            ph: mk("pre_h", 8, pb)?,
            pl: mk("pre_l", 8, pb)?,
            pc: mk("pre_c", 8, pb)?,
            psell: mk("pre_sell", 4, pb)?,
            pbuy: mk("pre_buy", 4, pb)?,
            pcnt: mk("pre_cnt", 4, pb)?,
            s_last: mk("pre1s_last", 8, sb)?,
            s_hi: mk("pre1s_hi", 8, sb)?,
            s_lo: mk("pre1s_lo", 8, sb)?,
            s_sell: mk("pre1s_sell", 4, sb)?,
            s_buy: mk("pre1s_buy", 4, sb)?,
            s_cnt: mk("pre1s_cnt", 4, sb)?,
            tk: create_file(&dir.join("tk_t.bin"), 0)?,
            xs_t: create_file(&dir.join("xs_t.bin"), 0)?,
            xs_p: create_file(&dir.join("xs_p.bin"), 0)?,
        };
        let recs: Vec<RowRec> = sigs
            .iter()
            .zip(ins)
            .map(|(s, si)| RowRec {
                sig_ms: si.map_or(cfg.t0 + s.sig_ms, |x| x.sig),
                ent_ms: si.map_or(0, |x| x.ent),
                sym: u32::from(s.sym),
                ..RowRec::default()
            })
            .collect();
        let meta = CubeMeta {
            format: FORMAT.into(),
            window: window.to_string(),
            rows,
            rows_key: rows_key(sigs, syms),
            syms: syms.to_vec(),
            t0_epoch_ms: cfg.t0,
            latx_ms: cfg.latx,
            x_side: cfg.x_side,
            horizon_ms: cfg.horizon_ms,
            bin_ms: BIN_MS,
            n_bins: N_BINS,
            pre_bars: PRE_BARS,
            pre_step_ms: MIN,
            pre1s_bins: PRE1S_BINS,
            scan_ms: SCAN_MS,
            rec_bytes: REC_BYTES,
            rec_fields: rec_fields(),
            ..CubeMeta::default()
        };
        Ok(CubeWriter {
            root: root.to_path_buf(),
            dir,
            meta,
            cfg: *cfg,
            f,
            tk_n: AtomicU64::new(0),
            xs_n: AtomicU64::new(0),
            recs: Mutex::new(recs),
            err: Mutex::new(None),
            t_start: Instant::now(),
            verify: std::env::var_os("P42_CUBE_VERIFY").is_some_and(|v| v != "0"),
            verified: AtomicU64::new(0),
        })
    }

    /// The cube of row `i` after `xcols::compute` ran on `sp` with the scratch `sc` (its path is this signal's). A failure is kept and returned by `finish`.
    pub fn row(
        &self,
        cs: &mut CubeScratch,
        i: usize,
        sp: &Span,
        si: &SigIn,
        sc: &Scratch,
        notes: &SigNotes,
    ) {
        if let Err(e) = self.row_inner(cs, i, sp, si, sc, notes) {
            let mut g = lock(&self.err);
            if g.is_none() {
                *g = Some(format!("row {i}: {e:#}"));
            }
        }
    }

    fn row_inner(
        &self,
        cs: &mut CubeScratch,
        i: usize,
        sp: &Span,
        si: &SigIn,
        sc: &Scratch,
        notes: &SigNotes,
    ) -> Result<()> {
        let (last, hi, lo, c0) = sc.path();
        let n = last.len();
        if n > N_BINS || hi.len() != n || lo.len() != n || c0.len() != n + 1 {
            bail!(
                "the path of the scratch has {n} bins, {} / {} / {} entries",
                hi.len(),
                lo.len(),
                c0.len()
            );
        }
        let ent = si.ent;
        let t = &sp.t;
        let ie = t.partition_point(|&x| x <= ent);
        // the flows and the count of the path, the same bins as `build_path`
        cs.sell.clear();
        cs.buy.clear();
        cs.cnt.clear();
        let (mut j, mut acc) = (ie, 0.0f64);
        for k in 0..n {
            let end = ent + 1 + (k as i64 + 1) * BIN_MS;
            let s = j;
            while j < t.len() && t[j] < end {
                j += 1;
            }
            let (mut sv, mut bv) = (0.0f64, 0.0f64);
            for q in s..j {
                if sp.bm[q] {
                    sv += sp.v[q];
                } else {
                    bv += sp.v[q];
                }
            }
            let s32 = sv as f32;
            acc += f64::from(s32);
            if acc.to_bits() != c0[k + 1].to_bits() {
                bail!(
                    "bin {k}: the taker-sell flow of the cube is not the producer's (build_path)"
                );
            }
            cs.sell.push(s32);
            cs.buy.push(bv as f32);
            cs.cnt.push((j - s) as u32);
        }
        let rb = (i * N_BINS) as u64;
        let put = |f: &File, w: u64, b: &[u8]| write_at(f, b, rb * w);
        le_i64(&mut cs.b, last);
        put(&self.f.last, 8, &cs.b)?;
        le_i64(&mut cs.b, hi);
        put(&self.f.hi, 8, &cs.b)?;
        le_i64(&mut cs.b, lo);
        put(&self.f.lo, 8, &cs.b)?;
        le_f32(&mut cs.b, &cs.sell);
        put(&self.f.sell, 4, &cs.b)?;
        le_f32(&mut cs.b, &cs.buy);
        put(&self.f.buy, 4, &cs.b)?;
        le_u32(&mut cs.b, &cs.cnt);
        put(&self.f.cnt, 4, &cs.b)?;
        // the 1-min bars before the entry minute
        let m_ent = ent.div_euclid(MIN);
        let start = (m_ent - PRE_BARS as i64) * MIN;
        let carry = carry_before(sp, start, si.e8);
        bars(sp, start, MIN, PRE_BARS, carry, cs);
        if self.verify {
            verify_bars("1-min bars", sp, (start, MIN, PRE_BARS, carry), cs)?;
        }
        let pb = (i * PRE_BARS) as u64;
        le_i64(&mut cs.b, &cs.ph);
        write_at(&self.f.ph, &cs.b, pb * 8)?;
        le_i64(&mut cs.b, &cs.pl);
        write_at(&self.f.pl, &cs.b, pb * 8)?;
        le_i64(&mut cs.b, &cs.pc);
        write_at(&self.f.pc, &cs.b, pb * 8)?;
        le_f32(&mut cs.b, &cs.sell);
        write_at(&self.f.psell, &cs.b, pb * 4)?;
        le_f32(&mut cs.b, &cs.buy);
        write_at(&self.f.pbuy, &cs.b, pb * 4)?;
        le_u32(&mut cs.b, &cs.cnt);
        write_at(&self.f.pcnt, &cs.b, pb * 4)?;
        // the 1-s bins of the hour before the signal (anchored at sig_ms)
        let s1 = si.sig - PRE1S_BINS as i64 * BIN_MS;
        let carry = carry_before(sp, s1, si.e8);
        bars(sp, s1, BIN_MS, PRE1S_BINS, carry, cs);
        if self.verify {
            verify_bars("1-s bins", sp, (s1, BIN_MS, PRE1S_BINS, carry), cs)?;
            self.verified.fetch_add(1, Ordering::Relaxed);
        }
        let sb = (i * PRE1S_BINS) as u64;
        le_i64(&mut cs.b, &cs.pc);
        write_at(&self.f.s_last, &cs.b, sb * 8)?;
        le_i64(&mut cs.b, &cs.ph);
        write_at(&self.f.s_hi, &cs.b, sb * 8)?;
        le_i64(&mut cs.b, &cs.pl);
        write_at(&self.f.s_lo, &cs.b, sb * 8)?;
        le_f32(&mut cs.b, &cs.sell);
        write_at(&self.f.s_sell, &cs.b, sb * 4)?;
        le_f32(&mut cs.b, &cs.buy);
        write_at(&self.f.s_buy, &cs.b, sb * 4)?;
        le_u32(&mut cs.b, &cs.cnt);
        write_at(&self.f.s_cnt, &cs.b, sb * 4)?;
        // the fill index
        cs.tk.clear();
        cs.xs_t.clear();
        cs.xs_p.clear();
        for (q, &tq) in t.iter().enumerate().skip(ie) {
            let d = (tq - ent) as u32;
            if cs.tk.last() != Some(&d) {
                cs.tk.push(d);
            }
            if (!self.cfg.x_side || !sp.bm[q]) && cs.xs_t.last() != Some(&d) {
                cs.xs_t.push(d);
                cs.xs_p.push(sp.p[q]);
            }
        }
        let tk_off = self.tk_n.fetch_add(cs.tk.len() as u64, Ordering::Relaxed);
        let xs_off = self.xs_n.fetch_add(cs.xs_t.len() as u64, Ordering::Relaxed);
        le_u32(&mut cs.b, &cs.tk);
        write_at(&self.f.tk, &cs.b, tk_off * 4)?;
        le_u32(&mut cs.b, &cs.xs_t);
        write_at(&self.f.xs_t, &cs.b, xs_off * 4)?;
        le_i64(&mut cs.b, &cs.xs_p);
        write_at(&self.f.xs_p, &cs.b, xs_off * 8)?;
        // the record
        let p0 = if ie > 0 {
            sp.p[ie - 1]
        } else if ie < t.len() {
            sp.p[ie]
        } else {
            si.e8
        };
        let pre_end = m_ent * MIN;
        let mut flags = F_LOT;
        if (start.div_euclid(DAY)..=(ent - 1).div_euclid(DAY))
            .all(|d| sp.ok.iter().any(|&(x, g)| x == d && g))
        {
            flags |= F_PRE24_OK;
        }
        if (s1.div_euclid(DAY)..=(si.sig - 1).div_euclid(DAY))
            .all(|d| sp.ok.iter().any(|&(x, g)| x == d && g))
        {
            flags |= F_PRE1S_OK;
        }
        if pre_end > si.sig {
            flags |= F_PRE_AFTER_SIG;
        }
        if !notes.missing_days {
            flags |= F_REF_OK;
        }
        let mut g = lock(&self.recs);
        let r = &mut g[i];
        r.sig_ms = si.sig;
        r.ent_ms = ent;
        r.e8 = si.e8;
        r.p0 = p0;
        r.pre_end_ms = pre_end;
        r.n_bins = n as u32;
        r.flags = flags;
        r.tk_off = tk_off;
        r.tk_n = cs.tk.len() as u64;
        r.xs_off = xs_off;
        r.xs_n = cs.xs_t.len() as u64;
        Ok(())
    }

    /// Write `rows.bin` and `cube.json` (last: a directory without it is not a cube) and add the BTC minute closes of the table to `<root>/btc/`. Returns a one-line summary.
    pub fn finish(self, btc: &BtcTab) -> Result<String> {
        if let Some(e) = lock(&self.err).take() {
            bail!("cube: {e}");
        }
        let recs = std::mem::take(&mut *lock(&self.recs));
        let mut b = Vec::with_capacity(recs.len() * REC_BYTES);
        for r in &recs {
            r.put(&mut b);
        }
        write_atomic(&self.dir.join("rows.bin"), &b)?;
        let mut meta = self.meta;
        meta.tk_len = self.tk_n.load(Ordering::Relaxed);
        meta.xs_len = self.xs_n.load(Ordering::Relaxed);
        meta.rows_with_lot = recs.iter().filter(|r| r.flags & F_LOT != 0).count();
        meta.arrays = arrays(meta.rows, meta.tk_len, meta.xs_len);
        meta.build_s = self.t_start.elapsed().as_secs_f64();
        meta.notes = vec![
            "prices are the real prices e8 (the producer's frame for a short is the negated price); times are epoch ms".into(),
            "a bin or a bar of a row without a lot, or after the end of the path, is zero".into(),
            "pre bar k covers [pre_end_ms - (1439 - k) * 60000, + 60000); the last bar of a row with F_PRE_AFTER_SIG ends after sig_ms".into(),
            "fill_at: trigger = first print (distinct ms in tk_t) not earlier than the moment, fill = first exit-side print (xs_t) at or after trigger + latx_ms, within horizon_ms".into(),
        ];
        write_atomic(
            &self.dir.join("cube.json"),
            &serde_json::to_vec_pretty(&meta)?,
        )?;
        let (added, conflicts) = merge_btc(&self.root, &btc.days)?;
        let verified = if self.verify {
            format!(
                " verified against agg {} rows (1-min bars and 1-s bins, exact)",
                self.verified.load(Ordering::Relaxed)
            )
        } else {
            String::new()
        };
        Ok(format!(
            "cube {} rows {} (lots {}) tk {} xs {} btc days +{added} (conflicts {conflicts}){verified} wall {:.2}s",
            self.dir.display(),
            meta.rows,
            meta.rows_with_lot,
            meta.tk_len,
            meta.xs_len,
            meta.build_s
        ))
    }
}

/// The price a bar range starting at `start` carries into its first empty bar: the last print before `start` in the span, else the first print of the span, else the fill price (`SigCtx::carry_of`).
fn carry_before(sp: &Span, start: i64, e8: i64) -> i64 {
    let i0 = sp.t.partition_point(|&x| x < start);
    if i0 > 0 {
        sp.p[i0 - 1]
    } else if let Some(&p) = sp.p.first() {
        p
    } else {
        e8
    }
}

/// The bars just computed (`cs`: high, low, close, taker-sell flow) against the producer's own `xcols::agg` on the same grid `(start, step, nb, carry)`: exact, an error on the first difference.
fn verify_bars(
    what: &str,
    sp: &Span,
    grid: (i64, i64, usize, i64),
    cs: &CubeScratch,
) -> Result<()> {
    let (start, step, nb, carry) = grid;
    let (h, l, c, sv) = xcols::agg_planes(sp, start, step, nb, carry);
    let same = h == cs.ph
        && l == cs.pl
        && c == cs.pc
        && sv.len() == cs.sell.len()
        && sv
            .iter()
            .zip(&cs.sell)
            .all(|(&a, &b)| a.to_bits() == f64::from(b).to_bits());
    if !same {
        bail!("{what} from {start}: the bars of the cube are not the producer's `agg` bars");
    }
    Ok(())
}

/// Bars `[start + k·step, start + (k+1)·step)`, k < nb: high, low, close (an empty bar carries the last close, `carry0` before any), taker-sell / taker-buy notional (`f32` of the f64 sums), prints.
fn bars(sp: &Span, start: i64, step: i64, nb: usize, carry0: i64, o: &mut CubeScratch) {
    o.ph.clear();
    o.pl.clear();
    o.pc.clear();
    o.sell.clear();
    o.buy.clear();
    o.cnt.clear();
    let n = sp.t.len();
    let mut j = sp.t.partition_point(|&t| t < start);
    let mut carry = carry0;
    for k in 0..nb {
        let end = start + (k as i64 + 1) * step;
        let s = j;
        while j < n && sp.t[j] < end {
            j += 1;
        }
        if j > s {
            let (mut h, mut l, mut sv, mut bv) = (i64::MIN, i64::MAX, 0.0f64, 0.0f64);
            for q in s..j {
                let p = sp.p[q];
                h = h.max(p);
                l = l.min(p);
                if sp.bm[q] {
                    sv += sp.v[q];
                } else {
                    bv += sp.v[q];
                }
            }
            carry = sp.p[j - 1];
            o.ph.push(h);
            o.pl.push(l);
            o.pc.push(carry);
            o.sell.push(sv as f32);
            o.buy.push(bv as f32);
        } else {
            o.ph.push(carry);
            o.pl.push(carry);
            o.pc.push(carry);
            o.sell.push(0.0);
            o.buy.push(0.0);
        }
        o.cnt.push((j - s) as u32);
    }
}

// ───────────────────────────── BTC minute closes of all days: one file ─────────────────────────────

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BtcMeta {
    pub format: String,
    /// Epoch day of row 0; `btc_close.bin` is `[ndays, 1440]` `i64`, `btc_have.bin` `[ndays]` `u8` (1 = the day was decoded).
    pub day0: i64,
    pub ndays: usize,
    pub days_have: usize,
    pub conflicts: usize,
}

/// Add `days` (epoch day → 1440 minute closes) to `<root>/btc/`; a day already there with other closes is a conflict (the first stays, counted). Returns (days added, conflicts of this call).
pub fn merge_btc(root: &Path, days: &HashMap<i64, Vec<i64>>) -> Result<(usize, usize)> {
    let dir = root.join("btc");
    fs::create_dir_all(&dir)?;
    let mut have: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut conflicts_before = 0usize;
    if let Ok(txt) = fs::read(dir.join("btc.json")) {
        let m: BtcMeta = serde_json::from_slice(&txt).context("cube: btc.json")?;
        conflicts_before = m.conflicts;
        let cl = fs::read(dir.join("btc_close.bin"))?;
        let hv = fs::read(dir.join("btc_have.bin"))?;
        if cl.len() != m.ndays * 1440 * 8 || hv.len() != m.ndays {
            bail!("cube: btc files do not match btc.json");
        }
        for d in 0..m.ndays {
            if hv[d] != 0 {
                let v: Vec<i64> = cl[d * 1440 * 8..(d + 1) * 1440 * 8]
                    .chunks_exact(8)
                    .map(|c| i64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
                    .collect();
                have.insert(m.day0 + d as i64, v);
            }
        }
    }
    let (mut added, mut conflicts) = (0usize, 0usize);
    for (&d, v) in days {
        if v.len() != 1440 {
            bail!("cube: BTC day {d} has {} closes", v.len());
        }
        match have.get(&d) {
            Some(old) if old == v => {}
            Some(_) => conflicts += 1,
            None => {
                have.insert(d, v.clone());
                added += 1;
            }
        }
    }
    let (Some(&lo), Some(&hi)) = (have.keys().min(), have.keys().max()) else {
        return Ok((0, 0));
    };
    let nd = (hi - lo + 1) as usize;
    let mut cl = vec![0u8; nd * 1440 * 8];
    let mut hv = vec![0u8; nd];
    for (&d, v) in &have {
        let r = (d - lo) as usize;
        hv[r] = 1;
        for (k, x) in v.iter().enumerate() {
            cl[(r * 1440 + k) * 8..(r * 1440 + k + 1) * 8].copy_from_slice(&x.to_le_bytes());
        }
    }
    write_atomic(&dir.join("btc_close.bin"), &cl)?;
    write_atomic(&dir.join("btc_have.bin"), &hv)?;
    let m = BtcMeta {
        format: FORMAT.into(),
        day0: lo,
        ndays: nd,
        days_have: have.len(),
        conflicts: conflicts_before + conflicts,
    };
    write_atomic(&dir.join("btc.json"), &serde_json::to_vec_pretty(&m)?)?;
    Ok((added, conflicts))
}

// ───────────────────────────── the reader and the fill ─────────────────────────────

/// The fill index of one row.
#[derive(Default)]
pub struct RowIndex {
    pub tk: Vec<u32>,
    pub xs_t: Vec<u32>,
    pub xs_p: Vec<i64>,
}

/// `xcols::fire_fill` on the index: the moment `f` (epoch ms) of the row entered at `ent` → `(fill epoch ms, price e8)`, `None` = no fill (no print after the moment, no exit-side print at or after
/// the order, or beyond `ent + horizon`). Trigger = the first print not earlier than `f` (and after the entry); the order arrives `latx` later; the fill = the first exit-side print not earlier than that.
pub fn fill_at(ix: &RowIndex, ent: i64, f: i64, latx: i64, horizon: i64) -> Option<(i64, i64)> {
    let rf = f - ent;
    let jt = ix.tk.partition_point(|&d| i64::from(d) < rf);
    let tt = i64::from(*ix.tk.get(jt)?);
    let want = tt + latx;
    let j = ix.xs_t.partition_point(|&d| i64::from(d) < want);
    let d = i64::from(*ix.xs_t.get(j)?);
    if d > horizon {
        return None;
    }
    Some((ent + d, *ix.xs_p.get(j)?))
}

pub struct CubeReader {
    pub meta: CubeMeta,
    pub recs: Vec<RowRec>,
    tk: File,
    xs_t: File,
    xs_p: File,
}

impl CubeReader {
    pub fn open(dir: &Path) -> Result<CubeReader> {
        let meta: CubeMeta = serde_json::from_slice(
            &fs::read(dir.join("cube.json"))
                .with_context(|| format!("{}: no cube.json", dir.display()))?,
        )?;
        if meta.format != FORMAT {
            bail!(
                "{}: format {:?}, expected {FORMAT}",
                dir.display(),
                meta.format
            );
        }
        let b = fs::read(dir.join("rows.bin"))?;
        if b.len() != meta.rows * REC_BYTES {
            bail!(
                "{}: rows.bin has {} bytes, {} rows of {REC_BYTES} expected",
                dir.display(),
                b.len(),
                meta.rows
            );
        }
        let recs = b.chunks_exact(REC_BYTES).map(RowRec::from_bytes).collect();
        let op =
            |n: &str| File::open(dir.join(n)).with_context(|| format!("{}: {n}", dir.display()));
        Ok(CubeReader {
            meta,
            recs,
            tk: op("tk_t.bin")?,
            xs_t: op("xs_t.bin")?,
            xs_p: op("xs_p.bin")?,
        })
    }

    /// The fill index of row `i` into `ix` (positional reads: nothing else of the cube is touched).
    pub fn row_index(&self, i: usize, ix: &mut RowIndex) -> Result<()> {
        let r = self.recs.get(i).context("cube: row out of range")?;
        let rd = |f: &File, off: u64, n: u64, w: u64| -> Result<Vec<u8>> {
            let mut b = vec![0u8; (n * w) as usize];
            read_at(f, &mut b, off * w)?;
            Ok(b)
        };
        ix.tk = rd(&self.tk, r.tk_off, r.tk_n, 4)?
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap_or([0; 4])))
            .collect();
        ix.xs_t = rd(&self.xs_t, r.xs_off, r.xs_n, 4)?
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap_or([0; 4])))
            .collect();
        ix.xs_p = rd(&self.xs_p, r.xs_off, r.xs_n, 8)?
            .chunks_exact(8)
            .map(|c| i64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
            .collect();
        Ok(())
    }
}

/// What `check_fills` found.
#[derive(Debug, Default)]
pub struct CheckReport {
    pub rows: usize,
    pub rows_with_lot: usize,
    pub columns: usize,
    /// Fires compared (a fire column row whose moment is not `NEVER`).
    pub fires: usize,
    pub fires_with_fill: usize,
    pub mismatches: usize,
    pub first: Vec<String>,
}

/// The proof of the fill index: for the 14 fire columns compared with the engine (`CHECKED_AGAINST_ENGINE`) and every row, the fill of the stored fire moment from the cube equals the stored one (`fire_fill` on
/// the ticks, written by the producer). The table directory `dir` holds `xtable.*` and `xcols.*`, the cube `<root>/<window>/`.
pub fn check_fills(dir: &Path, root: &Path) -> Result<CheckReport> {
    let tb = super::table::Table::read(dir)?;
    let x = xcols::Xcols::read(dir)?;
    let cr = CubeReader::open(&root.join(&tb.meta.window))?;
    let key = rows_key(&tb.sigs, &tb.meta.syms);
    if cr.meta.rows_key != key || x.meta.rows_key != key || cr.meta.rows != tb.sigs.len() {
        bail!(
            "cube check {}: the rows differ (table {key}, xcols {}, cube {})",
            dir.display(),
            x.meta.rows_key,
            cr.meta.rows_key
        );
    }
    let t0 = cr.meta.t0_epoch_ms;
    let cols: Vec<_> = CHECKED_AGAINST_ENGINE
        .iter()
        .map(|n| {
            x.fire(n)
                .with_context(|| format!("cube check: no fire column {n}"))
        })
        .collect::<Result<_>>()?;
    let mut rep = CheckReport {
        rows: cr.recs.len(),
        columns: cols.len(),
        ..CheckReport::default()
    };
    let mut ix = RowIndex::default();
    for (i, r) in cr.recs.iter().enumerate() {
        if r.flags & F_LOT == 0 {
            continue;
        }
        rep.rows_with_lot += 1;
        cr.row_index(i, &mut ix)?;
        for (c, fc) in cols.iter().enumerate() {
            if fc.ms[i] == i64::MAX {
                continue;
            }
            rep.fires += 1;
            let want = (fc.fill_ms[i] != i64::MAX).then(|| (t0 + fc.fill_ms[i], -fc.fill_p[i]));
            if want.is_some() {
                rep.fires_with_fill += 1;
            }
            let got = fill_at(
                &ix,
                r.ent_ms,
                t0 + fc.ms[i],
                cr.meta.latx_ms,
                cr.meta.horizon_ms,
            );
            if got != want {
                rep.mismatches += 1;
                if rep.first.len() < 5 {
                    rep.first.push(format!(
                        "row {i} {} fire {} ms {}: cube {got:?}, producer {want:?}",
                        CHECKED_AGAINST_ENGINE[c],
                        t0 + fc.ms[i],
                        fc.ms[i]
                    ));
                }
            }
        }
    }
    Ok(rep)
}
