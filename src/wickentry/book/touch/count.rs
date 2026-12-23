//! The count itself: for every lot, level and look the first touch on the engine's clock, the sale 100 ms after the look through the real
//! book, the same at the -3 % stop, and the marks of [`super::marks`]. Three passes, each over its coins or coin-hours in parallel: the tapes
//! of the lots' coins (the touches), then the other tapes, the book and the liquidations at the looks, then the lots' tapes again (the marks).

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::super::walk::{exit_moment, price, Books, Lot, Status, MAKER_BPS, TAKER_BPS};
use super::super::{Book, HOUR_MS};
use super::marks::{self, At, N_MARKS};
use super::world::{Asked, Tape, World};
use crate::wickentry::tape::DAY_MS;

/// The levels of a touch, % against the entry: the one of the protocol and its neighbours.
pub const LEVELS: [f64; 3] = [0.5, 1.0, 2.0];
pub const MAIN_LEVEL: f64 = 1.0;
/// The stop that bounds the hold of Y3, %.
pub const STOP_PCT: f64 = 3.0;
/// The looks: at the touch, and this long after it, ms.
pub const LOOKS: [i64; 2] = [0, 1000];
/// A taker order stands in the book this long after the look that sent it, ms.
pub const WAIT_MS: i64 = 100;
/// The clocks gate (b) counts beside each other, ms after the fill.
pub const CLOCKS: [i64; 2] = [0, 4];
/// Tape kept before a blow: the «last hour» and the second before the blow.
const BEFORE_MS: i64 = marks::HOUR + marks::BEFORE_BLOW_MS + 1000;
/// Tape kept after a stored exit (the first print after a sale's moment).
const AFTER_MS: i64 = 60_000;
/// The window of F11 and F13, ms.
const MOVE_MS: i64 = 60_000;
/// How far before the window the price it starts from is looked for, ms.
const LOOKBACK_MS: i64 = 600_000;
const MINUTE_MS: i64 = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Set {
    /// the first limit of the site ladder on one 500 $ deposit
    A,
    /// the blow entry
    B,
}

impl Set {
    pub fn name(self) -> &'static str {
        match self {
            Set::A => "A",
            Set::B => "B",
        }
    }
}

/// One lot of a set with what its own files say of it.
#[derive(Clone, Debug)]
pub struct Item {
    pub set: Set,
    pub lot: Lot,
    /// the start of the blow that filled it (B: the engine's; A: the fill)
    pub blow_ms: i64,
    /// F8
    pub blow_pct: Option<f64>,
    /// the offset of the MACD bars of the lot's grid, ms
    pub macd_off: i64,
    /// the stored result: $ of the lot through the book, the model's where the book was not walked
    pub held_usd: f64,
    pub held_status: Status,
}

/// What the book gave at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BookState {
    Ok,
    /// not in the store
    #[default]
    Miss,
    NoBook,
    Frozen,
}

impl BookState {
    pub fn name(self) -> &'static str {
        match self {
            BookState::Ok => "ok",
            BookState::Miss => "miss",
            BookState::NoBook => "no_book",
            BookState::Frozen => "frozen",
        }
    }
}

/// A sale at market: price and $ of the lot, `None` when the book is unknown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sale {
    pub state: BookState,
    pub px: Option<f64>,
    pub usd: Option<f64>,
}

/// МПП and МПУ from the fill to an end, bps of the entry.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Excursion {
    pub mfe_bps: f64,
    pub mae_bps: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    /// the touch print
    pub ms: i64,
    /// the moment of the look
    pub now: i64,
    pub pre: BookState,
    /// the last message of the book before the look is older than the fill
    pub book_old: bool,
    /// sold 100 ms after the look
    pub sell: Sale,
    /// the -3 % print before the stored exit and the sale 100 ms after it
    pub stop: Option<(i64, Sale)>,
    /// up to the look
    pub to_look: Excursion,
    /// up to the -3 % print, else to the stored exit
    pub to_stop: Excursion,
    pub marks: [Option<f64>; N_MARKS],
}

/// One lot, level and look.
#[derive(Clone, Debug)]
pub struct Row {
    /// the place of the lot in the input
    pub item: usize,
    pub level: f64,
    /// 0 = at the touch
    pub look: i64,
    /// `None`: not touched; or, at a later look, gone or at the stop by then (`out`)
    pub seen: Option<Seen>,
    /// touched, but the lot left or reached the stop before the look
    pub out: bool,
    /// the lot's tape was not there
    pub no_tape: bool,
    /// for each clock of `CLOCKS`: the touch print and the first print of the exit's own side 100 ms after it (what an engine stop fills at)
    pub clocks: [Option<(i64, Option<i64>)>; 2],
}

impl Row {
    /// $ of holding to the stored exit or to -3 %, whichever is first.
    pub fn held3(&self, held_usd: f64) -> Option<f64> {
        match self.seen?.stop {
            Some((_, sale)) => sale.usd,
            None => Some(held_usd),
        }
    }

    /// Y3: what holding is worth at the look, bounded by the -3 % stop.
    pub fn y3(&self, held_usd: f64) -> Option<f64> {
        Some(self.held3(held_usd)? - self.seen?.sell.usd?)
    }

    pub fn y_inf(&self, held_usd: f64) -> Option<f64> {
        Some(held_usd - self.seen?.sell.usd?)
    }
}

/// `f` over `0 .. n` on `threads` threads, the results in order.
fn each<T: Send>(
    threads: usize,
    n: usize,
    f: impl Fn(usize) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let next = AtomicUsize::new(0);
    let out = Mutex::new(Vec::with_capacity(n));
    std::thread::scope(|s| {
        for _ in 0..threads.max(1).min(n) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let r = f(i);
                if let Ok(mut out) = out.lock() {
                    out.push((i, r));
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap_or_default();
    anyhow::ensure!(out.len() == n, "a thread was lost: {} of {n}", out.len());
    out.sort_by_key(|o| o.0);
    out.into_iter().map(|o| o.1).collect()
}

/// Sorted spans joined where they meet.
fn joined(mut spans: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    spans.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(l) if a <= l.1 => l.1 = l.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// The joined span that holds `t`.
fn holding(spans: &[(i64, i64)], t: i64) -> Option<usize> {
    spans.partition_point(|s| s.0 <= t).checked_sub(1)
}

/// The first print at or after `from_ms`, before `until`, at or beyond `pct` % against the entry.
pub fn first_against(
    tape: &Tape,
    from_ms: i64,
    until: i64,
    p_in: f64,
    sd: i8,
    pct: f64,
) -> Option<usize> {
    let s = f64::from(sd);
    let level = p_in * (1.0 - s * pct / 100.0);
    let slack = p_in.abs() * 1e-12;
    let from = tape.t.partition_point(|&t| t < from_ms);
    tape.t
        .iter()
        .zip(&tape.p)
        .enumerate()
        .skip(from)
        .take_while(|(_, (&t, _))| t < until)
        .find(|(_, (_, &p))| s * (p - level) <= slack)
        .map(|(i, _)| i)
}

/// The first print at or after `ms + 100` that a taker leaving a lot of side `sd` can fill against.
fn fills_at(tape: &Tape, ms: i64, sd: i8) -> Option<i64> {
    let from = tape.t.partition_point(|&t| t < ms + WAIT_MS);
    tape.t
        .iter()
        .zip(&tape.bm)
        .skip(from)
        .find(|(_, &bm)| bm == (sd > 0))
        .map(|(&t, _)| t)
}

/// МПП and МПУ of the prints from the fill's millisecond up to index `end` (excluded).
fn excursion(tape: &Tape, t_in: i64, end: usize, p_in: f64, sd: i8) -> Excursion {
    let from = tape.t.partition_point(|&t| t < t_in);
    tape.p
        .get(from..end.max(from))
        .into_iter()
        .flatten()
        .map(|&p| f64::from(sd) * (p - p_in) / p_in * 1e4)
        .fold(Excursion::default(), |e, v| Excursion {
            mfe_bps: e.mfe_bps.max(v),
            mae_bps: e.mae_bps.min(v),
        })
}

/// The index of the last print of a look: the touch print itself, or the last one up to the later moment.
fn last_of(tape: &Tape, touch_ix: usize, look: i64, now: i64) -> usize {
    if look == 0 {
        touch_ix
    } else {
        tape.t
            .partition_point(|&t| t <= now)
            .saturating_sub(1)
            .max(touch_ix)
    }
}

/// The items by coin, each list by fill time.
fn by_coin(items: &[Item]) -> Vec<(&str, Vec<usize>)> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, item) in items.iter().enumerate() {
        by.entry(&item.lot.coin).or_default().push(i);
    }
    let mut out: Vec<_> = by.into_iter().collect();
    for (_, v) in &mut out {
        v.sort_by_key(|&i| items.get(i).map(|x| x.lot.t_in));
    }
    out
}

/// One coin's tape over the joined spans of its lots.
fn tapes(
    items: &[Item],
    own: &[usize],
    coin: &str,
    world: &dyn World,
) -> (Vec<(i64, i64)>, Vec<Tape>) {
    let spans = joined(
        own.iter()
            .filter_map(|&i| items.get(i))
            .map(|x| {
                (
                    x.blow_ms.min(x.lot.t_in) - BEFORE_MS,
                    x.lot.t_out + AFTER_MS,
                )
            })
            .collect(),
    );
    let mut src = world.tape(coin);
    let tapes = spans.iter().map(|&(a, b)| src.slice(a, b)).collect();
    (spans, tapes)
}

/// The first pass: the touches of one coin's lots.
fn touches(items: &[Item], coin: &str, own: &[usize], world: &dyn World, clock: i64) -> Vec<Row> {
    let (spans, tapes) = tapes(items, own, coin, world);
    let mut rows = Vec::with_capacity(own.len() * LEVELS.len() * LOOKS.len());
    for &i in own {
        let Some(item) = items.get(i) else { continue };
        let l = &item.lot;
        let tape = holding(&spans, l.t_in).and_then(|k| tapes.get(k));
        // a tape with no print in the hour around the fill is not there
        let tape = tape.filter(|t| {
            let from = t.t.partition_point(|&v| v < l.t_in - marks::HOUR);
            t.t.get(from).is_some_and(|&v| v <= l.t_in)
        });
        let start = l.t_in + clock;
        let stop = tape.and_then(|t| first_against(t, start, l.t_out, l.p_in, l.sd, STOP_PCT));
        for level in LEVELS {
            let touch = tape.and_then(|t| first_against(t, start, l.t_out, l.p_in, l.sd, level));
            let clocks = CLOCKS.map(|c| {
                let t = tape?;
                let ix = first_against(t, l.t_in + c, l.t_out, l.p_in, l.sd, level)?;
                let ms = *t.t.get(ix)?;
                Some((ms, fills_at(t, ms, l.sd)))
            });
            for look in LOOKS {
                let mut out = false;
                let seen = tape.zip(touch).and_then(|(t, ix)| {
                    let ms = *t.t.get(ix)?;
                    let now = ms + look;
                    let stopped = stop.and_then(|k| t.t.get(k)).is_some_and(|&s| s <= now);
                    if look > 0 && (l.t_out <= now || stopped) {
                        out = true;
                        return None;
                    }
                    let end = match stop {
                        Some(k) => k + 1,
                        None => t.t.partition_point(|&v| v < l.t_out),
                    };
                    let last = last_of(t, ix, look, now);
                    Some(Seen {
                        ms,
                        now,
                        pre: BookState::Miss,
                        book_old: false,
                        sell: Sale::default(),
                        stop: stop.and_then(|k| Some((*t.t.get(k)?, Sale::default()))),
                        to_look: excursion(t, l.t_in, last + 1, l.p_in, l.sd),
                        to_stop: excursion(t, l.t_in, end, l.p_in, l.sd),
                        marks: [None; N_MARKS],
                    })
                });
                rows.push(Row {
                    item: i,
                    level,
                    look,
                    seen,
                    out,
                    no_tape: tape.is_none(),
                    clocks,
                });
            }
        }
    }
    rows
}

/// The move of one coin over the 60 s before each asked moment, %: between the last print before `t - 60 s` and the last print before `t`.
fn moves(coin: &str, at: &[i64], world: &dyn World) -> Vec<Option<f64>> {
    let spans = joined(at.iter().map(|&t| (t - MOVE_MS - LOOKBACK_MS, t)).collect());
    let mut src = world.tape(coin);
    let tapes: Vec<Tape> = spans.iter().map(|&(a, b)| src.slice(a, b)).collect();
    at.iter()
        .map(|&t| {
            let tape = tapes.get(holding(&spans, t - 1)?)?;
            let last_before = |x: i64| {
                let i = tape.t.partition_point(|&v| v < x).checked_sub(1)?;
                (*tape.t.get(i)? >= x - LOOKBACK_MS)
                    .then(|| tape.p.get(i).copied())
                    .flatten()
            };
            let (from, to) = (last_before(t - MOVE_MS)?, last_before(t)?);
            Some((to - from) / from * 100.0)
        })
        .collect()
}

/// The states of the book at the asked moments of the coin-hours.
struct Booked {
    by: HashMap<(String, i64), Asked>,
    max_age_ms: i64,
}

impl Booked {
    fn read(
        wanted: BTreeSet<(String, i64)>,
        world: &dyn World,
        threads: usize,
        max_age_ms: i64,
    ) -> Result<Self> {
        let mut hours: BTreeMap<(String, i64), Vec<i64>> = BTreeMap::new();
        for (coin, t) in wanted {
            hours
                .entry((coin, t.div_euclid(HOUR_MS)))
                .or_default()
                .push(t);
        }
        let hours: Vec<_> = hours.into_iter().collect();
        let read = each(threads, hours.len(), |i| {
            let ((coin, hour), at) = hours.get(i).context("hour")?;
            world
                .books(coin, *hour, at)
                .with_context(|| format!("{coin} hour {hour}"))
        })?;
        let mut by = HashMap::new();
        for (((coin, _), at), got) in hours.into_iter().zip(read) {
            for (t, a) in at.into_iter().zip(got) {
                by.insert((coin.clone(), t), a);
            }
        }
        Ok(Self { by, max_age_ms })
    }

    fn at(&self, coin: &str, t: i64) -> (BookState, Option<&Book>) {
        match self.by.get(&(coin.to_string(), t)) {
            None | Some(Asked::Miss) => (BookState::Miss, None),
            Some(Asked::NoBook) => (BookState::NoBook, None),
            Some(Asked::Book(b)) if b.age > self.max_age_ms => (BookState::Frozen, None),
            Some(Asked::Book(b)) => (BookState::Ok, Some(b)),
        }
    }

    /// The whole lot sold at market against the book `WAIT_MS` after `t`: maker entry, taker exit.
    fn sale(&self, l: &Lot, t: i64) -> Sale {
        let (state, book) = self.at(&l.coin, t + WAIT_MS);
        let px = book.map(|b| price(b, l.sd, l.notional() / l.p_in));
        let usd = px.map(|px| {
            let bps = f64::from(l.sd) * (px - l.p_in) / l.p_in * 1e4 - MAKER_BPS - TAKER_BPS;
            l.notional() * bps * 1e-4
        });
        Sale { state, px, usd }
    }
}

/// What the other tapes and the feed say at one look.
#[derive(Clone, Copy, Debug, Default)]
struct Around {
    others_move: Option<f64>,
    liq: Option<f64>,
}

/// The second pass, part one: the other coins of the day's list and the liquidations at every look.
fn around(items: &[Item], rows: &[Row], world: &dyn World, threads: usize) -> Result<Vec<Around>> {
    let mut asked: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    let mut lists: HashMap<i64, BTreeSet<String>> = HashMap::new();
    for r in rows {
        let Some(s) = r.seen else { continue };
        let list = lists.entry(s.now).or_insert_with(|| world.day_list(s.now));
        for coin in list.iter() {
            asked.entry(coin.clone()).or_default().insert(s.now);
        }
    }
    let asked: Vec<(String, Vec<i64>)> = asked
        .into_iter()
        .map(|(c, t)| (c, t.into_iter().collect()))
        .collect();
    let got = each(threads, asked.len(), |i| {
        let (coin, at) = asked.get(i).context("coin")?;
        Ok(moves(coin, at, world))
    })?;
    let mut moved: HashMap<(&str, i64), f64> = HashMap::new();
    for ((coin, at), got) in asked.iter().zip(&got) {
        for (&t, m) in at.iter().zip(got) {
            if let Some(m) = m {
                moved.insert((coin, t), *m);
            }
        }
    }
    each(threads, rows.len(), |i| {
        let r = rows.get(i).context("row")?;
        let (Some(s), Some(item)) = (r.seen, items.get(r.item)) else {
            return Ok(Around::default());
        };
        let l = &item.lot;
        // a long is filled by a blow down: the liquidated longs sell
        let liq = world.liqs(&l.coin, s.now - MOVE_MS, s.now)?.map(|v| {
            v.iter()
                .filter(|x| x.1 == (l.sd > 0))
                .fold(0.0, |sum, x| sum + x.2)
        });
        let others_move = lists.get(&s.now).and_then(|list| {
            let mut moves: Vec<f64> = list
                .iter()
                .filter(|c| **c != l.coin)
                .filter_map(|c| moved.get(&(c.as_str(), s.now)).copied())
                .collect();
            marks::median(&mut moves)
        });
        Ok(Around { others_move, liq })
    })
}

/// The books at the exit moments of the lots, as `book walk` takes them: a moment the store lacks is absent.
pub(super) fn walk_books(
    lots: &[Lot],
    world: &dyn World,
    threads: usize,
    max_age_ms: i64,
) -> Result<Books> {
    let wanted = lots
        .iter()
        .filter_map(|l| exit_moment(l, 0).map(|t| (l.coin.clone(), t)))
        .collect();
    let mut books = Books::new();
    for ((coin, t), a) in Booked::read(wanted, world, threads, max_age_ms)?.by {
        let book = match a {
            Asked::Miss => continue,
            Asked::NoBook => None,
            Asked::Book(b) => Some(b),
        };
        books.entry(coin).or_default().insert(t, book);
    }
    Ok(books)
}

/// The lowest and highest price of every minute of one UTC day of a coin (`None` = no print).
type DayBars = Vec<Option<(f64, f64)>>;

fn day_bars(tape: &Tape, day: i64) -> DayBars {
    let mut out: DayBars = vec![None; 1440];
    for (&t, &p) in tape.t.iter().zip(&tape.p) {
        let minute = usize::try_from((t - day * DAY_MS).div_euclid(MINUTE_MS));
        if let Some(slot) = minute.ok().and_then(|m| out.get_mut(m)) {
            *slot = Some(slot.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p))));
        }
    }
    out
}

/// The lowest (long) / highest (short) price of the 24 h up to `end`: the whole minutes from the bars (the far end to the minute), the minute
/// of `end` from the prints of the lot's own tape before `end`.
fn day_extreme(
    bars: &mut HashMap<i64, DayBars>,
    src: &mut dyn super::world::TapeSrc,
    tape: &Tape,
    end: i64,
    sd: i8,
) -> Option<f64> {
    let pick = |a: f64, b: f64| if sd > 0 { a.min(b) } else { a.max(b) };
    let minute_end = end.div_euclid(MINUTE_MS);
    let first = (end - DAY_MS).div_euclid(MINUTE_MS) + 1;
    let mut out: Option<f64> = None;
    let from = tape.t.partition_point(|&t| t < minute_end * MINUTE_MS);
    let to = tape.t.partition_point(|&t| t < end);
    for &p in tape.p.get(from..to.max(from)).into_iter().flatten() {
        out = Some(out.map_or(p, |o| pick(o, p)));
    }
    for minute in first..minute_end {
        let day = minute.div_euclid(1440);
        let of_day = bars
            .entry(day)
            .or_insert_with(|| day_bars(&src.slice(day * DAY_MS, (day + 1) * DAY_MS), day));
        let bar = usize::try_from(minute.rem_euclid(1440))
            .ok()
            .and_then(|m| of_day.get(m).copied().flatten());
        if let Some((lo, hi)) = bar {
            let v = if sd > 0 { lo } else { hi };
            out = Some(out.map_or(v, |o| pick(o, v)));
        }
    }
    out
}

/// The third pass: the marks of one coin's looks.
fn marked(
    items: &[Item],
    coin: &str,
    own: &[usize],
    rows: &[(usize, &Row, Around)],
    world: &dyn World,
    books: &Booked,
) -> Vec<(usize, [Option<f64>; N_MARKS])> {
    let (spans, tapes) = tapes(items, own, coin, world);
    let mut days = world.tape(coin);
    let mut bars: HashMap<i64, DayBars> = HashMap::new();
    let mut extremes: HashMap<(i64, i8), Option<f64>> = HashMap::new();
    // identical looks (the grids and the sets fill on one print) are computed once
    type Same = (i64, i64, u64, i8, i64, i64, i64, u64, u64);
    let mut done: HashMap<Same, [Option<f64>; N_MARKS]> = HashMap::new();
    let mut out = Vec::with_capacity(rows.len());
    // by time: the day bars are asked forwards
    let mut rows: Vec<&(usize, &Row, Around)> = rows.iter().collect();
    rows.sort_by_key(|r| r.1.seen.map(|s| s.now));
    for &&(n, r, near) in &rows {
        let (Some(s), Some(item)) = (r.seen, items.get(r.item)) else {
            continue;
        };
        let l = &item.lot;
        let Some(tape) = holding(&spans, l.t_in).and_then(|k| tapes.get(k)) else {
            continue;
        };
        // no print of its millisecond before the touch print is beyond the level: the search from `s.ms` finds it
        let Some(touch_ix) = first_against(tape, s.ms, l.t_out, l.p_in, l.sd, r.level) else {
            continue;
        };
        let last = last_of(tape, touch_ix, r.look, s.now);
        let same = (
            l.t_in,
            item.blow_ms,
            l.p_in.to_bits(),
            l.sd,
            item.macd_off,
            s.now,
            i64::try_from(last).unwrap_or(i64::MAX),
            r.level.to_bits(),
            item.blow_pct.unwrap_or(f64::NAN).to_bits(),
        );
        if let Some(v) = done.get(&same) {
            out.push((n, *v));
            continue;
        }
        let end = item.blow_ms - marks::BEFORE_BLOW_MS;
        let extreme = *extremes
            .entry((end, l.sd))
            .or_insert_with(|| day_extreme(&mut bars, days.as_mut(), tape, end, l.sd));
        let pre = books.at(&l.coin, s.now - 1).1;
        let (Some(t), Some(p), Some(usd), Some(bm)) = (
            tape.t.get(..=last),
            tape.p.get(..=last),
            tape.usd.get(..=last),
            tape.bm.get(..=last),
        ) else {
            continue;
        };
        let values = marks::all(&At {
            sd: f64::from(l.sd),
            p_in: l.p_in,
            t_in: l.t_in,
            blow_ms: item.blow_ms,
            level: r.level,
            touch_ms: s.ms,
            now: s.now,
            t,
            p,
            usd,
            bm,
            macd_off: item.macd_off,
            pre,
            blow_pct: item.blow_pct,
            others_move: near.others_move,
            liq_usd: near.liq,
            day_extreme: extreme,
        });
        done.insert(same, values);
        out.push((n, values));
    }
    out
}

/// Every lot at every level and look, in the order of `items` (then of `LEVELS`, then of `LOOKS`). `clock`: the touch is looked for this
/// long after the fill.
pub fn count(
    items: &[Item],
    world: &dyn World,
    threads: usize,
    max_age_ms: i64,
    clock: i64,
) -> Result<Vec<Row>> {
    let coins = by_coin(items);
    let mut rows: Vec<Row> = each(threads, coins.len(), |i| {
        let (coin, own) = coins.get(i).context("coin")?;
        Ok(touches(items, coin, own, world, clock))
    })?
    .into_iter()
    .flatten()
    .collect();
    rows.sort_by(|a, b| {
        a.item
            .cmp(&b.item)
            .then(a.level.total_cmp(&b.level))
            .then(a.look.cmp(&b.look))
    });

    let near = around(items, &rows, world, threads)?;
    let mut wanted = BTreeSet::new();
    for r in &rows {
        let (Some(s), Some(item)) = (r.seen, items.get(r.item)) else {
            continue;
        };
        let coin = &item.lot.coin;
        wanted.insert((coin.clone(), s.now - 1));
        wanted.insert((coin.clone(), s.now + WAIT_MS));
        if let Some((ms, _)) = s.stop {
            wanted.insert((coin.clone(), ms + WAIT_MS));
        }
    }
    let books = Booked::read(wanted, world, threads, max_age_ms)?;

    let mut of_coin: HashMap<&str, Vec<(usize, &Row, Around)>> = HashMap::new();
    for (n, (r, a)) in rows.iter().zip(&near).enumerate() {
        if let Some(item) = items.get(r.item) {
            of_coin.entry(&item.lot.coin).or_default().push((n, r, *a));
        }
    }
    let values = each(threads, coins.len(), |i| {
        let (coin, own) = coins.get(i).context("coin")?;
        let list = of_coin.get(coin).map_or(&[][..], Vec::as_slice);
        Ok(marked(items, coin, own, list, world, &books))
    })?;

    for (n, v) in values.into_iter().flatten() {
        if let Some(s) = rows.get_mut(n).and_then(|r| r.seen.as_mut()) {
            s.marks = v;
        }
    }
    for r in &mut rows {
        let (Some(s), Some(item)) = (r.seen.as_mut(), items.get(r.item)) else {
            continue;
        };
        let l = &item.lot;
        let (state, book) = books.at(&l.coin, s.now - 1);
        s.pre = state;
        s.book_old = book.is_some_and(|b| s.now - 1 - b.age < l.t_in);
        s.sell = books.sale(l, s.now);
        if let Some((ms, sale)) = s.stop.as_mut() {
            *sale = books.sale(l, *ms);
        }
    }
    Ok(rows)
}
