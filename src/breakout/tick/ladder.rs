//! TK-936 (`lq`, owner 07.12 «вход по каждому уровню - например 3 уровня - делим позу натрое и в каждом стоит лимитка кроме нижнего, в нём отложка»): the entry ladder.
//!
//! The position (the whole stake) is split into parts placed at the signal: an optional early part (`lqe`, share `lqf`) and `lq` rungs by the weights `lqw`. Rungs 1…lq−1 are
//! touch entries spaced evenly from `lqt` above the level down to the level; rung `lq` is a stop-entry `lqx` bps beyond the deepest pivot of the setup (`TSig::deep`).
//! A touch part enters at market by the tape `lat` ms after the first trade that came within its distance (the `e2` rule: distance > 0 — refusal when the fill is beyond the
//! level by more than `ex`, a trade at or beyond the level before the distance cancels it; distance 0 — the touch of the level, no beyond check); the stop-entry enters
//! at market `lat` ms after the first trade at or beyond its trigger. Every order lives while the base first lot (entry at the signal, `anchor`) would be open.
//! One pass over the tape for all parts, fixed arrays (no allocation per trade of the tape).

use super::entry::{entry_at_ex, lot2_dist, EntryDec};
use super::sigs::TSig;
use super::sim::Cursor;
use super::src::TradeSrc;
use super::DAY_MS;
use crate::breakout::data::Sym;
use crate::breakout::params::ExitCfg;
use crate::breakout::Side;

/// The most parts of a ladder: 8 rungs + the early part.
pub const LQ_PARTS: usize = 9;

/// The kind of a ladder part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartKind {
    /// The early part `lqe` (a touch entry before the level).
    Early,
    /// A touch rung (1…lq−1).
    Touch,
    /// The stop-entry rung (`lq`).
    Stop,
}

impl PartKind {
    pub fn name(self) -> &'static str {
        match self {
            PartKind::Early => "early",
            PartKind::Touch => "touch",
            PartKind::Stop => "stop",
        }
    }
}

/// A part of the ladder: number `j` (0 — the early part, 1…lq — the rungs from the nearest to the stop-entry), trigger price (frame), size (micro-USD), distance before the level
/// (thousandths of a percent; the stop-entry — 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    pub j: u8,
    pub kind: PartKind,
    pub trig: i64,
    pub u: i64,
    pub d_pm: i64,
}

/// The outcome of a part's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartDec {
    /// Filled at `ms` at price `p0` (frame); `immediate` — the anchor entry already satisfied the condition (the same moment and price).
    Fill { ms: i64, p0: i64, immediate: bool },
    /// Cancelled at `ms` (the anchor closed; a touch part — the price reached the level before its distance).
    Cancel { ms: i64 },
    /// Triggered at `ms`, but no fill (no tape, or beyond the level for a touch part).
    Reject { ms: i64 },
}

impl PartDec {
    /// The moment the order stops holding the slot.
    pub fn end_ms(self) -> i64 {
        match self {
            PartDec::Fill { ms, .. } | PartDec::Cancel { ms } | PartDec::Reject { ms } => ms,
        }
    }
    pub fn why(self) -> &'static str {
        match self {
            PartDec::Fill {
                immediate: true, ..
            } => "immediate: the anchor entry already met the condition",
            PartDec::Fill { .. } => "later: the price met the condition",
            PartDec::Cancel { .. } => "cancelled: the anchor closed or the level was reached first",
            PartDec::Reject { .. } => "rejected: no tape or beyond the level",
        }
    }
}

/// The rung weights (`lqw`) of `n` rungs, the nearest first: 0 equal; 1 heavier at the nearest rung; 2 heavier at the stop-entry (the reverse of 1).
pub fn weights(n: u8, w: u8) -> [i64; 8] {
    let mut a = [0i64; 8];
    let n = usize::from(n).min(8);
    let near: &[i64] = match n {
        2 => &[60, 40],
        3 => &[50, 30, 20],
        4 => &[40, 30, 20, 10],
        5 => &[30, 25, 20, 15, 10],
        _ => &[],
    };
    for (k, x) in a.iter_mut().take(n).enumerate() {
        *x = match w {
            1 if !near.is_empty() => near[k],
            2 if !near.is_empty() => near[n - 1 - k],
            _ => 1,
        };
    }
    a
}

/// The parts of the ladder of signal `sg` for the stake `total` (micro-USD): `(parts, count)`; the early part (if any) first, then rungs 1…lq. Sizes: the early part `lqf` % of the stake,
/// the rungs share the rest by `weights`, the remainder of the integer division — to the last rung.
pub fn plan(sg: &TSig, ex: &ExitCfg, total: i64) -> ([Part; LQ_PARTS], usize) {
    let mut p = [Part {
        j: 0,
        kind: PartKind::Touch,
        trig: 0,
        u: 0,
        d_pm: 0,
    }; LQ_PARTS];
    let mut k = 0usize;
    let mut rest = total;
    if ex.lqe_pm > 0 {
        let u = total * ex.lqf_pct / 100;
        p[0] = Part {
            j: 0,
            kind: PartKind::Early,
            trig: sg.lp - lot2_dist(sg.lp, ex.lqe_pm),
            u,
            d_pm: ex.lqe_pm,
        };
        k = 1;
        rest -= u;
    }
    let n = ex.lq.min(8);
    let w = weights(n, ex.lqw);
    let sw: i64 = w.iter().sum();
    let deep = if sg.deep != 0 {
        sg.deep.max(sg.lp)
    } else {
        sg.lp
    };
    let mut used = 0i64;
    for j in 1..=n {
        let jj = usize::from(j);
        let u = if j == n {
            rest - used
        } else {
            rest * w[jj - 1] / sw
        };
        used += u;
        p[k] = if j == n {
            Part {
                j,
                kind: PartKind::Stop,
                trig: deep + lot2_dist(sg.lp, ex.lqx_bp * 10),
                u,
                d_pm: 0,
            }
        } else {
            // touch rungs evenly from `lqt` (rung 1) to the level (rung lq−1); one touch rung — at `lqt`
            let d = if n <= 2 {
                ex.lqt_pm
            } else {
                ex.lqt_pm * i64::from(n - 1 - j) / i64::from(n - 2)
            };
            Part {
                j,
                kind: PartKind::Touch,
                trig: sg.lp - lot2_dist(sg.lp, d),
                u,
                d_pm: d,
            }
        };
        k += 1;
    }
    (p, k)
}

/// The decisions on the parts `parts[..n]` (one pass over the tape): `anchor` — (time, price without slippage) of the base first-lot entry at the signal, `until` — its exit (the orders
/// are cancelled then). A touch part with distance > 0 follows the `e2` rule (`lot2_decision`); at distance 0 — the touch of the level; the stop-entry — a trade at or beyond its trigger.
#[allow(clippy::too_many_arguments)]
pub fn decide(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    anchor: (i64, i64),
    until: i64,
    parts: &[Part],
) -> [Option<PartDec>; LQ_PARTS] {
    let mut out: [Option<PartDec>; LQ_PARTS] = [None; LQ_PARTS];
    let (ms1, p1) = anchor;
    let mut open = 0usize;
    for (k, pt) in parts.iter().enumerate().take(LQ_PARTS) {
        if p1 >= pt.trig {
            out[k] = Some(PartDec::Fill {
                ms: ms1,
                p0: p1,
                immediate: true,
            });
        } else {
            open += 1;
        }
    }
    if open == 0 {
        return out;
    }
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= ms1 {
            continue;
        }
        if ms >= until {
            break;
        }
        let p = s * px;
        for (k, pt) in parts.iter().enumerate().take(LQ_PARTS) {
            if out[k].is_some() {
                continue;
            }
            let touch_d = pt.kind != PartKind::Stop && pt.trig < sig.lp;
            if touch_d && p >= sig.lp {
                out[k] = Some(PartDec::Cancel { ms });
                open -= 1;
                continue;
            }
            if p < pt.trig {
                continue;
            }
            let t2 = ms + ex.lat_ms;
            out[k] = Some(if t2 >= until {
                PartDec::Cancel { ms: until }
            } else {
                match entry_at_ex(
                    src,
                    sym,
                    side,
                    (t2 / DAY_MS) as usize,
                    t2,
                    sig.lp,
                    ex,
                    touch_d,
                ) {
                    EntryDec::Fill { ms: m2, p0 } => PartDec::Fill {
                        ms: m2,
                        p0,
                        immediate: false,
                    },
                    _ => PartDec::Reject { ms },
                }
            });
            open -= 1;
        }
        if open == 0 {
            return out;
        }
    }
    for o in out.iter_mut().take(parts.len()) {
        if o.is_none() {
            *o = Some(PartDec::Cancel { ms: until });
        }
    }
    out
}

/// TK-936: the signal cache on disk (`--sig-cache`) drops `TSig::deep` — a ladder variant is refused there (the resident engine keeps the signals in memory with `deep`).
pub fn sig_cache_guard<'a>(
    has_sig_cache: bool,
    mut exits: impl Iterator<Item = &'a ExitCfg>,
) -> anyhow::Result<()> {
    if has_sig_cache && exits.any(|e| e.lq > 0) {
        anyhow::bail!("lq (TK-936): кэш сигналов не хранит самый глубокий пивот — лесенку считать без --sig-cache");
    }
    Ok(())
}

/// TK-936: a ladder part in the trade output (`short-ladder.csv`): the plan, the order outcome and, when filled, the lot (entry, exit, takes, net money of the part).
#[derive(Debug, Clone)]
pub struct LqRow {
    pub part: Part,
    pub dec: PartDec,
    pub entry_ms: i64,
    pub entry_px: i64,
    pub exit_ms: i64,
    pub exit: Option<crate::breakout::trade::ExitKind>,
    pub takes: u32,
    pub net: f64,
}
