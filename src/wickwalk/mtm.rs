//! The mark-to-market column of the P3 kernel (`wick_p3_kernel.py`): every open position marked at each 1-s close; the drawdown of the series. Definitions as in the Python docstring:
//! the close of second `s` is the last print with `t < ms0 + (s + 1) x 1000 ms`, a position open at the close of `s` (entered in a second `<= s`, exited in a second `> s`) is worth `side x (close - entry) / entry x 500 $` minus the maker
//! fee of the entry; from the close of the second of its exit it is worth its realised net.

use super::kernel::POS;

pub const MK_BPS: f64 = 1.4;

/// `window_closes`: the 1-s closes of the tape slice -> (`sa` = the absolute second of the first print, `cl[k]` = the close of second `sa + k`).
pub fn window_closes(t: &[i64], p: &[f64], ms0: f64) -> (i64, Vec<f64>) {
    let n = t.len();
    let sa = ((t[0] as f64 - ms0) / 1000.0).floor() as i64;
    let sb = ((t[n - 1] as f64 - ms0) / 1000.0).floor() as i64;
    let m = (sb - sa + 1) as usize;
    let mut cl = Vec::with_capacity(m);
    let mut j = 0usize;
    let mut last = p[0];
    for k in 0..m {
        let u = ms0 + ((sa + k as i64 + 1) as f64) * 1000.0;
        while j < n && (t[j] as f64) < u {
            last = p[j];
            j += 1;
        }
        cl.push(last);
    }
    (sa, cl)
}

/// `mtm_add`: add the fills of one window to the coin's series. `acc_u[s + off] += the marks of the open fills at the close of second s`; `acc_s[s_out + off] += the realised net $ at the close of the exit second`. `ie`, `kx` index `t` / `p`.
/// Returns the number of marks added and the range `[lo, hi]` of the indices of the two series that were touched (`lo > hi`: none).
#[allow(clippy::too_many_arguments)]
pub fn mtm_add(
    t: &[i64],
    p: &[f64],
    ms0: f64,
    off: i64,
    ie: &[usize],
    kx: &[usize],
    sd: &[f64],
    pin: &[f64],
    net_bps: &[f64],
    acc_u: &mut [f64],
    acc_s: &mut [f64],
) -> (usize, usize, usize) {
    let (sa, cl) = window_closes(t, p, ms0);
    let mut nmark = 0usize;
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    let fee = MK_BPS * 1e-4 * POS;
    for f in 0..ie.len() {
        let s_in = ((t[ie[f]] as f64 - ms0) / 1000.0).floor() as i64;
        let s_out = ((t[kx[f]] as f64 - ms0) / 1000.0).floor() as i64;
        for s in s_in..s_out {
            let r = sd[f] * (cl[(s - sa) as usize] - pin[f]) / pin[f];
            acc_u[(s + off) as usize] += r * POS - fee;
            nmark += 1;
        }
        acc_s[(s_out + off) as usize] += net_bps[f] * 1e-4 * POS;
        lo = lo.min((s_in + off) as usize);
        hi = hi.max((s_out + off) as usize);
    }
    (nmark, lo, hi)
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
