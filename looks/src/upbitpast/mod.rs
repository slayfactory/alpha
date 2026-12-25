//! TK-1127 / H-569 (`alpha-look upbit-past`; the law is the page `kb/task/TK-1127/upbit-past-draft.md`, PS-1571): Upbit's new-market
//! notices of 1 January 2024 - 11 December 2025 beside Binance's public futures aggTrades, two words. The stage `gate` runs the same
//! rules over the seen pairs of H-567 (1 October - 18 December 2026); no other day is read.

pub(crate) mod fetch;
pub(crate) mod stat;
mod tables;
mod trade;

#[cfg(test)]
mod tests;

use crate::notices::{columns, speed};
use anyhow::{bail, Context, Result};
use fetch::DAY_MS;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use trade::{Entry, First, Tape};

const SEC: i64 = 1_000;
const MIN: i64 = 60 * SEC;
const HOUR: i64 = 60 * MIN;
const WEEK: i64 = 7 * DAY_MS;
/// the two stretches of stamps this reader may see, as days since 1970: the page's and H-567's
const ALLOWED: [(i64, i64); 2] = [(19_723, 20_434), (20_727, 20_806)];
/// a print this far from the last one before the stamp is the hearing
const HEARD_PCT: i64 = 1;
/// a pair whose first second goes under this has no hearing
pub const HEARING_PCT: f64 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    /// the seen pairs of H-567 by the same rules
    Gate,
    /// the page's «Counted first»: no price after h + 5 s
    Blind,
    /// the two words, the rows, the placebo
    Words,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, value_enum)]
    pub stage: Stage,
    /// `upbit-past/pairs.tsv` (for `gate`: `upbit-notices/pairs.tsv`)
    #[arg(long)]
    pub pairs: PathBuf,
    /// where the zips live while they are read
    #[arg(long, default_value = "/dev/shm/tk1127-upbit")]
    pub work: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
}

/// One notice and one contract of it.
#[derive(Clone, Debug)]
pub struct Pair {
    pub id: u64,
    pub stamp: i64,
    pub won: bool,
    /// the contract
    pub coin: String,
    /// Upbit had no market of this coin before the post
    pub new_coin: bool,
}

impl Pair {
    /// the day of the stamp, UTC, as days since 1970
    pub fn day(&self) -> i64 {
        self.stamp.div_euclid(DAY_MS)
    }
}

/// What one pair's prints say, and the prints.
pub struct Read {
    pub pair: Pair,
    pub tape: Tape,
    /// a print 1 % away in the 120 s before the stamp
    pub moved_before: bool,
    /// the range of the 10 min before the stamp, %
    pub range10: f64,
    pub h: Option<i64>,
    pub first: Option<First>,
    /// the price step over the price at the stamp
    pub step: f64,
    /// days without a public file
    pub missing: Vec<String>,
    /// the same clock time one week earlier: its prints and the start of its largest 1 s rise of 3 % and more
    pub week: Option<(Tape, Option<i64>)>,
}

impl Read {
    /// The pair takes part in the words.
    pub fn heard(&self) -> Option<(i64, First)> {
        let f = self.first?;
        (f.jump.abs() >= HEARING_PCT).then_some((self.h?, f))
    }

    /// Our price `after` ms from `h`.
    pub fn entry(&self, after: i64, sign: i64, first: bool) -> Option<Entry> {
        trade::entry(&self.tape, self.h? + after, sign, first)
    }
}

/// Stops on a stamp outside the two stretches.
pub fn allowed(stamp: i64) -> Result<()> {
    let day = stamp.div_euclid(DAY_MS);
    if ALLOWED.iter().any(|&(a, b)| (a..b).contains(&day)) {
        return Ok(());
    }
    bail!("stamp {stamp} is a closed day: only 2024-01-01..2025-12-11 and 2026-10-01..2026-12-18")
}

/// The pairs of the past table, or (`seen`) of H-567's with the market taken from the text.
pub fn read_pairs(path: &Path, seen: bool) -> Result<Vec<Pair>> {
    let names: [&str; 8] = if seen {
        [
            "id",
            "stamp_ms",
            "kind",
            "contract",
            "trading_24h",
            "same_coin",
            "market_text",
            "notice_kind",
        ]
    } else {
        [
            "id",
            "stamp_ms",
            "kind",
            "contract",
            "trading_24h",
            "same_coin",
            "new_coin",
            "coin",
        ]
    };
    let mut pairs = Vec::new();
    for row in columns(path, &names)? {
        let [id, stamp, kind, contract, trading, same, market, extra] = row.as_slice() else {
            continue;
        };
        let new_kind = kind == "won" || kind == "other_new";
        if !new_kind || trading != "yes" || same != "yes" {
            continue;
        }
        let stamp: i64 = stamp.parse()?;
        allowed(stamp)?;
        let (won, new_coin) = if seen {
            let won = match market.as_str() {
                "won" => true,
                "btc_usdt" => false,
                _ => kind == "won",
            };
            (won, extra.starts_with("new"))
        } else {
            (kind == "won", market == "yes")
        };
        pairs.push(Pair {
            id: id.parse()?,
            stamp,
            won,
            coin: contract.clone(),
            new_coin,
        });
    }
    pairs.sort_by_key(|p| (p.stamp, p.coin.clone()));
    Ok(pairs)
}

fn read_one(work: &Path, pair: &Pair, placebo: bool) -> Result<Read> {
    let dir = work.join(format!("{}-{}", pair.coin, pair.stamp));
    let mut missing = Vec::new();
    let st = pair.stamp;
    let tape = fetch::cut(
        &dir,
        &pair.coin,
        st - 11 * MIN,
        st + 2 * HOUR + MIN,
        Some(st),
        &mut missing,
    )?;
    let week = if placebo {
        let w = st - WEEK;
        let mut gone = Vec::new();
        let t = fetch::cut(
            &dir,
            &pair.coin,
            w - 2 * MIN,
            w + 2 * HOUR + MIN,
            None,
            &mut gone,
        )?;
        let rise = trade::largest_rise(&t, w, HOUR, HEARING_PCT);
        Some((t, rise))
    } else {
        None
    };
    std::fs::remove_dir_all(&dir)?;

    let k = tape.from(st);
    let p0 = k.checked_sub(1).and_then(|i| {
        let t = *tape.t.get(i)?;
        (st - t <= 2 * MIN).then_some(*tape.p.get(i)?)
    });
    let a = tape.from(st - 10 * MIN);
    let before = tape.p.get(a..k).unwrap_or_default();
    let (lo, hi) = before
        .iter()
        .chain(p0.iter())
        .fold((i64::MAX, 0), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let range10 = if hi > 0 && lo > 0 {
        (alpha::wickwalk::num::f64_from_i64(hi) / alpha::wickwalk::num::f64_from_i64(lo) - 1.0)
            * 100.0
    } else {
        0.0
    };
    let moved_before = speed::first_away(&tape.t, &tape.p, st - 2 * MIN, st, HEARD_PCT).is_some();
    let h = speed::first_away(&tape.t, &tape.p, st, st + 2 * MIN, HEARD_PCT);
    let first = h.and_then(|h| trade::first_second(&tape, h));
    let step = p0.map_or(0.0, |p| {
        tape.step / (alpha::wickwalk::num::f64_from_i64(p) / 1e8)
    });
    Ok(Read {
        pair: pair.clone(),
        tape,
        moved_before,
        range10,
        h,
        first,
        step,
        missing,
        week,
    })
}

fn read_all(a: &Args, pairs: &[Pair]) -> Result<Vec<Read>> {
    let placebo = a.stage == Stage::Words;
    let next = AtomicUsize::new(0);
    let got: Mutex<Vec<(usize, Result<Read>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..a.threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(p) = pairs.get(i) else { break };
                let r = read_one(&a.work, p, placebo)
                    .with_context(|| format!("{} {}", p.coin, p.stamp));
                if let Ok(mut g) = got.lock() {
                    g.push((i, r));
                }
            });
        }
    });
    let mut got = got
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a reader died"))?;
    if got.len() != pairs.len() {
        bail!("{} of {} pairs read", got.len(), pairs.len());
    }
    got.sort_by_key(|g| g.0);
    got.into_iter().map(|g| g.1).collect()
}

pub fn run(a: &Args) -> Result<String> {
    let pairs = read_pairs(&a.pairs, a.stage == Stage::Gate)?;
    std::fs::create_dir_all(&a.work)?;
    std::fs::create_dir_all(&a.out)?;
    let reads = read_all(a, &pairs)?;
    let (name, files) = match a.stage {
        Stage::Gate => ("gate", tables::gate(&reads)),
        Stage::Blind => ("blind", tables::blind(&reads)),
        Stage::Words => ("words", tables::words(&reads)),
    };
    let mut summary = format!("{name}: {} pairs read\n", reads.len());
    for (file, text) in files {
        let path = a.out.join(&file);
        std::fs::write(&path, &text).with_context(|| path.display().to_string())?;
        if Path::new(&file).extension().is_some_and(|e| e == "txt") {
            summary.push_str(&text);
        }
    }
    Ok(summary)
}
