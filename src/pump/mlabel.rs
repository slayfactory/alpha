//! Market labels (TK-965 amendment 8 §1, PS-1258): outcomes of the market itself from every decision point, independent of
//! any run. Values in σ5 units (f32), close time in ns (i64); a censored label is NaN with close = i64::MAX.
//!
//! Data shape: per decision d (time t = `dec.t[d]`, σ5 = `dec.sigma5[d]`) 11 labels, in this order (`ML_NAMES`):
//! U_5m, D_5m, U_60m, D_60m, U_nd, D_nd, R_5m, R_60m, S_1, S_2, S_4.
//! p0 = mid of the exact book at t (the ladder state after the last book message with exchange time ≤ t, as the fill
//! engine reads it); an unverified / one-sided book → the last trade price before t. σ = max(σ5, 20 bps) (NaN → 20 bps).
//!
//! - U_h = max trade price over (t, t+h] / p0 − 1 and D_h = 1 − min trade price over (t, t+h] / p0, in σ units, h = 5 / 60
//!   min, close t + h; U_nd / D_nd the same over (t, t_{d+1}], close t_{d+1} (the last decision point has no next one:
//!   censored). No trade in the window → 0 (the price did not leave p0; counted). Not clamped at 0 otherwise.
//! - R_h = (last trade price at t + h) / p0 − 1 in σ units, close t + h.
//! - S_k, k ∈ {1, 2, 4}: follow the trades after t. The direction is the side that first moves k·σ·p0 away from p0 (the
//!   side of the first k·σ5 excursion); its running extreme is followed until the price reverses by k·σ·p0 from it. Label =
//!   (extreme / p0 − 1) / σ (signed, |S_k| ≥ k), close = the reversal print. A reading of "either direction first: the side
//!   whose running extreme is reached first and then reversed" that cannot give the degenerate 0 swing of a clean breakout.
//!
//! Censoring: a label whose close lies after the horizon (W end, or the last trade of the stream when earlier) is
//! censored; a swing that has not reversed (or not started) by the horizon is censored.
//!
//! Everything is exact at trade level: whole seconds inside a window come from the per-second sparse tables, the partial
//! seconds at both edges are scanned trade by trade. Only trades with ts > t are read, and a label is usable at T only if
//! its close time is < T (`usable`), which the fitting side asserts.

use super::label::R_FLOOR;
use super::pass::{Decisions, Market, NO_LADDER, NS_MIN};

pub const N_ML: usize = 11;
pub const ML_NAMES: [&str; N_ML] = [
    "U_5m", "D_5m", "U_60m", "D_60m", "U_nd", "D_nd", "R_5m", "R_60m", "S_1", "S_2", "S_4",
];
pub const NO_CLOSE: i64 = i64::MAX;

/// Flags of one decision (counters of the sanity table).
pub const F_MID_TRADE: u8 = 1; // p0 = last trade price (book unverified or one-sided)
pub const F_ND_EMPTY: u8 = 2; // no trade between this decision and the next
pub const F_NO_PRICE: u8 = 4; // no price at all: every label censored

/// One decision's labels: (value, close ns) per label.
pub type Row = [(f32, i64); N_ML];

/// All labels: `val[label][d]`, `close[label][d]`, `flags[d]`.
pub struct MLabels {
    pub n: usize,
    pub val: Vec<Vec<f32>>,
    pub close: Vec<Vec<i64>>,
    pub flags: Vec<u8>,
}

/// A label is usable by a fit at T only if it has closed strictly before T.
pub fn usable(close: i64, t_fit: i64) -> bool {
    close < t_fit
}

/// Mid (e8) of the exact book after the last book message with exchange time ≤ q; None when the book is unverified or has
/// no level on one side.
pub fn mid_at(m: &Market, q: i64) -> Option<f64> {
    let j = m.b_ts.partition_point(|&x| x <= q);
    if j == 0 {
        return None;
    }
    let k = m.b_lad[j - 1];
    if k == NO_LADDER {
        return None;
    }
    let (a, b) = (
        m.lad_start[k as usize] as usize,
        m.lad_start[k as usize + 1] as usize,
    );
    let na = m.lad_na[k as usize] as usize;
    if na == 0 || a + na >= b {
        return None;
    }
    Some((m.lad[a][0] as f64 + m.lad[a + na][0] as f64) * 0.5)
}

/// (max, min) trade price over the trade index range [i, j); (i64::MIN, i64::MAX) when empty. Partial seconds at both edges
/// are scanned trade by trade, whole seconds in between come from the sparse tables.
pub fn range_hi_lo(m: &Market, i: usize, j: usize) -> (i64, i64) {
    let (mut hi, mut lo) = (i64::MIN, i64::MAX);
    if i >= j {
        return (hi, lo);
    }
    let mut scan = |a: usize, b: usize| {
        for k in a..b {
            hi = hi.max(m.tr_px[k]);
            lo = lo.min(m.tr_px[k]);
        }
    };
    let n = m.tr_ts.len();
    let sa = m.sec_of(m.tr_ts[i]) + 1; // first whole second after the second of trade i
    let left_end = m.sec_first[sa] as usize;
    if left_end >= j {
        scan(i, j);
        return (hi, lo);
    }
    let sb = if j < n {
        m.sec_of(m.tr_ts[j])
    } else {
        m.sec_hi.len()
    };
    let right_start = m.sec_first[sb] as usize;
    scan(i, left_end);
    scan(right_start, j);
    if sa < sb {
        let k = (usize::BITS - 1 - (sb - sa).leading_zeros()) as usize;
        let (a, b) = (sa, sb - (1usize << k));
        let (h2, l2) = (
            m.st_hi[k][a].max(m.st_hi[k][b]),
            m.st_lo[k][a].min(m.st_lo[k][b]),
        );
        hi = hi.max(h2);
        lo = lo.min(l2);
    }
    (hi, lo)
}

/// Walks the trades [i0, i_end) in order; `step` returns true to stop (→ Some(index)). Whole seconds in which no trade can
/// change the state (the thresholds `thr` = (up, dn): a second with high ≥ up or low ≤ dn may matter) are skipped through
/// the first-touch index; the second of a possible change is scanned trade by trade.
fn walk<S>(
    m: &Market,
    i0: usize,
    i_end: usize,
    st: &mut S,
    thr: impl Fn(&S) -> (f64, f64),
    step: impl Fn(&mut S, f64) -> bool,
) -> Option<usize> {
    let n = m.tr_ts.len();
    // whole seconds before the second of trade i_end lie entirely before i_end
    let b = if i_end < n {
        m.sec_of(m.tr_ts[i_end])
    } else {
        m.sec_hi.len()
    };
    let mut i = i0;
    while i < i_end {
        let s = m.sec_of(m.tr_ts[i]);
        let e = (m.sec_first[s + 1] as usize).min(i_end);
        while i < e {
            if step(st, m.tr_px[i] as f64) {
                return Some(i);
            }
            i += 1;
        }
        if i >= i_end {
            break;
        }
        let (up, dn) = thr(st);
        let s2 = m.first_touch(s + 1, b, up, dn);
        if s2 >= b {
            i = m.sec_first[b] as usize;
            while i < i_end {
                if step(st, m.tr_px[i] as f64) {
                    return Some(i);
                }
                i += 1;
            }
            return None;
        }
        i = m.sec_first[s2] as usize;
    }
    None
}

struct Sw {
    dir: i8,
    ext: f64,
    p0: f64,
    dist: f64,
}

/// First completed swing from p0: (extreme price, close ts). None = not started or not reversed before `i_end`.
pub fn swing(m: &Market, i0: usize, i_end: usize, p0: f64, dist: f64) -> Option<(f64, i64)> {
    let mut st = Sw {
        dir: 0,
        ext: p0,
        p0,
        dist,
    };
    let thr = |s: &Sw| match s.dir {
        0 => (s.p0 + s.dist, s.p0 - s.dist),
        1 => (s.ext + 1.0, s.ext - s.dist),
        _ => (s.ext + s.dist, s.ext - 1.0),
    };
    let step = |s: &mut Sw, p: f64| -> bool {
        match s.dir {
            0 => {
                if p >= s.p0 + s.dist {
                    s.dir = 1;
                    s.ext = p;
                } else if p <= s.p0 - s.dist {
                    s.dir = -1;
                    s.ext = p;
                }
                false
            }
            1 => {
                if p > s.ext {
                    s.ext = p;
                    false
                } else {
                    p <= s.ext - s.dist
                }
            }
            _ => {
                if p < s.ext {
                    s.ext = p;
                    false
                } else {
                    p >= s.ext + s.dist
                }
            }
        }
    };
    let i = walk(m, i0, i_end, &mut st, thr, step)?;
    Some((st.ext, m.tr_ts[i]))
}

/// The labels of one decision at time `t`; `t_next` = time of the next decision point; `hz` = horizon (ns).
pub fn labels_at(m: &Market, t: i64, t_next: Option<i64>, sigma5: f32, hz: i64) -> (Row, u8) {
    let mut out: Row = [(f32::NAN, NO_CLOSE); N_ML];
    let mut flags = 0u8;
    let sg = (sigma5 as f64).max(R_FLOOR);
    let p0 = match mid_at(m, t) {
        Some(p) => p,
        None => {
            flags |= F_MID_TRADE;
            m.px_before(t) as f64
        }
    };
    if p0.is_nan() || p0 <= 0.0 {
        return (out, flags | F_NO_PRICE);
    }
    let i0 = m.tr_from(t + 1);
    for (u, d, r, h) in [(0, 1, 6, 5 * NS_MIN), (2, 3, 7, 60 * NS_MIN)] {
        let te = t + h;
        if te > hz {
            continue;
        }
        let i1 = m.tr_from(te + 1);
        let (hi, lo) = range_hi_lo(m, i0, i1);
        let (uu, dd) = if i0 >= i1 {
            (0.0, 0.0)
        } else {
            ((hi as f64 / p0 - 1.0) / sg, (1.0 - lo as f64 / p0) / sg)
        };
        out[u] = (uu as f32, te);
        out[d] = (dd as f32, te);
        if i1 > 0 {
            out[r] = (((m.tr_px[i1 - 1] as f64 / p0 - 1.0) / sg) as f32, te);
        }
    }
    if let Some(tn) = t_next.filter(|&tn| tn <= hz) {
        let i1 = m.tr_from(tn + 1);
        let (hi, lo) = range_hi_lo(m, i0, i1);
        let (uu, dd) = if i0 >= i1 {
            flags |= F_ND_EMPTY;
            (0.0, 0.0)
        } else {
            ((hi as f64 / p0 - 1.0) / sg, (1.0 - lo as f64 / p0) / sg)
        };
        out[4] = (uu as f32, tn);
        out[5] = (dd as f32, tn);
    }
    let i_end = m.tr_from(hz.saturating_add(1));
    for (idx, k) in [(8usize, 1.0f64), (9, 2.0), (10, 4.0)] {
        if let Some((ext, tc)) = swing(m, i0, i_end, p0, k * sg * p0) {
            out[idx] = (((ext / p0 - 1.0) / sg) as f32, tc);
        }
    }
    (out, flags)
}

/// All decisions, in parallel. `hz` = W end (ns); the effective horizon is min(hz, last trade time).
pub fn compute(m: &Market, dec: &Decisions, hz: i64, threads: usize) -> MLabels {
    let n = dec.t.len();
    let hz = hz.min(m.tr_ts.last().copied().unwrap_or(i64::MIN));
    let idx: Vec<usize> = (0..n).collect();
    let rows = crate::breakout::par_map(&idx, threads, |&d| {
        let tn = (d + 1 < n).then(|| dec.t[d + 1]);
        labels_at(m, dec.t[d], tn, dec.sigma5[d], hz)
    });
    assert_eq!(rows.len(), n, "a label worker failed");
    let mut o = MLabels {
        n,
        val: (0..N_ML).map(|_| Vec::with_capacity(n)).collect(),
        close: (0..N_ML).map(|_| Vec::with_capacity(n)).collect(),
        flags: Vec::with_capacity(n),
    };
    for (row, f) in rows {
        for (k, &(v, c)) in row.iter().enumerate() {
            o.val[k].push(v);
            o.close[k].push(c);
        }
        o.flags.push(f);
    }
    o
}
