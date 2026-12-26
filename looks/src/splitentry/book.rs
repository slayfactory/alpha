//! Item 5, counts only: at the low-mark sends of 2 - 10 November, do the places of the ladder stand in front of a large resting
//! level, and does the price turn there more often. The book is what the diffs of the send's minute and the one before last reported
//! (the files hold no snapshot). Lines of a minute file: `<arrival> {"stream":"..","data":{..}}`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::wickwalk::num::{f64_from_usize, i64_from_f64};
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};
use flate2::read::MultiGzDecoder;

use super::sim::{self, Print, Send};
use super::{e8, prints, Lot, DAY_MS, LAST_DAY};

const NOV: std::ops::RangeInclusive<i64> = 20_759..=20_767;
/// A backed place holds at least this many usual sizes.
const BIG: f64 = 3.0;
/// The window after a place is reached, ms.
const TURN: i64 = 5_000;

#[derive(Clone, Copy, Default)]
struct Place {
    sends: u32,
    places: u32,
    /// no level of the book was ever reported within a step behind it
    unseen: u32,
    backed: u32,
    /// [backed][..]: reached, turned before the next place, turned within one step
    reached: [u32; 2],
    turned: [u32; 2],
    turned_step: [u32; 2],
}

#[derive(Default)]
struct Count {
    by_n: [Place; 2],
    /// sends with no minute file, sends with no level at all on our side
    no_file: u32,
    no_book: u32,
}

impl Count {
    fn add(&mut self, o: &Count) {
        self.no_file += o.no_file;
        self.no_book += o.no_book;
        for (a, b) in self.by_n.iter_mut().zip(&o.by_n) {
            a.sends += b.sends;
            a.places += b.places;
            a.unseen += b.unseen;
            a.backed += b.backed;
            for (x, y) in [
                (&mut a.reached, &b.reached),
                (&mut a.turned, &b.turned),
                (&mut a.turned_step, &b.turned_step),
            ] {
                for (x, y) in x.iter_mut().zip(y) {
                    *x += y;
                }
            }
        }
    }
}

/// price x1e8 -> the size last reported (0 = the level was emptied)
type Side = BTreeMap<i64, f64>;

/// The diffs of one minute file before `ts` into the side of the book our order rests on.
fn read_minute(path: &Path, bids: bool, ts: i64, book: &mut Side) -> Result<()> {
    let mut r = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(File::open(path)?));
    let mut line = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line)
            .with_context(|| path.display().to_string())?
            == 0
        {
            return Ok(());
        }
        let Some((_, json)) = line.trim_end().split_once(' ') else {
            continue;
        };
        if !json
            .get(..80.min(json.len()))
            .is_some_and(|h| h.contains("@depth@0ms"))
        {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(json)?;
        let Some(data) = v.get("data") else { continue };
        if data.get("T").and_then(serde_json::Value::as_i64) >= Some(ts) {
            continue;
        }
        let levels = data.get(if bids { "b" } else { "a" });
        for l in levels
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            let price = l.get(0).and_then(|x| x.as_str()).and_then(e8);
            let size = l
                .get(1)
                .and_then(|x| x.as_str())
                .and_then(|x| x.parse::<f64>().ok());
            if let (Some(p), Some(q)) = (price, size) {
                book.insert(p, q);
            }
        }
    }
}

/// The median of the seen non-empty levels within the stop's distance of the extreme.
fn usual(book: &Side, s: &Send) -> Option<f64> {
    let (a, b) = (s.e * (1.0 - s.d), s.e * (1.0 + s.d));
    let mut v: Vec<f64> = book
        .range(to_e8(a)..=to_e8(b))
        .map(|(_, &q)| q)
        .filter(|&q| q > 0.0)
        .collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}

fn to_e8(p: f64) -> i64 {
    i64_from_f64((p * 1e8).round())
}

/// Reached within the order's life, and then: did no print go beyond the next place (or one step) in the window after.
fn turn(x: &[Print], s: &Send, price: f64, next: f64) -> Option<(bool, bool)> {
    let at = x
        .iter()
        .skip_while(|p| p.t <= s.ts + 4)
        .take_while(|p| p.t <= s.ts + 4 + 5_000)
        .find(|p| s.sd * (p.p - price) <= 0.0)?
        .t;
    let beyond = |limit: f64| {
        x.iter()
            .skip_while(|p| p.t < at)
            .take_while(|p| p.t <= at + TURN)
            .any(|p| s.sd * (p.p - limit) < -1e-12)
    };
    Some((!beyond(next), !beyond(price - s.sd * s.step)))
}

fn one(l: &Lot, x: &[Print], dir: &Path, count: &mut Count) -> Result<()> {
    let s = l.send;
    let minute = s.ts / 60_000;
    let bids = s.sd > 0.0;
    let mut book = Side::new();
    let mut read = false;
    for m in [minute - 1, minute] {
        let path = dir.join(format!("{}-{m}.gz", l.coin));
        if path.exists() {
            read_minute(&path, bids, s.ts, &mut book)?;
            read |= m == minute;
        }
    }
    if !read {
        count.no_file += 1;
        return Ok(());
    }
    let Some(usual) = usual(&book, &s) else {
        count.no_book += 1;
        return Ok(());
    };
    for (n, c) in [3_u8, 5].into_iter().zip(count.by_n.iter_mut()) {
        let (parts, _, _) = sim::places(&s, n);
        c.sends += 1;
        for (k, part) in parts.iter().enumerate() {
            let next = parts.get(k + 1).map_or(s.stop(), |p| p.price);
            let deeper = part.price - s.sd * s.step;
            let (a, b) = (to_e8(part.price.min(deeper)), to_e8(part.price.max(deeper)));
            let behind: Vec<f64> = book.range(a..=b).map(|(_, &q)| q).collect();
            let backed = behind.iter().any(|&q| q >= BIG * usual);
            c.places += 1;
            c.unseen += u32::from(behind.is_empty());
            c.backed += u32::from(backed);
            let Some((turned, step)) = turn(x, &s, part.price, next) else {
                continue;
            };
            let i = usize::from(backed);
            for (slot, yes) in [
                (&mut c.reached, true),
                (&mut c.turned, turned),
                (&mut c.turned_step, step),
            ] {
                if let Some(v) = slot.get_mut(i) {
                    *v += u32::from(yes);
                }
            }
        }
    }
    Ok(())
}

pub fn write(lots: &[Lot], dir: &Path, out: &Path, threads: usize) -> Result<()> {
    let chosen: Vec<&Lot> = lots
        .iter()
        .filter(|l| l.fine && l.low() && NOV.contains(&l.day()))
        .collect();
    let tape_root = alpha::wickentry::tape::ROOT;
    let next = AtomicUsize::new(0);
    let total: Mutex<(Count, Vec<anyhow::Error>)> = Mutex::new((Count::default(), Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let Some(l) = chosen.get(next.fetch_add(1, Ordering::Relaxed)) else {
                    break;
                };
                let mut tape = CoinTape::with_last_day(tape_root, &l.coin, LAST_DAY);
                debug_assert!(l.ts.div_euclid(DAY_MS) <= LAST_DAY);
                let x = prints(&mut tape, l.ts, None);
                let mut c = Count::default();
                let r = one(l, &x, dir, &mut c);
                if let Ok(mut t) = total.lock() {
                    t.0.add(&c);
                    if let Err(e) = r {
                        t.1.push(e);
                    }
                }
            });
        }
    });
    let (c, errors) = total.into_inner().ok().context("a thread died")?;
    if let Some(e) = errors.into_iter().next() {
        return Err(e);
    }
    let q = |x: u32| f64::from(x) / 4.0;
    let moments: std::collections::BTreeSet<(&str, i64)> = chosen
        .iter()
        .map(|l| (l.coin.as_str(), l.ts / 10_000))
        .collect();
    let pct = |a: u32, b: u32| 100.0 * f64::from(a) / f64::from(b);
    let mut t = format!(
        "# Low-mark sends of 2 - 10 November and the resting levels behind the ladder's places (counts, a grid = four grids / 4)\n\nLow-mark sends {:.1}, from {} coin-moments 10 s apart; with no minute file {:.1}; with no level on our side within the stop's distance {:.1}.\n\n| N | sends read | places | no level reported within a step behind | backed (>= 3 usual) | reached, backed | turned before the next place, % | reached, not backed | turned, % | backed: turned within one step, % | not backed: within one step, % |\n|---|---|---|---|---|---|---|---|---|---|---|\n",
        f64_from_usize(chosen.len()) / 4.0,
        moments.len(),
        q(c.no_file),
        q(c.no_book),
    );
    for (n, p) in [3, 5].into_iter().zip(&c.by_n) {
        writeln!(
            t,
            "| {n} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.0} | {:.1} | {:.0} | {:.0} | {:.0} |",
            q(p.sends),
            q(p.places),
            q(p.unseen),
            q(p.backed),
            q(p.reached[1]),
            pct(p.turned[1], p.reached[1]),
            q(p.reached[0]),
            pct(p.turned[0], p.reached[0]),
            pct(p.turned_step[1], p.reached[1]),
            pct(p.turned_step[0], p.reached[0]),
        )?;
    }
    std::fs::write(out.join("book.md"), t)?;
    Ok(())
}
