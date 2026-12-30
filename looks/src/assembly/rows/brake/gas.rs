//! H-640 (`kb/task/TK-1125/double-gas.md`): a larger order while the deposit stands near its top, the brake below it; each row
//! beside the plain larger order of the same bad case. Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» ·
//! «что угодно кроме можешь юзать как взлом системы но не просадку».

pub(in crate::assembly) mod deal;

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::Arc;

use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Context, Result};
use sitecount::brake::{Form, Mark, LAUNCH};
use sitecount::count::{count, Lot as Book};

use self::deal::{deal, Dealt, Item, Rule, STEP};
use super::super::super::read::Range;
use super::super::super::site::counter_lots;
use super::super::super::{Args, Span, SLOW_CELL};
use super::super::sticks::{sieved, Clock};
use super::super::versions::third;
use super::super::{prepare, Prep, Row, CAP};
use super::tail::lived;
use super::{on_threads, rng, BLOCK, DEPOSIT, DRAWS};
use crate::fastturn::load;
use crate::fastturn::money::month;
use crate::riskset::lots::HOUR_MS;
use crate::riskset::money::GRIDS;

/// The brake with its steps moved: half from 3 %, a quarter from 5 %.
const MOVED: Form = Form {
    half: Mark {
        on: 0.03,
        off: 0.015,
    },
    quarter: Some(Mark {
        on: 0.05,
        off: 0.025,
    }),
};
/// The plain orders a row's twin is looked for among, in steps of `STEP`: 0.5 to 2 times version 4's (1 000 $ out at most).
const LOW: usize = 50;
const HIGH: usize = 200;
/// Redraws of the days of a paired reading and of the bad case inside one (a grid).
const OUTER: usize = 1_000;
const INNER: usize = 100;
const RANDOM: usize = 200;
/// One stick: a coin and side, fills at most this far apart, ms.
const STICK_MS: i64 = 60_000;
const NAMED: &str = "k1.5 u2";
const NAMED_CEIL: &str = "S<=250";
/// The maker and the taker fee of a stopped lot, shares.
const FEES: f64 = 0.00049;
const SMALL_FALL: f64 = 8.5;
const SMALL_BAD: f64 = 9.0;
const REWARD: f64 = 1.8;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Ruler,
    /// one of the nine
    Cell,
    Plain,
    Moved,
    /// item 7: a ceiling on the order, or the size by stop + slip
    Ceil,
}

struct Line {
    name: String,
    kind: Kind,
    rule: Rule<'static>,
}

fn rule(form: Form, k: f64, under: f64) -> Rule<'static> {
    Rule {
        form,
        k,
        under,
        compound: false,
        chosen: None,
        cap_stick: f64::INFINITY,
        cap_own: f64::INFINITY,
        by_slip: false,
    }
}

/// Item 7's rows, on SET: the ruler first.
fn ceilings() -> Vec<Line> {
    let ruler = rule(LAUNCH, 1.0, f64::INFINITY);
    let line = |name: String, rule| Line {
        name,
        kind: Kind::Ceil,
        rule,
    };
    let mut out = vec![Line {
        name: "ruler".to_string(),
        kind: Kind::Ruler,
        rule: ruler,
    }];
    for c in [250.0, 300.0, 400.0] {
        out.push(line(
            format!("S<={c}"),
            Rule {
                cap_stick: c,
                ..ruler
            },
        ));
    }
    for c in [250.0, 300.0, 400.0] {
        out.push(line(
            format!("all<={c}"),
            Rule {
                cap_stick: c,
                cap_own: c,
                ..ruler
            },
        ));
    }
    out.push(line(
        "slip".to_string(),
        Rule {
            by_slip: true,
            ..ruler
        },
    ));
    for k in [1.25, 1.5] {
        out.push(line(
            format!("S<=250 k{k} u2"),
            Rule {
                cap_stick: 250.0,
                ..rule(LAUNCH, k, 0.02)
            },
        ));
    }
    out
}

fn lines() -> Vec<Line> {
    let line = |name: String, kind, r| Line {
        name,
        kind,
        rule: r,
    };
    let mut out = vec![line(
        "ruler".to_string(),
        Kind::Ruler,
        rule(LAUNCH, 1.0, f64::INFINITY),
    )];
    for k in [1.25, 1.5, 2.0] {
        for u in [1.0, 2.0, 3.0] {
            out.push(line(
                format!("k{k} u{u}"),
                Kind::Cell,
                rule(LAUNCH, k, u / 100.0),
            ));
        }
    }
    for k in [1.25, 1.5, 2.0] {
        out.push(line(
            format!("plain k{k}"),
            Kind::Plain,
            rule(LAUNCH, k, f64::INFINITY),
        ));
    }
    out.push(line(
        "moved plain k1".to_string(),
        Kind::Moved,
        rule(MOVED, 1.0, f64::INFINITY),
    ));
    for k in [1.5, 2.0] {
        out.push(line(
            format!("moved plain k{k}"),
            Kind::Moved,
            rule(MOVED, k, f64::INFINITY),
        ));
        out.push(line(
            format!("moved k{k} u2"),
            Kind::Moved,
            rule(MOVED, k, 0.02),
        ));
    }
    out
}

/// The lots of one range under one version: version 4's and, in SET, the sticks'.
struct Side {
    prep: Vec<Prep>,
    books: Arc<Books>,
    /// of each lot the engine left by the stop, the loss above its stop and the two fees, a share of the price
    slips: Vec<f64>,
}

type Books = HashMap<(u32, String, i8, i64), Book>;

fn side(
    a: &Args,
    span: &Span,
    range: &Range,
    (flight, id): (i64, u32),
    quotes: &std::path::Path,
    sticks: bool,
) -> Result<Side> {
    let cell = range
        .cells
        .iter()
        .find(|c| c.id == id && c.flight == flight)
        .with_context(|| format!("{}: no cell {id} at {flight} ms", range.name))?;
    let row = Row {
        still: !sticks && third().still,
        ..third()
    };
    let mut prep = Vec::new();
    for mut p in prepare(cell, &row, false) {
        if sticks {
            if !sieved(cell, p.at)? {
                continue;
            }
            p.stick = true;
        }
        prep.push(p);
    }
    let (coins, orders) = counter_lots(a, span, cell, &row, quotes, id)?;
    let books = orders
        .into_iter()
        .filter(|o| o.body.is_some())
        .map(|o| {
            let coin = usize::try_from(o.coin)
                .ok()
                .and_then(|i| coins.get(i))
                .cloned()
                .unwrap_or_default();
            ((o.grid, coin, o.sd, o.t_in), o)
        })
        .collect::<Books>();
    let slips = prep
        .iter()
        .filter(|p| cell.study.cases.meta.get(p.at).is_some_and(|m| m.how == 4))
        .map(|p| (-p.lot.net - p.lot.stop_share() - FEES).max(0.0))
        .collect();
    Ok(Side {
        prep,
        books: Arc::new(books),
        slips,
    })
}

/// One grid's lots in the order of the fills, and each one's day of the range.
struct Grid<'a> {
    lots: Vec<Item<'a>>,
    day: Vec<usize>,
    /// the lots of each 3-day block
    blocks: Vec<Vec<usize>>,
    /// the lots of the 3 days that start on each day, the range's end wrapping: (lot, day of the block)
    from: Vec<Vec<(usize, usize)>>,
}

struct Table<'a> {
    range: String,
    book: &'static str,
    grids: Vec<Grid<'a>>,
    days: usize,
    threads: usize,
    /// lots with no book picture: sold at the stored price at any size
    blind: usize,
}

fn table<'a>(
    a: &Args,
    span: &Span,
    name: &str,
    book: &'static str,
    sides: &[&'a Side],
    // the size by stop + slip: the mean slip and the number that keeps the mean order
    (slip, keep): (f64, f64),
    // a coin, side and fill time whose stick is left out of the book
    without: Option<&(String, i8, i64)>,
) -> Result<Table<'a>> {
    let first = load::day_of(span.from);
    let days = usize::try_from(load::day_of(span.to) - first + 1)?;
    let mut blind = 0;
    let mut ids: HashMap<(&str, i8), u32> = HashMap::new();
    let mut grids = Vec::new();
    for g in GRIDS {
        let mut at: Vec<(&Prep, &Side)> = sides
            .iter()
            .flat_map(|&s| {
                s.prep
                    .iter()
                    .filter(|p| p.lot.grid == g)
                    .map(move |p| (p, s))
            })
            .collect();
        // stable: at one time and coin version 4's lot before the stick's
        at.sort_by(|x, y| (x.0.lot.t_in, &x.0.lot.coin).cmp(&(y.0.lot.t_in, &y.0.lot.coin)));
        let mut lots = Vec::with_capacity(at.len());
        let mut day = Vec::with_capacity(at.len());
        let mut blocks = vec![Vec::new(); days.div_ceil(3).max(1)];
        let mut by_day = vec![Vec::new(); days];
        for (p, s) in at {
            let l = &p.lot;
            if without.is_some_and(|(coin, sd, t)| {
                *coin == l.coin && *sd == l.sd && (l.t_in - t).abs() <= STICK_MS
            }) {
                continue;
            }
            let found = s
                .books
                .get(&(l.grid, l.coin.clone(), l.sd, l.t_in))
                .cloned();
            blind += usize::from(
                found
                    .as_ref()
                    .and_then(|b| b.body.as_ref())
                    .is_none_or(|b| b.exit.is_none()),
            );
            let key = if sides.len() > 1 {
                let n = u32::try_from(ids.len())? + 1;
                *ids.entry((l.coin.as_str(), l.sd)).or_insert(n)
            } else {
                0
            };
            let d = usize::try_from((l.send() + 4 * HOUR_MS).div_euclid(DAY_MS) - first)
                .unwrap_or(0)
                .min(days - 1);
            let k = lots.len();
            if let Some(v) = blocks.get_mut(d / 3) {
                v.push(k);
            }
            if let Some(v) = by_day.get_mut(d) {
                v.push(k);
            }
            day.push(d);
            let mut item = Item::new(p, found, key, p.stick);
            let stop = l.stop_share() + FEES;
            item.slip = keep * stop / (stop + slip);
            lots.push(item);
        }
        let from = (0..days)
            .map(|s| {
                (0..3)
                    .flat_map(|k| {
                        by_day
                            .get((s + k) % days)
                            .into_iter()
                            .flatten()
                            .map(move |&i| (i, k))
                    })
                    .collect()
            })
            .collect();
        grids.push(Grid {
            lots,
            day,
            blocks,
            from,
        });
    }
    Ok(Table {
        range: name.to_owned(),
        book,
        grids,
        days,
        threads: a.threads,
        blind,
    })
}

fn days_ms(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(0) * DAY_MS
}

/// The lots of one redraw: each block of `seq` moved to its place.
fn redrawn<'a>(g: &'a Grid<'_>, seq: &'a [usize]) -> impl Iterator<Item = (usize, i64)> + 'a {
    let span = usize::try_from(BLOCK).unwrap_or(3);
    seq.iter().enumerate().flat_map(move |(place, &b)| {
        let moved = days_ms(place * span) - days_ms(b * span);
        g.blocks
            .get(b)
            .into_iter()
            .flatten()
            .map(move |&k| (k, moved))
    })
}

fn path(g: &Grid<'_>) -> impl Iterator<Item = (usize, i64)> {
    (0..g.lots.len()).map(|k| (k, 0))
}

fn ninety_fifth(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() * 95 / 100).copied().unwrap_or(f64::NAN)
}

/// The falls ($, all, long, short, the mean of the grids) of `n` redraws of the range's blocks.
fn falls(t: &Table<'_>, rules: &[Rule<'_>], n: usize) -> Result<Vec<[f64; 3]>> {
    let blocks = t.days.div_ceil(3).max(1);
    on_threads(t.threads, n, |d| {
        let mut r = rng(d);
        let seq: Vec<usize> = (0..blocks).map(|_| r.below(blocks)).collect();
        let mut falls = [0.0; 3];
        for (g, rule) in t.grids.iter().zip(rules) {
            let dealt = deal(&g.lots, redrawn(g, &seq), rule, false);
            for (f, s) in falls.iter_mut().zip(&dealt.sides) {
                *f += s.fall / count(t.grids.len());
            }
        }
        falls
    })
}

/// The bad case of each side of such falls, % of the deposit: what one redraw in twenty exceeds.
fn worst_of(draws: &[[f64; 3]]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for (i, o) in out.iter_mut().enumerate() {
        let v = draws.iter().filter_map(|d| d.get(i).copied()).collect();
        *o = 100.0 * ninety_fifth(v) / DEPOSIT;
    }
    out
}

fn bad(t: &Table<'_>, rules: &[Rule<'_>]) -> Result<[f64; 3]> {
    Ok(worst_of(&falls(t, rules, DRAWS)?))
}

/// The days of a draw as blocks from `starts`, each block `picks` names moved to its place.
fn seq<'a>(
    g: &'a Grid<'_>,
    starts: &'a [usize],
    picks: impl Iterator<Item = usize> + 'a,
) -> impl Iterator<Item = (usize, i64)> + 'a {
    picks.enumerate().flat_map(move |(place, p)| {
        starts
            .get(p)
            .and_then(|&s| g.from.get(s))
            .into_iter()
            .flatten()
            .map(move |&(i, k)| {
                let was = g.day.get(i).copied().unwrap_or(0);
                (i, days_ms(place * 3 + k) - days_ms(was))
            })
    })
}

/// $ (the mean of the grids) and the bad case ($) of one draw of the days.
fn of_draw(t: &Table<'_>, rule: &Rule<'_>, starts: &[usize], seed: usize) -> (f64, f64) {
    let n = starts.len();
    let mut usd = 0.0;
    let mut falls = Vec::with_capacity(INNER * t.grids.len());
    for (i, g) in t.grids.iter().enumerate() {
        usd += deal(&g.lots, seq(g, starts, 0..n), rule, false)
            .sides
            .first()
            .map_or(0.0, |s| s.usd)
            / count(t.grids.len());
        let mut r = rng(seed * 8 + i + 3_000_000);
        for _ in 0..INNER {
            let picks: Vec<usize> = (0..n).map(|_| r.below(n)).collect();
            let dealt = deal(&g.lots, seq(g, starts, picks.into_iter()), rule, false);
            falls.push(dealt.sides.first().map_or(0.0, |s| s.fall));
        }
    }
    (usd, ninety_fifth(falls))
}

/// The share of the paired draws of the days in which `row` makes more $ per $ of bad case than `twin`, %.
fn paired(t: &Table<'_>, row: &Rule<'_>, twin: &Rule<'_>) -> Result<f64> {
    let n = t.days.div_ceil(3).max(1);
    let above = on_threads(t.threads, OUTER, |d| {
        let mut r = rng(d + 2_000_000);
        let starts: Vec<usize> = (0..n).map(|_| r.below(t.days)).collect();
        let per = |rule: &Rule<'_>| {
            let (usd, fall) = of_draw(t, rule, &starts, d);
            usd / fall.max(1e-9)
        };
        per(row) > per(twin)
    })?;
    Ok(100.0 * count(above.iter().filter(|&&x| x).count()) / count(OUTER))
}

/// One row on the range as it is.
struct Counted {
    dealt: Vec<Dealt>,
    /// all, long, short
    usd: [f64; 3],
    fall: [f64; 3],
    of_top: [f64; 3],
}

fn counted(t: &Table<'_>, rules: &[Rule<'_>]) -> Counted {
    let dealt: Vec<Dealt> = t
        .grids
        .iter()
        .zip(rules)
        .map(|(g, r)| deal(&g.lots, path(g), r, true))
        .collect();
    let mean = |of: fn(&deal::Path) -> f64| {
        let mut out = [0.0; 3];
        for d in &dealt {
            for (o, s) in out.iter_mut().zip(&d.sides) {
                *o += of(s) / count(dealt.len());
            }
        }
        out
    };
    Counted {
        usd: mean(|p| p.usd),
        fall: mean(|p| 100.0 * p.fall / DEPOSIT),
        of_top: mean(|p| 100.0 * p.of_top),
        dealt,
    }
}

struct Lots {
    reward: f64,
    won: f64,
    worst: f64,
    run: u32,
    lots: f64,
    order: f64,
    max_order: f64,
    out: f64,
    /// of the lots sent larger: the mean multiple asked and the mean filled
    asked: f64,
    filled: f64,
    large: f64,
    without_ten: f64,
    without_coin: f64,
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / count(x.len().max(1))
}

/// The measures of the lots a side took (`sd` 0 = both).
fn lots_of(t: &Table<'_>, c: &Counted, sd: i8) -> Lots {
    let (mut wins, mut losses, mut orders, mut asked, mut filled) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut worst, mut run, mut max_order, mut out_most, mut ten) =
        (0.0_f64, 0, 0.0_f64, 0.0_f64, 0.0);
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for (g, d) in t.grids.iter().zip(&c.dealt) {
        out_most = out_most.max(d.most_out);
        let mut ends = Vec::new();
        // (coin, side) -> (the last fill, the $) of the stick open in time
        let mut open: HashMap<(&str, i8), (i64, f64)> = HashMap::new();
        let mut sticks = Vec::new();
        for k in &d.took {
            let Some(item) = g.lots.get(k.at) else {
                continue;
            };
            let l = &item.prep.lot;
            if sd != 0 && l.sd != sd {
                continue;
            }
            if k.pnl > 0.0 {
                wins.push(k.pnl);
            } else {
                losses.push(-k.pnl);
            }
            worst = worst.min(k.pnl);
            max_order = max_order.max(k.size);
            orders.push(k.size);
            if k.g > 1.0 {
                asked.push(k.g);
                // over version 4's order at the same deposit
                filled.push(k.size / (item.base * k.grown));
            }
            ends.push((k.out, k.pnl));
            *coins.entry(l.coin.as_str()).or_default() += k.pnl / count(t.grids.len());
            let s = open.entry((l.coin.as_str(), l.sd)).or_insert((l.t_in, 0.0));
            if l.t_in - s.0 > STICK_MS {
                sticks.push(s.1);
                s.1 = 0.0;
            }
            s.0 = l.t_in;
            s.1 += k.pnl;
        }
        sticks.extend(open.values().map(|s| s.1));
        sticks.sort_by(|a, b| b.total_cmp(a));
        ten += sticks.iter().take(10).sum::<f64>() / count(t.grids.len());
        ends.sort_by_key(|x| x.0);
        let mut now = 0;
        for (_, pnl) in ends {
            now = if pnl > 0.0 { 0 } else { now + 1 };
            run = run.max(now);
        }
    }
    let usd = c
        .usd
        .get(match sd {
            0 => 0,
            1 => 1,
            _ => 2,
        })
        .copied()
        .unwrap_or(0.0);
    let best = coins.values().copied().fold(0.0, f64::max);
    let taken = wins.len() + losses.len();
    Lots {
        reward: mean(&wins) / mean(&losses),
        won: 100.0 * count(wins.len()) / count(taken.max(1)),
        worst,
        run,
        lots: count(taken) / count(t.grids.len()),
        order: mean(&orders),
        max_order,
        out: out_most,
        asked: if asked.is_empty() { 1.0 } else { mean(&asked) },
        filled: if filled.is_empty() {
            1.0
        } else {
            mean(&filled)
        },
        large: count(asked.len()) / count(t.grids.len()),
        without_ten: usd - ten,
        without_coin: usd - best,
    }
}

fn months(out: &mut String, t: &Table<'_>, name: &str, c: &Counted) {
    let mut by: BTreeMap<u32, f64> = BTreeMap::new();
    for (g, d) in t.grids.iter().zip(&c.dealt) {
        for k in &d.took {
            if let Some(item) = g.lots.get(k.at) {
                *by.entry(month(item.t_in) % 100).or_default() += k.pnl / count(t.grids.len());
            }
        }
    }
    for (m, usd) in by {
        let _ = writeln!(out, "{}\t{}\t{name}\t{m}\t{usd:.2}", t.range, t.book);
    }
}

/// One plain order: its multiple, bad case % and $.
#[derive(Clone, Copy)]
struct Plain {
    k: f64,
    bad: f64,
    usd: f64,
}

/// Every plain order's bad case and $: with the brake neither rises with the multiple all the way.
fn curve(t: &Table<'_>) -> Result<Vec<Plain>> {
    (LOW..=HIGH)
        .map(|n| {
            let r = [rule(LAUNCH, count(n) * STEP, f64::INFINITY); 4];
            Ok(Plain {
                k: count(n) * STEP,
                bad: bad(t, &r)?.first().copied().unwrap_or(f64::NAN),
                usd: counted(t, &r).usd.first().copied().unwrap_or(0.0),
            })
        })
        .collect()
}

/// The twin of a row: the plain order that earns most at a bad case no larger than `target` %; none that low, the one of the
/// smallest bad case.
fn twin(curve: &[Plain], target: f64) -> Result<Plain> {
    curve
        .iter()
        .filter(|p| p.bad <= target + 0.005)
        .max_by(|a, b| a.usd.total_cmp(&b.usd))
        .or_else(|| curve.iter().min_by(|a, b| a.bad.total_cmp(&b.bad)))
        .copied()
        .context("no plain order")
}

/// The cell's number of enlarged lots enlarged at random moments instead: the share of the draws the cell beats in $ per $ of
/// the largest fall, the draws' middle $ and fall %.
fn random(t: &Table<'_>, r: &Rule<'static>, c: &Counted) -> Result<(f64, f64, f64)> {
    let pools: Vec<(Vec<usize>, usize)> = t
        .grids
        .iter()
        .zip(&c.dealt)
        .map(|(g, d)| {
            let mut braked = vec![false; g.lots.len()];
            let mut large = 0;
            for k in &d.took {
                if let Some(x) = braked.get_mut(k.at) {
                    *x = k.g < 1.0;
                }
                large += usize::from(k.g > 1.0);
            }
            let pool = braked
                .iter()
                .enumerate()
                .filter(|x| !x.1)
                .map(|x| x.0)
                .collect();
            (pool, large)
        })
        .collect();
    let per = |usd: f64, fall: f64| usd / fall.max(1e-9);
    let draws = on_threads(t.threads, RANDOM, |d| {
        let mut rn = rng(d + 1_000_000);
        let chosen: Vec<Vec<bool>> = t
            .grids
            .iter()
            .zip(&pools)
            .map(|(g, (pool, large))| {
                let mut order = pool.clone();
                let mut out = vec![false; g.lots.len()];
                for i in 0..(*large).min(order.len()) {
                    let j = i + rn.below(order.len() - i);
                    order.swap(i, j);
                    if let Some(x) = order.get(i).and_then(|&x| out.get_mut(x)) {
                        *x = true;
                    }
                }
                out
            })
            .collect();
        let rules: Vec<Rule<'_>> = chosen
            .iter()
            .map(|c| Rule {
                chosen: Some(c),
                ..*r
            })
            .collect();
        let x = counted(t, &rules);
        (
            x.usd.first().copied().unwrap_or(0.0),
            x.fall.first().copied().unwrap_or(0.0),
        )
    })?;
    let mine = per(
        c.usd.first().copied().unwrap_or(0.0),
        c.fall.first().copied().unwrap_or(0.0),
    );
    let under = draws.iter().filter(|d| per(d.0, d.1) < mine).count();
    let middle = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    Ok((
        100.0 * count(under) / count(draws.len().max(1)),
        middle(draws.iter().map(|d| d.0).collect()),
        middle(draws.iter().map(|d| d.1).collect()),
    ))
}

/// What the choice reads of one row on one range.
#[derive(Clone)]
struct Read {
    range: usize,
    book: &'static str,
    name: String,
    kind: Kind,
    usd: f64,
    fall: f64,
    bad: f64,
    reward: f64,
    twin_usd: f64,
}

impl Read {
    fn above(&self) -> f64 {
        100.0 * (self.usd / self.twin_usd - 1.0)
    }

    fn small(&self) -> bool {
        self.fall <= SMALL_FALL && self.bad <= SMALL_BAD && self.reward >= REWARD
    }
}

struct Out {
    rows: String,
    twins: String,
    random: String,
    months: String,
    compound: String,
    plain: String,
    worst: String,
}

/// The five worst lots a row took (of all four grids, one line a coin, side and fill).
fn worst(out: &mut String, t: &Table<'_>, name: &str, c: &Counted) {
    let mut seen: BTreeMap<(&str, i8, i64), (f64, f64)> = BTreeMap::new();
    for (g, d) in t.grids.iter().zip(&c.dealt) {
        for k in &d.took {
            if let Some(item) = g.lots.get(k.at) {
                let l = &item.prep.lot;
                let e = seen
                    .entry((l.coin.as_str(), l.sd, l.t_in))
                    .or_insert((0.0, 0.0));
                if k.pnl < e.0 {
                    *e = (k.pnl, k.size);
                }
            }
        }
    }
    let mut v: Vec<_> = seen.into_iter().collect();
    v.sort_by(|a, b| a.1 .0.total_cmp(&b.1 .0));
    for (at, ((coin, sd, t_in), (pnl, size))) in v.into_iter().take(5).enumerate() {
        let _ = writeln!(
            out,
            "{}\t{}\t{name}\t{}\t{coin}\t{sd}\t{t_in}\t{pnl:.2}\t{size:.1}",
            t.range,
            t.book,
            at + 1
        );
    }
}

fn read_table(
    t: &Table<'_>,
    set: &[Line],
    range: usize,
    out: &mut Out,
    reads: &mut Vec<Read>,
) -> Result<()> {
    let plains = curve(t)?;
    for p in &plains {
        let _ = writeln!(
            out.plain,
            "{}\t{}\t{:.2}\t{:.2}\t{:.2}",
            t.range, t.book, p.k, p.bad, p.usd
        );
    }
    for line in set {
        let r = [line.rule; 4];
        let c = counted(t, &r);
        let worst = bad(t, &r)?;
        self::worst(&mut out.worst, t, &line.name, &c);
        for (i, (sd, side)) in [(0, "all"), (1, "long"), (-1, "short")]
            .into_iter()
            .enumerate()
        {
            let l = lots_of(t, &c, sd);
            let at = |v: &[f64; 3]| v.get(i).copied().unwrap_or(f64::NAN);
            let _ = writeln!(
                out.rows,
                "{}\t{}\t{}\t{side}\t{:.2}\t{:.3}\t{:.2}\t{:.2}\t{:.1}\t{:.2}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.3}\t{:.3}\t{:.1}\t{:.2}\t{:.2}",
                t.range, t.book, line.name, at(&c.fall), l.reward, at(&c.usd), at(&worst), l.won, l.worst, l.run, l.lots,
                l.order, l.max_order, l.out, l.asked, l.filled, l.large, l.without_ten, l.without_coin,
            );
        }
        months(&mut out.months, t, &line.name, &c);
        let grown = counted(
            t,
            &[Rule {
                compound: true,
                ..line.rule
            }; 4],
        );
        let g = lots_of(t, &grown, 0);
        let _ = writeln!(
            out.compound,
            "{}\t{}\t{}\t{:.2}\t{:.3}\t{:.2}\t{:.1}\t{:.1}\t{:.1}",
            t.range,
            t.book,
            line.name,
            grown.of_top.first().copied().unwrap_or(0.0),
            g.reward,
            grown.usd.first().copied().unwrap_or(0.0),
            g.order,
            g.max_order,
            g.out
        );
        let all = |v: &[f64; 3]| v.first().copied().unwrap_or(f64::NAN);
        let mut read = Read {
            range,
            book: t.book,
            name: line.name.clone(),
            kind: line.kind,
            usd: all(&c.usd),
            fall: all(&c.fall),
            bad: all(&worst),
            reward: lots_of(t, &c, 0).reward,
            twin_usd: f64::NAN,
        };
        if matches!(line.kind, Kind::Cell | Kind::Moved | Kind::Ceil) {
            let Plain {
                k, bad: twin_bad, ..
            } = twin(&plains, all(&worst))?;
            let plain = rule(LAUNCH, k, f64::INFINITY);
            let p = counted(t, &[plain; 4]);
            let pl = lots_of(t, &p, 0);
            read.twin_usd = all(&p.usd);
            // the paired draws are long: only where the row earns more than its twin, and for the named cell
            let share = if read.usd > read.twin_usd || line.name == NAMED || line.name == NAMED_CEIL
            {
                paired(t, &line.rule, &plain)?
            } else {
                f64::NAN
            };
            let _ = writeln!(
                out.twins,
                "{}\t{}\t{}\t{:.2}\t{k:.2}\t{twin_bad:.2}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{share:.1}",
                t.range, t.book, line.name, read.bad, pl.filled, all(&p.fall), pl.reward, read.twin_usd, read.usd,
                read.above(),
            );
            if line.rule.under.is_finite() {
                let (beats, usd, fall) = random(t, &line.rule, &c)?;
                let l = lots_of(t, &c, 0);
                let _ = writeln!(
                    out.random,
                    "{}\t{}\t{}\t{:.1}\t{:.1}\t{:.2}\t{:.2}\t{usd:.2}\t{fall:.2}\t{beats:.1}",
                    t.range,
                    t.book,
                    line.name,
                    l.large,
                    100.0 * l.large / l.lots,
                    read.usd,
                    read.fall,
                );
            }
        }
        reads.push(read);
        println!("gas\t{}\t{}\t{}\tdone", t.range, t.book, line.name);
    }
    Ok(())
}

/// The cell chosen on each range and read on the other, the named one, and how many of the nine beat their twin on both.
fn choice(reads: &[Read], names: &[String]) -> String {
    let mut out =
        String::from("book\twhat\tchosen_on\tcell\tsmall\tabove_twin_fj_pct\tabove_twin_od_pct\n");
    for book in ["v4", "SET"] {
        let of = |range: usize, name: &str| {
            reads
                .iter()
                .find(|r| r.range == range && r.book == book && r.name == name)
        };
        let ceil = !reads.iter().any(|r| r.kind == Kind::Cell);
        let kind = if ceil { Kind::Ceil } else { Kind::Cell };
        let named = if ceil { NAMED_CEIL } else { NAMED };
        let cells: Vec<&Read> = reads
            .iter()
            .filter(|r| r.book == book && r.kind == kind)
            .collect();
        if cells.is_empty() {
            continue;
        }
        for (range, on) in names.iter().enumerate() {
            let here = cells.iter().filter(|r| r.range == range);
            let small: Vec<&&Read> = here.clone().filter(|r| r.small()).collect();
            let pool = if small.is_empty() {
                here.collect()
            } else {
                small
            };
            if let Some(best) = pool.iter().max_by(|a, b| a.above().total_cmp(&b.above())) {
                let get = |k: usize| of(k, &best.name).map_or(f64::NAN, Read::above);
                let _ = writeln!(
                    out,
                    "{book}\tchosen\t{on}\t{}\t{}\t{:.2}\t{:.2}",
                    best.name,
                    u8::from(best.small()),
                    get(0),
                    get(1)
                );
            }
        }
        let get = |k: usize| of(k, named).map_or(f64::NAN, Read::above);
        let _ = writeln!(
            out,
            "{book}\tnamed\t-\t{named}\t-\t{:.2}\t{:.2}",
            get(0),
            get(1)
        );
        let both = cells
            .iter()
            .filter(|r| r.range == 0 && r.above() > 0.0)
            .filter(|r| of(1, &r.name).is_some_and(|x| x.above() > 0.0))
            .count();
        let n = cells.len() / 2;
        let _ = writeln!(out, "{book}\tbeat_both\t-\t{both} of {n}\t-\t-\t-");
    }
    out
}

/// The bad case of all over the flights: their redraws pooled, [`DRAWS`] in all.
fn lived_bad(tables: &[Table<'_>], rules: &[Rule<'_>]) -> Result<f64> {
    let each = DRAWS.div_ceil(tables.len().max(1));
    let mut all = Vec::with_capacity(DRAWS);
    for t in tables {
        all.extend(falls(t, rules, each)?);
    }
    Ok(worst_of(&all).first().copied().unwrap_or(f64::NAN))
}

/// A row as lived: ($, fall %, risk-reward), the mean of the flights.
fn lived_row(tables: &[Table<'_>], r: &Rule<'_>) -> (f64, f64, f64) {
    let mut out = (0.0, 0.0, 0.0);
    for t in tables {
        let c = counted(t, &[*r; 4]);
        let n = count(tables.len());
        out.0 += c.usd.first().copied().unwrap_or(0.0) / n;
        out.1 += c.fall.first().copied().unwrap_or(0.0) / n;
        out.2 += lots_of(t, &c, 0).reward / n;
    }
    out
}

/// Version 4 as lived (nothing later than 8 ms): every row and its plain twin, over the flights of `tail::lived`.
fn life(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    slow_spans: &[Span],
    slow: &[Range],
    clock: Clock,
) -> Result<()> {
    let mut out = String::from(
        "range\tway_ms\trow\tfall_pct\trr\tusd\tbad_pct\ttwin_k\ttwin_bad_pct\ttwin_usd\tabove_pct\n",
    );
    for (i, (span, range)) in spans.iter().zip(ranges).enumerate() {
        let (span8, range8) = (
            slow_spans.get(i).context("an 8 ms range")?,
            slow.get(i).context("an 8 ms range")?,
        );
        let quotes = |at: usize| a.quotes.get(at).context("a quotes file");
        let four = side(a, span, range, (4, clock.v4), quotes(i)?, false)?;
        let eight = side(a, span8, range8, (8, SLOW_CELL), quotes(2 + i)?, false)?;
        let mut books = (*four.books).clone();
        books.extend(eight.books.iter().map(|(k, v)| (k.clone(), v.clone())));
        let books = Arc::new(books);
        for middle in [1.5, 3.0] {
            let sides: Vec<Side> = lived(range, range8, middle)?
                .into_iter()
                .map(|prep| Side {
                    prep,
                    books: Arc::clone(&books),
                    slips: Vec::new(),
                })
                .collect();
            let tables = sides
                .iter()
                .map(|s| table(a, span, &range.name, "v4", &[s], (0.0, 1.0), None))
                .collect::<Result<Vec<_>>>()?;
            let plains = (LOW..=HIGH)
                .map(|n| {
                    let r = rule(LAUNCH, count(n) * STEP, f64::INFINITY);
                    Ok(Plain {
                        k: count(n) * STEP,
                        bad: lived_bad(&tables, &[r; 4])?,
                        usd: lived_row(&tables, &r).0,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            for line in lines() {
                let (usd, fall, rr) = lived_row(&tables, &line.rule);
                let worst = lived_bad(&tables, &[line.rule; 4])?;
                let _ = write!(
                    out,
                    "{}\t{middle}\t{}\t{fall:.2}\t{rr:.3}\t{usd:.2}\t{worst:.2}",
                    range.name, line.name
                );
                if matches!(line.kind, Kind::Cell | Kind::Moved) {
                    let Plain {
                        k,
                        bad: twin_bad,
                        usd: plain,
                    } = twin(&plains, worst)?;
                    let _ = write!(
                        out,
                        "\t{k:.2}\t{twin_bad:.2}\t{plain:.2}\t{:.2}",
                        100.0 * (usd / plain - 1.0)
                    );
                }
                out.push('\n');
                println!("life\t{}\t{middle}\t{}\tdone", range.name, line.name);
            }
        }
    }
    let path = a.out.join("gas-life.tsv");
    std::fs::write(&path, out).with_context(|| path.display().to_string())
}

pub(in crate::assembly) fn run(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    second: &[Span],
    sticks: &[Range],
    slow_spans: &[Span],
    slow: &[Range],
) -> Result<()> {
    let clock = a
        .stick_cells
        .first()
        .map(|w| Clock::parse(w))
        .context("--stick-cells")??;
    if !slow.is_empty() {
        ensure!(
            ranges.len() == 2 && slow.len() == 2 && a.quotes.len() == 4,
            "--brake-gas as lived: two ranges, their 8 ms, quotes of 4 then of 8 ms"
        );
        return life(a, spans, ranges, slow_spans, slow, clock);
    }
    ensure!(!a.gas_ceil || clock.s != 0, "--gas-ceil is read on SET");
    let with_set = clock.s != 0;
    ensure!(
        ranges.len() == 2 && a.quotes.len() == if with_set { 4 } else { 2 },
        "--brake-gas: two ranges, a quotes file a range and cell"
    );
    let mut out = Out {
        rows: String::from(
            "range\tbook\trow\tside\tfall_pct\trr\tusd\tbad_pct\twon\tworst\tlosing_run\tlots\torder\tmax_order\tmost_out\tasked_k\tfilled_k\tlarge_lots\tusd_without_ten_sticks\tusd_without_best_coin\n",
        ),
        twins: String::from(
            "range\tbook\trow\tbad_pct\ttwin_k\ttwin_bad_pct\ttwin_filled_k\ttwin_fall_pct\ttwin_rr\ttwin_usd\tusd\tabove_pct\tpaired_pct\n",
        ),
        random: String::from(
            "range\tbook\trow\tlarge_lots\tlarge_pct\tusd\tfall_pct\trandom_usd\trandom_fall_pct\tbeats_random_pct\n",
        ),
        months: String::from("range\tbook\trow\tmonth\tusd\n"),
        compound: String::from(
            "range\tbook\trow\tfall_of_top_pct\trr\tusd\torder\tmax_order\tmost_out\n",
        ),
        plain: String::from("range\tbook\tk\tbad_pct\tusd\n"),
        worst: String::from("range\tbook\trow\trank\tcoin\tsd\tt_in_ms\tusd\tsize\n"),
    };
    let mut reads = Vec::new();
    let mut by_slip = (0.0, 1.0);
    for (i, (span, range)) in spans.iter().zip(ranges).enumerate() {
        let quotes = |at: usize| a.quotes.get(at).context("a quotes file");
        let v4 = side(a, span, range, (clock.flight, clock.v4), quotes(i)?, false)?;
        let s = if with_set {
            let (span2, range2) = (
                second.get(i).context("a second range")?,
                sticks.get(i).context("a second range")?,
            );
            Some(side(
                a,
                span2,
                range2,
                (clock.flight, clock.s),
                quotes(2 + i)?,
                true,
            )?)
        } else {
            None
        };
        let mut books: Vec<(&'static str, Vec<&Side>)> = Vec::new();
        if !a.gas_ceil {
            books.push(("v4", vec![&v4]));
        }
        if let Some(s) = &s {
            books.push(("SET", vec![&v4, s]));
            // the size by stop + slip: both numbers from the first range's lots of SET, carried to the second
            if i == 0 {
                let slips: Vec<f64> = v4.slips.iter().chain(&s.slips).copied().collect();
                let slip = mean(&slips);
                let (mut was, mut new) = (0.0, 0.0);
                for p in v4.prep.iter().chain(&s.prep) {
                    let stop = p.lot.stop_share() + FEES;
                    was += p.size.min(CAP);
                    new += p.size.min(CAP) * stop / (stop + slip);
                }
                by_slip = (slip, was / new);
                println!(
                    "slip\t{:.4} % over {} stopped lots\tmean order kept by x {:.4}",
                    100.0 * slip,
                    slips.len(),
                    by_slip.1
                );
            }
        }
        let set = if a.gas_ceil { ceilings() } else { lines() };
        for (book, sides) in books {
            let t = table(a, span, &range.name, book, &sides, by_slip, None)?;
            let ruler = counted(&t, &[rule(LAUNCH, 1.0, f64::INFINITY); 4]);
            println!(
                "gate\t{}\t{book}\t{:.2} $\t{} lots without a book picture",
                t.range,
                ruler.usd.first().copied().unwrap_or(0.0),
                t.blind
            );
            read_table(&t, &set, i, &mut out, &mut reads)?;
            if a.gas_ceil && i == 0 {
                // the ruler's worst lot's stick out of the book
                let mut lost: Vec<(f64, (String, i8, i64))> = Vec::new();
                for (g, d) in t.grids.iter().zip(&ruler.dealt) {
                    for k in &d.took {
                        if let Some(item) = g.lots.get(k.at) {
                            let l = &item.prep.lot;
                            lost.push((k.pnl, (l.coin.clone(), l.sd, l.t_in)));
                        }
                    }
                }
                let worst = lost
                    .into_iter()
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .context("a lot")?;
                println!(
                    "without\t{}\t{}\t{}\t{:.2} $",
                    worst.1 .0, worst.1 .1, worst.1 .2, worst.0
                );
                let t = table(
                    a,
                    span,
                    &range.name,
                    "SET-x",
                    &sides,
                    by_slip,
                    Some(&worst.1),
                )?;
                read_table(&t, &set, i, &mut out, &mut reads)?;
            }
        }
    }
    let names: Vec<String> = ranges.iter().map(|r| r.name.clone()).collect();
    for (name, body) in [
        ("gas-rows.tsv", &out.rows),
        ("gas-plain.tsv", &out.plain),
        ("gas-worst.tsv", &out.worst),
        ("gas-twins.tsv", &out.twins),
        ("gas-random.tsv", &out.random),
        ("gas-months.tsv", &out.months),
        ("gas-compound.tsv", &out.compound),
        ("gas-choice.tsv", &choice(&reads, &names)),
    ] {
        let path = a.out.join(name);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    Ok(())
}
