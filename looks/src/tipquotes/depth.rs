//! H-595, `missing-dollars.md`: where the coin's usual $ are missing behind the extreme, the limit stands where the book reaches them.
//! `depth-marks` sees nothing after a send but whether a price was reached (a count of fills, no $); `depth-read` plays the variants
//! with the replay of `splitentry::sim` (H-584 / H-588).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickentry::book::{hour, tsv};
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use super::data::DAY_MS;
use super::stats;
use super::thin;
use crate::splitentry::sim::{self, Got, Part, Print, Stops};

const FIRST: i64 = 20_727;
const LAST: i64 = 20_805;
const HOUR_MS: i64 = 3_600_000;
const STALE: i64 = 2_000;
const GRIDS: f64 = 4.0;
/// The farthest the depth goes: live's widest stop.
const MAX_D: f64 = 0.05;
const DEPOSIT: f64 = 500.0;
const DEALS: usize = 100;
/// 23.10 19:55 - 24.10 01:30 UTC.
const EVENING: (i64, i64) = (20_749 * DAY_MS + 71_700_000, 20_750 * DAY_MS + 5_400_000);
/// Prints kept around a send: the mark's past, the order's life, the position's clock and the exit.
const BEFORE: i64 = 62_000;
const AFTER: i64 = 120_000;

/// One entry order of live, filled or not.
#[derive(Clone)]
struct Order {
    grid: u8,
    month: String,
    coin: String,
    sd: f64,
    ts: i64,
    price: String,
    step: f64,
    d: f64,
    fine: bool,
    live_filled: bool,
    way: f64,
}

/// What the book said at the send: the mark, the earlier moments, the usual $ and the distance that reaches them.
#[derive(Clone, Copy)]
struct Seen {
    x: f64,
    earlier: usize,
    usual: f64,
    /// share of the price from the extreme, NaN = no mark
    depth: f64,
}

const NOTHING: Seen = Seen {
    x: f64::NAN,
    earlier: 0,
    usual: f64::NAN,
    depth: f64::NAN,
};

fn orders(path: &Path, runs: &Path) -> Result<Vec<Order>> {
    // the price before the order's own blow, for the way
    let mut refs: HashMap<(u8, String, i8, i64), f64> = HashMap::new();
    for grid in 0..4_u8 {
        let file = runs
            .join(format!("p{}", u32::from(grid) * 250))
            .join("blow-orders.tsv");
        let (head, lines) = tsv::open(&file)?;
        let at = tsv::places(&head, ["coin", "sd", "t_bounce_ms", "gone", "ref_price"])?;
        for line in lines {
            let line = line?;
            let [coin, sd, ts, gone, ref_p] = tsv::fields(&line, &at)?;
            if gone == "not sent" {
                continue;
            }
            refs.insert(
                (
                    grid,
                    coin.to_string(),
                    tsv::parse::<i8>(sd)?.signum(),
                    tsv::parse(ts)?,
                ),
                tsv::parse(ref_p)?,
            );
        }
    }
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "grid", "month", "coin", "sd", "t_send", "price", "step", "max1s", "fine", "filled",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [grid, month, coin, sd, ts, price, step, max1s, fine, filled] =
            tsv::fields(&line, &at)?;
        let ts: i64 = tsv::parse(ts)?;
        let day = ts.div_euclid(DAY_MS);
        if coin == "LYNUSDT" || !(FIRST..=LAST).contains(&day) {
            continue;
        }
        let grid = u8::try_from(tsv::parse::<u32>(grid)? / 250)?;
        let sd: i8 = tsv::parse(sd)?;
        let e: f64 = tsv::parse(price)?;
        let way = refs
            .get(&(grid, coin.to_string(), sd.signum(), ts))
            .map_or(f64::NAN, |r| (e / r - 1.0).abs());
        out.push(Order {
            grid,
            month: month.to_string(),
            coin: coin.to_string(),
            sd: f64::from(sd),
            ts,
            price: price.to_string(),
            step: tsv::parse(step)?,
            d: (tsv::parse::<f64>(max1s)? / 4.0).clamp(0.3, 5.0) / 100.0,
            fine: fine == "1",
            live_filled: filled == "1",
            way,
        });
    }
    Ok(out)
}

fn prints(tape: &mut CoinTape, ts: i64) -> Vec<Print> {
    let end = (ts.div_euclid(DAY_MS) + 1) * DAY_MS;
    let (s, _, bm) = tape.slice_usd_bm(ts - BEFORE, (ts + AFTER).min(end), ts);
    s.t.iter()
        .zip(&s.pe8)
        .zip(&bm)
        .map(|((&t, &p8), &bm)| Print {
            t,
            p: f64_from_i64(p8) / 1e8,
            p8,
            bm,
        })
        .collect()
}

fn send_of(o: &Order, flight: i64) -> Result<sim::Send> {
    Ok(sim::Send {
        sd: o.sd,
        ts: o.ts,
        e: tsv::parse(&o.price)?,
        d: o.d,
        step: o.step,
        flight,
    })
}

/// The price `depth` beyond the extreme (away from the stick's start), on the step, a tie to the side of the extreme.
fn beyond(s: &sim::Send, depth: f64) -> f64 {
    let steps = s.e * depth / s.step;
    s.e - s.sd * (steps - 0.5 - 1e-9).ceil().max(0.0) * s.step
}

/// The $ from the extreme (its own level in) to `depth` beyond, by the side the stick eats.
fn book_usd(stored: &Stored, s: &sim::Send, t: i64, depths: &[f64]) -> Result<Vec<f64>> {
    // a buy rests among the bids
    let bid = s.sd > 0.0;
    let near = s.e * (1.0 + s.sd * 1e-9);
    let ask = |price| LevelAsk { t, price, bid };
    let mut asks = vec![ask(near)];
    asks.extend(
        depths
            .iter()
            .map(|d| ask(s.e * (1.0 - s.sd * d * (1.0 + 1e-12)))),
    );
    let got = stored.bound_usd(&asks)?;
    let base = got.first().copied().flatten().unwrap_or(f64::NAN);
    Ok(got
        .iter()
        .skip(1)
        .map(|x| x.map_or(f64::NAN, |x| (x - base).max(0.0)))
        .collect())
}

/// The smallest distance on the grid of `MAX_D / 100` then ten times finer at which the $ reach the usual; `MAX_D` if never.
fn depth_of(stored: &Stored, s: &sim::Send, t: i64, usual: f64) -> Result<f64> {
    let grid = |lo: f64, step: f64, n: usize| -> Vec<f64> {
        (0..=n).map(|i| lo + step * f64_from_usize(i)).collect()
    };
    let first =
        |d: &[f64], usd: &[f64]| d.iter().zip(usd).find(|(_, u)| **u >= usual).map(|x| *x.0);
    let coarse = grid(0.0, MAX_D / 100.0, 100);
    let Some(hit) = first(&coarse, &book_usd(stored, s, t, &coarse)?) else {
        return Ok(MAX_D);
    };
    if hit <= 0.0 {
        return Ok(0.0);
    }
    let lo = hit - MAX_D / 100.0;
    let fine = grid(lo, MAX_D / 1_000.0, 10);
    Ok(first(&fine, &book_usd(stored, s, t, &fine)?).unwrap_or(hit))
}

/// The marks and depths of every order, then the blind tables: nothing after a send but the count of fills.
pub fn run_marks(
    orders_tsv: &Path,
    runs: &Path,
    rows_tsv: &Path,
    out: &Path,
    threads: usize,
) -> Result<()> {
    let started = std::time::Instant::now();
    let all = orders(orders_tsv, runs)?;
    let rows = thin::read_rows(rows_tsv)?;
    let history = thin::History::of_rows(&rows, 0);
    let borders = thin::named_borders(&rows);
    // hours: (hour, coin) -> orders
    let mut hours: BTreeMap<(i64, String), Vec<usize>> = BTreeMap::new();
    for (i, o) in all.iter().enumerate() {
        hours
            .entry((o.ts.div_euclid(HOUR_MS), o.coin.clone()))
            .or_default()
            .push(i);
    }
    let jobs: Vec<((i64, String), Vec<usize>)> = hours.into_iter().collect();
    eprintln!(
        "depth-marks: {} orders, {} coin-hours",
        all.len(),
        jobs.len()
    );
    let vendor = Client::from_env()?;
    let got = thin::spread(&jobs, threads, |((h, coin), ix)| {
        let Fetched::File(raw) = crate::behind::fetch_hour(&vendor, coin, *h)? else {
            return Ok((Vec::new(), 0));
        };
        let msgs = thin::times(&raw)?;
        let stored =
            Stored::from_bytes(store::encode(&hour::rows(&raw)?, raw.len(), &store::ALL)?)?;
        let mut found = Vec::new();
        for &i in ix {
            let Some(o) = all.get(i) else { continue };
            let s = send_of(o, 4)?;
            let (earlier, usual) = history.before(&o.coin, 2, o.ts, DAY_MS);
            let mut seen = Seen {
                earlier,
                usual: if earlier >= 3 { usual } else { f64::NAN },
                ..NOTHING
            };
            let known = thin::known(&msgs, o.ts, 0).filter(|t| o.ts - t <= STALE);
            if let Some(t) = known {
                // the span of H-594: the extreme to live's planned stop
                let span = book_usd(&stored, &s, t, &[o.d])?;
                if earlier >= 3 && usual > 0.0 {
                    seen.x = span.first().copied().unwrap_or(f64::NAN) / usual;
                    if seen.x.is_finite() {
                        seen.depth = depth_of(&stored, &s, t, usual)?;
                    }
                }
            }
            found.push((i, seen));
        }
        Ok((found, raw.len()))
    })?;
    let mut seen = vec![NOTHING; all.len()];
    let mut bytes = 0;
    for (found, b) in got {
        bytes += b;
        for (i, v) in found {
            if let Some(slot) = seen.get_mut(i) {
                *slot = v;
            }
        }
    }
    let mut table = String::from(
        "grid\tmonth\tcoin\tsd\tt_send\tprice\tstep\td\tfine\tfilled\tway\tx\tearlier\tusual\tdepth\tthin\n",
    );
    for (o, v) in all.iter().zip(&seen) {
        let thin = thin::is_low(v.x, o.fine, &borders);
        writeln!(
            table,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            o.grid,
            o.month,
            o.coin,
            o.sd,
            o.ts,
            o.price,
            o.step,
            o.d,
            u8::from(o.fine),
            u8::from(o.live_filled),
            o.way,
            v.x,
            v.earlier,
            v.usual,
            v.depth,
            u8::from(thin)
        )?;
    }
    std::fs::write(out.join("depth-sends.tsv"), table)?;
    let cost = format!(
        "{} coin-hours, {:.1} GB, {:.0} s\n",
        jobs.len(),
        f64_from_usize(bytes) / 1e9,
        started.elapsed().as_secs_f64()
    );
    std::fs::write(out.join("depth-cost.txt"), &cost)?;
    eprint!("{cost}");
    Ok(())
}

/// One order with its book facts, read back.
struct Send {
    o: Order,
    v: Seen,
    thin: bool,
    x: Vec<Print>,
}

fn sends(
    out: &Path,
    runs: &Path,
    orders_tsv: &Path,
    tape: &Path,
    threads: usize,
) -> Result<Vec<Send>> {
    let all = orders(orders_tsv, runs)?;
    let (head, lines) = tsv::open(&out.join("depth-sends.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "grid", "coin", "sd", "t_send", "x", "earlier", "usual", "depth", "thin",
        ],
    )?;
    let mut read: HashMap<(u8, String, i8, i64), (Seen, bool)> = HashMap::new();
    for line in lines {
        let line = line?;
        let [grid, coin, sd, ts, x, earlier, usual, depth, thin] = tsv::fields(&line, &at)?;
        let sd: f64 = tsv::parse(sd)?;
        read.insert(
            (
                tsv::parse(grid)?,
                coin.to_string(),
                if sd > 0.0 { 1 } else { -1 },
                tsv::parse(ts)?,
            ),
            (
                Seen {
                    x: x.parse()?,
                    earlier: earlier.parse()?,
                    usual: usual.parse()?,
                    depth: depth.parse()?,
                },
                thin == "1",
            ),
        );
    }
    let mut by: BTreeMap<(String, i64), Vec<Order>> = BTreeMap::new();
    for o in all {
        by.entry((o.coin.clone(), o.ts.div_euclid(DAY_MS)))
            .or_default()
            .push(o);
    }
    let jobs: Vec<((String, i64), Vec<Order>)> = by.into_iter().collect();
    let got = thin::spread(&jobs, threads, |((coin, _), list)| {
        let mut tape = CoinTape::with_last_day(tape, coin, LAST);
        let mut list = list.clone();
        list.sort_by_key(|o| o.ts);
        list.into_iter()
            .map(|o| {
                let key = (
                    o.grid,
                    o.coin.clone(),
                    if o.sd > 0.0 { 1_i8 } else { -1 },
                    o.ts,
                );
                let &(v, thin) = read.get(&key).context("an order without its book row")?;
                let x = prints(&mut tape, o.ts);
                Ok(Send { o, v, thin, x })
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let mut all: Vec<Send> = got.into_iter().flatten().collect();
    all.sort_by(|a, b| (a.o.ts, &a.o.coin, a.o.grid).cmp(&(b.o.ts, &b.o.coin, b.o.grid)));
    Ok(all)
}

/// How an order is entered.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Live,
    /// one limit at the depth, live's stop distance from it
    One,
    /// `n` equal parts from the extreme to the depth, one stop live's distance beyond the depth
    Parts(u8),
    Skip,
    /// half at the extreme, two quarters down to the depth, one stop beyond the depth
    HalfFirst,
    /// the limit at the extreme, the stop a price step beyond the depth, the size for the same risk
    FarStop,
}

/// The outcome of one send by `way` with the depth `depth`, at `flight` ms.
fn play(s: &Send, way: Way, depth: f64, flight: i64) -> Result<Got> {
    let base = send_of(&s.o, flight)?;
    let depth = if depth.is_finite() { depth } else { 0.0 };
    Ok(match way {
        Way::Skip => Got::NoFill,
        Way::Live => {
            let (mut p, ..) = sim::places(&base, 1);
            sim::size(&base, Stops::Common, &mut p, false);
            sim::play(&s.x, &base, Stops::Common, &p)
        }
        Way::One => {
            let mut p = vec![Part {
                price: beyond(&base, depth),
                n: 1,
                usd: 0.0,
            }];
            sim::size(&base, Stops::Own, &mut p, false);
            sim::play(&s.x, &base, Stops::Own, &p)
        }
        Way::Parts(n) => {
            let weights: Vec<(f64, u8)> = (0..n)
                .map(|k| (f64::from(k) / f64::from(n - 1), 1))
                .collect();
            ladder(s, &base, depth, &weights)
        }
        Way::HalfFirst => ladder(s, &base, depth, &[(0.0, 2), (0.5, 1), (1.0, 1)]),
        Way::FarStop => {
            let far = sim::Send {
                d: far_stop(&base, depth),
                ..base
            };
            let (mut p, ..) = sim::places(&far, 1);
            sim::size(&far, Stops::Common, &mut p, false);
            sim::play(&s.x, &far, Stops::Common, &p)
        }
    })
}

/// Parts at shares of the depth with their weights, one stop live's distance beyond the depth; two on one price step are one order.
fn ladder(s: &Send, base: &sim::Send, depth: f64, places: &[(f64, u8)]) -> Got {
    let far = beyond(base, depth);
    let stop = far * (1.0 - base.sd * base.d);
    let send = sim::Send {
        d: base.sd * (base.e - stop) / base.e,
        ..*base
    };
    let mut p: Vec<Part> = Vec::new();
    for &(share, n) in places {
        let price = beyond(base, depth * share);
        match p.last_mut() {
            Some(last) if (last.price - price).abs() < base.step * 0.5 => last.n += n,
            _ => p.push(Part { price, n, usd: 0.0 }),
        }
    }
    sim::size(&send, Stops::Common, &mut p, false);
    sim::play(&s.x, &send, Stops::Common, &p)
}

/// The stop distance of (f): the depth and one price step, never nearer than live's, never over 5 %.
fn far_stop(base: &sim::Send, depth: f64) -> f64 {
    (depth + base.step / base.e).max(base.d).min(MAX_D)
}

/// One taken or refused position.
#[derive(Clone, Copy)]
struct Deal {
    i: usize,
    pnl: f64,
    usd: f64,
    t_fill: i64,
    t_out: i64,
}

fn deal(i: usize, g: &Got) -> Option<Deal> {
    g.res().map(|r| Deal {
        i,
        pnl: r.pnl,
        usd: r.usd,
        t_fill: r.t_fill,
        t_out: r.t_out,
    })
}

/// The positions of one grid that fit one deposit, in the order of their first fills.
fn taken(mut deals: Vec<Deal>) -> Vec<Deal> {
    deals.sort_by_key(|d| (d.t_fill, d.i));
    let mut open: Vec<(i64, f64)> = Vec::new();
    deals
        .into_iter()
        .filter(|d| {
            open.retain(|o| o.0 > d.t_fill);
            let fits = open.iter().map(|o| o.1).sum::<f64>() + d.usd <= DEPOSIT + 1e-9;
            if fits {
                open.push((d.t_out, d.usd));
            }
            fits
        })
        .collect()
}

/// Sums of a row: per grid through one deposit, then the mean of the grids.
struct Row {
    lots: f64,
    usd: f64,
    fall: f64,
    minus: f64,
    won: f64,
    worst: f64,
    days: BTreeMap<i64, f64>,
    free: f64,
}

fn row(sends: &[Send], pick: &dyn Fn(&Send) -> bool, got: &[Got]) -> Row {
    let mut out = Row {
        lots: 0.0,
        usd: 0.0,
        fall: 0.0,
        minus: 0.0,
        won: 0.0,
        worst: 0.0,
        days: BTreeMap::new(),
        free: 0.0,
    };
    let (mut wins, mut n) = (0.0, 0.0);
    for grid in 0..4_u8 {
        let deals: Vec<Deal> = sends
            .iter()
            .enumerate()
            .filter(|(_, s)| s.o.grid == grid && pick(s))
            .filter_map(|(i, _)| deal(i, got.get(i)?))
            .collect();
        out.free += deals.iter().map(|d| d.pnl).sum::<f64>() / GRIDS;
        let mut deals = taken(deals);
        deals.sort_by_key(|d| (d.t_out, d.i));
        let (mut sum, mut peak, mut fall) = (0.0_f64, 0.0_f64, 0.0_f64);
        for d in &deals {
            sum += d.pnl;
            peak = peak.max(sum);
            fall = fall.max(peak - sum);
            out.usd += d.pnl / GRIDS;
            out.lots += 1.0 / GRIDS;
            out.minus += d.pnl.min(0.0) / GRIDS;
            out.worst = out.worst.min(d.pnl);
            wins += f64::from(u8::from(d.pnl > 0.0));
            n += 1.0;
            if let Some(s) = sends.get(d.i) {
                *out.days.entry(s.o.ts.div_euclid(DAY_MS)).or_default() += d.pnl / GRIDS;
            }
        }
        out.fall += fall / GRIDS;
    }
    out.won = 100.0 * wins / n;
    out
}

/// The sum of `a`'s days less `b`'s, with the 95 % band of draws of the 79 days.
fn paired(a: &Row, b: &Row) -> (f64, f64, f64) {
    let diff: Vec<f64> = (FIRST..=LAST)
        .map(|d| a.days.get(&d).copied().unwrap_or(0.0) - b.days.get(&d).copied().unwrap_or(0.0))
        .collect();
    let sum: f64 = diff.iter().sum();
    let mut draws = stats::Draws::new();
    let got = stats::finite_sorted((0..4_000).map(|_| {
        (0..diff.len())
            .filter_map(|_| diff.get(draws.below(diff.len())).copied())
            .sum::<f64>()
    }));
    (
        sum,
        stats::quantile(&got, 0.025),
        stats::quantile(&got, 0.975),
    )
}

/// Which orders a variant changes.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    Thin,
    NotThin,
}

/// Every order's outcome: `way` for `who` with the depth `depth_of`, live's one limit for the rest.
fn outcomes(
    sends: &[Send],
    way: Way,
    who: Who,
    depth_of: &dyn Fn(usize) -> f64,
    flight: i64,
) -> Result<Vec<Got>> {
    sends
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let mine = if who == Who::Thin {
                s.thin
            } else {
                !s.thin && s.v.depth.is_finite()
            };
            if mine {
                play(s, way, depth_of(i), flight)
            } else {
                play(s, Way::Live, 0.0, flight)
            }
        })
        .collect()
}

const NAMES: [(&str, Way); 7] = [
    ("live", Way::Live),
    ("a: one limit at the depth", Way::One),
    ("b: three parts (named)", Way::Parts(3)),
    ("c: five parts", Way::Parts(5)),
    ("d: skip the thin", Way::Skip),
    ("e: half first, two quarters", Way::HalfFirst),
    ("f: limit at the extreme, stop at the depth", Way::FarStop),
];

fn quart(v: Vec<f64>) -> String {
    let v = stats::finite_sorted(v.into_iter());
    [0.25, 0.5, 0.75, 0.9]
        .map(|q| format!("{:.3}", stats::quantile(&v, q)))
        .join(" / ")
}

/// The blind tables: the spread of the depth and the count of fills; no $.
pub fn run_blind(
    out: &Path,
    runs: &Path,
    orders_tsv: &Path,
    ticks: Option<&Path>,
    threads: usize,
) -> Result<()> {
    let root = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let all = sends(out, runs, orders_tsv, &root, threads)?;
    let mut t = String::from("# H-595 blind: the depth and the count of fills, no $ read\n\n| set | orders a grid | with a mark | thin | thin filled by live | depth, % of price, q25 / 50 / 75 / 90 | depth over the way | depth over live's stop | depth 0 | at the 5 % cap |\n|---|---|---|---|---|---|---|---|---|---|\n");
    let mut fills = String::from("\n## Thin orders reached (a count of fills within the order's life, 4 ms)\n\n| set | at the extreme (live's limit) | at the depth | at half the depth |\n|---|---|---|---|\n");
    for (name, fine) in [("fine step", true), ("every contract", false)] {
        let of: Vec<&Send> = all.iter().filter(|s| !fine || s.o.fine).collect();
        let thin: Vec<&&Send> = of.iter().filter(|s| s.thin).collect();
        let n = f64_from_usize(of.len()) / GRIDS;
        writeln!(
            t,
            "| {name} | {n:.0} | {:.0} | {:.0} | {:.0} | {} | {} | {} | {:.0} | {:.0} |",
            f64_from_usize(of.iter().filter(|s| s.v.depth.is_finite()).count()) / GRIDS,
            f64_from_usize(thin.len()) / GRIDS,
            f64_from_usize(thin.iter().filter(|s| s.o.live_filled).count()) / GRIDS,
            quart(thin.iter().map(|s| 100.0 * s.v.depth).collect()),
            quart(thin.iter().map(|s| s.v.depth / s.o.way).collect()),
            quart(thin.iter().map(|s| s.v.depth / s.o.d).collect()),
            f64_from_usize(thin.iter().filter(|s| s.v.depth <= 0.0).count()) / GRIDS,
            f64_from_usize(thin.iter().filter(|s| s.v.depth >= MAX_D - 1e-9).count()) / GRIDS
        )?;
        let reached = |share: f64| -> Result<f64> {
            let mut n = 0.0;
            for s in &thin {
                let base = send_of(&s.o, 4)?;
                if sim::fill(&s.x, &base, beyond(&base, share * s.v.depth)).is_some() {
                    n += 1.0 / GRIDS;
                }
            }
            Ok(n)
        };
        writeln!(
            fills,
            "| {name} | {:.0} | {:.0} | {:.0} |",
            reached(0.0)?,
            reached(1.0)?,
            reached(0.5)?
        )?;
    }
    t.push_str(&fills);
    std::fs::write(out.join("depth-blind.md"), t)?;
    Ok(())
}

/// The reading: the rows of the page.
pub fn run_read(
    out: &Path,
    runs: &Path,
    orders_tsv: &Path,
    ticks: Option<&Path>,
    threads: usize,
) -> Result<()> {
    let root = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let all = sends(out, runs, orders_tsv, &root, threads)?;
    let own = |i: usize| all.get(i).map_or(f64::NAN, |s| s.v.depth);
    let mut got: Vec<Vec<Got>> = Vec::new();
    for (_, way) in NAMES {
        got.push(outcomes(&all, way, Who::Thin, &own, 4)?);
    }
    let live = got.first().context("live")?;
    // the gate: live, fine step, no deposit = H-588's 405 lots and 911 $
    let free: Vec<&sim::Res> = all
        .iter()
        .zip(live)
        .filter(|(s, _)| s.o.fine)
        .filter_map(|(_, g)| g.res())
        .collect();
    let gate = format!(
        "gate: live, fine step, no deposit: {:.1} lots and {:.1} $ a grid (split-entry: 405 and 911)\n",
        f64_from_usize(free.len()) / GRIDS,
        free.iter().map(|r| r.pnl).sum::<f64>() / GRIDS
    );
    eprint!("{gate}");
    let mut t = format!("# H-595 reading ($ a grid = four grids / 4, one 500 $ deposit a grid; R = $ / 5)\n\n{gate}\n## Rows (the thin orders take the variant, the rest live's limit)\n\n| set | row | lots | $ | % of 500 | fall $ | minuses $ | won % | worst $ | less live, $ [95 % by days] | without the deposit $ |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    type Keep<'a> = (String, Box<dyn Fn(&Send) -> bool + 'a>);
    let mut sets: Vec<Keep<'_>> = vec![
        ("fine step".into(), Box::new(|s: &Send| s.o.fine)),
        ("every contract".into(), Box::new(|_: &Send| true)),
        ("coarse step".into(), Box::new(|s: &Send| !s.o.fine)),
    ];
    for (name, fine) in [("fine", true), ("every", false)] {
        let in_set = move |s: &Send| !fine || s.o.fine;
        sets.push((
            format!("{name}: long"),
            Box::new(move |s: &Send| in_set(s) && s.o.sd > 0.0),
        ));
        sets.push((
            format!("{name}: short"),
            Box::new(move |s: &Send| in_set(s) && s.o.sd < 0.0),
        ));
        for month in ["2026-10", "2026-11", "2026-12"] {
            sets.push((
                format!("{name}: {month}"),
                Box::new(move |s: &Send| in_set(s) && s.o.month == month),
            ));
        }
        sets.push((
            format!("{name}: without the 23.10 evening"),
            Box::new(move |s: &Send| in_set(s) && (s.o.ts < EVENING.0 || s.o.ts > EVENING.1)),
        ));
    }
    let table = |t: &mut String,
                 set: &str,
                 keep: &dyn Fn(&Send) -> bool,
                 rows: &[(&str, &[Got])],
                 base: &Row|
     -> Result<()> {
        for (name, g) in rows {
            let r = row(&all, keep, g);
            let (d, lo, hi) = paired(&r, base);
            writeln!(
                t,
                "| {set} | {name} | {:.1} | {:+.0} | {:+.0} | {:.0} | {:.0} | {:.0} | {:+.1} | {d:+.0} [{lo:+.0} .. {hi:+.0}] | {:+.0} |",
                r.lots,
                r.usd,
                100.0 * r.usd / DEPOSIT,
                r.fall,
                r.minus,
                r.won,
                r.worst,
                r.free
            )?;
        }
        Ok(())
    };
    let named: Vec<(&str, &[Got])> = NAMES
        .iter()
        .zip(&got)
        .map(|((n, _), g)| (*n, g.as_slice()))
        .collect();
    for (set, keep) in &sets {
        let base = row(&all, keep, live);
        table(&mut t, set, keep, &named, &base)?;
    }
    // flight and history
    t.push_str("\n## 5 and 6 ms of flight, and 5 and more earlier moments\n\n| set | row | lots | $ | % of 500 | fall $ | minuses $ | won % | worst $ | less live, $ [95 % by days] | without the deposit $ |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for flight in [5_i64, 6] {
        let mut v = Vec::new();
        for (_, way) in NAMES {
            v.push(outcomes(&all, way, Who::Thin, &own, flight)?);
        }
        let rows: Vec<(&str, &[Got])> = NAMES
            .iter()
            .zip(&v)
            .map(|((n, _), g)| (*n, g.as_slice()))
            .collect();
        for (set, fine) in [("fine", true), ("every", false)] {
            let keep = move |s: &Send| !fine || s.o.fine;
            let base = row(&all, &keep, v.first().context("live")?);
            table(&mut t, &format!("{set}, {flight} ms"), &keep, &rows, &base)?;
        }
    }
    let surer = |i: usize| all.get(i).is_some_and(|s| s.thin && s.v.earlier >= 5);
    let mut v = Vec::new();
    for (_, way) in NAMES {
        let g: Result<Vec<Got>> = all
            .iter()
            .enumerate()
            .map(|(i, s)| play(s, if surer(i) { way } else { Way::Live }, s.v.depth, 4))
            .collect();
        v.push(g?);
    }
    let rows: Vec<(&str, &[Got])> = NAMES
        .iter()
        .zip(&v)
        .map(|((n, _), g)| (*n, g.as_slice()))
        .collect();
    for (set, fine) in [("fine", true), ("every", false)] {
        let keep = move |s: &Send| !fine || s.o.fine;
        let base = row(&all, &keep, live);
        table(&mut t, &format!("{set}, 5+ earlier"), &keep, &rows, &base)?;
    }
    t.push_str(&controls(&all, live, &got)?);
    t.push_str(&split(&all, live, &got)?);
    t.push_str(&come_back(&all, live)?);
    std::fs::write(out.join("depth-read.md"), t)?;
    Ok(())
}

/// The values dealt again inside each pool, a unit at a time: every order of one unit takes the same value, the value of
/// one unit of its pool (read at that unit's first order). An order with no key keeps its own.
pub(super) fn deal_units<P: Ord, U: Ord>(
    keys: &[Option<(P, U)>],
    values: &[f64],
    draws: &mut stats::Draws,
) -> Vec<f64> {
    let mut pools: BTreeMap<&P, BTreeMap<&U, Vec<usize>>> = BTreeMap::new();
    for (i, key) in keys.iter().enumerate() {
        if let Some((pool, unit)) = key {
            pools
                .entry(pool)
                .or_default()
                .entry(unit)
                .or_default()
                .push(i);
        }
    }
    let mut out = values.to_vec();
    for units in pools.values() {
        let mut dealt: Vec<f64> = units
            .values()
            .filter_map(|ix| values.get(*ix.first()?).copied())
            .collect();
        for i in (1..dealt.len()).rev() {
            dealt.swap(i, draws.below(i + 1));
        }
        for (ix, v) in units.values().zip(dealt) {
            for &i in ix {
                if let Some(slot) = out.get_mut(i) {
                    *slot = v;
                }
            }
        }
    }
    out
}

/// The same depth dealt among the day's thin orders, the treatment on the not-thin, a fixed middle depth.
fn controls(all: &[Send], live: &[Got], got: &[Vec<Got>]) -> Result<String> {
    let mut t = String::from("\n## Controls\n\n| set | control | row | less live, $ [95 % by days] | the true row less live |\n|---|---|---|---|---|\n");
    let own = |i: usize| all.get(i).map_or(f64::NAN, |s| s.v.depth);
    let values: Vec<f64> = (0..all.len()).map(own).collect();
    // three ways to deal the thin orders' depths: (pool, unit) of an order
    type Key = ((i64, bool), (String, bool, i64, usize));
    let keys = |by_stick: bool, by_class: bool| -> Vec<Option<Key>> {
        all.iter()
            .enumerate()
            .map(|(i, s)| {
                s.thin.then(|| {
                    let pool = (s.o.ts.div_euclid(DAY_MS), by_class && s.o.fine);
                    // the grids' copies of one stick are one unit
                    let copy = if by_stick { 0 } else { i + 1 };
                    (pool, (s.o.coin.clone(), s.o.sd > 0.0, s.o.ts, copy))
                })
            })
            .collect()
    };
    let ways = [
        (
            "depths dealt within the day, copies apart",
            keys(false, false),
        ),
        ("depths dealt by stick within the day", keys(true, false)),
        (
            "depths dealt by stick within the day and the step class",
            keys(true, true),
        ),
    ];
    let middle = {
        let v = stats::finite_sorted(all.iter().filter(|s| s.thin && s.o.fine).map(|s| s.v.depth));
        stats::quantile(&v, 0.5)
    };
    for (set, fine) in [("fine", true), ("every", false)] {
        let keep = move |s: &Send| !fine || s.o.fine;
        let base = row(all, &keep, live);
        for (k, (name, way)) in NAMES
            .iter()
            .enumerate()
            .filter(|(_, n)| n.1 != Way::Live && n.1 != Way::Skip)
        {
            let truth = paired(&row(all, &keep, got.get(k).context("variant")?), &base).0;
            // dealt: the mean over the deals and how many reach the truth
            for (label, keys) in &ways {
                let mut draws = stats::Draws::new();
                let mut deals = Vec::new();
                for _ in 0..DEALS {
                    let dealt = deal_units(keys, &values, &mut draws);
                    let g = outcomes(
                        all,
                        *way,
                        Who::Thin,
                        &|i| dealt.get(i).copied().unwrap_or(f64::NAN),
                        4,
                    )?;
                    deals.push(paired(&row(all, &keep, &g), &base).0);
                }
                let sorted = stats::finite_sorted(deals.iter().copied());
                let reach = deals.iter().filter(|d| **d >= truth).count();
                writeln!(
                    t,
                    "| {set} | {label} ({DEALS}) | {name} | middle {:+.0} [{:+.0} .. {:+.0}], {reach} of {DEALS} reach it | {truth:+.0} |",
                    stats::quantile(&sorted, 0.5),
                    stats::quantile(&sorted, 0.025),
                    stats::quantile(&sorted, 0.975)
                )?;
            }
            let other = outcomes(all, *way, Who::NotThin, &own, 4)?;
            let (d, lo, hi) = paired(&row(all, &keep, &other), &base);
            writeln!(t, "| {set} | the same on the not-thin | {name} | {d:+.0} [{lo:+.0} .. {hi:+.0}] | {truth:+.0} |")?;
            let fixed = outcomes(all, *way, Who::Thin, &|_| middle, 4)?;
            let (d, lo, hi) = paired(&row(all, &keep, &fixed), &base);
            writeln!(t, "| {set} | a fixed depth, {:.3} % | {name} | {d:+.0} [{lo:+.0} .. {hi:+.0}] | {truth:+.0} |", 100.0 * middle)?;
        }
    }
    Ok(t)
}

/// The $ of the thin orders, variant less live, by what happened to the lot (no deposit).
fn split(all: &[Send], live: &[Got], got: &[Vec<Got>]) -> Result<String> {
    let mut t = String::from("\n## Where the difference comes from (thin orders, $ a grid, no deposit)\n\n| set | row | both filled: lots, live $, variant $ | missed (live only): lots, live $ | new (variant only): lots, variant $ | variant less live |\n|---|---|---|---|---|---|\n");
    for (set, fine) in [("fine", true), ("every", false)] {
        for (k, (name, _)) in NAMES.iter().enumerate().skip(1) {
            let g = got.get(k).context("variant")?;
            let (mut both, mut missed, mut new) = ((0.0, 0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
            for ((s, l), v) in all.iter().zip(live).zip(g) {
                if !s.thin || (fine && !s.o.fine) {
                    continue;
                }
                match (l.res(), v.res()) {
                    (Some(a), Some(b)) => {
                        both.0 += 1.0 / GRIDS;
                        both.1 += a.pnl / GRIDS;
                        both.2 += b.pnl / GRIDS;
                    }
                    (Some(a), None) => {
                        missed.0 += 1.0 / GRIDS;
                        missed.1 += a.pnl / GRIDS;
                    }
                    (None, Some(b)) => {
                        new.0 += 1.0 / GRIDS;
                        new.1 += b.pnl / GRIDS;
                    }
                    (None, None) => {}
                }
            }
            writeln!(
                t,
                "| {set} | {name} | {:.1}, {:+.0}, {:+.0} | {:.1}, {:+.0} | {:.1}, {:+.0} | {:+.0} |",
                both.0,
                both.1,
                both.2,
                missed.0,
                missed.1,
                new.0,
                new.1,
                both.2 - both.1 - missed.1 + new.1
            )?;
        }
    }
    Ok(t)
}

/// (f): of the thin lots live stops whose far stop is further, what the price does after live's stop, inside the position's 10 s.
fn come_back(all: &[Send], live: &[Got]) -> Result<String> {
    let mut t = String::from("\n## (f): thin lots stopped in live whose far stop is further (a grid; within 10 s of the fill)\n\n| set | stopped in live | far stop further | back to our price before the far stop | reach the far stop first | neither | of them live $ |\n|---|---|---|---|---|---|---|\n");
    for (set, fine) in [("fine", true), ("every", false)] {
        let mut n = [0.0_f64; 5];
        let mut usd = 0.0;
        for (s, g) in all.iter().zip(live) {
            let Some(r) = g.res() else { continue };
            if !s.thin || (fine && !s.o.fine) || r.stop_ms.is_none() {
                continue;
            }
            n[0] += 1.0 / GRIDS;
            let base = send_of(&s.o, 4)?;
            let far = far_stop(&base, s.v.depth);
            if far <= base.d + 1e-12 {
                continue;
            }
            n[1] += 1.0 / GRIDS;
            usd += r.pnl / GRIDS;
            let (near_px, far_px) = (base.stop(), base.e * (1.0 - base.sd * far));
            let end = r.t_fill + 10_000;
            let mut touched = false;
            let mut what = 4;
            for p in s.x.iter().filter(|p| p.t >= r.t_fill && p.t <= end) {
                if base.sd * (p.p - far_px) <= 0.0 {
                    what = 3;
                    break;
                }
                if touched && base.sd * (p.p - base.e) >= 0.0 {
                    what = 2;
                    break;
                }
                touched |= base.sd * (p.p - near_px) <= 0.0;
            }
            if let Some(c) = n.get_mut(what) {
                *c += 1.0 / GRIDS;
            }
        }
        let [stopped, further, back, reached, neither] = n;
        writeln!(t, "| {set} | {stopped:.1} | {further:.1} | {back:.1} | {reached:.1} | {neither:.1} | {usd:+.0} |")?;
    }
    Ok(t)
}
