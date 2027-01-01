//! Item 4 of `week-dec28.md`: blows of 5 % and more on listed coins, what version 4 did with its orders on them, and the coin-days
//! with a day range of 50 % and more. A listed coin-day: the day's price step (the engine's `ctx-db/<month>/ticks.tsv`) over the
//! day's open under 0.01 %, `LYNUSDT` out. A blow: a distinct (coin, side, ms) of version 4's `blow-orders.tsv`, grid 0, whose
//! move is 5 % or more; an order: a row of it. UTC days.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use sitecount::count::count;

use crate::{label, read, write, New, DAY_MS, DEC1, DEC19, NOV1, OCT1};

const FINE: f64 = 0.000_1;
const BLOW_PCT: f64 = 5.0;
const RANGE: f64 = 0.5;
const OUT: &str = "LYNUSDT";

/// 26 December, the first day after the week read before.
const DEC26: i64 = 20_813;

/// `[from, to)` in UTC days: the months and weeks before the new days, then the new days, and 19.12, 1.12 and 1.10 to the last.
fn spans(new: New) -> Vec<(String, i64, i64)> {
    let New { first, last } = new;
    let mut out = vec![
        ("October".to_string(), OCT1, NOV1),
        ("November".to_string(), NOV1, DEC1),
        ("1-18.12".to_string(), DEC1, DEC19),
        ("19-25.12".to_string(), DEC19, DEC26),
    ];
    if DEC26 < first {
        out.push((label(DEC26, first - 1), DEC26, first));
    }
    for from in [first, DEC19, DEC1] {
        out.push((label(from, last), from, last + 1));
    }
    out.push((format!("1.10-{}", label(last, last)), OCT1, last + 1));
    out
}

/// The rows of a table with the columns asked, by name.
fn table(path: &str, names: &[&str]) -> Result<Vec<Vec<String>>, String> {
    let text = read(path)?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let at = names
        .iter()
        .map(|n| {
            head.iter()
                .position(|h| h == n)
                .ok_or_else(|| format!("{path}: no column {n}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            at.iter()
                .map(|&i| f.get(i).copied().unwrap_or_default().to_string())
                .collect()
        })
        .collect())
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("not a number: {s}"))
}

struct Day {
    listed: bool,
    wide: bool,
}

/// (coin, day) -> listed, and a range of 50 % and more, for every coin-day of the daily table from 1 October.
fn days(ctx: &str, daily: &str) -> Result<HashMap<(String, i64), Day>, String> {
    let mut steps: HashMap<(String, i64), f64> = HashMap::new();
    // every month of the context from October 2026 on
    let mut months: Vec<String> = std::fs::read_dir(ctx)
        .map_err(|e| format!("{ctx}: {e}"))?
        .filter_map(|x| x.ok()?.file_name().into_string().ok())
        .filter(|m| m.len() == 7 && m.as_str() >= "2026-10")
        .collect();
    months.sort();
    for month in months {
        let path = format!("{ctx}/{month}/ticks.tsv");
        // no header: coin, day, step
        for line in read(&path)?.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if let [coin, day, step] = f.as_slice() {
                if let (Ok(day), Ok(step)) = (day.parse(), step.parse()) {
                    steps.insert(((*coin).to_string(), day), step);
                }
            }
        }
    }
    let mut out = HashMap::new();
    for row in table(daily, &["sym", "day", "open", "high", "low"])? {
        let [sym, day, open, high, low] = row.as_slice() else {
            continue;
        };
        if sym == OUT {
            continue;
        }
        let key = (sym.clone(), num::<i64>(day)?);
        let (open, high, low) = (num::<f64>(open)?, num::<f64>(high)?, num::<f64>(low)?);
        if open <= 0.0 || low <= 0.0 {
            continue;
        }
        let listed = steps.get(&key).is_some_and(|s| s / open < FINE);
        let wide = high / low - 1.0 >= RANGE;
        out.insert(key, Day { listed, wide });
    }
    Ok(out)
}

#[derive(Default)]
struct Tally {
    blows: BTreeSet<(String, String, i64)>,
    orders: BTreeMap<String, usize>,
    /// coin -> (its orders, filled)
    coins: BTreeMap<String, (usize, usize)>,
}

pub fn run(
    new: New,
    ctx: &str,
    days_table: &str,
    daily: &str,
    orders: &str,
    cell: &str,
    to: &str,
) -> Result<(), String> {
    let days = days(ctx, daily)?;
    // the days table is asked for beside the step: every coin-day it names must have a daily line
    let unread = table(days_table, &["sym", "day"])?
        .iter()
        .filter(|r| {
            let [sym, day] = r.as_slice() else {
                return false;
            };
            sym != OUT
                && day.parse::<i64>().is_ok_and(|d| {
                    (OCT1..=new.last).contains(&d) && !days.contains_key(&(sym.clone(), d))
                })
        })
        .count();
    let periods = spans(new);
    let mut all: Vec<Tally> = periods.iter().map(|_| Tally::default()).collect();
    // coin-days with a blow on them, listed or not
    let mut stuck: BTreeSet<(String, i64)> = BTreeSet::new();
    let rows = table(
        orders,
        &["cell", "coin", "sd", "t_blow_ms", "blow_pct", "gone"],
    )?;
    for row in rows {
        let [c, coin, sd, t_blow, pct, gone] = row.as_slice() else {
            continue;
        };
        if c != cell || coin == OUT || num::<f64>(pct)?.abs() < BLOW_PCT {
            continue;
        }
        let t: i64 = num(t_blow)?;
        let day = t.div_euclid(DAY_MS);
        stuck.insert((coin.clone(), day));
        if !days.get(&(coin.clone(), day)).is_some_and(|d| d.listed) {
            continue;
        }
        for ((_, from, end), tally) in periods.iter().zip(&mut all) {
            if (*from..*end).contains(&day) {
                tally.blows.insert((coin.clone(), sd.clone(), t));
                *tally.orders.entry(gone.clone()).or_default() += 1;
                let of_coin = tally.coins.entry(coin.clone()).or_default();
                of_coin.0 += 1;
                of_coin.1 += usize::from(gone == "filled");
            }
        }
    }
    let mut out = String::from(
        "period\tdays\tlisted_coins_a_day\tblows_5pct\tblows_a_listed_coin_a_week\torders\tsent\tfilled\ttaken_away\tnot_sent\twide_coin_days\twide_with_stick\twide_listed\twide_listed_with_stick\tcoins_with_orders\ttop_coin\ttop_orders\ttop_filled\n",
    );
    for ((name, from, end), tally) in periods.iter().zip(&all) {
        let span = (*from..*end).count();
        let (mut listed, mut wide, mut wide_stick, mut fine, mut fine_stick) = (0, 0, 0, 0, 0);
        for (key, day) in &days {
            if !(*from..*end).contains(&key.1) {
                continue;
            }
            listed += usize::from(day.listed);
            if day.wide {
                let came = stuck.contains(key);
                wide += 1;
                wide_stick += usize::from(came);
                fine += usize::from(day.listed);
                fine_stick += usize::from(day.listed && came);
            }
        }
        let of = |k: &str| tally.orders.get(k).copied().unwrap_or(0);
        let rows: usize = tally.orders.values().sum();
        let blows = tally.blows.len();
        let (top, (top_orders, top_filled)) = tally
            .coins
            .iter()
            .max_by_key(|(_, v)| v.0)
            .map_or(("-", (0, 0)), |(c, v)| (c.as_str(), *v));
        let coins = tally.coins.len();
        let _ = writeln!(
            out,
            "{name}\t{span}\t{:.1}\t{blows}\t{:.3}\t{rows}\t{}\t{}\t{}\t{}\t{wide}\t{wide_stick}\t{fine}\t{fine_stick}\t{coins}\t{top}\t{top_orders}\t{top_filled}",
            count(listed) / count(span.max(1)),
            count(blows) * 7.0 / count(listed.max(1)),
            of("filled") + of("wave"),
            of("filled"),
            of("wave"),
            of("not sent"),
        );
    }
    let _ = writeln!(
        out,
        "# coin-days of the days table without a daily line: {unread}"
    );
    write(&format!("{to}/sticks.tsv"), &out)
}
