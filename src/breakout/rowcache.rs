//! TK-1115 part LS (list lane speed): the per-signal row cache. A signal row that was built once, with the same values and the same data files, is read back instead of walked again
//! (owner: «уровни должны кешиться если значения не менялись»). Three kinds of record, one file each, named by the key's hash:
//!   * `Ext`  — what a list row becomes in the entry step: the trade index and the distance (`ext_sig`), so the day of ticks is not read to find the trade at `sig_ms`;
//!   * `Row`  — the one-signal table of the batch builder (`xgrid::batch::row_build`): the entry decision, both lots with their tick tapes and funding rows, the reference outcome;
//!   * `Cols` — the native columns of one table row (`xgrid::xcols`).
//!
//! The KEY is the whole text of what the record depends on (the row's own values, the config, the window's own range, the stamp of the day files it reads: size and mtime of each
//! source file, the minute-bar cache, the binary); the file keeps the key beside the payload and a read compares it, so two keys with one hash name never mix. A payload has a checksum.
//! Sampled check (`P42_ROWCACHE_VERIFY=N`, default 50): every N-th hit is computed again and compared byte for byte; a difference is counted and the run ends with an error
//! (the cache is stale: its source changed in a way the stamp does not see).
//! Off unless `P42_ROWCACHE=<dir>` is set; the engine's results are the same bytes with or without it (the tests and the proof compare).
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

const MAGIC: [u8; 4] = *b"RWC1";
const HEAD: usize = 4 + 4 + 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ext,
    Row,
    Cols,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Ext, Kind::Row, Kind::Cols];

    fn name(self) -> &'static str {
        match self {
            Kind::Ext => "ext",
            Kind::Row => "row",
            Kind::Cols => "cols",
        }
    }

    fn at(self) -> usize {
        self as usize
    }
}

pub struct RowCache {
    dir: PathBuf,
    stamp: String,
    verify_every: u64,
    hit: [AtomicU64; 3],
    miss: [AtomicU64; 3],
    put: AtomicU64,
    due: AtomicU64,
    verified: AtomicU64,
    bad: AtomicU64,
}

fn fnv(b: &[u8], seed: u64) -> u64 {
    let mut h = seed;
    for &x in b {
        h ^= u64::from(x);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

impl RowCache {
    pub fn new(dir: PathBuf, stamp: String, verify_every: u64) -> RowCache {
        RowCache {
            dir,
            stamp,
            verify_every,
            hit: Default::default(),
            miss: Default::default(),
            put: AtomicU64::new(0),
            due: AtomicU64::new(0),
            verified: AtomicU64::new(0),
            bad: AtomicU64::new(0),
        }
    }

    fn full(&self, key: &str) -> String {
        format!("{}|{key}", self.stamp)
    }

    fn path(&self, kind: Kind, full: &str) -> PathBuf {
        let (a, b) = (
            fnv(full.as_bytes(), 0xcbf2_9ce4_8422_2325),
            fnv(full.as_bytes(), 0x9e37_79b9_7f4a_7c15),
        );
        self.dir
            .join(kind.name())
            .join(format!("{:02x}", a >> 56))
            .join(format!("{a:016x}{b:016x}"))
    }

    /// The payload stored under `key`, or `None` (no file, another key under the same name, a bad checksum). Counts a hit or a miss.
    pub fn lookup(&self, kind: Kind, key: &str) -> Option<Vec<u8>> {
        let full = self.full(key);
        let got = fs::read(self.path(kind, &full))
            .ok()
            .and_then(|b| Self::unpack(&b, &full));
        let c = if got.is_some() { &self.hit } else { &self.miss };
        c[kind.at()].fetch_add(1, Ordering::Relaxed);
        got
    }

    fn unpack(b: &[u8], full: &str) -> Option<Vec<u8>> {
        if b.len() < HEAD || b[0..4] != MAGIC {
            return None;
        }
        let klen = u32::from_le_bytes(b[4..8].try_into().ok()?) as usize;
        let plen = usize::try_from(u64::from_le_bytes(b[8..16].try_into().ok()?)).ok()?;
        if b.len() != HEAD + klen + plen + 8 || &b[HEAD..HEAD + klen] != full.as_bytes() {
            return None;
        }
        let p = &b[HEAD + klen..HEAD + klen + plen];
        let sum = u64::from_le_bytes(b[HEAD + klen + plen..].try_into().ok()?);
        (fnv(p, 0xcbf2_9ce4_8422_2325) == sum).then(|| p.to_vec())
    }

    /// Store a payload (a temporary file, then a rename: a reader sees the whole file or none). A failure is not an error: the cache never decides a result.
    pub fn store(&self, kind: Kind, key: &str, payload: &[u8]) {
        let full = self.full(key);
        let p = self.path(kind, &full);
        let mut b = Vec::with_capacity(HEAD + full.len() + payload.len() + 8);
        b.extend_from_slice(&MAGIC);
        b.extend_from_slice(&(full.len() as u32).to_le_bytes());
        b.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        b.extend_from_slice(full.as_bytes());
        b.extend_from_slice(payload);
        b.extend_from_slice(&fnv(payload, 0xcbf2_9ce4_8422_2325).to_le_bytes());
        let tmp = p.with_extension(format!("tmp{}", std::process::id()));
        let ok = p.parent().is_some_and(|d| fs::create_dir_all(d).is_ok())
            && fs::File::create(&tmp)
                .and_then(|mut f| f.write_all(&b))
                .is_ok()
            && fs::rename(&tmp, &p).is_ok();
        if ok {
            self.put.fetch_add(1, Ordering::Relaxed);
        } else {
            let _ = fs::remove_file(&tmp);
        }
    }

    /// True on every `verify_every`-th call (0 = never): the caller computes this hit again and compares (`verified_ok` / `mismatch`).
    pub fn verify_due(&self) -> bool {
        self.verify_every > 0
            && self.due.fetch_add(1, Ordering::Relaxed) % self.verify_every == self.verify_every - 1
    }

    pub fn verified_ok(&self) {
        self.verified.fetch_add(1, Ordering::Relaxed);
    }

    pub fn mismatch(&self, what: &str) {
        self.verified.fetch_add(1, Ordering::Relaxed);
        if self.bad.fetch_add(1, Ordering::Relaxed) < 5 {
            eprintln!("ОШИБКА rowcache: запись {what} не совпала с пересчётом (кэш устарел: источник изменился, штамп этого не видит)");
        }
    }

    /// Records that disagreed with a recomputation.
    pub fn bad(&self) -> u64 {
        self.bad.load(Ordering::Relaxed)
    }

    pub fn hits(&self, kind: Kind) -> u64 {
        self.hit[kind.at()].load(Ordering::Relaxed)
    }

    pub fn summary(&self) -> String {
        let per: Vec<String> = Kind::ALL
            .iter()
            .map(|k| {
                format!(
                    "{} hit {} miss {}",
                    k.name(),
                    self.hits(*k),
                    self.miss[k.at()].load(Ordering::Relaxed)
                )
            })
            .collect();
        format!(
            "rowcache {}: {}; stored {}, verified {} (every {}), differing {}",
            self.dir.display(),
            per.join(", "),
            self.put.load(Ordering::Relaxed),
            self.verified.load(Ordering::Relaxed),
            self.verify_every,
            self.bad()
        )
    }
}

/// Size and mtime (ns) of a file as the stamp of its content: `-` when there is none.
pub fn file_stamp(p: &std::path::Path) -> String {
    fs::metadata(p)
        .ok()
        .and_then(|m| {
            let d = m
                .modified()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?;
            Some(format!("{}:{}", m.len(), d.as_nanos()))
        })
        .unwrap_or_else(|| "-".into())
}

/// The binary's own identity: a rebuilt binary does not read the records of another one (its code may build another row).
fn exe_stamp() -> String {
    std::env::current_exe()
        .map(|p| file_stamp(&p))
        .unwrap_or_default()
}

static CACHE: OnceLock<Option<RowCache>> = OnceLock::new();

/// The process's cache from `P42_ROWCACHE=<dir>` (and `P42_ROWCACHE_VERIFY=<n>`, default 50), made once; `data` names the data the rows are built from (the minute-bar cache of the
/// window …), it joins the stamp. `None` when the variable is not set. Only a command line entry point calls this; the unit tests never do, so they run without the cache.
pub fn init_from_env(data: &str) -> Option<&'static RowCache> {
    CACHE
        .get_or_init(|| {
            let dir = std::env::var("P42_ROWCACHE")
                .ok()
                .filter(|v| !v.is_empty())?;
            let every = std::env::var("P42_ROWCACHE_VERIFY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(50);
            Some(RowCache::new(
                PathBuf::from(dir),
                format!("v1|exe={}|{data}", exe_stamp()),
                every,
            ))
        })
        .as_ref()
}

/// The cache of this process (`None` before `init_from_env` or without the variable).
pub fn get() -> Option<&'static RowCache> {
    CACHE.get().and_then(Option::as_ref)
}

#[cfg(test)]
mod tests;
