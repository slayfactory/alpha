//! Trade ids of one coin: a print counts once, when first heard; the ids have no holes, so a jump is a hole of the feed.

const WORDS: usize = 64;
/// How far behind the newest id a late print is still told from a second hearing.
pub const WINDOW: u64 = WORDS as u64 * 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// Newer than all before; `gap` ids between the last one and this have not been heard.
    New { gap: u64 },
    /// One of a hole, filled now.
    Late,
    /// Heard before, or older than the window.
    Again,
}

#[derive(Clone, Copy)]
pub struct Ids {
    high: u64,
    /// Lowest id ever taken: nothing below it was counted as a hole.
    low: u64,
    bits: [u64; WORDS],
}

impl Default for Ids {
    fn default() -> Self {
        Ids {
            high: 0,
            low: 0,
            bits: [0; WORDS],
        }
    }
}

impl Ids {
    fn word(&mut self, id: u64) -> (&mut u64, u64) {
        let n = (id % WINDOW) as usize;
        // `n / 64 < WORDS` by the modulus; the mask lets the compiler see it.
        (&mut self.bits[(n / 64) & (WORDS - 1)], 1 << (n % 64))
    }

    pub fn see(&mut self, id: u64) -> Seen {
        if self.high == 0 {
            (self.high, self.low) = (id, id);
            let (w, b) = self.word(id);
            *w |= b;
            return Seen::New { gap: 0 };
        }
        if id > self.high {
            let gap = id - self.high - 1;
            if gap >= WINDOW {
                self.bits = [0; WORDS];
            } else {
                for i in self.high + 1..id {
                    let (w, b) = self.word(i);
                    *w &= !b;
                }
            }
            self.high = id;
            let (w, b) = self.word(id);
            *w |= b;
            return Seen::New { gap };
        }
        if id < self.low || self.high - id >= WINDOW {
            return Seen::Again;
        }
        let (w, b) = self.word(id);
        if *w & b != 0 {
            Seen::Again
        } else {
            *w |= b;
            Seen::Late
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_and_holes() {
        let mut i = Ids::default();
        assert_eq!(i.see(100), Seen::New { gap: 0 });
        assert_eq!(i.see(100), Seen::Again);
        assert_eq!(i.see(101), Seen::New { gap: 0 });
        assert_eq!(i.see(104), Seen::New { gap: 2 });
        assert_eq!(i.see(102), Seen::Late);
        assert_eq!(i.see(102), Seen::Again);
        assert_eq!(i.see(103), Seen::Late);
        // An id from before the first one heard was never a hole.
        assert_eq!(i.see(99), Seen::Again);
    }

    #[test]
    fn a_jump_past_the_window_and_the_ring_turning() {
        let mut i = Ids::default();
        i.see(10);
        assert_eq!(i.see(10 + WINDOW), Seen::New { gap: WINDOW - 1 });
        assert_eq!(i.see(11 + WINDOW), Seen::New { gap: 0 });
        assert_eq!(i.see(11), Seen::Again);
        assert_eq!(i.see(12), Seen::Late);
        // The slot of id 10 + WINDOW is used again by a later id and starts clean.
        let mut j = Ids::default();
        j.see(1);
        for id in 2..=WINDOW + 5 {
            assert_eq!(j.see(id), Seen::New { gap: 0 });
        }
        assert_eq!(j.see(WINDOW + 8), Seen::New { gap: 2 });
        assert_eq!(j.see(WINDOW + 6), Seen::Late);
    }
}
