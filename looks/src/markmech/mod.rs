//! `alpha-look mark-mech`: TK-1125, block M of the study of the mark price (`kb/task/TK-1125/mark-study.md`, items M1, M2, M2b, M4, F2): how the exchange makes the mark and the index. No price of ours,
//! no order, no money. Modes: `draw` (the random coin-hours, a need list for `new-highs wall-fetch`), `read` (one pass a coin: the mark rows and the futures' last price up to each stamp, kept beside
//! the rows), `liq` (the ms of the liquidations after the stamp).

mod data;
mod f2;
mod gap;
mod liq;
mod m1;
mod m2;
mod stats;

use anyhow::{bail, Context, Result};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// draw | read | liq
    #[arg(long)]
    pub mode: String,
    /// the contracts, commas or lines
    #[arg(long, default_value = "/data/p42-tk621/universe/symbols-crypto.txt")]
    pub symbols: PathBuf,
    /// the listing dates
    #[arg(long, default_value = "/data/p42-tk621/universe/contracts.csv")]
    pub contracts: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// read: the sets of mark rows, `name=dir`
    #[arg(long, num_args = 1..)]
    pub set: Vec<String>,
    /// read: where the futures' prices beside the rows are kept
    #[arg(long, default_value = "/dev/shm/tk1125-mmk")]
    pub cache: PathBuf,
    /// read, liq: the saved answers of `/fapi/v1/constituents`, `<SYM>.json`
    #[arg(long, default_value = "/data/tk1125/constituents-20261224")]
    pub weights: PathBuf,
    /// liq: the vendor's liquidation files
    #[arg(long, default_value = "/data/liq-vendor/all")]
    pub liq: PathBuf,
    /// draw: coin-hours wanted
    #[arg(long, default_value_t = 1500)]
    pub n: usize,
    /// draw: the seed
    #[arg(long, default_value_t = 20_261_224)]
    pub seed: u64,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out).context("out dir")?;
    match a.mode.as_str() {
        "draw" => data::draw(a),
        "read" => data::read(a),
        "liq" => liq::run(a),
        m => bail!("unknown mode {m}"),
    }
}
