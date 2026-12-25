//! The second moment: every row received after the first touch while the stick is alive (stamp + 95 ms + 4 ms of ours). What was
//! known then, where the price stood against the wall, and whether the stick came to the next one.

use super::{came, expected, expected_mark, known, pair, price_at, Known, Mark, Print};
use super::{FUT_LEAD_MS, LAG_MS, REACT_MS, STALE_MS};
use crate::markspot::read::{live, Src};
use std::collections::BTreeSet;

/// a stick is alive until it has come this far back from its furthest print, %
const TURN: f64 = 2.0;
/// and this long after the touch at most
pub(crate) const ALIVE_MS: i64 = 10_000;
/// the window from the next row's stamp in which the stick may come to the next wall
pub(crate) const COME_MS: i64 = 1_000;
/// a stick this big at a moment needs no later extreme to be in the list, %
const BIG: f64 = 5.0;
/// the spot sum's moment of the row before: its stamp less this (`mark-spot.md`)
const SPOT_BASE_MS: i64 = 1_750;
/// the venues' trades known for the next row: its nominal stamp less 950 ms
const SPOT_KNOWN_MS: i64 = 1_000 - FUT_LEAD_MS;
const HOUR_MS: i64 = 3_600_000;

/// The spot tapes of one coin's index and the coin-hours they were fetched for.
pub(crate) struct Spot {
    pub srcs: Vec<Src>,
    pub hours: BTreeSet<i64>,
}

#[derive(Clone, Debug)]
pub(crate) struct Moment {
    /// 1 for the first received row after the touch
    pub k: usize,
    pub t: i64,
    pub known: Known,
    pub came: (Option<f64>, Option<f64>),
    /// (c) and (d): the step of the next mark row expected, the stick's way, %
    pub c: Option<f64>,
    pub d: Option<f64>,
    /// the stick had not turned yet
    pub alive: bool,
    /// the stick was 5 % and more already
    pub five: bool,
    /// the last own print against the present wall and against the known next one, % (past is positive)
    pub at_wall: f64,
    pub at_known: Option<f64>,
    /// the furthest own print within 1 s of the next row's stamp past that row's wall, % (`None`: no next row)
    pub past_next: Option<f64>,
    /// the same past the known next wall
    pub past_known: Option<f64>,
}

fn own(tape: &[Print], sd: i8) -> impl Iterator<Item = &Print> {
    tape.iter().filter(move |q| q.bm == (sd > 0))
}

/// The last ms of the stick: before the first own print 2 % back from the furthest one since the touch, 10 s after the touch at most.
pub(crate) fn alive_end(tape: &[Print], sd: i8, touch: i64) -> i64 {
    let up = -f64::from(sd);
    let mut furthest: Option<f64> = None;
    for q in own(tape, sd).filter(|q| q.t >= touch && q.t <= touch + ALIVE_MS) {
        let far = furthest.map_or(q.p, |x| if up * (q.p - x) > 0.0 { q.p } else { x });
        furthest = Some(far);
        if -up * (q.p / far - 1.0) * 100.0 >= TURN {
            return q.t - 1;
        }
    }
    touch + ALIVE_MS
}

/// The furthest own print of `[from, to]` past `line`, % (`-inf`: no print there).
fn past(tape: &[Print], sd: i8, (from, to): (i64, i64), line: f64) -> f64 {
    let up = -f64::from(sd);
    own(tape, sd)
        .filter(|q| q.t >= from && q.t <= to)
        .map(|q| up * (q.p / line - 1.0) * 100.0)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The index the spot venues expect of the next row: the row's index moved by the weighted moves of the venues heard, the rest of
/// the weight standing still (`(weight, price at the row's moment, price known now)`).
pub(crate) fn spot_index(index: f64, moves: &[(f64, f64, f64)]) -> Option<f64> {
    (!moves.is_empty()).then(|| {
        let sum: f64 = moves
            .iter()
            .map(|&(w, was, now)| w * (now / was - 1.0))
            .sum();
        index * (1.0 + sum)
    })
}

fn spot_moves(spot: &Spot, row: &Mark) -> Vec<(f64, f64, f64)> {
    let hour = (row.t + SPOT_KNOWN_MS).div_euclid(HOUR_MS);
    if !spot.hours.contains(&hour) {
        return Vec::new();
    }
    spot.srcs
        .iter()
        .filter(|s| s.had.contains(&hour))
        .filter_map(|s| {
            let was = live(&s.px, row.t - SPOT_BASE_MS)?;
            let now = live(&s.px, row.t + SPOT_KNOWN_MS).unwrap_or(was);
            Some((s.weight, was, now))
        })
        .collect()
}

pub(crate) struct Stick<'a> {
    pub rows: &'a [Mark],
    pub tape: &'a [Print],
    pub sd: i8,
    pub bound: f64,
    /// the price the blow is measured from, and its start
    pub from: f64,
    pub t0: i64,
    /// the decision of the first touch
    pub touch: i64,
    pub end: i64,
    pub weight: Option<f64>,
    pub spot: Option<&'a Spot>,
}

/// The received rows of the 10 s after the touch, each marked by whether the stick was alive still.
pub(crate) fn moments(s: &Stick) -> Vec<Moment> {
    let up = -f64::from(s.sd);
    let delay = LAG_MS + REACT_MS;
    let first = s.rows.partition_point(|r| r.t + delay <= s.touch);
    let mut out: Vec<Moment> = Vec::new();
    for (i, row) in s.rows.iter().enumerate().skip(first) {
        let t = row.t + delay;
        if t > s.touch - REACT_MS + ALIVE_MS {
            break;
        }
        if pair(s.rows, i).is_none() {
            continue;
        }
        let Some(k) = known(s.rows, t, up).filter(|k| k.r == i) else {
            continue;
        };
        let wall = row.mark * (1.0 + up * s.bound);
        let price = own(s.tape, s.sd)
            .take_while(|q| q.t <= t)
            .last()
            .map(|q| q.p);
        let furthest = own(s.tape, s.sd)
            .filter(|q| q.t >= s.t0 && q.t <= t)
            .map(|q| up * (q.p / s.from - 1.0) * 100.0)
            .fold(f64::NEG_INFINITY, f64::max);
        let known_wall = k.a.map(|(one, _)| wall * (1.0 + up * one / 100.0));
        let next = s.rows.get(i + 1).filter(|x| x.t - row.t <= STALE_MS);
        let past_of = |line: f64| next.map(|x| past(s.tape, s.sd, (x.t, x.t + COME_MS), line));
        let now = price_at(s.tape, row.t + SPOT_KNOWN_MS);
        let was = price_at(s.tape, row.t - FUT_LEAD_MS);
        let c = match (s.weight.filter(|w| *w > 0.0), now, was) {
            (Some(w), Some(now), Some(was)) => expected(s.rows, i, w, (now, was), up),
            _ => None,
        };
        let d = s.spot.and_then(|sp| {
            let index = spot_index(row.index, &spot_moves(sp, row))?;
            expected_mark(s.rows, i, index, up)
        });
        out.push(Moment {
            k: out.len() + 1,
            t,
            known: k,
            came: came(s.rows, i, up),
            alive: t <= s.end,
            c,
            d,
            five: furthest >= BIG - 1e-9,
            at_wall: price.map_or(f64::NAN, |p| up * (p / wall - 1.0) * 100.0),
            at_known: price
                .zip(known_wall)
                .map(|(p, w)| up * (p / w - 1.0) * 100.0),
            past_next: next.and_then(|x| past_of(x.mark * (1.0 + up * s.bound))),
            past_known: known_wall.and_then(past_of),
        });
    }
    out
}
