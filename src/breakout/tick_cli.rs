//! `alpha breakout tick` (П-42 step B, §13.2): variants from a file → trades on Binance aggTrades. The result files are as
//! for `breakout run` (`<out>/<id>/<side>-{trades,daily,coinday}.csv`, `meta.json`, `<out>/summary.csv`); in
//! `trades.csv` the columns `sig_ms,entry_ms,exit_ms` are appended at the end (ms since 01.09 00:00 UTC).
//!
//! Modules (TK-809, audit D9): the root — the `run` entry (window data, signal cache), the run context `Ctx`; `compute` — phase 1 and variants;
//! `out` — result file writers.

mod compute;
mod ext;
mod out;
mod pdiag;

pub(super) use compute::*;
use ext::{ext_phase1, ExtPhase1, ExtStat};
pub use ext::{parse_ext_entries, ExtRow};
pub(super) use out::*;

use super::data::Sym;
use super::memo::MoveMemo;
use super::params::{Params, SigCfg};
use super::run_env::RunEnv;
use super::sigcache::{SigCache, SigCacheOpts};
use super::store::{StoreOpts, TickStore};
use super::tick::{TSig, TickCtr, ZipSrc};
use super::{data, Side};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// TK-683: how many call variants walk over the coins to warm up the trade days before phase 2.
const WARM_VARIANTS: usize = 16;

/// TK-778: signal jobs in the memory of the resident engine, after which the signal memory is cleared entirely (process memory limit).
const SIGMEM_MAX_JOBS: usize = 10_000;

#[allow(clippy::too_many_arguments)]
pub fn run(
    cache: &Path,
    trades: &Path,
    variants: &Path,
    out: &Path,
    threads: usize,
    symbols: Option<String>,
    cap_gb: usize,
    ftab: Option<&Path>,
    store: Option<StoreOpts>,
    sig_cache: Option<SigCacheOpts>,
    keep_orders: bool,
    graph: Option<&Path>,
    ext_entries: Option<&Path>,
    env: &RunEnv,
) -> Result<()> {
    let t0 = Instant::now();
    // TK-825 (`--ext-entries`): external entries instead of phase 1 — the file is parsed before the data is loaded (a file error — at once)
    let ext: Option<Vec<ExtRow>> = ext_entries
        .map(|p| {
            let text = std::fs::read_to_string(p).with_context(|| p.display().to_string())?;
            parse_ext_entries(&text).with_context(|| p.display().to_string())
        })
        .transpose()?;
    // TK-776 (`--graph`): the base of the variants — a block graph (before the data is loaded: a graph error — at once); the variant lines go on top
    let base = base_of(graph)?;
    let only: Option<Vec<String>> = symbols.map(|s| s.split(',').map(str::to_string).collect());
    // TK-683: the trade store (directory walk) and the signal cache fingerprint (metadata of all days) — while the minute bars are loading, not after them
    let files = data::cache_files(cache, only.as_deref())?;
    let gcd_dir = gcd_dir_of(sig_cache.as_ref(), store.as_ref());
    let (syms, store, sigcache) = std::thread::scope(|sc| {
        let h_store = sc.spawn(|| {
            store
                .as_ref()
                .map(|o| TickStore::open(o).map(Arc::new))
                .transpose()
        });
        let h_sig = sc.spawn(|| {
            let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
            sig_cache
                .as_ref()
                .map(|o| SigCache::open(o, cache, trades, &names))
                .transpose()
        });
        let syms = data::load_files(&files, threads);
        (syms, h_store.join(), h_sig.join())
    });
    let mut syms = syms?;
    // TK-751 (`bt`): the exchange price steps from `tick-sizes.csv` next to `.b42` (no file — 0 coins; needed only by variants with `bt`)
    let n_ex = data::attach_ex_ticks(&mut syms, cache)?;
    eprintln!("{}", mem_line("после загрузки минуток"));
    eprintln!(
        "загружено символов {} за {:.1} с",
        syms.len(),
        t0.elapsed().as_secs_f64()
    );
    let store = store
        .map_err(|_| anyhow::anyhow!("поток открытия склада сделок упал"))?
        .context("склад сделок")?;
    let sigcache = sigcache
        .map_err(|_| anyhow::anyhow!("поток открытия кэша сигналов упал"))?
        .context("кэш сигналов")?;
    // TK-706: the move-outcome memory — shared by the workers of all variants of the run (`P42_MEMO=0` turns it off, `P42_MEMO_VERIFY` — the verification step)
    let memo = MoveMemo::of(env);
    let mut src = ZipSrc::new(trades.to_path_buf(), cap_gb << 30).with_memo(memo);
    if let Some(st) = &store {
        src = src.with_store(Arc::clone(st));
    }
    // TK-683 / TK-1051: the GCD steps of the day — next to the signal cache, else next to the tick store (subdirectory `gcd`)
    if let Some(d) = gcd_dir {
        src = src.with_gcd_dir(d);
    }
    let ctx = Ctx {
        syms: &syms,
        n_ex,
        store: store.as_ref(),
        src: &src,
        sigcache: sigcache.as_ref(),
        has_sig_cache: sig_cache.is_some(),
        sigmem: None,
        ext: ext.as_deref(),
        env,
    };
    compute(&ctx, t0, &base, variants, out, threads, ftab, keep_orders)
}

/// TK-683 / TK-1051: the directory of the day GCD-step files — `<sig-cache>/gcd`; without a signal cache — `<tick-store>/gcd`
/// (the first run of a price-step variant (`rm`, `mk`, `e2t`…) parses the lookback days once, every later run reads a sidecar). No store, no cache — none.
pub(super) fn gcd_dir_of(
    sig_cache: Option<&SigCacheOpts>,
    store: Option<&StoreOpts>,
) -> Option<PathBuf> {
    sig_cache
        .map(|o| o.dir.join("gcd"))
        .or_else(|| store.map(|o| o.dir.join("gcd")))
}

/// TK-776 (`--graph`): the base of the variants — a block graph; without a graph — the `Params::base()` showcase.
pub(super) fn base_of(graph: Option<&Path>) -> Result<Params> {
    Ok(match graph {
        Some(g) => {
            let p = super::graph::load(g)?;
            eprintln!(
                "граф {}: ключи «{}»",
                g.display(),
                super::graph::keys_line(&p)?
            );
            p
        }
        None => Params::base(),
    })
}

/// TK-778 (`breakout serve`): phase 1 log counters (global, for log lines only) — from zero at the start of a request.
#[cfg(unix)]
pub(super) fn reset_counters() {
    use std::sync::atomic::Ordering::Relaxed;
    for c in [
        &super::levels::PK_BIRTH_BLOCKED,
        &super::levels::PK_RETRO_KILLED,
        &super::levels::LZ_CANCELLED,
        &super::levels::KD_CANCELLED,
    ] {
        c.store(0, Relaxed);
    }
}

/// TK-778: phase 1 signals in the memory of the resident engine (`breakout serve`) by `(SigCfg, сторона)` — like the TK-607 signal cache, without disk.
pub(super) type SigMem = std::sync::Mutex<HashMap<(SigCfg, Side), (Vec<TSig>, TickCtr)>>;

/// TK-778: the window data for computing variants — loaded once (`run` — per call, `breakout serve` — per process).
pub(super) struct Ctx<'a> {
    pub syms: &'a [Sym],
    /// Coins with an exchange price step (`bt`).
    pub n_ex: usize,
    pub store: Option<&'a Arc<TickStore>>,
    pub src: &'a ZipSrc,
    pub sigcache: Option<&'a SigCache>,
    /// Whether `--sig-cache` is set (checks P42_FUNNEL / P42_SW / P42_UNIVERSE).
    pub has_sig_cache: bool,
    pub sigmem: Option<&'a SigMem>,
    /// TK-825 (`--ext-entries`): external entries — the signals of the jobs are taken from them, phase 1 is not computed; `None` — the old path.
    pub ext: Option<&'a [ExtRow]>,
    /// TK-806 (D8): the run environment `P42_*` — read once (`RunEnv::from_env`).
    pub env: &'a RunEnv,
}
