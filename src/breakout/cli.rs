//! `alpha breakout convert|run|hand` (П-42). `run` reads the `.b42` cache, computes variants in parallel (the shared
//! levels and signals — once per key), writes per variant: `<out>/<id>/<side>-trades.csv`, `<side>-daily.csv`,
//! `meta.json`; the shared `<out>/summary.csv`.

use super::data::{self, Sym, HALF_DAYS, START_DAY};
use super::fingerprint::fingerprint;
use super::levels::{build_levels, Level};
use super::params::{parse_variant, LevelCfg, Params, SigCfg};
use super::portfolio::{self, settle, PortResult};
use super::sigcache::SigCacheOpts;
use super::signals::{scan, sort_sigs, Sig, SigCtr};
use super::store::StoreOpts;
use super::trade::simulate;
use super::{par_map, Side};
use anyhow::{bail, Context, Result};
use clap::Subcommand;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::hash::Hash;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

#[derive(Debug, Subcommand)]
pub enum BreakoutCommand {
    /// A directory `<SYM>/<день>.csv` + `funding.csv` → the cache `<SYM>.b42` (once; rerun — when funding has been topped up).
    Convert {
        #[arg(long)]
        src: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
    },
    /// Variants from a file (`<id> ключ=значение …` per line) → trades, daily P&L, counters.
    Run {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        variants: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
        /// A comma-separated list of symbols (checks on a small set); by default — all.
        #[arg(long)]
        symbols: Option<String>,
    },
    /// Step B (§13.2): the same variants, but the signal, entry and exits — from Binance aggTrades trades.
    Tick {
        #[arg(long)]
        cache: PathBuf,
        /// A directory `<МОНЕТА>/<МОНЕТА>-aggTrades-<день>.zip`.
        #[arg(long)]
        trades: PathBuf,
        #[arg(long)]
        variants: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long)]
        symbols: Option<String>,
        /// Memory limit of the unpacked-days cache, GB.
        #[arg(long, default_value_t = 24)]
        cap_gb: usize,
        /// §13.21: a table of candidate features `sym,sig_ms,<признак>,…` for the filters `fa/fo/fv`.
        #[arg(long)]
        ftab: Option<PathBuf>,
        /// TK-607 (L1): a store of parsed trade days (`<МОНЕТА>/<МОНЕТА>-<дата>.tk`): the first read of a day writes the file, after that —
        /// reading without `unzip` and CSV. Without the key — the old path.
        #[arg(long)]
        tick_store: Option<PathBuf>,
        /// Cap of the store volume, GB (when reached, the store is only read).
        #[arg(long, default_value_t = 3)]
        tick_store_cap_gb: u64,
        /// Writing to the store stops when the free space on its disk is below this, GB.
        #[arg(long, default_value_t = 5)]
        tick_store_min_free_gb: u64,
        /// TK-607 (L2): the phase 1 signal cache by `(SigCfg, сторона)`; written and read only when the key matches (binary, grid, coins, `.b42`,
        /// all the daily zips of the window). Writing stops when free space < `--tick-store-min-free-gb`.
        #[arg(long)]
        sig_cache: Option<PathBuf>,
        /// TK-743: the order log of the trades — next to `<side>-trades.csv` the files `<side>-orders.csv` (all entry and exit orders: placed / moved / filled / cancelled) and
        /// `<side>-setup.csv` (the setup levels of each trade). Trades and money are the same byte for byte; without the key there are no files.
        #[arg(long)]
        keep_orders: bool,
        /// TK-776: the block graph `graph.json` v1 — the base of the variants instead of the showcase; the keys of the variant line go on top of the blocks.
        #[arg(long)]
        graph: Option<PathBuf>,
        /// TK-825: external entries `id,sym,sig_ms,side,lp_e8` instead of the phase 1 signals (audit zeros): each line is a signal, then the usual `run_tick` path; without the key the output is as before.
        #[arg(long)]
        ext_entries: Option<PathBuf>,
    },
    /// TK-790: the joint grid of П-42 §13.84 entries in one pass over the window (cells in `cells.bin`; `--dump` — the cells' trades for the byte-for-byte gate).
    Grid {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        trades: PathBuf,
        #[arg(long)]
        symbols: Option<String>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
        #[arg(long, default_value_t = 24)]
        cap_gb: usize,
        #[arg(long)]
        tick_store: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        tick_store_cap_gb: u64,
        #[arg(long, default_value_t = 5)]
        tick_store_min_free_gb: u64,
        #[arg(long)]
        graph: PathBuf,
        /// A file of level sets: a line `<id> tf=… k=… d=… n_bounce=… tau=… [lz=0]`.
        #[arg(long)]
        levels: PathBuf,
        /// A range of entry days `lo:hi` (days from the window's T0, inclusive); repeatable.
        #[arg(long = "seg")]
        segs: Vec<String>,
        /// A cells file for the trade dump (a line `<метка> <id набора> e e2 natr t1h t24 win`, axis indexes).
        #[arg(long)]
        dump: Option<PathBuf>,
    },
    /// TK-778: a resident engine of one window — minute bars, store and signals in memory; `breakout tick …` requests with the same window data — through a Unix socket
    /// (`tools/p42/tk700_holdout.py`, `P42_ENGINE_SERVE`). The request's files are the same bytes as for `breakout tick`.
    Serve {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        trades: PathBuf,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long)]
        symbols: Option<String>,
        /// Memory limit of the parsed trade days, GB (does not affect the result).
        #[arg(long, default_value_t = 4)]
        cap_gb: usize,
        #[arg(long)]
        tick_store: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        tick_store_cap_gb: u64,
        #[arg(long, default_value_t = 5)]
        tick_store_min_free_gb: u64,
        /// The Unix socket of requests (appears when the data are loaded).
        #[arg(long)]
        sock: PathBuf,
        /// Idle time without requests, s, after which the process exits.
        #[arg(long, default_value_t = 1800)]
        idle_s: u64,
        /// The machine's free memory (MemAvailable), GB, below which the process exits without a request.
        #[arg(long, default_value_t = 8)]
        min_avail_gb: u64,
    },
    /// TK-776 V2: the catalog of the block kinds of the v2 graph (sockets, outputs, keys: default and «off») — the page's `catalog.json`.
    Keys {
        /// JSON (`catalog.json`); without the key — lines `вид ключ умолчание выкл.`.
        #[arg(long)]
        json: bool,
    },
    /// TK-776: the v1 block graph (`docs/findings/p42-graph-v1-2026-11-29.md`).
    Graph {
        #[command(subcommand)]
        cmd: GraphCommand,
    },
    /// TK-607: a one-time fill of the daily trades store from zip directories (in-process unpacking with the zip's CRC32 check, one parse by
    /// the engine, write). `P42_T0` — no later than the earliest date. Existing files are skipped.
    StoreFill {
        /// A directory `<МОНЕТА>/<МОНЕТА>-aggTrades-<день>.zip`; the key is repeated.
        #[arg(long = "trades", required = true)]
        trades: Vec<PathBuf>,
        #[arg(long)]
        store: PathBuf,
        #[arg(long, default_value_t = 2)]
        threads: usize,
        /// Writing stops (the run is stopped) when the free space on the store's disk is below this, GB.
        #[arg(long, default_value_t = 40)]
        min_free_gb: u64,
        /// Cap of the store volume, GB.
        #[arg(long, default_value_t = 1000)]
        cap_gb: u64,
        /// The report directory (`report.txt`, `errors.txt`).
        #[arg(long)]
        report: PathBuf,
        /// Only the first N jobs (a check on a small set).
        #[arg(long)]
        limit: Option<usize>,
    },
    /// One trade of the base on a coin with all the steps and the P&L arithmetic.
    Hand {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        sym: String,
        #[arg(long)]
        side: String,
        #[arg(long, default_value_t = 0)]
        nth: usize,
        /// Overrides `ключ=значение`.
        #[arg(long = "set")]
        set: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum GraphCommand {
    /// A line of engine keys (`k=v …`, as in `--variants` without id) → `graph.json` v1: all keys of all blocks.
    Export {
        #[arg(long, allow_hyphen_values = true)]
        keys: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "short")]
        side: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// The graph → a key line (differences from the showcase) and the parameter fingerprint (`fingerprint`); `--keys` goes on top of the graph, like a variant line.
    Lower {
        graph: PathBuf,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        keys: String,
        /// TK-776 V1: print only the key line (for the page and the gate), without the fingerprint.
        #[arg(long)]
        print_keys: bool,
    },
}

fn keys_cmd(json: bool) -> Result<()> {
    let cat = super::graph::v2::catalog()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&cat)?);
        return Ok(());
    }
    for (kind, v) in cat["kinds"].as_object().into_iter().flatten() {
        for k in v["keys"].as_array().into_iter().flatten() {
            println!("{kind} {} {} {}", k["key"], k["def"], k["off"]);
        }
    }
    Ok(())
}

fn graph_cmd(cmd: GraphCommand) -> Result<()> {
    use super::graph;
    use super::params::parse_variant_on;
    match cmd {
        GraphCommand::Export {
            keys,
            name,
            side,
            out,
        } => {
            let (_, p) = parse_variant(&format!("g {keys}"))?;
            let text = graph::export(&p, &name, &side, &keys)?;
            let back = graph::lower(&serde_json::from_str(&text)?)?;
            if fingerprint(&back) != fingerprint(&p) || back != p {
                bail!("граф: выгрузка → опускание не равно ключам (ошибка выгрузки)");
            }
            fs::write(&out, text).with_context(|| out.display().to_string())?;
            println!(
                "{}: блоков {}, ключи «{}»",
                out.display(),
                graph::BLOCKS.len(),
                graph::keys_line(&p)?
            );
            Ok(())
        }
        GraphCommand::Lower {
            graph: g,
            keys,
            print_keys,
        } => {
            let base = graph::load(&g)?;
            let (_, p) = parse_variant_on(&format!("g {keys}"), &base)?;
            println!("{}", graph::keys_line(&p)?);
            if !print_keys {
                println!("{}", fingerprint(&p));
            }
            Ok(())
        }
    }
}

pub fn dispatch(cmd: BreakoutCommand) -> Result<()> {
    match cmd {
        BreakoutCommand::Convert { src, out, threads } => {
            let t0 = Instant::now();
            let stats = data::convert(&src, &out, threads)?;
            let rows: usize = stats.iter().map(|s| s.rows).sum();
            let (hw, ha, hb): (usize, usize, usize) = stats.iter().fold((0, 0, 0), |a, s| {
                (a.0 + s.holes_warm, a.1 + s.holes_a, a.2 + s.holes_b)
            });
            let nf: usize = stats.iter().map(|s| s.funding_rows).sum();
            let nofund = stats.iter().filter(|s| s.funding_rows == 0).count();
            println!(
                "convert: символов {}, строк {rows}, дыр внутри листинга: прогрев {hw}, A {ha}, B {hb}; фандинг строк {nf}, без фандинга монет {nofund}; {:.1} с",
                stats.len(),
                t0.elapsed().as_secs_f64()
            );
            Ok(())
        }
        BreakoutCommand::Run {
            cache,
            variants,
            out,
            threads,
            symbols,
        } => run(&cache, &variants, &out, threads, symbols),
        BreakoutCommand::Tick {
            cache,
            trades,
            variants,
            out,
            threads,
            symbols,
            cap_gb,
            ftab,
            tick_store,
            tick_store_cap_gb,
            tick_store_min_free_gb,
            sig_cache,
            keep_orders,
            graph,
            ext_entries,
        } => super::tick_cli::run(
            &cache,
            &trades,
            &variants,
            &out,
            threads,
            symbols,
            cap_gb,
            ftab.as_deref(),
            tick_store.map(|dir| StoreOpts {
                dir,
                cap_gb: tick_store_cap_gb,
                min_free_gb: tick_store_min_free_gb,
            }),
            sig_cache.map(|dir| SigCacheOpts {
                dir,
                min_free_gb: tick_store_min_free_gb,
            }),
            keep_orders,
            graph.as_deref(),
            ext_entries.as_deref(),
            &super::run_env::RunEnv::from_env()?,
        ),
        BreakoutCommand::Grid {
            cache,
            trades,
            symbols,
            out,
            threads,
            cap_gb,
            tick_store,
            tick_store_cap_gb,
            tick_store_min_free_gb,
            graph,
            levels,
            segs,
            dump,
        } => {
            let mut sg = Vec::new();
            for s in &segs {
                let (a, b) = s
                    .split_once(':')
                    .ok_or_else(|| anyhow::anyhow!("--seg lo:hi, получено «{s}»"))?;
                sg.push((a.parse::<i64>()?, b.parse::<i64>()?));
            }
            if sg.is_empty() {
                anyhow::bail!("grid: нужен хотя бы один --seg lo:hi");
            }
            super::grid::run(super::grid::GridOpts {
                cache,
                trades,
                symbols,
                out,
                threads,
                cap_gb,
                store: tick_store.map(|dir| StoreOpts {
                    dir,
                    cap_gb: tick_store_cap_gb,
                    min_free_gb: tick_store_min_free_gb,
                }),
                graph,
                levels,
                segs: sg,
                dump,
            })
        }
        #[cfg(unix)]
        BreakoutCommand::Serve {
            cache,
            trades,
            threads,
            symbols,
            cap_gb,
            tick_store,
            tick_store_cap_gb,
            tick_store_min_free_gb,
            sock,
            idle_s,
            min_avail_gb,
        } => super::serve::serve(super::serve::ServeOpts {
            cache,
            trades,
            threads,
            symbols,
            cap_gb,
            store: tick_store.map(|dir| StoreOpts {
                dir,
                cap_gb: tick_store_cap_gb,
                min_free_gb: tick_store_min_free_gb,
            }),
            sock,
            idle_s,
            min_avail_gb,
        }),
        #[cfg(not(unix))]
        BreakoutCommand::Serve { .. } => anyhow::bail!("breakout serve — только Unix"),
        BreakoutCommand::Graph { cmd } => graph_cmd(cmd),
        BreakoutCommand::Keys { json } => keys_cmd(json),
        BreakoutCommand::StoreFill {
            trades,
            store,
            threads,
            min_free_gb,
            cap_gb,
            report,
            limit,
        } => super::store_fill::run(&super::store_fill::FillOpts {
            roots: trades,
            store: StoreOpts {
                dir: store,
                cap_gb,
                min_free_gb,
            },
            threads,
            report,
            limit,
        }),
        BreakoutCommand::Hand {
            cache,
            sym,
            side,
            nth,
            set,
        } => hand(&cache, &sym, &side, nth, &set),
    }
}

type Cache<K, V> = Mutex<HashMap<K, Arc<OnceLock<Arc<V>>>>>;

fn cached<K: Hash + Eq + Clone, V>(c: &Cache<K, V>, k: &K, f: impl FnOnce() -> V) -> Arc<V> {
    let cell = {
        let mut g = match c.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.entry(k.clone()).or_default().clone()
    };
    cell.get_or_init(|| Arc::new(f())).clone()
}

type Levels = Vec<Vec<Level>>;
type SigSet = (Vec<Sig>, SigCtr);

fn get_levels(
    c: &Cache<(LevelCfg, Side), Levels>,
    syms: &[Sym],
    lv: &LevelCfg,
    side: Side,
    inner: usize,
) -> Arc<Levels> {
    cached(c, &(lv.clone(), side), || {
        let idx: Vec<usize> = (0..syms.len()).collect();
        par_map(&idx, inner, |&i| build_levels(&syms[i], lv, side))
    })
}

fn get_sigs(
    lc: &Cache<(LevelCfg, Side), Levels>,
    sc: &Cache<(SigCfg, Side), SigSet>,
    syms: &[Sym],
    cfg: &SigCfg,
    side: Side,
    inner: usize,
) -> Arc<SigSet> {
    cached(sc, &(cfg.clone(), side), || {
        let levels = get_levels(lc, syms, &cfg.lv, side, inner);
        let idx: Vec<usize> = (0..syms.len()).collect();
        let parts = par_map(&idx, inner, |&i| {
            let mut v = Vec::new();
            let mut c = SigCtr::default();
            scan(&syms[i], i as u16, &levels[i], cfg, side, &mut v, &mut c);
            (v, c)
        });
        let mut all = Vec::new();
        let mut ctr = SigCtr::default();
        for (v, c) in parts {
            all.extend(v);
            ctr.add(&c);
        }
        sort_sigs(&mut all);
        (all, ctr)
    })
}

fn write_outputs(dir: &std::path::Path, syms: &[Sym], side: Side, r: &PortResult) -> Result<()> {
    let mut t = String::from("sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day\n");
    for x in &r.trades {
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{}",
            syms[x.sym as usize].name,
            x.level,
            x.sig_min,
            x.entry_min,
            x.exit_min,
            x.entry_px,
            x.kind.name(),
            x.takes,
            x.gross,
            x.fees,
            x.funding,
            x.net,
            x.entry_min as usize / 1440 - START_DAY
        );
    }
    fs::write(dir.join(format!("{}-trades.csv", side.name())), t)?;
    let mut d = String::from("day,pnl\n");
    for (i, v) in r.daily.iter().enumerate() {
        let _ = writeln!(d, "{i},{v:.6}");
    }
    fs::write(dir.join(format!("{}-daily.csv", side.name())), d)?;
    let mut cd = String::from(
        "sym,day,pnl
",
    );
    for ((si, day), v) in &r.coinday {
        let _ = writeln!(cd, "{},{day},{v:.6}", syms[*si as usize].name);
    }
    fs::write(dir.join(format!("{}-coinday.csv", side.name())), cd)?;
    Ok(())
}

/// Mean (an empty series — 0); shared by `breakout run` and `breakout tick` (TK-809, audit D9: there was a duplicate in `tick_cli`).
pub(crate) fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// Keys that only `breakout tick` computes (from the tape's trades): the minute engine rejects them rather than ignoring them.
pub(super) fn reject_tick_only(p: &Params, line: &str) -> Result<()> {
    if p.port.reentry > 0 {
        bail!("reentry считает только `breakout tick`: {line}");
    }
    if p.sig.lv.pk || p.sig.lv.pp {
        bail!("pk и pp считает только `breakout tick`: {line}");
    }
    if p.sig.ap != 0 || p.sig.pb {
        bail!("ap и pb считает только `breakout tick`: {line}");
    }
    if p.sig.fresh_on() {
        bail!("fh/fm (свежий уровень) считает только `breakout tick`: {line}");
    }
    if p.exit.take_grid_opts() {
        bail!("tpg/tpk/ns считает только `breakout tick`: {line}");
    }
    if p.exit.ent_w_ms != 0 || p.exit.ent_x_bp != 0 {
        bail!("ew/ex (вход по ленте) считает только `breakout tick`: {line}");
    }
    if p.exit.lvl_exit_opts() || p.exit.tx_x_pm != 0 || p.exit.rt_s != 0 {
        bail!("ls/tt/tb/rf/rs/bm/e2 (§13.19), nx/sl/cw/cl/ch/cm (§13.31), tu (TK-649), lt/av/ax/sx (TK-789) считает только `breakout tick`: {line}");
    }
    if p.exit.natr_stop_opts() {
        bail!("sn/sg/sb/sr/sd/tj (§13.21) считает только `breakout tick`: {line}");
    }
    if p.exit.vf != 0 {
        bail!("vf/vs/va/vb/vp/v0/vm/vz/vr (TK-676, стоп от волатильности) считает только `breakout tick`: {line}");
    }
    if p.sig.ug.is_some() || p.exit.ue.is_some() {
        bail!("ug/ue (TK-776, единицы живости и выхода) считает только `breakout tick`: {line}");
    }
    if p.has_v3_units() {
        bail!("utp…uxb, uvx, upr, ulsl, ev/vs/vz текстом (TK-776 V3, единицы механик) считает только `breakout tick`: {line}");
    }
    if !p.exit.tr {
        bail!("tr=0 (TK-776 V2, трейл снят) считает только `breakout tick`: {line}");
    }
    if p.exit.tl != 0 {
        bail!("tl (v22, трейл лимиткой) считает только `breakout tick`: {line}");
    }
    if !p.port.busy {
        bail!("busy=0 (§13.21) считает только `breakout tick`: {line}");
    }
    if p.port.pr != 0 || p.port.pw_ms != 0 {
        bail!("pr/pw (TK-679, приоритет кандидатов) считает только `breakout tick`: {line}");
    }
    if p.filt.on() {
        bail!("fa/fo/fv (§13.21, фильтр признаков) считает только `breakout tick`: {line}");
    }
    if p.mk != 0 {
        bail!("mk (§13.28, вход лимиткой) считает только `breakout tick`: {line}");
    }
    if p.ek != 0 {
        bail!("ek (TK-660, вход по подтверждению) считает только `breakout tick`: {line}");
    }
    if p.xb != 0 || p.sig.fg_m != 0 || p.exit.tpp || p.exit.trp {
        bail!("xb/fg/tpp/trp (TK-669) считает только `breakout tick`: {line}");
    }
    if p.exit.tn_pct != 0 || p.exit.tno_m != 0 {
        bail!("tn/tno (TK-697, тейк у следующего уровня) считает только `breakout tick`: {line}");
    }
    if p.exit.e1t != 0 {
        bail!("e1t (TK-688, вход одной лимиткой у уровня) считает только `breakout tick`: {line}");
    }
    if p.sig.nf != 0 || p.sig.ev != 0 {
        bail!("nf/ev/ea/el/eh (TK-681) считает только `breakout tick`: {line}");
    }
    if p.sig.vx_pm != 0 || p.sig.hw_min != 0 {
        bail!("vx/hr/hw (TK-738) считает только `breakout tick`: {line}");
    }
    if p.sig.nq != 0 {
        bail!("nq/nr/nb (TK-756) считает только `breakout tick`: {line}");
    }
    if p.sig.lv.lm != 0
        || p.sig.lv.lz
        || p.sig.lv.li
        || p.sig.lv.bt
        || p.sig.lv.kd != 0
        || p.sig.fw_min != 0
    {
        bail!("lm/lz/li/bt/kd/fw (TK-747, TK-751, TK-774) считает только `breakout tick`: {line}");
    }
    if p.sig.fq_min != 0 || p.sig.fq_b_pm != 0 || p.sig.ra_pm != 0 || p.sig.ra_w != 0 {
        bail!("fq/fqb/ra/raw (TK-761) считает только `breakout tick`: {line}");
    }
    if p.sig.kc != 0 || p.sig.ov_m != 0 {
        bail!("kc/ov (TK-811, слабый пробой) считает только `breakout tick`: {line}");
    }
    Ok(())
}

fn run(
    cache: &Path,
    variants: &Path,
    out: &Path,
    threads: usize,
    symbols: Option<String>,
) -> Result<()> {
    let t0 = Instant::now();
    let only: Option<Vec<String>> = symbols.map(|s| s.split(',').map(str::to_string).collect());
    let syms = data::load_all(cache, threads, only.as_deref())?;
    let nfund = syms.iter().filter(|s| s.fund.is_empty()).count();
    eprintln!(
        "загружено символов {} за {:.1} с; без фандинга: {nfund}",
        syms.len(),
        t0.elapsed().as_secs_f64()
    );
    let text = fs::read_to_string(variants).with_context(|| variants.display().to_string())?;
    let mut vs: Vec<(String, Params)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let v = parse_variant(line).with_context(|| line.to_string())?;
        reject_tick_only(&v.1, line)?;
        vs.push(v);
    }
    if vs.is_empty() {
        bail!("нет вариантов");
    }
    fs::create_dir_all(out)?;
    let lc: Cache<(LevelCfg, Side), Levels> = Mutex::new(HashMap::new());
    let sc: Cache<(SigCfg, Side), SigSet> = Mutex::new(HashMap::new());
    let outer = threads.min(vs.len()).max(1);
    let inner = (threads / outer).max(1);
    let done = std::sync::atomic::AtomicUsize::new(0);
    let total = vs.len();
    let rows = par_map(&vs, outer, |(id, p)| -> Result<Vec<String>> {
        let dir = out.join(id);
        fs::create_dir_all(&dir)?;
        let mut rows = Vec::new();
        let mut meta = serde_json::Map::new();
        meta.insert("id".into(), id.clone().into());
        meta.insert("params".into(), fingerprint(p).into());
        for side in [Side::Long, Side::Short] {
            let sg = get_sigs(&lc, &sc, &syms, &p.sig, side, inner);
            let r = portfolio::run(&syms, &sg.0, side, &p.exit, &p.port);
            write_outputs(&dir, &syms, side, &r)?;
            let n = r.trades.len();
            let stops = r
                .trades
                .iter()
                .filter(|x| x.kind == super::trade::ExitKind::HardStop)
                .count();
            let total_net: f64 = r.daily.iter().sum();
            let ma = mean(&r.daily[..HALF_DAYS]);
            let mb = mean(&r.daily[HALF_DAYS..]);
            rows.push(format!(
                "{id},{},{n},{:.3},{:.4},{:.4},{:.4}",
                side.name(),
                total_net,
                ma,
                mb,
                if n > 0 { stops as f64 / n as f64 } else { 0.0 }
            ));
            meta.insert(
                side.name().into(),
                serde_json::json!({
                    "trades": n, "hard_stops": stops, "net_total": total_net,
                    "rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]": r.rej,
                    "signals_AB": sg.1.signals, "levels_total": sg.1.levels_total,
                    "levels_crossed_AB": sg.1.levels_crossed, "levels_skipped_AB": sg.1.levels_skipped,
                    "levels_skipped_geo_AB": sg.1.levels_skipped_geo,
                }),
            );
        }
        fs::write(dir.join("meta.json"), serde_json::to_string_pretty(&meta)?)?;
        let k = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        eprintln!("[{k}/{total}] {id}  {:.0} с", t0.elapsed().as_secs_f64());
        Ok(rows)
    });
    let mut summary =
        String::from("variant,side,trades,net_total,mean_day_A,mean_day_B,stop_share\n");
    for r in rows {
        for line in r? {
            summary.push_str(&line);
            summary.push('\n');
        }
    }
    fs::write(out.join("summary.csv"), summary)?;
    eprintln!(
        "готово: {total} вариантов, {:.1} с",
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn hand(cache: &Path, sym: &str, side: &str, nth: usize, set: &[String]) -> Result<()> {
    let side = match side {
        "long" => Side::Long,
        "short" => Side::Short,
        _ => bail!("side: long|short"),
    };
    let syms = data::load_all(cache, 1, Some(&[sym.to_string()]))?;
    let Some(s) = syms.first() else {
        bail!("нет символа {sym}");
    };
    let mut p = Params::base();
    for kv in set {
        let Some((k, v)) = kv.split_once('=') else {
            bail!("ожидалось ключ=значение: {kv}");
        };
        p.set(k, v)?;
    }
    p.validate()?;
    let levels = build_levels(s, &p.sig.lv, side);
    let mut sigs = Vec::new();
    let mut ctr = SigCtr::default();
    scan(s, 0, &levels, &p.sig, side, &mut sigs, &mut ctr);
    sort_sigs(&mut sigs);
    println!(
        "{sym} {}: уровней {}, сигналов {}",
        side.name(),
        levels.len(),
        sigs.len()
    );
    let r = portfolio::run(&syms, &sigs, side, &p.exit, &p.port);
    let Some(tr) = r.trades.get(nth) else {
        bail!("сделок {} — нет №{nth}", r.trades.len());
    };
    let lv = &levels[tr.level as usize];
    println!(
        "сделка №{nth}: сигнал t={}, уровень #{} (рождён m={}, версии цены {:?}), расстояние до уровня по сигналу — см. строку входа",
        tr.sig_min, tr.level, lv.born, lv.segs
    );
    let natr = s
        .natr_for(p.exit.natr_p)
        .map_or(0, |v| i64::from(v[tr.sig_min as usize]));
    let mut trace = Vec::new();
    let out = simulate(
        s,
        side,
        tr.sig_min as usize,
        natr,
        &p.exit,
        Some(&mut trace),
    );
    for line in &trace {
        println!("{line}");
    }
    let Some(out) = out else {
        bail!("исход не получен")
    };
    let st = settle(s, side, &out);
    println!("— арифметика P&L ($500, комиссии 3,5/1,4 bps −10 %):");
    for leg in &out.legs {
        println!(
            "  нога m={} цена={} доля={:.6}$ {}",
            leg.min,
            leg.px,
            leg.u as f64 / 1e6,
            if leg.maker {
                "мейкер"
            } else {
                "тейкер"
            }
        );
    }
    println!(
        "  валовая {:.6}$, комиссии {:.6}$, фандинг {:.6}$, чистая {:.6}$",
        st.gross,
        st.fees,
        st.funding,
        st.gross - st.fees + st.funding
    );
    println!("  суточные приращения (день с 15.09, $):");
    for (d, v) in &st.daily {
        println!("    день {d}: {v:.6}");
    }
    let sum: f64 = st.daily.iter().map(|x| x.1).sum();
    println!("  сумма по суткам {sum:.6}$ (должна совпасть с чистой)");
    Ok(())
}
