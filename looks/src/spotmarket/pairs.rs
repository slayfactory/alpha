//! The universe. Without `keys.txt`: every archive symbol with its base, quote and class (`pairs.tsv`) and `wanted.txt` (the symbols whose candle files are to be listed). With it: `candles.list` for the download.

use super::{read, Args, FIRST_DAY, LAST_DAY};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

pub const OURS: [&str; 3] = ["USDT", "USDC", "FDUSD"];
/// Dollar and fiat bases: a pair of one of these with our quotes is stable-to-stable.
const STABLE: [&str; 24] = [
    "USDT", "USDC", "FDUSD", "TUSD", "USDP", "BUSD", "DAI", "USD1", "USDE", "PYUSD", "RLUSD",
    "USDS", "XUSD", "BFUSD", "U", "AEUR", "EURI", "EUR", "GBP", "TRY", "BRL", "AUD", "UST", "USDD",
];
/// Quotes an archive symbol that `exchangeInfo` no longer names is cut by.
const QUOTES: [&str; 24] = [
    "USDT", "USDC", "FDUSD", "TUSD", "BUSD", "USDP", "TRY", "BTC", "ETH", "BNB", "EUR", "BRL",
    "JPY", "GBP", "AUD", "ARS", "MXN", "PLN", "RON", "ZAR", "COP", "USD1", "DAI", "U",
];

/// `in`, `leveraged`, `stable`, `lyn` or `other-quote`.
pub fn class(sym: &str, base: &str, quote: &str, bases: &BTreeSet<String>) -> &'static str {
    let leveraged = ["UP", "DOWN", "BULL", "BEAR"].iter().any(|s| {
        base.strip_suffix(s)
            .is_some_and(|b| b.len() >= 3 && bases.contains(b))
    });
    if !OURS.contains(&quote) {
        "other-quote"
    } else if sym.starts_with("LYN") && base == "LYN" {
        "lyn"
    } else if leveraged {
        "leveraged"
    } else if STABLE.contains(&base) {
        "stable"
    } else {
        "in"
    }
}

/// Symbol -> (base, quote, tick size as the exchange says today; 0 when it no longer names the symbol).
fn exchange(a: &Args) -> Result<BTreeMap<String, (String, String, f64)>> {
    let text = std::fs::read_to_string(a.work.join("exchangeInfo.json"))?;
    let j: serde_json::Value = serde_json::from_str(&text)?;
    let mut out = BTreeMap::new();
    for s in j
        .get("symbols")
        .and_then(|v| v.as_array())
        .context("no symbols")?
    {
        let get = |k: &str| s.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let tick = s
            .get("filters")
            .and_then(|v| v.as_array())
            .and_then(|f| {
                f.iter()
                    .find_map(|x| x.get("tickSize").and_then(|v| v.as_str()))
            })
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        out.insert(get("symbol"), (get("baseAsset"), get("quoteAsset"), tick));
    }
    Ok(out)
}

fn cut(sym: &str) -> Option<(String, String)> {
    let q = QUOTES
        .iter()
        .find(|q| sym.len() > q.len() && sym.ends_with(*q))?;
    Some((sym.strip_suffix(q)?.to_string(), (*q).to_string()))
}

fn universe(a: &Args) -> Result<()> {
    let info = exchange(a)?;
    let syms = std::fs::read_to_string(a.work.join("spot.txt"))?;
    let rows: Vec<(String, String, String, f64)> = syms
        .lines()
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let (b, q, tick) = match info.get(s) {
                Some((b, q, t)) => (b.clone(), q.clone(), *t),
                None => {
                    let (b, q) = cut(s)?;
                    (b, q, 0.0)
                }
            };
            Some((s.to_string(), b, q, tick))
        })
        .collect();
    let bases: BTreeSet<String> = rows.iter().map(|r| r.1.clone()).collect();
    let mut table = String::from("symbol\tbase\tquote\tclass\ttick\n");
    let mut wanted = String::new();
    let mut n: BTreeMap<&str, usize> = BTreeMap::new();
    for (sym, base, quote, tick) in &rows {
        let c = class(sym, base, quote, &bases);
        *n.entry(c).or_default() += 1;
        writeln!(table, "{sym}\t{base}\t{quote}\t{c}\t{tick}")?;
        if matches!(c, "in" | "other-quote") {
            writeln!(wanted, "{sym}")?;
        }
    }
    std::fs::write(a.out.join("pairs.tsv"), table)?;
    std::fs::write(a.work.join("wanted.txt"), wanted)?;
    println!(
        "archive symbols {}, cut into base/quote {}, by class {n:?}",
        syms.lines().count(),
        rows.len()
    );
    Ok(())
}

/// The day range a candle file covers: `2026-10` (a month) or `2026-12-01` (a day).
fn span(stamp: &str) -> Result<(i64, i64)> {
    if stamp.len() == 10 {
        let d = read::day_of(stamp)?;
        return Ok((d, d));
    }
    let first = read::day_of(&format!("{stamp}-01"))?;
    let (y, m) = stamp.split_once('-').context("month")?;
    let (y, m): (i32, u32) = (y.parse()?, m.parse()?);
    let next = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    Ok((
        first,
        read::day_of(&format!("{}-{:02}-01", next.0, next.1))? - 1,
    ))
}

/// The files to take: a monthly file that lies inside the window, else the daily files of the window that no monthly file taken covers. Only `in` pairs need minutes; `other-quote` pairs too (turnover).
pub fn pick(keys: &[&str]) -> Result<Vec<String>> {
    let parse = |k: &str| -> Result<(i64, i64)> {
        let name = k.rsplit('/').next().context("key")?;
        let stamp = name
            .strip_suffix(".zip")
            .and_then(|n| n.split_once("-1m-"))
            .context("name")?
            .1;
        span(stamp)
    };
    let mut taken: Vec<(i64, i64)> = Vec::new();
    let mut out = Vec::new();
    for monthly in [true, false] {
        for &k in keys.iter().filter(|k| k.contains("/monthly/") == monthly) {
            let (a, b) = parse(k)?;
            if a < FIRST_DAY || b > LAST_DAY || taken.iter().any(|&(x, y)| a >= x && b <= y) {
                continue;
            }
            taken.push((a, b));
            out.push(k.to_string());
        }
    }
    Ok(out)
}

fn candles(a: &Args) -> Result<()> {
    let class_of: BTreeMap<String, String> = read::tsv(&a.out.join("pairs.tsv"))?
        .into_iter()
        .map(|r| {
            Ok((
                read::cell(&r, 0)?.to_string(),
                read::cell(&r, 3)?.to_string(),
            ))
        })
        .collect::<Result<_>>()?;
    let text = std::fs::read_to_string(a.work.join("keys.txt"))?;
    let mut by_sym: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for k in text.lines() {
        if let Some(sym) = k.split('/').nth(4) {
            by_sym.entry(sym).or_default().push(k);
        }
    }
    let (mut mine, mut other) = (String::new(), String::new());
    for (sym, keys) in &by_sym {
        let list = match class_of.get(*sym).map(String::as_str) {
            Some("in") => &mut mine,
            Some("other-quote") => &mut other,
            _ => continue,
        };
        for k in pick(keys)? {
            let name = k.rsplit('/').next().context("key")?;
            writeln!(list, "https://data.binance.vision/{k}\t{name}")?;
        }
    }
    std::fs::write(a.work.join("candles.list"), &mine)?;
    std::fs::write(a.work.join("other.list"), &other)?;
    println!(
        "candle files: our pairs {}, other quotes {}",
        mine.lines().count(),
        other.lines().count()
    );
    Ok(())
}

pub fn run(a: &Args) -> Result<()> {
    if a.work.join("keys.txt").exists() {
        candles(a)
    } else {
        universe(a)
    }
}
