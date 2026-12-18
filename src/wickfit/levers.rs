//! The lever inputs and the per-coin fit helpers the P5 runs call: ports of `levers.second_arrays`, `levers.gate_masks`, `levers.predict_class`, `levers.SELECTORS`, the return flags of a wick (`wick_p5.coin_job`),
//! `coin_fit.known_mask` and `coin_fit.ladder_of`. Each function keeps the operation order of its Python so a result is the Python's bit for bit; the tests of this module hold the numpy values.
//!
//! Tape prices stay integers (`i64` ×1e8, the tick store's own); `px` is the one conversion, the same `pe8 / 1e8` the Python makes before it compares.

use super::{HALF_BACK_S, KNOWN, NH, QS, STEP, T0_MS};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};

/// "No print in this second" markers of [`second_arrays`] (the Python's `+inf` / `-inf`).
pub const NO_MIN: i64 = i64::MAX;
pub const NO_MAX: i64 = i64::MIN;

/// The price of an `i64` ×1e8 print as the Python reads it (`pe8 / 1e8`); the no-print markers become `+inf` / `-inf`.
pub fn px(pe8: i64) -> f64 {
    if pe8 == NO_MIN {
        f64::INFINITY
    } else if pe8 == NO_MAX {
        f64::NEG_INFINITY
    } else {
        f64_from_i64(pe8) / 1e8
    }
}

/// `levers.second_arrays(t, p, w0, lat, ns)`: second `s` holds the prints with `t` in `[w0 + s STEP + lat, w0 + (s+1) STEP + lat)`; `send[s]` = the index of the first print of the next second; `smin` / `smax` = the lowest /
/// highest print of the second (`NO_MIN` / `NO_MAX` when it has none). `t` ms, `pe8` ×1e8, ascending `t`.
pub fn second_arrays(
    t: &[i64],
    pe8: &[i64],
    w0: i64,
    lat: i64,
    ns: usize,
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let mut send = Vec::with_capacity(ns);
    let mut smin = Vec::with_capacity(ns);
    let mut smax = Vec::with_capacity(ns);
    let mut j = t.iter().take_while(|&&v| v < w0 + lat).count();
    let mut prints = t
        .get(j..)
        .unwrap_or(&[])
        .iter()
        .zip(pe8.get(j..).unwrap_or(&[]))
        .peekable();
    for s in 0..ns {
        let edge = w0 + (s as i64 + 1) * STEP + lat;
        let (mut lo, mut hi) = (NO_MIN, NO_MAX);
        while let Some((_, &v)) = prints.next_if(|&(&tj, _)| tj < edge) {
            if v < lo {
                lo = v;
            }
            if v > hi {
                hi = v;
            }
            j += 1;
        }
        send.push(j as i64);
        smin.push(lo);
        smax.push(hi);
    }
    (send, smin, smax)
}

/// One selector of the watchlist gate: `levers.SELECTORS[i]` = (name, N of the top list or 0 for none, k wicks, W minutes, extra).
pub struct Selector {
    pub name: &'static str,
    pub n: i64,
    pub k: i64,
    pub w: i64,
    pub extra: Extra,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    None,
    /// the coin's earlier bursts are mostly class A at the start of the case
    A,
    /// the last wick returned (half back within `HALF_BACK_S`)
    R,
}

const H24: i64 = 24 * 60;
const H72: i64 = 72 * 60;

/// `levers.SELECTORS`.
pub const SELECTORS: [Selector; 10] = [
    Selector {
        name: "all coins, armed 24 h (no list)",
        n: 0,
        k: 1,
        w: H24,
        extra: Extra::None,
    },
    Selector {
        name: "top 20, armed 24 h",
        n: 20,
        k: 1,
        w: H24,
        extra: Extra::None,
    },
    Selector {
        name: "top 20, armed 72 h",
        n: 20,
        k: 1,
        w: H72,
        extra: Extra::None,
    },
    Selector {
        name: "top 20, armed 60 min",
        n: 20,
        k: 1,
        w: 60,
        extra: Extra::None,
    },
    Selector {
        name: "top 20, 2 wicks in 24 h",
        n: 20,
        k: 2,
        w: H24,
        extra: Extra::None,
    },
    Selector {
        name: "top 20, 3 wicks in 24 h",
        n: 20,
        k: 3,
        w: H24,
        extra: Extra::None,
    },
    Selector {
        name: "top 20, armed 24 h, own bursts mostly A",
        n: 20,
        k: 1,
        w: H24,
        extra: Extra::A,
    },
    Selector {
        name: "top 20, armed 24 h, last wick returned",
        n: 20,
        k: 1,
        w: H24,
        extra: Extra::R,
    },
    Selector {
        name: "top 10, armed 24 h",
        n: 10,
        k: 1,
        w: H24,
        extra: Extra::None,
    },
    Selector {
        name: "top 40, armed 24 h",
        n: 40,
        k: 1,
        w: H24,
        extra: Extra::None,
    },
];
/// `levers.MAIN_SEL`.
pub const MAIN_SEL: usize = 1;

/// `np.searchsorted(a, v, side="right")` of an ascending `f64` array against an integer `v` (compared as doubles, as numpy does for int64 vs float64).
fn upper(a: &[f64], v: i64) -> usize {
    let x = f64_from_i64(v);
    a.partition_point(|&e| e <= x)
}

/// `levers.gate_masks`: the `int8` mask over the second grid `us` (ms) for one selector of one coin.
/// `tk`: the known times of the coin's wicks (ascending, ms); `retk` / `retflag`: per wick, the instant its half return is known and whether it came within `HALF_BACK_S`;
/// `rank_c`: the coin's rank row (`NH` values of `i16`, [`super::watch::rank_table`] column); `pred_a`: the coin's earlier bursts are mostly A at the start of the case.
pub fn gate_masks(
    us: &[i64],
    tk: &[f64],
    retk: &[f64],
    retflag: &[bool],
    rank_c: &[i16],
    sel: &Selector,
    pred_a: bool,
) -> Vec<i8> {
    let w = sel.w * 60_000;
    let mut m = Vec::with_capacity(us.len());
    for &u in us {
        let cnt = upper(tk, u) as i64 - upper(tk, u - w) as i64;
        let mut ok = cnt >= sel.k;
        if sel.n != 0 {
            let h = (u - T0_MS).div_euclid(3_600_000);
            let rk = usize::try_from(h)
                .ok()
                .filter(|&hu| hu < NH)
                .and_then(|hu| rank_c.get(hu))
                .map_or(0, |&r| i64::from(r));
            ok &= rk >= 1 && rk <= sel.n;
        }
        match sel.extra {
            Extra::A => ok &= pred_a,
            Extra::R => {
                let fl = upper(tk, u).checked_sub(1).is_some_and(|ix| {
                    retflag.get(ix).copied().unwrap_or(false)
                        && retk.get(ix).is_some_and(|&r| f64_from_i64(u) >= r)
                });
                ok &= fl;
            }
            Extra::None => {}
        }
        m.push(i8::from(ok));
    }
    m
}

/// `np.nan_to_num(x, nan=r)`: NaN to `r`, +-inf to the largest finite double.
fn nan_to_num_with(x: f64, r: f64) -> f64 {
    if x.is_nan() {
        r
    } else if x == f64::INFINITY {
        f64::MAX
    } else if x == f64::NEG_INFINITY {
        f64::MIN
    } else {
        x
    }
}

/// The return flags of a coin's wicks (`wick_p5.coin_job`): `retk = max(tk, tx + nan_to_num(half, nan=1e12) x 1000)` (NaN propagates as in `np.maximum`), `retflag = nan_to_num(half, nan=1e9) <= HALF_BACK_S`.
pub fn return_flags(tk: &[f64], tx: &[f64], half: &[f64]) -> (Vec<f64>, Vec<bool>) {
    let retk = tk
        .iter()
        .zip(tx)
        .zip(half)
        .map(|((&k, &x), &h)| {
            let v = x + nan_to_num_with(h, 1e12) * 1000.0;
            if k >= v || k.is_nan() {
                k
            } else {
                v
            }
        })
        .collect();
    let flag = half
        .iter()
        .map(|&h| nan_to_num_with(h, 1e9) <= HALF_BACK_S)
        .collect();
    (retk, flag)
}

/// `levers.predict_class(cls, tl, D)`: the majority class of the bursts known at `d` (`tl + KNOWN <= d`, a finite class); NaN with fewer than 3 known; a tie goes to the last known class when it is among the tied, else the lowest tied.
/// Returns the class and the counts of classes 0, 1, 2.
pub fn predict_class(cls: &[f64], tl: &[f64], d: f64) -> (f64, [f64; 3]) {
    let kn: Vec<f64> = cls
        .iter()
        .zip(tl)
        .filter(|&(&c, &t)| t + KNOWN <= d && c.is_finite())
        .map(|(&c, _)| c)
        .collect();
    let Some(&last) = kn.last().filter(|_| kn.len() >= 3) else {
        return (f64::NAN, [0.0; 3]);
    };
    // The counts are whole numbers: integers here (an equality on `f64` counts is `clippy::float_cmp`), `f64` only in the returned array.
    let mut cnt = [0u32; 3];
    for &c in &kn {
        if let Some(n) = class_index(c).and_then(|i| cnt.get_mut(usize::from(i))) {
            *n += 1;
        }
    }
    let top = cnt.iter().copied().max().unwrap_or(0);
    let tied: Vec<u8> = (0u8..3)
        .zip(cnt)
        .filter(|&(_, n)| n == top)
        .map(|(i, _)| i)
        .collect();
    let counts = cnt.map(f64::from);
    match (tied.as_slice(), class_index(last)) {
        (&[only], _) => (f64::from(only), counts),
        (_, Some(li)) if tied.contains(&li) => (last, counts),
        (&[first, ..], _) => (f64::from(first), counts),
        // `tied` is never empty (`top` is one of the counts): kept for the match to be total
        ([], _) => (f64::NAN, counts),
    }
}

/// The class of a burst stored as a whole `f64`: 0, 1, 2 (the truncation `c as usize` of the Python `int(c)`, a negative class saturates to 0), `None` from 3 up.
fn class_index(c: f64) -> Option<u8> {
    if c < 1.0 {
        Some(0)
    } else if c < 2.0 {
        Some(1)
    } else if c < 3.0 {
        Some(2)
    } else {
        None
    }
}

/// `coin_fit.known_mask(t_last, D)`: the bursts known at the decision `d`.
pub fn known_mask(t_last: &[f64], d: f64) -> Vec<bool> {
    t_last.iter().map(|&t| t + KNOWN <= d).collect()
}

/// `coin_fit.ladder_of(depths)`: the 15 / 30 / 50 / 70 / 85 % quantiles (numpy `linear`) of the finite positive depths; `None` with fewer than 2.
pub fn ladder_of(depths: &[f64]) -> Option<[f64; 5]> {
    let mut x: Vec<f64> = depths
        .iter()
        .copied()
        .filter(|d| d.is_finite() && *d > 0.0)
        .collect();
    if x.len() < 2 {
        return None;
    }
    x.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = x.len();
    let mut out = [0.0; 5];
    for (o, &q) in out.iter_mut().zip(QS.iter()) {
        let vi = f64_from_usize(n - 1) * q;
        let prev = vi.floor();
        let t = vi - prev;
        let pi = usize_from_f64(prev).min(n - 1);
        let ni = (pi + 1).min(n - 1);
        let (Some(&a), Some(&b)) = (x.get(pi), x.get(ni)) else {
            return None;
        };
        let diff = b - a;
        // numpy `_lerp`: a + diff x t, and for t >= 0.5 b - diff x (1 - t)
        *o = if t >= 0.5 {
            b - diff * (1.0 - t)
        } else {
            a + diff * t
        };
    }
    Some(out)
}
