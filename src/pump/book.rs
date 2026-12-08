//! Binance USDT-M L2 book on a dense tick grid (TK-965).
//!
//! Not `book::Book`: that one follows Bybit's chain rule (`u = prev + 1`, restart at `u = 1`) and a 256-level sorted vector;
//! Binance futures diffs chain by `pu = previous u`, the hourly snapshot carries ≈ 1,000 levels and a pump moves the price ×10,
//! so levels live in a dense array indexed by tick (O(1) set, best price kept incrementally).

/// Book state. Prices are ticks (`price_e8 / step_e8`), quantities `qty_e8`.
#[derive(Debug, Clone)]
pub struct DenseBook {
    pub step_e8: i64,
    bid: Vec<i64>,
    ask: Vec<i64>,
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
}

impl DenseBook {
    pub fn new(step_e8: i64, n_levels: usize) -> Self {
        assert!(step_e8 > 0 && n_levels > 0);
        Self {
            step_e8,
            bid: vec![0; n_levels],
            ask: vec![0; n_levels],
            bb: -1,
            ba: n_levels as i64,
            last_u: -1,
            synced: false,
            verified: false,
            breaks: 0,
            snaps: 0,
            crossed: 0,
            in_snap: false,
        }
    }

    fn n(&self) -> i64 {
        self.bid.len() as i64
    }

    /// Start of a message (all rows with one `u`). A snapshot resets the book unless it repeats the state already held.
    pub fn begin(&mut self, is_snap: bool, u: i64, pu: i64) {
        self.in_snap = is_snap;
        if is_snap {
            if !(self.synced && self.last_u == u) {
                self.bid.iter_mut().for_each(|q| *q = 0);
                self.ask.iter_mut().for_each(|q| *q = 0);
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
        let i = l as usize;
        if bid_side {
            let old = self.bid[i];
            self.bid[i] = qty_e8;
            if !self.in_snap {
                if qty_e8 > 0 && l > self.bb {
                    self.bb = l;
                } else if qty_e8 == 0 && l == self.bb {
                    while self.bb >= 0 && self.bid[self.bb as usize] == 0 {
                        self.bb -= 1;
                    }
                }
            }
            old
        } else {
            let old = self.ask[i];
            self.ask[i] = qty_e8;
            if !self.in_snap {
                if qty_e8 > 0 && l < self.ba {
                    self.ba = l;
                } else if qty_e8 == 0 && l == self.ba {
                    while self.ba < self.n() && self.ask[self.ba as usize] == 0 {
                        self.ba += 1;
                    }
                }
            }
            old
        }
    }

    /// End of a message: after a snapshot the best levels are found from scratch; a crossed book is counted.
    pub fn end(&mut self) {
        if self.in_snap {
            self.bb = (0..self.n())
                .rev()
                .find(|&l| self.bid[l as usize] > 0)
                .unwrap_or(-1);
            self.ba = (0..self.n())
                .find(|&l| self.ask[l as usize] > 0)
                .unwrap_or(self.n());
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

    /// VWAP (price e8) of a market order of `usd` notional: a buy walks the asks up, a sell the bids down. None if the book is too thin.
    pub fn walk(&self, buy: bool, usd: f64) -> Option<f64> {
        let mut left = usd;
        let (mut cost_px_q, mut q_sum) = (0.0f64, 0.0f64);
        let mut l = if buy { self.ba } else { self.bb };
        let mut steps = 0;
        while left > 1e-9 && l >= 0 && l < self.n() && steps < 200_000 {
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
            l += if buy { 1 } else { -1 };
            steps += 1;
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
        let mut l = if ask_side { self.ba } else { self.bb };
        let mut steps = 0;
        while cum < usd && l >= 0 && l < self.n() && steps < 1_000_000 {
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
            l += if ask_side { 1 } else { -1 };
            steps += 1;
        }
        k
    }

    /// Bid and ask notional ($) within ±`frac` of mid; the largest single level ($) and its price e8 on each side within ±`frac`.
    pub fn depth(&self, frac: f64) -> Depth {
        let mid = self.mid_e8();
        let lo = ((mid * (1.0 - frac)) / self.step_e8 as f64).ceil() as i64;
        let hi = ((mid * (1.0 + frac)) / self.step_e8 as f64).floor() as i64;
        let mut d = Depth::default();
        let mut l = self.bb;
        while l >= lo.max(0) {
            let q = self.bid[l as usize];
            if q > 0 {
                let usd = (l * self.step_e8) as f64 * 1e-8 * q as f64 * 1e-8;
                d.bid_usd += usd;
                if usd > d.bid_wall_usd {
                    d.bid_wall_usd = usd;
                    d.bid_wall_e8 = l * self.step_e8;
                }
            }
            l -= 1;
        }
        let mut l = self.ba;
        while l <= hi.min(self.n() - 1) {
            let q = self.ask[l as usize];
            if q > 0 {
                let usd = (l * self.step_e8) as f64 * 1e-8 * q as f64 * 1e-8;
                d.ask_usd += usd;
                if usd > d.ask_wall_usd {
                    d.ask_wall_usd = usd;
                    d.ask_wall_e8 = l * self.step_e8;
                }
            }
            l += 1;
        }
        d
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
