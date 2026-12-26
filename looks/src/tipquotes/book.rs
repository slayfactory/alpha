//! H-591, `fresh-book.md`: the whole book rebuilt from Tardis `incremental_book_L2`, kept for the seconds round each stick.
//! A store is one coin-day, zstd: records `kind u8 (0 = the state, 1 = a change), t_us i64, loc_us i64, n u32`, then `n` of
//! `price x1e8 i64 (+ a bid, - an ask), amount f64`. An amount of 0 takes the level away.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufRead, Read, Write};
use std::path::Path;

use alpha::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};

use super::data::{self, Quote};

/// Levels are kept within this of the lowest and highest reference price of the window.
const BAND: f64 = 0.3;

#[derive(Default)]
pub struct Book {
    pub bids: BTreeMap<i64, f64>,
    pub asks: BTreeMap<i64, f64>,
}

impl Book {
    /// `price` is signed: + a bid, - an ask.
    pub fn set(&mut self, price: i64, amount: f64) {
        let (side, p) = if price > 0 {
            (&mut self.bids, price)
        } else {
            (&mut self.asks, -price)
        };
        if amount > 0.0 {
            side.insert(p, amount);
        } else {
            side.remove(&p);
        }
    }

    pub fn clear(&mut self) {
        self.bids.clear();
        self.asks.clear();
    }

    pub fn best(&self) -> (Option<i64>, Option<i64>) {
        (
            self.bids.keys().next_back().copied(),
            self.asks.keys().next().copied(),
        )
    }

    /// The $ standing on one side at prices `lo ..= hi` (x1e8).
    pub fn money(&self, bids: bool, lo: i64, hi: i64) -> f64 {
        let side = if bids { &self.bids } else { &self.asks };
        side.range(lo..=hi)
            .map(|(p, a)| f64_from_i64(*p) * 1e-8 * a)
            .sum()
    }
}

#[derive(Debug, PartialEq)]
pub struct Rec {
    /// the whole state (the book is cleared first) or a change
    pub state: bool,
    pub t: i64,
    pub loc: i64,
    pub levels: Vec<(i64, f64)>,
}

pub fn write_rec(w: &mut impl Write, r: &Rec) -> Result<()> {
    w.write_all(&[u8::from(!r.state)])?;
    w.write_all(&r.t.to_le_bytes())?;
    w.write_all(&r.loc.to_le_bytes())?;
    w.write_all(&u32::try_from(r.levels.len())?.to_le_bytes())?;
    for (p, a) in &r.levels {
        w.write_all(&p.to_le_bytes())?;
        w.write_all(&a.to_le_bytes())?;
    }
    Ok(())
}

fn take<const N: usize>(rest: &mut &[u8]) -> Result<[u8; N]> {
    let (head, tail) = rest.split_at_checked(N).context("torn book store")?;
    *rest = tail;
    Ok(head.try_into()?)
}

pub fn parse_store(mut rest: &[u8]) -> Result<Vec<Rec>> {
    let mut out = Vec::new();
    while !rest.is_empty() {
        let [kind] = take::<1>(&mut rest)?;
        let t = i64::from_le_bytes(take(&mut rest)?);
        let loc = i64::from_le_bytes(take(&mut rest)?);
        let n = usize::try_from(u32::from_le_bytes(take(&mut rest)?))?;
        let mut levels = Vec::with_capacity(n);
        for _ in 0..n {
            let p = i64::from_le_bytes(take(&mut rest)?);
            let a = f64::from_le_bytes(take(&mut rest)?);
            levels.push((p, a));
        }
        out.push(Rec {
            state: kind == 0,
            t,
            loc,
            levels,
        });
    }
    Ok(out)
}

pub fn read_store(path: &Path) -> Result<Vec<Rec>> {
    let file = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut raw = Vec::new();
    zstd::Decoder::new(file)?.read_to_end(&mut raw)?;
    parse_store(&raw)
}

/// A window to keep, ms, and the reference prices of its sticks.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub a: i64,
    pub b: i64,
    pub lo_ref: i64,
    pub hi_ref: i64,
}

/// Overlapping windows are one.
pub fn merge(mut w: Vec<Window>) -> Vec<Window> {
    w.sort_by_key(|x| x.a);
    let mut out: Vec<Window> = Vec::new();
    for x in w {
        match out.last_mut() {
            Some(l) if x.a <= l.b => {
                l.b = l.b.max(x.b);
                l.lo_ref = l.lo_ref.min(x.lo_ref);
                l.hi_ref = l.hi_ref.max(x.hi_ref);
            }
            _ => out.push(x),
        }
    }
    out
}

/// The counts of one coin-day, the gates.
#[derive(Default, Debug)]
pub struct Gate {
    pub messages: u64,
    pub kept: u64,
    /// kept messages with a quote of the same ms or before, no older than 1 s
    pub compared: u64,
    pub bid_same: u64,
    pub ask_same: u64,
    pub both_same: u64,
    pub crossed: u64,
    /// a new snapshot in the middle of the day: the sequence broke
    pub breaks: u64,
}

struct Cutter<'a, W: Write> {
    windows: &'a [Window],
    quotes: &'a [Quote],
    at: usize,
    /// the window already opened (its state written)
    open: Option<usize>,
    book: Book,
    gate: Gate,
    out: W,
}

impl<W: Write> Cutter<'_, W> {
    /// One message (all rows of one arrival).
    fn message(&mut self, t: i64, loc: i64, snapshot: bool, levels: &[(i64, f64)]) -> Result<()> {
        if snapshot {
            self.book.clear();
        }
        for &(p, a) in levels {
            self.book.set(p, a);
        }
        self.gate.messages += 1;
        let ms = t.div_euclid(1_000);
        while self.windows.get(self.at).is_some_and(|w| ms > w.b) {
            self.at += 1;
        }
        let Some(w) = self.windows.get(self.at).filter(|w| ms >= w.a) else {
            return Ok(());
        };
        let lo = f64_from_i64(w.lo_ref) * (1.0 - BAND);
        let hi = f64_from_i64(w.hi_ref) * (1.0 + BAND);
        let near = |p: i64| (lo..=hi).contains(&f64_from_i64(p.abs()));
        let state = self.open != Some(self.at) || snapshot;
        let levels: Vec<(i64, f64)> = if state {
            let bids = self.book.bids.iter().map(|(p, a)| (*p, *a));
            let asks = self.book.asks.iter().map(|(p, a)| (-*p, *a));
            bids.chain(asks).filter(|x| near(x.0)).collect()
        } else {
            levels.iter().copied().filter(|x| near(x.0)).collect()
        };
        self.open = Some(self.at);
        write_rec(
            &mut self.out,
            &Rec {
                state,
                t,
                loc,
                levels,
            },
        )?;
        self.gate.kept += 1;
        self.compare(t);
        Ok(())
    }

    fn compare(&mut self, t: i64) {
        let (bid, ask) = self.book.best();
        if let (Some(b), Some(a)) = (bid, ask) {
            self.gate.crossed += u64::from(b >= a);
        }
        let seen = self.quotes.partition_point(|q| q.t <= t);
        let Some(q) = seen
            .checked_sub(1)
            .and_then(|i| self.quotes.get(i))
            .filter(|q| t - q.t <= 1_000_000)
        else {
            return;
        };
        self.gate.compared += 1;
        let (same_b, same_a) = (bid == Some(q.bid), ask == Some(q.ask));
        self.gate.bid_same += u64::from(same_b);
        self.gate.ask_same += u64::from(same_a);
        self.gate.both_same += u64::from(same_b && same_a);
    }
}

/// Rebuild the book from the CSV and keep the windows. Read only to the last window's end.
pub fn rebuild(
    windows: &[Window],
    quotes: &[Quote],
    mut input: impl BufRead,
    out: impl Write,
) -> Result<Gate> {
    let mut head = String::new();
    input.read_line(&mut head)?;
    let names: Vec<&str> = head.trim_end().split(',').collect();
    let want = [
        "exchange",
        "symbol",
        "timestamp",
        "local_timestamp",
        "is_snapshot",
        "side",
        "price",
        "amount",
    ];
    anyhow::ensure!(names == want, "unexpected header {head}");
    let mut c = Cutter {
        windows,
        quotes,
        at: 0,
        open: None,
        book: Book::default(),
        gate: Gate::default(),
        out,
    };
    let end = windows.last().map_or(0, |w| w.b) * 1_000;
    let (mut t, mut loc, mut snapshot, mut was_snapshot) = (0_i64, 0_i64, false, true);
    let mut levels: Vec<(i64, f64)> = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        let done = input.read_line(&mut line)? == 0;
        let mut f = line.trim_end().split(',').skip(2);
        let row = if done {
            None
        } else {
            let mut next = || f.next().context("short row");
            let row_t: i64 = next()?.parse()?;
            let row_loc: i64 = next()?.parse()?;
            let row_snapshot = next()? == "true";
            let bid = next()? == "bid";
            let price = data::e8(next()?).context("price")?;
            let amount: f64 = next()?.parse()?;
            Some((
                row_t,
                row_loc,
                row_snapshot,
                if bid { price } else { -price },
                amount,
            ))
        };
        let new_message = row.is_none_or(|r| r.1 != loc || r.2 != snapshot);
        if new_message && !levels.is_empty() {
            // a snapshot after changes clears the book; the day's first one is no break
            let fresh = snapshot && !was_snapshot;
            c.gate.breaks += u64::from(fresh);
            c.message(t, loc, fresh, &levels)?;
            was_snapshot = snapshot;
            levels.clear();
        }
        let Some((row_t, row_loc, row_snapshot, p, a)) = row else {
            break;
        };
        if row_t > end && !row_snapshot {
            if !levels.is_empty() {
                c.message(t, loc, false, &levels)?;
            }
            break;
        }
        (t, loc, snapshot) = (row_t, row_loc, row_snapshot);
        levels.push((p, a));
    }
    c.out.flush()?;
    Ok(c.gate)
}

/// The gate's line of one coin-day.
pub fn gate_line(coin: &str, day: i64, windows: usize, g: &Gate) -> Result<String> {
    let mut s = String::new();
    writeln!(
        s,
        "{coin}\t{day}\t{windows}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        g.messages, g.kept, g.compared, g.bid_same, g.ask_same, g.both_same, g.crossed, g.breaks
    )?;
    Ok(s)
}
