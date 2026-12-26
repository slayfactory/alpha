//! TK-1125 / H-597, `quiet-falls.md`: after the first return by a third of the way, does a fall on a quiet coin keep going back?
//! `blind` reads nothing after a send; `same` sets the tape's way against the quotes' on 1 - 10 November; `read` is the one pass of
//! the other days that both bars read. The tick store alone (no book, no vendor file) except in `same`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use crate::clock::colour::{bars, break_at, LIVE_SET};
use crate::clock::exit::{first_send, stop_send, Prints, FLIGHT_MS, NEWS_MS};

use super::data::{self, Quote, Stick, DAY_MS};
use super::enter::fall;
use super::flight::refused;
use super::fresh;
use super::marks::{self, Moment};
use super::stats::{self, Draws};

/// The border on the $ traded in the 24 h before the stick's start (the verifier's lower third of 1 - 10 November).
pub const BORDER: f64 = 55_969_438.0;
/// 1 October and 18 December 2026.
const OCT1: i64 = 20_727;
pub const DEC18: i64 = 20_805;
/// The tape's way starts here after the calling print's ms: its news (4) and our order's flight (4).
const START: i64 = 8;
const HORIZON: i64 = 10_000;
/// The entry order's life, live's.
const LIFE: i64 = 5_000;
/// The longest wait for live's colour; a limit exit's wait before the market.
pub(super) const COLOUR_CAP: i64 = 300_000;
pub(super) const LIMIT_WAIT: i64 = 10_000;
/// Prints read before a stick (the colour's warm-up is 40 x 104 bars of 0.25 s) and after a moment.
pub(super) const LEAD: i64 = 1_200_000;
pub(super) const TAIL: i64 = 400_000;
pub(super) const RISK: f64 = 5.0;
pub(super) const CAP: f64 = 500.0;
pub(super) const MAKER: f64 = 0.000_14;
pub(super) const TAKER: f64 = 0.000_35;
pub(super) const DEPOSIT: f64 = 500.0;
const DRAWS: usize = 2_000;
/// The four grids of live and the offset of the 0.25 s bars that replays each (`exit-clock.md`).
pub(super) const GRIDS: [(&str, i64); 4] = [("0", 125), ("250", 187), ("500", 0), ("750", 62)];

/// Entry and way out of the money rows; the first is the named one of bar 2.
const VARIANTS: [&str; 9] = [
    "limit at the extreme, live's exit",
    "limit at the extreme, market after 10 s",
    "limit at the extreme, limit after 10 s",
    "limit at the extreme, market after 60 s",
    "limit at the extreme, limit after 60 s",
    "limit at the touch, market after 10 s",
    "limit at the touch, limit after 10 s",
    "limit at the touch, market after 60 s",
    "limit at the touch, limit after 60 s",
];

pub fn other_day(day: i64) -> bool {
    (OCT1..=DEC18).contains(&day) && !fresh::day_in(day)
}

/// One moment of a stick: all of it is known at the send.
#[derive(Clone, Debug)]
pub(super) struct Mom {
    pub(super) coin: String,
    pub(super) day: i64,
    pub(super) d: i64,
    pub(super) ts: i64,
    pub(super) ref_p: i64,
    pub(super) ext: i64,
    /// the price step, percent
    pub(super) step: f64,
    pub(super) dayvol: f64,
    pub(super) new_coin: bool,
    /// the print that called it
    pub(super) p: i64,
    pub(super) kind3: bool,
    pub(super) first: bool,
}

impl Mom {
    pub(super) fn way(&self) -> f64 {
        f64_from_i64((self.ext - self.ref_p).abs()) / f64_from_i64(self.ref_p)
    }
    pub(super) fn fine(&self) -> bool {
        self.step < 0.01
    }
    pub(super) fn quiet(&self) -> bool {
        self.dayvol < BORDER
    }
    pub(super) fn fall(&self) -> bool {
        self.d < 0
    }
    fn key(&self) -> String {
        format!("{}|{}", self.coin, self.day)
    }
    fn hour(&self) -> i64 {
        self.ts.div_euclid(3_600_000)
    }
}

/// A coin's prints over one stick.
pub(super) struct Tape {
    pub(super) t: Vec<i64>,
    pub(super) p: Vec<f64>,
    pub(super) bm: Vec<bool>,
    pub(super) prints: Vec<data::Print>,
}

impl Tape {
    pub(super) fn load(tape: &mut CoinTape, a: i64, b: i64) -> Tape {
        let prints = data::tape(tape, a, b);
        Tape {
            t: prints.iter().map(|x| x.t).collect(),
            p: prints.iter().map(|x| f64_from_i64(x.p) * 1e-8).collect(),
            bm: prints.iter().map(|x| x.bm).collect(),
            prints,
        }
    }

    /// The index of the last print at or before `at` of the side (`bm` true = a sale, the bid).
    fn last(&self, at: i64, bm: bool) -> Option<f64> {
        let end = self.t.partition_point(|&t| t <= at);
        let k = (0..end).rev().find(|&k| self.bm.get(k) == Some(&bm))?;
        self.p.get(k).copied()
    }

    /// The mid of the last print of each side.
    pub(super) fn mid(&self, at: i64) -> Option<f64> {
        Some(0.5 * (self.last(at, false)? + self.last(at, true)?))
    }

    fn any(&self, at: i64) -> Option<f64> {
        let end = self.t.partition_point(|&t| t <= at);
        self.p.get(end.checked_sub(1)?).copied()
    }

    pub(super) fn view(&self) -> Prints<'_> {
        Prints {
            t: &self.t,
            p: &self.p,
            bm: &self.bm,
        }
    }
}

/// The path of the price after a moment, bps for our side.
#[derive(Clone, Copy, Debug)]
struct Path10 {
    /// the named one: mid of both sides' last prints, from `ts + 8` over 10 s
    mid: f64,
    /// the last print of any side, the same clock
    print: f64,
    /// the mid at the start over the extreme: the return already made
    done: f64,
    spread: f64,
}

fn bps(w: f64, a: f64, b: f64) -> f64 {
    w * (b / a - 1.0) * 1e4
}

fn path10(tape: &Tape, m: &Mom) -> Option<Path10> {
    let w = -f64_from_i64(m.d);
    let a = m.ts + START;
    let (m0, m1) = (tape.mid(a)?, tape.mid(a + HORIZON)?);
    Some(Path10 {
        mid: bps(w, m0, m1),
        print: bps(w, tape.any(a)?, tape.any(a + HORIZON)?),
        done: bps(w, f64_from_i64(m.ext) * 1e-8, m0),
        spread: (tape.last(a, false)? - tape.last(a, true)?) / m0 * 1e4,
    })
}

/// A lot, $: `pnl = way - cost - fee`.
#[derive(Clone, Copy, Debug, Default)]
struct Lot {
    t_in: i64,
    t_out: i64,
    usd: f64,
    pnl: f64,
    /// from our price to the mid when the way out was decided
    way: f64,
    /// from that mid to the price got
    cost: f64,
    fee: f64,
}

#[derive(Clone, Copy)]
pub(super) struct Entry {
    /// our side: +1 long
    pub(super) sd: f64,
    /// the print that filled
    pub(super) i: usize,
    pub(super) price: f64,
    pub(super) stop: f64,
    pub(super) usd: f64,
}

/// The post-only order at `level` $ sent at the moment: refused if the price is through it at its arrival, else filled by a print
/// strictly beyond within `LIFE`.
pub(super) fn enter(tape: &Tape, m: &Mom, level: i64, stop: f64) -> Option<Entry> {
    if refused(&tape.prints, m.d, level, m.ts) {
        return None;
    }
    let from = tape.t.partition_point(|&t| t < m.ts + FLIGHT_MS);
    let (i, _) = tape
        .prints
        .iter()
        .enumerate()
        .skip(from)
        .take_while(|(_, x)| x.t <= m.ts + FLIGHT_MS + LIFE)
        .find(|(_, x)| m.d * (x.p - level) > 0 && x.bm == (m.d < 0))?;
    let price = f64_from_i64(level) * 1e-8;
    let dist = (price - stop).abs() / price;
    Some(Entry {
        sd: -f64_from_i64(m.d),
        i,
        price,
        stop,
        usd: (RISK / (dist + MAKER + TAKER)).min(CAP),
    })
}

/// The lot's figures from a way out at `px`, decided at `t_dec`.
fn book_lot(tape: &Tape, e: &Entry, t_dec: i64, t_out: i64, px: f64, fee_out: f64) -> Option<Lot> {
    let size = e.usd / e.price;
    let mid = tape.mid(t_dec)?;
    let way = e.sd * (mid - e.price) * size;
    let cost = e.sd * (mid - px) * size;
    let fee = (MAKER * e.price + fee_out * px) * size;
    Some(Lot {
        t_in: *tape.t.get(e.i)?,
        t_out,
        usd: e.usd,
        pnl: way - cost - fee,
        way,
        cost,
        fee,
    })
}

/// The taker order sent at `send`.
fn market(tape: &Tape, e: &Entry, send: i64) -> Option<Lot> {
    let view = tape.view();
    let k = view
        .own_from(e.sd, send + FLIGHT_MS)
        .or_else(|| tape.t.len().checked_sub(1))?;
    book_lot(tape, e, send, *tape.t.get(k)?, *tape.p.get(k)?, TAKER)
}

pub(super) fn stop_of(tape: &Tape, e: &Entry) -> Option<i64> {
    let view = tape.view();
    let tf = *tape.t.get(e.i)?;
    stop_send(&view, view.stop_trigger(e.sd, e.stop, e.i), tf)
}

/// Out by a market order sent at `clock`, or by the stop if it leaves first.
fn by_clock(tape: &Tape, e: &Entry, stop: Option<i64>, clock: i64) -> Option<Lot> {
    market(tape, e, first_send(stop, clock).0)
}

/// Out by a post-only order on the far quote placed `hold` after the fill, `LIMIT_WAIT` to fill, then the market.
fn by_limit(tape: &Tape, e: &Entry, stop: Option<i64>, hold: i64) -> Option<Lot> {
    let placed = *tape.t.get(e.i)? + hold;
    if stop.is_some_and(|s| s <= placed) {
        return market(tape, e, stop?);
    }
    let long = e.sd > 0.0;
    let far = tape.last(placed, !long)?;
    let there = placed + FLIGHT_MS;
    let beyond = |p: f64| e.sd * (p - far) > far * 1e-9;
    if !tape.any(there).is_some_and(beyond) {
        let from = tape.t.partition_point(|&t| t < there);
        let filled = (from..tape.t.len())
            .take_while(|&k| tape.t.get(k).is_some_and(|&t| t <= placed + LIMIT_WAIT))
            .find(|&k| tape.bm.get(k) == Some(&!long) && tape.p.get(k).is_some_and(|&p| beyond(p)));
        if let Some(t) = filled.and_then(|k| tape.t.get(k).copied()) {
            if stop.is_none_or(|s| s > t) {
                return book_lot(tape, e, placed, t, far, MAKER);
            }
        }
    }
    by_clock(tape, e, stop, placed + LIMIT_WAIT)
}

/// Live's way out: the MACD colour on 0.25 s bars of the grid, or the stop. The flag: no turn inside the cap.
fn by_colour(tape: &Tape, e: &Entry, stop: Option<i64>, off: i64) -> Option<(Lot, bool)> {
    let tf = *tape.t.get(e.i)?;
    let b = bars(&tape.t, &tape.p, off, LIVE_SET, tf, tf + COLOUR_CAP);
    let turn = break_at(&b, off, e.sd, tf).filter(|&t| t <= tf + COLOUR_CAP);
    let send = turn.map_or(tf + COLOUR_CAP, |s| s.max(tf + NEWS_MS));
    Some((by_clock(tape, e, stop, send)?, turn.is_none()))
}

#[derive(Clone, Copy, Default)]
struct Money {
    /// a lot by variant; the first is the mean of the four grids
    lots: [Option<Lot>; 9],
    grids: [Option<Lot>; 4],
    no_turn: usize,
}

fn mean_lot(v: &[Lot]) -> Option<Lot> {
    let n = f64_from_usize(v.len());
    let first = v.first()?;
    let sum = |f: fn(&Lot) -> f64| v.iter().map(f).sum::<f64>() / n;
    Some(Lot {
        t_in: first.t_in,
        t_out: first.t_out,
        usd: first.usd,
        pnl: sum(|l| l.pnl),
        way: sum(|l| l.way),
        cost: sum(|l| l.cost),
        fee: sum(|l| l.fee),
    })
}

fn money(tape: &Tape, m: &Mom) -> Money {
    let mut out = Money::default();
    let extreme = f64_from_i64(m.ext) * 1e-8;
    let stop = extreme * (1.0 + f64_from_i64(m.d) * fresh::stop_frac(m.ref_p, m.ext));
    if let Some(e) = enter(tape, m, m.ext, stop) {
        let s = stop_of(tape, &e);
        for (slot, (_, off)) in out.grids.iter_mut().zip(GRIDS) {
            if let Some((lot, none)) = by_colour(tape, &e, s, off) {
                *slot = Some(lot);
                out.no_turn += usize::from(none);
            }
        }
        let four: Vec<Lot> = out.grids.iter().flatten().copied().collect();
        let [v0, v1, v2, v3, v4, ..] = &mut out.lots;
        *v0 = mean_lot(&four);
        let tf = tape.t.get(e.i).copied().unwrap_or(m.ts);
        *v1 = by_clock(tape, &e, s, tf + 10_000);
        *v2 = by_limit(tape, &e, s, 10_000);
        *v3 = by_clock(tape, &e, s, tf + 60_000);
        *v4 = by_limit(tape, &e, s, 60_000);
    }
    // at the touch: the last price of our side known at the send; the stop a quarter of the way beyond the extreme
    let touch = tape
        .prints
        .iter()
        .take_while(|x| x.t <= m.ts)
        .filter(|x| x.bm == (m.d < 0))
        .last()
        .map(|x| x.p);
    let beyond = extreme + 0.25 * (extreme - f64_from_i64(m.ref_p) * 1e-8);
    if let Some(e) = touch.and_then(|level| enter(tape, m, level, beyond)) {
        let s = stop_of(tape, &e);
        let tf = tape.t.get(e.i).copied().unwrap_or(m.ts);
        let [.., v5, v6, v7, v8] = &mut out.lots;
        *v5 = by_clock(tape, &e, s, tf + 10_000);
        *v6 = by_limit(tape, &e, s, 10_000);
        *v7 = by_clock(tape, &e, s, tf + 60_000);
        *v8 = by_limit(tape, &e, s, 60_000);
    }
    out
}

/// The day of the coin's first file in the store.
pub(super) fn first_day(ticks: &Path, coin: &str) -> Result<i64> {
    let mut first: Option<String> = None;
    for f in std::fs::read_dir(ticks.join(coin)).with_context(|| format!("no tape of {coin}"))? {
        let name = f?.file_name().to_string_lossy().into_owned();
        let date = name
            .strip_prefix(&format!("{coin}-"))
            .and_then(|n| n.strip_suffix(".tk"));
        if let Some(d) = date {
            if first.as_deref().is_none_or(|x| d < x) {
                first = Some(d.to_string());
            }
        }
    }
    let first = first.with_context(|| format!("no day of {coin}"))?;
    let date = chrono::NaiveDate::parse_from_str(&first, "%Y-%m-%d")?;
    Ok(date
        .and_hms_opt(0, 0, 0)
        .context("midnight")?
        .and_utc()
        .timestamp()
        .div_euclid(86_400))
}

/// The moments of one stick, both kinds, with the flags of the two sets.
pub(super) fn moments_of(tape: &mut CoinTape, s: &Stick, first_day: i64) -> Option<Vec<Mom>> {
    let prints = data::tape(tape, s.t0 - data::WING, s.t0 + 2 * data::WING + 1);
    let found: Vec<Moment> = marks::moments(&prints, s);
    if found.is_empty() {
        return Some(Vec::new());
    }
    // the measure the border was cut on: the 24 h before the stick's start
    let (dayvol, ok) = tape.usd(s.t0 - DAY_MS, s.t0, s.t0 - DAY_MS);
    let new_coin = data::day_of(s.t0) - first_day < 30;
    // a coin listed inside the 24 h has no day before: its $ are those traded
    if !ok && data::day_of(s.t0 - DAY_MS) >= first_day {
        return None;
    }
    let earliest = found.iter().map(|m| (m.ts, m.kind)).min();
    Some(
        found
            .iter()
            .map(|m| Mom {
                coin: s.coin.clone(),
                day: data::day_of(s.t0),
                d: s.d,
                ts: m.ts,
                ref_p: s.ref_p,
                ext: m.ext,
                step: s.step_pct,
                dayvol,
                new_coin,
                p: m.p,
                kind3: m.kind == 3,
                first: earliest == Some((m.ts, m.kind)),
            })
            .collect(),
    )
}

/// What a pass gathers from the coins it was given.
#[derive(Default)]
struct Got {
    moms: Vec<(Mom, Option<Path10>, Money)>,
    sticks: usize,
    no_day_before: usize,
    late: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    Blind,
    Read,
}

fn coin_pass(ticks: &Path, coin: &str, sticks: &[Stick], pass: Pass, got: &mut Got) -> Result<()> {
    let mut tape = CoinTape::with_last_day(ticks, coin, DEC18);
    let listed = first_day(ticks, coin)?;
    for s in sticks {
        got.sticks += 1;
        let Some(moms) = moments_of(&mut tape, s, listed) else {
            got.no_day_before += 1;
            continue;
        };
        for m in moms.into_iter().filter(|m| m.kind3) {
            if m.ts > (DEC18 + 1) * DAY_MS - TAIL {
                got.late += 1;
                continue;
            }
            let (path, lots) = if pass == Pass::Read {
                let t = Tape::load(&mut tape, s.t0 - LEAD, m.ts + TAIL);
                (path10(&t, &m), money(&t, &m))
            } else {
                (None, Money::default())
            };
            got.moms.push((m, path, lots));
        }
    }
    Ok(())
}

pub(super) fn by_coin(sticks: &[Stick]) -> Vec<(String, Vec<Stick>)> {
    let mut out: BTreeMap<String, Vec<Stick>> = BTreeMap::new();
    for s in sticks {
        out.entry(s.coin.clone()).or_default().push(s.clone());
    }
    for v in out.values_mut() {
        v.sort_by_key(|s| s.t0);
    }
    out.into_iter().collect()
}

/// One lot as the seven cells of a row.
fn put_lot(t: &mut String, l: Option<Lot>) -> Result<()> {
    let l = l.unwrap_or(Lot {
        t_in: 0,
        t_out: 0,
        usd: f64::NAN,
        pnl: f64::NAN,
        way: f64::NAN,
        cost: f64::NAN,
        fee: f64::NAN,
    });
    write!(
        t,
        "\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        l.t_in, l.t_out, l.usd, l.pnl, l.way, l.cost, l.fee
    )?;
    Ok(())
}

/// The rows of one coin and its mark line `=`, which says that the coin is whole.
fn coin_block(coin: &str, got: &Got) -> Result<String> {
    let mut t = String::new();
    for (m, path, money) in &got.moms {
        let p = path.map_or([f64::NAN; 4], |p| [p.mid, p.print, p.done, p.spread]);
        write!(
            t,
            "m\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            m.coin,
            m.day,
            m.d,
            m.ts,
            m.ref_p,
            m.ext,
            m.step,
            m.dayvol,
            u8::from(m.new_coin),
            money.no_turn,
            p[0],
            p[1],
            p[2],
            p[3]
        )?;
        for l in money.lots.iter().chain(money.grids.iter()) {
            put_lot(&mut t, *l)?;
        }
        t.push('\n');
    }
    writeln!(
        t,
        "=\t{coin}\t{}\t{}\t{}",
        got.sticks, got.no_day_before, got.late
    )?;
    Ok(t)
}

fn lot_of(c: &[&str]) -> Result<Option<Lot>> {
    let [t_in, t_out, usd, pnl, way, cost, fee] = c else {
        anyhow::bail!("a lot of {} cells", c.len());
    };
    let pnl: f64 = pnl.parse()?;
    Ok(if pnl.is_nan() {
        None
    } else {
        Some(Lot {
            t_in: t_in.parse()?,
            t_out: t_out.parse()?,
            usd: usd.parse()?,
            pnl,
            way: way.parse()?,
            cost: cost.parse()?,
            fee: fee.parse()?,
        })
    })
}

type Moment10 = (Mom, Option<Path10>, Money);

fn row_of(line: &str) -> Result<Moment10> {
    let c: Vec<&str> = line.split('\t').collect();
    let (head, lots) = c.split_at_checked(15).context("a short row")?;
    let [_, coin, day, d, ts, ref_p, ext, step, dayvol, new_coin, no_turn, mid, print, done, spread] =
        head
    else {
        anyhow::bail!("a short row");
    };
    let m = Mom {
        coin: (*coin).to_string(),
        day: day.parse()?,
        d: d.parse()?,
        ts: ts.parse()?,
        ref_p: ref_p.parse()?,
        ext: ext.parse()?,
        step: step.parse()?,
        dayvol: dayvol.parse()?,
        new_coin: *new_coin == "1",
        p: 0,
        kind3: true,
        first: false,
    };
    let mid: f64 = mid.parse()?;
    let path = if mid.is_nan() {
        None
    } else {
        Some(Path10 {
            mid,
            print: print.parse()?,
            done: done.parse()?,
            spread: spread.parse()?,
        })
    };
    let mut money = Money {
        no_turn: no_turn.parse()?,
        ..Money::default()
    };
    anyhow::ensure!(lots.len() == 7 * 13, "a row of {} lot cells", lots.len());
    let slots = money.lots.iter_mut().chain(money.grids.iter_mut());
    for (slot, cells) in slots.zip(lots.chunks(7)) {
        *slot = lot_of(cells)?;
    }
    Ok((m, path, money))
}

/// The whole coins of a rows file left by a pass that died: their rows, counts and names. A torn or unmarked coin is read again.
fn kept(path: &Path) -> Result<(Got, BTreeSet<String>, String)> {
    let mut got = Got::default();
    let mut done = BTreeSet::new();
    let mut text = String::new();
    if !path.exists() {
        return Ok((got, done, text));
    }
    let old = std::fs::read_to_string(path)?;
    let mut block: Vec<&str> = Vec::new();
    for line in old.split_inclusive('\n') {
        if !line.ends_with('\n') {
            break;
        }
        let Some(mark) = line.strip_prefix("=\t") else {
            block.push(line);
            continue;
        };
        let c: Vec<&str> = mark.trim_end().split('\t').collect();
        let [coin, sticks, no_day, late] = c.as_slice() else {
            anyhow::bail!("a mark of {} cells", c.len());
        };
        for row in &block {
            got.moms.push(row_of(row.trim_end_matches('\n'))?);
            text.push_str(row);
        }
        block.clear();
        text.push_str(line);
        got.sticks += sticks.parse::<usize>()?;
        got.no_day_before += no_day.parse::<usize>()?;
        got.late += late.parse::<usize>()?;
        done.insert((*coin).to_string());
    }
    Ok((got, done, text))
}

/// `work` on every item on `threads`; a failure of any stops the run.
pub(super) fn on_threads<T: Sync>(
    items: &[T],
    threads: usize,
    work: impl Fn(&T) -> Result<()> + Sync,
) -> Result<()> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failed = std::sync::Mutex::new(Vec::<String>::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(item) = items.get(i) else {
                    break;
                };
                if let Err(e) = work(item) {
                    if let Ok(mut f) = failed.lock() {
                        f.push(format!("{e:#}"));
                    }
                }
            });
        }
    });
    let failed = failed.into_inner().ok().context("a thread died")?;
    anyhow::ensure!(failed.is_empty(), "failed: {}", failed.join("; "));
    Ok(())
}

/// Every coin of the sticks, in a fixed order. `rows`: each coin's rows are written there as it finishes, and the coins already
/// there are not read again.
fn gather(
    ticks: &Path,
    sticks: &[Stick],
    pass: Pass,
    threads: usize,
    rows: Option<&Path>,
) -> Result<Got> {
    let (mut got, done, text) = match rows {
        Some(p) => kept(p)?,
        None => (Got::default(), BTreeSet::new(), String::new()),
    };
    let file = match rows {
        Some(p) => {
            std::fs::write(p, text)?;
            Some(std::fs::OpenOptions::new().append(true).open(p)?)
        }
        None => None,
    };
    let mut jobs = by_coin(sticks);
    jobs.retain(|(coin, _)| !done.contains(coin));
    let all = std::sync::Mutex::new((Got::default(), file));
    on_threads(&jobs, threads, |(coin, mine)| {
        let mut one = Got::default();
        coin_pass(ticks, coin, mine, pass, &mut one).with_context(|| coin.clone())?;
        let block = coin_block(coin, &one)?;
        let mut all = all.lock().ok().context("a thread died")?;
        if let Some(f) = all.1.as_mut() {
            std::io::Write::write_all(f, block.as_bytes())?;
        }
        all.0.moms.append(&mut one.moms);
        all.0.sticks += one.sticks;
        all.0.no_day_before += one.no_day_before;
        all.0.late += one.late;
        Ok(())
    })?;
    let (mut new, _) = all.into_inner().ok().context("a thread died")?;
    got.moms.append(&mut new.moms);
    got.sticks += new.sticks;
    got.no_day_before += new.no_day_before;
    got.late += new.late;
    got.moms
        .sort_by(|a, b| (a.0.ts, &a.0.coin, a.0.d).cmp(&(b.0.ts, &b.0.coin, b.0.d)));
    got.moms
        .dedup_by(|a, b| (a.0.ts, &a.0.coin, a.0.d) == (b.0.ts, &b.0.coin, b.0.d));
    Ok(got)
}

/// Mean and 95 % band by coin-days: `(n, mean, low, high)`.
pub(super) fn band(v: &[(String, f64)]) -> (usize, f64, f64, f64) {
    let mut cells: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    for (k, x) in v {
        let c = cells.entry(k).or_default();
        c.0 += 1.0;
        c.1 += x;
    }
    let cells: Vec<(f64, f64)> = cells.into_values().collect();
    let mean = |it: &mut dyn Iterator<Item = (f64, f64)>| {
        let (n, s) = it.fold((0.0, 0.0), |a, c| (a.0 + c.0, a.1 + c.1));
        s / n
    };
    let mut draws = Draws::new();
    let b = stats::finite_sorted((0..DRAWS).map(|_| {
        mean(&mut (0..cells.len()).filter_map(|_| cells.get(draws.below(cells.len())).copied()))
    }));
    (
        v.len(),
        mean(&mut cells.iter().copied()),
        stats::quantile(&b, 0.025),
        stats::quantile(&b, 0.975),
    )
}

/// Mean of `a` less that of `b`, coin-days drawn together.
pub(super) fn over(a: &[(String, f64)], b: &[(String, f64)]) -> (f64, f64, f64) {
    let mut cells: BTreeMap<&str, [(f64, f64); 2]> = BTreeMap::new();
    for (i, v) in [a, b].into_iter().enumerate() {
        for (k, x) in v {
            if let Some(c) = cells.entry(k).or_default().get_mut(i) {
                c.0 += 1.0;
                c.1 += x;
            }
        }
    }
    let cells: Vec<[(f64, f64); 2]> = cells.into_values().collect();
    let diff = |it: &mut dyn Iterator<Item = [(f64, f64); 2]>| {
        let [x, y] = it.fold([(0.0, 0.0); 2], |mut t, c| {
            for (t, c) in t.iter_mut().zip(c) {
                t.0 += c.0;
                t.1 += c.1;
            }
            t
        });
        x.1 / x.0 - y.1 / y.0
    };
    let mut draws = Draws::new();
    let v = stats::finite_sorted((0..DRAWS).map(|_| {
        diff(&mut (0..cells.len()).filter_map(|_| cells.get(draws.below(cells.len())).copied()))
    }));
    (
        diff(&mut cells.iter().copied()),
        stats::quantile(&v, 0.025),
        stats::quantile(&v, 0.975),
    )
}

pub(super) fn of_band((n, m, lo, hi): (usize, f64, f64, f64)) -> String {
    if n == 0 {
        return "-".to_string();
    }
    format!("{m:+.1} [{lo:+.1} .. {hi:+.1}]")
}

type Row<'a> = (&'a Mom, Option<Path10>, Money);
type Pick<'a> = Box<dyn Fn(&Mom) -> bool + 'a>;

/// The strata beside every row. `base`: whether the row is of the quiet coins alone.
struct Stratum<'a> {
    name: String,
    quiet: bool,
    pick: Pick<'a>,
}

pub(super) fn month(day: i64) -> Result<u32> {
    let date = data::date_of(day)?;
    date.get(5..7).context("a month")?.parse().context("month")
}

/// The three keys of `n` largest sums.
pub(super) fn best<K: Ord + Clone>(v: &[(K, f64)], n: usize) -> Vec<K> {
    let mut sum: BTreeMap<K, f64> = BTreeMap::new();
    for (k, x) in v {
        *sum.entry(k.clone()).or_default() += x;
    }
    let mut s: Vec<(K, f64)> = sum.into_iter().collect();
    s.sort_by(|a, b| b.1.total_cmp(&a.1));
    s.into_iter().take(n).map(|x| x.0).collect()
}

struct Cuts {
    vol: (f64, f64),
    way: (f64, f64),
}

pub(super) fn thirds(v: impl Iterator<Item = f64>) -> (f64, f64) {
    let v = stats::finite_sorted(v);
    (
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
    )
}

/// The strata; the best coins, day and hour are those of the falls on quiet coins by `value`.
fn strata<'a>(
    rows: &[Row<'_>],
    cuts: &'a Cuts,
    value: &dyn Fn(&Row) -> Option<f64>,
) -> Vec<Stratum<'a>> {
    let falls: Vec<(&Mom, f64)> = rows
        .iter()
        .filter(|r| r.0.fall() && r.0.quiet())
        .filter_map(|r| value(r).map(|x| (r.0, x)))
        .collect();
    let keyed = |f: &dyn Fn(&Mom) -> i64| falls.iter().map(|(m, x)| (f(m), *x)).collect::<Vec<_>>();
    let coins: Vec<(String, f64)> = falls.iter().map(|(m, x)| (m.coin.clone(), *x)).collect();
    let coins = best(&coins, 3);
    let day = best(&keyed(&|m| m.ts.div_euclid(DAY_MS)), 1);
    let hour = best(&keyed(&Mom::hour), 1);
    let mut v: Vec<Stratum<'a>> = Vec::new();
    let mut add = |name: String, quiet: bool, pick: Pick<'a>| {
        v.push(Stratum { name, quiet, pick });
    };
    add("quiet coins (the bar)".into(), true, Box::new(|_| true));
    add("fine step".into(), true, Box::new(Mom::fine));
    add("coarse step".into(), true, Box::new(|m| !m.fine()));
    for (n, name) in [(10, "October"), (11, "November"), (12, "December")] {
        add(
            name.into(),
            true,
            Box::new(move |m| month(m.day).is_ok_and(|x| x == n)),
        );
    }
    add(
        format!("without the best 3 coins ({})", coins.join(", ")),
        true,
        Box::new(move |m| !coins.contains(&m.coin)),
    );
    add(
        "without the best day".into(),
        true,
        Box::new(move |m| !day.contains(&m.ts.div_euclid(DAY_MS))),
    );
    add(
        "without the best hour".into(),
        true,
        Box::new(move |m| !hour.contains(&m.hour())),
    );
    let third = |x: f64, (lo, hi): (f64, f64)| usize::from(x >= lo) + usize::from(x >= hi);
    for t in 0..3 {
        add(
            format!("way third {}", t + 1),
            true,
            Box::new(move |m| third(m.way(), cuts.way) == t),
        );
    }
    for h in 0..4 {
        add(
            format!("hours {:02}-{:02}", 6 * h, 6 * h + 6),
            true,
            Box::new(move |m| m.ts.div_euclid(3_600_000).rem_euclid(24) / 6 == h),
        );
    }
    add(
        "listed under 30 days".into(),
        true,
        Box::new(|m| m.new_coin),
    );
    add("listed longer".into(), true, Box::new(|m| !m.new_coin));
    add("all coins".into(), false, Box::new(|_| true));
    add("over the border".into(), false, Box::new(|m| !m.quiet()));
    for t in 0..3 {
        add(
            format!("24 h $ third {} of all coins", t + 1),
            false,
            Box::new(move |m| third(m.dayvol, cuts.vol) == t),
        );
    }
    v
}

/// Falls of the stratum, and the rises of the same stratum on the coins the falls have.
fn split<'r, 'a>(rows: &'r [Row<'a>], s: &Stratum) -> (Vec<&'r Row<'a>>, Vec<&'r Row<'a>>) {
    let of = |fall: bool| {
        rows.iter()
            .filter(|r| r.0.fall() == fall && (!s.quiet || r.0.quiet()) && (s.pick)(r.0))
            .collect::<Vec<_>>()
    };
    let falls = of(true);
    let coins: BTreeSet<&str> = falls.iter().map(|r| r.0.coin.as_str()).collect();
    let mut rises = of(false);
    rises.retain(|r| coins.contains(r.0.coin.as_str()));
    (falls, rises)
}

fn keyed(v: &[&Row], f: &dyn Fn(&Row) -> Option<f64>) -> Vec<(String, f64)> {
    v.iter()
        .filter_map(|r| f(r).map(|x| (r.0.key(), x)))
        .collect()
}

fn path_of(f: fn(Path10) -> f64) -> impl Fn(&Row) -> Option<f64> {
    move |r| r.1.map(f)
}

fn bar_one(t: &mut String, rows: &[Row], cuts: &Cuts, read: &mut usize) -> Result<()> {
    let value = path_of(|p| p.mid);
    writeln!(
        t,
        "## Bar 1: the way over 10 s by the tape, bps for our side\n\n| row | falls | coins | coin-days | falls, bps | rises on the same coins | rises, bps | falls less rises | by last prints: falls, bps | rises, bps |\n|{}|",
        "---|".repeat(10)
    )?;
    for (i, s) in strata(rows, cuts, &value).iter().enumerate() {
        let (f, r) = split(rows, s);
        let coins: BTreeSet<&str> = f.iter().map(|r| r.0.coin.as_str()).collect();
        let days: BTreeSet<String> = f.iter().map(|r| r.0.key()).collect();
        let (a, b) = (keyed(&f, &value), keyed(&r, &value));
        let (d, lo, hi) = over(&a, &b);
        let (fa, ra) = (band(&a), band(&b));
        let print = path_of(|p| p.print);
        writeln!(
            t,
            "| {} | {} | {} | {} | {} | {} | {} | {d:+.1} [{lo:+.1} .. {hi:+.1}] | {:+.1} | {:+.1} |",
            s.name,
            fa.0,
            coins.len(),
            days.len(),
            of_band(fa),
            ra.0,
            of_band(ra),
            band(&keyed(&f, &print)).1,
            band(&keyed(&r, &print)).1,
        )?;
        *read += 1;
        if i == 0 {
            writeln!(
                t,
                "BAR1\t{}\t{:+.2}\t{:+.2}\t{:+.2}\t{d:+.2}\t{lo:+.2}\t{hi:+.2}",
                fa.0, fa.1, fa.2, fa.3
            )?;
        }
    }
    Ok(())
}

/// The cells of one side of a money row: lots, R [band], way, exit cost, fees, won, $.
fn cells(v: &[&Row], variant: usize) -> String {
    let lot = |r: &Row| r.2.lots.get(variant).copied().flatten();
    let part = |f: fn(Lot) -> f64| keyed(v, &|r| lot(r).map(|l| f(l) / RISK));
    let pnl = part(|l| l.pnl);
    if pnl.is_empty() {
        return format!("0 of {} | - | - | - | - | - | -", v.len());
    }
    let mean = |x: Vec<(String, f64)>| x.iter().map(|x| x.1).sum::<f64>() / f64_from_usize(x.len());
    let won = pnl.iter().filter(|x| x.1 > 0.0).count();
    let sum: f64 = pnl.iter().map(|x| x.1 * RISK).sum();
    let b = band(&pnl);
    format!(
        "{} of {} | {:+.3} [{:+.3} .. {:+.3}] | {:+.3} | {:.3} | {:.3} | {:.0} | {sum:+.1}",
        b.0,
        v.len(),
        b.1,
        b.2,
        b.3,
        mean(part(|l| l.way)),
        mean(part(|l| l.cost)),
        mean(part(|l| l.fee)),
        100.0 * f64_from_usize(won) / f64_from_usize(b.0),
    )
}

fn bar_two(t: &mut String, rows: &[Row], cuts: &Cuts, read: &mut usize) -> Result<()> {
    writeln!(
        t,
        "\n## Bar 2: money, R a lot = way - exit cost - fees (5 $ at the stop)\n\n| order | row | falls: lots of moments | R a lot [95 %] | way | exit cost | fees | won of 100 | $ | rises: lots of moments | R a lot [95 %] | way | exit cost | fees | won of 100 | $ |\n|{}|",
        "---|".repeat(16)
    )?;
    for (v, name) in VARIANTS.iter().enumerate() {
        let value = |r: &Row| r.2.lots.get(v).copied().flatten().map(|l| l.pnl);
        for (i, s) in strata(rows, cuts, &value).iter().enumerate() {
            // every stratum for the named order, the step for the others
            if v > 0 && i > 2 {
                break;
            }
            let (f, r) = split(rows, s);
            writeln!(
                t,
                "| {name} | {} | {} | {} |",
                s.name,
                cells(&f, v),
                cells(&r, v)
            )?;
            *read += 1;
        }
    }
    Ok(())
}

/// A lot of the deposit: in, out, $, result, whether it is live's.
pub(super) type Dep = (i64, i64, f64, f64, bool);

/// Lots in the order of their fills (live's first in one ms), taken when the open ones leave room.
pub(super) fn taken(mut lots: Vec<Dep>) -> Vec<Dep> {
    lots.sort_by(|a, b| (a.0, !a.4).cmp(&(b.0, !b.4)));
    let mut open: Vec<(i64, f64)> = Vec::new();
    let mut out = Vec::new();
    for l in lots {
        open.retain(|x| x.0 > l.0);
        if open.iter().map(|x| x.1).sum::<f64>() + l.2 <= DEPOSIT + 1e-9 {
            open.push((l.1, l.2));
            out.push(l);
        }
    }
    out
}

/// One of live's stored orders that filled.
pub(super) struct Live {
    pub(super) grid: usize,
    pub(super) coin: String,
    /// our side
    pub(super) sd: f64,
    pub(super) t_send: i64,
    pub(super) t_fill: i64,
    pub(super) price: f64,
    pub(super) stop: f64,
    pub(super) usd: f64,
    pub(super) net: f64,
    pub(super) t_out: i64,
    pub(super) fine: bool,
}

pub(super) fn live_orders(path: &Path) -> Result<Vec<Live>> {
    let (head, lines) = alpha::wickentry::book::tsv::open(path)?;
    let at = alpha::wickentry::book::tsv::places(
        &head,
        [
            "grid", "coin", "sd", "t_send", "t_gone", "price", "stop", "usd", "net", "t_out",
            "filled", "fine",
        ],
    )?;
    let mut out = Vec::new();
    for l in lines {
        let l = l?;
        let [grid, coin, sd, t_send, t_gone, price, stop, usd, net, t_out, filled, fine] =
            alpha::wickentry::book::tsv::fields(&l, &at)?;
        let t_send: i64 = t_send.parse()?;
        if filled != "1" || coin == "LYNUSDT" || !other_day(data::day_of(t_send)) {
            continue;
        }
        out.push(Live {
            grid: GRIDS
                .iter()
                .position(|g| g.0 == grid)
                .with_context(|| format!("grid {grid}"))?,
            coin: coin.to_string(),
            sd: sd.parse()?,
            t_send,
            t_fill: t_gone.parse()?,
            price: price.parse()?,
            stop: stop.parse()?,
            usd: usd.parse()?,
            net: net.parse()?,
            t_out: t_out.parse()?,
            fine: fine == "1",
        });
    }
    Ok(out)
}

/// Whether the coin was quiet, and this file's replay of the lot: its way out's ms and $.
type Beside = (bool, Option<(i64, f64)>);

/// Whether the coin was quiet at one live order, and the $ this file's replay of live's exit gets on it.
fn beside_one(tape: &mut CoinTape, o: &Live) -> Result<Beside> {
    let (vol, _) = tape.usd(o.t_send - DAY_MS, o.t_send, o.t_send - DAY_MS);
    let t = Tape::load(tape, o.t_fill - LEAD, o.t_fill + TAIL);
    let (_, off) = GRIDS.get(o.grid).copied().context("grid")?;
    let i = t.view().fill_print(o.sd, o.t_fill, o.price);
    let mine = i.and_then(|i| {
        let e = Entry {
            sd: o.sd,
            i,
            price: o.price,
            stop: o.price * (1.0 - o.sd * o.stop),
            usd: o.usd,
        };
        by_colour(&t, &e, stop_of(&t, &e), off).map(|x| (x.0.t_out, x.0.pnl))
    });
    Ok((vol < BORDER, mine))
}

/// `beside_one` of every live order, in the orders' order. A coin's tape lives only while its orders are read.
fn live_beside(ticks: &Path, orders: &[Live], threads: usize) -> Result<Vec<Beside>> {
    let mut jobs: BTreeMap<&str, Vec<(usize, &Live)>> = BTreeMap::new();
    for (i, o) in orders.iter().enumerate() {
        jobs.entry(&o.coin).or_default().push((i, o));
    }
    for v in jobs.values_mut() {
        v.sort_by_key(|x| x.1.t_send);
    }
    let jobs: Vec<(&str, Vec<(usize, &Live)>)> = jobs.into_iter().collect();
    let out = std::sync::Mutex::new(vec![(false, None); orders.len()]);
    on_threads(&jobs, threads, |(coin, mine)| {
        let mut tape = CoinTape::with_last_day(ticks, coin, DEC18);
        let mut got = Vec::with_capacity(mine.len());
        for &(i, o) in mine {
            got.push((i, beside_one(&mut tape, o)?));
        }
        let mut out = out.lock().ok().context("a thread died")?;
        for (i, x) in got {
            if let Some(slot) = out.get_mut(i) {
                *slot = x;
            }
        }
        Ok(())
    })?;
    out.into_inner().ok().context("a thread died")
}

/// Which of live's lots and which of ours go on a deposit: live's (quiet rises kept), ours (fine step only).
struct Mix {
    name: &'static str,
    live: Option<(bool, bool)>,
    ours: Option<bool>,
    /// live's lots at this file's price by the tape, not at the stored one
    tape: bool,
}

const MIXES: [Mix; 9] = [
    Mix {
        name: "live alone (fine step, as stored)",
        live: Some((true, true)),
        ours: None,
        tape: false,
    },
    Mix {
        name: "live with the quiet falls added (both steps)",
        live: Some((true, true)),
        ours: Some(false),
        tape: false,
    },
    Mix {
        name: "live with the quiet falls added (fine step)",
        live: Some((true, true)),
        ours: Some(true),
        tape: false,
    },
    Mix {
        name: "live without the rises on quiet coins",
        live: Some((true, false)),
        ours: None,
        tape: false,
    },
    Mix {
        name: "live without the quiet rises, with the quiet falls",
        live: Some((true, false)),
        ours: Some(false),
        tape: false,
    },
    Mix {
        name: "the quiet falls alone (both steps)",
        live: None,
        ours: Some(false),
        tape: false,
    },
    Mix {
        name: "live with the coarse steps' stored lots too",
        live: Some((false, true)),
        ours: None,
        tape: false,
    },
    // added after the reading: live and ours at one price model
    Mix {
        name: "live replayed by the tape, alone",
        live: Some((true, true)),
        ours: None,
        tape: true,
    },
    Mix {
        name: "live replayed by the tape, with the quiet falls (both steps)",
        live: Some((true, true)),
        ours: Some(false),
        tape: true,
    },
];

fn lots_of(mix: &Mix, grid: usize, rows: &[Row], orders: &[Live], beside: &[Beside]) -> Vec<Dep> {
    let mut out = Vec::new();
    if let Some((fine_only, quiet_rises)) = mix.live {
        out.extend(
            orders
                .iter()
                .zip(beside)
                .filter(|(o, (quiet, _))| {
                    o.grid == grid
                        && (o.fine || !fine_only)
                        && (quiet_rises || !(*quiet && o.sd < 0.0))
                })
                .filter_map(|(o, (_, mine))| {
                    let (t_out, pnl) = if mix.tape {
                        (*mine)?
                    } else {
                        (o.t_out, o.usd * o.net)
                    };
                    Some((o.t_fill, t_out, o.usd, pnl, true))
                }),
        );
    }
    if let Some(fine_only) = mix.ours {
        out.extend(
            rows.iter()
                .filter(|r| r.0.fall() && r.0.quiet() && (r.0.fine() || !fine_only))
                .filter_map(|r| r.2.grids.get(grid).copied().flatten())
                .map(|l| (l.t_in, l.t_out, l.usd, l.pnl, false)),
        );
    }
    out
}

fn deposit(t: &mut String, rows: &[Row], orders: &[Live], beside: &[Beside]) -> Result<()> {
    writeln!(
        t,
        "\n## One 500 $ deposit, the other days (mean of the four grids)\n\n| what | lots offered | trades | won of 100 | $ | % of 500 | largest fall, $ |\n|---|---|---|---|---|---|---|"
    )?;
    for mix in &MIXES {
        let (mut offered, mut n, mut won, mut sum, mut deep) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for g in 0..GRIDS.len() {
            let lots = lots_of(mix, g, rows, orders, beside);
            offered += f64_from_usize(lots.len()) / 4.0;
            let got = taken(lots);
            n += f64_from_usize(got.len()) / 4.0;
            won += f64_from_usize(got.iter().filter(|l| l.3 > 0.0).count()) / 4.0;
            sum += got.iter().map(|l| l.3).sum::<f64>() / 4.0;
            deep += fall(got.iter().map(|l| (l.1, l.3)).collect()) / 4.0;
        }
        writeln!(
            t,
            "| {} | {offered:.0} | {n:.0} | {:.0} | {sum:+.1} | {:+.1} | {deep:.1} |",
            mix.name,
            100.0 * won / n,
            100.0 * sum / DEPOSIT,
        )?;
    }
    let pairs: Vec<(f64, f64)> = orders
        .iter()
        .zip(beside)
        .filter(|(o, _)| o.fine)
        .filter_map(|(o, (_, mine))| mine.map(|m| (o.usd * o.net, m.1)))
        .collect();
    let n = f64_from_usize(pairs.len());
    let stored: f64 = pairs.iter().map(|p| p.0).sum();
    let mine: f64 = pairs.iter().map(|p| p.1).sum();
    let close = pairs.iter().filter(|p| (p.0 - p.1).abs() <= 0.5).count();
    writeln!(
        t,
        "\nThe instrument on live's own filled orders (fine step): {} lots, stored {:+.1} $ (four grids / 4), replayed here by the tape {:+.1} $, {:+.3} R a lot; within 0.1 R of each other {:.0} of 100.",
        pairs.len(),
        stored / 4.0,
        mine / 4.0,
        (mine - stored) / n / RISK,
        100.0 * f64_from_usize(close) / n,
    )?;
    Ok(())
}

/// Counts alone: nothing after a send is read.
fn blind(got: &Got) -> Result<String> {
    let mut t = format!(
        "# H-597 blind: the moments of the other days\n\nSticks {}, without a day before {}, too near the end of 18 December {}.\n\n| row | falls | coins | coin-days | rises | rises on the falls' coins |\n|---|---|---|---|---|---|\n",
        got.sticks, got.no_day_before, got.late
    );
    let rows: Vec<Row> = got.moms.iter().map(|(m, p, x)| (m, *p, *x)).collect();
    let cuts = cuts_of(&rows);
    for s in strata(&rows, &cuts, &|_| None) {
        if s.name.starts_with("without") {
            continue;
        }
        let (f, r) = split(&rows, &s);
        let coins: BTreeSet<&str> = f.iter().map(|r| r.0.coin.as_str()).collect();
        let days: BTreeSet<String> = f.iter().map(|r| r.0.key()).collect();
        let all = rows
            .iter()
            .filter(|r| !r.0.fall() && (!s.quiet || r.0.quiet()) && (s.pick)(r.0))
            .count();
        writeln!(
            t,
            "| {} | {} | {} | {} | {all} | {} |",
            s.name,
            f.len(),
            coins.len(),
            days.len(),
            r.len()
        )?;
    }
    let days: BTreeSet<i64> = got.moms.iter().map(|m| m.0.day).collect();
    writeln!(
        t,
        "\nDays with a moment: {}. Borders over all moments: 24 h $ {:?}, way {:?}.",
        days.len(),
        cuts.vol,
        cuts.way
    )?;
    Ok(t)
}

fn cuts_of(rows: &[Row]) -> Cuts {
    Cuts {
        vol: thirds(rows.iter().map(|r| r.0.dayvol)),
        way: thirds(rows.iter().map(|r| r.0.way())),
    }
}

fn read_tables(got: &Got, ticks: &Path, orders: &Path, threads: usize) -> Result<String> {
    let rows: Vec<Row> = got.moms.iter().map(|(m, p, x)| (m, *p, *x)).collect();
    let cuts = cuts_of(&rows);
    let mut read = 0;
    let no_path = rows.iter().filter(|r| r.1.is_none()).count();
    let mut t = format!(
        "# H-597 reading: the other days\n\nSticks {}, moments {}, without a day before {}, too near the end {}, without both sides' prints {no_path}; grids of live's exit with no colour turn in 300 s {}.\n\n",
        got.sticks,
        rows.len(),
        got.no_day_before,
        got.late,
        rows.iter().map(|r| r.2.no_turn).sum::<usize>()
    );
    bar_one(&mut t, &rows, &cuts, &mut read)?;
    bar_two(&mut t, &rows, &cuts, &mut read)?;
    let orders = live_orders(orders)?;
    let beside = live_beside(ticks, &orders, threads)?;
    deposit(&mut t, &rows, &orders, &beside)?;
    // the attack: what the start already holds, and the weight of one coin-day
    writeln!(t, "\n## Attack\n\n| quiet coins | the mid at the start over the extreme, bps | spread at the start, bps | largest coin-day, of 100 moments |\n|---|---|---|---|")?;
    for (name, fall) in [("falls", true), ("rises", false)] {
        let v: Vec<&Row> = rows
            .iter()
            .filter(|r| r.0.quiet() && r.0.fall() == fall)
            .collect();
        let mut days: BTreeMap<String, usize> = BTreeMap::new();
        for r in &v {
            *days.entry(r.0.key()).or_default() += 1;
        }
        let top = days.values().copied().max().unwrap_or(0);
        writeln!(
            t,
            "| {name} | {:+.1} | {:.1} | {:.1} |",
            band(&keyed(&v, &path_of(|p| p.done))).1,
            band(&keyed(&v, &path_of(|p| p.spread))).1,
            100.0 * f64_from_usize(top) / f64_from_usize(v.len()),
        )?;
    }
    writeln!(t, "\nRows read in the two bars: {read}.")?;
    Ok(t)
}

pub fn run(
    sticks: &[Stick],
    ticks: Option<&Path>,
    orders: &Path,
    out: &Path,
    threads: usize,
    pass: Pass,
) -> Result<()> {
    anyhow::ensure!(
        sticks.iter().all(|s| other_day(data::day_of(s.t0))),
        "a day outside 1 October - 18 December without 1 - 10 November"
    );
    let ticks: PathBuf = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    if pass == Pass::Blind {
        let got = gather(&ticks, sticks, pass, threads, None)?;
        std::fs::write(out.join("quiet-blind.md"), blind(&got)?)?;
    } else {
        let got = gather(&ticks, sticks, pass, threads, Some(&out.join("quiet.tsv")))?;
        std::fs::write(
            out.join("quiet-read.md"),
            read_tables(&got, &ticks, orders, threads)?,
        )?;
    }
    Ok(())
}

/// One moment of 1 - 10 November by the two instruments.
struct Two {
    m: Mom,
    /// quotes, from the arrival + 4 ms
    quotes: f64,
    /// tape, the same clock
    tape_same: f64,
    /// tape, `ts + 8`: the clock of the other days
    tape: f64,
    lag: f64,
}

fn quote_mid(q: &[Quote], at: i64) -> Option<f64> {
    let x = q.get(..q.partition_point(|x| x.t <= at))?.last()?;
    Some(f64_from_i64(x.bid + x.ask) * 0.5e-8)
}

fn two_of(
    ticks: &Path,
    (arrivals, quotes): (&Path, &Path),
    coin: &str,
    sticks: &[Stick],
) -> Result<Vec<Two>> {
    let mut tape = CoinTape::with_last_day(ticks, coin, fresh::LAST);
    let listed = first_day(ticks, coin)?;
    let mut files: HashMap<i64, (Vec<data::Arrival>, Vec<Quote>)> = HashMap::new();
    let mut out = Vec::new();
    for s in sticks {
        let day = data::day_of(s.t0);
        let Some(moms) = moments_of(&mut tape, s, listed) else {
            continue;
        };
        if moms.is_empty() {
            continue;
        }
        if let std::collections::hash_map::Entry::Vacant(e) = files.entry(day) {
            let date = data::date_of(day)?;
            e.insert((
                data::read_arrivals(&arrivals.join(format!("{coin}-{date}.tr")))?,
                data::read_quotes(&quotes.join(format!("{coin}-{date}.q")))?,
            ));
        }
        let (a, q) = files.get(&day).context("the day's files")?;
        for m in moms {
            let Some(arr) = fresh::arrival(a, m.d, m.ts, Some(m.p)) else {
                continue;
            };
            let t = Tape::load(&mut tape, m.ts - LEAD, m.ts + HORIZON + 1_000);
            let at = arr + 4_000;
            let ms = at.div_euclid(1_000);
            let w = -f64_from_i64(m.d);
            let two = || {
                Some((
                    bps(w, quote_mid(q, at)?, quote_mid(q, at + HORIZON * 1_000)?),
                    bps(w, t.mid(ms)?, t.mid(ms + HORIZON)?),
                    path10(&t, &m)?.mid,
                ))
            };
            if let Some((quotes, tape_same, tape_frozen)) = two() {
                out.push(Two {
                    quotes,
                    tape_same,
                    tape: tape_frozen,
                    lag: f64_from_i64(arr - m.ts * 1_000) / 1_000.0,
                    m,
                });
            }
        }
    }
    Ok(out)
}

/// 1 - 10 November: the same moments by the quotes and by the tape.
pub fn same(
    sticks: &[Stick],
    ticks: Option<&Path>,
    (arrivals, quotes): (&Path, &Path),
    out: &Path,
) -> Result<()> {
    anyhow::ensure!(
        sticks.iter().all(|s| fresh::day_in(data::day_of(s.t0))),
        "a day outside 1 .. 10 November"
    );
    let ticks: PathBuf = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut all = Vec::new();
    for (coin, mine) in by_coin(sticks) {
        all.extend(two_of(&ticks, (arrivals, quotes), &coin, &mine)?);
    }
    let lags = stats::finite_sorted(all.iter().map(|x| x.lag));
    let mut t = format!(
        "# H-597: the tape against the quotes, 1 - 10 November, the way over 10 s, bps\n\nMoments {}. Arrival after the print's ms: half {:.0} ms, 90 of 100 under {:.0} ms.\n\n| set | side | coins' 24 h $ | moments | quotes | tape, the quotes' clock | tape less quotes | tape from ts + 8 (the frozen clock) | tape less quotes |\n|---|---|---|---|---|---|---|---|---|\n",
        all.len(),
        stats::quantile(&lags, 0.5),
        stats::quantile(&lags, 0.9)
    );
    type Set = (&'static str, fn(&Mom) -> bool);
    let sets: [Set; 2] = [
        ("first moment of a stick (the +48's)", |m| m.first),
        ("a third of the way (the page's)", |m| m.kind3),
    ];
    let keys = |v: &[&Two], f: fn(&Two) -> f64| -> Vec<(String, f64)> {
        v.iter().map(|x| (x.m.key(), f(x))).collect()
    };
    for (set, pick) in sets {
        for (side, fall) in [("falls", true), ("rises", false)] {
            for (vol, quiet) in [("under the border", true), ("over", false)] {
                let v: Vec<&Two> = all
                    .iter()
                    .filter(|x| pick(&x.m) && x.m.fall() == fall && x.m.quiet() == quiet)
                    .collect();
                let q = band(&keys(&v, |x| x.quotes));
                let show = |f: fn(&Two) -> f64| {
                    let b = band(&keys(&v, f));
                    format!("{:+.1} [{:+.1} .. {:+.1}]", b.1, b.2, b.3)
                };
                writeln!(
                    t,
                    "| {set} | {side} | {vol} | {} | {} | {} | {} | {} | {} |",
                    q.0,
                    show(|x| x.quotes),
                    show(|x| x.tape_same),
                    show(|x| x.tape_same - x.quotes),
                    show(|x| x.tape),
                    show(|x| x.tape - x.quotes),
                )?;
            }
        }
    }
    std::fs::write(out.join("quiet-same.md"), t)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tape(rows: &[(i64, f64, bool)]) -> Tape {
        Tape {
            t: rows.iter().map(|r| r.0).collect(),
            p: rows.iter().map(|r| r.1).collect(),
            bm: rows.iter().map(|r| r.2).collect(),
            prints: Vec::new(),
        }
    }

    const LONG: Entry = Entry {
        sd: 1.0,
        i: 0,
        price: 100.0,
        stop: 99.0,
        usd: 100.0,
    };

    #[test]
    fn a_limit_exit_fills_only_through_its_price_and_else_goes_to_market() {
        // bought at 100; at 10 s the ask is 101: a print at 101 leaves the order, one through it fills it
        let through = tape(&[
            (0, 99.9, true),
            (9_000, 101.0, false),
            (9_500, 100.8, true),
            (11_000, 101.0, false),
            (12_000, 101.5, false),
        ]);
        let got = by_limit(&through, &LONG, None, 10_000).unwrap_or_default();
        assert_eq!(got.t_out, 12_000);
        assert!((got.pnl - (got.way - got.cost - got.fee)).abs() < 1e-9);
        assert!((got.fee - (MAKER * 100.0 + MAKER * 101.0)).abs() < 1e-9);
        // nothing through within 10 s: the market at 20 s takes the first sale after the flight
        let not = tape(&[
            (0, 99.9, true),
            (9_000, 101.0, false),
            (9_500, 100.8, true),
            (11_000, 101.0, false),
            (21_000, 100.5, true),
        ]);
        let got = by_limit(&not, &LONG, None, 10_000).unwrap_or_default();
        assert_eq!(got.t_out, 21_000);
        assert!((got.fee - (MAKER * 100.0 + TAKER * 100.5)).abs() < 1e-9);
    }

    #[test]
    fn rows_come_back_whole_and_a_coin_without_its_mark_is_read_again() {
        let mom = Mom {
            coin: "AUSDT".into(),
            day: OCT1,
            d: -1,
            ts: 5,
            ref_p: 200,
            ext: 190,
            step: 0.1 + 0.2,
            dayvol: 1.0 / 3.0,
            new_coin: true,
            p: 0,
            kind3: true,
            first: false,
        };
        let mut money = Money::default();
        let [first, ..] = &mut money.lots;
        *first = Some(Lot {
            t_in: 7,
            t_out: 9,
            usd: 100.0,
            pnl: -0.1,
            way: 0.2,
            cost: 0.25,
            fee: 0.05,
        });
        let got = Got {
            moms: vec![(mom, None, money)],
            sticks: 3,
            no_day_before: 1,
            late: 0,
        };
        let block = coin_block("AUSDT", &got).unwrap_or_default();
        let path = std::env::temp_dir().join(format!("tk1125-quiet-{}.tsv", std::process::id()));
        let torn = format!("{block}m\tBUSDT\t1");
        assert!(std::fs::write(&path, torn).is_ok());
        let back = kept(&path);
        let _ = std::fs::remove_file(&path);
        assert!(back.is_ok_and(|(g, done, text)| {
            done.len() == 1
                && text == block
                && g.sticks == 3
                && g.moms.first().is_some_and(|(m, p, x)| {
                    p.is_none()
                        && m.step.to_bits() == (0.1_f64 + 0.2).to_bits()
                        && x.lots.iter().flatten().count() == 1
                })
        }));
    }
}
