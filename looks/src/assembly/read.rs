//! The lots of every cell of a range and what the tape and the walk say of each: the saw's turns and take levels, the limit at the
//! stop; beside them the sends the exchange refused (the engine sends again 4 ms after it learns of one, so no lot is dropped here).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};

use super::{cells_at, Args, Span, CELLS, TOUCH};
use crate::fastturn::load::{self, Meta, Source};
use crate::fastturn::saw::turns::{edge, level, quals, sawed, turns_at, Prints, MAIN};
use crate::longline::{self, still, Study};
use crate::riskset::lots::Lot;
use crate::riskset::money::GRIDS;
use crate::riskset::walk;

/// The limit at the stop waits this long before the market order, ms.
const WAIT: i64 = 100;
const MAKER: f64 = crate::exit_ahead::orders::MAKER;
const TAKER: f64 = crate::exit_ahead::orders::TAKER;
/// The share of the price a short lot's part waits at (row AM).
const SPLIT_SHORT: f64 = 0.025;

/// A limit on the price step, never nearer than asked.
fn on_step(price: f64, step: f64, sd: i8) -> f64 {
    let steps = price / step;
    let whole = if sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * step
}

/// The limit at the stop as `--forward` varies it: (price's place from the stop, a share: positive = better for us; wait, ms).
pub const STOPS: [(f64, i64); 9] = [
    (0.0, 20),
    (0.0, 100),
    (0.0, 500),
    (0.0025, 100),
    (0.005, 100),
    (0.01, 100),
    (-0.0025, 100),
    (-0.005, 100),
    (-0.01, 100),
];
/// The resting stop's two sales, ms after the trigger: the print of the crossing, the next.
pub const RESTING: [i64; 2] = [0, 1];

/// A place a part may leave early (`--forward`): a share of the price, halves of R, a part of the stick's largest 1 s move.
#[derive(Clone, Copy)]
pub enum Place {
    Pct(f64),
    R(u32),
    Stick(u32),
}

pub const PLACES: [(&str, Place); 11] = [
    ("1.5%", Place::Pct(0.015)),
    ("2%", Place::Pct(0.02)),
    ("2.5%", Place::Pct(0.025)),
    ("3%", Place::Pct(0.03)),
    ("1R", Place::R(2)),
    ("1.5R", Place::R(3)),
    ("2R", Place::R(4)),
    ("3R", Place::R(6)),
    ("stick/1", Place::Stick(1)),
    ("stick/2", Place::Stick(2)),
    ("stick/3", Place::Stick(3)),
];

/// A take's price and the prints that may fill it, standing from the fill + 2 flights.
pub struct Take {
    pub price: f64,
    pub quals: Vec<(i64, f64)>,
}

/// The limit at the stop as the page's counter reads it, whose order's size and share of each print are its own.
pub struct Rested {
    /// the market order sent after the wait: the walk's sale, its time and net
    pub t: i64,
    pub net: f64,
    /// the prints of the wait
    pub may: Vec<(i64, f64)>,
    /// at the engine's size the exit took at its arrival
    pub at_once: bool,
    /// the walk had that sale; else `net` is the worse of the stored exit and its print
    pub walked: bool,
}

#[derive(Default)]
pub struct Read {
    /// H-636, `--delay-tail`: the lot's exit at other delays, under a silent robot and under a far stop
    pub tail: Option<Box<tail::Tail>>,
    pub sawed: bool,
    /// at the saw's edge, and half way to it
    pub takes: [Option<Take>; 2],
    /// the part split by side: a long at 1.5 of its stop's distance, a short at 2.5 %
    pub split: Option<Take>,
    /// the exit's time and net under the limit at the stop, where it differs from the stored one
    pub stop: Option<(i64, f64)>,
    /// the prints that may fill the limit at the stop, where it was sent: every print of the wait
    pub limit: Option<Vec<(i64, f64)>>,
    /// the limit for the page: of every stopped lot it was or could have been sent for
    pub rested: Option<Rested>,
    pub stopped: bool,
    /// the limit filled whole
    pub filled: bool,
    /// the exit's print was at the stop or better and the price the lot is charged was not: the limit rests
    pub book_worse: bool,
    /// the walk had no later sale
    pub unwalked: bool,
    /// `--forward`: the exit under each of `STOPS`, then each of `RESTING`; `None` = the stored one
    pub stops: Vec<Option<(i64, f64)>>,
    /// `--forward`: the take at each of `PLACES`
    pub places: Vec<Option<Take>>,
    /// a stopped lot with no print at or past its stop: it keeps the stored exit
    pub no_crossing: bool,
    /// H-643, `--stick-waits`: a stopped lot under each wait of the limit at the stop
    pub wait: Option<Box<waits::Waits>>,
    /// H-622: a stopped lot under the limit at the stop, and where the price already stood
    pub gone: Option<Gone>,
    /// the stops (bit = its place in `STOPS`) whose limit left a rest to the market's later sale
    pub rest: u32,
    /// `--clean`: the stored sale, or that later one, went into an empty book
    pub empty_stored: Option<Empty>,
    pub empty_rest: Option<Empty>,
    /// `--clean`: a lot with no exit, its net sold at the last print
    pub open: Option<f64>,
    /// `--clean`: the walk's state of the stored exit is `no_book`; `frozen`
    pub exit_no_book: bool,
    pub exit_frozen: bool,
    /// `--clean`: no print at or before the exit
    pub no_print: bool,
}

/// A sale into an empty book (`clean-2025/prereg.md`, «Empty book»): the price is real, ours is not known.
#[derive(Clone, Copy)]
pub struct Empty {
    pub at: i64,
    /// the price the lot is charged, and the exit's print it is held against
    pub price: f64,
    pub print: f64,
    /// the lot's net share at that print
    pub at_print: f64,
    /// the charged price is worse for us than the print: the lot's whole size is lost
    pub against: bool,
}

/// The stops of `clean-2025`'s sets: the limit at the stop, 0.25 % and 1 % better, 100 ms.
const FROZEN: u32 = 1 << 1 | 1 << 3 | 1 << 5;

/// A sale charged at more than twice, or less than half, the exit's print.
fn empty_book(l: &Lot, at: i64, net: f64, print: f64) -> Option<Empty> {
    let sd = f64::from(l.sd);
    let price = l.p_in * (1.0 + sd * (net + MAKER + TAKER));
    (price > 2.0 * print || price < 0.5 * print).then(|| Empty {
        at,
        price,
        print,
        at_print: sd * (print / l.p_in - 1.0) - MAKER - TAKER,
        against: sd * (price - print) < 0.0,
    })
}

impl Read {
    /// The empty book of the sale that `stop`, a place in `STOPS`, takes; a filled limit is none.
    pub fn empty(&self, stop: Option<usize>) -> Option<Empty> {
        match stop.filter(|&k| self.stops.get(k).is_some_and(Option::is_some)) {
            None => self.empty_stored,
            Some(k) if self.rest >> k & 1 == 1 => self.empty_rest,
            Some(_) => None,
        }
    }
}

fn last_print(x: &Prints, at: i64) -> Option<f64> {
    x.t.partition_point(|&t| t <= at)
        .checked_sub(1)
        .and_then(|k| x.p.get(k))
        .copied()
}

/// The engine's way out of a lot the tape ended on.
const OPEN: u8 = 3;

/// `--clean`: the lot with no exit, and the sales the sets may make of it against the tape.
fn faults(x: &Prints, l: &Lot, how: u8, flight: i64, w: Option<&Walked>, out: &mut Read) {
    let sd = f64::from(l.sd);
    let last = last_print(x, l.t_out);
    out.no_print = last.is_none();
    if how == OPEN {
        // sold at its contract's last print, the taker's fee
        out.open = last.map(|p| sd * (p / l.p_in - 1.0) - MAKER - TAKER * p / l.p_in);
        return;
    }
    out.exit_no_book = w.is_some_and(|w| w.status == "no_book");
    out.exit_frozen = w.is_some_and(|w| w.status == "frozen");
    // the exit's own print; a lot the walk has no row of: the last print at its exit
    if let Some(print) = w.map(|w| w.p_out).or(last) {
        out.empty_stored = empty_book(l, l.t_out, l.net, print);
    }
    if out.rest & FROZEN == 0 {
        return;
    }
    let Some(w) = w else {
        return;
    };
    let later = w.sales.get(&(WAIT + 2 * flight));
    if let (Some(&(at, net)), Some(&(_, base))) = (later, w.sales.get(&flight)) {
        // the last print of an earlier ms: that ms' own prints are what the empty book gave
        out.empty_rest =
            last_print(x, at - 1).and_then(|print| empty_book(l, at, l.net + net - base, print));
    }
}

/// H-622: the order of the four readings in [`Gone::past`].
pub const GONE: [&str; 4] = [
    "print, send",
    "print, arrival",
    "book, send",
    "book, arrival",
];

/// How far beyond its stop the price stood, shares of the stop's distance: the last print and the book's price for our size (read
/// back from the market sale's own net, the two fees added), each when the stop order is sent and when it arrives. A market order sent at the send is the stored exit; one sent at the arrival
/// sells one flight later, `late` = (ms, net share).
#[derive(Clone, Copy)]
pub struct Gone {
    pub past: [f64; 4],
    pub late: (i64, f64),
}

/// [`Gone`] of a lot whose stop order is sent at `trigger`.
fn gone(x: &Prints, l: &Lot, flight: i64, trigger: i64, w: &Walked) -> Option<Gone> {
    let sd = f64::from(l.sd);
    let dist = (l.p_in - l.stop_px).abs();
    let base = w.sales.get(&flight)?.1;
    let &(t_late, net_late) = w.sales.get(&(2 * flight))?;
    let &(_, net_send) = w.sales.get(&0)?;
    let past = |p: f64| sd * (l.stop_px - p) / dist;
    // the price of a market sale of the walk, from its net: the walk's own book at that moment
    let sold = |net: f64| l.p_in * (1.0 + sd * (net + MAKER + TAKER));
    let print = |at: i64| {
        x.t.partition_point(|&t| t <= at)
            .checked_sub(1)
            .and_then(|k| x.p.get(k))
            .map_or(f64::NEG_INFINITY, |&p| past(p))
    };
    Some(Gone {
        past: [
            print(trigger),
            print(trigger + flight),
            past(sold(net_send)),
            past(sold(base)),
        ],
        late: (t_late, l.net + net_late - base),
    })
}

/// One cell at one flight.
pub struct Cell {
    pub id: u32,
    pub flight: i64,
    pub near: bool,
    pub touch: bool,
    pub study: Study,
    pub reads: Vec<Read>,
    /// H-620: what the exits of a lot need; empty without `--exits`
    pub extras: Vec<super::extras::Extra>,
    /// sends the exchange refused and the orders that had one, a grid
    pub refused: (f64, f64),
}

pub struct Range {
    pub name: String,
    pub cells: Vec<Cell>,
    pub gate: [f64; 3],
    /// the first day of the range
    pub first: i64,
    /// the pass's directory: its book store
    pub work: std::path::PathBuf,
    /// the last day of the range
    pub last: i64,
}

impl Range {
    pub fn cell(&self, flight: i64, near: bool, touch: bool) -> Option<&Cell> {
        self.cells
            .iter()
            .find(|c| c.flight == flight && c.near == near && c.touch == touch)
    }
}

#[derive(Default, Clone)]
struct Walked {
    p_out: f64,
    /// ms after the trigger -> (ms, net share)
    sales: BTreeMap<i64, (i64, f64)>,
    /// the walk's state of the row's own exit; read for `--clean` alone
    status: String,
}

type Key = (u32, u32, String, i8, i64);

/// The walk's sales a reading asks, ms after the trigger. Each flight's two (at the send and `WAIT` + 2 flights on) always: a
/// walk without them would leave the stored exit in the limit's place. `modes` = the stops of the forward table are read, and its
/// table of every variant is written (all of them must be held). The rest where the walk holds them.
fn asked_sales(flights: &[i64], modes: (bool, bool), held: impl Fn(i64) -> bool) -> Vec<i64> {
    let (forward, levers) = modes;
    let table: &[i64] = if forward {
        &[0, 1, 4, 8, 16, 28, 36, 108, 116, 508, 516]
    } else {
        &[0]
    };
    flights
        .iter()
        .flat_map(|&f| [f, WAIT + 2 * f])
        .chain(table.iter().copied().filter(|&n| levers || held(n)))
        .chain(flights.iter().map(|&f| 2 * f).filter(|&n| held(n)))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn walk_rows(
    path: &Path,
    flights: &[i64],
    modes: (bool, bool),
    every: bool,
    // H-636: a pass walked at fewer delays keeps the sales it has
    held_only: bool,
    // H-643: the waits asked beside the page's; the walk must hold each one's sale at every flight
    waits: &[i64],
) -> Result<HashMap<Key, Walked>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["cell", "phase", "coin", "sd", "t_in_ms", "how", "p_out"],
    )?;
    let mut asked = asked_sales(flights, modes, |n| {
        head.iter().any(|h| *h == format!("s{n}_t_ms"))
    });
    for &wait in waits.iter().filter(|&&w| w > 0) {
        asked.extend(flights.iter().map(|&f| wait + 2 * f));
    }
    asked.sort_unstable();
    asked.dedup();
    let names: Vec<(i64, [usize; 3])> = asked
        .iter()
        .filter(|&&n| !held_only || head.iter().any(|h| *h == format!("s{n}_t_ms")))
        .map(|&n| {
            let places = tsv::places(
                &head,
                [
                    format!("s{n}_t_ms").as_str(),
                    format!("s{n}_model_bps").as_str(),
                    format!("s{n}_real_bps").as_str(),
                ],
            )?;
            Ok((n, places))
        })
        .collect::<Result<_>>()?;
    let state = every.then(|| tsv::places(&head, ["status"])).transpose()?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let status = match &state {
            Some(at) => {
                let [x] = tsv::fields(&line, at)?;
                x.to_string()
            }
            None => String::new(),
        };
        let [cell, phase, coin, sd, t_in, how, p_out] = tsv::fields(&line, &at)?;
        // the stops' rows; `every` also the other exits', for their books
        if how != "4" && !every {
            continue;
        }
        let mut sales = BTreeMap::new();

        for (n, places) in &names {
            let [t, model, book] = tsv::fields(&line, places)?;
            let net = book.parse::<f64>().or_else(|_| model.parse::<f64>());
            if let (Ok(t), Ok(net)) = (t.parse::<i64>(), net) {
                sales.insert(*n, (t, net * 1e-4));
            }
        }
        out.insert(
            (
                tsv::parse(cell)?,
                tsv::parse(phase)?,
                coin.to_string(),
                tsv::parse::<i8>(sd)?.signum(),
                tsv::parse(t_in)?,
            ),
            Walked {
                p_out: tsv::parse(p_out)?,
                sales,
                status,
            },
        );
    }
    Ok(out)
}

/// H-643: the sales of `walk-wait.tsv` (the stopped sticks walked at the waits) beside the pass's own, lot by lot; a sale
/// both walks hold must be the same to the bit.
fn join_waits(
    walk: &mut HashMap<Key, Walked>,
    work: &Path,
    flights: &[i64],
    modes: (bool, bool),
    waits: &[i64],
) -> Result<()> {
    let path = work.join("walk-wait.tsv");
    let more = walk_rows(&path, flights, modes, false, false, waits)?;
    let (mut lots, mut held, mut differ) = (0_usize, 0_usize, 0_usize);
    for (key, w) in more {
        let own = walk
            .get_mut(&key)
            .with_context(|| format!("walk-wait.tsv: a lot walk.tsv has not, {key:?}"))?;
        lots += 1;
        for (n, sale) in w.sales {
            if let Some(had) = own.sales.insert(n, sale) {
                held += 1;
                differ += usize::from(had.0 != sale.0 || had.1.to_bits() != sale.1.to_bits());
            }
        }
    }
    println!("wait-walk\t{lots} stopped lots, {held} sales both walks hold, {differ} differ");
    ensure!(differ == 0, "walk-wait.tsv differs from walk.tsv");
    Ok(())
}

/// The refused sends of a cell's orders and the orders that had one, a grid (`blow-orders.tsv`, `rejected`).
fn refused(runs: &[PathBuf], cell: u32) -> Result<(f64, f64)> {
    let (mut sends, mut orders) = (0_u32, 0_u32);
    for run in runs {
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(&head, ["cell", "rejected"])?;
        for line in lines {
            let line = line?;
            let [c, n] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            let n: u32 = tsv::parse(n)?;
            sends += n;
            orders += u32::from(n > 0);
        }
    }
    let grids = f64::from(u32::try_from(runs.len().max(1))?);
    Ok((f64::from(sends) / grids, f64::from(orders) / grids))
}

/// What a limit at the stop gives: the exit's (ms, net), `None` = the stored one; the market's sale missing; the limit
/// filled whole; the prints that may fill it, where it was sent (every print of the wait).
#[derive(Clone, Default)]
struct LimitSale {
    stop: Option<(i64, f64)>,
    unwalked: bool,
    filled: bool,
    may: Option<Vec<(i64, f64)>>,
    /// the market order after the wait: (ms, net), and whether the walk had it
    after: Option<(i64, f64, bool)>,
}

/// The limit `off` from the stop, waiting `wait` ms, then the market order.
fn limit_sale(
    x: &Prints,
    l: &Lot,
    flight: i64,
    trigger: i64,
    w: &Walked,
    (off, wait): (f64, i64),
) -> LimitSale {
    let sd = f64::from(l.sd);
    let limit = l.stop_px * (1.0 + sd * off);
    // The order takes at its arrival only if both the exit's own print and the price the stored exit is charged (the book's) are at
    // the limit or better; else it rests. The charged price is read back from the lot's net: the walk's fees are flat.
    let charged = l.p_in * (1.0 + sd * (l.net + MAKER + TAKER));
    if sd * (w.p_out - limit) >= 0.0 && sd * (charged - limit) >= -limit * 1e-9 {
        return LimitSale::default();
    }
    resting_sale(x, l, flight, trigger, w, (off, wait))
}

/// `limit_sale` of a limit that did not take at its arrival.
fn resting_sale(
    x: &Prints,
    l: &Lot,
    flight: i64,
    trigger: i64,
    w: &Walked,
    (off, wait): (f64, i64),
) -> LimitSale {
    let sd = f64::from(l.sd);
    let limit = l.stop_px * (1.0 + sd * off);
    let from = trigger + flight;
    let until = from + wait;
    let (need, mut got, mut last) = (l.size / l.p_in, 0.0, from);
    // every print of the wait: a compounded order is past any fixed limit on the list
    let may = quals(x, l.sd, limit, l.step, from, until, f64::INFINITY);
    for &(t, coins) in &may {
        got += coins;
        last = t;
        if got >= need {
            break;
        }
    }
    let filled = (got / need).min(1.0);
    let at_limit = sd * (limit / l.p_in - 1.0) - MAKER - MAKER * limit / l.p_in;
    // the market order sent after the wait; the walk's sale then against its own at the stored moment
    let sold = match (w.sales.get(&(wait + 2 * flight)), w.sales.get(&flight)) {
        (Some(&(t, net)), Some(&(_, base))) => Some((t, l.net + net - base)),
        _ => None,
    };
    // without it, the worse of what is known of the exit, never the limit's own price
    let printed = sd * (w.p_out / l.p_in - 1.0) - MAKER - TAKER;
    let after = sold.map_or((until + flight, l.net.min(printed), false), |(t, net)| {
        (t, net, true)
    });
    let mut out = LimitSale {
        may: Some(may),
        after: Some(after),
        ..LimitSale::default()
    };
    if filled >= 1.0 {
        out.stop = Some((last, at_limit));
        out.filled = true;
        return out;
    }
    match sold {
        Some((t, market)) => out.stop = Some((t, filled * at_limit + (1.0 - filled) * market)),
        None => out.unwalked = true,
    }
    out
}

fn stop_limit(x: &Prints, l: &Lot, flight: i64, w: Option<&Walked>, forward: bool, out: &mut Read) {
    let sd = f64::from(l.sd);
    let after = x.t.partition_point(|&t| t < l.t_in);
    let Some(&crossed_at) = (after..x.t.len())
        .find(|&i| {
            x.p.get(i)
                .is_some_and(|&p| sd * (p - l.stop_px) <= l.stop_px * 1e-9)
        })
        .and_then(|i| x.t.get(i))
    else {
        out.no_crossing = true;
        return;
    };
    let trigger = crossed_at.max(l.t_in + flight);
    let Some(w) = w else {
        out.unwalked = true;
        return;
    };
    let sale = limit_sale(x, l, flight, trigger, w, (0.0, WAIT));
    let at_once = sale.may.is_none();
    let paged = if at_once {
        resting_sale(x, l, flight, trigger, w, (0.0, WAIT))
    } else {
        sale.clone()
    };
    out.rested = paged
        .after
        .zip(paged.may)
        .map(|((t, net, walked), may)| Rested {
            t,
            net,
            may,
            at_once,
            walked,
        });
    out.stop = sale.stop;
    out.unwalked = sale.unwalked;
    out.filled = sale.filled;
    out.limit = sale.may;
    out.book_worse = out.limit.is_some() && sd * (w.p_out - l.stop_px) >= 0.0;
    // where the limit was sent (it did not take at its arrival)
    if out.limit.is_some() {
        out.gone = gone(x, l, flight, trigger, w);
    }
    if !forward {
        return;
    }
    out.stops = STOPS
        .iter()
        .enumerate()
        .map(|(k, &v)| {
            let got = limit_sale(x, l, flight, trigger, w, v);
            out.unwalked |= got.unwalked;
            if got.stop.is_some() && !got.filled {
                out.rest |= 1 << k;
            }
            got.stop
        })
        .collect();
    // the resting stop: the walk's sale at the print against its own at the stored moment
    for k in RESTING {
        let sale = match (w.sales.get(&k), w.sales.get(&flight)) {
            (Some(&(t, net)), Some(&(_, base))) => Some((t, l.net + net - base)),
            _ => {
                out.unwalked = true;
                None
            }
        };
        out.stops.push(sale);
    }
}

fn read_lot(
    x: &Prints,
    l: &Lot,
    m: &Meta,
    flight: i64,
    w: Option<&Walked>,
    (forward, clean): (bool, bool),
    stick: Option<f64>,
) -> Read {
    let bounce = m.t_blow + m.delay;
    let turns = turns_at(x, l.sd, m.t_blow, bounce);
    let n = turns
        .get(MAIN.0)
        .and_then(|v| v.get(MAIN.1)?.get(MAIN.2))
        .copied()
        .unwrap_or(0);
    let back = edge(x, l.sd, m.t_blow, bounce);
    let mut out = Read {
        sawed: sawed(n),
        ..Read::default()
    };
    for (half, slot) in out.takes.iter_mut().enumerate() {
        *slot = back
            .and_then(|e| level(l.p_in, e, half == 1, l.sd, l.step))
            .map(|price| Take {
                price,
                quals: quals(
                    x,
                    l.sd,
                    price,
                    l.step,
                    l.t_in + 2 * flight,
                    l.t_out,
                    f64::INFINITY,
                ),
            });
    }
    let share = if l.sd > 0 {
        1.5 * l.stop_share()
    } else {
        SPLIT_SHORT
    };
    let price = on_step(l.p_in * (1.0 + f64::from(l.sd) * share), l.step, l.sd);
    out.split = Some(Take {
        price,
        quals: quals(
            x,
            l.sd,
            price,
            l.step,
            l.t_in + 2 * flight,
            l.t_out,
            f64::INFINITY,
        ),
    });
    if forward {
        out.places = PLACES
            .iter()
            .map(|&(_, place)| {
                let share = match place {
                    Place::Pct(s) => Some(s),
                    Place::R(halves) => Some(l.stop_share() * f64::from(halves) / 2.0),
                    Place::Stick(k) => stick.map(|pct| pct / 100.0 / f64::from(k)),
                }?;
                let price = on_step(l.p_in * (1.0 + f64::from(l.sd) * share), l.step, l.sd);
                Some(Take {
                    price,
                    quals: quals(
                        x,
                        l.sd,
                        price,
                        l.step,
                        l.t_in + 2 * flight,
                        l.t_out,
                        500.0 / l.p_in,
                    ),
                })
            })
            .collect();
    }
    if m.how == 4 {
        out.stopped = true;
        stop_limit(x, l, flight, w, forward, &mut out);
    }
    if clean {
        faults(x, l, m.how, flight, w, &mut out);
    }
    out
}

/// (grid, coin, side, the entry order's arrival) -> the stick's largest 1 s move, %
type Moves = HashMap<(u32, String, i8, i64), f64>;

fn moves(runs: &[PathBuf], cell: u32) -> Result<Moves> {
    let mut out = Moves::new();
    for run in runs {
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "coin", "sd", "t_order_ms", "max1s_pct"],
        )?;
        for line in lines {
            let line = line?;
            let [c, grid, coin, sd, t, pct] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            out.insert(
                (
                    tsv::parse(grid)?,
                    coin.to_string(),
                    tsv::parse::<i8>(sd)?.signum(),
                    tsv::parse(t)?,
                ),
                tsv::parse(pct)?,
            );
        }
    }
    Ok(out)
}

fn reads(
    study: &Study,
    cell: u32,
    flight: i64,
    walk: &HashMap<Key, Walked>,
    sticks: &Moves,
    a: &Args,
    last: i64,
) -> Result<Vec<Read>> {
    let c = &study.cases;
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let end = (last + 1) * DAY_MS;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, last);
                        let mut list = list.clone();
                        list.sort_by_key(|&i| c.meta.get(i).map_or(0, |m| m.t_blow));
                        for i in list {
                            let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                                continue;
                            };
                            let from = (m.t_blow - 1_000).min(l.t_arrive - 1_000);
                            let past = if a.delay_tail { tail::SPAN } else { 2_100 };
                            let to = (l.t_out + past).min(end);
                            let (s, usd, bm) = tape.slice_usd_bm(from, to, from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            let walked = walk.get(&(cell, l.grid, l.coin.clone(), l.sd, l.t_in));
                            let stick = sticks
                                .get(&(l.grid, l.coin.clone(), l.sd.signum(), l.t_arrive))
                                .copied();
                            let modes = (a.forward || a.clean, a.clean);
                            let mut read = read_lot(&x, l, m, flight, walked, modes, stick);
                            if m.how == 4 && !a.stick_waits.is_empty() {
                                read.wait = walked
                                    .and_then(|w| waits::read(&x, l, flight, w, &a.stick_waits))
                                    .map(Box::new);
                            }
                            if a.delay_tail {
                                read.tail =
                                    Some(Box::new(tail::read(&x, l, m, flight, walked, &read)));
                            }
                            got.push((i, read));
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
    let mut out: Vec<Read> = (0..c.lots.len()).map(|_| Read::default()).collect();
    for (i, r) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = r;
        }
    }
    Ok(out)
}

/// `own` = these `(flight, cell)` alone, read as the near limit's (`--variants`, `--second-cells`).
pub fn range(
    a: &Args,
    s: &Span,
    carry: Option<&Span>,
    own: Option<&[(i64, u32)]>,
) -> Result<Range> {
    let (first, last) = (load::day_of(s.from), load::day_of(s.to));
    let walk_path = s.work.join("walk.tsv");
    let store = s.work.join("store");
    let runs: Vec<_> = GRIDS
        .iter()
        .map(|g| s.work.join(format!("sn/p{g}")))
        .collect();
    let loader = crate::fastturn::Args {
        dir: s.dir.clone(),
        from: s.from,
        to: s.to,
        flight_dir: None,
        flight_gate: Vec::new(),
        store: store.clone(),
        tape: a.tape.clone(),
        charge_run: Vec::new(),
        charge_walk: None,
        charge_cell: None,
        gate: Vec::new(),
        threads: a.threads,
        draws: 0,
        out: a.out.clone(),
        push: false,
        borders: None,
        rule: false,
        saw: false,
        saw_seen: None,
        slip_gaps: None,
        slip: None,
        slip_borders: None,
        stood_fills: None,
        stood: None,
    };
    let floor = (first - 1).max(still::floor());
    let mut cells = Vec::new();
    let short = a.only.is_some()
        || a.exits
        || a.forward
        || a.clean
        || a.versions
        || a.after_fill
        || !a.site.is_empty()
        || !a.second_cells.is_empty()
        || own.is_some();
    let pairs: Vec<(i64, u32, u32)> = if a.size {
        vec![cells_at(a.size_flight)]
    } else if a.clean || a.widths {
        a.flights.iter().map(|&f| cells_at(f)).collect()
    } else {
        CELLS.to_vec()
    };
    let asked = pairs
        .iter()
        .filter(|c| !a.size || c.0 == a.size_flight)
        .filter(|c| {
            a.flights.contains(&c.0)
                || !a.versions
                    && !a.exits
                    && !a.forward
                    && !a.clean
                    && !a.after_fill
                    && a.second_cells.is_empty()
        })
        .take(match (!a.site.is_empty(), short) {
            (true, _) => 1,
            (false, true) => 2,
            (false, false) => CELLS.len(),
        })
        .map(|c| (c, false))
        .chain(TOUCH.iter().filter(|_| !short).map(|c| (c, true)));
    // the site's books at another road than the pass's read that road's two cells, nothing else
    let road = super::SITE_CELLS
        .iter()
        .find(|c| !a.size && !a.site.is_empty() && c.0 == a.site_flight && c.0 != 4);
    ensure!(
        a.site.is_empty() || a.size || a.site_flight == 4 || road.is_some(),
        "--site-flight: 4 or 6"
    );
    let asked: Vec<(i64, u32, bool, bool)> = match own {
        Some(cells) => cells.iter().map(|&(f, id)| (f, id, true, false)).collect(),
        None if road.is_some() => road
            .into_iter()
            .flat_map(|&(f, live, near)| [(f, live, false, false), (f, near, true, false)])
            .collect(),
        None => asked
            .flat_map(|(&(f, live, near), touch)| [(f, live, false, touch), (f, near, true, touch)])
            .collect(),
    };
    let flights: Vec<i64> = asked.iter().map(|x| x.0).collect();
    let forward = a.forward || a.clean;
    let modes = (forward, a.forward && !a.widths);
    let mut sold = flights.clone();
    if a.delay_tail {
        sold.extend(tail::FLIGHTS);
    }
    let mut walk = walk_rows(
        &walk_path,
        &sold,
        modes,
        a.clean || a.delay_tail,
        a.delay_tail,
        &[],
    )?;
    if !a.stick_waits.is_empty() {
        join_waits(&mut walk, &s.work, &sold, modes, &a.stick_waits)?;
    }
    for (flight, id, near, touch) in asked {
        let cases = load::read(
            &loader,
            &Source {
                runs: runs.clone(),
                walk: walk_path.clone(),
                cell: id,
                flight,
                books: Some(&store),
            },
        )
        .with_context(|| format!("cell {id}"))?;
        ensure!(!cases.lots.is_empty(), "cell {id}: no lot");
        print!("cell\t{id}\t{}", cases.said);
        let mut study = longline::study(
            cases,
            &longline::Ctx {
                dir: &s.dir,
                bars: &a.bars,
                tape: &a.tape,
                carry: carry.map(|c| (c.dir.as_path(), c.to)),
                from: s.from,
                threads: a.threads,
            },
            (floor, last),
        )?;
        // the hand-made list of broken lots is for the older readings: here the empty-book rule judges every lot alike
        if a.clean {
            for i in &mut study.info {
                i.broken = false;
            }
        }
        // the risk set's take: its price and the prints that may fill it
        walk::prints(&mut study.cases.lots, &a.tape, last + 1, a.threads)?;
        let sticks = if forward {
            moves(&runs, id)?
        } else {
            Moves::new()
        };
        let reads = reads(&study, id, flight, &walk, &sticks, a, last)?;
        // the paths are not read here and four cells of them do not fit beside each other
        // (nor by the sticks' stages, H-639's eight cells among them)
        if a.delay_tail || a.sticks.is_some() {
            for l in &mut study.cases.lots {
                l.path = Vec::new();
            }
        }
        let extras = if a.exits {
            super::extras::read(&study, &runs, id, a, last)?
        } else {
            Vec::new()
        };
        if forward {
            let n = reads
                .iter()
                .filter(|r| r.places.get(8).is_some_and(Option::is_none))
                .count();
            println!(
                "cell\t{id}\tlots without the stick's move {n} of {}",
                reads.len()
            );
            ensure!(
                n < reads.len(),
                "cell {id}: no lot joins its order's `max1s_pct`"
            );
            // the path is not read by the forward's rows and every set clones its lots
            for l in &mut study.cases.lots {
                l.path = Vec::new();
            }
        }
        cells.push(Cell {
            id,
            flight,
            near,
            touch,
            study,
            reads,
            extras,
            refused: refused(&runs, id)?,
        });
    }
    Ok(Range {
        name: format!("{}_{}", s.from, s.to),
        cells,
        gate: s.gate,
        first,
        work: s.work.clone(),
        last,
    })
}

pub mod tail;
#[cfg(test)]
mod tests;
pub mod waits;
