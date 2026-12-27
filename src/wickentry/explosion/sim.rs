//! The orders of the page on the tape: the resting limit on the pullback (post-only, moved with every new extreme, `LAT_MS` late), the fade limit at the extreme, the bracket, the MACD exit. Prices x1e8; a lot's direction
//! `s` is +1 long. A print of the very ms of an arrival is before it. A resting limit is filled by a print strictly beyond it of the other side's aggressor.

use super::detect::Event;
use crate::wickentry::macd::MacdState;
use crate::wickentry::newhighs::event::Tape;
use crate::wickwalk::num::f64_from_i64;

pub const LAT_MS: i64 = 4;
/// The order is taken back this long after the last extreme.
pub const KILL_MS: i64 = 600_000;
/// A lot that touches neither side is closed at the market after this long.
pub const HOLD_MS: i64 = 3_600_000;
pub const MAKER: f64 = 0.00014;
pub const TAKER: f64 = 0.00035;
/// The MACD exit: 12 / 104 / 42 on 5-s bars, read from this long before the fill.
pub const BAR_MS: i64 = 5_000;
pub const WARM_MS: i64 = 7_200_000;

/// The share of the leg given back at which the entry and the stop stand, in sixths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Depth {
    pub name: &'static str,
    pub entry: i64,
    pub stop: i64,
}

/// Half given back, the stop at five sixths: 1.5 to 1.
pub const HALF: Depth = Depth {
    name: "half",
    entry: 3,
    stop: 5,
};
/// A third given back, the stop at two thirds: 1 to 1.
pub const THIRD: Depth = Depth {
    name: "third",
    entry: 2,
    stop: 4,
};

/// `sixths` sixths of the leg back from the extreme, snapped to the grid `step` away from the extreme.
pub fn back(origin: i64, ext: i64, sixths: i64, step: i64) -> i64 {
    // in sixths of a price unit, so the grid is applied once
    let (unit, raw) = (6 * step.max(1), 6 * ext - (ext - origin) * sixths);
    if ext > origin {
        raw.div_euclid(unit) * step.max(1)
    } else {
        -((-raw).div_euclid(unit) * step.max(1))
    }
}

/// `aggressor_sells` is the tape's `bm`.
fn side(tape: &Tape, k: usize, aggressor_sells: bool) -> bool {
    tape.bm.get(k) == Some(&aggressor_sells)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fill {
    pub i: usize,
    pub t: i64,
    /// the order's limit
    pub price: i64,
    /// the extreme the resting order was made for, and its time
    pub ext: i64,
    pub t_ext: i64,
    /// the print that filled it
    pub print: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placed {
    pub fill: Option<Fill>,
    /// sends and amends refused at their arrival
    pub refused: u32,
    /// the extreme when the order ended (filled or taken back) and its time
    pub ext: i64,
    pub t_ext: i64,
}

#[derive(Clone, Copy, Debug)]
struct Sent {
    arrive: i64,
    price: i64,
    ext: i64,
    t_ext: i64,
}

/// The along order of one event.
pub fn pullback(tape: &Tape, ev: &Event, depth: Depth, step: i64) -> Placed {
    let d = ev.d;
    let (mut ext, mut t_ext) = (ev.ext, ev.t);
    let make = |at: i64, ext: i64, t_ext: i64| Sent {
        arrive: at + LAT_MS,
        price: back(ev.origin, ext, depth.entry, step),
        ext,
        t_ext,
    };
    let mut flying = vec![make(ev.t, ext, t_ext)];
    let mut resting: Option<Sent> = None;
    // the robot learns of a refusal at this time and sends again at the first print after it
    let mut again: Option<i64> = None;
    let mut refused = 0u32;
    let mut last = tape.price(ev.i);
    let mut fill = None;
    for k in ev.i + 1..tape.len() {
        let (t, p) = (tape.time(k), tape.price(k));
        let mut n = 0;
        while let Some(&s) = flying.get(n) {
            if s.arrive >= t {
                break;
            }
            n += 1;
            if d * (last - s.price) < 0 {
                refused += 1;
                resting = None;
                again = Some(s.arrive + LAT_MS);
                n = flying.len();
            } else {
                resting = Some(s);
            }
        }
        flying.drain(..n.min(flying.len()));
        if t > t_ext + KILL_MS + LAT_MS {
            break;
        }
        if let Some(o) = resting {
            // a buy rests under the market: a seller's print under it fills it
            if d * (p - o.price) < 0 && side(tape, k, d > 0) {
                fill = Some(Fill {
                    i: k,
                    t,
                    price: o.price,
                    ext: o.ext,
                    t_ext: o.t_ext,
                    print: p,
                });
                break;
            }
        }
        if d * (p - ext) > 0 {
            (ext, t_ext) = (p, t);
            if again.is_none() {
                flying.push(make(t, ext, t_ext));
            }
        }
        if again.is_some_and(|x| t > x) {
            again = None;
            flying.push(make(t, ext, t_ext));
        }
        last = p;
    }
    Placed {
        fill,
        refused,
        ext,
        t_ext,
    }
}

/// The fade: at `t_known` a limit goes to the extreme `ext` against the leg `d`; filled when a buyer's (a fall: a seller's) print passes it, taken back `KILL_MS` after the extreme's time.
pub fn fade(tape: &Tape, from: usize, t_known: i64, d: i64, ext: i64, t_ext: i64) -> Option<Fill> {
    let arrive = t_known + LAT_MS;
    let mut last = tape.price(from);
    for k in from + 1..tape.len() {
        let (t, p) = (tape.time(k), tape.price(k));
        if t > t_ext + KILL_MS + LAT_MS {
            return None;
        }
        if t > arrive {
            // the market is past the limit when it arrives: refused, not sent again
            if d * (last - ext) > 0 {
                return None;
            }
            if d * (p - ext) > 0 && side(tape, k, d < 0) {
                return Some(Fill {
                    i: k,
                    t,
                    price: ext,
                    ext,
                    t_ext,
                    print: p,
                });
            }
        }
        last = p;
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exit {
    /// `stop`, `take`, `time`, `macd`, `end` (the tape ended)
    pub how: &'static str,
    pub i: usize,
    pub t: i64,
    pub price: i64,
}

/// A market order arriving at `arrive`: the worst print of our own side in the first ms that has one from then on; without one, the last print.
pub fn market(tape: &Tape, arrive: i64, buy: bool) -> (usize, i64) {
    let mut k = tape.at_or_after(arrive);
    while k < tape.len() && !side(tape, k, !buy) {
        k += 1;
    }
    if k >= tape.len() {
        let last = tape.len().saturating_sub(1);
        return (last, tape.price(last));
    }
    let t = tape.time(k);
    let mut worst = tape.price(k);
    let mut at = k;
    let mut j = k + 1;
    while j < tape.len() && tape.time(j) == t {
        if side(tape, j, !buy) {
            let p = tape.price(j);
            worst = if buy { worst.max(p) } else { worst.min(p) };
            at = j;
        }
        j += 1;
    }
    (at, worst)
}

/// The exit of a lot filled at the print `from`: the stop by a touch (the filling print's own included), a market close at `until` (`until_how` names it), a take beyond `take` that rests from `LAT_MS` after the fill:
/// with the market already past it when it arrives it pays as a taker (`through`).
pub fn bracket(
    tape: &Tape,
    (from, t_fill): (usize, i64),
    s: i64,
    stop: i64,
    take: Option<i64>,
    (until, until_how): (i64, &'static str),
) -> Exit {
    let close = |sent: i64, how: &'static str| {
        let (i, price) = market(tape, sent + LAT_MS, s < 0);
        Exit {
            standing: None,
            how,
            i,
            t: tape.time(i),
            price,
        }
    };
    let rests = t_fill + LAT_MS;
    let (mut last, mut arrived) = (tape.price(from), false);
    for k in from..tape.len() {
        let (t, p) = (tape.time(k), tape.price(k));
        if t > until {
            return close(until, until_how);
        }
        if s * (p - stop) <= 0 {
            return close(t, "stop");
        }
        if t > rests {
            if let Some(x) = take {
                if !arrived && s * (last - x) > 0 {
                    return close(t_fill, "through");
                }
                arrived = true;
                if s * (p - x) > 0 {
                    return Exit {
                        standing: None,
                        how: "take",
                        i: k,
                        t,
                        price: x,
                    };
                }
            }
        }
        last = p;
    }
    let last = tape.len().saturating_sub(1);
    Exit {
        standing: None,
        how: "end",
        i: last,
        t: tape.time(last),
        price: tape.price(last),
    }
}

/// Rule P of the MACD exit on closed 5-s bars: armed when the histogram crosses zero into the lot's favour at or after the fill's bar, then the first bar weaker than the one before. The end of that bar.
pub fn macd_signal(tape: &Tape, s: i64, t_fill: i64, until: i64) -> Option<i64> {
    let start = tape.at_or_after(t_fill - WARM_MS);
    if start >= tape.len() {
        return None;
    }
    let mut state = MacdState::new(12, 104, 42);
    let fill_bar = t_fill.div_euclid(BAR_MS);
    let (mut bar, mut close) = (tape.time(start).div_euclid(BAR_MS), tape.price(start));
    let (mut before, mut armed, mut k) = (0.0f64, false, start);
    while (bar + 1) * BAR_MS <= until {
        let end = (bar + 1) * BAR_MS;
        while k < tape.len() && tape.time(k) < end {
            close = tape.price(k);
            k += 1;
        }
        let h = state.push(f64_from_i64(close) / 1e8) * f64_from_i64(s);
        if bar >= fill_bar {
            if armed && h < before {
                return Some(end);
            }
            armed |= h > 0.0 && before <= 0.0;
        }
        before = h;
        bar += 1;
        if k >= tape.len() {
            return None;
        }
    }
    None
}

/// A lot's result: before and after fees, in R (`risk` = the price of one R).
pub fn result(s: i64, entry: i64, risk: i64, exit: &Exit) -> (f64, f64) {
    let rf = f64_from_i64(risk.max(1));
    let gross = f64_from_i64(s * (exit.price - entry)) / rf;
    let out = if exit.how == "take" { MAKER } else { TAKER };
    let fee = (MAKER * f64_from_i64(entry) + out * f64_from_i64(exit.price)) / rf;
    (gross, gross - fee)
}

/// While the lot was open: the furthest print for and against (in R), and the minutes under the entry.
pub fn travel(
    tape: &Tape,
    s: i64,
    entry: i64,
    risk: i64,
    from: usize,
    to: usize,
) -> (f64, f64, f64) {
    let (mut best, mut worst, mut under) = (0i64, 0i64, 0i64);
    for k in from..=to.min(tape.len().saturating_sub(1)) {
        let u = s * (tape.price(k) - entry);
        best = best.max(u);
        worst = worst.min(u);
        if u < 0 && k < to {
            under += tape.time(k + 1) - tape.time(k);
        }
    }
    let rf = f64_from_i64(risk.max(1));
    (
        f64_from_i64(best) / rf,
        f64_from_i64(worst) / rf,
        f64_from_i64(under) / 60_000.0,
    )
}
