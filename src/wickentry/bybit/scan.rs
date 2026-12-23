//! The blows of one level (5 / 4 / 3 % within 1 s) of a coin's tape, one rule for Bybit's prints and Binance's: the engine's reference print, size and quiet minute (`blowlist::Detector`), and the ms at which the price
//! first passed HALF of the level from the reference price (the clock of the two exchanges, PS-1502 item 11).

use crate::wickentry::blowlist::Detector;

pub const LEVEL_WIN_MS: [i64; 1] = [1_000];
/// The levels, percent.
pub const LEVELS: [u32; 3] = [5, 4, 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelRow {
    pub level: u32,
    /// +1 buy (the price fell)
    pub sd: i8,
    pub t: i64,
    pub price: f64,
    pub ref_p: f64,
    /// the first print past half the level
    pub half: i64,
}

pub struct LevelScan {
    level: u32,
    det: Detector,
    /// the prints of the last second(s) before the day being fed
    t: Vec<i64>,
    p: Vec<f64>,
}

impl LevelScan {
    #[must_use]
    pub fn new(level: u32) -> Self {
        LevelScan {
            level,
            det: Detector::new(f64::from(level) / 100.0, &LEVEL_WIN_MS),
            t: Vec::new(),
            p: Vec::new(),
        }
    }

    pub fn gap(&mut self) {
        self.det.gap();
        self.t.clear();
        self.p.clear();
    }

    /// Day `[.., day_end)`; rows of the blows at or after `from` are appended to `out`.
    pub fn day(&mut self, t: &[i64], p: &[f64], day_end: i64, from: i64, out: &mut Vec<LevelRow>) {
        let (mut rows, mut moved) = (Vec::new(), Vec::new());
        self.det.day(t, p, day_end, from, &mut rows, &mut moved);
        self.t.extend_from_slice(t);
        self.p.extend_from_slice(p);
        let x = f64::from(self.level) / 100.0;
        for r in rows {
            let start = self.t.partition_point(|&v| v <= r.t - LEVEL_WIN_MS[0]);
            let half = self
                .t
                .iter()
                .zip(&self.p)
                .skip(start)
                .find(|(_, &p)| f64::from(r.sd) * (p / r.ref_p - 1.0) <= -x / 2.0)
                .map_or(r.t, |(&t, _)| t);
            out.push(LevelRow {
                level: self.level,
                sd: r.sd,
                t: r.t,
                price: r.price,
                ref_p: r.ref_p,
                half,
            });
        }
        let keep = self
            .t
            .partition_point(|&v| v <= day_end - 2 * LEVEL_WIN_MS[0]);
        self.t.drain(..keep);
        self.p.drain(..keep);
    }
}
