//! TK-1127 / H-558: the trades of Binance Alpha, the part of the index we had no tape of. Stages: `alpha-fetch` (the public aggregated trades into
//! the compact tape), `alpha-tardis` (the vendor's free index-part rows of three days), `alpha-came` (what came), `alpha-index` (is the index's part
//! Alpha's last trade), `alpha-see` / `alpha-open` (the next row foretold with and without Alpha, open half only), `alpha-turn` (who turns first in a
//! blow, open half only), `alpha-lots` (counts over our lots, open half only). No $ of any lot is read, no lot is split by money.

pub(super) mod came;
mod index;
mod mark;
pub(crate) mod net;
mod turn;

#[cfg(test)]
mod tests;

use super::{Args, DAY_MS, HOUR_MS};
use alpha::wickentry::tape::{CoinTape, ROOT};
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// The venue's directory in the tape and its name in the index's parts.
pub const ALPHA: &str = "binance_alpha";
pub const RAW: &str = "binance_alpha_raw";
/// 1 October 2026 00:00 UTC: day 0 of the mark study's blocks of 3 days.
pub const OCT1_MS: i64 = 1_790_812_800_000;
/// The open half of the mark study (`mark-study.md`): blocks of 3 days from 1 October, counted from 1.
const OPEN_BLOCKS: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
/// Steps 1 - 3 read no day after 18 December.
pub const LAST_MS: i64 = OCT1_MS + (31 + 30 + 18) * DAY_MS;
/// The last day of the tick store a reader may open (an epoch day).
const LAST_DAY: i64 = 20_815;

pub fn block_of(t_ms: i64) -> i64 {
    (t_ms - OCT1_MS).div_euclid(DAY_MS).div_euclid(3) + 1
}

pub fn is_open(t_ms: i64) -> bool {
    t_ms >= OCT1_MS && OPEN_BLOCKS.contains(&block_of(t_ms))
}

/// Steps 4 - 6 refuse a day of the closed half: a moment of it stops the reading.
pub fn require_open(t_ms: i64) -> Result<()> {
    ensure!(
        is_open(t_ms),
        "moment {t_ms} is not of the open half (block {}): refused",
        block_of(t_ms)
    );
    Ok(())
}

/// The futures' prints of `[a, b)` as (ms, price x 1e8); empty when a day of them is not readable.
pub fn fut_prints(sym: &str, a: i64, b: i64) -> (Vec<i64>, Vec<f64>) {
    let mut tape = CoinTape::with_last_day(ROOT, sym, LAST_DAY);
    let s = tape.slice(a, b, a);
    if !s.ok {
        return (Vec::new(), Vec::new());
    }
    (s.t, s.pe8.iter().map(|&p| p as f64).collect())
}

/// The last price at or before `t`, of any age, and its age.
pub fn last_at(px: &[(i64, f64)], t: i64) -> Option<(f64, i64)> {
    let k = px.partition_point(|x| x.0 <= t);
    k.checked_sub(1).map(|k| (px[k].1, t - px[k].0))
}

/// Was there a row of the tape in `(a, b]`.
pub fn traded(px: &[(i64, f64)], a: i64, b: i64) -> bool {
    let k = px.partition_point(|x| x.0 <= b);
    k > 0 && px[k - 1].0 > a
}

/// A coin with an Alpha part today.
#[derive(Clone, Debug)]
pub struct Part {
    pub coin: String,
    /// the symbol of the part in `constituents`, before any `*`
    pub vsym: String,
    /// `USDT` or `USDC`
    pub quote: &'static str,
    /// the part's symbol without the quote
    pub base: String,
    /// the price x this is the index's unit
    pub mult: f64,
    pub weight: f64,
    /// today's price of the part, the index's unit
    pub price: f64,
}

/// `XUSDT`, `X*1000` or `XUSDC*uindex(USDCUSDT)`: (tape name, base, quote, multiple). A conversion by a stable coin's own index is ~1 and cancels in
/// every ratio of two prices: it is not applied, and the coins with it are named.
pub fn part_symbol(sym: &str) -> Option<(String, String, &'static str, f64)> {
    let (head, tail) = sym.split_once('*').unwrap_or((sym, ""));
    let quote = ["USDT", "USDC"].into_iter().find(|q| head.ends_with(q))?;
    let base = head.strip_suffix(quote)?.to_string();
    let mult = tail.parse::<f64>().unwrap_or(1.0);
    Some((head.to_string(), base, quote, mult))
}

/// The coins of today's parts with an Alpha part, by coin.
pub fn parts(a: &Args) -> Result<BTreeMap<String, Part>> {
    let mut out = BTreeMap::new();
    for f in std::fs::read_dir(&a.constituents).context("constituents")? {
        let path = f?.path();
        let Some(coin) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(j) = serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path)?) else {
            continue;
        };
        let Some(list) = j["constituents"].as_array() else {
            continue;
        };
        let total: f64 = list
            .iter()
            .filter_map(|c| c["weight"].as_str()?.parse::<f64>().ok())
            .sum();
        for c in list.iter().filter(|c| c["exchange"] == ALPHA) {
            let sym = c["symbol"].as_str().context("symbol")?;
            let (vsym, base, quote, mult) =
                part_symbol(sym).with_context(|| format!("{coin}: part symbol {sym}"))?;
            out.insert(
                coin.to_string(),
                Part {
                    coin: coin.to_string(),
                    vsym,
                    quote,
                    base,
                    mult,
                    weight: c["weight"].as_str().context("weight")?.parse::<f64>()? / total,
                    price: c["price"].as_str().context("price")?.parse()?,
                },
            );
        }
    }
    Ok(out)
}

/// `plan/hours.tsv` of `mark-spot --stage plan`: coin -> hour numbers, and the sources of `plan/sources.tsv`.
pub struct Plan {
    pub hours: BTreeMap<String, Vec<i64>>,
    pub sources: BTreeMap<String, Vec<super::Source>>,
}

pub fn plan(a: &Args) -> Result<Plan> {
    let mut at = a.clone();
    at.work.clone_from(&a.plan);
    Ok(Plan {
        hours: super::hours(&at)?,
        sources: super::sources(&at)?,
    })
}

/// A lot of ours as far as the send: coin, moment of the send, the way of the lot. No price of it and no money.
#[derive(Clone, Debug)]
pub struct Lot {
    pub book: &'static str,
    pub coin: String,
    pub send: i64,
}

/// The live strategy's lots (cell 3404, the grid of phase 0: `t_in` less the flight) and the lots against the wave (the named cell of
/// `mark-fade-trade`: the row's stamp + 246 ms). Only the columns named are read.
pub fn lots(a: &Args) -> Result<Vec<Lot>> {
    let mut out = Vec::new();
    for (book, path, cell, coin, at, add) in [
        ("live", &a.live, "3404", "coin", "t_in_ms", -5),
        ("wave", &a.wave, "stop 1 push, O1", "coin", "s", 246),
    ] {
        let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty lots")?.split('\t').collect();
        let col = |n: &str| {
            head.iter()
                .position(|h| *h == n)
                .with_context(|| format!("{n} in {}", path.display()))
        };
        let (cc, cn, ct) = (col("cell")?, col(coin)?, col(at)?);
        let phase = head.iter().position(|h| *h == "phase");
        for line in lines {
            let f: Vec<&str> = line.split('\t').collect();
            if f.get(cc) != Some(&cell) || phase.is_some_and(|p| f.get(p) != Some(&"0")) {
                continue;
            }
            let t: i64 = f.get(ct).context("short line")?.parse()?;
            out.push(Lot {
                book,
                coin: (*f.get(cn).context("short line")?).to_string(),
                send: t + add,
            });
        }
    }
    Ok(out)
}

/// The hours of the tape a reading of the lots needs: a minute before the send and the send.
pub fn lot_hours(lots: &[Lot], coins: &BTreeMap<String, Part>) -> BTreeSet<(String, i64)> {
    lots.iter()
        .filter(|l| coins.contains_key(&l.coin) && is_open(l.send))
        .flat_map(|l| {
            [
                (l.coin.clone(), (l.send - 60_000).div_euclid(HOUR_MS)),
                (l.coin.clone(), l.send.div_euclid(HOUR_MS)),
            ]
        })
        .collect()
}

pub fn dir(a: &Args) -> PathBuf {
    a.work.join("out")
}

pub fn write(a: &Args, name: &str, text: &str) -> Result<()> {
    std::fs::create_dir_all(dir(a))?;
    std::fs::write(dir(a).join(name), text)?;
    print!("{text}");
    Ok(())
}

pub fn run(a: &Args) -> Result<bool> {
    match a.stage.as_str() {
        "alpha-fetch" => net::fetch(a)?,
        "alpha-tardis" => net::tardis(a)?,
        "alpha-came" => came::run(a)?,
        "alpha-index" => index::run(a)?,
        "alpha-see" => mark::run(a, false)?,
        "alpha-open" => mark::run(a, true)?,
        "alpha-turn" => turn::run(a)?,
        "alpha-lots" => turn::lots(a)?,
        _ => return Ok(false),
    }
    Ok(true)
}
