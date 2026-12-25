//! The prints around one order: from the tick store (the venue's aggregate trades: one record holds the fills of one price and side of
//! up to 100 ms under the time of the first) or from the raw trades cut to the orders' windows (every fill under its own time).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::BufRead;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{ensure, Context, Result};

use super::orders::{self, Order, DAY_MS};
use super::Args;

/// 18.12.2026, the last seen day: nothing after it is read.
const LAST_DAY: i64 = 20_805;
const BEFORE_MS: i64 = 1_000;
const AFTER_MS: i64 = 20_000;

#[derive(Clone, Copy)]
pub struct Print {
    pub t: i64,
    pub p: f64,
    pub usd: f64,
    /// the buyer was the maker: a sell hit the bid
    pub bm: bool,
}

pub fn window(o: &Order) -> (i64, i64) {
    (o.t_send - BEFORE_MS, o.t_out.max(o.t_gone) + AFTER_MS)
}

pub enum Source {
    Store(Box<CoinTape>),
    Raw(Vec<Print>),
}

impl Source {
    pub fn new(a: &Args, coin: &str) -> Result<Source> {
        let Some(dir) = &a.raw else {
            return Ok(Source::Store(Box::new(CoinTape::with_last_day(
                &a.tape, coin, LAST_DAY,
            ))));
        };
        let mut all = Vec::new();
        for day in (LAST_DAY - 80)..=LAST_DAY {
            let path = dir.join(format!("{coin}-{day}.tsv"));
            if !path.exists() {
                continue;
            }
            let text = std::fs::read_to_string(&path)?;
            for line in text.lines() {
                let mut f = line.split('\t');
                let (Some(t), Some(p), Some(usd), Some(bm)) =
                    (f.next(), f.next(), f.next(), f.next())
                else {
                    anyhow::bail!("{}: a short line", path.display());
                };
                all.push(Print {
                    t: tsv::parse(t)?,
                    p: tsv::parse(p)?,
                    usd: tsv::parse(usd)?,
                    bm: bm == "1",
                });
            }
        }
        all.sort_by_key(|x| x.t); // stable: the venue's own order inside one ms stays
        Ok(Source::Raw(all))
    }

    /// The prints of the order's window into `out`. Orders of one coin are asked in the order of their send.
    pub fn around(&mut self, o: &Order, out: &mut Vec<Print>) {
        let (a, b) = window(o);
        out.clear();
        match self {
            Source::Store(tape) => {
                let (s, usd, bm) = tape.slice_usd_bm(a, b, o.t_send);
                out.extend(s.t.iter().zip(&s.pe8).zip(usd.iter().zip(&bm)).map(
                    |((&t, &pe8), (&usd, &bm))| Print {
                        t,
                        p: f64_from_i64(pe8) / 1e8,
                        usd,
                        bm,
                    },
                ));
            }
            Source::Raw(all) => {
                let i = all.partition_point(|x| x.t < a);
                let j = all.partition_point(|x| x.t < b);
                out.extend_from_slice(all.get(i..j).unwrap_or(&[]));
            }
        }
    }
}

/// `days.tsv`: the coin-days the windows of the fine-step orders touch.
pub fn days(a: &Args) -> Result<String> {
    let mut set: BTreeSet<(String, i64)> = BTreeSet::new();
    for o in orders::read(&a.out.join("orders.tsv"))?
        .iter()
        .filter(|o| o.fine)
    {
        let (x, y) = window(o);
        for d in x.div_euclid(DAY_MS)..=y.div_euclid(DAY_MS).min(LAST_DAY) {
            set.insert((o.coin.clone(), d));
        }
    }
    let mut text = String::new();
    for (c, d) in &set {
        let date = chrono::DateTime::from_timestamp(d * 86_400, 0).context("a day")?;
        let _ = writeln!(text, "{c}\t{d}\t{}", date.format("%Y-%m-%d"));
    }
    std::fs::write(a.out.join("days.tsv"), text)?;
    Ok(format!("{} coin-days\n", set.len()))
}

/// The raw trades of one coin-day (the venue's CSV on stdin) that fall into an order's window, into `<raw>/<coin>-<day>.tsv`.
pub fn cut(a: &Args) -> Result<String> {
    let (Some(coin), Some(day), Some(dir)) = (&a.coin, a.day, &a.raw) else {
        anyhow::bail!("cut: --coin, --day and --raw");
    };
    let mut windows: Vec<(i64, i64)> = orders::read(&a.out.join("orders.tsv"))?
        .iter()
        .filter(|o| o.fine && &o.coin == coin)
        .map(window)
        .collect();
    windows.sort_unstable();
    let mut merged: BTreeMap<i64, i64> = BTreeMap::new();
    for (x, y) in windows {
        match merged.iter_mut().next_back() {
            Some((_, end)) if x <= *end => *end = (*end).max(y),
            _ => {
                merged.insert(x, y);
            }
        }
    }
    let mut text = String::new();
    let (mut seen, mut kept) = (0u64, 0u64);
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let mut f = line.split(',');
        let (Some(_), Some(p), Some(q), Some(_), Some(t), Some(bm)) =
            (f.next(), f.next(), f.next(), f.next(), f.next(), f.next())
        else {
            anyhow::bail!("{coin} {day}: a short line: {line}");
        };
        let Ok(t) = t.parse::<i64>() else { continue }; // the head
        seen += 1;
        if merged.range(..=t).next_back().is_some_and(|(_, &y)| t < y) {
            let (p, q): (f64, f64) = (tsv::parse(p)?, tsv::parse(q)?);
            let _ = writeln!(text, "{t}\t{p}\t{}\t{}", p * q, u8::from(bm == "true"));
            kept += 1;
        }
    }
    ensure!(seen > 0, "{coin} {day}: no trade read");
    write_into(dir, coin, day, &text)?;
    Ok(format!("{coin} {day} read {seen} kept {kept}\n"))
}

fn write_into(dir: &Path, coin: &str, day: i64, text: &str) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{coin}-{day}.tsv"));
    std::fs::write(&path, text).with_context(|| format!("write {}", path.display()))
}
