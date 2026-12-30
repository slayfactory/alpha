//! H-635 (`kb/task/TK-1125/brake.md`): the brake on version 4's size after losses, and the line at which the robot is switched off.
//! Owner: «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард».

pub(in crate::assembly) mod cell;
pub(in crate::assembly) mod gas;
mod launch;
mod lines;
mod quota;
pub(in crate::assembly) mod road;
pub(in crate::assembly) mod sim;
pub(in crate::assembly) mod tail;

use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};
use chrono::Datelike;

use self::sim::{deal, Dealt, Lot1, Rule, FULL, HALF};
use super::super::read::{Cell, Range};
use super::super::{Args, Span};
use super::versions::{reward, third};
use super::{losing_run, prepare, Prep, CAP};
use crate::assembly::levers::Rng;
use crate::fastturn::load;
use crate::fastturn::money::stats;
use crate::riskset::lots::HOUR_MS;
use crate::riskset::money::{taking, Trade, GRIDS};

const DEPOSIT: f64 = 500.0;
const DRAWS: usize = 4_000;
const DEALS: usize = 500;
const DEAL_DRAWS: usize = 1_000;
const BLOCK: i64 = 3;
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// (name, the rule, halves or skips)
const BRAKES: [(&str, Rule<'static>); 4] = [
    (
        "a1 half from 4 %",
        Rule::Half {
            on: 20.0,
            off: 10.0,
        },
    ),
    (
        "a2 half from 6 %",
        Rule::Half {
            on: 30.0,
            off: 15.0,
        },
    ),
    ("a3 none from 4 %", Rule::Stop { on: 20.0 }),
    ("a4 none from 6 %", Rule::Stop { on: 30.0 }),
];
const SIDES: [(i8, &str); 3] = [(0, "all"), (1, "long"), (-1, "short")];

fn count(n: usize) -> f64 {
    f64_from_i64(i64::try_from(n).unwrap_or(0))
}

fn rng(k: usize) -> Rng {
    Rng(u64::try_from(k + 1).unwrap_or(1).wrapping_mul(SEED) | 1)
}

/// One grid's version-4 lots, in the order `granted` takes them, and the blocks of days they sit in.
struct Grid {
    /// places in the range's `prep`
    at: Vec<usize>,
    lots: Vec<Lot1>,
    /// the lots of each 3-day block
    blocks: Vec<Vec<usize>>,
}

struct Book<'a> {
    name: String,
    cell: &'a Cell,
    prep: Vec<Prep>,
    grids: Vec<Grid>,
    blocks: usize,
}

fn version4(r: &Range, flight: i64) -> Result<(&Cell, Vec<Prep>)> {
    let row = third();
    let cell = r
        .cell(flight, row.near, false)
        .with_context(|| format!("{}: no cell at {flight} ms", r.name))?;
    Ok((cell, prepare(cell, &row, false)))
}

/// The lot sent at `size x factor`.
pub(in crate::assembly) fn traded(p: &Prep, factor: f64) -> Trade<'_> {
    let size = p.size.min(CAP) * factor;
    match &p.take {
        Some((price, share, quals)) => taking(&p.lot, size, *price, *share, quals.iter().copied()),
        None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
    }
}

pub(in crate::assembly) fn lot1(p: &Prep, factors: &[f64]) -> Lot1 {
    Lot1 {
        send: p.lot.send(),
        t_in: p.lot.t_in,
        long: p.lot.sd > 0,
        key: 0,
        coin: 0,
        stick: false,
        big: None,
        size: p.size.min(CAP),
        at: factors
            .iter()
            .map(|&f| {
                let t = traded(p, f);
                (f, t.pieces.iter().map(|x| (x.t, x.freed, x.pnl)).collect())
            })
            .collect(),
    }
}

fn book<'a>(span: &Span, r: &'a Range, flight: i64, factors: &[f64]) -> Result<Book<'a>> {
    let (cell, prep) = version4(r, flight)?;
    book_of(span, r.name.clone(), cell, prep, factors)
}

/// The book of any list of version-4 lots on a range's days.
fn book_of<'a>(
    span: &Span,
    name: String,
    cell: &'a Cell,
    prep: Vec<Prep>,
    factors: &[f64],
) -> Result<Book<'a>> {
    let first = load::day_of(span.from);
    let days = usize::try_from(load::day_of(span.to) - first + 1)?;
    let blocks = days.div_ceil(3).max(1);
    let grids = GRIDS
        .iter()
        .map(|&g| {
            let mut at: Vec<usize> = (0..prep.len())
                .filter(|&i| prep.get(i).is_some_and(|p| p.lot.grid == g))
                .collect();
            at.sort_by(|&a, &b| {
                let key = |i: usize| prep.get(i).map(|p| (p.lot.t_in, p.lot.coin.as_str()));
                key(a).cmp(&key(b))
            });
            let lots: Vec<Lot1> = at
                .iter()
                .filter_map(|&i| prep.get(i))
                .map(|p| lot1(p, factors))
                .collect();
            let mut by = vec![Vec::new(); blocks];
            for (k, l) in lots.iter().enumerate() {
                let day = (l.send + 4 * HOUR_MS).div_euclid(DAY_MS) - first;
                let b = usize::try_from(day.max(0) / BLOCK)
                    .unwrap_or(0)
                    .min(blocks - 1);
                if let Some(v) = by.get_mut(b) {
                    v.push(k);
                }
            }
            Grid {
                at,
                lots,
                blocks: by,
            }
        })
        .collect();
    Ok(Book {
        name,
        cell,
        prep,
        grids,
        blocks,
    })
}

/// The lots of a grid in their own order, unmoved.
fn path(g: &Grid) -> impl Iterator<Item = (usize, i64)> + '_ {
    (0..g.lots.len()).map(|k| (k, 0))
}

/// The lots of one redraw: each block of `seq` moved to its place.
fn redrawn<'a>(g: &'a Grid, seq: &'a [usize]) -> impl Iterator<Item = (usize, i64)> + 'a {
    seq.iter().enumerate().flat_map(move |(place, &b)| {
        let moved =
            (i64::try_from(place).unwrap_or(0) - i64::try_from(b).unwrap_or(0)) * BLOCK * DAY_MS;
        g.blocks
            .get(b)
            .into_iter()
            .flatten()
            .map(move |&k| (k, moved))
    })
}

fn blocks_of(b: &Book<'_>, draw: usize) -> Vec<usize> {
    let mut r = rng(draw);
    (0..b.blocks).map(|_| r.below(b.blocks)).collect()
}

pub(in crate::assembly) fn on_threads<T: Send>(
    threads: usize,
    n: usize,
    f: impl Fn(usize) -> T + Sync,
) -> Result<Vec<T>> {
    let threads = threads.max(1);
    let f = &f;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    (w..n)
                        .step_by(threads)
                        .map(|k| (k, f(k)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow::anyhow!("a replay failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut all: Vec<(usize, T)> = parts.into_iter().flatten().collect();
    all.sort_by_key(|x| x.0);
    Ok(all.into_iter().map(|x| x.1).collect())
}

/// One redraw under one rule: ($, largest fall) of all, long, short - the mean of the grids.
type Draw = [(f64, f64); 3];

fn mean_of(dealt: &[Dealt]) -> Draw {
    let mut out = [(0.0, 0.0); 3];
    for d in dealt {
        for (o, s) in out.iter_mut().zip(&d.sides) {
            o.0 += s.usd / count(dealt.len());
            o.1 += s.fall / count(dealt.len());
        }
    }
    out
}

/// The redraw `seq` under `rules[..]`, one rule a grid; `paper` = the full deposit's pieces are built where the rule reads them.
fn replay(lots: &[Grid], seq: &[usize], rules: &[Rule<'_>]) -> Draw {
    let dealt: Vec<Dealt> = lots
        .iter()
        .zip(rules)
        .map(|(g, rule)| {
            let paper = if matches!(rule, Rule::Stop { .. }) {
                deal(&g.lots, redrawn(g, seq), &Rule::Flat(FULL), &[], true).closed
            } else {
                Vec::new()
            };
            deal(&g.lots, redrawn(g, seq), rule, &paper, false)
        })
        .collect();
    mean_of(&dealt)
}

/// The real path under one rule, a grid each.
fn real(g: &Grid, rule: &Rule<'_>) -> Dealt {
    let paper = if matches!(rule, Rule::Stop { .. }) {
        deal(&g.lots, path(g), &Rule::Flat(FULL), &[], true).closed
    } else {
        Vec::new()
    };
    deal(&g.lots, path(g), rule, &paper, true)
}

/// The trades of the lots the replays took, at their sizes.
fn trades<'a>(b: &'a Book<'_>, lots: &[Grid], dealt: &[Dealt]) -> Vec<Trade<'a>> {
    let mut out = Vec::new();
    for (g, d) in lots.iter().zip(dealt) {
        for &(k, size) in &d.took {
            let factor = g
                .lots
                .get(k)
                .and_then(|l| l.at.get(size))
                .map_or(1.0, |x| x.0);
            if let Some(p) = g.at.get(k).and_then(|&i| b.prep.get(i)) {
                out.push(traded(p, factor));
            }
        }
    }
    out
}

fn total(dealt: &[Dealt]) -> f64 {
    dealt.iter().map(|d| d.sides[0].usd).sum::<f64>() / count(dealt.len())
}

/// The grids with a third size: the flat share `k`.
fn with_flat(b: &Book<'_>, k: f64) -> Vec<Grid> {
    b.grids
        .iter()
        .map(|g| Grid {
            at: g.at.clone(),
            lots: g
                .at
                .iter()
                .filter_map(|&i| b.prep.get(i))
                .map(|p| lot1(p, &[1.0, 0.5, k]))
                .collect(),
            blocks: g.blocks.clone(),
        })
        .collect()
}

/// The flat share of every order at which the deposit makes `usd`.
fn share_for(b: &Book<'_>, usd: f64) -> f64 {
    let (mut low, mut high) = (0.0_f64, 1.0_f64);
    for _ in 0..30 {
        let k = f64::midpoint(low, high);
        let lots = with_flat(b, k);
        let dealt: Vec<Dealt> = lots.iter().map(|g| real(g, &Rule::Flat(2))).collect();
        if total(&dealt) < usd {
            low = k;
        } else {
            high = k;
        }
    }
    high
}

fn over(a: f64, b: f64) -> f64 {
    if b > 0.0 {
        a / b
    } else {
        f64::INFINITY
    }
}

/// The largest fall that one in twenty of the redraws exceeds.
fn bad(draws: &[Draw], side: usize) -> f64 {
    let mut v: Vec<f64> = draws
        .iter()
        .filter_map(|d| d.get(side).map(|x| x.1))
        .collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() * 95 / 100).copied().unwrap_or(f64::NAN)
}

/// (low ms, end ms) of the recovery after each of the three largest falls of a closed path.
fn stretches(closed: &[(i64, f64)]) -> Vec<(i64, i64)> {
    // (depth, the peak, the low's time, the recovery's end)
    let mut falls: Vec<(f64, i64, i64)> = Vec::new();
    let (mut cum, mut top) = (0.0_f64, 0.0_f64);
    let mut open: Option<(f64, i64)> = None;
    for &(t, pnl) in closed {
        cum += pnl;
        if cum >= top {
            if let Some((deep, low)) = open.take() {
                falls.push((deep, low, t));
            }
            top = cum;
            continue;
        }
        if open.is_none_or(|f| top - cum > f.0) {
            open = Some((top - cum, t));
        }
    }
    if let Some((deep, low)) = open {
        falls.push((deep, low, i64::MAX));
    }
    falls.sort_by(|a, b| b.0.total_cmp(&a.0));
    falls.iter().take(3).map(|f| (f.1, f.2)).collect()
}

struct Tables {
    rows: String,
    reading: String,
    stretch: String,
    months: String,
}

/// A row's measures on a side: the real path's, then the redraws'.
fn row_line(out: &mut String, b: &Book<'_>, name: &str, v: &[Trade<'_>], draws: &[Draw]) {
    for (i, (sd, side)) in SIDES.into_iter().enumerate() {
        let part: Vec<Trade<'_>> = v
            .iter()
            .filter(|t| sd == 0 || t.l.sd == sd)
            .cloned()
            .collect();
        let s = stats(&b.cell.study.cases, &part);
        let worst = bad(draws, i);
        let _ = writeln!(
            out,
            "{}\t{name}\t{side}\t{:.2}\t{:.3}\t{:.2}\t{worst:.2}\t{:.3}\t{:.1}\t{:.2}\t{}\t{:.2}",
            b.name,
            100.0 * s.fall / DEPOSIT,
            reward(&part.iter().collect::<Vec<_>>()),
            s.usd,
            s.usd / worst,
            s.won,
            s.worst,
            losing_run(&part),
            s.trades
        );
    }
}

fn months_of(out: &mut String, b: &Book<'_>, name: &str, v: &[Trade<'_>]) {
    for (m, usd) in &stats(&b.cell.study.cases, v).months {
        let _ = writeln!(out, "{}\t{name}\t{}\t{usd:.2}", b.name, m % 100);
    }
}

fn brake(a: &Args, t: &mut Tables, b: &Book<'_>) -> Result<()> {
    let full = Rule::Flat(FULL);
    let base: Vec<Dealt> = b.grids.iter().map(|g| real(g, &full)).collect();
    let base_draws = on_threads(a.threads, DRAWS, |d| {
        replay(&b.grids, &blocks_of(b, d), &[full; 4])
    })?;
    let base_trades = trades(b, &b.grids, &base);
    row_line(&mut t.rows, b, "version 4", &base_trades, &base_draws);
    months_of(&mut t.months, b, "version 4", &base_trades);
    let lows: Vec<Vec<(i64, i64)>> = base.iter().map(|d| stretches(&d.closed)).collect();
    for (name, rule) in BRAKES {
        let dealt: Vec<Dealt> = b.grids.iter().map(|g| real(g, &rule)).collect();
        let draws = on_threads(a.threads, DRAWS, |d| {
            replay(&b.grids, &blocks_of(b, d), &[rule; 4])
        })?;
        let v = trades(b, &b.grids, &dealt);
        row_line(&mut t.rows, b, name, &v, &draws);
        months_of(&mut t.months, b, name, &v);
        // the flat share of the same $
        let k = share_for(b, total(&dealt));
        let flat = with_flat(b, k);
        let flat_dealt: Vec<Dealt> = flat.iter().map(|g| real(g, &Rule::Flat(2))).collect();
        let flat_draws = on_threads(a.threads, DRAWS, |d| {
            replay(&flat, &blocks_of(b, d), &[Rule::Flat(2); 4])
        })?;
        let flat_name = format!("flat share for {name}");
        row_line(
            &mut t.rows,
            b,
            &flat_name,
            &trades(b, &flat, &flat_dealt),
            &flat_draws,
        );
        // the same number of lots cut at random
        let halves = matches!(rule, Rule::Half { .. });
        let cut: Vec<usize> = dealt
            .iter()
            .map(|d| if halves { d.halved } else { d.skipped })
            .collect();
        let usd = total(&dealt);
        let mine = over(usd, bad(&draws, 0));
        let deals = on_threads(a.threads, DEALS, |k| {
            let mut r = rng(k + 1_000_000);
            let chosen: Vec<Vec<Option<usize>>> = b
                .grids
                .iter()
                .zip(&cut)
                .map(|(g, &n)| {
                    let mut order: Vec<usize> = (0..g.lots.len()).collect();
                    let mut out = vec![Some(FULL); g.lots.len()];
                    for i in 0..n.min(order.len()) {
                        let j = i + r.below(order.len() - i);
                        order.swap(i, j);
                        if let Some(x) = order.get(i).and_then(|&x| out.get_mut(x)) {
                            *x = halves.then_some(HALF);
                        }
                    }
                    out
                })
                .collect();
            let rules: Vec<Rule<'_>> = chosen.iter().map(|c| Rule::Chosen(c)).collect();
            let dealt: Vec<Dealt> = b
                .grids
                .iter()
                .zip(&rules)
                .map(|(g, rule)| deal(&g.lots, path(g), rule, &[], false))
                .collect();
            let draws: Vec<Draw> = (0..DEAL_DRAWS)
                .map(|d| replay(&b.grids, &blocks_of(b, d), &rules))
                .collect();
            over(total(&dealt), bad(&draws, 0))
        })?;
        let under = count(deals.iter().filter(|&&x| x < mine).count()) / count(deals.len());
        let paired = count(
            draws
                .iter()
                .zip(&base_draws)
                .filter(|(x, y)| over(x[0].0, x[0].1) > over(y[0].0, y[0].1))
                .count(),
        ) / count(draws.len());
        let _ = writeln!(
            t.reading,
            "{}\t{name}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{:.1}\t{k:.3}\t{:.2}\t{:.2}",
            b.name,
            mine,
            over(total(&base), bad(&base_draws, 0)),
            over(total(&flat_dealt), bad(&flat_draws, 0)),
            100.0 * paired,
            100.0 * under,
            count(cut.iter().sum::<usize>()) / count(cut.len()),
            total(&base) - usd,
        );
        // what the brake leaves out after the three largest falls
        let mut left = [0.0; 3];
        for ((windows, was), now) in lows.iter().zip(&base).zip(&dealt) {
            for (slot, &(from, to)) in left.iter_mut().zip(windows) {
                let inside = |d: &Dealt| -> f64 {
                    d.closed
                        .iter()
                        .filter(|x| x.0 > from && x.0 <= to)
                        .map(|x| x.1)
                        .sum()
                };
                *slot += (inside(was) - inside(now)) / count(base.len());
            }
        }
        let _ = writeln!(
            t.stretch,
            "{}\t{name}\t{:.2}\t{:.2}\t{:.2}",
            b.name, left[0], left[1], left[2]
        );
    }
    Ok(())
}

pub(in crate::assembly) fn run(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    slow_spans: &[Span],
    slow: &[Range],
) -> Result<()> {
    ensure!(
        ranges.len() == 2 && slow.len() == 2,
        "--brake: two ranges and their 8 ms"
    );
    if a.brake_launch {
        return launch::run(a, spans, ranges, slow_spans, slow);
    }
    let books = spans
        .iter()
        .zip(ranges)
        .map(|(s, r)| book(s, r, 4, &[1.0, 0.5]))
        .collect::<Result<Vec<_>>>()?;
    for (span, b) in spans.iter().zip(&books) {
        let dealt: Vec<Dealt> = b.grids.iter().map(|g| real(g, &Rule::Flat(FULL))).collect();
        let usd = total(&dealt);
        let asked = match span.from.month() {
            2 => 4_607.77,
            10 => 1_476.59,
            _ => anyhow::bail!("{}: no gate for this range", b.name),
        };
        ensure!(
            (usd - asked).abs() < 0.02,
            "{}: the replay makes {usd:.2} $, the page's {asked}",
            b.name
        );
        println!("gate\t{}\t{usd:.2}\tholds", b.name);
    }
    let mut t = Tables {
        rows: String::from(
            "range\trow\tside\tfall_pct\trr\tusd\tbad_usd\tusd_per_bad\twon\tworst\tlosing_run\ttrades\n",
        ),
        reading: String::from(
            "range\trow\tusd_per_bad\tversion4\tflat_same_usd\tpaired_over_pct\trandom_under_pct\tflat_share\tlots_cut\tusd_given_up\n",
        ),
        stretch: String::from("range\trow\tafter_fall1_usd\tafter_fall2_usd\tafter_fall3_usd\n"),
        months: String::from("range\trow\tmonth\tusd\n"),
    };
    if a.brake_lines {
        return lines::run(a, spans, ranges, slow_spans, slow);
    }
    for b in &books {
        brake(a, &mut t, b)?;
        println!("brake\t{}\tdone", b.name);
    }
    for (name, body) in [
        ("brake-rows.tsv", &t.rows),
        ("brake-reading.tsv", &t.reading),
        ("brake-stretches.tsv", &t.stretch),
        ("brake-months.tsv", &t.months),
    ] {
        let path = a.out.join(name);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    lines::run(a, spans, ranges, slow_spans, slow)
}
