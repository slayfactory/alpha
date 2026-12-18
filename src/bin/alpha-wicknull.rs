//! TK-1125: the wick nulls and the per-coin metrics (`alpha::wicknull`).
//! `alpha-wicknull metrics (--in DIR | --walk DIR --fills F.tsv | --walks MANIFEST [--extra DIR --extra-cells a,b]) --out DIR [--excl UAIUSDT]`; every input takes `[--month 2026-10-14:2026-11-13]` (FIRST:LAST, UTC days, both inclusive) — the per-coin table and the per-cell summary of every cell, in % of the coin's one capital.
//! `alpha-wicknull null (--in DIR | --walk DIR --fills F.tsv) --jobs JOBS.tsv --out DIR [--ndraw 1000] [--seed 7] [--threads N]` — the nulls, the money-matched nulls and the «lower at k of n phases» verdicts of a jobs file.
//! The flat formats: `src/wicknull/io.rs`, `src/wicknull/run.rs`; the exporter and the equality check: `tools/p42/tk1125/wick_null_export.py`, `wick_null_compare.py`.

use alpha::wicknull::io::{add_extra, read_jobs, read_nullin, read_walk, read_walks, Run};
use alpha::wicknull::run::{run_jobs, run_metrics, write_null_out};
use alpha::wicknull::Month;
use anyhow::{bail, Result};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "alpha-wicknull",
    about = "TK-1125: the wick nulls and per-coin metrics"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args)]
struct Input {
    /// a run directory written by the glue (`fills.f64`, `m.f64`, `cells.txt`, `coins.tsv`)
    #[arg(long = "in")]
    input: Option<PathBuf>,
    /// the output directory of `alpha-wick walk` (`rows.f64`, `m.f64`, `cells.txt`); needs `--fills`
    #[arg(long)]
    walk: Option<PathBuf>,
    /// the walker's fills file (the entry times, sides, symbols and capitals)
    #[arg(long)]
    fills: Option<PathBuf>,
    /// several walker outputs in one resident run: a tab file `prefix, walk dir, fills tsv` per line, every cell enters as `prefix + cell`
    #[arg(long)]
    walks: Option<PathBuf>,
    /// a `--in` directory whose cells `--extra-cells` (comma separated) join the run (the stored references `ph<P>|ref`), coins matched by symbol
    #[arg(long, requires = "extra_cells")]
    extra: Option<PathBuf>,
    #[arg(long, requires = "extra")]
    extra_cells: Option<String>,
    /// the month of the pass, FIRST:LAST (UTC days, both inclusive): a fill counts when its entry lies in it; the daily returns of the Sharpe are the days of it
    #[arg(long, default_value = "2026-10-14:2026-11-13", value_parser = Month::parse)]
    month: Month,
}

impl Input {
    fn load(&self) -> Result<Run> {
        let mut run = match (&self.input, &self.walk, &self.fills, &self.walks) {
            (Some(d), None, None, None) => read_nullin(d, self.month)?,
            (None, Some(d), Some(f), None) => read_walk(d, f, self.month)?,
            (None, None, None, Some(m)) => read_walks(m, self.month)?,
            _ => bail!(
                "give either --in DIR, or --walk DIR together with --fills F.tsv, or --walks MANIFEST"
            ),
        };
        if let (Some(d), Some(n)) = (&self.extra, &self.extra_cells) {
            add_extra(&mut run, d, n)?;
        }
        Ok(run)
    }
}

#[derive(Subcommand)]
enum Cmd {
    /// the per-coin metric table and the per-cell summary
    Metrics {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        out: PathBuf,
        /// the coin left out of the «ex-» columns
        #[arg(long, default_value = "UAIUSDT")]
        excl: String,
    },
    /// the nulls and verdicts of a jobs file
    Null {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        jobs: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1000)]
        ndraw: usize,
        #[arg(long, default_value_t = 7)]
        seed: u32,
        #[arg(long, default_value_t = 8)]
        threads: usize,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Metrics { input, out, excl } => {
            let t = Instant::now();
            let run = input.load()?;
            run_metrics(&run, &excl, &out)?;
            eprintln!(
                "{{\"stage\":\"metrics\",\"cells\":{},\"wall_s\":{:.2}}}",
                run.cells.len(),
                t.elapsed().as_secs_f64()
            );
        }
        Cmd::Null {
            input,
            jobs,
            out,
            ndraw,
            seed,
            threads,
        } => {
            let t = Instant::now();
            let run = input.load()?;
            let js = read_jobs(&jobs)?;
            let read_s = t.elapsed().as_secs_f64();
            let o = run_jobs(&run, &js, ndraw, seed, threads)?;
            let compute_s = t.elapsed().as_secs_f64();
            write_null_out(&o, &out)?;
            eprintln!(
                "{{\"stage\":\"null\",\"jobs\":{},\"sets\":{},\"ndraw\":{},\"draws\":{},\"threads\":{},\"read_s\":{:.2},\"plan_s\":{:.2},\"draw_s\":{:.2},\"compute_wall_s\":{:.2},\"wall_s\":{:.2}}}",
                js.len(),
                o.n_sets,
                ndraw,
                o.n_sets * ndraw,
                threads,
                read_s,
                o.plan_s,
                o.draw_s,
                compute_s,
                t.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}
