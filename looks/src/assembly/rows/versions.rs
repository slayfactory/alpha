//! H-621 (`kb/task/TK-1125/post-only.md`): the four versions of the stick strategy on one 500 $ deposit, what changed by lots against the
//! stored rule, and the lots now filled in the flight.
//! Owner: «меня интересует всегда просадка и риск ревард» · «либо не входили с лимитками там, где палка ещё летит».

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use super::super::read::{Cell, Range};
use super::super::Args;
use super::{dealt, losing_run, prepare, Row, Take, DRAWS, LIVE};
use crate::bgrid::quote::pictures;
use crate::bgrid::rows::band;
use crate::fastturn::money::stats;
use crate::riskset::lots::{Lot, DAY_MS, HOUR_MS};
use crate::riskset::money::Trade;

/// The deposit, $.
const DEPOSIT: f64 = 500.0;
const SIDES: [(i8, &str); 3] = [(0, "both"), (1, "long"), (-1, "short")];

pub(super) fn versions() -> [Row; 6] {
    let near = Row {
        name: "2 near limit",
        near: true,
        ..LIVE
    };
    let still = Row {
        name: "3 + still long",
        still: true,
        ..near
    };
    let set = Row {
        name: "4 + risk set, stop limit, take none",
        take: Take::Risk,
        part: 0.0,
        risk: true,
        size: true,
        stop: true,
        ..still
    };
    [
        Row {
            name: "1 base",
            ..LIVE
        },
        near,
        still,
        set,
        Row {
            name: "4 + take a third",
            part: 1.0 / 3.0,
            ..set
        },
        Row {
            name: "4 + take half",
            part: 0.5,
            ..set
        },
    ]
}

/// Version 4 with a third off, the base of the second orders' rows.
pub(super) fn third() -> Row {
    versions()[4]
}

/// The mean winning lot over the mean losing one, $.
pub(super) fn reward(v: &[&Trade<'_>]) -> f64 {
    let mean = |x: Vec<f64>| {
        x.iter().sum::<f64>() / f64_from_i64(i64::try_from(x.len()).unwrap_or(0).max(1))
    };
    let win = mean(v.iter().map(|t| t.pnl).filter(|&x| x > 0.0).collect());
    let loss = mean(v.iter().map(|t| -t.pnl).filter(|&x| x > 0.0).collect());
    win / loss
}

pub(super) fn daily(v: &[Trade<'_>], sign: f64, days: &mut BTreeMap<i64, f64>) {
    for t in v {
        let day = (t.l.t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
        *days.entry(day.div_euclid(3)).or_default() += sign * t.pnl / 4.0;
    }
}

/// What a lot and the prints say of its entry.
pub(super) struct Seen {
    /// the last print before the arrival was beyond the price: the print rule refused this send
    pub(super) flight: bool,
    /// the same at the send: the robot knows it before it sends
    at_send: bool,
    /// the furthest the price went against the lot within 1 s of the fill and over its life, % of the entry
    on_1s: f64,
    on_life: f64,
    /// ms from the last print at the extreme to the send
    calm_ms: i64,
    /// the move over the 100 ms before the send, %, towards the extreme
    speed: f64,
    /// $ printed in the 100 ms before the send
    usd: f64,
    /// how far the other side's best stood from our price in the last picture at the send, %, and the picture's age, ms
    other: Option<(f64, i64)>,
}

fn seen(l: &Lot, t: &[i64], p: &[f64], coins_usd: &[f64], pic: Option<&(f64, f64, i64)>) -> Seen {
    let sd = f64::from(l.sd);
    let half = 0.5 * l.step;
    let before = |at: i64| t.partition_point(|&x| x <= at);
    let beyond = |at: i64| {
        before(at)
            .checked_sub(1)
            .and_then(|k| p.get(k))
            .is_some_and(|&x| sd * (l.p_in - x) > half)
    };
    let worst = |upto: i64| {
        let (a, b) = (t.partition_point(|&x| x < l.t_in), before(upto));
        p.get(a..b.max(a))
            .unwrap_or(&[])
            .iter()
            .map(|&x| sd * (l.p_in - x) / l.p_in * 100.0)
            .fold(0.0, f64::max)
    };
    let sent = l.send();
    let at = before(sent);
    let calm_ms = (0..at)
        .rev()
        .find(|&k| p.get(k).is_some_and(|&x| sd * (l.extreme - x) > -half))
        .and_then(|k| t.get(k))
        .map_or(-1, |&x| sent - x);
    let now = at.checked_sub(1).and_then(|k| p.get(k));
    let was = before(sent - 100).checked_sub(1).and_then(|k| p.get(k));
    let speed = match (was, now) {
        (Some(&a), Some(&b)) => sd * (a - b) / a * 100.0,
        _ => 0.0,
    };
    Seen {
        flight: beyond(l.t_arrive),
        at_send: beyond(sent),
        on_1s: worst(l.t_in + 1_000),
        on_life: worst(l.t_out),
        calm_ms,
        speed,
        usd: coins_usd
            .get(before(sent - 100)..at)
            .map_or(0.0, |x| x.iter().sum()),
        other: pic.map(|&(bid, ask, age)| {
            let best = if l.sd > 0 { ask } else { bid };
            (sd * (best - l.p_in) / l.p_in * 100.0, age)
        }),
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// One lot of a cell with what the page says of it.
pub(super) struct One<'a> {
    pub(super) l: &'a Lot,
    pub(super) seen: Seen,
    stopped: bool,
    delay: i64,
    wait: i64,
    blow: f64,
}

pub(super) fn ones<'a>(a: &Args, cell: &'a Cell, books: &Path, last: i64) -> Result<Vec<One<'a>>> {
    let c = &cell.study.cases;
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let mut asks: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for l in &c.lots {
        asks.entry(l.coin.clone()).or_default().push(l.send());
    }
    let pics = pictures(books, &asks)?;
    let mut out = Vec::with_capacity(c.lots.len());
    for (coin, mut list) in by {
        // in time order: the tape keeps only the last days it has read
        list.sort_by_key(|&i| c.lots.get(i).map_or(0, |l| l.t_in));
        let mut tape = CoinTape::with_last_day(&a.tape, coin, last);
        for i in list {
            let (l, m, r) = (
                c.lots.get(i).context("lot")?,
                c.meta.get(i).context("meta")?,
                cell.reads.get(i).context("read")?,
            );
            let from = l.send() - 60_000;
            let (s, usd, _) =
                tape.slice_usd_bm(from, l.t_out.max(l.t_in + 1_000) + 1, from - 1_000);
            let p: Vec<f64> = s.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
            out.push(One {
                l,
                seen: seen(l, &s.t, &p, &usd, pics.get(&(l.coin.clone(), l.send()))),
                stopped: r.stopped,
                delay: m.delay,
                wait: m.wait,
                blow: m.blow_pct,
            });
        }
    }
    Ok(out)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The lots of the flight beside the rest.
fn group(out: &mut String, head: &str, v: &[&One<'_>]) {
    let n = count(v.len()).max(1.0);
    let share = |f: &dyn Fn(&One<'_>) -> bool| 100.0 * count(v.iter().filter(|x| f(x)).count()) / n;
    let mid = |f: &dyn Fn(&One<'_>) -> f64| median(v.iter().map(|x| f(x)).collect());
    let usd: f64 = v.iter().map(|x| x.l.size * x.l.net).sum::<f64>() / 4.0 + 0.0;
    let _ = writeln!(
        out,
        "{head}\t{:.2}\t{usd:.2}\t{:.1}\t{:.1}\t{:.3}\t{:.3}\t{:.0}\t{:.2}\t{:.0}\t{:.3}\t{:.1}\t{:.0}\t{:.1}\t{:.1}\t{:.1}",
        count(v.len()) / 4.0,
        share(&|x| x.l.net > 0.0),
        share(&|x| x.stopped),
        mid(&|x| x.seen.on_1s),
        mid(&|x| x.seen.on_life),
        mid(&|x| f64_from_i64(x.seen.calm_ms)),
        mid(&|x| x.blow),
        mid(&|x| f64_from_i64(x.delay)),
        mid(&|x| x.seen.speed),
        share(&|x| x.seen.at_send),
        mid(&|x| f64_from_i64(x.wait)),
        share(&|x| x.wait <= 4),
        share(&|x| x.wait <= 8),
        share(&|x| x.wait <= 100),
    );
}

type Id<'a> = (u32, &'a str, i8, i64);

fn ids(cell: &Cell) -> HashMap<Id<'_>, &Lot> {
    let c = &cell.study.cases;
    c.lots
        .iter()
        .zip(&c.meta)
        .map(|(l, m)| ((l.grid, l.coin.as_str(), l.sd, m.t_blow), l))
        .collect()
}

/// New, moved, gone and unchanged lots against the stored rule, a grid.
fn changed(out: &mut String, head: &str, new: &Cell, old: &Cell) {
    let (n, o) = (ids(new), ids(old));
    let mut by: BTreeMap<&str, (usize, f64, f64)> = BTreeMap::new();
    for (k, l) in &n {
        let usd = l.size * l.net;
        let (class, was) = match o.get(k) {
            None => ("new", 0.0),
            Some(x) if x.t_in == l.t_in && (x.p_in - l.p_in).abs() < 0.5 * l.step => {
                ("same", x.size * x.net)
            }
            Some(x) => ("moved", x.size * x.net),
        };
        let e = by.entry(class).or_default();
        (e.0, e.1, e.2) = (e.0 + 1, e.1 + was, e.2 + usd);
    }
    for (k, x) in &o {
        if !n.contains_key(k) {
            let e = by.entry("gone").or_default();
            (e.0, e.1) = (e.0 + 1, e.1 + x.size * x.net);
        }
    }
    for (class, (lots, was, now)) in by {
        let _ = writeln!(
            out,
            "{head}\t{class}\t{:.2}\t{:.2}\t{:.2}",
            count(lots) / 4.0,
            was / 4.0 + 0.0,
            now / 4.0 + 0.0
        );
    }
}

pub fn write(a: &Args, ranges: &[Range], stored: &[Range]) -> Result<()> {
    let mut rows = String::from(
        "rule\trange\tflight\trow\tside\tusd\tfall\tfall_pct\trisk_reward\twon\ttrades\tworst\tlosing_run\n",
    );
    // the lots a row takes whose limit at the stop rests because the book stood past it, a grid
    let mut moved = String::from("rule\trange\tflight\trow\tbook_worse\n");
    let mut months = String::from("rule\trange\tflight\trow\tmonth\tusd\n");
    let mut bands = String::from("rule\trange\tflight\trow\tless_base\tlow\thigh\n");
    for (rule, r) in stored
        .iter()
        .map(|r| ("stored", r))
        .chain(ranges.iter().map(|r| ("new", r)))
    {
        for &flight in &a.flights {
            let mut preps = Vec::new();
            for row in versions() {
                let cell = r
                    .cell(flight, row.near, false)
                    .with_context(|| format!("{}: no cell at {flight} ms", r.name))?;
                preps.push((row, cell, prepare(cell, &row, false)));
            }
            let mut base: Vec<Trade<'_>> = Vec::new();
            for (row, cell, prep) in &preps {
                let v = dealt(prep, 1.0);
                for (sd, side) in SIDES {
                    let part: Vec<Trade<'_>> = v
                        .iter()
                        .filter(|t| sd == 0 || t.l.sd == sd)
                        .cloned()
                        .collect();
                    let s = stats(&cell.study.cases, &part);
                    let _ = writeln!(
                        rows,
                        "{rule}\t{}\t{flight}\t{}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{}",
                        r.name,
                        row.name,
                        s.usd,
                        s.fall,
                        100.0 * s.fall / DEPOSIT,
                        reward(&part.iter().collect::<Vec<_>>()),
                        s.won,
                        s.trades,
                        s.worst,
                        losing_run(&part)
                    );
                    if sd == 0 {
                        for (m, usd) in &s.months {
                            let _ = writeln!(
                                months,
                                "{rule}\t{}\t{flight}\t{}\t{}\t{usd:.2}",
                                r.name,
                                row.name,
                                m % 100
                            );
                        }
                    }
                }
                if row.stop {
                    let worse: HashSet<_> = cell
                        .study
                        .cases
                        .lots
                        .iter()
                        .zip(&cell.reads)
                        .filter(|(_, x)| x.book_worse)
                        .map(|(l, _)| (l.grid, l.coin.as_str(), l.sd, l.t_in))
                        .collect();
                    let n = v
                        .iter()
                        .filter(|t| {
                            worse.contains(&(t.l.grid, t.l.coin.as_str(), t.l.sd, t.l.t_in))
                        })
                        .count();
                    let _ = writeln!(
                        moved,
                        "{rule}\t{}\t{flight}\t{}\t{:.2}",
                        r.name,
                        row.name,
                        f64_from_i64(i64::try_from(n).unwrap_or(0)) / 4.0
                    );
                }
                if base.is_empty() {
                    base = v;
                    continue;
                }
                let mut days = BTreeMap::new();
                daily(&v, 1.0, &mut days);
                daily(&base, -1.0, &mut days);
                let days: Vec<f64> = days.into_values().collect();
                let (lo, hi) = band(&days, DRAWS);
                let _ = writeln!(
                    bands,
                    "{rule}\t{}\t{flight}\t{}\t{:.2}\t{lo:.2}\t{hi:.2}",
                    r.name,
                    row.name,
                    days.iter().sum::<f64>()
                );
            }
        }
    }
    for (name, text) in [
        ("versions.tsv", &rows),
        ("months.tsv", &months),
        ("bands.tsv", &bands),
        ("moved.tsv", &moved),
    ] {
        std::fs::write(a.out.join(name), text).with_context(|| name)?;
        print!("== {name}\n{text}");
    }
    flying(a, ranges)?;
    if stored.is_empty() {
        return Ok(());
    }
    let mut diff = String::from("range\tflight\tcell\tclass\tlots\tstored_usd\tnew_usd\n");
    let mut groups = String::from(
        "range\tflight\tcell\tgroup\tlots\tusd\twon\tstopped\ton_1s_pct\ton_life_pct\tcalm_ms\tblow_pct\tdelay_ms\tspeed100_pct\tbeyond_at_send\twait_ms\twait_le4\twait_le8\twait_le100\n",
    );
    for (r, old) in ranges.iter().zip(stored) {
        let last = r.name.rsplit('_').next().context("range name")?;
        let last: chrono::NaiveDate = last.parse().with_context(|| last.to_owned())?;
        let last = last
            .signed_duration_since(chrono::NaiveDate::default())
            .num_days()
            + 1;
        for &flight in &a.flights {
            for (near, which) in [(false, "live"), (true, "near")] {
                let new = r.cell(flight, near, false).context("new cell")?;
                let was = old.cell(flight, near, false).context("stored cell")?;
                let head = format!("{}\t{flight}\t{which}", r.name);
                changed(&mut diff, &head, new, was);
                for (label, cell, books) in [
                    ("new rule", new, r.work.join("store")),
                    ("stored rule", was, old.work.join("store")),
                ] {
                    let all = ones(a, cell, &books, last)?;
                    let pick = |f: bool| {
                        all.iter()
                            .filter(|x| x.seen.flight == f)
                            .collect::<Vec<_>>()
                    };
                    group(
                        &mut groups,
                        &format!("{head}\t{label}: print beyond at arrival"),
                        &pick(true),
                    );
                    group(
                        &mut groups,
                        &format!("{head}\t{label}: the rest"),
                        &pick(false),
                    );
                }
            }
        }
    }
    for (name, text) in [("diff.tsv", &diff), ("flight.tsv", &groups)] {
        std::fs::write(a.out.join(name), text).with_context(|| name)?;
        print!("== {name}\n{text}");
    }
    Ok(())
}

/// The marks of a lot the robot knows when it sends.
type Mark = (&'static str, fn(&One<'_>) -> Option<f64>);
const MARKS: [Mark; 9] = [
    ("speed_100ms_pct", |x| Some(x.seen.speed)),
    ("usd_100ms", |x| Some(x.seen.usd)),
    ("ms_since_extreme", |x| Some(f64_from_i64(x.seen.calm_ms))),
    ("bounce_ms", |x| Some(f64_from_i64(x.delay))),
    ("blow_pct", |x| Some(x.blow)),
    ("other_best_pct", |x| x.seen.other.map(|o| o.0)),
    ("picture_age_ms", |x| {
        x.seen.other.map(|o| f64_from_i64(o.1))
    }),
    ("book_behind_usd", |x| x.l.behind),
    ("print_beyond_at_send", |x| {
        Some(if x.seen.at_send { 1.0 } else { 0.0 })
    }),
];

/// The share of the pairs (one of `a`, one of `b`) where `a`'s is the larger, a tie for half: 0.5 = the mark tells nothing.
fn auc(a: &[f64], b: &[f64]) -> f64 {
    let mut b = b.to_vec();
    b.sort_by(f64::total_cmp);
    let below: f64 = a
        .iter()
        .map(|&x| {
            let (lo, hi) = (
                b.partition_point(|&y| y < x),
                b.partition_point(|&y| y <= x),
            );
            0.5 * (count(lo) + count(hi))
        })
        .sum();
    below / (count(a.len()) * count(b.len()))
}

/// `marks.tsv`: version 4 (a third taken), the lots filled in the flight beside the rest: their money, and each mark's median and how
/// well it tells them apart.
pub(super) fn flying(a: &Args, ranges: &[Range]) -> Result<()> {
    let row = versions()[4];
    let mut money = String::from("range\tflight\tgroup\tlots\tusd\tfall\trisk_reward\twon\n");
    let mut marks = String::from("range\tflight\tmark\tflying_median\trest_median\tauc\n");
    for r in ranges {
        let last = r.name.rsplit('_').next().context("range name")?;
        let last: chrono::NaiveDate = last.parse().with_context(|| last.to_owned())?;
        let last = last
            .signed_duration_since(chrono::NaiveDate::default())
            .num_days()
            + 1;
        for &flight in &a.flights {
            let cell = r.cell(flight, row.near, false).context("cell")?;
            let all = ones(a, cell, &r.work.join("store"), last)?;
            let by: HashMap<(u32, &str, i8, i64), &One<'_>> = all
                .iter()
                .map(|x| ((x.l.grid, x.l.coin.as_str(), x.l.sd, x.l.t_in), x))
                .collect();
            let prep = prepare(cell, &row, false);
            let v = dealt(&prep, 1.0);
            let of = |t: &Trade<'_>| {
                by.get(&(t.l.grid, t.l.coin.as_str(), t.l.sd, t.l.t_in))
                    .copied()
            };
            let mut picked: [Vec<&One<'_>>; 2] = Default::default();
            for (at, (group, want)) in [("flying", true), ("rest", false)].into_iter().enumerate() {
                let part: Vec<Trade<'_>> = v
                    .iter()
                    .filter(|t| of(t).is_some_and(|x| x.seen.flight == want))
                    .cloned()
                    .collect();
                if let Some(p) = picked.get_mut(at) {
                    *p = part.iter().filter_map(of).collect();
                }
                let s = stats(&cell.study.cases, &part);
                let _ = writeln!(
                    money,
                    "{}\t{flight}\t{group}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.1}",
                    r.name,
                    s.trades,
                    s.usd,
                    s.fall,
                    reward(&part.iter().collect::<Vec<_>>()),
                    s.won
                );
            }
            let [fly, rest] = picked;
            for (name, mark) in MARKS {
                let x: Vec<f64> = fly.iter().filter_map(|&o| mark(o)).collect();
                let y: Vec<f64> = rest.iter().filter_map(|&o| mark(o)).collect();
                let _ = writeln!(
                    marks,
                    "{}\t{flight}\t{name}\t{:.4}\t{:.4}\t{:.3}",
                    r.name,
                    median(x.clone()),
                    median(y.clone()),
                    auc(&x, &y)
                );
            }
        }
    }
    for (name, text) in [("flying-money.tsv", &money), ("marks.tsv", &marks)] {
        std::fs::write(a.out.join(name), text).with_context(|| name)?;
        print!("== {name}\n{text}");
    }
    Ok(())
}
