//! A plan's numbers over a range: the path as it happened and the bad case of its days drawn again.

use std::collections::HashSet;

use sitecount::count::{count, deal_ruled};

use crate::data::{days, Data, Range, DAY_MS};
use crate::rule::{Event, Plan, Run, START};

/// Days drawn again: blocks of `BLOCK` days that may start on any day (the range's end wraps to its start), so many draws a grid,
/// no two grids with one seed. The error is that of the 95 % point between `BATCHES` equal parts of the draws.
const BLOCK: usize = 3;
pub const DRAWS: u64 = 1_000;
const BATCHES: usize = 10;

/// The sides of a table.
pub const SIDES: [&str; 3] = ["all", "long", "short"];

fn on(side: usize, long: bool) -> bool {
    side == 0 || (side == 1) == long
}

/// A side's numbers: the means of the four grids, the bad case of all draws.
#[derive(Clone, Copy, Default)]
pub struct Side {
    pub fall: f64,
    /// with every open lot at its own worst at once
    pub open: f64,
    pub bad: f64,
    pub err: f64,
    pub rr: f64,
    pub usd: f64,
}

#[derive(Clone, Copy, Default)]
pub struct Out {
    pub side: [Side; 3],
    pub dead: u32,
    /// draws whose blocks differ
    pub distinct: usize,
}

impl Out {
    pub fn all(&self) -> Side {
        let [all, _, _] = self.side;
        all
    }
}

/// The largest fall of a side's closed $, % of the deposit's peak (500 $ + the side's closed $ at it).
fn fall(path: &[(i64, f64, bool)], side: usize) -> f64 {
    let (mut cum, mut top, mut out) = (0.0_f64, 0.0_f64, 0.0_f64);
    for &(_, pnl, long) in path {
        if on(side, long) {
            cum += pnl;
            top = top.max(cum);
            out = out.max((top - cum) / (START + top) * 100.0);
        }
    }
    out
}

/// `fall` with every open lot at its own worst.
fn fall_open(events: &[Event], side: usize) -> f64 {
    let (mut cum, mut open, mut top, mut out) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    for e in events.iter().filter(|e| on(side, e.long)) {
        cum += e.closed;
        open += e.open;
        top = top.max(cum);
        out = out.max((top - cum - open) / (START + top) * 100.0);
    }
    out
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The starting days of one draw's blocks.
fn starts(n: usize, seed: u64) -> Vec<usize> {
    let len = u64::try_from(n.max(1)).unwrap_or(1);
    (0..n.div_ceil(BLOCK))
        .map(|i| {
            let x = mix(mix(seed) ^ u64::try_from(i).unwrap_or(0));
            usize::try_from(x % len).unwrap_or(0)
        })
        .collect()
}

/// The lots of a draw, each moved by whole days to its block's place.
fn drawn(by_day: &[Vec<usize>], starts: &[usize]) -> Vec<(usize, i64)> {
    let n = by_day.len();
    let mut out = Vec::new();
    for (place, (k, &start)) in starts
        .iter()
        .flat_map(|s| (0..BLOCK).map(move |k| (k, s)))
        .enumerate()
        .take(n)
    {
        let from = (start + k) % n;
        let moved = (i64::try_from(place).unwrap_or(0) - i64::try_from(from).unwrap_or(0)) * DAY_MS;
        if let Some(v) = by_day.get(from) {
            out.extend(v.iter().map(|&at| (at, moved)));
        }
    }
    out
}

fn point(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) * 95 / 100)
        .copied()
        .unwrap_or(0.0)
}

pub fn counted(data: &Data, r: Range, plan: Plan) -> Out {
    let how = plan.how();
    let mut out = Out::default();
    let mut bad: [Vec<Vec<f64>>; 3] = Default::default();
    for b in &mut bad {
        *b = vec![Vec::new(); BATCHES];
    }
    let mut seen = HashSet::new();
    for (g, grid) in data.iter().enumerate() {
        let by_day = days(grid, r);
        let mut run = Run::new(plan, grid, true);
        let order = by_day.iter().flatten().map(|&at| (at, 0));
        let c = deal_ruled(&grid.lots, order, &how, &mut run);
        out.dead += u32::from(c.dead.is_some());
        run.path.sort_by_key(|x| x.0);
        run.events.sort_by_key(|x| (x.t, x.opens));
        for (s, side) in out.side.iter_mut().enumerate() {
            side.fall += fall(&run.path, s) / 4.0;
            side.open += fall_open(&run.events, s) / 4.0;
            let (mut won, mut wins, mut lost, mut losses) = (0.0, 0, 0.0, 0);
            for &(_, pnl) in run.lots.iter().filter(|x| on(s, x.0)) {
                if pnl > 0.0 {
                    won += pnl;
                    wins += 1;
                } else {
                    lost -= pnl;
                    losses += 1;
                }
            }
            if wins > 0 && losses > 0 && lost > 0.0 {
                side.rr += (won / count(wins)) / (lost / count(losses)) / 4.0;
            }
            side.usd += (won - lost) / 4.0;
        }
        let g = u64::try_from(g).unwrap_or(0);
        for i in 0..DRAWS {
            let picks = starts(by_day.len(), g * DRAWS + i);
            seen.insert((g, picks.clone()));
            let mut run = Run::new(plan, grid, false);
            let _ = deal_ruled(
                &grid.lots,
                drawn(&by_day, &picks).into_iter(),
                &how,
                &mut run,
            );
            run.path.sort_by_key(|x| x.0);
            let batch = usize::try_from(i).unwrap_or(0) % BATCHES;
            for (s, v) in bad.iter_mut().enumerate() {
                if let Some(v) = v.get_mut(batch) {
                    v.push(fall(&run.path, s));
                }
            }
        }
    }
    out.distinct = seen.len();
    for (side, v) in out.side.iter_mut().zip(&mut bad) {
        side.bad = point(&mut v.concat());
        let each: Vec<f64> = v.iter_mut().map(|x| point(x)).collect();
        let n = count(each.len().max(2));
        let mean = each.iter().sum::<f64>() / n;
        let var = each.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
        side.err = (var / n).sqrt();
    }
    out
}
