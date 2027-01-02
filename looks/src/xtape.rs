//! TK-1129: what the study readers of the entry (`xent`, `xstop`) share - the tape of a coin's day, version 4's blow and
//! classes, its exits (one exit model for every arm) and the walk over a coin's days.

use std::path::{Path, PathBuf};

use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::macd::{bar_end, bar_of, MacdState};
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Exit, Lot, Stream, Table};
use anyhow::{Context, Result};

pub const DAY_MS: i64 = 86_400_000;
pub const MAKER: f64 = 0.000_14;
pub const TAKER: f64 = 0.000_35;
pub const E8: f64 = 1e8;
pub const GRIDS: [(u32, i64); 4] = [(0, 125), (250, 187), (500, 0), (750, 62)];
const BAR: i64 = 250;
const WARM_MS: i64 = 40 * 104 * BAR;
const HOLD_MS: i64 = 600_000;
const QUIET_MS: i64 = 60_000;

/// The prints of a span: ms, price x 1e8, $, the buyer is the maker (the taker sold).
#[derive(Default)]
pub struct Tape {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    pub v: Vec<f64>,
    pub bm: Vec<bool>,
}

impl Tape {
    pub fn extend(&mut self, d: &Day, from: usize, to: usize) {
        self.t.extend(d.t.iter().take(to).skip(from));
        self.p.extend(d.p.iter().take(to).skip(from));
        self.v.extend(d.v.iter().take(to).skip(from));
        self.bm.extend(d.bm.iter().take(to).skip(from));
    }

    pub fn ms(&self, i: usize) -> i64 {
        self.t.get(i).copied().unwrap_or(i64::MAX)
    }

    pub fn e8(&self, i: usize) -> i64 {
        self.p.get(i).copied().unwrap_or(0)
    }

    pub fn usd(&self, i: usize) -> f64 {
        self.v.get(i).copied().unwrap_or(0.0)
    }

    pub fn maker(&self, i: usize) -> bool {
        self.bm.get(i).copied().unwrap_or(false)
    }

    /// The first print at or after `ms`.
    pub fn at(&self, ms: i64) -> usize {
        self.t.partition_point(|&x| x < ms)
    }

    pub fn px(&self, i: usize) -> f64 {
        f64_from_i64(self.e8(i))
    }

    /// A market order of `usd` from print `from`: the next prints whose taker took our side (`sold` = the taker sold) until the
    /// $ are there, one second at most. (ms of the first, mean price, $ got.) Without such a print in a minute: the last print.
    pub fn market(&self, from: usize, sold: bool, usd: f64) -> (i64, f64, f64, usize) {
        let mut i = from;
        let (mut got, mut coins, mut first) = (0.0, 0.0, None);
        while i < self.t.len() {
            if self.maker(i) == sold {
                let (t0, _) = *first.get_or_insert((self.ms(i), i));
                if self.ms(i) >= t0 + 1_000 {
                    break;
                }
                let take = self.usd(i).min(usd - got);
                got += take;
                coins += take / self.px(i);
                if got >= usd - 1e-9 {
                    break;
                }
            }
            if first.is_none() && self.ms(i) > self.ms(from.min(self.t.len() - 1)) + 60_000 {
                break;
            }
            i += 1;
        }
        match first {
            Some((t, at)) if coins > 0.0 => (t, got / coins, got, at),
            _ => {
                let last = from.min(self.t.len() - 1);
                (self.ms(last), self.px(last), 0.0, last)
            }
        }
    }
}

/// An entry as filled.
#[derive(Clone)]
pub struct Entry {
    pub sd: i8,
    /// when the order was sent, arrived and filled
    pub send: i64,
    pub arrive: i64,
    pub fill: i64,
    /// the first print that may fire the stop
    pub from: usize,
    pub p_in: f64,
    /// the order, $
    pub size: f64,
    /// the stop's distance, a share
    pub s: f64,
    pub still: bool,
    pub fee_in: f64,
}

/// The price step of the day x 1e8 and the exit's flight, ms.
#[derive(Clone, Copy)]
pub struct Ground {
    pub step: i64,
    pub x: i64,
}

/// The exit's MACD; the order's life reads the same rule with `LIFE_MACD`.
pub const EXIT_MACD: (u32, u32, u32) = (12, 104, 42);

/// The colour exit's decision: the end of the first bar whose histogram is lower than the one before, which was in our favour,
/// after the histogram first crossed into our favour on the fill's bar or later.
pub fn colour(tape: &Tape, fill: i64, sd: f64, off: i64, m: (u32, u32, u32)) -> i64 {
    let k = tape.at(fill - WARM_MS);
    let end = fill + HOLD_MS;
    let mut i = k;
    let mut b = bar_of(tape.ms(k.min(tape.t.len() - 1)), off, BAR);
    let fill_bar = bar_of(fill, off, BAR);
    let mut close = tape.px(k.min(tape.t.len() - 1));
    let mut macd = MacdState::new(m.0, m.1, m.2);
    let (mut prev, mut crossed) = (0.0, false);
    while bar_end(b, off, BAR) <= end {
        let be = bar_end(b, off, BAR);
        while i < tape.t.len() && tape.ms(i) < be {
            close = tape.px(i);
            i += 1;
        }
        let h = macd.push(close) * sd;
        if b >= fill_bar {
            if crossed && h < prev && prev > 0.0 {
                return be;
            }
            if !crossed && prev <= 0.0 && h > 0.0 {
                crossed = true;
            }
        }
        prev = h;
        b += 1;
    }
    end
}

/// The lot sold by version 4's exits with the exit's flight `g.x`.
pub fn exits(tape: &Tape, e: &Entry, g: Ground, coin: &str, grid: u32, decide: i64) -> Lot {
    let sd = f64::from(e.sd);
    let level = e.p_in * (1.0 - sd * e.s);
    let step = f64_from_i64(g.step);
    // a long sells into takers who sell
    let sold = e.sd > 0;
    let mut stop = None;
    let mut i = e.from;
    while i < tape.t.len() && tape.ms(i) <= decide {
        if sd * (tape.px(i) - level) <= level * 1e-12 {
            stop = Some(tape.ms(i));
            break;
        }
        i += 1;
    }
    // a share of the lot's $, fees in, for a sale at `price` with `fee`
    let net =
        |price: f64, fee: f64| sd * (price - e.p_in) / e.p_in - e.fee_in - fee * price / e.p_in;
    let coins = e.size / (e.p_in / E8);
    let (limit, market) = match stop {
        None => {
            let (t, price, _, _) = tape.market(tape.at(decide + g.x), sold, e.size);
            let out = Exit {
                t,
                net: net(price, TAKER),
            };
            (out, out)
        }
        Some(at) => {
            let fired = at.max(e.fill + g.x);
            let (t, price, _, _) = tape.market(tape.at(fired + g.x), sold, e.size);
            let now = Exit {
                t,
                net: net(price, TAKER),
            };
            if sd * (price - sd * 2.0 * step - level) >= 0.0 {
                (now, now)
            } else {
                // the limit at the level for 100 ms, filled by the other side's takers a whole step past it
                let (mut j, mut got, mut last) = (tape.at(fired + g.x), 0.0, fired + g.x);
                while j < tape.t.len() && tape.ms(j) < fired + g.x + 100 && got < coins {
                    if tape.maker(j) != sold && sd * (tape.px(j) - level) >= step - 1e-6 {
                        got += tape.usd(j) / (tape.px(j) / E8);
                        last = tape.ms(j);
                    }
                    j += 1;
                }
                let share = (got / coins).min(1.0);
                let (mut when, mut rest) = (last, 0.0);
                if share < 1.0 {
                    let (t, price, _, _) = tape.market(
                        tape.at(fired + g.x + 100 + g.x),
                        sold,
                        e.size * (1.0 - share),
                    );
                    when = t;
                    rest = net(price, TAKER);
                }
                (
                    Exit {
                        t: when,
                        net: share * net(level, MAKER) + (1.0 - share) * rest,
                    },
                    now,
                )
            }
        }
    };
    // the take: a third at 2.5 %, list lots only
    let (mut price, mut share, mut quals) = (e.p_in, 0.0, Vec::new());
    if !e.still {
        let want = e.p_in * (1.0 + sd * 0.025);
        price = if e.sd > 0 {
            (want / step).ceil() * step
        } else {
            (want / step).floor() * step
        };
        share = 1.0 / 3.0;
        let mut left = 4.0 * 500.0 * share / (e.p_in / E8);
        let mut j = tape.at(e.fill + 2 * g.x);
        while j < tape.t.len() && tape.ms(j) < limit.t && left > 0.0 {
            if tape.maker(j) != sold && sd * (tape.px(j) - price) >= step - 1e-6 {
                let c = tape.usd(j) / (tape.px(j) / E8);
                let c = c.min(left);
                left -= c;
                quals.push((tape.ms(j), c));
            }
            j += 1;
        }
    }
    // `Lot::pieces` charges the take a maker's entry: an entry at market pays the difference in the take's price
    let price = price - sd * (e.fee_in - MAKER) * e.p_in;
    Lot {
        stream: Stream::V4,
        grid,
        coin: coin.to_owned(),
        sd: e.sd,
        send: e.send,
        arrive: e.arrive,
        fill: e.fill,
        line: e.still,
        size: e.size,
        p_in: e.p_in / E8,
        price: price / E8,
        share,
        limit,
        market,
        quals,
        walk: None,
        book: true,
    }
}

/// A move of the counted size.
#[derive(Clone, Copy)]
pub struct Blow {
    pub sd: i8,
    /// the print that makes it and the reference print
    pub i: usize,
    pub j: usize,
}

/// The moves of `pct` % against the print at or before one second earlier, one a side a minute; prints `from..to`.
pub fn blows(
    tape: &Tape,
    from: usize,
    to: usize,
    pct: i64,
    last: &mut [Option<i64>; 2],
) -> Vec<Blow> {
    let mut out = Vec::new();
    let mut j = 0;
    for i in from..to {
        let t = tape.ms(i);
        while j < tape.t.len() && tape.ms(j) <= t - 1_000 {
            j += 1;
        }
        let Some(r) = j.checked_sub(1) else { continue };
        let (p, rp) = (tape.e8(i), tape.e8(r));
        let hits = [
            (1_i8, p * 100 <= rp * (100 - pct)),
            (-1_i8, p * 100 >= rp * (100 + pct)),
        ];
        for (quiet, (sd, hit)) in last.iter_mut().zip(hits) {
            if hit && quiet.is_none_or(|x| t - x > QUIET_MS) {
                *quiet = Some(t);
                out.push(Blow { sd, i, j: r });
            }
        }
    }
    out
}

/// The furthest price of the prints `a..=b` against the side.
pub fn extreme(tape: &Tape, a: usize, b: usize, sd: i8) -> i64 {
    let end = b.max(a).min(tape.p.len().saturating_sub(1));
    let span = tape.p.get(a..=end).unwrap_or_default();
    let x = if sd > 0 {
        span.iter().min()
    } else {
        span.iter().max()
    };
    x.copied().unwrap_or(tape.e8(a))
}

/// (listed, still): the list by the day's price step, the still line by the 240 complete minutes before the stick's minute.
pub fn class(tape: &Tape, t: i64, price: f64, step: i64, sd: i8) -> (bool, bool) {
    let listed = step > 0 && f64_from_i64(step) / price < 0.000_1;
    if listed || sd < 0 {
        return (listed, false);
    }
    let minute = t.div_euclid(60_000) * 60_000;
    let (a, b) = (tape.at(minute - 240 * 60_000), tape.at(minute));
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    for k in a..b {
        // the last print of its minute
        if k + 1 >= b || tape.ms(k + 1).div_euclid(60_000) != tape.ms(k).div_euclid(60_000) {
            lo = lo.min(tape.e8(k));
            hi = hi.max(tape.e8(k));
        }
    }
    let still = lo <= hi && (hi - lo) * 10 < lo;
    (listed, still)
}

/// The $ of the takers who meet us at our price or past it within a second of the fill.
pub fn matching(tape: &Tape, fill: i64, sold: bool, our: f64, sd: f64) -> f64 {
    let (a, b) = (tape.at(fill), tape.at(fill + 1_000));
    (a..b)
        .filter(|&k| tape.maker(k) == sold && sd * (tape.px(k) - our) <= 0.0)
        .map(|k| tape.usd(k))
        .sum()
}

/// A lot's $ at the size it was sent with, fees in.
pub fn dollars(l: &Lot) -> f64 {
    l.pieces(l.size.min(500.0), false)
        .iter()
        .map(|x| x.pnl)
        .sum()
}

pub fn save(t: &Table, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(t.file_name());
    std::fs::write(&path, zstd::encode_all(t.text().as_bytes(), 3)?)
        .with_context(|| path.display().to_string())
}

/// A coin's days `span.0..=span.1`, one call a day that has prints: the day, its tape (5 h of the day before, 20 min of the
/// next), the prints of the day itself in it and the price step (the day before's, else the day's own).
pub fn walk(
    roots: &[PathBuf],
    coin: &str,
    span: (i64, i64),
    mut f: impl FnMut(i64, &Tape, (usize, usize), i64),
) {
    let read = |d: i64| -> Option<Day> {
        if !(span.0 - 1..=span.1).contains(&d) {
            return None;
        }
        let name = format!("{coin}-{}.tk", date_of_day(d));
        roots
            .iter()
            .find_map(|r| read_day_file(&r.join(coin).join(&name), d))
    };
    let mut cur = read(span.0 - 1);
    let mut step_before = cur.as_ref().map_or(0, |d| grid_step(&d.p));
    let mut prev = std::mem::replace(&mut cur, read(span.0));
    for d in span.0..=span.1 {
        let next = read(d + 1);
        let mut own_step = 0;
        if let Some(today) = &cur {
            own_step = grid_step(&today.p);
            let step = if step_before > 0 {
                step_before
            } else {
                own_step
            };
            let mut tape = Tape::default();
            if let Some(p) = &prev {
                let a = p.t.partition_point(|&x| x < d * DAY_MS - 18_000_000);
                tape.extend(p, a, p.t.len());
            }
            let from = tape.t.len();
            tape.extend(today, 0, today.t.len());
            let to = tape.t.len();
            if let Some(n) = &next {
                let b = n.t.partition_point(|&x| x < (d + 1) * DAY_MS + 1_200_000);
                tape.extend(n, 0, b);
            }
            if to > from {
                f(d, &tape, (from, to), step);
            }
        }
        step_before = own_step.max(0);
        prev = cur.take();
        cur = next;
    }
}
