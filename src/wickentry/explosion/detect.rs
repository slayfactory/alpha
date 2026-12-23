//! The events of the page (H-533): the price `x` % beyond its furthest-back print of the last `w` ms, on prints, both sides. One event a coin and side until `LOCK_MS` without a new extreme have passed.
//! Causal: an event at print `i` reads the prints `..=i` only.

use crate::wickentry::newhighs::event::Tape;
use std::collections::VecDeque;

/// A new event of a side waits this long without a new extreme of the running one.
pub const LOCK_MS: i64 = 1_800_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub name: &'static str,
    /// the leg, % of the origin
    pub x: i64,
    pub w_ms: i64,
    /// slow legs: the leg must not have been made within this long (0 = no such rule)
    pub not_within_ms: i64,
}

pub const MAIN: Kind = Kind {
    name: "m10",
    x: 10,
    w_ms: 120_000,
    not_within_ms: 0,
};
pub const FAST5: Kind = Kind {
    name: "m5",
    x: 5,
    w_ms: 60_000,
    not_within_ms: 0,
};
pub const BIG20: Kind = Kind {
    name: "m20",
    x: 20,
    w_ms: 300_000,
    not_within_ms: 0,
};
/// 10 % made in 10 to 60 minutes.
pub const SLOW: Kind = Kind {
    name: "slow",
    x: 10,
    w_ms: 3_600_000,
    not_within_ms: 600_000,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// the print that made the event
    pub i: usize,
    pub t: i64,
    /// the leg's direction: +1 a rise, -1 a fall
    pub d: i64,
    /// the print the leg starts from
    pub origin: i64,
    pub t_origin: i64,
    /// the running extreme at the event = the print's own price
    pub ext: i64,
}

/// The furthest-back print (lowest `d * p`) of a sliding window, the latest of equals.
struct Back {
    w_ms: i64,
    q: VecDeque<usize>,
}

impl Back {
    fn new(w_ms: i64) -> Back {
        Back {
            w_ms,
            q: VecDeque::new(),
        }
    }

    fn push(&mut self, tape: &Tape, i: usize, d: i64) -> usize {
        let (t, q) = (tape.time(i), d * tape.price(i));
        while self.q.back().is_some_and(|&k| d * tape.price(k) >= q) {
            self.q.pop_back();
        }
        self.q.push_back(i);
        while self
            .q
            .front()
            .is_some_and(|&k| tape.time(k) < t - self.w_ms)
        {
            self.q.pop_front();
        }
        self.q.front().copied().unwrap_or(i)
    }
}

fn made(x: i64, d: i64, price: i64, origin: i64) -> bool {
    i128::from(d * (price - origin)) * 100 >= i128::from(x) * i128::from(origin)
}

/// Every event of `kind` and direction `d` over the whole tape, in time order.
pub fn events(tape: &Tape, kind: Kind, d: i64) -> Vec<Event> {
    let mut out = Vec::new();
    let mut back = Back::new(kind.w_ms);
    let mut near = Back::new(kind.not_within_ms);
    // the running event: its extreme and that extreme's time
    let mut live: Option<(i64, i64)> = None;
    for i in 0..tape.len() {
        let (t, p) = (tape.time(i), tape.price(i));
        let from = back.push(tape, i, d);
        let close = (kind.not_within_ms > 0).then(|| near.push(tape, i, d));
        if let Some((ext, t_ext)) = live {
            if t - t_ext <= LOCK_MS {
                if d * (p - ext) > 0 {
                    live = Some((p, t));
                }
                continue;
            }
            live = None;
        }
        let origin = tape.price(from);
        if !made(kind.x, d, p, origin) || close.is_some_and(|k| made(kind.x, d, p, tape.price(k))) {
            continue;
        }
        live = Some((p, t));
        out.push(Event {
            i,
            t,
            d,
            origin,
            t_origin: tape.time(from),
            ext: p,
        });
    }
    out
}
