//! `alpha-look mark-spot` (TK-1125, F3 of the study of the mark): the index from the venues' own trades. Three stages: `plan` (which coin-hours, which
//! files), `fetch` (the vendor's and the archives' trade files into compact tapes), `read` (the index rebuilt, the next row foretold, who leads).
//! Blind mechanics: nothing of the futures' price after a row is printed. The weights and the venues of the index are today's (`/fapi/v1/constituents`).
#![allow(
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a study reader over tables of fixed shape: the indices are bounded by the arrays' own sizes (a wrong one must stop the reading), and ms, counts and bin numbers are far inside what f64, i64 and usize hold"
)]

mod alpha;
mod fetch;
mod leaders;
mod plan;
mod pools;
pub(crate) mod read;

use anyhow::{bail, Result};
use std::path::PathBuf;

pub const HOUR_MS: i64 = 3_600_000;
pub const DAY_MS: i64 = 86_400_000;
/// The futures of our own, as a source: its tape is the tick store.
pub const FUT: &str = "binance_future";
pub const GATE: &str = "gate";
pub const KUCOIN: &str = "kucoin";
/// The venues whose hour files the vendor has.
pub const VENDOR: [&str; 5] = [
    "binance_spot",
    "okx_spot",
    "bybit_spot",
    "bitget_spot",
    "kraken_spot",
];

#[derive(clap::Args, Debug, Clone)]
pub struct Args {
    /// plan | fetch | read | alpha-{fetch,tardis,came,index,see,open,turn,lots} | pool-{rough,exact}
    #[arg(long)]
    pub stage: String,
    /// plan, lists, small outputs
    #[arg(long)]
    pub work: PathBuf,
    /// `<SYM>.json` of `/fapi/v1/constituents`
    #[arg(long, default_value = "/data/tk1125/constituents-20261224")]
    pub constituents: PathBuf,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    pub blows: PathBuf,
    /// the mark and index rows
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    pub mark: PathBuf,
    /// the compact spot tapes (written by `fetch`)
    #[arg(long, default_value = "/dev/shm/tk1125-spot-tape")]
    pub tape: PathBuf,
    /// read: the moment of a row (ms before its stamp) for the forecasts, in place of the fitted one; the outputs then go to `out-<lag>`
    #[arg(long)]
    pub lag: Option<i64>,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    /// alpha stages: the work directory of `plan` (its `hours.tsv`, `sources.tsv`)
    #[arg(long, default_value = "/data/tk1125/mark-spot")]
    pub plan: PathBuf,
    /// alpha stages: the live strategy's lots (only coin and send moment are read)
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    pub live: PathBuf,
    /// alpha stages: the lots against the wave (only coin and send moment are read)
    #[arg(long, default_value = "/data/tk1125/mark-fade/trade/lots.tsv")]
    pub wave: PathBuf,
    /// alpha-fetch: these coins only; their lines replace those of the tables written before
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
    /// pool stages: the downloaded candles and events
    #[arg(long, default_value = "/dev/shm/tk1127-pools")]
    pub dex: PathBuf,
    /// pool stages: the tables
    #[arg(long, default_value = "/data/tk1127/pools")]
    pub dex_out: PathBuf,
}

pub fn run(a: &Args) -> Result<()> {
    match a.stage.as_str() {
        "plan" => plan::run(a),
        "fetch" => fetch::run(a),
        "read" => read::run(a),
        s => {
            if !alpha::run(a)? && !pools::run(a)? {
                bail!("unknown stage {s}");
            }
            Ok(())
        }
    }
}

/// One source of one coin's index, as planned.
#[derive(Clone, Debug)]
pub struct Source {
    /// the vendor's exchange name, `gate`, `kucoin`, `binance_future`, or `-` (no tape to be had)
    pub venue: String,
    /// the exchange's own name in `constituents`
    pub name: String,
    pub vsym: String,
    pub weight: f64,
    /// the price x this is the index's unit
    pub mult: f64,
    /// a second tape of the same venue: the price is multiplied (`*`) or divided (`/`) by it
    pub leg: Option<(char, String)>,
}

/// `work/sources.tsv`: coin -> its sources.
pub fn sources(a: &Args) -> Result<std::collections::BTreeMap<String, Vec<Source>>> {
    let text = std::fs::read_to_string(a.work.join("sources.tsv"))?;
    let mut out: std::collections::BTreeMap<String, Vec<Source>> = Default::default();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        anyhow::ensure!(f.len() == 8, "sources.tsv: {line}");
        out.entry(f[0].to_string()).or_default().push(Source {
            venue: f[1].into(),
            name: f[2].into(),
            vsym: f[3].into(),
            weight: f[4].parse()?,
            mult: f[5].parse()?,
            leg: f[6]
                .chars()
                .next()
                .filter(|&c| c != '-')
                .map(|c| (c, f[7].into())),
        });
    }
    Ok(out)
}

/// `work/hours.tsv`: coin -> hour numbers, ascending.
pub fn hours(a: &Args) -> Result<std::collections::BTreeMap<String, Vec<i64>>> {
    let text = std::fs::read_to_string(a.work.join("hours.tsv"))?;
    let mut out: std::collections::BTreeMap<String, Vec<i64>> = Default::default();
    for line in text.lines().skip(1) {
        let mut f = line.split('\t');
        let (Some(c), Some(h)) = (f.next(), f.next()) else {
            bail!("hours.tsv: {line}")
        };
        out.entry(c.to_string()).or_default().push(h.parse()?);
    }
    Ok(out)
}

/// (stamp ms, mark, index) of a coin, the integers of the store as numbers.
pub fn mark_rows(a: &Args, sym: &str) -> Vec<(i64, f64, f64)> {
    std::fs::read(a.mark.join(format!("{sym}.mk")))
        .unwrap_or_default()
        .chunks_exact(24)
        .map(|r| {
            let g = |at: usize| i64::from_le_bytes(r[at..at + 8].try_into().unwrap_or_default());
            (g(0), g(8) as f64, g(16) as f64)
        })
        .collect()
}
