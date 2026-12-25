//! The pierced order (`usdc-pair-trade-draft.md`): the critic's order machine (`usdc-trade-critic/fills.rs`) ported as it is, to find the moments the deep price went through our
//! standing order by over 0.1 % and no USDC print came beyond our price within 1 s. A post-only order at D from the fair price, moved when the fair has gone D / 5, the move 4 ms late.
//! Blind: no exit, no $ of a lot, no price after a fill.

use super::engine::Print;
use super::feed::{deep_path, price, thin_day, thin_path, Deep};
use super::{Contract, DAY_FIRST};
use anyhow::Result;
use std::collections::VecDeque;
use std::path::Path;

pub const DAY_MS: i64 = 86_400_000;
/// The open half of the mark study's cut: blocks of three days of the 79.
const OPEN: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
/// 15 December 2026 11:15 UTC: no new position in PNUTUSDC after the exchange's notice.
const BAN: i64 = (DAY_FIRST + 75) * DAY_MS + 40_500_000;
const LAG: i64 = 4;
/// The two thresholds of the count: 1 % (the one the word is about) and 0.5 %.
pub const D: [f64; 2] = [0.01, 0.005];

/// The deep price went through a standing order by over 0.1 %.
#[derive(Clone, Copy, Debug)]
pub struct Cross {
    pub t: i64,
    /// the first millisecond the fair stood beyond the order's price
    pub pass: i64,
    /// when the next move already on its way at `pass` reaches the exchange
    pub arrives: i64,
    pub buy: bool,
    pub px: f64,
    /// how far the fair stood past the price, as a share (negative)
    pub depth: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Fill {
    /// the millisecond of the print that filled
    pub t: i64,
    pub buy: bool,
    pub px: f64,
    /// ms since the last USDT print
    pub deep_age: i64,
    /// $ printed beyond the price in that millisecond by that taker
    pub usd: f64,
    /// the USDT price now against 8 ms before, our way positive
    pub a8: f64,
    /// the fair at the fill
    pub fair: f64,
}

#[derive(Default)]
pub struct Found {
    pub crosses: Vec<Cross>,
    pub fills: Vec<Fill>,
}

#[derive(Clone, Copy, Default)]
struct Side {
    px: f64,
    live: i64,
    /// refused as crossing: waits for a print that does not cross
    wait: bool,
    /// (`pass`, `arrives`) once the fair has passed the price
    passed: Option<(i64, i64)>,
    through: bool,
    refused: bool,
}

struct Orders {
    d: f64,
    sent: Option<f64>,
    queue: VecDeque<(i64, f64)>,
    on: bool,
    sides: [Side; 2],
    lock: Option<(usize, f64)>,
    found: Found,
}

fn sign(w: usize) -> f64 {
    if w == 0 {
        1.0
    } else {
        -1.0
    }
}

fn beyond(w: usize, p: f64, px: f64) -> bool {
    if w == 0 {
        p < px * (1.0 - 1e-9)
    } else {
        p > px * (1.0 + 1e-9)
    }
}

impl Orders {
    fn new(d: f64) -> Orders {
        Orders {
            d,
            sent: None,
            queue: VecDeque::new(),
            on: false,
            sides: [Side::default(); 2],
            lock: None,
            found: Found::default(),
        }
    }

    /// The moves that have reached the exchange by `t`.
    fn advance(&mut self, t: i64, last: Option<f64>) {
        while let Some(&(e, fair)) = self.queue.front().filter(|x| x.0 <= t) {
            self.queue.pop_front();
            self.on = true;
            for (w, side) in self.sides.iter_mut().enumerate() {
                let px = fair * (1.0 - sign(w) * self.d);
                *side = Side {
                    px,
                    live: e,
                    wait: last.is_some_and(|l| beyond(w, l, px)),
                    ..Side::default()
                };
            }
        }
    }

    fn unlock(&mut self, t: i64) {
        self.lock = None;
        for side in &mut self.sides {
            side.live = t + LAG;
            side.wait = false;
        }
    }

    /// A USDT print at `t`, the fair at it `fair`; `last_of_ms`: the last print of its millisecond.
    fn deep(&mut self, t: i64, fair: f64, last: Option<f64>, last_of_ms: bool) {
        self.advance(t, last);
        if self.on && self.lock.is_none() {
            let arrives = self.queue.front().map_or(t + LAG, |x| x.0);
            for (w, side) in self.sides.iter_mut().enumerate() {
                if side.wait || side.live > t {
                    continue;
                }
                let e = sign(w) * (fair / side.px - 1.0);
                if e < 0.0 && side.passed.is_none() {
                    side.passed = Some((t, arrives));
                }
                if e < -0.001 && !side.through {
                    side.through = true;
                    let (pass, arrives) = side.passed.unwrap_or((t, arrives));
                    self.found.crosses.push(Cross {
                        t,
                        pass,
                        arrives,
                        buy: w == 0,
                        px: side.px,
                        depth: e,
                    });
                }
            }
        }
        if let Some((w, p)) = self.lock {
            let back = last.is_some_and(|l| sign(w) * (l / fair - 1.0) > -self.d / 3.0);
            if back || sign(w) * (fair / p - 1.0) < -self.d {
                self.unlock(t);
            }
        }
        let step = self.d / 5.0;
        if last_of_ms && self.sent.is_none_or(|x| (fair / x - 1.0).abs() >= step) {
            self.sent = Some(fair);
            self.queue.push_back((t + LAG, fair));
        }
    }

    /// A USDC print; `rest` are the prints from it on.
    fn thin(
        &mut self,
        x: Print,
        fair: f64,
        last: Option<f64>,
        rest: &[Print],
        a8: f64,
        deep_age: i64,
    ) {
        self.advance(x.t, last);
        if !self.on {
            return;
        }
        if let Some((w, p)) = self.lock {
            let back = sign(w) * (x.p / fair - 1.0) > -self.d / 3.0;
            if back || sign(w) * (fair / p - 1.0) < -self.d {
                self.unlock(x.t);
            }
            return;
        }
        for (w, side) in self.sides.iter_mut().enumerate() {
            let b = beyond(w, x.p, side.px);
            if side.wait && !b {
                side.wait = false;
                side.live = x.t + LAG;
                continue;
            }
            if !b || side.live > x.t || (side.wait && side.refused) {
                continue;
            }
            if side.wait {
                side.refused = true;
                continue;
            }
            let usd = rest
                .iter()
                .take_while(|y| y.t == x.t && y.maker == x.maker)
                .filter(|y| beyond(w, y.p, side.px))
                .map(|y| y.usd)
                .sum();
            self.found.fills.push(Fill {
                t: x.t,
                buy: w == 0,
                px: side.px,
                deep_age,
                usd,
                a8: sign(w) * a8,
                fair,
            });
            self.lock = Some((w, side.px));
            break;
        }
    }
}

/// The critic's running median of the per-second ratios of the last 300 seconds.
#[derive(Default)]
struct Median {
    window: VecDeque<(i64, f64)>,
    sorted: Vec<f64>,
    cur: Option<(i64, f64)>,
    sec: i64,
    med: Option<f64>,
}

impl Median {
    fn tick(&mut self, sec: i64) {
        if sec == self.sec {
            return;
        }
        if let Some((s, v)) = self.cur.filter(|c| c.0 < sec) {
            self.window.push_back((s, v));
            let i = self.sorted.partition_point(|x| *x < v);
            self.sorted.insert(i, v);
            self.cur = None;
        }
        while let Some(&(_, v)) = self.window.front().filter(|x| x.0 < sec - 300) {
            self.window.pop_front();
            let i = self.sorted.partition_point(|x| *x < v);
            if i < self.sorted.len() {
                self.sorted.remove(i);
            }
        }
        self.sec = sec;
        let n = self.sorted.len();
        let mid = self.sorted.get(n / 2).copied();
        self.med = if n % 2 == 1 {
            mid
        } else {
            let below = (n / 2).checked_sub(1).and_then(|i| self.sorted.get(i));
            mid.zip(below).map(|(a, &b)| (b + a) / 2.0)
        };
    }
}

/// One coin-day of both contracts through the order machines of the two thresholds.
fn day(thin: &[Print], dp: &[(i64, f64)]) -> [Found; 2] {
    let mut median = Median::default();
    let mut st = D.map(Orders::new);
    let (mut i, mut last) = (0usize, None::<f64>);
    for k in 0..=thin.len() {
        let tk = thin.get(k).map_or(i64::MAX, |x| x.t);
        while let Some(&(t, u)) = dp.get(i).filter(|x| x.0 <= tk) {
            median.tick(t.div_euclid(1000));
            if let Some(r) = median.med {
                let last_of_ms = dp.get(i + 1).is_none_or(|x| x.0 != t);
                for s in &mut st {
                    s.deep(t, u * r, last, last_of_ms);
                }
            }
            i += 1;
        }
        let Some(&x) = thin.get(k) else { break };
        median.tick(x.t.div_euclid(1000));
        let Some(&(ut, u)) = i.checked_sub(1).and_then(|j| dp.get(j)) else {
            last = Some(x.p);
            continue;
        };
        if let Some(r) = median.med {
            // the USDT price 8 ms before the print (the day's first one if it is younger than that)
            let mut j = i - 1;
            while j > 0 && dp.get(j).is_some_and(|d| d.0 > x.t - 8) {
                j -= 1;
            }
            let a8 = dp.get(j).map_or(0.0, |d| u / d.1 - 1.0);
            let rest = thin.get(k..).unwrap_or(&[]);
            for s in &mut st {
                s.thin(x, u * r, last, rest, a8, x.t - ut);
            }
        }
        median.cur = Some((x.t.div_euclid(1000), x.p / u));
        last = Some(x.p);
    }
    st.map(|s| s.found)
}

/// Every cross and fill of one coin on the open half, the ban and the listing week left out.
pub fn coin(tape: &Path, store: &Path, c: &Contract) -> Result<[Found; 2]> {
    let mut all: [Found; 2] = Default::default();
    let mut deep = Deep::default();
    let ban = if c.usdc == "PNUTUSDC" { BAN } else { i64::MAX };
    for d in OPEN
        .iter()
        .flat_map(|b| (3 * b - 2)..=(3 * b))
        .filter(|&d| d <= 79)
    {
        let date = DAY_FIRST + d - 1;
        if date * DAY_MS < c.onboard_ms + 7 * DAY_MS {
            continue;
        }
        let zip = thin_path(tape, &c.usdc, date);
        if !zip.exists() || !deep.read(&deep_path(store, &c.usdt, date), date) {
            continue;
        }
        let dp: Vec<(i64, f64)> = deep
            .day
            .t
            .iter()
            .zip(&deep.day.p)
            .map(|(&t, &p)| (t, price(p)))
            .collect();
        for (sum, mut got) in all.iter_mut().zip(day(&thin_day(&zip)?, &dp)) {
            got.crosses.retain(|x| x.t < ban);
            got.fills.retain(|x| x.t < ban);
            sum.crosses.append(&mut got.crosses);
            sum.fills.append(&mut got.fills);
        }
    }
    Ok(all)
}

/// The crosses of a coin and side less than 1 s apart are one episode; the first one is its order.
#[derive(Clone, Debug)]
pub struct Episode {
    pub coin: String,
    pub first: Cross,
    pub last_t: i64,
    /// a USDC print filled the order in [start - 1 s, last + 1 s]
    pub printed: bool,
}

pub fn episodes(coin: &str, found: &Found) -> Vec<Episode> {
    let mut out: Vec<Episode> = Vec::new();
    for buy in [true, false] {
        let from = out.len();
        for x in found.crosses.iter().filter(|x| x.buy == buy) {
            match out.get_mut(from..).and_then(<[Episode]>::last_mut) {
                Some(e) if x.t - e.last_t <= 1_000 => e.last_t = x.t,
                _ => out.push(Episode {
                    coin: coin.into(),
                    first: *x,
                    last_t: x.t,
                    printed: false,
                }),
            }
        }
        // a fill after a silence of over 1 s of the deep contract is no print beside an episode (the critic's rule)
        let near = |e: &Episode| {
            found.fills.iter().any(|f| {
                f.buy == buy
                    && f.deep_age <= 1_000
                    && f.t >= e.first.t - 1_000
                    && f.t <= e.last_t + 1_000
            })
        };
        for e in out.iter_mut().skip(from) {
            e.printed = near(e);
        }
    }
    out
}
