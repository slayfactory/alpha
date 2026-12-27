//! `bx=4` (TK-1125 H-621): the sends the exchange's post-only rule refuses, those whose price the other side's best quote crosses or
//! equals at the arrival. The engine reads no book, so they are judged outside (`alpha-look bounce-grid --stage quote`) and handed to the
//! run as a list `arrive_ms  sd  price`; without a list no send is refused.

use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result};

/// One refused send.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Send {
    pub arrive: i64,
    pub sell: bool,
    pub price: f64,
}

static LIST: OnceLock<Vec<Send>> = OnceLock::new();

fn parse(text: &str) -> Result<Vec<Send>> {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let mut w = line.split('\t');
        let (Some(t), Some(sd), Some(price)) = (w.next(), w.next(), w.next()) else {
            anyhow::bail!("crossed list: three tab fields, got {line:?}");
        };
        out.push(Send {
            arrive: t.parse().with_context(|| line.to_owned())?,
            sell: sd.parse::<f64>().with_context(|| line.to_owned())? < 0.0,
            price: price.parse().with_context(|| line.to_owned())?,
        });
    }
    out.sort_by_key(|s| s.arrive);
    Ok(out)
}

/// Is a send of side `sd` at `price` arriving at `arrive` in `list` (sorted by arrival).
#[must_use]
pub fn has(list: &[Send], arrive: i64, sd: f64, price: f64) -> bool {
    let from = list.partition_point(|s| s.arrive < arrive);
    list.iter()
        .skip(from)
        .take_while(|s| s.arrive == arrive)
        .any(|s| s.sell == (sd < 0.0) && (s.price - price).abs() <= price.abs() * 1e-9)
}

/// The process's list, once.
///
/// # Errors
/// The file cannot be read or parsed, or a list is already loaded.
pub fn load(path: &Path) -> Result<usize> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let list = parse(&text)?;
    let n = list.len();
    LIST.set(list)
        .map_err(|_| anyhow::anyhow!("a crossed list is already loaded"))?;
    Ok(n)
}

/// `has` on the loaded list.
#[must_use]
pub fn loaded(arrive: i64, sd: f64, price: f64) -> bool {
    LIST.get().is_some_and(|l| has(l, arrive, sd, price))
}

#[cfg(test)]
mod tests {
    use super::{has, parse};

    #[test]
    fn a_send_is_found_by_its_arrival_side_and_price() {
        let l = parse("2200\t1\t94\n2200\t-1\t106\n1000\t1\t5\n").unwrap_or_default();
        assert_eq!(l.len(), 3);
        assert!(has(&l, 2200, 1.0, 94.0));
        assert!(has(&l, 2200, -1.0, 106.0));
        assert!(!has(&l, 2200, -1.0, 94.0));
        assert!(!has(&l, 2201, 1.0, 94.0));
        assert!(!has(&l, 2200, 1.0, 94.1));
    }
}
