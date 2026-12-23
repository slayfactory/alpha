//! One contract: the hours its candles choose are asked of the vendor, decoded once, fed to the blow detectors hour by hour (a hole in the recording cuts the reference), held against the candle, and the days
//! the engine's windows read are written as `.tk`. Then, for a day with a blow of 5 %, the last day before with 1 000 prints (the price step).

use super::candles::{self, Candles, MINUTE_MS};
use super::hours::{holed, minute_pages, pair_hours, read_hours, runs, spans, HourStat};
use super::reader::{append, day_trades, vendor_prints, vendor_rows, Prints};
use super::scan::{LevelRow, LevelScan, LEVEL};
use super::vendor::Vendor;
use crate::breakout::store::{SrcMeta, TickStore};
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickentry::blowlist::{Detector, Row, AFTER_MS, PRE_MS};
use crate::wickentry::book::hour::{trades, TradeRow};
use crate::wickentry::book::HOUR_MS;
use crate::wickentry::retune::book::Block;
use crate::wickentry::run::WARM;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::DAY_MS;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The tape the run reads past a window's end: `--timeout-s 1800` + 60.
const RUN_TAIL_MS: i64 = 1_860_000;
/// PS-1513: the step is the one of the last day before with this many prints or more; how far back it is looked for.
pub const STEP_PRINTS: u64 = 1_000;
const STEP_BACK: i64 = 14;
/// Files of one contract asked at once.
const AT_ONCE: usize = 8;

/// What one contract gives.
#[derive(Default)]
pub struct Coin {
    pub rows: Vec<Row>,
    pub moved: Vec<i64>,
    pub levels: Vec<LevelRow>,
    /// every print of a counted day that moved by the level
    pub level_moved: Vec<i64>,
    /// the minutes held against their one-minute candle that are named by the candles (they span 5 %) or `holed`, and the count of all held, by month of the day
    pub minutes: Vec<MinuteRow>,
    pub held: BTreeMap<i64, Held>,
    /// the days written to the store
    pub have: BTreeSet<i64>,
    /// every hour held against its candle, by hour number
    pub stats: BTreeMap<i64, HourStat>,
    /// the hours whose file the vendor does not have
    pub no_file: BTreeSet<i64>,
    pub asked: u64,
    pub missing: u64,
    pub bytes: u64,
    /// rows given twice; prices past 8 decimals; rows whose trade time is over an hour off their file
    pub twice: u64,
    pub px_inexact: u64,
    pub far_rows: u64,
    /// moving prints within 10 s of the tape resuming after a gap
    pub after_gap: u64,
    pub kept: u64,
}

/// A minute that is named by the candles or differs from them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinuteRow {
    /// minute number (ms / 60 000)
    pub minute: i64,
    /// the one-minute candles, alone or with the one before, span 5 % or more
    pub named: bool,
    pub holed: bool,
    /// the tape has a 5 % move within 1 s in it
    pub blow: bool,
}

/// Minutes held on one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub named: u64,
    pub named_holed: u64,
    pub named_no_blow: u64,
    pub other: u64,
    pub other_holed: u64,
}

/// What a contract is read with.
pub struct Job<'a> {
    pub sym: &'a str,
    /// `None` = the venue does not know the contract: asked whole
    pub candles: Option<&'a Candles>,
    pub vendor: &'a Vendor,
    pub store: &'a TickStore,
    /// is the UTC day in a block
    pub counted: &'a (dyn Fn(i64) -> bool + Sync),
    /// the blocks: the one-minute pages are laid out block by block, so a block asks the same pages alone or with others
    pub blocks: &'a [Block],
    /// the first and last day of the blocks
    pub lo: i64,
    pub hi: i64,
    /// the hours the candles cover
    pub hours: (i64, i64),
    /// the cache of the candles and a scratch file of the worker
    pub candle_dir: &'a Path,
    pub tmp: &'a Path,
}

struct Day {
    prints: Prints,
    bytes: u64,
    inexact: bool,
}

struct State {
    c: Coin,
    det: Detector,
    level: LevelScan,
    /// days not yet written or dropped
    days: BTreeMap<i64, Day>,
    /// rows of a file whose trade time is before the file's hour
    spill: BTreeMap<i64, Vec<TradeRow>>,
    /// the files fetched past a run's end, kept in case a step day needs that hour
    tails: BTreeMap<i64, Vec<u8>>,
    /// the next print is the first after a gap
    cut: bool,
    resumed: Vec<i64>,
}

fn f64s(px: &[i64]) -> Vec<f64> {
    px.iter().map(|&x| f64_from_i64(x) / 1e8).collect()
}

/// The hours a contract is read at: around its spanning candles, or whole days of the blocks without candles.
pub fn read_set(
    candles: Option<&Candles>,
    counted: &dyn Fn(i64) -> bool,
    (lo, hi): (i64, i64),
    hours: (i64, i64),
) -> BTreeSet<i64> {
    match candles {
        Some(c) => read_hours(c, hours.0, hours.1, counted),
        None => ((lo - 1) * 24..(hi + 1) * 24)
            .filter(|h| (hours.0..hours.1).contains(h))
            .filter(|h| counted(h.div_euclid(24)) || counted(h.div_euclid(24) + 1))
            .collect(),
    }
}

impl State {
    fn decode(&mut self, job: &Job, hour: i64, body: &[u8]) -> Result<Vec<TradeRow>> {
        let rows =
            trades(body).with_context(|| format!("{} {}", job.sym, date_of_day(hour / 24)))?;
        self.c.bytes += u64::try_from(body.len())?;
        self.c.px_inexact += u64::try_from(rows.iter().filter(|r| r.px_inexact).count())?;
        self.c.far_rows += u64::try_from(
            rows.iter()
                .filter(|r| r.t < (hour - 1) * HOUR_MS || r.t >= (hour + 1) * HOUR_MS)
                .count(),
        )?;
        self.spill.insert(
            hour,
            rows.iter()
                .filter(|r| r.t < hour * HOUR_MS)
                .copied()
                .collect(),
        );
        Ok(rows)
    }

    /// The statistics of one hour from its rows; the joined prints are given back.
    fn hour_stat(&mut self, hour: i64, rows: Vec<TradeRow>) -> Result<Prints> {
        let (rows, twice) = vendor_rows(rows);
        self.c.twice += twice;
        let p = vendor_prints(&rows)?;
        self.c.stats.insert(hour, HourStat::of(&rows, &p.px));
        Ok(p)
    }

    /// One read hour of a run into the detectors and its day.
    fn feed(&mut self, job: &Job, hour: i64, rows: Vec<TradeRow>) -> Result<()> {
        let inexact = rows.iter().any(|r| r.px_inexact);
        let p = self.hour_stat(hour, rows)?;
        // a file the vendor does not have is a hole unless the venue says nothing traded
        let traded = job
            .candles
            .is_none_or(|c| c.get(&hour).is_some_and(|x| x.size > 0));
        if self.c.no_file.contains(&hour) && traded {
            self.det.gap();
            self.level.gap();
            self.cut = true;
        }
        if p.t.is_empty() {
            return Ok(());
        }
        if std::mem::take(&mut self.cut) {
            self.resumed.extend(p.t.first());
        }
        let day = hour.div_euclid(24);
        let prices = f64s(&p.px);
        let (end, from) = ((hour + 1) * HOUR_MS, job.lo * DAY_MS);
        let (mut rows, mut moved, mut levels) = (Vec::new(), Vec::new(), Vec::new());
        self.det
            .day(&p.t, &prices, end, from, &mut rows, &mut moved);
        self.level.day(&p.t, &prices, end, from, &mut levels);
        // a day outside the blocks is warm-up: its blows and moves are not counted
        if (job.counted)(day) {
            self.c.rows.append(&mut rows);
            self.c.moved.append(&mut moved);
            self.c.levels.append(&mut levels);
        }
        let held = self.days.entry(day).or_insert_with(|| Day {
            prints: Prints::default(),
            bytes: 0,
            inexact: false,
        });
        held.inexact |= inexact;
        held.bytes += u64::try_from(p.t.len())?;
        append(&mut held.prints, p)
    }

    /// The days before `before` are written where a window of a moving print reads them, and dropped.
    fn settle(&mut self, job: &Job, before: i64) -> Result<()> {
        while let Some(e) = self.days.first_entry() {
            if *e.key() >= before {
                break;
            }
            let (day, held) = e.remove_entry();
            let (from, to) = (
                day * DAY_MS - AFTER_MS - RUN_TAIL_MS,
                (day + 1) * DAY_MS + PRE_MS + WARM,
            );
            let i = self.c.moved.partition_point(|&t| t < from);
            if self.c.moved.get(i).is_none_or(|&t| t >= to) {
                continue;
            }
            let trades = day_trades(&held.prints, day, held.inexact)
                .with_context(|| format!("{} {}", job.sym, date_of_day(day)))?;
            let meta = SrcMeta {
                size: held.bytes,
                mtime_s: 0,
                mtime_ns: 0,
            };
            job.store.write(job.sym, &date_of_day(day), &meta, &trades);
            self.c.have.insert(day);
            self.c.kept += 1;
        }
        Ok(())
    }

    fn run_of(&mut self, job: &Job, (first, last): (i64, i64)) -> Result<()> {
        self.det.gap();
        self.level.gap();
        self.cut = true;
        let tail = last + 1;
        let files: Vec<i64> = (first..=tail).collect();
        let (lo, hi) = (first * HOUR_MS, tail * HOUR_MS);
        let mut held: Vec<TradeRow> = Vec::new();
        let mut next = first;
        for chunk in files.chunks(AT_ONCE) {
            let got = job.vendor.files(job.sym, chunk)?;
            for (&h, body) in &got {
                self.c.asked += 1;
                let Some(body) = body else {
                    self.c.missing += 1;
                    self.c.no_file.insert(h);
                    continue;
                };
                let rows = self.decode(job, h, body)?;
                held.extend(rows.into_iter().filter(|r| r.t >= lo && r.t < hi));
                if h == tail {
                    self.tails.insert(h, body.clone());
                }
            }
            // an hour is complete once the file after it is read
            let Some(&done) = chunk.last() else {
                continue;
            };
            while next < done.min(tail) {
                let end = (next + 1) * HOUR_MS;
                let (now, later): (Vec<_>, Vec<_>) = held.into_iter().partition(|r| r.t < end);
                held = later;
                self.feed(job, next, now)?;
                next += 1;
            }
            self.settle(job, next.div_euclid(24) - 1)?;
        }
        Ok(())
    }

    /// Statistics for every hour of day `k` that has none yet.
    fn read_day(&mut self, job: &Job, k: i64) -> Result<()> {
        let need: Vec<i64> = (k * 24..(k + 1) * 24)
            .filter(|h| !self.c.stats.contains_key(h))
            .collect();
        if need.is_empty() {
            return Ok(());
        }
        let mut ask = BTreeSet::new();
        for &h in &need {
            for f in [h, h + 1] {
                // a file of which only the spill is wanted and is known is not asked again
                let known = f != h && self.spill.contains_key(&f);
                let held = self.tails.contains_key(&f) || self.c.no_file.contains(&f);
                if !known && !held {
                    ask.insert(f);
                }
            }
        }
        let ask: Vec<i64> = ask.into_iter().collect();
        let mut own: BTreeMap<i64, Vec<TradeRow>> = BTreeMap::new();
        for chunk in ask.chunks(AT_ONCE) {
            for (h, body) in job.vendor.files(job.sym, chunk)? {
                self.c.asked += 1;
                let Some(body) = body else {
                    self.c.missing += 1;
                    self.c.no_file.insert(h);
                    continue;
                };
                let rows = self.decode(job, h, &body)?;
                own.insert(h, rows);
                // the next day back ends in this file, the next day forward may start in it
                self.tails.insert(h, body);
            }
        }
        for &h in &need {
            let mut rows = match own.remove(&h) {
                Some(r) => r,
                None => match self.tails.get(&h) {
                    Some(body) => trades(body)?,
                    None => Vec::new(),
                },
            };
            rows.extend(self.spill.get(&(h + 1)).into_iter().flatten().copied());
            rows.retain(|r| r.t >= h * HOUR_MS && r.t < (h + 1) * HOUR_MS);
            self.hour_stat(h, rows)?;
        }
        Ok(())
    }

    /// Joined prints of day `k`; `None` = not every hour of it is read.
    fn prints_of(&self, k: i64) -> Option<u64> {
        (k * 24..(k + 1) * 24)
            .map(|h| self.c.stats.get(&h).map(|s| s.prints))
            .sum()
    }
}

/// The first minutes of the one-minute requests of a contract over the blocks, block by block.
pub fn pages_of(hourly: &Candles, blocks: &[Block]) -> Vec<i64> {
    blocks
        .iter()
        .flat_map(|b| minute_pages(&pair_hours(hourly, |d| (b.lo..b.hi).contains(&d))))
        .collect()
}

/// The minutes of the read hours against the venue's one-minute candles (PS-1516 point 3): one request per 1 000 minutes around the hours whose hourly candles span 5 %.
fn hold_minutes(job: &Job, c: &mut Coin, read: &BTreeSet<i64>) -> Result<()> {
    let Some(hourly) = job.candles else {
        return Ok(());
    };
    let mut moved: BTreeSet<i64> = BTreeSet::new();
    moved.extend(c.level_moved.iter().map(|t| t.div_euclid(MINUTE_MS)));
    let mut seen = i64::MIN;
    for start in pages_of(hourly, job.blocks) {
        let page = candles::minutes(job.sym, job.candle_dir, start, job.tmp)?;
        for (&m, candle) in &page {
            let hour = m.div_euclid(60);
            let day = hour.div_euclid(24);
            // the first minute of a page is the close before the next one only
            if m <= seen || m == start || !read.contains(&hour) || !(job.counted)(day) {
                continue;
            }
            seen = m;
            let tape = c.stats.get(&hour).and_then(|s| {
                let at = usize::try_from(m.rem_euclid(60)).ok()?;
                s.minutes.get(at).copied().flatten()
            });
            let before = page.get(&(m - 1)).map(|p| p.close);
            let row = MinuteRow {
                minute: m,
                named: spans(&page, m),
                holed: holed(tape.as_ref(), candle, before, c.no_file.contains(&hour)),
                blow: moved.contains(&m),
            };
            let held = c.held.entry(day).or_default();
            if row.named {
                held.named += 1;
                held.named_holed += u64::from(row.holed);
                held.named_no_blow += u64::from(!row.blow);
            } else {
                held.other += 1;
                held.other_holed += u64::from(row.holed);
            }
            if row.named || row.holed {
                c.minutes.push(row);
            }
        }
    }
    Ok(())
}

/// The whole pass over one contract.
pub fn read(job: &Job) -> Result<Coin> {
    let mut s = State {
        c: Coin::default(),
        det: Detector::default(),
        level: LevelScan::new(LEVEL),
        days: BTreeMap::new(),
        spill: BTreeMap::new(),
        tails: BTreeMap::new(),
        cut: true,
        resumed: Vec::new(),
    };
    let read = read_set(job.candles, job.counted, (job.lo, job.hi), job.hours);
    for run in runs(&read) {
        s.run_of(job, run)?;
    }
    s.settle(job, i64::MAX)?;
    s.c.level_moved = std::mem::take(&mut s.level.moved)
        .into_iter()
        .filter(|t| (job.counted)(t.div_euclid(DAY_MS)))
        .collect();
    hold_minutes(job, &mut s.c, &read)?;
    let blow_days: BTreeSet<i64> = s.c.levels.iter().map(|r| r.t.div_euclid(DAY_MS)).collect();
    for d in blow_days {
        for k in (d - STEP_BACK..d).rev().filter(|k| k * 24 >= job.hours.0) {
            s.read_day(job, k)?;
            if s.prints_of(k).is_some_and(|n| n >= STEP_PRINTS) {
                break;
            }
        }
    }
    s.c.after_gap = u64::try_from(
        s.resumed
            .iter()
            .filter(|&&r| {
                let i = s.c.moved.partition_point(|&t| t < r);
                s.c.moved.get(i).is_some_and(|&t| t - r <= PRE_MS)
            })
            .count(),
    )?;
    Ok(s.c)
}
