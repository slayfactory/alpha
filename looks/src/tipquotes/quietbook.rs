//! TK-1125 / H-598, `quiet-book.md`: the falls on quiet coins with every way out priced through the coin's own book (the vendor's
//! `orderbook` hour). Named price: the first message after the order's arrival (amendment 2); beside it the last message known there,
//! cut by the prints that passed it (amendment 1) and uncut (the frozen rule). `plan` counts the hours, `run` fetches them, prices
//! every lot (and live's stored orders, the check of the reader), `read` makes the tables.

use std::collections::btree_map;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::hour::{self, Table};
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Context, Result};
use parquet::column::reader::ColumnReader;
use parquet::file::reader::{FileReader, SerializedFileReader};

use crate::clock::colour::{bars, break_at, LIVE_SET};
use crate::clock::exit::{first_send, FLIGHT_MS, NEWS_MS};

use super::data::{self, Stick, DAY_MS};
use super::enter::{fall, walk_size};
use super::quiet::{self, Dep, Entry, Live, Mom, Tape};

const HOUR_MS: i64 = 3_600_000;
/// The last message is known this long after its event time, µs.
const LAG_US: i64 = 3_300;
/// A last message older than this is no book, ms.
const STALE: i64 = 2_000;
/// Bytes one run may fetch.
const BUDGET: usize = 60_000_000_000;
/// Levels kept of a snapshot of the book: enough for twice the largest lot, $.
const KEEP_USD: f64 = 1_000.0;
/// Levels this far from the best are kept too: the prints of a run take the near ones away.
const KEEP_FAR: f64 = 0.05;
/// Prints kept after a fill for the limits' through-prints, ms.
const KEPT: i64 = 75_000;
const TAKE_END: i64 = 60_000;
/// The quote entry: moved after the quote once after `MOVE`, cancelled after `QUOTE_LIFE` (from the send), ms.
const MOVE: i64 = 100;
const QUOTE_LIFE: i64 = 1_000;
/// The way of a moment: from the arrival of an order sent on the news to this much later, ms.
const WAY_FROM: i64 = 8;
const WAY_TO: i64 = 10_008;
/// Borders of the thirds of the 24 h $ over all coins (H-597's).
const VOL: (f64, f64) = (13_566_862.0, 145_891_879.0);

const EXITS: [&str; 6] = [
    "live's way out",
    "limit after 10 s",
    "limit after 60 s",
    "take a quarter back",
    "take half back",
    "take the whole way",
];
const ENTRIES: [&str; 4] = [
    "limit at the extreme",
    "limit at the touch",
    "post-only at the quote",
    "market",
];
const SIZES: [(&str, f64); 2] = [("whole", 1.0), ("half", 0.5)];
/// Results of a lot: exits x sizes at 4 ms by the next message, live's way out at 5 and 6 ms, then live's way out at 4 ms by
/// the last message cut by the prints and uncut.
const SLOTS: usize = EXITS.len() * SIZES.len() + 4;
const CUT: usize = SLOTS - 2;
const UNCUT: usize = SLOTS - 1;
const CELLS: usize = 8;

/// The book at a moment: its stamp (the last message's transaction time) and the levels, best first.
#[derive(Clone, Default)]
struct Snap {
    tx: i64,
    bids: Vec<(f64, f64)>,
    asks: Vec<(f64, f64)>,
}

impl Snap {
    fn best(&self) -> Option<(f64, f64)> {
        Some((self.bids.first()?.0, self.asks.first()?.0))
    }

    fn mid(&self) -> Option<f64> {
        self.best().map(|(b, a)| 0.5 * (a + b))
    }
}

/// A book asked for: the moment (ms) and whether it is the first message after it (else the last one known at it).
type Ask = (i64, bool);
type Books = HashMap<Ask, Snap>;
/// What the rules ask of the book.
type BookAt<'a> = dyn FnMut(Ask) -> Option<Snap> + 'a;

/// Which book a market order meets.
#[derive(Clone, Copy, PartialEq)]
enum Src {
    Next,
    Cut,
    Last,
}

/// How a market order meets the book: ms to the exchange, and which book.
#[derive(Clone, Copy)]
struct Way {
    flight: i64,
    src: Src,
}

const LIVE: Way = Way {
    flight: FLIGHT_MS,
    src: Src::Next,
};

/// An object lot: its entry and the tape's part of its ways out.
struct Plan {
    /// 0 a quiet fall, 1 a quiet rise on a falls' coin, 2 one of live's orders
    kind: u8,
    entry: u8,
    coin: String,
    ts: i64,
    step: f64,
    dayvol: f64,
    /// live's grid and stored $
    live: Option<(usize, f64)>,
    e: Entry,
    /// the entry's fee rate, and a market entry's price over the mid of the moment's quote, $
    fee_in: f64,
    cost_in: f64,
    tf: i64,
    stop: Option<i64>,
    /// when live's colour sends its order, by grid
    colour: Vec<i64>,
    extreme: f64,
    reference: f64,
    tape: Tape,
}

/// A lot's way out by one rule, $: `pnl = way - cost - slip - fee`.
#[derive(Clone, Copy, Debug, Default)]
struct Res {
    pnl: f64,
    way: f64,
    cost: f64,
    slip: f64,
    fee: f64,
    t_out: i64,
    /// share of the grids whose market order was larger than the best level, than the $ within 1 % of it
    over_best: f64,
    over_near: f64,
}

/// The last print of the market order's own side newer than the book and at or before the arrival.
fn passed(p: &Plan, stamp: i64, arrival: i64) -> Option<f64> {
    let long = p.e.sd > 0.0;
    let from = p.tape.t.partition_point(|&t| t <= stamp);
    let to = p.tape.t.partition_point(|&t| t <= arrival);
    (from..to)
        .rev()
        .find(|&k| p.tape.bm.get(k) == Some(&long))
        .and_then(|k| p.tape.p.get(k).copied())
}

/// The market order sent at `send`, decided as a stop or not.
fn market(p: &Plan, size: f64, send: i64, stopped: bool, w: Way, at: &mut BookAt) -> Option<Res> {
    let next = w.src == Src::Next;
    let (now, there) = (at((send, next)), at((send + w.flight, next)));
    let (now, there) = (now?, there?);
    let long = p.e.sd > 0.0;
    let side = if long { &there.bids } else { &there.asks };
    let last = if w.src == Src::Cut {
        passed(p, there.tx, send + w.flight)
    } else {
        None
    };
    let mut left: Vec<(f64, f64)> = match last {
        Some(c) => side
            .iter()
            .copied()
            .filter(|l| p.e.sd * (l.0 - c) <= c * 1e-12)
            .collect(),
        None => side.clone(),
    };
    if left.is_empty() {
        left.push((last?, 0.0));
    }
    let (best, best_qty) = left.first().copied()?;
    let px = walk_size(left.iter().copied(), size)?;
    let near: f64 = left
        .iter()
        .take_while(|l| (l.0 - best).abs() <= best * 0.01 * (1.0 + 1e-9))
        .map(|l| l.0 * l.1)
        .sum();
    let (way, cost, slip) = if stopped {
        let way = p.e.sd * (p.e.stop - p.e.price) * size;
        (way, 0.0, p.e.sd * (p.e.stop - px) * size)
    } else {
        let mid = now.mid()?;
        let way = p.e.sd * (mid - p.e.price) * size;
        (way, p.e.sd * (mid - px) * size, 0.0)
    };
    let fee = (p.fee_in * p.e.price + quiet::TAKER * px) * size;
    Some(Res {
        pnl: way - cost - slip - fee,
        way,
        cost,
        slip,
        fee,
        t_out: send + w.flight,
        over_best: f64::from(u8::from(size > best_qty)),
        over_near: f64::from(u8::from(size * px > near)),
    })
}

/// Out by the clock at `clock`, or by the stop if it leaves first.
fn by_clock(p: &Plan, size: f64, clock: i64, w: Way, at: &mut BookAt) -> Option<Res> {
    let (send, stopped) = first_send(p.stop, clock);
    market(p, size, send, stopped, w, at)
}

/// A maker way out at `px`, decided at a mid of `mid`.
fn maker(p: &Plan, size: f64, px: f64, mid: f64, t_out: i64) -> Res {
    let way = p.e.sd * (mid - p.e.price) * size;
    let cost = p.e.sd * (mid - px) * size;
    let fee = (p.fee_in * p.e.price + quiet::MAKER * px) * size;
    Res {
        pnl: way - cost - fee,
        way,
        cost,
        fee,
        t_out,
        ..Res::default()
    }
}

/// The first print of `[from, to]` strictly through our limit way out at `px` that leaves before the stop is sent.
fn through(p: &Plan, px: f64, from: i64, to: i64) -> Option<i64> {
    let long = p.e.sd > 0.0;
    let start = p.tape.t.partition_point(|&t| t < from);
    let k = (start..p.tape.t.len())
        .take_while(|&k| p.tape.t.get(k).is_some_and(|&t| t <= to))
        .find(|&k| {
            p.tape.bm.get(k) == Some(&!long)
                && p.tape
                    .p
                    .get(k)
                    .is_some_and(|&x| p.e.sd * (x - px) > px * 1e-9)
        })?;
    let t = p.tape.t.get(k).copied()?;
    p.stop.is_none_or(|s| s > t).then_some(t)
}

/// Whether the book would be crossed by our limit way out at `px`.
fn crosses(p: &Plan, snap: &Snap, px: f64) -> Option<bool> {
    let (bid, ask) = snap.best()?;
    Some(if p.e.sd > 0.0 {
        bid >= px * (1.0 - 1e-12)
    } else {
        ask <= px * (1.0 + 1e-12)
    })
}

/// A post-only order on the far best quote `hold` after the fill, 10 s to fill, then the market.
fn by_limit(p: &Plan, size: f64, hold: i64, at: &mut BookAt) -> Option<Res> {
    let placed = p.tf + hold;
    if let Some(s) = p.stop.filter(|&s| s <= placed) {
        return market(p, size, s, true, LIVE, at);
    }
    // all three are asked before any is judged: `plan` sees them all
    let (now, there) = (at((placed, true)), at((placed + FLIGHT_MS, true)));
    let fallback = by_clock(p, size, placed + quiet::LIMIT_WAIT, LIVE, at);
    let (now, there) = (now?, there?);
    let (bid, ask) = now.best()?;
    let far = if p.e.sd > 0.0 { ask } else { bid };
    if !crosses(p, &there, far)? {
        if let Some(t) = through(p, far, placed + FLIGHT_MS, placed + quiet::LIMIT_WAIT) {
            return Some(maker(p, size, far, now.mid()?, t));
        }
    }
    fallback
}

/// A limit resting from the fill `part` of the way back from the extreme to the stick's start, the stop beside, the market at 60 s.
fn by_take(p: &Plan, size: f64, part: f64, at: &mut BookAt) -> Option<Res> {
    let level = p.extreme + part * (p.reference - p.extreme);
    let stands = p.tf + NEWS_MS + FLIGHT_MS;
    let there = at((stands, true));
    let fallback = by_clock(p, size, p.tf + TAKE_END, LIVE, at);
    if !crosses(p, &there?, level)? {
        if let Some(t) = through(p, level, stands, p.tf + TAKE_END) {
            return Some(maker(p, size, level, level, t));
        }
    }
    fallback
}

/// Live's way out over the lot's grids, the mean of them.
fn by_colour(p: &Plan, size: f64, w: Way, at: &mut BookAt) -> Option<Res> {
    let got: Vec<Option<Res>> = p
        .colour
        .iter()
        .map(|&c| by_clock(p, size, c, w, at))
        .collect();
    let got: Vec<Res> = got.into_iter().collect::<Option<_>>()?;
    let n = f64_from_usize(got.len());
    let mean = |f: fn(&Res) -> f64| got.iter().map(f).sum::<f64>() / n;
    Some(Res {
        pnl: mean(|r| r.pnl),
        way: mean(|r| r.way),
        cost: mean(|r| r.cost),
        slip: mean(|r| r.slip),
        fee: mean(|r| r.fee),
        t_out: got.first()?.t_out,
        over_best: mean(|r| r.over_best),
        over_near: mean(|r| r.over_near),
    })
}

/// Every rule on one lot.
fn play(p: &Plan, at: &mut BookAt) -> [Option<Res>; SLOTS] {
    let mut out = [None; SLOTS];
    let base = p.e.usd / p.e.price;
    let beside = [Src::Cut, Src::Last].map(|src| Way { src, ..LIVE });
    if p.live.is_some() {
        let [cut, uncut] = beside;
        for (slot, w) in [(0, LIVE), (CUT, cut), (UNCUT, uncut)] {
            let got = by_colour(p, base, w, at);
            if let Some(x) = out.get_mut(slot) {
                *x = got;
            }
        }
        return out;
    }
    let mut slots = out.iter_mut();
    for (_, share) in SIZES {
        let size = base * share;
        for exit in 0..EXITS.len() {
            let got = match exit {
                0 => by_colour(p, size, LIVE, at),
                1 => by_limit(p, size, 10_000, at),
                2 => by_limit(p, size, 60_000, at),
                3 => by_take(p, size, 0.25, at),
                4 => by_take(p, size, 0.5, at),
                _ => by_take(p, size, 1.0, at),
            };
            if let Some(slot) = slots.next() {
                *slot = got;
            }
        }
    }
    let [cut, uncut] = beside;
    for w in [
        Way { flight: 5, ..LIVE },
        Way { flight: 6, ..LIVE },
        cut,
        uncut,
    ] {
        let got = by_colour(p, base, w, at);
        if let Some(slot) = slots.next() {
            *slot = got;
        }
    }
    out
}

/// One Int64 column of a row group, nulls kept (as `thin.rs` of H-594 reads it).
fn column(
    file: &SerializedFileReader<bytes::Bytes>,
    group: usize,
    col: usize,
) -> Result<Vec<Option<i64>>> {
    let max_def = file
        .metadata()
        .file_metadata()
        .schema_descr()
        .column(col)
        .max_def_level();
    let rg = file.get_row_group(group)?;
    let rows = usize::try_from(rg.metadata().num_rows())?;
    let ColumnReader::Int64ColumnReader(mut r) = rg.get_column_reader(col)? else {
        return Err(anyhow!("column {col} is not Int64"));
    };
    let (mut defs, mut vals) = (Vec::with_capacity(rows), Vec::with_capacity(rows));
    let mut done = 0;
    while done < rows {
        let (n, _, _) = r.read_records(
            rows - done,
            (max_def > 0).then_some(&mut defs),
            None,
            &mut vals,
        )?;
        if n == 0 {
            break;
        }
        done += n;
    }
    if max_def == 0 {
        return Ok(vals.into_iter().map(Some).collect());
    }
    let mut next = vals.into_iter();
    Ok(defs
        .iter()
        .map(|&d| if d == max_def { next.next() } else { None })
        .collect())
}

/// `(transaction time, event time)` ms of the messages, ascending, the event time running latest.
fn times(raw: &[u8]) -> Result<Vec<(i64, i64)>> {
    let plain = if raw.starts_with(b"PAR1") {
        bytes::Bytes::copy_from_slice(raw)
    } else {
        bytes::Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain).context("parquet")?;
    let col = |name: &str| {
        file.metadata()
            .file_metadata()
            .schema_descr()
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let (trans, event) = (col("transaction_time")?, col("event_time")?);
    let mut msgs: Vec<(i64, i64)> = Vec::new();
    for g in 0..file.num_row_groups() {
        let (t, e) = (column(&file, g, trans)?, column(&file, g, event)?);
        for (t, e) in t.into_iter().zip(e) {
            let Some(t) = t.or(e) else { continue };
            let e = e.unwrap_or(t);
            match msgs.last_mut() {
                Some(m) if m.0 == t => m.1 = m.1.max(e),
                _ => msgs.push((t, e)),
            }
        }
    }
    msgs.sort_by_key(|m| m.0);
    msgs.dedup_by(|b, a| {
        if a.0 != b.0 {
            return false;
        }
        a.1 = a.1.max(b.1);
        true
    });
    let mut latest = i64::MIN;
    for m in &mut msgs {
        latest = latest.max(m.1);
        m.1 = latest;
    }
    Ok(msgs)
}

/// A price as a whole number of 1e-8.
fn e8(m: u64, dp: u8) -> u64 {
    if dp <= 8 {
        m.saturating_mul(10_u64.pow(u32::from(8 - dp)))
    } else {
        m / 10_u64.pow(u32::from(dp - 8).min(18))
    }
}

fn units(m: u64, dp: u8) -> f64 {
    f64_from_i64(i64::try_from(m).unwrap_or(i64::MAX)) / 10_f64.powi(i32::from(dp))
}

/// The book being rebuilt, message by message.
struct Sides<'a> {
    table: &'a Table,
    bids: BTreeMap<u64, f64>,
    asks: BTreeMap<u64, f64>,
    next: usize,
    from: usize,
    /// a snapshot was seen
    whole: bool,
    /// the last applied message's transaction time
    stamp: i64,
}

impl<'a> Sides<'a> {
    fn new(table: &'a Table) -> Sides<'a> {
        Sides {
            table,
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            next: 0,
            from: 0,
            whole: false,
            stamp: i64::MIN,
        }
    }

    fn peek(&self) -> Option<i64> {
        self.table.messages.get(self.next).map(|m| m.tx)
    }

    fn apply(&mut self) {
        let table = self.table;
        let Some(m) = table.messages.get(self.next) else {
            return;
        };
        if m.snap {
            self.bids.clear();
            self.asks.clear();
            self.whole = true;
        }
        for l in table.levels.get(self.from..m.end).unwrap_or(&[]) {
            let side = if l.bid {
                &mut self.bids
            } else {
                &mut self.asks
            };
            let price = e8(l.price, l.price_dp);
            if l.qty == 0 {
                side.remove(&price);
            } else {
                side.insert(price, units(l.qty, l.qty_dp));
            }
        }
        self.from = m.end;
        self.stamp = m.tx;
        self.next += 1;
    }

    fn snap(&self) -> Snap {
        fn side<'b>(it: impl Iterator<Item = (&'b u64, &'b f64)>) -> Vec<(f64, f64)> {
            let (mut levels, mut kept, mut best) = (Vec::new(), 0.0, None);
            for (&p, &q) in it {
                let price = f64_from_i64(i64::try_from(p).unwrap_or(i64::MAX)) * 1e-8;
                let first: f64 = *best.get_or_insert(price);
                if (price - first).abs() > first * KEEP_FAR && kept >= KEEP_USD {
                    break;
                }
                levels.push((price, q));
                kept += price * q;
            }
            levels
        }
        Snap {
            tx: self.stamp,
            bids: side(self.bids.iter().rev()),
            asks: side(self.asks.iter()),
        }
    }
}

/// The last book known at each of `asks` (ms, ascending): the messages whose event time + 3.3 ms is at or before it.
/// `None`: before the hour's first snapshot, or the last message is old.
fn replay_last(table: &Table, msgs: &[(i64, i64)], asks: &[i64]) -> Vec<Option<Snap>> {
    let event = |tx: i64| {
        let i = msgs.partition_point(|m| m.0 < tx);
        msgs.get(i).map_or(tx, |m| m.1)
    };
    let mut book = Sides::new(table);
    let mut last = i64::MIN;
    let mut out = Vec::with_capacity(asks.len());
    for &t in asks {
        while let Some(tx) = book.peek() {
            let e = event(tx);
            if e.saturating_mul(1_000).saturating_add(LAG_US) > t.saturating_mul(1_000) {
                break;
            }
            book.apply();
            last = e;
        }
        out.push((book.whole && t - last <= STALE).then(|| book.snap()));
    }
    out
}

/// The book of the first message after each of `asks` (ms, ascending), by the transaction time. `None`: before the first
/// snapshot, or no later message in the hour.
fn replay_next(table: &Table, asks: &[i64]) -> Vec<Option<Snap>> {
    let mut book = Sides::new(table);
    let mut out = Vec::with_capacity(asks.len());
    for &t in asks {
        while book.stamp <= t && book.peek().is_some() {
            book.apply();
        }
        out.push((book.whole && book.stamp > t).then(|| book.snap()));
    }
    out
}

/// A coin's vendor hours and its books: the hours are kept in memory, the books on disk, so that a rule can be run again
/// without a second fetch.
struct Coin<'a> {
    vendor: &'a Client,
    coin: &'a str,
    raws: BTreeMap<i64, Option<Vec<u8>>>,
    books: Books,
    seen: BTreeSet<Ask>,
    bytes: &'a AtomicUsize,
    missing: &'a AtomicUsize,
}

impl Coin<'_> {
    /// Add the books at `asks` not asked before.
    fn ask(&mut self, asks: &BTreeSet<Ask>) -> Result<()> {
        let mut hours: BTreeMap<i64, [Vec<i64>; 2]> = BTreeMap::new();
        for &(t, next) in asks.difference(&self.seen) {
            let [last, after] = hours.entry(t.div_euclid(HOUR_MS)).or_default();
            if next {
                after.push(t);
            } else {
                last.push(t);
            }
        }
        for (hour_no, [last, after]) in hours {
            let raw = match self.raws.entry(hour_no) {
                btree_map::Entry::Occupied(x) => x.into_mut(),
                btree_map::Entry::Vacant(x) => {
                    let got = if self.bytes.load(Ordering::Relaxed) >= BUDGET {
                        None
                    } else {
                        match crate::behind::fetch_hour(self.vendor, self.coin, hour_no)? {
                            Fetched::Missing => None,
                            Fetched::File(raw) => {
                                self.bytes.fetch_add(raw.len(), Ordering::Relaxed);
                                Some(raw)
                            }
                        }
                    };
                    if got.is_none() {
                        self.missing.fetch_add(1, Ordering::Relaxed);
                    }
                    x.insert(got)
                }
            };
            let Some(raw) = raw else { continue };
            let table = hour::rows(raw)?;
            let msgs = times(raw)?;
            for (t, snap) in last.iter().zip(replay_last(&table, &msgs, &last)) {
                if let Some(s) = snap {
                    self.books.insert((*t, false), s);
                }
            }
            for (t, snap) in after.iter().zip(replay_next(&table, &after)) {
                if let Some(s) = snap {
                    self.books.insert((*t, true), s);
                }
            }
        }
        self.seen.extend(asks.iter().copied());
        Ok(())
    }
}

/// Per moment asked: `t`, the flag, the stamp (`i64::MIN` = no book), the counts of levels and the levels.
fn keep_books(path: &Path, books: &Books, asks: &BTreeSet<Ask>) -> Result<()> {
    let mut raw = Vec::new();
    for &ask in asks {
        raw.extend_from_slice(&ask.0.to_le_bytes());
        raw.push(u8::from(ask.1));
        let Some(s) = books.get(&ask) else {
            raw.extend_from_slice(&i64::MIN.to_le_bytes());
            continue;
        };
        raw.extend_from_slice(&s.tx.to_le_bytes());
        for side in [&s.bids, &s.asks] {
            raw.extend_from_slice(&u32::try_from(side.len())?.to_le_bytes());
            for l in side {
                raw.extend_from_slice(&l.0.to_le_bytes());
                raw.extend_from_slice(&l.1.to_le_bytes());
            }
        }
    }
    let part = path.with_extension("part");
    std::fs::write(&part, zstd::stream::encode_all(raw.as_slice(), 3)?)?;
    std::fs::rename(part, path)?;
    Ok(())
}

fn take<const N: usize>(raw: &mut &[u8]) -> Result<[u8; N]> {
    let (head, rest) = raw.split_first_chunk::<N>().context("a short book file")?;
    *raw = rest;
    Ok(*head)
}

/// The books kept, and the moments already asked.
fn kept_books(path: &Path) -> Result<(Books, BTreeSet<Ask>)> {
    let (mut books, mut seen) = (HashMap::new(), BTreeSet::new());
    if !path.exists() {
        return Ok((books, seen));
    }
    let plain = zstd::stream::decode_all(std::fs::File::open(path)?)?;
    let mut raw = plain.as_slice();
    while !raw.is_empty() {
        let t = i64::from_le_bytes(take(&mut raw)?);
        let [flag] = take(&mut raw)?;
        let ask = (t, flag == 1);
        seen.insert(ask);
        let tx = i64::from_le_bytes(take(&mut raw)?);
        if tx == i64::MIN {
            continue;
        }
        let mut sides = [Vec::new(), Vec::new()];
        for side in &mut sides {
            for _ in 0..u32::from_le_bytes(take(&mut raw)?) {
                let price = f64::from_le_bytes(take(&mut raw)?);
                side.push((price, f64::from_le_bytes(take(&mut raw)?)));
            }
        }
        let [bids, asks] = sides;
        books.insert(ask, Snap { tx, bids, asks });
    }
    Ok((books, seen))
}

/// A quiet moment with what its rows need.
struct Moment {
    kind: u8,
    m: Mom,
    full: Tape,
    extreme: f64,
    reference: f64,
    /// the named stop: a quarter of the way beyond the extreme
    stop: f64,
    /// filled at the extreme, at the touch
    filled: [bool; 2],
}

fn own_best(snap: &Snap, sd: f64) -> Option<f64> {
    if sd > 0.0 {
        snap.bids.first().map(|l| l.0)
    } else {
        snap.asks.first().map(|l| l.0)
    }
}

/// A post-only order at `px` that the book crosses does not stand.
fn crossed(snap: &Snap, sd: f64, px: f64) -> Option<bool> {
    let (bid, ask) = snap.best()?;
    Some(if sd > 0.0 {
        ask <= px * (1.0 + 1e-12)
    } else {
        bid >= px * (1.0 - 1e-12)
    })
}

/// The books the two new entries ask of a moment.
fn entry_asks(ts: i64) -> [Ask; 4] {
    [ts, ts + FLIGHT_MS, ts + MOVE, ts + MOVE + FLIGHT_MS].map(|t| (t, true))
}

/// The first print of our side strictly through `px` in `[from, to]`.
fn filled_at(full: &Tape, sd: f64, px: f64, from: i64, to: i64) -> Option<usize> {
    let long = sd > 0.0;
    let start = full.t.partition_point(|&t| t < from);
    (start..full.t.len())
        .take_while(|&k| full.t.get(k).is_some_and(|&t| t <= to))
        .find(|&k| {
            full.bm.get(k) == Some(&long)
                && full.p.get(k).is_some_and(|&x| sd * (px - x) > px * 1e-9)
        })
}

/// The post-only entry at our side's best quote of the moment (the first message after it), moved after the quote once.
fn quote_entry(x: &Moment, at: &mut BookAt) -> Option<Entry> {
    let sd = -f64_from_i64(x.m.d);
    let ts = x.m.ts;
    let [a0, a1, a2, a3] = entry_asks(ts).map(at);
    let first = own_best(&a0?, sd).filter(|&q| sd * (q - x.stop) > 0.0)?;
    let dist = (first - x.stop).abs() / first;
    let usd = (quiet::RISK / (dist + quiet::MAKER + quiet::TAKER)).min(quiet::CAP);
    let entry = |i: usize, price: f64| Entry {
        sd,
        i,
        price,
        stop: x.stop,
        usd,
    };
    let stands = !crossed(&a1?, sd, first)?;
    let moved = own_best(&a2?, sd).filter(|&q| (q - first).abs() > q * 1e-9);
    let gone = ts + FLIGHT_MS + QUOTE_LIFE;
    let until = if moved.is_some() {
        ts + MOVE + FLIGHT_MS
    } else {
        gone
    };
    if stands {
        if let Some(i) = filled_at(&x.full, sd, first, ts + FLIGHT_MS, until) {
            return Some(entry(i, first));
        }
    }
    let second = moved.filter(|&q| sd * (q - x.stop) > 0.0)?;
    if crossed(&a3?, sd, second)? {
        return None;
    }
    let i = filled_at(&x.full, sd, second, ts + MOVE + FLIGHT_MS, gone)?;
    Some(entry(i, second))
}

/// The market entry with the whole size, its price over the mid of the moment's quote ($), and its time: the arrival.
fn market_entry(x: &Moment, at: &mut BookAt) -> Option<(Entry, f64, i64)> {
    let sd = -f64_from_i64(x.m.d);
    let ts = x.m.ts;
    let [a0, a1, _, _] = entry_asks(ts).map(at);
    let there = a1?;
    let side = if sd > 0.0 { &there.asks } else { &there.bids };
    let best = side.first()?.0;
    let dist = (best - x.stop).abs() / best;
    let usd = (quiet::RISK / (dist + 2.0 * quiet::TAKER)).min(quiet::CAP);
    let size = usd / best;
    let px = walk_size(side.iter().copied(), size)?;
    if sd * (px - x.stop) <= 0.0 {
        return None;
    }
    let tf = ts + FLIGHT_MS;
    let i = x.full.t.partition_point(|&t| t < tf);
    x.full.t.get(i)?;
    let cost = sd * (px - a0?.mid()?) * size;
    let e = Entry {
        sd,
        i,
        price: px,
        stop: x.stop,
        usd: size * px,
    };
    Some((e, cost, tf))
}

/// The tape's part of a lot: its stop's send, live's colour sends, and the prints after the fill. `fees` = the entry's fee
/// rate, its cost over the quote, and its time if it is not the fill print's.
fn plan(
    full: &Tape,
    e: Entry,
    (kind, entry): (u8, u8),
    m: &Mom,
    fees: (f64, f64, Option<i64>),
    live: Option<(usize, f64)>,
    (extreme, reference): (f64, f64),
) -> Result<Plan> {
    let (fee_in, cost_in, at_fill) = fees;
    let tf = match at_fill {
        Some(t) => t,
        None => *full.t.get(e.i).context("the fill print")?,
    };
    let stop = quiet::stop_of(full, &e);
    let grids: Vec<i64> = match live {
        Some((g, _)) => vec![quiet::GRIDS.get(g).context("grid")?.1],
        None => quiet::GRIDS.iter().map(|g| g.1).collect(),
    };
    let colour = grids
        .into_iter()
        .map(|off| {
            let b = bars(&full.t, &full.p, off, LIVE_SET, tf, tf + quiet::COLOUR_CAP);
            break_at(&b, off, e.sd, tf)
                .filter(|&t| t <= tf + quiet::COLOUR_CAP)
                .map_or(tf + quiet::COLOUR_CAP, |s| s.max(tf + NEWS_MS))
        })
        .collect();
    let end = full.t.partition_point(|&t| t <= tf + KEPT);
    let cut = |v: &[i64]| v.get(e.i..end).unwrap_or(&[]).to_vec();
    Ok(Plan {
        kind,
        entry,
        coin: m.coin.clone(),
        ts: m.ts,
        step: m.step,
        dayvol: m.dayvol,
        live,
        e: Entry { i: 0, ..e },
        fee_in,
        cost_in,
        tf,
        stop,
        colour,
        extreme,
        reference,
        tape: Tape {
            t: cut(&full.t),
            p: full.p.get(e.i..end).unwrap_or(&[]).to_vec(),
            bm: full.bm.get(e.i..end).unwrap_or(&[]).to_vec(),
            prints: Vec::new(),
        },
    })
}

/// One coin's quiet moments (falls and their rises, only if the coin has a fall), the H-597 lots on them, and live's orders.
fn coin_work(
    ticks: &Path,
    coin: &str,
    sticks: &[Stick],
    orders: &[&Live],
) -> Result<(Vec<Moment>, Vec<Plan>)> {
    let mut tape = CoinTape::with_last_day(ticks, coin, quiet::DEC18);
    let mut found_all: Vec<(i64, Mom)> = Vec::new();
    if !sticks.is_empty() {
        let listed = quiet::first_day(ticks, coin)?;
        for s in sticks {
            let Some(found) = quiet::moments_of(&mut tape, s, listed) else {
                continue;
            };
            for m in found.into_iter().filter(|m| m.kind3 && m.quiet()) {
                if m.ts <= (quiet::DEC18 + 1) * DAY_MS - quiet::TAIL {
                    found_all.push((s.t0, m));
                }
            }
        }
    }
    found_all.sort_by_key(|(_, m)| (m.ts, m.d));
    found_all.dedup_by(|a, b| (a.1.ts, a.1.d) == (b.1.ts, b.1.d));
    if !found_all.iter().any(|(_, m)| m.fall()) {
        found_all.clear();
    }
    let (mut moments, mut plans) = (Vec::new(), Vec::new());
    for (t0, m) in found_all {
        let kind = u8::from(!m.fall());
        let full = Tape::load(&mut tape, t0 - quiet::LEAD, m.ts + quiet::TAIL);
        let extreme = f64_from_i64(m.ext) * 1e-8;
        let reference = f64_from_i64(m.ref_p) * 1e-8;
        let stop = extreme * (1.0 + f64_from_i64(m.d) * super::fresh::stop_frac(m.ref_p, m.ext));
        let touch = full
            .prints
            .iter()
            .take_while(|x| x.t <= m.ts)
            .filter(|x| x.bm == (m.d < 0))
            .last()
            .map(|x| x.p);
        let entries = [
            quiet::enter(&full, &m, m.ext, stop),
            touch.and_then(|level| {
                quiet::enter(&full, &m, level, extreme + 0.25 * (extreme - reference))
            }),
        ];
        let filled = [
            entries.first().is_some_and(Option::is_some),
            entries.last().is_some_and(Option::is_some),
        ];
        for (entry, e) in (0_u8..).zip(entries) {
            let Some(e) = e else { continue };
            plans.push(plan(
                &full,
                e,
                (kind, entry),
                &m,
                (quiet::MAKER, 0.0, None),
                None,
                (extreme, reference),
            )?);
        }
        moments.push(Moment {
            kind,
            m,
            full,
            extreme,
            reference,
            stop,
            filled,
        });
    }
    for o in orders {
        let full = Tape::load(&mut tape, o.t_fill - quiet::LEAD, o.t_fill + quiet::TAIL);
        let Some(i) = full.view().fill_print(o.sd, o.t_fill, o.price) else {
            continue;
        };
        let e = Entry {
            sd: o.sd,
            i,
            price: o.price,
            stop: o.price * (1.0 - o.sd * o.stop),
            usd: o.usd,
        };
        let m = Mom {
            coin: coin.to_string(),
            day: data::day_of(o.t_send),
            d: if o.sd > 0.0 { -1 } else { 1 },
            ts: o.t_send,
            ref_p: 0,
            ext: 0,
            step: if o.fine { 0.0 } else { 1.0 },
            dayvol: 0.0,
            new_coin: false,
            p: 0,
            kind3: false,
            first: false,
        };
        let stored = Some((o.grid, o.usd * o.net));
        let fees = (quiet::MAKER, 0.0, None);
        plans.push(plan(&full, e, (2, 0), &m, fees, stored, (0.0, 0.0))?);
    }
    Ok((moments, plans))
}

/// The moments the rules ask of the book for these lots.
fn asked(plans: &[Plan]) -> BTreeSet<Ask> {
    let mut all = BTreeSet::new();
    for p in plans {
        play(p, &mut |a| {
            all.insert(a);
            None
        });
    }
    all
}

fn put(t: &mut String, p: &Plan, got: &[Option<Res>; SLOTS]) -> Result<()> {
    let (grid, stored) = p
        .live
        .map_or((-1, f64::NAN), |(g, s)| (i64::try_from(g).unwrap_or(-1), s));
    write!(
        t,
        "x\t{}\t{}\t{}\t{}\t{}\t{}\t{grid}\t{stored}\t{}\t{}\t{}\t{}",
        p.kind,
        p.entry,
        p.coin,
        p.ts,
        p.step,
        p.dayvol,
        p.e.usd,
        p.tf,
        u8::from(p.stop.is_some_and(|s| p.colour.iter().all(|&c| s <= c))),
        p.cost_in
    )?;
    for r in got {
        match r {
            Some(r) => write!(
                t,
                "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.pnl, r.way, r.cost, r.slip, r.fee, r.t_out, r.over_best, r.over_near
            )?,
            None => t.push_str(&"\t-".repeat(CELLS)),
        }
    }
    t.push('\n');
    Ok(())
}

/// A moment's line: the way over 10 s by the book's mid and by the tape's, bps for our side, and who filled.
fn put_moment(t: &mut String, x: &Moment, books: &Books, new: [bool; 2]) -> Result<()> {
    let sd = -f64_from_i64(x.m.d);
    let bps = |a: Option<f64>, z: Option<f64>| {
        a.zip(z).map_or(f64::NAN, |(a, z)| sd * (z / a - 1.0) * 1e4)
    };
    let mid = |dt: i64| books.get(&(x.m.ts + dt, true)).and_then(Snap::mid);
    let [extreme, touch] = x.filled;
    let [quote, taker] = new;
    writeln!(
        t,
        "m\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        x.kind,
        x.m.coin,
        x.m.ts,
        x.m.step,
        bps(mid(WAY_FROM), mid(WAY_TO)),
        bps(x.full.mid(x.m.ts + WAY_FROM), x.full.mid(x.m.ts + WAY_TO)),
        u8::from(extreme),
        u8::from(touch),
        u8::from(quote),
        u8::from(taker),
    )?;
    Ok(())
}

/// A priced lot as it is read back.
struct Row {
    kind: u8,
    entry: u8,
    coin: String,
    ts: i64,
    step: f64,
    dayvol: f64,
    grid: i64,
    stored: f64,
    usd: f64,
    tf: i64,
    stopped: bool,
    cost_in: f64,
    got: [Option<Res>; SLOTS],
}

impl Row {
    fn day_key(&self) -> String {
        format!("{}|{}", self.coin, self.ts.div_euclid(DAY_MS))
    }
    fn res(&self, slot: usize) -> Option<Res> {
        self.got.get(slot).copied().flatten()
    }
}

/// A moment as it is read back.
struct MomentRow {
    kind: u8,
    day_key: String,
    step: f64,
    way_book: f64,
    way_tape: f64,
    filled: [bool; 4],
}

fn row_of(line: &str) -> Result<Row> {
    let c: Vec<&str> = line.split('\t').collect();
    let (head, rest) = c.split_at_checked(13).context("a short row")?;
    let [_, kind, entry, coin, ts, step, dayvol, grid, stored, usd, tf, stopped, cost_in] = head
    else {
        anyhow::bail!("a short row");
    };
    anyhow::ensure!(rest.len() == SLOTS * CELLS, "a row of {} cells", rest.len());
    let mut got = [None; SLOTS];
    for (slot, v) in got.iter_mut().zip(rest.chunks(CELLS)) {
        let [pnl, way, cost, slip, fee, t_out, over_best, over_near] = v else {
            anyhow::bail!("a short result");
        };
        if *pnl != "-" {
            *slot = Some(Res {
                pnl: pnl.parse()?,
                way: way.parse()?,
                cost: cost.parse()?,
                slip: slip.parse()?,
                fee: fee.parse()?,
                t_out: t_out.parse()?,
                over_best: over_best.parse()?,
                over_near: over_near.parse()?,
            });
        }
    }
    Ok(Row {
        kind: kind.parse()?,
        entry: entry.parse()?,
        coin: (*coin).to_string(),
        ts: ts.parse()?,
        step: step.parse()?,
        dayvol: dayvol.parse()?,
        grid: grid.parse()?,
        stored: stored.parse()?,
        usd: usd.parse()?,
        tf: tf.parse()?,
        stopped: *stopped == "1",
        cost_in: cost_in.parse()?,
        got,
    })
}

fn moment_of(line: &str) -> Result<MomentRow> {
    let c: Vec<&str> = line.split('\t').collect();
    let [_, kind, coin, ts, step, way_book, way_tape, a, b, q, m] = c.as_slice() else {
        anyhow::bail!("a moment of {} cells", c.len());
    };
    let ts: i64 = ts.parse()?;
    Ok(MomentRow {
        kind: kind.parse()?,
        day_key: format!("{coin}|{}", ts.div_euclid(DAY_MS)),
        step: step.parse()?,
        way_book: way_book.parse()?,
        way_tape: way_tape.parse()?,
        filled: [*a == "1", *b == "1", *q == "1", *m == "1"],
    })
}

/// What a rows file holds of its whole coins (those marked).
#[derive(Default)]
struct Kept {
    rows: Vec<Row>,
    moments: Vec<MomentRow>,
    done: BTreeSet<String>,
    text: String,
}

fn kept(path: &Path) -> Result<Kept> {
    let mut k = Kept::default();
    if !path.exists() {
        return Ok(k);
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
        for row in &block {
            let bare = row.trim_end_matches('\n');
            if bare.starts_with("m\t") {
                k.moments.push(moment_of(bare)?);
            } else {
                k.rows.push(row_of(bare)?);
            }
            k.text.push_str(row);
        }
        block.clear();
        k.text.push_str(line);
        k.done.insert(mark.trim_end().to_string());
    }
    Ok(k)
}

#[derive(Default)]
struct Counts {
    bytes: AtomicUsize,
    missing: AtomicUsize,
    hours: AtomicUsize,
    lots: AtomicUsize,
    moments: AtomicUsize,
}

/// One coin: the books, the two new entries, every lot priced, the block of rows.
fn coin_block(
    coin: &str,
    moments: &[Moment],
    mut plans: Vec<Plan>,
    vendor: &Client,
    out: &Path,
    counts: &Counts,
) -> Result<String> {
    let file_of = out.join("books2").join(format!("{coin}.zst"));
    let (books, seen) = kept_books(&file_of)?;
    let had = seen.len();
    let mut c = Coin {
        vendor,
        coin,
        raws: BTreeMap::new(),
        books,
        seen,
        bytes: &counts.bytes,
        missing: &counts.missing,
    };
    let mut first = asked(&plans);
    for x in moments {
        first.extend(entry_asks(x.m.ts));
        first.insert((x.m.ts + WAY_FROM, true));
        first.insert((x.m.ts + WAY_TO, true));
    }
    c.ask(&first)?;
    let mut new_fills = Vec::with_capacity(moments.len());
    let old = plans.len();
    for x in moments {
        let books = &c.books;
        let at = &mut |a: Ask| books.get(&a).cloned();
        let quote = quote_entry(x, at);
        let taker = market_entry(x, at);
        new_fills.push([quote.is_some(), taker.is_some()]);
        let level = (x.extreme, x.reference);
        if let Some(e) = quote {
            let fees = (quiet::MAKER, 0.0, None);
            plans.push(plan(&x.full, e, (x.kind, 2), &x.m, fees, None, level)?);
        }
        if let Some((e, cost, tf)) = taker {
            let fees = (quiet::TAKER, cost, Some(tf));
            plans.push(plan(&x.full, e, (x.kind, 3), &x.m, fees, None, level)?);
        }
    }
    c.ask(&asked(plans.get(old..).unwrap_or(&[])))?;
    if c.seen.len() > had {
        keep_books(&file_of, &c.books, &c.seen)?;
    }
    let mut block = String::new();
    for p in &plans {
        let got = play(p, &mut |a| c.books.get(&a).cloned());
        put(&mut block, p, &got)?;
    }
    for (x, new) in moments.iter().zip(new_fills) {
        put_moment(&mut block, x, &c.books, new)?;
    }
    writeln!(block, "=\t{coin}")?;
    counts.lots.fetch_add(plans.len(), Ordering::Relaxed);
    Ok(block)
}

pub fn run(
    sticks: &[Stick],
    ticks: Option<&Path>,
    orders: &Path,
    out: &Path,
    threads: usize,
    plan_only: bool,
) -> Result<()> {
    anyhow::ensure!(
        sticks.iter().all(|s| quiet::other_day(data::day_of(s.t0))),
        "a day outside 1 October - 18 December without 1 - 10 November"
    );
    let started = std::time::Instant::now();
    let ticks: PathBuf = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let live = quiet::live_orders(orders)?;
    let fine: Vec<&Live> = live.iter().filter(|o| o.fine).collect();
    let mut jobs: BTreeMap<String, (Vec<Stick>, Vec<&Live>)> = BTreeMap::new();
    for (coin, s) in quiet::by_coin(sticks) {
        jobs.entry(coin).or_default().0 = s;
    }
    for &o in &fine {
        jobs.entry(o.coin.clone()).or_default().1.push(o);
    }
    let path = out.join("lots.tsv");
    let (done, file, vendor) = if plan_only {
        (BTreeSet::new(), None, None)
    } else {
        let k = kept(&path)?;
        std::fs::write(&path, k.text)?;
        std::fs::create_dir_all(out.join("books2"))?;
        let file = std::fs::OpenOptions::new().append(true).open(&path)?;
        (k.done, Some(file), Some(Client::from_env()?))
    };
    let jobs: Vec<_> = jobs
        .into_iter()
        .filter(|(coin, _)| !done.contains(coin))
        .collect();
    let counts = Counts::default();
    let file = std::sync::Mutex::new(file);
    quiet::on_threads(&jobs, threads, |(coin, (sticks, orders))| {
        let (moments, plans) =
            coin_work(&ticks, coin, sticks, orders).with_context(|| coin.clone())?;
        counts.moments.fetch_add(moments.len(), Ordering::Relaxed);
        let Some(vendor) = vendor.as_ref() else {
            // the hours of the lots, of the moments, and of the new entries' ways out (at most 300 s after)
            let mut hours: BTreeSet<i64> = asked(&plans)
                .iter()
                .map(|a| a.0.div_euclid(HOUR_MS))
                .collect();
            for x in &moments {
                hours.insert(x.m.ts.div_euclid(HOUR_MS));
                hours.insert((x.m.ts + quiet::COLOUR_CAP + 2_000).div_euclid(HOUR_MS));
            }
            counts.hours.fetch_add(hours.len(), Ordering::Relaxed);
            counts.lots.fetch_add(plans.len(), Ordering::Relaxed);
            return Ok(());
        };
        let block = coin_block(coin, &moments, plans, vendor, out, &counts)?;
        let mut file = file.lock().ok().context("a thread died")?;
        if let Some(f) = file.as_mut() {
            std::io::Write::write_all(f, block.as_bytes())?;
        }
        Ok(())
    })?;
    let said = format!(
        "coins {}, quiet moments {}, lots {}, live orders {}, coin-hours {} (plan only), hours absent or past the cap {}, fetched {:.1} GB, wall {:.0} s\n",
        jobs.len(),
        counts.moments.into_inner(),
        counts.lots.into_inner(),
        fine.len(),
        counts.hours.into_inner(),
        counts.missing.into_inner(),
        f64_from_usize(counts.bytes.into_inner()) / 1e9,
        started.elapsed().as_secs_f64()
    );
    eprint!("{said}");
    std::fs::write(
        out.join(if plan_only { "plan.txt" } else { "cost.txt" }),
        said,
    )?;
    if !plan_only {
        std::fs::write(out.join("quiet-book-gate.md"), gate(&kept(&path)?.rows)?)?;
    }
    Ok(())
}

/// Live's stored orders by each price against the stored one.
fn gate(rows: &[Row]) -> Result<String> {
    let mut t = String::from("# H-598: the reader on live's own filled orders (fine step), four grids / 4\n\n| price | orders | lots | without a book | stored $ on those with a book | this book price $ | the gap, R a lot [95 %] | within 0.1 R, of 100 |\n|---|---|---|---|---|---|---|---|\n");
    let live: Vec<&Row> = rows.iter().filter(|r| r.kind == 2).collect();
    let rules = [
        ("the next message (named)", 0),
        ("the last message, cut by the prints", CUT),
        ("the last message, as frozen", UNCUT),
    ];
    for ((rule, slot), (name, pick)) in rules.into_iter().flat_map(|r| {
        [
            ("all", None),
            ("out by the stop", Some(true)),
            ("out by the colour", Some(false)),
        ]
        .map(|g| (r, g))
    }) {
        let of: Vec<&&Row> = live
            .iter()
            .filter(|r| pick.is_none_or(|s| r.stopped == s))
            .collect();
        let with: Vec<(&&Row, Res)> = of
            .iter()
            .filter_map(|r| r.res(slot).map(|x| (*r, x)))
            .collect();
        let gap: Vec<(String, f64)> = with
            .iter()
            .map(|(r, x)| (r.day_key(), (x.pnl - r.stored) / quiet::RISK))
            .collect();
        let close = gap.iter().filter(|g| g.1.abs() <= 0.1).count();
        let b = quiet::band(&gap);
        writeln!(
            t,
            "| {rule} | {name} | {} | {} | {:+.1} | {:+.1} | {:+.3} [{:+.3} .. {:+.3}] | {:.0} |",
            of.len(),
            of.len() - with.len(),
            with.iter().map(|(r, _)| r.stored).sum::<f64>() / 4.0,
            with.iter().map(|(_, x)| x.pnl).sum::<f64>() / 4.0,
            b.1,
            b.2,
            b.3,
            100.0 * f64_from_usize(close) / f64_from_usize(gap.len()),
        )?;
    }
    Ok(t)
}

fn share_of(slot: usize) -> f64 {
    if slot >= EXITS.len() && slot < 2 * EXITS.len() {
        0.5
    } else {
        1.0
    }
}

/// The cells of a money row over `v`, by the result in `slot`.
fn cells(v: &[&Row], slot: usize) -> String {
    let got: Vec<(&&Row, Res)> = v
        .iter()
        .filter_map(|r| r.res(slot).map(|x| (r, x)))
        .collect();
    if got.is_empty() {
        return format!("0 of {} | - | - | - | - | - | - | - | - | -", v.len());
    }
    let risk = quiet::RISK * share_of(slot);
    let n = f64_from_usize(got.len());
    let mean = |f: fn(&Res) -> f64| got.iter().map(|x| f(&x.1)).sum::<f64>() / n / risk;
    let r: Vec<(String, f64)> = got
        .iter()
        .map(|(row, x)| (row.day_key(), x.pnl / risk))
        .collect();
    let b = quiet::band(&r);
    let won = r.iter().filter(|x| x.1 > 0.0).count();
    format!(
        "{} of {} | {:+.3} [{:+.3} .. {:+.3}] | {:+.3} | {:.3} | {:.3} | {:.3} | {:.0} | {:+.1} | {:.0} | {:.0}",
        got.len(),
        v.len(),
        b.1,
        b.2,
        b.3,
        mean(|x| x.way),
        mean(|x| x.cost),
        mean(|x| x.slip),
        mean(|x| x.fee),
        100.0 * f64_from_usize(won) / n,
        got.iter().map(|x| x.1.pnl).sum::<f64>(),
        100.0 * got.iter().map(|x| x.1.over_best).sum::<f64>() / n,
        100.0 * got.iter().map(|x| x.1.over_near).sum::<f64>() / n,
    )
}

const MONEY_HEAD: &str = "lots with a book | R a lot [95 %] | way | exit cost | stop slip | fees | won of 100 | $ | over the best level, of 100 | over the 1 % depth, of 100";

type Pick<'a> = Box<dyn Fn(&Row) -> bool + 'a>;

/// The rows beside: name and the lots it takes. The best coins and day are those of the named fills by `slot`.
fn strata<'a>(named: &[&Row], slot: usize) -> Vec<(String, Pick<'a>)> {
    let value: Vec<(&Row, f64)> = named
        .iter()
        .filter_map(|r| r.res(slot).map(|x| (*r, x.pnl)))
        .collect();
    let coins = quiet::best(
        &value
            .iter()
            .map(|(r, x)| (r.coin.clone(), *x))
            .collect::<Vec<_>>(),
        3,
    );
    let day = quiet::best(
        &value
            .iter()
            .map(|(r, x)| (r.ts.div_euclid(DAY_MS), *x))
            .collect::<Vec<_>>(),
        1,
    );
    let mut v: Vec<(String, Pick<'a>)> = vec![
        ("all".into(), Box::new(|_| true)),
        ("fine step".into(), Box::new(|r: &Row| r.step < 0.01)),
        ("coarse step".into(), Box::new(|r: &Row| r.step >= 0.01)),
    ];
    for (n, name) in [(10, "October"), (11, "November"), (12, "December")] {
        v.push((
            name.into(),
            Box::new(move |r: &Row| quiet::month(r.ts.div_euclid(DAY_MS)).is_ok_and(|m| m == n)),
        ));
    }
    for k in 0..3 {
        v.push((
            format!("24 h $ third {} of all coins", k + 1),
            Box::new(move |r: &Row| {
                usize::from(r.dayvol >= VOL.0) + usize::from(r.dayvol >= VOL.1) == k
            }),
        ));
    }
    for h in 0..4 {
        v.push((
            format!("hours {:02}-{:02}", 6 * h, 6 * h + 6),
            Box::new(move |r: &Row| r.ts.div_euclid(HOUR_MS).rem_euclid(24) / 6 == h),
        ));
    }
    v.push((
        format!("without the best 3 coins ({})", coins.join(", ")),
        Box::new(move |r: &Row| !coins.contains(&r.coin)),
    ));
    v.push((
        "without the best day".into(),
        Box::new(move |r: &Row| !day.contains(&r.ts.div_euclid(DAY_MS))),
    ));
    v
}

fn of(rows: &[Row], kind: u8, entry: u8) -> Vec<&Row> {
    rows.iter()
        .filter(|r| r.kind == kind && r.entry == entry)
        .collect()
}

/// A row of the step's size: its name and which price steps it takes.
type Step = (&'static str, fn(f64) -> bool);
/// A deposit: its name, whether live is in it, and our lots beside by (entry, slot).
type Mix = (&'static str, bool, Option<(u8, usize)>);

/// The way of the moments that filled (`want`) or did not, bps [95 % by coin-days] (count).
fn way_of(moms: &[&MomentRow], entry: usize, want: bool, f: fn(&MomentRow) -> f64) -> String {
    let v: Vec<(String, f64)> = moms
        .iter()
        .filter(|m| m.filled.get(entry) == Some(&want) && f(m).is_finite())
        .map(|m| (m.day_key.clone(), f(m)))
        .collect();
    if v.is_empty() {
        return "-".to_string();
    }
    let b = quiet::band(&v);
    format!("{:+.1} [{:+.1} .. {:+.1}] ({})", b.1, b.2, b.3, b.0)
}

/// The entries side by side: share filled, the way of the filled and of the not filled apart, the money by live's way out.
fn entry_table(t: &mut String, k: &Kept, read: &mut usize) -> Result<()> {
    writeln!(
        t,
        "## Entries: who fills, and where the price goes after\n\nThe way: the mid from 8 ms to 10 s after the moment, bps for our side [95 % by coin-days], by the book (first message after) and by the tape.\n\n| entry | set | row | moments | filled, of 100 | way of the filled, book | way of the not filled, book | way of the filled, tape | way of the not filled, tape | entry price over the quote's mid, R | money, live's way out: {MONEY_HEAD} |\n|{}|",
        "---|".repeat(20)
    )?;
    let steps: [Step; 3] = [
        ("all", |_| true),
        ("fine step", |s| s < 0.01),
        ("coarse step", |s| s >= 0.01),
    ];
    for (code, name) in (0_u8..).zip(ENTRIES) {
        let entry = usize::from(code);
        for (kind, set) in [(0_u8, "falls"), (1, "rises")] {
            for (row, pick) in steps {
                let moms: Vec<&MomentRow> = k
                    .moments
                    .iter()
                    .filter(|m| m.kind == kind && pick(m.step))
                    .collect();
                let filled = moms
                    .iter()
                    .filter(|m| m.filled.get(entry) == Some(&true))
                    .count();
                let lots: Vec<&Row> = of(&k.rows, kind, code)
                    .into_iter()
                    .filter(|r| pick(r.step))
                    .collect();
                let cost = if code == 3 && !lots.is_empty() {
                    let sum: f64 = lots.iter().map(|r| r.cost_in).sum();
                    format!("{:.3}", sum / f64_from_usize(lots.len()) / quiet::RISK)
                } else {
                    "-".into()
                };
                writeln!(
                    t,
                    "| {name} | {set} | {row} | {} | {:.0} | {} | {} | {} | {} | {cost} | {} |",
                    moms.len(),
                    100.0 * f64_from_usize(filled) / f64_from_usize(moms.len()),
                    way_of(&moms, entry, true, |m| m.way_book),
                    way_of(&moms, entry, false, |m| m.way_book),
                    way_of(&moms, entry, true, |m| m.way_tape),
                    way_of(&moms, entry, false, |m| m.way_tape),
                    cells(&lots, 0),
                )?;
                *read += 1;
            }
        }
    }
    Ok(())
}

fn money_table(t: &mut String, rows: &[Row], read: &mut usize) -> Result<()> {
    writeln!(
        t,
        "\n## Money, R a lot = way - exit cost - stop slip - fees\n\n| entry | way out | size | row | falls: {MONEY_HEAD} | rises: {MONEY_HEAD} |\n|{}|",
        "---|".repeat(24)
    )?;
    for (entry, en) in (0_u8..).zip(ENTRIES) {
        let (falls, rises) = (of(rows, 0, entry), of(rows, 1, entry));
        for (size, (sn, _)) in SIZES.iter().enumerate() {
            for (exit, xn) in EXITS.iter().enumerate() {
                let slot = size * EXITS.len() + exit;
                for (i, (name, pick)) in strata(&falls, slot).iter().enumerate() {
                    // every row for the named lot, the step for the others
                    if (entry, size, exit) != (0, 0, 0) && i > 2 {
                        break;
                    }
                    let f: Vec<&Row> = falls.iter().copied().filter(|r| pick(r)).collect();
                    let r: Vec<&Row> = rises.iter().copied().filter(|r| pick(r)).collect();
                    writeln!(
                        t,
                        "| {en} | {xn} | {sn} | {name} | {} | {} |",
                        cells(&f, slot),
                        cells(&r, slot)
                    )?;
                    *read += 1;
                }
            }
        }
        for (slot, name) in [
            (2 * EXITS.len(), "flight 5 ms"),
            (2 * EXITS.len() + 1, "flight 6 ms"),
            (CUT, "price: the last message, cut by the prints"),
            (UNCUT, "price: the last message, as frozen"),
        ] {
            writeln!(
                t,
                "| {en} | {} | whole | {name} | {} | {} |",
                EXITS[0],
                cells(&falls, slot),
                cells(&rises, slot)
            )?;
            *read += 1;
        }
    }
    Ok(())
}

fn deposit(t: &mut String, rows: &[Row]) -> Result<()> {
    writeln!(
        t,
        "\n## One 500 $ deposit by the next-message price (mean of the four grids; our lots by their mean of the grids)\n\n| what | lots offered | trades | won of 100 | $ | % of 500 | largest fall, $ | worst lot, $ |\n|---|---|---|---|---|---|---|---|"
    )?;
    // live's lots by grid at this price; our lot enters each grid's deposit with its mean result
    let live = |grid: i64| -> Vec<Dep> {
        rows.iter()
            .filter(|r| r.kind == 2 && r.grid == grid)
            .filter_map(|r| r.res(0).map(|x| (r.tf, x.t_out, r.usd, x.pnl, true)))
            .collect()
    };
    let ours = |entry: u8, slot: usize| -> Vec<Dep> {
        of(rows, 0, entry)
            .iter()
            .filter_map(|r| {
                r.res(slot)
                    .map(|x| (r.tf, x.t_out, r.usd * share_of(slot), x.pnl, false))
            })
            .collect()
    };
    let half = EXITS.len();
    let mixes: [Mix; 11] = [
        ("live alone", true, None),
        ("live with the named falls", true, Some((0, 0))),
        (
            "live with the named falls, half size",
            true,
            Some((0, half)),
        ),
        ("live with the touch falls", true, Some((1, 0))),
        ("live with the quote falls", true, Some((2, 0))),
        ("live with the market falls", true, Some((3, 0))),
        ("the named falls alone", false, Some((0, 0))),
        ("the named falls alone, half size", false, Some((0, half))),
        ("the touch falls alone", false, Some((1, 0))),
        ("the quote falls alone", false, Some((2, 0))),
        ("the market falls alone", false, Some((3, 0))),
    ];
    for (name, with_live, add) in mixes {
        let (mut offered, mut n, mut won, mut sum, mut deep) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut worst: f64 = 0.0;
        for grid in 0..4 {
            let mut lots = if with_live { live(grid) } else { Vec::new() };
            if let Some((entry, slot)) = add {
                lots.extend(ours(entry, slot));
            }
            offered += f64_from_usize(lots.len()) / 4.0;
            let got = quiet::taken(lots);
            n += f64_from_usize(got.len()) / 4.0;
            won += f64_from_usize(got.iter().filter(|l| l.3 > 0.0).count()) / 4.0;
            sum += got.iter().map(|l| l.3).sum::<f64>() / 4.0;
            deep += fall(got.iter().map(|l| (l.1, l.3)).collect()) / 4.0;
            worst = got.iter().map(|l| l.3).fold(worst, f64::min);
        }
        writeln!(
            t,
            "| {name} | {offered:.0} | {n:.0} | {:.0} | {sum:+.1} | {:+.1} | {deep:.1} | {worst:.1} |",
            100.0 * won / n,
            sum / 5.0,
        )?;
    }
    Ok(())
}

pub fn read(out: &Path) -> Result<()> {
    let k = kept(&out.join("lots.tsv"))?;
    let mut t = String::from("# H-598 reading\n\n## Counts\n\n| set | moments | fills at the extreme | of them without a book (named) | fills at the touch | of them without a book | fills at the quote | market entries |\n|---|---|---|---|---|---|---|---|\n");
    for (kind, name) in [(0_u8, "quiet falls"), (1, "rises on the falls' coins")] {
        let by: [Vec<&Row>; 4] = [0, 1, 2, 3].map(|e| of(&k.rows, kind, e));
        let [a, b, q, m] = &by;
        let none = |v: &[&Row]| v.iter().filter(|r| r.res(0).is_none()).count();
        writeln!(
            t,
            "| {name} | {} | {} | {} | {} | {} | {} | {} |",
            k.moments.iter().filter(|x| x.kind == kind).count(),
            a.len(),
            none(a),
            b.len(),
            none(b),
            q.len(),
            m.len()
        )?;
    }
    let named: Vec<(String, f64)> = of(&k.rows, 0, 0)
        .iter()
        .filter_map(|r| r.res(0).map(|x| (r.day_key(), x.pnl / quiet::RISK)))
        .collect();
    let b = quiet::band(&named);
    let mut days: BTreeMap<&str, usize> = BTreeMap::new();
    for x in &named {
        *days.entry(&x.0).or_default() += 1;
    }
    let top = days.values().copied().max().unwrap_or(0);
    let mut sorted: Vec<f64> = named.iter().map(|x| x.1).collect();
    sorted.sort_by(f64::total_cmp);
    let at = |share: usize| {
        sorted
            .get(sorted.len().saturating_sub(1) * share / 100)
            .copied()
            .unwrap_or(f64::NAN)
    };
    writeln!(
        t,
        "\nNAMED\t{}\t{:+.3}\t{:+.3}\t{:+.3}\n\nThe named row: {} lots, R {:+.3} [{:+.3} .. {:+.3}]; a lot at 10 / 50 / 90 of 100: {:+.2} / {:+.2} / {:+.2}; largest coin-day {:.1} of 100 lots.\n",
        b.0,
        b.1,
        b.2,
        b.3,
        b.0,
        b.1,
        b.2,
        b.3,
        at(10),
        at(50),
        at(90),
        100.0 * f64_from_usize(top) / f64_from_usize(named.len()),
    )?;
    let mut rows_read = 0;
    entry_table(&mut t, &k, &mut rows_read)?;
    money_table(&mut t, &k.rows, &mut rows_read)?;
    deposit(&mut t, &k.rows)?;
    writeln!(t, "\nRows read: {rows_read} and the deposit's 11.")?;
    std::fs::write(out.join("quiet-book-read.md"), t)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alpha::wickentry::book::hour::{Level, Message};

    fn level(price: u64, qty: u64, bid: bool) -> Level {
        Level {
            price,
            qty,
            price_dp: 1,
            qty_dp: 0,
            bid,
        }
    }

    fn two_messages() -> Table {
        Table {
            levels: vec![
                level(999, 5, true),
                level(1001, 7, false),
                level(999, 0, true),
                level(998, 3, true),
            ],
            messages: vec![
                Message {
                    tx: 100,
                    u: 1,
                    pu: -1,
                    snap: true,
                    end: 2,
                },
                Message {
                    tx: 200,
                    u: 2,
                    pu: 1,
                    snap: false,
                    end: 4,
                },
            ],
        }
    }

    fn bid(got: &[Option<Snap>], i: usize) -> Option<f64> {
        got.get(i)
            .and_then(Option::as_ref)
            .and_then(|s| s.bids.first().map(|x| x.0))
    }

    fn is(got: Option<f64>, want: f64) -> bool {
        got.is_some_and(|x| (x - want).abs() < 1e-9)
    }

    #[test]
    fn a_book_is_known_after_its_lag_and_a_zero_level_leaves() {
        let got = replay_last(
            &two_messages(),
            &[(100, 100), (200, 200)],
            &[103, 104, 203, 204, 9_000],
        );
        assert_eq!(bid(&got, 0), None);
        assert!(is(bid(&got, 1), 99.9) && is(bid(&got, 2), 99.9));
        assert!(is(bid(&got, 3), 99.8));
        assert_eq!(bid(&got, 4), None);
    }

    #[test]
    fn the_next_book_is_the_first_message_after_the_moment() {
        let got = replay_next(&two_messages(), &[50, 99, 100, 199, 200]);
        assert!(is(bid(&got, 0), 99.9) && is(bid(&got, 1), 99.9));
        assert!(is(bid(&got, 2), 99.8) && is(bid(&got, 3), 99.8));
        assert_eq!(bid(&got, 4), None);
    }

    fn lot() -> Plan {
        Plan {
            kind: 0,
            entry: 0,
            coin: "AUSDT".into(),
            ts: 0,
            step: 0.1,
            dayvol: 1.0,
            live: None,
            e: Entry {
                sd: 1.0,
                i: 0,
                price: 100.0,
                stop: 99.0,
                usd: 100.0,
            },
            fee_in: quiet::MAKER,
            cost_in: 0.0,
            tf: 10,
            stop: Some(20),
            colour: vec![1_000],
            extreme: 100.0,
            reference: 104.0,
            tape: Tape {
                t: vec![10, 22],
                p: vec![99.9, 98.0],
                bm: vec![true, true],
                prints: Vec::new(),
            },
        }
    }

    #[test]
    fn a_stop_walks_the_bids_and_its_slip_is_kept_apart() {
        let p = lot();
        let snap = Snap {
            tx: 22,
            bids: vec![(99.0, 0.5), (98.0, 10.0)],
            asks: vec![(99.2, 1.0)],
        };
        let got = by_colour(&p, 1.0, LIVE, &mut |_| Some(snap.clone())).unwrap_or_default();
        // half at 99, half at 98: the price got is 98.5
        assert!((got.slip - 0.5).abs() < 1e-9 && (got.way + 1.0).abs() < 1e-9);
        assert!((got.pnl - (got.way - got.cost - got.slip - got.fee)).abs() < 1e-12);
        assert!(got.over_best > 0.5 && got.over_near > 0.5);
        assert!(asked(std::slice::from_ref(&p)).contains(&(24, true)));
        // a print of our side at 98 since an older book: the level above it is gone
        let older = Snap { tx: 10, ..snap };
        let w = Way {
            src: Src::Cut,
            ..LIVE
        };
        let cut = by_colour(&p, 1.0, w, &mut |_| Some(older.clone())).unwrap_or_default();
        assert!((cut.slip - 1.0).abs() < 1e-9);
    }
}
