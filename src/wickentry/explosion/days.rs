//! Which coin-days are worth opening the tape: the minute bars whose range over the few bars of a window holds the leg (a price `x` % beyond a print of the window has a range of at least `x` % over its bars).

use super::detect::Kind;
use crate::wickfit::bars::Minutes;
use crate::wickfit::{DAY0, DM};

/// The bars of a window of `w_ms`: its minutes and one more.
pub fn bars_of(kind: Kind) -> usize {
    usize::try_from(kind.w_ms / 60_000 + 1).unwrap_or(1)
}

/// A minute of `day` ends a window of `n` bars whose high stands `x` % over its low.
pub fn day_has(m: &Minutes, day: i64, n: usize, x: i64) -> bool {
    let Ok(ix) = usize::try_from(day - DAY0 + 1) else {
        return false;
    };
    let factor = 1.0 + crate::wickwalk::num::f64_from_i64(x) / 100.0;
    (ix * DM..(ix + 1) * DM).any(|end| {
        let Some(from) = (end + 1).checked_sub(n) else {
            return false;
        };
        let (Some(h), Some(l)) = (m.h.get(from..=end), m.l.get(from..=end)) else {
            return false;
        };
        // a minute without a print is NaN: `max` / `min` pass it over
        let top = h.iter().copied().fold(f64::NAN, f64::max);
        let low = l.iter().copied().fold(f64::NAN, f64::min);
        low > 0.0 && top >= low * factor
    })
}
