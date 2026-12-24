//! H-549 step 2: the wave of the mark as a trade, six cells on the open half (`kb/task/TK-1125/mark-fade-trade-draft.md`, PS-1565).
//! The rows are rule 1's of the open half; no day of the closed half is loaded (`tape::load`). The colour is the engine's (`colour`),
//! the clock and the orders are `way`, a lot is `entry`, the tables `tables`.

pub mod books;
pub mod colour;
pub mod entry;
pub mod gate;
pub mod tables;
pub mod tape;
pub mod way;

#[cfg(test)]
mod tests;

use self::books::Books;
use self::colour::break_at;
use self::entry::{furthest, Ground, Out, Pricer, Trade, DELAYS, KS, MAIN, TEN};
use self::way::{Exits, How, LATENCY, LIMIT_FROM};
use super::book::arrive;
use super::book::Arrival;
use super::lots::{lot, one, rule1, twins, Fill, FEE};
use super::rec::{way as way_of, Rec, CLOSING_MS};
use super::report::{table, HOLD1};
use super::{read, Read, Stage};
use crate::markevent::{gone, DAY_MS, LAST_DAY};
use alpha::wickentry::book::walk::price;
use alpha::wickentry::tape::CoinTape;
use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum What {
    /// the colour reader gives back the live cell's exits, lot by lot
    Gate,
    /// the six cells and the rows: only with the page's registration number
    Run,
}

pub struct Args {
    pub fade: super::Args,
    pub store: PathBuf,
    /// in memory: the coin-hours the store lacks, fetched
    pub scratch: PathBuf,
    pub ps: Option<String>,
    pub what: What,
}

/// One row of the study: a wave's, or a quiet second of its zero.
pub struct Row {
    pub coin: String,
    pub id: i64,
    pub s: i64,
    /// the row's way, and the last price before the stamp
    pub w: f64,
    pub r: f64,
    pub fine: bool,
    /// one of rule 1's own lots (a coin taken for 10 s): what the stairs (a) - (f) read
    pub thin: bool,
    pub quiet: bool,
    /// other coins with a row the same way in the 60 s before the stamp
    pub others: usize,
    /// a live lot of this coin and side open at our send, or coming within 10 s of the stamp
    pub open: bool,
    pub later: bool,
    /// step (a): in at + 250 ms and out at + 10 s by the prints, after fees, %
    pub print10: f64,
    /// the quiet rows that are this lot's zero
    pub twins: Vec<usize>,
    pub arr: Arrival,
    pub at: [Option<Way>; 4],
}

/// A row's way in at one delay.
pub struct Way {
    pub send: i64,
    pub fill: i64,
    pub colour: Option<i64>,
    pub waited: bool,
    pub cold: bool,
    /// the book at the fill: its age, ms, and whether it is crossed
    pub age: i64,
    pub crossed: bool,
    /// `[flat 500 $, sized by the stop][stop]` by the books
    pub book: [[Option<Trade>; 3]; 2],
    /// sized, by the prints (the quiet seconds' comparison, the way in at + 350 alone)
    pub printed: [Option<Trade>; 3],
}

impl Row {
    pub fn buy(&self) -> bool {
        self.w < 0.0
    }

    pub fn side(&self) -> f64 {
        -self.w
    }

    pub fn day(&self) -> i64 {
        self.s.div_euclid(DAY_MS)
    }
}

/// The result of one lot under one way out.
#[derive(Clone, Copy)]
pub struct Result1 {
    pub usd: f64,
    /// after fees, %
    pub ret: f64,
    pub at: i64,
    pub how: How,
    pub mfe: f64,
    pub mae: f64,
}

impl Result1 {
    pub fn money(&self) -> f64 {
        self.usd * self.ret / 100.0
    }
}

/// The exits of a way out with the live lot that cuts it, if any.
fn exits(t: &Trade, out: Out, cut: Option<i64>) -> Exits {
    let mut e = t.plan(out);
    e.cut = cut;
    e
}

/// A lot by the books.
pub fn by_book(books: &Books, row: &Row, t: &Trade, out: Out, cut: Option<i64>) -> Option<Result1> {
    let (at, how) = exits(t, out, cut).out();
    let close_buy = row.side() < 0.0;
    let exit = if how == How::Limit {
        t.maker_price(out, row.r)
    } else {
        let b = books.at(&row.coin, at)?;
        price(b, entry::book_side(close_buy), t.usd / t.entry)
    };
    let (mfe, mae) = t.excursion(at);
    let ret = entry::ret(row.side(), t.entry, exit, how);
    ret.is_finite().then_some(Result1 {
        usd: t.usd,
        ret,
        at,
        how,
        mfe,
        mae,
    })
}

/// A lot by the prints (the comparison with the quiet seconds).
pub fn by_prints(day: &super::day::Day, row: &Row, t: &Trade, out: Out) -> Option<Result1> {
    let (at, how) = t.plan(out).out();
    let close_buy = row.side() < 0.0;
    let exit = if how == How::Limit {
        t.maker_price(out, row.r)
    } else {
        day.vwap(at, close_buy, t.usd)
            .map_or_else(|| day.last(at), |x| x.0)
    };
    let (mfe, mae) = t.excursion(at);
    let ret = entry::ret(row.side(), t.entry, exit, how);
    ret.is_finite().then_some(Result1 {
        usd: t.usd,
        ret,
        at,
        how,
        mfe,
        mae,
    })
}

/// The same lot, its market way out priced at the first print of our side (as the live rule prices a stop) instead of by the book.
pub fn by_first_print(row: &Row, t: &Trade, out: Out) -> Option<Result1> {
    let (at, how) = t.plan(out).out();
    let exit = if how == How::Limit {
        t.maker_price(out, row.r)
    } else {
        t.first_print(at)
    };
    let (mfe, mae) = t.excursion(at);
    let ret = entry::ret(row.side(), t.entry, exit, how);
    ret.is_finite().then_some(Result1 {
        usd: t.usd,
        ret,
        at,
        how,
        mfe,
        mae,
    })
}

/// The share of the lot the limit had filled by the time its market order arrives, the rest then at market: `$`.
pub fn partial(books: &Books, row: &Row, t: &Trade) -> Option<f64> {
    let all = by_book(books, row, t, Out::O1, None)?;
    if !(all.how == How::Limit && t.thin) {
        return Some(all.money());
    }
    let (at, _) = t.ex.market();
    let b = books.at(&row.coin, at)?;
    let rest = price(b, entry::book_side(row.side() < 0.0), t.usd / t.entry);
    let taken = entry::ret(row.side(), t.entry, rest, How::Stop);
    Some(t.usd / 100.0 * (t.part * all.ret + (1.0 - t.part) * taken))
}

/// One live lot of a grid of cell 3404, from its stored run.
#[derive(Clone)]
pub struct Live {
    pub coin: String,
    pub side: f64,
    pub t_in: i64,
    pub t_out: i64,
    pub usd: f64,
}

const GRIDS: [u32; 4] = [0, 500, 250, 750];

fn live_grids(dir: &Path) -> Result<Vec<Vec<Live>>> {
    GRIDS
        .iter()
        .map(|g| {
            let path = dir.join(format!("p{g}")).join("fills.tsv");
            let text =
                std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
            let mut lines = text.lines();
            let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
            let col = |n: &str| {
                head.iter()
                    .position(|h| *h == n)
                    .with_context(|| format!("{n} in {}", path.display()))
            };
            let at = [
                col("cell")?,
                col("coin")?,
                col("sd")?,
                col("t_in_ms")?,
                col("t_out_ms")?,
                col("net_usd")?,
            ];
            let mut out = Vec::new();
            for line in lines {
                let f: Vec<&str> = line.split('\t').collect();
                let get = |i: usize| {
                    f.get(at.get(i).copied().unwrap_or(usize::MAX))
                        .copied()
                        .context("a short line of the live lots")
                };
                if get(0)? != "3404" {
                    continue;
                }
                out.push(Live {
                    coin: get(1)?.to_string(),
                    side: get(2)?.parse()?,
                    t_in: get(3)?.parse()?,
                    t_out: get(4)?.parse()?,
                    usd: get(5)?.parse()?,
                });
            }
            out.sort_by_key(|l| l.t_in);
            Ok(out)
        })
        .collect()
}

/// The wave's rows of rule 1 on the open half, and the quiet seconds of the thin rows' zero.
fn rows(data: &Read, live: &[Vec<Live>], threads: usize) -> Result<Vec<Row>> {
    let recs = &data.recs;
    let all: Vec<usize> = (0..recs.len())
        .filter(|&i| {
            recs.get(i)
                .is_some_and(|r| super::half(r.s.div_euclid(DAY_MS)) == 0 && rule1(r))
        })
        .collect();
    let thin: HashSet<usize> = one(recs, 0, rule1, HOLD1).into_iter().collect();
    // the rows by their stamp, for the company each one had
    let mut stamps: Vec<(i64, f64, u32)> = all
        .iter()
        .filter_map(|&i| recs.get(i))
        .map(|r| (r.s, way_of(r.moved), r.coin))
        .collect();
    stamps.sort_by_key(|x| x.0);
    let make = |i: usize, w: f64, quiet: bool| -> Result<Row> {
        let r: &Rec = recs.get(i).context("a row without a record")?;
        let coin = data.name(r.coin).to_string();
        let side = -w;
        let beside = |f: &dyn Fn(i64, i64) -> bool| {
            live.iter()
                .flatten()
                .any(|l| l.coin == coin && (l.side - side).abs() < 0.5 && f(l.t_in, l.t_out))
        };
        let send = r.s + DELAYS[MAIN] - LATENCY;
        let open = beside(&|a, b| a <= send && b > send);
        let later = !open && beside(&|a, _| a > send && a <= r.s + TEN);
        let from = stamps.partition_point(|x| x.0 < r.s - 60_000);
        let others: HashSet<u32> = stamps
            .iter()
            .skip(from)
            .take_while(|x| x.0 < r.s)
            .filter(|x| x.2 != r.coin && (x.1 - w).abs() < 0.5)
            .map(|x| x.2)
            .collect();
        Ok(Row {
            id: i64::from(r.coin),
            s: r.s,
            w,
            r: r.r,
            fine: table::fine(r),
            thin: thin.contains(&i) && !quiet,
            quiet,
            others: others.len(),
            open,
            later,
            print10: lot(r, Fill::Big(250, TEN), w) - FEE,
            twins: Vec::new(),
            coin,
            arr: Arrival {
                row: f64::NAN,
                print: f64::NAN,
                dist: f64::NAN,
            },
            at: [None, None, None, None],
        })
    };
    let mut out = Vec::new();
    for &i in &all {
        let w = way_of(recs.get(i).context("a row without a record")?.moved);
        out.push(make(i, w, false)?);
    }
    // the zero: the five nearest quiet seconds of every one of rule 1's own lots on the fine step
    let (at, mine): (Vec<usize>, Vec<usize>) = all
        .iter()
        .enumerate()
        .filter(|(_, &i)| thin.contains(&i) && recs.get(i).is_some_and(table::fine))
        .map(|(at, &i)| (at, i))
        .unzip();
    let mut seen: HashMap<(usize, bool), usize> = HashMap::new();
    for (near, at) in twins(recs, &mine, 0, true, threads).into_iter().zip(at) {
        for (i, w) in near {
            let k = match seen.entry((i, w > 0.0)) {
                std::collections::hash_map::Entry::Occupied(e) => *e.get(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    out.push(make(i, w, true)?);
                    *e.insert(out.len() - 1)
                }
            };
            if let Some(row) = out.get_mut(at) {
                row.twins.push(k);
            }
        }
    }
    Ok(out)
}

/// The books of a row's moments at every way in.
fn moments_in(row: &Row) -> impl Iterator<Item = (String, i64)> + '_ {
    DELAYS
        .iter()
        .flat_map(move |d| {
            let fill = row.s + d;
            [fill - LATENCY, fill, fill + LIMIT_FROM]
        })
        .chain([row.s + TEN])
        .map(move |t| (row.coin.clone(), t))
}

/// Everything of one row the tape gives.
fn of_row(tape: &mut CoinTape, books: &Books, closing_from: i64, row: &mut Row) -> Result<()> {
    let mut win = tape::Window::open(tape, row.s, closing_from)?;
    let side = row.side();
    let colours: Vec<(Option<i64>, bool)> = loop {
        let got: Vec<(Option<i64>, bool)> = DELAYS
            .iter()
            .map(|d| break_at(&win.day.t, &win.day.p, row.s + d, side, 0))
            .collect();
        if win.whole() || got.iter().all(|x| x.0.is_some()) {
            break got;
        }
        win.longer(tape, row.s)?;
    };
    let stopped = win.stopped();
    let ways: Vec<Option<Way>> = DELAYS
        .iter()
        .zip(colours)
        .enumerate()
        .map(|(i, (d, (colour, waited)))| {
            let (fill, send) = (row.s + d, row.s + d - LATENCY);
            if fill >= win.end {
                return None;
            }
            let ground = Ground {
                day: &win.day,
                r: row.r,
                w: row.w,
                send,
                fill,
                far: furthest(&win.day, row.s, send, row.w, row.r),
                colour,
                end: win.end,
                stopped,
            };
            let mut way = Way {
                send,
                fill,
                colour,
                waited,
                cold: win.cold,
                age: 0,
                crossed: false,
                book: Default::default(),
                printed: Default::default(),
            };
            if !row.quiet {
                let get = |t: i64| books.at(&row.coin, t);
                if let (Some(a), Some(b), Some(c)) = (get(send), get(fill), get(fill + LIMIT_FROM))
                {
                    way.age = b.age;
                    way.crossed = b.bid >= b.ask;
                    let pricer = Pricer::Book {
                        send: a,
                        fill: b,
                        stands: c,
                    };
                    for (sized, cells) in way.book.iter_mut().enumerate() {
                        for (cell, k) in cells.iter_mut().zip(KS) {
                            *cell = ground.trade(pricer, k, sized == 1);
                        }
                    }
                }
            }
            if i == MAIN {
                for (cell, k) in way.printed.iter_mut().zip(KS) {
                    *cell = ground.trade(Pricer::Prints(&win.day), k, true);
                }
            }
            Some(way)
        })
        .collect();
    for (slot, way) in row.at.iter_mut().zip(ways) {
        *slot = way;
    }
    Ok(())
}

/// A row's quiet-or-wave result by the prints, kept: the tape is not held after the pass.
pub struct Printed {
    pub cells: [[Option<Result1>; 2]; 3],
}

/// The pass over the tape: every row's ways in, coin by coin over the threads.
fn walk_rows(a: &Args, books: &Books, rows: &mut [Row]) -> Result<Vec<Printed>> {
    let mut coins: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        coins.entry(r.coin.clone()).or_default().push(i);
    }
    let coins: Vec<(String, Vec<usize>)> = coins.into_iter().collect();
    let next = AtomicUsize::new(0);
    let threads = a.fade.threads.max(1);
    let cells: Vec<std::sync::Mutex<(&mut Row, Printed)>> = rows
        .iter_mut()
        .map(|r| {
            std::sync::Mutex::new((
                r,
                Printed {
                    cells: Default::default(),
                },
            ))
        })
        .collect();
    std::thread::scope(|scope| -> Result<()> {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| -> Result<()> {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((coin, of)) = coins.get(i) else {
                            return Ok(());
                        };
                        let closing = gone(&a.fade.tape, coin).map_or(i64::MAX, |t| t - CLOSING_MS);
                        let mut tape = CoinTape::with_last_day(&a.fade.tape, coin, LAST_DAY);
                        for &k in of {
                            let mut slot = cells
                                .get(k)
                                .context("no row")?
                                .lock()
                                .map_err(|_| anyhow::anyhow!("a row's lock fell"))?;
                            let (row, printed) = &mut *slot;
                            of_row(&mut tape, books, closing, row)
                                .with_context(|| format!("{coin} at {}", row.s))?;
                            if let Some(way) = row.at[MAIN].as_ref() {
                                // a second window for the prices of the exits by the prints
                                let longest = way
                                    .printed
                                    .iter()
                                    .flatten()
                                    .flat_map(|t| {
                                        [t.plan(Out::O1).out().0, t.plan(Out::O2).out().0]
                                    })
                                    .max();
                                if let Some(last) = longest {
                                    let from = row.s - 1_000;
                                    let to =
                                        (last + 20_000).min(tape::last_moment(row.s, closing) + 1);
                                    let day = tape::load(&mut tape, from, to.max(from + 1))?;
                                    for (out, t) in printed.cells.iter_mut().zip(&way.printed) {
                                        let Some(t) = t else { continue };
                                        *out =
                                            [Out::O1, Out::O2].map(|o| by_prints(&day, row, t, o));
                                    }
                                }
                            }
                        }
                    }
                })
            })
            .collect();
        for h in handles {
            h.join()
                .map_err(|_| anyhow::anyhow!("a coin's thread fell"))??;
        }
        Ok(())
    })?;
    cells
        .into_iter()
        .map(|c| {
            c.into_inner()
                .map(|x| x.1)
                .map_err(|_| anyhow::anyhow!("a row's lock fell"))
        })
        .collect()
}

/// Every market moment a way out may take, for the books.
fn moments_out(row: &Row, live: &[Vec<Live>], clock: Option<i64>) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    for way in row.at.iter().flatten() {
        let cuts: Vec<Option<i64>> = std::iter::once(None)
            .chain(live.iter().map(|g| {
                g.get(g.partition_point(|l| l.t_in <= way.send))
                    .map(|l| l.t_in)
            }))
            .collect();
        for t in way.book.iter().flatten().flatten() {
            let mut outs = vec![Out::O1, Out::O2, Out::Back, Out::Ten(row.s + TEN)];
            if let Some(c) = clock {
                outs.extend([Out::ClockO1(way.fill + c), Out::ClockO2(way.fill + c)]);
            }
            for o in outs {
                for &cut in &cuts {
                    let (at, how) = exits(t, o, cut).out();
                    if how != How::Limit {
                        out.push((row.coin.clone(), at));
                    }
                }
            }
            out.push((row.coin.clone(), t.ex.market().0));
        }
    }
    out
}

/// The middle of the colour's own exit after the fill, ms, over the wave's rows at + 350 ms.
fn middle(rows: &[Row]) -> Option<i64> {
    let mut holds: Vec<i64> = rows
        .iter()
        .filter(|r| !r.quiet && r.thin && r.fine)
        .filter_map(|r| r.at[MAIN].as_ref())
        .filter_map(|w| w.colour.map(|e| e + LATENCY - w.fill))
        .collect();
    holds.sort_unstable();
    holds.get(holds.len() / 2).copied()
}

fn all(a: &Args, books: &mut Books, rows: &mut Vec<Row>) -> Result<String> {
    let started = std::time::Instant::now();
    let data = read(&a.fade)?;
    let live = live_grids(&a.fade.lots)?;
    *rows = self::rows(&data, &live, a.fade.threads)?;
    eprintln!(
        "trade: {} rows ({} quiet), {} s",
        rows.len(),
        rows.iter().filter(|r| r.quiet).count(),
        started.elapsed().as_secs()
    );
    let wave = |fine: bool| {
        rows.iter()
            .filter(move |r| !r.quiet && r.fine == fine)
            .flat_map(moments_in)
    };
    books.need(wave(true), true)?;
    books.need(wave(false), false)?;
    eprintln!(
        "trade: books of the ways in, {} s",
        started.elapsed().as_secs()
    );
    let mut notes = String::new();
    let keys: Vec<(String, i64)> = rows
        .iter()
        .filter(|r| !r.quiet)
        .map(|r| (r.coin.clone(), r.s))
        .collect();
    let arr = arrive::of_keys(&keys, a.fade.threads, &mut notes)?;
    for (r, x) in rows.iter_mut().filter(|r| !r.quiet).zip(arr) {
        r.arr = x;
    }
    eprintln!("trade: arrivals, {} s", started.elapsed().as_secs());
    let printed = walk_rows(a, books, rows)?;
    eprintln!("trade: the tape, {} s", started.elapsed().as_secs());
    let clock = middle(rows);
    for fine in [true, false] {
        let want: Vec<(String, i64)> = rows
            .iter()
            .filter(|r| !r.quiet && r.fine == fine)
            .flat_map(|r| moments_out(r, &live, clock))
            .collect();
        books.need(want.into_iter(), fine)?;
    }
    eprintln!(
        "trade: books of the ways out, {} s",
        started.elapsed().as_secs()
    );
    let text = tables::all(&tables::Input {
        a,
        books,
        rows,
        printed: &printed,
        live: &live,
        clock,
        notes: &notes,
    })?;
    eprintln!("trade: tables, {} s", started.elapsed().as_secs());
    Ok(text)
}

pub fn run(a: &Args) -> Result<String> {
    if !matches!(a.fade.stage, Stage::Open) {
        bail!("the closed half is not read here");
    }
    std::fs::create_dir_all(&a.fade.out).with_context(|| a.fade.out.display().to_string())?;
    if a.what == What::Gate {
        let text = gate::run(a)?;
        std::fs::write(a.fade.out.join("gate.txt"), &text)?;
        return Ok(text);
    }
    let ps = a.ps.as_deref().unwrap_or_default();
    ensure!(
        ps.strip_prefix("PS-")
            .is_some_and(|x| x.parse::<u32>().is_ok()),
        "no cell runs before the page is registered: --ps PS-NNNN"
    );
    let mut books = Books::new(a.store.clone(), a.scratch.clone(), a.fade.threads);
    let mut rows = Vec::new();
    let text = all(a, &mut books, &mut rows)?;
    std::fs::write(a.fade.out.join("trade.txt"), &text)?;
    Ok(format!(
        "{} rows -> {}",
        rows.len(),
        a.fade.out.join("trade.txt").display()
    ))
}
