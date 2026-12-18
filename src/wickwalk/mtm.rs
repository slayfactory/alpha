//! The mark-to-market column of the P3 kernel (`wick_p3_kernel.py`): every open position marked at each 1-s close; the drawdown of the series. Definitions as in the Python docstring:
//! the close of second `s` is the last print with `t < ms0 + (s + 1) x 1000 ms`, a position open at the close of `s` (entered in a second `<= s`, exited in a second `> s`) is worth `side x (close - entry) / entry x 500 $` minus the maker
//! fee of the entry; from the close of the second of its exit it is worth its realised net.

use super::kernel::{Fill, POS};
use super::num::{f64_from_i64, i64_from_f64, usize_from_f64};

pub const MK_BPS: f64 = 1.4;

/// `window_closes`: the 1-s closes of the tape slice -> (`sa` = the absolute second of the first print, `cl[k]` = the close of second `sa + k`). An empty tape has no closes.
pub fn window_closes(t: &[i64], p: &[f64], ms0: f64) -> (i64, Vec<f64>) {
    let (Some(&t_first), Some(&t_last), Some(&p_first)) = (t.first(), t.last(), p.first()) else {
        return (0, Vec::new());
    };
    let sa = i64_from_f64(((f64_from_i64(t_first) - ms0) / 1000.0).floor());
    let sb = i64_from_f64(((f64_from_i64(t_last) - ms0) / 1000.0).floor());
    let m = usize::try_from(sb - sa + 1).unwrap_or(0);
    let mut cl = Vec::with_capacity(m);
    let mut prints = t.iter().zip(p).peekable();
    let mut last = p_first;
    for k in 0..m {
        let u = ms0 + f64_from_i64(sa + k as i64 + 1) * 1000.0;
        // `t < u` on the float `u`, as integers: a millisecond is exact in `f64`, so `t < u` is `t < ceil(u)`
        let u_ms = i64_from_f64(u.ceil());
        while let Some((_, &pj)) = prints.next_if(|&(&tj, _)| tj < u_ms) {
            last = pj;
        }
        cl.push(last);
    }
    (sa, cl)
}

/// `mtm_add`: add the fills of one window to the coin's series. `acc_u[s + off] += the marks of the open fills at the close of second s`; `acc_s[s_out + off] += the realised net $ at the close of the exit second`. `fills` carry the entry index, the side and the entry price; `x` are the rows the walker returned for them (column 0 the exit index, column 4 the net bps).
/// Returns the number of marks added and the range `[lo, hi]` of the indices of the two series that were touched (`lo > hi`: none). A fill whose entry or exit lies outside the tape, or whose second falls outside the series, adds nothing.
pub fn mtm_add(
    t: &[i64],
    p: &[f64],
    ms0: f64,
    off: i64,
    fills: &[Fill],
    x: &[[f64; 8]],
    acc_u: &mut [f64],
    acc_s: &mut [f64],
) -> (usize, usize, usize) {
    mtm_add_sized(t, p, ms0, off, fills, x, &[], acc_u, acc_s)
}

/// `mtm_add` with the size path of the fills (`sz`, one row per fill as `kernel::stack_walk_sized` writes it: `[multiplier, cut print, size left after the cut, net bps of the cut piece]`; an empty slice or a fill without a row = the base size, no cut).
/// A fill of multiplier `m` is marked at `m` times the position; after its size cut (the second of the cut print `sc`) it is marked at `m x left`, the entry fee in proportion, and the net of the cut piece is booked at `sc` (the realised net of the second of its exit is the rest of `x[4]`).
/// A fill at the base size with no cut takes exactly the arithmetic of `mtm_add` (no new operation on its numbers).
pub fn mtm_add_sized(
    t: &[i64],
    p: &[f64],
    ms0: f64,
    off: i64,
    fills: &[Fill],
    x: &[[f64; 8]],
    sz: &[[f64; 4]],
    acc_u: &mut [f64],
    acc_s: &mut [f64],
) -> (usize, usize, usize) {
    let (sa, cl) = window_closes(t, p, ms0);
    let mut nmark = 0usize;
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    let fee = MK_BPS * 1e-4 * POS;
    let sec_of = |i: usize| {
        t.get(i)
            .map(|&v| i64_from_f64(((f64_from_i64(v) - ms0) / 1000.0).floor()))
    };
    for (ci, (f, r)) in fills.iter().zip(x).enumerate() {
        let (Some(s_in), Some(s_out)) = (sec_of(f.ie), sec_of(usize_from_f64(r[0]))) else {
            continue;
        };
        let first = usize::try_from(s_in - sa).unwrap_or(0);
        let n_s = usize::try_from(s_out - s_in).unwrap_or(0);
        let ia = usize::try_from(s_in + off).unwrap_or(0);
        // the size path: (multiplier, cut second or none, size left, the cut piece's net bps); the base size with no cut is `None`
        let path = sz
            .get(ci)
            .filter(|z| !(z[0].to_bits() == 1.0f64.to_bits() && z[1] < 0.0))
            .map(|z| (z[0], usize_from_f64(z[1].max(0.0)), z[1] >= 0.0, z[2], z[3]));
        let sc = path
            .filter(|z| z.2)
            .and_then(|z| sec_of(z.1))
            .map(|v| usize::try_from(v - s_in).unwrap_or(0));
        for (i, (c, u)) in cl
            .iter()
            .skip(first)
            .zip(acc_u.iter_mut().skip(ia))
            .take(n_s)
            .enumerate()
        {
            let q = f.sd * (c - f.ep) / f.ep;
            match path {
                None => *u += q * POS - fee,
                Some((m, _, _, left, _)) => {
                    let m_now = if sc.is_some_and(|s| i >= s) {
                        m * left
                    } else {
                        m
                    };
                    *u += (q * POS - fee) * m_now;
                }
            }
            nmark += 1;
        }
        let io = usize::try_from(s_out + off).unwrap_or(0);
        let mut booked = r[4];
        if let (Some(s), Some((_, _, _, _, piece))) = (sc, path) {
            if let Some(a) = acc_s.get_mut(usize::try_from(s_in + off).unwrap_or(0) + s) {
                *a += piece * 1e-4 * POS;
            }
            booked -= piece;
        }
        if let Some(a) = acc_s.get_mut(io) {
            *a += booked * 1e-4 * POS;
        }
        lo = lo.min(ia);
        hi = hi.max(io);
    }
    (nmark, lo, hi)
}

/// The additions one window makes to the coin's two series, in the order `mtm_add_sized` makes them: a null that re-walks only the windows a draw changes keeps this tape of every other window and replays it, so the series of
/// a draw is built by the SAME floating-point additions in the same order as a full re-walk (an addition into a non-zero second is order-dependent, so the tape stores the added values, not the window's own sums).
#[derive(Clone, Debug, Default)]
pub struct WinTape {
    /// per fill, in fill order: the first index of `acc_u` and the values added from there, one per second
    pub u_runs: Vec<(usize, Vec<f64>)>,
    /// the additions to `acc_s` in order: (index, value)
    pub s_adds: Vec<(usize, f64)>,
    /// the marks added
    pub nmark: usize,
}

impl WinTape {
    /// Add the tape to the two series (the additions of `mtm_add_sized`, bit for bit).
    pub fn replay(&self, acc_u: &mut [f64], acc_s: &mut [f64]) {
        for (ia, vals) in &self.u_runs {
            if let Some(dst) = acc_u.get_mut(*ia..*ia + vals.len()) {
                for (u, v) in dst.iter_mut().zip(vals) {
                    *u += *v;
                }
            }
        }
        for &(i, v) in &self.s_adds {
            if let Some(a) = acc_s.get_mut(i) {
                *a += v;
            }
        }
    }

    /// Append the touched seconds as inclusive intervals `[a, b]` (the runs of `acc_u` and the single seconds of `acc_s`).
    pub fn touched(&self, out: &mut Vec<(usize, usize)>) {
        for (ia, vals) in &self.u_runs {
            if let Some(last) = vals.len().checked_sub(1) {
                out.push((*ia, *ia + last));
            }
        }
        for &(i, _) in &self.s_adds {
            out.push((i, i));
        }
    }
}

/// `mtm_add_sized` without touching a series: the tape of the additions (`ns` = the length of the series, so the bounds are the same).
pub fn mtm_tape_sized(
    t: &[i64],
    p: &[f64],
    ms0: f64,
    off: i64,
    fills: &[Fill],
    x: &[[f64; 8]],
    sz: &[[f64; 4]],
    ns: usize,
) -> WinTape {
    let (sa, cl) = window_closes(t, p, ms0);
    let mut tape = WinTape::default();
    let fee = MK_BPS * 1e-4 * POS;
    let sec_of = |i: usize| {
        t.get(i)
            .map(|&v| i64_from_f64(((f64_from_i64(v) - ms0) / 1000.0).floor()))
    };
    for (ci, (f, r)) in fills.iter().zip(x).enumerate() {
        let (Some(s_in), Some(s_out)) = (sec_of(f.ie), sec_of(usize_from_f64(r[0]))) else {
            continue;
        };
        let first = usize::try_from(s_in - sa).unwrap_or(0);
        let n_s = usize::try_from(s_out - s_in).unwrap_or(0);
        let ia = usize::try_from(s_in + off).unwrap_or(0);
        let path = sz
            .get(ci)
            .filter(|z| !(z[0].to_bits() == 1.0f64.to_bits() && z[1] < 0.0))
            .map(|z| (z[0], usize_from_f64(z[1].max(0.0)), z[1] >= 0.0, z[2], z[3]));
        let sc = path
            .filter(|z| z.2)
            .and_then(|z| sec_of(z.1))
            .map(|v| usize::try_from(v - s_in).unwrap_or(0));
        let mut vals: Vec<f64> = Vec::new();
        for (i, c) in cl
            .iter()
            .skip(first)
            .take(n_s)
            .take(ns.saturating_sub(ia))
            .enumerate()
        {
            let q = f.sd * (c - f.ep) / f.ep;
            vals.push(match path {
                None => q * POS - fee,
                Some((m, _, _, left, _)) => {
                    let m_now = if sc.is_some_and(|s| i >= s) {
                        m * left
                    } else {
                        m
                    };
                    (q * POS - fee) * m_now
                }
            });
        }
        tape.nmark += vals.len();
        if !vals.is_empty() {
            tape.u_runs.push((ia, vals));
        }
        let io = usize::try_from(s_out + off).unwrap_or(0);
        let mut booked = r[4];
        if let (Some(s), Some((_, _, _, _, piece))) = (sc, path) {
            let i = usize::try_from(s_in + off).unwrap_or(0) + s;
            if i < ns {
                tape.s_adds.push((i, piece * 1e-4 * POS));
            }
            booked -= piece;
        }
        if io < ns {
            tape.s_adds.push((io, booked * 1e-4 * POS));
        }
    }
    tape
}

/// The largest MTM drawdown (`best_m` of the walker) of a coin's series from its touched intervals, then the two series are zero again. Only the touched seconds and the one after each run are stepped: a second with nothing in
/// either series leaves the running state as it is after its first step, so the skipped stretches change nothing and the result equals the scan of the whole span `[lo, hi + 1]` bit for bit.
pub fn series_dd_sparse(
    acc_u: &mut [f64],
    acc_s: &mut [f64],
    touched: &mut Vec<(usize, usize)>,
) -> f64 {
    touched.sort_unstable();
    let (mut cs, mut peak_m, mut best_m) = (0.0f64, 0.0f64, 0.0f64);
    let mut i = 0usize;
    while let Some(&(a, b0)) = touched.get(i) {
        let mut b = b0 + 1; // the first second after the run closes it
        i += 1;
        while let Some(&(a2, b2)) = touched.get(i) {
            if a2 > b + 1 {
                break;
            }
            b = b.max(b2 + 1);
            i += 1;
        }
        let end = b
            .min(acc_u.len().saturating_sub(1))
            .min(acc_s.len().saturating_sub(1));
        if a > end {
            continue;
        }
        let span = a..=end;
        if let (Some(ss), Some(su)) = (acc_s.get(span.clone()), acc_u.get(span.clone())) {
            for (&s_i, &u_i) in ss.iter().zip(su) {
                cs += s_i;
                let v = cs + u_i;
                if v > peak_m {
                    peak_m = v;
                }
                if peak_m - v > best_m {
                    best_m = peak_m - v;
                }
            }
        }
        if let Some(z) = acc_u.get_mut(span.clone()) {
            z.fill(0.0);
        }
        if let Some(z) = acc_s.get_mut(span) {
            z.fill(0.0);
        }
    }
    touched.clear();
    best_m
}

/// `drawdown`: the largest fall from the running maximum of `eq` (start 0).
pub fn drawdown(eq: &[f64]) -> f64 {
    let mut peak = 0.0;
    let mut best = 0.0;
    for &v in eq {
        if v > peak {
            peak = v;
        }
        let d = peak - v;
        if d > best {
            best = d;
        }
    }
    best
}
