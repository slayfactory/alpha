//! H-593, `enter-at-once.md`: where the stick has stopped with much money ahead (`reach` of H-591, high third), is there money
//! in going in at once? Two entries 4 ms after the send (market through the book; post-only at the best of our side), two stops,
//! three ways out; live's limit at the extreme on the same moments beside. `blind` reads nothing after the order's arrival.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::book::{self, Book, Rec};
use super::data::{self, Arrival, Print, Quote, Stick};
use super::flight;
use super::fresh::{self, Row, FIRST, LAST};
use super::stats::{self, Draws};

/// News of a print to us, and our order to the venue, µs each.
const NEWS: i64 = 4_000;
const FLIGHT: i64 = 4_000;
/// A book record further than this past an order's arrival is not "the book then", µs.
const FAR: i64 = 100_000;
const TAKER: f64 = 0.000_35;
const MAKER: f64 = 0.000_14;
/// $ lost at the stop with fees, and the largest lot.
const RISK: f64 = 5.0;
const CAP: f64 = 500.0;
/// Our post-only order's life and live's, ms.
const OURS_LIFE: i64 = 1_000;
const LIVE_LIFE: i64 = 5_000;
/// Live's stand-in way out and the longest wait for a return, ms.
const HOLD: i64 = 10_000;
const WAIT: i64 = 60_000;
const DRAWS: usize = 2_000;
const DEPOSIT: f64 = 500.0;

const ENTRIES: [&str; 2] = ["market", "post-only"];
const STOPS: [&str; 2] = ["extreme", "quarter beyond"];
/// The last two were added before any money was read (the verifier of H-591: the mark speaks of the next second only).
const EXITS: [&str; 5] = ["10 s", "half back", "whole back", "1 s", "3 s"];
/// The frozen mark first; the two added count the takers' $ of the 100 ms by their arrival: the same ratio, and the push with no book.
const MARKS: [&str; 3] = ["reach", "reach, arrived", "push alone, arrived"];
const SETS: [&str; 3] = ["one a stick, first", "live's moments", "third of the way"];

fn price(p: i64) -> f64 {
    f64_from_i64(p) * 1e-8
}

/// The book of the records up to `i`, from the last whole state at or before it.
fn book_upto(recs: &[Rec], i: usize) -> Book {
    let mut book = Book::default();
    let upto = recs.get(..=i).unwrap_or(recs);
    let from = upto.iter().rposition(|r| r.state).unwrap_or(0);
    for r in upto.iter().skip(from) {
        if r.state {
            book.clear();
        }
        for &(p, a) in &r.levels {
            book.set(p, a);
        }
    }
    book
}

/// The levels a taker meets, best first: `(price $, size)`.
pub fn levels(book: &Book, buy: bool) -> Box<dyn Iterator<Item = (f64, f64)> + '_> {
    let f = |(p, a): (&i64, &f64)| (price(*p), *a);
    if buy {
        Box::new(book.asks.iter().map(f))
    } else {
        Box::new(book.bids.iter().rev().map(f))
    }
}

/// A taker of `usd` dollars walked through the levels: the average price. The rest past the last level takes its price.
pub fn walk_usd(levels: impl Iterator<Item = (f64, f64)>, usd: f64) -> Option<f64> {
    let (mut left, mut qty, mut last) = (usd, 0.0, None);
    for (p, a) in levels {
        let take = (p * a).min(left);
        qty += take / p;
        left -= take;
        last = Some(p);
        if left <= 0.0 {
            break;
        }
    }
    qty += left.max(0.0) / last?;
    Some(usd / qty)
}

/// A taker of `size` of the coin walked through the levels: the average price.
pub fn walk_size(levels: impl Iterator<Item = (f64, f64)>, size: f64) -> Option<f64> {
    let (mut left, mut money, mut last) = (size, 0.0, None);
    for (p, a) in levels {
        let take = a.min(left);
        money += take * p;
        left -= take;
        last = Some(p);
        if left <= 0.0 {
            break;
        }
    }
    money += left.max(0.0) * last?;
    Some(money / size)
}

/// Where an order's price came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Book,
    Quote,
    Print,
}

struct Day {
    recs: Vec<Rec>,
    quotes: Vec<Quote>,
}

/// What a taker meets at `at` µs (the exchange's clock): the first book record at or after it if near, else the best quote then,
/// else the first print from it.
fn meet<T>(
    day: &Day,
    prints: &[Print],
    at: i64,
    buy: bool,
    walk: impl FnOnce(Box<dyn Iterator<Item = (f64, f64)> + '_>) -> Option<T>,
    flat: impl Fn(f64) -> T,
) -> Option<(T, Source)> {
    let j = day.recs.partition_point(|r| r.t < at);
    if day.recs.get(j).is_some_and(|r| r.t - at <= FAR) {
        let book = book_upto(&day.recs, j);
        if let Some(x) = walk(levels(&book, buy)) {
            return Some((x, Source::Book));
        }
    }
    let q = day
        .quotes
        .get(..day.quotes.partition_point(|q| q.t <= at))
        .and_then(<[Quote]>::last)
        .filter(|q| at - q.t <= 2_000_000);
    if let Some(q) = q {
        return Some((flat(price(if buy { q.ask } else { q.bid })), Source::Quote));
    }
    let ms = at.div_euclid(1_000);
    prints
        .get(prints.partition_point(|x| x.t < ms))
        .map(|x| (flat(price(x.p)), Source::Print))
}

/// One send: a moment of a stick.
#[derive(Clone, Copy, Debug)]
struct Send {
    d: i64,
    ref_p: i64,
    ext: i64,
    ts: i64,
    /// the price step of the coin, a share of the price
    step: f64,
    /// arrival of the calling print in Tokyo, µs
    at: i64,
}

fn stop_price(s: &Send, kind: usize) -> f64 {
    let ext = f64_from_i64(s.ext);
    let p = if kind == 0 {
        ext * (1.0 + f64_from_i64(s.d) * s.step.max(0.001))
    } else {
        ext + 0.25 * (ext - f64_from_i64(s.ref_p))
    };
    p * 1e-8
}

fn lot(dist: f64, fee_in: f64) -> f64 {
    (RISK / (dist + fee_in + TAKER)).min(CAP)
}

/// An entry that filled.
#[derive(Clone, Copy, Debug)]
struct In {
    /// ms
    t: i64,
    price: f64,
    size: f64,
    usd: f64,
    fee: f64,
    /// the first print after the fill
    from: usize,
}

/// A lot from its fill to its way out.
#[derive(Clone, Copy, Debug)]
pub struct Trade {
    pub usd: f64,
    pub pnl: f64,
    pub t_in: i64,
    pub t_out: i64,
    /// furthest against us before the way out, a share of the entry price
    pub against: f64,
    /// ms from the fill to the stop's print
    pub stopped: Option<i64>,
}

/// The book known at the send: the last record arrived by it, not older than 2 s.
fn known(day: &Day, s: &Send) -> Option<Book> {
    let i = day.recs.partition_point(|r| r.loc <= s.at).checked_sub(1)?;
    let r = day.recs.get(i)?;
    (s.at - r.loc <= 2_000_000).then(|| book_upto(&day.recs, i))
}

/// The entry of kind `entry` for a stop at `stop` $; the source of the price at arrival. `None`: no book at the send, or no fill.
fn enter(
    day: &Day,
    prints: &[Print],
    s: &Send,
    seen: &Book,
    entry: usize,
    stop: f64,
) -> Option<(In, Source)> {
    let buy = s.d < 0;
    let arrive = s.at + FLIGHT;
    let ms = (arrive + 999).div_euclid(1_000);
    if entry == 0 {
        let best = levels(seen, buy).next()?.0;
        let usd = lot((best - stop).abs() / best, TAKER);
        let (p, source) = meet(day, prints, arrive, buy, |l| walk_usd(l, usd), |p| p)?;
        let from = prints.partition_point(|x| x.t <= ms);
        return Some((
            In {
                t: ms,
                price: p,
                size: usd / p,
                usd,
                fee: TAKER,
                from,
            },
            source,
        ));
    }
    let best = levels(seen, !buy).next()?.0;
    let (other, source) = meet(
        day,
        prints,
        arrive,
        buy,
        |mut l| l.next().map(|x| x.0),
        |p| p,
    )?;
    // a post-only order that would cross is refused
    if (buy && other <= best) || (!buy && other >= best) {
        return None;
    }
    let d = f64_from_i64(s.d);
    let from = prints.partition_point(|x| x.t < ms);
    let (i, x) = prints
        .iter()
        .enumerate()
        .skip(from)
        .take_while(|(_, x)| x.t <= ms + OURS_LIFE)
        .find(|(_, x)| d * (price(x.p) - best) > best * 1e-9)?;
    let usd = lot((best - stop).abs() / best, MAKER);
    Some((
        In {
            t: x.t,
            price: best,
            size: usd / best,
            usd,
            fee: MAKER,
            from: i + 1,
        },
        source,
    ))
}

/// From the fill to the way out: the stop (news and flight, walked through the book), else the target limit or the clock.
fn leave(day: &Day, prints: &[Print], s: &Send, i: &In, stop: f64, exit: usize) -> Option<Trade> {
    let buy = s.d < 0;
    let d = f64_from_i64(s.d);
    let hold = match exit {
        0 => HOLD,
        3 => 1_000,
        4 => 3_000,
        _ => WAIT,
    };
    let end = i.t + hold;
    let target = (exit == 1 || exit == 2).then(|| {
        let f = if exit == 1 { 0.5 } else { 1.0 };
        1e-8 * (f64_from_i64(s.ext) + f * f64_from_i64(s.ref_p - s.ext))
    });
    let placed = i.t + (NEWS + FLIGHT) / 1_000;
    let taker = |at_ms: i64| {
        meet(
            day,
            prints,
            at_ms * 1_000,
            !buy,
            |l| walk_size(l, i.size),
            |p| p,
        )
        .map(|x| (x.0, TAKER, at_ms))
    };
    let mut against: f64 = 0.0;
    let (mut out, mut stopped) = (None, None);
    for x in prints.iter().skip(i.from).take_while(|x| x.t <= end) {
        let p = price(x.p);
        against = against.max(d * (p - i.price) / i.price);
        if d * (p - stop) >= -stop * 1e-9 {
            stopped = Some(x.t - i.t);
            out = taker(x.t + (NEWS + FLIGHT) / 1_000);
            break;
        }
        if let Some(t) = target {
            if x.t >= placed && d * (p - t) < -t * 1e-9 {
                out = Some((t, MAKER, x.t));
                break;
            }
        }
    }
    let (p, fee, t_out) = out.or_else(|| taker(end + (NEWS + FLIGHT) / 1_000))?;
    let way = if buy { 1.0 } else { -1.0 };
    Some(Trade {
        usd: i.usd,
        pnl: way * (p - i.price) * i.size - i.fee * i.price * i.size - fee * p * i.size,
        t_in: i.t,
        t_out,
        against,
        stopped,
    })
}

/// The takers' $ in the stick's direction of the prints of `(ts - 100, ts]` that had arrived by `at`. A print of the tape takes
/// the arrived share of the prints of its ms, price and side (of its ms and side if none has that price; with none at all it
/// counts when its ms is at least 10 ms before the send's).
pub fn arrived_takers(
    tape: &[(i64, i64, bool, f64)],
    arrivals: &[Arrival],
    d: i64,
    ts: i64,
    at: i64,
) -> f64 {
    let from = arrivals.partition_point(|a| a.t <= ts - 100);
    let window: Vec<&Arrival> = arrivals
        .iter()
        .skip(from)
        .take_while(|a| a.t <= ts)
        .collect();
    let share = |t: i64, p: Option<i64>, bm: bool| {
        let of = window
            .iter()
            .filter(|a| a.t == t && a.bm == bm && p.is_none_or(|p| a.p == p));
        let (all, here) = of.fold((0.0, 0.0), |(n, k), a| {
            (n + 1.0, k + f64::from(u8::from(a.loc <= at)))
        });
        (all > 0.0).then(|| here / all)
    };
    tape.iter()
        .filter(|x| x.0 > ts - 100 && x.0 <= ts && x.2 == (d < 0))
        .map(|&(t, p, bm, usd)| {
            let part = share(t, Some(p), bm)
                .or_else(|| share(t, None, bm))
                .unwrap_or_else(|| f64::from(u8::from(t <= ts - 10)));
            usd * part
        })
        .sum()
}

/// Live's limit at the extreme on the same moment: sent at the send, life 5 s, live's stop, out after 10 s.
fn live_limit(day: &Day, prints: &[Print], s: &Send) -> Option<Trade> {
    if flight::refused(prints, s.d, s.ext, s.ts) {
        return None;
    }
    let ms = (s.at + FLIGHT + 999).div_euclid(1_000);
    let from = prints.partition_point(|x| x.t < ms);
    let sale = s.d < 0;
    let (k, x) = prints
        .iter()
        .enumerate()
        .skip(from)
        .take_while(|(_, x)| x.t <= ms + LIVE_LIFE)
        .find(|(_, x)| s.d * (x.p - s.ext) > 0 && x.bm == sale)?;
    let frac = fresh::stop_frac(s.ref_p, s.ext);
    let at = price(s.ext);
    let stop = at * (1.0 + f64_from_i64(s.d) * frac);
    let usd = lot(frac, MAKER);
    let i = In {
        t: x.t,
        price: at,
        size: usd / at,
        usd,
        fee: MAKER,
        from: k + 1,
    };
    leave(day, prints, s, &i, stop, 0)
}

/// One moment with everything done on it.
struct Done {
    row: Row,
    /// by `MARKS`: the value, and its third (0 low .. 2 high = predicted over)
    value: [f64; 3],
    third: [Option<usize>; 3],
    first_of_stick: bool,
    /// by entry: the $ of the lot by the extreme stop and the source of the price at arrival; `None` = no book at the send
    plan: [Option<(f64, Source)>; 2],
    /// entry x stop x exit
    trades: Vec<Option<Trade>>,
    live: Option<Trade>,
}

fn variant(entry: usize, stop: usize, exit: usize) -> usize {
    (entry * STOPS.len() + stop) * EXITS.len() + exit
}

/// Where the files are.
pub struct Inputs<'a> {
    /// `fresh.tsv` of H-591: the moments and their `reach`
    pub marks: &'a Path,
    pub book: &'a Path,
    /// the kept prints with their arrivals (`.tr`)
    pub trades: &'a Path,
    /// the kept best quotes (`.q`)
    pub quotes: &'a Path,
    pub ticks: Option<&'a Path>,
}

/// The third of a value between two borders: 0 low, 2 high.
fn third_of(v: f64, borders: Option<&(f64, f64)>) -> Option<usize> {
    let &(lo, hi) = borders?;
    (!v.is_nan()).then(|| usize::from(v > lo) + usize::from(v > hi))
}

/// The thirds of every moment: of `reach` by H-591's frozen borders, of the added marks by borders over all the moments here, by
/// kind and step class.
fn set_thirds(done: &mut [Done], frozen: &HashMap<(u8, bool, &'static str), (f64, f64)>) {
    let mut own: HashMap<(u8, bool, usize), (f64, f64)> = HashMap::new();
    for mark in 1..MARKS.len() {
        for kind in [2, 3] {
            for fine in [true, false] {
                let mut v: Vec<f64> = done
                    .iter()
                    .filter(|x| x.row.kind == kind && (x.row.step < 0.01) == fine)
                    .filter_map(|x| x.value.get(mark).copied())
                    .filter(|v| !v.is_nan())
                    .collect();
                v.sort_by(f64::total_cmp);
                own.insert(
                    (kind, fine, mark),
                    (
                        stats::quantile(&v, 1.0 / 3.0),
                        stats::quantile(&v, 2.0 / 3.0),
                    ),
                );
            }
        }
    }
    for x in done {
        let (kind, fine) = (x.row.kind, x.row.step < 0.01);
        let [reach, arrived, push] = x.value;
        x.third = [
            third_of(reach, frozen.get(&(kind, fine, "reach"))),
            third_of(arrived, own.get(&(kind, fine, 1))),
            third_of(push, own.get(&(kind, fine, 2))),
        ];
    }
}

/// What every coin-day is marked by.
struct Shared {
    /// (coin, t0) -> the ms and kind of the stick's first moment
    firsts: HashMap<(String, i64), (i64, u8)>,
    outcomes: bool,
}

fn coin_day(
    input: &Inputs,
    shared: &Shared,
    coin: &str,
    day: i64,
    sticks: &[Stick],
    rows: &[&Row],
) -> Result<Vec<Done>> {
    let outcomes = shared.outcomes;
    let ticks = input.ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut tape = CoinTape::new(&ticks, coin);
    let date = data::date_of(day)?;
    let files = Day {
        recs: book::read_store(&input.book.join(format!("{coin}-{date}.bk")))?,
        quotes: data::read_quotes(&input.quotes.join(format!("{coin}-{date}.q")))?,
    };
    let arrivals: Vec<Arrival> =
        data::read_arrivals(&input.trades.join(format!("{coin}-{date}.tr")))?;
    // the print that called each moment, for its arrival
    let called: HashMap<(i64, u8, i64), i64> = fresh::moments_of(&mut tape, sticks)
        .iter()
        .flat_map(|(s, ms)| ms.iter().map(move |m| ((s.t0, m.kind, m.ts), m.p)))
        .collect();
    let mut out = Vec::new();
    for &row in rows {
        let p = called
            .get(&(row.t0, row.kind, row.ts))
            .with_context(|| format!("no moment {} {}", row.t0, row.ts))?;
        let Some(at) = fresh::arrival(&arrivals, row.d, row.ts, Some(*p)) else {
            continue;
        };
        let s = Send {
            d: row.d,
            ref_p: row.ref_p,
            ext: row.ext,
            ts: row.ts,
            step: row.step / 100.0,
            at,
        };
        let end = row.ts + if outcomes { WAIT + 5_000 } else { OURS_LIFE };
        let prints = data::tape(&mut tape, row.ts - 1_000, end + 2_000);
        let seen = known(&files, &s);
        let (slice, usd, bm) = tape.slice_usd_bm(row.ts - 100, row.ts + 1, row.ts - 100);
        let window: Vec<(i64, i64, bool, f64)> = slice
            .t
            .iter()
            .zip(&slice.pe8)
            .zip(&bm)
            .zip(&usd)
            .map(|(((&t, &p), &bm), &usd)| (t, p, bm, usd))
            .collect();
        let taker = arrived_takers(&window, &arrivals, row.d, row.ts, at);
        let mut plan = [None, None];
        let mut trades = vec![None; ENTRIES.len() * STOPS.len() * EXITS.len()];
        if let Some(seen) = &seen {
            for entry in 0..ENTRIES.len() {
                for stop in 0..STOPS.len() {
                    let level = stop_price(&s, stop);
                    let got = enter(&files, &prints, &s, seen, entry, level);
                    // blind reads the lot and the source of the market order only: a post-only fill is after the arrival
                    if stop == 0 && entry == 0 {
                        if let Some(slot) = plan.get_mut(entry) {
                            *slot = got.map(|(i, src)| (i.usd, src));
                        }
                    }
                    let Some((i, _)) = got.filter(|_| outcomes) else {
                        continue;
                    };
                    for exit in 0..EXITS.len() {
                        if let Some(slot) = trades.get_mut(variant(entry, stop, exit)) {
                            *slot = leave(&files, &prints, &s, &i, level, exit);
                        }
                    }
                }
            }
        }
        out.push(Done {
            row: row.clone(),
            value: [
                row.m.reach,
                fresh::over(row.m.money, taker),
                fresh::over(1.0, taker),
            ],
            third: [None; 3],
            first_of_stick: shared.firsts.get(&(row.coin.clone(), row.t0))
                == Some(&(row.ts, row.kind)),
            plan,
            trades,
            live: outcomes.then(|| live_limit(&files, &prints, &s)).flatten(),
        });
    }
    Ok(out)
}

fn in_set(x: &Done, set: usize) -> bool {
    match set {
        0 => x.first_of_stick,
        1 => x.row.kind == 2,
        _ => x.row.kind == 3,
    }
}

/// A lot with what it is grouped by.
#[derive(Clone, Copy)]
struct Lot<'a> {
    done: &'a Done,
    t: Trade,
}

fn day_key(x: &Done) -> String {
    format!("{}|{}", x.row.coin, x.row.day)
}

/// Mean R a lot and its 95 % band by coin-days.
fn r_band(lots: &[Lot]) -> (f64, f64, f64) {
    let mut days: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for l in lots {
        let c = days.entry(day_key(l.done)).or_default();
        c.0 += 1.0;
        c.1 += l.t.pnl / RISK;
    }
    let cells: Vec<(f64, f64)> = days.values().copied().collect();
    let mean = |v: &mut dyn Iterator<Item = (f64, f64)>| {
        let (n, r) = v.fold((0.0, 0.0), |a, c| (a.0 + c.0, a.1 + c.1));
        r / n
    };
    let mut draws = Draws::new();
    let v = stats::finite_sorted((0..DRAWS).map(|_| {
        mean(&mut (0..cells.len()).filter_map(|_| cells.get(draws.below(cells.len())).copied()))
    }));
    (
        mean(&mut cells.iter().copied()),
        stats::quantile(&v, 0.025),
        stats::quantile(&v, 0.975),
    )
}

/// R a lot of `a` less that of `b`, with its band by coin-days drawn together.
fn r_over(a: &[Lot], b: &[Lot]) -> (f64, f64, f64) {
    let mut days: BTreeMap<String, [(f64, f64); 2]> = BTreeMap::new();
    for (i, lots) in [a, b].into_iter().enumerate() {
        for l in lots {
            if let Some(c) = days.entry(day_key(l.done)).or_default().get_mut(i) {
                c.0 += 1.0;
                c.1 += l.t.pnl / RISK;
            }
        }
    }
    let cells: Vec<[(f64, f64); 2]> = days.values().copied().collect();
    let diff = |v: &mut dyn Iterator<Item = [(f64, f64); 2]>| {
        let [x, y] = v.fold([(0.0, 0.0); 2], |mut t, c| {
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

/// The deepest fall of the running sum of $ in the order the lots were closed.
pub fn fall(mut lots: Vec<(i64, f64)>) -> f64 {
    lots.sort_by_key(|x| x.0);
    let (mut sum, mut top, mut deep) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (_, pnl) in lots {
        sum += pnl;
        top = top.max(sum);
        deep = deep.max(top - sum);
    }
    deep
}

const HEAD: &str = "| lots | won of 100 | mean win / mean loss | R a lot [95 %] | $ in 10 days | $ a day | % of 500 $ | minuses, $ | fall, $ | worst, $ | against before the way out, %: mean / max | stopped <= 0.1 s / 1 s of 100 | live's limit on these moments: filled, $ | ours live never fills |";

/// The cells of one row of lots, and the moments they were taken from (for live's limit beside).
fn line(lots: &[Lot], moments: &[&Done]) -> String {
    let n = f64_from_usize(lots.len());
    let wins: Vec<f64> = lots.iter().map(|l| l.t.pnl).filter(|p| *p > 0.0).collect();
    let losses: Vec<f64> = lots.iter().map(|l| l.t.pnl).filter(|p| *p <= 0.0).collect();
    let sum: f64 = lots.iter().map(|l| l.t.pnl).sum();
    let minus: f64 = losses.iter().sum();
    let ratio = (wins.iter().sum::<f64>() / f64_from_usize(wins.len()))
        / (-minus / f64_from_usize(losses.len()));
    let (r, lo, hi) = r_band(lots);
    let against: f64 = lots.iter().map(|l| l.t.against).sum::<f64>() / n;
    let worst_against = lots.iter().map(|l| l.t.against).fold(0.0, f64::max);
    let stopped = |ms: i64| {
        100.0
            * f64_from_usize(
                lots.iter()
                    .filter(|l| l.t.stopped.is_some_and(|t| t <= ms))
                    .count(),
            )
            / n
    };
    let live: Vec<f64> = moments
        .iter()
        .filter_map(|x| x.live.map(|t| t.pnl))
        .collect();
    let alone = lots.iter().filter(|l| l.done.live.is_none()).count();
    format!(
        "| {} | {:.0} | {ratio:.2} | {r:+.3} [{lo:+.3} .. {hi:+.3}] | {sum:+.1} | {:+.2} | {:+.1} | {minus:.1} | {:.1} | {:.1} | {:.2} / {:.1} | {:.0} / {:.0} | {}, {:+.1} | {alone} |",
        lots.len(),
        100.0 * f64_from_usize(wins.len()) / n,
        sum / 10.0,
        100.0 * sum / DEPOSIT,
        fall(lots.iter().map(|l| (l.t.t_out, l.t.pnl)).collect()),
        lots.iter().map(|l| l.t.pnl).fold(0.0, f64::min),
        100.0 * against,
        100.0 * worst_against,
        stopped(100),
        stopped(1_000),
        live.len(),
        live.iter().sum::<f64>(),
    )
}

struct Cuts {
    way: (f64, f64),
    vol: (f64, f64),
}

fn halves3(v: impl Iterator<Item = f64>) -> (f64, f64) {
    let v = stats::finite_sorted(v);
    (
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
    )
}

/// The key of the largest sum of $ among the lots.
fn best_key<K: Ord + Clone>(lots: &[Lot], key: impl Fn(&Lot) -> K, n: usize) -> Vec<K> {
    let mut sum: BTreeMap<K, f64> = BTreeMap::new();
    for l in lots {
        *sum.entry(key(l)).or_default() += l.t.pnl;
    }
    let mut v: Vec<(K, f64)> = sum.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(n).map(|x| x.0).collect()
}

/// The strata of one row of lots: name and the lots of it.
fn strata<'a>(lots: &[Lot<'a>], cuts: &Cuts) -> Vec<(String, Vec<Lot<'a>>)> {
    let keep = |f: &dyn Fn(&Lot<'a>) -> bool| lots.iter().copied().filter(f).collect::<Vec<_>>();
    let coins = best_key(lots, |l| l.done.row.coin.clone(), 3);
    let hours = best_key(lots, |l| l.done.row.ts.div_euclid(3_600_000), 1);
    let days = best_key(lots, |l| l.done.row.day, 1);
    let third = |x: f64, (lo, hi): (f64, f64)| 1 + usize::from(x > lo) + usize::from(x > hi);
    let mut v = vec![
        ("all".to_string(), lots.to_vec()),
        ("long".to_string(), keep(&|l| l.done.row.d < 0)),
        ("short".to_string(), keep(&|l| l.done.row.d > 0)),
        ("fine step".to_string(), keep(&|l| l.done.row.step < 0.01)),
        (
            "coarse step".to_string(),
            keep(&|l| l.done.row.step >= 0.01),
        ),
        (
            "without the best 3 coins".to_string(),
            keep(&|l| !coins.contains(&l.done.row.coin)),
        ),
        (
            "without the best hour".to_string(),
            keep(&|l| !hours.contains(&l.done.row.ts.div_euclid(3_600_000))),
        ),
        (
            "without the best day".to_string(),
            keep(&|l| !days.contains(&l.done.row.day)),
        ),
    ];
    for t in 1..=3 {
        v.push((
            format!("way third {t}"),
            keep(&|l| third(l.done.row.way, cuts.way) == t),
        ));
        v.push((
            format!("day $ third {t}"),
            keep(&|l| third(l.done.row.dayvol, cuts.vol) == t),
        ));
    }
    v
}

const THIRDS: [&str; 3] = ["low", "middle", "high"];

fn of_third(x: &Done, mark: usize, third: usize) -> bool {
    x.third.get(mark).copied().flatten() == Some(third)
}

fn lots_of<'a>(done: &'a [Done], set: usize, mark: usize, third: usize, v: usize) -> Vec<Lot<'a>> {
    done.iter()
        .filter(|x| in_set(x, set) && of_third(x, mark, third))
        .filter_map(|x| {
            x.trades
                .get(v)
                .copied()
                .flatten()
                .map(|t| Lot { done: x, t })
        })
        .collect()
}

/// Lots in the order of their fills on one deposit: a lot is taken when the open ones leave it room.
pub fn on_deposit(mut lots: Vec<(i64, i64, f64, f64)>, deposit: f64) -> (usize, f64) {
    lots.sort_by_key(|x| x.0);
    let mut open: Vec<(i64, f64)> = Vec::new();
    let (mut n, mut sum) = (0, 0.0);
    for (t_in, t_out, usd, pnl) in lots {
        open.retain(|x| x.0 > t_in);
        if open.iter().map(|x| x.1).sum::<f64>() + usd <= deposit + 1e-9 {
            open.push((t_out, usd));
            n += 1;
            sum += pnl;
        }
    }
    (n, sum)
}

fn tables(done: &[Done]) -> Result<String> {
    let cuts = Cuts {
        way: halves3(done.iter().map(|x| x.row.way)),
        vol: halves3(done.iter().map(|x| x.row.dayvol)),
    };
    let mut t = String::from("# H-593 reading\n\n## The bar (one a stick, market, stop at the extreme, 10 s, high third of `reach`)\n\n");
    let v = variant(0, 0, 0);
    let high = lots_of(done, 0, 0, 2, v);
    let mut rest = lots_of(done, 0, 0, 0, v);
    rest.extend(lots_of(done, 0, 0, 1, v));
    let (r, lo, hi) = r_band(&high);
    let (d, dlo, dhi) = r_over(&high, &rest);
    writeln!(
        t,
        "R a lot {r:+.3} [{lo:+.3} .. {hi:+.3}] on {} lots; above the other two thirds by {d:+.3} [{dlo:+.3} .. {dhi:+.3}] ({} lots). {}.\n",
        high.len(),
        rest.len(),
        if lo > 0.0 && dlo > 0.0 { "Met" } else { "Not met" }
    )?;
    writeln!(
        t,
        "## Rows\n\n| moments | entry | stop | way out | third | stratum {HEAD}\n|{}|",
        "---|".repeat(20)
    )?;
    for (set, name) in SETS.iter().enumerate() {
        for (entry, en) in ENTRIES.iter().enumerate() {
            for (stop, sn) in STOPS.iter().enumerate() {
                for (exit, xn) in EXITS.iter().enumerate() {
                    for (third, tn) in THIRDS.iter().enumerate() {
                        let lots = lots_of(done, set, 0, third, variant(entry, stop, exit));
                        let all: Vec<&Done> = done
                            .iter()
                            .filter(|x| in_set(x, set) && of_third(x, 0, third))
                            .collect();
                        for (stratum, part) in strata(&lots, &cuts) {
                            // every stratum for the plain stop and way out only
                            if (stop > 0 || exit > 0) && stratum != "all" {
                                continue;
                            }
                            // live's limit beside a stratum of our lots is that of the same moments: the whole third only
                            let beside: Vec<&Done> = if stratum == "all" {
                                all.clone()
                            } else {
                                part.iter().map(|l| l.done).collect()
                            };
                            writeln!(
                                t,
                                "| {name} | {en} | {sn} | {xn} | {tn} | {stratum} {}",
                                line(&part, &beside)
                            )?;
                        }
                    }
                }
            }
        }
    }
    added_rows(&mut t, done)?;
    t.push_str("\n## On one 500 $ deposit (one a stick; high third; stop at the extreme, 10 s)\n\n| what | lots offered | lots taken | $ |\n|---|---|---|---|\n");
    let tuple = |t: &Trade| (t.t_in, t.t_out, t.usd, t.pnl);
    let live: Vec<_> = done
        .iter()
        .filter(|x| x.row.kind == 2)
        .filter_map(|x| x.live.as_ref().map(tuple))
        .collect();
    let mut show = |what: &str, lots: Vec<(i64, i64, f64, f64)>| -> Result<()> {
        let offered = lots.len();
        let (n, sum) = on_deposit(lots, DEPOSIT);
        writeln!(t, "| {what} | {offered} | {n} | {sum:+.1} |")?;
        Ok(())
    };
    show("live's limit on live's moments", live.clone())?;
    for (entry, en) in ENTRIES.iter().enumerate() {
        let ours: Vec<_> = lots_of(done, 0, 0, 2, variant(entry, 0, 0))
            .iter()
            .map(|l| tuple(&l.t))
            .collect();
        show(&format!("ours, {en}"), ours.clone())?;
        let mut both = ours;
        both.extend(live.iter().copied());
        show(&format!("live's limit and ours, {en}"), both)?;
    }
    Ok(t)
}

/// The rows by the two added marks: stop at the extreme, the three way outs by the clock.
fn added_rows(t: &mut String, done: &[Done]) -> Result<()> {
    writeln!(
        t,
        "\n## Added before the reading: the takers' $ counted by arrival (stop at the extreme)\n\n| mark | moments | entry | way out | third {HEAD}\n|{}|",
        "---|".repeat(19)
    )?;
    for (mark, mn) in MARKS.iter().enumerate().skip(1) {
        for (set, name) in SETS.iter().enumerate() {
            for (entry, en) in ENTRIES.iter().enumerate() {
                for exit in [0, 3, 4] {
                    let xn = EXITS.get(exit).copied().unwrap_or("?");
                    for (third, tn) in THIRDS.iter().enumerate() {
                        let lots = lots_of(done, set, mark, third, variant(entry, 0, exit));
                        let all: Vec<&Done> = done
                            .iter()
                            .filter(|x| in_set(x, set) && of_third(x, mark, third))
                            .collect();
                        writeln!(
                            t,
                            "| {mn} | {name} | {en} | {xn} | {tn} {}",
                            line(&lots, &all)
                        )?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn blind(done: &[Done]) -> Result<String> {
    let mut t = String::from("# H-593 blind: what is known before any money\n\nMarket orders, the lot by the stop at the extreme.\n\n| mark | moments | third | moments | with a market order | lot $: 10 % / half / 90 % | at the cap, of 100 | price at arrival from the book / best quotes / prints | R a lot detectable above zero, 80 % power, sd 1 / 2 (model, clustering x 1.5) |\n|---|---|---|---|---|---|---|---|---|\n");
    for (mark, (set, name)) in
        (0..MARKS.len()).flat_map(|m| SETS.iter().enumerate().map(move |s| (m, s)))
    {
        let mn = MARKS.get(mark).copied().unwrap_or("?");
        for (third, tn) in THIRDS.iter().enumerate() {
            let of: Vec<&Done> = done
                .iter()
                .filter(|x| in_set(x, set) && of_third(x, mark, third))
                .collect();
            let plans: Vec<(f64, Source)> = of
                .iter()
                .filter_map(|x| x.plan.first().copied().flatten())
                .collect();
            let lots = stats::finite_sorted(plans.iter().map(|p| p.0));
            let n = f64_from_usize(plans.len());
            let from = |s: Source| plans.iter().filter(|p| p.1 == s).count();
            let detect = |sd: f64| 2.8 * sd * (1.5_f64 / n).sqrt();
            writeln!(
                t,
                "| {mn} | {name} | {tn} | {} | {} | {:.0} / {:.0} / {:.0} | {:.0} | {} / {} / {} | {:.2} / {:.2} |",
                of.len(),
                plans.len(),
                stats::quantile(&lots, 0.1),
                stats::quantile(&lots, 0.5),
                stats::quantile(&lots, 0.9),
                100.0 * f64_from_usize(lots.iter().filter(|x| **x >= CAP - 1e-9).count()) / n,
                from(Source::Book),
                from(Source::Quote),
                from(Source::Print),
                detect(1.0),
                detect(2.0),
            )?;
        }
    }
    Ok(t)
}

fn dump(done: &[Done]) -> Result<String> {
    let mut t = String::from("day\tcoin\td\tkind\tfirst\tt0\tts\treach\treach_arrived\tpush_arrived\tthirds\tentry\tstop\texit\tusd\tpnl\tt_in\tt_out\tagainst\tstopped_ms\n");
    for x in done {
        let r = &x.row;
        let [reach, arrived, push] = x.value;
        let thirds = x
            .third
            .map(|t| t.map_or("-".to_string(), |t| t.to_string()))
            .join("");
        let head = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{reach}\t{arrived}\t{push}\t{thirds}",
            r.day,
            r.coin,
            r.d,
            r.kind,
            u8::from(x.first_of_stick),
            r.t0,
            r.ts
        );
        let mut put = |entry: &str, stop: &str, exit: &str, l: &Trade| {
            writeln!(
                t,
                "{head}\t{entry}\t{stop}\t{exit}\t{}\t{}\t{}\t{}\t{}\t{}",
                l.usd,
                l.pnl,
                l.t_in,
                l.t_out,
                l.against,
                l.stopped.unwrap_or(-1)
            )
        };
        for (entry, en) in ENTRIES.iter().enumerate() {
            for (stop, sn) in STOPS.iter().enumerate() {
                for (exit, xn) in EXITS.iter().enumerate() {
                    if let Some(Some(l)) = x.trades.get(variant(entry, stop, exit)) {
                        put(en, sn, xn, l)?;
                    }
                }
            }
        }
        if let Some(l) = &x.live {
            put(
                "live's limit",
                "live's",
                EXITS.first().copied().unwrap_or(""),
                l,
            )?;
        }
    }
    Ok(t)
}

/// `outcomes` false: the blind counts alone, nothing after an order's arrival is read.
pub fn run(
    sticks: &[Stick],
    input: &Inputs,
    out: &Path,
    threads: usize,
    outcomes: bool,
) -> Result<()> {
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let rows = fresh::read_rows(input.marks)?;
    anyhow::ensure!(
        rows.iter().all(|r| (FIRST..=LAST).contains(&r.day)),
        "a day outside 1 .. 10 November"
    );
    let borders = fresh::borders(&rows);
    let mut firsts: HashMap<(String, i64), (i64, u8)> = HashMap::new();
    for r in &rows {
        let key = (r.coin.clone(), r.t0);
        let at = firsts.entry(key).or_insert((r.ts, r.kind));
        if (r.ts, r.kind) < *at {
            *at = (r.ts, r.kind);
        }
    }
    let shared = Shared { firsts, outcomes };
    let mut by_day: BTreeMap<(i64, String), Vec<&Row>> = BTreeMap::new();
    for r in &rows {
        by_day.entry((r.day, r.coin.clone())).or_default().push(r);
    }
    let stick_days = data::by_coin_day(sticks);
    let jobs: Vec<((i64, String), Vec<&Row>)> = by_day.into_iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let got = std::sync::Mutex::new((Vec::new(), Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((key, mine)) = jobs.get(i) else {
                    break;
                };
                let none = Vec::new();
                let sticks = stick_days.get(key).unwrap_or(&none);
                let done = coin_day(input, &shared, &key.1, key.0, sticks, mine);
                if let Ok(mut got) = got.lock() {
                    match done {
                        Ok(d) => got.0.extend(d),
                        Err(e) => got.1.push(format!("{} {}: {e:#}", key.1, key.0)),
                    }
                }
            });
        }
    });
    let (mut done, failed): (Vec<Done>, Vec<String>) =
        got.into_inner().ok().context("a thread died")?;
    set_thirds(&mut done, &borders);
    done.sort_by(|a, b| {
        (a.row.ts, &a.row.coin, a.row.kind).cmp(&(b.row.ts, &b.row.coin, b.row.kind))
    });
    std::fs::write(
        out.join("enter-failed.txt"),
        format!(
            "coin-days {}, failed {}; moments {} of {}\n{}\n",
            jobs.len(),
            failed.len(),
            done.len(),
            rows.len(),
            failed.join("\n")
        ),
    )?;
    if outcomes {
        std::fs::write(out.join("enter-read.md"), tables(&done)?)?;
        std::fs::write(out.join("enter.tsv"), dump(&done)?)?;
    } else {
        std::fs::write(out.join("enter-blind.md"), blind(&done)?)?;
    }
    Ok(())
}
