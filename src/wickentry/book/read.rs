//! `book read`: the reading of a run from the table of `book walk` (protocol `blow-entry-prereg.md`, section «Reading»).
//!
//! Unit: dollars a phase = the sum over the phases / their number. The price of the exit is the real one where the book was walked and the model
//! one otherwise (maker exits and unknown books, counted beside). A position = the lots of one coin and side of one engine position. Two sets:
//! `all` positions, and `one500` = one 500 $ deposit over all coins, first come first served, only a position's first lot walked alone; lots stand
//! at once while their sizes stay within 500 $ (500 $ lots: one order at a time), the money of a lot that left is free 100 ms later. Days and months are GMT+4. Intervals: 95 % of a bootstrap over blocks of days (all
//! phases inside a block), fixed seed; the difference to the control cell uses the same draws.

use anyhow::{bail, Context, Result};
use clap::ValueEnum;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::tsv;
use crate::wickentry::retune::natr::Rng;

const DEPOSIT: f64 = 500.0;
const GMT4_MS: i64 = 14_400_000;
const DAY_MS: i64 = 86_400_000;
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
    pub walk: PathBuf,
    pub out: PathBuf,
    pub control: Option<u32>,
    pub block: Block,
    pub draws: usize,
    pub seed: u64,
    pub orders: Option<PathBuf>,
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

pub fn read_walk(path: &Path) -> Result<Vec<Row>> {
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
            "real_net_usd",
            "solo_real_usd",
            "mfe_bps",
            "mae_bps",
        ],
    )?;
    let mut rows = Vec::new();
    for line in lines {
        let line = line?;
        let [file, cell, phase, job, coin, pos, sd, rung, t_in, p_in, t_out, notional, status, model, real, solo, mfe, mae] =
            tsv::fields(&line, &at)?;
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

/// The 95 % interval of the sum over blocks drawn with replacement.
pub fn interval(blocks: &[f64], draws: usize, seed: u64) -> (f64, f64) {
    let mut rng = Rng(seed);
    let mut sums: Vec<f64> = (0..draws)
        .map(|_| {
            (0..blocks.len())
                .map(|_| blocks.get(rng.below(blocks.len())).copied().unwrap_or(0.0))
                .sum()
        })
        .collect();
    sums.sort_by(f64::total_cmp);
    (quantile(&sums, 25), quantile(&sums, 975))
}

type Key = (i64, String);

fn key_of(t: &Trade, block: Block) -> Key {
    match block {
        Block::ThreeDay => (t.day().div_euclid(3), String::new()),
        Block::Day => (t.day(), String::new()),
        Block::CoinDay => (t.day(), t.coin.clone()),
    }
}

/// Every block of the whole input (days: with the empty ones between the first and the last, as the reference).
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

fn per_block(
    trades: &[&Trade],
    list: &[Key],
    block: Block,
    phases: f64,
    value: impl Fn(&Trade) -> f64,
) -> Vec<f64> {
    let mut by: BTreeMap<Key, f64> = BTreeMap::new();
    for t in trades {
        *by.entry(key_of(t, block)).or_default() += value(t);
    }
    list.iter()
        .map(|k| by.get(k).copied().unwrap_or(0.0) / phases)
        .collect()
}

/// The deepest fall of the running sum of one phase's trades in the order they leave, $.
pub fn drawdown(trades: &[&Trade]) -> f64 {
    let mut v: Vec<&&Trade> = trades.iter().collect();
    v.sort_by_key(|t| t.t_out);
    let (mut cum, mut top, mut dd) = (0.0_f64, 0.0_f64, 0.0_f64);
    for t in v {
        cum += t.real;
        top = top.max(cum);
        dd = dd.max(top - cum);
    }
    dd
}

/// A 500 $ deposit that reinvests: (end $, deepest fall as a share of the top).
pub fn reinvest(trades: &[&Trade], value: impl Fn(&Trade) -> f64) -> (f64, f64) {
    let mut v: Vec<&&Trade> = trades.iter().collect();
    v.sort_by_key(|t| t.t_out);
    let (mut e, mut top, mut dd) = (DEPOSIT, DEPOSIT, 0.0_f64);
    for t in v {
        e *= 1.0 + value(t) / DEPOSIT;
        top = top.max(e);
        dd = dd.max(1.0 - e / top);
    }
    (e, dd)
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

struct Ctx<'a> {
    list: Vec<Key>,
    block: Block,
    phases: f64,
    nphases: usize,
    draws: usize,
    seed: u64,
    control: Option<&'a [&'a Trade]>,
}

const CELLS_HEAD: &str = "cell\tset\tside\tpositions\toffered\tlots\tmodel_usd\tmodel_lo\tmodel_hi\treal_usd\treal_lo\treal_hi\tnet_pct\tdiff_usd\tdiff_lo\tdiff_hi\twin_pct\tmean_win_pct\tmean_loss_pct\twin_loss_ratio\tmfe_mean_pct\tmae_mean_pct\tmae_w5_pct\tmae_w1_pct\tmfe_taken_pct\tworst_pos_usd\tworst_day_usd\tdd_usd_mean\tdd_usd_worst\tno_best3coins_usd\tno_best10_usd\tbook_lots_pct\tno_book_lots\tno_book_model_usd\treal_lo_pct\treal_hi_pct\tdd_worst_pct";

/// `win share %, mean win %, mean loss %, mean win / mean loss` of the trades' real results, in % of their own money.
pub fn wins(trades: &[&Trade]) -> [f64; 4] {
    let pct: Vec<f64> = trades.iter().map(|t| t.real / t.notional * 100.0).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / float(v.len());
    let win: Vec<f64> = pct.iter().copied().filter(|&v| v > 0.0).collect();
    let loss: Vec<f64> = pct.iter().copied().filter(|&v| v < 0.0).collect();
    [
        float(win.len()) / float(pct.len()) * 100.0,
        mean(&win),
        mean(&loss),
        mean(&win) / -mean(&loss),
    ]
}

/// One row of `cells.tsv`; every $ a phase (the sum over the phases / their number).
fn row(ctx: &Ctx<'_>, cell: u32, set: &str, side: &str, t: &[&Trade], offered: u32) -> String {
    let p = ctx.phases;
    let sum = |f: &dyn Fn(&Trade) -> f64| t.iter().map(|t| f(t)).sum::<f64>();
    let band = |f: &dyn Fn(&Trade) -> f64| {
        interval(
            &per_block(t, &ctx.list, ctx.block, p, f),
            ctx.draws,
            ctx.seed,
        )
    };
    let model = band(&|t| t.model);
    let real = band(&|t| t.real);
    let n = float(t.len());
    let lots: u32 = t.iter().map(|t| t.lots).sum();
    let unknown: u32 = t.iter().map(|t| t.unknown).sum();
    let diff = ctx.control.map_or_else(
        || "\t\t".to_string(),
        |c| {
            let mine = per_block(t, &ctx.list, ctx.block, p, |t| t.real);
            let theirs = per_block(c, &ctx.list, ctx.block, p, |t| t.real);
            let d: Vec<f64> = mine.iter().zip(&theirs).map(|(a, b)| a - b).collect();
            let (lo, hi) = interval(&d, ctx.draws, ctx.seed);
            format!("{}\t{lo}\t{hi}", d.iter().sum::<f64>())
        },
    );
    let mut mae: Vec<f64> = t
        .iter()
        .map(|t| t.mae_pct)
        .filter(|v| v.is_finite())
        .collect();
    mae.sort_by(f64::total_cmp);
    let mfe: Vec<f64> = t
        .iter()
        .map(|t| t.mfe_pct)
        .filter(|v| v.is_finite())
        .collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / float(v.len());
    let mfe_usd = sum(&|t| t.mfe_usd);
    let mut by_day: BTreeMap<i64, f64> = BTreeMap::new();
    for t in t {
        *by_day.entry(t.day()).or_default() += t.real / p;
    }
    let mut by_phase: BTreeMap<&str, Vec<&Trade>> = BTreeMap::new();
    for t in t {
        by_phase.entry(&t.phase).or_default().push(t);
    }
    let dds: Vec<f64> = by_phase.values().map(|v| drawdown(v)).collect();
    let [win, mean_win, mean_loss, ratio] = wins(t);
    format!(
        "{cell}\t{set}\t{side}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{diff}\t{win}\t{mean_win}\t{mean_loss}\t{ratio}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        n / p,
        f64::from(offered) / p,
        f64::from(lots) / p,
        sum(&|t| t.model) / p,
        model.0,
        model.1,
        sum(&|t| t.real) / p,
        real.0,
        real.1,
        sum(&|t| t.real) / p / DEPOSIT * 100.0,
        mean(&mfe),
        mean(&mae),
        quantile(&mae, 50),
        quantile(&mae, 10),
        sum(&|t| t.real) / mfe_usd * 100.0,
        t.iter().map(|t| t.real).fold(f64::INFINITY, f64::min),
        by_day.values().copied().fold(f64::INFINITY, f64::min),
        // a phase with no trade has a fall of 0
        dds.iter().sum::<f64>() / p,
        dds.iter().copied().fold(0.0, f64::max),
        without_best(t, 3, |t, _| t.coin.clone()) / p,
        without_best(t, 10 * ctx.nphases, |_, i| i.to_string()) / p,
        (1.0 - f64::from(unknown) / f64::from(lots)) * 100.0,
        unknown,
        sum(&|t| t.unknown_model) / p,
        real.0 / DEPOSIT * 100.0,
        real.1 / DEPOSIT * 100.0,
        dds.iter().copied().fold(0.0, f64::max) / DEPOSIT * 100.0,
    )
}

const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];

fn of(t: &[Trade], cell: u32, side: i8) -> Vec<&Trade> {
    t.iter()
        .filter(|t| t.cell == cell && (side == 0 || t.sd == side))
        .collect()
}

/// The three tables: `cells.tsv`, `months.tsv`, `reinvest.tsv`.
pub fn tables(rows: &[Row], orders: Option<&[Order]>, args: &Args) -> Result<[String; 3]> {
    let (positions, first) = trades(rows);
    let (one, offered) = one_order(&first, orders);
    let phases: BTreeSet<&str> = rows.iter().map(|r| r.phase.as_str()).collect();
    let cells: BTreeSet<u32> = rows.iter().map(|r| r.cell).collect();
    if let Some(c) = args.control.filter(|c| !cells.contains(c)) {
        bail!("the control cell {c} is not in the table");
    }
    let list = block_list(&positions, args.block);
    let mut out = [
        format!("{CELLS_HEAD}\n"),
        "cell\tset\tside\tmonth\tpositions\tmodel_usd\treal_usd\twin_pct\tmean_win_pct\tmean_loss_pct\twin_loss_ratio\tnet_pct\n"
            .to_string(),
        "cell\tphase\ttrades\tend_model_usd\tend_real_usd\tdd_real_pct\tend_real_no_best10_usd\n"
            .to_string(),
    ];
    let [cells_tsv, months, reinv] = &mut out;
    for &cell in &cells {
        for (set, t) in [("all", &positions), ("one500", &one)] {
            for (side, sd) in SIDES {
                let mine = of(t, cell, sd);
                let control = args.control.map(|c| of(t, c, sd));
                let ctx = Ctx {
                    list: list.clone(),
                    block: args.block,
                    phases: float(phases.len()),
                    nphases: phases.len(),
                    draws: args.draws,
                    seed: args.seed,
                    control: control.as_deref(),
                };
                let n = if set == "all" {
                    u32::try_from(mine.len()).unwrap_or(u32::MAX)
                } else {
                    offered.get(&cell).copied().unwrap_or(0)
                };
                writeln!(cells_tsv, "{}", row(&ctx, cell, set, side, &mine, n))?;
                let mut by: BTreeMap<String, Vec<&Trade>> = BTreeMap::new();
                for t in &mine {
                    by.entry(t.month()).or_default().push(t);
                }
                let p = float(phases.len());
                for (month, v) in by {
                    let [win, mean_win, mean_loss, ratio] = wins(&v);
                    writeln!(
                        months,
                        "{cell}\t{set}\t{side}\t{month}\t{}\t{}\t{}\t{win}\t{mean_win}\t{mean_loss}\t{ratio}\t{}",
                        float(v.len()) / p,
                        v.iter().map(|t| t.model).sum::<f64>() / p,
                        v.iter().map(|t| t.real).sum::<f64>() / p,
                        v.iter().map(|t| t.real).sum::<f64>() / p / DEPOSIT * 100.0
                    )?;
                }
            }
        }
        for phase in &phases {
            let t: Vec<&Trade> = one
                .iter()
                .filter(|t| t.cell == cell && t.phase == *phase)
                .collect();
            let mut best: Vec<&Trade> = t.clone();
            best.sort_by(|a, b| b.real.total_cmp(&a.real));
            let rest: Vec<&Trade> = best.into_iter().skip(10).collect();
            let (end, dd) = reinvest(&t, |t| t.real);
            writeln!(
                reinv,
                "{cell}\t{phase}\t{}\t{}\t{end}\t{}\t{}",
                t.len(),
                reinvest(&t, |t| t.model).0,
                dd * 100.0,
                reinvest(&rest, |t| t.real).0
            )?;
        }
    }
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
    let rows = read_walk(&args.walk)?;
    let orders = args.orders.as_deref().map(read_orders).transpose()?;
    let [cells, months, reinv] = tables(&rows, orders.as_deref(), args)?;
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let held = if orders.is_some() {
        "a sent order holds the deposit"
    } else {
        "a fill holds the deposit (no order list given)"
    };
    let md = format!(
        "# Book reading of `{}`\n\n$ a phase. Exit price: the real book, the model price for maker exits and unknown books (counted). Blocks: {:?}, {} draws, seed {}. One 500 $ deposit: {held}; % is of 500 $.\n\n## Cells\n\n{}\n## Months (GMT+4)\n\n{}\n## One 500 $ deposit, reinvested, by phase\n\n{}",
        args.walk.display(),
        args.block,
        args.draws,
        args.seed,
        markdown(&cells),
        markdown(&months),
        markdown(&reinv)
    );
    for (name, text) in [
        ("cells.tsv", &cells),
        ("months.tsv", &months),
        ("reinvest.tsv", &reinv),
        ("read.md", &md),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))?;
    }
    println!("book read: {} lots -> {}", rows.len(), args.out.display());
    Ok(())
}
