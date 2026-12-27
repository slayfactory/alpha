//! The live orders the price turned just before (by month and side), and two blows of the prints by hand.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Result};
use chrono::Datelike;

use super::load::{day_of, fine, ticks, Book, Cell, Part, DAY_MS, LIVE};
use super::Args;

/// How short of the order's price the best print stood, % (the cells that stand that far short of the extreme); 0 = the price came
/// exactly to the order and no further: unfilled by the "a step beyond" rule.
pub const WITHIN: [f64; 8] = [0.0, 0.05, 0.15, 0.3, 0.5, 0.7, 1.0, 1.5];
/// A lot filled within this of the blow is a fast one, ms.
const FAST: i64 = 50;

/// A cell's lots by (grid, coin, side, blow).
type Lots<'a> = HashMap<(u32, &'a str, i8, i64), &'a Part>;

/// One order row of a cell.
#[derive(Clone)]
pub struct Order {
    pub cell: u32,
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_bounce: i64,
    pub t_order: i64,
    pub t_gone: i64,
    pub gone: String,
    pub price: f64,
    pub ref_price: f64,
    pub extreme: f64,
    pub rejected: i64,
    /// the sends that came to nothing, as the engine wrote them; `None` = the run has no `dropped` column
    pub dropped: Option<String>,
}

/// The order rows of `cells` in the runs.
pub fn orders(a: &Args, cells: &[u32]) -> Result<Vec<Order>> {
    let (first, last) = (day_of(a.from), day_of(a.to));
    let mut out = Vec::new();
    for run in &a.runs {
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "price",
                "ref_price",
                "extreme",
                "rejected",
            ],
        )?;
        let dropped = tsv::places(&head, ["dropped"]).ok();
        for line in lines {
            let line = line?;
            let drops = match &dropped {
                Some(x) => Some(tsv::fields(&line, x)?[0].to_string()),
                None => None,
            };
            let [cell, grid, coin, sd, t_blow, t_bounce, t_order, t_gone, gone, price, ref_price, extreme, rejected] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            let t_blow: i64 = tsv::parse(t_blow)?;
            let d = t_blow.div_euclid(DAY_MS);
            if !cells.contains(&cell) || coin == "LYNUSDT" || d < first || d > last {
                continue;
            }
            out.push(Order {
                cell,
                grid: tsv::parse(grid)?,
                coin: coin.to_string(),
                sd: tsv::parse::<i8>(sd)?.signum(),
                t_blow,
                t_bounce: tsv::parse(t_bounce)?,
                t_order: tsv::parse(t_order)?,
                t_gone: tsv::parse(t_gone)?,
                gone: gone.to_string(),
                price: tsv::parse(price)?,
                ref_price: tsv::parse(ref_price)?,
                extreme: tsv::parse(extreme)?,
                rejected: tsv::parse(rejected)?,
                dropped: drops,
            });
        }
    }
    Ok(out)
}

/// The cell that stands `x` % short of the extreme at the 2 % bounce.
fn cell_at(cells: &[Cell], x: f64) -> Option<&Cell> {
    cells
        .iter()
        .find(|c| (c.bounce - 2.0).abs() < 1e-9 && (c.off + x).abs() < 1e-9)
}

/// One distance's columns: the orders within it, then what its cell made (lots, $, fast lots, their $); `-` where no cell of the
/// run stands there.
pub(super) fn near_cols(v: [f64; 5], read: bool) -> String {
    let [within, made @ ..] = v;
    let mut out = format!("\t{within:.2}");
    for x in made {
        if read {
            let _ = write!(out, "\t{x:.2}");
        } else {
            out.push_str("\t-");
        }
    }
    out
}

/// The share of the order's price by which the best print while it stood stayed short of it (0 = reached it); `None` = no print.
/// Our short sells at `price` above the market, our long buys under it.
pub fn gap(prices: &[f64], sd: i8, price: f64) -> Option<f64> {
    let best = prices
        .iter()
        .copied()
        .reduce(|a, b| if f64::from(sd) * (b - a) < 0.0 { b } else { a })?;
    Some((f64::from(sd) * (best - price) / price).max(0.0))
}

pub fn month(t: i64) -> u32 {
    chrono::DateTime::from_timestamp_millis(t + 4 * 3_600_000).map_or(0, |d| {
        u32::try_from(d.year()).unwrap_or(0) * 100 + d.month()
    })
}

/// The gaps of the unfilled orders, a coin after a coin.
fn gaps(a: &Args, orders: &[&Order], last: i64) -> Result<Vec<Option<f64>>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, o) in orders.iter().enumerate() {
        by.entry(o.coin.as_str()).or_default().push(i);
    }
    for v in by.values_mut() {
        v.sort_by_key(|&i| orders.get(i).map_or(0, |o| o.t_order));
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, last);
                        for &i in list {
                            let Some(o) = orders.get(i) else { continue };
                            let s = tape.slice(o.t_order, o.t_gone + 1, o.t_order - 1_000);
                            let prices: Vec<f64> =
                                s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8).collect();
                            got.push((i, gap(&prices, o.sd, o.price)));
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![None; orders.len()];
    for (i, g) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = g;
        }
    }
    Ok(out)
}

#[derive(Default, Clone, Copy)]
struct Tally {
    sticks: f64,
    sent: f64,
    filled: f64,
    unfilled: f64,
    within: [f64; 8],
    lots: [f64; 8],
    usd: [f64; 8],
    fast: [f64; 8],
    fast_usd: [f64; 8],
}

fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

/// Live's blows by month and side: sent, filled, never filled, how many the price came within X of, and what the cell that
/// stands X short of the extreme made on those blows (a grid = sum / 4).
pub fn near(a: &Args, b: &Book) -> Result<String> {
    let all = orders(a, &[LIVE])?;
    let unfilled: Vec<&Order> = all
        .iter()
        .filter(|o| o.gone != "filled" && o.gone != "not sent")
        .collect();
    let last = b.first + i64::try_from(b.days).unwrap_or(0);
    let g = gaps(a, &unfilled, last)?;
    // cell at -X -> (grid, coin, side, blow) -> its lot
    let at: Vec<Lots<'_>> = WITHIN
        .iter()
        .map(|&x| {
            cell_at(&b.cells, x)
                .and_then(|c| b.lots.get(&c.id))
                .into_iter()
                .flatten()
                .map(|p| ((p.grid, p.coin.as_str(), p.sd, p.t_blow), p))
                .collect()
        })
        .collect();
    let mut by: BTreeMap<(&str, u32, &str), Tally> = BTreeMap::new();
    let keys = |o: &Order| -> Vec<(&'static str, u32, &'static str)> {
        let side = if o.sd > 0 { "long" } else { "short" };
        let mut out = Vec::new();
        for set in ["fine", "every"] {
            if set == "every" || fine(&b.steps, &o.coin, o.t_blow, o.price) {
                for m in [0, month(o.t_blow)] {
                    for s in ["both", side] {
                        out.push((set, m, s));
                    }
                }
            }
        }
        out
    };
    for o in &all {
        for k in keys(o) {
            let t = by.entry(k).or_default();
            t.sticks += 0.25;
            if o.gone != "not sent" {
                t.sent += 0.25;
            }
            if o.gone == "filled" {
                t.filled += 0.25;
            }
        }
    }
    for (o, gap) in unfilled.iter().zip(&g) {
        for k in keys(o) {
            let t = by.entry(k).or_default();
            t.unfilled += 0.25;
            for (i, &x) in WITHIN.iter().enumerate() {
                if !gap.is_some_and(|g| g <= x / 100.0 + 1e-12) {
                    continue;
                }
                let lot = at
                    .get(i)
                    .and_then(|m| m.get(&(o.grid, o.coin.as_str(), o.sd, o.t_blow)));
                if let Some(v) = t.within.get_mut(i) {
                    *v += 0.25;
                }
                if let Some(p) = lot {
                    let usd = p.size * p.net / 4.0;
                    if let (Some(n), Some(u)) = (t.lots.get_mut(i), t.usd.get_mut(i)) {
                        *n += 0.25;
                        *u += usd;
                    }
                    if p.t_in - p.t_blow <= FAST {
                        if let (Some(n), Some(u)) = (t.fast.get_mut(i), t.fast_usd.get_mut(i)) {
                            *n += 0.25;
                            *u += usd;
                        }
                    }
                }
            }
        }
    }
    let read: Vec<bool> = WITHIN
        .iter()
        .map(|&x| cell_at(&b.cells, x).is_some())
        .collect();
    let mut out = String::from("set\tmonth\tside\tsticks\tsent\tfilled\tunfilled");
    for x in WITHIN {
        let _ = write!(
            out,
            "\twithin{x}\tlots{x}\tusd{x}\tfast_lots{x}\tfast_usd{x}"
        );
    }
    out.push('\n');
    for ((set, m, side), t) in by {
        let _ = write!(
            out,
            "{set}\t{}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
            if m == 0 {
                "all".to_string()
            } else {
                m.to_string()
            },
            t.sticks,
            t.sent,
            t.filled,
            t.unfilled
        );
        for (i, &read) in read.iter().enumerate() {
            let of = [t.within, t.lots, t.usd, t.fast, t.fast_usd].map(|v| v.get(i).copied());
            out.push_str(&near_cols(of.map(|v| v.unwrap_or(0.0)), read));
        }
        out.push('\n');
    }
    let _ = writeln!(
        out,
        "# orders {} unfilled {} without a print {}",
        all.len(),
        unfilled.len(),
        count(g.iter().filter(|x| x.is_none()).count())
    );
    Ok(out)
}

/// The prints from the blow to the order's end, a line a millisecond: the first 40, those around the arrival and the last one.
fn by_ms(t: &[i64], pe8: &[i64], o: &Order) -> String {
    let mut rows: Vec<(i64, usize, f64, f64, f64)> = Vec::new();
    for (&t, &p) in t.iter().zip(pe8) {
        let p = f64_from_i64(p) / 1e8;
        match rows.last_mut() {
            Some(r) if r.0 == t => *r = (t, r.1 + 1, r.2.min(p), r.3.max(p), p),
            _ => rows.push((t, 1, p, p, p)),
        }
    }
    let mut out = String::from("  ms from arrival: prints, low, high, last\n");
    for (i, &(t, n, low, high, last)) in rows.iter().enumerate() {
        let ms = t - o.t_order;
        if i < 40 || (-6..=6).contains(&ms) || i + 1 == rows.len() {
            let _ = writeln!(out, "  {ms:+}: {n}, {low}, {high}, {last}");
        }
    }
    out
}

/// Two blows of a short cell by the prints: one it fills and live does not, one whose order was refused while it flew.
pub fn hand(a: &Args, cells: &[Cell]) -> Result<String> {
    let cell = cells
        .iter()
        .find(|c| c.off < 0.0)
        .ok_or_else(|| anyhow!("a cell with an offset under zero"))?;
    // the live cell of the engine's own runs is 1504
    let all = orders(a, &[1504, cell.id])?;
    let steps = ticks(&a.dir)?;
    let live: HashMap<(u32, &str, i8, i64), &Order> = all
        .iter()
        .filter(|o| o.cell == 1504)
        .map(|o| ((o.grid, o.coin.as_str(), o.sd, o.t_blow), o))
        .collect();
    let mine: Vec<&Order> = all.iter().filter(|o| o.cell == cell.id).collect();
    let pair = |o: &Order| {
        live.get(&(o.grid, o.coin.as_str(), o.sd, o.t_blow))
            .copied()
    };
    let new = mine.iter().copied().find(|o| {
        o.gone == "filled" && pair(o).is_some_and(|l| l.gone != "filled" && l.gone != "not sent")
    });
    let refused = mine
        .iter()
        .copied()
        .find(|o| o.rejected > 0 && o.gone == "filled");
    let mut out = format!(
        "cell {} bounce {} offset {} %\n",
        cell.id, cell.bounce, cell.off
    );
    for (what, o) in [
        ("filled where live is not", new),
        ("refused once, then filled", refused),
    ] {
        let Some(o) = o else {
            let _ = writeln!(out, "\n{what}: none");
            continue;
        };
        let step = steps
            .get(&(o.coin.clone(), o.t_blow.div_euclid(DAY_MS)))
            .copied()
            .unwrap_or(f64::NAN);
        let _ = writeln!(
            out,
            "\n{what}: {} side {} blow {} bounce {} arrival {} gone {} ({}) refused {} times\n  reference {} extreme {} price {} step {step}: {:.4} % beyond the extreme\n  live's order on the same blow: {}",
            o.coin,
            o.sd,
            o.t_blow,
            o.t_bounce,
            o.t_order,
            o.t_gone,
            o.gone,
            o.rejected,
            o.ref_price,
            o.extreme,
            o.price,
            -f64::from(o.sd) * (o.price / o.extreme - 1.0) * 100.0,
            pair(o).map_or_else(|| "none".to_string(), |l| format!("price {} {}", l.price, l.gone)),
        );
        let mut tape = CoinTape::with_last_day(&a.tape, &o.coin, o.t_gone.div_euclid(DAY_MS) + 1);
        let s = tape.slice(o.t_blow, o.t_gone + 1, o.t_blow - 1_000);
        out.push_str(&by_ms(&s.t, &s.pe8, o));
    }
    Ok(out)
}
