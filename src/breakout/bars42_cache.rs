//! TK-1115 part M (minute-bar cache): the decoded minute bars of a coin-day, kept once as a plain little-endian file, and a ranged read of the `.m42` store.
//!
//! Why: every engine process reads the window's minute bars again — `read_ref` loads the WHOLE `.m42` of a coin (all its days, 5–15 MB) to use the window's 80 days,
//! unpacks each day (zstd, byte unshuffle, two prefix sums) and fills five columns of `N_MIN` values; the profile (`kb/task/TK-1115/window-profile.md`) puts this at 19–34 % of a
//! window's wall and 27–50 % of its CPU. With the switch on, a coin reads only its index, its funding rows and the compressed chunks of the window's days, and a day that was
//! decoded before is read back as plain columns (57 600 bytes) instead of being unpacked.
//!
//! Switch (off by default, the result does not depend on it): `P42_BARS=<dir>` turns it on; `P42_BARS_CAP_GB=<n>` caps the directory (default 4),
//! `P42_BARS_MIN_FREE_GB=<n>` stops writing when the free space of the disk is below it (default 8). Reading goes on after a stop.
//!
//! File `<dir>/<store tag>/<COIN>/<abs day>.bd` (the tag = a hash of the `.m42` path, so two stores of one coin never share a file), little endian: a header of
//! `HEAD` bytes = eight 8-byte words, then the payload = the day as `decode_day` gives it: o, h, l, c, qv of 1440 minutes each, `i64`.
//!
//! | word | content |
//! |---|---|
//! | 0 | magic `BD42`, `CACHE_VERSION` |
//! | 1 | the absolute day |
//! | 2 | length of the compressed chunk in the `.m42` |
//! | 3 | CRC-32 of the compressed chunk |
//! | 4 | `fold64` (a 64-bit word hash) of the compressed chunk |
//! | 5 | payload length |
//! | 6–7 | zero |
//!
//! The key is the CONTENT of the source: words 0–5 must equal what the chunk in the store holds now (length, two independent hashes), so a day whose bytes changed can not
//! hit, whatever the file's name, size or mtime say, and a store that was only touched or rewritten with the same days still hits. Every run reads the chunk
//! of each window day (about 15 KB) to compute the key; that is the price of keying by content. A file with another key is refused (counted as stale), the day is decoded
//! from the store and the file is rewritten (temporary file + `rename`: a reader sees a whole file or none). There is no checksum of the payload: a flipped bit inside a whole, key-correct file is not detected.

use super::bars42::{decode_day_into, i64_at, u32_at, RefHead, DAY_MIN, MAGIC_FULL, MAGIC_STORE};
use super::data::{Cols, Fund, MIN_MS};
use anyhow::{ensure, Context, Result};
use std::cell::RefCell;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::Instant;

const MAGIC: [u8; 4] = *b"BD42";
/// Bump when the layout of the file or the meaning of the key changes.
pub const CACHE_VERSION: u32 = 1;
const HEAD: usize = 64;
const COLS: usize = 5;
const PAYLOAD: usize = COLS * DAY_MIN * 8;
const DEFAULT_CAP_GB: u64 = 4;
const DEFAULT_MIN_FREE_GB: u64 = 8;
/// The free space of the disk is looked at before the first write and then every this many writes.
const FREE_EVERY: u64 = 256;

/// Counters of one cache (days, not coins), read by `line`.
#[derive(Debug, Default)]
pub struct Counters {
    pub coins: AtomicU64,
    pub hit: AtomicU64,
    /// No file for the day.
    pub absent: AtomicU64,
    /// A file with another key (the chunk changed, another format version).
    pub stale: AtomicU64,
    /// A file of the wrong length or with a bad header.
    pub bad: AtomicU64,
    pub written: AtomicU64,
    pub written_bytes: AtomicU64,
    /// Not written: the cap, the free space or an earlier disk error.
    pub skipped: AtomicU64,
    pub write_err: AtomicU64,
    /// Thread-wall ns summed over the threads: index + funding, the chunk read + key, hits (open, read, copy), misses (unpack, copy), writes.
    pub ns_index: AtomicU64,
    pub ns_key: AtomicU64,
    pub ns_hit: AtomicU64,
    pub ns_decode: AtomicU64,
    pub ns_write: AtomicU64,
    /// Full `.b42` files (already decoded: the window is one file) read through the scratch buffer, and the thread-wall ns of those reads.
    pub full: AtomicU64,
    pub ns_full: AtomicU64,
}

pub struct BarsCache {
    dir: PathBuf,
    cap_bytes: u64,
    min_free_bytes: u64,
    /// Bytes under `dir` (scanned at the first write, then counted), the cap is checked against it.
    used: OnceLock<AtomicU64>,
    read_only: AtomicBool,
    attempts: AtomicU64,
    pub counters: Counters,
}

/// The scratch buffers of a thread: nothing is allocated per day after the first one.
struct Scratch {
    head: Vec<u8>,
    chunk: Vec<u8>,
    day: Vec<u8>,
    out: Vec<u8>,
    raw: Vec<u8>,
    dec: Box<[i64; COLS * DAY_MIN]>,
}

impl Scratch {
    fn new() -> Scratch {
        Scratch {
            head: Vec::new(),
            chunk: Vec::new(),
            day: Vec::new(),
            out: Vec::new(),
            raw: Vec::new(),
            dec: vec![0i64; COLS * DAY_MIN]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| Box::new([0i64; COLS * DAY_MIN])),
        }
    }
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
}

/// The cache of this process: from `P42_BARS`, read once; `None` — off.
pub fn global() -> Option<&'static BarsCache> {
    static G: OnceLock<Option<BarsCache>> = OnceLock::new();
    G.get_or_init(|| BarsCache::parse(|k| std::env::var(k).ok()))
        .as_ref()
}

/// The counters line of the engine log (`None` — the cache is off).
pub fn line() -> Option<String> {
    global().map(BarsCache::line)
}

/// A 64-bit hash of the bytes, a word at a time (a change detector, not a cryptographic hash; the CRC-32 next to it is an independent second key).
fn fold64(b: &[u8]) -> u64 {
    const K: u64 = 0xFF51_AFD7_ED55_8CCD;
    let mut h = 0x9E37_79B9_7F4A_7C15u64 ^ b.len() as u64;
    let mut it = b.chunks_exact(8);
    for c in &mut it {
        let w = u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
        h = (h ^ w).wrapping_mul(K);
        h ^= h >> 29;
    }
    let mut w = 0u64;
    for (i, &x) in it.remainder().iter().enumerate() {
        w |= u64::from(x) << (8 * i);
    }
    h = (h ^ w).wrapping_mul(K);
    h ^ (h >> 32)
}

/// Read exactly `buf.len()` bytes at `off` (no shared file position: the reads of one file never disturb each other).
fn read_at(f: &fs::File, buf: &mut [u8], off: u64) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::read_exact_at(f, buf, off)
    }
    #[cfg(not(unix))]
    {
        use std::io::{Seek, SeekFrom};
        let mut g = f;
        g.seek(SeekFrom::Start(off))?;
        g.read_exact(buf)
    }
}

fn copy_col(dst: &mut [i64], src: &[u8]) {
    for (d, c) in dst.iter_mut().zip(src.chunks_exact(8)) {
        *d = i64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
    }
}

fn ns_since(t: Instant) -> u64 {
    t.elapsed().as_nanos() as u64
}

/// What a look at one cache file found.
enum Probe {
    Hit,
    Absent,
    Stale,
    Bad,
}

impl BarsCache {
    pub fn new(dir: PathBuf, cap_bytes: u64, min_free_bytes: u64) -> BarsCache {
        BarsCache {
            dir,
            cap_bytes,
            min_free_bytes,
            used: OnceLock::new(),
            read_only: AtomicBool::new(false),
            attempts: AtomicU64::new(0),
            counters: Counters::default(),
        }
    }

    /// `P42_BARS`, `P42_BARS_CAP_GB`, `P42_BARS_MIN_FREE_GB`; `None` — off (not set, empty or `0`).
    pub fn parse(get: impl Fn(&str) -> Option<String>) -> Option<BarsCache> {
        let dir = get("P42_BARS").filter(|v| !v.is_empty() && v != "0")?;
        let gb = |k: &str, d: u64| get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
        Some(BarsCache::new(
            PathBuf::from(dir),
            gb("P42_BARS_CAP_GB", DEFAULT_CAP_GB) << 30,
            gb("P42_BARS_MIN_FREE_GB", DEFAULT_MIN_FREE_GB) << 30,
        ))
    }

    pub fn line(&self) -> String {
        let c = &self.counters;
        let (g, ms) = (
            |a: &AtomicU64| a.load(Relaxed),
            |a: &AtomicU64| a.load(Relaxed) as f64 / 1e9,
        );
        format!(
            "bars-cache {}: coins {}, days hit {} / absent {} / stale {} / bad {}, written {} ({:.1} MB), skipped {}, write errors {}; thread-s: index {:.2}, chunk+key {:.2}, hit read {:.2}, unpack {:.2}, write {:.2}; full .b42 {} ({:.2}); dir {:.2} GB of cap {:.1} GB{}",
            self.dir.display(),
            g(&c.coins),
            g(&c.hit),
            g(&c.absent),
            g(&c.stale),
            g(&c.bad),
            g(&c.written),
            g(&c.written_bytes) as f64 / 1e6,
            g(&c.skipped),
            g(&c.write_err),
            ms(&c.ns_index),
            ms(&c.ns_key),
            ms(&c.ns_hit),
            ms(&c.ns_decode),
            ms(&c.ns_write),
            g(&c.full),
            ms(&c.ns_full),
            self.used.get().map_or(0.0, |u| u.load(Relaxed) as f64 / 1e9),
            self.cap_bytes as f64 / 1e9,
            if self.read_only.load(Relaxed) { " (writing stopped)" } else { "" }
        )
    }

    fn tag_dir(&self, store: &Path) -> PathBuf {
        let h = fold64(store.to_string_lossy().as_bytes());
        self.dir.join(format!("{h:016x}"))
    }

    /// The window of a reference: the columns and funding rows `bars42::read_ref` gives, with the days read through the cache.
    pub fn read_window(&self, h: &RefHead, n: usize) -> Result<(usize, Cols, Vec<Fund>)> {
        let coin = h.store.file_stem().and_then(|s| s.to_str()).unwrap_or("_");
        let dir = self.tag_dir(&h.store).join(coin);
        self.counters.coins.fetch_add(1, Relaxed);
        SCRATCH.with(|c| match c.try_borrow_mut() {
            Ok(mut s) => self.read_with(h, n, &dir, &mut s),
            Err(_) => self.read_with(h, n, &dir, &mut Scratch::new()),
        })
    }

    fn read_with(
        &self,
        h: &RefHead,
        n: usize,
        dir: &Path,
        s: &mut Scratch,
    ) -> Result<(usize, Cols, Vec<Fund>)> {
        let ctx = || h.store.display().to_string();
        let f = fs::File::open(&h.store).with_context(ctx)?;
        let t = Instant::now();
        let mut hd = [0u8; 12];
        read_at(&f, &mut hd, 0).with_context(ctx)?;
        ensure!(hd[..4] == MAGIC_STORE[..], "{}: не .m42", h.store.display());
        let nd = u32_at(&hd, 4)? as usize;
        let nf = u32_at(&hd, 8)? as usize;
        s.head.clear();
        s.head.resize(12 + nd * 12 + nf * 24, 0);
        read_at(&f, &mut s.head, 0).with_context(ctx)?;
        self.counters.ns_index.fetch_add(ns_since(t), Relaxed);

        let mut cols = Cols {
            o: vec![0; n],
            h: vec![0; n],
            l: vec![0; n],
            c: vec![0; n],
            qv: vec![0; n],
        };
        let t0_min = h.t0_ms / MIN_MS;
        let end_min = (h.end_ms / MIN_MS).min(t0_min + n as i64);
        let mut dir_made = false;
        for k in 0..nd {
            let e = 12 + k * 12;
            let d = i64::from(u32_at(&s.head, e)? as i32);
            let (off, len) = (
                u64::from(u32_at(&s.head, e + 4)?),
                u32_at(&s.head, e + 8)? as usize,
            );
            let (m0, m1) = (d * DAY_MIN as i64, (d + 1) * DAY_MIN as i64);
            let (a, b) = (m0.max(t0_min), m1.min(end_min));
            if a >= b {
                continue;
            }
            let (i0, j0, cnt) = ((a - t0_min) as usize, (a - m0) as usize, (b - a) as usize);
            // the key: the content of the chunk the store holds now
            let t = Instant::now();
            s.chunk.resize(len, 0);
            read_at(&f, &mut s.chunk, off)
                .context("chunk out of file")
                .with_context(ctx)?;
            let key = [
                u64::from(u32::from_le_bytes(MAGIC)) | u64::from(CACHE_VERSION) << 32,
                d as u64,
                len as u64,
                u64::from(crc32fast::hash(&s.chunk)),
                fold64(&s.chunk),
                PAYLOAD as u64,
            ];
            self.counters.ns_key.fetch_add(ns_since(t), Relaxed);
            let path = dir.join(format!("{d}.bd"));
            let t = Instant::now();
            match probe(&path, &key, &mut s.day) {
                Probe::Hit => {
                    let p = &s.day[HEAD..];
                    copy_col(&mut cols.o[i0..i0 + cnt], &p[j0 * 8..(j0 + cnt) * 8]);
                    copy_col(
                        &mut cols.h[i0..i0 + cnt],
                        &p[(DAY_MIN + j0) * 8..(DAY_MIN + j0 + cnt) * 8],
                    );
                    copy_col(
                        &mut cols.l[i0..i0 + cnt],
                        &p[(2 * DAY_MIN + j0) * 8..(2 * DAY_MIN + j0 + cnt) * 8],
                    );
                    copy_col(
                        &mut cols.c[i0..i0 + cnt],
                        &p[(3 * DAY_MIN + j0) * 8..(3 * DAY_MIN + j0 + cnt) * 8],
                    );
                    copy_col(
                        &mut cols.qv[i0..i0 + cnt],
                        &p[(4 * DAY_MIN + j0) * 8..(4 * DAY_MIN + j0 + cnt) * 8],
                    );
                    self.counters.hit.fetch_add(1, Relaxed);
                    self.counters.ns_hit.fetch_add(ns_since(t), Relaxed);
                    continue;
                }
                Probe::Absent => self.counters.absent.fetch_add(1, Relaxed),
                Probe::Stale => self.counters.stale.fetch_add(1, Relaxed),
                Probe::Bad => self.counters.bad.fetch_add(1, Relaxed),
            };
            self.counters.ns_hit.fetch_add(ns_since(t), Relaxed);
            let t = Instant::now();
            decode_day_into(&s.chunk, &mut s.raw, &mut s.dec)
                .with_context(|| format!("{} day {d}", h.store.display()))?;
            for m in a..b {
                let (i, j) = ((m - t0_min) as usize, (m - m0) as usize);
                cols.o[i] = s.dec[j];
                cols.h[i] = s.dec[DAY_MIN + j];
                cols.l[i] = s.dec[2 * DAY_MIN + j];
                cols.c[i] = s.dec[3 * DAY_MIN + j];
                cols.qv[i] = s.dec[4 * DAY_MIN + j];
            }
            self.counters.ns_decode.fetch_add(ns_since(t), Relaxed);
            let t = Instant::now();
            if self.may_write(HEAD + PAYLOAD) {
                s.out.clear();
                for w in key {
                    s.out.extend_from_slice(&w.to_le_bytes());
                }
                s.out.extend_from_slice(&[0u8; 16]);
                for x in s.dec.iter() {
                    s.out.extend_from_slice(&x.to_le_bytes());
                }
                if !dir_made {
                    dir_made = fs::create_dir_all(dir).is_ok();
                }
                if dir_made && write_file(&path, &s.out).is_ok() {
                    self.counters.written.fetch_add(1, Relaxed);
                    self.counters
                        .written_bytes
                        .fetch_add(s.out.len() as u64, Relaxed);
                } else {
                    self.release(s.out.len() as u64);
                    self.counters.write_err.fetch_add(1, Relaxed);
                    self.read_only.store(true, Relaxed);
                }
            } else {
                self.counters.skipped.fetch_add(1, Relaxed);
            }
            self.counters.ns_write.fetch_add(ns_since(t), Relaxed);
        }
        let t = Instant::now();
        let fpos = 12 + nd * 12;
        let mut fund = Vec::new();
        for k in 0..nf {
            let p = fpos + k * 24;
            let m = i64_at(&s.head, p)?;
            if m >= t0_min && m <= h.fund_last_min && m - t0_min < n as i64 {
                fund.push(Fund {
                    min: (m - t0_min) as u32,
                    rate_e8: i64_at(&s.head, p + 8)?,
                    mark: i64_at(&s.head, p + 16)?,
                });
            }
        }
        self.counters.ns_index.fetch_add(ns_since(t), Relaxed);
        Ok((n, cols, fund))
    }

    /// A full `.b42` (`B42\x01`: the window's columns and funding rows already decoded, 4.6 MB a coin) read in blocks through the scratch buffer straight into the five columns,
    /// where `bars42::read_full` reads the whole file into a fresh buffer first and then converts it (a buffer of the file's size allocated, zeroed by the kernel and freed again for every
    /// coin of every run). `Ok(None)` — not a full file (a reference, or too short to tell): the caller reads it as before. The columns and rows are those of `read_full`.
    pub fn read_full_streamed(&self, path: &Path) -> Result<Option<(usize, Cols, Vec<Fund>)>> {
        let ctx = || path.display().to_string();
        let mut f = fs::File::open(path).with_context(ctx)?;
        let mut head = [0u8; 8];
        if f.read_exact(&mut head).is_err() || head[..4] != MAGIC_FULL {
            return Ok(None);
        }
        let t = Instant::now();
        let n = u32_at(&head, 4)? as usize;
        ensure!(
            f.metadata().with_context(ctx)?.len() >= (8 + COLS * n * 8 + 4) as u64,
            "{}: short .b42",
            path.display()
        );
        let r = SCRATCH.with(|c| match c.try_borrow_mut() {
            Ok(mut s) => read_full_with(&mut f, n, &mut s.chunk),
            Err(_) => read_full_with(&mut f, n, &mut Vec::new()),
        });
        let (cols, fund) = r.with_context(ctx)?;
        self.counters.full.fetch_add(1, Relaxed);
        self.counters.ns_full.fetch_add(ns_since(t), Relaxed);
        Ok(Some((n, cols, fund)))
    }

    /// Room for one more file: not stopped, under the cap, enough free space. Reserves the bytes (`release` gives them back when the write fails).
    fn may_write(&self, bytes: usize) -> bool {
        if self.read_only.load(Relaxed) {
            return false;
        }
        let used = self
            .used
            .get_or_init(|| AtomicU64::new(dir_bytes(&self.dir)));
        if self
            .attempts
            .fetch_add(1, Relaxed)
            .is_multiple_of(FREE_EVERY)
            && super::store::free_bytes(&self.dir_for_df()).is_some_and(|f| f < self.min_free_bytes)
        {
            self.read_only.store(true, Relaxed);
            return false;
        }
        if used.fetch_add(bytes as u64, Relaxed) + bytes as u64 > self.cap_bytes {
            used.fetch_sub(bytes as u64, Relaxed);
            self.read_only.store(true, Relaxed);
            return false;
        }
        true
    }

    fn release(&self, bytes: u64) {
        if let Some(u) = self.used.get() {
            u.fetch_sub(bytes, Relaxed);
        }
    }

    /// `df` needs a path that exists: the cache directory once it is made, else its nearest parent that is.
    fn dir_for_df(&self) -> PathBuf {
        let mut p = self.dir.clone();
        while !p.exists() {
            if !p.pop() {
                return PathBuf::from(".");
            }
        }
        p
    }
}

/// The five columns and the funding rows of a full `.b42` after its 8-byte head, read `FULL_BLOCK` bytes at a time.
fn read_full_with(f: &mut fs::File, n: usize, buf: &mut Vec<u8>) -> Result<(Cols, Vec<Fund>)> {
    const FULL_BLOCK: usize = 128 << 10;
    buf.resize(FULL_BLOCK, 0);
    let mut col = |f: &mut fs::File| -> Result<Vec<i64>> {
        let mut v: Vec<i64> = Vec::with_capacity(n);
        while v.len() < n {
            let m = (n - v.len()).min(FULL_BLOCK / 8);
            f.read_exact(&mut buf[..m * 8])?;
            v.extend(
                buf[..m * 8]
                    .chunks_exact(8)
                    .map(|c| i64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])),
            );
        }
        Ok(v)
    };
    let cols = Cols {
        o: col(f)?,
        h: col(f)?,
        l: col(f)?,
        c: col(f)?,
        qv: col(f)?,
    };
    let mut nfb = [0u8; 4];
    f.read_exact(&mut nfb)?;
    let nf = u32::from_le_bytes(nfb) as usize;
    let mut fund = Vec::with_capacity(nf);
    let mut rec = [0u8; 24];
    for _ in 0..nf {
        f.read_exact(&mut rec)?;
        fund.push(Fund {
            min: i64_at(&rec, 0)? as u32,
            rate_e8: i64_at(&rec, 8)?,
            mark: i64_at(&rec, 16)?,
        });
    }
    Ok((cols, fund))
}

/// The file of one day read whole into `buf` and its key compared.
fn probe(path: &Path, key: &[u64; 6], buf: &mut Vec<u8>) -> Probe {
    let mut f = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Probe::Absent,
        Err(_) => return Probe::Bad,
    };
    if !f
        .metadata()
        .is_ok_and(|m| m.len() == (HEAD + PAYLOAD) as u64)
    {
        return Probe::Bad;
    }
    if buf.len() != HEAD + PAYLOAD {
        buf.resize(HEAD + PAYLOAD, 0); // the buffer keeps its length between days: no clearing of 57 KB a day
    }
    if f.read_exact(buf).is_err() {
        return Probe::Bad;
    }
    let word = |i: usize| {
        u64::from_le_bytes([
            buf[8 * i],
            buf[8 * i + 1],
            buf[8 * i + 2],
            buf[8 * i + 3],
            buf[8 * i + 4],
            buf[8 * i + 5],
            buf[8 * i + 6],
            buf[8 * i + 7],
        ])
    };
    if word(0) & 0xFFFF_FFFF != u64::from(u32::from_le_bytes(MAGIC)) || word(5) != PAYLOAD as u64 {
        return Probe::Bad;
    }
    if (0..6).all(|i| word(i) == key[i]) {
        Probe::Hit
    } else {
        Probe::Stale
    }
}

/// A temporary file and `rename`: a reader sees a whole file or none.
fn write_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let r = fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(bytes))
        .and_then(|()| fs::rename(&tmp, path));
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

/// Bytes of the `.bd` files under `dir` (`<tag>/<coin>/*.bd`).
fn dir_bytes(dir: &Path) -> u64 {
    let mut total = 0;
    let Ok(tags) = fs::read_dir(dir) else {
        return 0;
    };
    for tag in tags.flatten() {
        let Ok(coins) = fs::read_dir(tag.path()) else {
            continue;
        };
        for coin in coins.flatten() {
            let Ok(files) = fs::read_dir(coin.path()) else {
                continue;
            };
            for f in files.flatten() {
                total += f.metadata().map_or(0, |m| m.len());
            }
        }
    }
    total
}
