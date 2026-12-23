//! `book meta calm` (PS-1509): the fine price step and the ten minutes before the blow on the lots of the live entry. The mark is feature 6
//! of PS-1498 by its own code (`features::range_10m`). Without `--walk` only the gate and the counts are written; no money is read.
//! Note: `kb/task/TK-1125/calm-before.md`.

mod read;

use super::features::{last_at, range_10m, DAY_MS, WIN_MS};
use super::gate::{month_of, Row};
use super::{orders, read_table, Order, LAST_DAY, LEFT_OUT};
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The fine step: the exchange's step over the price of the order, %.
pub(super) const FINE_PCT: f64 = 0.01;
/// The border of the mark, %.
pub(super) const BORDER: f64 = 14.6;
const TEN_MS: i64 = 600_000;
/// Lots of one blow: sent within this of the first send, at the same extreme.
const SAME_MS: i64 = 1_500;
/// 1 Oct 2026, days since 1970: the one day whose step is its own.
const FIRST_DAY: i64 = 20_727;
/// A blow is a copy of a pool event at the same extreme within this.
const COPY_MS: i64 = 60_000;
/// The blow of the "first blow" mark and the cell's own, %.
const MOVE_4: f64 = 4.0;
const CELL_PCT: f64 = 5.0;

/// The files and folders of one run.
pub struct Paths {
    pub runs: Vec<PathBuf>,
    pub features: PathBuf,
    /// the folder with `2026-1*/ticks.tsv`
    pub ctx: PathBuf,
    pub root: PathBuf,
    pub walk: Option<PathBuf>,
    pub out: PathBuf,
}

/// One blow of a cell: the order of its first lot, its lots and its marks.
pub(super) struct Blow {
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_send: i64,
    pin: i64,
    ref_p: i64,
    pub size: f64,
    /// `(grid, fill ms)`
    pub lots: Vec<(u32, i64)>,
    /// the step of the day BEFORE (1 October: its own) over the price of the order under `FINE_PCT`; `None` = no step of that day
    pub fine: Option<bool>,
    /// the same by the step of the blow's own day (PS-1509 as written)
    pub fine_day: Option<bool>,
    /// the own day's step over the price at `ref` (the critic's first count)
    pub fine_ref: Option<bool>,
    pub f6: Option<f64>,
    /// the ten minutes ending 10 s before `ref`
    pub early: Option<f64>,
    /// another blow of 4 % of this coin in the ten minutes before
    pub repeated: bool,
    /// the extreme of a pool event within 60 s
    pub copy: bool,
}

impl Blow {
    pub fn rise(&self) -> bool {
        self.sd < 0
    }

    pub fn month(&self) -> usize {
        month_of(self.t_send)
    }

    pub fn day(&self) -> i64 {
        self.t_send.div_euclid(DAY_MS)
    }
}

type Ticks = BTreeMap<(String, i64), f64>;
/// The blows of one coin with their places, for one thread.
type Job<'a> = Mutex<(String, Vec<(usize, &'a mut Blow)>)>;

fn ticks(ctx: &Path) -> Result<Ticks> {
    let mut out = Ticks::new();
    for month in ["2026-10", "2026-11", "2026-12"] {
        let path = ctx.join(month).join("ticks.tsv");
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("open {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(coin), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                continue;
            };
            if let (Ok(day), Ok(step)) = (day.parse(), step.parse()) {
                out.insert((coin.to_string(), day), step);
            }
        }
    }
    Ok(out)
}

/// Whether a print of `[from, to)` stands `pct` % or more from the last print 1 s before it.
pub(super) fn blew(t: &[i64], p: &[i64], from: i64, to: i64, pct: f64) -> bool {
    let (a, b) = (
        t.partition_point(|&x| x < from),
        t.partition_point(|&x| x < to),
    );
    (a..b).any(|k| {
        let (Some(&at), Some(&price)) = (t.get(k), p.get(k)) else {
            return false;
        };
        last_at(t, at - WIN_MS)
            .and_then(|q| p.get(q))
            .is_some_and(|&was| {
                (f64_from_i64(price) / f64_from_i64(was) - 1.0).abs() * 100.0 >= pct - 1e-9
            })
    })
}

/// The blows of one cell: its orders by coin, side and send; marks not yet read.
pub(super) fn group(mut all: Vec<Order>, ticks: &Ticks) -> Vec<Blow> {
    all.sort_by(|a, b| (&a.coin, a.sd, a.t_send, a.grid).cmp(&(&b.coin, b.sd, b.t_send, b.grid)));
    let mut out: Vec<Blow> = Vec::new();
    for o in all {
        if let Some(b) = out.last_mut() {
            if b.coin == o.coin && b.sd == o.sd && o.t_send - b.t_send < SAME_MS && b.pin == o.price
            {
                b.lots.push((o.grid, o.t_fill));
                continue;
            }
        }
        let day = o.t_send.div_euclid(DAY_MS);
        let under = |price: i64, day: i64| {
            ticks
                .get(&(o.coin.clone(), day))
                .map(|&s| s / (f64_from_i64(price) / 1e8) * 100.0 < FINE_PCT)
        };
        let before = if day == FIRST_DAY { day } else { day - 1 };
        let (fine, fine_day, fine_ref) = (
            under(o.price, before),
            under(o.price, day),
            under(o.ref_p, day),
        );
        out.push(Blow {
            fine,
            fine_day,
            fine_ref,
            coin: o.coin,
            sd: o.sd,
            t_blow: o.t_blow,
            t_send: o.t_send,
            pin: o.price,
            ref_p: o.ref_p,
            size: o.blow_pct,
            lots: vec![(o.grid, o.t_fill)],
            f6: None,
            early: None,
            repeated: false,
            copy: false,
        });
    }
    out
}

/// What the gate counts on one blow from the tape and the pool.
#[derive(Clone, Copy, Default)]
struct Seen {
    ref_differs: bool,
    /// a pool event with the same `ref` print: its stored feature 6 equals ours
    same_ref: Option<bool>,
    /// a pool event of the same second with another `ref` print
    other_ref: bool,
    /// the same scan finds the cell's own 5 % at the blow print
    own: bool,
}

/// The marks of one blow from its coin's tape.
fn mark(tape: &mut CoinTape, b: &mut Blow, pool: &[&Row]) -> Seen {
    let (slice, _, _) = tape.slice_usd_bm(b.t_blow - DAY_MS - 3_600_000, b.t_blow + 1, b.t_blow);
    let (t, p) = (&slice.t, &slice.pe8);
    let mut seen = Seen {
        own: blew(t, p, b.t_blow, b.t_blow + 1, CELL_PCT),
        ..Seen::default()
    };
    b.repeated = blew(t, p, b.t_blow - TEN_MS, b.t_blow - SAME_MS, MOVE_4);
    b.copy = pool
        .iter()
        .any(|r| r.sd == b.sd && r.ext == b.pin && (r.t_send - b.t_send).abs() < COPY_MS);
    let Some(jr) = last_at(t, b.t_blow - WIN_MS) else {
        return seen;
    };
    seen.ref_differs = p.get(jr) != Some(&b.ref_p);
    b.f6 = range_10m(t, p, jr);
    b.early = t
        .get(jr)
        .and_then(|&tr| last_at(t, tr - 10_000))
        .and_then(|k| range_10m(t, p, k));
    for r in pool.iter().filter(|r| r.sd == b.sd) {
        let near = (r.t_blow - b.t_blow).abs() < COPY_MS;
        if near && last_at(t, r.t_blow - WIN_MS) == Some(jr) {
            let same = match (r.f.get(5).copied().flatten(), b.f6) {
                (Some(x), Some(y)) => (x - y).abs() < 1e-9,
                (x, y) => x.is_none() && y.is_none(),
            };
            seen.same_ref = Some(seen.same_ref.unwrap_or(true) && same);
        } else if r.t_blow.div_euclid(1_000) == b.t_blow.div_euclid(1_000) {
            seen.other_ref = true;
        }
    }
    seen
}

/// Marks of every blow, one job a coin.
fn marks_of(blows: &mut [Blow], root: &Path, pool: &[Row], threads: usize) -> Result<Vec<Seen>> {
    let mut jobs: BTreeMap<String, Vec<(usize, &mut Blow)>> = BTreeMap::new();
    for (k, b) in blows.iter_mut().enumerate() {
        jobs.entry(b.coin.clone()).or_default().push((k, b));
    }
    for job in jobs.values_mut() {
        job.sort_by_key(|x| x.1.t_blow);
    }
    let jobs: Vec<Job> = jobs.into_iter().map(Mutex::new).collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Seen)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Ok(mut job) = job.lock() else { continue };
                    let (coin, list) = &mut *job;
                    let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
                    let of: Vec<&Row> = pool.iter().filter(|r| &r.coin == coin).collect();
                    let seen: Vec<(usize, Seen)> = list
                        .iter_mut()
                        .map(|(k, b)| (*k, mark(&mut tape, b, &of)))
                        .collect();
                    if let Ok(mut all) = done.lock() {
                        all.extend(seen);
                    }
                }
            });
        }
    });
    let mut seen = done.into_inner().ok().context("a worker failed")?;
    seen.sort_by_key(|x| x.0);
    Ok(seen.into_iter().map(|x| x.1).collect())
}

fn count(out: &mut String, cell: u32, what: &str, n: usize) {
    let _ = writeln!(out, "{cell}\t{what}\t{n}");
}

/// Blows, lots and coins of the blows that pass `keep`.
fn sizes(out: &mut String, cell: u32, what: &str, blows: &[Blow], keep: impl Fn(&Blow) -> bool) {
    let set: Vec<&Blow> = blows.iter().filter(|b| keep(b)).collect();
    count(out, cell, &format!("{what}: blows"), set.len());
    let lots = set.iter().map(|b| b.lots.len()).sum();
    count(out, cell, &format!("{what}: lots"), lots);
    let coins: BTreeSet<&str> = set.iter().map(|b| b.coin.as_str()).collect();
    count(out, cell, &format!("{what}: coins"), coins.len());
}

fn gate(cell: u32, blows: &[Blow], seen: &[Seen]) -> String {
    let mut out = String::new();
    let fine = |b: &Blow| b.fine == Some(true);
    sizes(&mut out, cell, "all steps", blows, |_| true);
    sizes(&mut out, cell, "fine", blows, fine);
    sizes(&mut out, cell, "fine, no copy", blows, |b| {
        fine(b) && !b.copy
    });
    let own = |b: &Blow| b.fine_day == Some(true);
    sizes(&mut out, cell, "fine by the day's own step", blows, own);
    sizes(
        &mut out,
        cell,
        "fine by the day's own step, no copy",
        blows,
        |b| own(b) && !b.copy,
    );
    sizes(&mut out, cell, "fine by the price at ref", blows, |b| {
        b.fine_ref == Some(true)
    });
    sizes(
        &mut out,
        cell,
        "fine by the price at ref, no copy",
        blows,
        |b| b.fine_ref == Some(true) && !b.copy,
    );
    sizes(
        &mut out,
        cell,
        "step class differs between the two prices",
        blows,
        |b| b.fine_day != b.fine_ref,
    );
    sizes(&mut out, cell, "no step of the day", blows, |b| {
        b.fine.is_none()
    });
    sizes(
        &mut out,
        cell,
        "fine, no ten minutes of prints (out)",
        blows,
        |b| fine(b) && b.f6.is_none(),
    );
    let of = |keep: &dyn Fn(&Seen) -> bool| {
        blows
            .iter()
            .zip(seen)
            .filter(|(b, s)| fine(b) && keep(s))
            .count()
    };
    let what = "fine: the tape shows the 5 % at the blow print";
    count(&mut out, cell, what, of(&|s| s.own));
    let repeated = blows.iter().filter(|b| fine(b) && b.repeated).count();
    let what = "fine: another blow of 4 % in the ten minutes before";
    count(&mut out, cell, what, repeated);
    count(
        &mut out,
        cell,
        "fine: price at ref differs from the order's ref_price",
        of(&|s| s.ref_differs),
    );
    count(
        &mut out,
        cell,
        "fine: a pool event with the same ref print",
        of(&|s| s.same_ref.is_some()),
    );
    count(
        &mut out,
        cell,
        "fine: of them feature 6 differs from the stored",
        of(&|s| s.same_ref == Some(false)),
    );
    count(
        &mut out,
        cell,
        "fine: a pool event of the same second with another ref print",
        of(&|s| s.other_ref),
    );
    out
}

/// Lots, blows, coins and days under and over the border, fine step, by month and side.
fn by_month(cell: u32, blows: &[Blow]) -> String {
    let mut out = String::new();
    for month in [None, Some(0), Some(1), Some(2)] {
        for (side, rise) in [("all", None), ("rises", Some(true)), ("falls", Some(false))] {
            for (class, under) in [("under", true), ("over", false)] {
                let set: Vec<&Blow> = blows
                    .iter()
                    .filter(|b| {
                        b.fine == Some(true)
                            && b.f6.is_some_and(|x| (x < BORDER) == under)
                            && month.is_none_or(|m| b.month() == m)
                            && rise.is_none_or(|r| b.rise() == r)
                    })
                    .collect();
                let lots: usize = set.iter().map(|b| b.lots.len()).sum();
                let coins: BTreeSet<&str> = set.iter().map(|b| b.coin.as_str()).collect();
                let days: BTreeSet<i64> = set.iter().map(|b| b.day()).collect();
                let coin_days: BTreeSet<(&str, i64)> =
                    set.iter().map(|b| (b.coin.as_str(), b.day())).collect();
                let month = month.map_or("all", |m| {
                    ["2026-10", "2026-11", "2026-12"]
                        .get(m)
                        .copied()
                        .unwrap_or("?")
                });
                let _ = writeln!(
                    out,
                    "{cell}\t{month}\t{side}\t{class}\t{lots}\t{}\t{}\t{}\t{}",
                    set.len(),
                    coins.len(),
                    days.len(),
                    coin_days.len()
                );
            }
        }
    }
    out
}

fn flag(x: Option<bool>) -> &'static str {
    x.map_or("NA", |x| if x { "1" } else { "0" })
}

fn blow_table(blows: &[Blow]) -> String {
    let mut out = String::from(
        "coin\tsd\tt_blow_ms\tt_send_ms\tsize_pct\tlots\tfine\tfine_own_day\tf6\tf6_early\trepeated\tcopy\n",
    );
    let num = |x: Option<f64>| x.map_or("NA".to_string(), |v| v.to_string());
    for b in blows {
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            b.coin,
            b.sd,
            b.t_blow,
            b.t_send,
            b.size,
            b.lots.len(),
            flag(b.fine),
            flag(b.fine_day),
            num(b.f6),
            num(b.early),
            u8::from(b.repeated),
            u8::from(b.copy)
        );
    }
    out
}

/// The gate and the counts of every cell (the first is the object of MAIN); with `--walk` the word and the tables.
pub fn run(paths: &Paths, cells: &[u32], threads: usize) -> Result<()> {
    let ticks = ticks(&paths.ctx)?;
    let pool = read_table(&paths.features)?;
    std::fs::create_dir_all(&paths.out)?;
    let mut gates = String::from("cell\twhat\tn\n");
    let mut months =
        String::from("cell\tmonth\tside\tclass\tlots\tblows\tcoins\tdays\tcoin_days\n");
    let mut sets = Vec::new();
    for &cell in cells {
        let mut all = Vec::new();
        for run in &paths.runs {
            all.extend(orders(run, cell)?);
        }
        let price_differs = all.iter().filter(|o| o.price != o.ext).count();
        count(
            &mut gates,
            cell,
            "orders whose price is not the extreme",
            price_differs,
        );
        let mut blows = group(all, &ticks);
        let seen = marks_of(&mut blows, &paths.root, &pool, threads)?;
        gates.push_str(&gate(cell, &blows, &seen));
        months.push_str(&by_month(cell, &blows));
        std::fs::write(
            paths.out.join(format!("calm-blows-{cell}.tsv")),
            blow_table(&blows),
        )?;
        sets.push((cell, blows));
    }
    std::fs::write(paths.out.join("calm-gate.tsv"), &gates)?;
    std::fs::write(paths.out.join("calm-months.tsv"), &months)?;
    print!("{gates}");
    match &paths.walk {
        Some(walk) => read::run(&sets, walk, &paths.out),
        None => Ok(()),
    }
}
