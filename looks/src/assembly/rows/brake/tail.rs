//! H-636 (`kb/task/TK-1125/delay-tail.md`): the tail of the delay on version 4 with a third. Owner: «типа отработка p99» ·
//! «ну да у нас очевидно считается не avg p99 а терминальный хвост». Lots of stored cells, mixed one by one; no engine.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};
use chrono::Datelike;
use sitecount::brake::LAUNCH;

use super::super::super::read::tail::{count, second, Exit, Tail, FAR, FLIGHTS, SILENT, STOPPED};
use super::super::super::read::{Cell, Range};
use super::super::super::{Args, Span};
use super::super::versions::{third, versions};
use super::super::Row;
use super::sim::{Dealt, Rule, FULL};
use super::{
    bad, blocks_of, book_of, on_threads, prepare, real, replay, reward, total, traded, trades,
    version4, Book, Draw, Prep, DEPOSIT, DRAWS, SIDES,
};
use crate::fastturn::money::stats;
use crate::riskset::money::Trade;

const RULES: [(&str, Rule<'static>); 2] =
    [("no brake", Rule::Flat(FULL)), ("brake", Rule::At(LAUNCH))];
const FACTORS: [f64; 3] = [1.0, 0.5, 0.25];
/// Draws of the flight, of the late lots, and of a silent once in a hundred lots.
const FLIGHT_DRAWS: usize = 24;
const SILENT_DRAWS: usize = 200;
/// The news' lateness, ms, at these shares of the sends (`feed-lateness.md`, last print of the send's ms).
const SHARES: [f64; 8] = [0.0, 0.05, 0.25, 0.5, 0.75, 0.9, 0.99, 1.0];
pub(in crate::assembly) const NEWS: [(&str, [f64; 8]); 2] = [
    ("news autumn", [2.0, 2.4, 3.0, 3.3, 4.0, 7.2, 11.0, 14.0]),
    ("news Feb-Jul", [1.8, 2.4, 2.9, 3.7, 4.6, 6.0, 27.2, 40.0]),
];
/// The order's own way, ms at the middle (one in ten over twice it): NOT measured, an assumption.
const WAYS: [(&str, f64); 3] = [("way 1.5", 1.5), ("way 3", 3.0), ("way 0", 0.0)];
/// The normal's 90th percentile: a way's one in ten over twice the middle.
const Z90: f64 = 1.281_551_565_5;
/// Sends of this many coins in one second are late to 16 ms.
const CROWD: usize = 4;
/// Of 100 lots late: at 8 ms, and at 16.
const LATE_8: f64 = 0.14;
const LATE_16: f64 = 0.04;
/// The rush: prints in the 24 ms to the send.
const RUSH: std::ops::RangeInclusive<u32> = 100..=999;

/// The places of the cells in a range's sources.
const AT_4: usize = 0;
const AT_8: usize = 1;
const AT_16: usize = 2;

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// A number of `[0, 1)` fixed by its parts.
pub(in crate::assembly) fn uniform(parts: &[u64]) -> f64 {
    let h = parts.iter().fold(0, |h, &p| mix(h ^ p));
    count(usize::try_from(h >> 34).unwrap_or(0)) / count(1 << 30)
}

pub(in crate::assembly) fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn word(x: i64) -> u64 {
    u64::try_from(x).unwrap_or(0)
}

pub(in crate::assembly) fn lateness(table: &[f64; 8], u: f64) -> f64 {
    along(&SHARES, table, u)
}

/// The value at share `u`, straight between the table's own points.
fn along(shares: &[f64], table: &[f64], u: f64) -> f64 {
    for (s, v) in shares.windows(2).zip(table.windows(2)) {
        if let ([a, b], [x, y]) = (s, v) {
            if u <= *b {
                return x + (y - x) * (u - a) / (b - a);
            }
        }
    }
    table.last().copied().unwrap_or(0.0)
}

pub(in crate::assembly) fn way(middle: f64, u: f64, v: f64) -> f64 {
    if middle <= 0.0 {
        return 0.0;
    }
    let z = (-2.0 * (1.0 - u).ln()).sqrt() * (std::f64::consts::TAU * v).cos();
    middle * (std::f64::consts::LN_2 / Z90 * z).exp()
}

/// The cell a flight of `ms` takes; between two cells one of them by chance, in proportion.
fn cell_at(ms: f64, u: f64) -> usize {
    let ms = ms.floor();
    if ms < 5.0 {
        AT_4
    } else if ms < 8.0 {
        if u < (ms - 4.0) / 4.0 {
            AT_8
        } else {
            AT_4
        }
    } else if ms < 9.0 {
        AT_8
    } else if ms < 16.0 {
        if u < (ms - 8.0) / 8.0 {
            AT_16
        } else {
            AT_8
        }
    } else {
        AT_16
    }
}

/// One cell's version-4 lots.
struct Source<'a> {
    cell: &'a Cell,
    prep: Vec<Prep>,
}

/// (second of the blow, coin): one stick's lots, on every grid.
type Key = (i64, u64);

impl Source<'_> {
    fn key(&self, p: &Prep) -> Key {
        let at = self.cell.study.cases.meta.get(p.at).map_or(0, |m| m.t_blow);
        (second(at), hash(&p.lot.coin))
    }

    fn how(&self, p: &Prep) -> u8 {
        self.cell.study.cases.meta.get(p.at).map_or(0, |m| m.how)
    }

    fn tail(&self, p: &Prep) -> Option<&Tail> {
        self.cell.reads.get(p.at).and_then(|r| r.tail.as_deref())
    }
}

fn source(r: &Range, flight: i64) -> Result<Source<'_>> {
    let (cell, prep) = version4(r, flight)?;
    Ok(Source { cell, prep })
}

/// The lot with another exit; the resting third takes what printed before it.
fn resold(p: &Prep, e: &Exit) -> Prep {
    let mut out = p.clone();
    out.lot.t_out = e.t;
    out.lot.net = e.net;
    if let Some((_, _, quals)) = &mut out.take {
        quals.clone_from(&e.take);
        quals.retain(|&(t, _)| t < e.t);
    }
    out
}

fn usd(p: &Prep) -> f64 {
    traded(p, 1.0).pnl
}

/// The lots with their stops read at `stop` ms and their colour exits at `colour` ms; and how many the walk had no sale of.
fn legs(s: &Source<'_>, stop: i64, colour: i64) -> (Vec<Prep>, usize) {
    let mut missing = 0;
    let prep = s
        .prep
        .iter()
        .map(|p| {
            let g = if s.how(p) == STOPPED { stop } else { colour };
            if g == s.cell.flight {
                return p.clone();
            }
            let got = FLIGHTS
                .iter()
                .position(|&f| f == g)
                .and_then(|k| s.tail(p)?.flights.get(k)?.as_ref());
            if let Some(e) = got {
                resold(p, e)
            } else {
                missing += 1;
                p.clone()
            }
        })
        .collect();
    (prep, missing)
}

/// Month -> $, the mean of the draws.
type Months = BTreeMap<u32, f64>;

/// A side's measures, the mean of the draws' own.
#[derive(Clone, Copy, Default)]
struct Line {
    fall: f64,
    rr: f64,
    usd: f64,
    bad: f64,
    trades: f64,
}

struct Ground<'a> {
    a: &'a Args,
    span: &'a Span,
    cell: &'a Cell,
    name: String,
}

impl<'a> Ground<'a> {
    fn book(&self, prep: Vec<Prep>) -> Result<Book<'a>> {
        book_of(self.span, self.name.clone(), self.cell, prep, &FACTORS)
    }

    /// The row of these draws under one rule: each measure the mean of the draws, the bad case over all their redraws together.
    fn measure(&self, draws: &[Vec<Prep>], rule: Rule<'_>) -> Result<([Line; 3], Months)> {
        let mut months = Months::new();
        let mut out = [Line::default(); 3];
        let mut redrawn: Vec<Draw> = Vec::new();
        let each = DRAWS / draws.len().max(1);
        let n = count(draws.len().max(1));
        for (k, prep) in draws.iter().enumerate() {
            let b = self.book(prep.clone())?;
            let dealt: Vec<Dealt> = b.grids.iter().map(|g| real(g, &rule)).collect();
            let v = trades(&b, &b.grids, &dealt);
            for (line, (sd, _)) in out.iter_mut().zip(SIDES) {
                let part: Vec<Trade<'_>> = v
                    .iter()
                    .filter(|t| sd == 0 || t.l.sd == sd)
                    .cloned()
                    .collect();
                let s = stats(&self.cell.study.cases, &part);
                line.fall += 100.0 * s.fall / DEPOSIT / n;
                line.rr += reward(&part.iter().collect::<Vec<_>>()) / n;
                line.usd += s.usd / n;
                line.trades += s.trades / n;
                if sd == 0 {
                    for (m, usd) in &s.months {
                        *months.entry(*m).or_default() += usd / n;
                    }
                }
            }
            redrawn.extend(on_threads(self.a.threads, each, |d| {
                replay(&b.grids, &blocks_of(&b, k * each + d), &[rule; 4])
            })?);
        }
        for (i, line) in out.iter_mut().enumerate() {
            line.bad = 100.0 * bad(&redrawn, i) / DEPOSIT;
        }
        Ok((out, months))
    }

    /// [`Ground::row`] with its months written beside.
    fn main_row(
        &self,
        out: &mut String,
        by_month: &mut String,
        name: &str,
        draws: &[Vec<Prep>],
    ) -> Result<[f64; 2]> {
        let made = self.row(out, name, draws)?;
        for (rule_name, rule) in RULES {
            for (m, usd) in &self.measure(draws, rule)?.1 {
                let _ = writeln!(
                    by_month,
                    "{}\t{name}\t{rule_name}\t{m}\t{usd:.1}",
                    self.name
                );
            }
        }
        Ok(made)
    }

    /// Writes the row with and without the brake; gives its $ under each.
    fn row(&self, out: &mut String, name: &str, draws: &[Vec<Prep>]) -> Result<[f64; 2]> {
        let mut made = [0.0; 2];
        eprintln!("row\t{}\t{name}", self.name);
        for ((rule_name, rule), made) in RULES.into_iter().zip(&mut made) {
            let (lines, _) = self.measure(draws, rule)?;
            for (l, (_, side)) in lines.iter().zip(SIDES) {
                let _ = writeln!(
                    out,
                    "{}\t{name}\t{rule_name}\t{side}\t{:.2}\t{:.3}\t{:.1}\t{:.2}\t{:.1}",
                    self.name, l.fall, l.rr, l.usd, l.bad, l.trades
                );
            }
            *made = lines[0].usd;
        }
        Ok(made)
    }
}

/// The lots of one draw: every source gives the lots of the sticks that drew its cell.
fn drawn(sources: &[&Source<'_>], cell_of: impl Fn(Key) -> usize) -> Vec<Prep> {
    sources
        .iter()
        .enumerate()
        .flat_map(|(at, s)| {
            s.prep
                .iter()
                .filter(|p| cell_of(s.key(p)) == at)
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Seconds in which [`CROWD`] coins or more sent.
fn crowded(sources: &[&Source<'_>]) -> BTreeSet<i64> {
    let mut by: BTreeMap<i64, BTreeSet<u64>> = BTreeMap::new();
    for s in sources {
        for p in &s.prep {
            let (sec, coin) = s.key(p);
            by.entry(sec).or_default().insert(coin);
        }
    }
    by.into_iter()
        .filter(|(_, coins)| coins.len() >= CROWD)
        .map(|x| x.0)
        .collect()
}

/// The ladder with the 7 and 12 ms cells: places 0 = 4 ms, 1 = 7, 2 = 8, 3 = 12, 4 = 16 (the old rule's); between two
/// cells one of them by chance, in proportion.
fn cell_at_road(ms: f64, u: f64) -> usize {
    let ms = ms.floor();
    let between = |low: usize, from: f64, wide: f64| {
        if u < (ms - from) / wide {
            low + 1
        } else {
            low
        }
    };
    if ms < 5.0 {
        0
    } else if ms < 7.0 {
        between(0, 4.0, 3.0)
    } else if ms < 8.0 {
        1
    } else if ms < 9.0 {
        2
    } else if ms < 12.0 {
        between(2, 8.0, 4.0)
    } else if ms < 16.0 {
        between(3, 12.0, 4.0)
    } else {
        4
    }
}

/// The order's one way as measured from Tokyo in quiet minutes (29.12, 60 post-only limits): half 0.6 ms, one in ten
/// over 1.1, one in a hundred over 5.5; flat below the middle and above 99.
const ORDER_SHARES: [f64; 5] = [0.0, 0.5, 0.9, 0.99, 1.0];
const ORDER_MS: [f64; 5] = [0.6, 0.6, 1.1, 5.5, 5.5];

/// The order's own way: `Flat` ms for every order, `Measured`, or about `Spread` ms at the middle, one in ten over twice that.
#[derive(Clone, Copy)]
enum Order {
    Flat(f64),
    Spread(f64),
    Measured,
}

/// The draws of a road: the news' measured lateness and the order's way. The first is the owner's (`В-396`).
const ROAD: [(&str, Order); 8] = [
    ("order 3 ms flat", Order::Flat(3.0)),
    ("order 4 ms flat", Order::Flat(4.0)),
    ("order's way as measured", Order::Measured),
    ("order 2 ms flat", Order::Flat(2.0)),
    ("order 1 ms flat", Order::Flat(1.0)),
    ("news alone", Order::Flat(0.0)),
    ("way 1.5", Order::Spread(1.5)),
    ("way 3", Order::Spread(3.0)),
];

/// [`FLIGHT_DRAWS`] flights drawn once a second of send; `place` = the cell a flight takes, a crowded second the last.
fn flights(
    sources: &[&Source<'_>],
    (table, order): (&[f64; 8], Order),
    place: impl Fn(f64, f64) -> usize,
    cap: usize,
) -> Vec<Vec<Prep>> {
    let late = crowded(sources);
    let last = sources.len().saturating_sub(1);
    (0..FLIGHT_DRAWS)
        .map(|k| {
            drawn(sources, |(sec, _)| {
                let part = |salt: u64| uniform(&[u64::try_from(k).unwrap_or(0), word(sec), salt]);
                let own = match order {
                    Order::Flat(ms) => ms,
                    Order::Spread(middle) => way(middle, part(2), part(3)),
                    Order::Measured => along(&ORDER_SHARES, &ORDER_MS, part(2)),
                };
                let cell = if late.contains(&sec) {
                    last
                } else {
                    place(lateness(table, part(1)) + own, part(4))
                };
                cell.min(cap)
            })
        })
        .collect()
}

/// H-640: version 4's lots as lived with nothing later than 8 ms - the news as measured, the order's way about `middle` ms -
/// one draw a flight, of its 4 and 8 ms lots.
pub(super) fn lived(four: &Range, eight: &Range, middle: f64) -> Result<Vec<Vec<Prep>>> {
    let (a, b) = (source(four, 4)?, source(eight, 8)?);
    let (_, table) = NEWS.first().context("a news table")?;
    Ok(flights(
        &[&a, &b],
        (table, Order::Spread(middle)),
        cell_at,
        AT_8,
    ))
}

/// A cell's lots under a version's row.
fn source_of<'a>(r: &'a Range, id: u32, row: &Row) -> Result<Source<'a>> {
    let cell = r
        .cells
        .iter()
        .find(|c| c.id == id)
        .with_context(|| format!("{}: no cell {id}", r.name))?;
    Ok(Source {
        cell,
        prep: prepare(cell, row, false),
    })
}

/// What the road's run writes.
#[derive(Default)]
struct Road {
    rows: String,
    said: String,
    months: String,
    robot: String,
}

/// Version 4 on one range's road.
fn road_of(a: &Args, span: &Span, [r, slow, old, mid]: [&Range; 4], out: &mut Road) -> Result<()> {
    let four = source_of(r, 7101, &third())?;
    let seven = source_of(mid, 7107, &third())?;
    let eight = source_of(slow, 7108, &third())?;
    let twelve = source_of(mid, 7112, &third())?;
    let sixteen = source_of(old, 7116, &third())?;
    let g = Ground {
        a,
        span,
        cell: four.cell,
        name: r.name.clone(),
    };
    let dealt: Vec<Dealt> = g
        .book(four.prep.clone())?
        .grids
        .iter()
        .map(|x| real(x, &Rule::Flat(FULL)))
        .collect();
    let want = if span.from.month() == 10 {
        1_476.59
    } else {
        4_607.77
    };
    ensure!(
        (total(&dealt) - want).abs() < 0.02,
        "{}: version 4 makes {:.2} $, the page's {want}",
        g.name,
        total(&dealt)
    );
    gate(&mut out.said, &g.name, &four, &seven);
    gate(&mut out.said, &g.name, &seven, &four);
    gate(&mut out.said, &g.name, &four, &twelve);
    gate(&mut out.said, &g.name, &twelve, &four);
    let fixed: [(&str, &Source<'_>); 5] = [
        ("whole road 4 ms", &four),
        ("whole road 7 ms", &seven),
        ("whole road 8 ms", &eight),
        ("whole road 12 ms", &twelve),
        ("whole road 16 ms (old rule)", &sixteen),
    ];
    for (name, s) in fixed {
        g.row(&mut out.rows, name, std::slice::from_ref(&s.prep))?;
    }
    // the early third's worth at 7 ms (critic 29.12, section 7): version 4 without it
    let bare = versions()[3];
    for (name, r, id) in [
        ("without the third, whole road 4 ms", r, 7101),
        ("without the third, whole road 7 ms", mid, 7107),
        ("without the third, whole road 8 ms", slow, 7108),
    ] {
        let s = source_of(r, id, &bare)?;
        g.row(&mut out.rows, name, std::slice::from_ref(&s.prep))?;
    }
    let parted: [(&str, &Source<'_>, i64, i64); 6] = [
        ("entry 7, exits 4", &seven, 4, 4),
        ("entry 4, exits 7", &four, 7, 7),
        ("entry 4, stop 7, colour 4", &four, 7, 4),
        ("entry 4, stop 4, colour 7", &four, 4, 7),
        ("entry 12, exits 4", &twelve, 4, 4),
        ("entry 4, exits 12", &four, 12, 12),
    ];
    for (name, s, stop, colour) in parted {
        let (prep, missing) = legs(s, stop, colour);
        let _ = writeln!(out.said, "unwalked\t{}\t{name}\t{missing}", g.name);
        g.row(&mut out.rows, name, &[prep])?;
    }
    let ladder = [&four, &seven, &eight, &twelve, &sixteen];
    for (sample, table) in &NEWS {
        for (k, &(way_name, order)) in ROAD.iter().enumerate() {
            let draws = flights(&ladder, (table, order), cell_at_road, 4);
            let name = format!("as in life, {sample}, {way_name}");
            if k < 3 {
                g.main_row(&mut out.rows, &mut out.months, &name, &draws)?;
            } else {
                g.row(&mut out.rows, &name, &draws)?;
            }
        }
    }
    silent(&g, &seven, &mut out.rows, &mut out.robot)
}

/// Version 1 on one range's road: the fixed cells and the two flat rows.
fn road_one(a: &Args, span: &Span, [r, slow, old, mid]: [&Range; 4], out: &mut Road) -> Result<()> {
    let row = versions()[0];
    let ones = [
        source_of(r, 3404, &row)?,
        source_of(mid, 3407, &row)?,
        source_of(slow, 3408, &row)?,
        source_of(mid, 3412, &row)?,
        source_of(old, 3416, &row)?,
    ];
    let [four, seven, eight, _, _] = &ones;
    let g = Ground {
        a,
        span,
        cell: four.cell,
        name: r.name.clone(),
    };
    gate(&mut out.said, &g.name, four, seven);
    gate(&mut out.said, &g.name, seven, four);
    for (name, s) in [
        ("version 1, whole road 4 ms", four),
        ("version 1, whole road 7 ms", seven),
        ("version 1, whole road 8 ms", eight),
    ] {
        g.row(&mut out.rows, name, std::slice::from_ref(&s.prep))?;
    }
    let ladder: Vec<&Source<'_>> = ones.iter().collect();
    for (sample, table) in &NEWS {
        for &(way_name, order) in ROAD.iter().take(3) {
            let draws = flights(&ladder, (table, order), cell_at_road, 4);
            let name = format!("version 1, as in life, {sample}, {way_name}");
            g.main_row(&mut out.rows, &mut out.months, &name, &draws)?;
        }
    }
    Ok(())
}

/// The critic's row of 29.12 (section 8): version 4 at 7 ms, its stop not waiting a second road for the news of the fill.
pub(in crate::assembly) fn run_once(a: &Args, spans: &[Span], mid: &[Range]) -> Result<()> {
    let mut rows =
        String::from("range\trow\tbrake\tside\tfall_pct\trr\tusd\tbad_fall_pct\ttrades\n");
    for (span, r) in spans.iter().zip(mid) {
        let once = source_of(r, 7117, &third())?;
        let g = Ground {
            a,
            span,
            cell: once.cell,
            name: r.name.clone(),
        };
        g.row(
            &mut rows,
            "news counted once after the fill, 7 ms",
            std::slice::from_ref(&once.prep),
        )?;
    }
    let path = a.out.join("road-rows.tsv");
    std::fs::write(&path, rows).with_context(|| path.display().to_string())
}

/// The silent robot and the far stop alone, at both roads.
pub(in crate::assembly) fn run_silent(
    a: &Args,
    spans: &[Span],
    four: &[Range],
    seven: &[Range],
) -> Result<()> {
    for (ms, id, ranges) in [(4, 7101, four), (7, 7107, seven)] {
        let mut rows =
            String::from("range\trow\tbrake\tside\tfall_pct\trr\tusd\tbad_fall_pct\ttrades\n");
        let mut robot = String::new();
        for (span, r) in spans.iter().zip(ranges) {
            let s = source_of(r, id, &third())?;
            let g = Ground {
                a,
                span,
                cell: s.cell,
                name: r.name.clone(),
            };
            silent(&g, &s, &mut rows, &mut robot)?;
        }
        for (file, body) in [
            (format!("rows-{ms}.tsv"), &rows),
            (format!("robot-{ms}.txt"), &robot),
        ] {
            let path = a.out.join(file);
            std::fs::write(&path, body).with_context(|| path.display().to_string())?;
        }
    }
    Ok(())
}

/// The road of 7 ms (`В-396`). `ranges` are the 4 ms lots walked at 7 and 12 ms too, `mid` the 7 and 12 ms cells.
pub(in crate::assembly) fn run_road(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    slow: &[Range],
    old: &[Range],
    mid: &[Range],
) -> Result<()> {
    let mut out = Road {
        rows: String::from("range\trow\tbrake\tside\tfall_pct\trr\tusd\tbad_fall_pct\ttrades\n"),
        months: String::from("range\trow\tbrake\tmonth\tusd\n"),
        ..Road::default()
    };
    for ((((span, r), slow), old), mid) in spans.iter().zip(ranges).zip(slow).zip(old).zip(mid) {
        if a.road_one {
            road_one(a, span, [r, slow, old, mid], &mut out)?;
        } else {
            road_of(a, span, [r, slow, old, mid], &mut out)?;
        }
    }
    for (file, body) in [
        ("road-rows.tsv", &out.rows),
        ("road-said.txt", &out.said),
        ("road-months.tsv", &out.months),
        ("road-robot.txt", &out.robot),
    ] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    print!("{}", out.said);
    Ok(())
}

/// Item 1: the flight drawn once a second.
fn as_in_life(
    g: &Ground<'_>,
    out: &mut String,
    said: &mut String,
    sources: &[&Source<'_>; 3],
    engine: [f64; 2],
) -> Result<()> {
    for (sample, table) in &NEWS {
        for (w, &(way_name, middle)) in WAYS.iter().enumerate() {
            let draws = |cap: usize| flights(sources, (table, Order::Spread(middle)), cell_at, cap);
            let name = format!("as in life, {sample}, {way_name}");
            let life = g.row(out, &name, &draws(AT_16))?;
            if w > 0 {
                continue;
            }
            let capped = g.row(
                out,
                &format!("{name}, nothing later than 8 ms"),
                &draws(AT_8),
            )?;
            for (k, (rule, _)) in RULES.iter().enumerate() {
                let (e, l, c) = (
                    engine.get(k).copied().unwrap_or(0.0),
                    life.get(k).copied().unwrap_or(0.0),
                    capped.get(k).copied().unwrap_or(0.0),
                );
                let _ = writeln!(
                    said,
                    "later than 8\t{}\t{sample}\t{rule}\tengine {e:.1}\tlife {l:.1}\tcapped {c:.1}\tshare_pct {:.1}",
                    g.name,
                    100.0 * (c - l) / (e - l)
                );
            }
        }
    }
    Ok(())
}

/// Item 3: 14 lots of 100 at 8 ms and 4 at 16, put three ways.
fn rush_rows(
    g: &Ground<'_>,
    out: &mut String,
    said: &mut String,
    sources: &[&Source<'_>; 3],
) -> Result<()> {
    let four = sources[AT_4];
    let mut rush: HashMap<Key, u32> = HashMap::new();
    for s in sources.iter().rev() {
        for p in &s.prep {
            if let Some(t) = s.tail(p) {
                rush.insert(s.key(p), t.rush);
            }
        }
    }
    let in_class = |k: &Key| rush.get(k).is_some_and(|n| RUSH.contains(n));
    let class = count(four.prep.iter().filter(|p| in_class(&four.key(p))).count())
        / count(four.prep.len().max(1));
    let inside = ((LATE_8 + LATE_16) / class).min(1.0);
    let _ = writeln!(
        said,
        "rush\t{}\tlots with 100 - 999 prints in 24 ms of 100\t{:.1}\tlate inside of 100\t{:.1}",
        g.name,
        100.0 * class,
        100.0 * inside
    );
    let ladder = |u: f64, all: f64| {
        if u < all * LATE_16 / (LATE_8 + LATE_16) {
            AT_16
        } else if u < all {
            AT_8
        } else {
            AT_4
        }
    };
    let part = |k: usize, key: Key| uniform(&[u64::try_from(k).unwrap_or(0), word(key.0), key.1]);
    let random: Vec<Vec<Prep>> = (0..FLIGHT_DRAWS)
        .map(|k| drawn(sources, |key| ladder(part(k, key), LATE_8 + LATE_16)))
        .collect();
    g.row(out, "late 18 of 100, at random", &random)?;
    let rushed: Vec<Vec<Prep>> = (0..FLIGHT_DRAWS)
        .map(|k| {
            drawn(sources, |key| {
                if in_class(&key) {
                    ladder(part(k, key), inside)
                } else {
                    AT_4
                }
            })
        })
        .collect();
    g.row(out, "late 18 of 100, on the rush", &rushed)?;
    // the bound: the sticks that lose most by being late
    let mut loss: BTreeMap<Key, (f64, usize)> = BTreeMap::new();
    for p in &four.prep {
        let x = loss.entry(four.key(p)).or_default();
        x.0 += usd(p);
        x.1 += 1;
    }
    let eight = sources[AT_8];
    for p in &eight.prep {
        loss.entry(eight.key(p)).or_default().0 -= usd(p);
    }
    let mut order: Vec<(Key, (f64, usize))> = loss.into_iter().collect();
    order.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0).then(a.0.cmp(&b.0)));
    let mut worst: HashMap<Key, usize> = HashMap::new();
    let mut taken = 0;
    let lots = count(four.prep.len());
    for (key, (_, n)) in order {
        let share = count(taken) / lots;
        if share >= LATE_8 + LATE_16 {
            break;
        }
        worst.insert(key, if share < LATE_16 { AT_16 } else { AT_8 });
        taken += n;
    }
    let bound = drawn(sources, |key| worst.get(&key).copied().unwrap_or(AT_4));
    g.row(
        out,
        "late 18 of 100, the ones that lose most (bound)",
        &[bound],
    )?;
    Ok(())
}

/// The loss at these shares of the lots, the worst first: middle, one in ten, one in a hundred, the worst.
fn spread(mut v: Vec<f64>) -> [f64; 4] {
    v.sort_by(|a, b| b.total_cmp(a));
    let at = |k: usize| {
        v.get(k.min(v.len().saturating_sub(1)))
            .copied()
            .unwrap_or(f64::NAN)
    };
    [at(v.len() / 2), at(v.len() / 10), at(v.len() / 100), at(0)]
}

fn silent_exit<'a>(s: &'a Source<'_>, p: &Prep, d: usize) -> Option<&'a Exit> {
    s.tail(p)?.silent.get(d)?.as_ref()
}

/// The exit under a resting stop `k`, if it sold before `until`.
fn far_exit(s: &Source<'_>, p: &Prep, k: Option<usize>, until: i64) -> Option<Exit> {
    let &(t, net) = s.tail(p)?.far.get(k?)?.as_ref()?;
    (t < until).then(|| Exit {
        t,
        net,
        take: s
            .tail(p)
            .and_then(|x| x.silent.first()?.as_ref())
            .map_or_else(Vec::new, |e| e.take.clone()),
    })
}

/// The lot with the robot silent (`silent` = which length), a resting stop `k` beside it.
fn left(s: &Source<'_>, p: &Prep, silent: Option<usize>, k: Option<usize>) -> Prep {
    let asleep = silent.and_then(|d| silent_exit(s, p, d));
    let until = asleep.map_or(p.lot.t_out, |e| e.t);
    match (far_exit(s, p, k, until), asleep) {
        (Some(e), _) => resold(p, &e),
        (None, Some(e)) => resold(p, e),
        (None, None) => p.clone(),
    }
}

/// The deposit's largest fall, %, and $, under each rule.
fn fall_of(g: &Ground<'_>, prep: Vec<Prep>) -> Result<[(f64, f64); 2]> {
    let b = g.book(prep)?;
    let mut out = [(0.0, 0.0); 2];
    for ((_, rule), out) in RULES.into_iter().zip(&mut out) {
        let dealt: Vec<Dealt> = b.grids.iter().map(|x| real(x, &rule)).collect();
        let fall = dealt.iter().map(|d| d.sides[0].fall).sum::<f64>() / count(dealt.len());
        *out = (100.0 * fall / DEPOSIT, total(&dealt));
    }
    Ok(out)
}

/// (the falls and $ under each rule, lots caught and stopped ones among them, the moment's ms)
type Worst = ([(f64, f64); 2], [usize; 2], i64);

/// The moment a silence of `d` costs most: every lot whose exit falls in it waits for the robot.
fn worst_moment(g: &Ground<'_>, s: &Source<'_>, d: usize, k: Option<usize>) -> Result<Worst> {
    let length = SILENT.get(d).copied().unwrap_or(0);
    let mut moments: Vec<i64> = s.prep.iter().map(|p| p.lot.t_out).collect();
    moments.sort_unstable();
    moments.dedup();
    let at = |from: i64| -> Vec<Prep> {
        s.prep
            .iter()
            .map(|p| {
                let caught = p.lot.t_out >= from && p.lot.t_out < from + length;
                left(s, p, caught.then_some(d), k)
            })
            .collect()
    };
    let got = on_threads(g.a.threads, moments.len(), |i| {
        moments.get(i).and_then(|&from| fall_of(g, at(from)).ok())
    })?;
    // the deepest fall with the brake, then the least money
    let mut best: Option<([(f64, f64); 2], i64)> = None;
    for (from, x) in moments.iter().zip(got) {
        let x = x.context("a moment was not dealt")?;
        let worse = best.is_none_or(|(b, _)| {
            x[1].0 > b[1].0 + 1e-9 || ((x[1].0 - b[1].0).abs() <= 1e-9 && x[1].1 < b[1].1)
        });
        if worse {
            best = Some((x, *from));
        }
    }
    let (falls, from) = best.context("no lot")?;
    let caught: Vec<&Prep> = s
        .prep
        .iter()
        .filter(|p| p.lot.t_out >= from && p.lot.t_out < from + length)
        .collect();
    let stopped = caught.iter().filter(|p| s.how(p) == STOPPED).count();
    Ok((falls, [caught.len(), stopped], from))
}

/// Item 5: the silent robot and the stop resting at the exchange.
fn silent(g: &Ground<'_>, s: &Source<'_>, rows: &mut String, out: &mut String) -> Result<()> {
    let base = fall_of(g, s.prep.clone())?;
    let _ = writeln!(
        out,
        "base\t{}\tfall_pct {:.2} / {:.2}\tusd {:.1} / {:.1}\t(no brake / brake)",
        g.name, base[0].0, base[1].0, base[0].1, base[1].1
    );
    let fars = std::iter::once((None, "no resting stop".to_string())).chain(
        FAR.iter()
            .enumerate()
            .map(|(k, x)| (Some(k), format!("resting stop at {x}"))),
    );
    for (k, far_name) in fars {
        if let Some(i) = k {
            let prep: Vec<Prep> = s.prep.iter().map(|p| left(s, p, None, Some(i))).collect();
            let fired = s
                .prep
                .iter()
                .filter(|p| far_exit(s, p, k, p.lot.t_out).is_some())
                .count();
            let _ = writeln!(
                out,
                "sound\t{}\t{far_name}\tfired_of_100_lots\t{:.2}",
                g.name,
                100.0 * count(fired) / count(s.prep.len())
            );
            g.row(rows, &format!("sound robot, {far_name}"), &[prep])?;
        }
        for (d, length) in SILENT.iter().enumerate() {
            let sec = length / 1_000;
            // by lot: what the silence takes from each, $ at its full size
            for (kind, stopped) in [("stop", true), ("colour", false)] {
                let loss: Vec<f64> = s
                    .prep
                    .iter()
                    .filter(|p| (s.how(p) == STOPPED) == stopped)
                    .map(|p| usd(p) - usd(&left(s, p, Some(d), k)))
                    .collect();
                let n = loss.len();
                let mean = loss.iter().sum::<f64>() / count(n.max(1));
                let [half, tenth, hundredth, worst] = spread(loss);
                let _ = writeln!(
                    out,
                    "by lot\t{}\t{far_name}\t{sec} s\t{kind}\tn {n}\tmean {mean:.3}\tmiddle {half:.3}\tone_in_10 {tenth:.3}\tone_in_100 {hundredth:.3}\tworst {worst:.3}",
                    g.name
                );
            }
            let (falls, [caught, stopped], from) = worst_moment(g, s, d, k)?;
            let _ = writeln!(
                out,
                "worst moment\t{}\t{far_name}\t{sec} s\tfall_pct {:.2} / {:.2}\tusd {:.1} / {:.1}\tlots_caught {caught} (stopped {stopped}, four grids)\tfrom_ms {from}",
                g.name, falls[0].0, falls[1].0, falls[0].1, falls[1].1
            );
            // once in every 100 lots at random
            let dealt = on_threads(g.a.threads, SILENT_DRAWS, |draw| {
                let prep: Vec<Prep> = s
                    .prep
                    .iter()
                    .map(|p| {
                        let (at, coin) = s.key(p);
                        let u = uniform(&[u64::try_from(draw).unwrap_or(0), word(at), coin, 9]);
                        left(s, p, (u < 0.01).then_some(d), k)
                    })
                    .collect();
                fall_of(g, prep).ok()
            })?;
            let dealt: Option<Vec<_>> = dealt.into_iter().collect();
            let dealt = dealt.context("a draw was not dealt")?;
            for (i, (rule, _)) in RULES.iter().enumerate() {
                let mut falls: Vec<f64> =
                    dealt.iter().filter_map(|x| x.get(i).map(|y| y.0)).collect();
                falls.sort_by(f64::total_cmp);
                let mean = falls.iter().sum::<f64>() / count(falls.len().max(1));
                let high = falls
                    .get(falls.len() * 95 / 100)
                    .copied()
                    .unwrap_or(f64::NAN);
                let money = dealt
                    .iter()
                    .filter_map(|x| x.get(i).map(|y| y.1))
                    .sum::<f64>()
                    / count(dealt.len().max(1));
                let _ = writeln!(
                    out,
                    "once in 100\t{}\t{far_name}\t{sec} s\t{rule}\tfall_pct_mean {mean:.2}\tfall_pct_95 {high:.2}\tusd {money:.1}",
                    g.name
                );
            }
        }
    }
    Ok(())
}

/// The gate of the re-read exits: a lot entered alike in both cells, sold at the other's delay, gives the other's $.
fn gate(said: &mut String, name: &str, from: &Source<'_>, to: &Source<'_>) {
    let key = |p: &Prep| {
        (
            p.lot.grid,
            p.lot.coin.clone(),
            p.lot.sd,
            p.lot.t_in,
            p.lot.p_in.to_bits(),
        )
    };
    let theirs: HashMap<_, &Prep> = to.prep.iter().map(|p| (key(p), p)).collect();
    let (moved, missing) = legs(from, to.cell.flight, to.cell.flight);
    for (kind, stopped) in [("stop", true), ("colour", false)] {
        let (mut n, mut same, mut apart, mut off) = (0, 0, 0.0, 0.0);
        for p in &moved {
            if (from.how(p) == STOPPED) != stopped {
                continue;
            }
            if let Some(q) = theirs.get(&key(p)) {
                n += 1;
                let d = usd(p) - usd(q);
                same += usize::from(d.abs() < 0.01);
                apart += d / 4.0;
                off += d.abs() / 4.0;
            }
        }
        let _ = writeln!(
        said,
        "gate\t{name}\t{kind} exits of {} ms lots re-read at {} ms\tentered alike {n}\tsame $ {same}\tsum of differences {apart:.2} $\tsum of sizes {off:.2} $\tunwalked {missing}",
        from.cell.flight, to.cell.flight
    );
    }
}

pub(in crate::assembly) fn run(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    slow: &[Range],
    old: &[Range],
) -> Result<()> {
    ensure!(
        ranges.len() == slow.len() && ranges.len() == old.len(),
        "--delay-tail: each range with its 8 ms and its old rule's 4 and 16 ms"
    );
    let mut rows =
        String::from("range\trow\tbrake\tside\tfall_pct\trr\tusd\tbad_fall_pct\ttrades\n");
    let mut said = String::new();
    let mut robot = String::new();
    for (((span, r), slow), old) in spans.iter().zip(ranges).zip(slow).zip(old) {
        let four = source(r, 4)?;
        let eight = source(slow, 8)?;
        let old4 = source(old, 4)?;
        let old16 = source(old, 16)?;
        let g = Ground {
            a,
            span,
            cell: four.cell,
            name: r.name.clone(),
        };
        let month = span.from.month();
        for (s, usd4) in [(&four, (4_607.77, 1_476.59)), (&eight, (2_802.0, 830.0))] {
            let b = g.book(s.prep.clone())?;
            let dealt: Vec<Dealt> = b.grids.iter().map(|x| real(x, &Rule::Flat(FULL))).collect();
            let want = if month == 10 { usd4.1 } else { usd4.0 };
            let near = if s.cell.flight == 4 { 0.02 } else { 1.0 };
            ensure!(
                (total(&dealt) - want).abs() < near,
                "{} {} ms: version 4 makes {:.2} $, the page's {want}",
                g.name,
                s.cell.flight,
                total(&dealt)
            );
        }
        gate(&mut said, &g.name, &four, &eight);
        gate(&mut said, &g.name, &eight, &four);
        let engine = g.row(
            &mut rows,
            "all 4 ms (the engine)",
            std::slice::from_ref(&four.prep),
        )?;
        // item 2: which leg
        let parted: [(&str, &Source<'_>, i64, i64); 7] = [
            ("entry 8, exits 4", &eight, 4, 4),
            ("entry 4, exits 8", &four, 8, 8),
            ("entry 4, stop 8, colour 4", &four, 8, 4),
            ("entry 4, stop 4, colour 8", &four, 4, 8),
            ("all 8 ms", &eight, 8, 8),
            ("entry 4, exits 16", &four, 16, 16),
            ("entry 4, stop 16, colour 4", &four, 16, 4),
        ];
        let older: [(&str, &Source<'_>, i64, i64); 4] = [
            ("old rule: all 4 ms", &old4, 4, 4),
            ("old rule: entry 16, exits 4", &old16, 4, 4),
            ("old rule: entry 4, exits 16", &old4, 16, 16),
            ("old rule: all 16 ms", &old16, 16, 16),
        ];
        for (name, s, stop, colour) in parted.into_iter().chain(older) {
            let (prep, missing) = legs(s, stop, colour);
            let _ = writeln!(said, "unwalked\t{}\t{name}\t{missing}", g.name);
            g.row(&mut rows, name, &[prep])?;
        }
        let sources = [&four, &eight, &old16];
        as_in_life(&g, &mut rows, &mut said, &sources, engine)?;
        rush_rows(&g, &mut rows, &mut said, &sources)?;
        silent(&g, &four, &mut rows, &mut robot)?;
    }
    for (file, body) in [
        ("tail-rows.tsv", &rows),
        ("tail-said.txt", &said),
        ("tail-robot.txt", &robot),
    ] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    print!("{said}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn the_news_lateness_is_the_tables_own_at_its_shares() {
        let t = &NEWS[0].1;
        assert!(near(lateness(t, 0.5), 3.3));
        assert!(near(lateness(t, 0.9), 7.2));
        assert!(near(lateness(t, 1.0), 14.0));
        assert!(near(lateness(t, 0.825), 5.6));
    }

    #[test]
    fn the_measured_way_is_its_table() {
        assert!(near(along(&ORDER_SHARES, &ORDER_MS, 0.2), 0.6));
        assert!(near(along(&ORDER_SHARES, &ORDER_MS, 0.9), 1.1));
        assert!(near(along(&ORDER_SHARES, &ORDER_MS, 0.995), 5.5));
    }

    #[test]
    fn the_way_is_one_in_ten_over_twice_its_middle() {
        // the draw's angle 0: z = sqrt(-2 ln(1 - u))
        assert!(near(way(0.0, 0.3, 0.7), 0.0));
        let u = 1.0 - (-Z90 * Z90 / 2.0).exp();
        assert!(near(way(1.5, u, 0.0), 3.0));
        assert!(near(way(1.5, 0.0, 0.0), 1.5));
    }

    #[test]
    fn a_flight_between_two_cells_takes_one_by_chance() {
        assert_eq!(cell_at(4.99, 0.0), AT_4);
        assert_eq!(cell_at(5.0, 0.24), AT_8);
        assert_eq!(cell_at(5.0, 0.26), AT_4);
        assert_eq!(cell_at(8.5, 0.0), AT_8);
        assert_eq!(cell_at(12.0, 0.49), AT_16);
        assert_eq!(cell_at(12.0, 0.51), AT_8);
        assert_eq!(cell_at(40.0, 0.99), AT_16);
        assert_eq!(cell_at_road(6.0, 0.66), 1);
        assert_eq!(cell_at_road(6.0, 0.67), 0);
        assert_eq!(cell_at_road(7.9, 0.0), 1);
        assert_eq!(cell_at_road(9.0, 0.24), 3);
        assert_eq!(cell_at_road(9.0, 0.26), 2);
        assert_eq!(cell_at_road(14.0, 0.49), 4);
        assert_eq!(cell_at_road(14.0, 0.51), 3);
    }

    #[test]
    fn a_draw_is_fixed_by_its_parts() {
        let a = uniform(&[1, 2, 3]);
        assert!((0.0..1.0).contains(&a));
        assert!(near(a, uniform(&[1, 2, 3])));
        assert!(!near(a, uniform(&[1, 2, 4])));
        let n = 10_000;
        let under = (0..n).filter(|&k| uniform(&[k, 7]) < 0.18).count();
        assert!((1_650..1_950).contains(&under));
    }

    #[test]
    fn the_worst_first() {
        let [half, tenth, hundredth, worst] = spread((0..200).map(count).collect());
        assert!(near(half, 99.0) && near(tenth, 179.0));
        assert!(near(hundredth, 197.0) && near(worst, 199.0));
    }
}
