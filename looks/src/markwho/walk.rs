//! The one walk: a coin at a time, each of its days loaded once with the hour before it; every window and every kind of row is written here.

use super::list::{self, Kind, List};
use super::rows::{self, Part, Quiet, Row, BINS, BIN_FROM};
use super::Args;
use crate::markevent::{f, DAY_MS, FIRST_DAY, HOUR_MS, LAST_DAY};
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f32_from_f64;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// 10 December 2026 20:00 UTC, the end of the vendor's list.
pub const LIST_END: i64 = 20_797 * DAY_MS + 20 * HOUR_MS;
pub const DROPPED: &str = "LYNUSDT";
const MINUTE: i64 = 60_000;
const GAP_MS: i64 = 1_500;
const OFF: f64 = 0.15;
const CAP: f64 = 3.0;
/// the least move of a row of question 2 and of question 1, %
const ROW: f64 = 0.3;
const QUIET: f64 = 0.05;
/// one coin-day in `POOL_DAYS` gives twins, one in `POOL_SECONDS` of its quiet seconds: drawn by a hash, nothing of the day looked at
const POOL_DAYS: u64 = 2;
const POOL_SECONDS: u64 = 8;
/// a contract that left was settled at 09:00 UTC; the last half hour before is out
const SETTLE_MS: i64 = 9 * HOUR_MS;
const SETTLE_SLACK_MS: i64 = 300_000;
const CLOSING_MS: i64 = 1_800_000;

/// One printed row of the mark: stamp, mark and index x 1e8.
#[derive(Clone, Copy)]
pub struct Mark {
    pub t: i64,
    pub mark: i64,
    pub index: i64,
}

fn load_marks(dir: &Path, coin: &str, out: &mut Vec<Mark>) {
    let raw = std::fs::read(dir.join(format!("{coin}.mk"))).unwrap_or_default();
    out.extend(raw.chunks_exact(24).filter_map(|r| {
        let at = |a: usize| Some(i64::from_le_bytes(r.get(a..a + 8)?.try_into().ok()?));
        Some(Mark {
            t: at(0)?,
            mark: at(8)?,
            index: at(16)?,
        })
    }));
}

/// The printed move from `p` to `x` in %, and whether `x` is a row of the study: `Err(true)` after a silence, `Err(false)` with the mark
/// 15 % off the index (not at the cap).
pub fn row_move(p: Mark, x: Mark) -> (f64, Result<(), bool>) {
    let moved = (f(x.mark) / f(p.mark) - 1.0) * 100.0;
    let cap = (moved.abs() - CAP).abs() < 0.005;
    let state = if x.t - p.t > GAP_MS {
        Err(true)
    } else if (f(x.mark) / f(x.index) - 1.0).abs() > OFF && !cap {
        Err(false)
    } else {
        Ok(())
    };
    (moved, state)
}

fn coins(a: &Args) -> Result<Vec<String>> {
    let mut set = BTreeSet::new();
    for dir in [&a.marks, &a.more] {
        for e in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
            let name = e?.file_name().to_string_lossy().into_owned();
            if let Some(c) = name.strip_suffix(".mk") {
                if c != DROPPED {
                    set.insert(c.to_string());
                }
            }
        }
    }
    Ok(set.into_iter().collect())
}

/// The moment a contract left, by the end of its tape at 09:00 UTC (the rule of `markevent`).
fn gone(tape_dir: &Path, coin: &str) -> Option<i64> {
    let mut last = String::new();
    for e in std::fs::read_dir(tape_dir.join(coin)).ok()?.flatten() {
        let name = e.file_name().into_string().ok()?;
        if let Some(d) = name
            .strip_suffix(".tk")
            .and_then(|x| x.get(x.len().checked_sub(10)?..))
        {
            if d > last.as_str() {
                last = d.to_string();
            }
        }
    }
    if last > crate::markevent::date(LAST_DAY) {
        return None;
    }
    let d = chrono::NaiveDate::parse_from_str(&last, "%Y-%m-%d")
        .ok()?
        .and_hms_opt(0, 0, 0)?
        .and_utc()
        .timestamp_millis()
        / DAY_MS;
    let mut tape = CoinTape::with_last_day(tape_dir, coin, LAST_DAY);
    let t = *tape
        .slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS)
        .t
        .last()?;
    ((t - d * DAY_MS - SETTLE_MS).abs() <= SETTLE_SLACK_MS).then_some(d * DAY_MS + SETTLE_MS)
}

/// One day of a coin with the hour before it.
pub struct Day {
    t: Vec<i64>,
    p: Vec<i64>,
    /// $ bought and sold up to each print
    cum: [Vec<f64>; 2],
    /// the first minute of the hour before (since 1970), then low and high of every minute, (MAX, 0) with no print
    first: i64,
    minutes: Vec<(i64, i64)>,
}

impl Day {
    pub fn new(t: Vec<i64>, p: Vec<i64>, usd: &[f64], sell: &[bool], d: i64) -> Day {
        let mut cum = [
            Vec::with_capacity(t.len() + 1),
            Vec::with_capacity(t.len() + 1),
        ];
        let mut sum = [0.0; 2];
        cum[0].push(0.0);
        cum[1].push(0.0);
        for (&u, &s) in usd.iter().zip(sell) {
            sum[usize::from(s)] += u;
            cum[0].push(sum[0]);
            cum[1].push(sum[1]);
        }
        let first = (d * DAY_MS - HOUR_MS) / MINUTE;
        let mut minutes =
            vec![(i64::MAX, 0); usize::try_from((DAY_MS + HOUR_MS) / MINUTE + 1).unwrap_or(0)];
        for (&t, &p) in t.iter().zip(&p) {
            if let Some(m) = usize::try_from(t / MINUTE - first)
                .ok()
                .and_then(|i| minutes.get_mut(i))
            {
                *m = (m.0.min(p), m.1.max(p));
            }
        }
        Day {
            t,
            p,
            cum,
            first,
            minutes,
        }
    }

    /// Prints stamped before `x`.
    pub fn at(&self, x: i64) -> usize {
        self.t.partition_point(|&y| y < x)
    }

    /// The last price printed at or before `x`, 0 with none.
    pub fn last(&self, x: i64) -> i64 {
        self.at(x + 1).checked_sub(1).map_or(0, |i| self.p[i])
    }

    /// $ of one side (0 buyers, 1 sellers) in `[a, b)`.
    pub fn usd(&self, side: usize, a: i64, b: i64) -> f64 {
        self.cum[side][self.at(b)] - self.cum[side][self.at(a)]
    }

    /// The last price's nearest point to the row before in the second before `t`: the lowest of a row up, the highest of a row down, the
    /// last print before that second counted; 0 with no print before `t`.
    pub fn nearest(&self, t: i64, up: bool) -> i64 {
        let (a, b) = (self.at(t - 1_000).saturating_sub(1), self.at(t));
        let path = self.p[a..b].iter().copied();
        if up {
            path.min().unwrap_or(0)
        } else {
            path.max().unwrap_or(0)
        }
    }

    /// High and low of the whole minutes `[from, to)`, 0 with no print.
    fn range(&self, from: i64, to: i64) -> [i64; 2] {
        let place = |m: i64| {
            usize::try_from(m - self.first)
                .unwrap_or(0)
                .min(self.minutes.len())
        };
        let (lo, hi) = self.minutes[place(from)..place(to).max(place(from))]
            .iter()
            .fold((i64::MAX, 0), |a, m| (a.0.min(m.0), a.1.max(m.1)));
        if hi == 0 {
            [0, 0]
        } else {
            [hi, lo]
        }
    }
}

fn load_day(tape: &mut CoinTape, d: i64) -> Option<Day> {
    let after = if d < LAST_DAY { 2_000 } else { 0 };
    let (slice, usd, sell) =
        tape.slice_usd_bm(d * DAY_MS - HOUR_MS, (d + 1) * DAY_MS + after, d * DAY_MS);
    let a = slice.t.partition_point(|&t| t < d * DAY_MS);
    if slice.t.get(a).is_none_or(|&t| t >= (d + 1) * DAY_MS) {
        return None;
    }
    Some(Day::new(slice.t, slice.pe8, &usd, &sell, d))
}

struct Coin<'a> {
    index: u32,
    orders: &'a [list::Order],
    list: &'a List,
    closing_from: i64,
    stored: bool,
}

impl Coin<'_> {
    /// Everything of one row that needs no tape, then what the tape gives.
    fn row(&self, p: Mark, x: Mark, moved: f64, big_day: bool, day: Option<&Day>) -> Row {
        let s = x.t.div_euclid(1000) * 1000;
        let up = moved > 0.0;
        let mut r = Row {
            coin: self.index,
            day: x.t.div_euclid(DAY_MS),
            t: x.t,
            moved,
            p0: p.mark,
            p1: x.mark,
            kind: self.list.kind_at(self.orders, s, up).id(),
            ..Row::default()
        };
        for (flag, on) in [
            (rows::CLOSING, x.t >= self.closing_from),
            (rows::TAPE, day.is_some()),
            (rows::LISTED, x.t < LIST_END),
            (rows::BIG_DAY, big_day),
            (rows::STORE, self.stored),
            (rows::HIS, self.list.critics(self.orders, s, up)),
        ] {
            r.flags |= if on { flag } else { 0 };
        }
        let near = list::near(self.orders, s);
        for o in near
            .iter()
            .filter(|o| o.buy == up && (s..s + 1000).contains(&o.t))
        {
            r.known += o.usd;
            r.shown += 1;
            let side_of = |i: usize| day.is_some_and(|d| d.usd(i, o.t - 100, o.t + 6) > 0.0);
            r.found += u32::from(side_of(usize::from(!up)));
        }
        let Some(day) = day else {
            return r;
        };
        let side = usize::from(!up);
        let t = x.t;
        r.last = day.nearest(t, up);
        let m1 = (t - MINUTE).div_euclid(MINUTE);
        r.hour = day.range(m1 - 60, m1);
        r.utc = day.range(r.day * DAY_MS / MINUTE, m1);
        r.w = day.usd(side, t, t + 300);
        r.wb = day.usd(side, t - 400, t - 100);
        r.w2 = day.usd(side, t + 500, t + 800);
        r.m60 = day.usd(0, t - 60_000, t) + day.usd(1, t - 60_000, t);
        r.wo = day.usd(1 - side, t, t + 300);
        r.wob = day.usd(1 - side, t - 400, t - 100);
        [r.sp1, r.sp250, r.mv10, r.idx] = moves(day, x);
        r.usd1 = day.usd(0, t - 1000, t) + day.usd(1, t - 1000, t);
        r
    }

    fn quiet(&self, x: Mark, day: &Day) -> Option<Quiet> {
        let t = x.t;
        let s = t.div_euclid(1000) * 1000;
        if day.at(t) == day.at(t - 1_000) || self.list.kind_at(self.orders, s, true) != Kind::None {
            return None;
        }
        let [sp1, sp250, mv10, idx] = moves(day, x);
        let usd1 = day.usd(0, t - 1000, t) + day.usd(1, t - 1000, t);
        let feat = rows::features(sp1, sp250, mv10, idx, usd1);
        if !feat.iter().all(|y| y.is_finite()) {
            return None;
        }
        let both = |a: i64, b: i64| [0, 1].map(|i| f32_from_f64(day.usd(i, t + a, t + b)));
        Some(Quiet {
            coin: self.index,
            t,
            f: feat.map(f32_from_f64),
            w: both(0, 300),
            wb: both(-400, -100),
            m60: f32_from_f64(day.usd(0, t - 60_000, t) + day.usd(1, t - 60_000, t)),
        })
    }
}

/// The price's move into the stamp over 1 s, 250 ms and 10 s and the price against the index, % (`NaN` with no print that old).
fn moves(day: &Day, x: Mark) -> [f64; 4] {
    let price = |at: i64| match day.last(at) {
        0 => f64::NAN,
        p => f(p),
    };
    let r = price(x.t - 1);
    let pc = |v: f64| (v / r - 1.0) * 100.0;
    [
        pc(price(x.t - 1_000)),
        pc(price(x.t - 250)),
        (r / price(x.t - 10_001) - 1.0) * 100.0,
        -pc(f(x.index)),
    ]
}

/// The rows of a coin to read, by day: those of 0.3 % and more, and the quiet seconds of the pool.
#[derive(Default)]
struct Wanted {
    rows: Vec<(usize, f64)>,
    quiet: Vec<usize>,
}

fn coin_pass(a: &Args, list: &List, index: u32, name: &str) -> Part {
    let mut part = Part::default();
    let mut v = Vec::new();
    load_marks(&a.marks, name, &mut v);
    load_marks(&a.more, name, &mut v);
    v.sort_by_key(|m| m.t);
    v.dedup_by_key(|m| m.t);
    let coin = Coin {
        index,
        orders: list.orders.get(name).map_or(&[], Vec::as_slice),
        list,
        closing_from: gone(&a.tape, name).map_or(i64::MAX, |t| t - CLOSING_MS),
        stored: a.marks.join(format!("{name}.mk")).exists(),
    };
    let mut days: BTreeMap<i64, Wanted> = BTreeMap::new();
    for j in 1..v.len() {
        let x = v[j];
        let d = x.t.div_euclid(DAY_MS);
        if !(FIRST_DAY..=LAST_DAY).contains(&d) {
            continue;
        }
        let (moved, state) = row_move(v[j - 1], x);
        if moved.abs() >= ROW {
            match state {
                Ok(()) => days.entry(d).or_default().rows.push((j, moved)),
                Err(true) => part.outs.silence += 1,
                Err(false) => part.outs.far += 1,
            }
        } else if moved.abs() < QUIET
            && state.is_ok()
            && x.t < LIST_END
            && x.t < coin.closing_from
            && super::hash(&[1, u64::from(index), x.t.unsigned_abs()]).is_multiple_of(POOL_SECONDS)
            && super::hash(&[2, u64::from(index), d.unsigned_abs()]).is_multiple_of(POOL_DAYS)
        {
            days.entry(d).or_default().quiet.push(j);
        }
    }
    let mut tape = CoinTape::with_last_day(&a.tape, name, LAST_DAY);
    for (d, want) in days {
        let day = load_day(&mut tape, d);
        part.outs.coin_days += 1;
        if !want.rows.is_empty() {
            part.outs.no_tape += usize::from(day.is_none());
        }
        let big_day = want.rows.iter().any(|r| r.1.abs() >= 1.0);
        for &(j, moved) in &want.rows {
            let r = coin.row(v[j - 1], v[j], moved, big_day, day.as_ref());
            if moved.abs() >= 1.0 && r.has(rows::TAPE) && r.has(rows::LISTED) {
                let side = usize::from(!r.up());
                let bins = (0..BINS)
                    .map(|k| {
                        let from = r.t + BIN_FROM + 10 * i64::try_from(k).unwrap_or(0);
                        f32_from_f64(day.as_ref().map_or(0.0, |x| x.usd(side, from, from + 10)))
                    })
                    .collect();
                part.bins.push((part.rows.len(), bins));
            }
            part.rows.push(r);
        }
        if let Some(day) = &day {
            part.pool
                .extend(want.quiet.iter().filter_map(|&j| coin.quiet(v[j], day)));
        }
    }
    part
}

pub fn run(a: &Args) -> Result<()> {
    let list = list::load(&a.liq, a.threads)?;
    let coins = coins(a)?;
    let parts = super::parallel(coins.len(), a.threads, |i| {
        coin_pass(a, &list, u32::try_from(i).unwrap_or(u32::MAX), &coins[i])
    })?;
    rows::save(&a.dump, &coins, &parts)?;
    let count = |g: fn(&Part) -> usize| parts.iter().map(g).sum::<usize>();
    eprintln!(
        "mark-who walk: list {} files, {} doubles dropped; coins {}, rows {}, rows with 10 ms bins {}, quiet seconds {}",
        list.files,
        list.doubles,
        coins.len(),
        count(|p| p.rows.len()),
        count(|p| p.bins.len()),
        count(|p| p.pool.len()),
    );
    Ok(())
}
