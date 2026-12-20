//! TK-1125: the per-coin fit inputs of the wick strategy (`alpha::wickfit`).
//! `alpha-wickfit natf --fills F.tsv [--out G.tsv] [--m42 DIR] [--threads N]` — recompute the `natf` column of the walker's fills file from the minute store (NATR at the fill's decision second), print the difference to the stored column, write G.
//! `alpha-wickfit watch --out DIR [--m42 DIR] [--root TICK_STORE] [--threads N]` — the watchlist table of `levers.stage_watch`: `syms.txt`, `natr.f32`, `q24.f64`, `rank.i16` (row-major, hours × coins, little endian).
//! `alpha-wickfit sweep --looks 60,180,360 [--top N] [--write L,..] [--out DIR] [--m42 DIR] [--root TICK_STORE] [--threads N]` — every NATR window for every coin in ONE pass over resident data, the rank table of each (В-324: variants a second);
//! `--write` names the windows whose `natr-L<L>.f32` / `rank-L<L>.i16` (hours × coins, little endian) are written, with `syms.txt` and `q24.f64`.
//! `alpha-wickfit regime --part LABEL=FILLS.tsv [--part ...] --month FIRST:LAST --out DIR [--cells TSV] [--only-cells a,b] [--r3 a,b] [--r3b a,b] [--m42 DIR] [--threads N] [--e1 K]` — the trend filter (`kb/task/TK-1125/trend-filter/SPEC.md`): per part and cell the fills file without the fills the regime refuses, `gate-<cell>.csv`, `blocks-<cell>.f64`; `--print-cells` writes the grid as TSV.
//! `alpha-wickfit twins --part LABEL=FILLS.tsv [--part ...] [--part5 LABEL=FILLS.tsv ...] --v6 DIR --v5 DIR --month A|B --out DIR` — E8b of spec v8: the pooled Jaccard of the refused sets of every v6 cell against every v5 cell of its family at any `W` (`twins-<month>.csv`; `src/wickfit/regimetwins.rs`).
//! `alpha-wickfit ek --fills F.tsv --stored DIR --month A --month B --syms a,b [--controls N --seed S] --out DIR` — EK2 (chunked = continuous) and EK4 (the stored centre is the base's) of the Kalman centre on real coins of one part (`src/wickfit/regimeek.rs`).
//! The code and its Python originals: `src/wickfit/mod.rs`.

use alpha::wickfit::events::{run as events_run, Opts as EventsOpts};
use alpha::wickfit::io::rewrite_natf;
use alpha::wickfit::regime::{cells_tsv, grid, grid_fs, grid_v6, parse_cells};
use alpha::wickfit::regime_run::instants_of_fills;
use alpha::wickfit::regime_run::{run as regime_run, Opts as RegimeOpts};
use alpha::wickfit::regimeek::{run as ek_run, Opts as EkOpts};
use alpha::wickfit::regimefs::{run as fs_run, MonthIn as FsMonth, Opts as FsOpts};
use alpha::wickfit::regimek::{build_store, day_range, syms_of_fills, StoreOpts};
use alpha::wickfit::regimesource::{read_fail_list, run as source_run, SrcOpts};
use alpha::wickfit::regimetwins::{parse_part, run as twins_run, Opts as TwinOpts};
use alpha::wickfit::sweep::{rank_tables, sweep};
use alpha::wickfit::watch::{rank_table, series_of};
use alpha::wickfit::{M42_ROOT, NH};
use alpha::wickwalk::month::Month;
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const TICK_ROOT: &str = "/data/p42-tk599/tick-store";

#[derive(Parser)]
#[command(name = "alpha-wickfit", about = "TK-1125: the per-coin fit inputs")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// the NATR column of a fills file from the minute store
    Natf {
        #[arg(long)]
        fills: PathBuf,
        /// write the fills file with the recomputed column here (omitted: only the comparison)
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        m42: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
    },
    /// the watchlist rank table
    Watch {
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        m42: Option<PathBuf>,
        /// the tick store whose coin directories name the coins (as `stage_watch` does)
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// only these coins (comma list), for a short check
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// the trend filter: the fills of the parts of one month without the fills a regime cell refuses
    Regime {
        /// `LABEL=FILLS.tsv`, repeated: the parts of ONE month
        #[arg(long = "part")]
        parts: Vec<String>,
        /// the cells file (`name kind w q1 q2 s`, TAB); default = the built-in grid of `regime.rs`
        #[arg(long)]
        cells: Option<PathBuf>,
        /// write the built-in grid as TSV to stdout and stop
        #[arg(long, default_value_t = false)]
        print_cells: bool,
        #[arg(long, value_delimiter = ',')]
        only_cells: Vec<String>,
        /// the volatility-matched comparator R3 (highest natf) for these cells
        #[arg(long, value_delimiter = ',')]
        r3: Vec<String>,
        /// the volatility-burst comparator R3b (highest V_W) for these cells
        #[arg(long, value_delimiter = ',')]
        r3b: Vec<String>,
        #[arg(long)]
        m42: Option<PathBuf>,
        /// the built-in grid: `v5` (94 cells, spec v5), `v6` (87 cells, spec v8) or `fs` (20 cells, «flat with spikes»); ignored with `--cells`
        #[arg(long, default_value = "v5")]
        grid: String,
        /// the Kalman store (`kstore`), needed by the cells K1, K2 of the v6 grid
        #[arg(long)]
        k42: Option<PathBuf>,
        /// the tick gate (spec v7 § 3a): the directory of `<SYM>.g42` (`kstore --from-fills` writes them next to the `.k42` files); the verdict of a fill reads the prints up to its gate instant, not the last completed minute
        #[arg(long)]
        g42: Option<PathBuf>,
        /// `YYYY-MM-DD:YYYY-MM-DD`, both days inclusive (the month of the fills files)
        #[arg(long)]
        month: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        /// `source-fail.txt` of `alpha-wickfit source` (spec v8 EK5 (c)): every price verdict of the coins listed is unknown (kept, counted in `missing.csv`); needs `--g42`
        #[arg(long)]
        price_unknown_syms: Option<PathBuf>,
        /// causality check: every K-th fill re-evaluated on a store cut at its gate minute (0 = off)
        #[arg(long, default_value_t = 0)]
        e1: usize,
        /// the gate reads the regime at the decision second (`w0 + sec x 1000`) instead of at the print (spec § 9 E5); `e5.csv` counts both readings in every run
        #[arg(long, default_value_t = false)]
        dec: bool,
    },
    /// «flat with spikes» (TK-1125, SPEC v2): the lot-level reading of the per-fill gate verdicts of the months A and B against the stored one-position lots (`cells-<month>.csv`, `labels.csv`)
    Fsrun {
        /// `LABEL:PART:BASE_FILLS.tsv:LOTS.tsv:EPISODES.tsv:GATE_DIR`, twice: the months `A` then `B` (the part label is the directory under the gate dir)
        #[arg(long = "month")]
        months: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        /// the size multiple of the first-order size-up
        #[arg(long, default_value_t = 2.0)]
        m: f64,
        /// Monte-Carlo draws per null (a check of the exact z)
        #[arg(long, default_value_t = 20_000)]
        draws: usize,
        /// `source-fail.txt` (the coins are only tagged in the counts)
        #[arg(long)]
        source_fail: Option<PathBuf>,
    },
    /// E8b of spec v8: the twins of the v5 cells (the Jaccard of the refused sets, pooled over the parts of a month)
    Twins {
        /// `LABEL=FILLS.tsv`, repeated: the parts of ONE month, the fills files the v6 gate read
        #[arg(long = "part")]
        parts: Vec<String>,
        /// `LABEL=FILLS.tsv`, repeated, optional: the source fills files of the v5 run (checked equal to the v6 base)
        #[arg(long = "part5")]
        parts5: Vec<String>,
        /// the v6 gate output of the month
        #[arg(long)]
        v6: PathBuf,
        /// the registered v5 gate output of the month (`regime-A` / `regime-B`)
        #[arg(long)]
        v5: PathBuf,
        /// the month label of the output file `twins-<month>.csv`
        #[arg(long)]
        month: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// EK5 (c) of spec v8: the tick-store minute bars against `m42` per coin (`source.csv`, `source-fail.txt`); run after `kstore`, before the gate
    Source {
        /// the coins (comma list); with `--from-fills` the coins of those files
        #[arg(long, value_delimiter = ',')]
        syms: Vec<String>,
        #[arg(long = "from-fills")]
        from_fills: Vec<PathBuf>,
        /// `YYYY-MM-DD:YYYY-MM-DD`, repeated: the months (the fit period before the first one is included, as `kstore`)
        #[arg(long = "month")]
        months: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        m42: Option<PathBuf>,
        /// the tick store
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
    },
    /// EK2 (chunked = continuous) and EK4 (the stored centre is the base's) of the Kalman centre on real coins of one part (flat-spikes SPEC § 6, A5)
    Ek {
        /// the base fills file of the part (the one the gate read)
        #[arg(long)]
        fills: PathBuf,
        /// the stored `k42` / `g42` directory (`kstore` output)
        #[arg(long)]
        stored: PathBuf,
        /// `YYYY-MM-DD:YYYY-MM-DD`, repeated: the months of the stored build (the day range is the stored one)
        #[arg(long = "month")]
        months: Vec<String>,
        /// the position coins (comma list)
        #[arg(long, value_delimiter = ',')]
        syms: Vec<String>,
        /// control coins drawn from the other coins of the part
        #[arg(long, default_value_t = 10)]
        controls: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
        /// the tick store
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// the Kalman store of spec v6: per coin and minute the centre of the base's filter and the displacement counts (`<SYM>.k42`)
    Kstore {
        /// the coins (comma list); with `--from-fills` the coins of those files; default: every coin of the tick store
        #[arg(long, value_delimiter = ',')]
        syms: Vec<String>,
        /// the fills files whose coins are built, repeated
        #[arg(long = "from-fills")]
        from_fills: Vec<PathBuf>,
        /// `YYYY-MM-DD:YYYY-MM-DD`, repeated: the months of the runs the store serves (the fit period before the first one is included)
        #[arg(long = "month")]
        months: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        /// the tick store
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
    },
    /// every NATR window of a list for every coin in one pass, and the rank table of each
    Sweep {
        /// the NATR windows, candles (180 = the stored `watch.npz`)
        #[arg(long, value_delimiter = ',')]
        looks: Vec<usize>,
        #[arg(long)]
        out: Option<PathBuf>,
        /// windows whose tables are written to `--out` (the rest are only counted)
        #[arg(long, value_delimiter = ',')]
        write: Vec<usize>,
        /// keep the exact ranks 1 ..= N, the rest 0 (not equal to the Python's table beyond N)
        #[arg(long)]
        top: Option<usize>,
        #[arg(long)]
        m42: Option<PathBuf>,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        threads: usize,
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// TK-1125 month C inputs: the candidates (`bars`), the primary events with the tape (`tape`) and the burst rows (`bursts`) of `setups.py` / `coin_fit.py bursts`, `all` = the three; files in `--out` (`src/wickfit/events/mod.rs`)
    Events {
        #[arg(long, default_value = "all")]
        stage: String,
        #[arg(long)]
        out: PathBuf,
        /// first day of the window (the NATR look-back takes the day before)
        #[arg(long, default_value = "2025-12-12")]
        first: String,
        /// last day of the window, inclusive; the day after is never read
        #[arg(long, default_value = "2026-11-13")]
        last: String,
        #[arg(long)]
        m42: Option<PathBuf>,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// stage `tape` alone: the candidates file (default `<out>/candidates.tsv`)
        #[arg(long)]
        cand: Option<PathBuf>,
        /// stage `bursts` alone: the events file (default `<out>/events.tsv`)
        #[arg(long)]
        events: Option<PathBuf>,
        /// stages `tape` / `bursts` alone: the symbol list the coin index of the input refers to (default `<out>/syms.txt`)
        #[arg(long)]
        syms: Option<PathBuf>,
    },
}

fn coins(root: &Path, only: &[String]) -> Result<Vec<String>> {
    let mut syms: Vec<String> = fs::read_dir(root)
        .with_context(|| format!("read {}", root.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    syms.sort();
    if !only.is_empty() {
        syms.retain(|s| only.contains(s));
    }
    Ok(syms)
}

/// A coin-major table (`coins x NH`) as the hour-major rows the files hold (`NH x coins`); a missing value is `fill`.
fn hour_major<T: Copy>(coin_major: &[T], fill: T) -> Vec<T> {
    let mut out = Vec::with_capacity(coin_major.len());
    for h in 0..NH {
        for coin in coin_major.chunks_exact(NH) {
            out.push(coin.get(h).copied().unwrap_or(fill));
        }
    }
    out
}

fn write_bytes<T: Copy>(path: &Path, v: &[T], f: impl Fn(T) -> Vec<u8>) -> Result<()> {
    let mut w = std::io::BufWriter::new(
        fs::File::create(path).with_context(|| format!("create {}", path.display()))?,
    );
    for &x in v {
        w.write_all(&f(x))?;
    }
    w.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Natf {
            fills,
            out,
            m42,
            threads,
        } => {
            let m42 = m42.unwrap_or_else(|| PathBuf::from(M42_ROOT));
            let t0 = std::time::Instant::now();
            let (d, changed) = rewrite_natf(&fills, out.as_deref(), &m42, threads)?;
            println!(
                "natf: {} rows, {} coins; differ {} (nan mismatch {}, nan stored {}, nan new {}); max abs diff {:e}, max rel diff {:e}; rows rewritten {}; wall {:.2} s",
                d.rows, d.coins, d.n_diff, d.n_nan_mismatch, d.n_nan_old, d.n_nan_new, d.max_abs, d.max_rel, changed, t0.elapsed().as_secs_f64()
            );
        }
        Cmd::Regime {
            parts,
            cells,
            print_cells,
            only_cells,
            r3,
            r3b,
            m42,
            grid: grid_set,
            k42,
            g42,
            month,
            out,
            threads,
            price_unknown_syms,
            e1,
            dec,
        } => {
            let price_unknown = match &price_unknown_syms {
                Some(f) => read_fail_list(f)?,
                None => Default::default(),
            };
            let cells = match cells {
                Some(p) => parse_cells(
                    &fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?,
                )
                .map_err(|e| anyhow::anyhow!(e))?,
                None => match grid_set.as_str() {
                    "v5" => grid(),
                    "v6" => grid_v6(),
                    "fs" => grid_fs(),
                    g => anyhow::bail!("--grid {g:?}: v5, v6 or fs"),
                },
            };
            if print_cells {
                print!("{}", cells_tsv(&cells));
                return Ok(());
            }
            let month = Month::parse(
                &month.ok_or_else(|| anyhow::anyhow!("--month FIRST:LAST is required"))?,
            )?;
            let out = out.ok_or_else(|| anyhow::anyhow!("--out is required"))?;
            let parts = parts
                .iter()
                .map(|s| {
                    s.split_once('=')
                        .map(|(l, f)| (l.to_string(), PathBuf::from(f)))
                        .ok_or_else(|| anyhow::anyhow!("--part LABEL=FILLS.tsv, got {s:?}"))
                })
                .collect::<Result<Vec<_>>>()?;
            let t0 = std::time::Instant::now();
            let sm = regime_run(&RegimeOpts {
                parts,
                cells,
                only: only_cells,
                r3,
                r3b,
                m42: m42.unwrap_or_else(|| PathBuf::from(M42_ROOT)),
                k42,
                g42,
                month,
                out,
                threads,
                e1,
                dec,
                price_unknown,
            })?;
            println!(
                "regime: {} cells, {} coins, {} fills; gate stage {:.2} s; E1 {} minutes checked, {} features differ, {} thresholds differ; wall {:.2} s",
                sm.cells, sm.coins, sm.fills, sm.gate_wall_s, sm.e1_checked, sm.e1_differ, sm.e1_thr_differ, t0.elapsed().as_secs_f64()
            );
        }
        Cmd::Kstore {
            syms,
            from_fills,
            months,
            out,
            root,
            threads,
        } => {
            let root = root.unwrap_or_else(|| PathBuf::from(TICK_ROOT));
            let months = months
                .iter()
                .map(|m| Month::parse(m))
                .collect::<Result<Vec<_>>>()?;
            let (d_first, d_last) = day_range(&months)?;
            let mut list = syms;
            if !from_fills.is_empty() {
                list.extend(syms_of_fills(&from_fills)?);
            }
            list.sort();
            list.dedup();
            if list.is_empty() {
                list = coins(&root, &[])?;
            }
            // the gate instants of the fills (spec v7 § 3a): `<SYM>.g42` is written for the coins that have fills
            let instants = if from_fills.is_empty() {
                std::collections::BTreeMap::new()
            } else {
                instants_of_fills(&from_fills)?
            };
            let t0 = std::time::Instant::now();
            let built = build_store(&StoreOpts {
                root,
                out: out.clone(),
                syms: list,
                instants,
                d_first,
                d_last,
                threads,
            })?;
            let mut lines =
                String::from("sym\tchunks\tunknown_chunks\tticks\tg_instants\tg_records\twall_s\n");
            for c in &built {
                lines.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\n",
                    c.sym,
                    c.stats.chunks,
                    c.stats.chunks_unknown,
                    c.stats.ticks,
                    c.asked,
                    c.recs,
                    c.wall_s
                ));
            }
            fs::write(out.join("kstore.tsv"), lines)?;
            println!(
                "kstore: {} coins, days {d_first} .. {d_last}, {} chunks of which {} unknown, {} ticks; wall {:.2} s",
                built.len(),
                built.iter().map(|c| c.stats.chunks).sum::<usize>(),
                built.iter().map(|c| c.stats.chunks_unknown).sum::<usize>(),
                built.iter().map(|c| c.stats.ticks).sum::<usize>(),
                t0.elapsed().as_secs_f64()
            );
        }
        Cmd::Ek {
            fills,
            stored,
            months,
            syms,
            controls,
            seed,
            out,
            root,
            threads,
        } => {
            let o = EkOpts {
                fills,
                stored,
                root: root.unwrap_or_else(|| PathBuf::from(TICK_ROOT)),
                out,
                syms,
                controls,
                seed,
                months: months
                    .iter()
                    .map(|m| Month::parse(m))
                    .collect::<Result<Vec<_>>>()?,
                threads,
            };
            let s = ek_run(&o)?;
            print!("{}", s.text);
            println!("ek: {} coins, wall {:.1} s", s.reps.len(), s.wall_s);
        }
        Cmd::Fsrun {
            months,
            out,
            m,
            draws,
            source_fail,
        } => {
            let months = months
                .iter()
                .map(|s| {
                    let f: Vec<&str> = s.split(':').collect();
                    match f.as_slice() {
                        [label, part, base, lots, eps, gate] => Ok(FsMonth {
                            label: (*label).to_string(),
                            part: (*part).to_string(),
                            base: PathBuf::from(base),
                            lots: PathBuf::from(lots),
                            episodes: Some(PathBuf::from(eps)),
                            gate: PathBuf::from(gate),
                        }),
                        _ => Err(anyhow::anyhow!(
                            "--month LABEL:PART:BASE:LOTS:EPISODES:GATE, got {s:?}"
                        )),
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            let o = FsOpts {
                months,
                out,
                m,
                draws,
                source_fail: match &source_fail {
                    Some(f) => read_fail_list(f)?,
                    None => Default::default(),
                },
            };
            let s = fs_run(&o)?;
            for (mo, t) in &s.totals {
                println!(
                    "fsrun {mo}: {} lots, {} positions, net {:.2} $, one-fill losers {} at {:.2} $",
                    t.lots, t.positions, t.usd, t.losers_n, t.losers_usd
                );
            }
            println!("fsrun: wall {:.2} s", s.wall_s);
        }
        Cmd::Twins {
            parts,
            parts5,
            v6,
            v5,
            month,
            out,
        } => {
            let o = TwinOpts {
                parts: parts.iter().map(|s| parse_part(s)).collect::<Result<_>>()?,
                parts5: parts5
                    .iter()
                    .map(|s| parse_part(s))
                    .collect::<Result<_>>()?,
                v6,
                v5,
                out,
                month,
            };
            let t0 = std::time::Instant::now();
            let s = twins_run(&o)?;
            println!(
                "twins: {} v6 cells, {} pairs, {} v6 cells with a twin in this month (J >= 0.8, no empty set), {} pairs with an empty refused set; wall {:.2} s",
                s.v6_cells,
                s.pairs,
                s.twins,
                s.empty,
                t0.elapsed().as_secs_f64()
            );
        }
        Cmd::Source {
            syms,
            from_fills,
            months,
            out,
            m42,
            root,
            threads,
        } => {
            let ms: Vec<Month> = months
                .iter()
                .map(|m| Month::parse(m))
                .collect::<Result<_>>()?;
            let (d_first, d_last) = day_range(&ms)?;
            let syms = if from_fills.is_empty() {
                syms
            } else {
                syms_of_fills(&from_fills)?
            };
            let t0 = std::time::Instant::now();
            let cs = source_run(&SrcOpts {
                root: root.unwrap_or_else(|| PathBuf::from(TICK_ROOT)),
                m42: m42.unwrap_or_else(|| PathBuf::from(M42_ROOT)),
                syms,
                d_first,
                d_last,
                out,
                threads,
            })?;
            println!(
                "source: {} coins, {} fail the bar (source mismatch, listed in source-fail.txt); wall {:.2} s",
                cs.len(),
                cs.iter().filter(|c| !c.pass()).count(),
                t0.elapsed().as_secs_f64()
            );
        }
        Cmd::Watch {
            out,
            m42,
            root,
            threads,
            only,
        } => {
            let m42 = m42.unwrap_or_else(|| PathBuf::from(M42_ROOT));
            let root = root.unwrap_or_else(|| PathBuf::from(TICK_ROOT));
            let syms = coins(&root, &only)?;
            let t0 = std::time::Instant::now();
            let series = series_of(&m42, &syms, threads)?;
            let rank = rank_table(&series);
            fs::create_dir_all(&out)?;
            fs::write(
                out.join("syms.txt"),
                series
                    .iter()
                    .map(|s| s.sym.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
                    + "\n",
            )?;
            let nc = series.len();
            let mut nat = Vec::with_capacity(NH * nc);
            let mut q24 = Vec::with_capacity(NH * nc);
            for h in 0..NH {
                for s in &series {
                    nat.push(s.natr.get(h).copied().unwrap_or(f32::NAN));
                    q24.push(s.q24.get(h).copied().unwrap_or(f64::NAN));
                }
            }
            write_bytes(&out.join("natr.f32"), &nat, |x: f32| {
                x.to_le_bytes().to_vec()
            })?;
            write_bytes(&out.join("q24.f64"), &q24, |x: f64| {
                x.to_le_bytes().to_vec()
            })?;
            write_bytes(&out.join("rank.i16"), &rank, |x: i16| {
                x.to_le_bytes().to_vec()
            })?;
            println!(
                "watch: {} coins with minute bars of {} in the store, {} hours; wall {:.2} s",
                nc,
                syms.len(),
                NH,
                t0.elapsed().as_secs_f64()
            );
        }
        Cmd::Sweep {
            looks,
            out,
            write,
            top,
            m42,
            root,
            threads,
            only,
        } => {
            let m42 = m42.unwrap_or_else(|| PathBuf::from(M42_ROOT));
            let root = root.unwrap_or_else(|| PathBuf::from(TICK_ROOT));
            let syms = coins(&root, &only)?;
            let t0 = std::time::Instant::now();
            let sw = sweep(&m42, &syms, &looks, threads)?;
            let t1 = t0.elapsed().as_secs_f64();
            let ranks = rank_tables(&sw, top, threads);
            let t2 = t0.elapsed().as_secs_f64();
            if let Some(out) = &out {
                fs::create_dir_all(out)?;
                fs::write(out.join("syms.txt"), sw.syms.join("\n") + "\n")?;
                let q = hour_major(&sw.q24, f64::NAN);
                write_bytes(&out.join("q24.f64"), &q, |x: f64| x.to_le_bytes().to_vec())?;
                for (v, look) in sw.looks.iter().enumerate() {
                    if !write.contains(look) {
                        continue;
                    }
                    let nat = hour_major(sw.natr.get(v).map_or(&[][..], Vec::as_slice), f32::NAN);
                    write_bytes(&out.join(format!("natr-L{look}.f32")), &nat, |x: f32| {
                        x.to_le_bytes().to_vec()
                    })?;
                    write_bytes(
                        &out.join(format!("rank-L{look}.i16")),
                        ranks.get(v).map_or(&[][..], Vec::as_slice),
                        |x: i16| x.to_le_bytes().to_vec(),
                    )?;
                }
            }
            let wall = t0.elapsed().as_secs_f64();
            println!(
                "sweep: {} coins with minute bars of {}, {} windows {:?}, {} hours, rank {}; decode + windows {:.2} s, rank tables {:.2} s, total {:.2} s on {} threads = {:.3} windows/s",
                sw.syms.len(),
                syms.len(),
                looks.len(),
                looks,
                NH,
                top.map_or("full".to_string(), |n| format!("top {n}")),
                t1,
                t2 - t1,
                wall,
                threads,
                f64_from_usize(looks.len()) / (t2),
            );
        }
        Cmd::Events {
            stage,
            out,
            first,
            last,
            m42,
            root,
            threads,
            cand,
            events,
            syms,
        } => {
            let o = EventsOpts {
                stage,
                out,
                first,
                last,
                m42: m42.unwrap_or_else(|| PathBuf::from(M42_ROOT)),
                root: root.unwrap_or_else(|| PathBuf::from(TICK_ROOT)),
                threads,
                cand,
                events,
                syms,
            };
            for line in events_run(&o)? {
                println!("{line}");
            }
        }
    }
    Ok(())
}
