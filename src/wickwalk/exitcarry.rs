//! TK-1125 T1, N2 and the critic's 3rd reading (C1 – C3) of `exit-and-coin/SPEC.md` rev 3: no exit time-out (В-333), so a position that never reaches the T1 floor inside its window is NOT closed at the window's
//! last print. `position_walk_with` still closes it there (`end_tape`, a taker) because a window is walked alone; this module re-reads such a position on the LATER windows of the coin (of the same month: no
//! carry across the month boundary): the order rests at `max(centre of that window, floor)` (C2: the same lift as the walker) and fills at the first print more than half a tick through it; if none comes before the
//! end of the month's cached prints, the position is OPEN, marked to market at the last cached print (C1: when the coin has no later window the mark starts at the base window's last print and its in-window worst
//! mark, never at the entry). The cache holds prints only inside the windows: the time between two windows is NOT on the tape (`gap_s`), so the money is biased against T1 on the open positions (a floor print in a gap is missed) and FOR T1 on a carried exit lifted above the floor by a later window's centre (the move across the gap is booked at that window's price), the
//! MAE and the hold are bounds. Later fills of the coin are not merged into the carried position (counted by the caller).
//!
//! R1′ (the T1 control, SPEC § 3): the same touched positions exit at the live CENTRE as now, the order placed `d` ms after the base exit (`d` drawn from T1's own extensions, the pool of the whole part: C3b), and a
//! position with no exit in its window is carried exactly like T1 on the later windows (C3), at the centre alone.

use super::cache::WinCache;
use super::exitarith::LAT;
use super::kernel::{grid_at, tick_round, MK, POS, STEP};
use super::num::{f64_from_i64, f64_from_usize};

/// The prints of one later window of the coin, in time order, with the window's centre grid.
#[derive(Clone, Copy, Debug)]
pub struct Tape<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub c: &'a [f64],
    pub w0: i64,
}

impl<'a> Tape<'a> {
    pub fn of(w: &'a WinCache) -> Tape<'a> {
        Tape {
            t: &w.t,
            p: &w.p,
            c: &w.c,
            w0: w.w0,
        }
    }
}

/// Where the carry starts: the base window's last print and the worst gross mark inside it (C1).
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub last_price: f64,
    pub mae_usd: f64,
}

/// What a carried position did on the later windows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carry {
    /// a print went through the resting order (it filled)
    pub reached: bool,
    /// ms of the first print through the order, or of the last cached print of the coin (open)
    pub t_end: i64,
    /// the order price when reached, else the last cached price
    pub end_price: f64,
    /// `$` of the position's own lots: at the order, two maker fees; open: marked to market, the entry maker fee paid, no exit fee
    pub usd: f64,
    /// the worst gross mark-to-market of the lots before the end (≤ 0), `$`; a LOWER bound of the risk (the gaps are not on the tape)
    pub mae_usd: f64,
    /// `$ · hours` of capital locked from the base window's close to `t_end`
    pub locked_usd_h: f64,
    /// seconds between the end of one cached window and the start of the next that no print covers
    pub gap_s: f64,
    /// later windows read
    pub n_windows: usize,
    /// the exit sat above the floor: the later window's centre had lifted the order (C2); counted
    pub at_centre: bool,
    /// the order was already through on the FIRST print of its window: it was crossed inside the gap (case 1 of the critic)
    pub gap_exit: bool,
    /// open positions: `$` at the floor minus the open `$` (the bound of what the missing tape could add)
    pub bound_usd: f64,
}

/// The floor of a position: the average entry plus the two maker fees plus `m_bps` (as the walker places it).
pub fn floor_of(sd: f64, avg_in: f64, m_bps: f64, tick: f64) -> f64 {
    tick_round(avg_in + sd * avg_in * (2.0 * MK + m_bps) / 1e4, sd, tick)
}

/// The worst gross mark of a position with `cost` at `avg_in` over the prints of a window from `t_from` (≤ 0).
pub fn window_mae(sd: f64, avg_in: f64, cost: f64, w: &WinCache, t_from: i64) -> f64 {
    let j = w.t.partition_point(|&x| x < t_from);
    w.p.iter()
        .skip(j)
        .fold(0.0f64, |m, &pp| m.min(cost * sd * (pp - avg_in) / avg_in))
}

/// The resting order at print time `tt`: the tick-rounded centre of the window's grid at `tt - LAT`, lifted to `floor` when there is one.
pub(super) fn order_at(sd: f64, floor: Option<f64>, tp: &Tape, tt: i64, tick: f64) -> f64 {
    let c = tick_round(grid_at(tp.c, (tt - LAT - tp.w0).div_euclid(STEP)), sd, tick);
    floor.map_or(c, |f| if sd > 0.0 { c.max(f) } else { c.min(f) })
}

/// Carry a position over `later` (ordered windows): first print at or after `t_from` through the resting order → maker exit (two fees); none → open at the last cached print.
#[allow(clippy::too_many_arguments)]
pub fn walk_tapes(
    sd: f64,
    avg_in: f64,
    n_fills: usize,
    floor: Option<f64>,
    tick: f64,
    t_close: i64,
    t_from: i64,
    start: Start,
    later: &[Tape],
) -> Carry {
    let cost = f64_from_usize(n_fills) * POS;
    let half = 0.5 * tick;
    let mut c = Carry {
        t_end: t_close,
        end_price: start.last_price,
        mae_usd: start.mae_usd,
        ..Carry::default()
    };
    let mut last_t = t_close;
    let mut last_p = start.last_price;
    let mut hit: Option<(i64, f64)> = None;
    'win: for tp in later {
        let Some(&t0) = tp.t.first() else {
            continue;
        };
        c.n_windows += 1;
        c.gap_s += f64_from_i64((t0 - last_t).max(0)) / 1000.0;
        for (i, (&tt, &pp)) in tp.t.iter().zip(tp.p).enumerate() {
            last_t = tt;
            last_p = pp;
            c.mae_usd = c.mae_usd.min(cost * sd * (pp - avg_in) / avg_in);
            if tt < t_from {
                continue;
            }
            let e = order_at(sd, floor, tp, tt, tick);
            if sd * (pp - e) > half {
                hit = Some((tt, e));
                c.gap_exit = i == 0;
                c.at_centre = floor.is_some_and(|f| sd * (e - f) > half);
                break 'win;
            }
        }
    }
    match hit {
        Some((tt, e)) => {
            c.reached = true;
            c.t_end = tt;
            c.end_price = e;
            c.usd = cost * (sd * (e - avg_in) / avg_in * 1e4 - 2.0 * MK) / 1e4;
        }
        None => {
            c.t_end = last_t;
            c.end_price = last_p;
            c.usd = cost * (sd * (last_p - avg_in) / avg_in * 1e4 - MK) / 1e4;
            if let Some(f) = floor {
                c.bound_usd = cost * (sd * (f - avg_in) / avg_in * 1e4 - 2.0 * MK) / 1e4 - c.usd;
            }
        }
    }
    c.locked_usd_h = cost * f64_from_i64(c.t_end - t_close) / 3.6e6;
    c
}

#[allow(clippy::too_many_arguments)]
/// The T1 carry of a position closed at its window's end (`t_close` = the window's last print): the floor `A + 2.8 + m` bps lifted by the later windows' centre.
pub fn carry(
    sd: f64,
    avg_in: f64,
    n_fills: usize,
    m_bps: f64,
    tick: f64,
    t_close: i64,
    start: Start,
    later: &[Tape],
) -> Carry {
    let floor = floor_of(sd, avg_in, m_bps, tick);
    walk_tapes(
        sd,
        avg_in,
        n_fills,
        Some(floor),
        tick,
        t_close,
        t_close,
        start,
        later,
    )
}

/// A touched position of the base cell, with the window it ran in and the coin's later windows (for R1′).
pub struct Touched<'a> {
    pub sd: f64,
    pub avg_in: f64,
    pub n_fills: usize,
    /// the base exit time, ms
    pub t_close: i64,
    /// the position's `$` in the base cell
    pub base_usd: f64,
    pub win: &'a WinCache,
    pub later: Vec<Tape<'a>>,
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

/// The first print at stream position `from` or later (windows in order) that goes through the live centre: `(position, time, price of the order)`; a position is `(window, print)`.
fn first_centre_exit(
    ws: &[Tape],
    sd: f64,
    tick: f64,
    from: (usize, usize),
) -> Option<((usize, usize), i64, f64)> {
    let half = 0.5 * tick;
    for (wi, tp) in ws.iter().enumerate().skip(from.0) {
        let start = if wi == from.0 { from.1 } else { 0 };
        for (pi, (&tt, &pp)) in tp.t.iter().zip(tp.p).enumerate().skip(start) {
            let e = order_at(sd, None, tp, tt, tick);
            if sd * (pp - e) > half {
                return Some(((wi, pi), tt, e));
            }
        }
    }
    None
}

/// The first stream position whose print is at or after `t_from`.
fn seek(ws: &[Tape], t_from: i64) -> (usize, usize) {
    for (wi, tp) in ws.iter().enumerate() {
        if tp.t.last().is_some_and(|&l| l >= t_from) {
            return (wi, tp.t.partition_point(|&x| x < t_from));
        }
    }
    (ws.len(), 0)
}

/// The `$` of a touched position for each delay of `ds` (ascending, ms; C3): the centre exit found after the delay inside the base window (two maker fees), else the same carry as T1 on the later windows at the centre
/// alone (exit at the first print through it, or open marked to market at the last cached print). One sweep over the stream: the first exit at or after `t_from` is the same for every delay that starts before it.
pub fn r1p_table(tp: &Touched, ds: &[i64]) -> Vec<f64> {
    let mut ws: Vec<Tape> = Vec::with_capacity(1 + tp.later.len());
    ws.push(Tape::of(tp.win));
    ws.extend(tp.later.iter().copied());
    r1p_table_on(
        &ws,
        tp.sd,
        tp.avg_in,
        tp.n_fills,
        tp.t_close,
        tp.win.tick,
        ds,
    )
    .into_iter()
    .map(|x| x.0)
    .collect()
}

/// The R1′ table over any ordered tapes `ws` (the cache's windows, or one continuous raw tape; TK-1125 F4 c): per delay of `ds` the `$` and whether the exit lies beyond the first tape of `ws` or never comes (the carried leg).
pub fn r1p_table_on(
    ws: &[Tape],
    sd: f64,
    avg_in: f64,
    n_fills: usize,
    t_close: i64,
    tick: f64,
    ds: &[i64],
) -> Vec<(f64, bool)> {
    let cost = f64_from_usize(n_fills) * POS;
    let p_last = ws
        .iter()
        .rev()
        .find_map(|w| w.p.last().copied())
        .unwrap_or(avg_in);
    let open = cost * (sd * (p_last - avg_in) / avg_in * 1e4 - MK) / 1e4;
    let mut out = Vec::with_capacity(ds.len());
    // (start of the search, position of the exit found; `None` exit = nothing after the start)
    let mut prev: Option<((usize, usize), Option<(usize, usize)>, f64, bool)> = None;
    for &d in ds {
        let start = seek(ws, t_close + d);
        if let Some((p0, px, usd, beyond)) = prev {
            if start >= p0 && px.is_none_or(|x| start <= x) {
                out.push((usd, beyond));
                continue;
            }
        }
        let (px, usd, beyond) = match first_centre_exit(ws, sd, tick, start) {
            Some((pos, _, e)) => (
                Some(pos),
                cost * (sd * (e - avg_in) / avg_in * 1e4 - 2.0 * MK) / 1e4,
                pos.0 > 0,
            ),
            None => (None, open, true),
        };
        prev = Some((start, px, usd, beyond));
        out.push((usd, beyond));
    }
    out
}

/// The `$` of a touched position when its centre exit is delayed by `d_ms` (one delay of `r1p_table`).
pub fn r1p_usd(tp: &Touched, d_ms: i64) -> f64 {
    r1p_table(tp, &[d_ms]).first().copied().unwrap_or(f64::NAN)
}

/// The tables of the touched positions of one coin over T1's pool of delays (C3b: the pool of the whole part), ready for the draws.
pub struct R1p {
    /// rank of each pool entry in the sorted pool
    pub ranks: Vec<usize>,
    /// per touched position: `$` at each sorted delay
    pub tables: Vec<Vec<f64>>,
}

pub fn r1p_prepare(ts: &[Touched], pool: &[i64]) -> R1p {
    let mut idx: Vec<usize> = (0..pool.len()).collect();
    idx.sort_by_key(|&i| pool.get(i).copied().unwrap_or(0));
    let sorted: Vec<i64> = idx.iter().filter_map(|&i| pool.get(i).copied()).collect();
    let mut ranks = vec![0usize; pool.len()];
    for (r, &i) in idx.iter().enumerate() {
        if let Some(slot) = ranks.get_mut(i) {
            *slot = r;
        }
    }
    R1p {
        ranks,
        tables: ts.iter().map(|t| r1p_table(t, &sorted)).collect(),
    }
}

pub fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One R1′ draw over the touched positions of ONE coin: each draws its own delay from the pool (T1's extensions of the whole part, C3b); the result is Σ (R1′ `$` − base `$`).
pub fn r1p_draw(ts: &[Touched], pre: &R1p, rng: &mut u64) -> f64 {
    if pre.ranks.is_empty() {
        return 0.0;
    }
    let m = u64::try_from(pre.ranks.len()).unwrap_or(1);
    ts.iter()
        .zip(&pre.tables)
        .map(|(tp, tab)| {
            let r = usize::try_from(splitmix(rng) % m)
                .ok()
                .and_then(|i| pre.ranks.get(i))
                .and_then(|&r| tab.get(r))
                .copied()
                .unwrap_or(f64::NAN);
            r - tp.base_usd
        })
        .sum()
}
