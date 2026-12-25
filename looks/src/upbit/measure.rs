//! The page's counts 1 - 3 on one coin's prints: the hearing, the first jump, what is left, which barrier comes first.

use alpha::wickwalk::num::f64_from_i64;

pub const SEC: i64 = 1_000;
pub const MIN: i64 = 60 * SEC;
/// the last print before an anchor is no older than this
pub const BOTH_MS: i64 = 120 * SEC;
/// the path read after a start
pub const PATH_MS: i64 = 60 * MIN;
/// the ways asked: +1, +5, +30, +60 min
pub const AT_MIN: [i64; 4] = [1, 5, 30, 60];
/// (up, down) barriers in per mille of the start price: 3 / 1.5, 2 / 1, 5 / 2.5 (a walk gives the upper one 1/3 first)
pub const BARRIERS: [(i64, i64); 3] = [(30, 15), (20, 10), (50, 25)];

/// The prints of a span, sorted by time; price x 1e8.
#[derive(Clone, Copy)]
pub struct Tape<'a> {
    pub t: &'a [i64],
    pub p: &'a [i64],
}

impl Tape<'_> {
    /// The last print at or before `at`: its time and price.
    pub fn last_at(&self, at: i64) -> Option<(i64, i64)> {
        let k = self.t.partition_point(|&x| x <= at).checked_sub(1)?;
        Some((*self.t.get(k)?, *self.p.get(k)?))
    }

    /// The prints of `[from, to]`.
    pub fn span(&self, from: i64, to: i64) -> impl Iterator<Item = (i64, i64)> + '_ {
        let a = self.t.partition_point(|&x| x < from);
        let b = self.t.partition_point(|&x| x <= to);
        self.t
            .get(a..b)
            .unwrap_or_default()
            .iter()
            .copied()
            .zip(self.p.get(a..b).unwrap_or_default().iter().copied())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    Up,
    Down,
    Neither,
}

/// Which of the two comes first within the path after `start`, in the way `sign` (+1 up, -1 down), from the last print at `start`.
pub fn which_first(tape: &Tape, start: i64, sign: i64, (up, down): (i64, i64)) -> Option<First> {
    let (_, p0) = tape.last_at(start).filter(|&(_, p)| p > 0)?;
    for (_, p) in tape.span(start + 1, start + PATH_MS) {
        let way = sign * (p - p0) * 1000;
        if way >= p0 * up {
            return Some(First::Up);
        }
        if way <= -p0 * down {
            return Some(First::Down);
        }
    }
    Some(First::Neither)
}

fn pct(sign: i64, p: i64, p0: i64) -> f64 {
    f64_from_i64(sign * (p - p0)) / f64_from_i64(p0) * 100.0
}

/// Count 3 from one start.
#[derive(Clone, Copy, Debug)]
pub struct Left {
    /// the way at +1, +5, +30, +60 min, %
    pub at: [f64; 4],
    /// the furthest for and against within 60 min, %
    pub for_pct: f64,
    pub against_pct: f64,
    /// by `BARRIERS`
    pub first: [First; 3],
}

pub fn left(tape: &Tape, start: i64, sign: i64) -> Option<Left> {
    let (_, p0) = tape.last_at(start).filter(|&(_, p)| p > 0)?;
    left_at(tape, start, p0, sign)
}

/// Count 3 from a given price at `start`.
pub fn left_at(tape: &Tape, start: i64, p0: i64, sign: i64) -> Option<Left> {
    let at = AT_MIN.map(|m| {
        tape.last_at(start + m * MIN)
            .map_or(0.0, |(_, p)| pct(sign, p, p0))
    });
    let (mut for_pct, mut against_pct) = (0.0_f64, 0.0_f64);
    for (_, p) in tape.span(start + 1, start + PATH_MS) {
        let way = pct(sign, p, p0);
        for_pct = for_pct.max(way);
        against_pct = against_pct.min(way);
    }
    let [a, b, c] = BARRIERS.map(|bar| which_first(tape, start, sign, bar));
    Some(Left {
        at,
        for_pct,
        against_pct,
        first: [a?, b?, c?],
    })
}

/// Our side's first taker print at or after `from`: a buyer's for the way up, a seller's for down (`maker_buy`: the buyer was the
/// maker). Its time and price.
pub fn first_taker(tape: &Tape, maker_buy: &[bool], from: i64, sign: i64) -> Option<(i64, i64)> {
    let k = tape.t.partition_point(|&x| x < from);
    tape.t
        .iter()
        .zip(tape.p)
        .zip(maker_buy)
        .skip(k)
        .find(|(_, &m)| m == (sign < 0))
        .map(|((&t, &p), _)| (t, p))
}

/// The first jump: from the last print before `h` to the furthest print within 1 s of `h`.
#[derive(Clone, Copy, Debug)]
pub struct Jump {
    /// %, signed by the price (not by the news)
    pub pct: f64,
    /// prints within that second, and how many of them are at least half of the way
    pub prints: usize,
    pub prints_half: usize,
}

pub fn jump(tape: &Tape, h: i64) -> Option<Jump> {
    let (_, p0) = tape.last_at(h - 1).filter(|&(_, p)| p > 0)?;
    let far = tape
        .span(h, h + SEC)
        .map(|(_, p)| p)
        .max_by_key(|p| (p - p0).abs())?;
    let way = (far - p0).abs();
    Some(Jump {
        pct: pct(1, far, p0),
        prints: tape.span(h, h + SEC).count(),
        prints_half: tape
            .span(h, h + SEC)
            .filter(|&(_, p)| (p - p0).abs() * 2 >= way)
            .count(),
    })
}

/// Seconds from `from` on with a 1 s way of at least `half_pct` % in the direction `up`: the first print of each, no closer than 60 min
/// to the one before (`out` carries it over calls), and none within an hour of a notice.
pub fn own_jumps(
    tape: &Tape,
    from: i64,
    half_pct: f64,
    up: bool,
    notices: &[i64],
    out: &mut Vec<i64>,
) {
    let sign = if up { 1 } else { -1 };
    let mut back = 0;
    for (&t, &p) in tape.t.iter().zip(tape.p) {
        while tape.t.get(back).is_some_and(|&x| x <= t - SEC) {
            back += 1;
        }
        // the last print at or before t - 1 s
        let Some(&p0) = back.checked_sub(1).and_then(|k| tape.p.get(k)) else {
            continue;
        };
        if t < from
            || p0 <= 0
            || pct(sign, p, p0) < half_pct
            || out.last().is_some_and(|&x| t - x < PATH_MS)
        {
            continue;
        }
        if notices.iter().any(|&n| (n - t).abs() <= PATH_MS) {
            continue;
        }
        out.push(t);
    }
}

/// At most `n` of `v`, evenly spread over it.
pub fn spread(v: &[i64], n: usize) -> Vec<i64> {
    if v.len() <= n {
        return v.to_vec();
    }
    (0..n)
        .filter_map(|i| v.get(i * v.len() / n).copied())
        .collect()
}
