//! What the exact check reads: the pools' swap events (price after each, block time as the clock) and the vendor's ticker of a coin.

use super::event::{amounts, price};
use super::Pool;
use anyhow::{ensure, Context, Result};
use std::io::Read;
use std::path::Path;

/// (ms, price): a price as it stood from this moment.
pub type Series = Vec<(i64, f64)>;

/// (ms, amount of the token, amount of the quote) of every swap.
pub type Deals = Vec<(i64, f64, f64)>;

/// The swaps' own price over the `w` ms up to `t`, weighted by volume; `w` = 0 or a silent window: the last swap's.
pub fn executed(d: &[(i64, f64, f64)], t: i64, w: i64) -> Option<f64> {
    let k = d.partition_point(|x| x.0 <= t);
    let j = d.partition_point(|x| x.0 <= t - w).min(k.checked_sub(1)?);
    let j = if w == 0 { k - 1 } else { j };
    let (token, quote) = d
        .get(j..k)?
        .iter()
        .fold((0.0, 0.0), |a, x| (a.0 + x.1, a.1 + x.2));
    (token > 0.0).then(|| quote / token)
}

/// The last value at or before `t`.
pub fn last(s: &[(i64, f64)], t: i64) -> Option<(i64, f64)> {
    s.get(s.partition_point(|x| x.0 <= t).checked_sub(1)?)
        .copied()
}

/// The time mean of the step function over the `w` ms up to `t`; `None` when nothing stood at its start.
pub fn mean(s: &[(i64, f64)], t: i64, w: i64) -> Option<f64> {
    let from = t - w;
    let mut j = s.partition_point(|x| x.0 <= from);
    let mut px = s.get(j.checked_sub(1)?)?.1;
    let (mut at, mut sum) = (from, 0.0);
    while let Some(&(ms, p)) = s.get(j).filter(|x| x.0 <= t) {
        sum += px * (ms - at) as f64;
        at = ms;
        px = p;
        j += 1;
    }
    Some((sum + px * (t - at) as f64) / w as f64)
}

/// One swap event as downloaded.
struct Event {
    block: i64,
    log: i64,
    ms: i64,
    address: String,
    topics: Vec<String>,
    data: String,
}

fn events(dir: &Path) -> Result<Vec<Event>> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(dir).context("dex dir")? {
        let path = f?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if !(name.starts_with("swaps-") && name.ends_with(".jsonl")) {
            continue;
        }
        for line in std::fs::read_to_string(&path)?.lines() {
            let j: serde_json::Value = serde_json::from_str(line).context("event")?;
            let text = |k: &str| {
                j[k].as_str()
                    .map(str::to_owned)
                    .with_context(|| format!("{k} in {line}"))
            };
            let int = |k: &str| j[k].as_i64().with_context(|| format!("{k} in {line}"));
            out.push(Event {
                block: int("blockNumber")?,
                log: int("logIndex")?,
                ms: int("blockTimestamp")? * 1000,
                address: text("address")?,
                topics: j["topics"]
                    .as_array()
                    .context("topics")?
                    .iter()
                    .filter_map(|t| t.as_str().map(str::to_owned))
                    .collect(),
                data: text("data")?,
            });
        }
    }
    out.sort_by_key(|e| (e.block, e.log));
    out.dedup_by_key(|e| (e.block, e.log));
    ensure!(!out.is_empty(), "no swap event in {}", dir.display());
    Ok(out)
}

/// The price series and the swaps of every pool, in the pool's own quote.
pub fn swaps(dir: &Path, pools: &[Pool]) -> Result<Vec<(Series, Deals)>> {
    let mut out = vec![(Series::new(), Deals::new()); pools.len()];
    for e in events(dir)? {
        let topics: Vec<&str> = e.topics.iter().map(String::as_str).collect();
        for (pool, s) in pools.iter().zip(&mut out) {
            if let Some(p) = price(pool, &e.address, &topics, &e.data) {
                s.0.push((e.ms, p));
                if let Some((token, quote)) = amounts(pool, &e.data) {
                    s.1.push((e.ms, token, quote));
                }
            }
        }
    }
    Ok(out)
}

/// A column of the vendor's ticker files whose names start with `prefix`: (ms of the exchange's stamp, value).
pub fn ticker(dir: &Path, prefix: &str, column: &str) -> Result<Series> {
    let mut out = Series::new();
    for f in std::fs::read_dir(dir).context("dex dir")? {
        let path = f?.path();
        if !path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(prefix))
        {
            continue;
        }
        let mut text = String::new();
        flate2::read::MultiGzDecoder::new(std::fs::File::open(&path)?)
            .read_to_string(&mut text)
            .with_context(|| path.display().to_string())?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty ticker")?.split(',').collect();
        let col = |n: &str| {
            head.iter()
                .position(|h| *h == n)
                .with_context(|| format!("{n} in {}", path.display()))
        };
        let (ct, cv) = (col("timestamp")?, col(column)?);
        for line in lines {
            let f: Vec<&str> = line.split(',').collect();
            let (Some(Ok(t)), Some(Ok(v))) = (
                f.get(ct).map(|x| x.parse::<i64>()),
                f.get(cv).map(|x| x.parse::<f64>()),
            ) else {
                continue;
            };
            out.push((t / 1000, v));
        }
    }
    ensure!(!out.is_empty(), "no {column} of {prefix}");
    out.sort_by_key(|x| x.0);
    Ok(out)
}
