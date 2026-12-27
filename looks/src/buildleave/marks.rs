//! The sticks of a coin and the marks of a moment: all of them read from minutes and snapshots before the stick, but the tip and
//! what follows it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use alpha::wickentry::openint::STEP;
use alpha::wickentry::tape::DAY_MS;
use anyhow::{anyhow, Result};

use super::data::{self, Bars, Blow, Stamps, DAY_MIN, MIN_MS};
use super::lots::Lot;
use super::{Args, Span};

/// The stick's size from its reference price.
const SIZE: f64 = 0.05;
/// Rows of a coin and side this close to a kept one are the same stick.
const SAME_MS: i64 = 300_000;
/// Minutes after the stick's minute where the price is read.
pub const AHEAD: [i64; 5] = [1, 5, 15, 60, 240];
const FINE: f64 = 0.000_1;
/// 28 October .. 17 November 2026: the days some metrics files stamp five minutes early.
const EARLY: (i64, i64) = (20_754, 20_774);
/// A funding row older than this is not the rate in force.
const FUND_MIN: i64 = 480;

/// The tip against the highest / lowest minute price before the stick's minute.
#[derive(Clone, Copy)]
pub struct Break {
    pub beyond: bool,
    /// the tip past the edge, a share of the edge (below 0: inside)
    pub excess: f64,
    /// the same as a share of the stick
    pub share: Option<f64>,
}

#[derive(Clone, Default)]
pub struct Marks {
    /// highest over lowest minute close of the 240 minutes before, less 1
    pub r4: Option<f64>,
    pub b4: Option<Break>,
    pub b24: Option<Break>,
    /// open interest change over the snapshot interval that holds the moment, then over the next 15 and 60 minutes
    pub oi_hold: Option<f64>,
    pub oi_next15: Option<f64>,
    pub oi_next60: Option<f64>,
    /// and over the 4 and 24 hours up to the interval
    pub oi_prev4: Option<f64>,
    pub oi_prev24: Option<f64>,
    pub fund: Option<f64>,
    pub fund24: Option<f64>,
    pub p24: Option<f64>,
    pub p3d: Option<f64>,
    pub s24: Option<f64>,
    pub s3d: Option<f64>,
    /// the last same-way stick of the 24 hours before still stands (under a third given back); `None` = no such stick
    pub kept: Option<bool>,
    /// same-way sticks in a row that still stand, back over 72 hours
    pub streak: usize,
}

pub struct Stick {
    pub sym: String,
    pub range: usize,
    pub sd: i8,
    pub t: i64,
    pub listed: bool,
    pub spot: usize,
    pub ref_price: f64,
    pub tip: f64,
    pub marks: Marks,
    /// share of the stick given back at each of `AHEAD`
    pub given: [Option<f64>; 5],
    /// the price went past the tip in minutes 2 - 60
    pub past_tip: Option<bool>,
}

pub struct Marked {
    pub lot: Lot,
    pub range: usize,
    pub spot: usize,
    pub marks: Marks,
    /// the order's price is already beyond the 240-minute extreme: known at the send
    pub send_beyond: Option<bool>,
}

#[derive(Default)]
pub struct Coin {
    pub blows: Vec<Blow>,
    pub lots: Vec<Lot>,
}

#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub rows: usize,
    pub same: usize,
    pub small: usize,
    pub no_bars: usize,
    pub no_step: usize,
}

#[derive(Default)]
pub struct Study {
    pub sticks: Vec<Stick>,
    pub lots: Vec<Marked>,
    pub need: BTreeSet<(String, i64)>,
    pub counts: [Counts; 2],
    pub stamps: Stamps,
}

impl Study {
    pub fn add(&mut self, o: Self) {
        self.sticks.extend(o.sticks);
        self.lots.extend(o.lots);
        self.need.extend(o.need);
        for (a, b) in self.counts.iter_mut().zip(o.counts) {
            a.rows += b.rows;
            a.same += b.same;
            a.small += b.small;
            a.no_bars += b.no_bars;
            a.no_step += b.no_step;
        }
        self.stamps.add(o.stamps);
    }
}

/// The furthest price of the stick's minute and the next.
fn tip(bars: &Bars, sd: i8, m: i64, span: &Span) -> Option<f64> {
    let end = (span.last + 1) * DAY_MIN - 1;
    let pick = |x: i64| {
        if sd > 0 {
            bars.low(x)
        } else {
            bars.high(x)
        }
    };
    let both = [m, (m + 1).min(end)].into_iter().filter_map(pick);
    if sd > 0 {
        both.reduce(f64::min)
    } else {
        both.reduce(f64::max)
    }
}

/// The highest (rise) or lowest (fall) minute price of the `w` minutes before `m`, all of them inside the days read.
fn edge(bars: &Bars, sd: i8, m: i64, w: i64, span: &Span) -> Option<f64> {
    if m - w < span.floor * DAY_MIN {
        return None;
    }
    let pick = |x: i64| {
        if sd > 0 {
            bars.low(x)
        } else {
            bars.high(x)
        }
    };
    let all = (m - w..m).filter_map(pick);
    if sd > 0 {
        all.reduce(f64::min)
    } else {
        all.reduce(f64::max)
    }
}

fn breakout(edge: Option<f64>, sd: i8, tip: f64, ref_price: Option<f64>) -> Option<Break> {
    let edge = edge?;
    let excess = f64::from(sd) * (edge - tip) / edge;
    Some(Break {
        beyond: excess > 0.0,
        excess,
        share: ref_price.map(|r| (edge - tip) / (r - tip)),
    })
}

fn closes_range(bars: &Bars, m: i64, w: i64, span: &Span) -> Option<f64> {
    if m - w < span.floor * DAY_MIN {
        return None;
    }
    let all = (m - w..m).filter_map(|x| bars.close(x));
    let high = all.clone().reduce(f64::max)?;
    let low = all.reduce(f64::min)?;
    Some(high / low - 1.0)
}

/// (change, change over the sum of absolute hourly changes) of the `hours` up to the minute before `m`.
fn way(bars: &Bars, m: i64, hours: i64, span: &Span) -> (Option<f64>, Option<f64>) {
    let from = m - 1 - 60 * hours;
    if from < span.floor * DAY_MIN {
        return (None, None);
    }
    let closes: Option<Vec<f64>> = (0..=hours)
        .map(|k| bars.last_close(from + 60 * k))
        .collect();
    let Some(closes) = closes else {
        return (None, None);
    };
    let (Some(&a), Some(&b)) = (closes.first(), closes.last()) else {
        return (None, None);
    };
    let walked: f64 = closes
        .iter()
        .zip(closes.iter().skip(1))
        .map(|(x, y)| (y - x).abs())
        .sum();
    (Some(b / a - 1.0), (walked > 0.0).then(|| (b - a) / walked))
}

struct Held<'a> {
    bars: &'a Bars,
    oi: &'a BTreeMap<i64, f64>,
    /// the coin's sticks: side, minute, reference price, tip; by time
    sticks: &'a [(i8, i64, f64, f64)],
    span: &'a Span,
}

/// Still under a third given back at the close before minute `m`.
fn stands(bars: &Bars, m: i64, ref_price: f64, tip: f64) -> bool {
    bars.last_close(m - 1)
        .is_some_and(|c| (c - tip) / (ref_price - tip) < 1.0 / 3.0)
}

impl Held<'_> {
    fn open_interest(&self, t: i64, marks: &mut Marks) {
        let Some((&a, &from)) = self.oi.range(..=t).next_back() else {
            return;
        };
        if t - a >= STEP {
            return;
        }
        let change = |a: i64, b: i64| Some((self.oi.get(&b)? / self.oi.get(&a)? - 1.0) * 100.0);
        let end = a + STEP;
        marks.oi_hold = self.oi.get(&end).map(|to| (to / from - 1.0) * 100.0);
        marks.oi_next15 = change(end, end + 3 * STEP);
        marks.oi_next60 = change(end, end + 12 * STEP);
        marks.oi_prev4 = change(a - 48 * STEP, a);
        marks.oi_prev24 = change(a - 288 * STEP, a);
    }

    fn funding(&self, m: i64, marks: &mut Marks) {
        let fund = &self.bars.fund;
        let upto = fund.partition_point(|&(x, _)| x <= m);
        let Some(&(at, rate)) = upto.checked_sub(1).and_then(|k| fund.get(k)) else {
            return;
        };
        if m - at > FUND_MIN {
            return;
        }
        marks.fund = Some(rate * 100.0);
        if m - DAY_MIN >= self.span.floor * DAY_MIN {
            let from = fund.partition_point(|&(x, _)| x <= m - DAY_MIN);
            marks.fund24 = fund
                .get(from..upto)
                .map(|r| r.iter().map(|x| x.1).sum::<f64>() * 100.0);
        }
    }

    fn marks(&self, sd: i8, t: i64, tip: f64, ref_price: Option<f64>) -> Marks {
        let m = t.div_euclid(MIN_MS);
        let mut out = Marks {
            r4: closes_range(self.bars, m, 240, self.span),
            b4: breakout(edge(self.bars, sd, m, 240, self.span), sd, tip, ref_price),
            b24: breakout(
                edge(self.bars, sd, m, DAY_MIN, self.span),
                sd,
                tip,
                ref_price,
            ),
            ..Marks::default()
        };
        (out.p24, out.s24) = way(self.bars, m, 24, self.span);
        (out.p3d, out.s3d) = way(self.bars, m, 72, self.span);
        self.open_interest(t, &mut out);
        self.funding(m, &mut out);
        let before = self
            .sticks
            .iter()
            .rev()
            .filter(|s| s.0 == sd && s.1 <= m - 5 && s.1 >= m - 3 * DAY_MIN);
        out.kept = before
            .clone()
            .find(|s| s.1 >= m - DAY_MIN)
            .map(|s| stands(self.bars, m, s.2, s.3));
        out.streak = before
            .take_while(|s| stands(self.bars, m, s.2, s.3))
            .count();
        out
    }

    /// (share given back at each horizon, past the tip in minutes 2 - 60)
    fn after(&self, sd: i8, m: i64, ref_price: f64, tip: f64) -> ([Option<f64>; 5], Option<bool>) {
        let end = (self.span.last + 1) * DAY_MIN - 1;
        let given = AHEAD.map(|h| {
            let close = (m + h <= end).then(|| self.bars.close(m + h)).flatten();
            close.map(|c| (c - tip) / (ref_price - tip))
        });
        let past = (m + 60 <= end).then(|| {
            (m + 2..=m + 60).any(|x| {
                if sd > 0 {
                    self.bars.low(x).is_some_and(|p| p < tip)
                } else {
                    self.bars.high(x).is_some_and(|p| p > tip)
                }
            })
        });
        (given, past)
    }
}

/// The days of metrics a moment reads: 24 hours and a snapshot before it, 75 minutes after.
fn metric_days(times: &[i64], span: &Span) -> Vec<i64> {
    let mut out = BTreeSet::new();
    for &t in times {
        let (a, b) = (t - DAY_MS - 2 * STEP, t + 75 * MIN_MS + STEP);
        // the file of a day ends with the snapshot at the next midnight
        let from = (a - 1).div_euclid(DAY_MS).max(span.floor);
        let to = (b - 1).div_euclid(DAY_MS).min(span.last);
        out.extend(from..=to);
    }
    out.into_iter().collect()
}

struct Job<'a> {
    a: &'a Args,
    span: &'a Span,
    range: usize,
    ticks: &'a HashMap<(String, i64), f64>,
    spot: &'a HashMap<String, usize>,
}

impl Job<'_> {
    fn coin(&self, sym: &str, mut coin: Coin, out: &mut Study) -> Result<()> {
        let bars = data::bars(&self.a.bars, sym, self.span.floor, self.span.last)?;
        let counts = out
            .counts
            .get_mut(self.range)
            .ok_or_else(|| anyhow!("a range"))?;
        counts.rows += coin.blows.len();
        if bars.empty() {
            counts.no_bars += coin.blows.len();
        }
        coin.blows.sort_by_key(|b| b.t);
        // the sticks: size from the minutes, one a coin and side in 5 minutes
        let mut found: Vec<(Blow, f64)> = Vec::new();
        let mut last = [i64::MIN / 2; 2];
        for b in &coin.blows {
            let m = b.t.div_euclid(MIN_MS);
            let Some(tip) = tip(&bars, b.sd, m, self.span) else {
                continue;
            };
            if f64::from(b.sd) * (b.ref_price - tip) / b.ref_price < SIZE {
                counts.small += 1;
                continue;
            }
            let Some(at) = last.get_mut(usize::from(b.sd < 0)) else {
                continue;
            };
            if b.t - *at < SAME_MS {
                counts.same += 1;
                continue;
            }
            *at = b.t;
            found.push((b.clone(), tip));
        }
        let times: Vec<i64> = found
            .iter()
            .filter(|(b, _)| b.t.div_euclid(DAY_MS) >= self.span.first)
            .map(|(b, _)| b.t)
            .chain(coin.lots.iter().map(|l| l.t_blow))
            .collect();
        let days = metric_days(&times, self.span);
        if self.a.need {
            out.need.extend(
                days.iter()
                    .filter(|&&d| data::metrics_file(&self.a.metrics, sym, d).is_none())
                    .map(|&d| (sym.to_string(), d)),
            );
        }
        let oi = if self.a.need {
            BTreeMap::new()
        } else {
            data::series(&self.a.metrics, sym, &days, &bars, EARLY, &mut out.stamps)?
        };
        let known: Vec<(i8, i64, f64, f64)> = found
            .iter()
            .map(|(b, tip)| (b.sd, b.t.div_euclid(MIN_MS), b.ref_price, *tip))
            .collect();
        let held = Held {
            bars: &bars,
            oi: &oi,
            sticks: &known,
            span: self.span,
        };
        let spot = self.spot.get(sym).copied().unwrap_or(3);
        for (b, tip) in &found {
            let day = b.t.div_euclid(DAY_MS);
            if day < self.span.first {
                continue;
            }
            let step = self.ticks.get(&(sym.to_string(), day));
            if step.is_none() {
                if let Some(c) = out.counts.get_mut(self.range) {
                    c.no_step += 1;
                }
            }
            let m = b.t.div_euclid(MIN_MS);
            let (given, past_tip) = held.after(b.sd, m, b.ref_price, *tip);
            out.sticks.push(Stick {
                sym: sym.to_string(),
                range: self.range,
                sd: b.sd,
                t: b.t,
                listed: step.is_some_and(|s| s / b.ref_price < FINE),
                spot,
                ref_price: b.ref_price,
                tip: *tip,
                marks: held.marks(b.sd, b.t, *tip, Some(b.ref_price)),
                given,
                past_tip,
            });
        }
        for lot in coin.lots {
            let m = lot.t_blow.div_euclid(MIN_MS);
            let tip = tip(&bars, lot.sd, m, self.span);
            let marks = held.marks(lot.sd, lot.t_blow, tip.unwrap_or(lot.p_in), None);
            let send_beyond = edge(&bars, lot.sd, m, 240, self.span)
                .map(|e| f64::from(lot.sd) * (e - lot.p_in) > 0.0);
            let marks = Marks {
                b4: tip.and(marks.b4),
                b24: tip.and(marks.b24),
                ..marks
            };
            out.lots.push(Marked {
                lot,
                range: self.range,
                spot,
                marks,
                send_beyond,
            });
        }
        Ok(())
    }
}

pub fn read(
    a: &Args,
    span: &Span,
    range: usize,
    coins: BTreeMap<String, Coin>,
    ticks: &HashMap<(String, i64), f64>,
    spot: &HashMap<String, usize>,
) -> Result<Study> {
    let job = Job {
        a,
        span,
        range,
        ticks,
        spot,
    };
    let threads = a.threads.max(1);
    let mut shares: Vec<Vec<(String, Coin)>> = (0..threads).map(|_| Vec::new()).collect();
    for (k, c) in coins.into_iter().enumerate() {
        if let Some(s) = shares.get_mut(k % threads) {
            s.push(c);
        }
    }
    let parts: Vec<Result<Study>> = std::thread::scope(|scope| {
        let handles: Vec<_> = shares
            .into_iter()
            .map(|share| {
                let job = &job;
                scope.spawn(move || {
                    let mut out = Study::default();
                    for (sym, coin) in share {
                        job.coin(&sym, coin, &mut out)?;
                    }
                    Ok(out)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err(anyhow!("a thread died"))))
            .collect()
    });
    let mut out = Study::default();
    for p in parts {
        out.add(p?);
    }
    // the order must not hang on which thread ran first
    out.sticks
        .sort_by(|a, b| (&a.sym, a.t, a.sd).cmp(&(&b.sym, b.t, b.sd)));
    out.lots.sort_by(|a, b| {
        (&a.lot.sym, a.lot.t_blow, a.lot.sd).cmp(&(&b.lot.sym, b.lot.t_blow, b.lot.sd))
    });
    Ok(out)
}
