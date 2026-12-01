//! `alpha breakout tick` (П-42 шаг B, §13.2): варианты из файла → сделки по Binance aggTrades. Файлы результата — как
//! у `breakout run` (`<out>/<id>/<side>-{trades,daily,coinday}.csv`, `meta.json`, `<out>/summary.csv`); в
//! `trades.csv` в конце добавлены `sig_ms,entry_ms,exit_ms` (мс от 01.09 00:00 UTC).
//!
//! Модули (TK-809, аудит D9): корень — вход `run` (данные окна, кэш сигналов), контекст счёта `Ctx`; `compute` — фаза 1 и варианты;
//! `out` — писатели файлов результата.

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
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// TK-683: сколько вариантов вызова проходится по монетам для разогрева суток сделок перед фазой 2.
const WARM_VARIANTS: usize = 16;

/// TK-778: заданий сигналов в памяти резидентного движка, после которых память сигналов очищается целиком (предел памяти процесса).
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
    // TK-825 (`--ext-entries`): внешние входы вместо фазы 1 — файл разбирается до загрузки данных (ошибка файла — сразу)
    let ext: Option<Vec<ExtRow>> = ext_entries
        .map(|p| {
            let text = std::fs::read_to_string(p).with_context(|| p.display().to_string())?;
            parse_ext_entries(&text).with_context(|| p.display().to_string())
        })
        .transpose()?;
    // TK-776 (`--graph`): база вариантов — граф блоков (до загрузки данных: ошибка графа — сразу); строки вариантов — поверх
    let base = base_of(graph)?;
    let only: Option<Vec<String>> = symbols.map(|s| s.split(',').map(str::to_string).collect());
    // TK-683: склад сделок (обход каталога) и отпечаток кэша сигналов (метаданные всех суток) — пока грузятся минутки, а не после них
    let files = data::cache_files(cache, only.as_deref())?;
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
    // TK-751 (`bt`): шаги цены биржи из `tick-sizes.csv` рядом с `.b42` (нет файла — 0 монет; нужен только вариантам с `bt`)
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
    // TK-706: память исходов хода — общая для рабочих всех вариантов запуска (`P42_MEMO=0` выключает, `P42_MEMO_VERIFY` — шаг сверки)
    let memo = MoveMemo::of(env);
    let mut src = ZipSrc::new(trades.to_path_buf(), cap_gb << 30).with_memo(memo);
    if let Some(st) = &store {
        src = src.with_store(Arc::clone(st));
    }
    // TK-683: ступени НОД суток — рядом с кэшем сигналов (тот же каталог, подкаталог `gcd`)
    if let Some(o) = &sig_cache {
        src = src.with_gcd_dir(o.dir.join("gcd"));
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

/// TK-776 (`--graph`): база вариантов — граф блоков; без графа — витрина `Params::base()`.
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

/// TK-778 (`breakout serve`): счётчики журнала фазы 1 (глобальные, только для строк журнала) — с нуля в начале запроса.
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

/// TK-778: сигналы фазы 1 в памяти резидентного движка (`breakout serve`) по `(SigCfg, сторона)` — как кэш сигналов TK-607, без диска.
pub(super) type SigMem = std::sync::Mutex<HashMap<(SigCfg, Side), (Vec<TSig>, TickCtr)>>;

/// TK-778: данные окна для счёта вариантов — загружаются один раз (`run` — на вызов, `breakout serve` — на процесс).
pub(super) struct Ctx<'a> {
    pub syms: &'a [Sym],
    /// Монет с шагом цены биржи (`bt`).
    pub n_ex: usize,
    pub store: Option<&'a Arc<TickStore>>,
    pub src: &'a ZipSrc,
    pub sigcache: Option<&'a SigCache>,
    /// Задан ли `--sig-cache` (проверки P42_FUNNEL / P42_SW / P42_UNIVERSE).
    pub has_sig_cache: bool,
    pub sigmem: Option<&'a SigMem>,
    /// TK-825 (`--ext-entries`): внешние входы — сигналы заданий берутся из них, фаза 1 не считается; `None` — прежний путь.
    pub ext: Option<&'a [ExtRow]>,
    /// TK-806 (D8): окружение запуска `P42_*` — прочитано один раз (`RunEnv::from_env`).
    pub env: &'a RunEnv,
}
