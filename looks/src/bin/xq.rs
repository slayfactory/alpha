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
//! `xq xstop limit|market TICKS ENTRY S CELL D WALK AT BASE STAND DIR BLOWS...` - as `standing` (`market` takes WALK's sale D ms after
//! the stop print: a table's market column is not timed by its dump's clock), but a lot whose stop level (a quarter of the
//! stick, 0.3 - 5 %) is printed in [send + S, arrival) keeps BASE's sale: the exchange rejects a stop that finds no position. ENTRY = the
//! entry's flight (send = arrival - ENTRY), BLOWS = blow-orders.tsv files with the cell CELL.
//! `xq flying TICKS TABLE...` - lots whose stick goes on more than 1 % past their price after the fill (the furthest print before the
//! price is 2 % back from it, 60 s at most), by table and side.
//! `xq crowd TICKS DIR SENDS... -- TABLE...` - version 4's sends: prints of the coin in [send, send + 10 ms); each TABLE's
//! version 4 lots cut into thirds of that count (`DIR/c1`, `c2`, `c3`), the thirds' bounds from the sends.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use alpha::wickwalk::tape::CoinTape;
use alpha_rows::table::{Exit, Lot, Sends, Stream, Table};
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

/// The prints of [a, b) of one coin, prices as the tables hold them.
fn prints(tape: &mut CoinTape, a: i64, b: i64) -> Option<Vec<f64>> {
    let s = tape.slice(a, b, a);
    s.ok.then(|| {
        s.t.iter()
            .zip(&s.pe8)
            .filter(|(&t, _)| t >= a && t < b)
            .map(|(_, &p)| price(p))
            .collect()
    })
}

#[allow(clippy::cast_precision_loss)]
fn price(pe8: i64) -> f64 {
    pe8 as f64 / 1e8
}

/// The stick goes on: the furthest print against the lot before the price is 2 % back from it is more than 1 % past `p_in`.
fn goes_on(p_in: f64, sd: f64, after: &[f64]) -> bool {
    let mut end = p_in;
    for &p in after {
        if sd * (p - end) < 0.0 {
            end = p;
        }
        if sd * (p - end) >= 0.02 * end {
            break;
        }
    }
    sd * (p_in - end) > 0.01 * end
}

fn flying(ticks: &str, tables: &[String]) -> Result<()> {
    for path in tables {
        let table = Table::read(Path::new(path))?;
        let mut by: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
        for l in table.lots.iter().filter(|l| l.stream == Stream::V4) {
            by.entry(l.coin.as_str()).or_default().push(l);
        }
        // long, short: lots, flying, unread
        let mut said = [[0_u32; 3]; 2];
        for (coin, lots) in by {
            let mut tape = CoinTape::with_last_day(ticks, coin, LAST_DAY);
            for l in lots {
                ensure!(
                    l.fill.div_euclid(DAY_MS) <= LAST_DAY,
                    "{coin}: a fill after 31.12.2026"
                );
                let to = (l.fill + 60_000).min((LAST_DAY + 1) * DAY_MS);
                let [long, short] = &mut said;
                let s = if l.sd < 0 { short } else { long };
                match prints(&mut tape, l.fill, to) {
                    Some(after) => {
                        s[0] += 1;
                        s[1] += u32::from(goes_on(l.p_in, f64::from(l.sd), &after));
                    }
                    None => s[2] += 1,
                }
            }
        }
        for (side, [lots, fly, unread]) in ["long", "short"].iter().zip(said) {
            println!("flying\t{path}\t{side}\t{lots}\t{fly}\t{unread}");
        }
    }
    Ok(())
}

/// The stop's distance by (coin, arrival) from the cell's orders.
fn stops(cell: &str, blows: &[String]) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for path in blows {
        let text = std::fs::read_to_string(path).with_context(|| path.clone())?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
        let at = |name: &str| {
            head.iter()
                .position(|h| *h == name)
                .with_context(|| format!("{path}: no column {name}"))
        };
        let (c, coin, t, rp, ext) = (
            at("cell")?,
            at("coin")?,
            at("t_order_ms")?,
            at("ref_price")?,
            at("extreme")?,
        );
        for line in lines {
            let f: Vec<&str> = line.split('\t').collect();
            if f.get(c).copied() != Some(cell) {
                continue;
            }
            let get = |i: usize| {
                f.get(i)
                    .copied()
                    .with_context(|| format!("{path}: short line"))
            };
            let (rp, ext): (f64, f64) = (get(rp)?.parse()?, get(ext)?.parse()?);
            let stop = (0.25 * (ext / rp - 1.0).abs()).clamp(0.003, 0.05);
            out.insert((get(coin)?.to_string(), get(t)?.parse()?), stop);
        }
    }
    Ok(out)
}

/// The lots whose stop level was printed in [send + s, arrival): the exchange's stop fired on no position and is gone. From the
/// arrival on, a print through the stop goes through our price first.
fn touched(
    ticks: &str,
    (entry, s): (i64, i64),
    stop: &HashMap<(String, i64), f64>,
    table: &Table,
) -> Result<HashSet<Key>> {
    let mut out = HashSet::new();
    let mut by: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
    for l in &table.lots {
        by.entry(l.coin.as_str()).or_default().push(l);
    }
    let (mut read, mut lost) = (0_u32, 0_u32);
    for (coin, lots) in by {
        let mut tape = CoinTape::with_last_day(ticks, coin, LAST_DAY);
        for l in lots {
            let a = l.arrive - entry + s;
            if a >= l.arrive {
                continue;
            }
            ensure!(
                l.fill.div_euclid(DAY_MS) <= LAST_DAY,
                "{coin}: a fill after 31.12.2026"
            );
            let (Some(&d), Some(before)) = (
                stop.get(&(coin.to_string(), l.arrive)),
                prints(&mut tape, a, l.arrive),
            ) else {
                lost += 1;
                continue;
            };
            read += 1;
            let sd = f64::from(l.sd);
            let level = l.p_in * (1.0 - sd * d);
            if before.iter().any(|&p| sd * (p - level) <= 0.0) {
                out.insert(key(l));
            }
        }
    }
    println!(
        "touched\t{}\tlots {}\twindows read {read}\ttouched {}\tunread {lost}",
        table.ground,
        table.lots.len(),
        out.len()
    );
    Ok(out)
}

/// What `xstop` reads the touched lots from: the tape, (entry flight, stand delay), the cell, its blow-orders files.
type Gone<'a> = (&'a str, (i64, i64), &'a str, &'a [String]);

/// A sale by (grid, coin, side, fill).
type Sales = HashMap<(u32, String, i8, i64), (i64, f64)>;

/// The walk's market sale `d` ms after the stop print, for the cell's stopped lots.
fn sales(path: &str, cell: &str, d: i64) -> Result<Sales> {
    let text = std::fs::read_to_string(path).with_context(|| path.to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let names = [
        "cell".to_string(),
        "phase".to_string(),
        "coin".to_string(),
        "sd".to_string(),
        "t_in_ms".to_string(),
        "how".to_string(),
        format!("s{d}_t_ms"),
        format!("s{d}_model_bps"),
        format!("s{d}_real_bps"),
    ];
    let mut places = Vec::new();
    for name in names {
        let at = head.iter().position(|h| *h == name);
        places.push(at.with_context(|| format!("{path}: no column {name}"))?);
    }
    let mut out = HashMap::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let got: Vec<&str> = places
            .iter()
            .map(|&i| f.get(i).copied().unwrap_or(""))
            .collect();
        let [c, grid, coin, sd, t_in, how, t, model, book] = got[..] else {
            bail!("{path}: short line");
        };
        if c != cell || how != "4" {
            continue;
        }
        let net = book.parse::<f64>().or_else(|_| model.parse::<f64>());
        if let (Ok(t), Ok(net)) = (t.parse::<i64>(), net) {
            let sd: i8 = sd.parse()?;
            out.insert(
                (grid.parse()?, coin.to_string(), sd.signum(), t_in.parse()?),
                (t, net * 1e-4),
            );
        }
    }
    Ok(out)
}

/// `after` = the exchange's stop stands from fill + this many ms; `limit` = it is a limit stop (STAND's sale with the limit of 9A), else
/// STAND's market sale.
fn stop35(
    at0: &str,
    base: &str,
    stand: &str,
    dir: &Path,
    (after, limit): (i64, bool),
    gone: Option<Gone<'_>>,
    at_market: Option<&Sales>,
) -> Result<()> {
    let (zero, mut out, stand) = (
        Table::read(Path::new(at0))?,
        Table::read(Path::new(base))?,
        Table::read(Path::new(stand))?,
    );
    let gone = match gone {
        Some((ticks, times, cell, blows)) => touched(ticks, times, &stops(cell, blows)?, &out)?,
        None => HashSet::new(),
    };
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
        if l.limit == l.market || gone.contains(&k) {
            continue;
        }
        let usd = l.size.min(500.0) * l.limit.net;
        s.0 += 1;
        s.1 += usd;
        if l.market.t - lag - l.fill <= after {
            s.2 += 1;
            s.3 += usd;
        } else if let Some(sales) = at_market {
            match sales.get(&(l.grid, l.coin.clone(), l.sd, l.fill)) {
                Some(&(t, net)) => l.limit = Exit { t, net },
                None => s.4 += 1,
            }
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
        ["stop35", at0, base, stand, dir] => stop35(
            at0,
            base,
            stand,
            Path::new(dir),
            (STAND_MS, false),
            None,
            None,
        ),
        ["standing", how @ ("limit" | "market"), at0, base, stand, dir] => stop35(
            at0,
            base,
            stand,
            Path::new(dir),
            (-1, *how == "limit"),
            None,
            None,
        ),
        ["xstop", how @ ("limit" | "market"), ticks, entry, s, cell, d, walk, at0, base, stand, dir, ..] =>
        {
            let blows = a.get(12..).context("blow-orders")?;
            let gone = Some((*ticks, (entry.parse()?, s.parse()?), *cell, blows));
            let market = (*how == "market")
                .then(|| sales(walk, cell, d.parse()?))
                .transpose()?;
            let how = (-1, *how == "limit");
            stop35(at0, base, stand, Path::new(dir), how, gone, market.as_ref())
        }
        ["flying", ticks, ..] => flying(ticks, a.get(2..).context("tables")?),
        ["limitstop", after, at0, base, stand, dir] => stop35(
            at0,
            base,
            stand,
            Path::new(dir),
            (after.parse()?, true),
            None,
            None,
        ),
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
        _ => bail!("xq relabel|stop35|standing|xstop|limitstop|flying|crowd ..."),
    }
}

#[cfg(test)]
mod tests {
    use super::goes_on;

    #[test]
    fn goes_on_reads_past_one_percent_before_two_back() {
        // long at 100: down to 98.9 = over 1 % past; to 99.5, back to 101.6 (2 % back), then 90 = the stick had ended
        assert!(goes_on(100.0, 1.0, &[99.5, 98.9, 101.0]));
        assert!(!goes_on(100.0, 1.0, &[99.5, 101.6, 90.0]));
        assert!(goes_on(100.0, -1.0, &[100.5, 101.1]));
        assert!(!goes_on(100.0, -1.0, &[97.9, 101.1]));
    }
}
