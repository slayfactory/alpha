//! Bands: whole units (coins, 3-day blocks) drawn again with replacement.

use std::collections::BTreeMap;

const DRAWS: usize = 4_000;

pub fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

fn draws(len: usize, mut each: impl FnMut(&[usize]) -> f64) -> (f64, f64) {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let n = u64::try_from(len.max(1)).unwrap_or(1);
    let mut picked = vec![0; len];
    let mut out: Vec<f64> = (0..DRAWS)
        .map(|_| {
            for p in &mut picked {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *p = usize::try_from(state % n).unwrap_or(0);
            }
            each(&picked)
        })
        .filter(|x| x.is_finite())
        .collect();
    out.sort_by(f64::total_cmp);
    let q = |permille: usize| {
        out.get(out.len().saturating_sub(1) * permille / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (q(25), q(975))
}

/// The 95 % band of a sum of units.
pub fn of_sum<K>(units: &BTreeMap<K, f64>) -> (f64, f64) {
    let v: Vec<f64> = units.values().copied().collect();
    draws(v.len(), |p| p.iter().filter_map(|&i| v.get(i)).sum())
}

/// Lots of two sides, by the unit drawn (a coin) and the stratum inside which the sides are compared.
#[derive(Default)]
pub struct Sides {
    /// unit -> stratum -> [n of A, sum of A, n of B, sum of B]
    units: BTreeMap<String, BTreeMap<String, [f64; 4]>>,
}

/// A less B of the means inside each stratum that has both, weighted by n(A) n(B) / (n(A) + n(B)); with one stratum, the plain difference.
fn less(strata: &[[f64; 4]]) -> (f64, f64, f64) {
    let (mut a, mut b, mut w) = (0.0, 0.0, 0.0);
    for &[na, sa, nb, sb] in strata {
        if na > 0.0 && nb > 0.0 {
            let k = na * nb / (na + nb);
            a += k * sa / na;
            b += k * sb / nb;
            w += k;
        }
    }
    (a / w, b / w, (a - b) / w)
}

pub struct Gap {
    /// lots of A and of B in the strata that have both
    pub n_a: f64,
    pub n_b: f64,
    pub a: f64,
    pub b: f64,
    pub diff: f64,
    pub lo: f64,
    pub hi: f64,
}

impl Sides {
    pub fn put(&mut self, unit: &str, stratum: &str, side_a: bool, value: f64) {
        let x = self
            .units
            .entry(unit.to_string())
            .or_default()
            .entry(stratum.to_string())
            .or_default();
        let at = if side_a {
            [1.0, value, 0.0, 0.0]
        } else {
            [0.0, 0.0, 1.0, value]
        };
        for (x, y) in x.iter_mut().zip(at) {
            *x += y;
        }
    }

    /// Only the units that have lots on both sides.
    pub fn paired(mut self) -> Self {
        self.units.retain(|_, s| {
            s.values().any(|x| x.first().is_some_and(|&n| n > 0.0))
                && s.values().any(|x| x.get(2).is_some_and(|&n| n > 0.0))
        });
        self
    }

    pub fn units(&self) -> usize {
        self.units.len()
    }

    pub fn gap(&self) -> Gap {
        let mut ids: BTreeMap<&str, usize> = BTreeMap::new();
        for s in self.units.values().flat_map(BTreeMap::keys) {
            let next = ids.len();
            ids.entry(s).or_insert(next);
        }
        let units: Vec<Vec<(usize, [f64; 4])>> = self
            .units
            .values()
            .map(|u| {
                u.iter()
                    .filter_map(|(s, x)| Some((*ids.get(s.as_str())?, *x)))
                    .collect()
            })
            .collect();
        let mut sum = vec![[0.0; 4]; ids.len()];
        let mut add = |picked: &mut dyn Iterator<Item = usize>| {
            sum.iter_mut().for_each(|x| *x = [0.0; 4]);
            for u in picked.filter_map(|i| units.get(i)) {
                for &(s, x) in u {
                    if let Some(to) = sum.get_mut(s) {
                        to.iter_mut().zip(x).for_each(|(a, b)| *a += b);
                    }
                }
            }
            sum.clone()
        };
        let all = add(&mut (0..units.len()));
        let (a, b, diff) = less(&all);
        let both = |k: usize| {
            all.iter()
                .filter(|x| {
                    x.first().is_some_and(|&n| n > 0.0) && x.get(2).is_some_and(|&n| n > 0.0)
                })
                .filter_map(|x| x.get(k))
                .sum()
        };
        let (lo, hi) = draws(units.len(), |p| less(&add(&mut p.iter().copied())).2);
        Gap {
            n_a: both(0),
            n_b: both(2),
            a,
            b,
            diff,
            lo,
            hi,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_is_taken_inside_the_strata() {
        let mut s = Sides::default();
        for (stratum, a, b) in [("low", 2.0, 1.0), ("high", 12.0, 11.0)] {
            s.put("X", stratum, true, a);
            s.put("X", stratum, false, b);
        }
        s.put("Y", "low", true, 100.0);
        let s = s.paired();
        let g = s.gap();
        assert_eq!((s.units(), g.n_a, g.n_b), (1, 2.0, 2.0));
        assert!((g.diff - 1.0).abs() < 1e-12, "{}", g.diff);
    }
}
