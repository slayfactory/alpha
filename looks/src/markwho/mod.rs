//! TK-1125 / H-550: who is thrown out by the mark (`alpha-look mark-who`; page PS-1568, `kb/task/TK-1125/mark-who-draft.md`). Question 2: do stops by
//! the mark stand at round prices. Question 1: a table of who trades with the wave. No price after a stamp, no lot, no profit: $ of prints only.
//! `--mode walk` reads the marks, the vendor's list and the tape once and dumps the rows; `--mode read` counts every table from the dump (and walks
//! the twins' coin-days once more for the 10 ms picture of question 1).

// a study reader, as `markevent`: indexes come from partition points and loops over the same vectors
#![allow(clippy::indexing_slicing)]

mod band;
mod grid;
mod list;
mod q1;
mod q2;
mod rows;
#[cfg(test)]
mod tests;
mod walk;

use anyhow::{bail, Context, Result};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// walk | read
    #[arg(long)]
    pub mode: String,
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    pub marks: PathBuf,
    /// the coin-hours fetched beside the store (`.mk`)
    #[arg(long, default_value = "/dev/shm/tk1125-mev-mark")]
    pub more: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// the vendor's liquidation files
    #[arg(long, default_value = "/data/liq-vendor/all")]
    pub liq: PathBuf,
    /// where `walk` dumps the rows and `read` takes them from
    #[arg(long)]
    pub dump: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.dump).context("dump dir")?;
    std::fs::create_dir_all(&a.out).context("out dir")?;
    match a.mode.as_str() {
        "walk" => walk::run(a),
        "read" => {
            let data = rows::Data::load(&a.dump)?;
            q1::run(a, &data)?;
            q2::run(a, &data)
        }
        m => bail!("unknown mode {m}"),
    }
}

/// `f` over `0..n` on `threads` threads, the answers in the order of the index.
pub fn parallel<T: Send>(
    n: usize,
    threads: usize,
    f: impl Fn(usize) -> T + Sync,
) -> Result<Vec<T>> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut got: Vec<(usize, T)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads.max(1))
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= n {
                            break mine;
                        }
                        mine.push((i, f(i)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().map_err(|_| anyhow::anyhow!("a thread fell")))
            .collect::<Result<Vec<_>>>()
            .map(|v| v.into_iter().flatten().collect())
    })?;
    got.sort_by_key(|x| x.0);
    Ok(got.into_iter().map(|x| x.1).collect())
}

/// SplitMix64 of the parts, one after another: the same parts give the same number on every run.
pub fn hash(parts: &[u64]) -> u64 {
    parts.iter().fold(0u64, |state, &p| {
        let mut z = (state ^ p).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    })
}
