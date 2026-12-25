//! TK-1125 H-582, item 1 (`kb/task/TK-1125/bounce-flight.md`): how much sooner a smaller bounce sends the live order. Blind: times and counts only, no $ and no R.
//!
//! Owner: «как то придумать чтобы не втыкаться посередине палки если она еще летит».
//!
//! * The blows are the rows of the live cell in `blow-orders.tsv` of the four grids, one row per coin, side and blow print.
//! * The engine's own rules (`flight_fill`, `br=w`): the extreme is followed from the blow print; a print beyond it makes it new; a bounce print of Z is a print whose whole
//!   millisecond makes no new extreme and ends Z back. The extreme is that of the first print 2 % back (the live order's).
//! * `lead` = the first print 2 % back less the first print Z back of the same extreme. `hit` = the first print beyond that extreme after it (the engine's fill of a resting order).
//! * `early` = the first print Z back of the blow stood at another extreme than the 2 % one: a smaller bounce sends there first, and the price then goes beyond it.

pub mod lots;
#[cfg(test)]
mod tests;

use alpha::wickentry::tape::{CoinTape, ROOT};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The bounces, the last one is live's.
pub const BOUNCES: [f64; 4] = [0.005, 0.01, 0.015, 0.02];
pub const LIVE: usize = 3;
pub const FLIGHTS: [i64; 5] = [2, 4, 8, 12, 20];
/// A bounce and a hit are looked for this long after the blow print.
const SPAN_MS: i64 = 60_000;
/// The window of a blow (`bw`).
const WINDOW_MS: i64 = 1_000;
/// 18 December 2026, the last day read (epoch day).
const LAST_DAY: i64 = 20_805;
const DAY_MS: i64 = 86_400_000;
const LEFT_OUT: &str = "LYNUSDT";

#[derive(clap::Args)]
pub struct Args {
    /// `blow-orders.tsv` of every grid
    #[arg(long = "orders", num_args = 1.., required = true)]
    orders: Vec<PathBuf>,
    #[arg(long, default_value = "1504")]
    cell: String,
    /// `coin sym day usd step_e8`
    #[arg(long, default_value = "/data/tk1125/blow-elsewhere/days.tsv")]
    days: PathBuf,
    #[arg(long, default_value = ROOT)]
    tape: PathBuf,
    #[arg(long, default_value_t = 6)]
    threads: usize,
    #[arg(long)]
    out: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Blow {
    coin: String,
    sd: f64,
    t: i64,
    reference: f64,
    /// the engine's bounce print (`t_bounce_ms`), 0 = none, and whether the order was refused at least once
    engine_bounce: i64,
    rejected: bool,
}

/// The first print of one bounce size that stood at any extreme of the blow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct First {
    pub t: i64,
    /// the print beyond the extreme it stood at, if any
    pub broke: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Found {
    /// the first print of each size at any extreme
    pub first: [Option<First>; 4],
    /// the first print of each size at the extreme of the first 2 % print
    pub same: [Option<i64>; 4],
    /// the first print beyond that extreme after the 2 % print
    pub hit: Option<i64>,
}

fn beyond(extreme: f64, price: f64, sd: f64) -> bool {
    sd * (extreme - price) > 0.0
}

/// `br=w`: no print of the ms of `k`, from `k` on, makes a new extreme and the last is still `bounce` back.
fn whole_ms(t: &[i64], p: &[f64], k: usize, extreme: f64, sd: f64, bounce: f64) -> bool {
    let Some(&ms) = t.get(k) else {
        return false;
    };
    let mut last = None;
    for (_, &price) in t.iter().zip(p).skip(k).take_while(|x| *x.0 == ms) {
        if beyond(extreme, price, sd) {
            return false;
        }
        last = Some(price);
    }
    last.is_some_and(|x| sd * (x / extreme - 1.0) >= bounce)
}

/// Follow the extreme from the blow print `i` on; `extreme` is the furthest price of the blow up to it.
#[must_use]
pub fn follow(t: &[i64], p: &[f64], i: usize, extreme: f64, sd: f64) -> Found {
    let mut found = Found::default();
    let (mut extreme, mut at) = (extreme, [None::<i64>; 4]);
    let until = t.get(i).map_or(i64::MIN, |x| x.saturating_add(SPAN_MS));
    let mut live = false;
    for (k, (&tk, &price)) in t.iter().zip(p).enumerate().skip(i + 1) {
        if tk > until {
            break;
        }
        if beyond(extreme, price, sd) {
            if live {
                found.hit = Some(tk);
                break;
            }
            extreme = price;
            at = [None; 4];
            for first in found.first.iter_mut().flatten() {
                first.broke.get_or_insert(tk);
            }
            continue;
        }
        if live {
            continue;
        }
        for ((slot, first), &bounce) in at.iter_mut().zip(&mut found.first).zip(&BOUNCES) {
            if slot.is_none()
                && sd * (price / extreme - 1.0) >= bounce
                && whole_ms(t, p, k, extreme, sd, bounce)
            {
                *slot = Some(tk);
                first.get_or_insert(First { t: tk, broke: None });
            }
        }
        if at.get(LIVE).copied().flatten().is_some() {
            (live, found.same) = (true, at);
        }
    }
    found
}

/// The blow print and the furthest price of its window: the first print of `t_blow` that is 5 % from the reference.
fn anchor(t: &[i64], p: &[f64], t_blow: i64, reference: f64, sd: f64) -> Option<(usize, f64)> {
    let i = t
        .iter()
        .zip(p)
        .position(|(&tk, &x)| tk == t_blow && sd * (x / reference - 1.0) <= -0.05 + 1e-9)?;
    let from = t_blow - WINDOW_MS;
    let extreme = t
        .iter()
        .zip(p)
        .take(i + 1)
        .filter(|x| *x.0 >= from)
        .fold(reference, |m, (_, &x)| if beyond(m, x, sd) { x } else { m });
    Some((i, extreme))
}

fn column(head: &[&str], name: &str) -> Result<usize> {
    head.iter()
        .position(|x| *x == name)
        .with_context(|| format!("no column {name}"))
}

fn read_orders(path: &Path, cell: &str) -> Result<Vec<Blow>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let names = [
        "cell",
        "coin",
        "sd",
        "t_blow_ms",
        "ref_price",
        "t_bounce_ms",
        "rejected",
    ];
    let mut places = [0usize; 7];
    for (place, name) in places.iter_mut().zip(names) {
        *place = column(&head, name)?;
    }
    let mut out = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let get = |k: usize| {
            places
                .get(k)
                .and_then(|&c| fields.get(c))
                .copied()
                .context("short row")
        };
        if get(0)? != cell || get(1)? == LEFT_OUT {
            continue;
        }
        out.push(Blow {
            coin: get(1)?.to_string(),
            sd: get(2)?.parse()?,
            t: get(3)?.parse()?,
            reference: get(4)?.parse()?,
            engine_bounce: get(5)?.parse()?,
            rejected: get(6)? != "0",
        });
    }
    Ok(out)
}

/// (symbol, epoch day) -> the price step x 1e8
fn read_steps(path: &Path) -> Result<HashMap<(String, i64), f64>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let (sym, day, step) = (
        column(&head, "sym")?,
        column(&head, "day")?,
        column(&head, "step_e8")?,
    );
    let mut out = HashMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let get = |c: usize| fields.get(c).copied().context("short row");
        out.insert(
            (get(sym)?.to_string(), get(day)?.parse()?),
            get(step)?.parse()?,
        );
    }
    Ok(out)
}

/// What one blow gave.
#[derive(Clone, Debug, Default)]
pub struct One {
    pub found: Found,
    /// the step of the day before under 0.01 % of the price
    pub fine: bool,
    read: bool,
}

fn read_blow(tape: &mut CoinTape, blow: &Blow, step: Option<f64>) -> One {
    let slice = tape.slice(blow.t - WINDOW_MS, blow.t + 2 * SPAN_MS, blow.t);
    let p: Vec<f64> = slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
    let Some((i, extreme)) = anchor(&slice.t, &p, blow.t, blow.reference, blow.sd) else {
        return One::default();
    };
    One {
        found: follow(&slice.t, &p, i, extreme, blow.sd),
        fine: step.is_some_and(|s| s / 1e8 / extreme < 0.0001),
        read: true,
    }
}

fn read_all(args: &Args, blows: &[Blow], steps: &HashMap<(String, i64), f64>) -> Vec<One> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, x) in blows.iter().enumerate() {
        by.entry(&x.coin).or_default().push(i);
    }
    let coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let n = args.threads.max(1);
    let mut out = vec![One::default(); blows.len()];
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..n)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (name, list) in coins.iter().skip(w).step_by(n) {
                        let mut tape = CoinTape::with_last_day(&args.tape, name, LAST_DAY);
                        for &i in list {
                            if let Some(x) = blows.get(i) {
                                let key = (x.coin.clone(), x.t.div_euclid(DAY_MS) - 1);
                                got.push((i, read_blow(&mut tape, x, steps.get(&key).copied())));
                            }
                        }
                    }
                    got
                })
            })
            .collect();
        for job in jobs {
            for (i, one) in job.join().unwrap_or_default() {
                if let Some(slot) = out.get_mut(i) {
                    *slot = one;
                }
            }
        }
    });
    out
}

fn share(n: usize, all: usize) -> String {
    let f = |x: usize| f64_from_i64(i64::try_from(x).unwrap_or(i64::MAX));
    if all == 0 {
        "-".to_string()
    } else {
        format!("{:.1}", 100.0 * f(n) / f(all))
    }
}

/// p25 / median / p75 (the value at the rank rounded down).
#[must_use]
pub fn quartiles(mut v: Vec<i64>) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    v.sort_unstable();
    let at = |q: usize| v.get((v.len() - 1) * q / 4).copied().unwrap_or(0);
    format!("{} / {} / {}", at(1), at(2), at(3))
}

fn count<T>(v: &[T], keep: impl Fn(&T) -> bool) -> usize {
    v.iter().filter(|x| keep(x)).count()
}

/// The three tables of one universe.
fn tables(all: &[&One], scope: &str, out: &mut String) -> Result<()> {
    let live: Vec<&Found> = all
        .iter()
        .map(|x| &x.found)
        .filter(|x| x.same.get(LIVE).copied().flatten().is_some())
        .collect();
    let n = live.len();
    let hit = count(&live, |f| f.hit.is_some());
    writeln!(
        out,
        "\n## {scope}: blows {}, with a print 2 % back within 60 s {n}, of them hit again {hit}",
        all.len()
    )?;
    writeln!(out, "\n### Lead over the 2 % print, the same extreme (ms)")?;
    writeln!(
        out,
        "| bounce % | same ms of 100 | lead p25 / med / p75 | lead <= 4 of 100 | lead <= 8 of 100 | print to hit p25 / med / p75 |"
    )?;
    writeln!(out, "|---|---|---|---|---|---|")?;
    for (z, &bounce) in BOUNCES.iter().enumerate() {
        let lead: Vec<i64> = live
            .iter()
            .filter_map(|f| Some(f.same.get(LIVE).copied()?? - f.same.get(z).copied()??))
            .collect();
        let to_hit: Vec<i64> = live
            .iter()
            .filter_map(|f| Some(f.hit? - f.same.get(z).copied()??))
            .collect();
        writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            bounce * 100.0,
            share(count(&lead, |&x| x == 0), lead.len()),
            quartiles(lead.clone()),
            share(count(&lead, |&x| x <= 4), lead.len()),
            share(count(&lead, |&x| x <= 8), lead.len()),
            quartiles(to_hit),
        )?;
    }
    writeln!(
        out,
        "\n### The order stands at the hit: of 100 hit blows, the hit comes later than the flight (same extreme)"
    )?;
    writeln!(
        out,
        "| bounce % | {} |",
        FLIGHTS.map(|d| format!("flight {d}")).join(" | ")
    )?;
    writeln!(out, "|---|---|---|---|---|---|")?;
    for (z, &bounce) in BOUNCES.iter().enumerate() {
        let cells = FLIGHTS.map(|d| {
            let in_time = count(&live, |f| {
                f.hit
                    .zip(f.same.get(z).copied().flatten())
                    .is_some_and(|(h, at)| h - at > d)
            });
            share(in_time, hit)
        });
        writeln!(out, "| {} | {} |", bounce * 100.0, cells.join(" | "))?;
    }
    writeln!(
        out,
        "\n### The first print Z back of the blow (what a smaller bounce sends first)"
    )?;
    writeln!(
        out,
        "| bounce % | blows with it | of them no print 2 % back | another extreme than the 2 % one, of 100 live | lead to the 2 % print p25 / med / p75 | broken later than 4 ms after it, of 100 | later than 8 ms |"
    )?;
    writeln!(out, "|---|---|---|---|---|---|---|")?;
    for (z, &bounce) in BOUNCES.iter().enumerate() {
        let with: Vec<(&Found, First)> = all
            .iter()
            .filter_map(|x| Some((&x.found, x.found.first.get(z).copied()??)))
            .collect();
        let no_live = count(&with, |x| x.0.same.get(LIVE).copied().flatten().is_none());
        let other = count(&with, |x| {
            x.0.same
                .get(z)
                .copied()
                .flatten()
                .is_some_and(|at| at != x.1.t)
        });
        let lead: Vec<i64> = with
            .iter()
            .filter_map(|x| Some(x.0.same.get(LIVE).copied()?? - x.1.t))
            .collect();
        let broken = |d: i64| count(&with, |x| x.1.broke.is_some_and(|b| b - x.1.t > d));
        writeln!(
            out,
            "| {} | {} | {no_live} | {} | {} | {} | {} |",
            bounce * 100.0,
            with.len(),
            share(other, n),
            quartiles(lead),
            share(broken(4), with.len()),
            share(broken(8), with.len()),
        )?;
    }
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    let steps = read_steps(&args.days)?;
    let mut blows: Vec<Blow> = Vec::new();
    let mut seen = HashSet::new();
    let mut per_grid = Vec::new();
    for path in &args.orders {
        let rows = read_orders(path, &args.cell)?;
        ensure!(
            !rows.is_empty(),
            "{}: no row of cell {}",
            path.display(),
            args.cell
        );
        per_grid.push(rows.len());
        for x in rows {
            if seen.insert((x.coin.clone(), x.sd > 0.0, x.t)) {
                blows.push(x);
            }
        }
    }
    let got = read_all(args, &blows, &steps);
    let unread = count(&got, |x| !x.read);
    // gate: the first 2 % print is the engine's bounce print wherever the engine sent and was not refused
    let pairs: Vec<(i64, Option<i64>)> = blows
        .iter()
        .zip(&got)
        .filter(|(b, x)| x.read && b.engine_bounce > 0 && !b.rejected)
        .map(|(b, x)| {
            let mine = x.found.first.get(LIVE).copied().flatten().map(|f| f.t);
            (b.engine_bounce, mine)
        })
        .collect();
    let equal = count(&pairs, |x| x.1 == Some(x.0));
    let head = format!(
        "rows of cell {} per grid {per_grid:?}, distinct blows {}, not read {unread}; gate: the engine's bounce print found again {equal} of {}\n",
        args.cell,
        blows.len(),
        pairs.len()
    );
    let mut out = head.clone();
    let read: Vec<&One> = got.iter().filter(|x| x.read).collect();
    tables(&read, "Every contract", &mut out)?;
    let fine: Vec<&One> = read.iter().copied().filter(|x| x.fine).collect();
    tables(&fine, "Fine step", &mut out)?;
    std::fs::create_dir_all(&args.out)?;
    std::fs::write(args.out.join("lead.md"), &out)?;
    print!("{head}");
    Ok(())
}
