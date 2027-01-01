//! M3: bars of 0.25 s and the MACD on them (spec 0.4, 11.1 - 11.3, 12.1).
//!
//! [`Bars`] turns one coin's prints and the clock into closed bars, [`Macd`] turns closes into [`BarEnd`]s, [`Colour`] reads them for one
//! position. A bar is `[b * 250 + off, (b + 1) * 250 + off)` ms: a print at a bar's end belongs to the next bar. One [`Bars`] a coin feeds both
//! MACDs (6/52/21 for the wave, 12/104/42 for the exit). Nothing here allocates.
//!
//! Order of calls: the bars a print closes go to the readers **before** the print itself does.

use crate::types::{BarEnd, Px, Side};

/// The length of a bar, ms.
pub const BAR_MS: i64 = 250;
/// The warm-up is this many times the longest of the three periods (spec 11.1: 40 x 104 bars = 1 040 s).
pub const WARM_MULT: u32 = 40;

/// `next_end` before the first print.
const NO_BAR: i64 = i64::MAX;

/// One coin's bars. A silent bar keeps the close before it.
#[derive(Clone, Copy, Debug)]
pub struct Bars {
    off_ms: i64,
    /// The end of the bar being built.
    next_end: i64,
    /// The last print heard: the close of the bar being built.
    last: Px,
}

impl Bars {
    /// `off_ms`: where the grid starts past the quarter second, 0 - 249 (spec 0.4).
    pub fn new(off_ms: i64) -> Self {
        Bars {
            off_ms: off_ms.rem_euclid(BAR_MS),
            next_end: NO_BAR,
            last: 0,
        }
    }

    /// A print of the exchange's millisecond `t_ms`. Every bar that it proves over goes to `closed(end_ms, close)`, the oldest first. A print
    /// whose own bar is already closed (heard late) only becomes the last price.
    pub fn on_print(&mut self, t_ms: i64, px: Px, closed: impl FnMut(i64, Px)) {
        if self.next_end == NO_BAR {
            self.next_end = (t_ms - self.off_ms).div_euclid(BAR_MS) * BAR_MS + BAR_MS + self.off_ms;
        } else {
            self.close_until(t_ms, closed);
        }
        self.last = px;
    }

    /// The clock reached `ms`: every bar that ends at or before it goes to `closed(end_ms, close)`.
    pub fn close_until(&mut self, ms: i64, mut closed: impl FnMut(i64, Px)) {
        while self.next_end <= ms && self.next_end != NO_BAR {
            closed(self.next_end, self.last);
            self.next_end += BAR_MS;
        }
    }

    /// The end of the bar being built; `None` before the first print.
    pub fn next_end_ms(&self) -> Option<i64> {
        (self.next_end != NO_BAR).then_some(self.next_end)
    }
}

/// The price in dollars, with the bits the engine's `f64` parse of the same decimal has (exact up to 2^53 of 1e-8).
fn dollars(px: Px) -> f64 {
    let hi = i32::try_from(px >> 32).unwrap_or(i32::MAX);
    let lo = u32::try_from(px & 0xffff_ffff).unwrap_or(0);
    (f64::from(hi) * 4_294_967_296.0 + f64::from(lo)) / 1e8
}

fn alpha(n: u32) -> f64 {
    2.0 / (f64::from(n) + 1.0)
}

/// The three EMAs of one MACD, one closed bar at a time. The first close seeds both price EMAs and the signal is zero.
#[derive(Clone, Copy, Debug)]
pub struct Macd {
    a_fast: f64,
    a_slow: f64,
    a_sig: f64,
    fast: f64,
    slow: f64,
    sig: f64,
    bars: u32,
    warm: u32,
    /// The two last bars, the older first: what a new [`Colour`] is seeded with.
    recent: [BarEnd; 2],
}

/// No bar yet.
const NO_END: BarEnd = BarEnd {
    end_ms: i64::MIN,
    hist: None,
};

impl Macd {
    pub fn new(fast: u32, slow: u32, sig: u32) -> Self {
        Macd {
            a_fast: alpha(fast),
            a_slow: alpha(slow),
            a_sig: alpha(sig),
            fast: 0.0,
            slow: 0.0,
            sig: 0.0,
            bars: 0,
            warm: WARM_MULT.saturating_mul(fast.max(slow).max(sig)),
            recent: [NO_END; 2],
        }
    }

    /// One closed bar in. `hist` is `None` until the warm-up is whole.
    pub fn push(&mut self, end_ms: i64, close: Px) -> BarEnd {
        let x = dollars(close);
        if self.bars == 0 {
            (self.fast, self.slow, self.sig) = (x, x, 0.0);
        } else {
            self.fast += self.a_fast * (x - self.fast);
            self.slow += self.a_slow * (x - self.slow);
            self.sig += self.a_sig * (self.fast - self.slow - self.sig);
        }
        self.bars = self.bars.saturating_add(1);
        let bar = BarEnd {
            end_ms,
            hist: (self.bars >= self.warm).then_some(self.fast - self.slow - self.sig),
        };
        let [_, last] = self.recent;
        self.recent = [last, bar];
        bar
    }

    /// Gives a new [`Colour`] the bars already closed, so that it knows the histogram before its first bar, and reads a bar that ended after
    /// `from_ms` but before the colour was made (the news of a fill comes some ms after it).
    pub fn seed(&self, colour: &mut Colour) {
        for bar in &self.recent {
            colour.on_bar(bar);
        }
    }
}

/// The colour exit's reading for one position (spec 11.2 - 11.3; also the end of the wave, 12.1): armed by the histogram's cross into our favour on
/// the bar of `from_ms` or later, then true once, on the first later bar that is lower (in our direction) than the one before it in our favour.
/// The caller gives it every bar in order ([`Macd::seed`] first).
#[derive(Clone, Copy, Debug)]
pub struct Colour {
    pub side: Side,
    /// The exchange's millisecond of the print that opened the position (or would have).
    pub from_ms: i64,
    /// The bar before, in our direction.
    prev: Option<f64>,
    armed: bool,
    done: bool,
}

impl Colour {
    pub fn new(side: Side, from_ms: i64) -> Self {
        Colour {
            side,
            from_ms,
            prev: None,
            armed: false,
            done: false,
        }
    }

    pub fn on_bar(&mut self, bar: &BarEnd) -> bool {
        let ours = bar.hist.map(|h| match self.side {
            Side::Long => h,
            Side::Short => -h,
        });
        let prev = std::mem::replace(&mut self.prev, ours);
        let (Some(prev), Some(h)) = (prev, ours) else {
            return false;
        };
        // a bar that ended at or before `from_ms` is before the position's own bar
        if self.done || bar.end_ms <= self.from_ms {
            return false;
        }
        if self.armed && prev > 0.0 && h < prev {
            self.done = true;
            return true;
        }
        if prev <= 0.0 && h > 0.0 {
            self.armed = true;
        }
        false
    }
}

#[cfg(test)]
mod tests;
