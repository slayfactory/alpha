//! One UTC day of a coin's prints and what a market order finds in it.

pub const BUY: usize = 0;
pub const SELL: usize = 1;
/// A print of our side must stand within this after the send, else there is none.
const WAIT_MS: i64 = 60_000;
/// The $ of a market order are given up after this.
const FILL_MS: i64 = 10_000;

/// The side as an index: `true` = we buy.
pub fn side(buy: bool) -> usize {
    if buy {
        BUY
    } else {
        SELL
    }
}

/// Prints of one day in the order of the tape.
#[derive(Default)]
pub struct Day {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    /// the taker sold
    pub sell: Vec<bool>,
    pub usd: Vec<f64>,
}

impl Day {
    /// The first place at or after `x`.
    pub fn at(&self, x: i64) -> usize {
        self.t.partition_point(|&y| y < x)
    }

    /// The last price printed at or before `x`.
    pub fn last(&self, x: i64) -> f64 {
        self.at(x + 1)
            .checked_sub(1)
            .and_then(|i| self.p.get(i))
            .copied()
            .unwrap_or(f64::NAN)
    }

    fn prints(&self, from: usize) -> impl Iterator<Item = (i64, f64, bool, f64)> + '_ {
        let t = self.t.get(from..).unwrap_or(&[]);
        let p = self.p.get(from..).unwrap_or(&[]);
        let s = self.sell.get(from..).unwrap_or(&[]);
        let u = self.usd.get(from..).unwrap_or(&[]);
        t.iter()
            .zip(p)
            .zip(s)
            .zip(u)
            .map(|(((&t, &p), &s), &u)| (t, p, s, u))
    }

    /// The first price of our side's taker at or after `x`.
    pub fn first(&self, x: i64, buy: bool) -> f64 {
        self.prints(self.at(x))
            .take_while(|k| k.0 <= x + WAIT_MS)
            .find(|k| k.2 != buy)
            .map_or(f64::NAN, |k| k.1)
    }

    /// The mean price of the first `want` $ of our side's takers from `x` on and the ms until the last of them; `None` when 10 s do not
    /// bring them.
    pub fn vwap(&self, x: i64, buy: bool, want: f64) -> Option<(f64, i64)> {
        let (mut usd, mut qty) = (0.0, 0.0);
        for (t, p, sell, u) in self.prints(self.at(x)).take_while(|k| k.0 < x + FILL_MS) {
            if sell != buy {
                let take = u.min(want - usd);
                usd += take;
                qty += take / p;
                if usd >= want - 0.01 {
                    return Some((usd / qty, t - x));
                }
            }
        }
        None
    }

    /// $ of the takers of `[a, b)`, buyers and sellers.
    pub fn usd_between(&self, a: i64, b: i64) -> [f64; 2] {
        let mut out = [0.0; 2];
        for (_, _, sell, u) in self.prints(self.at(a)).take_while(|k| k.0 < b) {
            if let Some(v) = out.get_mut(side(!sell)) {
                *v += u;
            }
        }
        out
    }

    /// The lowest and the highest price of `[a, b)`, `NaN` with no print.
    pub fn range(&self, a: i64, b: i64) -> (f64, f64) {
        self.prints(self.at(a))
            .take_while(|k| k.0 < b)
            .fold((f64::NAN, f64::NAN), |(lo, hi), k| {
                (lo.min(k.1), hi.max(k.1))
            })
    }
}
