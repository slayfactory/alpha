//! `new-highs wall`, the resting limit: a limit at a level from the wall we could know (the mark row by its stamp + 90 ms), moved with it, met by ANY print of the held hours, not only by listed blows.
//! A touch = a print at or beyond the level after a print before it; one touch a level and side in 60 s. The result is the last print 1 / 10 / 60 s later against the level, plus = our way; the signals
//! are the first print of the last 10 s that stands 1 % (2.5 %) from the price a second before it, the blow's way. The held hours are those that hold a listed blow (and the gate's days): a selection.

use super::bound::{bound_price, num};
use super::event::DAY_MS;
use super::stats::{Rng, SEED};
use super::wall_stream::Marks;
use crate::wickentry::book::HOUR_MS;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::CoinTape;
use anyhow::Result;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

pub const LEVELS: [f64; 8] = [-3.0, -2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0];
pub const HORIZONS_MS: [i64; 3] = [1_000, 10_000, 60_000];
/// The sizes of the two signals, %.
pub const SIGNALS: [f64; 2] = [1.0, 2.5];
const LAG_MS: i64 = 90;
const STALE_MS: i64 = 10_000;
/// A level is not met twice within this.
const COOL_MS: i64 = 60_000;
/// The signals are looked for this far back.
const BACK_MS: i64 = 10_000;
/// A blow is a move within this.
const SIGNAL_MS: i64 = 1_000;
/// An order needs this long to arrive.
const FLIGHT_MS: i64 = 4;
const DRAWS: usize = 4_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub t: i64,
    pub sd: i8,
    pub level: usize,
    pub r: [f64; 3],
    /// ms from the signal to the touch; `None` = no signal in the last 10 s
    pub after: [Option<i64>; 2],
}

/// ms from the first print of the last 10 s that stands `size` % off the price a second before it to `t[at]`.
fn after_signal(t: &[i64], p: &[f64], at: usize, sd: i8, size: f64) -> Option<i64> {
    let now = *t.get(at)?;
    let from = t.partition_point(|&x| x < now - BACK_MS);
    for k in from..=at {
        let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
            break;
        };
        let before = t.partition_point(|&x| x <= tk - SIGNAL_MS).checked_sub(1);
        let Some(&r) = before.and_then(|j| p.get(j)) else {
            continue;
        };
        if f64::from(sd) * (r - pk) / r * 100.0 >= size {
            return Some(now - tk);
        }
    }
    None
}

/// The touches of the prints in `[from, till)`; `last` = when each side and level was met before.
#[allow(clippy::too_many_arguments)]
pub fn touches(
    t: &[i64],
    p: &[f64],
    marks: &Marks,
    bound: f64,
    from: i64,
    till: i64,
    last: &mut [[i64; 8]; 2],
    out: &mut Vec<Touch>,
) {
    let start = t.partition_point(|&x| x < from);
    let mut row = marks.t.partition_point(|&x| x <= from - LAG_MS - STALE_MS);
    for k in start.max(1)..t.len() {
        let (Some(&now), Some(&price), Some(&prev)) = (t.get(k), p.get(k), p.get(k - 1)) else {
            break;
        };
        if now >= till {
            break;
        }
        while marks.t.get(row).is_some_and(|&x| x <= now - LAG_MS) {
            row += 1;
        }
        let Some(i) = row.checked_sub(1) else {
            continue;
        };
        let (Some(&stamp), Some(&mark)) = (marks.t.get(i), marks.mark.get(i)) else {
            continue;
        };
        if now - stamp > STALE_MS || stamp > now - LAG_MS {
            continue;
        }
        let mark = f64_from_i64(mark) / 1e8;
        for (sd, seen) in [1i8, -1].into_iter().zip(last.iter_mut()) {
            let s = f64::from(sd);
            let wall = bound_price(mark, bound, sd);
            // before the nearest level: no level of this side can be met
            if s * (wall - price) / wall * 100.0 < LEVELS[0] {
                continue;
            }
            for (l, (&level, met)) in LEVELS.iter().zip(seen.iter_mut()).enumerate() {
                let here = wall * (1.0 - s * level / 100.0);
                if s * (here - price) < 0.0 || s * (here - prev) >= 0.0 || now - *met < COOL_MS {
                    continue;
                }
                *met = now;
                let r = HORIZONS_MS.map(|h| {
                    let j = t.partition_point(|&x| x <= now + h).saturating_sub(1);
                    let q = p.get(j).copied().unwrap_or(price);
                    s * (q - here) / here * 100.0
                });
                out.push(Touch {
                    t: now,
                    sd,
                    level: l,
                    r,
                    after: SIGNALS.map(|size| after_signal(t, p, k, sd, size)),
                });
            }
        }
    }
}

/// A touch with whose it is.
struct Held {
    coin: usize,
    bound: f64,
    touch: Touch,
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let (a, b) = (v.get(n.checked_sub(1)? / 2)?, v.get(n / 2)?);
    Some(f64::midpoint(*a, *b))
}

/// The 2.5 % and 97.5 % of the mean over draws of the coin-days.
fn band(set: &[&Held], h: usize) -> (Option<f64>, Option<f64>) {
    let mut days: BTreeMap<(usize, i64), (f64, f64)> = BTreeMap::new();
    for x in set {
        let slot = days
            .entry((x.coin, x.touch.t.div_euclid(DAY_MS)))
            .or_default();
        slot.0 += x.touch.r.get(h).copied().unwrap_or(0.0);
        slot.1 += 1.0;
    }
    let days: Vec<(f64, f64)> = days.into_values().collect();
    if days.len() < 2 {
        return (None, None);
    }
    let mut rng = Rng(SEED);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut s, mut n) = (0.0, 0.0);
            for _ in 0..days.len() {
                if let Some(&(x, y)) = days.get(rng.below(days.len())) {
                    s += x;
                    n += y;
                }
            }
            s / n
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let at = |q: f64| {
        draws
            .get(usize_from_f64((q * f64_from_usize(DRAWS - 1)).round()))
            .copied()
    };
    (at(0.025), at(0.975))
}

fn table(all: &[Held]) -> String {
    let mut s = String::from("side\tbounds\tlevel_pct\ttouches\tcoin_days");
    for h in HORIZONS_MS {
        let h = h / 1_000;
        let _ = write!(s, "\tmean_{h}s\tlo_{h}s\thi_{h}s\tmed_{h}s");
    }
    for size in SIGNALS {
        let _ = write!(
            s,
            "\tsig{size}_share\tsig{size}_under_4ms\tsig{size}_med_ms"
        );
    }
    s.push('\n');
    for (side, label) in [(0i8, "both"), (1, "fall"), (-1, "rise")] {
        for group in ["all", "10", "15", "other"] {
            for (l, level) in LEVELS.iter().enumerate() {
                let set: Vec<&Held> = all
                    .iter()
                    .filter(|x| x.touch.level == l && (side == 0 || x.touch.sd == side))
                    .filter(|x| {
                        let is = |b: f64| (x.bound - b).abs() < 1e-9;
                        match group {
                            "10" => is(0.10),
                            "15" => is(0.15),
                            "other" => !is(0.10) && !is(0.15),
                            _ => true,
                        }
                    })
                    .collect();
                let mut days: Vec<(usize, i64)> = set
                    .iter()
                    .map(|x| (x.coin, x.touch.t.div_euclid(DAY_MS)))
                    .collect();
                days.sort_unstable();
                days.dedup();
                let n = f64_from_usize(set.len());
                let _ = write!(
                    s,
                    "{label}\t{group}\t{level}\t{}\t{}",
                    set.len(),
                    days.len()
                );
                for h in 0..HORIZONS_MS.len() {
                    let v: Vec<f64> = set
                        .iter()
                        .map(|x| x.touch.r.get(h).copied().unwrap_or(0.0))
                        .collect();
                    let (lo, hi) = band(&set, h);
                    let mean = (n > 0.0).then(|| v.iter().sum::<f64>() / n);
                    let _ = write!(
                        s,
                        "\t{}\t{}\t{}\t{}",
                        num(mean),
                        num(lo),
                        num(hi),
                        num(median(v))
                    );
                }
                for k in 0..SIGNALS.len() {
                    let got: Vec<i64> = set
                        .iter()
                        .filter_map(|x| x.touch.after.get(k).copied().flatten())
                        .collect();
                    let m = f64_from_usize(got.len());
                    let soon = got.iter().filter(|&&d| d < FLIGHT_MS).count();
                    let _ = write!(
                        s,
                        "\t{}\t{}\t{}",
                        num((n > 0.0).then(|| m / n)),
                        num((m > 0.0).then(|| f64_from_usize(soon) / m)),
                        num(median(got.iter().map(|&d| f64_from_i64(d)).collect()))
                    );
                }
                s.push('\n');
            }
        }
    }
    s
}

/// The table of the resting limit over every held hour of `first_day ..= last_day`, and the hours read.
pub fn run(
    mark: &Path,
    root: &Path,
    first_day: i64,
    last_day: i64,
    coins: &[(String, f64)],
) -> Result<(String, usize)> {
    let mut all = Vec::new();
    let mut hours = 0;
    for (coin, (sym, bound)) in coins.iter().enumerate() {
        let marks = Marks::load(mark, sym)?;
        let mut tape = CoinTape::with_last_day(root, sym, last_day);
        let mut last = [[i64::MIN / 2; 8]; 2];
        let held = marks.hours.iter().filter(|(&h, &ok)| {
            let day = h.div_euclid(24);
            ok && day >= first_day && day <= last_day
        });
        for (&h, _) in held {
            let (from, till) = (h * HOUR_MS, (h + 1) * HOUR_MS);
            let sl = tape.slice(from - BACK_MS - SIGNAL_MS, till + HORIZONS_MS[2] + 1, from);
            let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
            let mut got = Vec::new();
            touches(&sl.t, &p, &marks, *bound, from, till, &mut last, &mut got);
            hours += 1;
            all.extend(got.into_iter().map(|touch| Held {
                coin,
                bound: *bound,
                touch,
            }));
        }
    }
    Ok((table(&all), hours))
}
