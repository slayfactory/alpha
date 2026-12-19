//! TK-1125 exit and coin audit, the arithmetic of the candidate tests on the STORED lot rows (`SPEC.md` T1 – T3, critic F1 / F3): no walker cell, no engine run.
//!
//! * T1 (exit floor at the average entry plus fees plus `m` bps): for a position whose centre exit was under the floor, when does the tape first print through the floor after the base exit, or never inside the window? The
//!   floor is taken from the position's average entry at its base exit; later adds of the same window would lower it for a long, so a return time here is an upper bound and the returns a lower bound. A position that never
//!   comes back stays to the window's last print and leaves as a taker (the walker's forced close: a hidden time-out, `position.rs`); its mark-to-market is counted at that print.
//! * T2 / T3 with the action «no more adds until the position closes»: the exit is the centre whatever the lots, so the exit time and price do not change; the lots filled more than `LAT` after the trigger are the lots
//!   removed, and their stored `$` is the money change (with the sign reversed). «Rest of the window» is ALSO arithmetic (critic N1): the current position exits at the same centre print, a later position of the
//!   window vanishes whole (its lots are removed, nothing of it is filled), so the money change is minus the stored `$` of every fill of the window after the trigger plus `LAT`; that is `exitwin.rs`.

use super::kernel::{tick_round, MK, POS, TK};
use super::num::f64_from_usize;

/// Order delay of the walker (`coin_fit.LAT`), ms: an order cancelled at `t` still fills until `t + LAT`.
pub const LAT: i64 = 4;
/// T1 floor margins over the two maker fees, bps.
pub const T1_M: [f64; 3] = [0.0, 5.0, 10.0];
/// T2 windows, min, and fall thresholds, %.
pub const T2_MINS: [i64; 3] = [1, 2, 5];
pub const T2_X: [f64; 3] = [0.5, 1.0, 2.0];
/// T3 distances of the first fill from the live centre, bps.
pub const T3_D: [f64; 4] = [100.0, 200.0, 400.0, 800.0];
/// Return-time bands of T1, s: < 60, 60 – 300, 300 – 900, 900 – 3600, ≥ 3600; the sixth band is «never inside the window».
pub const T1_RET_EDGES: [f64; 4] = [60.0, 300.0, 900.0, 3600.0];

/// The first print at or after `t_from` that goes through `level` by more than `half` on the side `sd` (a long exits upward).
pub fn first_beyond(
    sd: f64,
    level: f64,
    half: f64,
    t: &[i64],
    p: &[f64],
    t_from: i64,
) -> Option<i64> {
    let j = t.partition_point(|&x| x < t_from);
    t.iter()
        .zip(p)
        .skip(j)
        .find(|(_, &pp)| sd * (pp - level) > half)
        .map(|(&tt, _)| tt)
}

/// The first print in `[t0, t_end]` whose adverse move from `p0` reaches `x_pct` % (the T2 trigger).
pub fn trigger_time(
    sd: f64,
    p0: f64,
    x_pct: f64,
    t: &[i64],
    p: &[f64],
    t0: i64,
    t_end: i64,
) -> Option<i64> {
    let j = t.partition_point(|&x| x < t0);
    t.iter()
        .zip(p)
        .skip(j)
        .take_while(|(&tt, _)| tt <= t_end)
        .find(|(_, &pp)| sd * (p0 - pp) / p0 * 100.0 >= x_pct)
        .map(|(&tt, _)| tt)
}

/// What «no more adds» removes from one position: the lots (time, stored `$`) filled more than `LAT` after the trigger.
#[derive(Clone, Copy, Default, Debug)]
pub struct Arith {
    pub fired: bool,
    pub n_rm: usize,
    pub usd_rm: f64,
    /// the trigger time, ms (for the window-level arithmetic of `exitwin.rs`)
    pub trig: Option<i64>,
}

pub fn removal(lots: &[(i64, f64)], trig: Option<i64>) -> Arith {
    let Some(tt) = trig else {
        return Arith::default();
    };
    let mut a = Arith {
        fired: true,
        trig: Some(tt),
        ..Arith::default()
    };
    for &(t, usd) in lots {
        if t > tt + LAT {
            a.n_rm += 1;
            a.usd_rm += usd;
        }
    }
    a
}

/// T1 of one position for one margin.
#[derive(Clone, Copy, Debug)]
pub struct T1Res {
    pub touched: bool,
    /// ms from the base exit to the first print through the floor; `None` = never inside the window
    pub ret_ms: Option<i64>,
    /// ms from the base exit to the window's last print (the forced close), for the never ones
    pub forced_ms: i64,
    /// the position's `$` under T1 with its own lots only: at the floor (two maker fees) or at the window's last print (maker in, taker out)
    pub t1_usd: f64,
    /// fills of the same window after the base exit that would join this position before it closes (same side), and their base `$`
    pub adds_n: usize,
    pub adds_usd: f64,
}

impl Default for T1Res {
    fn default() -> T1Res {
        T1Res {
            touched: false,
            ret_ms: None,
            forced_ms: 0,
            t1_usd: 0.0,
            adds_n: 0,
            adds_usd: 0.0,
        }
    }
}

/// `others` = the fills of the SAME window that are not in this position: (time, side, base `$`).
#[allow(clippy::too_many_arguments)]
pub fn t1_cell(
    sd: f64,
    avg_in: f64,
    n_fills: usize,
    m_bps: f64,
    fees_bps: f64,
    tick: f64,
    t: &[i64],
    p: &[f64],
    t_close: i64,
    others: &[(i64, f64, f64)],
) -> T1Res {
    let floor = tick_round(avg_in + sd * avg_in * (fees_bps + m_bps) / 1e4, sd, tick);
    let cost = f64_from_usize(n_fills) * POS;
    let ret = first_beyond(sd, floor, 0.5 * tick, t, p, t_close);
    let t_last = t.last().copied().unwrap_or(t_close);
    let (t1_usd, end_t) = match ret {
        Some(tt) => (
            cost * (sd * (floor - avg_in) / avg_in * 1e4 - 2.0 * MK) / 1e4,
            tt,
        ),
        None => {
            let p_last = p.last().copied().unwrap_or(avg_in);
            (
                cost * (sd * (p_last - avg_in) / avg_in * 1e4 - MK - TK) / 1e4,
                t_last,
            )
        }
    };
    let (mut adds_n, mut adds_usd) = (0usize, 0.0f64);
    for &(to, so, usd) in others {
        if so.to_bits() == sd.to_bits() && to > t_close && to <= end_t {
            adds_n += 1;
            adds_usd += usd;
        }
    }
    T1Res {
        touched: true,
        ret_ms: ret.map(|tt| tt - t_close),
        forced_ms: t_last - t_close,
        t1_usd,
        adds_n,
        adds_usd,
    }
}
