//! TK-1125 T1, N2 of the critic's 2nd reading (`exit-and-coin/SPEC.md` rev 3): no exit time-out (В-333), so a position that never reaches the T1 floor inside its window is NOT closed at the window's last print.
//! `position_walk_with` still closes it there (`end_tape`, a taker) because a window is walked alone; this module re-reads such a position on the LATER windows of the coin: the first print through the floor, or the end
//! of the month's cached prints (open, marked to market). The cache holds prints only inside the windows (from the first fill to the window end): the time between two windows is NOT on the tape, a floor print in it is
//! invisible, so the hold is an upper bound; the unobserved seconds are reported (`gap_s`). Later fills of the coin are not merged into the carried position (counted by the caller).
//!
//! R1′ (the T1 control, SPEC § 3): the same touched positions exit at the live CENTRE as now, the order placed `d` ms after the base exit (`d` drawn from T1's own extensions): is the gain more than holding longer?

use super::cache::WinCache;
use super::exitarith::{first_beyond, LAT};
use super::kernel::{grid_at, tick_round, MK, POS, STEP, TK};
use super::num::{f64_from_i64, f64_from_usize};

/// The prints of one later window of the coin, in time order.
#[derive(Clone, Copy, Debug)]
pub struct Tape<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
}

/// What a carried position did on the later windows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carry {
    /// a print went through the floor (the order at the floor filled)
    pub reached: bool,
    /// ms of the first print through the floor, or of the last cached print of the coin (open)
    pub t_end: i64,
    /// the floor when reached, else the last cached price
    pub end_price: f64,
    /// `$` of the position's own lots: at the floor, two maker fees; open: marked to market, the entry maker fee paid, no exit fee
    pub usd: f64,
    /// the worst gross mark-to-market of the carried lots before the end (≤ 0), `$`
    pub mae_usd: f64,
    /// `$ · hours` of capital locked from the base window's close to `t_end`
    pub locked_usd_h: f64,
    /// seconds between the end of one cached window and the start of the next that no print covers
    pub gap_s: f64,
    /// later windows read
    pub n_windows: usize,
}

/// The floor of a position: the average entry plus the two maker fees plus `m_bps` (as the walker places it).
pub fn floor_of(sd: f64, avg_in: f64, m_bps: f64, tick: f64) -> f64 {
    tick_round(avg_in + sd * avg_in * (2.0 * MK + m_bps) / 1e4, sd, tick)
}

/// Carry a position closed at the window's end (`t_close` = the window's last print) over `later`.
pub fn carry(
    sd: f64,
    avg_in: f64,
    n_fills: usize,
    m_bps: f64,
    tick: f64,
    t_close: i64,
    later: &[Tape],
) -> Carry {
    let floor = floor_of(sd, avg_in, m_bps, tick);
    let cost = f64_from_usize(n_fills) * POS;
    let mut c = Carry {
        t_end: t_close,
        end_price: avg_in,
        ..Carry::default()
    };
    let mut last_t = t_close;
    let mut last_p = avg_in;
    for tp in later {
        let Some(&t0) = tp.t.first() else {
            continue;
        };
        c.n_windows += 1;
        c.gap_s += f64_from_i64((t0 - last_t).max(0)) / 1000.0;
        let hit = first_beyond(sd, floor, 0.5 * tick, tp.t, tp.p, i64::MIN);
        for (&tt, &pp) in tp.t.iter().zip(tp.p) {
            if hit.is_some_and(|h| tt > h) {
                break;
            }
            c.mae_usd = c.mae_usd.min(cost * sd * (pp - avg_in) / avg_in);
            last_t = tt;
            last_p = pp;
        }
        if let Some(h) = hit {
            c.reached = true;
            c.t_end = h;
            c.end_price = floor;
            break;
        }
    }
    if c.reached {
        c.usd = cost * (sd * (floor - avg_in) / avg_in * 1e4 - 2.0 * MK) / 1e4;
    } else {
        c.t_end = last_t;
        c.end_price = last_p;
        c.usd = cost * (sd * (last_p - avg_in) / avg_in * 1e4 - MK) / 1e4;
    }
    c.locked_usd_h = cost * f64_from_i64(c.t_end - t_close) / 3.6e6;
    c
}

/// A touched position of the base cell, with the window it ran in (for R1′).
pub struct Touched<'a> {
    pub sd: f64,
    pub avg_in: f64,
    pub n_fills: usize,
    /// the base exit time, ms
    pub t_close: i64,
    /// the position's `$` in the base cell
    pub base_usd: f64,
    pub win: &'a WinCache,
}

/// The first print at or after `t_from` that goes through the live centre (the walker's exit rule: the centre of the 1-s grid at `t − LAT`, tick-rounded, fill when the print is more than half a tick beyond it).
pub fn delayed_centre_exit(w: &WinCache, sd: f64, t_from: i64) -> Option<(i64, f64)> {
    let half = 0.5 * w.tick;
    let j = w.t.partition_point(|&x| x < t_from);
    w.t.iter().zip(&w.p).skip(j).find_map(|(&tt, &pp)| {
        let e = tick_round(
            grid_at(&w.c, (tt - LAT - w.w0).div_euclid(STEP)),
            sd,
            w.tick,
        );
        (sd * (pp - e) > half).then_some((tt, e))
    })
}

/// The `$` of a touched position when its centre exit is delayed by `d_ms`: the centre exit found after the delay (two maker fees), or the window's last print as a taker (the base walk's forced close).
pub fn r1p_usd(tp: &Touched, d_ms: i64) -> f64 {
    let cost = f64_from_usize(tp.n_fills) * POS;
    match delayed_centre_exit(tp.win, tp.sd, tp.t_close + d_ms) {
        Some((_, e)) => cost * (tp.sd * (e - tp.avg_in) / tp.avg_in * 1e4 - 2.0 * MK) / 1e4,
        None => {
            let p_last = tp.win.p.last().copied().unwrap_or(tp.avg_in);
            cost * (tp.sd * (p_last - tp.avg_in) / tp.avg_in * 1e4 - MK - TK) / 1e4
        }
    }
}

pub fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One R1′ draw over the touched positions of ONE coin: each draws its own delay from `pool` (the extensions T1 gave that coin's touched positions); the result is Σ (R1′ `$` − base `$`).
pub fn r1p_draw(ts: &[Touched], pool: &[i64], rng: &mut u64) -> f64 {
    if pool.is_empty() {
        return 0.0;
    }
    let m = u64::try_from(pool.len()).unwrap_or(1);
    ts.iter()
        .map(|tp| {
            let d = usize::try_from(splitmix(rng) % m)
                .ok()
                .and_then(|i| pool.get(i))
                .copied()
                .unwrap_or(0);
            r1p_usd(tp, d) - tp.base_usd
        })
        .sum()
}
