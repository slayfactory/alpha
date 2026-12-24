//! One row of the event table: the columns, and the prints of one day of one coin they are read from.
//! Times of a column are ms from the row's stamp `S`; `p` is the row before it, whose printing we know at `p.t + KNOWN_MS`.

use super::rows::{Mark, Told};
use alpha::wickentry::tape::CoinTape;

/// We know a row at its stamp + 95 ms.
pub const KNOWN_MS: i64 = 95;
pub const FLIGHT_MS: i64 = 4;
pub const FLIGHT_BESIDE_MS: i64 = 20;
/// Test 2 sends at the stamp + 250 ms.
pub const AFTER_MS: i64 = 250;
const OFFS: [i64; 17] = [
    0, 50, 100, 150, 200, 250, 300, 500, 1_000, 1_250, 3_250, 5_000, 10_000, 10_250, 10_500,
    60_000, 60_250,
];
const EDGES: [i64; 11] = [-1_000, -500, 0, 50, 100, 150, 200, 250, 300, 500, 1_000];
/// A print is not waited for longer than this.
const WAIT_MS: i64 = 60_000;
/// The most a row looks back and on from its stamp.
pub const BACK_MS: i64 = 15_000;
pub const ON_MS: i64 = 130_000;

pub const EMPTY: u16 = 1;
pub const ZERO: u16 = 2;
pub const FORETOLD: u16 = 4;
pub const PRINTED: u16 = 8;
/// The row after is absent or resets the ratio.
pub const NO_NEXT: u16 = 16;

const META: [&str; 22] = [
    "last_move",
    "moved",
    "foretold",
    "moved_next",
    "foretold_next",
    "next_ms",
    "index_move",
    "gap_sent",
    "gap_stamp",
    "mark_off",
    "move1s_sent",
    "move10s_sent",
    "move1s_stamp",
    "move10s_stamp",
    "since_1pct_s",
    "since_5pct_s",
    "blow_sd",
    "blow_pct",
    "in_minute",
    "in_blow5",
    "run",
    "dir",
];
const BOOK: [&str; 8] = [
    "ask_usd",
    "bid_usd",
    "ask005_usd",
    "bid005_usd",
    "after_ask_usd",
    "after_bid_usd",
    "after_ask005_usd",
    "after_bid005_usd",
];

pub fn names() -> Vec<String> {
    let mut n: Vec<String> = META.iter().map(|s| (*s).to_string()).collect();
    for arr in ["a4", "a20"] {
        for c in ["buy_ms", "buy_px", "sell_ms", "sell_px", "buy50", "sell50"] {
            n.push(format!("{arr}_{c}"));
        }
    }
    n.extend(BOOK.iter().map(|s| (*s).to_string()));
    for w in EDGES.windows(2) {
        for c in ["buy_usd", "sell_usd", "buy_max", "sell_max"] {
            n.push(format!("bin{}_{}_{c}", w[0], w[1]));
        }
    }
    for e in EDGES {
        n.push(format!("edge{e}_buy_px"));
        n.push(format!("edge{e}_sell_px"));
    }
    for k in OFFS {
        for c in ["fill_buy_px", "fill_sell_px", "last_buy_px", "last_sell_px"] {
            n.push(format!("at{k}_{c}"));
        }
    }
    for c in ["min1s_px", "max1s_px", "min10s_px", "max10s_px"] {
        n.push(c.to_string());
    }
    n
}

/// The place of a column.
pub fn col(names: &[String], name: &str) -> usize {
    names.iter().position(|x| x == name).unwrap_or(usize::MAX)
}

/// The prints of one day with a pad on both sides; `buy` = the buyer took.
#[derive(Default)]
pub struct Day {
    t: Vec<i64>,
    px: Vec<i64>,
    usd: Vec<f64>,
    buy: Vec<bool>,
}

impl Day {
    /// The day `d` (and its pads); `None` when the day itself has no print. No day after `last` is read.
    pub fn load(tape: &mut CoinTape, d: i64, last: i64) -> Option<Day> {
        let day = super::DAY_MS;
        let (from, till) = (d * day, (d + 1) * day);
        let end = (till + ON_MS).min((last + 1) * day);
        let (sl, usd, bm) = tape.slice_usd_bm(from - BACK_MS, end, from);
        let lo = sl.t.partition_point(|&t| t < from);
        let hi = sl.t.partition_point(|&t| t < till);
        (hi > lo).then(|| Day {
            t: sl.t,
            px: sl.pe8,
            usd,
            buy: bm.iter().map(|&m| !m).collect(),
        })
    }

    fn at(&self, i: usize) -> f64 {
        self.px.get(i).map_or(f64::NAN, |&p| super::f(p) / 1e8)
    }

    /// The first place stamped at or after `t`.
    pub fn from(&self, t: i64) -> usize {
        self.t.partition_point(|&x| x < t)
    }

    /// The last print at or before `t`, of any side.
    pub fn last(&self, t: i64) -> f64 {
        self.from(t + 1)
            .checked_sub(1)
            .map_or(f64::NAN, |i| self.at(i))
    }

    fn last_side(&self, t: i64, buy: bool) -> f64 {
        let end = self.from(t + 1);
        self.buy
            .get(..end)
            .and_then(|s| s.iter().rposition(|&b| b == buy))
            .filter(|&i| self.t.get(i).is_some_and(|&x| x > t - WAIT_MS))
            .map_or(f64::NAN, |i| self.at(i))
    }

    /// The first print of a side stamped at or after `t`: its stamp and price.
    pub fn first(&self, t: i64, buy: bool) -> Option<(i64, f64)> {
        let mut i = self.from(t);
        loop {
            let &x = self.t.get(i)?;
            if x > t + WAIT_MS {
                return None;
            }
            if self.buy.get(i) == Some(&buy) {
                return Some((x, self.at(i)));
            }
            i += 1;
        }
    }

    /// $ bought, $ sold, the biggest buy and sell print of `[a, b)`.
    pub fn sums(&self, a: i64, b: i64) -> [f64; 4] {
        let mut out = [0.0f64; 4];
        for i in self.from(a)..self.from(b) {
            let (Some(&u), Some(&buy)) = (self.usd.get(i), self.buy.get(i)) else {
                continue;
            };
            let s = usize::from(!buy);
            out[s] += u;
            out[2 + s] = out[2 + s].max(u);
        }
        out
    }

    /// The lowest and highest print of `(a, b]`.
    fn range(&self, a: i64, b: i64) -> (f64, f64) {
        let (i, j) = (self.from(a + 1), self.from(b + 1));
        let s = self.px.get(i..j).unwrap_or(&[]);
        let v = |x: Option<&i64>| x.map_or(f64::NAN, |&p| super::f(p) / 1e8);
        (v(s.iter().min()), v(s.iter().max()))
    }

    /// The first move of 1 % against the price a second before, and the first 5 % from that price (`phase.rs`), `toward` the blow's way.
    pub fn blow_marks(&self, t0: i64, toward: f64) -> (Option<i64>, Option<i64>) {
        let mut one: Option<(i64, f64)> = None;
        for i in self.from(t0 - 8_000)..self.from(t0 + 60_001) {
            let Some(&t) = self.t.get(i) else { break };
            let price = self.at(i);
            if one.is_none() {
                let r = self.last(t - 1_000);
                if (price / r - 1.0) * 100.0 * toward >= 1.0 {
                    one = Some((t, r));
                }
            }
            if let Some((x, r)) = one {
                if (price / r - 1.0) * 100.0 * toward >= 5.0 {
                    return (Some(x), Some(t));
                }
            }
        }
        (one.map(|x| x.0), None)
    }
}

/// One blow of the list, with the two moments read from the tape.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub sd: f64,
    pub t0: i64,
    pub pct: f64,
    pub one: Option<i64>,
    pub five: Option<i64>,
}

/// The rows around the one a record is made of.
pub struct Around {
    pub before: Option<Mark>,
    pub p: Mark,
    pub x: Mark,
    pub told: Told,
    pub next: Option<(Mark, Told)>,
}

fn pct(a: f64, b: f64) -> f64 {
    (a / b - 1.0) * 100.0
}

/// The record of one row, every time shifted by `shift` (the empty clock); the book columns are NaN until `book` fills them.
pub fn record(
    day: &Day,
    a: &Around,
    blows: &[Blow],
    dir: f64,
    shift: i64,
    n_cols: usize,
) -> Vec<f32> {
    let s = a.x.t + shift;
    let sent = a.p.t + shift + KNOWN_MS;
    let next = a.next.filter(|(_, t)| !t.reset);
    let minute = blows.iter().filter(|b| (b.t0..=b.t0 + 60_000).contains(&s));
    let five = blows
        .iter()
        .find(|b| b.pct >= 5.0 && b.five.is_some_and(|f| (f..=f + 60_000).contains(&s)));
    let since = |pick: fn(&Blow) -> Option<i64>| {
        blows
            .iter()
            .filter_map(pick)
            .filter(|&t| t <= s && s - t <= 120_000)
            .max()
            .map_or(f64::NAN, |t| super::f(s - t) / 1e3)
    };
    let blow = five.or_else(|| minute.clone().next());
    let (sent_px, stamp_px) = (day.last(sent), day.last(s));
    let mut v: Vec<f64> = Vec::with_capacity(n_cols);
    v.extend([
        a.before.map_or(f64::NAN, |b| pct(a.p.mark, b.mark)),
        a.told.moved,
        a.told.foretold,
        next.map_or(f64::NAN, |n| n.1.moved),
        next.map_or(f64::NAN, |n| n.1.foretold),
        next.map_or(f64::NAN, |n| super::f(n.0.t - a.x.t)),
        pct(a.x.index, a.p.index),
        pct(sent_px, a.p.index),
        pct(stamp_px, a.x.index),
        pct(a.x.mark, a.x.index),
        pct(sent_px, day.last(sent - 1_000)),
        pct(sent_px, day.last(sent - 10_000)),
        pct(stamp_px, day.last(s - 1_000)),
        pct(stamp_px, day.last(s - 10_000)),
        since(|b| b.one),
        since(|b| b.five),
        blow.map_or(f64::NAN, |b| b.sd),
        blow.map_or(f64::NAN, |b| b.pct),
        f64::from(u8::from(minute.count() > 0)),
        f64::from(u8::from(five.is_some())),
        f64::from(a.told.run),
        dir,
    ]);
    for flight in [FLIGHT_MS, FLIGHT_BESIDE_MS] {
        let arrive = sent + flight;
        for buy in [true, false] {
            let hit = day.first(arrive, buy);
            v.push(hit.map_or(f64::NAN, |h| super::f(h.0 - s)));
            v.push(hit.map_or(f64::NAN, |h| h.1));
        }
        let q = day.sums(arrive, arrive + 50);
        v.extend([q[0], q[1]]);
    }
    v.extend([f64::NAN; BOOK.len()]);
    for w in EDGES.windows(2) {
        v.extend(day.sums(s + w[0], s + w[1]));
    }
    for e in EDGES {
        v.push(day.last_side(s + e, true));
        v.push(day.last_side(s + e, false));
    }
    for k in OFFS {
        for buy in [true, false] {
            v.push(day.first(s + k + FLIGHT_MS, buy).map_or(f64::NAN, |h| h.1));
        }
        v.push(day.last_side(s + k, true));
        v.push(day.last_side(s + k, false));
    }
    for on in [1_000, 10_000] {
        let (lo, hi) = day.range(s + AFTER_MS, s + AFTER_MS + on);
        v.extend([lo, hi]);
    }
    #[allow(clippy::cast_possible_truncation)]
    let out = v.into_iter().map(|x| x as f32).collect();
    out
}
