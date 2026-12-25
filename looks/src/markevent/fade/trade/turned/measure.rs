//! What one row of the mark shows on the prints: S, the furthest print known at + 200 ms, and whether the window after the send passes it.
//! Pure functions over prints.

use super::super::super::day::Day;
use crate::markevent::f;

/// The ages of the index row tried: the middle one is the page's (`mark-spot.md`).
pub const LAGS: [i64; 3] = [750, 1_250, 1_750];
/// What a send knows: prints up to + 200 ms.
pub const KNOWN: i64 = 200;
/// The send: nothing before it can pass.
pub const SEND: i64 = 346;
/// The word's window and the windows beside it.
pub const WINDOWS: [i64; 3] = [60_000, 10_000, 30_000];
/// The look back for the furthest print and for the run's age.
pub const BACK: i64 = 60_000;
/// «Not passed by 0.5 %».
const HALF: f64 = 0.005;

/// S at `lag`: the futures' way from `s - lag` to `s + 200`, along the run, %. `None` without a print in `(s - lag, s + 200]`
/// or without a price at `s - lag`.
pub fn way_s(day: &Day, s: i64, w: f64, lag: i64) -> Option<f64> {
    let (a, b) = (s - lag, s + KNOWN);
    if day.at(a + 1) == day.at(b + 1) {
        return None;
    }
    let x = w * (day.last(b) / day.last(a) - 1.0) * 100.0;
    x.is_finite().then_some(x)
}

/// The prints of `[a, b]`.
fn between(day: &Day, a: i64, b: i64) -> impl Iterator<Item = (i64, f64)> + '_ {
    let (i, j) = (day.at(a), day.at(b + 1));
    day.t[i..j].iter().copied().zip(day.p[i..j].iter().copied())
}

/// The print of `[a, b]` furthest in the way `w`, the first of equals: `(t, price)`.
pub fn top(day: &Day, a: i64, b: i64, w: f64) -> Option<(i64, f64)> {
    between(day, a, b).fold(None, |best, (t, p)| match best {
        Some((_, q)) if w * p <= w * q => best,
        _ => Some((t, p)),
    })
}

/// The furthest print of the run known at + 200 ms, and the run's age: seconds from the opposite end of the 60 s to now.
pub fn known(day: &Day, s: i64, w: f64) -> Option<(f64, f64)> {
    let far = top(day, s - BACK, s + KNOWN, w)?.1;
    let start = top(day, s - BACK, s + KNOWN, -w)?.0;
    Some((far, f(s + KNOWN - start) / 1_000.0))
}

/// The push of the row from the price before the stamp to the furthest print of `[s, s + 200]`, never against the run.
pub fn push_of(day: &Day, s: i64, w: f64) -> f64 {
    let r = day.last(s - 1);
    let far = top(day, s, s + KNOWN, w).map_or(r, |x| x.1);
    let push = w * (far - r);
    if push.is_finite() {
        push.max(0.0)
    } else {
        0.0
    }
}

/// What the window after the send did to the known furthest print `far`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct After {
    /// passed within 60 s, 10 s, 30 s
    pub passed: [bool; 3],
    /// passed by more than one push of the row, within 60 s
    pub by_push: bool,
    /// passed by more than 0.5 %, within 60 s
    pub by_half: bool,
    /// how far beyond the furthest print of 60 s went, % (0 = never passed), and after how many seconds
    pub beyond: f64,
    pub secs: f64,
}

pub fn after(day: &Day, s: i64, w: f64, far: f64, push: f64) -> After {
    let mut out = After::default();
    let mut passed = [false; 3];
    for (x, window) in passed.iter_mut().zip(WINDOWS) {
        *x = top(day, s + SEND + 1, s + window, w).is_some_and(|(_, p)| w * p > w * far);
    }
    out.passed = passed;
    if let Some((t, p)) = top(day, s + SEND + 1, s + WINDOWS[0], w) {
        let over = w * (p - far);
        if over > 0.0 {
            out.by_push = over > push;
            out.by_half = over / far > HALF;
            out.beyond = over / far * 100.0;
            out.secs = f(t - s) / 1_000.0;
        }
    }
    out
}

/// Whole seconds of `(s + 346, s + 60 s]` without a print.
pub fn empty_seconds(day: &Day, s: i64) -> u32 {
    (0..60_i64)
        .filter(|k| {
            let a = s + SEND + 1 + k * 1_000;
            let b = (a + 1_000).min(s + BACK + 1);
            a < b && day.at(a) == day.at(b)
        })
        .map(|_| 1)
        .sum()
}
