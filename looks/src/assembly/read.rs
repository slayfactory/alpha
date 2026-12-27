//! The lots of every cell of a range and what the tape and the walk say of each: the saw's turns and take levels, the limit at the
//! stop; beside them the sends the exchange refused (the engine sends again 4 ms after it learns of one, so no lot is dropped here).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};

use super::{Args, Span, CELLS, TOUCH};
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

/// A take's price and the prints that may fill it, standing from the fill + 2 flights.
pub struct Take {
    pub price: f64,
    pub quals: Vec<(i64, f64)>,
}

#[derive(Default)]
pub struct Read {
    pub sawed: bool,
    /// at the saw's edge, and half way to it
    pub takes: [Option<Take>; 2],
    /// the part split by side: a long at 1.5 of its stop's distance, a short at 2.5 %
    pub split: Option<Take>,
    /// the exit's time and net under the limit at the stop, where it differs from the stored one
    pub stop: Option<(i64, f64)>,
    pub stopped: bool,
    /// the limit filled whole
    pub filled: bool,
    /// the walk had no later sale
    pub unwalked: bool,
    /// a stopped lot with no print at or past its stop: it keeps the stored exit
    pub no_crossing: bool,
    /// H-622: a stopped lot under the limit at the stop, and where the price already stood
    pub gone: Option<Gone>,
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
    /// the pass's directory: its book store
    pub work: std::path::PathBuf,
}

impl Range {
    pub fn cell(&self, flight: i64, near: bool, touch: bool) -> Option<&Cell> {
        self.cells
            .iter()
            .find(|c| c.flight == flight && c.near == near && c.touch == touch)
    }
}

struct Walked {
    p_out: f64,
    /// ms after the trigger -> (ms, net share)
    sales: BTreeMap<i64, (i64, f64)>,
}

type Key = (u32, u32, String, i8, i64);

fn walk_rows(path: &Path) -> Result<HashMap<Key, Walked>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["cell", "phase", "coin", "sd", "t_in_ms", "how", "p_out"],
    )?;
    let asked: Vec<i64> = CELLS
        .iter()
        .flat_map(|&(f, ..)| [f, WAIT + 2 * f])
        // H-622's sale sent at the trigger itself, where the walk holds it
        .chain(head.iter().any(|h| h == "s0_t_ms").then_some(0))
        .collect();
    let names: Vec<(i64, [usize; 3])> = asked
        .iter()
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
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, t_in, how, p_out] = tsv::fields(&line, &at)?;
        if how != "4" {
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
            },
        );
    }
    Ok(out)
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

fn stop_limit(x: &Prints, l: &Lot, flight: i64, w: Option<&Walked>, out: &mut Read) {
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
    // the order takes at its arrival whatever stands at its price or better, as the stored exit does
    if sd * (w.p_out - l.stop_px) >= 0.0 {
        return;
    }
    out.gone = gone(x, l, flight, trigger, w);
    let want = l.size.max(500.0) / l.p_in;
    let from = trigger + flight;
    let until = from + WAIT;
    let (need, mut got, mut last) = (l.size / l.p_in, 0.0, from);
    for (t, coins) in quals(x, l.sd, l.stop_px, l.step, from, until, want) {
        got += coins;
        last = t;
        if got >= need {
            break;
        }
    }
    let filled = (got / need).min(1.0);
    let at_limit = sd * (l.stop_px / l.p_in - 1.0) - MAKER - MAKER * l.stop_px / l.p_in;
    if filled >= 1.0 {
        out.stop = Some((last, at_limit));
        out.filled = true;
        return;
    }
    // the rest by the market order, sent after the wait; the walk's sale then against its own at the stored moment
    match (w.sales.get(&(WAIT + 2 * flight)), w.sales.get(&flight)) {
        (Some(&(t, net)), Some(&(_, base))) => {
            let market = l.net + net - base;
            out.stop = Some((t, filled * at_limit + (1.0 - filled) * market));
        }
        _ => out.unwalked = true,
    }
}

fn read_lot(x: &Prints, l: &Lot, m: &Meta, flight: i64, w: Option<&Walked>) -> Read {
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
                    500.0 / l.p_in,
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
            500.0 / l.p_in,
        ),
    });
    if m.how == 4 {
        out.stopped = true;
        stop_limit(x, l, flight, w, &mut out);
    }
    out
}

fn reads(
    study: &Study,
    cell: u32,
    flight: i64,
    walk: &HashMap<Key, Walked>,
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
                            let to = (l.t_out + 2_100).min(end);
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
                            got.push((i, read_lot(&x, l, m, flight, walked)));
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

pub fn range(a: &Args, s: &Span, carry: Option<&Span>) -> Result<Range> {
    let (first, last) = (load::day_of(s.from), load::day_of(s.to));
    let walk_path = s.work.join("walk.tsv");
    let walk = walk_rows(&walk_path)?;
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
    let short = a.only.is_some() || a.exits || a.versions;
    let asked = CELLS
        .iter()
        .filter(|c| !(a.versions || a.exits) || a.flights.contains(&c.0))
        .take(if short { 2 } else { CELLS.len() })
        .map(|c| (c, false))
        .chain(TOUCH.iter().filter(|_| !short).map(|c| (c, true)));
    for (&(flight, live, near), touch) in asked {
        for (id, near) in [(live, false), (near, true)] {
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
            // the risk set's take: its price and the prints that may fill it
            walk::prints(&mut study.cases.lots, &a.tape, last + 1, a.threads)?;
            let reads = reads(&study, id, flight, &walk, a, last)?;
            let extras = if a.exits {
                super::extras::read(&study, &runs, id, a, last)?
            } else {
                Vec::new()
            };
            cells.push(Cell {
                flight,
                near,
                touch,
                study,
                reads,
                extras,
                refused: refused(&runs, id)?,
            });
        }
    }
    Ok(Range {
        name: format!("{}_{}", s.from, s.to),
        cells,
        gate: s.gate,
        work: s.work.clone(),
    })
}

#[cfg(test)]
mod tests;
