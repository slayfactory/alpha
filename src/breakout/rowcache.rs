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
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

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
    /// What the start did to the directory (old binaries' directories and records over the size cap removed), printed in the summary.
    note: String,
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
            note: String::new(),
            hit: Default::default(),
            miss: Default::default(),
            put: AtomicU64::new(0),
            due: AtomicU64::new(0),
            verified: AtomicU64::new(0),
            bad: AtomicU64::new(0),
        }
    }

    /// The start's own report (see `gc`), added to the summary line.
    pub fn with_note(mut self, note: String) -> RowCache {
        self.note = note;
        self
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
            "rowcache {}: {}; stored {}, verified {} (every {}), differing {}{}",
            self.dir.display(),
            per.join(", "),
            self.put.load(Ordering::Relaxed),
            self.verified.load(Ordering::Relaxed),
            self.verify_every,
            self.bad(),
            if self.note.is_empty() {
                String::new()
            } else {
                format!("; {}", self.note)
            }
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

/// The stamp of the minute-bar inputs of a run: size and mtime of EVERY `.b42` the job lists (`data::cache_files`, sorted) and of the exchange price-step file beside them, folded into one
/// hash. A `.b42` is rewritten in place (`fs::write`), which leaves the directory's own mtime alone, so the directory is no stamp: a rebuilt bar file must change this one (the verifier's
/// finding on the first version). The files of the whole job are stamped, not only the loaded coins (the lean pass loads fewer): a change in any of them starts the rows over, a safe side.
pub fn bars_stamp(files: &[(String, PathBuf)], cache: &Path) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for (name, p) in files {
        h = fnv(name.as_bytes(), h);
        h = fnv(file_stamp(p).as_bytes(), h);
    }
    let ex = file_stamp(&cache.join(crate::breakout::data::EX_TICKS_FILE));
    format!("bars={}@n{}:{h:016x}|ex={ex}", cache.display(), files.len())
}

/// Default size cap of one binary's directory (`P42_ROWCACHE_MAX_GB` overrides): a list of 1 900 rows is about 1.7 GB.
const DEFAULT_MAX_GB: f64 = 6.0;
/// A directory of another binary (or a record of the old flat layout) is removed when nothing was written in it for this long: a binary that is still running keeps writing.
const KEEP_OTHERS: Duration = Duration::from_secs(3600);

fn age(m: &fs::Metadata, now: SystemTime) -> Duration {
    m.modified()
        .ok()
        .and_then(|t| now.duration_since(t).ok())
        .unwrap_or_default()
}

/// The start of a process on the cache root `root` whose own directory is `cur` (one directory per binary, `bin-<id>`, because a rebuilt binary never reads another one's records and would
/// leave them as dead weight): removes (1) the other `bin-*` directories and the directories of the old flat layout (`ext`, `row`, `cols` directly in the root) that nothing wrote into for an
/// hour, (2) the oldest records of `cur` (and temporary files of a dead writer) until it holds at most `cap` bytes, with a margin of a tenth. Failures are ignored (the cache never decides a
/// result); returns a one-line report.
pub fn gc(root: &Path, cur: &Path, cap: u64, now: SystemTime) -> String {
    let mut dropped_dirs = 0_usize;
    if let Ok(rd) = fs::read_dir(root) {
        for e in rd.flatten() {
            let (p, name) = (e.path(), e.file_name().to_string_lossy().to_string());
            let old_layout = matches!(name.as_str(), "ext" | "row" | "cols");
            if p == cur || !(old_layout || name.starts_with("bin-")) {
                continue;
            }
            if e.metadata()
                .is_ok_and(|m| m.is_dir() && age(&m, now) >= KEEP_OTHERS)
                && fs::remove_dir_all(&p).is_ok()
            {
                dropped_dirs += 1;
            }
        }
    }
    let mut files: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    let mut total = 0_u64;
    for kind in Kind::ALL {
        let Ok(rd) = fs::read_dir(cur.join(kind.name())) else {
            continue;
        };
        for sub in rd.flatten() {
            let Ok(rd2) = fs::read_dir(sub.path()) else {
                continue;
            };
            for f in rd2.flatten() {
                let Ok(m) = f.metadata() else { continue };
                if m.is_file() {
                    total += m.len();
                    files.push((m.modified().unwrap_or(now), m.len(), f.path()));
                }
            }
        }
    }
    let mut dropped_files = 0_usize;
    if total > cap {
        files.sort();
        let want = cap - cap / 10;
        for (_, len, p) in files {
            if total <= want {
                break;
            }
            if fs::remove_file(&p).is_ok() {
                total -= len;
                dropped_files += 1;
            }
        }
    }
    format!(
        "gc: {dropped_dirs} old directories and {dropped_files} oldest records dropped, directory {:.2} GB of cap {:.2} GB",
        total as f64 / 1e9,
        cap as f64 / 1e9
    )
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
            let cap_gb = std::env::var("P42_ROWCACHE_MAX_GB")
                .ok()
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| *v >= 0.0)
                .unwrap_or(DEFAULT_MAX_GB);
            let exe = exe_stamp();
            // one directory per binary: a rebuild starts a new one and the old ones are removed after an hour (`gc`)
            let cur = PathBuf::from(&dir).join(format!(
                "bin-{:016x}",
                fnv(exe.as_bytes(), 0xcbf2_9ce4_8422_2325)
            ));
            let note = gc(
                Path::new(&dir),
                &cur,
                (cap_gb * 1e9) as u64,
                SystemTime::now(),
            );
            Some(RowCache::new(cur, format!("v1|exe={exe}|{data}"), every).with_note(note))
        })
        .as_ref()
}

/// The cache of this process (`None` before `init_from_env` or without the variable).
pub fn get() -> Option<&'static RowCache> {
    CACHE.get().and_then(Option::as_ref)
}

#[cfg(test)]
mod tests;
