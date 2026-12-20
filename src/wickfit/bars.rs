//! The minute bars of one coin from the merged store `<root>/<SYM>.m42` and the candle statistics of the research: the true range, the NATR over the 180 candles before a minute, the trailing 24-h quote volume.
//! Port of `setups.coin_bars` / `setups.bar_events` (NATR part) and `levers.coin_series`; the store format is `breakout::bars42` (`decode_day` is the engine's own, not a copy).
//!
//! Bit-for-bit with numpy: the columns are the store's `i64` converted to `f64` and divided by 1e8 (prices) / 1e5 (quote volume) exactly as `cols[k] / 1e8`; a day the store does not hold stays NaN
//! (`np.full((5, n), np.nan)`); `np.maximum.reduce` propagates NaN (`np_max`); `np.nan_to_num` maps NaN to 0 and +-inf to the largest finite double (`nan_to_num`); the prefix sums are the left-to-right `np.cumsum`.
//! A window is "clean" only when none of its 180 TRs is non-finite, as in the Python (`bad` prefix count).
//! Known property of the Python, kept on purpose (the port is equal to it, not better): a TR that is +inf (a zero previous close) enters the prefix sums as 1.8e308 and absorbs every later difference of the sums, so the
//! NATR after such a minute is whatever the prefix arithmetic gives; the clean-window test is what keeps these out of a result.

use super::{DAY0, DAY1, DM, LOOK, NH, NPOS};
use crate::breakout::bars42::{decode_day, MAGIC_STORE};
use crate::wickwalk::num::{f32_from_f64, f64_from_i64, f64_from_usize};
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;

/// o, h, l, c (price units) and q (quote volume) of the working window: `NPOS` minutes, the first day is the NATR look-back only. NaN where the store has no day.
pub struct Minutes {
    pub o: Vec<f64>,
    pub h: Vec<f64>,
    pub l: Vec<f64>,
    pub c: Vec<f64>,
    pub q: Vec<f64>,
}

fn u32_at(b: &[u8], p: usize) -> Result<u32> {
    let s: [u8; 4] = b
        .get(p..p + 4)
        .and_then(|x| x.try_into().ok())
        .context("m42 truncated")?;
    Ok(u32::from_le_bytes(s))
}

impl Minutes {
    /// Buffers of `NPOS` NaN minutes, to be refilled by [`read_minutes_into`] for coin after coin (the sweep allocates them once per thread).
    pub fn new() -> Minutes {
        Minutes::with_len(NPOS)
    }

    /// Buffers of `n` NaN minutes (a window of another length than the stored one: `(day1 - DAY0 + 2) * DM` for the last day `day1`, TK-1125 month C).
    pub fn with_len(n: usize) -> Minutes {
        Minutes {
            o: vec![f64::NAN; n],
            h: vec![f64::NAN; n],
            l: vec![f64::NAN; n],
            c: vec![f64::NAN; n],
            q: vec![f64::NAN; n],
        }
    }
}

impl Default for Minutes {
    fn default() -> Self {
        Minutes::new()
    }
}

/// `setups.coin_bars` up to the candle arrays: `None` when the coin has no minute file or no day in `[DAY0 - 1, DAY1]`.
pub fn read_minutes(path: &Path) -> Result<Option<Minutes>> {
    let mut m = Minutes::new();
    Ok(if read_minutes_into(path, &mut m)? {
        Some(m)
    } else {
        None
    })
}

/// [`read_minutes`] into existing buffers (every minute is reset to NaN first, then the days of the store are written): `false` when the coin has no minute file or no day in the window.
pub fn read_minutes_into(path: &Path, m: &mut Minutes) -> Result<bool> {
    read_minutes_into_span(path, m, DAY1)
}

/// [`read_minutes_into`] for the window `[DAY0 - 1, day1]` (the buffers hold `(day1 - DAY0 + 2) * DM` minutes; a day past them is dropped by the bounds check below).
pub fn read_minutes_into_span(path: &Path, m: &mut Minutes, day1: i64) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    let b = fs::read(path).with_context(|| path.display().to_string())?;
    if b.get(..4) != Some(&MAGIC_STORE[..]) {
        bail!("{}: not an .m42", path.display());
    }
    let nd = u32_at(&b, 4)? as usize;
    for v in [&mut m.o, &mut m.h, &mut m.l, &mut m.c, &mut m.q] {
        v.fill(f64::NAN);
    }
    let mut got = false;
    let mut day = [0i64; 5 * DM];
    for k in 0..nd {
        let e = 12 + k * 12;
        let d = i64::from(u32_at(&b, e)? as i32);
        let (off, len) = (u32_at(&b, e + 4)? as usize, u32_at(&b, e + 8)? as usize);
        if !(DAY0 - 1..=day1).contains(&d) {
            continue;
        }
        let z = b.get(off..off + len).context("m42 chunk out of file")?;
        decode_day(z, &mut day).with_context(|| format!("{} day {d}", path.display()))?;
        let Ok(day_ix) = usize::try_from(d - DAY0 + 1) else {
            continue;
        };
        let p0 = day_ix * DM;
        let cols: [(f64, &mut Vec<f64>); 5] = [
            (1e8, &mut m.o),
            (1e8, &mut m.h),
            (1e8, &mut m.l),
            (1e8, &mut m.c),
            (1e5, &mut m.q),
        ];
        for (chunk, (div, dst)) in day.chunks_exact(DM).zip(cols) {
            if let Some(out) = dst.get_mut(p0..p0 + DM) {
                for (o, &v) in out.iter_mut().zip(chunk) {
                    *o = f64_from_i64(v) / div;
                }
            }
        }
        got = true;
    }
    Ok(got)
}

/// `np.nan_to_num`: NaN to 0, +inf / -inf to the largest finite double.
pub fn nan_to_num(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else if x == f64::INFINITY {
        f64::MAX
    } else if x == f64::NEG_INFINITY {
        f64::MIN
    } else {
        x
    }
}

/// `np.maximum`: NaN wins.
pub fn np_max(a: f64, b: f64) -> f64 {
    if a >= b || a.is_nan() {
        a
    } else {
        b
    }
}

/// The true range of every candle as a fraction of the previous close: `max(h - l, |h - pc|, |l - pc|) / pc`, `pc[0]` = NaN (into a reusable buffer).
pub fn true_range_into(h: &[f64], l: &[f64], c: &[f64], tr: &mut Vec<f64>) {
    tr.clear();
    let mut pc = f64::NAN;
    for ((&hi, &lo), &cl) in h.iter().zip(l).zip(c) {
        let a = hi - lo;
        let b = (hi - pc).abs();
        let cc = (lo - pc).abs();
        tr.push(np_max(np_max(a, b), cc) / pc);
        pc = cl;
    }
}

pub fn true_range(h: &[f64], l: &[f64], c: &[f64]) -> Vec<f64> {
    let mut tr = Vec::with_capacity(h.len());
    true_range_into(h, l, c, &mut tr);
    tr
}

/// The left-to-right prefix sums of `nan_to_num(x)`, with the leading 0 (`np.concatenate([[0.0], np.cumsum(np.nan_to_num(x))])`), into a reusable buffer.
pub fn prefix_into(x: &[f64], cs: &mut Vec<f64>) {
    cs.clear();
    let mut acc = 0.0f64;
    cs.push(acc);
    for &v in x {
        acc += nan_to_num(v);
        cs.push(acc);
    }
}

pub fn prefix_sums(x: &[f64]) -> Vec<f64> {
    let mut cs = Vec::with_capacity(x.len() + 1);
    prefix_into(x, &mut cs);
    cs
}

/// The count of non-finite values among the first `i` TRs, for every `i` (`bad[i]`, with the leading 0), into a reusable buffer.
pub fn bad_into(tr: &[f64], bad: &mut Vec<u32>) {
    bad.clear();
    let mut b = 0u32;
    bad.push(b);
    for &v in tr {
        if !v.is_finite() {
            b += 1;
        }
        bad.push(b);
    }
}

/// NATR at one candle `idx` of `look` candles: the mean TR over `[idx - look, idx - 1]`, NaN when fewer than `look` candles precede it or one of them has a non-finite TR (`setups.bar_events`).
#[inline]
pub fn natr_one(cs: &[f64], bad: &[u32], look: usize, idx: usize) -> f64 {
    let Some(lo) = idx.checked_sub(look) else {
        return f64::NAN;
    };
    match (bad.get(idx), bad.get(lo), cs.get(idx), cs.get(lo)) {
        (Some(&b1), Some(&b0), Some(&c1), Some(&c0)) if b1 - b0 == 0 => {
            (c1 - c0) / f64_from_usize(look)
        }
        _ => f64::NAN,
    }
}

/// NATR at every candle over `look` candles (`setups.bar_events` with `setups.LOOK = look`).
pub fn natr_full_look(h: &[f64], l: &[f64], c: &[f64], look: usize) -> Vec<f64> {
    let n = h.len();
    let tr = true_range(h, l, c);
    let cs = prefix_sums(&tr);
    let mut bad = Vec::with_capacity(n + 1);
    bad_into(&tr, &mut bad);
    (0..n).map(|i| natr_one(&cs, &bad, look, i)).collect()
}

/// NATR at every candle over the 180 candles of `setups.LOOK`.
pub fn natr_full(h: &[f64], l: &[f64], c: &[f64]) -> Vec<f64> {
    natr_full_look(h, l, c, LOOK)
}

/// `setups.coin_bars()[0]`: the NATR of the `NMIN` candles of the window as `f32` (the Python stores `astype(np.float32)`); `None` when the coin has no minute data.
pub fn natr_window(m: &Minutes) -> Vec<f32> {
    natr_window_look(m, LOOK)
}

/// [`natr_window`] over `look` candles (TK-1125 volatility cut-off study: 1 440 candles = the 24-h NATR); `look = LOOK` is the stored series bit for bit.
pub fn natr_window_look(m: &Minutes, look: usize) -> Vec<f32> {
    let full = natr_full_look(&m.h, &m.l, &m.c, look);
    full.get(DM..)
        .unwrap_or(&[])
        .iter()
        .map(|&x| f32_from_f64(x))
        .collect()
}

/// `levers.coin_series` with `setups.LOOK = look`: the NATR (f32) at the `NH` hour boundaries and the trailing 24-h quote volume at them.
pub fn hour_series_look(m: &Minutes, look: usize) -> (Vec<f32>, Vec<f64>) {
    hour_series_span(m, look, NH)
}

/// [`hour_series_look`] over `nh` hour boundaries (month C: `(day1 - DAY0 + 1) * 24`).
pub fn hour_series_span(m: &Minutes, look: usize, nh: usize) -> (Vec<f32>, Vec<f64>) {
    let full = natr_full_look(&m.h, &m.l, &m.c, look);
    let qcs = prefix_sums(&m.q);
    let mut nat = Vec::with_capacity(nh);
    let mut q24 = Vec::with_capacity(nh);
    for k in 0..nh {
        let hi = DM + k * 60;
        match (full.get(hi), qcs.get(hi), qcs.get(hi - DM)) {
            (Some(&f), Some(&q1), Some(&q0)) => {
                nat.push(f32_from_f64(f));
                q24.push(q1 - q0);
            }
            _ => {
                nat.push(f32::NAN);
                q24.push(f64::NAN);
            }
        }
    }
    (nat, q24)
}

/// `levers.coin_series` with the stored 180-candle NATR.
pub fn hour_series(m: &Minutes) -> (Vec<f32>, Vec<f64>) {
    hour_series_look(m, LOOK)
}
