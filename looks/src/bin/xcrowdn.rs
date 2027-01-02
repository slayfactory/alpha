//! TK-1129: how many crowd dummies a day the stored ticks would give (`kb/task/TK-1129/dummies.md`).
//!
//! `xcrowdn STORE SYMBOLS FIRST_DAY DAYS N...` - every print of a coin that has [`LOW`] aggregate prints in the 10 stamps to
//! its own is a candidate; then the bot's rule (`bot/hands/src/crowd.rs`) over all coins in time order, for each setting `N`.

use std::collections::BTreeMap;

use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file};
use anyhow::{bail, Context, Result};

/// The bot's levels, in the store's own aggregates.
const LOW: usize = 295;
const HIGH: usize = 661;
/// At most this many a coin a day at each level.
const COIN_DAY: u8 = 6;
const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;
const NEVER: i64 = i64::MIN / 2;

/// (stamp, coin, prints of the window so far), of one day's stamps in order.
fn candidates(t: &[i64], coin: usize, out: &mut Vec<(i64, usize, usize)>) {
    let mut from = 0;
    for (i, &now) in t.iter().enumerate() {
        while t.get(from).is_some_and(|&x| x <= now - 10) {
            from += 1;
        }
        let n = i + 1 - from;
        if n >= LOW {
            out.push((now, coin, n));
        }
    }
}

/// Sent at (low, high) in the day by the bot's rule with `most`; `capped` = with the day's halves and the hour's cap.
fn paced(all: &[(i64, usize, usize)], most: usize, coins: usize, capped: bool) -> [usize; 2] {
    let (mut used, mut hour, mut in_hour, mut any) = ([0usize; 2], 0, 0, NEVER);
    let mut last = vec![(NEVER, NEVER, [0u8; 2]); coins];
    for &(t, coin, n) in all {
        if t / HOUR_MS != hour {
            (hour, in_hour) = (t / HOUR_MS, 0);
        }
        let Some((moment, low, today)) = last.get_mut(coin) else {
            continue;
        };
        let high = n >= HIGH;
        let [sent_low, sent_high] = &mut used;
        let (sent, half) = if high {
            (sent_high, most / 2)
        } else {
            (sent_low, most.div_ceil(2))
        };
        let full = capped && (*sent >= half || in_hour >= (most / 12).max(1));
        let turned = !high && t - *low < HOUR_MS;
        let Some(mine) = today.get_mut(usize::from(high)) else {
            continue;
        };
        if *mine >= COIN_DAY || full || turned || t - any < 1_000 || t - *moment < 60_000 {
            continue;
        }
        (any, *moment) = (t, t);
        *low = if high { NEVER } else { t };
        *sent += 1;
        *mine += 1;
        in_hour += 1;
    }
    used
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [store, symbols, first, days, settings @ ..] = a.as_slice() else {
        bail!("usage: xcrowdn STORE SYMBOLS FIRST_DAY DAYS N...");
    };
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    // FIRST_DAY = days since 1970-01-01
    let first: i64 = first.parse()?;
    let days: i64 = days.parse()?;
    println!("day\tN\tlow\thigh\tsent\tuncapped_low\tuncapped_high\tcoins_read");
    let mut sums: BTreeMap<usize, [usize; 4]> = BTreeMap::new();
    for day in first..first + days {
        let date = date_of_day(day);
        let (mut all, mut read) = (Vec::new(), 0);
        for (i, coin) in coins.iter().enumerate() {
            let path = format!("{store}/{coin}/{coin}-{date}.tk");
            if let Some(d) = read_day_file(path.as_ref(), day) {
                read += 1;
                candidates(&d.t, i, &mut all);
            }
        }
        all.sort_unstable();
        for most in settings {
            let most: usize = most.parse()?;
            let [l, h] = paced(&all, most, coins.len(), true);
            let [ul, uh] = paced(&all, most, coins.len(), false);
            println!("{date}\t{most}\t{l}\t{h}\t{}\t{ul}\t{uh}\t{read}", l + h);
            let sum = sums.entry(most).or_default();
            for (to, v) in sum.iter_mut().zip([l, h, ul, uh]) {
                *to += v;
            }
        }
        let ms = day * DAY_MS;
        debug_assert!(all.iter().all(|c| (ms..ms + DAY_MS).contains(&c.0)));
    }
    for (most, [l, h, ul, uh]) in sums {
        let n = usize::try_from(days).unwrap_or(1).max(1);
        println!(
            "mean\t{most}\t{}\t{}\t{}\t{}\t{}",
            l / n,
            h / n,
            (l + h) / n,
            ul / n,
            uh / n
        );
    }
    Ok(())
}
