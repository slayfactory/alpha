//! `book line`: the working line, one rule at a time (PS-1482, `macd-exit/line-check-prereg.md` § 4 - § 6). 13 cells on M, 2 on L, every
//! change against its base: gates first, then the table, MAIN 2, the timer and the map's word per constant. Tables only, no verdict.
//! Owner: «перепроверь спеку заодно» · «таймер мне совсем не нравится» · «просадки нет. почему метрики не написал основные?» · «проверь еще с
//! ебаным шагом цены монеты».
//!
//! A child of `rings` (and so of `followtables` and `risktables`): the lots, the deposit (`grant`), the block band, the ten best and the
//! months are theirs. The real price is the book's (`book walk`); an unknown book is the model less the mean of the worst quarter of the gaps
//! (model minus book) of its volume band. The L cells are read at 5 % and more at the bounce print.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::*;
use crate::wickentry::blow::{max_1s, ref_print};
use crate::wickentry::blowlist::grid_step;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{extend_last_day_to_month, CoinTape, DAY_MS};

/// the account's deposit, $
const DEPOSIT_USD: f64 = 500.0;
/// the two bases, the ids of the stored cells of PS-1476 they repeat
const M_BASE: u32 = 61;
const L_BASE: u32 = 12;
/// the L cells are read at this move at the bounce print, %
const L_RULE_PCT: f64 = 5.0;
/// the blow's window of every cell (`bw` default), ms
const WINDOW_MS: i64 = 1_000;
/// a day's price step over the entry price above this is coarse
const COARSE_STEP: f64 = 0.000_5;
/// «one coin and side inside 10 minutes»
const CHAIN_MS: i64 = 600_000;
/// the minute of the base
const QUIET_MS: i64 = 60_000;
/// above this share of unknown books a cell is read at the model alone
const UNKNOWN_MAX: f64 = 0.05;
/// the delay of an exit of the base, ms
const BASE_ML: i64 = 100;
/// the tape read before a day, ms
const DAY_LEAD_MS: i64 = 7_200_000;
/// volume of the day before, upper edges in $ and names
const BANDS: [(f64, &str); 5] = [
    (5e6, "under 5M"),
    (20e6, "5-20M"),
    (70e6, "20-70M"),
    (850e6, "70-850M"),
    (f64::INFINITY, "over 850M"),
];
const NO_FILE: &str = "no file";
/// the two prices of every table
const VIEWS: [(&str, bool); 2] = [("real", true), ("model", false)];
/// the S cells and their `ml`
const DELAYS: [(&str, i64); 3] = [("S1-ml50", 50), ("S2-ml250", 250), ("S3-ml500", 500)];
const L_CELLS: [&str; 2] = ["L0", "LQ3-bq1000"];
const TIMERS: [&str; 4] = ["Q1-bq15000", "Q2-bq5000", "Q3-bq1000", "LQ3-bq1000"];

pub struct Args {
    pub runs: Vec<PathBuf>,
    /// the stored runs of PS-1476, grid by grid
    pub stored: Vec<PathBuf>,
    /// the runs of the coin the main run leaves out
    pub lyn: Vec<PathBuf>,
    /// `cells-read.tsv`: `cell, name, base, twin`
    pub names: PathBuf,
    pub walk: Vec<PathBuf>,
    pub ticks: PathBuf,
    /// the window of the days of the Sharpe, `yyyy-mm-dd`
    pub first_day: String,
    pub last_day: String,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

/// A cell of the names.
#[derive(Clone, Debug)]
struct Row {
    id: u32,
    name: String,
    /// the cell it is compared with; `None` for a base
    base: Option<u32>,
}

fn read_rows(path: &Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "name", "base"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, name, base] = tsv::fields(&line, &at)?;
        out.push(Row {
            id: tsv::parse(cell)?,
            name: name.into(),
            base: (base != "-").then(|| tsv::parse(base)).transpose()?,
        });
    }
    Ok(out)
}

/// The `Spot` `rings` reads a cell by: the stop is the engine's quarter of the blow, the window 1 s.
fn spot_of(r: &Row) -> Spot {
    Spot {
        id: r.id,
        name: r.name.clone(),
        stop: 'q',
        blow10: if L_CELLS.contains(&r.name.as_str()) {
            40
        } else {
            50
        },
        window: 1_000,
        held: false,
    }
}

/// The lot, whatever its cell: grid, coin, side, the print of its entry.
type Key = (String, String, i8, i64);

fn key(t: &Trade) -> Key {
    (t.phase.clone(), t.coin.clone(), t.sd, t.t_in)
}

/// What the tape says of a lot.
#[derive(Clone, Copy, Debug, Default)]
struct Facts {
    /// the largest move within 1 s up to the bounce print, %
    bounce_pct: Option<f64>,
    /// the day's price step over the entry price
    step: Option<f64>,
    /// the band of the $ volume of the day before
    band: &'static str,
    /// the first print at the stop of the lot
    stop_print: Option<i64>,
}

/// What a sent order says of the lot it filled.
#[derive(Clone, Copy, Debug)]
struct Sent4 {
    t_blow: i64,
    t_bounce: i64,
}

type OrderKey = (u32, String, String, String, i8, i64);

/// The filled orders of the L cells.
fn read_times(runs: &[PathBuf], cells: &HashSet<u32>) -> Result<HashMap<OrderKey, Sent4>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_gone_ms",
                "gone",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_blow, t_bounce, t_gone, gone] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if gone != "filled" || !cells.contains(&cell) {
                continue;
            }
            let k = (
                cell,
                phase.into(),
                job.into(),
                coin.into(),
                tsv::parse(sd)?,
                tsv::parse(t_gone)?,
            );
            let v = Sent4 {
                t_blow: tsv::parse(t_blow)?,
                t_bounce: tsv::parse(t_bounce)?,
            };
            out.insert(k, v);
        }
    }
    Ok(out)
}

/// The price step of a day's prints (`pe8`: price x 1e8), `blowlist`'s grid step and not `tick_of`: a settlement print off the grid makes the
/// common divisor of the day ten times finer. `None` for a day without one.
fn day_step(pe8: &[i64]) -> Option<f64> {
    let step = grid_step(pe8);
    (step > 0).then(|| f64_from_i64(step) / 1e8)
}

/// The step over the entry price; a step over a price that stands on an edge is that edge, not a float beside it.
fn step_over(step: f64, price: f64) -> f64 {
    (step / price * 1e9).round() / 1e9
}

/// The prints of day `d` with the lead before it and the first minutes of the next day: (times, prices).
fn day_tape(tape: &mut CoinTape, d: i64) -> (Vec<i64>, Vec<f64>) {
    let next = (d + 1) * DAY_MS;
    let (day, _) = tape.slice_usd(d * DAY_MS - DAY_LEAD_MS, next, d * DAY_MS);
    let (tail, _) = tape.slice_usd(next, next + DAY_LEAD_MS / 12, i64::MAX);
    let (mut t, mut pe8) = (day.t, day.pe8);
    t.extend(tail.t);
    pe8.extend(tail.pe8);
    let p = pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
    (t, p)
}

/// One lot asked of the tape.
struct Ask {
    k: (u32, Key),
    coin: String,
    sd: i8,
    t_in: i64,
    p_in: f64,
    sent: Option<Sent4>,
    /// the lot's stop, % (only where the print at it is asked)
    stop_pct: Option<f64>,
}

/// The largest move within 1 s from the reference print of the blow to the bounce print, %.
fn bounce_mark(t: &[i64], p: &[f64], s: &Sent4, sd: f64) -> Option<f64> {
    let i = t.partition_point(|&x| x < s.t_blow);
    if t.get(i) != Some(&s.t_blow) {
        return None;
    }
    let jr = ref_print(t, i, WINDOW_MS, &mut 0)?;
    let at = t.partition_point(|&x| x <= s.t_bounce).max(i + 1);
    Some(max_1s(t, p, jr, at, sd) * 100.0)
}

/// The first print from the fill's millisecond on at or beyond the stop, a hair towards the entry: the printed stop holds four decimals, and
/// the stop is awake from the fill itself, so this is never later than the engine's own trigger.
fn stop_print(t: &[i64], p: &[f64], t_in: i64, p_in: f64, sd: f64, stop_pct: f64) -> Option<i64> {
    let level = p_in * (1.0 - sd * stop_pct / 100.0) * (1.0 + sd * 1e-6);
    let from = t.partition_point(|&x| x < t_in);
    t.iter()
        .zip(p)
        .skip(from)
        .find(|(_, &x)| sd * (x - level) <= 0.0)
        .map(|(&tk, _)| tk)
}

fn band_of(usd: Option<f64>) -> &'static str {
    usd.and_then(|v| BANDS.iter().find(|b| v < b.0))
        .map_or(NO_FILE, |b| b.1)
}

/// The facts of every lot asked, a coin's days read once.
fn tape_facts(asks: Vec<Ask>, ticks: &Path, threads: usize) -> HashMap<(u32, Key), Facts> {
    let mut by_coin: BTreeMap<String, Vec<Ask>> = BTreeMap::new();
    for a in asks {
        by_coin.entry(a.coin.clone()).or_default().push(a);
    }
    let coins: Vec<(String, Vec<Ask>)> = by_coin.into_iter().collect();
    par_map(&coins, threads, |(coin, list)| {
        let mut tape = CoinTape::new(ticks, coin);
        let mut list: Vec<&Ask> = list.iter().collect();
        list.sort_by_key(|a| a.t_in);
        let mut day = None;
        let mut loaded = (Vec::new(), Vec::new());
        let mut head = (None, NO_FILE);
        let mut out = Vec::with_capacity(list.len());
        for a in list {
            let d = a.t_in.div_euclid(DAY_MS);
            if day != Some(d) {
                day = Some(d);
                let before = tape.usd((d - 1) * DAY_MS, d * DAY_MS, (d - 1) * DAY_MS);
                let band = band_of(before.1.then_some(before.0));
                let whole = tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
                head = (whole.ok.then(|| day_step(&whole.pe8)).flatten(), band);
                loaded = day_tape(&mut tape, d);
            }
            let (t, p) = (&loaded.0, &loaded.1);
            let sd = f64::from(a.sd);
            out.push((
                a.k.clone(),
                Facts {
                    bounce_pct: a.sent.and_then(|s| bounce_mark(t, p, &s, sd)),
                    step: head.0.map(|step| step_over(step, a.p_in)),
                    band: head.1,
                    stop_print: a
                        .stop_pct
                        .and_then(|r| stop_print(t, p, a.t_in, a.p_in, sd, r)),
                },
            ));
        }
        out
    })
    .into_iter()
    .flatten()
    .collect()
}

/// The mean of the worst quarter of the gaps (model minus book, a fraction) of the walked lots of every volume band, and of all of them.
fn band_gaps(walked: &[(&'static str, f64)]) -> (HashMap<&'static str, f64>, f64) {
    let mut by: HashMap<&'static str, Vec<f64>> = HashMap::new();
    for &(band, gap) in walked {
        by.entry(band).or_default().push(gap);
    }
    let all: Vec<f64> = walked.iter().map(|w| w.1).collect();
    let worst = |v: Vec<f64>| {
        let v = sorted(v);
        let n = v.len().div_ceil(4);
        if n == 0 {
            0.0
        } else {
            mean(v.get(v.len() - n..).unwrap_or(&[]))
        }
    };
    (
        by.into_iter().map(|(b, v)| (b, worst(v))).collect(),
        worst(all),
    )
}

/// A lot of a cell at both prices.
#[derive(Clone)]
struct Lot2 {
    trade: Trade,
    /// the book's result, else the model less the gap of the band
    real: f64,
    known: bool,
    step: Option<f64>,
}

impl Lot2 {
    fn at(&self, real: bool) -> Trade {
        let mut t = self.trade.clone();
        if real {
            t.net = self.real;
            t.unknown = !self.known;
        }
        t
    }
}

/// The trades of a cell, at one price, of one side, that the deposit took and that closed.
fn held(lots: &[Lot2], sd: i8, real: bool) -> Vec<(Trade, Option<f64>)> {
    let ts: Vec<Trade> = lots.iter().map(|l| l.at(real)).collect();
    lots.iter()
        .zip(ts)
        .filter(|(_, t)| (sd == 0 || t.sd == sd) && t.taken && t.closed())
        .map(|(l, t)| (t, l.step))
        .collect()
}

/// The mean over the spread of the daily returns, x sqrt 365; NaN without a spread.
fn sharpe(returns: &[f64]) -> f64 {
    let n = float(returns.len());
    let avg = returns.iter().sum::<f64>() / n;
    let var = returns.iter().map(|r| (r - avg) * (r - avg)).sum::<f64>() / (n - 1.0);
    avg / var.sqrt() * 365.0_f64.sqrt()
}

/// GMT+4 day of a time.
fn day4(t: i64) -> i64 {
    (t + GMT4_MS).div_euclid(DAY_MS)
}

/// Returns of the deposit by GMT+4 day of the exit, the days without a trade inside `days` included.
fn daily_returns(booked: &[(i64, f64)], days: (i64, i64)) -> Vec<f64> {
    let mut by: BTreeMap<i64, f64> = (days.0..=days.1).map(|d| (d, 0.0)).collect();
    for &(t_out, usd) in booked {
        *by.entry(day4(t_out)).or_default() += usd / DEPOSIT_USD;
    }
    by.into_values().collect()
}

/// (the worst $ of one coin and side inside `CHAIN_MS` of one grid, its lots).
fn worst_chain(t: &[&Trade]) -> (f64, usize) {
    let mut by: BTreeMap<(&str, &str, i8), Vec<&Trade>> = BTreeMap::new();
    for &x in t {
        by.entry((&x.phase, &x.coin, x.sd)).or_default().push(x);
    }
    let mut worst = (0.0_f64, 0);
    for mut v in by.into_values() {
        v.sort_by_key(|t| t.t_in);
        for (i, first) in v.iter().enumerate() {
            let chain: Vec<&&Trade> = v
                .iter()
                .skip(i)
                .take_while(|x| x.t_in - first.t_in <= CHAIN_MS)
                .collect();
            let usd: f64 = chain.iter().map(|x| x.usd(Price::Model)).sum();
            if usd < worst.0 {
                worst = (usd, chain.len());
            }
        }
    }
    worst
}

/// Beside every column of $ its % of the deposit; a `-` keeps its column, so that every row holds the header's columns.
fn percent(lines: &mut [Line]) {
    for l in lines {
        let mut out = Line::new();
        for (name, v) in std::mem::take(l) {
            let pct = name.contains("usd").then(|| {
                v.parse::<f64>()
                    .map_or(f64::NAN, |x| x / DEPOSIT_USD * 100.0)
            });
            let beside = pct.map(|x| (format!("{name}_pct"), x));
            out.push((name, v));
            if let Some((name, x)) = beside {
                num(&mut out, name, x);
            }
        }
        *l = out;
    }
}

struct Book<'a> {
    ctx: Ctx,
    rows: &'a [Row],
    lots: BTreeMap<u32, Vec<Lot2>>,
    days: (i64, i64),
}

/// The word of § 6 for a constant from the band of its difference and the base's $.
fn word(lo: f64, hi: f64, base_usd: f64) -> &'static str {
    let half = base_usd.abs() / 2.0;
    if hi < 0.0 {
        "стоит на ней"
    } else if lo >= -half && hi <= half {
        "не стоит"
    } else {
        "не видно"
    }
}

impl Book<'_> {
    fn of(&self, id: u32) -> &[Lot2] {
        self.lots.get(&id).map_or(&[], Vec::as_slice)
    }

    fn id(&self, name: &str) -> Option<u32> {
        self.rows.iter().find(|r| r.name == name).map(|r| r.id)
    }

    fn blocks(&self, t: &[(Trade, Option<f64>)]) -> Vec<f64> {
        self.ctx
            .by_block(t.iter().map(|(t, _)| (t.t_in, t.usd(Price::Model))))
    }

    /// $ = sum of the grids / their number.
    fn usd(&self, t: &[(Trade, Option<f64>)]) -> f64 {
        t.iter().map(|x| x.0.usd(Price::Model)).sum::<f64>() / self.ctx.grids
    }

    /// The band of `a` - `b`: (difference, lo, hi, 2.8 SE).
    fn diff(&self, a: &[(Trade, Option<f64>)], b: &[(Trade, Option<f64>)]) -> (f64, f64, f64, f64) {
        let v: Vec<f64> = self
            .blocks(a)
            .iter()
            .zip(self.blocks(b))
            .map(|(x, y)| x - y)
            .collect();
        let (lo, hi, se) = self.ctx.band(&v);
        (self.usd(a) - self.usd(b), lo, hi, 2.8 * se)
    }

    /// The row of one (cell, side, price).
    fn row(&self, r: &Row, side: (&str, i8), view: (&str, bool)) -> Line {
        let t = held(self.of(r.id), side.1, view.1);
        let all: Vec<&Trade> = t.iter().map(|x| &x.0).collect();
        let usd = self.usd(&t);
        let (lo, hi, _) = self.ctx.band(&self.blocks(&t));
        let mut l = Line::new();
        put(&mut l, "cell", &r.name);
        put(&mut l, "side", side.0);
        put(&mut l, "price", view.0);
        num(&mut l, "usd", usd);
        num(&mut l, "usd_lo", lo);
        num(&mut l, "usd_hi", hi);
        let (diff, dlo, dhi, se28, w) = match r.base {
            Some(b) => {
                let base = held(self.of(b), side.1, view.1);
                let (d, lo, hi, se28) = self.diff(&t, &base);
                (d, lo, hi, se28, word(lo, hi, self.usd(&base)))
            }
            None => (f64::NAN, f64::NAN, f64::NAN, f64::NAN, "base"),
        };
        num(&mut l, "se28_usd", se28);
        num(&mut l, "diff_usd", diff);
        num(&mut l, "diff_lo_usd", dlo);
        num(&mut l, "diff_hi_usd", dhi);
        put(&mut l, "word", w);
        num(&mut l, "trades", self.ctx.per_grid(all.len()));
        let u: Vec<f64> = all.iter().map(|t| t.usd(Price::Model)).collect();
        let wins: Vec<f64> = u.iter().copied().filter(|&x| x > 0.0).collect();
        let losses: Vec<f64> = u.iter().copied().filter(|&x| x <= 0.0).collect();
        num(
            &mut l,
            "win_pct",
            float(wins.len()) / float(u.len()) * 100.0,
        );
        num(&mut l, "mean_win_usd", mean(&wins));
        num(&mut l, "mean_loss_usd", mean(&losses));
        num(&mut l, "win_loss", mean(&wins) / -mean(&losses));
        num(
            &mut l,
            "profit_factor",
            wins.iter().sum::<f64>() / -losses.iter().sum::<f64>(),
        );
        let (mut falls, mut sharpes) = (Vec::new(), Vec::new());
        for v in by_grid(&all).into_values() {
            let mut booked: Vec<(i64, f64)> =
                v.iter().map(|t| (t.t_out, t.usd(Price::Model))).collect();
            sharpes.push(sharpe(&daily_returns(&booked, self.days)));
            falls.push(drawdown_of(&mut booked).0);
        }
        num(&mut l, "drawdown_usd", mean(&falls));
        num(
            &mut l,
            "drawdown_worst_grid_usd",
            falls.iter().copied().fold(f64::NAN, f64::max),
        );
        num(&mut l, "sharpe", mean(&sharpes));
        num(
            &mut l,
            "worst_usd",
            u.iter().copied().fold(f64::NAN, f64::min),
        );
        let q = |f: fn(&Trade) -> f64| quantile(&sorted(all.iter().map(|&t| f(t)).collect()), 500);
        num(&mut l, "mfe_pct_median", q(|t| t.mfe * 100.0));
        num(&mut l, "mae_pct_median", q(|t| t.mae * 100.0));
        num(
            &mut l,
            "no_best10_usd",
            usd - best_of(&all, Price::Model).0 / self.ctx.grids,
        );
        let fine: Vec<(Trade, Option<f64>)> = t
            .iter()
            .filter(|x| x.1.is_none_or(|s| s <= COARSE_STEP))
            .cloned()
            .collect();
        num(
            &mut l,
            "coarse_trades",
            self.ctx.per_grid(t.len() - fine.len()),
        );
        num(&mut l, "no_coarse_usd", self.usd(&fine));
        let chain = worst_chain(&all);
        num(&mut l, "chain_usd", chain.0);
        put(&mut l, "chain_lots", chain.1);
        l
    }

    fn table(&self) -> Vec<Line> {
        let mut out = Vec::new();
        for r in self.rows {
            for side in SIDES {
                for view in VIEWS {
                    out.push(self.row(r, side, view));
                }
            }
        }
        out
    }

    /// $ by GMT+4 month of the exit, all / long / short, at both prices.
    fn months(&self) -> Vec<Line> {
        let mut out = Vec::new();
        for r in self.rows {
            for side in SIDES {
                for view in VIEWS {
                    let t = held(self.of(r.id), side.1, view.1);
                    let mut by: BTreeMap<u32, (usize, f64)> = BTreeMap::new();
                    for (t, _) in &t {
                        let m = by.entry(month_of(t.t_out)).or_default();
                        m.0 += 1;
                        m.1 += t.usd(Price::Model) / self.ctx.grids;
                    }
                    for (month, (n, usd)) in by {
                        let mut l = Line::new();
                        put(&mut l, "cell", &r.name);
                        put(&mut l, "side", side.0);
                        put(&mut l, "price", view.0);
                        put(&mut l, "month", month_name(month));
                        num(&mut l, "trades", self.ctx.per_grid(n));
                        num(&mut l, "usd", usd);
                        out.push(l);
                    }
                }
            }
        }
        out
    }

    /// MAIN 2: the lots of an S cell and its base that leave the same way (by the MACD, or by the stop) in both, never one sum.
    fn main2(&self) -> Vec<Line> {
        let mut out = Vec::new();
        for (name, _) in DELAYS {
            let (Some(s), Some(b)) = (self.id(name), self.id("M0")) else {
                continue;
            };
            for side in SIDES {
                for view in VIEWS {
                    let cell = held(self.of(s), side.1, view.1);
                    let base = held(self.of(b), side.1, view.1);
                    let how: HashMap<Key, u8> = base.iter().map(|x| (key(&x.0), x.0.how)).collect();
                    for (leaves, want) in [("macd", HOW_MACD_LINE), ("stop", [HOW_STOP; 2])] {
                        let both = |x: &(Trade, Option<f64>), other: &HashMap<Key, u8>| {
                            want.contains(&x.0.how)
                                && other.get(&key(&x.0)).is_some_and(|h| want.contains(h))
                        };
                        let a: Vec<(Trade, Option<f64>)> =
                            cell.iter().filter(|x| both(x, &how)).cloned().collect();
                        let taken: HashMap<Key, u8> =
                            a.iter().map(|x| (key(&x.0), x.0.how)).collect();
                        let bb: Vec<(Trade, Option<f64>)> =
                            base.iter().filter(|x| both(x, &taken)).cloned().collect();
                        let (d, lo, hi, se28) = self.diff(&a, &bb);
                        let mut l = Line::new();
                        put(&mut l, "cell", name);
                        put(&mut l, "side", side.0);
                        put(&mut l, "price", view.0);
                        put(&mut l, "leaves_in_both", leaves);
                        num(&mut l, "trades", self.ctx.per_grid(a.len()));
                        num(&mut l, "base_usd", self.usd(&bb));
                        num(&mut l, "cell_usd", self.usd(&a));
                        num(&mut l, "se28_usd", se28);
                        num(&mut l, "diff_usd", d);
                        num(&mut l, "diff_lo_usd", lo);
                        num(&mut l, "diff_hi_usd", hi);
                        let w = if leaves == "macd" && hi < 0.0 {
                            "поздний выход стоит"
                        } else if leaves == "macd" {
                            "не видно"
                        } else {
                            "-"
                        };
                        put(&mut l, "word", w);
                        out.push(l);
                    }
                }
            }
        }
        out
    }

    /// The timer: the fills a shorter quiet adds and loses, split by what stood before them.
    fn timer(&self) -> Vec<Line> {
        let mut out = Vec::new();
        for name in TIMERS {
            let Some(r) = self.rows.iter().find(|r| r.name == name) else {
                continue;
            };
            let Some(base) = r.base else { continue };
            for view in VIEWS {
                for side in SIDES {
                    let cell = held(self.of(r.id), side.1, view.1);
                    let old = held(self.of(base), side.1, view.1);
                    let old_keys: HashSet<Key> = old.iter().map(|x| key(&x.0)).collect();
                    let new_keys: HashSet<Key> = cell.iter().map(|x| key(&x.0)).collect();
                    let mut by: BTreeMap<&str, Vec<&Trade>> = BTreeMap::new();
                    for (t, _) in cell.iter().filter(|x| !old_keys.contains(&key(&x.0))) {
                        by.entry(before(self.of(r.id), t)).or_default().push(t);
                    }
                    for (t, _) in old.iter().filter(|x| !new_keys.contains(&key(&x.0))) {
                        by.entry("lost").or_default().push(t);
                    }
                    for (class, v) in by {
                        let mut l = Line::new();
                        put(&mut l, "cell", name);
                        put(&mut l, "side", side.0);
                        put(&mut l, "price", view.0);
                        put(&mut l, "fills", class);
                        num(&mut l, "trades", self.ctx.per_grid(v.len()));
                        num(
                            &mut l,
                            "usd",
                            v.iter().map(|t| t.usd(Price::Model)).sum::<f64>() / self.ctx.grids,
                        );
                        out.push(l);
                    }
                }
            }
        }
        out
    }
}

/// The exit codes of a MACD leave (`b`: break in minus, break in plus).
const HOW_MACD_LINE: [u8; 2] = [36, 30];

/// What the last lot of the coin and side left before this one, within the minute of the base.
fn before(all: &[Lot2], t: &Trade) -> &'static str {
    let last = all
        .iter()
        .map(|l| &l.trade)
        .filter(|x| {
            x.phase == t.phase
                && x.coin == t.coin
                && x.sd == t.sd
                && x.t_in < t.t_in
                && t.t_in - x.t_in <= QUIET_MS
        })
        .max_by_key(|x| x.t_in);
    match last {
        None => "added: no fill before",
        Some(x) if x.t_out > t.t_in => "added: earlier lot still open",
        Some(x) if x.how == HOW_STOP => "added: after our own stop",
        Some(_) => "added: after another exit",
    }
}

/// The raw lots of one cell, to compare with another run of it: (grid, coin, side, times, prices and $ to the bit).
type Raw = (String, String, i8, i64, u64, i64, u64, u64);

fn raw_lots(dirs: &[PathBuf], cell: u32) -> Result<Vec<Raw>> {
    let mut out = Vec::new();
    for dir in dirs {
        for l in read_fills(&[dir.join("fills.tsv")], &[])? {
            if l.cell == cell {
                out.push((
                    l.phase,
                    l.coin,
                    l.sd,
                    l.t_in,
                    l.p_in.to_bits(),
                    l.t_out,
                    l.p_out.to_bits(),
                    l.net_usd.to_bits(),
                ));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Gate (d) on one S cell against the base.
#[derive(Debug, Default, PartialEq)]
struct Delay {
    lots: usize,
    entries_differ: usize,
    /// an exit that moved against its `ml`
    wrong_way: usize,
    stops_checked: usize,
    /// a stop sold before its print at the stop + `ml`
    early: usize,
    unmoved: usize,
}

fn delay_gate(cell: &[Trade], base: &[Trade], ml: i64, stop_print: &HashMap<Key, i64>) -> Delay {
    let by: HashMap<Key, &Trade> = base.iter().map(|t| (key(t), t)).collect();
    let mut d = Delay {
        lots: cell.len(),
        entries_differ: cell.len().abs_diff(base.len()),
        ..Delay::default()
    };
    for t in cell {
        let Some(b) = by.get(&key(t)) else {
            d.entries_differ += 1;
            continue;
        };
        if t.p_in.to_bits() != b.p_in.to_bits() || (t.size - b.size).abs() > 1e-6 * b.size.abs() {
            d.entries_differ += 1;
        }
        d.unmoved += usize::from(t.t_out == b.t_out);
        let wrong = if ml > BASE_ML {
            t.t_out < b.t_out
        } else {
            t.t_out > b.t_out
        };
        d.wrong_way += usize::from(wrong);
        if t.how == HOW_STOP {
            if let Some(&at) = stop_print.get(&key(t)) {
                d.stops_checked += 1;
                d.early += usize::from(t.t_out < at + ml);
            }
        }
    }
    d
}

fn gate_row(gate: &str, cell: &str, value: impl std::fmt::Display, pass: bool) -> Line {
    let mut l = Line::new();
    put(&mut l, "gate", gate);
    put(&mut l, "cell", cell);
    put(&mut l, "value", value);
    put(&mut l, "pass", if pass { "yes" } else { "NO" });
    l
}

/// The lots of the coin the run leaves out, model price, no deposit; an L cell is read at 5 % and more at the bounce print, as in the tables.
fn lyn_lines(dirs: &[PathBuf], rows: &[Row], ticks: &Path, threads: usize) -> Result<Vec<Line>> {
    let mut lots = Vec::new();
    for dir in dirs {
        lots.extend(read_fills(&[dir.join("fills.tsv")], &[])?);
    }
    let l_ids: HashSet<u32> = rows
        .iter()
        .filter(|r| L_CELLS.contains(&r.name.as_str()))
        .map(|r| r.id)
        .collect();
    let sent = read_times(dirs, &l_ids)?;
    let lot_key = |l: &Lot| (l.cell, (l.phase.clone(), l.coin.clone(), l.sd, l.t_in));
    let asks = lots
        .iter()
        .filter(|l| l_ids.contains(&l.cell))
        .map(|l| {
            let order = (
                l.cell,
                l.phase.clone(),
                l.job.clone(),
                l.coin.clone(),
                l.sd,
                l.t_in,
            );
            Ask {
                k: lot_key(l),
                coin: l.coin.clone(),
                sd: l.sd,
                t_in: l.t_in,
                p_in: l.p_in,
                sent: sent.get(&order).copied(),
                stop_pct: None,
            }
        })
        .collect();
    let facts = tape_facts(asks, ticks, threads);
    let mut traded = Vec::new();
    for l in lots {
        if l_ids.contains(&l.cell) {
            let mark = facts.get(&lot_key(&l)).and_then(|x| x.bounce_pct);
            let mark = mark.with_context(|| format!("no bounce mark: {} at {}", l.coin, l.t_in))?;
            if mark < L_RULE_PCT {
                continue;
            }
        }
        traded.push(l);
    }
    let grids = float(dirs.len());
    let mut out = Vec::new();
    for r in rows {
        for side in SIDES {
            let of: Vec<f64> = traded
                .iter()
                .filter(|l| l.cell == r.id && (side.1 == 0 || l.sd == side.1))
                .map(|l| l.net_usd)
                .collect();
            let mut line = Line::new();
            put(&mut line, "cell", &r.name);
            put(&mut line, "side", side.0);
            put(&mut line, "price", "model");
            num(&mut line, "trades", float(of.len()) / grids);
            num(&mut line, "usd", of.iter().sum::<f64>() / grids);
            out.push(line);
        }
    }
    Ok(out)
}

fn day_of(date: &str) -> Result<i64> {
    let d = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").context("yyyy-mm-dd")?;
    let start = d.and_hms_opt(0, 0, 0).context("midnight")?.and_utc();
    Ok(start.timestamp_millis().div_euclid(DAY_MS))
}

fn write(out: &Path, name: &str, lines: &mut [Line]) -> Result<()> {
    percent(lines);
    let p = out.join(name);
    std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))
}

pub fn run(args: &Args) -> Result<()> {
    ensure!(!args.runs.is_empty(), "no run directory");
    ensure!(
        args.stored.len() == args.runs.len(),
        "one stored run a run directory"
    );
    let rows = read_rows(&args.names)?;
    let days = (day_of(&args.first_day)?, day_of(&args.last_day)?);
    extend_last_day_to_month((days.1 + 1) * DAY_MS);
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;

    // gate (a) and (b) before any $
    let mut gates = Vec::new();
    for (id, name) in [(M_BASE, "M0"), (L_BASE, "L0")] {
        let (new, old) = (raw_lots(&args.runs, id)?, raw_lots(&args.stored, id)?);
        let same = new == old && !new.is_empty();
        gates.push(gate_row(
            "a equals the stored row, lots",
            name,
            format!("{} / {}", new.len(), old.len()),
            same,
        ));
    }
    for dir in &args.runs {
        let seen: HashSet<u32> = read_fills(&[dir.join("fills.tsv")], &[])?
            .iter()
            .map(|l| l.cell)
            .collect();
        let all = rows.iter().all(|r| seen.contains(&r.id));
        gates.push(gate_row(
            "b cells with fills in the grid",
            &dir.display().to_string(),
            seen.len(),
            all && dir.join("run.json").exists(),
        ));
    }

    let spots: Vec<Spot> = rows.iter().map(spot_of).collect();
    let loader = super::Args {
        runs: args.runs.clone(),
        names: args.names.clone(),
        walk: args.walk.clone(),
        gap: 0.0,
        gap_slow: 0.0,
        out: args.out.clone(),
        draws: args.draws,
        seed: args.seed,
        threads: args.threads,
    };
    let mut data = load(&loader, &spots)?;

    // the tape of every lot
    let l_ids: HashSet<u32> = rows
        .iter()
        .filter(|r| L_CELLS.contains(&r.name.as_str()))
        .map(|r| r.id)
        .collect();
    let sent = read_times(&args.runs, &l_ids)?;
    let delay_ids: HashSet<u32> = rows
        .iter()
        .filter(|r| DELAYS.iter().any(|d| d.0 == r.name))
        .map(|r| r.id)
        .collect();
    let mut stops: Stops = HashMap::new();
    for dir in &args.runs {
        stops.extend(read_stops(&dir.join("rr-lots.tsv"))?);
    }
    let mut asks = Vec::new();
    for (&id, fills) in &data.fills {
        for f in fills {
            let t = &f.trade;
            let order = (
                id,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.sd,
                t.t_in,
            );
            let stop = (
                id,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.pos.clone(),
                t.sd,
                t.t_in,
            );
            asks.push(Ask {
                k: (id, key(t)),
                coin: t.coin.clone(),
                sd: t.sd,
                t_in: t.t_in,
                p_in: t.p_in,
                sent: sent.get(&order).copied(),
                stop_pct: (delay_ids.contains(&id) && t.how == HOW_STOP)
                    .then(|| stops.get(&stop).copied())
                    .flatten(),
            });
        }
    }
    let facts = tape_facts(asks, &args.ticks, args.threads);

    // the 5 % reading of the L cells: a blow under it is not traded, and the deposit is granted anew
    let mut no_mark = 0usize;
    let mut under = 0usize;
    for (&id, fills) in &mut data.fills {
        if !l_ids.contains(&id) {
            continue;
        }
        fills.retain(|f| {
            let t = &f.trade;
            let mark = facts.get(&(id, key(t))).and_then(|x| x.bounce_pct);
            no_mark += usize::from(mark.is_none());
            let keep = mark.unwrap_or(f.max1s) >= L_RULE_PCT;
            under += usize::from(!keep);
            keep
        });
        deposit(fills);
    }
    gates.push(gate_row(
        "L lots without the bounce mark (order's mark used)",
        "L",
        no_mark,
        no_mark == 0,
    ));
    gates.push(gate_row(
        "L lots under 5 % at the bounce print, dropped",
        "L",
        under,
        true,
    ));

    // gaps of the walked lots, a lot once
    let mut seen = HashSet::new();
    let mut walked = Vec::new();
    for (&id, fills) in &data.fills {
        for f in fills {
            let t = &f.trade;
            let band = facts.get(&(id, key(t))).map_or(NO_FILE, |x| x.band);
            if let Some(w) = f.walk {
                if seen.insert((key(t), t.t_out)) {
                    walked.push((band, t.net - w));
                }
            }
        }
    }
    let (gaps, all_gap) = band_gaps(&walked);
    let mut lots: BTreeMap<u32, Vec<Lot2>> = BTreeMap::new();
    for (&id, fills) in &data.fills {
        let list: Vec<Lot2> = fills
            .iter()
            .map(|f| {
                let x = facts.get(&(id, key(&f.trade))).copied().unwrap_or_default();
                let gap = gaps.get(x.band).copied().unwrap_or(all_gap);
                Lot2 {
                    trade: f.trade.clone(),
                    real: f.walk.unwrap_or(f.trade.net - gap),
                    known: f.walk.is_some(),
                    step: x.step,
                }
            })
            .collect();
        lots.insert(id, list);
    }
    for r in &rows {
        let l = lots.get(&r.id).map_or(&[][..], Vec::as_slice);
        let unknown = float(l.iter().filter(|x| !x.known).count()) / float(l.len());
        gates.push(gate_row(
            "c unknown books of the exits, share",
            &r.name,
            format!("{unknown:.4}"),
            unknown <= UNKNOWN_MAX,
        ));
    }

    // gate (d)
    let base_trades: Vec<Trade> = lots
        .get(&M_BASE)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .map(|l| l.trade.clone())
        .collect();
    for (name, ml) in DELAYS {
        let Some(id) = rows.iter().find(|r| r.name == name).map(|r| r.id) else {
            continue;
        };
        let cell: Vec<Trade> = lots
            .get(&id)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|l| l.trade.clone())
            .collect();
        let prints: HashMap<Key, i64> = cell
            .iter()
            .filter_map(|t| {
                let at = facts.get(&(id, key(t)))?.stop_print?;
                Some((key(t), at))
            })
            .collect();
        let d = delay_gate(&cell, &base_trades, ml, &prints);
        for (what, v, pass) in [
            ("d entries differ", d.entries_differ, d.entries_differ == 0),
            ("d exits moved against ml", d.wrong_way, d.wrong_way == 0),
            ("d stops sold before the print + ml", d.early, d.early == 0),
        ] {
            gates.push(gate_row(what, name, format!("{v} of {}", d.lots), pass));
        }
        gates.push(gate_row(
            "d stops with a print at the stop",
            name,
            d.stops_checked,
            true,
        ));
        gates.push(gate_row(
            "d share of exits that did not move",
            name,
            format!("{:.4}", float(d.unmoved) / float(d.lots)),
            true,
        ));
    }
    write(&args.out, "gates.tsv", &mut gates)?;
    let failed: BTreeSet<&str> = gates
        .iter()
        .filter(|l| l.iter().any(|c| c.0 == "pass" && c.1 == "NO"))
        .filter_map(|l| l.first())
        .map(|c| c.1.as_str())
        .collect();
    // (a), (b) and (d) stop the reading; (c) and the missing marks are printed beside
    let stop: Vec<&&str> = failed
        .iter()
        .filter(|g| g.starts_with('a') || g.starts_with('b') || g.starts_with('d'))
        .collect();
    ensure!(stop.is_empty(), "gates failed, see gates.tsv: {stop:?}");

    let blocks: BTreeSet<i64> = lots
        .values()
        .flatten()
        .map(|l| block_of(l.trade.t_in))
        .collect();
    let first = blocks.first().copied().unwrap_or(0);
    let last = blocks.last().copied().unwrap_or(0);
    let book = Book {
        ctx: Ctx {
            grids: float(data.grids),
            first,
            blocks: usize::try_from(last - first + 1).unwrap_or(0),
            draws: args.draws,
            seed: args.seed,
        },
        rows: &rows,
        lots,
        days,
    };
    write(&args.out, "table.tsv", &mut book.table())?;
    write(&args.out, "months.tsv", &mut book.months())?;
    write(&args.out, "main2.tsv", &mut book.main2())?;
    write(&args.out, "timer.tsv", &mut book.timer())?;
    if !args.lyn.is_empty() {
        let mut lyn = lyn_lines(&args.lyn, &rows, &args.ticks, args.threads)?;
        write(&args.out, "lyn.tsv", &mut lyn)?;
    }
    println!(
        "book line: {} cells, {} grids, {} walked lots for the gaps, gap of all {:.6}; -> {}",
        rows.len(),
        data.grids,
        walked.len(),
        all_gap,
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;
