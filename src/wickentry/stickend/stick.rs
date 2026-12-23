//! One stick (a blow, coin and side) over its prints: where it starts and ends, its moments, the answer from each moment and the eight marks. Everything a mark reads is a print at or before its moment T.
//!
//! Choices the page (PS-1540) leaves open:
//! * the stick's start in time: the last print before the blow print that stood less than a tenth of the blow's threshold beyond the reference price (the price is the reference's);
//! * its end (once the threshold is reached): the first millisecond in which **every** print stands back by half of the way (from the running extreme), or 60 s without a new extreme. The same 60 s as `pass`.
//!   One print is not a return, and the last print of a millisecond is one print: inside a sweep it is often a sale at a hollow bid. `pass` reads the return the same way;
//! * a return is measured in % of the running extreme (the live rule's bounce);
//! * `stop first` / `back first` run 60 s from the fill print; the exchange's bound (H-503) is measured from the reference price (no mark price of the second is stored).

use crate::wickwalk::num::f64_from_i64;

/// The levels of the way, %.
pub const LEVELS: [f64; 7] = [2.5, 5.0, 6.0, 8.0, 10.0, 15.0, 20.0];
/// The order's flight, ms.
pub const FLIGHT_MS: i64 = 4;
/// `pass`, `stop first` and the quiet end.
pub const WAIT_MS: i64 = 60_000;
/// The way back from the true end is read this far.
pub const BACK_MS: [i64; 3] = [10_000, 60_000, 600_000];

/// One print (or a run of prints of one ms, price and side): price x1e8, `bm` = the buyer was the maker (a sell), `usd` = its notional.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Print {
    pub t: i64,
    pub p: i64,
    pub bm: bool,
    pub usd: f64,
}

/// The blow a stick grows from: `d` = +1 a rise, -1 a fall; `x` = the threshold of its list, a share.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub d: i64,
    pub ref_p: i64,
    pub t_blow: i64,
    pub x: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndWhy {
    /// back by half of the way
    Half,
    /// 60 s without a new extreme
    Quiet,
    /// the stored tape ran out
    Tape,
}

#[derive(Clone, Copy, Debug)]
pub struct Stick {
    /// the start in time, ms
    pub t0: i64,
    /// the index of the first print after `t0`
    pub i0: usize,
    /// the index of the print that reached the threshold
    pub reach: usize,
    /// the true end: the final extreme and its ms
    pub far: i64,
    pub t_far: i64,
    /// the ms the stick is over at
    pub t_end: i64,
    pub why: EndWhy,
}

impl Blow {
    /// The way of `price` beyond the reference, a share of it.
    pub fn way(&self, price: i64) -> f64 {
        f64_from_i64(self.d * (price - self.ref_p)) / f64_from_i64(self.ref_p)
    }

    fn beyond(&self, a: i64, b: i64) -> bool {
        self.d * (a - b) > 0
    }

    /// Back by half of the way of the extreme `ext`.
    fn half_back(&self, price: i64, ext: i64) -> bool {
        2 * self.d * (price - self.ref_p) <= self.d * (ext - self.ref_p)
    }
}

/// The farthest print of the current millisecond, over the prints fed so far.
struct Ms {
    best: i64,
    t: Option<i64>,
}

impl Ms {
    fn new() -> Ms {
        Ms { best: 0, t: None }
    }

    /// Takes print `k`; `true` when it is the last one of its millisecond.
    fn feed(&mut self, tape: &[Print], k: usize, b: &Blow, q: &Print) -> bool {
        if self.t != Some(q.t) || b.beyond(q.p, self.best) {
            self.best = q.p;
        }
        self.t = Some(q.t);
        tape.get(k + 1).map(|n| n.t) != self.t
    }
}

/// `(the print that reaches the threshold, the first print of the stick, its start in time)`. The order of the prints of one millisecond counts: a sweep starts and reaches the threshold inside it.
fn start_of(tape: &[Print], b: &Blow) -> Option<(usize, usize, i64)> {
    // the engine's threshold, a float's error allowed
    let reach = (tape.partition_point(|q| q.t < b.t_blow)..tape.len())
        .take_while(|&k| tape.get(k).is_some_and(|q| q.t <= b.t_blow + 1_000))
        .find(|&k| tape.get(k).is_some_and(|q| b.way(q.p) >= b.x - 1e-9))?;
    let floor = tape.partition_point(|q| q.t < b.t_blow - 2_000);
    let quiet = (floor..reach)
        .rev()
        .find(|&k| tape.get(k).is_some_and(|q| b.way(q.p) < 0.1 * b.x));
    Some(match quiet {
        Some(k) => (reach, k + 1, tape.get(k).map_or(b.t_blow, |q| q.t)),
        None => (
            reach,
            tape.partition_point(|q| q.t < b.t_blow - 1_000),
            b.t_blow - 1_000,
        ),
    })
}

/// The stick of `b` on `tape`; `None` when no print reaches the threshold.
pub fn stick_of(tape: &[Print], b: &Blow) -> Option<Stick> {
    let (reach, i0, t0) = start_of(tape, b)?;
    let (mut far, mut t_far) = (b.ref_p, t0);
    let over = |far, t_far, t_end, why| {
        Some(Stick {
            t0,
            i0,
            reach,
            far,
            t_far,
            t_end,
            why,
        })
    };
    let mut ms = Ms::new();
    for (k, q) in tape.iter().enumerate().skip(i0) {
        if k > reach && q.t - t_far > WAIT_MS {
            return over(far, t_far, t_far + WAIT_MS, EndWhy::Quiet);
        }
        if b.beyond(q.p, far) {
            far = q.p;
            t_far = q.t;
        }
        if ms.feed(tape, k, b, q) && k >= reach && b.half_back(ms.best, far) {
            return over(far, t_far, q.t, EndWhy::Half);
        }
    }
    over(far, t_far, tape.last().map_or(t0, |q| q.t), EndWhy::Tape)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// the first new extreme at a way of `level` %
    Ext,
    /// the first return of 1 % from the running extreme
    Bounce1,
    /// of 2 %: the live rule's moment
    Bounce2,
}

/// A moment T: `k` = one past the last print of its millisecond, `ext` = the extreme after it.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub kind: Kind,
    /// the level of the way the moment is compared in, %
    pub level: f64,
    pub t: i64,
    pub k: usize,
    pub ext: i64,
}

/// The highest level at or under the way of `ext`, `None` under the lowest one of the list.
pub fn level_of(b: &Blow, ext: i64) -> Option<f64> {
    let way = b.way(ext) * 100.0;
    LEVELS
        .iter()
        .rev()
        .copied()
        .find(|&l| l >= b.x * 100.0 - 1e-9 && way >= l - 1e-7)
}

/// Every moment of a stick, at most one a kind and level.
pub fn moments(tape: &[Print], b: &Blow, s: &Stick) -> Vec<Moment> {
    let mut out: Vec<Moment> = Vec::new();
    let mut ext = b.ref_p;
    let mut next_level = 0;
    let levels: Vec<f64> = LEVELS
        .iter()
        .copied()
        .filter(|&l| l >= b.x * 100.0 - 1e-9)
        .collect();
    let (mut one, mut two) = (false, false);
    // one past the ms of print `k`, and the extreme after it (the stick's own prints only)
    let close = |k: usize, mut e: i64| {
        let t = tape.get(k).map_or(0, |q| q.t);
        let mut j = k + 1;
        while let Some(q) = tape.get(j).filter(|q| q.t == t) {
            if b.beyond(q.p, e) && q.t <= s.t_far {
                e = q.p;
            }
            j += 1;
        }
        (t, j, e)
    };
    for (k, q) in tape.iter().enumerate().skip(s.i0) {
        if q.t > s.t_end {
            break;
        }
        let new = b.beyond(q.p, ext);
        if new {
            ext = q.p;
        }
        if k < s.reach {
            continue;
        }
        if new || k == s.reach {
            while let Some(&l) = levels.get(next_level) {
                if b.way(ext) * 100.0 < l - 1e-7 {
                    break;
                }
                let (t, j, e) = close(k, ext);
                out.push(Moment {
                    kind: Kind::Ext,
                    level: l,
                    t,
                    k: j,
                    ext: e,
                });
                next_level += 1;
            }
        }
        let back = f64_from_i64(b.d * (ext - q.p)) / f64_from_i64(ext);
        for (done, share, kind) in [
            (&mut one, 0.01, Kind::Bounce1),
            (&mut two, 0.02, Kind::Bounce2),
        ] {
            if !*done && back >= share - 1e-12 {
                *done = true;
                let (t, j, e) = close(k, ext);
                if let Some(level) = level_of(b, e) {
                    out.push(Moment {
                        kind,
                        level,
                        t,
                        k: j,
                        ext: e,
                    });
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    Stop,
    Back,
    Neither,
}

#[derive(Clone, Copy, Debug)]
pub struct Answer {
    /// the index of the print that fills, when the price passes the extreme of T
    pub fill: Option<usize>,
    pub first: Option<First>,
    /// the way still to go beyond the extreme of T, a share of the way at T (to the true end)
    pub left: f64,
    /// how much of it was over before T + 4 ms
    pub over4: f64,
}

/// What happens after the moment `m`, counted from T + 4 ms.
pub fn answer(tape: &[Print], b: &Blow, s: &Stick, m: &Moment) -> Answer {
    let way = f64_from_i64(b.d * (m.ext - b.ref_p)).max(1.0);
    let arrive = m.t + FLIGHT_MS;
    let mut run = m.ext;
    let mut early = m.ext;
    let mut fill = None;
    let mut ms = Ms::new();
    for (k, q) in tape.iter().enumerate().skip(m.k) {
        if q.t >= arrive {
            if b.beyond(q.p, m.ext) {
                fill = Some(k);
                break;
            }
            if q.t > arrive + WAIT_MS {
                break;
            }
        }
        if b.beyond(q.p, run) {
            run = q.p;
            early = q.p;
        }
        if ms.feed(tape, k, b, q) && b.half_back(ms.best, run) {
            break;
        }
    }
    let first = fill.map(|k| {
        let quarter = way / 4.0;
        let t_fill = tape.get(k).map_or(0, |q| q.t);
        for q in tape.iter().skip(k) {
            if q.t > t_fill + WAIT_MS {
                break;
            }
            let gone = f64_from_i64(b.d * (q.p - m.ext));
            if gone >= quarter {
                return First::Stop;
            }
            if -gone >= quarter {
                return First::Back;
            }
        }
        First::Neither
    });
    Answer {
        fill,
        first,
        left: (f64_from_i64(b.d * (s.far - m.ext)) / way).max(0.0),
        over4: f64_from_i64(b.d * (early - m.ext)) / way,
    }
}

/// The way back from `entry` within `ms` after `from`: `(the farthest price back, % of the entry; the same, before the price went a quarter of `way` beyond the entry; whether it did)`.
pub fn way_back(
    tape: &[Print],
    b: &Blow,
    from: usize,
    (entry, way, ms): (i64, i64, i64),
) -> (f64, f64, bool) {
    let t_from = tape.get(from).map_or(0, |q| q.t);
    let quarter = f64_from_i64(b.d * (way - b.ref_p)) / 4.0;
    let (mut best, mut safe, mut stopped) = (0i64, 0i64, false);
    for q in tape.iter().skip(from) {
        if q.t > t_from + ms {
            break;
        }
        best = best.max(b.d * (entry - q.p));
        stopped |= f64_from_i64(b.d * (q.p - entry)) >= quarter;
        if !stopped {
            safe = best;
        }
    }
    let pct = |x: i64| f64_from_i64(x) / f64_from_i64(entry) * 100.0;
    (pct(best), pct(safe), stopped)
}

/// The eight marks and the baselines, in the order of `NAMES`; `None` = no value.
pub const NAMES: [&str; 11] = [
    "pause", "slow", "dear", "dry", "answer", "climax", "own_size", "bound", "way", "since",
    "returned",
];
pub const N_MARKS: usize = NAMES.len();
pub type Marks = [Option<f64>; N_MARKS];

/// The marks at the moment `m`. `prints` is the tape up to T and nothing after it; `own` = the coin's median way of the days before (a share), `bound` = the exchange's bound of the coin (a share).
pub fn marks(
    prints: &[Print],
    b: &Blow,
    (i0, t0): (usize, i64),
    t: i64,
    own: Option<f64>,
    bound: Option<f64>,
) -> Marks {
    let own_side = |q: &Print| q.bm == (b.d < 0);
    let mut ext = b.ref_p;
    let mut last_ext = i0;
    let mut ext_ms: Vec<i64> = Vec::new();
    for (k, q) in prints.iter().enumerate().skip(i0) {
        if b.beyond(q.p, ext) {
            ext = q.p;
            last_ext = k;
            if ext_ms.last() != Some(&q.t) {
                ext_ms.push(q.t);
            }
        }
    }
    let way = b.way(ext);
    let len = t - t0;
    let t_ext = ext_ms.last().copied().unwrap_or(t0);
    let long = len >= 10;
    // the first print at two thirds of the way, and its time
    let third = prints
        .iter()
        .enumerate()
        .skip(i0)
        .find(|(_, q)| b.way(q.p) >= way * 2.0 / 3.0 - 1e-12)
        .map(|(k, q)| (k, q.t));
    let end_of_ext = prints.partition_point(|q| q.t <= t_ext);
    let body = prints.get(i0..end_of_ext).unwrap_or(&[]);
    // `sum` of no f64 is -0.0, and a ratio over it changes its sign
    let side_usd = |v: &[Print]| v.iter().filter(|q| own_side(q)).fold(0.0, |a, q| a + q.usd);
    let total = side_usd(body);
    let pause = (long && ext_ms.len() >= 2).then(|| {
        let mut gaps: Vec<i64> = ext_ms
            .windows(2)
            .filter_map(|w| Some(w.get(1)? - w.first()?))
            .collect();
        gaps.sort_unstable();
        let mid = gaps.len() / 2;
        let median = if gaps.len() % 2 == 1 {
            f64_from_i64(gaps.get(mid).copied().unwrap_or(1))
        } else {
            f64_from_i64(
                gaps.get(mid).copied().unwrap_or(1) + gaps.get(mid - 1).copied().unwrap_or(1),
            ) / 2.0
        };
        f64_from_i64(t - t_ext) / median.max(1.0)
    });
    let slow = third.filter(|_| long).map(|(_, t23)| {
        let whole = way / f64_from_i64((t_ext - t0).max(1));
        let tail = way / 3.0 / f64_from_i64((t_ext - t23).max(1));
        whole / tail
    });
    let dear = third.and_then(|(k, _)| {
        let tail = side_usd(prints.get(k..end_of_ext).unwrap_or(&[]));
        (total > 0.0).then(|| 3.0 * tail / total)
    });
    let dry = long
        .then(|| {
            let d = (len / 10).max(10);
            let recent: f64 = prints
                .iter()
                .skip(i0)
                .rev()
                .take_while(|q| q.t > t - d)
                .filter(|q| own_side(q))
                .map(|q| q.usd)
                .sum();
            let all = side_usd(prints.get(i0..).unwrap_or(&[]));
            (all > 0.0).then(|| 1.0 - (recent / f64_from_i64(d)) / (all / f64_from_i64(len)))
        })
        .flatten();
    let answer = {
        let since = prints.get(last_ext + 1..).unwrap_or(&[]);
        let mine = side_usd(since);
        let other = since
            .iter()
            .filter(|q| !own_side(q))
            .fold(0.0, |a, q| a + q.usd);
        (mine + other > 0.0).then(|| other / mine)
    };
    let climax = {
        // the largest print of the stick's side, the prints of one ms together
        let mut best = (0.0f64, b.ref_p);
        for ms in body.chunk_by(|a, c| a.t == c.t) {
            let usd = side_usd(ms);
            if usd > best.0 {
                let far = ms
                    .iter()
                    .filter(|q| own_side(q))
                    .map(|q| b.d * q.p)
                    .max()
                    .map_or(b.ref_p, |x| b.d * x);
                best = (usd, far);
            }
        }
        (total > 0.0).then(|| {
            if b.way(best.1) >= way * 0.9 - 1e-12 {
                best.0 / total
            } else {
                0.0
            }
        })
    };
    let at_t = prints.last().map_or(ext, |q| q.p);
    [
        pause,
        slow,
        dear,
        dry,
        answer,
        climax,
        own.map(|m| way / m),
        bound.map(|x| way / x),
        Some(way * 100.0),
        Some(f64_from_i64(len)),
        Some(f64_from_i64(b.d * (ext - at_t)) / f64_from_i64(b.d * (ext - b.ref_p)).max(1.0)),
    ]
}
