//! TK-1127 / H-567 (`alpha-look upbit`; page `kb/task/TK-1127/upbit-notices-draft.md`): what is left after Upbit's notice on
//! Binance's futures. A blind count: no money, no lot, no exit. The pairs of notice and contract are read from a table written before
//! any price (`upbit-notices/pairs.tsv`); days 1 October - 18 December 2026 only.

pub(crate) mod measure;
pub(crate) mod stat;
mod tables;

#[cfg(test)]
mod tests;

use crate::nextwall::{DAY_MS, FIRST_DAY, LAST_DAY};
use crate::notices::{columns, parse, read_blows, read_lots, read_notices, speed, tape_days};
use alpha::wickentry::tape::{tick_of, CoinTape};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};
use measure::{Jump, Left, Tape, BOTH_MS, PATH_MS, SEC};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// the starts after the hearing: the word is the second
pub const STARTS: [i64; 3] = [2, 5, 30];
const OWN_A_PAIR: usize = 50;
/// the starts our own taker price is read from (indices of `STARTS`: h + 5 s and h + 30 s)
pub const TAKER_STARTS: [usize; 2] = [1, 2];
/// how long after the moment a taker print of our side is waited for
const TAKER_WAIT_MS: i64 = 10 * 60 * SEC;

#[derive(clap::Args)]
pub struct Args {
    /// `upbit-notices/pairs.tsv`
    #[arg(long)]
    pub pairs: PathBuf,
    /// Binance's announcements (the other exchange's notices of a coin)
    #[arg(long, default_value = "/data/tk1127/notices/notices.jsonl")]
    pub binance: PathBuf,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    pub blows: PathBuf,
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    pub lots: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

/// One notice and one contract of it.
#[derive(Clone)]
pub struct Pair {
    pub id: u64,
    pub stamp: i64,
    /// `won`, `other_new`, `delist`, `caution`, `urge`, `caution_off`
    pub kind: &'static str,
    pub coin: String,
    /// `won` / `btc_usdt` by Upbit's own text of the post, per coin; `-` for the other kinds
    pub market: String,
}

impl Pair {
    /// the way of the news: a market or a caution lifted is up
    pub fn sign(&self) -> i64 {
        match self.kind {
            "delist" | "caution" | "urge" => -1,
            _ => 1,
        }
    }
}

/// What was read around one pair's stamp.
#[derive(Default, Clone)]
pub struct Read {
    /// a print 1 % away in the 120 s before the stamp
    pub moved_before: bool,
    /// no print in the 120 s before the stamp
    pub no_print: bool,
    pub h: Option<i64>,
    pub h2: Option<i64>,
    pub jump: Option<Jump>,
    /// per `TAKER_STARTS`: ms from the moment to our side's first taker print, and the ways from its price
    pub taker: [Option<(i64, Left)>; 2],
    /// per `STARTS`
    pub left: [Option<Left>; 3],
    /// other days: per `STARTS`, the counts from the same clock time
    pub other: [Vec<Left>; 3],
    /// own jumps: per `STARTS`
    pub own: [Vec<Left>; 3],
    /// seconds with such a jump before the cut to 50
    pub own_found: usize,
    /// the price step over the price at the stamp
    pub step: f64,
}

fn kind_of(upbit_kind: &str, kind: &str) -> Option<&'static str> {
    Some(match (kind, upbit_kind) {
        ("won", _) => "won",
        ("other_new", _) => "other_new",
        ("delist", _) => "delist",
        (_, "caution_on") => "caution",
        (_, "urge") => "urge",
        (_, "caution_off") => "caution_off",
        _ => return None,
    })
}

/// The pairs read, and (contract, stamp) of every row of the table that has a contract.
pub type Table = (Vec<Pair>, Vec<(String, i64)>);

/// The pairs read (contract trading and the same coin) and every row's coin with its stamp (the busy days).
pub fn read_pairs(path: &Path) -> Result<Table> {
    let names = [
        "id",
        "stamp_ms",
        "notice_kind",
        "kind",
        "contract",
        "trading_24h",
        "same_coin",
        "market_text",
    ];
    let mut pairs = Vec::new();
    let mut all = Vec::new();
    for row in columns(path, &names)? {
        let [id, stamp, upbit_kind, kind, contract, trading, same, market] = row.as_slice() else {
            continue;
        };
        let stamp: i64 = stamp.parse()?;
        if contract != "-" {
            all.push((contract.clone(), stamp));
        }
        if trading != "yes" || same != "yes" {
            continue;
        }
        pairs.push(Pair {
            id: id.parse()?,
            stamp,
            kind: kind_of(upbit_kind, kind).with_context(|| format!("kind {upbit_kind}"))?,
            coin: contract.clone(),
            market: market.clone(),
        });
    }
    Ok((pairs, all))
}

fn floor() -> i64 {
    FIRST_DAY * DAY_MS
}

fn end() -> i64 {
    (LAST_DAY + 1) * DAY_MS
}

/// The prints of `[a, b)` inside the period.
fn slice(tape: &mut CoinTape, a: i64, b: i64) -> alpha::wickentry::tape::Slice {
    let a = a.max(floor());
    tape.slice(a, b.min(end()), a)
}

/// Count 3 from `start`, `None` when the path leaves the period or nothing printed in the 120 s before.
fn from_start(tape: &mut CoinTape, start: i64, sign: i64) -> Option<Left> {
    if start - BOTH_MS < floor() || start + PATH_MS >= end() {
        return None;
    }
    let s = slice(tape, start - BOTH_MS, start + PATH_MS + 1);
    measure::left(&Tape { t: &s.t, p: &s.pe8 }, start, sign)
}

/// The pairs with the kind of a new market taken per coin from the text.
pub fn by_text(pairs: &[Pair]) -> Vec<Pair> {
    pairs
        .iter()
        .map(|p| Pair {
            kind: match p.market.as_str() {
                "won" => "won",
                "btc_usdt" => "other_new",
                _ => p.kind,
            },
            ..p.clone()
        })
        .collect()
}

/// Our side's first taker print at or after `from` and the ways from its price.
fn taker(tape: &mut CoinTape, from: i64, sign: i64) -> Option<(i64, Left)> {
    let to = (from + TAKER_WAIT_MS + PATH_MS + 1).min(end());
    let (s, _, maker_buy) = tape.slice_usd_bm(from, to, from.max(floor()));
    let prints = Tape { t: &s.t, p: &s.pe8 };
    let (t0, p0) = measure::first_taker(&prints, &maker_buy, from, sign)?;
    if t0 - from > TAKER_WAIT_MS || t0 + PATH_MS >= end() || p0 <= 0 {
        return None;
    }
    Some((t0 - from, measure::left_at(&prints, t0, p0, sign)?))
}

/// Counts 1 - 3 around one stamp and the other days of the same clock time.
fn around(tape: &mut CoinTape, p: &Pair, days: &BTreeSet<i64>, busy: &BTreeSet<i64>) -> Read {
    let mut r = Read::default();
    let s = slice(tape, p.stamp - 2 * BOTH_MS, p.stamp + BOTH_MS + 2 * SEC);
    let (t, px) = (&s.t, &s.pe8);
    let prints = Tape { t, p: px };
    match prints.last_at(p.stamp - 1) {
        Some((at, price)) if p.stamp - at <= BOTH_MS && price > 0 => {
            let day_start = p.stamp.div_euclid(DAY_MS) * DAY_MS;
            let day = slice(tape, day_start, day_start + DAY_MS);
            r.step = tick_of(&day.pe8) / (f64_from_i64(price) / 1e8);
        }
        _ => r.no_print = true,
    }
    r.moved_before = speed::first_away(t, px, p.stamp - BOTH_MS, p.stamp, 1).is_some();
    r.h = speed::first_away(t, px, p.stamp, p.stamp + BOTH_MS, 1);
    r.h2 = speed::first_away(t, px, p.stamp, p.stamp + BOTH_MS, 2);
    let Some(h) = r.h else { return r };
    r.jump = measure::jump(&prints, h);
    let day = p.stamp.div_euclid(DAY_MS);
    r.taker = TAKER_STARTS.map(|i| {
        let sec = STARTS.get(i).copied()?;
        taker(tape, h + sec * SEC, p.sign())
    });
    for (i, sec) in STARTS.iter().enumerate() {
        let start = h + sec * SEC;
        if let Some(slot) = r.left.get_mut(i) {
            *slot = from_start(tape, start, p.sign());
        }
        for &d in days.iter().filter(|&&d| d != day && !busy.contains(&d)) {
            let got = from_start(tape, start + (d - day) * DAY_MS, p.sign());
            if let (Some(got), Some(v)) = (got, r.other.get_mut(i)) {
                v.push(got);
            }
        }
    }
    r
}

/// Count 5, the second half: the coin's own jumps of half the notice's jump in its direction, and count 3 from them.
fn own(
    tape: &mut CoinTape,
    pairs: &[(usize, &Pair)],
    reads: &mut [Read],
    days: &BTreeSet<i64>,
    notices: &[i64],
) {
    let wanted: Vec<(usize, f64, bool, i64)> = pairs
        .iter()
        .enumerate()
        .filter_map(|(k, (_, p))| {
            let j = reads.get(k)?.jump?;
            Some((k, j.pct.abs() / 2.0, j.pct >= 0.0, p.sign()))
        })
        .collect();
    let mut found: Vec<Vec<i64>> = vec![Vec::new(); wanted.len()];
    for &d in days {
        let start = d * DAY_MS;
        let s = slice(tape, start - 60 * SEC, start + DAY_MS);
        let prints = Tape { t: &s.t, p: &s.pe8 };
        for (&(_, half, up, _), out) in wanted.iter().zip(&mut found) {
            measure::own_jumps(&prints, start, half, up, notices, out);
        }
    }
    for (&(k, _, _, sign), list) in wanted.iter().zip(&found) {
        let Some(r) = reads.get_mut(k) else { continue };
        r.own_found = list.len();
        for h in measure::spread(list, OWN_A_PAIR) {
            for (i, sec) in STARTS.iter().enumerate() {
                if let (Some(got), Some(v)) =
                    (from_start(tape, h + sec * SEC, sign), r.own.get_mut(i))
                {
                    v.push(got);
                }
            }
        }
    }
}

/// What the other days and own jumps of one coin must keep clear of.
pub struct Coin {
    pub days: BTreeSet<i64>,
    /// days with a notice of either exchange on the coin
    pub busy: BTreeSet<i64>,
    /// the stamps of both exchanges on the coin
    pub notices: Vec<i64>,
}

fn read_all(
    pairs: &[Pair],
    coins: &BTreeMap<String, Coin>,
    root: &Path,
    threads: usize,
) -> Vec<Read> {
    let jobs: Vec<(&String, &Coin)> = coins.iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: Vec<Vec<(usize, Read)>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.max(1))
            .map(|_| {
                let (jobs, next) = (&jobs, &next);
                scope.spawn(move || {
                    let mut out = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(name, coin)) = jobs.get(k) else {
                            break;
                        };
                        let mine: Vec<(usize, &Pair)> = pairs
                            .iter()
                            .enumerate()
                            .filter(|(_, p)| &p.coin == name)
                            .collect();
                        let mut tape = CoinTape::with_last_day(root, name, LAST_DAY);
                        let mut reads: Vec<Read> = mine
                            .iter()
                            .map(|(_, p)| around(&mut tape, p, &coin.days, &coin.busy))
                            .collect();
                        own(&mut tape, &mine, &mut reads, &coin.days, &coin.notices);
                        out.extend(mine.iter().map(|(i, _)| *i).zip(reads));
                    }
                    out
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });
    let mut reads = vec![Read::default(); pairs.len()];
    for (i, r) in done.into_iter().flatten() {
        if let Some(slot) = reads.get_mut(i) {
            *slot = r;
        }
    }
    reads
}

pub fn run(a: &Args) -> Result<String> {
    let (pairs, rows) = read_pairs(&a.pairs)?;
    let days = tape_days(&a.tape)?;
    let universe = parse::Universe::new(days.keys().map(String::as_str));
    let binance = read_notices(&a.binance, &universe)?;
    let mut coins: BTreeMap<String, Coin> = BTreeMap::new();
    for p in &pairs {
        coins.entry(p.coin.clone()).or_insert_with(|| {
            let mut notices: Vec<i64> = binance
                .iter()
                .filter(|n| n.named.contains(&p.coin))
                .map(|n| n.release)
                .collect();
            notices.extend(rows.iter().filter(|(c, _)| *c == p.coin).map(|&(_, t)| t));
            Coin {
                days: days.get(&p.coin).cloned().unwrap_or_default(),
                busy: notices.iter().map(|t| t.div_euclid(DAY_MS)).collect(),
                notices,
            }
        });
    }
    // the 24 h of trading before the stamp: the day of stamp - 24 h has a file
    for p in &pairs {
        let day = (p.stamp - DAY_MS).div_euclid(DAY_MS);
        anyhow::ensure!(
            coins.get(&p.coin).is_some_and(|c| c.days.contains(&day)),
            "{} {}: no tape a day before the stamp",
            p.coin,
            p.id
        );
    }
    let reads = read_all(&pairs, &coins, &a.tape, a.threads);
    let blows = read_blows(&a.blows)?;
    let lots = read_lots(&a.lots)?;
    std::fs::create_dir_all(&a.out)?;
    let save = |name: &str, text: &str| std::fs::write(a.out.join(name), text);
    save("per-pair.tsv", &tables::per_pair(&pairs, &reads))?;
    save("rows.tsv", &tables::rows(&pairs, &reads))?;
    let (text, text_reads): (Vec<Pair>, Vec<Read>) = by_text(&pairs)
        .into_iter()
        .zip(reads.iter().cloned())
        .filter(|(p, _)| p.kind == "won" || p.kind == "other_new")
        .unzip();
    save("rows-text.tsv", &tables::rows(&text, &text_reads))?;
    save("word-text.txt", &tables::word(&text, &text_reads))?;
    save("behind.tsv", &tables::behind(&pairs, &blows, &lots))?;
    let word = tables::word(&pairs, &reads);
    save("word.txt", &word)?;
    Ok(word)
}
