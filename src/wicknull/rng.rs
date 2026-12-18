//! numpy's `np.random.default_rng(seed)` (PCG64 over a `SeedSequence`) in Rust, bit for bit, so the null draws of the Python pass (`wick_p1r2_agg.null_draws`: `rng.random(n)` per draw, seed 7)
//! are reproduced exactly and a draw `k` can start at its own place of the stream (`advance`), which lets the draws run on several threads without changing a single number.
//!
//! * `SeedSequence(int)`: the entropy `[seed]` is mixed into a pool of four `u32` (`mix_entropy`), four `u64` words are generated from it (`generate_state`);
//! * `PCG64`: the 128-bit LCG with the multiplier below, `state` / `inc` seeded by `pcg_setseq_128_srandom_r`; the output of a step is XSL-RR 128/64 of the NEW state;
//! * `Generator.random()`: `(next_u64 >> 11) / 2^53`.

use crate::wickwalk::num::f64_from_u64;

const INIT_A: u32 = 0x43b0_d7e5;
const MULT_A: u32 = 0x931e_8875;
const INIT_B: u32 = 0x8b51_f9dd;
const MULT_B: u32 = 0x58f3_8ded;
const MIX_MULT_L: u32 = 0xca01_f9dd;
const MIX_MULT_R: u32 = 0x4973_f715;
const XSHIFT: u32 = 16;
const PCG_MULT: u128 = 0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645;

fn hashmix(value: u32, hash_const: &mut u32) -> u32 {
    let mut v = value ^ *hash_const;
    *hash_const = hash_const.wrapping_mul(MULT_A);
    v = v.wrapping_mul(*hash_const);
    v ^ (v >> XSHIFT)
}

fn mix(x: u32, y: u32) -> u32 {
    let r = MIX_MULT_L
        .wrapping_mul(x)
        .wrapping_sub(MIX_MULT_R.wrapping_mul(y));
    r ^ (r >> XSHIFT)
}

/// `SeedSequence(entropy).generate_state(4, np.uint64)` for an entropy given as `u32` words (an int seed below 2^32 is one word).
pub fn seed_sequence_state(entropy: &[u32]) -> [u64; 4] {
    let mut pool = [0u32; 4];
    let mut hc = INIT_A;
    for (i, p) in pool.iter_mut().enumerate() {
        *p = hashmix(entropy.get(i).copied().unwrap_or(0), &mut hc);
    }
    for i_src in 0..4 {
        for i_dst in 0..4 {
            if i_src != i_dst {
                let v = hashmix(pool.get(i_src).copied().unwrap_or(0), &mut hc);
                if let Some(p) = pool.get_mut(i_dst) {
                    *p = mix(*p, v);
                }
            }
        }
    }
    for &e in entropy.iter().skip(4) {
        for p in &mut pool {
            let v = hashmix(e, &mut hc);
            *p = mix(*p, v);
        }
    }
    let mut words32 = [0u32; 8];
    let mut hc = INIT_B;
    for (i, w) in words32.iter_mut().enumerate() {
        let mut d = pool.get(i % 4).copied().unwrap_or(0);
        d ^= hc;
        hc = hc.wrapping_mul(MULT_B);
        d = d.wrapping_mul(hc);
        d ^= d >> XSHIFT;
        *w = d;
    }
    let mut out = [0u64; 4];
    for (o, w) in out.iter_mut().zip(words32.chunks_exact(2)) {
        if let [lo, hi] = w {
            *o = u64::from(*lo) | (u64::from(*hi) << 32);
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Pcg64 {
    state: u128,
    inc: u128,
}

impl Pcg64 {
    /// `np.random.PCG64(seed)` / `np.random.default_rng(seed)` for an int seed below 2^32.
    pub fn new(seed: u32) -> Self {
        let w = seed_sequence_state(&[seed]);
        let [w0, w1, w2, w3] = w;
        let init_state = (u128::from(w0) << 64) | u128::from(w1);
        let init_seq = (u128::from(w2) << 64) | u128::from(w3);
        let mut r = Pcg64 {
            state: 0,
            inc: (init_seq << 1) | 1,
        };
        r.step();
        r.state = r.state.wrapping_add(init_state);
        r.step();
        r
    }

    #[inline]
    fn step(&mut self) {
        self.state = self.state.wrapping_mul(PCG_MULT).wrapping_add(self.inc);
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let s = self.state;
        let hi = u64::try_from(s >> 64).unwrap_or(0);
        let lo = u64::try_from(s & u128::from(u64::MAX)).unwrap_or(0);
        (hi ^ lo).rotate_right(u32::try_from(s >> 122).unwrap_or(0))
    }

    /// `Generator.random()`: a double in `[0, 1)` with 53 random bits.
    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        f64_from_u64(self.next_u64() >> 11) * (1.0 / 9_007_199_254_740_992.0)
    }

    /// `BitGenerator.advance(delta)`: skip `delta` outputs (the LCG jump-ahead, O(log delta)).
    pub fn advance(&mut self, delta: u64) {
        let mut acc_mult: u128 = 1;
        let mut acc_plus: u128 = 0;
        let mut cur_mult = PCG_MULT;
        let mut cur_plus = self.inc;
        let mut d = delta;
        while d > 0 {
            if d & 1 == 1 {
                acc_mult = acc_mult.wrapping_mul(cur_mult);
                acc_plus = acc_plus.wrapping_mul(cur_mult).wrapping_add(cur_plus);
            }
            cur_plus = cur_mult.wrapping_add(1).wrapping_mul(cur_plus);
            cur_mult = cur_mult.wrapping_mul(cur_mult);
            d >>= 1;
        }
        self.state = acc_mult.wrapping_mul(self.state).wrapping_add(acc_plus);
    }
}
