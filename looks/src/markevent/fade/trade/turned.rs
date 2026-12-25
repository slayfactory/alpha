//! H-561 (`kb/task/TK-1125/stick-end-turned-draft.md`): where the stick ends. A row of the mark whose futures made under 0.3 % the run's way in
//! the 1.25 s before the send — is the furthest print of the next 60 s already made? Rows, marks and prints only; open half only; no $.

pub mod inputs;
pub mod measure;
pub mod object;
pub mod stats;
pub mod tables;

#[cfg(test)]
mod tests;

use anyhow::{ensure, Result};
use std::path::PathBuf;

/// `blind` = counts, where the turned rows stand and the power; `word` = the word and everything beside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Stage {
    Blind,
    Word,
}

pub struct Args {
    pub stage: Stage,
    /// `rows.tsv` of H-555 (only `coin`, `s`, `held` are read)
    pub rows: PathBuf,
    pub marks: PathBuf,
    /// the coin-hours fetched beside the store (`.mk`)
    pub more: PathBuf,
    pub tape: PathBuf,
    /// `blow-orders.tsv` of one grid of the live strategy
    pub orders: PathBuf,
    /// `lots.tsv` of the live strategy (only `phase`, `coin`, `sd`, `t_arrive_ms` are read)
    pub lots: PathBuf,
    /// the venues' spot tapes and their weights in the index
    pub spot: PathBuf,
    pub weights: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
}

pub fn run(a: &Args) -> Result<String> {
    let inputs = inputs::read(a)?;
    ensure!(!inputs.stored.is_empty(), "no stored row");
    let obs = object::observe(a, &inputs)?;
    let text = match a.stage {
        Stage::Blind => tables::blind(&obs),
        Stage::Word => tables::word(&obs, &inputs),
    };
    std::fs::create_dir_all(&a.out)?;
    let name = match a.stage {
        Stage::Blind => "blind.txt",
        Stage::Word => "word.txt",
    };
    std::fs::write(a.out.join(name), &text)?;
    Ok(text)
}
