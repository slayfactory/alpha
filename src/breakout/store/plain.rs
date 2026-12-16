//! TK-1115 (plain tick cache): the decoded engine columns of a coin-day, kept once as a plain little-endian file and read whole into the converting loop (no unpacking).
//!
//! Why: a `.tk` day is zstd over varint deltas, so every run pays 39–57 ns a tick to unpack it (zstd + two varints a tick) against 2.0–2.2 ns for a
//! plain pass over numbers, and a whole day is unpacked to read one print. The cache keeps what the engine path (`TickStore::read`: price, time,
//! `bm`, the load counters; no quantity) gets out of the `.tk` once per touched coin-day, never for the whole store (the whole store plain is 362 GB).
//!
//! Measured (TK-1115, `kb/task/TK-1115/plain-tick-cache.md`): a plain day read costs 10–18 ns a tick of thread CPU on the loaded srv (3.5–4.5 ns the floor of an allocation + copy of the same
//! 16-byte ticks), the `.tk` unpack 33–48 ns: the cost left is the copy of the file into a fresh `Vec<Tick>`, which a view of the file would remove (the engine takes `Arc<Vec<Tick>>`).
//!
//! Switch (off by default, the result does not depend on it): `P42_PLAIN=<dir>` turns it on; `P42_PLAIN_CAP_GB=<n>` caps the directory (default 25),
//! `P42_PLAIN_MIN_FREE_GB=<n>` stops writing when the free space of the disk is below it (default 10). Reading goes on after a stop.
//!
//! File `<dir>/<store tag>/<COIN>/<COIN>-<date>.px`, the tag being the path of the `.tk` store the days come from (a coin-day of two stores may differ: the
//! zip it came from is another download, so each store has its own subdirectory and the stores do not refuse each other's files) (little endian): a header of `HEAD` bytes = twelve 8-byte words, then the price column (`i64` ×1e8, `n` values),
//! then the time column (`u32`: ms from midnight of the file's date in the low 31 bits, `is_buyer_maker` in bit 31, `n` values).
//!
//! | word | content |
//! |---|---|
//! | 0 | magic `PX42`, `PLAIN_VERSION` |
//! | 1 | `STORE_VERSION`, `n` |
//! | 2–4 | size, mtime seconds, mtime nanoseconds of the `.tk` file the columns were decoded from |
//! | 5–7 | the same of the source zip (what the `.tk` header itself was checked against) |
//! | 8–11 | load counters of the day: rows, unsorted files, rows out of the day, bad rows |
//!
//! The key is words 0–7. A file whose key differs from the `.tk` and zip on disk now is refused (counted as stale), the day is decoded from the `.tk`
//! and the plain file is rewritten. The zip is in the key because the `.tk` is stale as soon as the zip changes, and the plain file must be refused
//! in the same moment, not when the `.tk` has been rewritten. The write goes to a temporary file and `rename` (a reader sees a whole file or none),
//! so a file being read is never changed in place. There is no checksum: a flipped bit inside the columns of a whole, key-correct file is not detected
//! (the range of the time column is checked; the length and the key are exact).

use super::{free_bytes, SrcMeta, DAY_MS, DF_EVERY, STORE_VERSION};
use crate::breakout::tick::{LoadStat, Tick};
use std::cell::RefCell;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const MAGIC: [u8; 4] = *b"PX42";
/// Bump when the layout of the file changes.
pub const PLAIN_VERSION: u32 = 1;
const WORDS: usize = 12;
const HEAD: usize = WORDS * 8;
const BM_BIT: u32 = 1 << 31;
const DEFAULT_CAP_GB: u64 = 25;
const DEFAULT_MIN_FREE_GB: u64 = 10;

/// Where the plain cache lives and how far it may grow.
#[derive(Debug, Clone)]
pub struct PlainOpts {
    pub dir: PathBuf,
    pub cap_gb: u64,
    pub min_free_gb: u64,
}

impl PlainOpts {
    /// From `P42_PLAIN`, `P42_PLAIN_CAP_GB`, `P42_PLAIN_MIN_FREE_GB`; `None` — off (not set, empty or `0`).
    pub fn from_env() -> Option<PlainOpts> {
        PlainOpts::parse(|k| std::env::var(k).ok())
    }

    pub fn parse(get: impl Fn(&str) -> Option<String>) -> Option<PlainOpts> {
        let dir = get("P42_PLAIN").filter(|v| !v.is_empty() && v != "0")?;
        let gb = |k: &str, d: u64| get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
        Some(PlainOpts {
            dir: PathBuf::from(dir),
            cap_gb: gb("P42_PLAIN_CAP_GB", DEFAULT_CAP_GB),
            min_free_gb: gb("P42_PLAIN_MIN_FREE_GB", DEFAULT_MIN_FREE_GB),
        })
    }
}

/// Counters of the plain cache (days, not ticks).
#[derive(Debug, Default, Clone, Copy)]
pub struct PlainCounters {
    pub hit: u64,
    pub stale: u64,
    pub bad: u64,
    pub written: u64,
    pub skipped: u64,
    pub write_err: u64,
    pub used_bytes: u64,
    pub hit_ticks: u64,
    /// Wall and thread CPU time of the hits (open, read, convert) and of the writes (encode, write, rename), ns.
    pub hit_ns: u64,
    pub hit_cpu_ns: u64,
    pub write_ns: u64,
    pub write_cpu_ns: u64,
}

/// CPU time of the calling thread, ns (0 where the clock is not available): the same measure as `xgrid::eval::thread_cpu_ns`, which the store cannot reach.
pub(super) fn thread_cpu_ns() -> u64 {
    #[cfg(unix)]
    {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` is a valid out-pointer for the duration of the call.
        if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) } == 0 {
            return ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64;
        }
    }
    0
}

/// What a look at one plain file found.
pub(super) enum Probe {
    Hit(Vec<Tick>, LoadStat),
    Absent,
    Stale,
    Bad,
}

pub(super) struct PlainCache {
    dir: PathBuf,
    cap_bytes: u64,
    min_free_bytes: u64,
    used: AtomicU64,
    read_only: AtomicBool,
    attempts: AtomicU64,
    hit: AtomicU64,
    stale: AtomicU64,
    bad: AtomicU64,
    written: AtomicU64,
    skipped: AtomicU64,
    write_err: AtomicU64,
    hit_ticks: AtomicU64,
    hit_ns: AtomicU64,
    hit_cpu_ns: AtomicU64,
    write_ns: AtomicU64,
    write_cpu_ns: AtomicU64,
}

/// The scratch buffer of a thread keeps at most this much between two days (the biggest days are tens of MB; eight threads must not hold them all).
const SCRATCH_KEEP: usize = 32 << 20;

thread_local! {
    static SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// The file of `len` bytes read whole into the thread's scratch buffer and handed to `run`; `None` — the file is not `len` bytes long (replaced or cut).
fn with_file_bytes<R>(f: &fs::File, len: usize, run: impl FnOnce(&[u8]) -> R) -> Option<R> {
    SCRATCH.with(|c| {
        let mut own = Vec::new();
        let mut guard = c.try_borrow_mut().ok();
        let buf = guard.as_deref_mut().unwrap_or(&mut own);
        buf.clear();
        buf.reserve(len);
        let ok = f.take(len as u64).read_to_end(buf).is_ok() && buf.len() == len;
        let r = ok.then(|| run(buf));
        if buf.capacity() > SCRATCH_KEEP {
            *buf = Vec::new();
        }
        r
    })
}

fn key_words(tk: &SrcMeta, zip: &SrcMeta) -> [u64; 6] {
    [
        tk.size,
        tk.mtime_s as u64,
        u64::from(tk.mtime_ns),
        zip.size,
        zip.mtime_s as u64,
        u64::from(zip.mtime_ns),
    ]
}

/// The columns of a day as a file image; `None` — more rows than `u32` or a time outside the day (the codec's own limits).
pub(super) fn encode(tk: &SrcMeta, zip: &SrcMeta, t: &[Tick], st: &LoadStat) -> Option<Vec<u8>> {
    let n = u32::try_from(t.len()).ok()?;
    let k = key_words(tk, zip);
    let head: [u64; WORDS] = [
        u64::from(u32::from_le_bytes(MAGIC)) | u64::from(PLAIN_VERSION) << 32,
        u64::from(STORE_VERSION) | u64::from(n) << 32,
        k[0],
        k[1],
        k[2],
        k[3],
        k[4],
        k[5],
        st.rows,
        st.unsorted_files,
        st.out_of_day,
        st.bad_rows,
    ];
    let mut out = Vec::with_capacity(HEAD + t.len() * 12);
    for w in head {
        out.extend_from_slice(&w.to_le_bytes());
    }
    for x in t {
        let px = x.px;
        out.extend_from_slice(&px.to_le_bytes());
    }
    for x in t {
        if i64::from(x.off()) >= DAY_MS {
            return None;
        }
        out.extend_from_slice(&(x.off() | if x.bm() { BM_BIT } else { 0 }).to_le_bytes());
    }
    Some(out)
}

/// A file image → the day. `Stale` — another key or version, `Bad` — the length or a time does not fit.
pub(super) fn decode(b: &[u8], tk: &SrcMeta, zip: &SrcMeta) -> Probe {
    if b.len() < HEAD || b[..4] != MAGIC {
        return Probe::Bad;
    }
    let (words, _) = b.as_chunks::<8>();
    let w = |i: usize| u64::from_le_bytes(words[i]);
    let low = |x: u64| x & 0xffff_ffff;
    if low(w(0) >> 32) != u64::from(PLAIN_VERSION) || low(w(1)) != u64::from(STORE_VERSION) {
        return Probe::Stale;
    }
    if (2..8).map(w).ne(key_words(tk, zip)) {
        return Probe::Stale;
    }
    let n = (w(1) >> 32) as usize;
    if b.len() != HEAD + n * 12 {
        return Probe::Bad;
    }
    let (px, _) = b[HEAD..HEAD + n * 8].as_chunks::<8>();
    let (ob, _) = b[HEAD + n * 8..].as_chunks::<4>();
    let mut v: Vec<Tick> = Vec::with_capacity(n);
    let mut over = false;
    v.extend(px.iter().zip(ob).map(|(p, o)| {
        let ob = u32::from_le_bytes(*o);
        let off = ob & !BM_BIT;
        over |= i64::from(off) >= DAY_MS;
        Tick::new(i64::from_le_bytes(*p), off, ob & BM_BIT != 0)
    }));
    if over {
        return Probe::Bad;
    }
    Probe::Hit(
        v,
        LoadStat {
            files: 1,
            rows: w(8),
            unsorted_files: w(9),
            out_of_day: w(10),
            bad_rows: w(11),
            errors: 0,
        },
    )
}

/// Bytes of all files under `dir` (store tag → coin → files).
fn dir_bytes(dir: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(dir) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_bytes(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// The subdirectory of a store: its path with every character outside `[A-Za-z0-9.-]` replaced by `_`.
fn store_tag(store: &Path) -> String {
    let p = fs::canonicalize(store).unwrap_or_else(|_| store.to_path_buf());
    let t: String = p
        .to_string_lossy()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    t.trim_matches('_').to_string()
}

impl PlainCache {
    /// `store` — the directory of the `.tk` store the days are read from (must exist); the cap and the free-space floor are for the whole `o.dir`.
    pub(super) fn open(o: &PlainOpts, store: &Path) -> std::io::Result<PlainCache> {
        fs::create_dir_all(&o.dir)?;
        let c = PlainCache {
            dir: o.dir.join(store_tag(store)),
            cap_bytes: o.cap_gb << 30,
            min_free_bytes: o.min_free_gb << 30,
            used: AtomicU64::new(dir_bytes(&o.dir)),
            read_only: AtomicBool::new(false),
            attempts: AtomicU64::new(0),
            hit: AtomicU64::new(0),
            stale: AtomicU64::new(0),
            bad: AtomicU64::new(0),
            written: AtomicU64::new(0),
            skipped: AtomicU64::new(0),
            write_err: AtomicU64::new(0),
            hit_ticks: AtomicU64::new(0),
            hit_ns: AtomicU64::new(0),
            hit_cpu_ns: AtomicU64::new(0),
            write_ns: AtomicU64::new(0),
            write_cpu_ns: AtomicU64::new(0),
        };
        c.check_limits();
        Ok(c)
    }

    fn check_limits(&self) {
        let low = free_bytes(self.dir.parent().unwrap_or(&self.dir))
            .is_some_and(|f| f < self.min_free_bytes);
        if low || self.used.load(Ordering::Relaxed) >= self.cap_bytes {
            self.read_only.store(true, Ordering::Relaxed);
        }
    }

    pub(super) fn path(&self, name: &str, date: &str) -> PathBuf {
        self.dir.join(name).join(format!("{name}-{date}.px"))
    }

    /// The day from the plain file if it is there and its key is the current one.
    pub(super) fn read(&self, name: &str, date: &str, tk: &SrcMeta, zip: &SrcMeta) -> Probe {
        let (t0, c0) = (std::time::Instant::now(), thread_cpu_ns());
        let p = self.path(name, date);
        let Ok(f) = fs::File::open(&p) else {
            return Probe::Absent;
        };
        let len = f.metadata().map_or(0, |m| m.len());
        let got = match usize::try_from(len).ok().filter(|&l| l >= HEAD) {
            Some(l) => with_file_bytes(&f, l, |b| decode(b, tk, zip)).unwrap_or(Probe::Absent),
            None => Probe::Bad,
        };
        match &got {
            Probe::Hit(v, _) => {
                self.hit.fetch_add(1, Ordering::Relaxed);
                self.hit_ticks.fetch_add(v.len() as u64, Ordering::Relaxed);
                self.hit_ns
                    .fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
                self.hit_cpu_ns
                    .fetch_add(thread_cpu_ns().saturating_sub(c0), Ordering::Relaxed);
            }
            Probe::Stale => {
                self.stale.fetch_add(1, Ordering::Relaxed);
            }
            Probe::Bad => {
                self.bad.fetch_add(1, Ordering::Relaxed);
                eprintln!("plain cache: damaged {}", p.display());
            }
            Probe::Absent => {}
        }
        got
    }

    /// Write the day just decoded from the `.tk`. A failure is a warning: the cache does not affect the result.
    pub(super) fn write(
        &self,
        name: &str,
        date: &str,
        (tk, zip): (&SrcMeta, &SrcMeta),
        t: &[Tick],
        st: &LoadStat,
    ) {
        if self.attempts.fetch_add(1, Ordering::Relaxed) % DF_EVERY == DF_EVERY - 1 {
            self.check_limits();
        }
        let (t0, c0) = (std::time::Instant::now(), thread_cpu_ns());
        let Some(file) = encode(tk, zip, t, st) else {
            self.skipped.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let p = self.path(name, date);
        // a refused file is replaced: its bytes leave the account
        let old = fs::metadata(&p).map_or(0, |m| m.len());
        let used = self.used.load(Ordering::Relaxed).saturating_sub(old);
        if self.read_only.load(Ordering::Relaxed) || used + file.len() as u64 > self.cap_bytes {
            self.read_only.store(true, Ordering::Relaxed);
            self.skipped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let tmp = p.with_extension(format!(
            "tmp.{}.{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let res = p
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&tmp, &file))
            .and_then(|()| fs::rename(&tmp, &p));
        match res {
            Ok(()) => {
                self.written.fetch_add(1, Ordering::Relaxed);
                let _ = self
                    .used
                    .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |u| {
                        Some(u.saturating_sub(old) + file.len() as u64)
                    });
                self.write_ns
                    .fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
                self.write_cpu_ns
                    .fetch_add(thread_cpu_ns().saturating_sub(c0), Ordering::Relaxed);
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                if self.write_err.fetch_add(1, Ordering::Relaxed) == 0 {
                    eprintln!("plain cache: write {} failed: {e}", p.display());
                }
                self.read_only.store(true, Ordering::Relaxed);
            }
        }
    }

    pub(super) fn is_read_only(&self) -> bool {
        self.read_only.load(Ordering::Relaxed)
    }

    pub(super) fn counters(&self) -> PlainCounters {
        let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
        PlainCounters {
            hit: g(&self.hit),
            stale: g(&self.stale),
            bad: g(&self.bad),
            written: g(&self.written),
            skipped: g(&self.skipped),
            write_err: g(&self.write_err),
            used_bytes: g(&self.used),
            hit_ticks: g(&self.hit_ticks),
            hit_ns: g(&self.hit_ns),
            hit_cpu_ns: g(&self.hit_cpu_ns),
            write_ns: g(&self.write_ns),
            write_cpu_ns: g(&self.write_cpu_ns),
        }
    }
}
