//! H-636 (`kb/task/TK-1125/delay-tail.md`): one lot's exit at other delays than its own cell's, under a silent robot, and under a
//! stop resting at the exchange. No engine: the walk holds each stopped lot's sale at 0, 4, 8 and 16 ms and after the limit's wait;
//! a colour exit has no such sale there and is sold at the print of the later moment.

use alpha::wickwalk::num::f64_from_i64;

use super::{last_print, stop_limit, Read, Walked, MAKER, TAKER};
use crate::fastturn::load::Meta;
use crate::fastturn::saw::turns::{quals, Prints};
use crate::riskset::lots::Lot;

/// The delays an exit is re-read at, ms.
pub const FLIGHTS: [i64; 5] = [4, 7, 8, 12, 16];
/// How long the robot stays silent, ms.
pub const SILENT: [i64; 3] = [1_000, 10_000, 60_000];
/// The resting stop's distance, in our stop's distances.
pub const FAR: [f64; 3] = [1.5, 2.0, 3.0];
/// How far past the lot's stored exit the prints are read, ms.
pub const SPAN: i64 = 63_000;
/// The window before the send whose prints name the rush, ms.
const RUSH: i64 = 24;
/// The stopped lot's way out.
pub const STOPPED: u8 = 4;

/// An exit: when, the net share with fees, and the prints that may still fill the resting third before it.
#[derive(Clone)]
pub struct Exit {
    pub t: i64,
    pub net: f64,
    pub take: Vec<(i64, f64)>,
}

#[derive(Default)]
pub struct Tail {
    /// the exit at each of [`FLIGHTS`]; `None` = the walk has no sale of it
    pub flights: [Option<Exit>; 5],
    /// the exit of a robot silent for each of [`SILENT`]
    pub silent: [Option<Exit>; 3],
    /// where a stop resting at each of [`FAR`] would have sold, if the price ever got there
    pub far: [Option<(i64, f64)>; 3],
    /// the coin's prints in the 24 ms to the send
    pub rush: u32,
}

fn net_at(l: &Lot, price: f64) -> f64 {
    let sd = f64::from(l.sd);
    sd * (price / l.p_in - 1.0) - MAKER - TAKER
}

fn take_until(x: &Prints, l: &Lot, flight: i64, until: i64) -> Vec<(i64, f64)> {
    quals(
        x,
        l.sd,
        l.lim,
        l.step,
        l.t_in + 2 * flight,
        until,
        f64::INFINITY,
    )
}

/// The lot's exit had its cell run at `g` ms. A stopped lot: the walk's sale there against its own, then the limit at the stop as
/// the reader rules it. Another exit: the print `g - own` ms from its own, less the lot's own book cost.
fn at_flight(
    x: &Prints,
    l: &Lot,
    how: u8,
    own: i64,
    w: Option<&Walked>,
    read: &Read,
    g: i64,
) -> Option<Exit> {
    if g == own {
        let (t, net) = read.stop.unwrap_or((l.t_out, l.net));
        return Some(Exit {
            t,
            net,
            take: l.quals.clone(),
        });
    }
    if how != STOPPED {
        let t = l.t_out + g - own;
        let p = last_print(x, t)?;
        return Some(Exit {
            t,
            net: net_at(l, p) + cost(x, l, l.t_out, l.net),
            take: take_until(x, l, g, t),
        });
    }
    let w = w?;
    let &(_, base) = w.sales.get(&own)?;
    let &(t, sale) = w.sales.get(&g)?;
    let mut moved = l.clone();
    moved.t_out = t;
    moved.net = l.net + sale - base;
    let take = take_until(x, l, g, t);
    let mut got = Read::default();
    let mut at = w.clone();
    at.p_out = last_print(x, t).unwrap_or(w.p_out);
    stop_limit(x, &moved, g, Some(&at), false, &mut got);
    if got.unwalked {
        return None;
    }
    let (t, net) = got.stop.unwrap_or((moved.t_out, moved.net));
    Some(Exit { t, net, take })
}

/// What the book took beyond the print at the lot's own exit: never a gain.
fn cost(x: &Prints, l: &Lot, t: i64, net: f64) -> f64 {
    last_print(x, t).map_or(0.0, |p| (net - net_at(l, p)).min(0.0))
}

/// The stop stands from the fill and two roads of `flight`, as the early third does: it cannot be laid before the fill is heard.
pub(super) fn far(x: &Prints, l: &Lot, k: f64, book: f64, flight: i64) -> Option<(i64, f64)> {
    let sd = f64::from(l.sd);
    let level = l.p_in * (1.0 - sd * k * l.stop_share());
    let from = x.t.partition_point(|&t| t < l.t_in + 2 * flight);
    x.t.iter()
        .zip(&x.p)
        .skip(from)
        .find(|(_, &p)| sd * (p - level) <= level * 1e-9)
        .map(|(&t, &p)| (t, net_at(l, p) + book))
}

fn rush(x: &Prints, send: i64) -> u32 {
    let (a, b) = x.span(send - RUSH + 1, send);
    u32::try_from(b - a).unwrap_or(u32::MAX)
}

pub(super) fn read(
    x: &Prints,
    l: &Lot,
    m: &Meta,
    flight: i64,
    w: Option<&Walked>,
    read: &Read,
) -> Tail {
    let mut out = Tail {
        rush: rush(x, l.send()),
        ..Tail::default()
    };
    let (t, net) = read.stop.unwrap_or((l.t_out, l.net));
    let book = cost(x, l, t, net);
    for (slot, g) in out.flights.iter_mut().zip(FLIGHTS) {
        *slot = at_flight(x, l, m.how, flight, w, read, g);
    }
    for (slot, d) in out.silent.iter_mut().zip(SILENT) {
        *slot = last_print(x, t + d).map(|p| Exit {
            t: t + d,
            net: net_at(l, p) + book,
            take: l.quals.clone(),
        });
    }
    for (slot, k) in out.far.iter_mut().zip(FAR) {
        *slot = far(x, l, k, book, flight);
    }
    out
}

#[cfg(test)]
pub(super) fn test_exit(
    x: &Prints,
    l: &Lot,
    how: u8,
    own: i64,
    read: &Read,
    g: i64,
) -> Option<Exit> {
    at_flight(x, l, how, own, None, read, g)
}

/// A second of the run, for the draws.
#[must_use]
pub fn second(t: i64) -> i64 {
    t.div_euclid(1_000)
}

/// A count as a share's part.
#[must_use]
pub fn count(n: usize) -> f64 {
    f64_from_i64(i64::try_from(n).unwrap_or(0))
}
