//! `book stophole` (TK-1125, H-506, protocol PS-1512 part A, the gate): the price our size gets on our own side at 0 - 5 s after our stop
//! or MACD exit order arrives, and the word of the gate's four delays. No rule, no choice of a delay.
//!
//! The firing print of a stored lot is rebuilt from the tape and kept only when the engine's fill from it (the first print of our side from
//! the print + 4 ms) is the stored `t_out_ms`: a stop fires at a print at or through the stop of `rr-lots.tsv`, a MACD exit at the close of
//! a bar of `BarSignals`. The order arrives 4 ms later. Four rows of the price at arrival + delay:
//! `first` (the base) the first book stamped at or after it, walked with the whole size; `print` (the second row) the price of the first print
//! of our side at or after it; beside them `before`, the last book at or before it (the stored walk's reader, whose price at the walk's
//! moment must be `old_px`: the gate), and `cap`, the first book with its levels beyond that print gone (the stored own-side convention).
//! The word is read on all stops, never picked by the stored price.
//!
//! Owner: «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть» · «пока продолжай покать перекапывать».

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::risktables::par_map;
use super::stopat::{self, HOW_STOP};
use super::store::{self, LevelAsk};
use super::walk::{self, read_fills, Books, Lot, Status, MAKER_BPS, MAX_AGE_MS, TAKER_BPS};
use super::{pipeline, tsv, Book, HOUR_MS};
use crate::wickentry::macd::{BarSignals, MacdCfg, MacdMemo};
use crate::wickentry::retune::natr::Rng;
use crate::wickentry::walk::{exit_side_ok, stop_hit, taker_fill_at_bm, TakerFill};
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;

/// The delays after the order's arrival, ms.
const DELAYS: [i64; 10] = [0, 10, 25, 50, 100, 250, 500, 1_000, 2_000, 5_000];
/// The times of a lot: the stored walk's moment, then the delays.
const TIMES: usize = DELAYS.len() + 1;
/// The place of the delay 0 (the arrival) in the times.
const ARRIVAL: usize = 1;
/// The rows of the price (module doc).
const ROWS: [&str; 4] = ["first", "print", "before", "cap"];
const FIRST: usize = 0;
const PRINT: usize = 1;
const BEFORE: usize = 2;
const CAP: usize = 3;
/// The delays the word is read on, ms (PS-1512).
const WORD_DELAYS: [i64; 4] = [10, 25, 50, 100];
/// A gain of the best word delay under this, $, is no hole.
const WORD_USD: f64 = 100.0;
/// The share of the stops with an unknown book above which the gate is not read.
const MAX_UNKNOWN: f64 = 0.15;
/// 1 Oct 2026, the first day; the blocks are 3 days.
const FIRST_DAY: i64 = 20_727;
const BLOCKS: usize = 27;
const DRAWS: usize = 4_000;
const SEED: u64 = 1125;
/// a next hour is loaded when a query is this close to the end of its hour, ms
const HOUR_EDGE_MS: i64 = 30_000;
/// The widths beyond the stop level whose resting $ is counted, %.
const WIDTHS_PCT: [f64; 3] = [0.1, 0.2, 0.4];
/// the exit by the signal in this cell
const HOW_MACD: u8 = 30;
const CELL: u32 = 1504;
/// A step of the day before under this share of the price is a fine one.
const FINE_CUT: f64 = 1e-4;
/// A stop fired this soon after the fill, ms.
const FAST_MS: i64 = 10;
/// `rr-lots.tsv` rounds the stop's percent to 4 decimals: the level is this much loose.
const LEVEL_SLACK: f64 = 1e-6;
const BEFORE_MS: i64 = 3_600_000;
const AFTER_MS: i64 = 600_000;
const DAY_MS: i64 = 86_400_000;
/// 18 Dec 2026, the last day whose tape and book may be opened
const LAST_DAY: i64 = 20_805;

pub struct Args {
    pub runs: Vec<PathBuf>,
    /// the stored `book walk` table of the same fills
    pub walk: PathBuf,
    pub store: pipeline::Opts,
    pub tape: PathBuf,
    /// `sym day step` files
    pub steps: Vec<PathBuf>,
    /// the cell's Extras, as its `cells.in` name after the first `;`
    pub keys: String,
    pub grid_mo: String,
    pub skip: Vec<String>,
    pub out: PathBuf,
    pub threads: usize,
}

/// The prints of one coin.
pub struct Tape<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub bm: &'a [bool],
}

/// The print that fired an exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fired {
    pub t: i64,
    /// it is the first print (or bar) the rule fires on after the fill; false = a later one gave the stored fill
    pub first: bool,
    /// a MACD exit whose bar was proved over only by a print later than the order's arrival
    pub late: bool,
}

/// The fill of an order sent at print `k` with `lat` ms of delay: the first print of our side from it.
fn fill_at(tape: &Tape<'_>, k: usize, sd: f64, lat: i64) -> Option<i64> {
    let tf = TakerFill {
        delay_ms: lat,
        slip: 0.0,
        standing: false,
    };
    taker_fill_at_bm(tape.t, tape.p, k, sd, &tf, Some(tape.bm))
        .and_then(|f| tape.t.get(f.0).copied())
}

/// The stop's firing print: at or through `level`, from the fill print `t_in` on, whose fill is `t_out`.
pub fn stop_fired(
    tape: &Tape<'_>,
    t_in: i64,
    t_out: i64,
    sd: f64,
    level: f64,
    lat: i64,
) -> Option<Fired> {
    let loose = level * (1.0 + sd * LEVEL_SLACK);
    let from = tape.t.partition_point(|&t| t < t_in);
    let mut first = true;
    for (k, (&t, &p)) in tape.t.iter().zip(tape.p).enumerate().skip(from) {
        if t > t_out {
            break;
        }
        if !stop_hit(sd, loose, p) {
            continue;
        }
        if fill_at(tape, k, sd, lat) == Some(t_out) {
            return Some(Fired {
                t,
                first,
                late: false,
            });
        }
        first = false;
    }
    None
}

/// The signal's firing bar (its close) after the fill whose fill is `t_out`.
pub fn signal_fired(tape: &Tape<'_>, l: &Lot, cfg: &MacdCfg) -> Option<Fired> {
    let sd = f64::from(l.sd);
    let ie = tape.t.partition_point(|&t| t < l.t_in);
    let mut memo = MacdMemo::default();
    let mut bars = BarSignals::new(tape.t, tape.p, ie, sd, cfg, &mut memo)?;
    let mut first = true;
    while let Some(b) = bars.next(tape.t, tape.p) {
        let arrive = b.t.saturating_add(cfg.lat_ms);
        if arrive > l.t_out {
            break;
        }
        if !b.broke || b.t <= l.t_in {
            continue;
        }
        let from = tape.t.partition_point(|&t| t < arrive).max(b.kc);
        let own = (from..tape.t.len()).find(|&k| exit_side_ok(Some(tape.bm), k, sd));
        if own.and_then(|k| tape.t.get(k).copied()) == Some(l.t_out) {
            return Some(Fired {
                t: b.t,
                first,
                late: tape.t.get(b.kc).is_some_and(|&t| t > arrive),
            });
        }
        first = false;
    }
    None
}

/// The price `y` % beyond the stop level: under it for a long's sale, above it for a short's buy.
pub fn bound(sd: i8, stop: f64, y: f64) -> f64 {
    stop * (1.0 - f64::from(sd) * y / 100.0)
}

/// Whether `usd` is more than all the stored depth (the widest band) of the side the order takes.
pub fn over_depth(book: &Book, sd: i8, coins: f64) -> bool {
    let (top, depth) = if sd > 0 {
        (book.bid, &book.b)
    } else {
        (book.ask, &book.a)
    };
    coins * top > depth.last().copied().unwrap_or(0.0)
}

/// What the stored walk holds of a lot.
#[derive(Clone, Copy, Debug)]
struct Stored {
    walked: bool,
    old: Option<f64>,
    own: Option<f64>,
    tape: Option<f64>,
}

type Key = (usize, String, String, String, String, i8, i64);

fn key_of(l: &Lot) -> Key {
    (
        l.file,
        l.phase.clone(),
        l.coin.clone(),
        l.pos.clone(),
        l.lot.clone(),
        l.sd,
        l.t_in,
    )
}

fn read_walk(path: &Path) -> Result<HashMap<Key, Stored>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "file", "cell", "phase", "coin", "pos", "lot", "sd", "t_in_ms", "status", "old_px",
            "own_px", "tape_px",
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [file, cell, phase, coin, pos, lot, sd, t_in, status, old, own, last] =
            tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(cell)? != CELL {
            continue;
        }
        let key = (
            tsv::parse(file)?,
            phase.into(),
            coin.into(),
            pos.into(),
            lot.into(),
            tsv::parse(sd)?,
            tsv::parse(t_in)?,
        );
        let s = Stored {
            walked: status == "walked",
            old: old.parse().ok(),
            own: own.parse().ok(),
            tape: last.parse().ok(),
        };
        ensure!(
            out.insert(key, s).is_none(),
            "{}: a lot twice",
            path.display()
        );
    }
    Ok(out)
}

type StopKey = (usize, String, String, String, i8, i64);

/// The stop's distance, % of the position's entry, of every lot of `rr-lots.tsv`.
fn read_stops(runs: &[PathBuf]) -> Result<HashMap<StopKey, f64>> {
    let mut out = HashMap::new();
    for (file, run) in runs.iter().enumerate() {
        let path = run.join("rr-lots.tsv");
        let (head, lines) = tsv::open(&path)?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "coin", "pos", "sd", "t_in_ms", "r_pct"],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, pos, sd, t_in, r] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != CELL {
                continue;
            }
            let key = (
                file,
                phase.into(),
                coin.into(),
                pos.into(),
                tsv::parse(sd)?,
                tsv::parse(t_in)?,
            );
            out.insert(key, tsv::parse(r)?);
        }
    }
    Ok(out)
}

/// (coin, UTC day) -> the price step.
type Steps = HashMap<(String, i64), f64>;

fn read_steps(files: &[PathBuf]) -> Result<Steps> {
    let mut out = Steps::new();
    for p in files {
        let text = std::fs::read_to_string(p).with_context(|| format!("read {}", p.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                anyhow::bail!("{}: not `sym day step`: {line}", p.display());
            };
            out.insert((sym.to_string(), tsv::parse(day)?), tsv::parse(step)?);
        }
    }
    Ok(out)
}

/// Fine = the step of the day before (the day's own where there is none) under `FINE_CUT` of the price; `None` = no step.
fn fine(steps: &Steps, coin: &str, day: i64, price: f64) -> Option<bool> {
    steps
        .get(&(coin.to_string(), day - 1))
        .or_else(|| steps.get(&(coin.to_string(), day)))
        .map(|s| s / price < FINE_CUT)
}

/// A lot with its moments.
#[derive(Clone, Debug)]
struct Moment {
    lot: Lot,
    stored: Stored,
    fired: Fired,
    arrive: i64,
    stop: Option<f64>,
    fine: Option<bool>,
    /// (time, price) of the first print of our side at or after each time
    prints: [Option<(i64, f64)>; TIMES],
}

impl Moment {
    /// the query of time `k`: the stored walk's moment, then the delays after the arrival
    fn at(&self, k: usize) -> i64 {
        k.checked_sub(1)
            .and_then(|i| DELAYS.get(i))
            .map_or(self.lot.t_out, |d| self.arrive + d)
    }

    fn how(&self) -> &'static str {
        if self.lot.how == HOW_STOP {
            "stop"
        } else {
            "macd"
        }
    }
}

fn label(k: usize) -> String {
    k.checked_sub(1)
        .and_then(|i| DELAYS.get(i))
        .map_or_else(|| "walk".to_string(), ToString::to_string)
}

fn put_opt(out: &mut String, v: Option<f64>) {
    out.push('\t');
    if let Some(v) = v {
        let _ = write!(out, "{v}");
    }
}

/// The lots of the cell that left by the stop or the signal, each with its firing print; the lots whose print is not found, named.
fn moments(args: &Args, cfg: &MacdCfg) -> Result<(Vec<Moment>, Vec<String>)> {
    let fills: Vec<PathBuf> = args.runs.iter().map(|r| r.join("fills.tsv")).collect();
    let all = read_fills(&fills, &[CELL])?;
    let stops = read_stops(&args.runs)?;
    let walked = read_walk(&args.walk)?;
    let steps = read_steps(&args.steps)?;
    let offsets = stopat::offsets(&args.grid_mo)?;
    // the entry of a position: by the filled $
    let pos = |l: &Lot| (l.file, l.job.clone(), l.coin.clone(), l.pos.clone(), l.sd);
    let mut entry: HashMap<_, (f64, f64)> = HashMap::new();
    for l in &all {
        let e = entry.entry(pos(l)).or_default();
        e.0 += l.p_in * l.notional();
        e.1 += l.notional();
    }
    let mut by: BTreeMap<String, Vec<Lot>> = BTreeMap::new();
    for l in all {
        if (l.how == HOW_STOP || l.how == HOW_MACD) && !args.skip.contains(&l.coin) {
            by.entry(l.coin.clone()).or_default().push(l);
        }
    }
    let coins: Vec<(String, Vec<Lot>)> = by.into_iter().collect();
    let done = par_map(&coins, args.threads, |(coin, lots)| -> Result<_> {
        let mut tape = CoinTape::with_last_day(&args.tape, coin, LAST_DAY);
        let mut lots: Vec<&Lot> = lots.iter().collect();
        lots.sort_by_key(|l| l.t_in);
        let (mut out, mut lost) = (Vec::new(), Vec::new());
        for l in lots {
            let (slice, _, bm) = tape.slice_usd_bm(l.t_in - BEFORE_MS, l.t_out + AFTER_MS, l.t_in);
            ensure!(
                slice.ok && !slice.t.is_empty(),
                "{coin} at {}: no tape",
                l.t_in
            );
            let p: Vec<f64> = slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
            let prints = Tape {
                t: &slice.t,
                p: &p,
                bm: &bm,
            };
            let mut stop = None;
            let fired = if l.how == HOW_STOP {
                let r = stops
                    .get(&(
                        l.file,
                        l.phase.clone(),
                        l.coin.clone(),
                        l.pos.clone(),
                        l.sd,
                        l.t_in,
                    ))
                    .with_context(|| format!("{coin} at {}: a stop not in rr-lots", l.t_in))?;
                let (pv, v) = entry
                    .get(&pos(l))
                    .copied()
                    .with_context(|| format!("{coin}: no entry"))?;
                let sd = f64::from(l.sd);
                let level = pv / v * (1.0 - sd * r / 100.0);
                stop = Some(level);
                stop_fired(&prints, l.t_in, l.t_out, sd, level, cfg.lat_ms)
            } else {
                let mut own = *cfg;
                own.off_ms = *offsets
                    .get(&l.phase)
                    .with_context(|| format!("--grid-mo lacks the grid {}", l.phase))?;
                signal_fired(&prints, l, &own)
            };
            let Some(fired) = fired else {
                lost.push(format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    l.file, l.coin, l.pos, l.how, l.t_in, l.t_out, l.p_out
                ));
                continue;
            };
            let stored = *walked
                .get(&key_of(l))
                .with_context(|| format!("{coin} at {}: not in the walk", l.t_in))?;
            let arrive = fired.t + cfg.lat_ms;
            let mut m = Moment {
                arrive,
                fine: fine(&steps, coin, l.t_in.div_euclid(DAY_MS), l.p_in),
                lot: l.clone(),
                stored,
                fired,
                stop,
                prints: [None; TIMES],
            };
            let sd = f64::from(l.sd);
            for k in 0..TIMES {
                let from = prints.t.partition_point(|&t| t < m.at(k));
                let own = (from..prints.t.len()).find(|&i| exit_side_ok(Some(prints.bm), i, sd));
                let price =
                    own.and_then(|i| prints.t.get(i).copied().zip(prints.p.get(i).copied()));
                if let Some(slot) = m.prints.get_mut(k) {
                    *slot = price;
                }
            }
            out.push(m);
        }
        Ok((out, lost))
    });
    let (mut out, mut lost) = (Vec::new(), Vec::new());
    for d in done {
        let (m, l) = d?;
        out.extend(m);
        lost.extend(l);
    }
    Ok((out, lost))
}

/// The books of both readings at every time of every moment.
struct AllBooks {
    before: Books,
    first: Books,
}

/// All the books of all times in one pass over the hours, then the first book at or after each time (the next hour's file when the hour
/// ends before one).
fn books(args: &Args, moments: &[Moment]) -> Result<AllBooks> {
    let mut queries = Vec::new();
    for m in moments {
        for k in 0..TIMES {
            let t = m.at(k);
            ensure!(
                t.div_euclid(DAY_MS) <= LAST_DAY,
                "{} at {t}: after the last open day",
                m.lot.coin
            );
            let hour = t.div_euclid(HOUR_MS);
            queries.push((m.lot.coin.clone(), hour, t));
            let next = (hour + 1) * HOUR_MS;
            if next - t < HOUR_EDGE_MS && next.div_euclid(DAY_MS) <= LAST_DAY {
                queries.push((m.lot.coin.clone(), hour + 1, next));
            }
        }
    }
    let jobs = pipeline::jobs(queries.into_iter());
    let done = pipeline::pass(&jobs, &args.store)?;
    done.check()?;
    println!(
        "book stophole: {} coin-hours asked, {} fetched, {} without a file at the vendor",
        jobs.len(),
        done.fetched,
        done.hours.iter().filter(|h| h.status == "missing").count()
    );
    let mut before = Books::new();
    for (job, h) in jobs.iter().zip(&done.hours) {
        let coin = before.entry(job.coin.clone()).or_default();
        for a in &h.answers {
            coin.insert(a.t, a.book);
        }
    }
    let first_of = par_map(&jobs, args.threads, |job| -> Result<_> {
        let path = store::path(&args.store.store, &job.coin, job.hour)?;
        if !path.exists() {
            return Ok(Vec::new());
        }
        let mut out = store::Stored::open(&path)?.first_from(&job.queries)?;
        let next = store::path(&args.store.store, &job.coin, job.hour + 1)?;
        let edge = (job.hour + 1) * HOUR_MS;
        for a in &mut out {
            if a.book.is_some() || edge - a.t >= HOUR_EDGE_MS || !next.exists() {
                continue;
            }
            let later = store::Stored::open(&next)?.first_from(&[edge])?;
            a.book = later.first().and_then(|l| l.book).map(|b| Book {
                age: b.age + edge - a.t,
                ..b
            });
        }
        Ok(out)
    });
    let mut first = Books::new();
    for (job, d) in jobs.iter().zip(first_of) {
        let coin = first.entry(job.coin.clone()).or_default();
        for a in d? {
            coin.insert(a.t, a.book);
        }
    }
    Ok(AllBooks { before, first })
}

/// A bound asked of the store, with its place: (ask, moment, time, width).
type Asked = (LevelAsk, usize, usize, usize);

/// The $ to each width beyond the stop level in the base's book at every time of every stop: `[moment][time][width]`.
fn within_bounds(
    args: &Args,
    moments: &[Moment],
    at: &[Vec<[At; 4]>],
) -> Result<Vec<Vec<[Option<f64>; 3]>>> {
    let mut asks: BTreeMap<(&str, i64), Vec<Asked>> = BTreeMap::new();
    for (i, (m, list)) in moments.iter().zip(at).enumerate() {
        let Some(stop) = m.stop else { continue };
        for (k, rows) in list.iter().enumerate() {
            let Some(age) = rows.first().and_then(|a| a.age) else {
                continue;
            };
            let t = m.at(k) + age;
            for (w, &y) in WIDTHS_PCT.iter().enumerate() {
                let ask = LevelAsk {
                    t,
                    price: bound(m.lot.sd, stop, y),
                    bid: m.lot.sd > 0,
                };
                asks.entry((m.lot.coin.as_str(), t.div_euclid(HOUR_MS)))
                    .or_default()
                    .push((ask, i, k, w));
            }
        }
    }
    let hours: Vec<_> = asks.into_iter().collect();
    let done = par_map(&hours, args.threads, |((coin, hour), list)| -> Result<_> {
        let path = store::path(&args.store.store, coin, *hour)?;
        if !path.exists() {
            return Ok(Vec::new());
        }
        let mut list = list.clone();
        list.sort_by_key(|a| a.0.t);
        let only: Vec<LevelAsk> = list.iter().map(|a| a.0).collect();
        let usd = store::Stored::open(&path)?.bound_usd(&only)?;
        Ok(list
            .iter()
            .zip(usd)
            .map(|(a, u)| (a.1, a.2, a.3, u))
            .collect::<Vec<_>>())
    });
    let mut out = vec![vec![[None; 3]; TIMES]; moments.len()];
    for d in done {
        for (i, k, w, u) in d? {
            if let Some(slot) = out
                .get_mut(i)
                .and_then(|m| m.get_mut(k))
                .and_then(|t| t.get_mut(w))
            {
                *slot = u;
            }
        }
    }
    Ok(out)
}

/// What a lot gets at one time in one row.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub status: Status,
    /// ms from the book's stamp to the time (`before`), from the time to the book's stamp (`first`, `cap`) or to the print (`print`)
    pub age: Option<i64>,
    pub px: Option<f64>,
    pub best: Option<f64>,
    pub over: bool,
}

impl At {
    const NONE: At = At {
        status: Status::NoAnswer,
        age: None,
        px: None,
        best: None,
        over: false,
    };
}

/// The prices of every lot at every time in every row, through `walk`: lots of a position that leave together are one order.
fn prices(moments: &[Moment], books: &AllBooks) -> Vec<Vec<[At; 4]>> {
    let mut out: Vec<Vec<[At; 4]>> = vec![vec![[At::NONE; 4]; TIMES]; moments.len()];
    for k in 0..TIMES {
        let lots: Vec<Lot> = moments
            .iter()
            .map(|m| {
                let mut l = m.lot.clone();
                l.t_out = m.at(k);
                l
            })
            .collect();
        let mut coins: HashMap<(usize, &str, &str, i8, i64), f64> = HashMap::new();
        for l in &lots {
            *coins
                .entry((l.file, &l.coin, &l.pos, l.sd, l.t_out))
                .or_default() += l.notional() / l.p_in;
        }
        let caps: Vec<Option<f64>> = moments
            .iter()
            .map(|m| m.prints.get(k).copied().flatten().map(|p| p.1))
            .collect();
        let first = walk::walk(&lots, &books.first, 0, MAX_AGE_MS);
        let before = walk::walk(&lots, &books.before, 0, MAX_AGE_MS);
        let cap = walk::walk_capped(&lots, &books.first, 0, MAX_AGE_MS, &caps);
        for (i, (l, m)) in lots.iter().zip(moments).enumerate() {
            let size = coins
                .get(&(l.file, l.coin.as_str(), l.pos.as_str(), l.sd, l.t_out))
                .copied()
                .unwrap_or(0.0);
            let of = |books: &Books, w: Option<&walk::Walked>| {
                let book = books
                    .get(&l.coin)
                    .and_then(|m| m.get(&l.t_out))
                    .and_then(Option::as_ref);
                w.map_or(At::NONE, |w| At {
                    status: w.status,
                    age: w.age.or_else(|| book.map(|b| b.age)),
                    px: w.real.map(|r| r.0),
                    best: book.map(|b| if l.sd > 0 { b.bid } else { b.ask }),
                    over: book.is_some_and(|b| over_depth(b, l.sd, size)),
                })
            };
            let print = m.prints.get(k).copied().flatten();
            let mut rows = [At::NONE; 4];
            for (r, slot) in rows.iter_mut().enumerate() {
                *slot = match r {
                    FIRST => of(&books.first, first.get(i)),
                    PRINT => print.map_or(At::NONE, |(t, p)| At {
                        status: Status::Walked,
                        age: Some(t - l.t_out),
                        px: Some(p),
                        best: None,
                        over: false,
                    }),
                    BEFORE => of(&books.before, before.get(i)),
                    CAP => of(&books.first, cap.get(i)),
                    _ => At::NONE,
                };
            }
            if let Some(slot) = out.get_mut(i).and_then(|m| m.get_mut(k)) {
                *slot = rows;
            }
        }
    }
    out
}

/// The row of one lot in the summary.
#[derive(Clone, Debug)]
pub struct Rec {
    pub stop: bool,
    pub sd: i8,
    pub day: i64,
    pub fine: Option<bool>,
    pub fast: bool,
    pub notional: f64,
    pub p_in: f64,
    pub level: Option<f64>,
    /// the stored exit (`own_px`)
    pub own: Option<f64>,
    /// `[time][row]`
    pub px: Vec<[Option<f64>; 4]>,
}

impl Rec {
    /// $ this lot gains at price `px` over price `base`.
    fn gain(&self, px: f64, base: f64) -> f64 {
        self.notional * f64::from(self.sd) * (px - base) / self.p_in
    }

    fn price(&self, time: usize, row: usize) -> Option<f64> {
        self.px
            .get(time)
            .and_then(|r| r.get(row))
            .copied()
            .flatten()
    }

    /// Every row at every time.
    fn known(&self) -> bool {
        self.px.len() == TIMES && self.px.iter().all(|r| r.iter().all(Option::is_some))
    }

    /// The present exit ends in plus after the fees.
    fn plus(&self) -> bool {
        self.own.is_some_and(|own| {
            f64::from(self.sd) * (own - self.p_in) / self.p_in * 1e4 > MAKER_BPS + TAKER_BPS
        })
    }

    fn block(&self) -> usize {
        usize::try_from((self.day - FIRST_DAY).div_euclid(3))
            .unwrap_or(0)
            .min(BLOCKS - 1)
    }
}

/// The value at the share `q` of a sorted list (nearest rank).
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    let rank = q * count(n);
    let mut i = 0;
    while i + 1 < n && count(i + 1) < rank {
        i += 1;
    }
    sorted.get(i).copied().unwrap_or(f64::NAN)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The sum of the lowest share `q` (at least one) of a sorted list.
fn tail_sum(sorted: &[f64], q: f64) -> f64 {
    let take = (count(sorted.len()) * q).ceil().max(1.0);
    sorted
        .iter()
        .enumerate()
        .take_while(|(i, _)| count(*i) < take)
        .map(|(_, v)| v)
        .sum()
}

/// The 95 % band of a sum over 3-day blocks: the blocks drawn with replacement.
pub fn band(blocks: &[f64]) -> (f64, f64) {
    let mut rng = Rng(SEED);
    let mut sums: Vec<f64> = (0..DRAWS)
        .map(|_| {
            (0..blocks.len())
                .map(|_| blocks.get(rng.below(blocks.len())).copied().unwrap_or(0.0))
                .sum()
        })
        .collect();
    sums.sort_by(f64::total_cmp);
    (quantile(&sums, 0.025), quantile(&sums, 0.975))
}

/// The gain of one row and time over its arrival, per lot, summed over the grids by block: (sum, low, high).
fn gain_band(of: &[&Rec], row: usize, time: usize, grids: f64) -> (f64, f64, f64) {
    let mut blocks = vec![0.0; BLOCKS];
    for r in of {
        let (Some(px), Some(base)) = (r.price(time, row), r.price(ARRIVAL, row)) else {
            continue;
        };
        if let Some(b) = blocks.get_mut(r.block()) {
            *b += r.gain(px, base) / grids;
        }
    }
    let (lo, hi) = band(&blocks);
    (blocks.iter().sum(), lo, hi)
}

type Slice = (&'static str, &'static str, fn(&Rec) -> bool);

const SLICES: [Slice; 10] = [
    ("stop", "all", |r| r.stop),
    ("stop", "long", |r| r.stop && r.sd > 0),
    ("stop", "short", |r| r.stop && r.sd < 0),
    ("stop", "fine", |r| r.stop && r.fine == Some(true)),
    ("stop", "coarse", |r| r.stop && r.fine == Some(false)),
    ("stop", "within10ms", |r| r.stop && r.fast),
    ("stop", "later", |r| r.stop && !r.fast),
    ("macd", "all", |r| !r.stop),
    ("macd", "plus", |r| !r.stop && r.plus()),
    ("macd", "minus", |r| !r.stop && !r.plus()),
];

/// `curve.tsv`: per row, slice and time the $ against the same row's arrival (with its band), against the stop level and against the stored
/// exit (sum over the grids / `grids`) over the lots known in every row at every time, and the quartiles, the worst 5 % and the share worse
/// or better than at the arrival of the single lots.
pub fn curve(recs: &[Rec], grids: f64) -> String {
    let mut out = String::from(
        "row\tkind\tslice\ttime_ms\tlots\tusd_vs_arrival\tlo\thi\tusd_vs_level\tusd_vs_stored\tq25\tmed\tq75\tp05\tworst5_sum\tworse_pct\tbetter_pct\n",
    );
    for (r, row) in ROWS.iter().enumerate() {
        for (kind, slice, keep) in SLICES {
            let of: Vec<&Rec> = recs.iter().filter(|x| keep(x) && x.known()).collect();
            let share = |x: f64| 100.0 * x / count(of.len().max(1));
            for k in 0..TIMES {
                let mut ar = Vec::new();
                let (mut level, mut stored) = (0.0, 0.0);
                let (mut worse, mut better) = (0.0, 0.0);
                for x in &of {
                    let (Some(px), Some(base)) = (x.price(k, r), x.price(ARRIVAL, r)) else {
                        continue;
                    };
                    ar.push(x.gain(px, base));
                    level += x.level.map_or(0.0, |l| x.gain(px, l));
                    stored += x.own.map_or(0.0, |own| x.gain(px, own));
                    let moved = f64::from(x.sd) * (px - base) / base;
                    worse += f64::from(u8::from(moved < -1e-12));
                    better += f64::from(u8::from(moved > 1e-12));
                }
                let (sum, lo, hi) = gain_band(&of, r, k, grids);
                ar.sort_by(f64::total_cmp);
                let _ = write!(
                    out,
                    "{row}\t{kind}\t{slice}\t{}\t{}\t{sum:.3}\t{lo:.3}\t{hi:.3}\t{:.3}\t{:.3}",
                    label(k),
                    of.len(),
                    level / grids,
                    stored / grids
                );
                for q in [0.25, 0.5, 0.75, 0.05] {
                    let _ = write!(out, "\t{:.5}", quantile(&ar, q));
                }
                let _ = writeln!(
                    out,
                    "\t{:.3}\t{:.2}\t{:.2}",
                    tail_sum(&ar, 0.05) / grids,
                    share(worse),
                    share(better)
                );
            }
        }
    }
    out
}

/// PS-1512 A on one row: the best of the word delays (sum, low, high) over all stops, and whether it is a hole.
pub fn best_of(of: &[&Rec], row: usize, grids: f64) -> (i64, f64, f64, f64, bool) {
    let mut best = (0, f64::NEG_INFINITY, f64::NAN, f64::NAN);
    for (k, &d) in DELAYS.iter().enumerate() {
        if !WORD_DELAYS.contains(&d) {
            continue;
        }
        let (sum, lo, hi) = gain_band(of, row, k + 1, grids);
        if sum > best.1 {
            best = (d, sum, lo, hi);
        }
    }
    (
        best.0,
        best.1,
        best.2,
        best.3,
        best.1 > WORD_USD && best.2 > 0.0,
    )
}

/// `main.tsv`: the gate's word, all stops, the base and the second row.
pub fn word(recs: &[Rec], grids: f64) -> String {
    let stops = recs.iter().filter(|r| r.stop).count();
    let of: Vec<&Rec> = recs.iter().filter(|r| r.stop && r.known()).collect();
    let unknown = 1.0 - count(of.len()) / count(stops.max(1));
    let mut out = String::from("row\ttime_ms\tstops\tsum_usd\tlo\thi\n");
    let mut holes = 0;
    for r in [FIRST, PRINT] {
        let row = ROWS.get(r).copied().unwrap_or("");
        for (k, &d) in DELAYS.iter().enumerate() {
            if WORD_DELAYS.contains(&d) {
                let (sum, lo, hi) = gain_band(&of, r, k + 1, grids);
                let _ = writeln!(out, "{row}\t{d}\t{}\t{sum:.3}\t{lo:.3}\t{hi:.3}", of.len());
            }
        }
        let (d, sum, lo, hi, hole) = best_of(&of, r, grids);
        holes += u8::from(hole);
        let _ = writeln!(
            out,
            "{row}\tbest={d}\t{}\t{sum:.3}\t{lo:.3}\t{hi:.3}",
            of.len()
        );
    }
    let said = if unknown > MAX_UNKNOWN {
        "not read"
    } else if holes == 2 {
        "a hole"
    } else {
        "no hole"
    };
    let _ = writeln!(out, "word\t{said}\tunknown_pct\t{:.2}\t\t", 100.0 * unknown);
    out
}

fn moments_tsv(moments: &[Moment]) -> String {
    let mut out = String::from("file\tphase\tcoin\tpos\tlot\tsd\thow\tt_in_ms\tfired_ms\tarrive_ms\twalk_ms\tfirst\tlate_bar\tfine\tnotional_usd\tp_in\tstop_px\told_px\town_px\ttape_px\n");
    for m in moments {
        let l = &m.lot;
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.file,
            l.phase,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            m.how(),
            l.t_in,
            m.fired.t,
            m.arrive,
            l.t_out,
            u8::from(m.fired.first),
            u8::from(m.fired.late),
            m.fine.map_or(String::new(), |f| u8::from(f).to_string()),
            l.notional(),
            l.p_in
        );
        for v in [m.stop, m.stored.old, m.stored.own, m.stored.tape] {
            put_opt(&mut out, v);
        }
        out.push('\n');
    }
    out
}

fn prices_tsv(moments: &[Moment], at: &[Vec<[At; 4]>], within: &[Vec<[Option<f64>; 3]>]) -> String {
    let mut out = String::from("file\tcoin\tpos\tlot\tt_in_ms\thow\trow\ttime_ms\tquery_ms\tstatus\tage\tpx\tbest\tover_depth\tusd_0.1\tusd_0.2\tusd_0.4\n");
    for (i, (m, list)) in moments.iter().zip(at).enumerate() {
        let l = &m.lot;
        for (k, rows) in list.iter().enumerate() {
            for (r, (a, row)) in rows.iter().zip(ROWS).enumerate() {
                let _ = write!(
                    out,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{row}\t{}\t{}\t{}\t{}",
                    l.file,
                    l.coin,
                    l.pos,
                    l.lot,
                    l.t_in,
                    m.how(),
                    label(k),
                    m.at(k),
                    a.status.name(),
                    a.age.map_or(String::new(), |v| v.to_string())
                );
                put_opt(&mut out, a.px);
                put_opt(&mut out, a.best);
                let _ = write!(out, "\t{}", u8::from(a.over));
                let usd = within
                    .get(i)
                    .and_then(|m| m.get(k))
                    .filter(|_| r == FIRST)
                    .copied()
                    .unwrap_or([None; 3]);
                for v in usd {
                    put_opt(&mut out, v);
                }
                out.push('\n');
            }
        }
    }
    out
}

/// Per row, kind and time: the lots by status, those whose size is over the stored depth, and the age quantiles of the known ones.
fn unknown_tsv(moments: &[Moment], at: &[Vec<[At; 4]>]) -> String {
    let mut out = String::from(
        "row\tkind\ttime_ms\tlots\twalked\tfrozen\tno_book\tno_answer\tover_depth\tage_med\tage_p90\tage_max\n",
    );
    for (r, row) in ROWS.iter().enumerate() {
        for kind in ["stop", "macd"] {
            for k in 0..TIMES {
                let of: Vec<&At> = moments
                    .iter()
                    .zip(at)
                    .filter(|(m, _)| m.how() == kind)
                    .filter_map(|(_, a)| a.get(k).and_then(|x| x.get(r)))
                    .collect();
                let n = |s: Status| of.iter().filter(|a| a.status == s).count();
                let mut ages: Vec<f64> =
                    of.iter().filter_map(|a| a.age).map(f64_from_i64).collect();
                ages.sort_by(f64::total_cmp);
                let _ = writeln!(
                    out,
                    "{row}\t{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    label(k),
                    of.len(),
                    n(Status::Walked),
                    n(Status::Frozen),
                    n(Status::NoBook),
                    n(Status::NoAnswer),
                    of.iter().filter(|a| a.over).count(),
                    quantile(&ages, 0.5),
                    quantile(&ages, 0.9),
                    ages.last().copied().unwrap_or(f64::NAN)
                );
            }
        }
    }
    out
}

/// The stored walk's moment in the `before` row against the stored `old_px`: (equal, the differences named).
fn gate(moments: &[Moment], at: &[Vec<[At; 4]>]) -> (usize, String) {
    let mut equal = 0;
    let mut out = String::from(
        "file\tcoin\tpos\tt_in_ms\tt_out_ms\tstored_walked\tmine\tstored_old_px\tmine_px\n",
    );
    for (m, a) in moments.iter().zip(at) {
        let Some(a) = a.first().and_then(|rows| rows.get(BEFORE)) else {
            continue;
        };
        let same = match (m.stored.walked, a.px, m.stored.old) {
            (true, Some(x), Some(y)) => (x - y).abs() <= y.abs() * 1e-12,
            (false, None, _) => true,
            _ => false,
        };
        if same {
            equal += 1;
        } else {
            let l = &m.lot;
            let _ = write!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                l.file,
                l.coin,
                l.pos,
                l.t_in,
                l.t_out,
                u8::from(m.stored.walked),
                a.status.name()
            );
            put_opt(&mut out, m.stored.old);
            put_opt(&mut out, a.px);
            out.push('\n');
        }
    }
    (equal, out)
}

pub fn run(args: &Args) -> Result<()> {
    let cfg = stopat::signal_cfg(&args.keys)?;
    let (moments, lost) = moments(args, &cfg)?;
    ensure!(!moments.is_empty(), "no moment");
    println!(
        "book stophole: {} lots with their firing print ({} stop, {} macd), {} without; later than the first firing {}, bar proved over after the arrival {}",
        moments.len(),
        moments.iter().filter(|m| m.stop.is_some()).count(),
        moments.iter().filter(|m| m.stop.is_none()).count(),
        lost.len(),
        moments.iter().filter(|m| !m.fired.first).count(),
        moments.iter().filter(|m| m.fired.late).count()
    );
    let books = books(args, &moments)?;
    let at = prices(&moments, &books);
    let within = within_bounds(args, &moments, &at)?;
    let (equal, named) = gate(&moments, &at);
    println!(
        "book stophole: gate: {equal} of {} lots at the walk's moment equal the stored price before the cap",
        moments.len()
    );
    let recs: Vec<Rec> = moments
        .iter()
        .zip(&at)
        .map(|(m, a)| Rec {
            stop: m.lot.how == HOW_STOP,
            sd: m.lot.sd,
            day: m.lot.t_in.div_euclid(DAY_MS),
            fine: m.fine,
            fast: m.fired.t - m.lot.t_in <= FAST_MS,
            notional: m.lot.notional(),
            p_in: m.lot.p_in,
            level: m.stop,
            own: m.stored.own.filter(|_| m.stored.walked),
            px: a.iter().map(|rows| rows.map(|a| a.px)).collect(),
        })
        .collect();
    let grids = count(args.runs.len().max(1));
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let lost = format!(
        "file\tcoin\tpos\thow\tt_in_ms\tt_out_ms\tp_out\n{}\n",
        lost.join("\n")
    );
    for (name, text) in [
        ("moments.tsv", moments_tsv(&moments)),
        ("lost.tsv", lost),
        ("gate.tsv", named),
        ("prices.tsv", prices_tsv(&moments, &at, &within)),
        ("unknown.tsv", unknown_tsv(&moments, &at)),
        ("curve.tsv", curve(&recs, grids)),
        ("main.tsv", word(&recs, grids)),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "stophole_tests.rs"]
mod tests;
