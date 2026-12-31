//! Raw prints -> the exchange's aggregate prints. The backtest's step list is counted on aggregate trades (the tick store), the
//! feed hears raw ones; the 80 % rule of spec 1.1 weighs prints, so it is fed the joined ones. The exchange's rule (USD-M
//! "Aggregate Trade Streams" / "Compressed Aggregate Trades List"): fills of one price and one taking side within 100 ms are one
//! record; insurance-fund and ADL trades are not joined in (they are dropped before this).

use alpha_bot::types::Px;

/// The window, from the first fill of the record.
pub const JOIN_MS: i64 = 100;

#[derive(Clone, Copy, Default)]
pub struct Join {
    px: Px,
    taker_buy: bool,
    first_ms: i64,
    last_id: u64,
}

impl Join {
    /// Takes one raw print of a coin, in id order; `true` = it starts a new aggregate record.
    pub fn starts(&mut self, px: Px, taker_buy: bool, t_ms: i64, id: u64) -> bool {
        let same = self.last_id != 0
            && id == self.last_id + 1
            && px == self.px
            && taker_buy == self.taker_buy
            && t_ms - self.first_ms < JOIN_MS;
        self.last_id = id;
        if !same {
            (self.px, self.taker_buy, self.first_ms) = (px, taker_buy, t_ms);
        }
        !same
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_price_one_side_within_100_ms() {
        let mut j = Join::default();
        assert!(j.starts(5, true, 1000, 1));
        assert!(!j.starts(5, true, 1099, 2));
        assert!(j.starts(5, true, 1100, 3), "100 ms after the first");
        assert!(j.starts(6, true, 1100, 4), "another price");
        assert!(j.starts(6, false, 1100, 5), "another side");
        assert!(j.starts(6, false, 1101, 7), "a hole in the ids");
    }
}
