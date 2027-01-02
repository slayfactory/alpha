//! The road of every live order of a day: the bot's own record beside the exchange's stamps (TK-1129).
//!
//! In: `sends-DATE.tsv` and `events-DATE.log` of the live folder, and the orders as `GET /fapi/v1/allOrders` gives them, one
//! JSON object a line (`time` = received by the exchange, `updateTime` = the last match, or the end of an unfilled order).
//! Out: one row an order, in ms of the exchange's stamp from the signal print's; our own clock's times (`heard`, `answer`)
//! are on the exchange's scale only as well as the run measured its offset.
//!
//! `book_from` is the latest print through our price on the taker's side between `received` and `matched`: the order was
//! not in the book then. `queue` is the exchange's: `lo-hi` for an order that waited in the book, one number for an order
//! that crossed (its match is its arrival), `lo-` for one never filled whole.
//!
//! A lot's own stop (`own-stops-DATE.tsv`) is an exit of the kind `stop`: its print is the first heard through its level, so that
//! `print`, `received` and `matched` show its wait beside a sale of the bot's.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::Value;

/// An entry is received within this of its signal print's stamp.
const ENTRY_WITHIN_MS: i64 = 1_000;

pub const HEAD: &str = "coin\torder\twhat\tstatus\tsignal_ms\tprint\theard\treceived\tbook_from\tmatched\tanswer\troad\tqueue";

#[derive(Clone, Copy)]
pub(crate) struct Print {
    pub(crate) t_ms: i64,
    heard_ns: i64,
    pub(crate) px: i64,
    pub(crate) taker_buy: bool,
}

pub(crate) struct Send {
    coin: String,
    sig_ms: i64,
    at_ns: i64,
}

pub(crate) struct Order {
    pub(crate) coin: String,
    /// The bot's own number: the tail of `clientOrderId`.
    id: u32,
    pub(crate) status: String,
    pub(crate) buy: bool,
    long: bool,
    pub(crate) exit: bool,
    pub(crate) post_only: bool,
    pub(crate) px: i64,
    pub(crate) avg: i64,
    pub(crate) executed: i64,
    pub(crate) received: i64,
    pub(crate) updated: i64,
}

/// A decimal of the exchange in 1e-8.
fn e8(text: &str) -> Result<i64> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let mut v: i64 = whole.parse().with_context(|| text.to_string())?;
    let mut digits = part.bytes();
    for _ in 0..8 {
        let d = digits.next().map_or(0, |c| i64::from(c.wrapping_sub(b'0')));
        v = v.saturating_mul(10).saturating_add(d);
    }
    Ok(v)
}

pub(crate) fn order(line: &str) -> Result<Order> {
    let v: Value = serde_json::from_str(line).with_context(|| line.to_string())?;
    let text = |name: &str| {
        v.get(name)
            .and_then(Value::as_str)
            .with_context(|| format!("no {name}: {line}"))
    };
    let stamp = |name: &str| {
        v.get(name)
            .and_then(Value::as_i64)
            .with_context(|| format!("no {name}: {line}"))
    };
    let client = text("clientOrderId")?;
    Ok(Order {
        coin: text("symbol")?.to_string(),
        id: client
            .rsplit_once('-')
            .map_or("", |c| c.1)
            .parse()
            .unwrap_or(0),
        status: text("status")?.to_string(),
        buy: text("side")? == "BUY",
        long: text("positionSide")? == "LONG",
        exit: (text("side")? == "BUY") != (text("positionSide")? == "LONG"),
        post_only: text("timeInForce")? == "GTX",
        px: e8(text("price")?)?,
        avg: e8(text("avgPrice")?)?,
        executed: e8(text("executedQty")?)?,
        received: stamp("time")?,
        updated: stamp("updateTime")?,
    })
}

/// Is this line of `allOrders` a dummy or the sale of one (`d<run>-<n>`, `dc<run>-<n>`)? It is no order of a lot.
pub(crate) fn of_dummy(line: &str) -> bool {
    let v: Option<Value> = serde_json::from_str(line).ok();
    v.as_ref()
        .and_then(|v| v.get("clientOrderId")?.as_str())
        .is_some_and(|id| id.starts_with('d'))
}

/// Each coin's prints by trade id: the windows of two sends hold the same prints.
pub(crate) type Prints = BTreeMap<(String, u64), Print>;

/// The `send` rows and the prints.
pub(crate) fn record(sends: &str) -> Result<(Vec<Send>, Prints)> {
    let mut sent = Vec::new();
    let mut prints = BTreeMap::new();
    for line in sends.lines() {
        let c: Vec<&str> = line.split('\t').collect();
        match c[..] {
            ["p", _, coin, t_ms, heard, _, px, _, id, taker_buy] => {
                let print = Print {
                    t_ms: t_ms.parse()?,
                    heard_ns: heard.parse()?,
                    px: px.parse()?,
                    taker_buy: taker_buy == "1",
                };
                // the insurance fund's prints have no price
                if print.px > 0 {
                    prints.insert((coin.to_string(), id.parse()?), print);
                }
            }
            ["send", _, coin, sig_ms, at_ns, ..] => sent.push(Send {
                coin: coin.to_string(),
                sig_ms: sig_ms.parse()?,
                at_ns: at_ns.parse()?,
            }),
            _ => {}
        }
    }
    Ok((sent, prints))
}

/// When the hot thread heard that a sale was done: the core's `Closed` note of order `id` near `around_ms`.
fn answer_ns(events: &str, id: u32, around_ms: i64) -> Option<i64> {
    let mark = format!("exit: OrderId({id}),");
    events
        .lines()
        .filter(|l| l.contains("Closed {") && l.contains(&mark))
        .filter_map(|l| l.split('\t').next()?.parse::<i64>().ok())
        .find(|at| (at / 1_000_000 - around_ms).abs() < 60_000)
}

/// `ns` of our clock as ms after `base_ms` of the exchange.
fn after(ns: i64, base_ms: i64) -> String {
    let d = (ns - base_ms * 1_000_000 + 5_000).div_euclid(10_000);
    let sign = if d < 0 { "-" } else { "" };
    format!(
        "{sign}{}.{:02}",
        d.unsigned_abs() / 100,
        d.unsigned_abs() % 100
    )
}

/// The touching print of each own stop of a day: (coin, order) to its stamp and when it was heard.
fn own_stops(text: &str) -> BTreeMap<(&str, u32), (i64, i64)> {
    let row = |line: &str| {
        let c: Vec<&str> = line.split('\t').collect();
        let number = |i: usize| c.get(i)?.parse::<i64>().ok();
        let id = u32::try_from(number(2)?).ok()?;
        Some((id, number(14)?, number(15)?))
    };
    text.lines()
        .filter_map(|l| {
            let coin = l.split('\t').next()?;
            let (id, touch_ms, heard_ns) = row(l)?;
            Some(((coin, id), (touch_ms, heard_ns)))
        })
        .collect()
}

/// The table: [`HEAD`] and a row an order, in the order the exchange received them. `own` = the day's `own-stops` file, empty
/// without one.
pub fn table(sends: &str, events: &str, orders: &str, own: &str) -> Result<String> {
    let stops = own_stops(own);
    let (sent, prints) = record(sends)?;
    let mut all = Vec::new();
    let real = |l: &&str| !l.trim().is_empty() && !of_dummy(l);
    for line in orders.lines().filter(real) {
        all.push(order(line)?);
    }
    all.sort_by_key(|o| (o.received, o.id));
    let signal = |o: &Order| {
        sent.iter()
            .filter(|s| {
                s.coin == o.coin
                    && (-ENTRY_WITHIN_MS..ENTRY_WITHIN_MS).contains(&(o.received - s.sig_ms))
            })
            .min_by_key(|s| (o.received - s.sig_ms).abs())
    };
    let mut out = format!("{HEAD}\n");
    for o in &all {
        let coin_prints = || {
            prints
                .range((o.coin.clone(), 0)..=(o.coin.clone(), u64::MAX))
                .map(|(_, p)| *p)
        };
        // the entry an exit closes: the last before it, of the coin and the side
        let entry = if o.exit {
            all.iter().rfind(|e| {
                !e.exit && e.coin == o.coin && e.long == o.long && e.received <= o.received
            })
        } else {
            Some(o)
        };
        let send = entry.and_then(signal);
        let base = send.map_or(o.received, |s| s.sig_ms);
        // the print that asked for the order, and when it was heard
        let (print_ms, heard_ns) = if !o.exit {
            (send.map(|s| s.sig_ms), send.map(|s| s.at_ns))
        } else {
            // a stop (its price is on the losing side of the entry's): the first print through it from the fill on
            let losing = |e: &&Order| if o.buy { o.px > e.px } else { o.px < e.px };
            let stop = entry.filter(|_| o.px > 0).filter(losing).and_then(|e| {
                coin_prints().find(|p| {
                    p.t_ms >= e.updated
                        && p.t_ms <= o.received
                        && if o.buy { p.px >= o.px } else { p.px <= o.px }
                })
            });
            (stop.map(|p| p.t_ms), stop.map(|p| p.heard_ns))
        };
        let own_stop = stops
            .get(&(o.coin.as_str(), o.id))
            .copied()
            .filter(|_| o.exit);
        let (print_ms, heard_ns) = match own_stop {
            Some((touch_ms, heard_ns)) if touch_ms > 0 => (Some(touch_ms), Some(heard_ns)),
            _ => (print_ms, heard_ns),
        };
        let filled = o.executed > 0;
        let through = coin_prints()
            .filter(|p| {
                o.px > 0
                    && p.taker_buy != o.buy
                    && if o.buy { p.px < o.px } else { p.px > o.px }
                    && p.t_ms >= o.received
                    && p.t_ms < o.updated
            })
            .map(|p| p.t_ms)
            .max();
        let lo = through.map_or(0, |t| t - o.received);
        let hi = o.updated - o.received;
        let crossed = filled && !o.post_only && (o.px == 0 || o.avg != o.px);
        let queue = match o.status.as_str() {
            // a post-only order that would have crossed is answered as it is met
            "EXPIRED" if o.post_only && !filled => hi.to_string(),
            "FILLED" if crossed => hi.to_string(),
            "FILLED" => format!("{lo}-{hi}"),
            _ => format!("{lo}-"),
        };
        let dash = || "-".to_string();
        let row = [
            o.coin.clone(),
            o.id.to_string(),
            match own_stop {
                Some(_) => "stop",
                None if o.exit => "exit",
                None => "entry",
            }
            .to_string(),
            o.status.clone(),
            send.map_or_else(dash, |s| s.sig_ms.to_string()),
            print_ms.map_or_else(dash, |t| (t - base).to_string()),
            heard_ns.map_or_else(dash, |t| after(t, base)),
            (o.received - base).to_string(),
            through.map_or_else(dash, |t| (t - base).to_string()),
            if filled {
                (o.updated - base).to_string()
            } else {
                dash()
            },
            if o.exit {
                answer_ns(events, o.id, o.updated).map_or_else(dash, |t| after(t, base))
            } else {
                dash()
            },
            print_ms.map_or_else(dash, |t| (o.received - t).to_string()),
            queue,
        ];
        out.push_str(&row.join("\t"));
        out.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
