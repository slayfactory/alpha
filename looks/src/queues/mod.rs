//! TK-1129, `kb/task/TK-1129/queues.md`: whose queue a late print waited in. `tapes` reads our own record beside the exchange
//! (`alpha collect probe`, one directory a connection), `sends` the vendor's days with arrival stamps at live's sends, `lots`
//! the stored lots by the lateness their sends' news had. Stored files only, no engine.

mod lots;
mod sends;
mod tapes;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use anyhow::Result;

#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    what: What,
}

#[derive(clap::Subcommand)]
enum What {
    /// our tapes: `--line DIR` a connection, each with its `prints-*.tsv.zst`
    Tapes {
        #[arg(long = "line", required = true)]
        lines: Vec<PathBuf>,
    },
    /// the vendor's trade days beside live's sends
    Sends {
        /// `live.tsv`: grid, coin, side, send ms, day
        #[arg(long)]
        sends: PathBuf,
        /// `trades-COIN-DAY.csv.gz`
        #[arg(long)]
        days: PathBuf,
        /// `COIN-MINUTE.gz` raw messages, for the exchange's own event time
        #[arg(long)]
        raw: Option<PathBuf>,
        /// one row a send
        #[arg(long)]
        out: PathBuf,
    },
    /// the stored lots by the news' lateness at their send, and the lots of the busy minutes
    Lots {
        /// `trades-COIN-DAY.csv.gz`
        #[arg(long)]
        days: PathBuf,
        /// the 4 ms tables of the lots
        tables: Vec<PathBuf>,
    },
}

pub fn run(args: &Args) -> Result<()> {
    match &args.what {
        What::Tapes { lines } => tapes::run(lines),
        What::Sends {
            sends,
            days,
            raw,
            out,
        } => sends::run(sends, days, raw.as_deref(), out),
        What::Lots { days, tables } => lots::run(days, tables),
    }
}

/// A sorted sample's quantile, straight between its two neighbours.
fn quantile(v: &[f64], p: f64) -> f64 {
    let Some(last) = v.len().checked_sub(1) else {
        return f64::NAN;
    };
    let x = alpha::wickwalk::num::f64_from_usize(last) * p;
    let below = x.floor();
    let i = (0..=last)
        .rev()
        .find(|&i| alpha::wickwalk::num::f64_from_usize(i) <= below)
        .unwrap_or(0);
    let a = v.get(i).copied().unwrap_or(f64::NAN);
    let b = v.get((i + 1).min(last)).copied().unwrap_or(a);
    a + (x - below) * (b - a)
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

fn pct(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    100.0 * alpha::wickwalk::num::f64_from_usize(part) / alpha::wickwalk::num::f64_from_usize(whole)
}
