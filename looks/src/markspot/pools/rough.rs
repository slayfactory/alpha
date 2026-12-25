//! The rough check: minute candles of the pool (the public pool list's, only minutes with a swap) against the Alpha part. The candle of the row's
//! minute less the lag; a minute without one stands at the close before it.

use super::{rows, write, Cell, Row, HEAD};
use crate::markspot::alpha::came::raw;
use crate::markspot::alpha::{last_at, part_symbol, parts};
use crate::markspot::{Args, DAY_MS};
use anyhow::{Context, Result};
use std::collections::BTreeMap;

const LAGS: std::ops::RangeInclusive<i64> = -2..=5;
const MINUTE: i64 = 60_000;
/// (coin, the quote is BNB)
const COINS: [(&str, bool); 3] = [("哈基米", true), ("CLO", false), ("ON", false)];
const FORMS: [&str; 2] = ["close", "mean of o h l c"];

/// minute -> (close, mean of o h l c)
type Candles = BTreeMap<i64, (f64, f64)>;

fn at(c: &Candles, minute: i64) -> Option<(f64, f64)> {
    let (&k, &v) = c.range(..=minute).next_back()?;
    Some(if k == minute { v } else { (v.0, v.0) })
}

/// The pool's candles of all files of a coin: `[seconds, o, h, l, c, volume]`.
fn pool(a: &Args, coin: &str) -> Result<Candles> {
    let mut out = Candles::new();
    let start = format!("ohlcv-{coin}-");
    for f in std::fs::read_dir(&a.dex).context("dex dir")? {
        let path = f?.path();
        if !path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(&start))
        {
            continue;
        }
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        for r in j["data"]["attributes"]["ohlcv_list"]
            .as_array()
            .context("ohlcv_list")?
        {
            let v: Vec<f64> = (0..5).filter_map(|k| r[k].as_f64()).collect();
            let [t, o, h, l, c] = v[..] else {
                anyhow::bail!("candle {r}")
            };
            out.insert(t as i64 / 60, (c, (o + h + l + c) / 4.0));
        }
    }
    Ok(out)
}

/// Binance's BNBUSDT index candles: `[ms, "o", "h", "l", "c", ...]`.
fn bnb(a: &Args) -> Result<Candles> {
    let mut out = Candles::new();
    for f in std::fs::read_dir(&a.dex).context("dex dir")? {
        let path = f?.path();
        if !path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("bnbidx-"))
        {
            continue;
        }
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        for r in j.as_array().context("klines")? {
            let v: Vec<f64> = (1..5).filter_map(|k| r[k].as_str()?.parse().ok()).collect();
            let [o, h, l, c] = v[..] else {
                anyhow::bail!("index candle {r}")
            };
            let t = r[0].as_i64().context("open time")?;
            out.insert(t / MINUTE, (c, (o + h + l + c) / 4.0));
        }
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    let coins: Vec<&str> = COINS.iter().map(|c| c.0).collect();
    let all = rows(a, &coins)?;
    let bnb = bnb(a)?;
    let index = parts(a)?;
    let mut table = format!("coin\tmoney\tform\tlag minutes\t{HEAD}\n");
    let mut s = String::from("coin\trows with an Alpha part\tleft out, no candle before\tminutes with a swap, of 100\twhat\t");
    s.push_str(HEAD);
    s.push('\n');
    // (money, form, lag) -> median by coin
    let mut common: BTreeMap<(usize, usize, i64), Vec<f64>> = Default::default();
    for (coin, in_bnb) in COINS {
        let candles = pool(a, coin)?;
        let list: Vec<&Row> = all
            .get(coin)
            .with_context(|| format!("no rows of {coin}"))?
            .iter()
            .filter(|r| r.alpha.is_some())
            .collect();
        let part = index
            .get(&format!("{coin}USDT"))
            .with_context(|| format!("{coin}: no Alpha part today"))?;
        // the part's price in the token's own units
        let unit = part_symbol(&part.vsym).map_or(1.0, |x| x.3) * part.mult;
        let mut cells: BTreeMap<(usize, usize, i64), Cell> = Default::default();
        let mut left = 0;
        let moneys = if in_bnb { 2 } else { 1 };
        for r in &list {
            let want = r.alpha.context("alpha")? / unit;
            if at(&candles, r.t / MINUTE - *LAGS.end()).is_none() {
                left += 1;
                continue;
            }
            for lag in LAGS {
                let m = r.t / MINUTE - lag;
                let Some(px) = at(&candles, m) else {
                    continue;
                };
                for money in 0..moneys {
                    let mul = if in_bnb && money == 1 {
                        at(&bnb, m).with_context(|| format!("no BNB index at minute {m}"))?
                    } else {
                        (1.0, 1.0)
                    };
                    cells
                        .entry((money, 0, lag))
                        .or_default()
                        .add(px.0 * mul.0, want);
                    cells
                        .entry((money, 1, lag))
                        .or_default()
                        .add(px.1 * mul.1, want);
                }
            }
        }
        let money_name = |m: usize| match (in_bnb, m) {
            (true, 0) => "BNB",
            (true, _) => "USD by the BNB index",
            (false, _) => "USDT",
        };
        for (&(money, form, lag), c) in &cells {
            table.push_str(&format!(
                "{coin}\t{}\t{}\t{lag}\t{}\n",
                money_name(money),
                FORMS[form],
                c.line()
            ));
            // the USD comparison of every coin
            if !in_bnb || money == 1 {
                common.entry((0, form, lag)).or_default().push(c.q(0.5));
            }
        }
        let usd = moneys - 1;
        let best = cells
            .iter()
            .filter(|(k, _)| k.0 == usd)
            .min_by(|x, y| x.1.q(0.5).total_cmp(&y.1.q(0.5)))
            .context("no cell")?;
        let days: std::collections::BTreeSet<usize> = list.iter().map(|r| r.day).collect();
        let traded = candles
            .keys()
            .filter(|&&m| {
                crate::markspot::alpha::net::FREE_DAYS
                    .iter()
                    .any(|d| (0..DAY_MS).contains(&(m * MINUTE - d)))
            })
            .count();
        let head = format!(
            "{coin}\t{}\t{left}\t{:.1}",
            list.len(),
            100.0 * traded as f64 / (days.len().max(1) * 1440) as f64
        );
        s.push_str(&format!(
            "{head}\tpool, best: {}, lag {} min, {}\t{}\n",
            FORMS[best.0 .1],
            best.0 .2,
            money_name(best.0 .0),
            best.1.line()
        ));

        // Alpha's own trades and our futures on the same rows
        let tape = raw(a, &part.vsym);
        let prints: Vec<(i64, f64)> = tape.iter().map(|x| (x.1, x.2)).collect();
        for lag in [1_000, 15_000] {
            let mut c = Cell::default();
            for r in &list {
                if let Some((p, _)) = last_at(&prints, r.t - lag) {
                    c.add(p, r.alpha.context("alpha")? / unit);
                }
            }
            s.push_str(&format!(
                "{head}\tAlpha's last trade at the stamp less {} s\t{}\n",
                lag / 1000,
                c.line()
            ));
        }
        let mut f = Cell::default();
        for r in &list {
            if let (Some(x), Some(y)) = (r.fut, r.alpha) {
                f.add(x, y);
            }
        }
        s.push_str(&format!(
            "{head}\tour futures' part of the same row\t{}\n",
            f.line()
        ));
    }
    s.push_str("common lag (USD)\tform\tmedian % by coin 哈基米 / CLO / ON\n");
    for ((_, form, lag), v) in &common {
        let v: Vec<String> = v.iter().map(|x| format!("{x:.4}")).collect();
        s.push_str(&format!("{lag}\t{}\t{}\n", FORMS[*form], v.join(" / ")));
    }
    write(a, "rough.tsv", &table)?;
    write(a, "rough.txt", &s)?;
    print!("{s}");
    Ok(())
}
