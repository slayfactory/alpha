//! What came: coins, coin-hours, days with an answer, how far back, trades an hour, the clock of a trade, the age of Alpha's last trade at a blow.

use super::turn::blows;
use super::{parts, plan, traded, RAW};
use crate::markspot::{Args, HOUR_MS};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};

/// The raw tape: (id, ms, price, quantity) by time.
pub fn raw(a: &Args, vsym: &str) -> Vec<(i64, i64, f64, f64)> {
    std::fs::read(a.tape.join(RAW).join(format!("{vsym}.bin")))
        .unwrap_or_default()
        .chunks_exact(32)
        .map(|r| {
            let b = |k: usize| r[k..k + 8].try_into().unwrap_or_default();
            (
                i64::from_le_bytes(b(0)),
                i64::from_le_bytes(b(8)),
                f64::from_le_bytes(b(16)),
                f64::from_le_bytes(b(24)),
            )
        })
        .collect()
}

fn quantiles(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let q = |p: f64| {
        v.get(((v.len().max(1) - 1) as f64 * p) as usize)
            .copied()
            .unwrap_or(f64::NAN)
    };
    format!(
        "n {}, p10 {:.0} / p50 {:.0} / p90 {:.0}",
        v.len(),
        q(0.1),
        q(0.5),
        q(0.9)
    )
}

fn day(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub fn run(a: &Args) -> Result<()> {
    let coins = parts(a)?;
    let plan = plan(a)?;
    let mut s = String::new();
    // the windows asked
    let text = std::fs::read_to_string(a.work.join("windows.tsv")).context("windows.tsv")?;
    // kind -> (windows, ok, empty, error, met the limit)
    let mut kinds: BTreeMap<String, [usize; 5]> = Default::default();
    let mut causes: BTreeMap<String, usize> = Default::default();
    let (mut coin_days, mut chosen) = (BTreeSet::new(), BTreeSet::new());
    let mut order = [0usize; 2];
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        anyhow::ensure!(f.len() == 8, "windows.tsv: {line}");
        let e = kinds.entry(f[1].to_string()).or_default();
        e[0] += 1;
        let k = match f[3] {
            "ok" => 1,
            "empty" => 2,
            _ => {
                *causes.entry(f[3].chars().take(90).collect()).or_default() += 1;
                3
            }
        };
        e[k] += 1;
        e[4] += usize::from(f[5].parse::<usize>()? > 1);
        order[0] += f[6].parse::<usize>()?;
        order[1] += f[7].parse::<usize>()?;
        if k == 1 {
            let h: i64 = f[2].parse()?;
            coin_days.insert((f[0].to_string(), h.div_euclid(24)));
            chosen.insert(f[0].to_string());
        }
    }
    s.push_str("window\tasked\twith trades\tanswered, no trade\terror\tmet the 1000 limit (read in pages)\n");
    for (k, v) in &kinds {
        s.push_str(&format!(
            "{k}\t{}\t{}\t{}\t{}\t{}\n",
            v[0], v[1], v[2], v[3], v[4]
        ));
    }
    s.push_str(&format!("errors by cause: {causes:?}\n"));
    let planned: Vec<&String> = coins
        .keys()
        .filter(|c| plan.hours.contains_key(*c))
        .collect();
    s.push_str(&format!(
        "coins with an Alpha part today {}, of them in the chosen coin-hours {}; coins with a trade {}; coin-days with a trade {}\n",
        coins.len(),
        planned.len(),
        chosen.len(),
        coin_days.len()
    ));
    let pairs = std::fs::read_to_string(a.work.join("pairs.tsv")).context("pairs.tsv")?;
    let mut first: Vec<i64> = Vec::new();
    let (mut none, mut many, mut off) = (Vec::new(), Vec::new(), Vec::new());
    for line in pairs.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[2].is_empty() {
            none.push(f[0]);
            continue;
        }
        if f[4] != "1" {
            many.push(f[0]);
        }
        let ratio: f64 = f[5].parse().unwrap_or(f64::NAN);
        if !(0.7..=1.4).contains(&ratio) {
            off.push(format!("{} {ratio:.2}", f[0]));
        }
        let t: i64 = f[8].parse()?;
        if t > 0 {
            first.push(t);
        }
    }
    first.sort_unstable();
    s.push_str(&format!(
        "no token of the ticker: {none:?}; several tokens, the nearest price taken: {many:?}; price today far from the part's: {off:?}\nfirst trade of a pair: earliest {}, median {}, latest {}; pairs trading before 1 October 2026: {} of {}\n",
        first.first().map_or_else(String::new, |&t| day(t)),
        first.get(first.len() / 2).map_or_else(String::new, |&t| day(t)),
        first.last().map_or_else(String::new, |&t| day(t)),
        first.iter().filter(|&&t| t < super::OCT1_MS).count(),
        first.len()
    ));

    // trades an hour, the clock
    let (mut in_blow, mut other, mut other_hot) = (Vec::new(), Vec::new(), Vec::new());
    let mut clock = [0u64; 5]; // rows, whole seconds, same ms as the one before, id gaps, ids out of time order
    let blow_list = blows(a, &coins)?;
    for part in coins.values() {
        let rows = raw(a, &part.vsym);
        let had: BTreeSet<i64> = std::fs::read_to_string(
            a.tape
                .join(super::ALPHA)
                .join(format!("{}.hours", part.vsym)),
        )
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect();
        let hours: BTreeSet<i64> = plan
            .hours
            .get(&part.coin)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        let day_hours: BTreeSet<i64> = super::net::FREE_DAYS
            .iter()
            .flat_map(|&d| d / HOUR_MS..d / HOUR_MS + 24)
            .collect();
        let count = |h: i64| {
            let from = rows.partition_point(|x| x.1 < h * HOUR_MS);
            let to = rows.partition_point(|x| x.1 < (h + 1) * HOUR_MS);
            (to - from) as f64
        };
        for &h in &had {
            if hours.contains(&h) {
                in_blow.push(count(h));
            } else if day_hours.contains(&h) {
                other.push(count(h));
                if plan.hours.contains_key(&part.coin) {
                    other_hot.push(count(h));
                }
            }
        }
        for (k, x) in rows.iter().enumerate() {
            clock[0] += 1;
            clock[1] += u64::from(x.1 % 1000 == 0);
            if let Some(p) = k.checked_sub(1).map(|k| rows[k]) {
                clock[2] += u64::from(p.1 == x.1);
                clock[4] += u64::from(x.0 < p.0);
            }
        }
        // gaps of the trade id inside one hour that was asked whole
        for &h in &had {
            let from = rows.partition_point(|x| x.1 < h * HOUR_MS);
            let to = rows.partition_point(|x| x.1 < (h + 1) * HOUR_MS);
            clock[3] += rows[from..to]
                .windows(2)
                .filter(|w| w[1].0 != w[0].0 + 1)
                .count() as u64;
        }
    }
    let zero =
        |v: &[f64]| 100.0 * v.iter().filter(|x| **x == 0.0).count() as f64 / v.len().max(1) as f64;
    let (z1, z2, z3) = (zero(&in_blow), zero(&other), zero(&other_hot));
    s.push_str(&format!(
        "trades in an hour, blow hours of the chosen coins: {}; hours with none {z1:.1} of 100\ntrades in an hour, other hours (1 Oct / Nov / Dec, all coins with a part): {}; none {z2:.1} of 100\nthe same, coins of the chosen coin-hours only: {}; none {z3:.1} of 100\n",
        quantiles(&mut in_blow),
        quantiles(&mut other),
        quantiles(&mut other_hot),
    ));
    s.push_str(&format!(
        "clock: trades {}; stamp at a whole second {} (ms stamps expected: 1 in 1000); same ms as the trade before {}; id gaps inside an asked hour {}; ids out of time order {}; in the answers: one id twice {}, time goes back {}\n",
        clock[0], clock[1], clock[2], clock[3], clock[4], order[0], order[1]
    ));

    // the age of Alpha's last trade at a blow
    let ws = [1_000i64, 5_000, 60_000];
    let mut at = [[0usize; 3]; 2];
    let (mut n, mut no_hour, mut no_print) = (0usize, 0usize, 0usize);
    let mut cache: (String, Vec<(i64, f64)>, BTreeSet<i64>) = Default::default();
    for b in &blow_list {
        let part = &coins[&b.coin];
        if cache.0 != b.coin {
            let px = raw(a, &part.vsym).iter().map(|x| (x.1, x.2)).collect();
            let had = std::fs::read_to_string(
                a.tape
                    .join(super::ALPHA)
                    .join(format!("{}.hours", part.vsym)),
            )
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.parse().ok())
            .collect();
            cache = (b.coin.clone(), px, had);
        }
        if !cache.2.contains(&b.t0.div_euclid(HOUR_MS)) {
            no_hour += 1;
            continue;
        }
        let Some(first) = b.first_beyond() else {
            no_print += 1;
            continue;
        };
        n += 1;
        for (k, &w) in ws.iter().enumerate() {
            at[0][k] += usize::from(traded(&cache.1, b.t0 - 1 - w, b.t0 - 1));
            at[1][k] += usize::from(traded(&cache.1, first.0 - 1 - w, first.0 - 1));
        }
    }
    s.push_str(&format!(
        "blows of 5 % and more on coins with a part, to 18 December: {} read, {no_hour} without an Alpha hour, {no_print} without a print 5 % away\nbefore\tAlpha trade in the last 1 s\t5 s\t60 s (of 100)\n",
        n
    ));
    for (name, row) in ["the blow's first moving print", "the first print 5 % away"]
        .iter()
        .zip(at)
    {
        let p = |k: usize| 100.0 * row[k] as f64 / n.max(1) as f64;
        s.push_str(&format!("{name}\t{:.1}\t{:.1}\t{:.1}\n", p(0), p(1), p(2)));
    }
    super::write(a, "came.txt", &s)
}
