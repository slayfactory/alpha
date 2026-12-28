//! H-634: the signs of a lot, all from what stands at its send: prints up to the bounce print, closed minute bars, the book the
//! size rule stored. A window that would start before the range's first day is blank.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, Context, Result};

use super::super::super::read::{Cell, Range};
use super::super::super::{Args, Span, SCORE_CELL};
use super::super::Prep;
use crate::fastturn::load::{self, Meta};
use crate::fastturn::saw::turns::{turns_at, Prints};
use crate::longline::still;
use crate::riskset::lots::Lot;
use crate::riskset::money::GRIDS;
use crate::stepchange::bars;

pub const N: usize = 15;
pub const NAMES: [&str; N] = [
    "blow",
    "pre",
    "spent_behind",
    "behind_usual",
    "turns",
    "to_bounce",
    "swing240",
    "usd24h",
    "usd1h",
    "step",
    "prints1h",
    "since_stick",
    "gave_back",
    "others10m",
    "btc1m",
];
pub type Signs = [Option<f64>; N];

const MINUTE: i64 = 60_000;
const DAY_MIN: i64 = 1_440;
const HOUR_MS: i64 = 3_600_000;
/// The blow of the live rule, a share: the stick starts after the last print under a tenth of it.
const THRESHOLD: f64 = 0.05;
/// Hours since the coin's previous stick, at most.
const SINCE_CAP: f64 = 168.0;
const USUAL_MS: i64 = 7 * DAY_MS;
const OTHERS_MS: i64 = 600_000;
/// The same stick's own orders of the other grids stand within this of its blow print.
const SAME_MS: i64 = 60_000;

/// One version-4 lot and its signs.
pub struct Row {
    pub range: String,
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    pub t_in: i64,
    pub send: i64,
    pub x: Signs,
}

/// A stick the cell had an order for, filled or not.
#[derive(Clone)]
struct Blow {
    coin: String,
    sd: i8,
    t: i64,
    reference: f64,
    /// the arrival of its first order (the flight is the same for all)
    arrive: i64,
}

fn blows(work: &Path) -> Result<Vec<Blow>> {
    let mut out = Vec::new();
    let mut seen: HashMap<(String, i8, i64), usize> = HashMap::new();
    for g in GRIDS {
        let (head, lines) = tsv::open(&work.join(format!("sn/p{g}/blow-orders.tsv")))?;
        let at = tsv::places(
            &head,
            ["cell", "coin", "sd", "t_blow_ms", "ref_price", "t_order_ms"],
        )?;
        for line in lines {
            let line = line?;
            let [cell, coin, sd, t, reference, order] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != SCORE_CELL {
                continue;
            }
            let (sd, t) = (tsv::parse::<i8>(sd)?.signum(), tsv::parse::<i64>(t)?);
            let arrive = tsv::parse::<i64>(order)?;
            match seen.entry((coin.to_string(), sd, t)) {
                Entry::Occupied(e) => {
                    if let Some(b) = out.get_mut(*e.get()) {
                        let b: &mut Blow = b;
                        b.arrive = b.arrive.min(arrive);
                    }
                }
                Entry::Vacant(e) => {
                    e.insert(out.len());
                    out.push(Blow {
                        coin: coin.to_string(),
                        sd,
                        t,
                        reference: tsv::parse(reference)?,
                        arrive,
                    });
                }
            }
        }
    }
    out.sort_by_key(|b| b.t);
    Ok(out)
}

/// A coin's minutes, `None` where no bar is stored.
struct Minutes(HashMap<i64, bars::Columns>);

impl Minutes {
    fn get(&self, column: usize, minute: i64) -> Option<i64> {
        let (day, i) = (minute.div_euclid(DAY_MIN), minute.rem_euclid(DAY_MIN));
        let i = usize::try_from(i).ok()?;
        let side = usize::try_from(DAY_MIN).ok()?;
        self.0
            .get(&day)?
            .get(column * side + i)
            .copied()
            .filter(|&v| v > 0)
    }

    /// The $ traded in the closed minutes `[from, to)`; `None` without one.
    fn usd(&self, from: i64, to: i64) -> Option<f64> {
        let v: Vec<i64> = (from..to).filter_map(|m| self.get(4, m)).collect();
        (!v.is_empty()).then(|| v.iter().map(|&x| f64_from_i64(x)).sum())
    }

    /// A minute in `(from, to)` whose price came back to `reference` from the stick of side `sd`.
    fn came_back(&self, from: i64, to: i64, sd: i8, reference: f64) -> Option<bool> {
        let mut any = false;
        for m in from + 1..to {
            let column = if sd > 0 { 1 } else { 2 };
            let Some(p) = self.get(column, m) else {
                continue;
            };
            any = true;
            let p = f64_from_i64(p) / 1e8;
            if (sd > 0 && p >= reference) || (sd < 0 && p <= reference) {
                return Some(true);
            }
        }
        any.then_some(false)
    }
}

/// What the tape says of one lot: $ spent by the stick, turns, ms from the extreme to the bounce, prints a second.
struct Taped {
    spent: Option<f64>,
    turns: f64,
    to_bounce: Option<f64>,
    prints: Option<f64>,
}

fn way(sd: i8, reference: f64, p: f64) -> f64 {
    -f64::from(sd) * (p - reference) / reference
}

fn taped(tape: &mut CoinTape, l: &Lot, m: &Meta, reference: Option<f64>, start: i64) -> Taped {
    let bounce = m.t_blow + m.delay;
    let upto = bounce.min(l.send());
    let from = (upto - HOUR_MS).min(m.t_blow - 2_000).max(start);
    let (s, usd, bm) = tape.slice_usd_bm(from, upto + 1, from);
    let mut x = Prints::default();
    x.t.extend_from_slice(&s.t);
    x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
    x.usd.extend_from_slice(&usd);
    x.bm.extend_from_slice(&bm);
    let turns = turns_at(&x, l.sd, m.t_blow, bounce)
        .first()
        .and_then(|v| v.get(1)?.get(2))
        .copied()
        .unwrap_or(0);
    // the extreme among the prints from the blow to the bounce, the last print there
    let (a, b) = x.span(m.t_blow, upto);
    let mut far = (f64::NEG_INFINITY, None);
    for (&t, &p) in x.t.iter().zip(&x.p).take(b).skip(a) {
        let w = -f64::from(l.sd) * p;
        if w >= far.0 {
            far = (w, Some(t));
        }
    }
    let spent = reference.and_then(|r| spent(&x, l.sd, m.t_blow, r, upto));
    let prints = (upto - HOUR_MS >= start).then(|| {
        let (a, b) = x.span(upto - HOUR_MS + 1, upto);
        f64_from_i64(i64::try_from(b - a).unwrap_or(0)) / 3_600.0
    });
    Taped {
        spent,
        turns: f64::from(turns),
        to_bounce: far.1.map(|t| f64_from_i64(bounce - t)),
        prints,
    }
}

/// $ of the prints whose taker goes the stick's way, from the stick's start to the send (H-541). The start is after the last
/// print before the blow print that stood under a tenth of the threshold beyond the reference, else 1 s before the blow print.
fn spent(x: &Prints, sd: i8, t_blow: i64, reference: f64, upto: i64) -> Option<f64> {
    let from = x.t.partition_point(|&t| t < t_blow);
    let reach = (from..x.t.len()).find(|&k| {
        x.p.get(k)
            .is_some_and(|&p| way(sd, reference, p) >= THRESHOLD - 1e-9)
            && x.t.get(k).is_some_and(|&t| t <= t_blow + 1_000)
    })?;
    let quiet = (0..reach).rev().find(|&k| {
        x.p.get(k)
            .is_some_and(|&p| way(sd, reference, p) < 0.1 * THRESHOLD)
    });
    let start = quiet.map_or_else(|| x.t.partition_point(|&t| t < t_blow - 1_000), |k| k + 1);
    let end = x.t.partition_point(|&t| t <= upto).max(start);
    Some(
        x.usd
            .iter()
            .zip(&x.bm)
            .take(end)
            .skip(start)
            // a fall is sold into a resting buyer (`bm`)
            .filter(|(_, &bm)| bm == (sd > 0))
            .map(|(&u, _)| u)
            .sum(),
    )
}

/// `behind` of this coin's earlier sticks of the last 7 days: the median.
fn usual(cell: &Cell, at: usize, list: &[usize]) -> Option<f64> {
    let c = &cell.study.cases;
    let (me, mm) = (c.lots.get(at)?, c.meta.get(at)?);
    let mut seen = HashSet::new();
    let mut v: Vec<f64> = list
        .iter()
        .filter_map(|&i| Some((c.lots.get(i)?, c.meta.get(i)?)))
        .filter(|(l, m)| {
            m.stick != mm.stick && l.send() < me.send() && l.send() >= me.send() - USUAL_MS
        })
        .filter_map(|(l, m)| l.behind.filter(|_| seen.insert(m.stick)))
        .collect();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let (a, b) = (v.get(n.wrapping_sub(1) / 2)?, v.get(n / 2)?);
    Some((a + b) / 2.0)
}

/// The rows of one range's version-4 lots.
pub fn compute(
    a: &Args,
    span: &Span,
    range: &Range,
    cell: &Cell,
    prep: &[Prep],
) -> Result<Vec<Row>> {
    let c = &cell.study.cases;
    let (first, last) = (load::day_of(span.from), load::day_of(span.to));
    let start_min = first * DAY_MIN;
    let start_ms = first * DAY_MS;
    let runs: Vec<_> = GRIDS
        .iter()
        .map(|g| span.work.join(format!("sn/p{g}")))
        .collect();
    let orders = load::orders(SCORE_CELL, &runs)?;
    let list = blows(&span.work)?;
    let mut by_coin: BTreeMap<&str, Vec<&Blow>> = BTreeMap::new();
    for b in &list {
        by_coin.entry(b.coin.as_str()).or_default().push(b);
    }
    let mut all: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        all.entry(l.coin.as_str()).or_default().push(i);
    }
    let mut mine: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for p in prep {
        let l = c.lots.get(p.at).context("lot")?;
        mine.entry(l.coin.as_str()).or_default().push(p.at);
    }
    let btc = Minutes(bars::columns(&a.bars, "BTCUSDT", first, last)?);
    let coins: Vec<_> = mine.into_iter().collect();
    let threads = a.threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, orders, by_coin, list, all, btc) =
                    (&coins, &orders, &by_coin, &list, &all, &btc);
                scope.spawn(move || -> Result<Vec<Row>> {
                    let mut got = Vec::new();
                    for (coin, ats) in coins.iter().skip(w).step_by(threads) {
                        let minutes = Minutes(bars::columns(&a.bars, coin, first, last)?);
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, last);
                        let mut ats = ats.clone();
                        ats.sort_by_key(|&i| c.lots.get(i).map_or(0, |l| l.send()));
                        for at in ats {
                            let (l, m) = (
                                c.lots.get(at).context("lot")?,
                                c.meta.get(at).context("meta")?,
                            );
                            let info = cell.study.info.get(at).context("info")?;
                            let send = l.send();
                            let minute = send.div_euclid(MINUTE);
                            let order =
                                orders.get(&(l.grid, l.coin.clone(), l.sd.signum(), l.t_arrive));
                            let reference = order.map(|o| o.ref_price);
                            let t = taped(&mut tape, l, m, reference, start_ms);
                            let spent_behind = t
                                .spent
                                .zip(l.behind.filter(|&b| b > 0.0))
                                .map(|(s, b)| s / b);
                            let behind_usual = l
                                .behind
                                .zip(all.get(coin).and_then(|v| usual(cell, at, v)))
                                .filter(|&(_, u)| u > 0.0)
                                .map(|(b, u)| b / u);
                            let swing = info
                                .still
                                .get(still::FOUR)
                                .copied()
                                .flatten()
                                .filter(|_| m.t_blow.div_euclid(MINUTE) - 240 >= start_min);
                            let day = |n: i64| {
                                (minute - n >= start_min)
                                    .then(|| minutes.usd(minute - n, minute))
                                    .flatten()
                            };
                            // the coin's previous stick, before this one
                            let prev = by_coin.get(coin).and_then(|v| {
                                v.iter().rev().find(|b| b.t < m.t_blow - SAME_MS).copied()
                            });
                            let since = prev.map_or(SINCE_CAP, |p| {
                                (f64_from_i64(m.t_blow - p.t) / f64_from_i64(HOUR_MS))
                                    .min(SINCE_CAP)
                            });
                            let back = prev.and_then(|p| {
                                minutes.came_back(p.t.div_euclid(MINUTE), minute, p.sd, p.reference)
                            });
                            let others = list
                                .iter()
                                .filter(|b| {
                                    b.sd == l.sd.signum()
                                        && b.coin != l.coin
                                        && b.t < m.t_blow
                                        && b.t >= m.t_blow - OTHERS_MS
                                        // only an order already sent is known at our send
                                        && b.arrive <= l.t_arrive
                                })
                                .count();
                            let move1 = (minute - 2 >= start_min)
                                .then(|| btc.get(3, minute - 1).zip(btc.get(3, minute - 2)))
                                .flatten()
                                .map(|(now, was)| {
                                    f64::from(l.sd.signum())
                                        * (f64_from_i64(now) / f64_from_i64(was) - 1.0)
                                });
                            let x: Signs = [
                                Some(m.blow_pct),
                                Some(f64_from_i64(m.pre)),
                                spent_behind,
                                behind_usual,
                                Some(t.turns),
                                t.to_bounce,
                                swing,
                                day(DAY_MIN),
                                day(60),
                                (l.p_in > 0.0).then(|| l.step / l.p_in),
                                t.prints,
                                Some(since),
                                back.map(|b| if b { 1.0 } else { 0.0 }),
                                Some(f64_from_i64(i64::try_from(others).unwrap_or(0))),
                                move1,
                            ];
                            got.push(Row {
                                range: range.name.clone(),
                                grid: l.grid,
                                coin: l.coin.clone(),
                                sd: l.sd.signum(),
                                t_in: l.t_in,
                                send,
                                x,
                            });
                        }
                    }
                    Ok(got)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a sign reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out: Vec<Row> = parts.into_iter().flatten().collect();
    out.sort_by(|a, b| (a.send, &a.coin, a.grid).cmp(&(b.send, &b.coin, b.grid)));
    Ok(out)
}

pub fn write(path: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("range\tgrid\tcoin\tsd\tt_in\tsend");
    for n in NAMES {
        let _ = write!(out, "\t{n}");
    }
    out.push('\n');
    for r in rows {
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}",
            r.range, r.grid, r.coin, r.sd, r.t_in, r.send
        );
        for v in r.x {
            match v {
                Some(v) => {
                    let _ = write!(out, "\t{v}");
                }
                None => out.push('\t'),
            }
        }
        out.push('\n');
    }
    std::fs::write(path, out).with_context(|| path.display().to_string())
}

/// (range, grid, coin, side, fill) -> (send, signs)
pub type Stored = HashMap<(String, u32, String, i8, i64), (i64, Signs)>;

pub fn read(path: &Path) -> Result<Stored> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out = Stored::new();
    for line in text.lines().skip(1) {
        let mut f = line.split('\t');
        let (Some(range), Some(grid), Some(coin), Some(sd), Some(t_in), Some(send)) =
            (f.next(), f.next(), f.next(), f.next(), f.next(), f.next())
        else {
            anyhow::bail!("{}: a short line", path.display());
        };
        let mut x: Signs = [None; N];
        for slot in &mut x {
            let v = f.next().context("signs: a column is missing")?;
            if !v.is_empty() {
                *slot = Some(tsv::parse(v)?);
            }
        }
        out.insert(
            (
                range.to_string(),
                tsv::parse(grid)?,
                coin.to_string(),
                tsv::parse(sd)?,
                tsv::parse(t_in)?,
            ),
            (tsv::parse(send)?, x),
        );
    }
    Ok(out)
}
