//! The count of the living list (В-409), once a day: which large coins never move. A coin is left out of the pool when all of
//! these hold on the data through the day counted; `LYNUSDT` is always (В-356).
//!
//! (a) the median turnover of its last 7 loaded days is over 10 M$; (b) version 4 has no lot of it in the window of 330 days;
//! (c) it gave no blow of 5 % in the window, a blow of a minute in which 30 or more coins had one aside (the market's flash);
//! (d) at least 300 days of the window are loaded.
//!
//! Inputs: the tick store (a loaded day = a day's file), the site chain's whole-range `blow-orders.tsv` (grid 0, every
//! contract) and version 4's `lots.tsv`. Nothing else is read, so the count repeats.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use alpha_bot::quiet;
use alpha_bot::types::LEFT_OUT;
use anyhow::{ensure, Context, Result};

const TURNOVER_USD: f64 = 10e6;
const TURNOVER_DAYS: usize = 7;
const WINDOW_DAYS: i64 = 330;
const MIN_DAYS: usize = 300;
const BLOW_PCT: f64 = 5.0;
const FLASH_COINS: usize = 30;
const MINUTE_MS: i64 = 60_000;
/// Version 4's cell in the site chain's tables.
const CELL: &str = "3404";
/// A range that begins later than this after the window's first day is not the window.
const LATE_DAYS: i64 = 7;

/// What the rule asks of one coin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// Loaded days within the window.
    pub days: usize,
    pub median_usd: f64,
    pub lots: usize,
    /// Blows of 5 % in the window, the flash's aside.
    pub blows: usize,
}

impl Seen {
    pub fn quiet(&self) -> bool {
        self.median_usd > TURNOVER_USD && self.lots == 0 && self.blows == 0 && self.days >= MIN_DAYS
    }
}

/// `(coin, ms)` of the rows of version 4's cell; `keep` = the further columns a row must pass.
fn rows(text: &str, time: &str, keep: Option<(&str, f64)>) -> Result<Vec<(String, i64)>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .context("an empty table")?
        .split('\t')
        .collect();
    let at = |name: &str| {
        let found = head.iter().position(|h| *h == name);
        found.with_context(|| format!("no column {name}"))
    };
    let (cell, coin, t) = (at("cell")?, at("coin")?, at(time)?);
    let keep = keep.map(|(name, least)| at(name).map(|i| (i, least)));
    let keep = keep.transpose()?;
    let mut out = Vec::new();
    for line in lines {
        let c: Vec<&str> = line.split('\t').collect();
        let field = |i: usize| c.get(i).copied().with_context(|| line.to_string());
        if field(cell)? != CELL {
            continue;
        }
        if let Some((i, least)) = keep {
            if field(i)?.parse::<f64>().with_context(|| line.to_string())? < least {
                continue;
            }
        }
        let ms = field(t)?.parse().with_context(|| line.to_string())?;
        out.push((field(coin)?.to_string(), ms));
    }
    Ok(out)
}

/// coin -> its blows of 5 % from `from` to `day`, a minute of the market's flash aside.
fn blows_of(rows: &[(String, i64)], from: i64, day: i64) -> BTreeMap<&str, usize> {
    let inside = |ms: i64| (from..=day).contains(&ms.div_euclid(DAY_MS));
    let mut minutes: BTreeMap<i64, BTreeSet<&str>> = BTreeMap::new();
    for (coin, ms) in rows.iter().filter(|r| inside(r.1)) {
        minutes
            .entry(ms.div_euclid(MINUTE_MS))
            .or_default()
            .insert(coin);
    }
    let mut out = BTreeMap::new();
    for (coin, ms) in rows.iter().filter(|r| inside(r.1)) {
        let together = minutes.get(&ms.div_euclid(MINUTE_MS));
        if together.is_some_and(|c| c.len() < FLASH_COINS) {
            *out.entry(coin.as_str()).or_insert(0) += 1;
        }
    }
    out
}

/// The loaded days of a coin up to `day`, in order.
fn loaded(stores: &[PathBuf], coin: &str, day: i64) -> Result<BTreeMap<i64, PathBuf>> {
    let mut days = BTreeMap::new();
    for store in stores {
        let dir = store.join(coin);
        if !dir.is_dir() {
            continue;
        }
        for e in std::fs::read_dir(&dir)? {
            let name = e?.file_name().to_string_lossy().into_owned();
            let date = name
                .strip_prefix(coin)
                .and_then(|n| n.strip_prefix('-'))
                .and_then(|n| n.strip_suffix(".tk"));
            if let Some(d) = date.and_then(quiet::day_of).filter(|&d| d <= day) {
                days.insert(d, store.clone());
            }
        }
    }
    Ok(days)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let mid = |i: usize| v.get(i).copied().unwrap_or(0.0);
    if n % 2 == 1 {
        mid(n / 2)
    } else {
        f64::midpoint(mid((n / 2).saturating_sub(1)), mid(n / 2))
    }
}

fn turnover(store: &Path, coin: &str, day: i64) -> f64 {
    let mut tape = CoinTape::with_last_day(store, coin, day);
    let (_, usd, _) = tape.slice_usd_bm(day * DAY_MS, (day + 1) * DAY_MS, day * DAY_MS);
    usd.iter().sum()
}

pub struct Args {
    pub day: String,
    /// The stores of ticks; a day stands in the last of them that holds it.
    pub stores: Vec<PathBuf>,
    /// The contracts asked about, by name.
    pub coins: Vec<String>,
    pub blows: String,
    pub lots: String,
}

/// The list's text, and what the rule saw of each coin that is on it or failed one border alone.
pub fn count(a: &Args) -> Result<(String, Vec<(String, Seen)>)> {
    let day = quiet::day_of(&a.day).context("--day YYYY-MM-DD")?;
    let from = day - WINDOW_DAYS + 1;
    let blows = rows(&a.blows, "t_blow_ms", Some(("blow_pct", BLOW_PCT)))?;
    let lots = rows(&a.lots, "t_in_ms", None)?;
    for (what, table) in [("blows", &blows), ("lots", &lots)] {
        let days = table.iter().map(|r| r.1.div_euclid(DAY_MS));
        let (first, last) = (days.clone().min(), days.max());
        ensure!(
            first.is_some_and(|d| d <= from + LATE_DAYS)
                && last.is_some_and(|d| d >= day - LATE_DAYS),
            "the {what} do not cover the window up to {}",
            a.day
        );
    }
    let blows = blows_of(&blows, from, day);
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
    for (coin, ms) in &lots {
        if (from..=day).contains(&ms.div_euclid(DAY_MS)) {
            *held.entry(coin).or_insert(0) += 1;
        }
    }
    let mut names: BTreeSet<String> = LEFT_OUT.iter().map(|n| n.to_string()).collect();
    let mut seen = Vec::new();
    for coin in &a.coins {
        let days = loaded(&a.stores, coin, day)?;
        let last: Vec<f64> = days
            .iter()
            .rev()
            .take(TURNOVER_DAYS)
            .map(|(&d, store)| turnover(store, coin, d))
            .collect();
        let s = Seen {
            days: days.range(from..).count(),
            median_usd: median(last),
            lots: held.get(coin.as_str()).copied().unwrap_or(0),
            blows: blows.get(coin.as_str()).copied().unwrap_or(0),
        };
        if s.quiet() {
            names.insert(coin.clone());
        }
        seen.push((coin.clone(), s));
    }
    let date = |d: i64| {
        let epoch = chrono::NaiveDate::default();
        let d = chrono::TimeDelta::days(d);
        epoch
            .checked_add_signed(d)
            .map_or_else(String::new, |d| d.to_string())
    };
    let how = format!(
        "from={}\tto={}\tturnover_usd={TURNOVER_USD}\tturnover_days={TURNOVER_DAYS}\twindow_days={WINDOW_DAYS}\tmin_days={MIN_DAYS}\tblow_pct={BLOW_PCT}\tflash_coins={FLASH_COINS}",
        date(from),
        date(day)
    );
    Ok((quiet::write(&a.day, &how, &names), seen))
}

/// One line a coin: what the rule saw, and the borders it failed.
pub fn why(seen: &[(String, Seen)]) -> String {
    let mut s = "coin\tdays\tmedian_usd\tlots\tblows\ton\n".to_string();
    for (coin, x) in seen {
        s.push_str(&format!(
            "{coin}\t{}\t{:.0}\t{}\t{}\t{}\n",
            x.days,
            x.median_usd,
            x.lots,
            x.blows,
            u8::from(x.quiet())
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flash_minute_is_no_coins_own_blow() {
        let mut rows: Vec<(String, i64)> = (0..FLASH_COINS)
            .map(|i| (format!("C{i}"), 10 * DAY_MS + 5))
            .collect();
        rows.push(("C0".into(), 10 * DAY_MS + MINUTE_MS));
        rows.push(("C1".into(), 12 * DAY_MS));
        let got = blows_of(&rows, 10, 11);
        assert_eq!(got.get("C0"), Some(&1), "the one of its own");
        assert_eq!(got.get("C1"), None, "the flash's, and one after the day");
    }

    #[test]
    fn every_border_holds_the_coin_back() {
        let out = Seen {
            days: MIN_DAYS,
            median_usd: TURNOVER_USD + 1.0,
            lots: 0,
            blows: 0,
        };
        assert!(out.quiet());
        for s in [
            Seen {
                days: MIN_DAYS - 1,
                ..out
            },
            Seen {
                median_usd: TURNOVER_USD,
                ..out
            },
            Seen { lots: 1, ..out },
            Seen { blows: 1, ..out },
        ] {
            assert!(!s.quiet(), "{s:?}");
        }
        assert_eq!(median(vec![3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(vec![4.0, 1.0]), 2.5);
    }

    #[test]
    fn the_tables_are_read_by_their_columns() {
        let text =
            "cell\tcoin\tt_blow_ms\tblow_pct\n3404\tA\t5\t5.31\n3404\tB\t6\t4.9\n9\tC\t7\t9\n";
        let got = rows(text, "t_blow_ms", Some(("blow_pct", 5.0))).unwrap();
        assert_eq!(got, [("A".to_string(), 5)]);
    }
}
