//! `book read`: the reading of a run from a table of trades (the lots of `book walk`), by the «Reading» section of
//! `distance-prereg.md` (and `blow-entry-prereg.md`).
//!
//! Unit: `one500` = one 500 $ deposit over all coins, first come first served, only a position's first lot walked alone; lots stand at once
//! while their sizes stay within 500 $ (500 $ lots: one order at a time), the money of a lot that left is free 100 ms later. `one500_d13` =
//! the same with every first fill struck out at which another coin had a limit resting. `ladder` = all engine positions. Dollars = the sum
//! over the bar grids read / their number; grid sets `0+500` and `all`. The price of the exit is the real one where the book was walked and
//! the model one otherwise (maker exits and unknown books, counted). Months are GMT+4; 3-day blocks count from 1 Oct 2026 UTC. Intervals:
//! 95 % of a bootstrap over blocks (all grids inside a block), fixed seed; a difference to the base cell uses the same draws.

use anyhow::Context;
use anyhow::Result;
use clap::ValueEnum;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::tsv;

const DEPOSIT: f64 = 500.0;
pub(super) const GMT4_MS: i64 = 14_400_000;
pub(super) const DAY_MS: i64 = 86_400_000;
/// 2026-10-01 00:00 UTC, where the 3-day blocks begin
pub(super) const ORIGIN_MS: i64 = 1_790_812_800_000;
/// a new order waits this long after the previous one left
const GAP_MS: i64 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Block {
    #[value(name = "3day")]
    ThreeDay,
    Day,
    CoinDay,
}

pub struct Args {
    pub walk: Vec<PathBuf>,
    pub out: PathBuf,
    /// `cell, name, base, twin` (`-` = none)
    pub cells: Option<PathBuf>,
    pub first_lots: Vec<PathBuf>,
    pub block: Block,
    pub draws: usize,
    pub seed: u64,
    pub orders: Option<PathBuf>,
    /// read the row whose exit stands deeper (the `deep_*` columns of the walk)
    pub deeper: bool,
    /// the half-width of the widened band, in standard errors
    pub wide_se: f64,
    /// compute that half-width by sup-t over the cells and the two sides instead
    pub sup_t: bool,
}

/// One lot of the walk table.
#[derive(Clone, Debug)]
pub struct Row {
    pub file: String,
    pub cell: u32,
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub pos: String,
    pub sd: i8,
    pub rung: String,
    pub t_in: i64,
    pub p_in: f64,
    pub t_out: i64,
    pub notional: f64,
    pub known: bool,
    pub maker: bool,
    pub model: f64,
    /// $ through the book, the model's where the book was not walked
    pub real: f64,
    /// the same for the lot walked alone
    pub solo: f64,
    pub mfe_bps: f64,
    pub mae_bps: f64,
    /// how the engine closed it, 4 = stop
    pub how: u32,
}

/// A trade of a reading: an engine position, or (one order) its first lot.
#[derive(Clone, Debug)]
pub struct Trade {
    pub cell: u32,
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub sd: i8,
    pub rung: String,
    pub t_in: i64,
    /// the best price first among lots filled at one moment
    tie: f64,
    pub t_out: i64,
    pub lots: u32,
    pub model: f64,
    pub real: f64,
    /// $ of the lots
    pub notional: f64,
    /// the МПП of the lots in $, 0 when the file has none
    pub mfe_usd: f64,
    pub mfe_pct: f64,
    pub mae_pct: f64,
    pub unknown: u32,
    pub unknown_model: f64,
}

impl Trade {
    fn day(&self) -> i64 {
        (self.t_in + GMT4_MS).div_euclid(DAY_MS)
    }

    fn month(&self) -> String {
        chrono::DateTime::from_timestamp_millis(self.t_in + GMT4_MS)
            .map_or_else(String::new, |d| d.format("%Y-%m").to_string())
    }
}

pub fn read_walk(path: &Path, deeper: bool) -> Result<Vec<Row>> {
    let (real_column, solo_column) = if deeper {
        ("deep_net_usd", "deep_solo_usd")
    } else {
        ("real_net_usd", "solo_real_usd")
    };
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "file",
            "cell",
            "phase",
            "job",
            "coin",
            "pos",
            "sd",
            "rung",
            "t_in_ms",
            "p_in",
            "t_out_ms",
            "notional_usd",
            "status",
            "net_usd",
            real_column,
            solo_column,
            "mfe_bps",
            "mae_bps",
            "how",
        ],
    )?;
    let mut rows = Vec::new();
    for line in lines {
        let line = line?;
        let [file, cell, phase, job, coin, pos, sd, rung, t_in, p_in, t_out, notional, status, model, real, solo, mfe, mae, how] =
            tsv::fields(&line, &at)?;
        // the leg that only nets another: no order, no money, not offered to the deposit
        if status == "zero_leg" {
            continue;
        }
        let model: f64 = tsv::parse(model)?;
        let known = status == "walked";
        let or_model = |v: &str| if known { tsv::parse(v) } else { Ok(model) };
        rows.push(Row {
            file: file.into(),
            cell: tsv::parse(cell)?,
            phase: phase.into(),
            job: job.into(),
            coin: coin.into(),
            pos: pos.into(),
            sd: tsv::parse(sd)?,
            rung: rung.into(),
            t_in: tsv::parse(t_in)?,
            p_in: tsv::parse(p_in)?,
            t_out: tsv::parse(t_out)?,
            notional: tsv::parse(notional)?,
            known,
            maker: status == "maker",
            model,
            real: or_model(real)?,
            solo: or_model(solo)?,
            mfe_bps: tsv::parse(mfe)?,
            mae_bps: tsv::parse(mae)?,
            how: tsv::parse(how)?,
        });
    }
    Ok(rows)
}

fn trade_of(r: &Row, real: f64) -> Trade {
    let unknown = !r.known && !r.maker;
    let mfe_usd = r.mfe_bps * r.notional * 1e-4;
    Trade {
        cell: r.cell,
        phase: r.phase.clone(),
        job: r.job.clone(),
        coin: r.coin.clone(),
        sd: r.sd,
        rung: r.rung.clone(),
        t_in: r.t_in,
        tie: -f64::from(r.sd) * r.p_in,
        t_out: r.t_out,
        lots: 1,
        model: r.model,
        real,
        notional: r.notional,
        mfe_usd: if mfe_usd.is_finite() { mfe_usd } else { 0.0 },
        mfe_pct: r.mfe_bps / 100.0,
        mae_pct: r.mae_bps / 100.0,
        unknown: u32::from(unknown),
        unknown_model: if unknown { r.model } else { 0.0 },
    }
}

/// (engine positions, the first lot of each walked alone).
pub fn trades(rows: &[Row]) -> (Vec<Trade>, Vec<Trade>) {
    let mut by: BTreeMap<_, (Trade, Trade)> = BTreeMap::new();
    for r in rows {
        let key = (&r.file, r.cell, &r.phase, &r.job, &r.coin, &r.pos, r.sd);
        let (one, alone) = (trade_of(r, r.real), trade_of(r, r.solo));
        match by.get_mut(&key) {
            None => {
                by.insert(key, (one, alone));
            }
            Some((p, first)) => {
                if (alone.t_in, alone.tie) < (first.t_in, first.tie) {
                    *first = alone;
                }
                p.t_in = p.t_in.min(one.t_in);
                p.t_out = p.t_out.max(one.t_out);
                p.lots += 1;
                p.model += one.model;
                p.real += one.real;
                p.notional += one.notional;
                p.mfe_usd += one.mfe_usd;
                p.mfe_pct = p.mfe_pct.max(one.mfe_pct);
                p.mae_pct = p.mae_pct.min(one.mae_pct);
                p.unknown += one.unknown;
                p.unknown_model += one.unknown_model;
            }
        }
    }
    by.into_values().unzip()
}

/// An order of `blow-orders.tsv`: sent at `sent`; filled, it is the lot with the same key and `t_in` = `gone`.
#[derive(Clone, Debug)]
pub struct Order {
    pub cell: u32,
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub sd: i8,
    pub rung: String,
    pub sent: i64,
    pub gone: i64,
}

/// One 500 $ deposit over all coins, per (cell, phase): the trades taken and the orders offered to it. First come first served; positions stand
/// at once while their sizes together stay within 500 $ (with every lot 500 $: one order at a time). With the order list an order holds the
/// deposit from the moment it is sent (unfilled: until it is taken away); without it a fill does.
pub fn one_order(first: &[Trade], orders: Option<&[Order]>) -> (Vec<Trade>, HashMap<u32, u32>) {
    struct Offer<'a> {
        sent: i64,
        coin: &'a str,
        tie: f64,
        released: i64,
        size: f64,
        trade: Option<&'a Trade>,
    }
    let mut by: BTreeMap<(u32, &str), Vec<Offer<'_>>> = BTreeMap::new();
    match orders {
        None => {
            for t in first {
                by.entry((t.cell, &t.phase)).or_default().push(Offer {
                    sent: t.t_in,
                    coin: &t.coin,
                    tie: t.tie,
                    released: t.t_out,
                    size: t.notional,
                    trade: Some(t),
                });
            }
        }
        Some(orders) => {
            let filled: HashMap<_, &Trade> = first
                .iter()
                .map(|t| {
                    (
                        (t.cell, &t.phase, &t.job, &t.coin, t.sd, &t.rung, t.t_in),
                        t,
                    )
                })
                .collect();
            for o in orders {
                let t = filled
                    .get(&(o.cell, &o.phase, &o.job, &o.coin, o.sd, &o.rung, o.gone))
                    .copied();
                by.entry((o.cell, &o.phase)).or_default().push(Offer {
                    sent: o.sent,
                    coin: &o.coin,
                    tie: 0.0,
                    released: t.map_or(o.gone, |t| t.t_out),
                    // the order list has no size: an unfilled order holds the whole deposit
                    size: t.map_or(DEPOSIT, |t| t.notional),
                    trade: t,
                });
            }
        }
    }
    let mut taken = Vec::new();
    let mut offered: HashMap<u32, u32> = HashMap::new();
    for ((cell, _), mut list) in by {
        list.sort_by(|a, b| {
            (a.sent, a.coin)
                .cmp(&(b.sent, b.coin))
                .then(a.tie.total_cmp(&b.tie))
        });
        *offered.entry(cell).or_default() += u32::try_from(list.len()).unwrap_or(u32::MAX);
        // (released, size) of what holds the deposit
        let mut held: Vec<(i64, f64)> = Vec::new();
        for o in list {
            held.retain(|h| h.0.saturating_add(GAP_MS) >= o.sent);
            let used: f64 = held.iter().map(|h| h.1).sum();
            if used + o.size <= DEPOSIT + 1e-6 {
                held.push((o.released, o.size));
                taken.extend(o.trade.cloned());
            }
        }
    }
    (taken, offered)
}

fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The quantile `pm` per thousand of ascending values, linear between the two neighbours (numpy's default).
pub fn quantile(sorted: &[f64], pm: usize) -> f64 {
    let at = sorted.len().saturating_sub(1) * pm;
    let lo = sorted.get(at / 1000).copied().unwrap_or(f64::NAN);
    let hi = sorted.get(at / 1000 + 1).copied().unwrap_or(lo);
    lo + (hi - lo) * float(at % 1000) / 1000.0
}

/// (the deepest fall of the running sum of one grid's trades in the order they leave, $; the longest wait for a new high, ms).
pub fn drawdown(trades: &[&Trade]) -> (f64, i64) {
    let mut v: Vec<(i64, f64)> = trades.iter().map(|t| (t.t_out, t.real)).collect();
    drawdown_of(&mut v)
}

/// The same of (time it left, $).
pub fn drawdown_of(v: &mut [(i64, f64)]) -> (f64, i64) {
    v.sort_by_key(|t| t.0);
    let (mut cum, mut top, mut dd) = (0.0_f64, 0.0_f64, 0.0_f64);
    let (mut since, mut wait) = (v.first().map_or(0, |t| t.0), 0);
    for &(t_out, usd) in v.iter() {
        cum += usd;
        wait = wait.max(t_out - since);
        if cum >= top {
            top = cum;
            since = t_out;
        }
        dd = dd.max(top - cum);
    }
    (dd, wait)
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / float(v.len())
}

/// `win share %, mean win %, mean loss %, mean win / mean loss` of the trades' real results, in % of their own money.
pub fn wins(trades: &[&Trade]) -> [f64; 4] {
    let pct: Vec<f64> = trades.iter().map(|t| t.real / t.notional * 100.0).collect();
    let win: Vec<f64> = pct.iter().copied().filter(|&v| v > 0.0).collect();
    let loss: Vec<f64> = pct.iter().copied().filter(|&v| v < 0.0).collect();
    [
        float(win.len()) / float(pct.len()) * 100.0,
        mean(&win),
        mean(&loss),
        mean(&win) / -mean(&loss),
    ]
}

/// Mean win $ / mean loss $ of the trades.
pub fn ratio_usd(trades: &[&Trade]) -> f64 {
    let win: Vec<f64> = trades.iter().map(|t| t.real).filter(|&v| v > 0.0).collect();
    let loss: Vec<f64> = trades.iter().map(|t| t.real).filter(|&v| v < 0.0).collect();
    mean(&win) / -mean(&loss)
}

/// A row of the cells file: what a cell is called, what it is compared with (`,` between several) and whose exits it would have had with
/// the 5 % stop.
#[derive(Clone, Debug)]
pub struct Spec {
    pub cell: u32,
    pub name: String,
    pub bases: Vec<u32>,
    pub twin: Option<u32>,
}

/// (cell, grid, coin, side, first fill, rung) -> ($ of the lot walked alone, it left by the stop). Several rungs fill in one millisecond:
/// the rung tells them apart.
pub type Exits<'a> = HashMap<(u32, &'a str, &'a str, i8, i64, &'a str), (f64, bool)>;

/// The exit of every lot, walked alone: what a twin cell did with the same lot.
pub fn twin_exits(rows: &[Row]) -> Exits<'_> {
    rows.iter()
        .map(|r| {
            let key = (
                r.cell,
                r.phase.as_str(),
                r.coin.as_str(),
                r.sd,
                r.t_in,
                r.rung.as_str(),
            );
            (key, (r.solo, r.how == 4))
        })
        .collect()
}
