//! TK-1127 / H-578 (`alpha-look settle`): the last half hour of a contract the exchange takes off. `--stage seen-want` / `seen`: the
//! contracts of the seen days (files of T and the day before; `tools/p42/tk1127/settle_fetch.sh` fetches them). `--stage past-want` /
//! `past`: 2024 - 11.12.2025 counted blind, from the posts, the files' existence and the klines cut to (time, quote volume);
//! `past-read`: the same contracts' prices, through the code of the seen days (`tools/p42/tk1127/settle_past.sh`).

pub mod data;
pub mod past;
pub mod play;
pub mod seen;
pub mod sim;
pub mod tape;
#[cfg(test)]
mod tests;
pub mod word;

use anyhow::{Context, Result};
use std::path::PathBuf;

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Stage {
    SeenWant,
    Seen,
    PastWant,
    Past,
    /// the prices of the past: only after the page is registered
    PastRead,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub stage: Stage,
    /// `bans.tsv` of the seen days
    #[arg(long)]
    pub bans: Option<PathBuf>,
    /// `seen-pairs.tsv`: the post's moment of each coin
    #[arg(long)]
    pub pairs: Option<PathBuf>,
    /// the table of each contract's own price bound, from the exchange's public list
    #[arg(long)]
    pub bounds: Option<PathBuf>,
    /// the contracts no picked post gave: `symbol, T_utc, post_id, release_utc, ban_utc` (stages past-*)
    #[arg(long)]
    pub lost: Option<PathBuf>,
    /// the fetched files
    #[arg(long)]
    pub files: Option<PathBuf>,
    /// the bodies `past.jsonl` of the past posts
    #[arg(long)]
    pub posts: Option<PathBuf>,
    /// the contract names of the public daily files, one a line
    #[arg(long)]
    pub symbols: Option<PathBuf>,
    /// `coin, settle_utc` of the postponements, from their texts (stage past)
    #[arg(long)]
    pub mend: Option<PathBuf>,
    /// `path, code` of the files asked (stage past)
    #[arg(long)]
    pub exists: Option<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
}

fn need<'a>(x: Option<&'a PathBuf>, name: &str) -> Result<&'a PathBuf> {
    x.with_context(|| format!("--{name}"))
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    match a.stage {
        Stage::SeenWant | Stage::Seen => seen::run(a),
        Stage::PastWant | Stage::Past | Stage::PastRead => past::run(a),
    }
}
