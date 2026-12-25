//! The gaps of one coin: its two tapes merged in transaction time, the standing difference, the gap, who moved and the way back (`kb/task/TK-1125/usdc-pair.md`, «Definitions»).
//! At one millisecond the USDT prints are fed first. All that a gap is judged by is read at its first print; what follows it (its $, the way back) is a result.

use std::collections::VecDeque;

/// The thresholds D, as shares of the price.
pub const DS: [f64; 4] = [0.003, 0.005, 0.01, 0.02];
const QUIET_MS: i64 = 10_000;
const BACK_HOLD_MS: i64 = 1_000;
const NO_PRINT_MS: i64 = 60_000;
const RETURN_MS: i64 = 60_000;
const WINDOW_S: i64 = 300;
/// The USDT prints kept behind the clock: the longest look back is the 1 000 ms of the stick.
const KEEP_MS: i64 = 1_100;

#[allow(clippy::cast_precision_loss)]
pub fn f(x: i64) -> f64 {
    x as f64
}

#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub t: i64,
    pub p: f64,
    pub usd: f64,
    /// `is_buyer_maker`: the taker sold
    pub maker: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Gap {
    /// the index into `DS`
    pub d: usize,
    /// the thin contract is below the fair price
    pub down: bool,
    pub t: i64,
    pub price: f64,
    /// ms from the last USDT print to the gap's first print
    pub deep_age: i64,
    pub sd: f64,
    pub sd_n: usize,
    /// rows of `aggTrades` at D or farther
    pub rows: u32,
    pub usd: f64,
    pub one_taker: bool,
    /// |U(t)/U(t-8) - 1| and the same over 100 ms; `None`: no USDT print that old
    pub move8: Option<f64>,
    pub move100: Option<f64>,
    /// the USDT price reached D/4 inside the 100 ms (whatever its two ends say)
    pub range_hit: bool,
    pub stick5: bool,
    /// the first USDT print of the move, for a gap that did not stand
    pub moved_at: Option<i64>,
    /// $ at D or farther more than 4 / 8 / 20 ms after `moved_at`
    pub late: [f64; 3],
    pub back_ms: Option<i64>,
    /// at the way back the fair had gone farther to the thin price than the thin price to the fair
    pub usdt_came: bool,
    /// the tape ended before the 60 s of the way back did
    pub cut: bool,
}

impl Gap {
    fn under(&self, m: Option<f64>) -> bool {
        m.is_some_and(|m| m < DS.get(self.d).copied().unwrap_or(0.0) / 4.0)
    }
    pub fn stood8(&self) -> bool {
        self.under(self.move8)
    }
    pub fn stood100(&self) -> bool {
        self.under(self.move100)
    }
    pub fn stood(&self) -> bool {
        self.stood8() && self.stood100()
    }
}

/// What the engine could not put into a gap, with its cause.
#[derive(Clone, Copy, Debug, Default)]
pub struct Left {
    pub prints: u64,
    pub usd: f64,
    pub no_usdt_prints: u64,
    pub no_sd_prints: u64,
    pub no_sd_usd: f64,
    /// per D: prints at D or farther after their gap had ended and before 10 s of quiet
    pub early: [u64; 4],
    pub early_usd: [f64; 4],
}

struct Open {
    idx: usize,
    sd: f64,
    last_beyond: i64,
    back_since: Option<i64>,
    /// the millisecond and the taker side of the first print
    first: (i64, bool),
}

#[derive(Default)]
struct Slot {
    open: Option<Open>,
    last_beyond: Option<i64>,
}

struct Pending {
    idx: usize,
    t0: i64,
    sd: f64,
    down: bool,
    third: f64,
    u0: f64,
    f0: f64,
}

fn back(down: bool, dev: f64, third: f64) -> bool {
    if down {
        dev > -third
    } else {
        dev < third
    }
}

#[derive(Default)]
pub struct Engine {
    /// carry the last known median where the 5 minutes hold no sample
    carry: bool,
    usdt: VecDeque<(i64, f64)>,
    samples: VecDeque<(i64, f64)>,
    cur: Option<(i64, f64)>,
    sec: i64,
    med: Option<f64>,
    last_med: Option<f64>,
    scratch: Vec<f64>,
    last_usdc: Option<(i64, f64)>,
    slots: [[Slot; 2]; 4],
    pending: Vec<Pending>,
    last_t: i64,
    pub gaps: Vec<Gap>,
    pub left: Left,
}

impl Engine {
    pub fn new(carry: bool) -> Engine {
        Engine {
            carry,
            sec: i64::MIN,
            ..Engine::default()
        }
    }

    /// U(x): the price of the last USDT print at or before `x`.
    fn at(&self, x: i64) -> Option<f64> {
        self.usdt
            .iter()
            .rev()
            .find(|&&(t, _)| t <= x)
            .map(|&(_, p)| p)
    }

    fn timers(&mut self, t: i64) {
        for slot in self.slots.iter_mut().flatten() {
            let over = slot.open.as_ref().is_some_and(|o| {
                o.back_since.is_some_and(|b| t >= b + BACK_HOLD_MS)
                    || t - o.last_beyond >= NO_PRINT_MS
            });
            if over {
                slot.open = None;
            }
        }
    }

    pub fn usdt(&mut self, t: i64, p: f64) {
        self.timers(t);
        self.last_t = t;
        self.usdt.push_back((t, p));
        while self.usdt.get(1).is_some_and(|&(t1, _)| t1 <= t - KEEP_MS) {
            self.usdt.pop_front();
        }
        let Some((_, up)) = self.last_usdc else {
            return;
        };
        for (d, pair) in DS.iter().zip(self.slots.iter_mut()) {
            for (way, slot) in pair.iter_mut().enumerate() {
                if let Some(o) = slot.open.as_mut() {
                    if back(way == 0, up / (p * o.sd) - 1.0, d / 3.0) {
                        o.back_since.get_or_insert(t);
                    } else {
                        o.back_since = None;
                    }
                }
            }
        }
        self.ways_back(t, up, p);
    }

    /// The gaps still waiting for the thin price to come back within D/3.
    fn ways_back(&mut self, t: i64, thin: f64, deep: f64) {
        let gaps = &mut self.gaps;
        self.pending.retain(|w| {
            if t > w.t0 + RETURN_MS {
                return false;
            }
            let fair = deep * w.sd;
            if !back(w.down, thin / fair - 1.0, w.third) {
                return true;
            }
            let sign = if w.down { 1.0 } else { -1.0 };
            if let Some(g) = gaps.get_mut(w.idx) {
                g.back_ms = Some(t - w.t0);
                g.usdt_came = sign * (w.f0 - fair) > sign * (thin - w.u0);
            }
            false
        });
    }

    /// The median of the samples of the 300 seconds before the print's own second.
    fn standing(&mut self, sec: i64) -> Option<f64> {
        if sec != self.sec {
            if let Some(s) = self.cur.take() {
                self.samples.push_back(s);
            }
            while self
                .samples
                .front()
                .is_some_and(|&(s, _)| s < sec - WINDOW_S)
            {
                self.samples.pop_front();
            }
            self.sec = sec;
            self.scratch.clear();
            self.scratch.extend(self.samples.iter().map(|&(_, r)| r));
            self.med = median(&mut self.scratch);
            self.last_med = self.med.or(self.last_med);
        }
        self.med.or(if self.carry { self.last_med } else { None })
    }

    pub fn usdc(&mut self, x: Print) {
        self.left.prints += 1;
        self.left.usd += x.usd;
        let Some(&(_, deep)) = self.usdt.back() else {
            self.left.no_usdt_prints += 1;
            return;
        };
        self.timers(x.t);
        self.last_t = x.t;
        let sec = x.t.div_euclid(1_000);
        let sd = self.standing(sec);
        if sd.is_none() {
            self.left.no_sd_prints += 1;
            self.left.no_sd_usd += x.usd;
        }
        self.ways_back(x.t, x.p, deep);
        for (i, &d) in DS.iter().enumerate() {
            for way in 0..2usize {
                self.step(i, d, way, x, deep, sd);
            }
        }
        self.last_usdc = Some((x.t, x.p));
        self.cur = Some((sec, x.p / deep));
    }

    /// One print against the gap of one D and one way.
    fn step(&mut self, i: usize, d: f64, way: usize, x: Print, deep: f64, sd: Option<f64>) {
        let down = way == 0;
        let Some(slot) = self.slots.get_mut(i).and_then(|p| p.get_mut(way)) else {
            return;
        };
        let Some(used) = slot.open.as_ref().map(|o| o.sd).or(sd) else {
            return;
        };
        let dev = x.p / (deep * used) - 1.0;
        let beyond = if down { dev <= -d } else { dev >= d };
        if !beyond {
            if back(down, dev, d / 3.0) {
                slot.open = None;
            } else if let Some(o) = slot.open.as_mut() {
                // the last thin print is not within D/3 any more: the 1 s of the hold starts again
                o.back_since = None;
            }
            return;
        }
        let quiet = slot.last_beyond.is_none_or(|l| x.t - l >= QUIET_MS);
        slot.last_beyond = Some(x.t);
        if let Some(o) = slot.open.as_mut() {
            o.last_beyond = x.t;
            o.back_since = None;
            if let Some(g) = self.gaps.get_mut(o.idx) {
                g.rows += 1;
                g.usd += x.usd;
                g.one_taker &= o.first == (x.t, x.maker);
                if let Some(m) = g.moved_at {
                    for (sum, lag) in g.late.iter_mut().zip([4, 8, 20]) {
                        if x.t - m > lag {
                            *sum += x.usd;
                        }
                    }
                }
            }
            return;
        }
        if !quiet {
            if let Some(n) = self.left.early.get_mut(i) {
                *n += 1;
            }
            if let Some(n) = self.left.early_usd.get_mut(i) {
                *n += x.usd;
            }
            return;
        }
        let gap = self.first(i, d, down, x, deep, used);
        let idx = self.gaps.len();
        self.gaps.push(gap);
        let slot = self.slots.get_mut(i).and_then(|p| p.get_mut(way));
        if let Some(slot) = slot {
            slot.open = Some(Open {
                idx,
                sd: used,
                last_beyond: x.t,
                back_since: None,
                first: (x.t, x.maker),
            });
        }
        self.pending.push(Pending {
            idx,
            t0: x.t,
            sd: used,
            down,
            third: d / 3.0,
            u0: x.p,
            f0: deep * used,
        });
    }

    /// What is known at the gap's first print.
    fn first(&self, i: usize, d: f64, down: bool, x: Print, deep: f64, sd: f64) -> Gap {
        let moved = |from: f64| (deep / from - 1.0).abs();
        let (u8ms, u100, u1s) = (self.at(x.t - 8), self.at(x.t - 100), self.at(x.t - 1_000));
        // the first print of (t - span, t] at least D/4 from the price the span began with
        let left_at = |span: i64, from: Option<f64>| {
            let from = from?;
            let hit = |&&(t, p): &&(i64, f64)| t > x.t - span && (p / from - 1.0).abs() >= d / 4.0;
            self.usdt.iter().find(hit).map(|&(t, _)| t)
        };
        let range_hit = left_at(100, u100).is_some();
        let (mut lo, mut hi) = (u1s.unwrap_or(deep), u1s.unwrap_or(deep));
        for &(_, p) in self.usdt.iter().filter(|&&(t, _)| t >= x.t - 1_000) {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let mut g = Gap {
            d: i,
            down,
            t: x.t,
            price: x.p,
            deep_age: self.usdt.back().map_or(0, |&(t, _)| x.t - t),
            sd,
            sd_n: self.samples.len(),
            rows: 1,
            usd: x.usd,
            one_taker: true,
            move8: u8ms.map(moved),
            move100: u100.map(moved),
            range_hit,
            stick5: hi / lo - 1.0 >= 0.05,
            moved_at: None,
            late: [0.0; 3],
            back_ms: None,
            usdt_came: false,
            cut: false,
        };
        if !g.stood() {
            g.moved_at = left_at(100, u100).or_else(|| left_at(8, u8ms));
            if let Some(m) = g.moved_at {
                for (sum, lag) in g.late.iter_mut().zip([4, 8, 20]) {
                    if x.t - m > lag {
                        *sum = x.usd;
                    }
                }
            }
        }
        g
    }

    /// The tape stops here (its end, or a hole in one of the two): what waits is marked as cut and the state is forgotten.
    pub fn stop(&mut self) {
        for w in self.pending.drain(..) {
            if let Some(g) = self.gaps.get_mut(w.idx) {
                g.cut = self.last_t < w.t0 + RETURN_MS;
            }
        }
        self.usdt.clear();
        self.samples.clear();
        self.cur = None;
        self.sec = i64::MIN;
        self.med = None;
        self.last_med = None;
        self.last_usdc = None;
        self.slots = Default::default();
    }
}

pub fn median(v: &mut [f64]) -> Option<f64> {
    let n = v.len();
    if n == 0 {
        return None;
    }
    let (low, &mut mid, _) = v.select_nth_unstable_by(n / 2, f64::total_cmp);
    if n % 2 == 1 {
        return Some(mid);
    }
    let below = low.iter().copied().max_by(f64::total_cmp)?;
    Some((below + mid) / 2.0)
}
