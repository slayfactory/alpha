//! The first fill of one rung of the ladder (`wick_h9_kernel.next_entry_b` in mode 0, the resting maker at the level; `wick_r2_kernel.next_entry_r2` is the same function with the depth gate `dmaxv` = 0, which no live cell uses).
//!
//! The rung of second `s` sits `d` units beyond the running extreme (`lbase`, `lunit` of family V): `L = floor(raw / tick + 1e-9) tick` for a buy (ceil for a sell). A second is skipped whole when it is not armed, when the rung is
//! shallower than the coin's floor from the live centre, when the last print before the second is already through the level, or when no print of the second reaches it. The first print `i` at or beyond the level (through it by
//! more than half a tick) is the fill. The order is live `lat` ms after the decision second.

use super::filter::{tick_round, STEP};

/// The per-window arrays and numbers the scan reads.
pub struct Scan<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub w0: i64,
    pub lat: i64,
    pub tick: f64,
    /// `y`: the last print before each second; `c`: the live centre; `sg`: the live sigma
    pub gy: &'a [f64],
    pub gc: &'a [f64],
    pub gs: &'a [f64],
    /// per side (0 buy, 1 sell): the base and the unit of the rung
    pub lbase: [&'a [f64]; 2],
    pub lunit: [&'a [f64]; 2],
    /// the coin's own floor in sigma (0 = none)
    pub dfloor: f64,
    pub act: &'a [bool],
    pub send: &'a [usize],
    pub smin: &'a [f64],
    pub smax: &'a [f64],
}

/// `res` of the Python: the entry print, the level (= the entry price of a resting maker), the centre and the sigma of the decision second, the target and the unit.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub i: usize,
    pub price: f64,
    pub centre: f64,
    pub target: f64,
    pub sigma: f64,
    pub unit: f64,
}

/// The second of the grid a print belongs to for the decision: `(t - lat - w0) // STEP` (floor; negative = before the grid).
#[inline]
pub fn sec_of(t: i64, lat: i64, w0: i64) -> i64 {
    (t - lat - w0).div_euclid(STEP)
}

impl Scan<'_> {
    /// The first fill of the rung (side `sdi` / `sd`, multiple `d`) scanning the prints from `i` to `i1` (exclusive); `None` when there is none.
    pub fn next_entry(
        &self,
        mut i: usize,
        i1: usize,
        sdi: usize,
        sd: f64,
        d: f64,
    ) -> Option<Entry> {
        let n_s = self.gc.len() as i64;
        let half = 0.5 * self.tick;
        let tick = self.tick;
        while i < i1 {
            let s = sec_of(self.t[i], self.lat, self.w0);
            if s < 0 || s >= n_s {
                i += 1;
                continue;
            }
            let s = s as usize;
            let nxt = self.send[s];
            if !self.act[s] {
                i = nxt;
                continue;
            }
            let cc = self.gc[s];
            let un = self.lunit[sdi][s];
            let bs = self.lbase[sdi][s];
            let ss = self.gs[s];
            if un.is_nan() || bs.is_nan() || ss.is_nan() || un <= 0.0 {
                i = nxt;
                continue;
            }
            let raw = bs - sd * d * un;
            let l = if sd > 0.0 {
                (raw / tick + 1e-9).floor() * tick
            } else {
                (raw / tick - 1e-9).ceil() * tick
            };
            if self.dfloor > 0.0 && sd * (cc - l) < self.dfloor * ss {
                i = nxt;
                continue;
            }
            if sd * (self.gy[s] - l) <= half {
                i = nxt;
                continue;
            }
            if sd > 0.0 {
                if self.smin[s] >= l - half {
                    i = nxt;
                    continue;
                }
            } else if self.smax[s] <= l + half {
                i = nxt;
                continue;
            }
            let diff = sd * (l - self.p[i]);
            if diff > half {
                let tgt = tick_round(l + 1.0 * (cc - l), sd, tick);
                return Some(Entry {
                    i,
                    price: l,
                    centre: cc,
                    target: tgt,
                    sigma: ss,
                    unit: un,
                });
            }
            i += 1;
        }
        None
    }
}
