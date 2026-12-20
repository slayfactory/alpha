//! TK-1125 month C: the armed windows of the wick strategy (`alpha::wickwin`).
//! `alpha-wickwin watch --out DIR [--m42 DIR] [--root TICK_STORE] [--day1 YYYY-MM-DD] [--threads N] [--only A,B]` — the watchlist rank table `rank.i16` + `rank-syms.txt` over the window `2025-12-12 .. day1` (`alpha-wickfit watch` is tied to the stored 13.11.2026).
//! `alpha-wickwin build --inputs DIR --out DIR [--rank DIR] [--root TICK_STORE] [--day1 YYYY-MM-DD] [--shards 8] [--threads N] [--bf] [--only A,B]` — the window table `windows.tsv`, the frozen set `frozen.tsv`
//! (+ base fills `bf.tsv` with `--bf`), the skipped set `skipped.tsv` and `summary.txt`; `--inputs` holds `syms.txt attrs.tsv events.tsv` (+ `rank.i16 rank-syms.txt` unless `--rank` names the `alpha-wickfit watch` output).
//! `alpha-wickwin ctx --inputs DIR --wins DIR --out DIR [--rank DIR] [--m42 DIR] [--day1 YYYY-MM-DD] [--ms0 MS] [--ms1 MS] [--threads N] [--only A,B]` — the flat context of the entry engines (`windows.tsv tk.tsv rank.tsv natr/`, the Rust
//! port of `wick_entry_export.py ctx`) for the month `ms0 <= ... < ms1` of the windows of `build` (`--wins` = its `--out`).
//! The code and its Python originals: `src/wickwin/mod.rs`.

use alpha::wickfit::M42_ROOT;
use alpha::wickwin::ctx::{run as run_ctx, CtxOpts, MS0_A, MS1_A};
use alpha::wickwin::run::{epoch_day, run, Opts};
use alpha::wickwin::watch::{hours, series_span, store_coins, write_rank};
use alpha::wickwin::windows::Span;
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "alpha-wickwin",
    about = "TK-1125: the armed windows and the stand-aside list"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// the windows, the frozen and the skipped sets
    Build {
        #[arg(long)]
        inputs: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// the hour-rank table (`alpha-wickfit watch --out DIR`); default: the inputs directory
        #[arg(long)]
        rank: Option<PathBuf>,
        #[arg(long, default_value = "/data/p42-tk599/tick-store")]
        root: PathBuf,
        /// the last day of the run (`coin_fit.LAST_DATE`: 2026-11-13 for the stored months A and B)
        #[arg(long, default_value = "2026-11-13")]
        day1: String,
        #[arg(long, default_value_t = 8)]
        shards: usize,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// an armed window needs 6 bursts known at its start (default: yes past 13.11.2026, no for the stored A / B run; `--strict-known false` gives the stored rule of 5 on any run)
        #[arg(long)]
        strict_known: Option<bool>,
        /// also write the base fills of the frozen variant (`bf.tsv`; runs the kernel on the armed windows too)
        #[arg(long, default_value_t = false)]
        bf: bool,
        /// only these coins (smoke test; the row index `w` is then not the stored one)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// the flat context of the entry engines (`wick_entry_export.py ctx`)
    Ctx {
        /// `syms.txt attrs.tsv events.tsv` (+ `rank.i16 rank-syms.txt` unless `--rank` names them)
        #[arg(long)]
        inputs: PathBuf,
        /// the output of `build`: `frozen.tsv`, `skipped.tsv`
        #[arg(long)]
        wins: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        rank: Option<PathBuf>,
        #[arg(long, default_value = M42_ROOT)]
        m42: PathBuf,
        /// the last day of the run (the NATR files hold `(day1 - 2025-12-12 + 1) * 1440` minutes)
        #[arg(long, default_value = "2026-11-13")]
        day1: String,
        /// the month: windows with `wend > ms0` and `D < ms1` (epoch ms; default the A month 14.10 - 13.11.2026, `R7_MS0` / `R7_MS1` of the Python exporter)
        #[arg(long, default_value_t = MS0_A)]
        ms0: i64,
        #[arg(long, default_value_t = MS1_A)]
        ms1: i64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// the watchlist rank table over a chosen last day
    Watch {
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = M42_ROOT)]
        m42: PathBuf,
        /// the tick store whose coin directories name the coins
        #[arg(long, default_value = "/data/p42-tk599/tick-store")]
        root: PathBuf,
        #[arg(long, default_value = "2026-11-13")]
        day1: String,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Build {
            inputs,
            out,
            rank,
            root,
            day1,
            shards,
            threads,
            strict_known,
            bf,
            only,
        } => {
            let d1 = epoch_day(&day1)?;
            let o = Opts {
                inputs,
                rank_dir: rank,
                root,
                span: strict_known.map_or(Span::new(d1), |s| Span::new_with(d1, s)),
                nsh: shards,
                threads,
                want_fills: bf,
                only,
                out,
            };
            let s = run(&o)?;
            print!("{}", s.text);
            Ok(())
        }
        Cmd::Ctx {
            inputs,
            wins,
            out,
            rank,
            m42,
            day1,
            ms0,
            ms1,
            threads,
            only,
        } => {
            let o = CtxOpts {
                inputs,
                rank_dir: rank,
                wins,
                m42,
                span: Span::new(epoch_day(&day1)?),
                ms0,
                ms1,
                only,
                threads,
                out,
            };
            print!("{}", run_ctx(&o)?.text);
            Ok(())
        }
        Cmd::Watch {
            out,
            m42,
            root,
            day1,
            threads,
            only,
        } => {
            let t0 = std::time::Instant::now();
            let d1 = epoch_day(&day1)?;
            let syms = store_coins(&root, &only)?;
            let series = series_span(&m42, &syms, threads, d1)?;
            let (nc, nh) = write_rank(&out, &series)?;
            println!(
                "watch: {} coins with minute bars of {} in the store, {} hours (expected {}); wall {:.2} s",
                nc,
                syms.len(),
                nh,
                hours(d1),
                t0.elapsed().as_secs_f64()
            );
            Ok(())
        }
    }
}
