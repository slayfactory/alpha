//! The live lots of a range beside their orders, stops, exits, the tape's marks and what H-601's levers need.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use alpha::wickentry::book::{load_charged, load_on_base, repeated, tsv, Pool};
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};
use chrono::NaiveDate;

use super::Args;
use crate::riskset::lots::{Lot, DAY_MS, DROPPED};
use crate::riskset::{books, walk};

/// The live rule on one clock, and the cell whose walked lots charge an exit without a book.
pub const CELL: u32 = 3404;
const CHARGE: u32 = 1504;
/// The share of the price under which a price step is fine.
pub(crate) const FINE: f64 = 0.000_1;
/// The one lot the warm book prices at 68 times its fill (`new-days-result.md`): out of every row.
const BROKEN: (&str, i64) = ("BABYUSDT", 1_780_651_800_842);
const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// Half of the blow's 5 %: the move «before the 5 %» is timed from the last print under it.
const HALF: f64 = 0.025;

#[derive(Clone)]
pub struct Meta {
    /// ms from the first 5 % print to the print that bounced 2 %
    pub delay: i64,
    /// ms from the order's arrival to the fill
    pub wait: i64,
    pub t_blow: i64,
    pub blow_pct: f64,
    /// $ of the coin's day before
    pub vol: Option<f64>,
    /// the exit's way: 4 = the stop, 30 = the MACD
    pub how: u8,
    /// best and worst price of the lot's life, % of the entry
    pub mfe: f64,
    pub mae: f64,
    /// $ of the lot at the tape's exit price (the engine's), before the book's
    pub tape: f64,
    /// the net at the worst of the three exit prices, a share of the size
    pub worst: f64,
    /// ms from half of the blow to the 5 % print
    pub pre: i64,
    pub repeated: bool,
    /// the price stood at or past our stop within 1 s / 10 s of the fill, whatever we did
    pub past1: bool,
    pub past10: bool,
    pub broken: bool,
    /// one stick: a coin and side, fills at most 60 s apart, all grids
    pub stick: usize,
}

pub struct Cases {
    pub lots: Vec<Lot>,
    pub meta: Vec<Meta>,
    /// a lot's place by its address
    pub place: HashMap<usize, usize>,
    pub first: i64,
    pub days: usize,
    pub said: String,
}

impl Cases {
    pub fn of(&self, l: &Lot) -> Option<usize> {
        self.place.get(&std::ptr::from_ref(l).addr()).copied()
    }

    /// The same lots with each net at the worst of the three exit prices.
    pub fn at_worst_price(&self) -> Cases {
        let mut lots = self.lots.clone();
        for (l, m) in lots.iter_mut().zip(&self.meta) {
            l.net = m.worst;
        }
        Cases {
            place: places(&lots),
            lots,
            meta: self.meta.clone(),
            first: self.first,
            days: self.days,
            said: String::new(),
        }
    }
}

fn places(lots: &[Lot]) -> HashMap<usize, usize> {
    lots.iter()
        .enumerate()
        .map(|(i, l)| (std::ptr::from_ref(l).addr(), i))
        .collect()
}

/// Where a range's lots come from: the runs and walk of one cell at one flight; `books` = the store of the size rule's books
/// (with it the prints are read too, for the take).
pub struct Source<'a> {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub cell: u32,
    pub flight: i64,
    pub books: Option<&'a Path>,
}

pub fn day_of(d: NaiveDate) -> i64 {
    d.signed_duration_since(NaiveDate::default()).num_days()
}

pub(crate) type Key = (u32, String, i8, i64);

pub(crate) struct Order {
    t_blow: i64,
    t_bounce: i64,
    pub(crate) ref_price: f64,
}

fn side(s: &str) -> Result<i8> {
    Ok(tsv::parse::<i8>(s)?.signum())
}

/// The filled orders of the cell by (grid, coin, side, arrival).
pub(crate) fn orders(cell_of: u32, runs: &[PathBuf]) -> Result<HashMap<Key, Order>> {
    let mut out = HashMap::new();
    for run in runs {
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_order_ms",
                "ref_price",
                "gone",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, grid, coin, sd, t_blow, t_bounce, t_order, ref_price, gone] =
                tsv::fields(&line, &at)?;
            if gone != "filled" || tsv::parse::<u32>(cell)? != cell_of {
                continue;
            }
            out.insert(
                (
                    tsv::parse(grid)?,
                    coin.to_string(),
                    side(sd)?,
                    tsv::parse(t_order)?,
                ),
                Order {
                    t_blow: tsv::parse(t_blow)?,
                    t_bounce: tsv::parse(t_bounce)?,
                    ref_price: tsv::parse(ref_price)?,
                },
            );
        }
    }
    Ok(out)
}

/// (delay, wait) of a lot, ms: the first 5 % print to the bounce that sent the filled order; the order's arrival
/// (`t_order`) to the fill (`t_in`).
pub(super) fn times(order: &Order, t_order: i64, t_in: i64) -> (i64, i64) {
    (order.t_bounce - order.t_blow, t_in - t_order)
}

/// A column pair of a run's file by (grid, coin, side, fill), the cell's rows.
fn by_fill<const N: usize>(
    cell_of: u32,
    runs: &[PathBuf],
    file: &str,
    want: [&str; N],
) -> Result<HashMap<Key, [f64; N]>> {
    let mut out = HashMap::new();
    for run in runs {
        let (head, lines) = tsv::open(&run.join(file))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms"])?;
        let values = tsv::places(&head, want)?;
        for line in lines {
            let line = line?;
            let [cell, grid, coin, sd, t_in] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != cell_of {
                continue;
            }
            let mut v = [0.0; N];
            for (slot, text) in v.iter_mut().zip(tsv::fields(&line, &values)?) {
                *slot = tsv::parse(text)?;
            }
            out.entry((
                tsv::parse(grid)?,
                coin.to_string(),
                side(sd)?,
                tsv::parse(t_in)?,
            ))
            .or_insert(v);
        }
    }
    Ok(out)
}

pub(crate) fn ticks(dir: &Path) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for month in std::fs::read_dir(dir.join("ctx-db"))? {
        let path = month?.path().join("ticks.tsv");
        if !path.exists() {
            continue;
        }
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            if let (Some(coin), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                out.insert((coin.to_string(), tsv::parse(day)?), tsv::parse(step)?);
            }
        }
    }
    Ok(out)
}

/// What the tape says of one lot: (ms from half of the blow, a repeated blow, past the stop within 1 s, within 10 s).
pub type Marks = (i64, bool, bool, bool);

/// `t` ms and `p` e8 cover 700 s before the blow to 10 s after the fill; `sd` is our side.
pub fn marks(
    t: &[i64],
    p: &[i64],
    sd: i8,
    t_blow: i64,
    t_in: i64,
    ref_price: f64,
    stop: f64,
) -> Marks {
    let price = |x: i64| f64_from_i64(x) / 1e8;
    let sd = f64::from(sd);
    // our side is against the blow: the blow moved the price -sd
    let moved = |x: i64| -sd * (price(x) / ref_price - 1.0);
    let end = t.partition_point(|&x| x <= t_blow);
    let under = t
        .iter()
        .zip(p)
        .take(end)
        .rposition(|(_, &x)| moved(x) < HALF);
    let half = under
        .and_then(|i| t.get(i + 1))
        .copied()
        .unwrap_or(t_blow)
        .min(t_blow);
    let past = |within: i64| {
        t.iter()
            .zip(p)
            .skip(t.partition_point(|&x| x <= t_in))
            .take_while(|(&at, _)| at <= t_in + within)
            .any(|(_, &x)| sd * (price(x) - stop) <= 0.0)
    };
    (
        t_blow - half,
        repeated(t, p, t_blow),
        past(1_000),
        past(10_000),
    )
}

/// The tape's marks of every lot, a coin after a coin.
fn tape_marks(
    lots: &[Lot],
    of: &[(i64, f64)],
    root: &Path,
    last: i64,
    threads: usize,
) -> Result<Vec<Marks>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    // forward in time: the tape drops the days behind the one it reads, so it holds a few of them, not the range
    for list in by.values_mut() {
        list.sort_by_key(|&i| of.get(i).map_or(0, |o| o.0));
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(root, coin, last);
                        for &i in list {
                            let (Some(l), Some(&(t_blow, ref_price))) = (lots.get(i), of.get(i))
                            else {
                                continue;
                            };
                            let from = t_blow - 700_000;
                            let s = tape.slice(from, l.t_in + 10_001, from);
                            got.push((
                                i,
                                marks(&s.t, &s.pe8, l.sd, t_blow, l.t_in, ref_price, l.stop_px),
                            ));
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![(0, false, false, false); lots.len()];
    for (i, m) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = m;
        }
    }
    Ok(out)
}

/// The stick of every lot: a coin and side, fills at most 60 s apart.
pub fn sticks(lots: &[(&str, i8, i64)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..lots.len()).collect();
    order.sort_by_key(|&i| lots.get(i).copied());
    let mut out = vec![0; lots.len()];
    let (mut stick, mut before): (usize, Option<(&str, i8, i64)>) = (0, None);
    for i in order {
        let Some(&(coin, sd, t)) = lots.get(i) else {
            continue;
        };
        if before.is_some_and(|(c, s, at)| c != coin || s != sd || t - at > 60_000) {
            stick += 1;
        }
        before = Some((coin, sd, t));
        if let Some(x) = out.get_mut(i) {
            *x = stick;
        }
    }
    out
}

/// The four grids' run directories of one clock under `dir`.
pub fn runs_of(dir: &Path) -> Vec<PathBuf> {
    GRIDS.iter().map(|g| dir.join(format!("sn/p{g}"))).collect()
}

pub fn read(a: &Args, src: &Source<'_>) -> Result<Cases> {
    let (first, last) = (day_of(a.from), day_of(a.to));
    let runs = &src.runs;
    let pool = match (&a.charge_walk, a.charge_cell) {
        (Some(walk), Some(cell)) => Some(Pool {
            runs: a.charge_run.clone(),
            walk: walk.clone(),
            cell,
        }),
        _ => None,
    };
    let days = a.dir.join("list/days.tsv");
    // a run without the base cell (the 1 s life's own) is charged from the pooled walked lots alone, as the risk row does
    let cells = runs.first().context("no run directory")?.join("cells.tsv");
    let based = std::fs::read_to_string(&cells)
        .with_context(|| cells.display().to_string())?
        .lines()
        .any(|l| l.split('\t').next().and_then(|c| c.parse::<u32>().ok()) == Some(CHARGE));
    let mut all = if based || pool.is_none() {
        load_on_base(runs, &src.walk, &days, CHARGE, pool.as_ref())?
    } else {
        load_charged(runs, &src.walk, &days, pool.as_ref())?
    };
    all.retain(|l| {
        let d = l.t_in.div_euclid(DAY_MS);
        l.cell == src.cell && l.coin != DROPPED && d >= first && d <= last
    });
    ensure!(!all.is_empty(), "no lot of cell {} on the days", src.cell);
    let orders = orders(src.cell, runs)?;
    let stops = by_fill(src.cell, runs, "rr-lots.tsv", ["r_pct"])?;
    let exits = by_fill(src.cell, runs, "fills.tsv", ["how", "mfe_bps", "mae_bps"])?;
    let steps = ticks(&a.dir)?;

    let mut lots = Vec::with_capacity(all.len());
    let mut meta = Vec::with_capacity(all.len());
    let mut of = Vec::with_capacity(all.len());
    let mut no_step = 0;
    for l in &all {
        let key = (l.phase, l.coin.clone(), l.sd, l.t_in);
        let what = || format!("{} at {}", l.coin, l.t_in);
        let order = orders
            .get(&(l.phase, l.coin.clone(), l.sd, l.t_order))
            .with_context(|| format!("a lot without its order: {}", what()))?;
        let [r] = *stops
            .get(&key)
            .with_context(|| format!("no stop: {}", what()))?;
        let [how, mfe, mae] = *exits
            .get(&key)
            .with_context(|| format!("no exit: {}", what()))?;
        let day = order.t_blow.div_euclid(DAY_MS);
        let step = steps.get(&(l.coin.clone(), day)).copied();
        // the new-days reader's fine step: the blow's own day of the tick file, none = not fine
        let fine = step.is_some_and(|s| s / l.p_in < FINE);
        let step = step.or_else(|| steps.get(&(l.coin.clone(), day - 1)).copied());
        no_step += usize::from(step.is_none());
        lots.push(Lot {
            grid: l.phase,
            coin: l.coin.clone(),
            sd: l.sd,
            t_in: l.t_in,
            t_out: l.t_out,
            t_arrive: l.t_order,
            flight: src.flight,
            p_in: l.p_in,
            p_out: f64::NAN,
            how: String::new(),
            stop_px: l.p_in * (1.0 - f64::from(l.sd) * r / 100.0),
            size: l.size,
            net: l.own_bps * 1e-4,
            extreme: l.extreme,
            step: step.unwrap_or(l.p_in * 1e-6),
            fine,
            behind: None,
            book: false,
            quals: Vec::new(),
            lim: f64::NAN,
            path: Vec::new(),
            mfe_r: 0.0,
            mae_r: 0.0,
        });
        let (delay, wait) = times(order, l.t_order, l.t_in);
        meta.push(Meta {
            delay,
            wait,
            t_blow: order.t_blow,
            blow_pct: l.blow_pct,
            vol: l.vol,
            how: u8::try_from(crate::fastturn::money::whole(how)).unwrap_or(0),
            mfe: mfe / 100.0,
            mae: mae / 100.0,
            tape: l.size * l.model_bps * 1e-4,
            worst: l.worst_bps * 1e-4,
            pre: 0,
            repeated: false,
            past1: false,
            past10: false,
            broken: l.coin == BROKEN.0 && l.sd < 0 && (l.t_in - BROKEN.1).abs() < 1_500,
            stick: 0,
        });
        of.push((order.t_blow, order.ref_price));
    }
    let tape = tape_marks(&lots, &of, &a.tape, last + 1, a.threads)?;
    let ids: Vec<(&str, i8, i64)> = lots
        .iter()
        .map(|l| (l.coin.as_str(), l.sd, l.t_in))
        .collect();
    for ((m, t), stick) in meta.iter_mut().zip(tape).zip(sticks(&ids)) {
        (m.pre, m.repeated, m.past1, m.past10) = t;
        m.stick = stick;
    }
    let (mut hours, mut fetched, mut absent) = (0, 0, 0);
    if let Some(store) = src.books {
        walk::prints(&mut lots, &a.tape, last + 1, a.threads)?;
        (hours, fetched, absent) = books::mark(&mut lots, store, a.threads, true)?;
    }
    let place = places(&lots);
    let mut said = String::new();
    let _ = writeln!(
        said,
        "days\t{} .. {}\tlots {}\tbroken_out {}\tno_step {no_step}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}\tno_book {}",
        a.from,
        a.to,
        lots.len(),
        meta.iter().filter(|m| m.broken).count(),
        if src.books.is_some() {
            lots.iter().filter(|l| !l.book).count()
        } else {
            0
        },
    );
    Ok(Cases {
        lots,
        meta,
        place,
        first,
        days: usize::try_from(last - first + 1)?,
        said,
    })
}
