//! `new-highs spot`, the objects: the orders of the passes (the signals of the live rule), their lots, and for each what the mark stream and the tape say at its times. TK-1125, H-535 (PS-1544).
//! A row of the stream is known from its stamp + 95 ms; a price of the futures at a time is the last print at or before it.

use super::tsv;
use super::wall_stream::Marks;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// A row is known this long after its stamp, ms.
pub const KNOWN_MS: i64 = 95;
/// A row older than this draws no mark.
pub const STALE_MS: i64 = 3_000;
/// A sent order of ours and our exit need this long to arrive, ms.
pub const FLIGHT_MS: i64 = 4;
/// The round trip's fees, a fraction of the price.
pub const FEES: f64 = 0.000_49;
/// The weight of the own futures in an index where it is not known.
pub const WEIGHT_UNKNOWN: f64 = 0.4;
/// The only cell.
pub const CELL: i64 = 1504;

#[derive(Clone, Debug)]
pub struct Order {
    pub phase: i64,
    pub sym: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_order: i64,
    pub t_gone: i64,
    pub ref_px: f64,
    pub e: f64,
    pub size: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Lot {
    pub t_in: i64,
    pub t_out: i64,
    pub p_in: f64,
    pub stop: f64,
    pub usd: f64,
    /// the live exit's net, a fraction of the price
    pub net: f64,
}

/// What today's index of a coin is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Index {
    /// the weight of Binance's own futures
    pub own: Option<f64>,
    /// the spot venues in it
    pub venues: usize,
    /// the weight of Binance Alpha
    pub alpha: f64,
}

/// The index composition by coin, from the json of `constituents_fetch.py` (`{sym: [{exchange, weight}] | null}`).
pub fn constituents(path: &Path) -> Result<HashMap<String, Index>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let all: BTreeMap<String, Option<Vec<BTreeMap<String, serde_json::Value>>>> =
        serde_json::from_str(&text)?;
    Ok(all
        .into_iter()
        .filter_map(|(sym, list)| Some((sym, index_of(&list?))))
        .collect())
}

/// Binance's own futures are `binance_future`; a cross pair (`binance_cross*`) is Binance's spot. A venue is counted once.
pub fn index_of(list: &[BTreeMap<String, serde_json::Value>]) -> Index {
    let mut out = Index::default();
    let mut venues = std::collections::BTreeSet::new();
    for c in list {
        let name = c
            .get("exchange")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        let weight = c
            .get("weight")
            .and_then(|v| match v {
                serde_json::Value::String(s) => s.parse().ok(),
                other => other.as_f64(),
            })
            .unwrap_or(0.0);
        if name.contains("future") {
            out.own = Some(out.own.unwrap_or(0.0) + weight);
            continue;
        }
        if name.contains("alpha") {
            out.alpha += weight;
        }
        venues.insert(if name.starts_with("binance_cross") {
            "binance".to_string()
        } else {
            name
        });
    }
    out.venues = venues.len();
    out
}

#[cfg(test)]
#[path = "spot_tests.rs"]
mod tests;

pub fn orders(paths: &[PathBuf]) -> Result<Vec<Order>> {
    let mut out = Vec::new();
    for path in paths {
        let t = tsv::read(path)?;
        t.require(&[
            "cell",
            "phase",
            "coin",
            "sd",
            "t_blow_ms",
            "t_order_ms",
            "t_gone_ms",
            "ref_price",
            "extreme",
            "blow_pct",
        ])?;
        for r in t.rows() {
            if r.i("cell") != CELL || r.str("coin") == "LYNUSDT" {
                continue;
            }
            let (Some(ref_px), Some(e)) = (r.f("ref_price"), r.f("extreme")) else {
                continue;
            };
            out.push(Order {
                phase: r.i("phase"),
                sym: r.str("coin").to_string(),
                sd: if r.i("sd") > 0 { 1 } else { -1 },
                t_blow: r.i("t_blow_ms"),
                t_order: r.i("t_order_ms"),
                t_gone: r.i("t_gone_ms"),
                ref_px,
                e,
                size: r.f("blow_pct").unwrap_or(0.0),
            });
        }
    }
    out.sort_by(|a, b| (&a.sym, a.t_blow, a.phase).cmp(&(&b.sym, b.t_blow, b.phase)));
    Ok(out)
}

/// The lots of `lots.tsv` by their order's `(coin, phase, sd, t_gone)`.
pub fn lots(path: &Path) -> Result<HashMap<(String, i64, i8, i64), Lot>> {
    let t = tsv::read(path)?;
    t.require(&[
        "cell", "phase", "coin", "sd", "t_in_ms", "t_out_ms", "p_in", "stop_px", "size_usd",
        "net_real",
    ])?;
    let mut out = HashMap::new();
    for r in t.rows() {
        if r.i("cell") != CELL || r.str("coin") == "LYNUSDT" {
            continue;
        }
        let (Some(p_in), Some(stop), Some(usd), Some(net)) = (
            r.f("p_in"),
            r.f("stop_px"),
            r.f("size_usd"),
            r.f("net_real"),
        ) else {
            continue;
        };
        let sd: i8 = if r.i("sd") > 0 { 1 } else { -1 };
        out.insert(
            (r.str("coin").to_string(), r.i("phase"), sd, r.i("t_in_ms")),
            Lot {
                t_in: r.i("t_in_ms"),
                t_out: r.i("t_out_ms"),
                p_in,
                stop,
                usd,
                net,
            },
        );
    }
    Ok(out)
}

/// The prints and the rows around one blow.
pub struct Around<'a> {
    pub marks: &'a Marks,
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    /// the buyer of the print was the maker: a sell hit the bid
    pub bm: Vec<bool>,
}

impl<'a> Around<'a> {
    /// The tape of `[from, till]`.
    pub fn read(tape: &mut CoinTape, marks: &'a Marks, from: i64, till: i64) -> Around<'a> {
        let (sl, _, bm) = tape.slice_usd_bm(from, till + 1, from);
        Around {
            marks,
            p: sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect(),
            t: sl.t,
            bm,
        }
    }

    /// The futures' price at `t`: the last print at or before it.
    pub fn price(&self, t: i64) -> Option<f64> {
        let i = self.t.partition_point(|&x| x <= t).checked_sub(1)?;
        self.p.get(i).copied()
    }

    fn row(&self, now: i64, of: &[i64]) -> Option<f64> {
        let i = self.marks.last(now - KNOWN_MS)?;
        let stamp = *self.marks.t.get(i)?;
        let x = *of.get(i)?;
        (now - stamp <= STALE_MS + KNOWN_MS && x > 0).then(|| f64_from_i64(x) / 1e8)
    }

    /// The index known at `now`.
    pub fn index(&self, now: i64) -> Option<f64> {
        self.row(now, &self.marks.index)
    }

    pub fn mark(&self, now: i64) -> Option<f64> {
        self.row(now, &self.marks.mark)
    }

    /// The moments a new row becomes known, in `(from, till)`.
    pub fn known_in(&self, from: i64, till: i64) -> impl Iterator<Item = i64> + '_ {
        let a = self.marks.t.partition_point(|&s| s + KNOWN_MS <= from);
        self.marks
            .t
            .iter()
            .skip(a)
            .map(|&s| s + KNOWN_MS)
            .take_while(move |&k| k < till)
    }

    /// Our own exit sent at `at`: the first print of our side from `at` + the flight, before `till`. `sd` = +1 we sell (a print that hit the bid).
    pub fn exit_from(&self, at: i64, till: i64, sd: i8) -> Option<(i64, f64)> {
        let a = self.t.partition_point(|&x| x < at + FLIGHT_MS);
        self.t
            .iter()
            .zip(&self.p)
            .zip(&self.bm)
            .skip(a)
            .take_while(|((&t, _), _)| t < till)
            .find(|((_, _), &bm)| bm == (sd > 0))
            .map(|((&t, &p), _)| (t, p))
    }
}

/// The blow's way from `from` to `to`, %: plus = the way of the blow (`sd` = +1 a fall).
pub fn way(sd: i8, from: f64, to: f64) -> f64 {
    f64::from(sd) * (from - to) / from * 100.0
}

/// The index's move without the own futures of weight `w`.
pub fn without_own(index: f64, futures: f64, w: f64) -> f64 {
    (index - w * futures) / (1.0 - w)
}

/// The net of a lot closed at `p_out`, a fraction of its price.
pub fn net_at(sd: i8, p_in: f64, p_out: f64) -> f64 {
    f64::from(sd) * (p_out - p_in) / p_in - FEES
}
