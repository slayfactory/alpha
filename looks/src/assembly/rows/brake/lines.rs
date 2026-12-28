//! H-635 B: the line at which the robot is switched off. One grid = one 500 $ deposit and one reading; its stick is one lot.

use std::collections::HashMap;
use std::fmt::Write as _;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::DAY_MS;
use anyhow::{Context, Result};

use super::super::super::read::Range;
use super::super::super::{Args, Span};
use super::{count, on_threads, rng, version4};
use crate::fastturn::load;
use crate::riskset::lots::HOUR_MS;
use crate::riskset::money::GRIDS;

const DRAWS: usize = 4_000;
/// The checkpoints: every 10 lots to 1 000, and 7, 14, 30 days.
const STEP: usize = 10;
const MOST: usize = 1_000;
const DAYS: [i64; 3] = [7, 14, 30];
const SHOWN: [usize; 5] = [20, 50, 100, 200, 300];
const BLOCK: i64 = 3;
/// The share of the backtest's fills the queue robot keeps.
const FILLS: f64 = 0.7;
const FAST_MS: i64 = 13;
const FEES: f64 = crate::exit_ahead::orders::MAKER + crate::exit_ahead::orders::TAKER;
const SIDES: [&str; 3] = ["all", "long", "short"];

const F: usize = 7;
const FIGURES: [&str; F] = [
    "usd",
    "fall_pct",
    "losing_run",
    "slip_pct",
    "won_pct",
    "stopped_13ms_pct",
    "filled_pct",
];

/// Which side of a figure is bad: -1 low, 1 high, 0 either.
const BAD: [i8; F] = [-1, 1, 1, 1, -1, 0, -1];

#[derive(Clone, Copy)]
struct Closed {
    pnl: f64,
    stopped: bool,
    fast: bool,
    /// % of price beyond the stop, of a stopped lot
    slip: f64,
}

/// One sent order: its day in the block, side, whether it filled, whether that fill won, the version-4 lot it made.
#[derive(Clone, Copy)]
struct Event {
    day: i64,
    send: i64,
    long: bool,
    filled: bool,
    winner: bool,
    lot: Option<Closed>,
}

/// One range's events of one grid by 3-day block.
struct Blocks {
    blocks: Vec<Vec<Event>>,
    days: usize,
}

fn events(span: &Span, r: &Range, flight: i64, grid: u32) -> Result<Blocks> {
    let (cell, prep) = version4(r, flight)?;
    let c = &cell.study.cases;
    let first = load::day_of(span.from);
    let days = usize::try_from(load::day_of(span.to) - first + 1)?;
    // every filled lot of the cell: did it win
    let mut won: HashMap<(String, i8, i64), bool> = c
        .lots
        .iter()
        .filter(|l| l.grid == grid)
        .map(|l| ((l.coin.clone(), l.sd.signum(), l.t_arrive), l.net > 0.0))
        .collect();
    // version 4's lots, dealt
    let dealt = super::super::dealt(&prep, 1.0);
    let mut mine: HashMap<(String, i8, i64), Closed> = HashMap::new();
    let by_lot: HashMap<(u32, &str, i8, i64), usize> = prep
        .iter()
        .map(|p| {
            (
                (p.lot.grid, p.lot.coin.as_str(), p.lot.sd, p.lot.t_in),
                p.at,
            )
        })
        .collect();
    for t in dealt.iter().filter(|t| t.l.grid == grid) {
        let at = by_lot
            .get(&(grid, t.l.coin.as_str(), t.l.sd, t.l.t_in))
            .copied()
            .context("a dealt lot without its place")?;
        let (orig, meta) = (
            c.lots.get(at).context("lot")?,
            c.meta.get(at).context("meta")?,
        );
        let stopped = meta.how == 4;
        let slip = 100.0 * (-t.l.net - t.l.stop_share() - FEES).max(0.0);
        let key = (orig.coin.clone(), orig.sd.signum(), orig.t_arrive);
        won.insert(key.clone(), t.pnl > 0.0);
        mine.insert(
            key,
            Closed {
                pnl: t.pnl,
                stopped,
                fast: stopped && orig.t_out - orig.t_in <= FAST_MS,
                slip,
            },
        );
    }
    let mut blocks = vec![Vec::new(); days.div_ceil(3).max(1)];
    let n = blocks.len();
    let mut push = |send: i64, e: Event| {
        let day = ((send + 4 * HOUR_MS).div_euclid(DAY_MS) - first).max(0);
        let b = usize::try_from(day / BLOCK).unwrap_or(0).min(n - 1);
        if let Some(v) = blocks.get_mut(b) {
            v.push(Event {
                day: day % BLOCK,
                ..e
            });
        }
    };
    let (head, lines) = tsv::open(&span.work.join(format!("sn/p{grid}/blow-orders.tsv")))?;
    let at = tsv::places(&head, ["cell", "coin", "sd", "t_order_ms", "gone"])?;
    for line in lines {
        let line = line?;
        let [id, coin, sd, t, gone] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(id)? != cell.id {
            continue;
        }
        let (sd, t) = (tsv::parse::<i8>(sd)?.signum(), tsv::parse::<i64>(t)?);
        let filled = gone == "filled";
        let key = (coin.to_string(), sd, t);
        let lot = filled.then(|| mine.remove(&key)).flatten();
        push(
            t,
            Event {
                day: 0,
                send: t,
                long: sd > 0,
                filled,
                winner: filled && won.get(&key).copied().unwrap_or(false),
                lot,
            },
        );
    }
    println!(
        "events\t{}\t{flight} ms\tgrid {grid}\tversion-4 lots without their order row {}",
        r.name,
        mine.len()
    );
    for ((_, sd, t), lot) in mine {
        push(
            t,
            Event {
                day: 0,
                send: t,
                long: sd > 0,
                filled: true,
                winner: lot.pnl > 0.0,
                lot: Some(lot),
            },
        );
    }
    for b in &mut blocks {
        b.sort_by_key(|e| e.send);
    }
    Ok(Blocks { blocks, days })
}

#[derive(Clone, Copy, Default)]
struct Sum {
    usd: f64,
    top: f64,
    fall: f64,
    run: u32,
    longest: u32,
    lots: usize,
    won: usize,
    stops: usize,
    slip: f64,
    fast: usize,
    orders: usize,
    fills: usize,
}

impl Sum {
    fn order(&mut self, filled: bool) {
        self.orders += 1;
        self.fills += usize::from(filled);
    }

    fn lot(&mut self, l: &Closed) {
        self.usd += l.pnl;
        self.top = self.top.max(self.usd);
        self.fall = self.fall.max(self.top - self.usd);
        self.run = if l.pnl > 0.0 { 0 } else { self.run + 1 };
        self.longest = self.longest.max(self.run);
        self.lots += 1;
        self.won += usize::from(l.pnl > 0.0);
        if l.stopped {
            self.stops += 1;
            self.slip += l.slip;
            self.fast += usize::from(l.fast);
        }
    }

    fn figures(&self) -> [f64; F] {
        let share = |n: usize, of: usize| {
            if of == 0 {
                f64::NAN
            } else {
                100.0 * count(n) / count(of)
            }
        };
        [
            self.usd,
            self.fall / 5.0,
            f64::from(self.longest),
            if self.stops == 0 {
                f64::NAN
            } else {
                self.slip / count(self.stops)
            },
            share(self.won, self.lots),
            share(self.fast, self.lots),
            share(self.fills, self.orders),
        ]
    }
}

/// The checkpoints of a draw, a side: after 10, 20, ... lots, then after each of `DAYS`.
const POINTS: usize = MOST / STEP + DAYS.len();
type Window = Vec<[[f64; F]; 3]>;

/// One redraw: blocks of the pool in random order until every checkpoint is passed. `drop` = the share of winning fills that do
/// not happen.
fn window(pool: &[&Blocks], drop: f64, draw: usize) -> Window {
    let mut r = rng(draw);
    let days: usize = pool.iter().map(|b| b.days).sum();
    let mut out: Window = vec![[[f64::NAN; F]; 3]; POINTS];
    let mut sums = [Sum::default(); 3];
    let mut next = [STEP; 3];
    let mut day_done = 0;
    let mut start = 0_i64;
    // a range with no lot would never end
    for _ in 0..100_000 {
        if next.iter().all(|&n| n > MOST) && day_done == DAYS.len() {
            break;
        }
        // a range by its days, then one of its blocks
        let mut x = r.below(days);
        let Some(range) = pool.iter().find(|b| {
            if x < b.days {
                true
            } else {
                x -= b.days;
                false
            }
        }) else {
            break;
        };
        let Some(block) = range.blocks.get(r.below(range.blocks.len())) else {
            break;
        };
        for e in block {
            while DAYS.get(day_done).is_some_and(|&d| start + e.day >= d) {
                if let Some(o) = out.get_mut(MOST / STEP + day_done) {
                    for (slot, s) in o.iter_mut().zip(&sums) {
                        *slot = s.figures();
                    }
                }
                day_done += 1;
            }
            let missed =
                drop > 0.0 && e.filled && e.winner && count(r.below(1_000_000)) < drop * 1e6;
            let filled = e.filled && !missed;
            let side = if e.long { 1 } else { 2 };
            for k in [0, side] {
                let (Some(s), Some(n)) = (sums.get_mut(k), next.get_mut(k)) else {
                    continue;
                };
                s.order(filled);
                if let Some(l) = e.lot.filter(|_| !missed) {
                    s.lot(&l);
                    if s.lots == *n && *n <= MOST {
                        if let Some(o) = out.get_mut(*n / STEP - 1).and_then(|o| o.get_mut(k)) {
                            *o = s.figures();
                        }
                        *n += STEP;
                    }
                }
            }
        }
        start += BLOCK;
        while DAYS.get(day_done).is_some_and(|&d| start >= d) {
            if let Some(o) = out.get_mut(MOST / STEP + day_done) {
                for (slot, s) in o.iter_mut().zip(&sums) {
                    *slot = s.figures();
                }
            }
            day_done += 1;
        }
    }
    out
}

fn column(draws: &[Window], point: usize, side: usize, figure: usize) -> Vec<f64> {
    let mut v: Vec<f64> = draws
        .iter()
        .filter_map(|d| d.get(point)?.get(side)?.get(figure).copied())
        .filter(|x| x.is_finite())
        .collect();
    v.sort_by(f64::total_cmp);
    v
}

fn at(v: &[f64], permille: usize) -> f64 {
    v.get((v.len() * permille / 1_000).min(v.len().saturating_sub(1)))
        .copied()
        .unwrap_or(f64::NAN)
}

/// The lines only one draw in 20 and one in 100 is worse than: (low, high) each; a side that is not bad is infinite.
fn lines_of(v: &[f64], bad: i8) -> [(f64, f64); 2] {
    let line = |p: usize| match bad {
        -1 => (at(v, p), f64::INFINITY),
        1 => (f64::NEG_INFINITY, at(v, 1_000 - p)),
        _ => (at(v, p / 2), at(v, 1_000 - p / 2)),
    };
    [line(50), line(10)]
}

fn shown(line: (f64, f64), bad: i8) -> String {
    match bad {
        -1 => format!("{:.2}", line.0),
        1 => format!("{:.2}", line.1),
        _ => format!("{:.2} .. {:.2}", line.0, line.1),
    }
}

fn label(point: usize) -> String {
    DAYS.get(point.wrapping_sub(MOST / STEP)).map_or_else(
        || format!("{} lots", (point + 1) * STEP),
        |d| format!("{d} days"),
    )
}

/// One checkpoint: a side's two lines of every figure.
type SideLines = Vec<Vec<[(f64, f64); 2]>>;

/// The robots: the backtest, its 8 ms, and the queue that drops winners.
const ROBOTS: [&str; 3] = [
    "4 ms backtest",
    "8 ms",
    "70 % of the fills, winners missing",
];

pub(super) fn run(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    slow_spans: &[Span],
    slow: &[Range],
) -> Result<()> {
    // a range, a grid
    let mut fast_events = Vec::new();
    let mut slow_events = Vec::new();
    for (((span, r), late_span), s) in spans.iter().zip(ranges).zip(slow_spans).zip(slow) {
        let mut quick = Vec::new();
        let mut late = Vec::new();
        for g in GRIDS {
            quick.push(events(span, r, 4, g)?);
            late.push(events(late_span, s, 8, g)?);
        }
        fast_events.push(quick);
        slow_events.push(late);
    }
    let pools: [(String, Vec<usize>); 3] = [
        (ranges.first().context("a range")?.name.clone(), vec![0]),
        (ranges.get(1).context("a range")?.name.clone(), vec![1]),
        (String::from("both"), vec![0, 1]),
    ];
    let mut table = String::from("range\tside\twindow\tfigure\tline_1in20\tline_1in100\tmedian\n");
    let mut detect = String::from(
        "range\trobot\tfigure\tlots_for_half\tlots_for_80\tcalled_at_100_pct\tcalled_at_300_pct\n",
    );
    for (name, of) in &pools {
        // per robot and grid: the checkpoints of every draw
        let mut lines = vec![vec![vec![[0.0_f64; 3]; F]; 3]; POINTS];
        let mut shown_lines: Vec<SideLines> = vec![vec![vec![[(0.0, 0.0); 2]; F]; 3]; POINTS];
        // rate[robot - 1][point][figure], the mean of the grids
        let mut rate = vec![vec![[0.0_f64; F]; POINTS]; 2];
        for (g, _) in GRIDS.iter().enumerate() {
            let quick: Vec<&Blocks> = of
                .iter()
                .filter_map(|&i| fast_events.get(i)?.get(g))
                .collect();
            let late: Vec<&Blocks> = of
                .iter()
                .filter_map(|&i| slow_events.get(i)?.get(g))
                .collect();
            let all: Vec<&Event> = quick
                .iter()
                .flat_map(|b| b.blocks.iter().flatten())
                .collect();
            let filled = all.iter().filter(|e| e.filled).count();
            let winners = all.iter().filter(|e| e.filled && e.winner).count();
            let drop = ((1.0 - FILLS) * count(filled) / count(winners).max(1.0)).min(1.0);
            println!("queue\t{name}\tgrid {g}\tfills {filled}\twinners {winners}\tdropped share of winners {drop:.3}");
            let base = on_threads(a.threads, DRAWS, |d| window(&quick, 0.0, d))?;
            let robots = [
                on_threads(a.threads, DRAWS, |d| window(&late, 0.0, d + DRAWS))?,
                on_threads(a.threads, DRAWS, |d| window(&quick, drop, d + 2 * DRAWS))?,
            ];
            for point in 0..POINTS {
                for side in 0..3 {
                    for (figure, &bad) in BAD.iter().enumerate() {
                        let v = column(&base, point, side, figure);
                        let found = lines_of(&v, bad);
                        if let Some(x) = shown_lines
                            .get_mut(point)
                            .and_then(|p| p.get_mut(side))
                            .and_then(|s| s.get_mut(figure))
                        {
                            for (o, f) in x.iter_mut().zip(found) {
                                if bad != 1 {
                                    o.0 += f.0 / 4.0;
                                }
                                if bad != -1 {
                                    o.1 += f.1 / 4.0;
                                }
                            }
                        }
                        if let Some(x) = lines
                            .get_mut(point)
                            .and_then(|p| p.get_mut(side))
                            .and_then(|s| s.get_mut(figure))
                        {
                            x[0] += at(&v, 500) / 4.0;
                        }
                        if side != 0 {
                            continue;
                        }
                        let (low, high) = found[0];
                        for (k, robot) in robots.iter().enumerate() {
                            let w = column(robot, point, 0, figure);
                            let called = w.iter().filter(|&&x| x < low || x > high).count();
                            if let Some(x) = rate
                                .get_mut(k)
                                .and_then(|r| r.get_mut(point))
                                .and_then(|p| p.get_mut(figure))
                            {
                                *x += count(called) / count(w.len()).max(1.0) / 4.0;
                            }
                        }
                    }
                }
            }
        }
        for point in 0..POINTS {
            let lots = (point + 1) * STEP;
            if point < MOST / STEP && !SHOWN.contains(&lots) {
                continue;
            }
            for (side, word) in SIDES.iter().enumerate() {
                for (figure, figure_name) in FIGURES.iter().enumerate() {
                    let Some(x) = shown_lines
                        .get(point)
                        .and_then(|p| p.get(side))
                        .and_then(|s| s.get(figure))
                    else {
                        continue;
                    };
                    let bad = BAD.get(figure).copied().unwrap_or(0);
                    let mid = lines
                        .get(point)
                        .and_then(|p| p.get(side))
                        .and_then(|s| s.get(figure))
                        .map_or(f64::NAN, |x| x[0]);
                    let _ = writeln!(
                        table,
                        "{name}\t{word}\t{}\t{figure_name}\t{}\t{}\t{mid:.2}",
                        label(point),
                        shown(x[0], bad),
                        shown(x[1], bad)
                    );
                }
            }
        }
        for (k, per_point) in rate.iter().enumerate() {
            for (figure, figure_name) in FIGURES.iter().enumerate() {
                let get = |p: usize| {
                    per_point
                        .get(p)
                        .and_then(|x| x.get(figure))
                        .copied()
                        .unwrap_or(0.0)
                };
                // the fewest lots from which the share of draws called stays at or above `share` up to `MOST`
                let first = |share: f64| {
                    let from = (0..MOST / STEP)
                        .rev()
                        .find(|&p| get(p) < share)
                        .map_or(0, |p| p + 1);
                    if from >= MOST / STEP {
                        format!("> {MOST}")
                    } else {
                        format!("{}", (from + 1) * STEP)
                    }
                };
                let _ = writeln!(
                    detect,
                    "{name}\t{}\t{figure_name}\t{}\t{}\t{:.1}\t{:.1}",
                    ROBOTS.get(k + 1).copied().unwrap_or(""),
                    first(0.5),
                    first(0.8),
                    100.0 * get(100 / STEP - 1),
                    100.0 * get(300 / STEP - 1)
                );
            }
        }
    }
    for (file, body) in [("lines.tsv", &table), ("detect.tsv", &detect)] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    Ok(())
}
