//! TK-1038 (`rre`): the re-sell on the retest of the broken level (the TK-1036 arm B).
//!
//! After the base lot's fill the tape is read (event time only): the BREAK is the first print at or beyond the level by `rrb` (frame `p ≥ lp + rrb`) within `RRE_BREAK_MIN` of the fill; the retest order lives
//! `rrw` minutes from the break print. Frame: the long frame (a short has negated prices); «beyond the level» = the frame price rising; the limit at the level + `rrd` is the frame price `lp + rrd·|lp|`.
//! `rre = 1`: a maker limit snapped onto the tick grid as `mk2` does (`limit = p_b + ⌊(target − p_b)/tick⌋·tick`, `p_b` the break print), working from the break print + `lat`, filled by the first print strictly
//! through it (frame `p < limit`) before the end of the life; the fill price is the limit, the fill time is the time of that print. `rre = 2`: the taker line — the first print after the break at or inside the
//! band (frame `p ≤ target`) triggers, the fill is the first print `lat` after the trigger (its price, frame), with slippage and the taker fee.
//! The result is a re-entry signal for `run_tick` (a copy of the base signal placed at the fill print) and the fill; the portfolio checks (closed base, places, pauses) are made there at the fill moment.

use super::plan::lvl_dist;
use super::sigs::TSig;
use super::sim::Cursor;
use super::src::TradeSrc;
use super::stops::NONE_MS;
use crate::breakout::data::{Sym, MIN_MS, SCALE};
use crate::breakout::params::ExitCfg;
use crate::breakout::Side;

/// The break must come within this many minutes of the base lot's fill (TK-1036 protocol §6.3).
pub(super) const RRE_BREAK_MIN: i64 = 60;

/// How a retest search ended (counters of `TickResult::rre`).
pub(super) enum RreFind {
    /// The re-entry signal at the fill print and the fill price (frame).
    Fill(TSig, i64),
    /// No break within the window, or the break came but the limit was not filled in its life.
    None,
    /// The coin tick is unknown at the break moment (maker line).
    NoTick,
}

/// The retest search for the base signal `sg` whose lot 1 was filled at `fill_ms`. `tick_of(t)` — the coin tick at time `t` (as for `mk`).
pub(super) fn rre_find(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sg: &TSig,
    fill_ms: i64,
    ex: &ExitCfg,
    tick_of: &mut dyn FnMut(i64) -> Option<i64>,
) -> RreFind {
    let s = side.s();
    let lp = sg.lp;
    let brk = lp + lvl_dist(lp, ex.rre_b_pm);
    let target = lp + lvl_dist(lp, ex.rre_d_pm);
    let break_end = fill_ms + RRE_BREAK_MIN * MIN_MS;
    let life = ex.rre_w_min * MIN_MS;
    let mut cur = Cursor::new(src, &sym.name, usize::from(sg.day), sg.idx as usize + 1);
    // the break print and its price; the limit (maker) and the moment it is live from
    let mut brk_at: (i64, i64) = (NONE_MS, 0);
    let mut limit = 0i64;
    let mut live_from = NONE_MS;
    let mut trig = NONE_MS;
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= fill_ms {
            continue;
        }
        let p = s * px;
        if brk_at.0 == NONE_MS {
            if ms > break_end {
                return RreFind::None;
            }
            if p >= brk {
                brk_at = (ms, p);
                live_from = ms + ex.lat_ms;
                if ex.rre == 1 {
                    let Some(tick) = tick_of(ms) else {
                        return RreFind::NoTick;
                    };
                    limit = p + (target - p).div_euclid(tick) * tick;
                }
            }
            continue;
        }
        if ex.rre == 1 {
            if ms >= brk_at.0 + life {
                return RreFind::None;
            }
            if ms > live_from && p < limit {
                return RreFind::Fill(fill_sig(sg, cur.last_pos(), ms, limit), limit);
            }
        } else if trig == NONE_MS {
            if ms >= brk_at.0 + life {
                return RreFind::None;
            }
            if ms > brk_at.0 && p <= target {
                trig = ms;
                // the order arrives `lat` after the trigger: the first print at or after that moment
                if ex.lat_ms == 0 {
                    return RreFind::Fill(fill_sig(sg, cur.last_pos(), ms, p), p);
                }
            }
        } else if ms >= trig + ex.lat_ms {
            return RreFind::Fill(fill_sig(sg, cur.last_pos(), ms, p), p);
        }
    }
    RreFind::None
}

/// The re-entry signal: a copy of the base signal at the fill print `(day, idx)`, time `ms`; `dist` = the print's distance to the level (not below 0).
fn fill_sig(sg: &TSig, (day, idx): (usize, usize), ms: i64, p: i64) -> TSig {
    let d = super::mul_div((sg.lp - p).max(0), SCALE, sg.lp.abs().max(1));
    TSig {
        ms,
        day: day as u16,
        idx: idx as u32,
        t: (ms / MIN_MS) as u32,
        dist: d as u32,
        ws: false,
        ..*sg
    }
}
