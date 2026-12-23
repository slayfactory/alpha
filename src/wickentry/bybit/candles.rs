//! Which days of a contract are asked for (PS-1513): a day in which two neighbouring HOURLY candles span 5 % or more (Bybit's v5 kline), and the day before it (step, turnover, the warm-up of the windows). A contract the
//! venue gives no candle for is asked whole. The span is high / low - 1 over the pair, a superset of a 5 % move within a second either way.

use super::http;
use crate::wickwalk::tape::DAY_MS;
use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const KLINE: &str = "https://api.bybit.com/v5/market/kline?category=linear&interval=60&limit=1000";
const HOUR_MS: i64 = 3_600_000;
pub const SPAN: f64 = 0.05;

/// `open time -> (high, low)`.
pub type Candles = BTreeMap<i64, (f64, f64)>;

/// The hourly candles of `sym` over the days `first..=last`; empty when the venue has none.
pub fn hourly(sym: &str, first: i64, last: i64, tmp: &Path) -> Result<Candles> {
    let (mut start, end) = (first * DAY_MS, (last + 1) * DAY_MS - 1);
    let mut out = Candles::new();
    while start <= end {
        let to = end.min(start + 999 * HOUR_MS);
        let url = format!("{KLINE}&symbol={sym}&start={start}&end={to}");
        let body = http::get(&url, tmp)?.ok_or_else(|| anyhow!("{url}: 404"))?;
        let v: serde_json::Value = serde_json::from_slice(&body)?;
        match v.get("retCode").and_then(serde_json::Value::as_i64) {
            Some(0) => {}
            // 10001 = "params error: Symbol Invalid" (a contract the venue has delisted): no candles
            Some(10_001) => return Ok(Candles::new()),
            _ => return Err(anyhow!("{url}: {v}")),
        }
        for row in v
            .pointer("/result/list")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| anyhow!("{url}: no list"))?
        {
            let text = |i: usize| row.get(i).and_then(serde_json::Value::as_str);
            let num = |i: usize| text(i).and_then(|s| s.parse::<f64>().ok());
            let at = text(0).and_then(|s| s.parse::<i64>().ok());
            let (Some(at), Some(high), Some(low)) = (at, num(2), num(3)) else {
                return Err(anyhow!("{url}: a bad candle {row}"));
            };
            out.insert(at, (high, low));
        }
        start = to + 1;
    }
    Ok(out)
}

/// The days of `first..=last` to ask for.
#[must_use]
pub fn days_asked(c: &Candles, first: i64, last: i64) -> BTreeSet<i64> {
    if c.is_empty() {
        return (first..=last).collect();
    }
    let mut out = BTreeSet::new();
    let mut prev: Option<(i64, f64, f64)> = None;
    for (&at, &(high, low)) in c {
        let (top, bottom, from) = match prev.filter(|p| at - p.0 == HOUR_MS) {
            Some((t0, h0, l0)) => (high.max(h0), low.min(l0), t0),
            None => (high, low, at),
        };
        if top / bottom - 1.0 >= SPAN {
            for d in [from.div_euclid(DAY_MS), at.div_euclid(DAY_MS)] {
                out.extend(
                    [d - 1, d]
                        .into_iter()
                        .filter(|d| (first..=last).contains(d)),
                );
            }
        }
        prev = Some((at, high, low));
    }
    out
}
