//! M5: how many dollars an order is (spec 8.1, 8.3, 9.1, 13, 14, 15, 16A.5, 16A.7, 16A.10, 16A.14). The cap of 8.2 is the backtest's
//! (16A.1): the robot has none.

use crate::coin::lots;
use crate::types::{Px, Qty, Share, Side, Usd, E8};

/// A million parts: the unit of the two fees.
const PPM: i128 = 1_000_000;
/// The brake's marks, parts of 10 000 of the deposit (14).
const HALF_ON: i128 = 400;
const HALF_OFF: i128 = 200;
const QUARTER_ON: i128 = 700;
const QUARTER_OFF: i128 = 350;
/// The launch rule (15).
const LAUNCH_LOTS: u32 = 20;
const LAUNCH_ON: i128 = 860;
const LAUNCH_BACK: i128 = 700;
const LAUNCH_SMALL_LOTS: u32 = 100;

/// The stop's distance as a ratio `num / den` of the price (9.1), kept whole so that the level of 9.2 is exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StopShare {
    pub num: i64,
    pub den: i64,
}

/// A quarter of the blow: 0.25 x |extreme / reference - 1|, held in [0.3 %, 5 %].
pub fn stop_share(reference: Px, extreme: Px) -> StopShare {
    let den = reference.max(1).saturating_mul(4);
    let num = extreme.saturating_sub(reference).saturating_abs();
    if i128::from(num) * 1_000 < i128::from(den) * 3 {
        StopShare { num: 3, den: 1_000 }
    } else if i128::from(num) * 20 > i128::from(den) {
        StopShare { num: 1, den: 20 }
    } else {
        StopShare { num, den }
    }
}

/// The border of the factor of 8.3 and whom it shrinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Border {
    pub long: Usd,
    pub short: Usd,
    /// Are the still coin's longs shrunk too?
    pub stills: bool,
}

impl Border {
    pub const X1: Border = Border {
        long: 35_425 * E8,
        short: 50_067 * E8,
        stills: false,
    };
    pub const X2: Border = Border {
        long: 70_850 * E8,
        short: 100_134 * E8,
        stills: true,
    };
}

/// Every number of the size is a setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// What a stop with both fees may lose.
    pub risk: Usd,
    /// The largest order.
    pub max: Usd,
    /// Open lots, resting orders and the new one may take no more (13, 16A.5).
    pub room: Usd,
    /// The step's deposit: the shares of 14 and 15 are of it.
    pub deposit: Usd,
    /// Maker 0.014 % + taker 0.035 %, in millionths.
    pub fees_ppm: i64,
    pub border: Border,
    /// Steps (a) and (b) send this flat (20 $); `None` = the rule of 8.1.
    pub flat: Option<Usd>,
    /// What the launch rule sends when it has tripped.
    pub small: Usd,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            risk: 5 * E8,
            max: 500 * E8,
            room: 500 * E8,
            deposit: 500 * E8,
            fees_ppm: 490,
            border: Border::X1,
            flat: None,
            small: 20 * E8,
        }
    }
}

fn narrow(v: i128) -> i64 {
    i64::try_from(v).unwrap_or(if v < 0 { i64::MIN } else { i64::MAX })
}

/// min(500, 5 / (s + 0.00049)) (8.1).
pub fn full_usd(set: &Settings, s: StopShare) -> Usd {
    let den = i128::from(s.num) * PPM + i128::from(set.fees_ppm) * i128::from(s.den);
    if den <= 0 {
        return 0;
    }
    narrow(i128::from(set.risk) * PPM * i128::from(s.den) / den).min(set.max)
}

/// The factor of 8.3: min(1, B / border). `behind` = the $ in the book between the extreme and our stop; `None` = no book, a level the book
/// cannot bound, or a stop over 10 % from the best price: factor 1.
pub fn beside_book(border: &Border, side: Side, list: bool, usd: Usd, behind: Option<Usd>) -> Usd {
    let line = match side {
        Side::Long => border.long,
        Side::Short => border.short,
    };
    match behind {
        Some(b) if (list || border.stills) && b < line => {
            narrow(i128::from(usd) * i128::from(b.max(0)) / i128::from(line.max(1)))
        }
        _ => usd,
    }
}

/// The brake's state (14): closed results summed, the highest of that sum, the two marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Brake {
    pub sum: Usd,
    pub peak: Usd,
    pub half: bool,
    pub quarter: bool,
}

/// The fall against a mark of the deposit: -1 under, 0 on it, 1 over.
fn against(fall: Usd, deposit: Usd, mark: i128) -> std::cmp::Ordering {
    (i128::from(fall) * 10_000).cmp(&(i128::from(deposit) * mark))
}

impl Brake {
    pub fn fall(&self) -> Usd {
        self.peak.saturating_sub(self.sum)
    }

    /// A closed piece, fees in.
    pub fn closed(&mut self, result: Usd, deposit: Usd) {
        self.sum = self.sum.saturating_add(result);
        self.peak = self.peak.max(self.sum);
        let fall = self.fall();
        // On at the mark; off only under the lower one.
        let set = |on: bool, at: i128, off: i128| {
            against(fall, deposit, if on { off } else { at }).is_ge()
        };
        self.half = set(self.half, HALF_ON, HALF_OFF);
        self.quarter = set(self.quarter, QUARTER_ON, QUARTER_OFF);
    }

    pub fn share(&self) -> Share {
        if self.quarter {
            Share::Quarter
        } else if self.half {
            Share::Half
        } else {
            Share::Full
        }
    }
}

/// The launch rule's state (15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    /// Lots closed, small ones included.
    pub lots: u32,
    /// Small lots closed, in all.
    pub small_lots: u32,
    /// Orders go small.
    pub small: bool,
    /// Nothing is sent any more.
    pub off: bool,
}

/// What is written to disk and read back after a restart (16A.14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Risk {
    pub brake: Brake,
    pub launch: Launch,
}

impl Risk {
    /// A result of coins that no lot of the core's carried out.
    pub fn beside(&mut self, set: &Settings, result: Usd) {
        self.brake.closed(result, set.deposit);
        self.judge(set.deposit);
    }

    /// A piece closed. `sent` = the $ its order went out at, `paper` = what it would have gone out at without the launch rule: the count
    /// goes on as if that had been sent.
    pub fn piece(&mut self, set: &Settings, result: Usd, sent: Usd, paper: Usd) {
        let counted = if sent > 0 && sent != paper {
            narrow(i128::from(result) * i128::from(paper) / i128::from(sent))
        } else {
            result
        };
        self.brake.closed(counted, set.deposit);
        self.judge(set.deposit);
    }

    /// A lot reached position zero; `small` = it was sent at the launch rule's small size.
    pub fn lot(&mut self, set: &Settings, small: bool) {
        self.launch.lots = self.launch.lots.saturating_add(1);
        if small {
            self.launch.small_lots = self.launch.small_lots.saturating_add(1);
            self.launch.off |= self.launch.small_lots >= LAUNCH_SMALL_LOTS;
        }
        self.judge(set.deposit);
    }

    fn judge(&mut self, deposit: Usd) {
        let fall = self.brake.fall();
        if self.launch.small {
            self.launch.small = against(fall, deposit, LAUNCH_BACK).is_ge();
        } else {
            self.launch.small =
                self.launch.lots >= LAUNCH_LOTS && against(fall, deposit, LAUNCH_ON).is_gt();
        }
    }

    pub fn to_words(&self) -> [i64; 8] {
        [
            self.brake.sum,
            self.brake.peak,
            i64::from(self.brake.half),
            i64::from(self.brake.quarter),
            i64::from(self.launch.lots),
            i64::from(self.launch.small_lots),
            i64::from(self.launch.small),
            i64::from(self.launch.off),
        ]
    }

    pub fn from_words(w: [i64; 8]) -> Risk {
        let [sum, peak, half, quarter, lots, small_lots, small, off] = w;
        Risk {
            brake: Brake {
                sum,
                peak,
                half: half != 0,
                quarter: quarter != 0,
            },
            launch: Launch {
                lots: u32::try_from(lots).unwrap_or(u32::MAX),
                small_lots: u32::try_from(small_lots).unwrap_or(u32::MAX),
                small: small != 0,
                off: off != 0,
            },
        }
    }
}

/// The dollars of one order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// 8.1.
    pub full: Usd,
    /// What goes out.
    pub sent: Usd,
    /// What would go out without the launch rule (`Risk::piece`).
    pub paper: Usd,
    /// B of 8.3, for the log; `None` = no book, factor 1.
    pub behind: Option<Usd>,
    pub brake: Share,
    /// The launch rule's small size.
    pub small: bool,
}

/// `None` = the launch rule has switched the robot off. The order: the brake's share of 8.1, then the factor of 8.3 with its full border.
pub fn size(
    set: &Settings,
    risk: &Risk,
    side: Side,
    list: bool,
    stop: StopShare,
    behind: Option<Usd>,
) -> Option<Size> {
    if risk.launch.off {
        return None;
    }
    let full = full_usd(set, stop);
    let brake = risk.brake.share();
    let small = set.flat.is_none() && risk.launch.small;
    let (sent, paper) = match set.flat {
        Some(flat) => (flat, flat),
        None => {
            // While small, the paper count goes on at the quarter (15).
            let share = if small { Share::Quarter } else { brake };
            let paper = beside_book(&set.border, side, list, share.of(full), behind);
            (if small { set.small } else { paper }, paper)
        }
    };
    Some(Size {
        full,
        sent,
        paper,
        behind,
        brake,
        small,
    })
}

/// Coins of `usd` at `px`, down to the quantity step.
pub fn coins(usd: Usd, px: Px, lot: Qty) -> Qty {
    if px <= 0 {
        return 0;
    }
    lots(
        narrow(i128::from(usd) * i128::from(E8) / i128::from(px)),
        lot,
    )
}

/// The 500 $ at the send (13, 16A.5): equal fits.
pub fn fits(set: &Settings, open: Usd, resting: Usd, this: Usd) -> bool {
    open.saturating_add(resting).saturating_add(this) <= set.room
}

#[cfg(test)]
mod tests;
