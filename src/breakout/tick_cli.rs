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
pub use ext::{check_ext_days, ext_key, ext_sigs, ext_sigs_with, parse_ext_entries, ExtRow};
use ext::{ext_phase1, ExtPhase1, ExtStat};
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
    jobs: &[Job],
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
    // TK-1054: a campaign (several jobs) shares the process state between the jobs; the modes with a global state per run stay on a single call
    if jobs.len() > 1 {
        if let Some(k) = [
            ("P42_FUNNEL", env.funnel.is_some()),
            ("P42_SW", env.sw),
            ("P42_UNIVERSE", env.universe.is_some()),
            ("P42_WATCH", env.watch),
            ("--ext-entries", ext_entries.is_some()),
        ]
        .iter()
        .find(|k| k.1)
        {
            anyhow::bail!("--jobs: без {} (состояние на запуск — одним вызовом)", k.0);
        }
    }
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
    // TK-1115 part LS (`P42_ROWCACHE=<dir>`): the per-signal row cache of the list lane (`rowcache.rs`); the stamp of EVERY `.b42` of the job and of the price-step file is part of its key
    // (a `.b42` is rewritten in place, the directory's mtime does not move)
    let rowcache = crate::breakout::rowcache::init_from_env(
        &crate::breakout::rowcache::bars_stamp(&files, cache),
    );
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
        // TK-1115 part LS (`P42_LEAN_BARS=1`, with `--ext-entries`): the minute bars of the list's coins only (and BTC's); the rest of the universe keeps its place without bars
        let keep: Option<std::collections::HashSet<String>> = ext
            .as_ref()
            .filter(|_| std::env::var("P42_LEAN_BARS").is_ok_and(|v| v == "1"))
            .map(|rows| {
                rows.iter()
                    .map(|r| r.sym.clone())
                    .chain(std::iter::once("BTCUSDT".to_string()))
                    .collect()
            });
        let syms = match &keep {
            Some(k) => data::load_files_keep(&files, k, threads),
            None => data::load_files(&files, threads),
        };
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
    // TK-1054: signals of phase 1 of a job stay in memory for the next jobs of the call (only a campaign: a single job has no next one)
    let sigmem: SigMem = std::sync::Mutex::new(HashMap::new());
    let mut failed: Vec<String> = Vec::new();
    for (k, (variants, out)) in jobs.iter().enumerate() {
        if k > 0 {
            // as the start of a request of `breakout serve`: the move memory, counters of the load and of the log, the column slots — from zero
            src.reset_run(MoveMemo::of(env));
            reset_counters();
            for s in syms.iter_mut() {
                s.clear_cols();
            }
        }
        if jobs.len() > 1 {
            eprintln!(
                "задание {}/{}: {} → {}",
                k + 1,
                jobs.len(),
                variants.display(),
                out.display()
            );
        }
        let t_job = if k == 0 { t0 } else { Instant::now() };
        let ctx = Ctx {
            syms: &syms,
            n_ex,
            store: store.as_ref(),
            src: &src,
            sigcache: sigcache.as_ref(),
            has_sig_cache: sig_cache.is_some(),
            sigmem: (jobs.len() > 1).then_some(&sigmem),
            ext: ext.as_deref(),
            env,
        };
        match compute(
            &ctx,
            t_job,
            &base,
            variants,
            out,
            threads,
            ftab,
            keep_orders,
        ) {
            Ok(()) => {}
            // a single job — the error of the call itself (as before); of a campaign — the rest of the jobs still run
            Err(e) if jobs.len() == 1 => return Err(e),
            Err(e) => {
                eprintln!("задание {}/{}: ошибка {e:#}", k + 1, jobs.len());
                failed.push(format!("{} → {}", variants.display(), out.display()));
            }
        }
    }
    if !failed.is_empty() {
        anyhow::bail!(
            "заданий с ошибкой {} из {}: {}",
            failed.len(),
            jobs.len(),
            failed.join("; ")
        );
    }
    if let Some(rc) = rowcache {
        eprintln!("{}", rc.summary());
        if rc.bad() > 0 {
            anyhow::bail!("rowcache: {} записей не совпали с пересчётом — кэш устарел, очистите каталог P42_ROWCACHE", rc.bad());
        }
    }
    Ok(())
}

/// TK-1054: a job of a call — the file of variants and the output directory.
pub type Job = (PathBuf, PathBuf);

/// TK-1054: jobs of the call — `--variants` + `--out` (one job) or the lines `<variants> <out>` of the `--jobs` file.
pub fn jobs_of(
    variants: Option<PathBuf>,
    out: Option<PathBuf>,
    jobs: Option<&Path>,
) -> Result<Vec<Job>> {
    match (variants, out, jobs) {
        (Some(v), Some(o), None) => Ok(vec![(v, o)]),
        (None, None, Some(f)) => {
            let text = std::fs::read_to_string(f).with_context(|| f.display().to_string())?;
            parse_jobs(&text).with_context(|| f.display().to_string())
        }
        _ => anyhow::bail!("нужны --variants и --out, либо --jobs"),
    }
}

/// Lines `<variants file> <out directory>` (whitespace-separated, `#…` and empty lines skipped); the same output directory twice is refused.
pub(super) fn parse_jobs(text: &str) -> Result<Vec<Job>> {
    let mut jobs: Vec<Job> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let (Some(v), Some(o), None) = (it.next(), it.next(), it.next()) else {
            anyhow::bail!(
                "строка {}: нужно `<файл вариантов> <каталог результата>`",
                i + 1
            );
        };
        if jobs.iter().any(|j| j.1 == Path::new(o)) {
            anyhow::bail!(
                "строка {}: каталог результата {o} уже занят заданием",
                i + 1
            );
        }
        jobs.push((PathBuf::from(v), PathBuf::from(o)));
    }
    if jobs.is_empty() {
        anyhow::bail!("нет заданий");
    }
    Ok(jobs)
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

/// TK-778 (`breakout serve`), TK-1054 (`--jobs`): phase 1 log counters (global, for log lines only) — from zero at the start of a request / job.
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
