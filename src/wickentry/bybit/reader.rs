//! One day file of `public.bybit.com/trading/<SYMBOL>/` as the prints of the tick store.
//!
//! What one print is there: a row is the fill of ONE resting order (its own `trdMatchID`), so a sweep over several orders at one price is several rows of the same time, side and price. Binance's `aggTrades`, which the
//! engine's reading was written for (the 1 000-print skip, the step of the day, the fill cap), join exactly these, so rows are joined the same way: consecutive rows of the same millisecond, taker side and price are one
//! print with the sum of the sizes. A row with `RPI` = 1 meets an order the open book does not show and is left out (the joined stream with them is kept too, for the count of blows with and without).
//!
//! Time is `seconds.ffff`: the millisecond is the floor. Price and size are integers from the text (price x 1e8, size in 10^-dec), no float. Rows keep the order of the file inside a millisecond; a file that is not
//! in time order is sorted stably and counted.

use crate::breakout::store::{DayTrades, F_PX_INEXACT};
use crate::breakout::tick::{dec_parts, parse_px, LoadStat, Tick};
use crate::wickentry::book::hour::TradeRow;
use anyhow::{anyhow, bail, Result};
use std::collections::HashSet;
use std::io::BufRead;

const DAY_MS: i64 = 86_400_000;
/// A quantity above this in units of the day is not exact as `f64` (the store's flag refuses such a day).
const F64_EXACT: u64 = 1 << 53;

/// Joined prints of one day, in time order; `qty` in units of `10^-dec`.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Prints {
    pub t: Vec<i64>,
    pub px: Vec<i64>,
    /// the taker sold (the buyer was the maker)
    pub sell: Vec<bool>,
    pub qty: Vec<u64>,
    pub dec: u8,
}

/// What one day file gives.
#[derive(Default, Debug)]
pub struct Day {
    /// the prints the engine reads: RPI rows out
    pub prints: Prints,
    /// the same stream with the RPI rows left in (time and price only are used)
    pub with_rpi: Prints,
    /// data rows of the file
    pub rows: u64,
    pub rpi_rows: u64,
    pub unsorted: bool,
    /// rows outside the file's UTC day (left out)
    pub outside: u64,
    /// prices with more than 8 decimals
    pub px_inexact: u64,
    /// the file has the `RPI` column
    pub rpi_col: bool,
    /// the rows as read, in time order
    pub raw: Vec<Row>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub t: i64,
    pub sell: bool,
    pub px: i64,
    pub mant: u64,
    pub dec: u8,
    pub rpi: bool,
}

/// `1796342401.2225` seconds -> ms (floor).
fn ms_of(s: &[u8]) -> Option<i64> {
    let text = std::str::from_utf8(s).ok()?;
    let (sec, frac) = text.split_once('.').unwrap_or((text, ""));
    let sec: i64 = sec.parse().ok()?;
    let mut ms = 0i64;
    let mut digits = frac.bytes();
    for _ in 0..3 {
        let d = digits.next().unwrap_or(b'0');
        if !d.is_ascii_digit() {
            return None;
        }
        ms = ms * 10 + i64::from(d - b'0');
    }
    sec.checked_mul(1_000)?.checked_add(ms)
}

pub fn join(rows: &[Row], dec: u8, keep_rpi: bool) -> Result<Prints> {
    let mut out = Prints {
        dec,
        ..Prints::default()
    };
    for r in rows.iter().filter(|r| keep_rpi || !r.rpi) {
        let q = 10u64
            .checked_pow(u32::from(dec - r.dec))
            .and_then(|m| r.mant.checked_mul(m))
            .ok_or_else(|| anyhow!("size overflows at {} decimals", dec))?;
        let same = out.t.last() == Some(&r.t)
            && out.px.last() == Some(&r.px)
            && out.sell.last() == Some(&r.sell);
        match out.qty.last_mut() {
            Some(last) if same => {
                *last = last
                    .checked_add(q)
                    .ok_or_else(|| anyhow!("the size of a print overflows"))?;
            }
            _ => {
                out.t.push(r.t);
                out.px.push(r.px);
                out.sell.push(r.sell);
                out.qty.push(q);
            }
        }
    }
    Ok(out)
}

/// The day file (CSV with a header) of epoch day `day`.
pub fn parse_day(mut rd: impl BufRead, day: i64) -> Result<Day> {
    let mut line: Vec<u8> = Vec::with_capacity(256);
    if rd.read_until(b'\n', &mut line)? == 0 {
        bail!("an empty file");
    }
    let header = String::from_utf8_lossy(&line).trim_end().to_string();
    let col = |name: &str| header.split(',').position(|x| x == name);
    let (Some(ct), Some(cs), Some(cq), Some(cp)) =
        (col("timestamp"), col("side"), col("size"), col("price"))
    else {
        bail!("not a Bybit trade file: {header}");
    };
    let crpi = col("RPI");
    let mut out = Day {
        rpi_col: crpi.is_some(),
        ..Day::default()
    };
    let mut rows: Vec<Row> = Vec::new();
    let (lo, hi) = (day * DAY_MS, (day + 1) * DAY_MS);
    let mut dec = 0u8;
    loop {
        line.clear();
        if rd.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        while line.last().is_some_and(|&c| c == b'\n' || c == b'\r') {
            line.pop();
        }
        if line.is_empty() {
            continue;
        }
        let (mut t, mut side, mut size, mut price, mut rpi) = (None, None, None, None, false);
        for (i, f) in line.split(|&c| c == b',').enumerate() {
            if i == ct {
                t = ms_of(f);
            } else if i == cs {
                side = match f {
                    b"Buy" => Some(false),
                    b"Sell" => Some(true),
                    _ => None,
                };
            } else if i == cq {
                size = dec_parts(f);
            } else if i == cp {
                price = parse_px(f).map(|px| (px, dec_parts(f).is_none_or(|(_, d)| d > 8)));
            } else if Some(i) == crpi {
                rpi = f == b"1";
            }
        }
        let (Some(t), Some(sell), Some((mant, d)), Some((px, inexact))) = (t, side, size, price)
        else {
            bail!("a bad row: {}", String::from_utf8_lossy(&line));
        };
        out.rows += 1;
        out.rpi_rows += u64::from(rpi);
        out.px_inexact += u64::from(inexact);
        if t < lo || t >= hi {
            out.outside += 1;
            continue;
        }
        out.unsorted |= rows.last().is_some_and(|r| t < r.t);
        dec = dec.max(d);
        rows.push(Row {
            t,
            sell,
            px,
            mant,
            dec: d,
            rpi,
        });
    }
    if out.unsorted {
        rows.sort_by_key(|r| r.t);
    }
    out.prints = join(&rows, dec, false)?;
    out.with_rpi = join(&rows, dec, true)?;
    out.raw = rows;
    Ok(out)
}

/// The vendor's rows of one stretch of time as the same prints the public reader gives: stably sorted by the exchange's ms (the file's order kept inside one), rows of one ms, side and price joined. The vendor
/// has no `RPI` column: every row stays. A row given twice (same ms, same trade id) is taken once and counted.
pub fn vendor_rows(mut rows: Vec<TradeRow>) -> (Vec<TradeRow>, u64) {
    rows.sort_by_key(|r| r.t);
    let before = rows.len();
    let mut at = 0i64;
    let mut ids: HashSet<i64> = HashSet::new();
    rows.retain(|r| {
        if r.t != at {
            at = r.t;
            ids.clear();
        }
        ids.insert(r.id)
    });
    let twice = u64::try_from(before - rows.len()).unwrap_or(u64::MAX);
    (rows, twice)
}

/// The joined prints of vendor rows already through `vendor_rows`.
pub fn vendor_prints(rows: &[TradeRow]) -> Result<Prints> {
    let dec = rows.iter().map(|r| r.dec).max().unwrap_or(0);
    let rows: Vec<Row> = rows
        .iter()
        .map(|r| Row {
            t: r.t,
            sell: r.sell,
            px: r.px,
            mant: r.qty,
            dec: r.dec,
            rpi: false,
        })
        .collect();
    join(&rows, dec, true)
}

/// `b` after `a`, in the finer of the two size units.
pub fn append(a: &mut Prints, b: Prints) -> Result<()> {
    let dec = a.dec.max(b.dec);
    let rescale = |q: &mut [u64], from: u8| -> Result<()> {
        let m = 10u64
            .checked_pow(u32::from(dec - from))
            .ok_or_else(|| anyhow!("size overflows at {dec} decimals"))?;
        for x in q {
            *x = x
                .checked_mul(m)
                .ok_or_else(|| anyhow!("size overflows at {dec} decimals"))?;
        }
        Ok(())
    };
    rescale(&mut a.qty, a.dec)?;
    let mut qty = b.qty;
    rescale(&mut qty, b.dec)?;
    a.dec = dec;
    a.t.extend(b.t);
    a.px.extend(b.px);
    a.sell.extend(b.sell);
    a.qty.extend(qty);
    Ok(())
}

/// The day of the tick store (`TickStore::write`). `bad_px` = a price the store cannot hold exactly: the store's reader then refuses the day.
pub fn day_trades(p: &Prints, day: i64, bad_px: bool) -> Result<DayTrades> {
    let lo = day * DAY_MS;
    let mut ticks = Vec::with_capacity(p.t.len());
    for ((&t, &px), &sell) in p.t.iter().zip(&p.px).zip(&p.sell) {
        let off = u32::try_from(t - lo).map_err(|_| anyhow!("a print outside its day"))?;
        ticks.push(Tick::new(px, off, sell));
    }
    if p.qty.iter().any(|&q| q > F64_EXACT) {
        bail!("a size above 2^53 at {} decimals", p.dec);
    }
    let n = u64::try_from(ticks.len())?;
    Ok(DayTrades {
        ticks,
        qty: p.qty.clone(),
        qty_dec: p.dec,
        flags: if bad_px { F_PX_INEXACT } else { 0 },
        stat: LoadStat {
            files: 1,
            rows: n,
            ..LoadStat::default()
        },
    })
}
