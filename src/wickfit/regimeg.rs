//! TK-1125 trend filter v7 (`kb/task/TK-1125/trend-filter/SPEC-v8.md` § 3a): the features of the short windows and of the two Kalman measures read from the TICKS up to the gate instant `g = t_in - LAT`, not from the
//! last completed minute bar. Rule В-339: computing code is Rust.
//!
//! Owner: «Минутная свеча запаздывает? У тебя ж тики есть». A minute bar that ends up to 60 s before the print hides the print's own minute; a record here holds the numbers the features need for the window that ENDS AT
//! `g`: every print with `t < g` and no other (the filter's own convention, `t < u_s`).
//!
//! The record of an instant `g` ([`GRec`]):
//! * price: the closes of the `NB + 1` g-anchored one-minute bars (bar `j` = prints in `[g - 60 (j + 1) s, g - 60 j s)`, close = its last print, `NaN` when it holds none) and the true ranges of the `NB` newest of them
//!   (`max(h - l, |h - pc|, |l - pc|) / pc`, `pc` = the close of the bar before, as `bars::true_range`); from them `Y`, `ER`, `S`, `Qt`, `R`, `V` of every window `W <= NB` (30 min, the short windows of spec v6);
//! * Kalman: the centre of the base's filter at the last grid second `s_g` with `u_s <= g` (the lag of the 1-second clock of the filter and of the base's decision walk: under one second), the centres `60 W` seconds
//!   earlier, and the sum and count of the displacement `D` over those seconds, for the windows `W` in [`KWS`].
//!
//! Every record is a function of the prints before `g` and of nothing else (test `a_record_never_changes_when_the_prints_after_g_change`). At a minute boundary the g-anchored bars ARE the minute bars, so the features
//! equal the bar-based ones (test `at_a_minute_boundary_the_record_features_equal_the_bar_features`); the per-coin thresholds stay the quantiles of the bar-based features over the minutes of the fit period.
//!
//! File `<SYM>.g42` (little endian): `b"G42B"`, `u32` count, then per record `t` `i64`, `cl[NB + 1]`, `tr[NB]`, `kc[8]`, `sd[7]` `f64`, `kn[7]` `u32`; sorted by `t`.

use super::regime::{median_of_sorted, Core, Feat, CONSTS};
use crate::wickentry::filter::grid_filter;
use crate::wickwalk::num::f64_from_usize;
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;

pub const MAGIC: &[u8; 4] = b"G42B";
/// the longest price window, minutes (the short windows of spec v6 end at 30)
pub const NB: usize = 30;
/// the windows of the Kalman measures, minutes
pub const KWS: [usize; 7] = [1, 5, 15, 30, 60, 120, 240];
const MIN_MS: i64 = 60_000;
/// bytes of one record
const REC_BYTES: usize = 8 + 8 * (NB + 1 + NB + 8 + 7) + 4 * 7;

/// The numbers of one gate instant.
#[derive(Clone, Debug, PartialEq)]
pub struct GRec {
    /// the instant, ms
    pub t: i64,
    /// the closes of the g-anchored bars `0 ..= NB` (bar 0 ends at `t`)
    pub cl: [f64; NB + 1],
    /// the true ranges of the bars `0 .. NB`
    pub tr: [f64; NB],
    /// the centre at `s_g` and at `s_g - 60 W` for the windows of [`KWS`]
    pub kc: [f64; 8],
    /// the sum of `D` over the seconds `s_g - 60 W + 1 ..= s_g`
    pub sd: [f64; 7],
    /// the valid seconds among them
    pub kn: [u32; 7],
}

/// `(close, high, low)` of the prints in `[a, b)`; all `NaN` when there is none.
fn bar_cht(t: &[i64], p: &[f64], a: i64, b: i64) -> (f64, f64, f64) {
    let i0 = t.partition_point(|&x| x < a);
    let i1 = t.partition_point(|&x| x < b);
    match p.get(i0..i1) {
        Some(s) if !s.is_empty() => (
            s.last().copied().unwrap_or(f64::NAN),
            s.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            s.iter().copied().fold(f64::INFINITY, f64::min),
        ),
        _ => (f64::NAN, f64::NAN, f64::NAN),
    }
}

/// The closes and the true ranges of the g-anchored bars from the prints (`t` ascending, ms) before `g`.
pub fn price_part(t: &[i64], p: &[f64], g: i64) -> ([f64; NB + 1], [f64; NB]) {
    let bars: Vec<(f64, f64, f64)> = (0..=NB)
        .map(|j| {
            let b = g - MIN_MS * i64::try_from(j).unwrap_or(0);
            bar_cht(t, p, b - MIN_MS, b)
        })
        .collect();
    let cl = std::array::from_fn(|j| bars.get(j).map_or(f64::NAN, |x| x.0));
    let tr = std::array::from_fn(|j| match (bars.get(j), bars.get(j + 1)) {
        (Some(&(_, hi, lo)), Some(&(pc, _, _)))
            if hi.is_finite() && lo.is_finite() && pc.is_finite() && pc > 0.0 =>
        {
            (hi - lo).max((hi - pc).abs()).max((lo - pc).abs()) / pc
        }
        _ => f64::NAN,
    });
    (cl, tr)
}

/// The Kalman numbers of the grid second `sg` from the chunk's prefix arrays (`pd[s]`, `pn[s]` = the sum of `D` and the count of valid seconds over the seconds `1 ..= s`).
fn kal_part(
    c: &[f64],
    pd: &[f64],
    pn: &[u32],
    sg: Option<usize>,
) -> ([f64; 8], [f64; 7], [u32; 7]) {
    let centre = |s: Option<usize>| {
        s.and_then(|s| c.get(s))
            .copied()
            .filter(|x| x.is_finite() && *x > 0.0)
            .unwrap_or(f64::NAN)
    };
    let back = |j: usize| -> Option<usize> {
        let w = KWS.get(j)?;
        sg?.checked_sub(60 * w)
    };
    let kc = std::array::from_fn(|j| {
        if j == 0 {
            centre(sg)
        } else {
            centre(back(j - 1))
        }
    });
    let sums = |j: usize| -> Option<(f64, u32)> {
        let (hi, lo) = (sg?, back(j)?);
        Some((
            pd.get(hi)? - pd.get(lo)?,
            pn.get(hi)?.checked_sub(*pn.get(lo)?)?,
        ))
    };
    let sd = std::array::from_fn(|j| sums(j).map_or(f64::NAN, |x| x.0));
    let kn = std::array::from_fn(|j| sums(j).map_or(0, |x| x.1));
    (kc, sd, kn)
}

/// The records of the instants `instants` (ms, any order) from one chunk: its prints `t`, `p`, the grid of `grid_filter(t, p, w0, ns)` as `y`, `c`, `sg`. The caller passes only instants whose windows lie inside the
/// chunk (an instant at least a day after `w0`; the warm-up day covers the longest window).
pub fn chunk_recs(
    t: &[i64],
    p: &[f64],
    w0: i64,
    y: &[f64],
    c: &[f64],
    sg: &[f64],
    instants: &[i64],
) -> Vec<GRec> {
    let len = y.len().min(c.len()).min(sg.len());
    let mut pd: Vec<f64> = Vec::with_capacity(len);
    let mut pn: Vec<u32> = Vec::with_capacity(len);
    let (mut ad, mut an) = (0.0f64, 0u32);
    pd.push(ad);
    pn.push(an);
    for ((&ys, &cs), &gs) in y.iter().zip(c).zip(sg).take(len).skip(1) {
        if ys.is_finite() && cs.is_finite() && gs.is_finite() && gs > 0.0 {
            an += 1;
            ad += (ys - cs) / gs;
        }
        pd.push(ad);
        pn.push(an);
    }
    instants
        .iter()
        .map(|&g| {
            let (cl, tr) = price_part(t, p, g);
            let s = usize::try_from((g - w0).div_euclid(1000))
                .ok()
                .filter(|&s| s < len);
            let (kc, sd, kn) = kal_part(c, &pd, &pn, s);
            GRec {
                t: g,
                cl,
                tr,
                kc,
                sd,
                kn,
            }
        })
        .collect()
}

/// The records of one chunk from its prints: the base's filter from `w0` over `ns` seconds, then [`chunk_recs`].
pub fn chunk_recs_from_prints(
    t: &[i64],
    p: &[f64],
    w0: i64,
    ns: usize,
    instants: &[i64],
) -> Vec<GRec> {
    let (y, c, sg) = grid_filter(t, p, w0, ns);
    chunk_recs(t, p, w0, &y, &c, &sg, instants)
}

fn lnr(a: f64, b: f64) -> f64 {
    if a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0 {
        (a / b).ln()
    } else {
        f64::NAN
    }
}

/// `(R, P, N)` of the window of `w` g-anchored bars: the move of the close, the path of the closes, and the NATR before the window start (the 180 completed minute bars before the minute that holds the window
/// start); `None` unless every close of the window and of the bar before it exists.
fn pwin(core: &Core, r: &GRec, w: usize) -> Option<(f64, f64, f64)> {
    if w == 0 || w > NB {
        return None;
    }
    let cl = r.cl.get(..=w)?;
    let mut path = 0.0f64;
    for pair in cl.windows(2) {
        if let [a, b] = pair {
            let x = lnr(*a, *b);
            if !x.is_finite() {
                return None;
            }
            path += x.abs();
        }
    }
    let mv = lnr(*cl.first()?, *cl.last()?);
    let nn = core.natr_at_ms(r.t - MIN_MS * i64::try_from(w).ok()?);
    mv.is_finite().then_some((mv, path, nn))
}

/// The Kalman window `(R_k, D)` of `w` minutes: the move of the centre and the mean signed displacement in sigmas; `None` unless all `60 w` seconds are valid and both centres are known.
fn kwin(r: &GRec, w: usize) -> Option<(f64, f64)> {
    let j = KWS.iter().position(|&x| x == w)?;
    let need = u32::try_from(60 * w).ok()?;
    if *r.kn.get(j)? != need {
        return None;
    }
    let (hi, lo) = (*r.kc.first()?, *r.kc.get(j + 1)?);
    if !(hi.is_finite() && lo.is_finite() && hi > 0.0 && lo > 0.0) {
        return None;
    }
    Some(((hi / lo).ln(), *r.sd.get(j)? / f64::from(need)))
}

/// Whether [`feat_g`] reads this feature (the short price windows and the Kalman measures); the hour features have no record.
pub fn g_supported(f: Feat) -> bool {
    match f {
        Feat::Y(w) | Feat::Er(w) | Feat::R(w) | Feat::V(w) | Feat::Qt(w) | Feat::S(w) => {
            (1..=NB).contains(&w)
        }
        Feat::Yk(w) | Feat::Rk(w) | Feat::Dk(w) | Feat::Dks(w) => KWS.contains(&w),
        // the bars `1 ..= w` of the record: `tr` holds the bars `0 .. NB`, so `w <= NB - 1`
        Feat::Sx(w) => (1..NB).contains(&w),
        _ => false,
    }
}

/// The feature `f` at the gate instant of the record, with the formulas of `Core::feat_at` over the g-anchored bars; `NaN` = unknown (a window with an empty bar, a missing NATR, a Kalman window with an invalid second).
pub fn feat_g(core: &Core, f: Feat, r: &GRec) -> f64 {
    let sqrt_w = |w: usize| f64_from_usize(w).sqrt();
    match f {
        Feat::Y(w) => match pwin(core, r, w) {
            Some((mv, _, nn)) if nn.is_finite() && nn > 0.0 => mv.abs() / (nn * sqrt_w(w)),
            _ => f64::NAN,
        },
        Feat::Er(w) => match pwin(core, r, w) {
            Some((mv, path, _)) if path > 0.0 => mv.abs() / path,
            _ => f64::NAN,
        },
        Feat::R(w) => pwin(core, r, w).map_or(f64::NAN, |x| x.0),
        Feat::V(w) => match pwin(core, r, w) {
            Some((_, path, nn)) if nn.is_finite() && nn > 0.0 => path / (nn * sqrt_w(w)),
            _ => f64::NAN,
        },
        Feat::S(w) => {
            let Some(trs) = r.tr.get(..w).filter(|_| w > 0) else {
                return f64::NAN;
            };
            let mut n = 0u32;
            for (j, &x) in trs.iter().enumerate() {
                let Some(off) = i64::try_from(j + 1).ok() else {
                    return f64::NAN;
                };
                let nn = core.natr_at_ms(r.t - MIN_MS * off);
                if !(x.is_finite() && nn.is_finite() && nn > 0.0) {
                    return f64::NAN;
                }
                n += u32::from(x >= CONSTS.spike_mult * nn);
            }
            f64::from(n)
        }
        Feat::Sx(w) => {
            let Some(trs) = r.tr.get(1..=w).filter(|_| (1..NB).contains(&w)) else {
                return f64::NAN;
            };
            let mut n = 0u32;
            for (j, &x) in trs.iter().enumerate() {
                // bar `j + 1` starts at `t - 60 s (j + 2)`: the NATR before the minute that holds that start
                let Some(off) = i64::try_from(j + 2).ok() else {
                    return f64::NAN;
                };
                let nn = core.natr_at_ms(r.t - MIN_MS * off);
                if !(x.is_finite() && nn.is_finite() && nn > 0.0) {
                    return f64::NAN;
                }
                n += u32::from(x >= CONSTS.spike_mult * nn);
            }
            f64::from(n)
        }
        Feat::Qt(w) => {
            let Some(trs) = r.tr.get(..w).filter(|_| w > 0) else {
                return f64::NAN;
            };
            if !trs.iter().all(|x| x.is_finite()) {
                return f64::NAN;
            }
            let mut v = trs.to_vec();
            v.sort_by(f64::total_cmp);
            let nn = i64::try_from(w)
                .ok()
                .map_or(f64::NAN, |o| core.natr_at_ms(r.t - MIN_MS * o));
            if nn.is_finite() && nn > 0.0 {
                median_of_sorted(&v) / nn
            } else {
                f64::NAN
            }
        }
        Feat::Rk(w) => kwin(r, w).map_or(f64::NAN, |x| x.0),
        Feat::Yk(w) => match (kwin(r, w), i64::try_from(w).ok()) {
            (Some((rk, _)), Some(o)) => {
                let nn = core.natr_at_ms(r.t - MIN_MS * o);
                if nn.is_finite() && nn > 0.0 {
                    rk.abs() / (nn * sqrt_w(w))
                } else {
                    f64::NAN
                }
            }
            _ => f64::NAN,
        },
        Feat::Dks(w) => kwin(r, w).map_or(f64::NAN, |x| x.1),
        Feat::Dk(w) => kwin(r, w).map_or(f64::NAN, |x| x.1.abs()),
        _ => f64::NAN,
    }
}

fn put_f64(b: &mut Vec<u8>, v: f64) {
    b.extend_from_slice(&v.to_le_bytes());
}

/// The bytes of a `g42` file (records sorted by `t`).
pub fn encode(recs: &[GRec]) -> Result<Vec<u8>> {
    let mut b = Vec::with_capacity(8 + recs.len() * REC_BYTES);
    b.extend_from_slice(MAGIC);
    b.extend_from_slice(&u32::try_from(recs.len())?.to_le_bytes());
    for r in recs {
        b.extend_from_slice(&r.t.to_le_bytes());
        for &x in r.cl.iter().chain(&r.tr).chain(&r.kc).chain(&r.sd) {
            put_f64(&mut b, x);
        }
        for &n in &r.kn {
            b.extend_from_slice(&n.to_le_bytes());
        }
    }
    Ok(b)
}

struct Cur<'a> {
    b: &'a [u8],
    p: usize,
}

impl Cur<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        let s = self
            .b
            .get(self.p..self.p + N)
            .and_then(|x| <[u8; N]>::try_from(x).ok())
            .context("g42 truncated")?;
        self.p += N;
        Ok(s)
    }

    fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_le_bytes(self.take::<8>()?))
    }
}

/// Parse the bytes of a `g42` file.
pub fn decode(b: &[u8]) -> Result<Vec<GRec>> {
    if b.get(..4).is_none_or(|m| m != MAGIC.as_slice()) {
        bail!("not a g42 file");
    }
    let mut cur = Cur { b, p: 4 };
    let n = usize::try_from(u32::from_le_bytes(cur.take::<4>()?))?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let t = i64::from_le_bytes(cur.take::<8>()?);
        let mut cl = [f64::NAN; NB + 1];
        let mut tr = [f64::NAN; NB];
        let mut kc = [f64::NAN; 8];
        let mut sd = [f64::NAN; 7];
        for slot in cl.iter_mut().chain(&mut tr).chain(&mut kc).chain(&mut sd) {
            *slot = cur.f64()?;
        }
        let mut kn = [0u32; 7];
        for slot in &mut kn {
            *slot = u32::from_le_bytes(cur.take::<4>()?);
        }
        out.push(GRec {
            t,
            cl,
            tr,
            kc,
            sd,
            kn,
        });
    }
    Ok(out)
}

pub fn write_g42(path: &Path, recs: &[GRec]) -> Result<()> {
    fs::write(path, encode(recs)?).with_context(|| format!("write {}", path.display()))
}

/// The records of a coin, found by instant.
#[derive(Clone, Debug)]
pub struct GStore {
    recs: Vec<GRec>,
}

impl GStore {
    pub fn new(mut recs: Vec<GRec>) -> GStore {
        recs.sort_by_key(|r| r.t);
        recs.dedup_by_key(|r| r.t);
        GStore { recs }
    }

    pub fn get(&self, t: i64) -> Option<&GRec> {
        let i = self.recs.binary_search_by_key(&t, |r| r.t).ok()?;
        self.recs.get(i)
    }

    pub fn len(&self) -> usize {
        self.recs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.recs.is_empty()
    }
}

/// `None` when the coin has no `g42` file.
pub fn read_g42(path: &Path) -> Result<Option<GStore>> {
    if !path.exists() {
        return Ok(None);
    }
    let b = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(Some(GStore::new(
        decode(&b).with_context(|| path.display().to_string())?,
    )))
}
