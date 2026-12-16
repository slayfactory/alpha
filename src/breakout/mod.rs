//! П-42: breakout of an hourly level on Binance USD-M minute bars, long and short separately (aggregate runtime).
//!
//! Pipeline: `data` (CSV → `.b42` cache, prices are `i64` ×1e8 exactly as on the exchange) → `levels` (hourly bars → pivots
//! → levels; depends only on `LevelCfg`) → `signals` (minute pass: false breakout, entry zone, color, pool;
//! depends on `SigCfg`) → `portfolio` (merging the coins' signals by minute: cap P, order, pauses) with `trade`
//! (exit of a single trade by minute bars, worst order within the minute bar). A trade's exit depends only on the price
//! trajectory and the exit parameters, so the outcome is computed at the moment the signal is accepted.
//!
//! Rules and axes — `docs/research/P-42-level-breakout.md`; implementation clarifications — its §12.
//! Money — `f64` (dollars), prices and position sizes — integers.
#![allow(
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

pub mod bars42;
pub mod bars42_cache;
pub mod cli;
pub mod costs;
pub mod data;
pub mod feat;
pub mod fingerprint;
pub mod flot;
pub mod ftab;
pub mod funnel;
pub mod graph;
pub mod grid;
pub mod jline;
pub mod levels;
pub mod memo;
pub mod orders;
pub mod params;
pub mod place;
pub mod portfolio;
pub mod run_env;
#[cfg(unix)]
pub mod serve;
pub mod sigcache;
pub mod signals;
pub mod store;
pub mod store_fill;
pub mod switches;
pub mod tick;
pub mod tick_cli;
pub mod trade;
pub mod universe;
pub mod volstop;
pub mod weak;
pub mod xgrid;

#[cfg(test)]
mod bars42_cache_tests;
#[cfg(test)]
mod bars42_tests;
#[cfg(test)]
mod cols_tests;
#[cfg(test)]
mod fingerprint_tests;
#[cfg(test)]
mod lx4_tests;
#[cfg(test)]
mod lx_tests;
#[cfg(test)]
mod sigcache_tests;
#[cfg(test)]
mod store_tests;
#[cfg(test)]
mod switches_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tick_tests;
#[cfg(test)]
mod units_tests;
#[cfg(test)]
mod universe_tests;
#[cfg(test)]
mod volstop_tests;

use std::sync::Mutex;

/// Side: long catches a breakout of the cap (pivot highs), short — a breakout of the floor (pivot lows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Long,
    Short,
}

impl Side {
    /// Sign: in the «long frame» the short's prices are taken with the opposite sign.
    pub fn s(self) -> i64 {
        match self {
            Side::Long => 1,
            Side::Short => -1,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Side::Long => "long",
            Side::Short => "short",
        }
    }
}

/// Parallel map: jobs are dealt to threads by an atomic counter, the order of results is the same as the input.
pub fn par_map<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let slots: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(it) = items.get(i) else { break };
                let r = f(it);
                if let Ok(mut g) = slots[i].lock() {
                    *g = Some(r);
                }
            });
        }
    });
    slots
        .into_iter()
        .filter_map(|m| m.into_inner().ok().flatten())
        .collect()
}

/// TK-683: permits for computing. Phase-2 workers outnumber the compute threads (`P42_WIDE`): one day of trades is parsed once for everyone who
/// waits for it, and no more than `threads` workers compute at the same time. A worker waiting for a day gives its permit away (`pause`).
///
/// The queue for a permit is by the number of the day the worker waits for (the smaller first, on a tie — whoever stood in line earlier): lagging variants
/// catch up with those that went ahead, the workers move through the days as a tight group, and a day that does not fit in `--cap-gb` is not parsed again
/// for the laggards. The permit is handed to the waiter from hand to hand (`give`), without a general wake-up.
pub struct Permits {
    st: Mutex<PermitState>,
}

struct PermitState {
    free: usize,
    seq: u64,
    /// (day, queue number) → the waiting thread and its «permit granted» flag.
    waiting: std::collections::BTreeMap<(usize, u64), PermitWaiter>,
}

type PermitWaiter = (
    std::thread::Thread,
    std::sync::Arc<std::sync::atomic::AtomicBool>,
);

thread_local! {
    /// Permits of the `par_map_wide` worker thread; `None` for other threads.
    static PERMITS: std::cell::RefCell<Option<std::sync::Arc<Permits>>> = const { std::cell::RefCell::new(None) };
}

impl Permits {
    fn new(n: usize) -> Permits {
        Permits {
            st: Mutex::new(PermitState {
                free: n,
                seq: 0,
                waiting: std::collections::BTreeMap::new(),
            }),
        }
    }

    fn take(&self, day: usize) {
        use std::sync::atomic::Ordering::Acquire;
        let got = {
            let mut g = self.st.lock().unwrap_or_else(|e| e.into_inner());
            if g.free > 0 {
                g.free -= 1;
                return;
            }
            let got = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            g.seq += 1;
            let key = (day, g.seq);
            g.waiting.insert(key, (std::thread::current(), got.clone()));
            got
        };
        while !got.load(Acquire) {
            std::thread::park();
        }
    }

    fn give(&self) {
        let mut g = self.st.lock().unwrap_or_else(|e| e.into_inner());
        match g.waiting.pop_first() {
            Some((_, (th, got))) => {
                got.store(true, std::sync::atomic::Ordering::Release);
                th.unpark();
            }
            None => g.free += 1,
        }
    }
}

/// The thread's permit is given away for the duration of the wait; it comes back on drop. For a thread without permits — a dummy.
pub struct Paused(Option<std::sync::Arc<Permits>>, usize);

/// Give the thread's permit away before waiting for someone else's result (day `day` is being loaded by another thread).
pub fn pause(day: usize) -> Paused {
    let p = PERMITS.with(|c| c.borrow().clone());
    if let Some(p) = &p {
        p.give();
    }
    Paused(p, day)
}

impl Paused {
    /// Computation inside a wait (the thread itself turned out to be the loader): the permit is taken again for its duration.
    pub fn work<R>(&self, f: impl FnOnce() -> R) -> R {
        if let Some(p) = &self.0 {
            p.take(self.1);
        }
        let r = f();
        if let Some(p) = &self.0 {
            p.give();
        }
        r
    }
}

impl Drop for Paused {
    fn drop(&mut self) {
        if let Some(p) = &self.0 {
            p.take(self.1);
        }
    }
}

/// `par_map` with `wide` workers, of which no more than `threads` compute at the same time; `wide <= threads` — an ordinary `par_map`.
pub fn par_map_wide<T: Sync, R: Send>(
    items: &[T],
    wide: usize,
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    if wide <= threads {
        return par_map(items, threads, f);
    }
    let permits = std::sync::Arc::new(Permits::new(threads.max(1)));
    par_map(items, wide, |it| {
        PERMITS.with(|c| *c.borrow_mut() = Some(permits.clone()));
        // a new variant starts from the first day — it is first in the queue
        permits.take(0);
        let r = f(it);
        permits.give();
        r
    })
}
