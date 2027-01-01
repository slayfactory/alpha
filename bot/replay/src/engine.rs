//! The engine's side of the table: version 4's stored sends and lots (`alpha-rows`' tables), the orders' prices and attempts
//! (`blow-orders.tsv` of cell 7101) and the refused list (`coin  arrive_ms  sd  price`), for the named days and one grid.
//!
//! What the stored rows do not hold: a stop's exit is one blended row (`blend`), and a market exit's price is read back from the lot's net
//! per $ (flat fees).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

use alpha::wickwalk::tape::DAY_MS;
use alpha_bot::types::{Coin, Side};
use anyhow::{ensure, Context, Result};

use crate::rows::{fixed, Row, RowKind};
use crate::tape::{self, e8, real};

/// Version 4's cell in `blow-orders.tsv`.
const CELL: &str = "7101";
const FLIGHT_MS: i64 = 4;
/// Maker 0.014 % + taker 0.035 %.
const FEES: f64 = 0.000_49;
const MAKER: f64 = 0.000_14;

pub struct Args {
    pub days: Vec<i64>,
    pub grid: u32,
    pub store: PathBuf,
    pub sends: String,
    pub lots: String,
    /// The texts of `blow-orders.tsv` of this grid.
    pub orders: Vec<String>,
    pub refused: Vec<String>,
}

fn side(sd: &str) -> Side {
    if sd == "1" {
        Side::Long
    } else {
        Side::Short
    }
}

/// (coin, long, arrival ms) -> (price, attempt, the stop's share unrounded: a quarter of |extreme / reference - 1|)
type Orders = HashMap<(String, bool, i64), (f64, u32, f64)>;

fn orders(texts: &[String]) -> Result<Orders> {
    let mut out = Orders::new();
    for text in texts {
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty orders")?.split('\t').collect();
        let at = |name: &str| {
            head.iter()
                .position(|h| *h == name)
                .with_context(|| format!("no column {name}"))
        };
        let cols = [
            at("cell")?,
            at("coin")?,
            at("sd")?,
            at("t_order_ms")?,
            at("price")?,
            at("rejected")?,
            at("ref_price")?,
            at("extreme")?,
        ];
        for line in lines {
            let c: Vec<&str> = line.split('\t').collect();
            let get = |i: usize| {
                cols.get(i)
                    .and_then(|&k| c.get(k))
                    .copied()
                    .context("short order line")
            };
            if get(0)? != CELL {
                continue;
            }
            let key = (
                get(1)?.to_string(),
                side(get(2)?) == Side::Long,
                get(3)?.parse()?,
            );
            let (reference, extreme): (f64, f64) = (get(6)?.parse()?, get(7)?.parse()?);
            let stop = 0.25 * (extreme / reference - 1.0).abs();
            out.insert(key, (get(4)?.parse()?, get(5)?.parse::<u32>()? + 1, stop));
        }
    }
    Ok(out)
}

/// (coin, long, send ms) -> the last listed price.
pub fn refused(texts: &[String]) -> Result<BTreeMap<(String, bool, i64), f64>> {
    let mut out = BTreeMap::new();
    for text in texts {
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = line.split('\t').collect();
            let [coin, arrive, sd, price] = c[..] else {
                anyhow::bail!("bad refused line: {line}");
            };
            let send = arrive.parse::<i64>()? - FLIGHT_MS;
            out.insert(
                (coin.to_string(), side(sd) == Side::Long, send),
                price.parse()?,
            );
        }
    }
    Ok(out)
}

/// The rows of version 4 of the grid sent in the days, split into cells.
fn v4<'a>(
    text: &'a str,
    grid: &'a str,
    days: &'a [i64],
) -> impl Iterator<Item = Vec<&'a str>> + 'a {
    text.lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(move |c| c.first() == Some(&"v4") && c.get(1) == Some(&grid))
        .filter(|c| {
            c.get(4)
                .and_then(|s| s.parse::<i64>().ok())
                .is_some_and(|ms| days.contains(&ms.div_euclid(DAY_MS)))
        })
}

struct Steps<'a> {
    store: &'a PathBuf,
    seen: HashMap<(String, i64), (i64, i64)>,
}

impl Steps<'_> {
    fn of(&mut self, coin: &str, ms: i64) -> Result<(i64, i64)> {
        let day = ms.div_euclid(DAY_MS);
        if let Some(&s) = self.seen.get(&(coin.to_string(), day)) {
            return Ok(s);
        }
        let d = tape::load(self.store, coin, Coin(0), day)
            .with_context(|| format!("{coin}: no tape of epoch day {day}"))?;
        self.seen.insert((coin.to_string(), day), (d.step, d.lot));
        Ok((d.step, d.lot))
    }
}

struct Base {
    grid: u32,
    coin: String,
    side: Side,
    send_ms: i64,
    step: i64,
    lot: i64,
    attempt: u32,
}

impl Base {
    fn row(&self, kind: RowKind, ms: i64, price: i64, coins: f64, flags: &str) -> Row {
        let lot = self.lot.max(1);
        Row {
            grid: self.grid,
            coin: self.coin.clone(),
            side: self.side,
            kind,
            ms,
            price,
            // Coins down to the lot step; the sum in f64 may stand a hair under a whole lot.
            coins: (e8(coins) + 2).div_euclid(lot) * lot,
            attempt: self.attempt,
            send_ms: self.send_ms,
            step: self.step,
            lot: self.lot,
            usd: 0,
            flags: flags.to_string(),
        }
    }
}

pub struct Table {
    pub rows: Vec<Row>,
    /// Refusals of the list's coins the store does not hold.
    pub refused_outside: usize,
}

pub fn build(a: &Args) -> Result<Table> {
    let orders = orders(&a.orders)?;
    let refused = refused(&a.refused)?;
    let grid = a.grid.to_string();
    let mut steps = Steps {
        store: &a.store,
        seen: HashMap::new(),
    };
    let mut rows = Vec::new();
    // (coin, long, send) -> (order $, price, attempt)
    let mut sends: HashMap<(String, bool, i64), (f64, f64, u32)> = HashMap::new();
    let mut held: BTreeSet<(String, bool, i64)> = BTreeSet::new();
    for c in v4(&a.sends, &grid, &a.days) {
        let [_, _, coin, sd, send, arrive, _, _, _, size] = c[..] else {
            anyhow::bail!("bad send row: {c:?}");
        };
        let (side, send_ms) = (side(sd), send.parse::<i64>()?);
        let long = side == Side::Long;
        let &(price, attempt, stop) = orders
            .get(&(coin.to_string(), long, arrive.parse()?))
            .with_context(|| format!("{coin} {send}: the send has no order of cell {CELL}"))?;
        let mut size: f64 = size.parse()?;
        let full = (5.0 / (stop + FEES)).min(500.0);
        // 0 = the engine's files hold no send size (the grids with lots alone): the size of 8.1 from the prices, and a lot under it is cut.
        if size == 0.0 {
            size = full;
        }
        let (step, lot) = steps.of(coin, send_ms)?;
        let base = Base {
            grid: a.grid,
            coin: coin.to_string(),
            side,
            send_ms,
            step,
            lot,
            attempt,
        };
        // The stored table sizes a send from the blow's per cent rounded to three decimals: the size from the prices beside it.
        let exact = base.row(RowKind::Send, 0, 0, full / price, "");
        let flags = format!("exact:{}", fixed(exact.coins));
        rows.push(base.row(RowKind::Send, send_ms, e8(price), size / price, &flags));
        sends.insert((coin.to_string(), long, send_ms), (size, price, attempt));
        held.insert((coin.to_string(), long, send_ms.div_euclid(DAY_MS)));
    }
    for c in v4(&a.lots, &grid, &a.days) {
        let [_, _, coin, sd, send, _, fill, line, size, p_in, price, share, t_out, net, _, net_market, quals, ..] =
            c[..]
        else {
            anyhow::bail!("bad lot row: {c:?}");
        };
        let (side, send_ms) = (side(sd), send.parse::<i64>()?);
        let long = side == Side::Long;
        let sent = sends.get(&(coin.to_string(), long, send_ms));
        let (step, lot) = steps.of(coin, send_ms)?;
        let base = Base {
            grid: a.grid,
            coin: coin.to_string(),
            side,
            send_ms,
            step,
            lot,
            attempt: sent.map_or(1, |s| s.2),
        };
        let (size, p_in): (f64, f64) = (size.parse()?, p_in.parse()?);
        let (price, share): (f64, f64) = (price.parse()?, share.parse()?);
        let (t_out, net): (i64, f64) = (t_out.parse()?, net.parse()?);
        let coins = size / p_in;
        let mut flags = Vec::new();
        if line == "1" || line == "true" {
            flags.push("still");
        }
        if sent.is_some_and(|s| size < s.0 - 0.005) {
            flags.push("cut");
        }
        let mut filled = base.row(
            RowKind::Fill,
            fill.parse()?,
            e8(p_in),
            coins,
            &flags.join(" "),
        );
        // The take's coins go down to the lot step, as the lot's own do.
        let third = base.row(RowKind::Exit, 0, 0, share * coins, "").coins;
        let third = real(third);
        let mut taken = 0.0;
        let mut by_ms: BTreeMap<i64, f64> = BTreeMap::new();
        for q in quals.split(',').filter(|q| !q.is_empty()) {
            let (ms, n) = q.split_once(':').context("bad qual")?;
            let (ms, n): (i64, f64) = (ms.parse()?, n.parse()?);
            if ms < t_out {
                *by_ms.entry(ms).or_default() += n;
            }
        }
        for (ms, n) in by_ms {
            let n = n.min(third - taken);
            if n <= real(lot) / 2.0 {
                break;
            }
            taken += n;
            rows.push(base.row(RowKind::Exit, ms, e8(price), n, ""));
        }
        let sign = f64::from(if long { 1 } else { -1 });
        let part = if coins > 0.0 { taken / coins } else { 0.0 };
        let x = price / p_in;
        // `net` is the result per $ of what the take left; the take is a maker on both sides.
        filled.usd =
            e8(size * ((1.0 - part) * net + part * (sign * (x - 1.0) - MAKER * (1.0 + x))));
        rows.push(filled);
        let px = p_in * (1.0 + sign * (net + FEES));
        let blend = (net - net_market.parse::<f64>()?).abs() > 1e-12;
        rows.push(base.row(
            RowKind::Exit,
            t_out,
            e8(px),
            real(base.row(RowKind::Exit, 0, 0, coins, "").coins) - taken,
            if blend { "blend" } else { "" },
        ));
    }
    let mut refused_outside = 0;
    for ((coin, long, send_ms), price) in refused {
        let day = send_ms.div_euclid(DAY_MS);
        if !a.days.contains(&day) {
            continue;
        }
        let listonly = !held.contains(&(coin.clone(), long, day));
        let (step, lot) = match steps.of(&coin, send_ms) {
            Ok(found) => found,
            // The list is every contract's: a coin the store does not hold has no row to stand beside.
            Err(_) if listonly => {
                refused_outside += 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        let flags = if listonly { "listonly" } else { "" };
        let base = Base {
            grid: a.grid,
            coin,
            side: if long { Side::Long } else { Side::Short },
            send_ms,
            step,
            lot,
            attempt: 1,
        };
        // The stored sends do not hold a refused one: its send and its refusal, coins unknown.
        rows.push(base.row(RowKind::Send, send_ms, e8(price), 0.0, flags));
        rows.push(base.row(RowKind::Refused, send_ms, e8(price), 0.0, flags));
    }
    ensure!(!rows.is_empty(), "no engine row for the days and the grid");
    Ok(Table {
        rows,
        refused_outside,
    })
}
