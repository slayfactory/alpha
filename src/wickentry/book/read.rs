//! `book read`: the reading of a run from a table of trades (the lots of `book walk`), by the «Reading» section of
//! `distance-prereg.md` (and `blow-entry-prereg.md`).
//!
//! Unit: `one500` = one 500 $ deposit over all coins, first come first served, only a position's first lot walked alone; lots stand at once
//! while their sizes stay within 500 $ (500 $ lots: one order at a time), the money of a lot that left is free 100 ms later. `one500_d13` =
//! the same with every first fill struck out at which another coin had a limit resting. `ladder` = all engine positions. Dollars = the sum
//! over the bar grids read / their number; grid sets `0+500` and `all`. The price of the exit is the real one where the book was walked and
//! the model one otherwise (maker exits and unknown books, counted). Months are GMT+4; 3-day blocks count from 1 Oct 2026 UTC. Intervals:
//! 95 % of a bootstrap over blocks (all grids inside a block), fixed seed; a difference to the base cell uses the same draws.

use anyhow::{bail, Context, Result};
use clap::ValueEnum;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::tsv;
use crate::wickentry::retune::natr::Rng;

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

fn read_orders(path: &Path) -> Result<Vec<Order>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "rung",
            "t_order_ms",
            "t_gone_ms",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, rung, sent, gone] = tsv::fields(&line, &at)?;
        out.push(Order {
            cell: tsv::parse(cell)?,
            phase: phase.into(),
            job: job.into(),
            coin: coin.into(),
            sd: tsv::parse(sd)?,
            rung: rung.into(),
            sent: tsv::parse(sent)?,
            gone: tsv::parse(gone)?,
        });
    }
    Ok(out)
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

/// (2.5 %, 97.5 %, standard error) of the sum over blocks drawn with replacement.
pub fn boot(blocks: &[f64], draws: usize, seed: u64) -> (f64, f64, f64) {
    let mut sums = resample(blocks, draws, seed);
    sums.sort_by(f64::total_cmp);
    let se = spread(&sums);
    (quantile(&sums, 25), quantile(&sums, 975), se)
}

/// The sum of each draw of blocks with replacement; the same seed and length give the same blocks.
pub(super) fn resample(blocks: &[f64], draws: usize, seed: u64) -> Vec<f64> {
    let mut rng = Rng(seed);
    (0..draws)
        .map(|_| {
            (0..blocks.len())
                .map(|_| blocks.get(rng.below(blocks.len())).copied().unwrap_or(0.0))
                .sum()
        })
        .collect()
}

fn spread(sums: &[f64]) -> f64 {
    let n = float(sums.len());
    let mean = sums.iter().sum::<f64>() / n;
    (sums.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n).sqrt()
}

/// Sup-t over rows of blocks: the 97.5 % quantile, over the draws, of the largest `(draw - sum) / standard error` of the rows. A row
/// without spread is left out.
pub fn sup_t(rows: &[Vec<f64>], draws: usize, seed: u64) -> f64 {
    let mut largest = vec![f64::NEG_INFINITY; draws];
    for blocks in rows {
        let sums = resample(blocks, draws, seed);
        let se = spread(&sums);
        if se > 0.0 {
            let point: f64 = blocks.iter().sum();
            for (m, s) in largest.iter_mut().zip(&sums) {
                *m = m.max((s - point) / se);
            }
        }
    }
    largest.sort_by(f64::total_cmp);
    quantile(&largest, 975)
}

type Key = (i64, String);

fn key_of(t: &Trade, block: Block) -> Key {
    match block {
        Block::ThreeDay => ((t.t_in - ORIGIN_MS).div_euclid(3 * DAY_MS), String::new()),
        Block::Day => (t.day(), String::new()),
        Block::CoinDay => (t.day(), t.coin.clone()),
    }
}

/// Every block of the whole input (days: with the empty ones between the first and the last).
fn block_list(all: &[Trade], block: Block) -> Vec<Key> {
    let keys: BTreeSet<Key> = all.iter().map(|t| key_of(t, block)).collect();
    match block {
        Block::CoinDay => keys.into_iter().collect(),
        _ => match (keys.first(), keys.last()) {
            (Some(a), Some(b)) => (a.0..=b.0).map(|d| (d, String::new())).collect(),
            _ => Vec::new(),
        },
    }
}

fn per_block(trades: &[&Trade], list: &[Key], block: Block, grids: f64) -> Vec<f64> {
    let mut by: BTreeMap<Key, f64> = BTreeMap::new();
    for t in trades {
        *by.entry(key_of(t, block)).or_default() += t.real;
    }
    list.iter()
        .map(|k| by.get(k).copied().unwrap_or(0.0) / grids)
        .collect()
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

/// The sum without the best `n` groups of the given key.
fn without_best(trades: &[&Trade], n: usize, group: impl Fn(&Trade, usize) -> String) -> f64 {
    let mut by: BTreeMap<String, f64> = BTreeMap::new();
    for (i, t) in trades.iter().enumerate() {
        *by.entry(group(t, i)).or_default() += t.real;
    }
    let mut v: Vec<f64> = by.into_values().collect();
    v.sort_by(|a, b| b.total_cmp(a));
    v.iter().skip(n).sum()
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

fn ascending(v: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut v: Vec<f64> = v.filter(|v| v.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    v
}

fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d %H:%M:%S").to_string())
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

fn read_cells(path: &Path) -> Result<Vec<Spec>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "name", "base", "twin"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, name, base, twin] = tsv::fields(&line, &at)?;
        let others = |v: &str| {
            v.split(',')
                .filter(|v| *v != "-")
                .map(tsv::parse)
                .collect::<Result<Vec<u32>>>()
        };
        out.push(Spec {
            cell: tsv::parse(cell)?,
            name: name.into(),
            bases: others(base)?,
            twin: others(twin)?.first().copied(),
        });
    }
    Ok(out)
}

/// (cell, grid, coin, first fill) of the fills at which another coin had a limit resting.
type Struck = HashSet<(u32, String, String, i64)>;

fn read_struck(paths: &[PathBuf]) -> Result<Struck> {
    let mut out = HashSet::new();
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "t_in_ms", "others"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, t_in, others] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(others)? > 0 {
                out.insert((
                    tsv::parse(cell)?,
                    phase.into(),
                    coin.into(),
                    tsv::parse(t_in)?,
                ));
            }
        }
    }
    Ok(out)
}

const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];

/// The tables of the reading, `(file name, text)`.
struct Tables {
    levels: String,
    months: String,
    tails: String,
    beyond: String,
    wayback: String,
    /// trades beyond −5 % with no lot in the twin, by name
    unmatched: String,
    hold: String,
    worst: String,
    /// the widened factors computed by sup-t
    factors: String,
}

impl Tables {
    fn new() -> Self {
        let head = |s: &str| format!("grids\tset\tcell\tname\tside\t{s}\n");
        Self {
            levels: head("trades\tusd\tlo\thi\tse28\tbase\tdiff_usd\tdiff_lo\tdiff_hi\tdiff_se28\tmodel_usd\twin_pct\tmean_win_pct\tmean_loss_pct\twin_loss_ratio\tlots\tunknown_lots\tno_best3coins_usd\tno_best10_usd\tdd_usd_mean\tdd_usd_worst\tnew_high_wait_days\tpos6plus\tpos6plus_usd\twin_loss_ratio_usd\twide_lo\twide_hi\tdiff_wide_lo\tdiff_wide_hi"),
            months: head("month\ttrades\tusd\tmodel_usd\twin_pct\tmean_win_pct\tmean_loss_pct\twin_loss_ratio\twin_loss_ratio_usd"),
            tails: head("mae_p50\tmae_p25\tmae_p10\tmae_p5\tmae_p1\tmae_deepest\tmfe_p50\tmfe_p75\tmfe_p90\tmfe_p95\tmfe_p99\tworst1pct_usd"),
            beyond: head("line_pct\ttrades\tusd\tended_plus\tplus_usd\tback_above_in_minus\tback_usd"),
            wayback: head("twin\ttrades_beyond_5pct\tnot_in_twin\tusd\ttwin_usd\tway_back_usd\tshare_of_cell_pct\tshare_of_diff_pct\tbeyond_but_twin_not_stopped"),
            unmatched: head("twin\tcoin\tphase\tt_in_utc\tmae_pct\tusd"),
            hold: head("result\ttrades\thold_mean_s\thold_median_s\thold_p95_s\thold_longest_s"),
            factors: String::new(),
            worst: head("coin\tphase\tt_in_utc\tmae_pct\thold_s\tusd\tpct"),
        }
    }

    fn files(&self) -> [(&'static str, &str); 8] {
        [
            ("levels", &self.levels),
            ("months", &self.months),
            ("tails", &self.tails),
            ("beyond", &self.beyond),
            ("wayback", &self.wayback),
            ("unmatched", &self.unmatched),
            ("hold", &self.hold),
            ("worst", &self.worst),
        ]
    }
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

/// What a set of trades is read against.
struct Ctx<'a> {
    list: &'a [Key],
    block: Block,
    /// the grids read
    grids: f64,
    draws: usize,
    seed: u64,
    /// the half-width of the widened band, standard errors
    wide: f64,
}

impl Ctx<'_> {
    fn usd(&self, t: &[&Trade]) -> f64 {
        t.iter().map(|t| t.real).sum::<f64>() / self.grids
    }

    fn level(&self, id: &str, t: &[&Trade], base: Option<(&str, &[&Trade])>, out: &mut String) {
        let g = self.grids;
        let blocks = per_block(t, self.list, self.block, g);
        let (lo, hi, se) = boot(&blocks, self.draws, self.seed);
        let (diff, diff_wide) = base.map_or_else(
            || ("-\t\t\t\t".to_string(), "\t".to_string()),
            |(name, b)| {
                let theirs = per_block(b, self.list, self.block, g);
                let d: Vec<f64> = blocks.iter().zip(&theirs).map(|(a, b)| a - b).collect();
                let (lo, hi, se) = boot(&d, self.draws, self.seed);
                let sum = d.iter().sum::<f64>();
                (
                    format!("{name}\t{sum}\t{lo}\t{hi}\t{}", 2.8 * se),
                    format!("{}\t{}", sum - self.wide * se, sum + self.wide * se),
                )
            },
        );
        let [win, mean_win, mean_loss, ratio] = wins(t);
        let mut by_grid: BTreeMap<&str, Vec<&Trade>> = BTreeMap::new();
        for t in t {
            by_grid.entry(&t.phase).or_default().push(t);
        }
        let falls: Vec<(f64, i64)> = by_grid.values().map(|v| drawdown(v)).collect();
        let six: Vec<&&Trade> = t.iter().filter(|t| t.lots >= 6).collect();
        // ten a grid
        let ten = 10 * by_grid.len();
        let days = falls.iter().map(|f| f.1).max().unwrap_or(0) / 3_600_000;
        let _ = writeln!(
            out,
            "{id}\t{}\t{}\t{lo}\t{hi}\t{}\t{diff}\t{}\t{win}\t{mean_win}\t{mean_loss}\t{ratio}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{diff_wide}",
            float(t.len()) / g,
            self.usd(t),
            2.8 * se,
            t.iter().map(|t| t.model).sum::<f64>() / g,
            t.iter().map(|t| f64::from(t.lots)).sum::<f64>() / g,
            t.iter().map(|t| t.unknown).sum::<u32>(),
            without_best(t, 3, |t, _| t.coin.clone()) / g,
            without_best(t, ten, |_, i| i.to_string()) / g,
            falls.iter().map(|f| f.0).sum::<f64>() / g,
            falls.iter().map(|f| f.0).fold(0.0, f64::max),
            float(usize::try_from(days).unwrap_or(0)) / 24.0,
            float(six.len()) / g,
            six.iter().map(|t| t.real).sum::<f64>() / g,
            ratio_usd(t),
            self.usd(t) - self.wide * se,
            self.usd(t) + self.wide * se,
        );
    }

    fn months(&self, id: &str, t: &[&Trade], out: &mut String) {
        let mut by: BTreeMap<String, Vec<&Trade>> = BTreeMap::new();
        for t in t {
            by.entry(t.month()).or_default().push(t);
        }
        for (month, v) in by {
            let [win, mean_win, mean_loss, ratio] = wins(&v);
            let _ = writeln!(
                out,
                "{id}\t{month}\t{}\t{}\t{}\t{win}\t{mean_win}\t{mean_loss}\t{ratio}\t{}",
                float(v.len()) / self.grids,
                self.usd(&v),
                v.iter().map(|t| t.model).sum::<f64>() / self.grids,
                ratio_usd(&v),
            );
        }
    }

    /// МПУ, МПП, the trades beyond the lines, the holds and the ten worst.
    fn tails(&self, id: &str, t: &[&Trade], out: &mut Tables) {
        let g = self.grids;
        let mae = ascending(t.iter().map(|t| t.mae_pct));
        let mfe = ascending(t.iter().map(|t| t.mfe_pct));
        let mut by_usd: Vec<&&Trade> = t.iter().collect();
        by_usd.sort_by(|a, b| a.real.total_cmp(&b.real));
        let percent = t.len().div_ceil(100);
        let _ = writeln!(
            out.tails,
            "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            quantile(&mae, 500),
            quantile(&mae, 250),
            quantile(&mae, 100),
            quantile(&mae, 50),
            quantile(&mae, 10),
            mae.first().copied().unwrap_or(f64::NAN),
            quantile(&mfe, 500),
            quantile(&mfe, 750),
            quantile(&mfe, 900),
            quantile(&mfe, 950),
            quantile(&mfe, 990),
            by_usd.iter().take(percent).map(|t| t.real).sum::<f64>() / g,
        );
        for line in [3.0, 5.0, 8.0] {
            let deep: Vec<&Trade> = t.iter().copied().filter(|t| t.mae_pct <= -line).collect();
            let plus: Vec<&Trade> = deep.iter().copied().filter(|t| t.real > 0.0).collect();
            let back: Vec<&Trade> = deep
                .iter()
                .copied()
                .filter(|t| t.real <= 0.0 && t.real / t.notional * 100.0 > -line)
                .collect();
            let _ = writeln!(
                out.beyond,
                "{id}\t-{line}\t{}\t{}\t{}\t{}\t{}\t{}",
                float(deep.len()) / g,
                self.usd(&deep),
                float(plus.len()) / g,
                self.usd(&plus),
                float(back.len()) / g,
                self.usd(&back),
            );
        }
        for (result, plus) in [("plus", true), ("minus", false)] {
            let hold = ascending(
                t.iter()
                    .filter(|t| (t.real > 0.0) == plus)
                    .map(|t| float(usize::try_from(t.t_out - t.t_in).unwrap_or(0)) / 1000.0),
            );
            let _ = writeln!(
                out.hold,
                "{id}\t{result}\t{}\t{}\t{}\t{}\t{}",
                float(hold.len()) / g,
                mean(&hold),
                quantile(&hold, 500),
                quantile(&hold, 950),
                hold.last().copied().unwrap_or(f64::NAN),
            );
        }
        for t in by_usd.iter().take(10) {
            let _ = writeln!(
                out.worst,
                "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                t.coin,
                t.phase,
                utc(t.t_in),
                t.mae_pct,
                float(usize::try_from(t.t_out - t.t_in).unwrap_or(0)) / 1000.0,
                t.real,
                t.real / t.notional * 100.0,
            );
        }
    }

    /// $ of the trades beyond −5 % minus what the same trades make in the twin, which leaves them at the first print beyond −5 %.
    fn wayback(
        &self,
        id: &str,
        t: &[&Trade],
        twin: u32,
        exits: &Exits<'_>,
        diff: Option<f64>,
        out: &mut Tables,
    ) {
        let (mut n, mut missing, mut mine, mut theirs) = (0_usize, 0_usize, 0.0, 0.0);
        let mut not_stopped = 0_usize;
        for t in t.iter().filter(|t| t.mae_pct <= -5.0) {
            let key = (
                twin,
                t.phase.as_str(),
                t.coin.as_str(),
                t.sd,
                t.t_in,
                t.rung.as_str(),
            );
            match exits.get(&key) {
                Some(&(usd, stopped)) => {
                    n += 1;
                    not_stopped += usize::from(!stopped);
                    mine += t.real;
                    theirs += usd;
                }
                None => {
                    missing += 1;
                    let _ = writeln!(
                        out.unmatched,
                        "{id}\t{twin}\t{}\t{}\t{}\t{}\t{}",
                        t.coin,
                        t.phase,
                        utc(t.t_in),
                        t.mae_pct,
                        t.real,
                    );
                }
            }
        }
        let g = self.grids;
        let back = (mine - theirs) / g;
        let _ = writeln!(
            out.wayback,
            "{id}\t{twin}\t{}\t{}\t{}\t{}\t{back}\t{}\t{}\t{}",
            float(n) / g,
            float(missing) / g,
            mine / g,
            theirs / g,
            back / self.usd(t) * 100.0,
            diff.map_or_else(String::new, |d| (back / d * 100.0).to_string()),
            float(not_stopped) / g,
        );
    }
}

/// The grid sets of the reading: 0 and 500 ms where both are there, and all.
fn grid_sets(phases: &BTreeSet<&str>) -> Vec<(&'static str, Vec<String>)> {
    let mut out = Vec::new();
    if phases.contains("0") && phases.contains("500") && phases.len() > 2 {
        out.push(("0+500", vec!["0".to_string(), "500".to_string()]));
    }
    out.push(("all", phases.iter().map(|p| (*p).to_string()).collect()));
    out
}

fn of<'a>(t: &'a [Trade], cell: u32, side: i8, grids: &[String]) -> Vec<&'a Trade> {
    t.iter()
        .filter(|t| t.cell == cell && (side == 0 || t.sd == side) && grids.contains(&t.phase))
        .collect()
}

fn tables(
    rows: &[Row],
    specs: &[Spec],
    struck: &Struck,
    orders: Option<&[Order]>,
    args: &Args,
) -> Result<Tables> {
    let (positions, first) = trades(rows);
    let mut sets = vec![("one500", one_order(&first, orders).0)];
    if !struck.is_empty() {
        let kept: Vec<Trade> = first
            .iter()
            .filter(|t| !struck.contains(&(t.cell, t.phase.clone(), t.coin.clone(), t.t_in)))
            .cloned()
            .collect();
        sets.push(("one500_d13", one_order(&kept, orders).0));
    }
    sets.push(("ladder", positions.clone()));
    let phases: BTreeSet<&str> = rows.iter().map(|r| r.phase.as_str()).collect();
    let cells: BTreeSet<u32> = rows.iter().map(|r| r.cell).collect();
    let name = |c: u32| {
        specs
            .iter()
            .find(|s| s.cell == c)
            .map_or_else(|| c.to_string(), |s| s.name.clone())
    };
    for s in specs {
        let mut named = [s.cell]
            .into_iter()
            .chain(s.bases.iter().copied())
            .chain(s.twin);
        if let Some(c) = named.find(|c| !cells.contains(c)) {
            bail!("cell {c} of the cells file is not in the table");
        }
    }
    let exits = twin_exits(rows);
    let list = block_list(&positions, args.block);
    let mut out = Tables::new();
    let mut factors = String::new();
    for (grid_name, grids) in grid_sets(&phases) {
        let mut ctx = Ctx {
            list: &list,
            block: args.block,
            grids: float(grids.len()),
            draws: args.draws,
            seed: args.seed,
            wide: args.wide_se,
        };
        for (set, t) in &sets {
            if args.sup_t {
                let rows: Vec<Vec<f64>> = specs
                    .iter()
                    .flat_map(|spec| [1, -1].map(|sd| of(t, spec.cell, sd, &grids)))
                    .map(|v| per_block(&v, &list, args.block, ctx.grids))
                    .collect();
                ctx.wide = sup_t(&rows, args.draws, args.seed);
                let _ = writeln!(factors, "{grid_name} {set}: {:.3} SE", ctx.wide);
            }
            for spec in specs {
                for (side, sd) in SIDES {
                    let mine = of(t, spec.cell, sd, &grids);
                    let bases: Vec<(String, Vec<&Trade>)> = spec
                        .bases
                        .iter()
                        .map(|&b| (name(b), of(t, b, sd, &grids)))
                        .collect();
                    let id = format!("{grid_name}\t{set}\t{}\t{}\t{side}", spec.cell, spec.name);
                    // one line a base
                    for (n, b) in &bases {
                        ctx.level(&id, &mine, Some((n, b)), &mut out.levels);
                    }
                    if bases.is_empty() {
                        ctx.level(&id, &mine, None, &mut out.levels);
                    }
                    ctx.months(&id, &mine, &mut out.months);
                    if *set == "ladder" {
                        continue;
                    }
                    ctx.tails(&id, &mine, &mut out);
                    if let Some(twin) = spec.twin {
                        let diff = bases.first().map(|(_, b)| ctx.usd(&mine) - ctx.usd(b));
                        ctx.wayback(&id, &mine, twin, &exits, diff, &mut out);
                    }
                }
            }
        }
    }
    out.factors = factors;
    Ok(out)
}

/// A tab table as a markdown one, numbers to two decimals.
fn markdown(tsv: &str) -> String {
    let mut out = String::new();
    for (i, line) in tsv.lines().enumerate() {
        let cells: Vec<String> = line
            .split('\t')
            .map(|c| match c.parse::<f64>() {
                Ok(v) if c.contains('.') => format!("{v:.2}"),
                _ => c.to_string(),
            })
            .collect();
        out.push_str(&format!("| {} |\n", cells.join(" | ")));
        if i == 0 {
            out.push_str(&format!("|{}\n", "---|".repeat(cells.len())));
        }
    }
    out
}

pub fn run(args: &Args) -> Result<()> {
    let mut rows = Vec::new();
    for p in &args.walk {
        rows.extend(read_walk(p, args.deeper)?);
    }
    let specs = match &args.cells {
        Some(p) => read_cells(p)?,
        None => rows
            .iter()
            .map(|r| r.cell)
            .collect::<BTreeSet<u32>>()
            .into_iter()
            .map(|cell| Spec {
                cell,
                name: cell.to_string(),
                bases: Vec::new(),
                twin: None,
            })
            .collect(),
    };
    let struck = read_struck(&args.first_lots)?;
    let orders = args.orders.as_deref().map(read_orders).transpose()?;
    let out = tables(&rows, &specs, &struck, orders.as_deref(), args)?;
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let held = if orders.is_some() {
        "a sent order holds the deposit"
    } else {
        "a fill holds the deposit"
    };
    let mut md = format!(
        "# Book reading\n\n$ = the sum of the grids read / their number. Exit price: the real book, the model price for maker exits and unknown books (counted). Blocks: {:?}, {} draws, seed {}. One 500 $ deposit: {held}. % is of the trade's money. Seconds in minus are not computed: the table of trades has no price path.\n",
        args.block, args.draws, args.seed,
    );
    if !out.factors.is_empty() {
        let _ = write!(md, "\n## Widened band, sup-t\n\n{}", out.factors);
        print!("{}", out.factors);
    }
    let write = |name: &str, text: &str| {
        let p = args.out.join(name);
        std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))
    };
    for (name, text) in out.files() {
        write(&format!("{name}.tsv"), text)?;
        let _ = write!(md, "\n## {name}\n\n{}", markdown(text));
    }
    write("read.md", &md)?;
    println!("book read: {} lots -> {}", rows.len(), args.out.display());
    Ok(())
}
