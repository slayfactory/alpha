//! A coin's days from the minute bars (`<SYM>.m42`): the day's range and its last close.

use std::collections::HashMap;
use std::path::Path;

use alpha::breakout::bars42::{decode_day, MAGIC_STORE};
use anyhow::{ensure, Context, Result};

const MIN: usize = 1440;

#[derive(Clone, Copy)]
pub struct Day {
    /// (high - low) / low
    pub range: f64,
    /// the highest minute close over the lowest, less 1
    pub closes: f64,
    /// the last close, price x 1e8
    pub close: i64,
}

fn word(b: &[u8], at: usize) -> Result<usize> {
    let s = b.get(at..at + 4).context("short bars")?;
    Ok(usize::try_from(u32::from_le_bytes(s.try_into()?))?)
}

/// Every stored day `first ..= last` of a coin as its five columns (o, h, l, c, qv); a coin without a file has none.
fn each_day(
    root: &Path,
    sym: &str,
    first: i64,
    last: i64,
    take: &mut dyn FnMut(i64, &[i64; 5 * MIN]),
) -> Result<()> {
    let path = root.join(format!("{sym}.m42"));
    if !path.exists() {
        return Ok(());
    }
    let b = std::fs::read(&path).with_context(|| path.display().to_string())?;
    ensure!(
        b.get(..4) == Some(&MAGIC_STORE[..]),
        "{}: not m42",
        path.display()
    );
    let mut cols = Box::new([0i64; 5 * MIN]);
    for i in 0..word(&b, 4)? {
        let at = 12 + 12 * i;
        let d = i64::from(i32::from_le_bytes(
            b.get(at..at + 4).context("short index")?.try_into()?,
        ));
        if d < first || d > last {
            continue;
        }
        let (off, len) = (word(&b, at + 4)?, word(&b, at + 8)?);
        decode_day(b.get(off..off + len).context("short chunk")?, &mut cols)?;
        take(d, &cols);
    }
    Ok(())
}

/// The minutes of one day: open, high, low, close (price x 1e8), then the $ traded.
pub type Columns = Box<[i64; 5 * MIN]>;

/// The stored days `first ..= last` of a coin, whole.
pub fn columns(root: &Path, sym: &str, first: i64, last: i64) -> Result<HashMap<i64, Columns>> {
    let mut out = HashMap::new();
    each_day(root, sym, first, last, &mut |d, cols| {
        out.insert(d, Box::new(*cols));
    })?;
    Ok(out)
}

/// The days `first ..= last` of a coin that the file holds.
pub fn days(root: &Path, sym: &str, first: i64, last: i64) -> Result<HashMap<i64, Day>> {
    let mut out = HashMap::new();
    each_day(root, sym, first, last, &mut |d, cols| {
        let column = |k: usize| {
            cols.iter()
                .skip(k * MIN)
                .take(MIN)
                .copied()
                .filter(|&x| x > 0)
        };
        let (Some(high), Some(low), Some(close)) =
            (column(1).max(), column(2).min(), column(3).next_back())
        else {
            return;
        };
        let ratio = |a: i64, b: i64| {
            let millionths = i128::from(a - b) * 1_000_000 / i128::from(b);
            f64::from(u32::try_from(millionths).unwrap_or(u32::MAX)) / 1e6
        };
        out.insert(
            d,
            Day {
                range: ratio(high, low),
                closes: column(3)
                    .max()
                    .zip(column(3).min())
                    .map_or(0.0, |(h, l)| ratio(h, l)),
                close,
            },
        );
    })?;
    Ok(out)
}

/// The return of every minute of a coin's days `first ..= last`, close over open less 1.
pub fn minutes(root: &Path, sym: &str, first: i64, last: i64) -> Result<HashMap<i64, Vec<f64>>> {
    let mut out = HashMap::new();
    each_day(root, sym, first, last, &mut |d, cols| {
        let open = cols.iter().take(MIN);
        let close = cols.iter().skip(3 * MIN).take(MIN);
        let each = open.zip(close).map(|(&o, &c)| {
            let tenth = i128::from(c - o) * 10_000_000 / i128::from(o.max(1));
            f64::from(i32::try_from(tenth).unwrap_or(0)) / 1e7
        });
        out.insert(d, each.collect());
    })?;
    Ok(out)
}

/// The minute closes of a coin's days `first ..= last`, price x 1e8 (0 = no print in the minute).
pub fn closes(root: &Path, sym: &str, first: i64, last: i64) -> Result<HashMap<i64, Vec<i64>>> {
    let mut out = HashMap::new();
    each_day(root, sym, first, last, &mut |d, cols| {
        out.insert(d, cols.iter().skip(3 * MIN).take(MIN).copied().collect());
    })?;
    Ok(out)
}
