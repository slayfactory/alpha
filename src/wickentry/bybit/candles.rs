//! Bybit's candles (v5 kline), under 3 requests a second over the process, cached on disk. The HOURLY ones choose the hours asked of the vendor (two neighbouring candles that span 5 % or more) and give the
//! turnover of the day before; the ONE-MINUTE ones name the minutes of the blows and are what the tape is held against (PS-1516).

use super::http;
use crate::breakout::tick::{dec_parts, parse_px};
use crate::wickentry::book::HOUR_MS;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const KLINE: &str = "https://api.bybit.com/v5/market/kline?category=linear&limit=1000";
pub const MINUTE_MS: i64 = 60_000;
/// Minutes of one request.
pub const PAGE: i64 = 1_000;
/// 334 ms between two requests: under 3 a second (at 210 ms the venue answered 10006 «Too many visits» once, with other askers on the same address). A 10006 stops every thread a minute, at most `THROTTLE_TRIES` times a request, and is counted.
const GAP: Duration = Duration::from_millis(334);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
static HELD: Mutex<Option<Instant>> = Mutex::new(None);
const SERVICE_TRIES: u64 = 12;
const THROTTLE_TRIES: u64 = 10;
/// How many times the venue answered 10006.
pub static THROTTLED: AtomicU32 = AtomicU32::new(0);
const HEAD: &str = "open_ms\thigh\tlow\tclose\tvolume\tturnover\n";
/// The cache of a contract the venue does not know.
const UNKNOWN: &str = "unknown\n";

/// One candle: prices x 1e8, size in the base coin x 1e8, turnover in USDT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candle {
    pub high: i64,
    pub low: i64,
    pub close: i64,
    pub size: u128,
    pub turnover: f64,
}

/// `open time / interval -> candle`.
pub type Candles = BTreeMap<i64, Candle>;

/// A decimal text as an integer x 1e8; `None` = not a number or more than 8 decimals.
#[must_use]
pub fn e8(text: &[u8]) -> Option<u128> {
    let (mant, dec) = dec_parts(text)?;
    let up = 8u32.checked_sub(u32::from(dec))?;
    u128::from(mant).checked_mul(10u128.pow(up))
}

/// After a 10006 nothing is asked for `ms` by any thread.
fn hold_all(ms: u64) -> Result<()> {
    let until = Instant::now() + Duration::from_millis(ms);
    let mut held = HELD.lock().map_err(|_| anyhow!("the limiter is broken"))?;
    *held = (*held).max(Some(until));
    Ok(())
}

fn wait_turn() -> Result<()> {
    let mut last = LAST.lock().map_err(|_| anyhow!("the limiter is broken"))?;
    let held = *HELD.lock().map_err(|_| anyhow!("the limiter is broken"))?;
    if let Some(until) = held {
        std::thread::sleep(until.saturating_duration_since(Instant::now()));
    }
    if let Some(at) = *last {
        std::thread::sleep(GAP.saturating_sub(at.elapsed()));
    }
    *last = Some(Instant::now());
    Ok(())
}

/// One answer of the venue as cache rows; `None` = the venue does not know the contract.
fn page(body: &[u8]) -> Result<Option<String>> {
    let v: serde_json::Value = serde_json::from_slice(body)?;
    match v.get("retCode").and_then(serde_json::Value::as_i64) {
        Some(0) => {}
        // 10001 = "params error: Symbol Invalid" (a contract the venue has delisted): no candles
        Some(10_001) => return Ok(None),
        _ => bail!("{v}"),
    }
    let rows = v
        .pointer("/result/list")
        .and_then(serde_json::Value::as_array)
        .context("no list")?;
    let mut out = String::new();
    for row in rows {
        let text = |i: usize| {
            row.get(i)
                .and_then(serde_json::Value::as_str)
                .with_context(|| format!("a bad candle {row}"))
        };
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}",
            text(0)?,
            text(2)?,
            text(3)?,
            text(4)?,
            text(5)?,
            text(6)?
        )?;
    }
    Ok(Some(out))
}

/// The candles of one cached file, keyed by `open time / step_ms`; `None` = the venue does not know the contract.
pub fn parse_cache(text: &str, step_ms: i64) -> Result<Option<Candles>> {
    if text == UNKNOWN {
        return Ok(None);
    }
    text.lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [at, high, low, close, size, turnover] = f.as_slice() else {
                bail!("a bad candle row: {l}");
            };
            let px = |s: &str| parse_px(s.as_bytes()).with_context(|| format!("a price: {l}"));
            let at: i64 = at.parse()?;
            Ok((
                at.div_euclid(step_ms),
                Candle {
                    high: px(high)?,
                    low: px(low)?,
                    close: px(close)?,
                    size: e8(size.as_bytes()).with_context(|| format!("a size: {l}"))?,
                    turnover: turnover.parse()?,
                },
            ))
        })
        .collect::<Result<_>>()
        .map(Some)
}

/// The candles `interval` of `sym` with an open time in `[from_ms, to_ms)`, from the cache file `path` or asked and cached.
fn cached(
    sym: &str,
    interval: &str,
    step_ms: i64,
    (from_ms, to_ms): (i64, i64),
    path: &Path,
    tmp: &Path,
) -> Result<Option<Candles>> {
    if let Ok(text) = fs::read_to_string(path) {
        return parse_cache(&text, step_ms).with_context(|| format!("{}", path.display()));
    }
    let (mut start, end) = (from_ms, to_ms - 1);
    let mut text = String::from(HEAD);
    while start <= end {
        let stop = end.min(start + (PAGE - 1) * step_ms);
        let url = format!("{KLINE}&interval={interval}&symbol={sym}&start={start}&end={stop}");
        let mut tries = 0;
        let answer = loop {
            wait_turn()?;
            let body = http::get(&url, tmp)?.ok_or_else(|| anyhow!("{url}: 404"))?;
            match page(&body) {
                // 10016 = the venue's own service error, seen on a third of the calls of one evening (23.12): asked up to `SERVICE_TRIES` times; 10006 = its throttle («Too many visits»): everybody waits. Then the pass stops
                Err(e) => {
                    let text = format!("{e}");
                    let (pause, most) = if text.contains("\"retCode\":10006") {
                        THROTTLED.fetch_add(1, Ordering::Relaxed);
                        hold_all(60_000)?;
                        (0, THROTTLE_TRIES)
                    } else if text.contains("\"retCode\":10016") {
                        (2, SERVICE_TRIES)
                    } else {
                        break Err(e);
                    };
                    if tries >= most {
                        break Err(e);
                    }
                    tries += 1;
                    std::thread::sleep(Duration::from_secs(pause * tries));
                }
                other => break other,
            }
        };
        let Some(rows) = answer.with_context(|| url.clone())? else {
            text = UNKNOWN.to_string();
            break;
        };
        text.push_str(&rows);
        // `stop` is the open time of the last candle asked
        start = stop + step_ms;
    }
    let parsed = parse_cache(&text, step_ms)?;
    let part = path.with_extension("part");
    fs::write(&part, text)?;
    fs::rename(&part, path)?;
    Ok(parsed)
}

/// The hourly candles of `sym` over the hour numbers `[from, to)`, by hour number; `None` = the venue does not know the contract.
pub fn hourly(sym: &str, dir: &Path, from: i64, to: i64, tmp: &Path) -> Result<Option<Candles>> {
    let path = dir.join(format!("{sym}-h{from}-{to}.tsv"));
    cached(
        sym,
        "60",
        HOUR_MS,
        (from * HOUR_MS, to * HOUR_MS),
        &path,
        tmp,
    )
}

/// One request of one-minute candles from minute number `from` on, by minute number.
pub fn minutes(sym: &str, dir: &Path, from: i64, tmp: &Path) -> Result<Candles> {
    let path = dir.join(format!("{sym}-m{from}.tsv"));
    let range = (from * MINUTE_MS, (from + PAGE) * MINUTE_MS);
    Ok(cached(sym, "1", MINUTE_MS, range, &path, tmp)?.unwrap_or_default())
}
