//! `new-highs before-wall-hours`: the coin-hours in which a print could reach an order, found without a list of blows. A minute is near a wall when the futures' high (low) comes within 3 % of the wall
//! drawn from the minute mark's low (high) of that minute or the one before; its hour (and the hour beside it at an edge of 2 minutes) is taken. Each false wall gets its own hours by the same rule.

use super::{parallel, symbols, wall_bound, wall_name, WALLS};
use crate::wickentry::newhighs::event::{DAY_MS, HOUR_MS};
use crate::wickentry::newhighs::tables::bounds;
use crate::wickentry::newhighs::wall_stream::{hours_of, Marks};
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const MIN_MS: i64 = 60_000;
/// How close to a wall a minute must come.
const NEAR: f64 = 0.03;

#[derive(clap::Args, Debug)]
pub struct HoursArgs {
    /// the contracts, commas or lines
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the minute mark-price candles, `<SYM>.csv` of `open_ms,high,low`
    #[arg(long)]
    pub markm: PathBuf,
    /// the compact mark files held so far
    #[arg(long)]
    pub mark: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub root: PathBuf,
    /// days since 1970
    #[arg(long, default_value_t = 20_727)]
    pub first_day: i64,
    #[arg(long, default_value_t = 20_805)]
    pub last_day: i64,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
    /// an hour is near when the futures come within this share of the wall
    #[arg(long, default_value_t = NEAR)]
    pub near: f64,
}

/// The minute mark's (high, low) by minute since 1970.
fn mark_minutes(path: &Path) -> HashMap<i64, (f64, f64)> {
    let mut out = HashMap::new();
    let Ok(text) = std::fs::read_to_string(path) else {
        return out;
    };
    for line in text.lines() {
        let mut c = line.split(',');
        let got = (|| {
            let t: i64 = c.next()?.parse().ok()?;
            let high: f64 = c.next()?.parse().ok()?;
            let low: f64 = c.next()?.parse().ok()?;
            Some((t.div_euclid(MIN_MS), (high, low)))
        })();
        if let Some((m, v)) = got {
            out.insert(m, v);
        }
    }
    out
}

/// Which walls the futures' (high, low) of a minute comes within `share` of, by the mark's (high, low) of this minute and the one before.
pub fn near(bound: f64, fut: (f64, f64), mark: (f64, f64), share: f64) -> [bool; WALLS.len()] {
    let mut out = [false; WALLS.len()];
    for (w, slot) in out.iter_mut().enumerate() {
        let Some(b) = wall_bound(w, bound) else {
            continue;
        };
        let up = mark.1 * (1.0 + b) * (1.0 - share);
        let down = mark.0 * (1.0 - b) * (1.0 + share);
        *slot = fut.0 >= up || fut.1 <= down;
    }
    out
}

#[derive(Default)]
struct Coin {
    sym: String,
    /// by wall
    hours: Vec<BTreeSet<i64>>,
    minutes: [u64; WALLS.len()],
    traded: u64,
    no_mark: u64,
    held: BTreeSet<i64>,
}

fn coin(a: &HoursArgs, sym: &str, bound: f64) -> Result<Coin> {
    let mark = mark_minutes(&a.markm.join(format!("{sym}.csv")));
    let held = Marks::load(&a.mark, sym)?.hours.into_keys().collect();
    let mut out = Coin {
        sym: sym.to_string(),
        hours: vec![BTreeSet::new(); WALLS.len()],
        held,
        ..Coin::default()
    };
    let mut tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
    for day in a.first_day..=a.last_day {
        let sl = tape.slice(day * DAY_MS, (day + 1) * DAY_MS, day * DAY_MS);
        let mut minutes: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
        for (&t, &p) in sl.t.iter().zip(&sl.pe8) {
            let slot = minutes.entry(t.div_euclid(MIN_MS)).or_insert((p, p));
            slot.0 = slot.0.max(p);
            slot.1 = slot.1.min(p);
        }
        for (m, (high, low)) in minutes {
            out.traded += 1;
            let both = [mark.get(&m), mark.get(&(m - 1))];
            let got = both.iter().flatten().fold(None, |acc, &&(h, l)| {
                let (x, y): (f64, f64) = acc.unwrap_or((h, l));
                Some((x.max(h), y.min(l)))
            });
            let Some(of_mark) = got else {
                out.no_mark += 1;
                continue;
            };
            let fut = (f64_from_i64(high) / 1e8, f64_from_i64(low) / 1e8);
            for (w, &is) in near(bound, fut, of_mark, a.near).iter().enumerate() {
                if !is {
                    continue;
                }
                if let (Some(set), Some(n)) = (out.hours.get_mut(w), out.minutes.get_mut(w)) {
                    *n += 1;
                    set.extend(hours_of(m * MIN_MS));
                }
            }
        }
    }
    Ok(out)
}

/// `sym t_blow` of the hours, the middle of each (so that the fetch takes the hour and no neighbour).
fn need(list: &[(&str, i64)]) -> String {
    let mut s = String::from("sym\tt_blow\n");
    for (sym, hour) in list {
        let _ = writeln!(s, "{sym}\t{}", hour * HOUR_MS + HOUR_MS / 2);
    }
    s
}

pub fn run(a: &HoursArgs) -> Result<()> {
    let bounds = bounds(&a.exinfo)?;
    let all = symbols(&a.symbols)?;
    let (with, without): (Vec<&String>, Vec<&String>) =
        all.iter().partition(|s| bounds.contains_key(*s));
    let coins: Vec<Coin> = parallel(&with, a.threads, |sym| {
        coin(a, sym, bounds.get(*sym).copied().unwrap_or(0.0))
    })
    .into_iter()
    .collect::<Result<_>>()?;
    std::fs::create_dir_all(&a.out).context("out dir")?;
    let mut table = String::from("wall\tcoins\tnear_minutes\tcoin_hours\tnot_held\n");
    let mut union: BTreeSet<(&str, i64)> = BTreeSet::new();
    for w in 0..WALLS.len() {
        let mut list: Vec<(&str, i64)> = Vec::new();
        let (mut coins_with, mut minutes, mut not_held) = (0usize, 0u64, Vec::new());
        for c in &coins {
            let Some(set) = c.hours.get(w) else { continue };
            coins_with += usize::from(!set.is_empty());
            minutes += c.minutes.get(w).copied().unwrap_or(0);
            for &h in set {
                list.push((c.sym.as_str(), h));
                if !c.held.contains(&h) {
                    not_held.push((c.sym.as_str(), h));
                }
            }
        }
        union.extend(list.iter().copied());
        let name = wall_name(w);
        let _ = writeln!(
            table,
            "{name}\t{coins_with}\t{minutes}\t{}\t{}",
            list.len(),
            not_held.len()
        );
        std::fs::write(a.out.join(format!("need-{name}.tsv")), need(&not_held))?;
    }
    let missing: Vec<(&str, i64)> = union
        .iter()
        .copied()
        .filter(|(sym, h)| !coins.iter().any(|c| c.sym == *sym && c.held.contains(h)))
        .collect();
    let _ = writeln!(table, "union\t\t\t{}\t{}", union.len(), missing.len());
    std::fs::write(a.out.join("need-union.tsv"), need(&missing))?;
    let traded: u64 = coins.iter().map(|c| c.traded).sum();
    let no_mark: u64 = coins.iter().map(|c| c.no_mark).sum();
    let _ = writeln!(
        table,
        "# coins {} without_bound {} traded_minutes {traded} without_mark_candle {no_mark}",
        coins.len(),
        without.len()
    );
    std::fs::write(a.out.join("hours.tsv"), &table)?;
    print!("{table}");
    Ok(())
}
