//! Bands by whole clusters: sums a cluster are dealt, 4 000 draws, seed 1; of the two clusterings (coin-days, 3-day blocks) the wider
//! band is kept for each number.

use super::{n, DRAWS};
use std::collections::BTreeMap;

/// The sums of one item, under its two cluster names.
pub(crate) struct Item {
    pub day: String,
    pub block: i64,
    pub sums: Vec<f64>,
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let m = u64::try_from(count.max(1)).unwrap_or(1);
        usize::try_from(self.0 % m).unwrap_or(0)
    }
}

/// One number with its draws of the wider clustering (sorted).
#[derive(Clone, Debug, Default)]
pub(crate) struct Est {
    pub point: f64,
    pub draws: Vec<f64>,
}

impl Est {
    /// The percentile band that leaves `alpha` outside.
    pub fn band(&self, alpha: f64) -> (f64, f64) {
        let last = self.draws.len().saturating_sub(1);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let at = |q: f64| (last as f64 * q).round() as usize;
        let get = |q: f64| self.draws.get(at(q)).copied().unwrap_or(f64::NAN);
        (get(alpha / 2.0), get(1.0 - alpha / 2.0))
    }

    /// The standard error of the draws.
    pub fn se(&self) -> f64 {
        let k = n(self.draws.len());
        let mean = self.draws.iter().sum::<f64>() / k;
        (self.draws.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (k - 1.0)).sqrt()
    }

    /// Two-sided p against `null`, from the draws.
    pub fn p(&self, null: f64) -> f64 {
        if self.draws.is_empty() {
            return f64::NAN;
        }
        let k = n(self.draws.len());
        let below = n(self.draws.iter().filter(|x| **x <= null).count()) / k;
        let above = n(self.draws.iter().filter(|x| **x >= null).count()) / k;
        (2.0 * below.min(above)).clamp(1.0 / k, 1.0)
    }

    pub fn text(&self) -> String {
        let (lo, hi) = self.band(0.05);
        format!("{:+.3} [{lo:+.3}; {hi:+.3}]", self.point)
    }
}

fn add(to: &mut [f64], x: &[f64]) {
    for (a, b) in to.iter_mut().zip(x) {
        *a += b;
    }
}

/// `stat` of the summed items and its draws by each clustering; per number the wider 95 % band wins.
pub(crate) fn boot(items: &[Item], stat: impl Fn(&[f64]) -> Vec<f64>) -> Vec<Est> {
    let width = items.first().map_or(0, |i| i.sums.len());
    let mut total = vec![0.0; width];
    for i in items {
        add(&mut total, &i.sums);
    }
    let mut out: Vec<Est> = stat(&total)
        .into_iter()
        .map(|point| Est {
            point,
            draws: Vec::new(),
        })
        .collect();
    for by_block in [false, true] {
        let mut groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for i in items {
            let key = if by_block {
                format!("{:05}", i.block)
            } else {
                i.day.clone()
            };
            add(
                groups.entry(key).or_insert_with(|| vec![0.0; width]),
                &i.sums,
            );
        }
        let groups: Vec<Vec<f64>> = groups.into_values().collect();
        let mut rng = Rng(1);
        let mut draws: Vec<Vec<f64>> = out.iter().map(|_| Vec::with_capacity(DRAWS)).collect();
        for _ in 0..DRAWS {
            let mut sum = vec![0.0; width];
            for _ in 0..groups.len() {
                if let Some(g) = groups.get(rng.below(groups.len())) {
                    add(&mut sum, g);
                }
            }
            for (d, x) in draws.iter_mut().zip(stat(&sum)) {
                if x.is_finite() {
                    d.push(x);
                }
            }
        }
        for (e, mut d) in out.iter_mut().zip(draws) {
            d.sort_by(f64::total_cmp);
            let new = Est {
                point: e.point,
                draws: d,
            };
            let span = |x: &Est| {
                let (lo, hi) = x.band(0.05);
                hi - lo
            };
            if e.draws.is_empty() || span(&new) > span(e) {
                *e = new;
            }
        }
    }
    out
}
