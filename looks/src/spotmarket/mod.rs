//! TK-1125 H-563: the sticks of Binance's own spot market, a blind count (card `kb/task/TK-1125/spot-market.md`: definitions and gate, committed before the count).
//! Owner: «а спот? давай развивать тему в сторону спотов» · «проверь еще с ебаным шагом цены монеты». No $ result and no price path after a blow is computed here.
//!
//! Steps, in order (files come by `tools/p42/tk1125/spot_market_fetch.sh`): `pairs` (the universe and the candle list) -> `sieve` (minute candles: the coin-days that can hold a blow) ->
//! `blows` (their prints: the blows of the engine's own detector) -> `futures` (the same detector on the contract's tape) -> `report`. `prove`: the detector here against the engine's `blow_fills`.

mod blows;
mod classes;
mod futures;
mod gate;
mod pairs;
mod prove;
mod read;
mod report;
mod sieve;
#[cfg(test)]
mod tests;

use anyhow::Result;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 1 October and 18 December 2026 as epoch days: the only days opened.
pub const FIRST_DAY: i64 = 20_727;
pub const LAST_DAY: i64 = 20_805;
pub const DAY_MS: i64 = 86_400_000;
/// The live rule: 5 % within 1 s (the quiet time is the engine's, `BlowCfg::OFF.quiet_ms`).
pub const WIN_1S: [i64; 1] = [1_000];
pub const X_LIVE: f64 = 0.05;
pub const X_LOW: f64 = 0.03;
/// The sieve: the joined range of a candidate day (5 %), and of the days also read (the 3 % row and the proof of the sieve).
pub const SIEVE: f64 = 0.048;
pub const SIEVE_LOW: f64 = 0.029;

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Step {
    Pairs,
    Sieve,
    Others,
    Blows,
    Futures,
    Report,
    Prove,
}

#[derive(clap::Args, Debug)]
pub struct Args {
    #[arg(value_enum)]
    pub step: Step,
    /// lists and downloaded files (`/dev/shm/tk1125-spot-market`)
    #[arg(long)]
    pub work: PathBuf,
    /// tables (`/data/tk1125/spot-market`)
    #[arg(long)]
    pub out: PathBuf,
    /// the futures tick store
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub root: PathBuf,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    /// `prove`: `SYM:YYYY-MM-DD,...` of the tick store
    #[arg(long, default_value = "")]
    pub days: String,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    match a.step {
        Step::Pairs => pairs::run(a),
        Step::Sieve => sieve::run(a),
        Step::Others => sieve::others(a),
        Step::Blows => blows::run(a),
        Step::Futures => futures::run(a),
        Step::Report => report::run(a),
        Step::Prove => prove::run(a),
    }
}

/// `f` over `items` on `threads` threads, the results in the order of the items; the first error stops the run.
pub fn parallel<T: Sync, R: Send>(
    threads: usize,
    items: &[T],
    f: impl Fn(&T) -> Result<R> + Sync,
) -> Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<R>)>> = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(i) else { break };
                let r = f(item);
                let failed = r.is_err();
                if let Ok(mut d) = done.lock() {
                    d.push((i, r));
                }
                if failed {
                    next.store(items.len(), Ordering::Relaxed);
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread failed"))?;
    done.sort_by_key(|x| x.0);
    done.into_iter().map(|x| x.1).collect()
}
