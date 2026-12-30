//! The money of the eight rows: the levers on the lots, the 500 $ rule, the numbers of the page, the gates.
//!
//! A grid is one 500 $ deposit; $ of a row = the sum of the four grids / 4; the fall = the largest fall of the closed $ by the exits,
//! the mean of the grids.

use std::collections::HashMap;
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use chrono::NaiveDate;

use super::lots::{Lot, DAY_MS, HOUR_MS};
use crate::exit_ahead::orders::{DEPOSIT, MAKER};

pub(crate) const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// The border of the size rule, $ (`behind.md`, rule E): short, long.
const BORDER: [f64; 2] = [50_067.0, 35_425.0];
const GMT4: i64 = 4 * HOUR_MS;
pub(super) const DRAWS: usize = 4_000;

/// The day of a moment as the study counts days: from 20:00 UTC.
pub(super) fn study_day(t: i64) -> i64 {
    (t + GMT4).div_euclid(DAY_MS)
}

pub(crate) fn scale(l: &Lot) -> f64 {
    scale_by(l, 1.0)
}

/// [`scale`] with both borders `times` as far.
pub(crate) fn scale_by(l: &Lot, times: f64) -> f64 {
    let border = BORDER.get(usize::from(l.sd > 0)).copied().unwrap_or(1.0) * times;
    l.behind.map_or(1.0, |usd| (usd / border).min(1.0))
}

/// Money of a lot leaving the market: when, the $ of the lot's size it frees, the result.
#[derive(Clone, Copy)]
pub(crate) struct Piece {
    pub(crate) t: i64,
    pub(crate) freed: f64,
    pub(crate) pnl: f64,
    take: bool,
}

#[derive(Clone)]
pub(crate) struct Trade<'a> {
    pub(crate) l: &'a Lot,
    pub(crate) size: f64,
    pub(crate) pnl: f64,
    pub(crate) pieces: Vec<Piece>,
    /// coins the take sold
    taken: f64,
}

/// `lead` = how long before the exit's fill the take stops: 0 = walked with the rest (the page), 4 = `exit-ahead`'s reading.
pub(crate) fn trade(l: &Lot, ruled: bool, take: bool, lead: i64) -> Option<Trade<'_>> {
    let size = l.size * if ruled { scale(l) } else { 1.0 };
    if size <= 0.0 {
        return None;
    }
    let quals = l.quals.iter().copied().take_while(|&(t, _)| {
        if lead == 0 {
            t < l.t_out
        } else {
            t <= l.t_out - lead
        }
    });
    let share = if take { 0.5 } else { 0.0 };
    Some(taking(l, size, l.lim, share, quals))
}

/// A lot of `size` $ whose `share` waits at `lim`: `quals` = (ms, coins) that may fill it, in time; the rest leaves at the stored exit.
pub(crate) fn taking(
    l: &Lot,
    size: f64,
    lim: f64,
    share: f64,
    quals: impl Iterator<Item = (i64, f64)>,
) -> Trade<'_> {
    let mut pieces = Vec::new();
    let mut taken = 0.0;
    let mut left = size * share / l.p_in;
    for (t, coins) in quals {
        if left <= 0.0 {
            break;
        }
        let got = coins.min(left);
        left -= got;
        taken += got;
        pieces.push(Piece {
            t,
            freed: got * l.p_in,
            pnl: got * l.sign() * (lim - l.p_in) - got * (lim + l.p_in) * MAKER,
            take: true,
        });
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push(Piece {
        t: l.t_out,
        freed: rest,
        pnl: rest * l.net,
        take: false,
    });
    Trade {
        l,
        size,
        pnl: pieces.iter().map(|p| p.pnl).sum(),
        pieces,
        taken,
    }
}

/// A part that waits at its own price: (price, share of the lot, the prints (ms, coins) that may fill it).
pub(crate) type Waiting<'q> = (f64, f64, &'q [(i64, f64)]);

/// A lot of `size` $ whose parts wait each at its own price, filled each by its own prints: `takes` holds them; what is left leaves at `t_out` for `net`, a share of its size.
pub(crate) fn parted<'a>(
    l: &'a Lot,
    size: f64,
    takes: &[Waiting],
    t_out: i64,
    net: f64,
) -> Trade<'a> {
    let mut pieces = Vec::new();
    let mut taken = 0.0;
    for &(lim, share, quals) in takes {
        let mut left = size * share / l.p_in;
        for &(t, coins) in quals {
            if left <= 0.0 {
                break;
            }
            let got = coins.min(left);
            left -= got;
            taken += got;
            pieces.push(Piece {
                t,
                freed: got * l.p_in,
                pnl: got * l.sign() * (lim - l.p_in) - got * (lim + l.p_in) * MAKER,
                take: true,
            });
        }
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push(Piece {
        t: t_out,
        freed: rest,
        pnl: rest * net,
        take: false,
    });
    Trade {
        l,
        size,
        pnl: pieces.iter().map(|p| p.pnl).sum(),
        pieces,
        taken,
    }
}

/// The 500 $ rule inside a grid, in the order of the fills: a lot is taken if it fits beside what still stands.
pub(crate) fn granted<'a>(all: Vec<Trade<'a>>) -> Vec<Trade<'a>> {
    granted_capped(all, &|_| false, usize::MAX)
}

/// `granted`, with no more than `cap` of the lots `counted` names open at once.
pub(crate) fn granted_capped<'a>(
    all: Vec<Trade<'a>>,
    counted: &dyn Fn(&Lot) -> bool,
    cap: usize,
) -> Vec<Trade<'a>> {
    within(all, counted, cap, DEPOSIT)
}

/// [`granted`] in a deposit of `deposit` $.
pub(crate) fn granted_in(all: Vec<Trade<'_>>, deposit: f64) -> Vec<Trade<'_>> {
    within(all, &|_| false, usize::MAX, deposit)
}

fn within<'a>(
    mut all: Vec<Trade<'a>>,
    counted: &dyn Fn(&Lot) -> bool,
    cap: usize,
    deposit: f64,
) -> Vec<Trade<'a>> {
    let mut open: Vec<i64> = Vec::new();
    all.sort_by(|a, b| (a.l.grid, a.l.t_in, &a.l.coin).cmp(&(b.l.grid, b.l.t_in, &b.l.coin)));
    let mut out = Vec::new();
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut grid = None;
    for t in all {
        if grid != Some(t.l.grid) {
            held.clear();
            open.clear();
            grid = Some(t.l.grid);
        }
        held.retain(|h| h.0 > t.l.t_in);
        open.retain(|&end| end > t.l.t_in);
        let one = counted(t.l);
        if one && open.len() >= cap {
            continue;
        }
        if held.iter().map(|h| h.1).sum::<f64>() + t.size <= deposit + 1e-9 {
            if one {
                open.push(t.pieces.iter().map(|p| p.t).max().unwrap_or(t.l.t_out));
            }
            held.extend(t.pieces.iter().map(|p| (p.t, p.freed)));
            out.push(t);
        }
    }
    out
}

pub(crate) struct Span {
    pub(crate) first: i64,
    pub(crate) days: usize,
}

impl Span {
    pub(crate) fn day(&self, t: i64) -> usize {
        usize::try_from(study_day(t) - self.first)
            .unwrap_or(0)
            .min(self.days - 1)
    }
}

/// The row less the base in 3-day blocks drawn again with replacement: (5 %, 50 %, 95 %).
pub(crate) fn band(span: &Span, row: &[&Trade], base: &[&Trade]) -> [f64; 3] {
    let mut blocks = vec![0.0f64; span.days.div_ceil(3)];
    let mut add = |v: &[&Trade], sign: f64| {
        for t in v {
            if let Some(x) = blocks.get_mut(span.day(t.l.t_in) / 3) {
                *x += sign * t.pnl / 4.0;
            }
        }
    };
    add(row, 1.0);
    add(base, -1.0);
    let mut state = 1u64.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let len = u64::try_from(blocks.len().max(1)).unwrap_or(1);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            (0..blocks.len())
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let i = usize::try_from(state % len).unwrap_or(0);
                    blocks.get(i).copied().unwrap_or(0.0)
                })
                .sum()
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    [5, 50, 95].map(|q| draws.get((DRAWS - 1) * q / 100).copied().unwrap_or(0.0))
}
