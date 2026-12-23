//! PS-1513's name table (Binance to Bybit) and the unit a name prices in: `1000PEPEUSDT` quotes a thousand coins, `SHIB1000USDT` too.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;

pub struct Names {
    by_binance: HashMap<String, String>,
}

impl Names {
    /// `bybit \t binance` lines.
    pub fn read(path: &Path) -> Result<Names> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        Ok(Names {
            by_binance: text
                .lines()
                .filter_map(|l| l.split_once('\t'))
                .map(|(by, bn)| (bn.trim().to_string(), by.trim().to_string()))
                .collect(),
        })
    }
}

#[must_use]
pub fn to_bybit(names: &Names, binance: &str) -> Option<String> {
    names.by_binance.get(binance).cloned()
}

/// How many coins one quoted unit of the contract is: a round number (1 000 and more) written at the start or at the end of the base.
#[must_use]
pub fn unit(sym: &str) -> f64 {
    let base = sym.strip_suffix("USDT").unwrap_or(sym);
    let head: String = base.chars().take_while(char::is_ascii_digit).collect();
    let tail: String = base
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    [head, tail]
        .iter()
        .filter_map(|d| d.parse::<u64>().ok())
        .find(|&n| n >= 1_000 && is_power_of_ten(n))
        .map_or(1.0, |n| n as f64)
}

fn is_power_of_ten(mut n: u64) -> bool {
    while n.is_multiple_of(10) {
        n /= 10;
    }
    n == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_units_of_the_table() {
        for (sym, n) in [
            ("1000PEPEUSDT", 1_000.0),
            ("1000000MOGUSDT", 1_000_000.0),
            ("10000SATSUSDT", 10_000.0),
            ("SHIB1000USDT", 1_000.0),
            ("TAGUSDT", 1.0),
            ("0GUSDT", 1.0),
            ("1INCHUSDT", 1.0),
            ("4USDT", 1.0),
        ] {
            assert!((unit(sym) - n).abs() < 1e-9, "{sym} {}", unit(sym));
        }
    }
}
