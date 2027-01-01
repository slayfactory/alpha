//! TK-1129 `kb/task/TK-1129/exchange-queue.md`: tables for `alpha-rows` out of the stored lot tables, and the count of a
//! coin's prints right after a send. Nothing here sizes or sums a deposit: `alpha-rows` does.
//!
//! `xq relabel TABLE FLIGHT DIR` - the table under another flight's name (the exit's flight is not one a row knows).
//! `xq stop35 AT BASE STAND DIR` - BASE with each lot whose stop print (BASE's market sale less its flight) came later than fill + 35 ms sold
//! as STAND sells it at market: the lot's own stop on the exchange, standing from 35 ms after the fill.
//! `xq limitstop MIN_MS AT BASE STAND DIR` - BASE with each lot whose stop print came later than fill + MIN_MS leaving as STAND leaves it,
//! the limit at the stop included: the lot's own limit stop on the exchange (`queue-exact.md`); `-1` = standing from the fill.
//! `xq standing limit|market AT BASE STAND DIR` - every stopped lot leaves as STAND leaves it: the exchange's stop is in place from the
//! entry's send + 4 ms, before any lot of an entry that arrives at 4 ms or later can stop.
//! `xq crowd TICKS DIR SENDS... -- TABLE...` - version 4's sends: prints of the coin in [send, send + 10 ms); each TABLE's
//! version 4 lots cut into thirds of that count (`DIR/c1`, `c2`, `c3`), the thirds' bounds from the sends.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use alpha::wickwalk::tape::CoinTape;
use alpha_rows::table::{Lot, Sends, Stream, Table};
use anyhow::{bail, ensure, Context, Result};

const DAY_MS: i64 = 86_400_000;
const STAND_MS: i64 = 35;
const AFTER_MS: i64 = 10;
/// The last day of the count, 31.12.2026: no day of January 2027 is opened.
const LAST_DAY: i64 = 20_818;

/// The arrival, not the send: a table dumped at another flight derives its send from that flight.
type Key = (Stream, u32, String, i8, i64);

fn key(l: &Lot) -> Key {
    (l.stream, l.grid, l.coin.clone(), l.sd, l.arrive)
}

fn save(t: &Table, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(t.file_name());
    std::fs::write(&path, zstd::encode_all(t.text().as_bytes(), 3)?)
        .with_context(|| path.display().to_string())
}

fn by_key(t: &Table) -> HashMap<Key, &Lot> {
    t.lots.iter().map(|l| (key(l), l)).collect()
}

/// `after` = the exchange's stop stands from fill + this many ms; `limit` = it is a limit stop (STAND's sale with the limit of 9A), else
/// STAND's market sale.
fn stop35(
    at0: &str,
    base: &str,
    stand: &str,
    dir: &Path,
    (after, limit): (i64, bool),
) -> Result<()> {
    let (zero, mut out, stand) = (
        Table::read(Path::new(at0))?,
        Table::read(Path::new(base))?,
        Table::read(Path::new(stand))?,
    );
    // BASE's market sale is the stop print + BASE's flight (a lot's exit time is the entry run's)
    let lag = out.flight;
    let (zero, stand) = (by_key(&zero), by_key(&stand));
    // per stream: stopped lots, their $; of them within 35 ms of the fill, their $ ($ = the order's size x net, one grid)
    let mut said: BTreeMap<&str, (u32, f64, u32, f64, u32)> = BTreeMap::new();
    for l in &mut out.lots {
        let k = key(l);
        let stream = if l.stream == Stream::V4 {
            "v4"
        } else {
            "sticks"
        };
        let s = said.entry(stream).or_default();
        let (Some(_), Some(x)) = (zero.get(&k), stand.get(&k)) else {
            s.4 += 1;
            continue;
        };
        // only a stopped lot is read two ways (the limit at the stop, the market at once)
        if l.limit == l.market {
            continue;
        }
        let usd = l.size.min(500.0) * l.limit.net;
        s.0 += 1;
        s.1 += usd;
        if l.market.t - lag - l.fill <= after {
            s.2 += 1;
            s.3 += usd;
        } else {
            l.limit = if limit { x.limit } else { x.market };
        }
    }
    for (stream, (n, usd, soon, soon_usd, lost)) in said {
        println!(
            "stop35\t{}\t{stream}\tstopped {n}\t{usd:.0} $\twithin35 {soon}\t{soon_usd:.0} $\tunmatched {lost}",
            out.ground
        );
    }
    save(&out, dir)
}

fn crowd(ticks: &str, dir: &Path, sends: &[String], tables: &[String]) -> Result<()> {
    // (coin, send) of version 4's orders
    let mut by: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for path in sends {
        for o in Sends::read(Path::new(path))?.orders {
            if o.stream == Stream::V4 {
                by.entry(o.coin).or_default().push(o.send);
            }
        }
    }
    let mut count: HashMap<(String, i64), usize> = HashMap::new();
    let (mut counts, mut unread) = (Vec::new(), 0_usize);
    for (coin, list) in &mut by {
        list.sort_unstable();
        // one count a stick's send: the four grids send together
        list.dedup();
        let mut tape = CoinTape::with_last_day(ticks, coin, LAST_DAY);
        for &t in list.iter() {
            ensure!(
                t.div_euclid(DAY_MS) <= LAST_DAY,
                "{coin}: a send after 31.12.2026"
            );
            let s = tape.slice(t, t + AFTER_MS, t);
            if !s.ok {
                unread += 1;
                continue;
            }
            let n = s.t.iter().filter(|&&x| x >= t && x < t + AFTER_MS).count();
            count.insert((coin.clone(), t), n);
            counts.push(n);
        }
    }
    counts.sort_unstable();
    let at = |q: usize| {
        counts
            .get(counts.len().saturating_sub(1) * q / 100)
            .copied()
    };
    let (Some(p10), Some(p50), Some(p90), Some(low), Some(high)) =
        (at(10), at(50), at(90), at(33), at(67))
    else {
        bail!("no sends read");
    };
    println!(
        "crowd\tsends {}\tunread {unread}\tp10 {p10}\tp50 {p50}\tp90 {p90}\tthirds at {low} / {high}",
        counts.len()
    );
    for path in tables {
        let table = Table::read(Path::new(path))?;
        for third in 1..=3_u8 {
            let mut t = table.clone();
            t.lots.retain(|l| {
                count.get(&(l.coin.clone(), l.send)).is_some_and(|&n| {
                    l.stream == Stream::V4 && third == 1 + u8::from(n > low) + u8::from(n > high)
                })
            });
            save(&t, &dir.join(format!("c{third}")))?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["relabel", table, flight, dir] => {
            let mut t = Table::read(Path::new(table))?;
            t.flight = flight.parse()?;
            save(&t, Path::new(dir))
        }
        ["stop35", at0, base, stand, dir] => {
            stop35(at0, base, stand, Path::new(dir), (STAND_MS, false))
        }
        ["standing", how @ ("limit" | "market"), at0, base, stand, dir] => {
            stop35(at0, base, stand, Path::new(dir), (-1, *how == "limit"))
        }
        ["limitstop", after, at0, base, stand, dir] => {
            stop35(at0, base, stand, Path::new(dir), (after.parse()?, true))
        }
        ["crowd", ticks, dir, ..] => {
            let rest = a.get(3..).context("sends")?;
            let cut = rest
                .iter()
                .position(|x| x == "--")
                .context("-- before the tables")?;
            let (sends, tables) = rest.split_at(cut);
            crowd(
                ticks,
                &PathBuf::from(dir),
                sends,
                tables.get(1..).unwrap_or(&[]),
            )
        }
        _ => bail!("xq relabel|stop35|limitstop|crowd ..."),
    }
}
