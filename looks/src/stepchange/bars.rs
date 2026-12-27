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
    /// the last close, price x 1e8
    pub close: i64,
}

fn word(b: &[u8], at: usize) -> Result<usize> {
    let s = b.get(at..at + 4).context("short bars")?;
    Ok(usize::try_from(u32::from_le_bytes(s.try_into()?))?)
}

/// The days `first ..= last` of a coin that the file holds; a coin without a file has none.
pub fn days(root: &Path, sym: &str, first: i64, last: i64) -> Result<HashMap<i64, Day>> {
    let path = root.join(format!("{sym}.m42"));
    let mut out = HashMap::new();
    if !path.exists() {
        return Ok(out);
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
            continue;
        };
        let ratio = |a: i64, b: i64| {
            let millionths = i128::from(a - b) * 1_000_000 / i128::from(b);
            f64::from(u32::try_from(millionths).unwrap_or(u32::MAX)) / 1e6
        };
        out.insert(
            d,
            Day {
                range: ratio(high, low),
                close,
            },
        );
    }
    Ok(out)
}
