//! TK-706: memory of lot-move outcomes for one engine run (`breakout tick`).
//!
//! The lot's move (`sim_fill`: takes, stop, trail over the coin's trades after the entry) is a pure function of its arguments and the coin's trade tape; the tape is immutable.
//! Variants of one call with the same input and the same move parameters compute one and the same move, so the first variant computes and the rest take the outcome
//! from memory. The key is **the whole set of the move function's arguments by value** (coin, `entry_ms`, `p0`, side, NATR, the whole `ExitCfg`, level context, lot size,
//! entry slippage, the price of the common stop): a new `ExitCfg` / `LevelCtx` field changes the key by itself, there is no exception list. No tick is skipped:
//! an equal computation is taken ready-made (В-184).
//!
//! Check (B3): every `verify_every`-th hit is recomputed from scratch and compared with the memory; any mismatch — `panic!` (the call fails, the batch is not
//! marked as done). Switches: `P42_MEMO=0` turns it off; `P42_MEMO_VERIFY=<N>` — every N-th hit (default 50, 0 — no check, 1 — all:
//! gate); `P42_MEMO_MAX=<записей>` — memory limit (default 3 M; above the limit outcomes are computed but not stored).

use super::params::ExitCfg;
use super::run_env::RunEnv;
use super::tick::{LevelCtx, TickOut, Units};
use super::Side;
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};

const SHARDS: usize = 64;
/// Every N-th hit is verified by recomputation (if `P42_MEMO_VERIFY` is not set).
pub const VERIFY_DEFAULT: u64 = 50;
/// Entries limit (≈ 1 KB each; 3 M ≈ 3 GB — 4 times above what was measured on a full call).
pub const MAX_DEFAULT: u64 = 3_000_000;

/// All the move's arguments by value + the coin (the tape is the only other input of the move function).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct MoveKey {
    pub coin: Box<str>,
    pub entry_ms: i64,
    pub p0: i64,
    pub side: Side,
    /// TK-776 V3: units of the exit mechanics (`Units`; without `u*` — all equal to the exit NATR).
    pub u: Units,
    pub ex: ExitCfg,
    pub lc: Option<LevelCtx>,
    pub notional: i64,
    pub entry_slip_bps: i64,
    pub stop_px: Option<i64>,
}

/// TK-999 (`sk`): the BUSY flag of a fill second — (coin, second, window `N`, flow side) → 0 unknown, 1 busy, 2 quiet; a pure function of the key and the tape.
type BusyKey = (Box<str>, i64, i64, bool);

pub struct MoveMemo {
    hasher: RandomState,
    shards: Vec<Mutex<HashMap<MoveKey, Arc<TickOut>>>>,
    busy: Mutex<HashMap<BusyKey, u8>>,
    verify_every: u64,
    max_entries: u64,
    moves: AtomicU64,
    hits: AtomicU64,
    distinct: AtomicU64,
    hold_all_ms: AtomicU64,
    hold_distinct_ms: AtomicU64,
    checked: AtomicU64,
    capped: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn hold_ms(o: &TickOut) -> u64 {
    (o.exit_ms - o.entry_ms).max(0) as u64
}

impl MoveMemo {
    pub fn new(verify_every: u64, max_entries: u64) -> MoveMemo {
        MoveMemo {
            hasher: RandomState::new(),
            shards: (0..SHARDS).map(|_| Mutex::new(HashMap::new())).collect(),
            busy: Mutex::new(HashMap::new()),
            verify_every,
            max_entries,
            moves: AtomicU64::new(0),
            hits: AtomicU64::new(0),
            distinct: AtomicU64::new(0),
            hold_all_ms: AtomicU64::new(0),
            hold_distinct_ms: AtomicU64::new(0),
            checked: AtomicU64::new(0),
            capped: AtomicU64::new(0),
        }
    }

    /// By the run environment (`P42_MEMO`, `P42_MEMO_VERIFY`, `P42_MEMO_MAX` — `RunEnv`); `None` — memory is off (`P42_MEMO=0`).
    pub fn of(env: &RunEnv) -> Option<MoveMemo> {
        env.memo.then(|| {
            MoveMemo::new(
                env.memo_verify.unwrap_or(VERIFY_DEFAULT),
                env.memo_max.unwrap_or(MAX_DEFAULT),
            )
        })
    }

    /// Move outcome by key: from memory or `compute()` (computes the move over a fresh stream of the coin's trades). Every `verify_every`-th hit
    /// is recomputed and compared — a mismatch gives `panic!`.
    #[allow(clippy::panic)] // a mismatch of memory with the recomputation = corrupted results, the computation must fail
    pub fn get_or_compute(&self, key: MoveKey, compute: &mut dyn FnMut() -> TickOut) -> TickOut {
        let shard = &self.shards[(self.hasher.hash_one(&key) % SHARDS as u64) as usize];
        let found = lock(shard).get(&key).cloned();
        self.moves.fetch_add(1, Relaxed);
        if let Some(a) = found {
            let n = self.hits.fetch_add(1, Relaxed);
            self.hold_all_ms.fetch_add(hold_ms(&a), Relaxed);
            if self.verify_every > 0 && n.is_multiple_of(self.verify_every) {
                let fresh = compute();
                self.checked.fetch_add(1, Relaxed);
                if fresh != *a {
                    panic!(
                        "память исходов: расхождение при сверке: монета {} вход {} мс p0 {}: память {:?}, пересчёт {:?}",
                        key.coin, key.entry_ms, key.p0, a, fresh
                    );
                }
            }
            return (*a).clone();
        }
        let out = compute();
        self.hold_all_ms.fetch_add(hold_ms(&out), Relaxed);
        if self.distinct.load(Relaxed) >= self.max_entries {
            self.capped.fetch_add(1, Relaxed);
            return out;
        }
        // two threads could compute the same key at the same time: the first is stored, the second is a repeat (it does not go into the distinct count)
        if lock(shard).insert(key, Arc::new(out.clone())).is_none() {
            self.distinct.fetch_add(1, Relaxed);
            self.hold_distinct_ms.fetch_add(hold_ms(&out), Relaxed);
        }
        out
    }

    /// TK-999: the BUSY flag of the key — from the run's memory or `f()` (reads a day of trades with quantities; the lot's moves of one entry share it). Two threads may compute the same
    /// key at once — both get the same value.
    pub fn busy(&self, key: BusyKey, f: &mut dyn FnMut() -> u8) -> u8 {
        if let Some(&v) = lock(&self.busy).get(&key) {
            return v;
        }
        let v = f();
        lock(&self.busy).insert(key, v);
        v
    }

    /// Run summary line: moves, distinct keys, G (by moves and by holding time), check.
    pub fn summary(&self) -> String {
        let (moves, hits) = (self.moves.load(Relaxed), self.hits.load(Relaxed));
        let distinct = self.distinct.load(Relaxed);
        let g = |a: u64, b: u64| if b > 0 { a as f64 / b as f64 } else { 0.0 };
        format!(
            "память исходов: ходов {moves}, из памяти {hits}, различных {distinct}, G по ходам {:.3}, G по удержанию {:.3}, сверено {} (каждое {}-е попадание), расхождений 0{}",
            g(moves, distinct),
            g(
                self.hold_all_ms.load(Relaxed),
                self.hold_distinct_ms.load(Relaxed)
            ),
            self.checked.load(Relaxed),
            self.verify_every,
            match self.capped.load(Relaxed) {
                0 => String::new(),
                n => format!("; предел записей {} достигнут, не записано {n}", self.max_entries),
            }
        )
    }

    /// (moves, from memory, distinct, checked) — for tests.
    pub fn counts(&self) -> (u64, u64, u64, u64) {
        (
            self.moves.load(Relaxed),
            self.hits.load(Relaxed),
            self.distinct.load(Relaxed),
            self.checked.load(Relaxed),
        )
    }

    /// Replace all stored outcomes with corrupted ones (a test of the verification by comparison).
    #[cfg(test)]
    pub fn corrupt_all(&self) {
        for sh in &self.shards {
            for v in lock(sh).values_mut() {
                let mut o = (**v).clone();
                o.exit_ms += 1;
                *v = Arc::new(o);
            }
        }
    }
}
