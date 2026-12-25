//! The hour after a start as it would be traded: the port of the Upbit critic's `bars.rs` / `tape.rs` (`kb/task/TK-1127/upbit-critic/`):
//! our price is the worst own-side print of the first second after the start, the far bar is a limit at its level, the near bar a
//! taker's order that hits the real print 100 ms after the print that crossed it, 0.10 % of fees on the whole trade.

use alpha::wickwalk::num::f64_from_i64;

pub const SEC: i64 = 1_000;
pub const MIN: i64 = 60 * SEC;
pub const HOUR: i64 = 60 * MIN;
/// the ways asked, minutes from the start
pub const AT_MIN: [i64; 6] = [1, 5, 15, 30, 60, 240];
/// (for, against) bars in per mille of our price
pub const BARS: [(i64, i64); 4] = [(30, 15), (50, 50), (100, 50), (100, 100)];
pub const FEES_PCT: f64 = 0.10;
const STOP_MS: i64 = 100;

/// The prints of one coin, sorted by time; `bm`: the buyer was the maker (a sell hit the bid).
#[derive(Default)]
pub struct Prints {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    pub bm: Vec<bool>,
}

impl Prints {
    pub fn lower(&self, at: i64) -> usize {
        self.t.partition_point(|&x| x < at)
    }

    pub fn get(&self, i: usize) -> Option<(i64, i64, bool)> {
        Some((*self.t.get(i)?, *self.p.get(i)?, *self.bm.get(i)?))
    }

    fn from(&self, i: usize) -> impl Iterator<Item = (usize, i64, i64, bool)> + '_ {
        (i..self.t.len()).filter_map(|k| self.get(k).map(|(t, p, m)| (k, t, p, m)))
    }

    /// The last price at or before `at`.
    pub fn price_at(&self, at: i64) -> Option<i64> {
        let k = self.t.partition_point(|&x| x <= at).checked_sub(1)?;
        self.p.get(k).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub i: usize,
    pub t: i64,
    pub p: i64,
}

/// Our entry from `start` on: the first own-side print (`long`: a taker's buy), or (`worst`) the worst own-side print of the second
/// from it. `None` when nobody printed our side within the hour.
pub fn enter(x: &Prints, start: i64, long: bool, worst: bool) -> Option<Entry> {
    let (i, t, p, _) = x.from(x.lower(start)).find(|&(_, _, _, bm)| bm != long)?;
    if t > start + HOUR {
        return None;
    }
    let mut got = Entry { i, t, p };
    if worst {
        let sg = if long { 1 } else { -1 };
        for (k, u, q, bm) in x.from(i + 1).take_while(|&(_, u, _, _)| u <= t + SEC) {
            if bm != long && sg * (q - got.p) > 0 {
                got = Entry { i: k, t: u, p: q };
            }
        }
    }
    Some(got)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    For,
    Against,
    Neither,
}

impl Outcome {
    pub fn letter(self) -> char {
        match self {
            Outcome::For => 'U',
            Outcome::Against => 'D',
            Outcome::Neither => 'N',
        }
    }
}

/// One trade by one pair of bars: which came first and % after fees.
pub fn trade(x: &Prints, e: Entry, long: bool, bars: (i64, i64)) -> (Outcome, f64) {
    let (o, pct, _) = trade_until(x, e, long, bars, e.t + HOUR);
    (o, pct)
}

/// `trade` that ends at `end` at the latest, and the time of the print it left by.
pub fn trade_until(
    x: &Prints,
    e: Entry,
    long: bool,
    (up, down): (i64, i64),
    end: i64,
) -> (Outcome, f64, i64) {
    let sg = if long { 1 } else { -1 };
    let pct = |p: i64| f64_from_i64(sg * (p - e.p)) / f64_from_i64(e.p) * 100.0;
    let (mut last, mut last_t) = (e.p, e.t);
    for (_, t, p, _) in x.from(e.i + 1).take_while(|&(_, t, _, _)| t <= end) {
        let way = sg * (p - e.p) * 1000;
        if way >= e.p * up {
            return (Outcome::For, f64_from_i64(up) / 10.0 - FEES_PCT, t);
        }
        if way <= -e.p * down {
            // we close with the other side: a long sells (the buyer of that print was the maker)
            let (out_t, out) = x
                .from(x.lower(t + STOP_MS))
                .find(|&(_, _, _, bm)| bm == long)
                .map_or((t, p), |(_, u, q, _)| (u, q));
            return (Outcome::Against, pct(out) - FEES_PCT, out_t);
        }
        (last, last_t) = (p, t);
    }
    (Outcome::Neither, pct(last) - FEES_PCT, last_t)
}

/// What the path gave from our price, with no fees.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    /// the way at `AT_MIN`, %; `None` past the last day read
    pub at: [Option<f64>; 6],
    /// the furthest for and against within the hour, %
    pub far: f64,
    pub back: f64,
}

pub fn path(x: &Prints, e: Entry, long: bool, start: i64, end: i64) -> Path {
    let sg = if long { 1 } else { -1 };
    let pct = |p: i64| f64_from_i64(sg * (p - e.p)) / f64_from_i64(e.p) * 100.0;
    let at = AT_MIN.map(|m| {
        let t = start + m * MIN;
        (t < end).then(|| x.price_at(t).map(pct)).flatten()
    });
    let (mut far, mut back) = (0.0_f64, 0.0_f64);
    for (_, _, p, _) in x.from(e.i + 1).take_while(|&(_, t, _, _)| t <= e.t + HOUR) {
        far = far.max(pct(p));
        back = back.min(pct(p));
    }
    Path { at, far, back }
}
