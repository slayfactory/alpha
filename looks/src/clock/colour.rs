//! The colour of the live exit replayed over closed bars: the histogram crosses into our favour on the fill's bar or later, then
//! weakens. Bars and averages are the engine's (`each_bar`, `MacdState`), 0.25 s, warmed 40 slow periods before the fill.

use alpha::wickentry::macd::{bar_end, bar_of, each_bar, MacdState, WARM_MULT};

pub const BAR_MS: i64 = 250;
pub const OFFSETS: [i64; 4] = [0, 62, 125, 187];
pub const LIVE_SET: (u32, u32, u32) = (12, 104, 42);
pub const HIS_SET: (u32, u32, u32) = (2, 39, 15);

/// `(bar, close, histogram)` of the closed bars from the warm-up to `until`.
pub fn bars(
    t: &[i64],
    p: &[f64],
    off: i64,
    set: (u32, u32, u32),
    t_in: i64,
    until: i64,
) -> Vec<(i64, f64, f64)> {
    let warm = WARM_MULT * i64::from(set.1.max(set.2));
    let from = (bar_of(t_in, off, BAR_MS) - warm) * BAR_MS + off;
    let k0 = t.partition_point(|&v| v < from);
    let k_end = t.partition_point(|&v| v <= until + 2 * BAR_MS);
    let mut st = MacdState::new(set.0, set.1, set.2);
    let mut out = Vec::new();
    each_bar(t, p, off, BAR_MS, k0, k_end, |b, close, _, _| {
        out.push((b, close, st.push(close)));
        false
    });
    out
}

/// The end of the bar that breaks the colour, whatever the price did: no stop here.
pub fn break_at(bars: &[(i64, f64, f64)], off: i64, sd: f64, t_in: i64) -> Option<i64> {
    let b0 = bar_of(t_in, off, BAR_MS);
    let mut prev = None;
    let mut armed = false;
    for &(b, _, h) in bars {
        let h = sd * h;
        if let (true, Some(last)) = (b >= b0, prev) {
            if !armed {
                armed = h > 0.0 && last <= 0.0;
            } else if b > b0 && h < last {
                return Some(bar_end(b, off, BAR_MS));
            }
        }
        prev = Some(h);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_of(h: &[f64]) -> Vec<(i64, f64, f64)> {
        h.iter()
            .enumerate()
            .map(|(i, &x)| (i64::try_from(i).unwrap_or(0), 1.0, x))
            .collect()
    }

    #[test]
    fn a_colour_already_ours_at_the_fill_must_leave_and_come_back() {
        // the fill in bar 1; the histogram is ours, weakens, leaves, returns in bar 4, weakens in bar 6
        let b = run_of(&[1.0, 2.0, 1.0, -1.0, 1.0, 2.0, 1.5]);
        assert_eq!(break_at(&b, 0, 1.0, BAR_MS), Some(7 * BAR_MS));
    }

    #[test]
    fn no_cross_no_break() {
        let b = run_of(&[1.0, 2.0, 1.0, 0.5]);
        assert_eq!(break_at(&b, 0, 1.0, BAR_MS), None);
    }

    #[test]
    fn the_last_bar_read_is_not_closed() {
        let got = bars(&[0, 250, 500], &[1.0, 2.0, 3.0], 0, LIVE_SET, 500, 10_000);
        assert_eq!(got.len(), 2);
    }
}
