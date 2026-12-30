//! TK-1125 H-645 (`kb/task/TK-1125/lost-sticks.md`): where C's lots lose, by the engine's own exit reason. Reads the lots of
//! `alpha-rows --lots` and the engine's files of the same cells; no stop is inferred from a lot's $.
//!
//! `lost-sticks LOTS.tsv NAME=DIR...`: `NAME` a range of the lots, `DIR` its stored runs (`v/sn/p*`, `v/in/p*`).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use anyhow::{ensure, Context, Result};

/// The 4 ms cells: version 4's and the sticks'.
const CELL_V4: u32 = 8504;
const CELL_STICK: u32 = 8704;
const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// A sale at most this far after the engine's trigger is the rested limit's: 4 ms flight + 100 ms of wait + 1.
const RESTED_MS: i64 = 105;
const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;
const KINDS: [&str; 6] = [
    "take",
    "stop-at-once",
    "stop-rested",
    "stop-market",
    "colour",
    "other",
];
const GROUPS: [&str; 7] = [
    "v4-list",
    "v4-still",
    "sticks-list",
    "sticks-still",
    "v4",
    "sticks",
    "all",
];
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];
/// What the robot knows at the send, table 3.
const FEATURES: [&str; 8] = [
    "blow %",
    "stop %",
    "largest 1 s move %",
    "first 5 % print to bounce, ms",
    "hour, GMT+4",
    "still coin, % of lots",
    "long, % of lots",
    "minutes since the coin's last stick",
];

/// (cell, grid, coin, side, fill or order ms)
type Key = (u32, u32, String, i8, i64);

fn key(cell: &str, grid: &str, coin: &str, sd: &str, t: &str) -> Result<Key> {
    Ok((
        cell.parse()?,
        grid.parse()?,
        coin.to_owned(),
        sd.parse()?,
        t.parse()?,
    ))
}

/// Each line of a table with a header: the asked columns, in the asked order.
fn each(path: &Path, cols: &[&str], mut f: impl FnMut(&[&str]) -> Result<()>) -> Result<()> {
    let file = File::open(path).with_context(|| path.display().to_string())?;
    let mut lines = BufReader::new(file).lines();
    let head = lines.next().context("an empty file")??;
    let names: Vec<&str> = head.split('\t').collect();
    let places = cols
        .iter()
        .map(|c| {
            names
                .iter()
                .position(|n| n == c)
                .with_context(|| format!("{}: no column {c}", path.display()))
        })
        .collect::<Result<Vec<_>>>()?;
    for line in lines {
        let line = line?;
        let all: Vec<&str> = line.split('\t').collect();
        let got = places
            .iter()
            .map(|&i| all.get(i).copied().context("a short line"))
            .collect::<Result<Vec<_>>>()?;
        f(&got).with_context(|| format!("{}: {line}", path.display()))?;
    }
    Ok(())
}

/// The engine's word on a lot.
#[derive(Clone, Copy)]
struct Fill {
    how: u8,
    t_out: i64,
    gap: Option<i64>,
}

#[derive(Default)]
struct Engine {
    fills: HashMap<Key, Fill>,
    /// the stop's distance, % of the entry
    stop: HashMap<Key, f64>,
    /// by the order's ms: blow %, largest 1 s move %, ms from the first 5 % print to the bounce
    orders: HashMap<Key, (f64, f64, i64)>,
}

fn read_engine(dir: &Path) -> Result<Engine> {
    let mut e = Engine::default();
    for grid in GRIDS {
        let mut gaps: HashMap<(u32, String, String, String, String), i64> = HashMap::new();
        each(
            &dir.join(format!("v/in/p{grid}/macd-shape.tsv")),
            &["cell", "job", "coin", "pos", "lot", "mx_stop_gap_ms"],
            |x| {
                let [cell, job, coin, pos, lot, gap] = x else {
                    return Ok(());
                };
                if let Ok(gap) = gap.parse() {
                    let k = (
                        cell.parse()?,
                        (*job).to_owned(),
                        (*coin).to_owned(),
                        (*pos).to_owned(),
                        (*lot).to_owned(),
                    );
                    gaps.insert(k, gap);
                }
                Ok(())
            },
        )?;
        let run = dir.join(format!("v/sn/p{grid}"));
        each(
            &run.join("fills.tsv"),
            &[
                "cell", "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "t_out_ms", "how",
            ],
            |x| {
                let [cell, phase, job, coin, pos, lot, sd, t_in, t_out, how] = x else {
                    return Ok(());
                };
                let c: u32 = cell.parse()?;
                if c != CELL_V4 && c != CELL_STICK {
                    return Ok(());
                }
                let gap = gaps
                    .get(&(
                        c,
                        (*job).to_owned(),
                        (*coin).to_owned(),
                        (*pos).to_owned(),
                        (*lot).to_owned(),
                    ))
                    .copied();
                let fill = Fill {
                    how: how.parse()?,
                    t_out: t_out.parse()?,
                    gap,
                };
                e.fills.insert(key(cell, phase, coin, sd, t_in)?, fill);
                Ok(())
            },
        )?;
        each(
            &run.join("rr-lots.tsv"),
            &["cell", "phase", "coin", "sd", "t_in_ms", "r_pct"],
            |x| {
                let [cell, phase, coin, sd, t_in, r] = x else {
                    return Ok(());
                };
                e.stop.insert(key(cell, phase, coin, sd, t_in)?, r.parse()?);
                Ok(())
            },
        )?;
        each(
            &run.join("blow-orders.tsv"),
            &[
                "cell",
                "phase",
                "coin",
                "sd",
                "t_order_ms",
                "blow_pct",
                "max1s_pct",
                "t_blow_ms",
                "t_bounce_ms",
            ],
            |x| {
                let [cell, phase, coin, sd, t, blow, fast, t_blow, t_bounce] = x else {
                    return Ok(());
                };
                let c: u32 = cell.parse()?;
                if c != CELL_V4 && c != CELL_STICK {
                    return Ok(());
                }
                // an order that did not bounce has no time of it
                let ms = match (t_bounce.parse::<i64>(), t_blow.parse::<i64>()) {
                    (Ok(b), Ok(a)) => b - a,
                    _ => return Ok(()),
                };
                e.orders.insert(
                    key(cell, phase, coin, sd, t)?,
                    (blow.parse()?, fast.parse()?, ms),
                );
                Ok(())
            },
        )?;
    }
    Ok(e)
}

struct Lot {
    range: String,
    row: String,
    group: &'static str,
    sd: i8,
    size: f64,
    pnl: f64,
    kind: &'static str,
    /// the stop's distance, a share of the entry
    stop: Option<f64>,
    feats: [Option<f64>; 8],
}

impl Lot {
    fn r(&self) -> Option<f64> {
        self.stop.map(|s| self.pnl / (self.size * s))
    }

    fn in_group(&self, g: &str) -> bool {
        match g {
            "all" => true,
            "v4" => self.group.starts_with("v4"),
            "sticks" => self.group.starts_with("sticks"),
            x => self.group == x,
        }
    }
}

/// How the diagnosis of a run is counted: lots without the engine's word, without a stop's distance, without their order,
/// and the sales after the trigger by 10 ms.
#[derive(Default)]
struct Missed {
    lots: usize,
    no_fill: usize,
    no_stop: usize,
    no_order: usize,
    no_gap: usize,
    after: BTreeMap<i64, usize>,
}

fn kind(
    taken: bool,
    fill: &Fill,
    t: i64,
    net: f64,
    market: (i64, f64),
    missed: &mut Missed,
) -> &'static str {
    if taken {
        return "take";
    }
    match fill.how {
        4 => {
            if t == market.0 && (net - market.1).abs() < 1e-12 {
                return "stop-at-once";
            }
            let Some(gap) = fill.gap else {
                missed.no_gap += 1;
                return "other";
            };
            let after = t - (fill.t_out - gap);
            let bin = if (96..124).contains(&after) {
                after
            } else {
                (after.clamp(-10, 400) / 10) * 10
            };
            *missed.after.entry(bin).or_default() += 1;
            if after <= RESTED_MS {
                "stop-rested"
            } else {
                "stop-market"
            }
        }
        30 | 36 => "colour",
        _ => "other",
    }
}

fn number(x: i64) -> f64 {
    i32::try_from(x).map_or(f64::from(i32::MAX), f64::from)
}

fn read_lots(path: &Path, engines: &HashMap<String, Engine>) -> Result<(Vec<Lot>, Missed)> {
    let mut lots = Vec::new();
    let mut missed = Missed::default();
    each(
        path,
        &[
            "range",
            "row",
            "grid",
            "stream",
            "line",
            "coin",
            "sd",
            "send",
            "arrive",
            "fill",
            "size",
            "pnl",
            "taken",
            "t",
            "net",
            "t_market",
            "net_market",
            "since",
        ],
        |x| {
            let [range, row, grid, stream, line, coin, sd, send, arrive, fill, size, pnl, taken, t, net, tm, netm, since] =
                x
            else {
                return Ok(());
            };
            let e = engines
                .get(*range)
                .with_context(|| format!("no engine files of {range}"))?;
            let stick = *stream != "v4";
            let cell = if stick { CELL_STICK } else { CELL_V4 }.to_string();
            let group = match (*stream, *line) {
                ("v4", "0") => "v4-list",
                ("v4", _) => "v4-still",
                ("s", _) => "sticks-list",
                _ => "sticks-still",
            };
            missed.lots += 1;
            let at = key(&cell, grid, coin, sd, fill)?;
            let engine = e.fills.get(&at);
            let stop = e.stop.get(&at).map(|p| p / 100.0);
            let order = e.orders.get(&key(&cell, grid, coin, sd, arrive)?);
            missed.no_fill += usize::from(engine.is_none());
            missed.no_stop += usize::from(stop.is_none());
            missed.no_order += usize::from(order.is_none());
            let kind = engine.map_or(Ok::<_, anyhow::Error>("other"), |f| {
                Ok(kind(
                    *taken == "1",
                    f,
                    t.parse()?,
                    net.parse()?,
                    (tm.parse()?, netm.parse()?),
                    &mut missed,
                ))
            })?;
            let send: i64 = send.parse()?;
            let since: i64 = since.parse()?;
            let sd: i8 = sd.parse()?;
            let hour = (send + 4 * HOUR_MS).rem_euclid(DAY_MS) / HOUR_MS;
            let feats = [
                order.map(|o| o.0),
                stop.map(|s| s * 100.0),
                order.map(|o| o.1),
                order.map(|o| number(o.2)),
                Some(number(hour)),
                Some(if *line == "1" || *stream == "c" {
                    100.0
                } else {
                    0.0
                }),
                Some(if sd > 0 { 100.0 } else { 0.0 }),
                (since >= 0).then(|| number(since) / 60_000.0),
            ];
            lots.push(Lot {
                range: (*range).to_owned(),
                // the program names a row judged at the send `C [send]`
                row: row.split(' ').next().unwrap_or(row).to_owned(),
                group,
                sd,
                size: size.parse()?,
                pnl: pnl.parse()?,
                kind,
                stop,
                feats,
            });
            Ok(())
        },
    )?;
    Ok((lots, missed))
}

fn count(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::from(u32::MAX), f64::from)
}

fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = v.fold((0_usize, 0.0_f64), |(n, s), x| (n + 1, s + x));
    if n == 0 {
        0.0
    } else {
        sum / count(n)
    }
}

/// The value at `q` of the sorted list (0.5 the middle, 0.9 the tenth-worst of losses).
fn at(mut v: Vec<f64>, q: f64) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let last = v.len().checked_sub(1)?;
    let mut i = 0;
    while i < last && count(i + 1) <= q * count(last) + 0.5 {
        i += 1;
    }
    v.get(i).copied()
}

/// The mean winning lot over the mean losing one, in the unit `f` gives.
fn reward<'a>(v: &[&'a Lot], f: impl Fn(&'a Lot) -> Option<f64>) -> f64 {
    let all: Vec<f64> = v.iter().filter_map(|&l| f(l)).collect();
    let win = mean(all.iter().copied().filter(|&x| x > 0.0));
    let loss = mean(all.iter().filter(|&&x| x < 0.0).map(|x| -x));
    win / loss.max(1e-12)
}

fn losses<'a>(v: &[&'a Lot], f: impl Fn(&'a Lot) -> Option<f64>) -> Vec<f64> {
    v.iter()
        .filter_map(|&l| f(l))
        .filter(|&x| x < 0.0)
        .map(|x| -x)
        .collect()
}

fn opt(x: Option<f64>) -> String {
    x.map_or_else(|| "-".to_owned(), |x| format!("{x:.3}"))
}

fn of<'a>(lots: &'a [Lot], range: &str, row: &str, group: &str, sd: i8) -> Vec<&'a Lot> {
    lots.iter()
        .filter(|l| {
            l.range == range && l.row == row && l.in_group(group) && (sd == 0 || l.sd == sd)
        })
        .collect()
}

/// Table 1: a kind a line, of one group and side. Counts and $ are a grid.
fn kinds(out: &mut String, lots: &[Lot], range: &str, row: &str) {
    for group in GROUPS {
        for (side, sd) in SIDES {
            let set = of(lots, range, row, group, sd);
            if set.is_empty() {
                continue;
            }
            let lost: f64 = set.iter().map(|l| (-l.pnl).max(0.0)).sum();
            for kind in KINDS.iter().copied().chain(["ALL"]) {
                let mine: Vec<&Lot> = set
                    .iter()
                    .copied()
                    .filter(|l| kind == "ALL" || l.kind == kind)
                    .collect();
                if mine.is_empty() {
                    continue;
                }
                let without: Vec<&Lot> = set
                    .iter()
                    .copied()
                    .filter(|l| kind == "ALL" || l.kind != kind)
                    .collect();
                let won: f64 = mine.iter().map(|l| l.pnl.max(0.0)).sum();
                let down: f64 = mine.iter().map(|l| (-l.pnl).max(0.0)).sum();
                let wins = mine.iter().filter(|l| l.pnl > 0.0).count();
                let r = losses(&mine, |l| l.r());
                let usd = losses(&mine, |l| Some(l.pnl));
                let _ = writeln!(
                    out,
                    "t1\t{range}\t{row}\t{group}\t{side}\t{kind}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{}\t{}\t{}\t{:.1}\t{:.3}\t{:.3}",
                    count(mine.len()) / 4.0,
                    100.0 * count(wins) / count(mine.len()),
                    won / 4.0,
                    down / 4.0,
                    opt(at(r.clone(), 0.5)),
                    opt(at(r, 0.9)),
                    opt(at(usd.clone(), 0.5)),
                    opt(at(usd, 0.9)),
                    100.0 * down / lost.max(1e-12),
                    reward(&without, |l| Some(l.pnl)),
                    reward(&without, Lot::r),
                );
            }
        }
    }
}

/// One side of a comparison: the kind's share of the lots, its loss per losing lot and its losing lots.
struct Kind {
    share: f64,
    loss: f64,
    losing: f64,
}

fn part<'a>(set: &[&'a Lot], kind: &str, f: impl Fn(&'a Lot) -> Option<f64>) -> Kind {
    let mine: Vec<&Lot> = set.iter().copied().filter(|l| l.kind == kind).collect();
    let lost = losses(&mine, f);
    Kind {
        share: 100.0 * count(mine.len()) / count(set.len().max(1)),
        loss: mean(lost.iter().copied()),
        losing: count(lost.len()),
    }
}

/// Table 2: C's lots of `group` (the whole row, or its sticks) with one kind closed to version 4's loss per losing lot.
fn gap(out: &mut String, lots: &[Lot], range: &str, row: &str, base: &str, group: &str) {
    let mine = of(lots, range, row, group, 0);
    let ruler = of(lots, range, base, "all", 0);
    let c_all = of(lots, range, row, "all", 0);
    for (unit, f) in [
        ("usd", (|l| Some(l.pnl)) as fn(&Lot) -> Option<f64>),
        ("R", Lot::r as fn(&Lot) -> Option<f64>),
    ] {
        let was = reward(&c_all, f);
        let want = reward(&ruler, f);
        let wins: Vec<f64> = c_all
            .iter()
            .filter_map(|&l| f(l))
            .filter(|&x| x > 0.0)
            .collect();
        let lost = losses(&c_all, f);
        let (win, total) = (mean(wins.iter().copied()), lost.iter().sum::<f64>());
        for kind in KINDS {
            let c = part(&mine, kind, f);
            let v = part(&ruler, kind, f);
            // what C's losses of the kind would shrink by if each losing lot lost what version 4's does
            let saved = c.losing * (c.loss - v.loss);
            let closed = win / ((total - saved) / count(lost.len().max(1))).max(1e-12);
            // the $ of it: the $ columns' own `saved`; in R, C's $ lost on the kind scaled by the ratio of the two R losses
            let saved_usd = if unit == "usd" {
                saved
            } else {
                let lost_usd: f64 = losses(
                    &mine
                        .iter()
                        .copied()
                        .filter(|l| l.kind == kind)
                        .collect::<Vec<_>>(),
                    |l| Some(l.pnl),
                )
                .iter()
                .sum();
                lost_usd * (c.loss - v.loss) / c.loss.max(1e-12)
            };
            let _ = writeln!(
                out,
                "t2\t{range}\t{group}\t{unit}\t{kind}\t{:.1}\t{:.1}\t{:.3}\t{:.3}\t{was:.3}\t{want:.3}\t{closed:.3}\t{:.1}",
                c.share,
                v.share,
                c.loss,
                v.loss,
                saved_usd / 4.0,
            );
        }
    }
}

/// Table 3: the middle of what was known at the send, the kind's lots beside the group's other lots.
fn known(out: &mut String, lots: &[Lot], range: &str, row: &str) {
    for group in ["all", "sticks"] {
        let set = of(lots, range, row, group, 0);
        for kind in KINDS {
            let (mine, others): (Vec<&Lot>, Vec<&Lot>) =
                set.iter().copied().partition(|l| l.kind == kind);
            if mine.is_empty() {
                continue;
            }
            for (i, name) in FEATURES.iter().enumerate() {
                let value = |v: &[&Lot]| {
                    let got: Vec<f64> = v
                        .iter()
                        .filter_map(|l| l.feats.get(i).copied().flatten())
                        .collect();
                    // the two shares are means, the rest middles
                    if name.ends_with("% of lots") {
                        (!got.is_empty()).then(|| mean(got.iter().copied()))
                    } else {
                        at(got, 0.5)
                    }
                };
                let _ = writeln!(
                    out,
                    "t3\t{range}\t{group}\t{kind}\t{name}\t{}\t{}\t{:.1}",
                    opt(value(&mine)),
                    opt(value(&others)),
                    count(mine.len()) / 4.0,
                );
            }
        }
    }
}

fn main() -> Result<()> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (path, rest) = words
        .split_first()
        .context("lost-sticks LOTS.tsv NAME=DIR...")?;
    let mut engines = HashMap::new();
    for w in rest {
        let (name, dir) = w.split_once('=').context("NAME=DIR")?;
        engines.insert(name.to_owned(), read_engine(Path::new(dir))?);
    }
    let (lots, missed) = read_lots(Path::new(path), &engines)?;
    ensure!(!lots.is_empty(), "no lots");
    let mut out = String::new();
    let _ = writeln!(
        out,
        "diag\tlots {}\tno engine fill {}\tno stop distance {}\tno order {}\tstop without gap {}",
        missed.lots, missed.no_fill, missed.no_stop, missed.no_order, missed.no_gap
    );
    for (after, n) in &missed.after {
        let _ = writeln!(out, "diag\tsale after the trigger, from {after} ms\t{n}");
    }
    let mut ranges: Vec<&str> = lots.iter().map(|l| l.range.as_str()).collect();
    ranges.sort_unstable();
    ranges.dedup();
    for range in ranges {
        kinds(&mut out, &lots, range, "C");
        kinds(&mut out, &lots, range, "v4");
        gap(&mut out, &lots, range, "C", "v4", "all");
        gap(&mut out, &lots, range, "C", "v4", "sticks");
        known(&mut out, &lots, range, "C");
    }
    print!("{out}");
    Ok(())
}
