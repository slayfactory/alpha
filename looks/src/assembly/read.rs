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
/// The prints a waiting part is read up to, $: past any order of the fixed and the partly compounded countings. The fully
/// compounded one at 100 % of the market has larger orders, whose waiting fill is then understated.
const WANT: f64 = 20_000.0;

/// The $ of prints a lot's lists are read up to: all of them for the size plan's feeds, whose orders grow with the deposit and
/// whose share of each print goes down to 2 %.
fn want_usd() -> f64 {
    if super::site::deep() {
        f64::INFINITY
    } else {
        WANT
    }
}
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
    /// the prints that may fill the limit at the stop, where it was sent: read up to `WANT`
    pub limit: Option<Vec<(i64, f64)>>,
    pub stopped: bool,
    /// the limit filled whole
    pub filled: bool,
    /// the walk had no later sale
    pub unwalked: bool,
    /// a stopped lot with no print at or past its stop: it keeps the stored exit
    pub no_crossing: bool,
}

/// One cell at one flight.
pub struct Cell {
    pub id: u32,
    pub flight: i64,
    pub near: bool,
    pub touch: bool,
    pub study: Study,
    pub reads: Vec<Read>,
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
    let want = want_usd() / l.p_in;
    let from = trigger + flight;
    let until = from + WAIT;
    let (need, mut got, mut last) = (l.size / l.p_in, 0.0, from);
    let may = quals(x, l.sd, l.stop_px, l.step, from, until, want);
    out.limit = Some(may.clone());
    for (t, coins) in may {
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
                    want_usd() / l.p_in,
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
            want_usd() / l.p_in,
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

/// `own` = these cells alone, at `--flights`, read as the near limit's (the second orders, `--second-cells`).
pub fn range(a: &Args, s: &Span, carry: Option<&Span>, own: Option<&[u32]>) -> Result<Range> {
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
    let short = a.only.is_some() || a.versions || !a.site.is_empty() || !a.second_cells.is_empty();
    let asked = CELLS
        .iter()
        .filter(|c| !a.size || c.0 == a.size_flight)
        .filter(|c| !(a.versions || !a.second_cells.is_empty()) || a.flights.contains(&c.0))
        .take(match (!a.site.is_empty(), short) {
            (true, _) => 1,
            (false, true) => 2,
            (false, false) => CELLS.len(),
        })
        .map(|c| (c, false))
        .chain(TOUCH.iter().filter(|_| !short).map(|c| (c, true)));
    let asked: Vec<(i64, u32, bool, bool)> = match own {
        Some(ids) => a
            .flights
            .iter()
            .flat_map(|&f| ids.iter().map(move |&id| (f, id, true, false)))
            .collect(),
        None => asked
            .flat_map(|(&(f, live, near), touch)| [(f, live, false, touch), (f, near, true, touch)])
            .collect(),
    };
    for (flight, id, near, touch) in asked {
        {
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
            cells.push(Cell {
                id,
                flight,
                near,
                touch,
                study,
                reads,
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
