//! The tables of the page: the stairs first, then the one table for the word (step g), the choice, and the rows beside.

use super::super::rec::{in_days, is_open};
use super::super::stats::{self, quantile, Val};
use super::books::Books;
use super::entry::{ret, Out, DELAYS, KS, MAIN, TEN};
use super::way::{How, LATENCY};
use super::{
    by_price, market, partial, Args, Legs, Live, Printed, Result1, Row, CUT, LATE_100, LATE_50,
    PRINT, TOO_GOOD, WORD,
};
use crate::markevent::{f, n, DAY_MS, FIRST_DAY, HOUR_MS, LAST_DAY};
use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

pub struct Input<'a> {
    pub a: &'a Args,
    pub books: &'a Books,
    pub rows: &'a [Row],
    pub printed: &'a [Printed],
    pub live: &'a [Vec<Live>],
    /// the middle of the colour's own exit after the fill, ms
    pub clock: Option<i64>,
    pub notes: &'a str,
}

const OUTS: [(Out, &str); 2] = [(Out::O1, "O1"), (Out::O2, "O2")];
const STOPS: [&str; 3] = ["1/2 push", "1 push", "2 pushes"];
/// The cell named before the run: stop 1 push, O1.
const NAMED: (usize, usize) = (1, 0);
const LATE_BY: f64 = 346.0;
const DEPOSIT: f64 = 500.0;
const DRAWS: usize = 4_000;
/// The live cell's «5 $ at the stop» with fees: a loss past this is counted on its own.
const HEAVY: f64 = 5.5;
const HEAVIER: f64 = 10.0;

fn name(k: usize, o: usize) -> String {
    format!(
        "stop {}, {}",
        STOPS.get(k).unwrap_or(&"?"),
        OUTS.get(o).map_or("?", |x| x.1)
    )
}

/// A lot of a table: its row and what it made.
type Lot<'a> = (&'a Row, Result1);

/// The sized lot of a cell at a delay.
pub(super) fn cell(
    i: &Input<'_>,
    row: &Row,
    d: usize,
    k: usize,
    out: Out,
    cut: Option<i64>,
) -> Option<Result1> {
    let t = row.at.get(d)?.as_ref()?.book.get(1)?.get(k)?.as_ref()?;
    by_price(i.books, row, t, out, cut, WORD)
}

/// `cell` priced by another column.
fn column(i: &Input<'_>, row: &Row, k: usize, out: Out, legs: Legs) -> Option<Result1> {
    let t = row.at.get(MAIN)?.as_ref()?.book.get(1)?.get(k)?.as_ref()?;
    by_price(i.books, row, t, out, None, legs)
}

fn flat(i: &Input<'_>, row: &Row, d: usize, k: usize, out: Out) -> Option<Result1> {
    let t = row.at.get(d)?.as_ref()?.book.first()?.get(k)?.as_ref()?;
    by_price(i.books, row, t, out, None, WORD)
}

/// Steps (b) and (c): the book's way in and a market order out at + 10 s, no stop.
fn ten(i: &Input<'_>, row: &Row, d: usize) -> Option<Result1> {
    let way = row.at.get(d)?.as_ref()?;
    let t = way.book.first()?.first()?.as_ref()?;
    let (day, at) = (row.tape.as_ref()?, row.s + TEN);
    let (entry, a) = market(
        i.books,
        &row.coin,
        day,
        way.fill,
        row.buy(),
        t.usd,
        None,
        WORD.entry,
    )?;
    let (exit, b) = market(
        i.books,
        &row.coin,
        day,
        at,
        row.side() < 0.0,
        t.usd,
        Some(entry),
        WORD.exit,
    )?;
    let r = ret(row.side(), entry, exit, How::Clock);
    r.is_finite().then_some(Result1 {
        usd: t.usd,
        ret: r,
        at,
        how: How::Clock,
        mfe: f64::NAN,
        mae: f64::NAN,
        entry,
        exit,
        printed: a || b,
    })
}

/// A lot with every price of every cell: a coin-hour the vendor lacks takes its lots out of every cell alike.
pub(super) fn priced(i: &Input<'_>, row: &Row, d: usize) -> bool {
    (0..3).all(|k| {
        OUTS.iter().all(|(out, _)| {
            cell(i, row, d, k, *out, None).is_some() && flat(i, row, d, k, *out).is_some()
        }) && flat(i, row, d, k, Out::Ten(row.s + TEN)).is_some()
    }) && ten(i, row, d).is_some()
}

fn open_days() -> Vec<i64> {
    (FIRST_DAY..=LAST_DAY)
        .filter(|&d| in_days(d) && is_open(d))
        .collect()
}

fn val(row: &Row, x: f64) -> Val {
    let d = row.day();
    (x, row.id * 100_000 + d, (d - FIRST_DAY) / 3)
}

/// The sums of each open day, a day without a lot 0.
fn daily<'a>(lots: impl Iterator<Item = (i64, f64)> + 'a) -> Vec<(i64, f64)> {
    let mut by: BTreeMap<i64, f64> = open_days().into_iter().map(|d| (d, 0.0)).collect();
    for (day, x) in lots {
        *by.entry(day).or_default() += x;
    }
    by.into_iter().collect()
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let m = v.iter().sum::<f64>() / n(v.len());
    let s = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n(v.len())).sqrt();
    (m, s)
}

fn ratio(v: &[f64]) -> f64 {
    let (m, s) = mean_sd(v);
    if s > 0.0 {
        m / s
    } else {
        f64::NAN
    }
}

pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let m = u64::try_from(count.max(1)).unwrap_or(1);
        usize::try_from(self.0 % m).unwrap_or(0)
    }
}

/// 4 000 draws of whole clusters (`(sum, count)`), seed 1: the sorted means.
fn draws(g: &[(f64, f64)]) -> Vec<f64> {
    let mut r = Rng(1);
    let mut out: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut s, mut c) = (0.0, 0.0);
            for _ in 0..g.len() {
                if let Some(x) = g.get(r.below(g.len())) {
                    s += x.0;
                    c += x.1;
                }
            }
            s / c
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

fn clusters(v: &[Val], block: bool) -> Vec<(f64, f64)> {
    let mut g: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for x in v.iter().filter(|x| x.0.is_finite()) {
        let e = g.entry(if block { x.2 } else { x.1 }).or_default();
        e.0 += x.0;
        e.1 += 1.0;
    }
    g.into_values().collect()
}

/// The wider 95 % band of the mean (3-day blocks, coin-days) and the larger of the two two-sided p.
pub fn band_p(v: &[Val]) -> (f64, f64, f64, f64) {
    let m = stats::mean(v.iter().map(|x| x.0));
    let (mut lo, mut hi, mut p) = (m, m, 0.0_f64);
    for block in [false, true] {
        let g = clusters(v, block);
        if g.len() < 3 {
            return (m, f64::NAN, f64::NAN, f64::NAN);
        }
        let b = draws(&g);
        let (l, h) = (quantile(&b, 0.025), quantile(&b, 0.975));
        if h - l > hi - lo {
            (lo, hi) = (l, h);
        }
        let under = n(b.iter().filter(|x| **x <= 0.0).count()) / n(DRAWS);
        p = p.max((2.0 * under).min(1.0));
    }
    (m, lo, hi, p)
}

fn text(v: &[Val]) -> String {
    let (m, lo, hi, _) = band_p(v);
    format!("{m:+.3} [{lo:+.3}; {hi:+.3}]")
}

/// Blocks of 3 days of a day series, resampled with seed 1: the 2.5 % point of `stat`.
fn paired_low(
    x: &[(i64, f64)],
    y: &[(i64, f64)],
    stat: impl Fn(&[f64], &[f64]) -> f64,
) -> (f64, f64) {
    let mut blocks: BTreeMap<i64, Vec<(f64, f64)>> = BTreeMap::new();
    for (a, b) in x.iter().zip(y) {
        blocks
            .entry((a.0 - FIRST_DAY) / 3)
            .or_default()
            .push((a.1, b.1));
    }
    let blocks: Vec<Vec<(f64, f64)>> = blocks.into_values().collect();
    let mut r = Rng(1);
    let mut out: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut a, mut b) = (Vec::new(), Vec::new());
            for _ in 0..blocks.len() {
                if let Some(c) = blocks.get(r.below(blocks.len())) {
                    a.extend(c.iter().map(|x| x.0));
                    b.extend(c.iter().map(|x| x.1));
                }
            }
            stat(&a, &b)
        })
        .filter(|x| x.is_finite())
        .collect();
    out.sort_by(f64::total_cmp);
    (quantile(&out, 0.025), quantile(&out, 0.975))
}

/// The furthest fall of the running sum, the lots in the order they left.
pub(super) fn fall(money: &mut [(i64, f64)]) -> f64 {
    money.sort_by_key(|x| x.0);
    let (mut sum, mut peak, mut worst) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (_, x) in money.iter() {
        sum += x;
        peak = peak.max(sum);
        worst = worst.min(sum - peak);
    }
    worst
}

fn total(v: &[Lot<'_>]) -> f64 {
    v.iter().map(|x| x.1.money()).sum()
}

fn fall_of(v: &[Lot<'_>]) -> f64 {
    let mut m: Vec<(i64, f64)> = v.iter().map(|x| (x.1.at, x.1.money())).collect();
    fall(&mut m)
}

fn days_of(v: &[Lot<'_>]) -> Vec<(i64, f64)> {
    daily(v.iter().map(|x| (x.0.day(), x.1.money())))
}

/// One lot a coin and one over all coins: `coin_only` keeps the bound per coin alone. Returns the lots and the rows skipped.
pub(super) fn bound<'a>(
    rows: &[&'a Row],
    coin_only: bool,
    value: impl Fn(&Row) -> Option<Result1>,
) -> (Vec<Lot<'a>>, usize) {
    let mut sorted: Vec<&Row> = rows.to_vec();
    sorted.sort_by(|a, b| (a.s, &a.coin).cmp(&(b.s, &b.coin)));
    let mut free: HashMap<&str, i64> = HashMap::new();
    let (mut out, mut skipped) = (Vec::new(), 0);
    for row in sorted {
        let key = if coin_only { row.coin.as_str() } else { "" };
        if free.get(key).is_some_and(|&t| row.s < t) {
            skipped += 1;
            continue;
        }
        if let Some(v) = value(row) {
            free.insert(key, v.at);
            out.push((row, v));
        }
    }
    (out, skipped)
}

/// The wave beside one grid of the live strategy: no lot opens while a live lot is open, a live fill takes the wave lot out.
pub(super) struct Beside<'a> {
    pub(super) lots: Vec<Lot<'a>>,
    /// rows kept out, lots cut short
    kept_out: usize,
    cut: usize,
}

pub(super) fn beside<'a>(
    rows: &[&'a Row],
    live: &[Live],
    d: usize,
    value: impl Fn(&Row, Option<i64>) -> Option<Result1>,
) -> Beside<'a> {
    let mut sorted: Vec<&Row> = rows.to_vec();
    sorted.sort_by(|a, b| (a.s, &a.coin).cmp(&(b.s, &b.coin)));
    let mut out = Beside {
        lots: Vec::new(),
        kept_out: 0,
        cut: 0,
    };
    let mut free = i64::MIN;
    for row in sorted {
        if row.s < free {
            continue;
        }
        let Some(way) = row.at.get(d).and_then(Option::as_ref) else {
            continue;
        };
        let next = live.partition_point(|l| l.t_in <= way.send);
        if live.iter().take(next).any(|l| l.t_out > way.send) {
            out.kept_out += 1;
            continue;
        }
        let cut = live.get(next).map(|l| l.t_in);
        if let Some(v) = value(row, cut) {
            out.cut += usize::from(v.how == How::Cut);
            free = v.at;
            out.lots.push((row, v));
        }
    }
    out
}

/// One line of the stairs.
fn step(out: &mut String, label: &str, v: &[Lot<'_>], scale: f64) {
    let money = total(v) * scale;
    let count = n(v.len()) * scale;
    let _ = writeln!(
        out,
        "{label}\t{:.0}\t{:+.3}\t{:+.1}\t{:+.1}",
        count,
        money / count,
        money,
        fall_of(v) * scale
    );
}

struct Sets<'a> {
    /// rule 1's own lots of the fine step with every price
    stairs: Vec<&'a Row>,
    /// every row of the fine step with every price
    all: Vec<&'a Row>,
}

fn stairs(out: &mut String, i: &Input<'_>, sets: &Sets<'_>, k: usize, o: usize) {
    let Some(&(exit, _)) = OUTS.get(o) else {
        return;
    };
    let _ = writeln!(
        out,
        "\n## Stairs, {} (500 $ of a deposit; one change a step)\nstep\tlots\t$ a lot\t$ in all\tfurthest fall $",
        name(k, o)
    );
    let each = |value: &dyn Fn(&Row) -> Option<Result1>| -> Vec<Lot<'_>> {
        sets.stairs
            .iter()
            .filter_map(|&r| value(r).map(|v| (r, v)))
            .collect()
    };
    let prints = each(&|r| {
        r.print10.is_finite().then_some(Result1 {
            usd: DEPOSIT,
            ret: r.print10,
            at: r.s + TEN,
            how: How::Clock,
            mfe: f64::NAN,
            mae: f64::NAN,
            entry: f64::NAN,
            exit: f64::NAN,
            printed: true,
        })
    });
    step(out, "(a) + 250, prints, out at + 10 s", &prints, 1.0);
    step(out, "(b) the book", &each(&|r| ten(i, r, 0)), 1.0);
    step(out, "(c) + 350", &each(&|r| ten(i, r, MAIN)), 1.0);
    step(
        out,
        "(d) the stop, out at + 10 s",
        &each(&|r| flat(i, r, MAIN, k, Out::Ten(r.s + TEN))),
        1.0,
    );
    step(
        out,
        "(e) the way out",
        &each(&|r| flat(i, r, MAIN, k, exit)),
        1.0,
    );
    step(
        out,
        "(f) 5 $ at the stop",
        &each(&|r| cell(i, r, MAIN, k, exit, None)),
        1.0,
    );
    let (g, skipped) = bound(&sets.all, false, |r| cell(i, r, MAIN, k, exit, None));
    step(out, "(g) one deposit (every row of rule 1)", &g, 1.0);
    let mut h: Vec<Lot<'_>> = Vec::new();
    for grid in i.live {
        h.extend(
            beside(&sets.all, grid, MAIN, |r, cut| {
                cell(i, r, MAIN, k, exit, cut)
            })
            .lots,
        );
    }
    step(
        out,
        "(h) live first (four grids / 4)",
        &h,
        1.0 / n(i.live.len()),
    );
    let _ = writeln!(out, "rows skipped at (g) while a lot stood: {skipped}");
}

fn q3(v: impl Iterator<Item = f64>) -> String {
    let mut x: Vec<f64> = v.filter(|x| x.is_finite()).collect();
    x.sort_by(f64::total_cmp);
    format!(
        "{:.2}/{:.2}/{:.2}",
        quantile(&x, 0.1),
        quantile(&x, 0.5),
        quantile(&x, 0.9)
    )
}

/// What one cell's lots of step (g) did.
fn describe(out: &mut String, k: usize, v: &[Lot<'_>], skipped: usize, named_fall: f64) {
    let days = days_of(v);
    let series: Vec<f64> = days.iter().map(|x| x.1).collect();
    let money = total(v);
    let lots = n(v.len());
    let plus: f64 = v.iter().map(|x| x.1.money().max(0.0)).sum();
    let minus: f64 = v.iter().map(|x| x.1.money().min(0.0)).sum();
    let worst_fall = fall_of(v);
    let per: Vec<Val> = v.iter().map(|x| val(x.0, x.1.money())).collect();
    let day_vals: Vec<Val> = days
        .iter()
        .map(|&(d, x)| (x, d, (d - FIRST_DAY) / 3))
        .collect();
    let _ = writeln!(
        out,
        "lots {} ({:.1} a day over {} days), rows skipped while a lot stood {skipped}",
        v.len(),
        lots / n(days.len()),
        days.len()
    );
    let _ = writeln!(
        out,
        "$ a lot {} | $ a day {} | $ in all {money:+.1} = {:+.1} % of the deposit",
        text(&per),
        text(&day_vals),
        money / DEPOSIT * 100.0
    );
    let _ = writeln!(
        out,
        "won {:.0} of 100 | plus over minus {:.2} | furthest fall {worst_fall:+.1} $ ({:+.1} %) | daily mean over SD {:.3} | $ at the named cell's fall {:+.1}",
        100.0 * n(v.iter().filter(|x| x.1.money() > 0.0).count()) / lots,
        plus / -minus,
        worst_fall / DEPOSIT * 100.0,
        ratio(&series),
        money * named_fall / worst_fall
    );
    // the months of 2026 from 1 October
    let month = |d: i64| match d - FIRST_DAY {
        x if x < 31 => "Oct",
        x if x < 61 => "Nov",
        _ => "Dec",
    };
    let mut months: BTreeMap<usize, (&str, f64)> = BTreeMap::new();
    for x in v {
        let m = month(x.0.day());
        let at = ["Oct", "Nov", "Dec"]
            .iter()
            .position(|&y| y == m)
            .unwrap_or(0);
        months.entry(at).or_insert((m, 0.0)).1 += x.1.money();
    }
    let _ = writeln!(
        out,
        "by month: {}",
        months
            .values()
            .map(|(m, s)| format!("{m} {s:+.1}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(
        out,
        "best print on the way (MPU), % 10/50/90: {} | worst (MPP): {}",
        q3(v.iter().map(|x| x.1.mfe)),
        q3(v.iter().map(|x| x.1.mae))
    );
    let worst_lot = v.iter().min_by(|a, b| a.1.money().total_cmp(&b.1.money()));
    let worst_day = days.iter().min_by(|a, b| a.1.total_cmp(&b.1));
    if let (Some(l), Some(d)) = (worst_lot, worst_day) {
        let _ = writeln!(
            out,
            "worst lot {:+.2} $ ({} at {}) | worst day {:+.2} $ (day {})",
            l.1.money(),
            l.0.coin,
            l.0.s,
            d.1,
            d.0
        );
    }
    for (label, buy) in [("buy", true), ("sell", false)] {
        let part: Vec<&Lot<'_>> = v.iter().filter(|x| x.0.buy() == buy).collect();
        let s: f64 = part.iter().map(|x| x.1.money()).sum();
        let _ = write!(
            out,
            "{label}: lots {} $ {s:+.1} ({:.0} of 100 of the $) | ",
            part.len(),
            100.0 * s / money
        );
    }
    let mut coins: HashMap<&str, f64> = HashMap::new();
    for x in v {
        *coins.entry(x.0.coin.as_str()).or_default() += x.1.money();
    }
    let coin = coins
        .iter()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|x| (*x.0, *x.1));
    let best_day = days.iter().max_by(|a, b| a.1.total_cmp(&b.1));
    if let (Some((coin, c)), Some(d)) = (coin, best_day) {
        let _ = writeln!(
            out,
            "without the largest coin ({coin}, {c:+.1}) {:+.1} | without the largest day (day {}, {:+.1}) {:+.1}",
            money - c,
            d.0,
            d.1,
            money - d.1
        );
    }
    let count = |how: How| v.iter().filter(|x| x.1.how == how).count();
    let held = |ms: i64| {
        v.iter()
            .filter(|x| x.0.at[MAIN].as_ref().is_some_and(|w| x.1.at - w.fill > ms))
            .count()
    };
    let _ = writeln!(
        out,
        "left by: stop {} | limit {} | limit passed at arrival {} | colour {} | end of block or delisting {} | tape stopped {} | stood over 60 s {}, 10 min {}, 1 h {}",
        count(How::Stop),
        count(How::Limit),
        count(How::Passed),
        count(How::Colour),
        count(How::End),
        count(How::Stopped),
        held(60_000),
        held(600_000),
        held(HOUR_MS)
    );
    falls_and_losses(out, v);
    let trade = |x: &Lot<'_>| {
        x.0.at[MAIN]
            .as_ref()
            .and_then(|w| w.book[1].get(k)?.as_ref())
            .map_or((f64::NAN, f64::NAN), |t| (t.risk, t.usd))
    };
    let _ = writeln!(
        out,
        "from the entry to the stop line, % 10/50/90: {} | size $ 10/50/90: {}",
        q3(v.iter().map(|x| trade(x).0)),
        q3(v.iter().map(|x| trade(x).1))
    );
}

fn utc(ms: i64) -> String {
    let day = ms.div_euclid(DAY_MS) - FIRST_DAY;
    let (month, date) = match day {
        x if x < 31 => ("10", x + 1),
        x if x < 61 => ("11", x - 30),
        x => ("12", x - 60),
    };
    let minute = ms.rem_euclid(DAY_MS) / 60_000;
    format!("{date:02}.{month} {:02}:{:02}", minute / 60, minute % 60)
}

/// The $ by coin of these lots, the worst first.
fn by_coin<'a>(v: &[&Lot<'a>]) -> Vec<(&'a str, usize, f64)> {
    let mut by: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
    for x in v {
        let e = by.entry(x.0.coin.as_str()).or_default();
        e.0 += 1;
        e.1 += x.1.money();
    }
    let mut out: Vec<(&str, usize, f64)> = by.into_iter().map(|(c, x)| (c, x.0, x.1)).collect();
    out.sort_by(|a, b| a.2.total_cmp(&b.2));
    out
}

fn falls_and_losses(out: &mut String, v: &[Lot<'_>]) {
    let mut sorted: Vec<&Lot<'_>> = v.iter().collect();
    sorted.sort_by_key(|x| x.1.at);
    let (mut sum, mut peak, mut peak_at) = (0.0_f64, 0.0_f64, i64::MIN);
    let (mut worst, mut from, mut to) = (0.0_f64, i64::MIN, i64::MIN);
    for x in &sorted {
        sum += x.1.money();
        if sum > peak {
            (peak, peak_at) = (sum, x.1.at);
        }
        if sum - peak < worst {
            (worst, from, to) = (sum - peak, peak_at, x.1.at);
        }
    }
    let inside: Vec<&Lot<'_>> = sorted
        .iter()
        .copied()
        .filter(|x| x.1.at > from && x.1.at <= to)
        .collect();
    let _ = writeln!(
        out,
        "the furthest fall {worst:+.1} $: {} - {} UTC, {} lots, {} of them losing; by coin: {}",
        utc(inside.first().map_or(to, |x| x.1.at)),
        utc(to),
        inside.len(),
        inside.iter().filter(|x| x.1.money() < 0.0).count(),
        by_coin(&inside)
            .iter()
            .take(3)
            .map(|(c, n, s)| format!("{c} {n} lots {s:+.1}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(
        out,
        "the five worst coins (lots, $, its own furthest fall):"
    );
    for (coin, lots, money) in by_coin(&sorted).into_iter().take(5) {
        let own: Vec<Lot<'_>> = v.iter().filter(|x| x.0.coin == coin).copied().collect();
        let _ = writeln!(out, "  {coin}\t{lots}\t{money:+.1}\t{:+.1}", fall_of(&own));
    }
    let lost = |limit: f64| {
        let part: Vec<f64> = v
            .iter()
            .map(|x| x.1.money())
            .filter(|&m| m < -limit)
            .collect();
        (part.len(), part.iter().sum::<f64>())
    };
    let ((a, sa), (b, sb)) = (lost(HEAVY), lost(HEAVIER));
    let _ = writeln!(
        out,
        "lots losing over {HEAVY} $: {a}, {sa:+.1} $ | over {HEAVIER} $: {b}, {sb:+.1} $"
    );
    let printed: Vec<&Lot<'_>> = v.iter().filter(|x| x.1.printed).collect();
    let _ = writeln!(
        out,
        "lots with a leg without a book within 1 s, priced by the prints: {}, {:+.1} $",
        printed.len(),
        printed.iter().map(|x| x.1.money()).sum::<f64>()
    );
}

/// The one table of the word: the six cells at step (g), Holm over them, and the cell that goes to new days.
fn word(out: &mut String, i: &Input<'_>, sets: &Sets<'_>) -> (usize, usize, bool) {
    let cells: Vec<((usize, usize), Vec<Lot<'_>>, usize)> = (0..3)
        .flat_map(|k| (0..2).map(move |o| (k, o)))
        .map(|(k, o)| {
            let exit = OUTS.get(o).map_or(Out::O1, |x| x.0);
            let (v, skipped) = bound(&sets.all, false, |r| cell(i, r, MAIN, k, exit, None));
            ((k, o), v, skipped)
        })
        .collect();
    let named_fall = cells
        .iter()
        .find(|c| c.0 == NAMED)
        .map_or(f64::NAN, |c| fall_of(&c.1));
    let ps: Vec<f64> = cells
        .iter()
        .map(|c| {
            band_p(
                &c.1.iter()
                    .map(|x| val(x.0, x.1.money()))
                    .collect::<Vec<_>>(),
            )
            .3
        })
        .collect();
    // Holm over the six
    let mut order: Vec<usize> = (0..ps.len()).collect();
    order.sort_by(|&a, &b| {
        ps.get(a)
            .unwrap_or(&1.0)
            .total_cmp(ps.get(b).unwrap_or(&1.0))
    });
    let mut holm = vec![false; ps.len()];
    for (rank, &j) in order.iter().enumerate() {
        if ps
            .get(j)
            .is_none_or(|&p| p.is_nan() || p > 0.05 / n(ps.len() - rank))
        {
            break;
        }
        if let Some(h) = holm.get_mut(j) {
            *h = true;
        }
    }
    let _ = writeln!(
        out,
        "\n# THE WORD: step (g), + 350 ms, in and out by the first book after our order arrives, fine step, one deposit, without live; $ of a 500 $ deposit"
    );
    let mut passes = Vec::new();
    for (j, c) in cells.iter().enumerate() {
        let per: Vec<Val> = c.1.iter().map(|x| val(x.0, x.1.money())).collect();
        let (m, lo, _, p) = band_p(&per);
        let pass = m > 0.0 && lo > 0.0 && holm.get(j) == Some(&true);
        passes.push((
            c.0,
            pass,
            ratio(&days_of(&c.1).iter().map(|x| x.1).collect::<Vec<_>>()),
        ));
        let _ = writeln!(
            out,
            "\n## {}{}\np {p:.4}, Holm over six: {} | passes: {}",
            name(c.0 .0, c.0 .1),
            if c.0 == NAMED { " (named)" } else { "" },
            if holm.get(j) == Some(&true) {
                "yes"
            } else {
                "no"
            },
            if pass { "yes" } else { "no" }
        );
        describe(out, c.0 .0, &c.1, c.2, named_fall);
    }
    // the choice
    let _ = writeln!(out, "\n## Chosen");
    let series = |key: (usize, usize)| {
        cells
            .iter()
            .find(|c| c.0 == key)
            .map_or_else(Vec::new, |c| days_of(&c.1))
    };
    let named_pass = passes.iter().any(|x| x.0 == NAMED && x.1);
    let chosen = if named_pass {
        let base = series(NAMED);
        let mut better: Vec<((usize, usize), f64)> = Vec::new();
        for x in passes.iter().filter(|x| x.0 != NAMED && x.1) {
            let (lo, hi) = paired_low(&series(x.0), &base, |a, b| ratio(a) - ratio(b));
            let _ = writeln!(
                out,
                "{} against the named one, mean over SD of the daily $: difference band [{lo:+.3}; {hi:+.3}]",
                name(x.0 .0, x.0 .1)
            );
            if lo > 0.0 {
                better.push((x.0, x.2));
            }
        }
        Some(
            better
                .into_iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map_or(NAMED, |x| x.0),
        )
    } else {
        // the narrowest stop, and at one stop O1 before O2: the order of the cells
        passes.iter().find(|x| x.1).map(|x| x.0)
    };
    match chosen {
        Some((k, o)) => {
            let _ = writeln!(out, "goes to new days: {}", name(k, o));
            (k, o, true)
        }
        None => {
            let _ = writeln!(
                out,
                "no cell passes: nothing goes to new days (the rows below read the named one)"
            );
            (NAMED.0, NAMED.1, false)
        }
    }
}

fn line(out: &mut String, label: &str, v: &[Lot<'_>]) {
    let per: Vec<Val> = v.iter().map(|x| val(x.0, x.1.money())).collect();
    let _ = writeln!(
        out,
        "{label}\tlots {}\t$ a lot {}\t$ in all {:+.1}\tfurthest fall {:+.1}",
        v.len(),
        text(&per),
        total(v),
        fall_of(v)
    );
}

fn rows_beside(out: &mut String, i: &Input<'_>, sets: &Sets<'_>, k: usize, o: usize) {
    let Some(&(exit, _)) = OUTS.get(o) else {
        return;
    };
    let value = |r: &Row| cell(i, r, MAIN, k, exit, None);
    let _ = writeln!(out, "\n# Rows beside, {} (no word)", name(k, o));
    let (g, _) = bound(&sets.all, false, value);
    line(out, "step (g), + 350", &g);
    for (d, ms) in DELAYS.iter().enumerate().filter(|x| x.0 != MAIN) {
        let rows: Vec<&Row> = i
            .rows
            .iter()
            .filter(|r| !r.quiet && r.fine && priced(i, r, d))
            .collect();
        let (v, _) = bound(&rows, false, |r| cell(i, r, d, k, exit, None));
        line(out, &format!("way in at + {ms}"), &v);
    }
    let known = |x: f64| x.is_finite() && x <= LATE_BY;
    let late = |r: &Row| !(known(r.arr.row) && known(r.arr.print));
    let in_time: Vec<&Row> = sets.all.iter().copied().filter(|r| !late(r)).collect();
    let _ = writeln!(
        out,
        "rows whose two news were not in by + 346 ms on the raw stamps: {} of {}",
        sets.all.len() - in_time.len(),
        sets.all.len()
    );
    line(
        out,
        "the word without them",
        &bound(&in_time, false, value).0,
    );
    if let Some(c) = i.clock {
        let at = |r: &Row| r.at[MAIN].as_ref().map_or(0, |w| w.fill + c);
        let (v, _) = bound(&sets.all, false, |r| {
            let out = if o == 0 {
                Out::ClockO1(at(r))
            } else {
                Out::ClockO2(at(r))
            };
            cell(i, r, MAIN, k, out, None)
        });
        line(
            out,
            &format!("a plain clock at {:.2} s for the colour", f(c) / 1_000.0),
            &v,
        );
    }
    for (j, stop) in STOPS.iter().enumerate() {
        let (v, _) = bound(&sets.all, false, |r| cell(i, r, MAIN, j, Out::Back, None));
        line(
            out,
            &format!("limit at the price before the stamp, stop {stop}"),
            &v,
        );
    }
    if o == 0 {
        let (v, _) = bound(&sets.all, false, value);
        let sum: f64 = v
            .iter()
            .filter_map(|x| {
                let t = x.0.at[MAIN].as_ref()?.book[1].get(k)?.as_ref()?;
                partial(i.books, x.0, t)
            })
            .sum();
        let thin = v
            .iter()
            .filter(|x| {
                x.1.how == How::Limit
                    && x.0.at[MAIN]
                        .as_ref()
                        .and_then(|w| w.book[1].get(k)?.as_ref())
                        .is_some_and(|t| t.thin)
            })
            .count();
        let _ = writeln!(
            out,
            "limit exits with less than our size printed beyond in that ms: {thin}; $ in all when only that part fills and the rest waits {sum:+.1} (full fill {:+.1})",
            total(&v)
        );
    }
    let every: Vec<Lot<'_>> = sets
        .all
        .iter()
        .filter_map(|&r| flat(i, r, MAIN, k, exit).map(|v| (r, v)))
        .collect();
    line(out, "every row at 500 $, no bound at all", &every);
    let every_lot: Vec<Lot<'_>> = sets
        .all
        .iter()
        .filter_map(|&r| value(r).map(|v| (r, v)))
        .collect();
    line(out, "every row, sized, no bound", &every_lot);
    // by what was known of each lot: the lots of step (g)
    let part = |out: &mut String, label: &str, keep: &dyn Fn(&Row) -> bool| {
        let v: Vec<Lot<'_>> = g.iter().copied().filter(|x| keep(x.0)).collect();
        line(out, label, &v);
    };
    part(
        out,
        "8 and more other coins the same way in the 60 s before",
        &|r| r.others >= 8,
    );
    part(out, "1 - 7 others", &|r| (1..8).contains(&r.others));
    part(out, "alone", &|r| r.others == 0);
    part(
        out,
        "a live lot of the coin and side open at our send",
        &|r| r.open,
    );
    part(out, "no live lot open then", &|r| !r.open && !r.later);
    part(out, "one comes only later (hindsight)", &|r| r.later);
    let room = |r: &Row| {
        r.at[MAIN]
            .as_ref()
            .and_then(|w| w.book[1].get(k)?.as_ref())
            .map_or(f64::NAN, |t| r.side() * (r.r - t.entry) / t.entry * 100.0)
    };
    part(out, "room to the price before the stamp over 0.6 %", &|r| {
        room(r) > 0.6
    });
    part(out, "room 0.6 % and under", &|r| room(r) <= 0.6);
    let rest: Vec<&Row> = i
        .rows
        .iter()
        .filter(|r| !r.quiet && !r.fine && priced(i, r, MAIN))
        .collect();
    let others = i.rows.iter().filter(|r| !r.quiet && !r.fine).count();
    let _ = writeln!(
        out,
        "the rest of the coins: {} of their {others} rows have every book in the store (none fetched)",
        rest.len()
    );
    line(
        out,
        "the rest of the coins, one deposit",
        &bound(&rest, false, value).0,
    );
}

/// One row of a column's table: the mean with its band, the sum, the fall, the months and the daily mean over SD.
fn full_line(out: &mut String, label: &str, v: &[Lot<'_>]) {
    let per: Vec<Val> = v.iter().map(|x| val(x.0, x.1.money())).collect();
    let month = |a: i64, b: i64| {
        v.iter()
            .filter(|x| (a..b).contains(&(x.0.day() - FIRST_DAY)))
            .map(|x| x.1.money())
            .sum::<f64>()
    };
    let series: Vec<f64> = days_of(v).iter().map(|x| x.1).collect();
    let _ = writeln!(
        out,
        "{label}\tlots {}\t$ a lot {}\t$ in all {:+.1}\tfurthest fall {:+.1}\tOct / Nov / Dec {:+.0} / {:+.0} / {:+.0}\tdaily mean over SD {:.3}",
        v.len(),
        text(&per),
        total(v),
        fall_of(v),
        month(0, 31),
        month(31, 61),
        month(61, 400),
        ratio(&series)
    );
}

/// The market price of the stops against their own line, % of the entry, over 0 = better than the line.
fn stops_line(out: &mut String, k: usize, v: &[Lot<'_>]) {
    let past: Vec<f64> = v
        .iter()
        .filter(|x| x.1.how == How::Stop)
        .filter_map(|x| {
            let t = x.0.at[MAIN].as_ref()?.book[1].get(k)?.as_ref()?;
            let line = t.entry * (1.0 + x.0.w * t.risk / 100.0);
            Some(x.0.side() * (x.1.exit - line) / t.entry * 100.0)
        })
        .collect();
    let _ = writeln!(
        out,
        "  its stops against their line, %: mean {:+.2}, 10/50/90 {}; better than the line {} of {}",
        past.iter().sum::<f64>() / n(past.len()),
        q3(past.iter().copied()),
        past.iter().filter(|x| **x > 0.0).count(),
        past.len()
    );
}

/// The same lots of step (g), cell by cell, priced by every column of the page.
fn columns(out: &mut String, i: &Input<'_>, sets: &Sets<'_>) {
    let _ = writeln!(
        out,
        "\n# The columns of the price, step (g): the word first, the rows beside without a word"
    );
    let moved = |r: &Row, k: usize, j: usize, exit: Out, legs: Legs| {
        let t = r.at[MAIN].as_ref()?.moved.get(j)?.get(k)?.as_ref()?;
        by_price(i.books, r, t, exit, None, legs)
    };
    for k in 0..3 {
        for (o, (exit, _)) in OUTS.iter().enumerate() {
            let _ = writeln!(out, "\n## {}", name(k, o));
            for (label, legs) in [
                ("THE WORD: first book after the arrival", WORD),
                ("book before, the levels the tape passed taken away", CUT),
                ("first book after + 50 ms", LATE_50),
                ("first book after + 100 ms", LATE_100),
                ("first print of our side", PRINT),
                ("the book before, too good", TOO_GOOD),
            ] {
                let v = bound(&sets.all, false, |r| column(i, r, k, *exit, legs)).0;
                full_line(out, label, &v);
                stops_line(out, k, &v);
            }
            for (j, (label, legs)) in [
                (
                    "the word, the stop line and limit moved with the real entry",
                    WORD,
                ),
                (
                    "+ 50 ms, the stop line and limit moved with the real entry",
                    LATE_50,
                ),
                (
                    "+ 100 ms, the stop line and limit moved with the real entry",
                    LATE_100,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let v = bound(&sets.all, false, |r| moved(r, k, j, *exit, legs)).0;
                full_line(out, label, &v);
            }
        }
    }
}

/// The gate against the verifier's counts: the named cell, the exits alone and both legs.
fn gate(out: &mut String, i: &Input<'_>, sets: &Sets<'_>) {
    let (k, o) = NAMED;
    let exit = OUTS.get(o).map_or(Out::O1, |x| x.0);
    let _ = writeln!(
        out,
        "\n# Gate, {}: the lots of the registered run, priced again",
        name(k, o)
    );
    for (label, legs) in [
        ("the book before, both legs (told before)", TOO_GOOD),
        (
            "out: levels passed gone, in: the book before",
            Legs {
                entry: TOO_GOOD.entry,
                exit: CUT.exit,
            },
        ),
        (
            "out: first book after, in: the book before",
            Legs {
                entry: TOO_GOOD.entry,
                exit: WORD.exit,
            },
        ),
        (
            "out: first book after + 50 ms, in: the book before",
            Legs {
                entry: TOO_GOOD.entry,
                exit: LATE_50.exit,
            },
        ),
        (
            "out: first book after + 100 ms, in: the book before",
            Legs {
                entry: TOO_GOOD.entry,
                exit: LATE_100.exit,
            },
        ),
        ("in and out: first book after", WORD),
        ("in and out: + 50 ms", LATE_50),
        ("in and out: + 100 ms", LATE_100),
    ] {
        let v = bound(&sets.all, false, |r| column(i, r, k, exit, legs)).0;
        full_line(out, label, &v);
        stops_line(out, k, &v);
    }
}

/// The chosen cell on the quiet seconds, both by the prints: is the mark needed.
fn quiet(out: &mut String, i: &Input<'_>, sets: &Sets<'_>, k: usize, o: usize) {
    let index: HashMap<*const Row, usize> = i
        .rows
        .iter()
        .enumerate()
        .map(|(j, r)| (std::ptr::from_ref(r), j))
        .collect();
    let by = |j: usize| {
        i.printed
            .get(j)
            .and_then(|p| p.cells.get(k)?.get(o).copied()?)
    };
    let _ = writeln!(
        out,
        "\n## Quiet seconds, {}, by the prints (rule 1's own lots, each alone)",
        name(k, o)
    );
    for (label, which) in [
        ("the page's zero", 0),
        ("quiet seconds of the fine step alone", 1),
        ("fine step, the push matched", 2),
        (
            "fine step, the push matched, a coin with a 1 % row in the 10 min before",
            3,
        ),
    ] {
        let (mut wave, mut zero, mut diff) = (Vec::new(), Vec::new(), Vec::new());
        let mut pushes = Vec::new();
        for &row in &sets.stairs {
            let Some(mine) = index.get(&std::ptr::from_ref(row)).and_then(|&j| by(j)) else {
                continue;
            };
            let of = match which {
                0 => Some(&row.twins),
                h => row.harder.get(h - 1),
            };
            let twins: Vec<f64> = of
                .into_iter()
                .flatten()
                .filter_map(|&j| by(j).map(|v| v.money()))
                .collect();
            if twins.is_empty() {
                continue;
            }
            pushes.extend(
                of.into_iter()
                    .flatten()
                    .filter_map(|&j| i.rows.get(j))
                    .map(|r| r.push),
            );
            let z = twins.iter().sum::<f64>() / n(twins.len());
            wave.push(val(row, mine.money()));
            zero.push(val(row, z));
            diff.push(val(row, mine.money() - z));
        }
        let _ = writeln!(
            out,
            "{label}: lots {} | the wave's $ a lot {} | its quiet seconds' {} | the difference {} | mean push of the quiet seconds {:.2} %",
            wave.len(),
            text(&wave),
            text(&zero),
            text(&diff),
            pushes.iter().sum::<f64>() / n(pushes.len())
        );
    }
    let own: Vec<f64> = sets.stairs.iter().map(|r| r.push).collect();
    let _ = writeln!(
        out,
        "mean push of the wave's lots {:.2} %",
        own.iter().sum::<f64>() / n(own.len())
    );
}

fn colour_times(out: &mut String, sets: &Sets<'_>) {
    let ways: Vec<_> = sets
        .stairs
        .iter()
        .filter_map(|r| r.at[MAIN].as_ref())
        .collect();
    let _ = writeln!(
        out,
        "colour: s from the fill to its exit 10/50/90 {} | lots filled already in the colour, waiting for a new cross: {} of {} | warm-up cut at a closed day: {}",
        q3(ways
            .iter()
            .filter_map(|w| w.colour.map(|e| f(e + LATENCY - w.fill) / 1_000.0))),
        ways.iter().filter(|w| w.waited).count(),
        ways.len(),
        ways.iter().filter(|w| w.cold).count()
    );
    let _ = writeln!(
        out,
        "books at the fill: older than 10 s {}, crossed {}",
        ways.iter().filter(|w| w.age > 10_000).count(),
        ways.iter().filter(|w| w.crossed).count()
    );
}

/// The wave and the live strategy on one deposit, live first.
fn live_side(out: &mut String, i: &Input<'_>, sets: &Sets<'_>, k: usize, o: usize) {
    let Some(&(exit, _)) = OUTS.get(o) else {
        return;
    };
    let grids = n(i.live.len());
    let (mut wave, mut live, mut both) = (Vec::new(), Vec::new(), Vec::new());
    let (mut kept, mut cut, mut lost, mut lots) = (0usize, 0usize, 0usize, 0usize);
    for grid in i.live {
        let w = beside(&sets.all, grid, MAIN, |r, c| cell(i, r, MAIN, k, exit, c));
        kept += w.kept_out;
        cut += w.cut;
        lots += w.lots.len();
        for l in grid.iter().filter(|l| {
            let d = l.t_in.div_euclid(DAY_MS);
            in_days(d) && is_open(d)
        }) {
            let entry = (l.t_in, l.t_in.div_euclid(DAY_MS), l.usd / grids);
            live.push(entry);
            both.push(entry);
            lost += usize::from(w.lots.iter().any(|x| {
                x.0.at[MAIN]
                    .as_ref()
                    .is_some_and(|a| l.t_in > a.send && l.t_in <= x.1.at)
            }));
        }
        for x in &w.lots {
            let entry = (x.1.at, x.0.day(), x.1.money() / grids);
            wave.push(entry);
            both.push(entry);
        }
    }
    let _ = writeln!(
        out,
        "\n## Both on one deposit of 500 $, live first ({}; four grids, sums / 4; no engine: an upper edge)",
        name(k, o)
    );
    let series = |v: &[(i64, i64, f64)]| daily(v.iter().map(|x| (x.1, x.2)));
    for (label, v) in [
        ("the live strategy alone", &live),
        ("the wave beside it", &wave),
        ("both", &both),
    ] {
        let mut m: Vec<(i64, f64)> = v.iter().map(|x| (x.0, x.2)).collect();
        let s: Vec<f64> = series(v).iter().map(|x| x.1).collect();
        let _ = writeln!(
            out,
            "{label}\t$ {:+.1}\tfurthest fall {:+.1}\tdaily mean over SD {:.3}",
            m.iter().map(|x| x.1).sum::<f64>(),
            fall(&mut m),
            ratio(&s)
        );
    }
    let (a, b): (Vec<f64>, Vec<f64>) = series(&wave)
        .iter()
        .zip(series(&live))
        .map(|(x, y)| (x.1, y.1))
        .unzip();
    let ((ma, sa), (mb, sb)) = (mean_sd(&a), mean_sd(&b));
    let cov = a
        .iter()
        .zip(&b)
        .map(|(x, y)| (x - ma) * (y - mb))
        .sum::<f64>()
        / n(a.len());
    let _ = writeln!(
        out,
        "correlation of the days {:+.2} | a grid on average: wave lots {:.0}, rows kept out by a live lot {:.0}, lots cut by a live fill {:.0}, live lots filled while a wave lot stood {:.0}",
        cov / (sa * sb),
        n(lots) / grids,
        n(kept) / grids,
        n(cut) / grids,
        n(lost) / grids
    );
}

/// Every lot of step (g), cell by cell: what the hand check and a verifier read.
fn dump(i: &Input<'_>, sets: &Sets<'_>) -> String {
    let mut out = String::from(
        "cell\tcoin\ts\tside\tbefore\tusd\tstop\tlimit\tfill\tcolour\tat\thow\tentry\texit\tret\tmoney\tprinted\tentry_before\tmoney_before\tmoney_cut\tmoney_50\tmoney_100\tmoney_print\n",
    );
    for k in 0..3 {
        for (o, (exit, _)) in OUTS.iter().enumerate() {
            let (v, _) = bound(&sets.all, false, |r| cell(i, r, MAIN, k, *exit, None));
            for (row, x) in v {
                let Some(way) = row.at[MAIN].as_ref() else {
                    continue;
                };
                let Some(t) = way.book[1].get(k).and_then(Option::as_ref) else {
                    continue;
                };
                let _ = write!(
                    out,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}",
                    name(k, o),
                    row.coin,
                    row.s,
                    if row.buy() { "buy" } else { "sell" },
                    row.r,
                    t.usd,
                    t.entry * (1.0 + row.w * t.risk / 100.0),
                    t.limit,
                    way.fill,
                    way.colour.unwrap_or(0),
                    x.at,
                    x.how,
                    x.entry,
                    x.exit,
                    x.ret,
                    x.money(),
                    u8::from(x.printed),
                    t.entry
                );
                for legs in [TOO_GOOD, CUT, LATE_50, LATE_100, PRINT] {
                    let _ = write!(
                        out,
                        "\t{}",
                        column(i, row, k, *exit, legs).map_or(f64::NAN, |y| y.money())
                    );
                }
                out.push('\n');
            }
        }
    }
    out
}

pub fn all(i: &Input<'_>) -> Result<String> {
    let wave = |fine: bool| i.rows.iter().filter(move |r| !r.quiet && r.fine == fine);
    let sets = Sets {
        stairs: wave(true)
            .filter(|r| r.thin && priced(i, r, MAIN) && priced(i, r, 0))
            .collect(),
        all: wave(true).filter(|r| priced(i, r, MAIN)).collect(),
    };
    let own = wave(true).filter(|r| r.thin).count();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# H-549 step 2, open half only (page {})\nfine step: rows of rule 1 {} (with every book {}); rule 1's own lots {own} (with every book {}, {:.1} of 100: {})",
        i.a.ps.as_deref().unwrap_or("?"),
        wave(true).count(),
        sets.all.len(),
        sets.stairs.len(),
        100.0 * n(sets.stairs.len()) / n(own),
        if 100 * sets.stairs.len() >= 90 * own {
            "a choice may be made"
        } else {
            "under 90 of 100: no choice"
        }
    );
    let _ = writeln!(
        out,
        "book hours fetched into memory {} | lacking at the vendor {} | vendor MB {}",
        i.books.fetched.len(),
        i.books.lacking.len(),
        i.books.bytes / 1_000_000
    );
    out.push_str(i.notes);
    colour_times(&mut out, &sets);
    gate(&mut out, i, &sets);
    let enough = 100 * sets.stairs.len() >= 90 * own;
    stairs(&mut out, i, &sets, NAMED.0, NAMED.1);
    let mut table = String::new();
    let (k, o, any) = word(&mut table, i, &sets);
    if any && (k, o) != NAMED {
        stairs(&mut out, i, &sets, k, o);
    }
    if !enough {
        let _ = writeln!(
            table,
            "under 90 of 100 lots with a book: the choice above is void"
        );
    }
    out.push_str(&table);
    rows_beside(&mut out, i, &sets, k, o);
    columns(&mut out, i, &sets);
    quiet(&mut out, i, &sets, k, o);
    live_side(&mut out, i, &sets, k, o);
    let _ = writeln!(out, "\nstops of the page: {KS:?} pushes");
    std::fs::write(i.a.fade.out.join("lots.tsv"), dump(i, &sets))?;
    Ok(out)
}
