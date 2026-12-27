//! `bx=4` (TK-1125 H-621): the sends the exchange's post-only rule refuses, those whose price the other side's best quote crosses or
//! equals at the arrival. The engine reads no book, so they are judged outside (`alpha-look bounce-grid --stage crossed`) and handed to
//! the run as a list `coin  arrive_ms  sd  price`; without a list no send is refused.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result};

/// One refused send of a coin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Send {
    pub arrive: i64,
    pub sell: bool,
    pub price: f64,
}

/// The refused sends by coin, each coin's sorted by arrival.
pub type List = HashMap<String, Arc<[Send]>>;

static LIST: OnceLock<List> = OnceLock::new();

fn parse(text: &str) -> Result<List> {
    let mut by: HashMap<String, Vec<Send>> = HashMap::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let mut w = line.split('\t');
        let (Some(coin), Some(t), Some(sd), Some(price)) = (w.next(), w.next(), w.next(), w.next())
        else {
            anyhow::bail!("crossed list: four tab fields, got {line:?}");
        };
        by.entry(coin.to_owned()).or_default().push(Send {
            arrive: t.parse().with_context(|| line.to_owned())?,
            sell: sd.parse::<f64>().with_context(|| line.to_owned())? < 0.0,
            price: price.parse().with_context(|| line.to_owned())?,
        });
    }
    Ok(by
        .into_iter()
        .map(|(coin, mut v)| {
            v.sort_by_key(|s| s.arrive);
            (coin, v.into())
        })
        .collect())
}

/// Is a send of side `sd` at `price` arriving at `arrive` in a coin's `list` (sorted by arrival).
#[must_use]
pub fn has(list: &[Send], arrive: i64, sd: f64, price: f64) -> bool {
    let from = list.partition_point(|s| s.arrive < arrive);
    list.iter()
        .skip(from)
        .take_while(|s| s.arrive == arrive)
        .any(|s| s.sell == (sd < 0.0) && (s.price - price).abs() <= price.abs() * 1e-9)
}

/// The process's list, once; returns the number of sends.
///
/// # Errors
/// The file cannot be read or parsed, or a list is already loaded.
pub fn load(path: &Path) -> Result<usize> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let list = parse(&text)?;
    let n = list.values().map(|v| v.len()).sum();
    LIST.set(list)
        .map_err(|_| anyhow::anyhow!("a crossed list is already loaded"))?;
    Ok(n)
}

/// The loaded list's sends of one coin.
#[must_use]
pub fn of(coin: &str) -> Option<Arc<[Send]>> {
    LIST.get().and_then(|l| l.get(coin)).map(Arc::clone)
}

#[cfg(test)]
mod tests {
    use super::{has, parse};

    #[test]
    fn a_send_is_found_by_its_coin_arrival_side_and_price() {
        let l = parse("A\t2200\t1\t94\nA\t2200\t-1\t106\nA\t1000\t1\t5\nB\t3000\t1\t7\n")
            .unwrap_or_default();
        let (a, b) = (l.get("A"), l.get("B"));
        let a = a.map_or(&[][..], |v| &v[..]);
        let b = b.map_or(&[][..], |v| &v[..]);
        assert_eq!((a.len(), b.len()), (3, 1));
        assert!(has(a, 2200, 1.0, 94.0));
        assert!(has(a, 2200, -1.0, 106.0));
        // the same ms, side and price of another coin is not a refusal
        assert!(!has(b, 2200, 1.0, 94.0));
        assert!(!has(a, 2200, -1.0, 94.0));
        assert!(!has(a, 2201, 1.0, 94.0));
        assert!(!has(a, 2200, 1.0, 94.1));
    }

    #[test]
    fn a_line_without_the_coin_is_refused() {
        assert!(parse("2200\t1\t94\n").is_err());
    }
}
