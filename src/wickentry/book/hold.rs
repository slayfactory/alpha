//! `book hold` (TK-1125, H-528 = PS-1531): the tables of the hold of the order. Cell 3000 + ms (`hd=<ms>`) beside 1504 (hold 0), each on
//! its own one 500 $ deposit a grid, through the walk of its own lots; fine step and every contract.
//!
//! Owner: «попробуй повводить различные задержки от сигнала до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у
//! всех. поделай выводы сообщи результат»

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

use super::delay::{read_lots, read_orders, Order};
use super::short::over_tape;
use super::{
    blocks_of, drawdown_of, float, grant, in_set, load_based, matched, mean, minus, msd, num,
    quantile, read_days, resample, step_before, Days, Lot, Set, Table, DAYS, DEPOSIT, GRIDS,
    LAST_DAY, R_USD,
};
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

#[path = "hold_dd.rs"]
mod dd;
#[path = "hold_news.rs"]
mod news;
#[path = "hold_quick.rs"]
mod quick;
#[path = "hold_step.rs"]
mod step;

const BASE: u32 = 1504;
/// A mixed book's id is the cell's and this: the longs of `BASE` with the shorts of the cell, on one deposit (H-530).
const MIX: u32 = 100_000;
/// A stop within this many ms of the fill is counted apart (amendment 3).
const FAST_STOP_MS: i64 = 1000;
/// ms the order flies, live: the arrival is the send and this.
const FLIGHT: i64 = 4;
/// The delay cell the gate of hold 16 stands beside: the entry alone at 20 ms.
const ENTRY_20: u32 = 1920;
/// (kind, d ms, cell). `hold`: the strategy's pause (`hd`). `network`: the print is seen late, `bf` = `ml` = d (amendment 1; 4 ms is the
/// live cell, 8 - 40 ms the cells of PS-1518); `entry_alone` / `exit_alone`: one of the two legs late. A cell the run lacks is left out.
const CELLS: [(&str, i64, u32); 21] = [
    ("hold", 0, BASE),
    ("hold", 16, 3016),
    ("hold", 50, 3050),
    ("hold", 100, 3100),
    ("hold", 250, 3250),
    ("hold", 500, 3500),
    ("hold", 1000, 4000),
    ("hold", 2000, 5000),
    ("hold", 5000, 8000),
    ("network", 4, BASE),
    ("network", 8, 1808),
    ("network", 12, 1812),
    ("network", 20, 1820),
    ("network", 40, ROW_40),
    ("network", 60, 9060),
    ("network", 100, 9100),
    ("network", 200, 9200),
    ("network", 300, 9300),
    ("network", 500, 9500),
    ("entry_alone", 100, 9601),
    ("exit_alone", 100, 9602),
];
/// The network's 40 ms row, the one the longer delays are set against.
const ROW_40: u32 = 1840;
/// Row 4: the order is taken back when it was not hit within this of its arrival, ms.
const TAKEN_BACK: [i64; 5] = [20, 50, 100, 250, 1000];
/// (name, over, up to), ms
const CLASSES: [(&str, i64, i64); 11] = [
    ("<=5", i64::MIN, 5),
    ("6-8", 5, 8),
    ("9-20", 8, 20),
    ("21-50", 20, 50),
    ("51-100", 50, 100),
    ("101-250", 100, 250),
    ("251-500", 250, 500),
    ("0.5-1s", 500, 1000),
    ("1-2s", 1000, 2000),
    ("2-5s", 2000, 5000),
    (">5s", 5000, i64::MAX),
];
const COARSE: [(&str, i64, i64); 3] = [
    ("<=20", i64::MIN, 20),
    ("21-1000", 20, 1000),
    (">1000", 1000, i64::MAX),
];
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];
const SETS: [(&str, Set); 2] = [("fine", Set::Fine), ("all", Set::All)];

/// `cell:against`.
pub fn parse_pairs(v: &[String]) -> Result<Vec<(u32, u32)>> {
    v.iter()
        .map(|x| {
            let (a, b) = x
                .split_once(':')
                .with_context(|| format!("--pair {x}: cell:against"))?;
            Ok((a.parse()?, b.parse()?))
        })
        .collect()
}

/// `kind:d_ms:cell`.
pub fn parse_cells(v: &[String]) -> Result<Vec<(String, i64, u32)>> {
    v.iter()
        .map(|x| {
            let mut f = x.split(':');
            let (kind, d, cell) = (f.next(), f.next(), f.next());
            let cell = cell.with_context(|| format!("--cell {x}: kind:d_ms:cell"))?;
            Ok((
                kind.unwrap_or_default().to_string(),
                d.unwrap_or_default().parse()?,
                cell.parse()?,
            ))
        })
        .collect()
}

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    /// `cell:against`: the tables of `hold_news.rs`
    pub pairs: Vec<(u32, u32)>,
    /// `main:five`: the tables of `hold_quick.rs`
    pub quick: Vec<(u32, u32)>,
    pub days: PathBuf,
    /// the run directories of the delay curve (PS-1518), for the gate of hold 16
    pub gate_runs: Vec<PathBuf>,
    pub tape: PathBuf,
    /// (kind, d ms, cell) read in place of `CELLS`; empty = `CELLS`
    pub cells: Vec<(String, i64, u32)>,
    /// a `mix-` row beside every cell: see `MIX`
    pub mix: bool,
    /// a `step-` row beside every cell, the coarse set, `hold-refused.tsv` and `hold-attack.tsv` (`hold_step.rs`)
    pub by_step: bool,
    /// `hold-granted.tsv`: the lots that found room on the deposit, one row a lot, of every cell and both sets (TK-1125 H-582)
    pub granted: bool,
    /// the books laid beside the live rule in the drawdown tables (`hold_dd.rs`), by cell id
    pub dd: Vec<u32>,
    pub threads: usize,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
}

fn cell_of(hold: i64) -> u32 {
    CELLS
        .iter()
        .find(|c| c.0 == "hold" && c.1 == hold)
        .map_or(BASE, |c| c.2)
}

fn on_side(l: &Lot, side: i8) -> bool {
    side == 0 || l.sd.signum() == side
}

/// A lot with what its order says: the signal (the send less the hold), and was it stopped.
struct Timed<'a> {
    lot: &'a Lot,
    /// ms from the signal to the fill, from the arrival to the fill, from the blow to the arrival
    signal_to_fill: i64,
    after_arrival: i64,
    blow_to_arrival: i64,
    stopped: bool,
}

type LotKey<'a> = (u32, &'a str, i8, i64);

fn timed<'a>(
    lots: &[&'a Lot],
    hold: i64,
    orders: &HashMap<LotKey<'_>, &Order>,
    stopped: &BTreeSet<(u32, String, i8, i64)>,
) -> Result<Vec<Timed<'a>>> {
    lots.iter()
        .map(|&l| {
            let o = orders
                .get(&(l.phase, l.coin.as_str(), l.sd, l.t_in))
                .with_context(|| format!("a lot of {} {} without its order", l.coin, l.t_in))?;
            Ok(Timed {
                lot: l,
                signal_to_fill: l.t_in - (o.t_send - hold),
                after_arrival: l.t_in - o.t_order,
                blow_to_arrival: o.t_order - o.t_blow,
                stopped: stopped.contains(&(l.phase, l.coin.clone(), l.sd, l.t_in)),
            })
        })
        .collect()
}

/// The band (2.5 %, 97.5 %) of R a lot: 3-day blocks, the same draw for the R and the lots.
fn ratio_band(v: &[&Lot], draws: usize, seed: u64) -> (f64, f64) {
    let r = resample(&blocks_of(v.iter().copied(), Lot::r), draws, seed);
    let n = resample(&blocks_of(v.iter().copied(), |_| 1.0), draws, seed);
    let mut q: Vec<f64> = r
        .iter()
        .zip(&n)
        .filter(|(_, &n)| n > 0.0)
        .map(|(r, n)| r / n)
        .collect();
    q.sort_by(f64::total_cmp);
    (quantile(&q, 25), quantile(&q, 975))
}

fn band(blocks: &[f64], draws: usize, seed: u64) -> (f64, f64) {
    let mut sums = resample(blocks, draws, seed);
    sums.sort_by(f64::total_cmp);
    (quantile(&sums, 25), quantile(&sums, 975))
}

/// The $ of `v` less the $ of `was` by coin and GMT+4 day, a grid: the units the paired difference is drawn by (H-530).
fn coin_days(v: &[&Lot], was: &[&Lot]) -> Vec<f64> {
    let mut by: BTreeMap<(&str, usize), f64> = BTreeMap::new();
    for (lots, sign) in [(v, 1.0), (was, -1.0)] {
        for l in lots {
            *by.entry((l.coin.as_str(), l.day())).or_insert(0.0) += sign * l.usd() / GRIDS;
        }
    }
    by.into_values().collect()
}

/// The mean over the grids of each grid's drawdown of the $ booked at the exits.
fn drawdown(v: &[&Lot]) -> f64 {
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for l in v {
        by.entry(l.phase).or_default().push((l.t_out, l.usd()));
    }
    mean(
        &by.values_mut()
            .map(|x| drawdown_of(x).0)
            .collect::<Vec<_>>(),
    )
}

fn sharpe(v: &[&Lot]) -> f64 {
    let mut d = vec![0.0; DAYS];
    for l in v {
        if let Some(x) = d.get_mut(l.day()) {
            *x += l.usd() / GRIDS;
        }
    }
    msd(&d) * 365f64.sqrt()
}

fn sum(v: &[&Lot], f: impl Fn(&Lot) -> bool) -> f64 {
    v.iter().filter(|l| f(l)).map(|l| l.usd()).sum::<f64>() / GRIDS
}

fn a_grid(n: usize) -> String {
    num(float(n) / GRIDS)
}

/// The rows of one class of lots: lots, R, R a lot with its band, won, stops.
fn class_fields(v: &[&Timed<'_>], draws: usize, seed: u64) -> Vec<String> {
    let lots: Vec<&Lot> = v.iter().map(|t| t.lot).collect();
    let r: f64 = lots.iter().map(|l| l.r()).sum();
    let (lo, hi) = ratio_band(&lots, draws, seed);
    vec![
        a_grid(lots.len()),
        num(r / GRIDS),
        num(r / float(lots.len())),
        num(lo),
        num(hi),
        a_grid(lots.iter().filter(|l| l.usd() > 0.0).count()),
        a_grid(v.iter().filter(|t| t.stopped).count()),
    ]
}

/// (table, `of` = the ms a lot is classed by): the classes, long and short apart.
fn class_table(
    name: &'static str,
    set: &str,
    v: &[Timed<'_>],
    of: impl Fn(&Timed<'_>) -> i64,
    t: &mut Table,
    args: &Args,
) {
    for (side, sd) in SIDES {
        let v: Vec<&Timed<'_>> = v.iter().filter(|x| on_side(x.lot, sd)).collect();
        for (class, over, up_to) in CLASSES.iter().chain(&COARSE).copied() {
            let in_class: Vec<&Timed<'_>> = v
                .iter()
                .copied()
                .filter(|x| of(x) > over && of(x) <= up_to)
                .collect();
            let mut f = vec![name.into(), set.into(), side.into(), class.into()];
            f.extend(class_fields(&in_class, args.draws, args.seed));
            t.push(&f);
        }
        let mut ms: Vec<f64> = v
            .iter()
            .map(|x| float(usize::try_from(of(x)).unwrap_or(0)))
            .collect();
        ms.sort_by(f64::total_cmp);
        let q: Vec<String> = [100, 250, 500, 750, 900, 950, 1000]
            .iter()
            .map(|&p| num(quantile(&ms, p)))
            .collect();
        t.push(&[
            name.into(),
            set.into(),
            side.into(),
            format!("p10/25/50/75/90/95/max {}", q.join(" ")),
            a_grid(v.len()),
        ]);
    }
}

/// Hold 16 beside the entry alone at 20 ms: the same arrival, so every filled order that differs has a cause.
fn gate(args: &Args) -> Result<Table> {
    let mut t = Table::new(
        "hold-gate16.tsv",
        "why orders_that_differ only_hold_16 only_entry_20 both_filled_apart",
    );
    let a = read_orders(&args.runs, |c| c == cell_of(16))?;
    let b = read_orders(&args.gate_runs, |c| c == ENTRY_20)?;
    let key = |o: &Order| (o.phase, o.coin.clone(), o.sd, o.t_blow);
    let a: BTreeMap<_, &Order> = a.iter().map(|o| (key(o), o)).collect();
    let b: BTreeMap<_, &Order> = b.iter().map(|o| (key(o), o)).collect();
    let keys: BTreeSet<_> = a.keys().chain(b.keys()).cloned().collect();
    let mut by: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    let mut same = 0usize;
    for k in keys {
        let (x, y) = (a.get(&k).copied(), b.get(&k).copied());
        let (fx, fy) = (x.filter(|o| o.filled), y.filter(|o| o.filled));
        let apart = match (fx, fy) {
            (None, None) => continue,
            (Some(x), Some(y)) => x.t_gone != y.t_gone || x.price.to_bits() != y.price.to_bits(),
            _ => true,
        };
        if !apart {
            same += 1;
            continue;
        }
        let why = match (x, y) {
            (Some(x), Some(y)) if x.rejected > 0 || y.rejected > 0 => {
                "rejected on arrival: the robot learns it 4 ms later in one, 20 in the other"
            }
            (Some(x), Some(y))
                if x.price.to_bits() != y.price.to_bits() || x.t_send != y.t_send + 16 =>
            {
                "a new extreme inside the hold"
            }
            (Some(x), Some(y))
                if !x.filled && y.filled && (1..=16).contains(&(y.t_gone - x.t_gone)) =>
            {
                "the cancel is 16 ms later"
            }
            (None, _) | (_, None) => "a blow only one has",
            _ => "other",
        };
        let n = by.entry(why).or_default();
        let at = match (fx.is_some(), fy.is_some()) {
            (true, false) => 1,
            (false, true) => 2,
            _ => 3,
        };
        for i in [0, at] {
            if let Some(n) = n.get_mut(i) {
                *n += 1;
            }
        }
    }
    for (why, n) in by {
        let mut f = vec![why.to_string()];
        f.extend(n.iter().map(ToString::to_string));
        t.push(&f);
    }
    t.push(&["filled the same, four grids".into(), same.to_string()]);
    Ok(t)
}

/// The life of the peak is looked for this long after the blow, ms.
const PEAK_MS: i64 = 60_000;

/// Row 7: the orders of every cell of the list, before the deposit: in the book, refused at the arrival (the price stood beyond it: the
/// delay form drops such an order at its arrival, `bx` counts the rejected sends), not sent, filled; the wait from the send to the fill; and
/// the share of the orders in the book whose peak is not passed within 60 s of the blow.
fn orders_table(args: &Args, cells: &[(String, i64, u32)], days: &Days) -> Result<Table> {
    let mut t = Table::new(
        "hold-orders.tsv",
        "set kind d_ms orders in_book refused_at_arrival not_sent rejected_sends filled filled_share wait_p50 wait_p90 peak_was_last_share",
    );
    let all = read_orders(&args.runs, |c| cells.iter().any(|x| x.2 == c))?;
    let held: Vec<bool> = over_tape(
        &args.tape,
        &all,
        |o| o.coin.as_str(),
        args.threads,
        |tape, o| {
            if o.t_order <= 0 {
                return false;
            }
            let send = o.t_order - FLIGHT;
            let s = tape.slice(send + 1, o.t_blow + PEAK_MS + 1, send + 1);
            let sd = f64::from(o.sd);
            s.ok && s
                .pe8
                .iter()
                .all(|&p| sd * (o.extreme - f64_from_i64(p) / 1e8) <= o.extreme * 1e-9)
        },
    );
    for (set, s) in SETS {
        for (kind, d_ms, cell) in cells {
            let of: Vec<(&Order, bool)> = all
                .iter()
                .zip(&held)
                .filter(|(o, _)| {
                    let lot = Lot {
                        coin: o.coin.clone(),
                        t_blow: o.t_blow,
                        p_in: o.price,
                        ..Lot::default()
                    };
                    o.cell == *cell
                        && Lot {
                            step: step_before(&lot, days),
                            ..lot
                        }
                        .in_set(s)
                })
                .map(|(o, &h)| (o, h))
                .collect();
            let n = |f: &dyn Fn(&Order) -> bool| of.iter().filter(|x| f(x.0)).count();
            let in_book = n(&|o| o.t_order > 0);
            // the delay form gives the order up at the arrival, `t_blow` + the delay, when it would cross
            let refused = n(&|o| o.t_order <= 0 && o.t_gone == o.t_blow + d_ms + FLIGHT);
            let filled = n(&|o| o.filled);
            let mut waits: Vec<f64> = of
                .iter()
                .filter(|x| x.0.filled)
                .map(|x| f64_from_i64(x.0.t_gone - x.0.t_order + FLIGHT))
                .collect();
            waits.sort_by(f64::total_cmp);
            t.push(&[
                set.into(),
                kind.clone(),
                d_ms.to_string(),
                a_grid(of.len()),
                a_grid(in_book),
                a_grid(refused),
                a_grid(of.len() - in_book - refused),
                a_grid(
                    of.iter()
                        .map(|x| usize::try_from(x.0.rejected).unwrap_or(0))
                        .sum(),
                ),
                a_grid(filled),
                num(float(filled) / float(of.len())),
                num(quantile(&waits, 500)),
                num(quantile(&waits, 900)),
                num(float(of.iter().filter(|x| x.0.t_order > 0 && x.1).count()) / float(in_book)),
            ]);
        }
    }
    Ok(t)
}

/// The pair tables of H-536.
fn news_tables<'a>(args: &Args, of_cell: &impl Fn(u32, Set) -> Vec<&'a Lot>) -> Result<()> {
    let ids: BTreeSet<u32> = args.pairs.iter().flat_map(|p| [p.0, p.1]).collect();
    let orders = read_orders(&args.runs, |c| ids.contains(&c))?;
    let days = read_days(&args.days)?;
    let stops: news::Stops = read_lots(&args.runs, &orders, &days, |c| ids.contains(&c))?
        .into_iter()
        .filter(|h| h.end == "stop")
        .map(|h| (h.lot.cell, h.lot.phase, h.lot.coin, h.lot.sd, h.lot.t_in))
        .collect();
    let mut out = news::Tables::new();
    for &id in &ids {
        out.orders(id, &orders);
    }
    for (set, s) in SETS {
        for &(a, b) in &args.pairs {
            let (v, was) = (of_cell(a, s), of_cell(b, s));
            out.add(set, (a, b), (&v, &was), &stops, (args.draws, args.seed));
        }
    }
    std::fs::create_dir_all(&args.out)?;
    out.write(&args.out)?;
    if let Some(&pair) = args.pairs.first() {
        news::hand(&args.tape, &orders, pair).write(&args.out)?;
    }
    Ok(())
}

/// The tables of H-539: the two books of `--quick` and those they are laid beside (the pairs' cells).
fn quick_tables<'a>(
    args: &Args,
    main: u32,
    five: u32,
    of_cell: &impl Fn(u32, Set) -> Vec<&'a Lot>,
) -> Result<()> {
    let mut ids: BTreeSet<u32> = args.pairs.iter().flat_map(|p| [p.0, p.1]).collect();
    ids.extend([main, five]);
    let orders = read_orders(&args.runs, |c| ids.contains(&c))?;
    let days = read_days(&args.days)?;
    let held = read_lots(&args.runs, &orders, &days, |c| ids.contains(&c))?;
    let src = quick::Src {
        held: &held,
        orders: &orders,
    };
    let mut out = quick::Tables::new();
    for (set, s) in SETS {
        out.blind(set, &of_cell(main, s), &of_cell(five, s));
        for &id in &ids {
            out.book(set, id, &of_cell(id, s), &src);
        }
    }
    std::fs::create_dir_all(&args.out)?;
    out.write(&args.out)?;
    let every = of_cell(main, Set::All);
    quick::crowd(&args.tape, args.threads, &every, &orders).write(&args.out)?;
    quick::hand(&args.tape, &every, &orders).write(&args.out)
}

/// The holds whose first long and short lot of grid 0 are laid beside the tape.
const HAND: [i64; 3] = [16, 500, 5000];

/// Six lots by their prints: the bounce at the signal, no print past the extreme up to the send, the last print at the arrival on our side
/// of the price, the first print through it after.
fn hand(args: &Args) -> Result<Table> {
    let mut t = Table::new(
        "hold-hand.tsv",
        "hold_ms coin side blow_ms signal_ms send_ms arrival_ms fill_ms price extreme signal_print back_pct prints_past_extreme_in_hold last_at_arrival first_through_ms first_through",
    );
    for hold in HAND {
        let mut orders = read_orders(&args.runs, |c| c == cell_of(hold))?;
        orders.retain(|o| o.filled && o.phase == 0);
        orders.sort_by(|a, b| (a.t_gone, &a.coin).cmp(&(b.t_gone, &b.coin)));
        for side in [1i8, -1] {
            let Some(o) = orders.iter().find(|o| o.sd == side) else {
                continue;
            };
            let signal = o.t_send - hold;
            let mut tape = CoinTape::with_last_day(&args.tape, &o.coin, LAST_DAY);
            let s = tape.slice(o.t_blow, o.t_gone + 1, o.t_blow);
            let px: Vec<(i64, f64)> =
                s.t.iter()
                    .zip(&s.pe8)
                    .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8))
                    .collect();
            let sd = f64::from(o.sd);
            let past = |p: f64, level: f64| sd * (level - p) > level * 1e-9;
            let at = |ms: i64| {
                px.iter()
                    .rev()
                    .find(|x| x.0 <= ms)
                    .map_or(f64::NAN, |x| x.1)
            };
            let through = px.iter().find(|x| x.0 > o.t_order && past(x.1, o.price));
            t.push(&[
                hold.to_string(),
                o.coin.clone(),
                o.sd.to_string(),
                o.t_blow.to_string(),
                signal.to_string(),
                o.t_send.to_string(),
                o.t_order.to_string(),
                o.t_gone.to_string(),
                o.price.to_string(),
                o.extreme.to_string(),
                at(signal).to_string(),
                num(sd * (at(signal) / o.extreme - 1.0) * 100.0),
                px.iter()
                    .filter(|x| x.0 > signal && x.0 <= o.t_send && past(x.1, o.extreme))
                    .count()
                    .to_string(),
                at(o.t_order).to_string(),
                through.map_or_else(|| "-".into(), |x| x.0.to_string()),
                through.map_or_else(|| "-".into(), |x| x.1.to_string()),
            ]);
        }
    }
    Ok(t)
}

pub fn run(args: &Args) -> Result<()> {
    let (names, days, mut lots) = load_based(&args.runs, &args.walk, &args.days, BASE)?;
    for l in &mut lots {
        l.step = step_before(l, &days);
    }
    let listed: Vec<(String, i64, u32)> = if args.cells.is_empty() {
        CELLS.iter().map(|c| (c.0.to_string(), c.1, c.2)).collect()
    } else {
        args.cells.clone()
    };
    let cells: Vec<(String, i64, u32)> = listed
        .into_iter()
        .filter(|c| names.contains_key(&c.2))
        .collect();
    let every = read_orders(&args.runs, |c| names.contains_key(&c))?;
    // the lots the engine closed by the stop, of every cell
    let stops: BTreeSet<(u32, u32, String, i8, i64)> =
        read_lots(&args.runs, &every, &days, |c| names.contains_key(&c))?
            .into_iter()
            .filter(|h| h.end == "stop")
            .map(|h| (h.lot.cell, h.lot.phase, h.lot.coin, h.lot.sd, h.lot.t_in))
            .collect();
    // the filled orders that were sent again after a rejection
    let again: BTreeSet<(u32, u32, String, i8, i64)> = every
        .into_iter()
        .filter(|o| o.filled && o.rejected > 0)
        .map(|o| (o.cell, o.phase, o.coin, o.sd, o.t_gone))
        .collect();
    let mut fast = Table::new(
        "hold-stop1s.tsv",
        "set side kind d_ms lots stops stops_1s r_stops_1s stops_100ms",
    );
    let mut rows = Table::new(
        "hold-rows.tsv",
        "set side kind d_ms usd pct usd_lo usd_hi d_vs_0 d_lo d_hi usd_at_dd_of_0 dd_usd sharpe trades won plus_over_minus worst_usd mfe_r mae_r oct_usd nov_usd dec_usd d_vs_40 d40_lo d40_hi lots_after_reject cd_lo cd_hi",
    );
    let mut kept = Table::new(
        "hold-lots.tsv",
        "set side kind d_ms taken kept new lost kept_r kept_r_at_0 new_r lost_r",
    );
    let of_all = |cell: u32, s: Set| -> Vec<&Lot> {
        let v: Vec<&Lot> = lots
            .iter()
            .filter(|l| {
                if cell >= step::STEP {
                    step::in_step(l, cell - step::STEP, BASE)
                } else if cell < MIX {
                    l.cell == cell
                } else {
                    (l.cell == BASE && l.sd > 0) || (l.cell == cell - MIX && l.sd < 0)
                }
            })
            .collect();
        in_set(&v, s)
    };
    let of_cell = |cell: u32, s: Set| -> Vec<&Lot> { grant(&of_all(cell, s)) };
    let mut sets = SETS.to_vec();
    let mut books = cells.clone();
    if args.by_step {
        sets.push(("coarse", Set::Rest));
        books.extend(
            cells
                .iter()
                .filter(|c| c.2 != BASE)
                .map(|c| (format!("step-{}", c.0), c.1, c.2 + step::STEP)),
        );
    }
    if args.mix {
        books.extend(
            cells
                .iter()
                .filter(|c| c.2 != BASE)
                .map(|c| (format!("mix-{}", c.0), c.1, c.2 + MIX)),
        );
    }
    if args.granted {
        let mut list = Table::new(
            "hold-granted.tsv",
            "set kind d_ms cell phase coin sd t_in t_out t_blow p_in size usd mfe_r mae_r",
        );
        for &(set, s) in &sets {
            for (kind, d_ms, cell) in &books {
                for l in of_cell(*cell, s) {
                    list.push(&[
                        set.into(),
                        kind.clone(),
                        d_ms.to_string(),
                        cell.to_string(),
                        l.phase.to_string(),
                        l.coin.clone(),
                        l.sd.to_string(),
                        l.t_in.to_string(),
                        l.t_out.to_string(),
                        l.t_blow.to_string(),
                        l.p_in.to_string(),
                        num(l.size),
                        num(l.usd()),
                        num(l.mfe_r),
                        num(l.mae_r),
                    ]);
                }
            }
        }
        std::fs::create_dir_all(&args.out)?;
        list.write(&args.out)?;
    }
    let mut refused = step::refused_table();
    let mut attack = step::attack_table();
    let mut cuts = step::cuts_table();
    let mut against = step::against_fine_table();
    let mut parts = step::parts_table();
    if args.by_step {
        let live_fine = of_cell(BASE, Set::Fine);
        for (kind, _, cell) in &books {
            let v = of_cell(*cell, Set::All);
            step::against_fine(&mut against, kind, *cell, &v, &live_fine, args);
            step::parts(&mut parts, kind, *cell, &v);
        }
    }
    for &(set, s) in &sets {
        let base = of_cell(BASE, s);
        if args.by_step {
            for (kind, _, cell) in &books {
                let taken = of_cell(*cell, s);
                step::refused(&mut refused, set, kind, *cell, &of_all(*cell, s), &taken);
                step::attack(&mut attack, set, kind, *cell, &taken, &base);
                let (all, live) = (of_all(*cell, s), of_all(BASE, s));
                step::cuts(&mut cuts, set, kind, *cell, &all, &live, args);
            }
        }
        for (side, sd) in SIDES {
            let was: Vec<&Lot> = base.iter().copied().filter(|l| on_side(l, sd)).collect();
            let was_blocks = blocks_of(was.iter().copied(), Lot::usd);
            let was_dd = drawdown(&was);
            let row_40: Vec<&Lot> = of_cell(ROW_40, s)
                .into_iter()
                .filter(|l| on_side(l, sd))
                .collect();
            let blocks_40 = blocks_of(row_40.iter().copied(), Lot::usd);
            for (kind, d_ms, cell) in &books {
                let cell = *cell;
                // the deposit is shared by both sides; a side is read out of the joint book
                let joint = of_cell(cell, s);
                let v: Vec<&Lot> = joint.iter().copied().filter(|l| on_side(l, sd)).collect();
                let blocks = blocks_of(v.iter().copied(), Lot::usd);
                let usd: f64 = blocks.iter().sum();
                let (lo, hi) = band(&blocks, args.draws, args.seed);
                let diff = minus(&blocks, &was_blocks);
                let (d_lo, d_hi) = band(&diff, args.draws, args.seed);
                let each: Vec<f64> = v.iter().map(|l| l.usd()).collect();
                let wins: Vec<f64> = each.iter().copied().filter(|&x| x > 0.0).collect();
                let losses: Vec<f64> = each.iter().copied().filter(|&x| x <= 0.0).collect();
                let dd = drawdown(&v);
                let over_40 = (kind.as_str() == "network" && !row_40.is_empty()).then(|| {
                    let diff = minus(&blocks, &blocks_40);
                    let (lo, hi) = band(&diff, args.draws, args.seed);
                    [diff.iter().sum(), lo, hi]
                });
                let over_40 = over_40.unwrap_or([f64::NAN; 3]);
                let resent = v
                    .iter()
                    .filter(|l| again.contains(&(l.cell, l.phase, l.coin.clone(), l.sd, l.t_in)))
                    .count();
                let by_coin_day = band(&coin_days(&v, &was), args.draws, args.seed);
                rows.push(&[
                    set.into(),
                    side.into(),
                    kind.clone(),
                    d_ms.to_string(),
                    num(usd),
                    num(usd / DEPOSIT * 100.0),
                    num(lo),
                    num(hi),
                    num(diff.iter().sum()),
                    num(d_lo),
                    num(d_hi),
                    num(usd * was_dd / dd),
                    num(dd),
                    num(sharpe(&v)),
                    a_grid(v.len()),
                    num(float(wins.len()) / float(v.len())),
                    num(mean(&wins) / -mean(&losses)),
                    num(each.iter().copied().fold(f64::NAN, f64::min)),
                    num(mean(&v.iter().map(|l| l.mfe_r).collect::<Vec<_>>())),
                    num(mean(&v.iter().map(|l| l.mae_r).collect::<Vec<_>>())),
                    num(sum(&v, |l| l.month() == 0)),
                    num(sum(&v, |l| l.month() == 1)),
                    num(sum(&v, |l| l.month() == 2)),
                    num(over_40[0]),
                    num(over_40[1]),
                    num(over_40[2]),
                    a_grid(resent),
                    num(by_coin_day.0),
                    num(by_coin_day.1),
                ]);
                let stopped: Vec<&Lot> = v
                    .iter()
                    .copied()
                    .filter(|l| stops.contains(&(l.cell, l.phase, l.coin.clone(), l.sd, l.t_in)))
                    .collect();
                let early: Vec<&&Lot> = stopped
                    .iter()
                    .filter(|l| l.t_out - l.t_in <= FAST_STOP_MS)
                    .collect();
                fast.push(&[
                    set.into(),
                    side.into(),
                    kind.clone(),
                    d_ms.to_string(),
                    a_grid(v.len()),
                    a_grid(stopped.len()),
                    a_grid(early.len()),
                    num(early.iter().map(|l| l.r()).sum::<f64>() / GRIDS),
                    a_grid(early.iter().filter(|l| l.t_out - l.t_in <= 100).count()),
                ]);
                let pairs = matched(&was, &v);
                let in_was: BTreeSet<usize> = pairs.iter().map(|p| p.0).collect();
                let in_v: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
                let part = |from: &[&Lot], of: &BTreeSet<usize>, yes: bool| {
                    from.iter()
                        .enumerate()
                        .filter(|(i, _)| of.contains(i) == yes)
                        .map(|(_, l)| l.usd() / R_USD)
                        .sum::<f64>()
                        / GRIDS
                };
                kept.push(&[
                    set.into(),
                    side.into(),
                    kind.clone(),
                    d_ms.to_string(),
                    a_grid(v.len()),
                    a_grid(pairs.len()),
                    a_grid(v.len() - pairs.len()),
                    a_grid(was.len() - pairs.len()),
                    num(part(&v, &in_v, true)),
                    num(part(&was, &in_was, true)),
                    num(part(&v, &in_v, false)),
                    num(part(&was, &in_was, false)),
                ]);
            }
        }
    }

    // rows 3, 3b and 4: the lots of hold 0
    let orders = read_orders(&args.runs, |c| c == BASE)?;
    let by: HashMap<LotKey<'_>, &Order> = orders
        .iter()
        .filter(|o| o.filled)
        .map(|o| ((o.phase, o.coin.as_str(), o.sd, o.t_gone), o))
        .collect();
    let stopped: BTreeSet<(u32, String, i8, i64)> =
        read_lots(&args.runs, &orders, &days, |c| c == BASE)?
            .into_iter()
            .filter(|h| h.end == "stop")
            .map(|h| (h.lot.phase, h.lot.coin, h.lot.sd, h.lot.t_in))
            .collect();
    let head = "table set side class lots r r_a_lot r_lo r_hi won stops";
    let mut wait = Table::new("hold-wait.tsv", head);
    let mut blow = Table::new("hold-blow.tsv", head);
    let mut back = Table::new(
        "hold-takeback.tsv",
        "set side within_ms lots r r_a_lot r_lo r_hi won stops usd dd_usd",
    );
    if !args.pairs.is_empty() {
        news_tables(args, &of_cell)?;
    }
    for &(main, five) in &args.quick {
        quick_tables(args, main, five, &of_cell)?;
    }
    let mut falls = dd::Tables::new();
    for (set, s) in SETS {
        let v = timed(&of_cell(BASE, s), 0, &by, &stopped)?;
        if !args.dd.is_empty() {
            let rows: Vec<(String, Vec<&Lot>)> = books
                .iter()
                .filter(|b| args.dd.contains(&b.2))
                .map(|b| (format!("{} {}", b.0, b.1), of_cell(b.2, s)))
                .collect();
            falls.add(set, &v, &rows, args.draws, args.seed);
        }
        class_table(
            "signal_to_fill",
            set,
            &v,
            |t| t.signal_to_fill,
            &mut wait,
            args,
        );
        class_table(
            "blow_to_arrival",
            set,
            &v,
            |t| t.blow_to_arrival,
            &mut blow,
            args,
        );
        for (side, sd) in SIDES {
            for within in TAKEN_BACK.into_iter().chain([i64::MAX]) {
                let hit: Vec<&Timed<'_>> = v
                    .iter()
                    .filter(|t| on_side(t.lot, sd) && t.after_arrival <= within)
                    .collect();
                let lots: Vec<&Lot> = hit.iter().map(|t| t.lot).collect();
                let name = if within == i64::MAX {
                    "never".to_string()
                } else {
                    within.to_string()
                };
                let mut f = vec![set.to_string(), side.into(), name];
                f.extend(class_fields(&hit, args.draws, args.seed));
                f.push(num(sum(&lots, |_| true)));
                f.push(num(drawdown(&lots)));
                back.push(&f);
            }
        }
    }
    std::fs::create_dir_all(&args.out)?;
    if !args.dd.is_empty() {
        falls.write(&args.out)?;
    }
    let sent = orders_table(args, &cells, &days)?;
    if args.by_step {
        refused.write(&args.out)?;
        attack.write(&args.out)?;
        cuts.write(&args.out)?;
        against.write(&args.out)?;
        parts.write(&args.out)?;
    }
    for t in [sent, rows, kept, fast, wait, blow, back, hand(args)?] {
        t.write(&args.out)?;
    }
    if !args.gate_runs.is_empty() {
        gate(args)?.write(&args.out)?;
    }
    Ok(())
}
