//! Item 1: the moments a lot is first `k` stops ahead while its colour still holds, and the price's way from there to the lot's
//! real end. No $ of a row.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use alpha::wickentry::tape::{CoinTape, DAY_MS};
use anyhow::{anyhow, Context, Result};

use super::super::super::levers::Rng;
use super::super::super::read::{Cell, Range};
use super::super::super::Args;
use super::super::versions::third;
use super::super::{dealt, prepare, Prep, CAP};
use super::tape::{slip, walked, Books, Prints};
use crate::exit_ahead::orders::{MAKER, TAKER};
use crate::fastturn::load;
use crate::riskset::lots::HOUR_MS;

/// The points, stops ahead of the entry.
pub(super) const POINTS: [f64; 4] = [0.5, 1.0, 1.5, 2.0];
const DRAWS: usize = 4_000;
const BLOCK: i64 = 3;

/// One lot at one point.
#[derive(Clone, Copy, Default)]
pub(super) struct Got {
    /// the arrival's moment and the print of the add's side there
    arrive: i64,
    print: f64,
    /// of the book at the arrival (`None` = none): bid, ask, age; the engine's walk through it; its own depth slip from its top
    book: Option<At>,
    /// the lot's own exit price, and the added part's change of it by its own walk (share of the price, `None` = no book)
    exit: f64,
    exit_delta: Option<f64>,
    fee_out: f64,
    /// the price came back to the entry before the lot's end
    back: bool,
    /// the first order's third was already sold, in part or whole
    taken: bool,
    /// the point's level, and a print stood beyond it after the arrival: a post-only limit there is filled
    level: f64,
    filled: bool,
}

/// The book at an add's arrival.
#[derive(Clone, Copy)]
struct At {
    bid: f64,
    ask: f64,
    age: i64,
    /// the engine's rule: walked through the book, never better than the print
    engine: f64,
    /// the mean price of the walk from the book's own top, against that top, a share >= 0
    slip: f64,
}

/// The lot's own exit price, from its stored net (fees on the entry's money), and the fee of that way out.
pub(super) fn way_out(cell: &Cell, p: &Prep) -> (f64, f64) {
    let l = &p.lot;
    let limit = cell
        .reads
        .get(p.at)
        .is_some_and(|r| r.filled && r.stop.is_some());
    let fee = if limit { MAKER } else { TAKER };
    let price = l.p_in * (1.0 + f64::from(l.sd) * (l.net + MAKER + fee));
    (price, fee)
}

/// Coins of the first order still held at its exit.
fn left(p: &Prep) -> f64 {
    let all = p.size.min(CAP) / p.lot.p_in;
    let sold = p.take.as_ref().map_or(0.0, |(_, share, quals)| {
        quals
            .iter()
            .filter(|q| q.0 < p.lot.t_out)
            .map(|q| q.1)
            .sum::<f64>()
            .min(all * share)
    });
    all - sold
}

fn lot(x: &Prints, books: &mut Books, cell: &Cell, p: &Prep) -> Result<[Option<Got>; 4]> {
    let l = &p.lot;
    let sd = f64::from(l.sd);
    let dist = (l.p_in - l.stop_px).abs();
    let (exit, fee_out) = way_out(cell, p);
    let mut out = [None; 4];
    for (slot, k) in out.iter_mut().zip(POINTS) {
        let Some(t) = x.first(l.t_in, i64::MAX, l.p_in + sd * k * dist, sd) else {
            continue;
        };
        let arrive = t + 2 * l.flight;
        if arrive >= l.t_out {
            continue;
        }
        let buys = l.sd > 0;
        let print = x.side_at(arrive, buys).context("no print at the arrival")?;
        let add = p.size.min(CAP) / l.p_in;
        let book = books.at(arrive)?.map(|b| At {
            bid: b.bid,
            ask: b.ask,
            age: b.age,
            engine: walked(&b, buys, add, print),
            slip: slip(&b, buys, add),
        });
        let held = left(p);
        let out_print = x.side_at(l.t_out, !buys).context("no print at the exit")?;
        let exit_delta = books.at(l.t_out)?.map(|b| {
            let one = walked(&b, !buys, held, out_print);
            let two = walked(&b, !buys, held + add, out_print);
            // the added coins' own price is what they add to the order's money
            let marginal = (two * (held + add) - one * held) / add;
            (marginal - one) / one
        });
        let from = x.t.partition_point(|&u| u <= arrive);
        let back = (from..x.t.len())
            .take_while(|&i| x.t.get(i).is_some_and(|&u| u < l.t_out))
            .any(|i| x.p.get(i).is_some_and(|&q| sd * (q - l.p_in) <= 0.0));
        let taken = p
            .take
            .as_ref()
            .is_some_and(|(_, _, q)| q.first().is_some_and(|q| q.0 < arrive));
        let level = l.p_in + sd * k * dist;
        // the lot's own stop cancels the resting add
        let stop = x
            .first(l.t_in, l.t_out, l.stop_px, -sd)
            .map_or(l.t_out, |u| (u + 2 * l.flight).min(l.t_out));
        let filled = !x
            .post(sd, level, l.step, (arrive, l.flight, stop), add)
            .is_empty();
        *slot = Some(Got {
            arrive,
            print,
            book,
            level,
            filled,
            exit,
            exit_delta,
            fee_out,
            back,
            taken,
        });
    }
    Ok(out)
}

/// Every lot of `preps` in its order.
pub(super) fn read(
    a: &Args,
    r: &Range,
    cell: &Cell,
    preps: &[Prep],
) -> Result<Vec<[Option<Got>; 4]>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, p) in preps.iter().enumerate() {
        by.entry(p.lot.coin.as_str()).or_default().push(i);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let end = (r.last + 1) * DAY_MS;
    let store = r.work.join("store");
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, store) = (&coins, &store);
                scope.spawn(move || -> Result<Vec<(usize, [Option<Got>; 4])>> {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, r.last);
                        let mut books = Books::new(store, coin);
                        let mut list = list.clone();
                        list.sort_by_key(|&i| preps.get(i).map_or(0, |p| p.lot.t_in));
                        for i in list {
                            let Some(p) = preps.get(i) else { continue };
                            let l = &p.lot;
                            x.read(&mut tape, l.t_in - 1_000, (l.t_out + 1).min(end));
                            got.push((i, lot(&x, &mut books, cell, p)?));
                        }
                    }
                    Ok(got)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![[None; 4]; preps.len()];
    for (i, m) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = m;
        }
    }
    Ok(out)
}

fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (mut sum, mut n) = (0.0, 0.0);
    for x in v {
        sum += x;
        n += 1.0;
    }
    sum / f64::max(n, 1.0)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// The mean of the worst quarter, 0 of nothing.
fn worst_quarter(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len().div_ceil(4);
    mean(v.into_iter().rev().take(n))
}

/// What a book costs beyond the print at the adds of one range where there is none: the worst quarter of the engine's rule, of the
/// book's own slip and of the exit's added part.
#[derive(Clone, Copy, Default)]
pub(super) struct Gap {
    pub engine: f64,
    pub slip: f64,
    pub exit: f64,
}

/// The gaps of one range from its adds' books.
pub(super) fn gap_of(mine: &[(&Prep, &[Option<Got>; 4])]) -> Gap {
    let all = || {
        mine.iter()
            .flat_map(|(p, g)| g.iter().flatten().map(move |g| (*p, g)))
    };
    Gap {
        engine: worst_quarter(
            all()
                .filter_map(|(p, g)| {
                    let sd = f64::from(p.lot.sd);
                    g.book
                        .map(|b| sd * (b.engine - (g.print + sd * 2.0 * p.lot.step)) / g.print)
                })
                .collect(),
        )
        .max(0.0),
        slip: worst_quarter(all().filter_map(|(_, g)| g.book.map(|b| b.slip)).collect()),
        exit: worst_quarter(
            all()
                .filter_map(|(p, g)| g.exit_delta.map(|d| -f64::from(p.lot.sd) * d))
                .collect(),
        )
        .max(0.0),
    }
}

/// The added part's net from `entry` with the fee `fee_in`, the lot's own way out with the added coins' own walk.
fn net(p: &Prep, g: &Got, gap: Gap, entry: f64, fee_in: f64) -> f64 {
    let sd = f64::from(p.lot.sd);
    let exit = g.exit * (1.0 + g.exit_delta.unwrap_or(-sd * gap.exit));
    sd * (exit / entry - 1.0) - fee_in - g.fee_out * exit / entry
}

/// The arrival print to the lot's exit price, and the added part's net as a taker three ways: the print and the fees alone; the
/// print worse by the book's own depth slip; the engine's walk of the stored book.
fn ways(p: &Prep, g: &Got, gap: Gap) -> [f64; 4] {
    let l = &p.lot;
    let sd = f64::from(l.sd);
    let two = g.print + sd * 2.0 * l.step;
    let slip = g.book.map_or(gap.slip, |b| b.slip);
    let engine = g.book.map_or(two * (1.0 + sd * gap.engine), |b| b.engine);
    [
        sd * (g.exit / g.print - 1.0),
        sd * (g.exit / g.print - 1.0) - TAKER - g.fee_out,
        net(p, g, gap, g.print * (1.0 + sd * slip), TAKER),
        net(p, g, gap, engine, TAKER),
    ]
}

/// The book stands behind the tape: a buyer's print under the bid (a seller's over the ask) by over 0.2 %.
fn behind(p: &Prep, g: &Got) -> Option<bool> {
    g.book.map(|b| {
        if p.lot.sd > 0 {
            b.bid / g.print - 1.0 > 0.002
        } else {
            1.0 - b.ask / g.print > 0.002
        }
    })
}

/// The 5 - 95 % band of the mean of `v` = (3-day block, value) under 4 000 redraws of the blocks.
fn band(v: &[(usize, f64)], blocks: usize) -> (f64, f64) {
    let mut by = vec![(0.0, 0.0); blocks.max(1)];
    for &(b, x) in v {
        if let Some(s) = by.get_mut(b.min(blocks.saturating_sub(1))) {
            s.0 += x;
            s.1 += 1.0;
        }
    }
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut sum, mut n) = (0.0, 0.0);
            for _ in 0..by.len() {
                let s = by.get(r.below(by.len())).copied().unwrap_or((0.0, 0.0));
                sum += s.0;
                n += s.1;
            }
            sum / f64::max(n, 1.0)
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let at = |q: usize| draws.get(draws.len() * q / 100).copied().unwrap_or(0.0);
    (at(5), at(95))
}

type Side = (&'static str, fn(&Prep) -> bool);
const SIDES: [Side; 4] = [
    ("all", |_| true),
    ("long", |p| p.lot.sd > 0),
    ("short", |p| p.lot.sd < 0),
    ("still long", |p| p.line && p.lot.sd > 0),
];

pub(in super::super::super) fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    let row = third();
    let mut out = String::from(
        "range\tk\tside\tlots_dealt\treach\treach_pct\tback_to_entry_pct\ttake_sold_pct\tway_pct\tway_stops\tway_p5\tway_p95\tfees_net_pct\tfees_p5\tfees_p95\tslip_net_pct\tslip_p5\tslip_p95\tbook_net_pct\tbook_p5\tbook_p95\tpost_filled_pct\tpost_way_pct\tpost_net_pct\tpost_p5\tpost_p95\thalf_spread_bps\tslip_median_bps\tbook_behind_pct\tentry_book_pct\texit_book_pct\n",
    );
    let mut gaps = String::from("range\tengine_gap_bps\tslip_gap_bps\texit_gap_bps\n");
    let mut dump = String::from(
        "range\tgrid\tcoin\tsd\tk\tarrive\tp_in\tprint\tengine\tslip\tbid\task\tage\texit\texit_delta\tsize\tstop_share\tline\n",
    );
    for r in ranges {
        let cell = r
            .cell(a.flights.first().copied().unwrap_or(4), row.near, false)
            .context("cell")?;
        let preps = prepare(cell, &row, false);
        let taken: HashSet<usize> = dealt(&preps, 1.0)
            .iter()
            .map(|t| std::ptr::from_ref(t.l).addr())
            .collect();
        let got = read(a, r, cell, &preps)?;
        let mine: Vec<(&Prep, &[Option<Got>; 4])> = preps
            .iter()
            .zip(&got)
            .filter(|(p, _)| taken.contains(&std::ptr::from_ref(&p.lot).addr()))
            .collect();
        let gap = gap_of(&mine);
        let _ = writeln!(
            gaps,
            "{}\t{:.1}\t{:.1}\t{:.1}",
            r.name,
            gap.engine * 1e4,
            gap.slip * 1e4,
            gap.exit * 1e4
        );
        for (p, g) in &mine {
            let l = &p.lot;
            for (k, g) in POINTS.iter().zip(g.iter()) {
                let Some(g) = g else { continue };
                let b = g.book.unwrap_or(At {
                    bid: 0.0,
                    ask: 0.0,
                    age: -1,
                    engine: 0.0,
                    slip: 0.0,
                });
                let _ = writeln!(
                    dump,
                    "{}\t{}\t{}\t{}\t{k}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    r.name,
                    l.grid,
                    l.coin,
                    l.sd,
                    g.arrive,
                    l.p_in,
                    g.print,
                    b.engine,
                    b.slip,
                    b.bid,
                    b.ask,
                    b.age,
                    g.exit,
                    g.exit_delta.unwrap_or(0.0),
                    p.size,
                    l.stop_share(),
                    u8::from(p.line),
                );
            }
        }
        let day = r.name.split('_').next().context("range name")?;
        let first = load::day_of(day.parse()?);
        let blocks = usize::try_from((r.last - first + 1 + BLOCK - 1) / BLOCK)?;
        let block = |p: &Prep| {
            let day = (p.lot.t_in + 4 * HOUR_MS).div_euclid(DAY_MS) - first;
            usize::try_from(day.max(0) / BLOCK).unwrap_or(0)
        };
        for (j, k) in POINTS.iter().enumerate() {
            for (side, keep) in SIDES {
                let of: Vec<_> = mine.iter().filter(|(p, _)| keep(p)).collect();
                let at: Vec<(&Prep, Got)> = of
                    .iter()
                    .filter_map(|(p, g)| g.get(j).copied().flatten().map(|g| (*p, g)))
                    .collect();
                let four: Vec<[f64; 4]> = at.iter().map(|(p, g)| ways(p, g, gap)).collect();
                // mean and band of one value of every lot, %
                let told = |v: Vec<(usize, f64)>| {
                    let (lo, hi) = band(&v, blocks);
                    format!("{:.3}\t{lo:.3}\t{hi:.3}", mean(v.iter().map(|x| x.1)))
                };
                let nth = |i: usize| {
                    told(
                        at.iter()
                            .zip(&four)
                            .map(|((p, _), w)| (block(p), 100.0 * w.get(i).copied().unwrap_or(0.0)))
                            .collect(),
                    )
                };
                let way_pct = mean(four.iter().map(|w| 100.0 * w[0]));
                let way_stops = mean(
                    at.iter()
                        .zip(&four)
                        .map(|((p, _), w)| w[0] / p.lot.stop_share()),
                );
                let way = nth(0);
                let way_band = way.split_once('\t').map_or("", |x| x.1);
                let posted: Vec<(&Prep, Got)> =
                    at.iter().filter(|(_, g)| g.filled).copied().collect();
                let post_way = mean(
                    posted
                        .iter()
                        .map(|(p, g)| 100.0 * f64::from(p.lot.sd) * (g.exit / g.level - 1.0)),
                );
                let post = told(
                    posted
                        .iter()
                        .map(|(p, g)| (block(p), 100.0 * net(p, g, gap, g.level, MAKER)))
                        .collect(),
                );
                let share = |f: &dyn Fn(&Got) -> bool| {
                    100.0 * mean(at.iter().map(|(_, g)| f64::from(u8::from(f(g)))))
                };
                let half_spread = median(
                    at.iter()
                        .filter_map(|(_, g)| g.book)
                        .map(|b| 1e4 * (b.ask - b.bid) / (b.ask + b.bid))
                        .collect(),
                );
                let slip = median(
                    at.iter()
                        .filter_map(|(_, g)| g.book)
                        .map(|b| 1e4 * b.slip)
                        .collect(),
                );
                let stale = 100.0
                    * mean(
                        at.iter()
                            .filter_map(|(p, g)| behind(p, g))
                            .map(|x| f64::from(u8::from(x))),
                    );
                let n = |x: usize| f64::from(u32::try_from(x).unwrap_or(u32::MAX)) / 4.0;
                let _ = writeln!(
                    out,
                    "{}\t{k}\t{side}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{way_pct:.3}\t{way_stops:.3}\t{way_band}\t{}\t{}\t{}\t{:.1}\t{post_way:.3}\t{post}\t{half_spread:.1}\t{slip:.1}\t{stale:.1}\t{:.1}\t{:.1}",
                    r.name,
                    n(of.len()),
                    n(at.len()),
                    100.0 * n(at.len()) / f64::max(n(of.len()), 0.25),
                    share(&|g| g.back),
                    share(&|g| g.taken),
                    nth(1),
                    nth(2),
                    nth(3),
                    share(&|g| g.filled),
                    share(&|g| g.book.is_some()),
                    share(&|g| g.exit_delta.is_some()),
                );
            }
        }
    }
    for (name, text) in [("count.tsv", &out), ("gaps.tsv", &gaps)] {
        std::fs::write(a.out.join(name), text).with_context(|| name)?;
        print!("== {name}\n{text}");
    }
    std::fs::write(a.out.join("adds-dump.tsv"), dump).context("adds-dump.tsv")?;
    Ok(())
}
