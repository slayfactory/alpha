//! TK-1125 H-624 / H-625 (`kb/task/TK-1125/size-plan.md`): what the size plan's counter reads. A book's feed of every grid and,
//! line for line with its lots, what was known of the stick at the send. No $ is counted here.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};
use sitecount::count::Lot as Order;
use sitecount::feed;

use super::{day_of, Item, Span};
use crate::riskset::books::mark_cut;
use crate::riskset::lots::Lot;
use crate::riskset::money::{scale, GRIDS};

const MIN_MS: i64 = 60_000;
/// The plan's smallest share of a print is 2 %: the prints are kept to 50 orders.
const FAR: feed::Reach = feed::Reach {
    stop: 50.0,
    take: 50.0,
};
/// A range's days are the study's, GMT+4.
const GMT4_MS: i64 = 4 * 3_600_000;

static DEEP: AtomicBool = AtomicBool::new(false);

/// Are the prints read for the size plan (`--size`)?
pub(in crate::assembly) fn deep() -> bool {
    DEEP.load(Ordering::Relaxed)
}

pub(in crate::assembly) fn read_deep() {
    DEEP.store(true, Ordering::Relaxed);
}

/// The second mark of every item, without the 10 % limit on the stop's distance (the robot sees that book): asked again of the
/// stored books of the item's range. Version 4's own mark is not touched.
fn whole_marks(all: &[Item], spans: &[Span], threads: usize) -> Result<Vec<Option<f64>>> {
    let mut out = vec![None; all.len()];
    for (s, span) in spans.iter().enumerate() {
        let (from, to) = (day_of(span.from), day_of(span.to));
        let of: Vec<usize> = (0..all.len())
            .filter(|&i| {
                all.get(i).is_some_and(|x| {
                    let day = (x.l.t_in + GMT4_MS).div_euclid(DAY_MS);
                    (day >= from || s == 0) && (day <= to || s + 1 == spans.len())
                })
            })
            .collect();
        let mut lots: Vec<Lot> = of
            .iter()
            .filter_map(|&i| all.get(i))
            .map(|x| x.l.clone())
            .collect();
        mark_cut(
            &mut lots,
            &span.work.join("store"),
            threads,
            true,
            f64::INFINITY,
        )?;
        for (&i, l) in of.iter().zip(&lots) {
            let cut = all.get(i).and_then(|x| x.l.behind);
            ensure!(
                cut.is_none() || cut == l.behind,
                "{} {}: the second mark is not version 4's where both are",
                l.coin,
                l.t_in
            );
            if let Some(x) = out.get_mut(i) {
                *x = l.behind;
            }
        }
    }
    Ok(out)
}

/// One stick the engine sent an order at, of one grid.
#[derive(Clone, Copy)]
struct Stick {
    t_blow: i64,
    reference: f64,
    extreme: f64,
}

/// (coin, side) -> the sticks by their start; and (coin, side, send time) -> the start of the order's stick.
#[derive(Default)]
struct Sticks {
    by: HashMap<(String, i8), BTreeMap<i64, Stick>>,
    of: HashMap<(String, i8, i64), i64>,
}

fn sticks(spans: &[Span], cell: u32, grid: u32) -> Result<Sticks> {
    let mut out = Sticks::default();
    for span in spans {
        let path = span.work.join(format!("sn/p{grid}/blow-orders.tsv"));
        let (head, lines) = tsv::open(&path)?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "coin",
                "sd",
                "t_order_ms",
                "t_blow_ms",
                "ref_price",
                "extreme",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [c, coin, sd, t_order, t_blow, reference, extreme] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            let sd = tsv::parse::<i8>(sd)?.signum();
            let t_blow: i64 = tsv::parse(t_blow)?;
            let stick = Stick {
                t_blow,
                reference: tsv::parse(reference)?,
                extreme: tsv::parse(extreme)?,
            };
            let kept = out
                .by
                .entry((coin.to_string(), sd))
                .or_default()
                .entry(t_blow)
                .or_insert(stick);
            // the furthest extreme an order of the stick was sent at (a long's stick runs down)
            if f64::from(sd) * (kept.extreme - stick.extreme) > 0.0 {
                kept.extreme = stick.extreme;
            }
            out.of
                .insert((coin.to_string(), sd, tsv::parse(t_order)?), t_blow);
        }
    }
    Ok(out)
}

/// Did the tape, from the stick's start to `end`, come back half of the way from the stick's running extreme to its start?
/// `sd` 1 = a long's stick (down), -1 = a short's (up).
fn given_back(tape: &mut CoinTape, sd: i8, stick: Stick, end: i64) -> bool {
    let up = -f64::from(sd);
    let mut far = stick.extreme;
    let mut from = stick.t_blow;
    while from < end {
        let to = ((from.div_euclid(DAY_MS) + 1) * DAY_MS).min(end);
        let slice = tape.slice(from, to, from);
        for &p in &slice.pe8 {
            let p = f64_from_i64(p) / 1e8;
            if up * (p - far) > 0.0 {
                far = p;
            } else if up * (far - p) >= 0.5 * up * (far - stick.reference) {
                return true;
            }
        }
        from = to;
    }
    false
}

/// The $ of every minute of one day of the coin's tape; `None` = no tape of the day.
fn minutes(tape: &mut CoinTape, day: i64) -> Option<Vec<f64>> {
    let (s, v) = tape.slice_usd(day * DAY_MS, (day + 1) * DAY_MS, day * DAY_MS);
    if s.t.is_empty() {
        return None;
    }
    let mut out = vec![0.0; 1440];
    for (&t, &usd) in s.t.iter().zip(&v) {
        let m = usize::try_from((t - day * DAY_MS) / MIN_MS).unwrap_or(0);
        if let Some(x) = out.get_mut(m) {
            *x += usd;
        }
    }
    Some(out)
}

/// The $ traded in the 24 h that end at the last full minute before `send`; `None` = a day of them has no tape.
fn day_volume(
    tape: &mut CoinTape,
    days: &mut HashMap<i64, Option<Vec<f64>>>,
    send: i64,
) -> Option<f64> {
    let end = send.div_euclid(MIN_MS);
    let mut sum = 0.0;
    for d in (end - 1440).div_euclid(1440)..=(end - 1).div_euclid(1440) {
        let day = days.entry(d).or_insert_with(|| minutes(tape, d)).as_ref()?;
        for (m, usd) in (d * 1440..).zip(day) {
            if m >= end - 1440 && m < end {
                sum += usd;
            }
        }
    }
    Some(sum)
}

/// What one order's stick showed at its send: (the 24 h $, not given back and gone beyond).
type Seen = (Option<f64>, bool);

/// Every item's `Seen`, the coins spread over the threads.
fn seen(all: &[Item], by: &[Sticks], root: &Path, last: i64, threads: usize) -> Result<Vec<Seen>> {
    let mut coins: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, x) in all.iter().enumerate() {
        if x.member.is_some() {
            coins.entry(x.l.coin.as_str()).or_default().push(i);
        }
    }
    let coins: Vec<_> = coins.into_iter().collect();
    let threads = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || -> Result<Vec<(usize, Seen)>> {
                    let mut got = Vec::new();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(root, coin, last);
                        let mut days = HashMap::new();
                        let mut back: HashMap<(i8, i64, i64), bool> = HashMap::new();
                        for &i in list {
                            let Some(x) = all.get(i) else { continue };
                            let l = x.l;
                            let at = GRIDS.iter().position(|&g| g == l.grid).context("grid")?;
                            let s = by.get(at).context("grid")?;
                            let send = l.t_arrive - l.flight;
                            let now = *s
                                .of
                                .get(&((*coin).to_string(), l.sd, send))
                                .or_else(|| s.of.get(&((*coin).to_string(), l.sd, l.t_arrive)))
                                .with_context(|| {
                                    format!("{coin} {send}: a lot without its stick")
                                })?;
                            let before =
                                s.by.get(&((*coin).to_string(), l.sd))
                                    .and_then(|m| m.range(..now).next_back())
                                    .map(|x| *x.1);
                            let beyond =
                                before.filter(|b| f64::from(l.sd) * (b.extreme - l.extreme) > 0.0);
                            let unreturned = beyond.is_some_and(|b| {
                                !*back
                                    .entry((l.sd, b.t_blow, now))
                                    .or_insert_with(|| given_back(&mut tape, l.sd, b, now))
                            });
                            got.push((i, (day_volume(&mut tape, &mut days, send), unreturned)));
                        }
                    }
                    Ok(got)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| {
                j.join()
                    .map_err(|_| anyhow::anyhow!("a tape reader failed"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![(None, false); all.len()];
    for (i, s) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = s;
        }
    }
    Ok(out)
}

fn opt(v: Option<f64>) -> String {
    v.map_or_else(String::new, |v| v.to_string())
}

/// `feed-<grid>.tsv` and `stick-<grid>.tsv` of one book, line for line. The feed's size rule is left out (`scale` 1): its prints are
/// then cut at all the $ that traded against the order, so the counter may size an order up to that.
#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    out: &Path,
    spans: &[Span],
    cell: u32,
    all: &[Item],
    (coins, orders): (&[String], &[Order]),
    sizes: bool,
    root: &Path,
    last: i64,
    threads: usize,
) -> Result<()> {
    std::fs::create_dir_all(out).with_context(|| out.display().to_string())?;
    let by = GRIDS
        .iter()
        .map(|&g| sticks(spans, cell, g))
        .collect::<Result<Vec<_>>>()?;
    let seen = seen(all, &by, root, last, threads)?;
    let whole_behind = whole_marks(all, spans, threads)?;
    let whole: Vec<Order> = orders
        .iter()
        .cloned()
        .map(|mut o| {
            if let Some(b) = &mut o.body {
                b.scale = 1.0;
            }
            o
        })
        .collect();
    for g in GRIDS {
        let mut side =
            String::from("coin\tt_in\tt_send\tbehind\tscale\tsizes\tvol24\tunreturned\n");
        let lots = all.iter().zip(&seen).zip(&whole_behind);
        for ((x, s), behind) in lots.filter(|((x, _), _)| x.l.grid == g) {
            let l = x.l;
            let ruled = x.member == Some(true) && sizes;
            let _ = writeln!(
                side,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                l.coin,
                l.t_in,
                l.t_arrive - l.flight,
                opt(*behind),
                if ruled { scale(l) } else { 1.0 },
                u8::from(ruled),
                opt(s.0),
                u8::from(s.1),
            );
        }
        std::fs::write(
            out.join(format!("feed-{g}.tsv")),
            feed::write_to(coins, &whole, g, FAR),
        )?;
        std::fs::write(out.join(format!("stick-{g}.tsv")), side)?;
    }
    let lack = |of: fn(&Item, Option<f64>) -> bool| {
        all.iter()
            .zip(&whole_behind)
            .filter(|(x, &b)| x.member.is_some() && of(x, b))
            .count()
    };
    println!(
        "size: of the orders with a row {} have no mark of version 4's, {} none without the 10 % limit",
        lack(|x, _| x.l.behind.is_none()),
        lack(|_, b| b.is_none())
    );
    println!(
        "size: {} orders, {} with a row, {} of them without a 24 h volume",
        all.len(),
        all.iter().filter(|x| x.member.is_some()).count(),
        all.iter()
            .zip(&seen)
            .filter(|(x, s)| x.member.is_some() && s.0.is_none())
            .count()
    );
    Ok(())
}
