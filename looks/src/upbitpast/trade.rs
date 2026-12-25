//! The page's rules on one pair's prints: our price, the way out, «pinned». The critic's (`upbit-critic/bars.rs`), in integers.

use crate::upbit::measure::{left_at, Tape as View, PATH_MS, SEC};
use alpha::wickwalk::num::f64_from_i64;

/// how long after the start our own side's first print is waited for
pub const WAIT_MS: i64 = 10 * 60 * SEC;
/// an order that left after a bar was crossed reaches the market this long after
pub const LAG_MS: i64 = 100;
/// fees of both ways, % of the lot
pub const FEES_PCT: f64 = 0.10;

/// The prints of one cut, in time order.
#[derive(Default)]
pub struct Tape {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    pub usd: Vec<f64>,
    /// the buyer was the maker: a sell
    pub bm: Vec<bool>,
    /// dollars and the price step of the 24 h before the stamp
    pub usd24: f64,
    pub step: f64,
}

impl Tape {
    pub fn push(&mut self, t: i64, p: i64, usd: f64, bm: bool) {
        self.t.push(t);
        self.p.push(p);
        self.usd.push(usd);
        self.bm.push(bm);
    }

    pub fn view(&self) -> View<'_> {
        View {
            t: &self.t,
            p: &self.p,
        }
    }

    /// The index of the first print at or after `at`.
    pub fn from(&self, at: i64) -> usize {
        self.t.partition_point(|&x| x < at)
    }

    fn print(&self, k: usize) -> Option<(i64, i64, bool)> {
        Some((*self.t.get(k)?, *self.p.get(k)?, *self.bm.get(k)?))
    }
}

/// How a trade ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Far,
    Near,
    Neither,
}

/// Our price after a start.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// index of the print whose price we take
    pub k: usize,
    pub t: i64,
    pub p: i64,
    /// ms from the start to our side's first print
    pub wait: i64,
}

/// Our side's first taker print at or after `start` (`sign` +1: a buyer's), then — unless `first` — the worst price a taker of our
/// side paid within 1 s of it, the earliest such print.
pub fn entry(tape: &Tape, start: i64, sign: i64, first: bool) -> Option<Entry> {
    let ours = sign < 0;
    let mut k = tape.from(start);
    while tape.print(k)?.2 != ours {
        k += 1;
    }
    let (t0, p0, _) = tape.print(k)?;
    if t0 - start > WAIT_MS || p0 <= 0 {
        return None;
    }
    let mut got = (k, t0, p0);
    if !first {
        let mut j = k;
        while let Some((t, p, bm)) = tape.print(j) {
            if t > t0 + SEC {
                break;
            }
            if bm == ours && sign * (p - got.2) > 0 {
                got = (j, t, p);
            }
            j += 1;
        }
    }
    Some(Entry {
        k: got.0,
        t: got.1,
        p: got.2,
        wait: t0 - start,
    })
}

/// The distances of a trade in per mille of our price; `far` `None`: no target.
#[derive(Clone, Copy)]
pub struct Bars {
    pub far: Option<i64>,
    pub near: i64,
}

pub const WORD: Bars = Bars {
    far: Some(100),
    near: 50,
};

#[derive(Clone, Copy, Debug)]
pub struct Trade {
    pub end: End,
    /// % after fees
    pub net: f64,
    /// ms from the entry to the end
    pub ms: i64,
}

fn pct(sign: i64, p: i64, p0: i64) -> f64 {
    f64_from_i64(sign * (p - p0)) / f64_from_i64(p0) * 100.0
}

/// The way out of a trade entered at `e`: the target at its own price once a print stands there; the stop at the first print of the
/// other side `LAG_MS` after the bar was crossed, at that print's price; neither within 60 min: the last price then.
pub fn trade(tape: &Tape, e: Entry, sign: i64, bars: Bars) -> Trade {
    let end = e.t + PATH_MS;
    let mut last = e.p;
    let mut k = e.k + 1;
    while let Some((t, p, _)) = tape.print(k) {
        if t > end {
            break;
        }
        let way = sign * (p - e.p) * 1000;
        if let Some(far) = bars.far.filter(|&far| way >= e.p * far) {
            return Trade {
                end: End::Far,
                net: f64_from_i64(far) / 10.0 - FEES_PCT,
                ms: t - e.t,
            };
        }
        if way <= -e.p * bars.near {
            // our way out is the other side's taker print
            let mut j = tape.from(t + LAG_MS);
            let mut out = p;
            while let Some((_, q, bm)) = tape.print(j) {
                if bm == (sign > 0) {
                    out = q;
                    break;
                }
                j += 1;
            }
            return Trade {
                end: End::Near,
                net: pct(sign, out, e.p) - FEES_PCT,
                ms: t - e.t,
            };
        }
        last = p;
        k += 1;
    }
    Trade {
        end: End::Neither,
        net: pct(sign, last, e.p) - FEES_PCT,
        ms: PATH_MS,
    }
}

/// (the way at 1, 5, 30, 60 min, the furthest for, the furthest against), %.
pub type Ways = ([f64; 4], f64, f64);

/// The way at 1, 5, 30, 60 min and the furthest for and against within 60 min from our entry, %.
pub fn ways(tape: &Tape, e: Entry, sign: i64) -> Option<Ways> {
    let l = left_at(&tape.view(), e.t, e.p, sign)?;
    Some((l.at, l.for_pct, l.against_pct))
}

/// The first second from `h`.
#[derive(Clone, Copy, Debug)]
pub struct First {
    /// %, to the furthest print from the last price before `h`
    pub jump: f64,
    /// the same upwards only
    pub high: f64,
    pub prints: usize,
    /// given back at `h + 1 s` from that high, % of the price before `h`
    pub back: f64,
    /// dollars of the second
    pub usd: f64,
}

pub fn first_second(tape: &Tape, h: i64) -> Option<First> {
    let a = tape.from(h);
    let b = tape.t.partition_point(|&x| x <= h + SEC);
    let p0 = *tape.p.get(a.checked_sub(1)?)?;
    let span = tape.p.get(a..b)?;
    let max = span.iter().copied().max()?;
    let far = span.iter().copied().max_by_key(|p| (p - p0).abs())?;
    let last = *span.last()?;
    if p0 <= 0 {
        return None;
    }
    Some(First {
        jump: pct(1, far, p0),
        high: pct(1, max, p0),
        prints: span.len(),
        back: pct(1, max, p0) - pct(1, last, p0),
        usd: tape.usd.get(a..b)?.iter().sum(),
    })
}

/// «Pinned»: at `h + 1 s` at most 0.25 % given back from the high of the first second.
pub fn pinned(f: First) -> bool {
    f.back <= 0.25 + 1e-9
}

/// The price at `start` stands at the exchange's price limit: our side's first print waited over 250 ms and the worst price of the
/// second after it is 2.5 % and more over the last print at `start`.
pub fn at_limit(tape: &Tape, start: i64, sign: i64) -> Option<bool> {
    let e = entry(tape, start, sign, false)?;
    let (_, seen) = tape.view().last_at(start).filter(|&(_, p)| p > 0)?;
    Some(e.wait > 250 && sign * (e.p - seen) * 1000 >= seen * 25)
}

/// The largest 1 s rise within `[from, from + span)`: (%, index of the first print after one second before it, the price then).
pub fn best_rise(tape: &Tape, from: i64, span: i64) -> Option<(f64, usize, i64)> {
    let mut best: Option<(f64, usize, i64)> = None;
    let mut back = 0_usize;
    let mut k = tape.from(from);
    while let Some((t, p, _)) = tape.print(k) {
        if t >= from + span {
            break;
        }
        while tape.t.get(back).is_some_and(|&x| x <= t - SEC) {
            back += 1;
        }
        if let Some(&p0) = back.checked_sub(1).and_then(|i| tape.p.get(i)) {
            let rise = if p0 > 0 { pct(1, p, p0) } else { 0.0 };
            if best.is_none_or(|b| rise > b.0) {
                best = Some((rise, back, p0));
            }
        }
        k += 1;
    }
    best
}

/// The start of the largest 1 s rise, when it is at least `min_pct` %: the first print 1 % over the price of one second before the
/// furthest one. The placebo's stand-in for `h`.
pub fn largest_rise(tape: &Tape, from: i64, span: i64, min_pct: f64) -> Option<i64> {
    let (_, first, p0) = best_rise(tape, from, span).filter(|b| b.0 >= min_pct)?;
    let i = tape
        .p
        .get(first..)?
        .iter()
        .position(|&p| (p - p0) * 100 >= p0)?;
    tape.t.get(first + i).copied()
}
