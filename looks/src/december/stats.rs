//! Ranks, a moving-block band and a seeded generator for `december`.

use alpha::wickwalk::num::{f64_from_usize, usize_from_f64};

/// splitmix64: the draws repeat from the seed.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        let n = u64::try_from(n.max(1)).unwrap_or(u64::MAX);
        usize::try_from(self.next() % n).unwrap_or(0)
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / f64_from_usize(v.len())
}

/// Linear interpolation between the order statistics; NaN of an empty set.
pub fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(f64::total_cmp);
    let Some(last) = s.len().checked_sub(1) else {
        return f64::NAN;
    };
    let at = q * f64_from_usize(last);
    let (a, b) = (s[usize_from_f64(at.floor())], s[usize_from_f64(at.ceil())]);
    a + (b - a) * (at - at.floor())
}

/// Ranks from 1, ties share the mean rank.
pub fn ranks(x: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..x.len()).collect();
    order.sort_by(|&a, &b| x[a].total_cmp(&x[b]));
    let mut out = vec![0.0; x.len()];
    let mut i = 0;
    while i < order.len() {
        let mut j = i;
        while j + 1 < order.len() && x[order[j + 1]].total_cmp(&x[order[i]]).is_eq() {
            j += 1;
        }
        for &k in &order[i..=j] {
            out[k] = f64_from_usize(i + j) / 2.0 + 1.0;
        }
        i = j + 1;
    }
    out
}

pub fn pearson(a: &[f64], b: &[f64]) -> f64 {
    if a.len() < 3 {
        return f64::NAN;
    }
    let (ma, mb) = (mean(a), mean(b));
    let (mut s, mut x, mut y) = (0.0, 0.0, 0.0);
    for (p, q) in a.iter().zip(b) {
        s += (p - ma) * (q - mb);
        x += (p - ma) * (p - ma);
        y += (q - mb) * (q - mb);
    }
    s / (x * y).sqrt()
}

/// Spearman over the pairs where both are numbers.
pub fn spearman(x: &[f64], y: &[f64]) -> f64 {
    let (a, b): (Vec<f64>, Vec<f64>) = x
        .iter()
        .zip(y)
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .map(|(a, b)| (*a, *b))
        .unzip();
    pearson(&ranks(&a), &ranks(&b))
}

/// The 95 % band of Spearman by circular moving blocks of `block` rows.
pub fn block_band(x: &[f64], y: &[f64], block: usize, draws: usize, seed: u64) -> (f64, f64) {
    let n = x.len();
    let mut rng = Rng(seed);
    let mut out = Vec::with_capacity(draws);
    let (mut a, mut b) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..draws {
        a.clear();
        b.clear();
        while a.len() < n {
            let at = rng.below(n);
            for k in 0..block.min(n - a.len()) {
                a.push(x[(at + k) % n]);
                b.push(y[(at + k) % n]);
            }
        }
        out.push(spearman(&a, &b));
    }
    (quantile(&out, 0.025), quantile(&out, 0.975))
}
