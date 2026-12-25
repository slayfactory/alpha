//! Minute candles -> one row a pair-day (`days.tsv`): the joined range, turnover, price step, the last traded price (the reference the next day can inherit); `trades.list` = the prints of the days read.
//! `others`: the other quotes, pairs and turnover only (`other.tsv`).

use super::{parallel, read, Args, DAY_MS, FIRST_DAY, LAST_DAY, SIEVE, SIEVE_LOW};
use alpha::wickentry::blowlist::grid_step;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug)]
pub struct Candle {
    /// open time, ms
    pub t: i64,
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    /// quote volume and number of trades
    pub qv: f64,
    pub n: u64,
}

fn candle(line: &str) -> Result<Candle> {
    let v: Vec<&str> = line.split(',').collect();
    let f = |i: usize| -> Result<f64> { Ok(v.get(i).context("short candle")?.parse()?) };
    Ok(Candle {
        t: read::micros(v.first().context("empty candle")?.parse()?).div_euclid(1000),
        o: f(1)?,
        h: f(2)?,
        l: f(3)?,
        c: f(4)?,
        qv: f(7)?,
        n: v.get(8).context("short candle")?.parse()?,
    })
}

/// The range of the minute joined with the minute before it and the close before those two: every reference a print of the minute can have, a silent pair's included (its candles are flat at the last price).
#[derive(Default)]
pub struct Joined {
    prev: Option<(f64, f64, f64)>,
    close_before: Option<f64>,
}

impl Joined {
    pub fn push(&mut self, c: &Candle) -> f64 {
        let (mut hi, mut lo) = (c.h, c.l);
        if let Some((h, l, _)) = self.prev {
            hi = hi.max(h);
            lo = lo.min(l);
        }
        if let Some(x) = self.close_before {
            hi = hi.max(x);
            lo = lo.min(x);
        }
        self.close_before = self.prev.map(|p| p.2);
        self.prev = Some((c.h, c.l, c.c));
        if lo > 0.0 {
            hi / lo - 1.0
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Day {
    pub day: i64,
    pub range: f64,
    pub n: u64,
    pub usd: f64,
    /// price x 1e8
    pub step: i64,
    pub close: f64,
    /// the end of the last minute with a trade, and its close
    pub last_t: i64,
    pub last_p: f64,
}

pub struct Pair {
    pub days: Vec<Day>,
    /// the first candle of the window, ms
    pub first: i64,
    pub first_price: f64,
    pub bad_stamps: u64,
}

pub fn pair_days(rows: &[Candle]) -> Pair {
    let mut joined = Joined::default();
    let mut days: Vec<Day> = Vec::new();
    let mut prices: Vec<i64> = Vec::new();
    let mut bad = 0;
    for c in rows {
        let d = c.t.div_euclid(DAY_MS);
        if !(FIRST_DAY..=LAST_DAY).contains(&d) {
            bad += 1;
            continue;
        }
        let range = joined.push(c);
        if days.last().is_none_or(|x| x.day != d) {
            if let Some(x) = days.last_mut() {
                x.step = grid_step(&prices);
            }
            prices.clear();
            days.push(Day {
                day: d,
                ..Day::default()
            });
        }
        let Some(x) = days.last_mut() else { continue };
        x.range = x.range.max(range);
        x.n += c.n;
        x.usd += c.qv;
        x.close = c.c;
        if c.n > 0 {
            x.last_t = c.t + 59_999;
            x.last_p = c.c;
        }
        prices.extend([c.o, c.h, c.l, c.c].map(read::e8));
    }
    if let Some(x) = days.last_mut() {
        x.step = grid_step(&prices);
    }
    Pair {
        days,
        first: rows.first().map_or(0, |c| c.t),
        first_price: rows.first().map_or(0.0, |c| c.o),
        bad_stamps: bad,
    }
}

/// The candle files of a directory by symbol, in the order of their dates.
fn files(dir: &std::path::Path) -> Result<Vec<(String, Vec<PathBuf>)>> {
    let mut by: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let (true, Some((sym, _))) = (name.ends_with(".zip"), name.split_once("-1m-")) {
            by.entry(sym.to_string()).or_default().push(p);
        }
    }
    Ok(by
        .into_iter()
        .map(|(s, mut f)| {
            f.sort();
            (s, f)
        })
        .collect())
}

fn load(paths: &[PathBuf]) -> Result<Vec<Candle>> {
    let mut rows = Vec::new();
    for p in paths {
        read::zip_lines(p, |l| {
            rows.push(candle(l)?);
            Ok(())
        })?;
    }
    rows.sort_by_key(|c| c.t);
    Ok(rows)
}

pub fn run(a: &Args) -> Result<()> {
    let info: BTreeMap<String, Vec<String>> = read::tsv(&a.out.join("pairs.tsv"))?
        .into_iter()
        .map(|r| Ok((read::cell(&r, 0)?.to_string(), r)))
        .collect::<Result<_>>()?;
    let cell = |sym: &str, i: usize| {
        info.get(sym)
            .and_then(|r| r.get(i))
            .cloned()
            .unwrap_or_default()
    };
    let one = |x: &(String, Vec<PathBuf>)| -> Result<(String, Pair)> {
        Ok((x.0.clone(), pair_days(&load(&x.1)?)))
    };
    let mine = parallel(a.threads, &files(&a.work.join("candles"))?, one)?;
    let mut table = String::from(
        "symbol\tcoin\tquote\tday\trange\ttrades\tusd\tstep\tclose\tlast_t\tlast_p\tfirst_ms\tfirst_price\n",
    );
    let mut list = String::new();
    let (mut traded, mut all, mut cand, mut band, mut bad) = (0usize, 0usize, 0usize, 0usize, 0u64);
    for (sym, p) in &mine {
        bad += p.bad_stamps;
        if p.days.iter().all(|d| d.n == 0) {
            continue;
        }
        traded += 1;
        for d in &p.days {
            all += 1;
            writeln!(
                table,
                "{sym}\t{}\t{}\t{}\t{:.6}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}",
                cell(sym, 1),
                cell(sym, 2),
                d.day,
                d.range,
                d.n,
                d.usd,
                d.step,
                d.close,
                d.last_t,
                d.last_p,
                p.first,
                p.first_price
            )?;
            if d.range >= SIEVE_LOW && d.n > 0 {
                if d.range >= SIEVE {
                    cand += 1;
                } else {
                    band += 1;
                }
                let name = format!("{sym}-aggTrades-{}.zip", read::date(d.day));
                writeln!(
                    list,
                    "https://data.binance.vision/data/spot/daily/aggTrades/{sym}/{name}\t{name}"
                )?;
            }
        }
    }
    std::fs::write(a.out.join("days.tsv"), table)?;
    std::fs::write(a.work.join("trades.list"), list)?;
    println!("our pairs with candles {}, traded {traded}; pair-days {all}; candidates (>= {SIEVE}) {cand}; also read ({SIEVE_LOW} - {SIEVE}) {band}; candles out of the window {bad}", mine.len());

    Ok(())
}

/// The quotes a dollar buys one of.
const DOLLARS: [&str; 7] = ["U", "USD", "USD1", "USDS", "RLUSD", "TUSD", "BUSD"];

/// The dollar rate of every quote and day: `<quote>USDT` / `USDT<quote>`, else through BTC (`BTCUSDT` over `BTC<quote>`), 1 for a dollar token.
pub fn fill_rates(
    mut rate: BTreeMap<(String, i64), f64>,
    closes: &BTreeMap<(String, i64), f64>,
    quotes: &[String],
) -> BTreeMap<(String, i64), f64> {
    let euri = |q: &str| {
        if q == "EURI" {
            "EUR".to_string()
        } else {
            q.to_string()
        }
    };
    for q in quotes {
        for day in FIRST_DAY..=LAST_DAY {
            let key = (q.clone(), day);
            if DOLLARS.contains(&q.as_str()) {
                rate.entry(key).or_insert(1.0);
                continue;
            }
            let cross = closes
                .get(&("BTCUSDT".to_string(), day))
                .zip(closes.get(&(format!("BTC{}", euri(q)), day)))
                .filter(|(_, &b)| b > 0.0)
                .map(|(&usd, &b)| usd / b);
            if let Some(x) = cross {
                rate.entry(key).or_insert(x);
            }
        }
    }
    rate
}

/// Other quotes: the number of pairs and their turnover in dollars (`other.tsv`), from their candles and the closes of `days.tsv`.
pub fn others(a: &Args) -> Result<()> {
    let quote_of: BTreeMap<String, String> = read::tsv(&a.out.join("pairs.tsv"))?
        .into_iter()
        .map(|r| {
            Ok((
                read::cell(&r, 0)?.to_string(),
                read::cell(&r, 2)?.to_string(),
            ))
        })
        .collect::<Result<_>>()?;
    let one = |x: &(String, Vec<PathBuf>)| -> Result<(String, Pair)> {
        Ok((x.0.clone(), pair_days(&load(&x.1)?)))
    };
    let mut other = parallel(a.threads, &files(&a.work.join("other"))?, one)?;
    let mut closes: BTreeMap<(String, i64), f64> = BTreeMap::new();
    for r in read::tsv(&a.out.join("days.tsv"))? {
        closes.insert(
            (read::cell(&r, 0)?.into(), read::num(&r, 3)?),
            read::num(&r, 8)?,
        );
    }
    for (sym, p) in &other {
        for d in &p.days {
            closes.insert((sym.clone(), d.day), d.close);
        }
    }
    let mut rate = BTreeMap::new();
    for ((sym, day), &c) in closes.iter().filter(|x| *x.1 > 0.0) {
        if let Some(q) = sym.strip_suffix("USDT") {
            rate.insert((q.to_string(), *day), c);
        } else if let Some(q) = sym.strip_prefix("USDT") {
            rate.insert((q.to_string(), *day), 1.0 / c);
        }
    }
    other.retain(|(_, p)| p.days.iter().any(|d| d.n > 0));
    let quote = |sym: &str| quote_of.get(sym).cloned().unwrap_or_default();
    let quotes: Vec<String> = other
        .iter()
        .map(|x| quote(&x.0))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let rate = fill_rates(rate, &closes, &quotes);
    let mut by: BTreeMap<String, (usize, f64, usize)> = BTreeMap::new();
    for (sym, p) in &other {
        let q = quote(sym);
        let e = by.entry(q.clone()).or_default();
        e.0 += 1;
        for d in &p.days {
            match rate.get(&(q.clone(), d.day)) {
                Some(r) => e.1 += d.usd * r,
                None if d.usd > 0.0 => e.2 += 1,
                None => {}
            }
        }
    }
    let mut t = String::from("quote\tpairs\tusd\tpair_days_without_rate\n");
    for (q, (n, usd, miss)) in &by {
        writeln!(t, "{q}\t{n}\t{usd:.0}\t{miss}")?;
    }
    std::fs::write(a.out.join("other.tsv"), t)?;
    print!("{}", std::fs::read_to_string(a.out.join("other.tsv"))?);
    Ok(())
}
