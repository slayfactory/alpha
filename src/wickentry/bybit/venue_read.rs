//! TK-1125, H-511 / PS-1519, stage 1: R and $ of November's Bybit lots at the price of Bybit's own book (`prices.tsv`), the rows the page names,
//! and Bybit beside Binance. Run only after the prices are pushed.
//!
//! A lot: net = the move of our side from the fill to the exit's price less the fees (maker 0.014 % in, taker 0.035 % out); $ = size x net; R = $ / 5.
//! The door is read on the mean R a lot of the fine step over ALL its filled lots of the four grids; the lots one 500 $ deposit a grid takes are
//! beside, and every $ row is that deposit's. Band: 3-day blocks from 1 November, 4 000 draws, seed 1.

use super::blind::{blows, kind, Binance, Holes};
use super::fetch::symbols_of;
use super::venue::{days_of, read_lots, VLot, GRIDS};
use crate::wickentry::book::read::drawdown_of;
use crate::wickentry::otherex::deposit::{grant, Held, DEPOSIT};
use crate::wickentry::otherex::table::{get, text, Table};
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::CoinTape;
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

const FEE: f64 = 0.000_14 + 0.000_35;
const RISK: f64 = 5.0;
const DAY_MS: i64 = 86_400_000;
const GMT4_MS: i64 = 4 * 3_600_000;
/// 1 November 2026 and the days of the month.
const NOV1: i64 = 20_758;
const NOV_DAYS: usize = 30;
const NOV_DAYS_I: i64 = 30;
/// 12 November 2026 08:20 UTC: Bybit moved next to Binance.
const MOVED_MS: i64 = (NOV1 + 11) * DAY_MS + (8 * 3_600 + 20 * 60) * 1_000;
const NEAR_MS: i64 = 60_000;
const QUICK_MS: i64 = 4;
const DRAWS: usize = 4_000;
const SEED: u64 = 1;

#[derive(clap::Args, Debug)]
pub struct ReadArgs {
    #[arg(long)]
    pub lots: PathBuf,
    #[arg(long)]
    pub prices: PathBuf,
    /// Binance's base run of the same rule: `run-db/`, `flight-run-db/all-deposit-lots.tsv`, `ctx-db/<month>/ticks.tsv`
    #[arg(long)]
    pub binance: PathBuf,
    #[arg(long)]
    pub symbols: PathBuf,
    /// Bybit's `levels.tsv`, `days.tsv`, `minutes.tsv` (one directory)
    #[arg(long)]
    pub levels: PathBuf,
    #[arg(long)]
    pub days: PathBuf,
    #[arg(long)]
    pub binance_root: PathBuf,
    #[arg(long)]
    pub binance_days: PathBuf,
    /// Bybit's tick store (the $ traded within 4 ms of a fill)
    #[arg(long)]
    pub tape: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

/// A lot's key in `prices.tsv`: phase, job, coin, pos, lot, `t_in`.
type Key = (String, String, String, String, String, i64);
/// A cut of the rows.
type Keep<'a> = Box<dyn Fn(&Row) -> bool + 'a>;
/// One of the other prices of an exit.
type Of = fn(&Px) -> Option<f64>;

/// The exit's prices of one lot.
#[derive(Clone, Copy, Debug)]
struct Px {
    book: f64,
    last: Option<f64>,
    first: Option<f64>,
    print: Option<f64>,
}

/// One lot as the rows see it.
#[derive(Clone, Debug)]
struct Row {
    grid: u32,
    coin: String,
    job: String,
    pos: String,
    lot: String,
    sd: i8,
    t_in: i64,
    t_out: i64,
    fine: bool,
    size: f64,
    usd: f64,
    mfe: f64,
    mae: f64,
}

impl Row {
    fn r(&self) -> f64 {
        self.usd / RISK
    }
}

fn net(sd: i8, p_in: f64, px: f64) -> f64 {
    f64::from(sd) * (px / p_in - 1.0) - FEE
}

fn grid_of(phase: &str) -> Result<u32> {
    phase.parse().context("phase")
}

fn row_of(l: &VLot, px: f64, size: f64) -> Result<Row> {
    Ok(Row {
        grid: grid_of(&l.phase)?,
        coin: l.coin.clone(),
        job: l.job.clone(),
        pos: l.pos.clone(),
        lot: l.lot.clone(),
        sd: l.sd,
        t_in: l.t_in,
        t_out: l.t_out,
        fine: l.fine,
        size,
        usd: size * net(l.sd, l.p_in, px),
        mfe: l.mfe,
        mae: l.mae,
    })
}

/// The lots one 500 $ deposit a grid takes of those `keep` offers.
fn taken<'a>(rows: &'a [Row], keep: &dyn Fn(&Row) -> bool) -> Vec<&'a Row> {
    let held: Vec<Held> = rows
        .iter()
        .map(|l| Held {
            grid: l.grid,
            t_in: l.t_in,
            coin: l.coin.clone(),
            job: l.job.clone(),
            pos: l.pos.clone(),
            t_out: l.t_out,
            size: l.size,
        })
        .collect();
    let took = grant(&held, |i| rows.get(i).is_some_and(keep));
    rows.iter().zip(took).filter(|x| x.1).map(|x| x.0).collect()
}

fn block(t: i64) -> usize {
    usize::try_from((t.div_euclid(DAY_MS) - NOV1) / 3).unwrap_or(0)
}

/// (mean, 2.5 %, 97.5 %) of the R a lot over draws of the 3-day blocks.
fn band(set: &[&Row]) -> (f64, f64, f64) {
    let blocks = NOV_DAYS.div_ceil(3);
    let mut by = vec![(0.0f64, 0.0f64); blocks];
    for x in set {
        if let Some(b) = by.get_mut(block(x.t_in).min(blocks - 1)) {
            b.0 += x.r();
            b.1 += 1.0;
        }
    }
    let mean = |sum: f64, n: f64| if n > 0.0 { sum / n } else { f64::NAN };
    let all = by.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    let mut rng = Rng(SEED);
    let mut v: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let d = (0..blocks).fold((0.0, 0.0), |a, _| {
                let b = by.get(rng.below(blocks)).copied().unwrap_or_default();
                (a.0 + b.0, a.1 + b.1)
            });
            mean(d.0, d.1)
        })
        .filter(|x| x.is_finite())
        .collect();
    v.sort_by(f64::total_cmp);
    (mean(all.0, all.1), quantile(&v, 0.025), quantile(&v, 0.975))
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else {
        return f64::NAN;
    };
    let at = q * f64_from_usize(last);
    let lo = usize_from_f64(at.floor());
    let a = sorted.get(lo).copied().unwrap_or(f64::NAN);
    let b = sorted.get((lo + 1).min(last)).copied().unwrap_or(a);
    a + (b - a) * (at - f64_from_usize(lo))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    quantile(&v, 0.5)
}

/// The $ of each November day (GMT+4 of the exit), one grid; an exit past the month lands on its last day.
fn daily(set: &[&Row]) -> Vec<f64> {
    let mut out = vec![0.0; NOV_DAYS];
    for x in set {
        let d = (x.t_out + GMT4_MS).div_euclid(DAY_MS) - NOV1;
        let d = usize::try_from(d).unwrap_or(0).min(NOV_DAYS - 1);
        if let Some(v) = out.get_mut(d) {
            *v += x.usd;
        }
    }
    out
}

fn sharpe(days: &[f64]) -> f64 {
    let n = f64_from_usize(days.len());
    let m = days.iter().sum::<f64>() / n;
    let var = days.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0);
    m / var.sqrt() * 365f64.sqrt()
}

fn mean_of(v: &[f64]) -> f64 {
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().sum::<f64>() / f64_from_usize(v.len())
    }
}

/// Mean over the grids of (drawdown $, Sharpe, worst day $) of a $ series.
fn path(grids: &BTreeMap<u32, Vec<&Row>>) -> (f64, f64, f64) {
    let (mut dd, mut sh, mut worst) = (Vec::new(), Vec::new(), Vec::new());
    for of in grids.values() {
        let mut exits: Vec<(i64, f64)> = of.iter().map(|x| (x.t_out, x.usd)).collect();
        dd.push(drawdown_of(&mut exits).0);
        let d = daily(of);
        sh.push(sharpe(&d));
        worst.push(d.iter().copied().fold(0.0, f64::min));
    }
    (mean_of(&dd), mean_of(&sh), mean_of(&worst))
}

fn by_grid<'a>(set: &[&'a Row]) -> BTreeMap<u32, Vec<&'a Row>> {
    let mut out: BTreeMap<u32, Vec<&Row>> = BTreeMap::new();
    for &x in set {
        out.entry(x.grid).or_default().push(x);
    }
    out
}

const SET_HEAD: &str = "row\tlots\tmean_r\tr_lo\tr_hi\tusd\tpct_of_500\tdd_usd\tdd_pct\tsharpe\ttrades\twon\twin_over_loss\tprofit_factor\tworst_usd\tmfe_pct_med\tmae_pct_med\tlong_usd\tshort_usd\n";

/// One row: `lots` and `mean_r` over every filled lot of the set, the $ columns over the lots `money` (the deposit's), all per grid.
fn set_row(name: &str, filled: &[&Row], money: &[&Row]) -> String {
    let (r, lo, hi) = band(filled);
    let grids = by_grid(money);
    let (dd, sh, _) = path(&grids);
    let usd = money.iter().map(|x| x.usd).sum::<f64>() / GRIDS;
    let wins: Vec<f64> = money.iter().map(|x| x.usd).filter(|&u| u > 0.0).collect();
    let losses: Vec<f64> = money.iter().map(|x| x.usd).filter(|&u| u <= 0.0).collect();
    let side = |sd: i8| {
        money
            .iter()
            .filter(|x| x.sd == sd)
            .map(|x| x.usd)
            .sum::<f64>()
            / GRIDS
    };
    format!(
        "{name}\t{:.2}\t{r:.4}\t{lo:.4}\t{hi:.4}\t{usd:.2}\t{:.2}\t{dd:.2}\t{:.2}\t{sh:.2}\t{:.2}\t{:.4}\t{:.3}\t{:.3}\t{:.2}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\n",
        f64_from_usize(filled.len()) / GRIDS,
        usd / DEPOSIT * 100.0,
        dd / DEPOSIT * 100.0,
        f64_from_usize(money.len()) / GRIDS,
        f64_from_usize(wins.len()) / f64_from_usize(money.len().max(1)),
        mean_of(&wins) / -mean_of(&losses),
        wins.iter().sum::<f64>() / -losses.iter().sum::<f64>(),
        money.iter().map(|x| x.usd).fold(f64::NAN, f64::min),
        median(money.iter().map(|x| x.mfe).collect()),
        median(money.iter().map(|x| x.mae).collect()),
        side(1),
        side(-1)
    )
}

fn read_prices(path: &std::path::Path) -> Result<HashMap<Key, Px>> {
    let t = Table::read(path)?;
    let [phase, job, coin, pos, lot, t_in, px, last, first, print] = t.places([
        "phase", "job", "coin", "pos", "lot", "t_in_ms", "px", "px_last", "px_first", "px_print",
    ])?;
    let some = |s: &str| s.parse::<f64>().ok();
    let mut out = HashMap::new();
    for r in &t.rows {
        let key = (
            text(r, phase)?.into(),
            text(r, job)?.into(),
            text(r, coin)?.into(),
            text(r, pos)?.into(),
            text(r, lot)?.into(),
            get(r, t_in)?,
        );
        let p = Px {
            book: get(r, px)?,
            last: some(text(r, last)?),
            first: some(text(r, first)?),
            print: some(text(r, print)?),
        };
        ensure!(out.insert(key, p).is_none(), "a price twice");
    }
    Ok(out)
}

/// Binance's lots of the base run at its own book's $, every month.
fn binance_lots(dir: &std::path::Path) -> Result<Vec<Row>> {
    let mut steps: HashMap<(String, i64), f64> = HashMap::new();
    for month in ["2026-10", "2026-11", "2026-12"] {
        let path = dir.join("ctx-db").join(month).join("ticks.tsv");
        let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                continue;
            };
            steps.insert((sym.to_string(), day.parse()?), step.parse()?);
        }
    }
    let t = Table::read(&dir.join("flight-run-db/all-deposit-lots.tsv"))?;
    let [phase, job, coin, pos, lot, sd, t_in, size, usd] = t.places([
        "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "size", "usd",
    ])?;
    let mut money = HashMap::new();
    for r in &t.rows {
        let key: (String, String, String, String, String, i8, i64) = (
            text(r, phase)?.into(),
            text(r, job)?.into(),
            text(r, coin)?.into(),
            text(r, pos)?.into(),
            text(r, lot)?.into(),
            get(r, sd)?,
            get(r, t_in)?,
        );
        money.insert(key, (get::<f64>(r, size)?, get::<f64>(r, usd)?));
    }
    let mut out = Vec::new();
    for g in super::venue::PHASES {
        let f = Table::read(&dir.join(format!("run-db/p{g}/fills.tsv")))?;
        let [cell, phase, job, coin, pos, lot, sd, t_in, t_out, p_in, mfe, mae] = f.places([
            "cell", "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "t_out_ms", "p_in",
            "mfe_bps", "mae_bps",
        ])?;
        for r in &f.rows {
            if get::<u32>(r, cell)? != 1504 || text(r, coin)? == "LYNUSDT" {
                continue;
            }
            let at: i64 = get(r, t_in)?;
            let key = (
                text(r, phase)?.into(),
                text(r, job)?.into(),
                text(r, coin)?.into(),
                text(r, pos)?.into(),
                text(r, lot)?.into(),
                get(r, sd)?,
                at,
            );
            let &(size, usd) = money
                .get(&key)
                .with_context(|| format!("Binance: a lot at {at} without its money"))?;
            let coin: String = text(r, coin)?.into();
            let price: f64 = get(r, p_in)?;
            let fine = steps
                .get(&(coin.clone(), at.div_euclid(DAY_MS)))
                .is_some_and(|s| s / price < 1e-4);
            out.push(Row {
                grid: g,
                job: text(r, job)?.into(),
                pos: text(r, pos)?.into(),
                lot: text(r, lot)?.into(),
                sd: get(r, sd)?,
                t_in: at,
                t_out: get(r, t_out)?,
                fine,
                size,
                usd,
                mfe: get::<f64>(r, mfe)? / 100.0,
                mae: get::<f64>(r, mae)? / 100.0,
                coin,
            });
        }
    }
    Ok(out)
}

fn november(t: i64) -> bool {
    (NOV1..NOV1 + NOV_DAYS_I).contains(&t.div_euclid(DAY_MS))
}

/// Row 2 of the page: Binance alone, and 500 $ on each exchange, in % of 1 000 $, also at Binance's drawdown.
fn beside(book: &str, bn: &[&Row], by: &[&Row]) -> String {
    let (bg, yg) = (by_grid(bn), by_grid(by));
    let both: BTreeMap<u32, Vec<&Row>> = super::venue::PHASES
        .iter()
        .map(|g| {
            let mut v = bg.get(g).cloned().unwrap_or_default();
            v.extend(yg.get(g).cloned().unwrap_or_default());
            (*g, v)
        })
        .collect();
    let line = |name: &str, grids: &BTreeMap<u32, Vec<&Row>>, deposit: f64, bn_dd_pct: f64| {
        let usd = grids.values().flatten().map(|x| x.usd).sum::<f64>() / GRIDS;
        let (dd, sh, worst) = path(grids);
        let (pct, dd_pct) = (usd / deposit * 100.0, dd / deposit * 100.0);
        format!(
            "{book}\t{name}\t{usd:.2}\t{pct:.2}\t{dd:.2}\t{dd_pct:.2}\t{sh:.2}\t{worst:.2}\t{:.2}\n",
            pct * bn_dd_pct / dd_pct
        )
    };
    let bn_dd = path(&bg).0 / DEPOSIT * 100.0;
    line("binance alone, 500 $", &bg, DEPOSIT, bn_dd)
        + &line("bybit alone, 500 $", &yg, DEPOSIT, bn_dd)
        + &line(
            "500 $ on each (250 $ each is the same %)",
            &both,
            2.0 * DEPOSIT,
            bn_dd,
        )
}

pub fn run(a: &ReadArgs) -> Result<()> {
    fs::create_dir_all(&a.out)?;
    let lots = read_lots(&a.lots)?;
    let prices = read_prices(&a.prices)?;
    ensure!(
        prices.len() == lots.len(),
        "prices of {} lots, lots {}",
        prices.len(),
        lots.len()
    );
    let px = |l: &VLot| {
        prices
            .get(&(
                l.phase.clone(),
                l.job.clone(),
                l.coin.clone(),
                l.pos.clone(),
                l.lot.clone(),
                l.t_in,
            ))
            .copied()
            .with_context(|| format!("{} at {}: no price", l.coin, l.t_in))
    };
    for l in &lots {
        ensure!(november(l.t_in), "a lot outside November");
    }
    let rows: Vec<Row> = lots
        .iter()
        .map(|l| row_of(l, px(l)?.book, l.size))
        .collect::<Result<_>>()?;

    // the kind of a lot's blow, the Binance step, the 4 ms rows
    let symbols = symbols_of(&a.symbols)?;
    let mut steps = HashMap::new();
    let t = Table::read(&a.binance_days)?;
    let [sym, day, step] = t.places(["sym", "day", "step_e8"])?;
    for r in &t.rows {
        steps.insert((text(r, sym)?.to_string(), get(r, day)?), get(r, step)?);
    }
    let mut bn = Binance::new(a.binance_root.clone(), symbols.clone(), steps);
    bn.set_clock(&blows(&a.levels.join("levels.tsv"))?)?;
    let kinds: Vec<&str> = lots
        .iter()
        .map(|l| Ok(kind(bn.around(&l.coin, l.sd, l.t_blow)?)))
        .collect::<Result<_>>()?;
    let days = days_of(&a.days)?;
    let holes = Holes::open(&a.levels)?;
    let mut traded = Vec::with_capacity(lots.len());
    let mut tape: Option<(String, CoinTape)> = None;
    for l in &lots {
        if tape.as_ref().is_none_or(|x| x.0 != l.coin) {
            tape = Some((
                l.coin.clone(),
                CoinTape::with_last_day(&a.tape, &l.coin, NOV1 + NOV_DAYS_I),
            ));
        }
        let (_, t) = tape.as_mut().context("no tape")?;
        let (sl, usd, _) = t.slice_usd_bm(l.t_in, l.t_in + QUICK_MS + 1, l.t_in);
        // $ traded beyond our price: under it for a buy, over it for a sale
        let beyond: f64 = sl
            .pe8
            .iter()
            .zip(usd.iter())
            .zip(&sl.t)
            .filter(|((&p, _), &at)| {
                at <= l.t_in + QUICK_MS && f64::from(l.sd) * (f64_from_i64(p) / 1e8 - l.p_in) < 0.0
            })
            .map(|((_, &u), _)| u)
            .sum();
        traded.push(beyond);
    }

    let bn_all = binance_lots(&a.binance)?;
    let name = |coin: &str| symbols.get(coin).cloned().unwrap_or_default();
    let mut near_index: HashMap<(u32, String, i8), Vec<usize>> = HashMap::new();
    for (i, x) in bn_all.iter().enumerate() {
        near_index
            .entry((x.grid, x.coin.clone(), x.sd))
            .or_default()
            .push(i);
    }
    // the Binance lot of the same coin, side and grid nearest in time, within 60 s
    let pair: Vec<Option<usize>> = rows
        .iter()
        .map(|x| {
            near_index
                .get(&(x.grid, name(&x.coin), x.sd))?
                .iter()
                .copied()
                .filter(|&i| {
                    bn_all
                        .get(i)
                        .is_some_and(|b| (b.t_in - x.t_in).abs() <= NEAR_MS)
                })
                .min_by_key(|&i| bn_all.get(i).map_or(i64::MAX, |b| (b.t_in - x.t_in).abs()))
        })
        .collect();

    let mut out = String::from(SET_HEAD);
    let place: HashMap<*const Row, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, x)| (std::ptr::from_ref(x), i))
        .collect();
    let at = |x: &Row| place.get(&std::ptr::from_ref(x)).copied().unwrap_or(0);
    let fine_taken = taken(&rows, &|x| x.fine);
    let every_taken = taken(&rows, &|_| true);
    let coarse_taken = taken(&rows, &|x| !x.fine);
    let filled = |keep: &dyn Fn(&Row) -> bool| rows.iter().filter(|x| keep(x)).collect::<Vec<_>>();
    out += &set_row("fine", &filled(&|x| x.fine), &fine_taken);
    out += &set_row("fine, the deposit's lots only", &fine_taken, &fine_taken);
    out += &set_row("every contract", &filled(&|_| true), &every_taken);
    out += &set_row("coarse step", &filled(&|x| !x.fine), &coarse_taken);
    // cuts of the fine step: the money rows are the fine deposit's lots that fall in the cut
    let lot = |x: &Row| lots.get(at(x));
    let cuts: Vec<(&str, Keep<'_>)> = vec![
        ("both", Box::new(|x| kinds.get(at(x)) == Some(&"both"))),
        ("near", Box::new(|x| kinds.get(at(x)) == Some(&"near"))),
        ("own", Box::new(|x| kinds.get(at(x)) == Some(&"own"))),
        (
            "no Binance tape",
            Box::new(|x| kinds.get(at(x)) == Some(&"no Binance tape")),
        ),
        (
            "with a Binance lot within 60 s",
            Box::new(|x| pair.get(at(x)).copied().flatten().is_some()),
        ),
        (
            "without a Binance lot within 60 s",
            Box::new(|x| pair.get(at(x)).copied().flatten().is_none()),
        ),
        ("before 12 Nov 08:20 UTC", Box::new(|x| x.t_in < MOVED_MS)),
        ("after 12 Nov 08:20 UTC", Box::new(|x| x.t_in >= MOVED_MS)),
        (
            "filled within 4 ms of the arrival",
            Box::new(|x| lot(x).is_some_and(|l| l.t_in - l.t_order <= QUICK_MS)),
        ),
        (
            "filled later",
            Box::new(|x| lot(x).is_some_and(|l| l.t_in - l.t_order > QUICK_MS)),
        ),
        (
            "touches a holed minute",
            Box::new(|x| lot(x).is_some_and(|l| holes.touched(&l.coin, l.t_blow, l.t_out))),
        ),
        (
            "under 1 M$ the day before",
            Box::new(|x| days.under(&x.coin, x.t_in, 1_000_000.0)),
        ),
    ];
    for (name, keep) in &cuts {
        let money: Vec<&Row> = fine_taken.iter().copied().filter(|x| keep(x)).collect();
        out += &set_row(
            &format!("fine: {name}"),
            &filled(&|x| x.fine && keep(x)),
            &money,
        );
    }
    // the size cut to the $ traded beyond our price within 4 ms of the fill
    let cut: Vec<Row> = rows
        .iter()
        .zip(&traded)
        .map(|(x, &t)| {
            let size = x.size.min(t);
            Row {
                size,
                usd: x.usd * size / x.size,
                ..x.clone()
            }
        })
        .filter(|x| x.size > 0.0)
        .collect();
    let cut_taken = taken(&cut, &|x| x.fine);
    out += &set_row(
        "fine: size cut to the $ traded beyond our price within 4 ms",
        &cut.iter().filter(|x| x.fine).collect::<Vec<_>>(),
        &cut_taken,
    );
    let sizes: f64 = rows.iter().filter(|x| x.fine).map(|x| x.size).sum();
    let cut_sizes: f64 = cut.iter().filter(|x| x.fine).map(|x| x.size).sum();
    let cut_lots = rows
        .iter()
        .zip(&traded)
        .filter(|(x, &t)| x.fine && t < x.size)
        .count();
    let n_fine = rows.iter().filter(|x| x.fine).count();
    // the other prices of the exit
    let others: [(&str, Of); 3] = [
        ("the last state alone", |p| p.last),
        ("the first state after alone", |p| p.first),
        ("PS-1513's print rule", |p| p.print),
    ];
    for (name, of) in others {
        // a lot without that price keeps the headline's
        let v: Vec<Row> = lots
            .iter()
            .map(|l| {
                let p = px(l)?;
                row_of(l, of(&p).unwrap_or(p.book), l.size)
            })
            .collect::<Result<_>>()?;
        let money = taken(&v, &|x| x.fine);
        out += &set_row(
            &format!("fine, price: {name}"),
            &v.iter().filter(|x| x.fine).collect::<Vec<_>>(),
            &money,
        );
    }
    let model: Vec<Row> = lots
        .iter()
        .map(|l| row_of(l, l.p_out, l.size))
        .collect::<Result<_>>()?;
    let money = taken(&model, &|x| x.fine);
    out += &set_row(
        "fine, price: the engine's model",
        &model.iter().filter(|x| x.fine).collect::<Vec<_>>(),
        &money,
    );
    fs::write(a.out.join("rows.tsv"), &out)?;

    // beside Binance
    let mut two = String::from(
        "book\tset\tusd\tpct\tdd_usd\tdd_pct\tsharpe\tworst_day_usd\tpct_at_binance_dd\n",
    );
    let mut head = String::from("book\tbinance_lots_nov\tbinance_usd_nov\tbybit_lots\tbybit_with_binance_lot\tboth_lose\tbybit_lose_of_paired\tbinance_lose_of_paired\n");
    for (book, fine) in [("fine", true), ("every", false)] {
        let bt = taken(&bn_all, &|x| !fine || x.fine);
        let bn_nov: Vec<&Row> = bt.iter().copied().filter(|x| november(x.t_in)).collect();
        let by = if fine { &fine_taken } else { &every_taken };
        two += &beside(book, &bn_nov, by);
        let pairs: Vec<(&Row, &Row)> = rows
            .iter()
            .zip(&pair)
            .filter(|(x, _)| !fine || x.fine)
            .filter_map(|(x, p)| Some((x, bn_all.get((*p)?)?)))
            .collect();
        let share = |f: &dyn Fn(&(&Row, &Row)) -> bool| {
            f64_from_usize(pairs.iter().filter(|x| f(x)).count())
                / f64_from_usize(pairs.len().max(1))
        };
        writeln!(
            head,
            "{book}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.4}\t{:.4}\t{:.4}",
            f64_from_usize(bn_nov.len()) / GRIDS,
            bn_nov.iter().map(|x| x.usd).sum::<f64>() / GRIDS,
            f64_from_usize(rows.iter().filter(|x| !fine || x.fine).count()) / GRIDS,
            f64_from_usize(pairs.len()) / GRIDS,
            share(&|x| x.0.usd < 0.0 && x.1.usd < 0.0),
            share(&|x| x.0.usd < 0.0),
            share(&|x| x.1.usd < 0.0)
        )?;
    }
    fs::write(a.out.join("beside.tsv"), &two)?;
    fs::write(a.out.join("pairs.tsv"), &head)?;

    let mut per = String::from(
        "phase\tcoin\tpos\tlot\tsd\tt_in_ms\tfine\tkind\tsize_usd\tusd\tr\tdeposit_fine\n",
    );
    for (i, x) in rows.iter().enumerate() {
        writeln!(
            per,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.4}\t{:.4}\t{}",
            x.grid,
            x.coin,
            x.pos,
            x.lot,
            x.sd,
            x.t_in,
            u8::from(x.fine),
            kinds.get(i).copied().unwrap_or(""),
            x.size,
            x.usd,
            x.r(),
            u8::from(fine_taken.iter().any(|y| std::ptr::eq(*y, x)))
        )?;
    }
    fs::write(a.out.join("lots-read.tsv"), per)?;

    let fine = filled(&|x| x.fine);
    let (r, lo, hi) = band(&fine);
    println!(
        "STAGE 1: fine step, {:.2} lots a grid, mean R a lot {r:.4} [{lo:.4} .. {hi:.4}] - {}",
        f64_from_usize(fine.len()) / GRIDS,
        if r < 0.0 {
            "UNDER ZERO"
        } else {
            "at zero or more"
        }
    );
    println!(
        "size cut within 4 ms: lots cut {:.1} %, size kept {:.1} %",
        100.0 * f64_from_usize(cut_lots) / f64_from_usize(n_fine.max(1)),
        100.0 * cut_sizes / sizes
    );
    print!("{out}\n{two}\n{head}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_net_is_our_sides_move_less_the_fees() {
        assert!((net(1, 100.0, 101.0) - (0.01 - FEE)).abs() < 1e-12);
        assert!((net(-1, 100.0, 101.0) - (-0.01 - FEE)).abs() < 1e-12);
    }

    #[test]
    fn a_block_is_three_days_from_the_first_of_november() {
        assert_eq!(block(NOV1 * DAY_MS), 0);
        assert_eq!(block((NOV1 + 3) * DAY_MS - 1), 0);
        assert_eq!(block((NOV1 + 3) * DAY_MS), 1);
        assert_eq!(block((NOV1 + 29) * DAY_MS), 9);
    }
}
