//! TK-1125 / H-553 (PS-1560, `kb/task/TK-1125/exit-clock-draft.md`): does the exit by the MACD colour earn anything, or is it a clock.
//! `make` writes the stored lots of the live cell with other ways out (clocks, dealt clocks, his 2/39/15) as run directories; the stored
//! walk and reader price them (`tools/p42/tk1125/exit_clock.sh`); `read` sets them against the live one; `look` draws ten lots.
//! The clock is a placebo, never a rule.

pub mod colour;
pub mod exit;
pub mod look;
pub mod make;
pub mod read;
pub mod stats;

/// `splitmix64`: the deals and the resampling draw the same numbers on every run.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    /// A number under `n` (0 when `n` is 0).
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        usize::try_from(z % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}
