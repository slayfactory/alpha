//! The two tapes of a coin-day and the merge of them: the USDC contract's public `aggTrades` zip, the USDT contract's day of the tick store (built from the same archive).

use super::engine::{f, Engine, Print};
use alpha::breakout::xgrid::xcols::{date_of_day, read_day_into, Day, DayBuf};
use anyhow::{bail, Context, Result};
use flate2::read::DeflateDecoder;
use std::io::Read;
use std::path::{Path, PathBuf};

pub fn thin_path(tape: &Path, sym: &str, day: i64) -> PathBuf {
    tape.join(sym)
        .join(format!("{sym}-aggTrades-{}.zip", date_of_day(day)))
}

pub fn deep_path(store: &Path, sym: &str, day: i64) -> PathBuf {
    store
        .join(sym)
        .join(format!("{sym}-{}.tk", date_of_day(day)))
}

fn le(b: &[u8], at: usize, len: usize) -> Option<u64> {
    let s = b.get(at..at.checked_add(len)?)?;
    Some(s.iter().rev().fold(0, |a, &x| (a << 8) | u64::from(x)))
}

fn at(b: &[u8], at: usize, len: usize) -> Option<usize> {
    usize::try_from(le(b, at, len)?).ok()
}

/// The one file of a zip, its size and CRC32 checked against the central directory.
pub fn unzip(b: &[u8]) -> Result<Vec<u8>> {
    let dir = b
        .windows(4)
        .rposition(|w| w == b"PK\x01\x02")
        .context("zip: no central directory")?;
    let crc = le(b, dir + 16, 4).context("zip: short directory")?;
    let size = at(b, dir + 24, 4).context("zip: short directory")?;
    if b.get(..4) != Some(b"PK\x03\x04".as_slice()) || le(b, 8, 2) != Some(8) {
        bail!("zip: not one deflated file");
    }
    let start = 30 + at(b, 26, 2).context("zip: header")? + at(b, 28, 2).context("zip: header")?;
    let mut out = Vec::with_capacity(size);
    DeflateDecoder::new(b.get(start..).context("zip: header")?).read_to_end(&mut out)?;
    let mut sum = flate2::Crc::new();
    sum.update(&out);
    if out.len() != size || u64::from(sum.sum()) != crc {
        bail!("zip: size or CRC differs");
    }
    Ok(out)
}

/// `agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker`.
pub fn parse(csv: &[u8]) -> Result<Vec<Print>> {
    let text = std::str::from_utf8(csv)?;
    let mut v = Vec::new();
    for line in text.lines() {
        if !line.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let mut c = line.split(',').skip(1);
        let (Some(p), Some(q), Some(t), Some(m)) = (c.next(), c.next(), c.nth(2), c.next()) else {
            bail!("short row: {line}");
        };
        let p: f64 = p.parse()?;
        v.push(Print {
            t: t.parse()?,
            p,
            usd: p * q.parse::<f64>()?,
            maker: m.trim_start().starts_with('t'),
        });
    }
    v.sort_by_key(|x| x.t);
    Ok(v)
}

pub fn thin_day(path: &Path) -> Result<Vec<Print>> {
    let b = std::fs::read(path).with_context(|| path.display().to_string())?;
    parse(&unzip(&b).with_context(|| path.display().to_string())?)
        .with_context(|| path.display().to_string())
}

pub struct Deep {
    buf: DayBuf,
    pub day: Day,
}

impl Default for Deep {
    fn default() -> Deep {
        let day = Day {
            t: Vec::new(),
            p: Vec::new(),
            v: Vec::new(),
            bm: Vec::new(),
        };
        Deep {
            buf: DayBuf::default(),
            day,
        }
    }
}

impl Deep {
    /// `false`: the day is not in the store or the file is refused by its reader.
    pub fn read(&mut self, path: &Path, day: i64) -> bool {
        read_day_into(path, day, false, &mut self.buf, &mut self.day).is_some()
    }
}

/// The price of the tick store (×1e8).
pub fn price(pe8: i64) -> f64 {
    f(pe8) / 1e8
}

/// One day of both contracts into the engines in transaction time, the USDT prints of a millisecond first.
pub fn feed(engines: &mut [Engine], deep: &Day, thin: &[Print]) {
    let mut usdt = deep.t.iter().zip(&deep.p).peekable();
    for &x in thin {
        while let Some((&t, &p)) = usdt.next_if(|(&t, _)| t <= x.t) {
            for e in engines.iter_mut() {
                e.usdt(t, price(p));
            }
        }
        for e in engines.iter_mut() {
            e.usdc(x);
        }
    }
    for (&t, &p) in usdt {
        for e in engines.iter_mut() {
            e.usdt(t, price(p));
        }
    }
}
