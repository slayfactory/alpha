//! M2: what the bot knows of a contract before the send: the list, the still coins, the exchange's steps (spec 1.1 - 1.3, 1.6, 5.2, 10.1, 16A.2 - 4).

use crate::types::{Px, Qty, Side, Usd};

const MINUTE_MS: i64 = 60_000;
/// The still window: completed minutes before the stick's minute (1.6).
const WINDOW: i64 = 240;
/// The window and the minute being written, so that the two never share a slot.
const SLOTS: usize = 241;
/// {1, 2, 5} x 10^k up to the largest i64: 19 decades.
const CANDIDATES: usize = 57;

/// The price step of one coin's day (1.1), one pass over its prints: the coarsest of {1, 2, 5} x 10^k (1e-8 $), not over a tenth of the first
/// print, that at least 80 % of the prints are multiples of.
#[derive(Clone, Copy, Debug)]
pub struct StepCount {
    prints: u64,
    steps: [Px; CANDIDATES],
    off: [u64; CANDIDATES],
}

impl Default for StepCount {
    fn default() -> Self {
        StepCount {
            prints: 0,
            steps: [0; CANDIDATES],
            off: [0; CANDIDATES],
        }
    }
}

impl StepCount {
    pub fn print(&mut self, px: Px) {
        if self.prints == 0 {
            self.open(px / 10);
        }
        self.prints += 1;
        for (step, off) in self.steps.iter().zip(self.off.iter_mut()) {
            if *step > 0 && px % *step != 0 {
                *off += 1;
            }
        }
    }

    fn open(&mut self, top: Px) {
        let mut decade: Px = 1;
        for (i, step) in self.steps.iter_mut().enumerate() {
            let unit = match i % 3 {
                0 => 1,
                1 => 2,
                _ => 5,
            };
            let c = decade.saturating_mul(unit);
            *step = if c <= top { c } else { 0 };
            if unit == 5 {
                decade = decade.saturating_mul(10);
            }
        }
    }

    /// `None` without a print, or when no candidate holds.
    pub fn finish(&self) -> Option<Px> {
        let spare = self.prints / 5;
        self.steps
            .iter()
            .zip(&self.off)
            .rev()
            .find(|(step, off)| **step > 0 && **off <= spare)
            .map(|(step, _)| *step)
    }
}

/// What the exchange's file and yesterday's prints say of a coin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// `tickSize`: every price sent is a multiple of it (16A.2).
    pub tick: Px,
    /// The 80 % step of D-1: it makes the list and nothing else (16A.2).
    pub step80: Px,
    /// `stepSize` of the quantity.
    pub lot: Qty,
    /// The exchange's smallest order, $.
    pub min_usd: Usd,
    /// May a send be made (16A.3, 16A.4)?
    pub traded: bool,
    /// Not a perpetual on a crypto coin in USDT: fed, never traded (В-175, В-356).
    pub foreign: bool,
}

impl Rules {
    /// `trading` = the contract's status is `TRADING`; `settles` = a settlement date is set; `step80` is `None` without a whole previous day.
    pub fn new(
        tick: Px,
        lot: Qty,
        min_usd: Usd,
        trading: bool,
        settles: bool,
        step80: Option<Px>,
    ) -> Rules {
        let step80 = step80.unwrap_or(0);
        Rules {
            tick,
            step80,
            lot,
            min_usd,
            traded: trading && !settles && step80 > 0 && tick > 0 && lot > 0,
            foreign: false,
        }
    }
}

/// On the list (1.3): step / our order's price < 0.0001, strictly; no step = not listed.
pub fn listed(step80: Px, price: Px) -> bool {
    step80 > 0 && i128::from(step80) * 10_000 < i128::from(price)
}

/// The closes of the minutes of one coin, for 1.6.
#[derive(Clone, Copy, Debug)]
pub struct Still {
    /// (minute since the epoch, its last print so far)
    slots: [(i64, Px); SLOTS],
}

impl Default for Still {
    fn default() -> Self {
        Still {
            slots: [(i64::MIN, 0); SLOTS],
        }
    }
}

impl Still {
    pub fn print(&mut self, t_ms: i64, px: Px) {
        let minute = t_ms.div_euclid(MINUTE_MS);
        let at = usize::try_from(minute.rem_euclid(241)).unwrap_or(0);
        if let Some(slot) = self.slots.get_mut(at) {
            if slot.0 <= minute {
                *slot = (minute, px);
            }
        }
    }

    /// The close of a past minute from the exchange's candle; 0 = the minute had no print. What the prints gave for the minute
    /// stands.
    pub fn past(&mut self, minute: i64, close: Px) {
        let at = usize::try_from(minute.rem_euclid(241)).unwrap_or(0);
        if let Some(slot) = self.slots.get_mut(at) {
            if slot.0 < minute {
                *slot = (minute, close);
            }
        }
    }

    /// (highest - lowest) / lowest < 0.10, strictly, over the closes of the 240 complete minutes before the stick's minute. A silent minute
    /// is skipped; a short history is judged on what there is; no close at all is not quiet.
    pub fn quiet(&self, stick_ms: i64) -> bool {
        let minute = stick_ms.div_euclid(MINUTE_MS);
        let (mut low, mut high) = (Px::MAX, 0);
        for &(m, close) in &self.slots {
            if m < minute && m >= minute.saturating_sub(WINDOW) && close > 0 {
                low = low.min(close);
                high = high.max(close);
            }
        }
        high > 0 && (i128::from(high) - i128::from(low)) * 10 < i128::from(low)
    }
}

fn narrow(v: i128) -> i64 {
    i64::try_from(v).unwrap_or(if v < 0 { i64::MIN } else { i64::MAX })
}

/// `num / den` in price units, down to a multiple of `tick`.
pub(crate) fn tick_down(num: i128, den: i128, tick: Px) -> Px {
    let tick = i128::from(tick.max(1));
    narrow(num.div_euclid(den * tick) * tick)
}

/// `num / den` in price units, up to a multiple of `tick`.
pub(crate) fn tick_up(num: i128, den: i128, tick: Px) -> Px {
    let tick = i128::from(tick.max(1));
    narrow((num + den * tick - 1).div_euclid(den * tick) * tick)
}

/// The entry's price (5.2): 0.05 % short of the extreme, rounded towards the extreme. `side` is the position's.
pub fn toward_extreme(side: Side, extreme: Px, tick: Px) -> Px {
    let x = i128::from(extreme);
    match side {
        Side::Long => tick_down(x * 10_005, 10_000, tick),
        Side::Short => tick_up(x * 9_995, 10_000, tick),
    }
}

/// The take's price (10.1): 2.5 % past the fill, rounded away from the entry.
pub fn take_px(side: Side, fill: Px, tick: Px) -> Px {
    let x = i128::from(fill);
    match side {
        Side::Long => tick_up(x * 1_025, 1_000, tick),
        Side::Short => tick_down(x * 975, 1_000, tick),
    }
}

/// `qty` down to the quantity step.
pub fn lots(qty: Qty, lot: Qty) -> Qty {
    qty.div_euclid(lot.max(1)) * lot.max(1)
}

#[cfg(test)]
mod tests;
