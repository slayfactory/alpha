//! The paired difference of two ways out over the same lots, with the two bands of clusters.

use std::collections::{BTreeMap, HashMap};

use super::Rng;

/// 1 October 2026, days since 1970: the first 3-day block.
const FIRST_DAY: i64 = 20_727;
const BLOCKS: i64 = 27;
const DRAWS: usize = 4_000;
/// $ of one R: the stop of a lot loses 1 % of 500 $.
pub const R_USD: f64 = 5.0;

/// (grid, coin, side, fill time, position, lot)
pub type Key = (u32, String, i8, i64, String, String);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Taken {
    pub usd: f64,
    pub t_out: i64,
    pub how: u8,
}

/// Live less the other way out on one lot the deposit took under either.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub key: Key,
    pub live: Option<Taken>,
    pub other: Option<Taken>,
}

impl Pair {
    pub fn diff(&self) -> f64 {
        self.live.map_or(0.0, |t| t.usd) - self.other.map_or(0.0, |t| t.usd)
    }
}

pub fn pairs(live: &HashMap<Key, Taken>, other: &HashMap<Key, Taken>) -> Vec<Pair> {
    let mut keys: Vec<&Key> = live.keys().chain(other.keys()).collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .map(|k| Pair {
            key: k.clone(),
            live: live.get(k).copied(),
            other: other.get(k).copied(),
        })
        .collect()
}

/// The point and the 95 % band, the wider of the two clusterings, of a value of clusters' (sum, count).
#[derive(Clone, Copy, Debug)]
pub struct Banded {
    pub at: f64,
    pub lo: f64,
    pub hi: f64,
}

fn resample(clusters: &[(f64, f64)], per_lot: bool, scale: f64) -> (f64, f64) {
    let mut rng = Rng::new(1);
    let mut got: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut s, mut n) = (0.0, 0.0);
            for _ in 0..clusters.len() {
                if let Some(c) = clusters.get(rng.below(clusters.len())) {
                    s += c.0;
                    n += c.1;
                }
            }
            if per_lot {
                s / f64::max(n, 1.0)
            } else {
                s * scale
            }
        })
        .collect();
    got.sort_by(f64::total_cmp);
    let at = |q: usize| got.get(DRAWS * q / 1000).copied().unwrap_or(f64::NAN);
    (at(25), at(975))
}

/// `per_lot`: the mean R of a lot; else $ of the grids / `grids`.
pub fn banded(pairs: &[Pair], per_lot: bool, grids: f64) -> Banded {
    let day = |t: i64| t.div_euclid(86_400_000);
    let val = |p: &Pair| if per_lot { p.diff() / R_USD } else { p.diff() };
    let mut coin_days: BTreeMap<(&str, i64), (f64, f64)> = BTreeMap::new();
    let mut blocks: BTreeMap<i64, (f64, f64)> = (0..BLOCKS).map(|b| (b, (0.0, 0.0))).collect();
    let (mut sum, mut n) = (0.0, 0.0);
    for p in pairs {
        let v = val(p);
        sum += v;
        n += 1.0;
        let d = day(p.key.3);
        let c = coin_days.entry((&p.key.1, d)).or_default();
        *c = (c.0 + v, c.1 + 1.0);
        let b = blocks.entry((d - FIRST_DAY).div_euclid(3)).or_default();
        *b = (b.0 + v, b.1 + 1.0);
    }
    let coin_days: Vec<(f64, f64)> = coin_days.into_values().collect();
    let blocks: Vec<(f64, f64)> = blocks.into_values().collect();
    let scale = 1.0 / grids;
    let a = resample(&coin_days, per_lot, scale);
    let b = resample(&blocks, per_lot, scale);
    let wide = if a.1 - a.0 >= b.1 - b.0 { a } else { b };
    Banded {
        at: if per_lot {
            sum / f64::max(n, 1.0)
        } else {
            sum * scale
        },
        lo: wide.0,
        hi: wide.1,
    }
}

/// The page's line: `place` = the share of dealt clocks the live way is above.
pub fn word(d: Banded, place: f64) -> String {
    if d.at > 0.0 && d.lo > 0.0 && place > 0.95 {
        "the colour earns".into()
    } else if d.hi < 0.0 {
        "the colour costs".into()
    } else {
        format!("not decidable, sees {:.0} $", (d.hi - d.lo) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(t: i64) -> Key {
        (0, "A".into(), 1, t, "1".into(), "1".into())
    }

    fn taken(usd: f64) -> Taken {
        Taken {
            usd,
            t_out: 0,
            how: 30,
        }
    }

    #[test]
    fn a_lot_the_deposit_refuses_on_one_side_counts_as_nothing_there() {
        let live = HashMap::from([(lot(1), taken(5.0)), (lot(2), taken(3.0))]);
        let other = HashMap::from([(lot(1), taken(1.0)), (lot(3), taken(2.0))]);
        let p = pairs(&live, &other);
        assert_eq!(p.len(), 3);
        assert!((p.iter().map(Pair::diff).sum::<f64>() - 5.0).abs() < 1e-12);
    }

    #[test]
    fn the_word_needs_the_band_and_the_dealt_clocks() {
        let b = |lo: f64, hi: f64| Banded {
            at: (lo + hi) / 2.0,
            lo,
            hi,
        };
        assert_eq!(word(b(10.0, 30.0), 0.99), "the colour earns");
        assert_eq!(word(b(10.0, 30.0), 0.90), "not decidable, sees 10 $");
        assert_eq!(word(b(-30.0, -10.0), 0.01), "the colour costs");
        assert_eq!(word(b(-10.0, 30.0), 0.99), "not decidable, sees 20 $");
    }
}
