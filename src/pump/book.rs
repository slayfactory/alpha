//! Binance USDT-M L2 book on a dense tick grid (TK-965).
//!
//! Not `book::Book`: that one follows Bybit's chain rule (`u = prev + 1`, restart at `u = 1`) and a 256-level sorted vector;
//! Binance futures diffs chain by `pu = previous u`, the hourly snapshot carries ≈ 1,000 levels and a pump moves the price ×10,
//! so levels live in a dense array indexed by tick (O(1) set, best price kept incrementally). Two occupancy bitmaps (one bit
//! per tick, set when the quantity is non-zero) let every scan skip the empty ticks 64 at a time; the scans visit the occupied
//! ticks in the same order as the plain loops did, so every sum is bit-identical.

/// Smallest set bit at or after `from` (< `n`).
#[inline]
fn next_set(occ: &[u64], from: usize, n: usize) -> Option<usize> {
    if from >= n {
        return None;
    }
    let mut w = from >> 6;
    let mut bits = occ[w] & (!0u64 << (from & 63));
    loop {
        if bits != 0 {
            let i = (w << 6) + bits.trailing_zeros() as usize;
            return (i < n).then_some(i);
        }
        w += 1;
        if w >= occ.len() {
            return None;
        }
        bits = occ[w];
    }
}

/// Largest set bit at or before `from` (< n).
#[inline]
fn prev_set(occ: &[u64], from: usize) -> Option<usize> {
    let mut w = from >> 6;
    let sh = from & 63;
    let mut bits = occ[w] & (!0u64 >> (63 - sh));
    loop {
        if bits != 0 {
            return Some((w << 6) + 63 - bits.leading_zeros() as usize);
        }
        if w == 0 {
            return None;
        }
        w -= 1;
        bits = occ[w];
    }
}

/// Book state. Prices are ticks (`price_e8 / step_e8`), quantities `qty_e8`.
#[derive(Debug, Clone)]
pub struct DenseBook {
    pub step_e8: i64,
    bid: Vec<i64>,
    ask: Vec<i64>,
    bid_occ: Vec<u64>,
    ask_occ: Vec<u64>,
    bb: i64,
    ba: i64,
    last_u: i64,
    synced: bool,
    /// The book is unverified from a chain break until the next snapshot.
    pub verified: bool,
    pub breaks: u64,
    pub snaps: u64,
    pub crossed: u64,
    in_snap: bool,
    /// Bumped by every message start and every row: equal versions = equal book (for memoised derived values).
    pub version: u64,
}

impl DenseBook {
    pub fn new(step_e8: i64, n_levels: usize) -> Self {
        assert!(step_e8 > 0 && n_levels > 0);
        Self {
            step_e8,
            bid: vec![0; n_levels],
            ask: vec![0; n_levels],
            bid_occ: vec![0; n_levels / 64 + 1],
            ask_occ: vec![0; n_levels / 64 + 1],
            bb: -1,
            ba: n_levels as i64,
            last_u: -1,
            synced: false,
            verified: false,
            breaks: 0,
            snaps: 0,
            crossed: 0,
            in_snap: false,
            version: 0,
        }
    }

    fn n(&self) -> i64 {
        self.bid.len() as i64
    }

    /// Start of a message (all rows with one `u`). A snapshot resets the book unless it repeats the state already held.
    pub fn begin(&mut self, is_snap: bool, u: i64, pu: i64) {
        self.version += 1;
        self.in_snap = is_snap;
        if is_snap {
            if !(self.synced && self.last_u == u) {
                self.bid.iter_mut().for_each(|q| *q = 0);
                self.ask.iter_mut().for_each(|q| *q = 0);
                self.bid_occ.iter_mut().for_each(|q| *q = 0);
                self.ask_occ.iter_mut().for_each(|q| *q = 0);
                self.snaps += 1;
            }
            self.synced = true;
            self.verified = true;
        } else if self.synced && self.last_u >= 0 && pu != self.last_u {
            self.breaks += 1;
            self.verified = false;
        }
        self.last_u = u;
    }

    /// One row: absolute quantity of a level. Returns the previous quantity (for wall events).
    pub fn set(&mut self, bid_side: bool, px_e8: i64, qty_e8: i64) -> i64 {
        let l = px_e8 / self.step_e8;
        if !self.synced || l < 0 || l >= self.n() {
            return 0;
        }
        self.version += 1;
        let i = l as usize;
        let (w, m) = (i >> 6, 1u64 << (i & 63));
        if bid_side {
            let old = self.bid[i];
            self.bid[i] = qty_e8;
            if qty_e8 != 0 {
                self.bid_occ[w] |= m;
            } else {
                self.bid_occ[w] &= !m;
            }
            if !self.in_snap {
                if qty_e8 > 0 && l > self.bb {
                    self.bb = l;
                } else if qty_e8 == 0 && l == self.bb {
                    self.bb = match i.checked_sub(1) {
                        Some(j) => prev_set(&self.bid_occ, j).map_or(-1, |x| x as i64),
                        None => -1,
                    };
                }
            }
            old
        } else {
            let old = self.ask[i];
            self.ask[i] = qty_e8;
            if qty_e8 != 0 {
                self.ask_occ[w] |= m;
            } else {
                self.ask_occ[w] &= !m;
            }
            if !self.in_snap {
                if qty_e8 > 0 && l < self.ba {
                    self.ba = l;
                } else if qty_e8 == 0 && l == self.ba {
                    let n = self.n() as usize;
                    self.ba = next_set(&self.ask_occ, i + 1, n).map_or(n as i64, |x| x as i64);
                }
            }
            old
        }
    }

    /// End of a message: after a snapshot the best levels are found from scratch; a crossed book is counted.
    pub fn end(&mut self) {
        if self.in_snap {
            let n = self.n() as usize;
            self.bb = prev_set(&self.bid_occ, n - 1).map_or(-1, |x| x as i64);
            self.ba = next_set(&self.ask_occ, 0, n).map_or(n as i64, |x| x as i64);
            self.in_snap = false;
        }
        if self.bb >= 0 && self.ba < self.n() && self.bb >= self.ba {
            self.crossed += 1;
        }
    }

    pub fn ready(&self) -> bool {
        self.synced && self.verified && self.bb >= 0 && self.ba < self.n()
    }

    pub fn best_bid_e8(&self) -> i64 {
        self.bb * self.step_e8
    }

    pub fn best_ask_e8(&self) -> i64 {
        self.ba * self.step_e8
    }

    pub fn mid_e8(&self) -> f64 {
        (self.best_bid_e8() + self.best_ask_e8()) as f64 / 2.0
    }

    pub fn qty_at(&self, bid_side: bool, px_e8: i64) -> i64 {
        let l = px_e8 / self.step_e8;
        if l < 0 || l >= self.n() {
            return 0;
        }
        if bid_side {
            self.bid[l as usize]
        } else {
            self.ask[l as usize]
        }
    }

    /// Occupied ticks of one side in tick order from `start` outward (ask side up, bid side down) with offset < `max_off`.
    fn occupied(&self, ask_side: bool, start: i64, max_off: i64) -> Occupied<'_> {
        Occupied {
            occ: if ask_side {
                &self.ask_occ
            } else {
                &self.bid_occ
            },
            up: ask_side,
            start,
            next: start,
            n: self.n(),
            max_off,
        }
    }

    /// VWAP (price e8) of a market order of `usd` notional: a buy walks the asks up, a sell the bids down. None if the book is too thin.
    pub fn walk(&self, buy: bool, usd: f64) -> Option<f64> {
        let mut left = usd;
        let (mut cost_px_q, mut q_sum) = (0.0f64, 0.0f64);
        let start = if buy { self.ba } else { self.bb };
        for l in self.occupied(buy, start, 200_000) {
            if left <= 1e-9 {
                break;
            }
            let q = if buy {
                self.ask[l as usize]
            } else {
                self.bid[l as usize]
            };
            if q > 0 {
                let px = (l * self.step_e8) as f64;
                let lvl_usd = px * 1e-8 * q as f64 * 1e-8;
                let take = lvl_usd.min(left);
                let q_take = take / (px * 1e-8); // base units
                cost_px_q += px * q_take;
                q_sum += q_take;
                left -= take;
            }
        }
        if left > 1e-9 || q_sum <= 0.0 {
            return None;
        }
        Some(cost_px_q / q_sum)
    }

    /// Append the side's levels from the best outward as (price e8, cumulative $) until the cumulative $ ≥ `usd`
    /// (or the book ends). Returns the number of entries appended.
    pub fn ladder(&self, ask_side: bool, usd: f64, out: &mut Vec<[f32; 2]>) -> usize {
        let mut cum = 0.0f64;
        let mut k = 0;
        let start = if ask_side { self.ba } else { self.bb };
        for l in self.occupied(ask_side, start, 1_000_000) {
            if cum >= usd {
                break;
            }
            let q = if ask_side {
                self.ask[l as usize]
            } else {
                self.bid[l as usize]
            };
            if q > 0 {
                let px = l * self.step_e8;
                cum += px as f64 * 1e-8 * q as f64 * 1e-8;
                out.push([px as f32, cum as f32]);
                k += 1;
            }
        }
        k
    }

    /// Bid and ask notional ($) within ±`frac` of mid; the largest single level ($) and its price e8 on each side within ±`frac`.
    pub fn depth(&self, frac: f64) -> Depth {
        let mid = self.mid_e8();
        let lo = ((mid * (1.0 - frac)) / self.step_e8 as f64).ceil() as i64;
        let hi = ((mid * (1.0 + frac)) / self.step_e8 as f64).floor() as i64;
        let mut d = Depth::default();
        let lo = lo.max(0);
        for l in self.occupied(false, self.bb, i64::MAX) {
            if l < lo {
                break;
            }
            let q = self.bid[l as usize];
            if q > 0 {
                let usd = (l * self.step_e8) as f64 * 1e-8 * q as f64 * 1e-8;
                d.bid_usd += usd;
                if usd > d.bid_wall_usd {
                    d.bid_wall_usd = usd;
                    d.bid_wall_e8 = l * self.step_e8;
                }
            }
        }
        let hi = hi.min(self.n() - 1);
        for l in self.occupied(true, self.ba, i64::MAX) {
            if l > hi {
                break;
            }
            let q = self.ask[l as usize];
            if q > 0 {
                let usd = (l * self.step_e8) as f64 * 1e-8 * q as f64 * 1e-8;
                d.ask_usd += usd;
                if usd > d.ask_wall_usd {
                    d.ask_wall_usd = usd;
                    d.ask_wall_e8 = l * self.step_e8;
                }
            }
        }
        d
    }

    /// Median of the non-zero level notionals ($) of both sides with tick in [lo, hi]; 0 when none.
    pub fn level_median(&self, lo: i64, hi: i64, scratch: &mut Vec<f64>) -> f64 {
        scratch.clear();
        let lo = lo.max(0);
        let hi = hi.min(self.n() - 1);
        if lo > hi {
            return 0.0;
        }
        for (occ, qs) in [(&self.bid_occ, &self.bid), (&self.ask_occ, &self.ask)] {
            let mut l = lo as usize;
            while let Some(i) = next_set(occ, l, hi as usize + 1) {
                let q = qs[i];
                if q > 0 {
                    scratch.push((i as i64 * self.step_e8) as f64 * 1e-8 * q as f64 * 1e-8);
                }
                l = i + 1;
            }
        }
        if scratch.is_empty() {
            return 0.0;
        }
        let k = scratch.len() / 2;
        *scratch.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1
    }
}

/// Iterator over the occupied ticks of one side, outward from `start`, with |tick - start| < `max_off`.
struct Occupied<'a> {
    occ: &'a [u64],
    up: bool,
    start: i64,
    next: i64,
    n: i64,
    max_off: i64,
}

impl Iterator for Occupied<'_> {
    type Item = i64;
    #[inline]
    fn next(&mut self) -> Option<i64> {
        if self.next < 0 || self.next >= self.n {
            return None;
        }
        let l = if self.up {
            next_set(self.occ, self.next as usize, self.n as usize)? as i64
        } else {
            prev_set(self.occ, self.next as usize)? as i64
        };
        if (l - self.start).abs() >= self.max_off {
            return None;
        }
        self.next = if self.up { l + 1 } else { l - 1 };
        Some(l)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Depth {
    pub bid_usd: f64,
    pub ask_usd: f64,
    pub bid_wall_usd: f64,
    pub ask_wall_usd: f64,
    pub bid_wall_e8: i64,
    pub ask_wall_e8: i64,
}

impl Depth {
    pub fn imbalance(&self) -> f64 {
        let s = self.bid_usd + self.ask_usd;
        if s > 0.0 {
            (self.bid_usd - self.ask_usd) / s
        } else {
            0.0
        }
    }
}
