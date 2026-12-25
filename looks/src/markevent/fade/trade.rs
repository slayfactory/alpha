//! H-549 step 2: the wave of the mark as a trade, six cells on the open half (`kb/task/TK-1125/mark-fade-trade-draft.md`, PS-1565).
//! The rows are rule 1's of the open half; no day of the closed half is loaded (`tape::load`). The colour is the engine's (`colour`),
//! the clock and the orders are `way`, a lot is `entry`, the tables `tables`.

pub mod books;
pub mod colour;
pub mod entry;
pub mod gate;
pub mod held;
pub mod tables;
pub mod tape;
pub mod turned;
pub mod way;

#[cfg(test)]
mod tests;

use self::books::Books;
use self::colour::break_at;
use self::entry::{book_side, furthest, top, Ground, Out, Pricer, Trade, DELAYS, KS, MAIN, TEN};
use self::way::{Exits, How, LATENCY, LIMIT_FROM};
use super::book::arrive;
use super::book::Arrival;
use super::day::Day;
use super::lots::{lot, one, rule1, twins, twins_by, Fill, FEE};
use super::rec::{way as way_of, Rec, CLOSING_MS};
use super::report::{table, HOLD1};
use super::{read, Read, Stage};
use crate::markevent::{gone, DAY_MS, LAST_DAY};
use alpha::wickentry::book::walk::{price, through_tape};
use alpha::wickentry::book::Book;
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
    /// H-555: against the wave, not at a row held at 3 %; only with its page's registration number
    Held,
}

pub struct Args {
    pub fade: super::Args,
    pub store: PathBuf,
    /// in memory: the coin-hours the store lacks, fetched
    pub scratch: PathBuf,
    pub ps: Option<String>,
    pub what: What,
    /// the live strategy's deposit book, priced by `book walk --beyond-after` (`lots.tsv` of the site's reader)
    pub live_lots: PathBuf,
    /// the stored tables `What::Held` reads beside the run
    pub held: held::inputs::Paths,
}

/// One row of the study: a wave's, or a quiet second of its zero.
pub struct Row {
    pub coin: String,
    pub id: i64,
    pub s: i64,
    /// the row's printed step from the mark's row before, %
    pub step: f64,
    /// the row's way, and the last price before the stamp
    pub w: f64,
    pub r: f64,
    pub fine: bool,
    /// how much further the price had gone at + 200 ms, the row's way, %
    pub push: f64,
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
    /// the harder zeros: the fine step alone; and the push matched; and coins with a 1 % row in the 10 min before
    pub harder: [Vec<usize>; 3],
    /// the prints the market orders of a wave row are priced on
    pub tape: Option<Day>,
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
    /// sized, with the entry at the first book `LATE[j]` ms after the order's arrival: the stop line and the limit move with it (no
    /// word), `[j][stop]`
    pub moved: [[Option<Trade>; 3]; 3],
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
    pub entry: f64,
    pub exit: f64,
    /// a market leg had no book and took the prints
    pub printed: bool,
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

/// How one market order is priced.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Col {
    /// our whole size through the first book this long after the order's arrival
    After(i64),
    /// the last book before the arrival, as it stands: no price of an order, the old column
    Before,
    /// the book before, the levels the tape has already passed taken away
    Cut,
    /// the first print of our side
    Print,
}

/// The columns of a lot: how the way in and the way out are priced.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Legs {
    pub entry: Col,
    pub exit: Col,
}

impl Legs {
    const fn both(c: Col) -> Legs {
        Legs { entry: c, exit: c }
    }
}

/// The price that carries every word of the page.
pub const WORD: Legs = Legs::both(Col::After(0));
pub const CUT: Legs = Legs::both(Col::Cut);
pub const LATE_50: Legs = Legs::both(Col::After(50));
pub const LATE_100: Legs = Legs::both(Col::After(100));
pub const PRINT: Legs = Legs::both(Col::Print);
pub const TOO_GOOD: Legs = Legs::both(Col::Before);

/// One market order of ours that arrives at `at`: its price, and whether the prints stood in for a book. `usd` is its size; an exit gives
/// the `entry` its coins were bought at, an entry takes them from the book it walks.
#[allow(clippy::too_many_arguments)]
pub fn market(
    books: &Books,
    coin: &str,
    day: &Day,
    at: i64,
    buy: bool,
    usd: f64,
    entry: Option<f64>,
    col: Col,
) -> Option<(f64, bool)> {
    let side = book_side(buy);
    let coins = |b: &Book| usd / entry.unwrap_or_else(|| top(b, buy));
    let tape = |x: f64| x.is_finite().then_some((x, true));
    match col {
        Col::Before => books
            .at(coin, at)
            .map(|b| (price(b, side, coins(b)), false)),
        Col::Cut => books.at(coin, at).map(|b| {
            let last = Some(day.last(at)).filter(|x| x.is_finite());
            (through_tape(b, side, coins(b), last, 0.0), false)
        }),
        // the mean of our size in prints of our side from the arrival on, when no book comes in time
        Col::After(d) => books
            .after(coin, at + d)
            .map(|b| (price(b, side, coins(b)), false))
            .or_else(|| {
                day.vwap(at + d, buy, usd)
                    .map_or_else(|| tape(day.last(at + d)), |x| tape(x.0))
            }),
        Col::Print => {
            let first = day.first(at, buy);
            tape(if first.is_finite() {
                first
            } else {
                day.last(at)
            })
        }
    }
}

/// A lot by one column: its stop line, limit and the moments of its way out as they are, its market prices by `legs`.
pub fn by_price(
    books: &Books,
    row: &Row,
    t: &Trade,
    out: Out,
    cut: Option<i64>,
    legs: Legs,
) -> Option<Result1> {
    let day = row.tape.as_ref()?;
    let (at, how) = exits(t, out, cut).out();
    let (entry, in_prints) = market(
        books,
        &row.coin,
        day,
        t.ex.fill,
        row.buy(),
        t.usd,
        None,
        legs.entry,
    )?;
    let (exit, out_prints) = if how == How::Limit {
        (t.maker_price(out, row.r), false)
    } else {
        market(
            books,
            &row.coin,
            day,
            at,
            row.side() < 0.0,
            t.usd,
            Some(entry),
            legs.exit,
        )?
    };
    let (mfe, mae) = t.excursion(at);
    let ret = entry::ret(row.side(), entry, exit, how);
    ret.is_finite().then_some(Result1 {
        usd: t.usd,
        ret,
        at,
        how,
        mfe,
        mae,
        entry,
        exit,
        printed: in_prints || out_prints,
    })
}

/// A lot by the prints (the comparison with the quiet seconds).
pub fn by_prints(day: &Day, row: &Row, t: &Trade, out: Out) -> Option<Result1> {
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
        entry: t.entry,
        exit,
        printed: true,
    })
}

/// The share of the lot the limit had filled by the time its market order arrives, the rest then at market: `$`.
pub fn partial(books: &Books, row: &Row, t: &Trade) -> Option<f64> {
    let all = by_price(books, row, t, Out::O1, None, WORD)?;
    if !(all.how == How::Limit && t.thin) {
        return Some(all.money());
    }
    let (at, _) = t.ex.market();
    let (rest, _) = market(
        books,
        &row.coin,
        row.tape.as_ref()?,
        at,
        row.side() < 0.0,
        t.usd,
        Some(all.entry),
        WORD.exit,
    )?;
    let taken = entry::ret(row.side(), all.entry, rest, How::Stop);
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
/// A coin is busy this long after a 1 % row of its mark.
const COMPANY_MS: i64 = 600_000;
/// The prints of a row are kept this long past its stamp at least.
const HELD_MS: i64 = 120_000;
/// How long after its arrival a market order's book is taken: the word's 0, and a slow exchange beside it.
pub const LATE: [i64; 3] = [0, 50, 100];

fn live_grids(path: &Path) -> Result<Vec<Vec<Live>>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let col = |n: &str| {
        head.iter()
            .position(|h| *h == n)
            .with_context(|| format!("{n} in {}", path.display()))
    };
    let at = [
        col("cell")?,
        col("phase")?,
        col("coin")?,
        col("sd")?,
        col("t_in_ms")?,
        col("t_out_ms")?,
        col("usd_real")?,
    ];
    let mut out: Vec<Vec<Live>> = GRIDS.iter().map(|_| Vec::new()).collect();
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
        let phase: u32 = get(1)?.parse()?;
        let grid = GRIDS
            .iter()
            .position(|&g| g == phase)
            .and_then(|i| out.get_mut(i))
            .with_context(|| format!("no grid {phase}"))?;
        grid.push(Live {
            coin: get(2)?.to_string(),
            side: get(3)?.parse()?,
            t_in: get(4)?.parse()?,
            t_out: get(5)?.parse()?,
            usd: get(6)?.parse()?,
        });
    }
    for grid in &mut out {
        ensure!(
            !grid.is_empty(),
            "a grid without a live lot in {}",
            path.display()
        );
        grid.sort_by_key(|l| l.t_in);
    }
    Ok(out)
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
            step: r.moved,
            w,
            r: r.r,
            fine: table::fine(r),
            push: w * r.push,
            thin: thin.contains(&i) && !quiet,
            quiet,
            others: others.len(),
            open,
            later,
            print10: lot(r, Fill::Big(250, TEN), w) - FEE,
            twins: Vec::new(),
            harder: Default::default(),
            tape: None,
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
    // the harder zeros: the stamps of every coin's 1 % rows, for the last of them
    let mut one_pct: HashMap<u32, Vec<i64>> = HashMap::new();
    for r in recs {
        if super::half(r.s.div_euclid(DAY_MS)) == 0 && r.moved.abs() >= 1.0 {
            one_pct.entry(r.coin).or_default().push(r.s);
        }
    }
    for x in one_pct.values_mut() {
        x.sort_unstable();
    }
    let lately = |r: &Rec| {
        one_pct.get(&r.coin).is_some_and(|x| {
            let before = x.partition_point(|&t| t < r.s);
            before
                .checked_sub(1)
                .and_then(|i| x.get(i))
                .is_some_and(|&t| r.s - t <= COMPANY_MS)
        })
    };
    let zeros = [
        twins(recs, &mine, 0, true, threads),
        twins_by(recs, &mine, 0, true, threads, &|r| table::fine(r), false),
        twins_by(recs, &mine, 0, true, threads, &|r| table::fine(r), true),
        twins_by(
            recs,
            &mine,
            0,
            true,
            threads,
            &|r| table::fine(r) && lately(r),
            true,
        ),
    ];
    let mut seen: HashMap<(usize, bool), usize> = HashMap::new();
    for (j, zero) in zeros.into_iter().enumerate() {
        for (near, &at) in zero.into_iter().zip(&at) {
            for (i, w) in near {
                let k = match seen.entry((i, w > 0.0)) {
                    std::collections::hash_map::Entry::Occupied(e) => *e.get(),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        out.push(make(i, w, true)?);
                        *e.insert(out.len() - 1)
                    }
                };
                if let Some(row) = out.get_mut(at) {
                    match j.checked_sub(1).and_then(|h| row.harder.get_mut(h)) {
                        Some(x) => x.push(k),
                        None => row.twins.push(k),
                    }
                }
            }
        }
    }
    Ok(out)
}

/// The moments a market order that arrives at `t` may be priced at.
fn arrivals(t: i64) -> [i64; 3] {
    LATE.map(|d| t + d)
}

/// The books of a row's moments at every way in.
fn moments_in(row: &Row) -> impl Iterator<Item = (String, i64)> + '_ {
    DELAYS
        .iter()
        .flat_map(move |d| {
            let fill = row.s + d;
            [fill - LATENCY, fill + LIMIT_FROM]
                .into_iter()
                .chain(arrivals(fill))
        })
        .chain(arrivals(row.s + TEN))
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
    let quiet = row.quiet;
    let ways: Vec<Option<Way>> = DELAYS
        .iter()
        .zip(colours)
        .enumerate()
        .map(|(i, (d, (colour, waited)))| {
            let (fill, send) = (row.s + d, row.s + d - LATENCY);
            // a quiet second is read at the word's way in alone
            if fill >= win.end || (quiet && i != MAIN) {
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
                moved: Default::default(),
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
                    if i == MAIN {
                        for (cells, late) in way.moved.iter_mut().zip(LATE) {
                            let pricer = Pricer::Book {
                                send: a,
                                fill: books.after(&row.coin, fill + late).unwrap_or(b),
                                stands: c,
                            };
                            for (cell, k) in cells.iter_mut().zip(KS) {
                                *cell = ground.trade(pricer, k, true);
                            }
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
                            if row.at[MAIN].is_some() {
                                // a second window, for every market order of the row's lots
                                let day =
                                    tape::load(&mut tape, row.s - 1_000, held_to(row, closing))?;
                                if let Some(way) = row.at[MAIN].as_ref() {
                                    for (out, t) in printed.cells.iter_mut().zip(&way.printed) {
                                        let Some(t) = t else { continue };
                                        *out =
                                            [Out::O1, Out::O2].map(|o| by_prints(&day, row, t, o));
                                    }
                                }
                                if !row.quiet {
                                    row.tape = Some(day);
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

/// The prints a row's market orders may need: past the last way out of any of its lots, and two minutes at least.
fn held_to(row: &Row, closing: i64) -> i64 {
    let last = row
        .at
        .iter()
        .flatten()
        .flat_map(|w| {
            w.book
                .iter()
                .chain(&w.moved)
                .chain(std::iter::once(&w.printed))
                .flatten()
                .flatten()
        })
        .flat_map(|t| [Out::O1, Out::O2, Out::Back].map(|o| t.plan(o).out().0))
        .max()
        .unwrap_or(row.s);
    (last.max(row.s + HELD_MS) + 20_000).min(tape::last_moment(row.s, closing) + 1)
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
        for t in way.book.iter().chain(&way.moved).flatten().flatten() {
            let mut outs = vec![Out::O1, Out::O2, Out::Back, Out::Ten(row.s + TEN)];
            if let Some(c) = clock {
                outs.extend([Out::ClockO1(way.fill + c), Out::ClockO2(way.fill + c)]);
            }
            for o in outs {
                for &cut in &cuts {
                    let (at, how) = exits(t, o, cut).out();
                    if how != How::Limit {
                        out.extend(arrivals(at).map(|t| (row.coin.clone(), t)));
                    }
                }
            }
            out.extend(arrivals(t.ex.market().0).map(|x| (row.coin.clone(), x)));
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
    let live = live_grids(&a.live_lots)?;
    *rows = self::rows(&data, &live, a.fade.threads)?;
    if a.what == What::Held {
        // the zero's quiet seconds are no part of this page
        rows.retain(|r| !r.quiet);
    }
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
    let input = tables::Input {
        a,
        books,
        rows,
        printed: &printed,
        live: &live,
        clock,
        notes: &notes,
    };
    let text = if a.what == What::Held {
        held::tables::all(&input, &a.held)?
    } else {
        tables::all(&input)?
    };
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
    let name = if a.what == What::Held {
        "held.txt"
    } else {
        "trade.txt"
    };
    std::fs::write(a.fade.out.join(name), &text)?;
    Ok(format!(
        "{} rows -> {}",
        rows.len(),
        a.fade.out.join(name).display()
    ))
}
