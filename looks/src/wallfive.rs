//! TK-1125 / H-547 and H-552 (PS-1566): the wall's own step and why 5 for our entry (`alpha-look wall-five`; owner «почему там именно
//! 5%. нужно доебаться до структуры рынка», «надо как то придумать чтобы не втыкаться посередине палки если она еще летит»).
//!
//! `wall.rs`: does a stick that stands at the exchange's bound go on when a mark row lets it, or turn (against two lines that are no
//! wall). `five.rs`: do sticks end at a 5 % gap futures / index, and do our lots step there. Stored tapes, marks and lots only; the
//! gates stop the run before any word. The page: `kb/task/TK-1125/wall-five-draft.md`.

mod draws;
mod five;
mod wall;

#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub(crate) const DAY_MS: i64 = 86_400_000;
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
/// The tapes are read up to here (the study ends on 18 December).
const LAST_DAY: i64 = 20_810;
pub(crate) const DRAWS: usize = 4_000;
const DROPPED: &str = "LYNUSDT";

#[derive(clap::Args)]
pub struct Args {
    /// the prints beyond the wall of the blows of 8 % and more (`wall-beyond.tsv`)
    #[arg(long)]
    pub beyond: PathBuf,
    /// the directories of the mark rows (`<coin>.mk`)
    #[arg(long, num_args = 1.., required = true)]
    pub marks: Vec<PathBuf>,
    /// the run directories of the four grids of the map
    #[arg(long, num_args = 4, required = true)]
    pub run: Vec<PathBuf>,
    /// our futures' weight in each coin's index (`mark-mechanics/stored/coins.tsv`)
    #[arg(long)]
    pub weights: PathBuf,
    /// the ends of the blows of 2.5 % and more (`who-blow/marks25.tsv`)
    #[arg(long)]
    pub ends: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

/// One row of the vendor's one-second mark stream.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    pub t: i64,
    pub mark: f64,
    pub index: f64,
}

pub(crate) fn f(x: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

pub(crate) fn n(x: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

/// The rows of one coin from every directory, sorted by stamp, one row a stamp.
pub(crate) fn marks(dirs: &[PathBuf], coin: &str) -> Vec<Mark> {
    let mut out = Vec::new();
    for dir in dirs {
        let raw = std::fs::read(dir.join(format!("{coin}.mk"))).unwrap_or_default();
        for r in raw.chunks_exact(24) {
            let word = |at: usize| {
                r.get(at..at + 8)
                    .and_then(|x| <[u8; 8]>::try_from(x).ok())
                    .map(i64::from_le_bytes)
            };
            if let (Some(t), Some(mark), Some(index)) = (word(0), word(8), word(16)) {
                out.push(Mark {
                    t,
                    mark: f(mark) / 1e8,
                    index: f(index) / 1e8,
                });
            }
        }
    }
    out.sort_by_key(|m| m.t);
    out.dedup_by_key(|m| m.t);
    out
}

/// The last row stamped at or before `t`.
pub(crate) fn row_at(rows: &[Mark], t: i64) -> Option<usize> {
    rows.partition_point(|r| r.t <= t).checked_sub(1)
}

/// (coin-day, 3-day block) of a moment, the two clusterings of the bands.
pub(crate) fn clusters(coin: &str, t: i64) -> (String, i64) {
    let d = t.div_euclid(DAY_MS);
    (format!("{coin}/{d}"), (d - FIRST_DAY).div_euclid(3))
}

/// The tenth-quantile `p` of `v` (nearest rank).
pub(crate) fn quantile(v: &[f64], p: f64) -> f64 {
    let mut a: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    a.sort_by(f64::total_cmp);
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let at = (a.len().saturating_sub(1) as f64 * p).round() as usize;
    a.get(at).copied().unwrap_or(f64::NAN)
}

/// `work` over the items of every key, `threads` keys at a time; the results in the order of the keys.
pub(crate) fn by_key<K: Sync, T: Sync, R: Send>(
    jobs: &[(K, T)],
    threads: usize,
    work: impl Fn(&K, &T) -> R + Sync,
) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((k, v)) = jobs.get(i) else { break };
                let r = work(k, v);
                if let Ok(mut o) = out.lock() {
                    o.push((i, r));
                }
            });
        }
    });
    let mut all = out.into_inner().unwrap_or_default();
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

pub(crate) fn write(out: &Path, name: &str, text: &str) -> Result<()> {
    std::fs::write(out.join(name), text).with_context(|| name.to_string())
}

/// The two parts beside each other; each stops on its own gate.
pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    let (first, second) = std::thread::scope(|s| {
        let wall = s.spawn(|| wall::run(a));
        let five = five::run(a);
        (
            wall.join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("the wall part panicked"))),
            five,
        )
    });
    let text = format!("{}\n{}", first?, second?);
    write(&a.out, "words.txt", &text)?;
    Ok(text)
}
