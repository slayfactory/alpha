//! Computation of the `breakout tick` variants on the loaded window: phase 1 (signals, cache, memory of `breakout serve`), phase 2 by variants, result files.

use super::out::{
    mem_line, write_detail, write_entry_rej, write_exc, write_funnel, write_levels, write_maker,
    write_orders, write_outputs, write_setup, write_sigs, write_sigsx, write_vstop, write_watch,
};
use super::{ext_phase1, Ctx, ExtPhase1, SIGMEM_MAX_JOBS, WARM_VARIANTS};
use crate::breakout::cli::mean;
use crate::breakout::data::HALF_DAYS;
use crate::breakout::fingerprint::fingerprint;
use crate::breakout::ftab::{filter_sigs, skip_set, FeatTab, FilterStat, LIVE_HOT, S1_SIZE};
use crate::breakout::params::{parse_variant_on, Params, SigCfg};
use crate::breakout::tick::{
    run_tick, run_tick_skip, signals_for_coin, sort_tsigs, zone_at, Diag, EntryRej, RunOpts, TSig,
    TickCtr, TickResult, TradeSrc, DAY_MS, MK_TICK_DAYS,
};
use crate::breakout::{data, funnel, par_map, par_map_wide, Side};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

/// Variants of the `variants` file over the loaded data `ctx` → `out` files (phases 1 and 2 of `breakout tick`).
#[allow(clippy::too_many_arguments)]
pub(in crate::breakout) fn compute(
    ctx: &Ctx,
    t0: Instant,
    base: &Params,
    variants: &Path,
    out: &Path,
    threads: usize,
    ftab: Option<&Path>,
    keep_orders: bool,
) -> Result<()> {
    let (syms, n_ex, store, src, env) = (ctx.syms, ctx.n_ex, ctx.store, ctx.src, ctx.env);
    let mut vs = read_variants(variants, base)?;
    let xbase: &Params = base;
    // TK-1108 part B (`P42_XBATCH=<dir>`): one batch table of all the entry configs (variants) of the window, built after phase 2 (`xgrid/batch.rs`)
    let xbatch = crate::breakout::xgrid::batch::Collector::from_env();
    // TK-776 V1: unit sources (`ug`, `ue`) of the run — no more than `MAX_COLS` new columns per coin (otherwise the series will not be built and the coin silently drops out)
    data::ColTable::build(vs.iter().flat_map(|(_, p)| p.col_specs()))?;
    // TK-936 (`lq`): the signal cache on disk does not keep the deepest pivot — a ladder run on it would silently put every stop-entry at the level
    crate::breakout::tick::ladder::sig_cache_guard(
        ctx.has_sig_cache,
        vs.iter().map(|(_, p)| &p.exit),
    )?;
    // TK-749: level funnel — one variant, one side, no signal cache (counters are computed in phase 1); without `P42_FUNNEL` nothing changes
    if let Some(v) = &env.funnel {
        if vs.len() != 1 || env.sides.len() != 1 || ctx.has_sig_cache {
            bail!("P42_FUNNEL: один вариант, одна сторона (P42_SIDES), без --sig-cache");
        }
        funnel::init(v)?;
    }
    // TK-855 (`P42_WATCH`): alive levels are collected in phase 1 — not with the signal cache or the resident engine (phase 1 is skipped there)
    if env.watch && (ctx.has_sig_cache || ctx.sigmem.is_some()) {
        bail!("P42_WATCH: без --sig-cache и без breakout serve");
    }
    // TK-775: switches of the entry rules of «Trades» — one variant, no signal cache, funnel or feature filter; without `P42_SW` nothing changes
    let sw_live = if env.sw {
        if ctx.has_sig_cache || funnel::on() || env.universe.is_some() {
            bail!("P42_SW: без --sig-cache, P42_FUNNEL и P42_UNIVERSE");
        }
        Some(crate::breakout::switches::init(&mut vs)?)
    } else {
        None
    };
    // TK-825 (`--ext-entries`): the signals are given by the file — everything that reads phase 1 (signal cache, funnel, switches, universe, dumps of signals and levels) is not applicable.
    // TK-1115 (list lane): the feature filter (`fa/fo/fv`, `--ftab`) is NOT in that list — it works after phase 1 on the signals' keys `(sym, sig_ms)` and rebuilt filtered tables byte-equal on ext signals (y10, m03, `h3n`)
    if ctx.ext.is_some() {
        let on = [
            (ctx.has_sig_cache, "--sig-cache"),
            (env.funnel.is_some(), "P42_FUNNEL"),
            (env.sw, "P42_SW"),
            (env.universe.is_some(), "P42_UNIVERSE"),
            (env.sigsx_only, "P42_SIGSX_ONLY"),
            (env.sigs.is_some(), "P42_SIGS"),
            (env.sigsx.is_some(), "P42_SIGSX"),
            (env.exc.is_some(), "P42_EXC"),
            (env.levels, "P42_LEVELS"),
            (env.watch, "P42_WATCH"),
            (env.detail, "P42_DETAIL"),
            (env.pdiag, "P42_PDIAG"),
        ];
        if let Some((_, k)) = on.iter().find(|(f, _)| *f) {
            bail!("--ext-entries несовместим с {k}");
        }
    }
    if vs.iter().any(|(_, p)| p.sig.lv.bt) {
        if n_ex == 0 {
            bail!(
                "bt (шаг цены биржи (Binance USD-M)): нет файла {} рядом с .b42 или в нём нет монет задания",
                data::EX_TICKS_FILE
            );
        }
        let miss: Vec<&str> = syms
            .iter()
            .filter(|s| !s.has_ex_ticks())
            .map(|s| s.name.as_str())
            .collect();
        eprintln!(
            "bt: шаг биржи (Binance USD-M) у {n_ex} монет; без шага биржи (прежний шаг) {}: {}",
            miss.len(),
            miss.join(",")
        );
    }
    if keep_orders {
        // TK-743: order log — for all variants of the job; the computation and `trades.csv` do not depend on the key
        for (_, p) in &mut vs {
            p.exit.keep_orders = true;
        }
    }
    // §13.21: table of candidate features — once, only the columns named in `fa`; a table error — before the heavy phase 1
    let mut want: Vec<&str> = vs
        .iter()
        .filter(|(_, p)| p.filt.on())
        .map(|(_, p)| p.filt.name.as_str())
        .collect();
    want.sort_unstable();
    want.dedup();
    // TK-883 (`--ftab @hot`): the column `h3` is computed by the engine from its trade source after phase 1 (below), no CSV
    let live_hot = ftab.is_some_and(|p| p.as_os_str() == LIVE_HOT);
    // TK-886 (В-256): the live table also has `s0004` (night skip 00–03 GMT+4) and `h3n` (hot OR night); `s0004` alone reads no trade day. TK-885: + `s1` (size-up flag, own 1-minute bars)
    if live_hot
        && want
            .iter()
            .any(|w| !["h3", "s0004", "h3n", "s1"].contains(w))
    {
        bail!(
            "--ftab {LIVE_HOT}: считает только столбцы h3, s0004, h3n, s1, в вариантах fa={want:?}"
        );
    }
    let tab: Option<FeatTab> = if want.is_empty() || live_hot {
        None
    } else {
        let Some(path) = ftab else {
            bail!("варианты с фильтром признаков (fa/fo/fv) требуют --ftab <csv>");
        };
        let idx: HashMap<&str, u16> = syms
            .iter()
            .enumerate()
            .map(|(i, s)| (s.name.as_str(), i as u16))
            .collect();
        let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
        let t = FeatTab::parse(&text, &idx, &want).with_context(|| path.display().to_string())?;
        eprintln!(
            "таблица признаков: строк {} (монеты задания), столбцов {} за {:.1} с",
            t.rows(),
            want.len(),
            t0.elapsed().as_secs_f64()
        );
        Some(t)
    };
    fs::create_dir_all(out)?;
    // TK-806 (D8): the `P42_*` environment read by the engine — next to the run
    fs::write(out.join("run-env.json"), env.json().to_string())?;
    // TK-683: timing of the call stages — into the log (does not affect the result)
    let t_parsed = t0.elapsed().as_secs_f64();
    // phase 1 jobs: distinct (SigCfg, side)
    let sides = env.sides.clone();
    let (jobs, job_idx) = phase1_jobs(&vs, &sides);
    let t_store = t0.elapsed().as_secs_f64();
    // TK-754: universe of candidates for the interactive funnel — one variant, one side, no signal cache and feature filter; without `P42_UNIVERSE` nothing changes
    if let Some(v) = &env.universe {
        if vs.len() != 1 || sides.len() != 1 || ctx.has_sig_cache || funnel::on() || tab.is_some() {
            bail!("P42_UNIVERSE: один вариант, одна сторона (P42_SIDES), без --sig-cache, P42_FUNNEL и фильтра признаков");
        }
        return crate::breakout::universe::run(
            v,
            syms,
            &vs,
            sides[0],
            src,
            threads,
            out,
            env.universe_stat,
        );
    }
    eprintln!(
        "фаза 1: монет {}, заданий сигналов {}",
        syms.len(),
        jobs.len()
    );
    eprintln!("{}", data::fund_line(syms));
    // TK-607 (L2): jobs with an entry in the signal cache do not go through phase 1; the others are computed as before
    let t_sc_open = t0.elapsed().as_secs_f64();
    let (keys, mut sigs, mut ctr, todo) = match ctx.ext {
        // TK-825: the signals are file rows; `todo` is empty — phase 1, the signal cache and the signal memory are not touched
        Some(rows) => {
            let ExtPhase1 { sigs, ctr, stats } = ext_phase1(rows, syms, src, &jobs, threads)?;
            fs::write(
                out.join("ext-entries.json"),
                ext_stat_json(&stats).to_string(),
            )?;
            (vec![None; jobs.len()], sigs, ctr, Vec::new())
        }
        None => cached_sigs(ctx, &jobs),
    };
    let t_sc_read = t0.elapsed().as_secs_f64();
    eprintln!(
        "этапы до фазы 1, с от старта: варианты и таблица {t_parsed:.2}, склад сделок {t_store:.2}, кэш сигналов открыт {t_sc_open:.2}, прочитан {t_sc_read:.2}"
    );
    count_sigs(ctx, &jobs, &todo, threads, (&mut sigs, &mut ctr));
    // TK-800 (`ez`): width of the signal zone — the signal cache and the memory of the resident engine do not store it; the same `zone_at` that gave the signal
    for (v, (cfg, _)) in sigs.iter_mut().zip(&jobs) {
        for sg in v.iter_mut().filter(|sg| sg.lx == 0) {
            sg.zone = zone_at(&syms[usize::from(sg.sym)], cfg, sg.t as usize).unwrap_or(0);
        }
    }
    // TK-883 (`--ftab @hot`): the live column over the signals of phase 1; dumped to `ftab-live.csv` (sym, sig_ms, h3, n60, nc24) for the parity check against a precomputed table
    let tab = if live_hot && !want.is_empty() {
        let tape = want.iter().any(|w| *w != "s0004" && *w != "s1");
        let t = FeatTab::live_cols(&sigs, syms, src, tape);
        write_live_hot(out, syms, &sigs, &t)?;
        eprintln!("таблица признаков (живой h3): строк {}", t.rows());
        Some(t)
    } else {
        tab
    };
    print_phase1_diag(&vs, &ctr);
    let ls = src.stat.lock().map(|g| g.clone()).unwrap_or_default();
    eprintln!(
        "фаза 1 готова за {:.1} с; файлов {}, строк {}, не по порядку {}, вне суток {}, плохих строк {}, ошибок {}",
        t0.elapsed().as_secs_f64(),
        ls.files,
        ls.rows,
        ls.unsorted_files,
        ls.out_of_day,
        ls.bad_rows,
        ls.errors
    );
    eprintln!("{}", mem_line("после фазы 1"));
    if let Some(st) = &store {
        eprintln!("{}", st.summary());
    }
    keep_sigs(ctx, ls.errors == 0, (&jobs, &keys, &todo), &sigs, &ctr);
    // TK-775: values of the switches of the candidate minutes (phase 1)
    let sw_map = if sw_live.is_some() {
        crate::breakout::switches::take(syms)
    } else {
        HashMap::new()
    };
    // phase 2: portfolio and outcomes — jobs (variant, side) in parallel
    let tasks: Vec<(usize, Side)> = (0..vs.len())
        .flat_map(|i| sides.iter().map(move |&sd| (i, sd)))
        .collect();
    // TK-683: warm-up of the days of trades. The variant threads go through the signals in the same order and wait for the same days to be parsed, one after another
    // (on a batch of 400 variants — two thirds of the phase 2 time). Before phase 2 several variants, taken evenly from the list, are gone through
    // over the coins in parallel (outcomes are discarded): different threads parse different days. The warm-up does not affect the result of the variants;
    // with few jobs per thread the extra passes do not pay off.
    if threads > 1 && tasks.len() >= 4 * threads && !env.sigsx_only {
        warm_days(ctx, &vs, &tasks, (&job_idx, &sigs), threads);
    }
    // TK-1051: the price step of `rm` / `mk` / `e2t`… variants is the GCD of the 7 days before the entry: those days are parsed (or their sidecars read) in parallel here,
    // not one after another inside the few workers of a small batch. The steps are memoized by the source — the result of the variants does not change.
    if threads > 1 && !env.sigsx_only && vs.iter().any(|(_, p)| needs_tick(p)) {
        prefetch_ticks(ctx, &vs, &tasks, (&job_idx, &sigs), threads);
    }
    let done = std::sync::atomic::AtomicUsize::new(0);
    let total = tasks.len();
    let (run_ns, write_ns) = (
        std::sync::atomic::AtomicU64::new(0),
        std::sync::atomic::AtomicU64::new(0),
    );
    let t_ph2 = std::time::Instant::now();
    let warm_ns = (
        src.load_ns.load(std::sync::atomic::Ordering::Relaxed),
        src.wait_ns.load(std::sync::atomic::Ordering::Relaxed),
    );
    // TK-683: `P42_WIDE=<рабочих фазы 2>` (not less than `threads`): the days that do not fit into `--cap-gb` are parsed by every wave of variants
    // anew — the wider the wave, the fewer parses; `threads` workers still compute at the same time. Does not affect the result.
    let wide = env.wide.map_or(threads, |w| w.max(threads));
    if wide > threads {
        eprintln!("фаза 2: рабочих {wide}, считают одновременно {threads} (P42_WIDE)");
    }
    let parts = par_map_wide(
        &tasks,
        wide,
        threads,
        |&(vi, side)| -> Result<(usize, Side, String, serde_json::Value)> {
            let (id, p) = &vs[vi];
            let dir = out.join(id);
            fs::create_dir_all(&dir)?;
            let Some(&j) = job_idx.get(&(p.sig.clone(), side)) else {
                bail!("{id}: нет задания сигналов");
            };
            // TK-775 (`P42_SW`): portfolio and dumps — over the signals passed at their own values of the switches (as a run without `P42_SW`)
            let sw_sigs;
            let base: &[TSig] = match &sw_live {
                Some(lv) => {
                    sw_sigs = crate::breakout::switches::live_sigs(&sigs[j], &sw_map, lv);
                    &sw_sigs
                }
                None => &sigs[j],
            };
            // §13.21: feature filter — a candidate is dropped before the portfolio; the dumps below stay over the full stream of candidates
            let mut fstat = None;
            let filtered;
            let mut skip = None;
            let port_sigs: &[TSig] = match (&tab, p.filt.on()) {
                (Some(t), true) => {
                    let c = t.col(&p.filt.name).context("нет столбца признака")?;
                    let (hi, fv) = (p.filt.hi == Some(true), p.filt.v.unwrap_or(0.0));
                    if p.filt.fu {
                        // TK-870 (`fu`): the dropped candidates stay in the stream, `run_tick` uses up their level
                        let (set, st) = skip_set(base, t, c, hi, fv);
                        fstat = Some(st);
                        skip = Some(set);
                        base
                    } else {
                        let (v, st) = filter_sigs(base, t, c, hi, fv);
                        fstat = Some(st);
                        filtered = v;
                        &filtered
                    }
                }
                _ => base,
            };
            // `P42_SIGSX_ONLY` (§13.18, v20): the day grid is longer than the window of trades (COUNT_DAYS), the portfolio is not computed — only signals and dumps.
            let t_run = std::time::Instant::now();
            let r = if env.sigsx_only {
                TickResult::empty()
            } else {
                run_tick_skip(
                    syms,
                    port_sigs,
                    side,
                    (&p.exit, &p.port),
                    src,
                    (RunOpts::of(p), skip.as_ref()),
                )
            };
            run_ns.fetch_add(
                t_run.elapsed().as_nanos() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
            // TK-1108 (`P42_XTABLE=<dir>`): the per-signal table of this entry config for the grid engine (`breakout xgrid`); P42_XWIN window id, P42_XOWN `lo,hi` owned days,
            // P42_XHORIZON_H hours of tape per lot (default 72), P42_XGRAPH the graph path for the record, P42_XCELLS cell lines whose engine result is written beside the table
            if let Ok(xd) = std::env::var("P42_XTABLE") {
                let own = std::env::var("P42_XOWN").unwrap_or_default();
                let (lo, hi) = own.split_once(',').unwrap_or(("", ""));
                let hz: i64 = std::env::var("P42_XHORIZON_H")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(72);
                crate::breakout::xgrid::table::hook(
                    Path::new(&xd),
                    id,
                    &crate::breakout::xgrid::table::BuildIn {
                        syms,
                        src,
                        side,
                        p,
                        sigs: port_sigs,
                        skip: skip.as_ref(),
                        window: std::env::var("P42_XWIN").unwrap_or_default(),
                        own: (lo.to_string(), hi.to_string()),
                        graph: std::env::var("P42_XGRAPH").unwrap_or_default(),
                        entry_line: id.clone(),
                        horizon_ms: hz * 3_600_000,
                        base: xbase,
                        cells: std::env::var("P42_XCELLS")
                            .ok()
                            .filter(|v| !v.is_empty())
                            .map(std::path::PathBuf::from),
                    },
                )?;
            }
            if let Some(c) = &xbatch {
                c.add(vi, (id.as_str(), p, side), port_sigs, skip.as_ref());
            }
            let t_write = std::time::Instant::now();
            write_outputs(&dir, syms, side, &r)?;
            write_ns.fetch_add(
                t_write.elapsed().as_nanos() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
            write_extras(ctx, &dir, (side, p, base), &r)?;
            if env.watch {
                write_watch(&dir, syms, side, ctr[j].watch.as_deref().unwrap_or(&[]))?;
            }
            if let Some(lv) = &sw_live {
                let free = crate::breakout::switches::free(&p.port);
                let fr = run_tick(syms, &sigs[j], side, &p.exit, &free, src, RunOpts::of(p));
                crate::breakout::switches::write(&dir, syms, side, p, lv, &sw_map, &fr)?;
                // trades without portfolio limits and their signals — in the formats of the run (`sw/<сторона>-trades.csv`, `sw/<сторона>-sigsx.csv`)
                let swd = dir.join("sw");
                fs::create_dir_all(&swd)?;
                write_outputs(&swd, syms, side, &fr)?;
                let keys: std::collections::HashSet<(u16, u32, i64)> = fr
                    .trades
                    .iter()
                    .map(|x| (x.sym, x.level, x.sig_ms))
                    .collect();
                let fs_sigs: Vec<TSig> = sigs[j]
                    .iter()
                    .filter(|s| keys.contains(&(s.sym, s.level, s.ms)))
                    .copied()
                    .collect();
                write_sigsx(&swd, syms, side, p, &fs_sigs, (0, usize::MAX))?;
            }
            if env.detail {
                write_detail(&dir, syms, side, p, &r)?;
            }
            let (row, meta) = variant_row(id, (side, p), &r, &ctr[j], (base.len(), fstat));
            let k = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            eprintln!(
                "[{k}/{total}] {id} {}  {:.0} с",
                side.name(),
                t0.elapsed().as_secs_f64()
            );
            Ok((vi, side, row, meta))
        },
    );
    write_summary(out, &vs, parts)?;
    if let Some(c) = xbatch {
        c.finish(syms, src, xbase, threads)?;
    }
    let total = vs.len();
    let ls = src.stat.lock().map(|g| g.clone()).unwrap_or_default();
    eprintln!(
        "готово: {total} вариантов, {:.1} с; файлов прочитано {}, ошибок загрузки {}",
        t0.elapsed().as_secs_f64(),
        ls.files,
        ls.errors
    );
    {
        use std::sync::atomic::Ordering::Relaxed;
        let s = |ns: u64| ns as f64 / 1e9;
        eprintln!(
            "фаза 2: стена {:.1} с; по потокам, с: варианты (портфель и исходы, с сутками) {:.1}, из них разбор суток {:.1} и ожидание суток и разрешения {:.1}; запись основных файлов {:.1}",
            t_ph2.elapsed().as_secs_f64(),
            s(run_ns.load(Relaxed)),
            s(src.load_ns.load(Relaxed) - warm_ns.0),
            s(src.wait_ns.load(Relaxed) - warm_ns.1),
            s(write_ns.load(Relaxed))
        );
    }
    match src.move_memo() {
        Some(m) => eprintln!("{}", m.summary()),
        None => eprintln!("память исходов: выключена (P42_MEMO=0)"),
    }
    if src.evicted() {
        eprintln!("сутки сверх памяти: были вытеснения");
    }
    if let Some(st) = &store {
        eprintln!("{}", st.summary());
    }
    eprintln!("{}", mem_line("в конце"));
    if ls.errors > 0 {
        bail!("ошибок загрузки: {}", ls.errors);
    }
    Ok(())
}

/// TK-825: counters of the rows of the external-entry file by side — `ext-entries.json` of the run directory.
fn ext_stat_json(stats: &[(Side, super::ExtStat)]) -> serde_json::Value {
    let mut m = serde_json::Map::new();
    for (side, st) in stats {
        m.insert(
            side.name().into(),
            serde_json::json!({
                "rows": st.rows, "signals": st.used, "no_day": st.no_day, "no_trade_before_sig_ms": st.no_trade,
            }),
        );
    }
    m.into()
}

/// Variants of the call: rows of the `variants` file (empty ones and `#…` are skipped) on top of the base `base`.
fn read_variants(variants: &Path, base: &Params) -> Result<Vec<(String, Params)>> {
    let text = fs::read_to_string(variants).with_context(|| variants.display().to_string())?;
    let mut vs: Vec<(String, Params)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        vs.push(parse_variant_on(line, base).with_context(|| line.to_string())?);
    }
    if vs.is_empty() {
        bail!("нет вариантов");
    }
    Ok(vs)
}

/// Phase 1 jobs: distinct `(SigCfg, сторона)` of the variants in order of first appearance and their numbers.
#[allow(clippy::type_complexity)]
fn phase1_jobs(
    vs: &[(String, Params)],
    sides: &[Side],
) -> (Vec<(SigCfg, Side)>, HashMap<(SigCfg, Side), usize>) {
    let mut job_idx: HashMap<(SigCfg, Side), usize> = HashMap::new();
    let mut jobs: Vec<(SigCfg, Side)> = Vec::new();
    for (_, p) in vs {
        for &side in sides {
            let k = (p.sig.clone(), side);
            if !job_idx.contains_key(&k) {
                job_idx.insert(k.clone(), jobs.len());
                jobs.push(k);
            }
        }
    }
    (jobs, job_idx)
}

/// Jobs from the signal cache (TK-607) and from the memory of the resident engine (TK-778); the others — into `todo` (to be computed in phase 1).
#[allow(clippy::type_complexity)]
fn cached_sigs(
    ctx: &Ctx,
    jobs: &[(SigCfg, Side)],
) -> (
    Vec<Option<String>>,
    Vec<Vec<TSig>>,
    Vec<TickCtr>,
    Vec<usize>,
) {
    let sigcache = ctx.sigcache;
    let keys: Vec<Option<String>> = jobs
        .iter()
        .map(|(cfg, side)| sigcache.as_ref().and_then(|c| c.key(cfg, *side)))
        .collect();
    let mut sigs: Vec<Vec<TSig>> = vec![Vec::new(); jobs.len()];
    let mut ctr: Vec<TickCtr> = vec![TickCtr::default(); jobs.len()];
    let mut todo: Vec<usize> = Vec::new();
    for (j, key) in keys.iter().enumerate() {
        match key
            .as_deref()
            .zip(sigcache.as_ref())
            .and_then(|(k, c)| c.get(k))
        {
            Some((s, c)) => (sigs[j], ctr[j]) = (s, c),
            // TK-778: resident engine — the signals of the job from the memory of earlier requests
            None => match ctx
                .sigmem
                .and_then(|m| m.lock().ok().and_then(|g| g.get(&jobs[j]).cloned()))
            {
                // pass diagnostics — only for the computation of this request (as for the earlier statics, TK-809)
                Some((s, c)) => {
                    (sigs[j], ctr[j]) = (s, c);
                    ctr[j].diag = Default::default();
                }
                None => todo.push(j),
            },
        }
    }
    (keys, sigs, ctr, todo)
}

/// Phase 1 over the `todo` jobs (coins in parallel): signals and counters of the jobs; the signals of a job — by `sort_tsigs`.
fn count_sigs(
    ctx: &Ctx,
    jobs: &[(SigCfg, Side)],
    todo: &[usize],
    threads: usize,
    (sigs, ctr): (&mut [Vec<TSig>], &mut [TickCtr]),
) {
    let (syms, src) = (ctx.syms, ctx.src);
    if !todo.is_empty() {
        let tjobs: Vec<(SigCfg, Side)> = todo.iter().map(|&j| jobs[j].clone()).collect();
        let idx: Vec<usize> = (0..syms.len()).collect();
        let parts = par_map(&idx, threads, |&i| {
            let mut outs: Vec<Vec<TSig>> = vec![Vec::new(); tjobs.len()];
            let c0 = TickCtr {
                watch: ctx.env.watch.then(Vec::new),
                ..TickCtr::default()
            };
            let mut ctrs: Vec<TickCtr> = vec![c0; tjobs.len()];
            signals_for_coin(&syms[i], i as u16, &tjobs, src, &mut outs, &mut ctrs);
            outs.into_iter().zip(ctrs).collect::<Vec<_>>()
        });
        for part in parts {
            for (k, (v, c)) in part.into_iter().enumerate() {
                sigs[todo[k]].extend(v);
                ctr[todo[k]].add(&c);
            }
        }
        for &j in todo {
            sort_tsigs(&mut sigs[j]);
        }
    }
}

/// Phase 1 log: counters of the level rules and candidates (only for the rules enabled in the variants).
fn print_phase1_diag(vs: &[(String, Params)], ctr: &[TickCtr]) {
    // TK-809 (audit E1): diagnostics of the candidate pass — the sum over the jobs computed in this call
    let dg = ctr.iter().fold(Diag::default(), |mut a, c| {
        a.add(&c.diag);
        a
    });
    if vs.iter().any(|(_, p)| p.sig.lv.pk || p.sig.lv.pp) {
        use std::sync::atomic::Ordering::Relaxed;
        eprintln!(
            "pk (§13.11): не родилось из-за предыстории {}, убито перепроверкой при смене версии {}, убито минутным проколом {}",
            crate::breakout::levels::PK_BIRTH_BLOCKED.load(Relaxed),
            crate::breakout::levels::PK_RETRO_KILLED.load(Relaxed),
            dg.pk_minute_killed
        );
    }
    if vs.iter().any(|(_, p)| p.sig.lv.lz || p.sig.fw_min > 0) {
        use std::sync::atomic::Ordering::Relaxed;
        let r = &dg.fw_reject;
        eprintln!(
            "TK-747: закол отменил пар {}; отсев кандидат-минут: ожидание fw {}, нет касания {}, проторговка {}, окно fx истекло {}; убито минутным проколом {}",
            crate::breakout::levels::LZ_CANCELLED.load(Relaxed),
            r[0],
            r[1],
            r[2],
            r[3],
            dg.pk_minute_killed
        );
    }
    if vs.iter().any(|(_, p)| p.sig.lv.kd != 0) {
        eprintln!(
            "TK-774: проколотый пивот (kd) отменил групп пивотов {}",
            crate::breakout::levels::KD_CANCELLED.load(std::sync::atomic::Ordering::Relaxed)
        );
    }
    if vs.iter().any(|(_, p)| p.sig.fq_min > 0 || p.sig.ra_pm > 0) {
        let (r, v) = (&dg.fq_reject, &dg.fq_diag);
        eprintln!(
            "TK-761: отсев кандидат-минут: нет проторговки fq {}, резкий подход ra {}; уровни fq: кандидат {}, прокол после проторговки {}, прокол без проторговки {}, отрыв после проторговки {}, отрыв без проторговки {}, жив — отсев fq на подходе {}, жив — отсева fq нет {}",
            r[0],
            r[1],
            v[0],
            v[1],
            v[2],
            v[3],
            v[4],
            v[5],
            v[6]
        );
    }
    if vs
        .iter()
        .any(|(_, p)| p.sig.wm == 1 && (p.sig.kc > 0 || p.sig.ov_m > 0))
    {
        let r = &dg.weak_reject;
        eprintln!(
            "TK-811: отсев кандидат-минут слабого пробоя: закол каскада kc {}, нет ноги с объёмом ov {}",
            r[0], r[1]
        );
    }
    if vs.iter().any(|(_, p)| p.sig.pb) {
        eprintln!(
            "pb (§13.13): уровней убито сделкой на уровне или за ним {}",
            dg.pb_killed
        );
    }
    if vs.iter().any(|(_, p)| p.sig.fresh_on()) {
        eprintln!(
            "свежий уровень (§13.14): кандидатов отвергнуто {} (по всем заданиям сигналов)",
            dg.fr_rejected
        );
    }
}

/// Computed jobs (`todo`) — into the signal cache and into the memory of the resident engine; on day load errors (`ok = false`) — no
/// (an error is indistinguishable from «no file»).
#[allow(clippy::type_complexity)]
fn keep_sigs(
    ctx: &Ctx,
    ok: bool,
    (jobs, keys, todo): (&[(SigCfg, Side)], &[Option<String>], &[usize]),
    sigs: &[Vec<TSig>],
    ctr: &[TickCtr],
) {
    if let Some(sc) = ctx.sigcache {
        // a day load error is indistinguishable from «no file»: on errors the entry is not stored
        if ok {
            for &j in todo {
                if let Some(k) = &keys[j] {
                    sc.put(k, &sigs[j], &ctr[j]);
                }
            }
        }
        eprintln!("{}", sc.summary());
    }
    // TK-778: signals of the computed jobs — into the memory of the resident engine (on load errors — no, as with the cache on disk)
    if let Some(m) = ctx.sigmem {
        if ok && !todo.is_empty() {
            if let Ok(mut g) = m.lock() {
                if g.len() + todo.len() > SIGMEM_MAX_JOBS {
                    g.clear();
                }
                for &j in todo {
                    g.insert(jobs[j].clone(), (sigs[j].clone(), ctr[j].clone()));
                }
            }
        }
    }
}

/// TK-683: warm-up of the days of trades — `WARM_VARIANTS` variants, taken evenly from the list, are gone through over the coins in parallel (outcomes are discarded).
#[allow(clippy::type_complexity)]
fn warm_days(
    ctx: &Ctx,
    vs: &[(String, Params)],
    tasks: &[(usize, Side)],
    (job_idx, sigs): (&HashMap<(SigCfg, Side), usize>, &[Vec<TSig>]),
    threads: usize,
) {
    let (syms, src) = (ctx.syms, ctx.src);
    let t1 = std::time::Instant::now();
    let n_scout = WARM_VARIANTS.min(tasks.len());
    let mut split: HashMap<usize, Vec<Vec<TSig>>> = HashMap::new();
    let mut scouts: Vec<(usize, Side, usize)> = Vec::new();
    for k in 0..n_scout {
        let (vi, side) = tasks[k * tasks.len() / n_scout];
        if let Some(&j) = job_idx.get(&(vs[vi].1.sig.clone(), side)) {
            split.entry(j).or_insert_with(|| {
                let mut by_sym: Vec<Vec<TSig>> = vec![Vec::new(); syms.len()];
                for s in &sigs[j] {
                    by_sym[s.sym as usize].push(*s);
                }
                by_sym.retain(|v| !v.is_empty());
                by_sym
            });
            scouts.push((vi, side, j));
        }
    }
    let items: Vec<(usize, Side, &Vec<TSig>)> = scouts
        .iter()
        .flat_map(|&(vi, side, j)| split[&j].iter().map(move |v| (vi, side, v)))
        .collect();
    par_map(&items, threads, |&(vi, side, v)| {
        // the memory for days has run out — further warm-up would only evict what is loaded
        if src.evicted() {
            return;
        }
        let p = &vs[vi].1;
        run_tick(syms, v, side, &p.exit, &p.port, src, RunOpts::of(p));
    });
    eprintln!(
        "разогрев суток сделок: {:.1} с, вариантов {}, проходов по монетам {}{}",
        t1.elapsed().as_secs_f64(),
        scouts.len(),
        items.len(),
        if src.evicted() {
            " (прерван: память под сутки исчерпана)"
        } else {
            ""
        }
    );
}

/// TK-1051: the variant asks `tick_at` (the price step from the trades before the entry): `rm`, `mk`, `e1t`, `e2t`, `gk`, `rre`.
pub(in crate::breakout) fn needs_tick(p: &Params) -> bool {
    let ex = &p.exit;
    p.mk > 0 || ex.rm > 0 || ex.e1t != 0 || ex.e2t > 0 || ex.gk > 0 || ex.rre > 0
}

/// TK-1051: the (coin, day) pairs whose full-day GCD steps `tick_at` reads for entries at `entry_ms` — the `MK_TICK_DAYS` days before each entry day;
/// distinct, ordered by day then coin (the earliest days first: they are the ones every later entry needs).
pub(in crate::breakout) fn lookback_days(
    entry_ms: impl Iterator<Item = (u16, i64)>,
) -> Vec<(u16, usize)> {
    let mut seen = std::collections::HashSet::new();
    for (sym, ms) in entry_ms {
        let d = ms.div_euclid(DAY_MS) as usize;
        for e in d.saturating_sub(MK_TICK_DAYS)..d {
            seen.insert((e, sym));
        }
    }
    let mut v: Vec<(u16, usize)> = seen.into_iter().map(|(e, s)| (s, e)).collect();
    v.sort_by_key(|&(s, e)| (e, s));
    v
}

/// TK-1051: prefetch of the lookback days' GCD steps of the variants that need a price step — over all threads before phase 2.
#[allow(clippy::type_complexity)]
fn prefetch_ticks(
    ctx: &Ctx,
    vs: &[(String, Params)],
    tasks: &[(usize, Side)],
    (job_idx, sigs): (&HashMap<(SigCfg, Side), usize>, &[Vec<TSig>]),
    threads: usize,
) {
    let (syms, src) = (ctx.syms, ctx.src);
    let t1 = Instant::now();
    let mut jobs: Vec<usize> = tasks
        .iter()
        .filter(|&&(vi, _)| needs_tick(&vs[vi].1))
        .filter_map(|&(vi, side)| job_idx.get(&(vs[vi].1.sig.clone(), side)).copied())
        .collect();
    jobs.sort_unstable();
    jobs.dedup();
    let pairs = lookback_days(
        jobs.iter()
            .flat_map(|&j| sigs[j].iter().map(|s| (s.sym, s.ms))),
    );
    par_map(&pairs, threads, |&(s, d)| {
        // the memory for days has run out (no sidecar yet): further parsing would only evict what is loaded
        if !src.evicted() {
            src.gcd_steps(&syms[s as usize].name, d);
        }
    });
    eprintln!(
        "предзагрузка шагов цены: {:.1} с, суток монет {}{}",
        t1.elapsed().as_secs_f64(),
        pairs.len(),
        if src.evicted() {
            " (прервана: память под сутки исчерпана)"
        } else {
            ""
        }
    );
}

/// Result files by keys and environment: orders and setups, funnel, entry refusals, maker, volume stop, signals, exceptions, levels.
fn write_extras(
    ctx: &Ctx,
    dir: &Path,
    (side, p, base): (Side, &Params, &[TSig]),
    r: &TickResult,
) -> Result<()> {
    let (syms, src, env) = (ctx.syms, ctx.src, ctx.env);
    if p.exit.keep_orders {
        write_orders(dir, syms, side, r)?;
        // TK-825: external entries have no engine levels (`level` is a file row number) — no setup
        if ctx.ext.is_none() {
            write_setup(dir, syms, side, p, base, r)?;
        }
    }
    if funnel::on() {
        write_funnel(dir, syms, side, base, r)?;
    }
    if p.exit.tape_entry() {
        write_entry_rej(dir, syms, side, r)?;
    }
    if p.mk > 0 || p.exit.e1t != 0 {
        write_maker(dir, side, r)?;
    }
    if p.exit.vf > 0 {
        write_vstop(dir, syms, side, r)?;
    }
    if let Some(days) = env.sigs {
        write_sigs(dir, syms, side, base, &p.exit, src, days)?;
    }
    if let Some(days) = env.sigsx {
        write_sigsx(dir, syms, side, p, base, days)?;
    }
    if let Some((hz, w)) = env.exc {
        write_exc(dir, syms, side, base, &p.exit, src, hz, w)?;
    }
    if env.levels {
        write_levels(dir, syms, side, p)?;
    }
    if env.pdiag {
        super::pdiag::write_pdiag(dir, syms, side, p, src, r)?;
    }
    Ok(())
}

/// Row of `summary.csv` and the side section in the `meta.json` of the variant: trades, stops, P&L, portfolio refusals and counters of the enabled rules.
fn variant_row(
    id: &str,
    (side, p): (Side, &Params),
    r: &TickResult,
    c: &TickCtr,
    (n_base, fstat): (usize, Option<FilterStat>),
) -> (String, serde_json::Value) {
    let n = r.trades.len();
    let stops = r
        .trades
        .iter()
        .filter(|x| x.kind == crate::breakout::trade::ExitKind::HardStop)
        .count();
    let total_net: f64 = r.daily.iter().sum();
    let ma = mean(&r.daily[..HALF_DAYS]);
    let mb = mean(&r.daily[HALF_DAYS..]);
    let row = format!(
        "{id},{},{n},{:.3},{:.4},{:.4},{:.4}",
        side.name(),
        total_net,
        ma,
        mb,
        if n > 0 { stops as f64 / n as f64 } else { 0.0 }
    );
    let mut meta = serde_json::json!({
        "trades": n, "hard_stops": stops, "net_total": total_net,
        "rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]": r.rej,
        "signals_AB": c.signals, "cand_minutes": c.cands,
        "missing_days": c.missing_days, "signals_total": n_base,
    });
    if p.sig.ap != 0 {
        meta["ap_wrong_signals"] = c.ap_wrong.into();
    }
    if p.filt.fu {
        meta["fu_[level_used_up,no_entry]"] = serde_json::json!(r.fu);
    }
    if p.exit.rm > 0 {
        meta["rtm_[filled,given_up,other_exit,standing_at_end,marketable]"] =
            serde_json::json!(r.rtm);
    }
    if let Some(st) = fstat {
        meta["filter_[cands,dropped,no_key,no_value]"] =
            serde_json::json!([st.cands, st.dropped, st.no_key, st.no_value]);
    }
    if p.exit.split() {
        meta["lot2_[now,later,cancelled,rejected]"] = serde_json::json!(r.lot2);
    }
    if p.exit.lq > 0 {
        meta["lq_no_part_filled"] = r.lq_none.into();
        meta["lq_deep_unknown"] = r.lq_deep0.into();
    }
    if p.exit.xe > 0 {
        meta["xe_[no_row,before_entry,after_anchor_exit,no_print,entered]"] =
            serde_json::json!(r.xe);
    }
    if p.exit.xx > 0 {
        meta["xx_[row,no_row]"] = serde_json::json!(r.xx);
    }
    if p.exit.xk > 0 {
        meta["xk_[skipped,traded]"] = serde_json::json!(r.xk);
    }
    if p.exit.x2c > 0 {
        meta["x2c_[cancelled,late,no_row]"] = serde_json::json!(r.x2c);
    }
    if p.exit.xbe > 0 {
        meta["xbe_[lots_armed,lots_beyond_entry,setups_no_row]"] = serde_json::json!(r.xbe);
    }
    if p.port.sre > 0 {
        meta["sre_[signals,no_approach,rejected,no_outcome,entered]"] = serde_json::json!(r.sre);
    }
    if p.exit.rre > 0 {
        meta["rre_[found,no_break_or_fill,base_open_at_fill,rejected,no_outcome,entered]"] =
            serde_json::json!(r.rre);
    }
    if p.exit.x2 > 0 {
        meta["x2_[no_row,before_lot1,after_lot1_exit,no_print,external_taken,line_no_addon]"] =
            serde_json::json!(r.x2);
    }
    if p.exit.nx_m > 0 || p.exit.sl_m > 0 || p.exit.cs_w > 0 {
        meta["lvl_stop_[floored,clamped]"] = serde_json::json!(r.floor);
    }
    if p.port.pr != 0 || p.port.pw_ms != 0 {
        meta["prio_[windows,multi,order_changed,late_fill,late_rej,same_ms_moved]"] =
            serde_json::json!(r.prio);
    }
    if p.ek > 0 {
        meta["ek_[filled,expired,touched,rejected,not_placed]"] = serde_json::json!(r.ek);
    }
    if p.xb > 0 {
        meta["xb_[filled,expired,rejected]"] = serde_json::json!(r.xb);
    }
    if p.sig.fg_m > 0 {
        meta["fg_[susp_pk,susp_pb,susp_ban,resumed]"] = serde_json::json!(c.fg);
    }
    if p.sig.sw > 0 {
        meta["sw_[pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals]"] =
            serde_json::json!(c.diag.sw);
    }
    if p.sig.sw > 0 {
        meta["sw_sig_[level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded]"] =
            serde_json::json!(r.sw_rej);
    }
    if p.exit.tape_entry() {
        let n_of = |w: EntryRej| r.entry_rej.iter().filter(|x| x.3 == w).count();
        meta["entry_rej_[beyond,stale]"] =
            serde_json::json!([n_of(EntryRej::Beyond), n_of(EntryRej::Stale)]);
    }
    (row, meta)
}

/// `meta.json` of each variant (fingerprint + side sections) and `summary.csv` (rows in the order of the jobs).
#[allow(clippy::type_complexity)]
fn write_summary(
    out: &Path,
    vs: &[(String, Params)],
    parts: Vec<Result<(usize, Side, String, serde_json::Value)>>,
) -> Result<()> {
    let mut metas: Vec<serde_json::Map<String, serde_json::Value>> = vs
        .iter()
        .map(|(id, p)| {
            let mut m = serde_json::Map::new();
            m.insert("id".into(), id.clone().into());
            m.insert("params".into(), fingerprint(p).into());
            m
        })
        .collect();
    let mut rows: Vec<String> = Vec::new();
    for part in parts {
        let (vi, side, row, meta) = part?;
        rows.push(row);
        metas[vi].insert(side.name().into(), meta);
    }
    for ((id, _), m) in vs.iter().zip(metas) {
        fs::write(
            out.join(id).join("meta.json"),
            serde_json::to_string_pretty(&m)?,
        )?;
    }
    let mut summary =
        String::from("variant,side,trades,net_total,mean_day_A,mean_day_B,stop_share\n");
    for line in rows {
        summary.push_str(&line);
        summary.push('\n');
    }
    fs::write(out.join("summary.csv"), summary)?;
    Ok(())
}

/// TK-885: + `m3`, `s1` (3-day rise, size-up flag) and `zm` — the size factor of the key (`S1_SIZE` if `s1 = 1`, else 1) for the bot's sizing of the line.
/// TK-883: `<out>/ftab-live.csv` — the live columns of `--ftab @hot` per signal key, in the order of the first appearance (the same layout as the `h3` part of a TK-878 table).
fn write_live_hot(out: &Path, syms: &[data::Sym], sigs: &[Vec<TSig>], t: &FeatTab) -> Result<()> {
    fs::create_dir_all(out)?;
    let (h, a, b, m, s1) = (
        t.col("h3").context("h3")?,
        t.col("n60").context("n60")?,
        t.col("nc24").context("nc24")?,
        t.col("m3").context("m3")?,
        t.col("s1").context("s1")?,
    );
    // TK-886: the night flag and the hot-or-night column, appended after the TK-883 columns
    let (nt, hn) = (
        t.col("s0004").context("s0004")?,
        t.col("h3n").context("h3n")?,
    );
    let mut seen = std::collections::HashSet::new();
    let mut text = String::from("sym,sig_ms,n60,nc24,h3,s0004,h3n,m3,s1,zm\n");
    let cell = |c: usize, sg: &TSig| {
        let x = t.value(c, sg.sym, sg.ms).unwrap_or(f64::NAN);
        if x.is_nan() {
            String::new()
        } else {
            x.to_string()
        }
    };
    for sg in sigs.iter().flatten() {
        if seen.insert((sg.sym, sg.ms)) {
            let zm = if t.value(s1, sg.sym, sg.ms) == Some(1.0) {
                S1_SIZE
            } else {
                1.0
            };
            text.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{}\n",
                syms[usize::from(sg.sym)].name,
                sg.ms,
                cell(a, sg),
                cell(b, sg),
                cell(h, sg),
                cell(nt, sg),
                cell(hn, sg),
                cell(m, sg),
                cell(s1, sg),
                zm
            ));
        }
    }
    fs::write(out.join("ftab-live.csv"), text)?;
    Ok(())
}
