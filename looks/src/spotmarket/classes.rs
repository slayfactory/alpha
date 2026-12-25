//! Every spot blow with what the other tables say of it: coin, quote, the day before (step, turnover), listing, stale reference, the contract.

use super::{read, Args, DAY_MS, FIRST_DAY};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A contract blow this close (either side) makes a spot blow not its own.
pub const NEAR_MS: i64 = 60_000;
pub const FINE: f64 = 0.0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fut {
    /// no contract on the coin that day
    NoContract,
    /// a contract exists and its prints of the day were not had
    Unseen,
    /// contract read, no blow of the same way within 60 s
    Own,
    /// spot time less the nearest contract blow's time, ms
    With(i64),
}

#[derive(Clone, Debug)]
pub struct Blow {
    pub level: u8,
    pub sym: String,
    pub coin: String,
    pub quote: String,
    pub day: i64,
    /// +1 a fall, -1 a rise
    pub sd: i8,
    pub t: i64,
    pub move_pct: f64,
    /// price step of the day before over its close; `None` without one
    pub step: Option<f64>,
    /// the same from the exchange's tick of today
    pub tick: Option<f64>,
    /// the pair's turnover the day before, $
    pub usd: Option<f64>,
    pub listing: bool,
    pub stale: bool,
    pub bounced: bool,
    pub inside: f64,
    pub one_order: bool,
    pub at: f64,
    pub beyond: f64,
    pub fut: Fut,
    /// a contract blow of 3 % of the same way within 60 s
    pub shadow3: bool,
}

impl Blow {
    pub fn fine(&self) -> bool {
        self.step.is_some_and(|s| s < FINE)
    }
    /// no contract blow that could be seen
    pub fn own(&self) -> bool {
        matches!(self.fut, Fut::Own | Fut::NoContract)
    }
    /// neither a listing hour nor a stale reference
    pub fn usual(&self) -> bool {
        !self.listing && !self.stale
    }
}

#[derive(Default)]
struct Contract {
    /// (contract, day) read
    days: BTreeSet<(String, i64)>,
    /// (contract, level, way) -> times
    blows: HashMap<(String, u8, i8), Vec<i64>>,
    /// coin -> contracts that are this coin
    of: BTreeMap<String, Vec<String>>,
}

/// Another coin with the same ticker never trades at the spot's price: fewer than one in ten of the ratios within 0.9 - 1.1. (A median is not the test: ARK's spot left its own contract by half in a squeeze.)
pub fn another_coin(ratios: &[f64]) -> bool {
    let near = ratios.iter().filter(|r| (0.9..=1.1).contains(*r)).count();
    !ratios.is_empty() && near * 10 < ratios.len()
}

fn contracts(a: &Args) -> Result<(Contract, Vec<String>)> {
    let mut ratios: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    for r in read::tsv(&a.out.join("fut_at.tsv"))? {
        ratios
            .entry((read::cell(&r, 3)?.into(), read::cell(&r, 2)?.into()))
            .or_default()
            .push(read::num(&r, 4)?);
    }
    let mut other = Vec::new();
    let mut c = Contract::default();
    for r in read::tsv(&a.out.join("fut_map.tsv"))? {
        let (coin, sym) = (
            read::cell(&r, 0)?.to_string(),
            read::cell(&r, 1)?.to_string(),
        );
        if let Some(v) = ratios.get(&(coin.clone(), sym.clone())) {
            if another_coin(v) {
                other.push(format!("{coin}/{sym} ({} ratios)", v.len()));
                continue;
            }
        }
        c.of.entry(coin).or_default().push(sym);
    }
    for r in read::tsv(&a.out.join("fut_days.tsv"))? {
        c.days
            .insert((read::cell(&r, 0)?.into(), read::num(&r, 2)?));
    }
    for r in read::tsv(&a.out.join("fut.tsv"))? {
        c.blows
            .entry((
                read::cell(&r, 1)?.into(),
                read::num(&r, 0)?,
                read::num(&r, 3)?,
            ))
            .or_default()
            .push(read::num(&r, 4)?);
    }
    Ok((c, other))
}

impl Contract {
    /// spot time less the nearest contract time within 60 s
    fn near(&self, syms: &[String], level: u8, sd: i8, t: i64) -> Option<i64> {
        syms.iter()
            .filter_map(|s| self.blows.get(&(s.clone(), level, sd)))
            .flatten()
            .map(|&x| t - x)
            .filter(|d| d.abs() <= NEAR_MS)
            .min_by_key(|d| d.abs())
    }

    fn class(&self, a: &Args, coin: &str, day: i64, sd: i8, t: i64) -> Fut {
        let Some(syms) = self.of.get(coin) else {
            return Fut::NoContract;
        };
        if let Some(d) = self.near(syms, 5, sd, t) {
            return Fut::With(d);
        }
        if syms.iter().any(|s| self.days.contains(&(s.clone(), day))) {
            return Fut::Own;
        }
        // a 404 of the archive: the contract did not trade that day
        let gone = |s: &String| {
            a.work
                .join("fut")
                .join(format!("{s}-aggTrades-{}.zip.missing", read::date(day)))
                .exists()
        };
        if syms.iter().all(gone) {
            Fut::NoContract
        } else {
            Fut::Unseen
        }
    }
}

pub struct All {
    pub blows: Vec<Blow>,
    pub other_coin: Vec<String>,
}

pub fn load(a: &Args) -> Result<All> {
    let pairs: BTreeMap<String, Vec<String>> = read::tsv(&a.out.join("pairs.tsv"))?
        .into_iter()
        .map(|r| Ok((read::cell(&r, 0)?.to_string(), r)))
        .collect::<Result<_>>()?;
    // (pair, day) -> (step/close, usd); pair -> first candle
    let mut days: HashMap<(String, i64), (Option<f64>, f64, f64)> = HashMap::new();
    let mut first: HashMap<String, i64> = HashMap::new();
    for r in read::tsv(&a.out.join("days.tsv"))? {
        let sym = read::cell(&r, 0)?.to_string();
        let (step, close): (i64, f64) = (read::num(&r, 7)?, read::num(&r, 8)?);
        #[allow(clippy::cast_precision_loss)]
        let rel = (step > 0 && close > 0.0).then(|| step as f64 / 1e8 / close);
        first.insert(sym.clone(), read::num(&r, 11)?);
        days.insert((sym, read::num(&r, 3)?), (rel, read::num(&r, 6)?, close));
    }
    let (fut, other_coin) = contracts(a)?;
    let mut blows = Vec::new();
    for r in read::tsv(&a.out.join("blows.tsv"))? {
        let sym = read::cell(&r, 1)?.to_string();
        let (day, sd, t): (i64, i8, i64) =
            (read::num(&r, 2)?, read::num(&r, 3)?, read::num(&r, 4)?);
        let coin = pairs
            .get(&sym)
            .and_then(|p| p.get(1))
            .cloned()
            .unwrap_or_default();
        let before = days.get(&(sym.clone(), day - 1));
        // the first day of the window or of the pair: the day itself, counted apart through `usd` = None
        let of_step = before.or_else(|| days.get(&(sym.clone(), day)));
        let tick = pairs
            .get(&sym)
            .and_then(|p| p.get(4))
            .and_then(|x| x.parse::<f64>().ok())
            .filter(|&x| x > 0.0)
            .zip(of_step.map(|d| d.2))
            .map(|(x, close)| x / close);
        let born = first.get(&sym).copied().unwrap_or(0);
        let t_ref: i64 = read::num(&r, 8)?;
        let mut b = Blow {
            level: read::num(&r, 0)?,
            quote: pairs
                .get(&sym)
                .and_then(|p| p.get(2))
                .cloned()
                .unwrap_or_default(),
            day,
            sd,
            t,
            move_pct: read::num(&r, 5)?,
            step: of_step.and_then(|d| d.0),
            tick,
            usd: before.map(|d| d.1),
            listing: born > FIRST_DAY * DAY_MS && t - born < DAY_MS,
            stale: t - t_ref > 60_000,
            bounced: read::num::<i64>(&r, 10)? > 0,
            inside: read::num(&r, 11)?,
            one_order: read::cell(&r, 12)? == "1",
            at: read::num(&r, 13)?,
            beyond: read::num(&r, 14)?,
            fut: Fut::Own,
            shadow3: false,
            sym,
            coin,
        };
        b.fut = fut.class(a, &b.coin, day, sd, t);
        b.shadow3 = fut
            .of
            .get(&b.coin)
            .is_some_and(|s| fut.near(s, 3, sd, t).is_some());
        blows.push(b);
    }
    Ok(All { blows, other_coin })
}
