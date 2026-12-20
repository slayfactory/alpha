//! Sobol points with a random digital shift (TK-1125 retune, SPEC v4 § 2: the crossed screening design).
//!
//! Direction numbers: dimension 1 is the van der Corput sequence (every `m` is 1); dimensions 2..=15 use the primitive polynomials and the initial direction numbers of the Joe-Kuo table (new-joe-kuo-6.21201) as the registration
//! records them (the tests check that every polynomial is primitive over GF(2), that every initial number is odd and below 2^k, and that each dimension puts the first 2^k points one per stratum of 2^-k; the initial numbers
//! themselves are the table's values as written here, so a slip in one of them would only make that dimension's projections less even, never invalid). Randomisation: every dimension is XORed with its own 32-bit shift drawn
//! from `splitmix64(seed + dimension)`; a digital shift keeps the net property of every power-of-two block, so 512 entry points and 32 filter points stay balanced on every axis whose level count divides them.
//! Point `i` is the XOR of the direction numbers over the set bits of `i` (no Gray code): the set of the first `2^k` points is the same as the Gray-coded sequence's.

use anyhow::{bail, Result};

/// The most dimensions the table holds.
pub const MAX_DIM: usize = 15;
const BITS: usize = 32;

/// `(degree s, coefficient a, initial m_1..m_s)` of the dimensions 2..=15.
const JK: [(usize, u32, [u32; 6]); 14] = [
    (1, 0, [1, 0, 0, 0, 0, 0]),
    (2, 1, [1, 3, 0, 0, 0, 0]),
    (3, 1, [1, 3, 1, 0, 0, 0]),
    (3, 2, [1, 1, 1, 0, 0, 0]),
    (4, 1, [1, 1, 3, 3, 0, 0]),
    (4, 4, [1, 3, 5, 13, 0, 0]),
    (5, 2, [1, 1, 5, 5, 17, 0]),
    (5, 4, [1, 1, 5, 5, 5, 0]),
    (5, 7, [1, 1, 7, 11, 19, 0]),
    (5, 11, [1, 1, 5, 1, 1, 0]),
    (5, 13, [1, 1, 1, 3, 11, 0]),
    (5, 14, [1, 3, 5, 5, 31, 0]),
    (6, 1, [1, 3, 3, 9, 7, 49]),
    (6, 13, [1, 1, 1, 15, 21, 21]),
];

pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The direction numbers `V[1..=32]` of dimension `d` (1-based), left-aligned in 32 bits.
fn directions(d: usize) -> Result<[u32; BITS]> {
    let mut v = [0u32; BITS];
    if d == 1 {
        for (j, slot) in v.iter_mut().enumerate() {
            *slot = 1u32 << (BITS - 1 - j);
        }
        return Ok(v);
    }
    let Some(&(s, a, m)) = d.checked_sub(2).and_then(|k| JK.get(k)) else {
        bail!("sobol: dimension {d} is not in the table (1..={MAX_DIM})");
    };
    for j in 0..s {
        let mj = m.get(j).copied().unwrap_or(1);
        if let Some(slot) = v.get_mut(j) {
            *slot = mj << (BITS - 1 - j);
        }
    }
    for j in s..BITS {
        let mut x = v.get(j - s).copied().unwrap_or(0);
        x ^= x >> s;
        for k in 1..s {
            if (a >> (s - 1 - k)) & 1 == 1 {
                x ^= v.get(j - k).copied().unwrap_or(0);
            }
        }
        if let Some(slot) = v.get_mut(j) {
            *slot = x;
        }
    }
    Ok(v)
}

/// A randomly shifted Sobol sequence in `dim` dimensions.
pub struct Sobol {
    v: Vec<[u32; BITS]>,
    shift: Vec<u32>,
}

impl Sobol {
    pub fn new(dim: usize, seed: u64) -> Result<Sobol> {
        if dim == 0 || dim > MAX_DIM {
            bail!("sobol: {dim} dimensions, 1..={MAX_DIM}");
        }
        let mut v = Vec::with_capacity(dim);
        let mut shift = Vec::with_capacity(dim);
        for d in 1..=dim {
            v.push(directions(d)?);
            let r = splitmix64(seed.wrapping_add(u64::try_from(d).unwrap_or(0)));
            shift.push(u32::try_from(r >> 32).unwrap_or(0));
        }
        Ok(Sobol { v, shift })
    }

    pub fn dim(&self) -> usize {
        self.v.len()
    }

    /// Point `i` in `[0, 1)^dim`.
    pub fn point(&self, i: u32) -> Vec<f64> {
        self.v
            .iter()
            .zip(&self.shift)
            .map(|(dir, &sh)| {
                let mut x = sh;
                for (j, &vj) in dir.iter().enumerate() {
                    if (i >> j) & 1 == 1 {
                        x ^= vj;
                    }
                }
                f64::from(x) / 4_294_967_296.0
            })
            .collect()
    }
}

/// The level of a uniform `u` on an axis of `n` levels: `floor(u n)`, clamped to the last level.
pub fn level_of(u: f64, n: usize) -> usize {
    let k = crate::wickwalk::num::usize_from_f64(u * crate::wickwalk::num::f64_from_usize(n));
    k.min(n.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// x^s + a_1 x^(s-1) + ... + a_(s-1) x + 1 as a bit mask (bit i = the coefficient of x^i), `a` read MSB first.
    fn poly(s: usize, a: u32) -> u64 {
        let mut p = (1u64 << s) | 1;
        for k in 1..s {
            if (a >> (s - 1 - k)) & 1 == 1 {
                p |= 1u64 << (s - k);
            }
        }
        p
    }

    fn mulx_mod(x: u64, p: u64, s: usize) -> u64 {
        let y = x << 1;
        if (y >> s) & 1 == 1 {
            y ^ p
        } else {
            y
        }
    }

    #[test]
    fn every_polynomial_is_primitive() {
        for &(s, a, _) in &JK {
            let p = poly(s, a);
            let mut x = 1u64;
            let mut order = 0u64;
            loop {
                x = mulx_mod(x, p, s);
                order += 1;
                if x == 1 || order > (1u64 << s) {
                    break;
                }
            }
            assert_eq!(
                order,
                (1u64 << s) - 1,
                "degree {s} a {a}: x has order {order}"
            );
        }
    }

    #[test]
    fn initial_numbers_are_odd_and_in_range() {
        for &(s, _, m) in &JK {
            for (k, &mk) in m.iter().take(s).enumerate() {
                assert_eq!(mk % 2, 1, "m_{} even", k + 1);
                assert!(mk < (1u32 << (k + 1)), "m_{} = {mk} too large", k + 1);
            }
        }
    }

    #[test]
    fn each_dimension_puts_one_point_per_stratum() {
        let sb = Sobol::new(MAX_DIM, 7).unwrap();
        for k in [3u32, 5, 9] {
            let n = 1usize << k;
            for d in 0..MAX_DIM {
                let mut seen = vec![false; n];
                for i in 0..n {
                    let p = sb.point(u32::try_from(i).unwrap());
                    let l = level_of(p[d], n);
                    assert!(!seen[l], "dimension {d}, 2^{k} points: stratum {l} twice");
                    seen[l] = true;
                }
            }
        }
    }

    #[test]
    fn the_shift_is_deterministic_and_seed_dependent() {
        let a = Sobol::new(5, 1125002).unwrap();
        let b = Sobol::new(5, 1125002).unwrap();
        let c = Sobol::new(5, 1125003).unwrap();
        assert_eq!(a.point(11), b.point(11));
        assert_ne!(a.point(11), c.point(11));
        assert!(a.point(11).iter().all(|u| (0.0..1.0).contains(u)));
    }

    #[test]
    fn balanced_two_level_axis() {
        let sb = Sobol::new(15, 1125001).unwrap();
        let ones = (0..512u32)
            .filter(|&i| level_of(sb.point(i)[0], 2) == 1)
            .count();
        assert_eq!(ones, 256);
    }
}
