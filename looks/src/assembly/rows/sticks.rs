//! H-633 (`kb/task/TK-1125/small-sticks.md`): version 4 with a third off, beside it the same lots with the 3 - 5 % sticks of an
//! order that lives 20 ms (S) in one 500 $ deposit: the counts before any $, the bar of the rule, the tables.
//! Owner: «ключевая задача — это убрать фиксированные 5%» · «меня интересует всегда просадка и риск ревард».

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};

use super::super::read::{Cell, Range};
use super::super::{Args, Span};
use super::{losing_run, prepare, versions, Prep, Row, CAP};
use crate::fastturn::money::{stats, Stats};
use crate::riskset::lots::{DAY_MS, HOUR_MS};
use crate::riskset::money::{taking, Trade, GRIDS};

mod double;
mod fast;

const DEPOSIT: f64 = 500.0;
/// The order of S lives this long after its arrival, ms.
const LIFE: i64 = 20;
/// A blow of S is under this at the send, %.
const UNDER: f64 = 5.0;
/// The maker and the taker fee of a stopped lot, shares: what R adds to the stop's distance.
const FEES: f64 = 0.00049;
/// Draws of a bad case (a quarter a grid), of the paired redraws of the days, and of the bad case inside one of them (a grid).
const DRAWS: usize = 4_000;
const OUTER: usize = 2_000;
const INNER: usize = 250;
/// The planted levers of the bar's check, and the smaller draws one is read by.
const PLANTS: usize = 200;
const PLANT_OUTER: usize = 300;
const PLANT_INNER: usize = 100;
/// One stick of the ten best: a coin and side, fills at most this far apart, ms.
const STICK: i64 = 60_000;
const SHARE_FJ: f64 = 0.8;
const SHARE_OD: f64 = 0.5;
const REWARD: f64 = 1.8;

/// One flight and its two cells: version 4's and the sticks' under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub flight: i64,
    pub v4: u32,
    pub s: u32,
}

impl Clock {
    pub fn parse(word: &str) -> Result<Self> {
        let mut f = word.split(':');
        let (Some(flight), Some(v4), Some(s), None) = (f.next(), f.next(), f.next(), f.next())
        else {
            anyhow::bail!("--stick-cells {word}: flight:version4_cell:sticks_cell");
        };
        Ok(Self {
            flight: flight.parse().with_context(|| word.to_owned())?,
            v4: v4.parse().with_context(|| word.to_owned())?,
            s: s.parse().with_context(|| word.to_owned())?,
        })
    }
}

/// A run of closed money: its sum, the highest and lowest point from its start, the largest fall inside it.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Run {
    sum: f64,
    high: f64,
    low: f64,
    fall: f64,
}

impl Run {
    fn push(&mut self, pnl: f64) {
        self.then(Run {
            sum: pnl,
            high: pnl.max(0.0),
            low: pnl.min(0.0),
            fall: (-pnl).max(0.0),
        });
    }

    /// `self`, then `next`.
    fn then(&mut self, next: Run) {
        self.fall = self
            .fall
            .max(next.fall)
            .max(self.high - (self.sum + next.low));
        self.high = self.high.max(self.sum + next.high);
        self.low = self.low.min(self.sum + next.low);
        self.sum += next.sum;
    }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

/// The money of a row by 3-day blocks: `blocks[grid][start]` = the block that starts on day `start`, the range's end wrapping.
struct Blocks {
    by: Vec<Vec<Run>>,
}

impl Blocks {
    fn new(v: &[Trade<'_>], first: i64, days: usize) -> Self {
        let days = days.max(1);
        let by = GRIDS
            .iter()
            .map(|&grid| {
                let mut pieces: Vec<(i64, f64)> = v
                    .iter()
                    .filter(|t| t.l.grid == grid)
                    .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
                    .collect();
                pieces.sort_by_key(|p| p.0);
                let mut day = vec![Run::default(); days];
                for (t, pnl) in pieces {
                    if let Some(r) = day.get_mut(day_of(t, first, days)) {
                        r.push(pnl);
                    }
                }
                (0..days)
                    .map(|start| {
                        let mut block = Run::default();
                        for k in 0..3 {
                            if let Some(&d) = day.get((start + k) % days) {
                                block.then(d);
                            }
                        }
                        block
                    })
                    .collect()
            })
            .collect();
        Self { by }
    }

    /// The $ of a redraw of the days (the mean of the four grids).
    fn usd(&self, starts: &[usize]) -> f64 {
        self.by
            .iter()
            .map(|g| {
                starts
                    .iter()
                    .filter_map(|&s| g.get(s))
                    .map(|r| r.sum)
                    .sum::<f64>()
            })
            .sum::<f64>()
            / 4.0
    }

    /// The largest fall that one in twenty of the redraws of `starts`' blocks exceeds, $: `inner` draws a grid, each grid its
    /// own stream.
    fn bad(&self, starts: &[usize], inner: usize, seed: u64) -> f64 {
        let mut falls = Vec::with_capacity(inner * self.by.len());
        for (grid, g) in (0_u64..).zip(&self.by) {
            let mut rng = Rng::new(seed.wrapping_add(grid).wrapping_add(1));
            let blocks: Vec<Run> = starts.iter().filter_map(|&s| g.get(s).copied()).collect();
            for _ in 0..inner {
                let mut run = Run::default();
                for _ in 0..blocks.len() {
                    if let Some(&b) = blocks.get(rng.below(blocks.len())) {
                        run.then(b);
                    }
                }
                falls.push(run.fall);
            }
        }
        falls.sort_by(f64::total_cmp);
        falls.get(falls.len() * 95 / 100).copied().unwrap_or(0.0)
    }
}

fn day_of(t: i64, first: i64, days: usize) -> usize {
    let day = (t + 4 * HOUR_MS).div_euclid(DAY_MS) - first;
    usize::try_from(day.max(0))
        .unwrap_or(0)
        .min(days.saturating_sub(1))
}

/// The bad case of a row on the range as it is, $: a quarter of the draws a grid, blocks that start on any day.
fn bad_case(v: &[Trade<'_>], first: i64, days: usize) -> f64 {
    let b = Blocks::new(v, first, days);
    let n = days.div_ceil(3).max(1);
    let mut falls = Vec::with_capacity(DRAWS);
    for (grid, g) in (0_u64..).zip(&b.by) {
        let mut rng = Rng::new(0x1234_5678 + grid * 7919);
        for _ in 0..DRAWS / 4 {
            let mut run = Run::default();
            for _ in 0..n {
                if let Some(&x) = g.get(rng.below(g.len())) {
                    run.then(x);
                }
            }
            falls.push(run.fall);
        }
    }
    falls.sort_by(f64::total_cmp);
    falls.get(falls.len() * 95 / 100).copied().unwrap_or(0.0)
}

/// The paired redraws of the days: the share of them in which `set`'s $ per $ of bad case is above `base`'s.
fn paired(base: &Blocks, set: &Blocks, days: usize, outer: usize, inner: usize) -> f64 {
    let n = days.div_ceil(3).max(1);
    let mut rng = Rng::new(0xfeed_f00d);
    let mut above = 0_u32;
    let mut starts = vec![0; n];
    for draw in (0_u64..).take(outer) {
        for s in &mut starts {
            *s = rng.below(days);
        }
        let seed = draw.wrapping_mul(31) + 5;
        let per = |b: &Blocks| b.usd(&starts) / b.bad(&starts, inner, seed).max(1e-9);
        above += u32::from(per(set) > per(base));
    }
    f64::from(above) / f64_from_i64(i64::try_from(outer.max(1)).unwrap_or(1))
}

/// A lot as the deposit sees it: its trade and whether it is S.
#[derive(Clone)]
struct Order<'a> {
    stick: bool,
    trade: Trade<'a>,
}

fn orders<'a>(prep: &'a [Prep], k: f64, stick: bool) -> Vec<Order<'a>> {
    prep.iter()
        .map(|p| {
            let size = (p.size * k).min(CAP);
            let trade = match &p.take {
                Some((price, share, quals)) => {
                    taking(&p.lot, size, *price, *share, quals.iter().copied())
                }
                None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
            };
            Order { stick, trade }
        })
        .collect()
}

/// Version 4's lots and S in one deposit a grid, in the order of the fills. Between the two streams one lot a coin and side at a
/// time: S is not taken while a lot of either is open there, a lot of version 4 not while an S lot is.
fn deal<'a>(v4: Vec<Order<'a>>, sticks: Vec<Order<'a>>) -> Vec<Order<'a>> {
    let mut all = v4;
    all.extend(sticks);
    all.sort_by(|a, b| {
        let (a, b) = (a.trade.l, b.trade.l);
        (a.grid, a.t_in, &a.coin).cmp(&(b.grid, b.t_in, &b.coin))
    });
    let mut out = Vec::with_capacity(all.len());
    let mut held: Vec<(i64, f64)> = Vec::new();
    // (coin, side) -> (the end of the open S lot, of the open lot of version 4)
    let mut open: HashMap<(&str, i8), (i64, i64)> = HashMap::new();
    let mut grid = None;
    for o in all {
        let l = o.trade.l;
        if grid != Some(l.grid) {
            held.clear();
            open.clear();
            grid = Some(l.grid);
        }
        held.retain(|h| h.0 > l.t_in);
        let (s_end, v_end) = open
            .get(&(l.coin.as_str(), l.sd))
            .copied()
            .unwrap_or((i64::MIN, i64::MIN));
        if s_end > l.t_in || (o.stick && v_end > l.t_in) {
            continue;
        }
        if held.iter().map(|h| h.1).sum::<f64>() + o.trade.size > DEPOSIT + 1e-9 {
            continue;
        }
        let end = o.trade.pieces.iter().map(|p| p.t).max().unwrap_or(l.t_out);
        let e = open
            .entry((l.coin.as_str(), l.sd))
            .or_insert((i64::MIN, i64::MIN));
        if o.stick {
            e.0 = e.0.max(end);
        } else {
            e.1 = e.1.max(end);
        }
        held.extend(o.trade.pieces.iter().map(|p| (p.t, p.freed)));
        out.push(o);
    }
    out
}

fn trades<'a>(v: &[Order<'a>], stick: Option<bool>) -> Vec<Trade<'a>> {
    v.iter()
        .filter(|o| stick.is_none_or(|s| s == o.stick))
        .map(|o| o.trade.clone())
        .collect()
}

/// The blow (%) and the ms from the arrival to the fill of a lot of the cell.
fn marks(cell: &Cell, p: &Prep) -> Result<(f64, i64)> {
    let m = cell.study.cases.meta.get(p.at).context("meta")?;
    Ok((m.blow_pct, m.wait))
}

/// Version 4's order for list coins: the row without the still long.
fn s_row() -> Row {
    Row {
        still: false,
        ..versions::third()
    }
}

/// `--sends`: the range's sent orders at each flight of `--stick-cells`, as `alpha-rows` reads them (`double/sends.rs`).
pub(in crate::assembly) fn sends(a: &Args, s: &Span) -> Result<()> {
    for word in &a.stick_cells {
        double::sent_orders(a, s, &Clock::parse(word)?)?;
    }
    Ok(())
}

/// S's lots of the cell: the blow at the send under 5 %, filled within 20 ms of the arrival.
fn s_lots(cell: &Cell) -> Result<Vec<Prep>> {
    let mut out = Vec::new();
    for p in prepare(cell, &s_row(), false) {
        if sieved(cell, p.at)? {
            out.push(p);
        }
    }
    Ok(out)
}

/// The sieve of S on a lot of the cell: the blow at the send under 5 %, filled within 20 ms of the arrival.
pub(in crate::assembly) fn sieved(cell: &Cell, at: usize) -> Result<bool> {
    let m = cell.study.cases.meta.get(at).context("meta")?;
    Ok(m.blow_pct < UNDER && m.wait <= LIFE)
}

struct Pair<'a> {
    range: &'a str,
    flight: i64,
    v4: &'a Cell,
    s: &'a Cell,
    first: i64,
    days: usize,
}

fn pairs<'a>(clocks: &[Clock], v4: &'a [Range], s: &'a [Range]) -> Result<Vec<Pair<'a>>> {
    let mut out = Vec::new();
    for c in clocks {
        for (a, b) in v4.iter().zip(s) {
            let cell = |r: &'a Range, id: u32| {
                r.cells
                    .iter()
                    .find(|x| x.id == id && x.flight == c.flight)
                    .with_context(|| format!("{}: no cell {id} at {} ms", r.name, c.flight))
            };
            let (v4, s) = (cell(a, c.v4)?, cell(b, c.s)?);
            let (first, days) = (v4.study.cases.first, v4.study.cases.days);
            ensure!(
                (s.study.cases.first, s.study.cases.days) == (first, days),
                "{}: the two cells are of other days",
                a.name
            );
            out.push(Pair {
                range: &a.name,
                flight: c.flight,
                v4,
                s,
                first,
                days,
            });
        }
    }
    Ok(out)
}

fn count(n: usize) -> f64 {
    f64_from_i64(i64::try_from(n).unwrap_or(0))
}

/// The counts before any $: S lots a grid by month, side and coin; on a coin and minute of version 4; the time to the fill.
fn counted(pairs: &[Pair<'_>]) -> Result<String> {
    let mut out = String::from("range\tflight\tclass\tname\tlots_a_grid\n");
    for p in pairs {
        let s = s_lots(p.s)?;
        let v4 = prepare(p.v4, &versions::third(), false);
        let minutes: HashSet<(u32, &str, i64)> = v4
            .iter()
            .map(|x| {
                (
                    x.lot.grid,
                    x.lot.coin.as_str(),
                    x.lot.t_in.div_euclid(60_000),
                )
            })
            .collect();
        let mut by: BTreeMap<(&str, String), usize> = BTreeMap::new();
        let mut add =
            |class: &'static str, name: String| *by.entry((class, name)).or_default() += 1;
        for x in &s {
            let (blow, wait) = marks(p.s, x)?;
            let l = &x.lot;
            add("all", "S".into());
            let month = chrono::DateTime::from_timestamp_millis(l.t_in + 4 * HOUR_MS)
                .context("time")?
                .format("%m")
                .to_string();
            add("month", month);
            add("side", if l.sd > 0 { "long" } else { "short" }.into());
            add("coin", l.coin.clone());
            add("blow", if blow < 4.0 { "3-4 %" } else { "4-5 %" }.into());
            add(
                "fill_after_arrival",
                match wait {
                    ..=1 => "a: <= 1 ms",
                    2..=4 => "b: 2-4 ms",
                    5..=10 => "c: 5-10 ms",
                    _ => "d: 11-20 ms",
                }
                .into(),
            );
            if wait <= 4 {
                add("within", "<= 4 ms".into());
            }
            if minutes.contains(&(l.grid, l.coin.as_str(), l.t_in.div_euclid(60_000))) {
                add("within", "on a coin and minute of version 4".into());
            }
        }
        for x in prepare(p.s, &s_row(), false) {
            let (blow, wait) = marks(p.s, &x)?;
            let name = match (blow < UNDER, wait <= LIFE) {
                (true, true) => continue,
                (true, false) => "under 5 %, filled after 20 ms",
                (false, true) => "5 % and more at the send, within 20 ms",
                (false, false) => "5 % and more at the send, after 20 ms",
            };
            add("left_out", name.into());
        }
        add("all", "version 4".into());
        *by.entry(("all", "version 4".into())).or_default() = v4.len();
        for ((class, name), n) in by {
            let _ = writeln!(
                out,
                "{}\t{}\t{class}\t{name}\t{:.2}",
                p.range,
                p.flight,
                count(n) / 4.0
            );
        }
    }
    Ok(out)
}

/// Version 4's lots planted as S: as many a grid as S has, drawn from version 4's own, their days moved round the range; `keep`
/// of their edge (the mean $ a $ of version 4's lots) stays.
fn planted<'a>(
    moved: &'a [Prep],
    n: &[usize; 4],
    mean: f64,
    keep: f64,
    rng: &mut Rng,
) -> Vec<Order<'a>> {
    let mut out = Vec::new();
    for (grid, &want) in GRIDS.iter().zip(n) {
        let own: Vec<usize> = (0..moved.len())
            .filter(|&i| moved.get(i).is_some_and(|p| p.lot.grid == *grid))
            .collect();
        for _ in 0..want {
            let Some(p) = own.get(rng.below(own.len())).and_then(|&i| moved.get(i)) else {
                continue;
            };
            let mut made = orders(std::slice::from_ref(p), 1.0, true);
            for o in &mut made {
                let off = (1.0 - keep) * mean * o.trade.size;
                let size = o.trade.size.max(1e-9);
                for piece in &mut o.trade.pieces {
                    piece.pnl -= off * piece.freed / size;
                }
                o.trade.pnl -= off;
            }
            out.extend(made);
        }
    }
    out
}

/// The lots with every time moved by `shift` days, round the range.
fn moved(prep: &[Prep], shift: usize, first: i64, days: usize) -> Vec<Prep> {
    prep.iter()
        .map(|p| {
            let day = day_of(p.lot.t_in, first, days);
            let delta = (f64_delta((day + shift) % days.max(1), day)) * DAY_MS;
            let mut lot = p.lot.clone();
            lot.t_in += delta;
            lot.t_out += delta;
            lot.t_arrive += delta;
            let take = p.take.as_ref().map(|(price, share, quals)| {
                (
                    *price,
                    *share,
                    quals.iter().map(|&(t, c)| (t + delta, c)).collect(),
                )
            });
            Prep {
                at: p.at,
                line: p.line,
                stick: p.stick,
                lot,
                size: p.size,
                take,
            }
        })
        .collect()
}

fn f64_delta(to: usize, from: usize) -> i64 {
    i64::try_from(to).unwrap_or(0) - i64::try_from(from).unwrap_or(0)
}

fn reward(v: &[Trade<'_>]) -> f64 {
    let mean = |x: Vec<f64>| x.iter().sum::<f64>() / count(x.len().max(1));
    let win = mean(v.iter().map(|t| t.pnl).filter(|&x| x > 0.0).collect());
    let loss = mean(v.iter().map(|t| -t.pnl).filter(|&x| x > 0.0).collect());
    win / loss.max(1e-12)
}

/// The bar of the rule at 4 ms, before any $ of S: how often it passes a planted lever with all, half and none of version 4's
/// edge (the page, «The bar»).
fn bar(pairs: &[Pair<'_>], threads: usize) -> Result<String> {
    let four: Vec<&Pair<'_>> = pairs.iter().filter(|p| p.flight == 4).collect();
    ensure!(four.len() == 2, "the bar is read on the two ranges at 4 ms");
    let mut base = Vec::new();
    for p in &four {
        let own = prepare(p.v4, &versions::third(), false);
        let s = s_lots(p.s)?;
        let mut n = [0; 4];
        for x in &s {
            if let Some(i) = GRIDS.iter().position(|&g| g == x.lot.grid) {
                if let Some(v) = n.get_mut(i) {
                    *v += 1;
                }
            }
        }
        let (mean, blocks) = {
            let v = trades(&orders(&own, 1.0, false), None);
            let mean = v.iter().map(|t| t.pnl).sum::<f64>() / v.iter().map(|t| t.size).sum::<f64>();
            let alone = trades(&deal(orders(&own, 1.0, false), Vec::new()), None);
            (mean, Blocks::new(&alone, p.first, p.days))
        };
        base.push((own, n, mean, blocks));
    }
    let mut out = String::from("edge_kept\tpassed_of_100\tfj_part\tod_part\n");
    for keep in [1.0, 0.5, 0.0] {
        let one = |plant: usize| {
            let mut rng = Rng::new(0xabcd + u64::try_from(plant).unwrap_or(0) * 977);
            let mut parts = [false; 2];
            for (k, (p, (own, n, mean, blocks))) in four.iter().zip(&base).enumerate() {
                let shift = 3 + rng.below(p.days.saturating_sub(6).max(1));
                let moved = moved(own, shift, p.first, p.days);
                let lever = planted(&moved, n, *mean, keep, &mut rng);
                let set = trades(&deal(orders(own, 1.0, false), lever), None);
                let share = paired(
                    blocks,
                    &Blocks::new(&set, p.first, p.days),
                    p.days,
                    PLANT_OUTER,
                    PLANT_INNER,
                );
                // the reading is February - July, the range the lever was found on comes beside it
                let enough = if p.range.starts_with("2026-02") {
                    share >= SHARE_FJ
                } else {
                    share > SHARE_OD
                };
                if let Some(x) = parts.get_mut(k) {
                    *x = enough && reward(&set) >= REWARD;
                }
            }
            parts
        };
        let got: Vec<[bool; 2]> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..threads.max(1))
                .map(|w| {
                    let one = &one;
                    scope.spawn(move || {
                        (w..PLANTS)
                            .step_by(threads.max(1))
                            .map(one)
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            running
                .into_iter()
                .flat_map(|j| j.join().unwrap_or_default())
                .collect()
        });
        ensure!(got.len() == PLANTS, "a planting failed");
        let of = |f: &dyn Fn(&[bool; 2]) -> bool| {
            100.0 * count(got.iter().filter(|x| f(x)).count()) / count(got.len())
        };
        let _ = writeln!(
            out,
            "{keep}\t{:.1}\t{:.1}\t{:.1}",
            of(&|x| x[0] && x[1]),
            of(&|x| x[0]),
            of(&|x| x[1])
        );
    }
    Ok(out)
}

/// The lots without the ten best sticks: a coin and side, fills at most 60 s apart.
fn ten_out<'a>(v: &[Trade<'a>]) -> Vec<Trade<'a>> {
    let mut order: Vec<&Trade<'a>> = v.iter().collect();
    order.sort_by(|a, b| (&a.l.coin, a.l.sd, a.l.t_in).cmp(&(&b.l.coin, b.l.sd, b.l.t_in)));
    // (the stick's $, its lots)
    let mut sticks: Vec<(f64, Vec<&Trade<'a>>)> = Vec::new();
    let mut before: Option<(&str, i8, i64)> = None;
    for t in order {
        let l = t.l;
        if before.is_none_or(|(c, sd, at)| c != l.coin || sd != l.sd || l.t_in - at > STICK) {
            sticks.push((0.0, Vec::new()));
        }
        before = Some((l.coin.as_str(), l.sd, l.t_in));
        if let Some(s) = sticks.last_mut() {
            s.0 += t.pnl;
            s.1.push(t);
        }
    }
    sticks.sort_by(|a, b| b.0.total_cmp(&a.0));
    sticks
        .into_iter()
        .skip(10)
        .flat_map(|s| s.1.into_iter().cloned())
        .collect()
}

const HEAD: &str = "range\tflight\trow\tside\tfall_pct\trisk_reward\tusd\tbad_case_pct\tper_bad\twon\ttrades\tworst\tlosing_run\tmfe_r\tmae_r\tr_sum\tr_a_lot\twithout_ten_sticks_usd\tmonths\n";

struct Out<'a> {
    text: String,
    pair: &'a Pair<'a>,
}

impl Out<'_> {
    fn row(&mut self, name: &str, v: &[Trade<'_>]) {
        let p = self.pair;
        for (sd, side) in [(0_i8, "all"), (1, "long"), (-1, "short")] {
            let part: Vec<Trade<'_>> = v
                .iter()
                .filter(|t| sd == 0 || t.l.sd == sd)
                .cloned()
                .collect();
            let s: Stats = stats(&p.v4.study.cases, &part);
            let bad = bad_case(&part, p.first, p.days);
            let n = count(part.len().max(1));
            let mean = |f: &dyn Fn(&Trade<'_>) -> f64| part.iter().map(f).sum::<f64>() / n;
            let r = |t: &Trade<'_>| t.pnl / (t.size * (t.l.stop_share() + FEES));
            let months: Vec<String> = s
                .months
                .iter()
                .map(|(m, usd)| format!("{}:{usd:.0}", m % 100))
                .collect();
            let less: f64 = ten_out(&part).iter().map(|t| t.pnl).sum::<f64>() / 4.0;
            let _ = writeln!(
                self.text,
                "{}\t{}\t{name}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{}\t{:.2}\t{:.2}\t{:.1}\t{:.3}\t{:.2}\t{}",
                p.range,
                p.flight,
                100.0 * s.fall / DEPOSIT,
                reward(&part),
                s.usd,
                100.0 * bad / DEPOSIT,
                s.usd / bad.max(1e-9),
                s.won,
                s.trades,
                s.worst,
                losing_run(&part),
                mean(&|t| t.l.mfe_r),
                mean(&|t| t.l.mae_r),
                part.iter().map(r).sum::<f64>() / 4.0,
                mean(&r),
                less,
                months.join(" ")
            );
        }
    }
}

/// The rows of the page and the rule's figures.
fn tables(pairs: &[Pair<'_>]) -> Result<(String, String, String)> {
    let mut text = HEAD.to_owned();
    let mut rule = String::from(
        "range\tflight\trow\tshare_above_v4\tper_bad\tv4_per_bad\trisk_reward\tpushed_out_lots\tpushed_out_usd\tv4_part_usd\tv4_alone_usd\ts_lots\ts_usd\n",
    );
    let mut lots = String::from(
        "range\tflight\trow\tstream\tgrid\tcoin\tsd\tt_arrive_ms\tt_in_ms\tp_in\tstop\tt_out_ms\tnet\tsize\tpnl\n",
    );
    for p in pairs {
        let own = prepare(p.v4, &versions::third(), false);
        let s = s_lots(p.s)?;
        let alone = deal(orders(&own, 1.0, false), Vec::new());
        let v4 = trades(&alone, None);
        ensure!(
            (stats(&p.v4.study.cases, &v4).usd
                - stats(&p.v4.study.cases, &super::dealt(&own, 1.0)).usd)
                .abs()
                < 1e-9,
            "version 4 alone is not the page's deposit"
        );
        let mut out = Out {
            text: String::new(),
            pair: p,
        };
        out.row("v4", &v4);
        out.row(
            "S alone, own deposit",
            &trades(&deal(Vec::new(), orders(&s, 1.0, true)), None),
        );
        let blocks = Blocks::new(&v4, p.first, p.days);
        for (name, k) in [("SET", 1.0), ("SET-half", 0.5)] {
            let dealt = deal(orders(&own, 1.0, false), orders(&s, k, true));
            let set = trades(&dealt, None);
            let (mine, theirs) = (trades(&dealt, Some(true)), trades(&dealt, Some(false)));
            out.row(name, &set);
            out.row(&format!("{name}: its S lots"), &mine);
            let blow: HashMap<(u32, &str, i8, i64), f64> = s
                .iter()
                .map(|x| {
                    let l = &x.lot;
                    let pct = marks(p.s, x).map(|m| m.0)?;
                    Ok(((l.grid, l.coin.as_str(), l.sd, l.t_in), pct))
                })
                .collect::<Result<_>>()?;
            for (label, low, high) in [("3-4 %", 0.0, 4.0), ("4-5 %", 4.0, UNDER)] {
                let class: Vec<Trade<'_>> = mine
                    .iter()
                    .filter(|t| {
                        let l = t.l;
                        blow.get(&(l.grid, l.coin.as_str(), l.sd, l.t_in))
                            .is_some_and(|&x| x >= low && x < high)
                    })
                    .cloned()
                    .collect();
                out.row(&format!("{name}: S lots of {label}"), &class);
            }
            let kept: HashSet<(u32, &str, i8, i64)> = theirs
                .iter()
                .map(|t| (t.l.grid, t.l.coin.as_str(), t.l.sd, t.l.t_in))
                .collect();
            let pushed: Vec<&Trade<'_>> = v4
                .iter()
                .filter(|t| !kept.contains(&(t.l.grid, t.l.coin.as_str(), t.l.sd, t.l.t_in)))
                .collect();
            let usd = |v: &[Trade<'_>]| stats(&p.v4.study.cases, v).usd;
            let with = Blocks::new(&set, p.first, p.days);
            let share = paired(&blocks, &with, p.days, OUTER, INNER);
            let per = |v: &[Trade<'_>]| usd(v) / bad_case(v, p.first, p.days).max(1e-9);
            let _ = writeln!(
                rule,
                "{}\t{}\t{name}\t{share:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                p.range,
                p.flight,
                per(&set),
                per(&v4),
                reward(&set),
                count(pushed.len()) / 4.0,
                pushed.iter().map(|t| t.pnl).sum::<f64>() / 4.0,
                usd(&theirs),
                usd(&v4),
                count(mine.len()) / 4.0,
                usd(&mine)
            );
            for o in &dealt {
                let (l, t) = (o.trade.l, &o.trade);
                let _ = writeln!(
                    lots,
                    "{}\t{}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.4}",
                    p.range,
                    p.flight,
                    if o.stick { "S" } else { "v4" },
                    l.grid,
                    l.coin,
                    l.sd,
                    l.t_arrive,
                    l.t_in,
                    l.p_in,
                    l.stop_px,
                    l.t_out,
                    l.net,
                    t.size,
                    t.pnl
                );
            }
        }
        text.push_str(&out.text);
    }
    Ok((text, rule, lots))
}

pub fn write(
    a: &Args,
    stage: &str,
    clocks: &[Clock],
    spans: &[Span],
    v4: &[Range],
    s: &[Range],
) -> Result<()> {
    let pairs = pairs(clocks, v4, s)?;
    let save = |name: &str, text: &str| {
        print!("== {name}\n{text}");
        std::fs::write(a.out.join(name), text).with_context(|| name.to_owned())
    };
    match stage {
        "count" => save("count.tsv", &counted(&pairs)?),
        "bar" => save("bar.tsv", &bar(&pairs, a.threads)?),
        "tables" => {
            let (rows, rule, lots) = tables(&pairs)?;
            save("rows.tsv", &rows)?;
            save("rule.tsv", &rule)?;
            std::fs::write(a.out.join("lots.tsv"), lots).context("lots.tsv")
        }
        "double-count" => save("count.tsv", &double::count(&pairs)?),
        "double" => {
            for (name, text) in double::run(&pairs, a.threads)? {
                save(name, &text)?;
            }
            Ok(())
        }
        "double-h642" => {
            let ranges: Vec<String> = v4.iter().map(|r| r.name.clone()).collect();
            for (name, text) in double::long_life(&pairs, a, spans, &ranges)? {
                save(name, &text)?;
            }
            Ok(())
        }
        "double-days" | "double-days-months" => {
            let ranges: Vec<String> = v4.iter().map(|r| r.name.clone()).collect();
            let full = stage == "double-days";
            for (name, text) in double::on_new_days(&pairs, a, spans, &ranges, full)? {
                save(name, &text)?;
            }
            Ok(())
        }
        "double-months" => {
            let ranges: Vec<String> = v4.iter().map(|r| r.name.clone()).collect();
            for (name, text) in double::by_month(&pairs, a, spans, &ranges)? {
                save(name, &text)?;
            }
            Ok(())
        }
        "double-dump" => {
            let ranges: Vec<String> = v4.iter().map(|r| r.name.clone()).collect();
            double::dump(&pairs, a, spans, &ranges)
        }
        "double-cap" => {
            let ranges: Vec<String> = v4.iter().map(|r| r.name.clone()).collect();
            for (name, text) in double::ceiling(&pairs, a, spans, &ranges)? {
                save(name, &text)?;
            }
            Ok(())
        }
        "double-join" => {
            let ranges: Vec<String> = v4.iter().map(|r| r.name.clone()).collect();
            for (name, text) in double::join(&pairs, a, spans, &ranges)? {
                save(name, &text)?;
            }
            Ok(())
        }
        "fast" => {
            let [rows, even, shares, curves] = fast::run(&pairs, a.threads)?;
            save("fast.tsv", &rows)?;
            save("fast-even.tsv", &even)?;
            save("fast-share.tsv", &shares)?;
            std::fs::write(a.out.join("fast-curve.tsv"), curves).context("fast-curve.tsv")
        }
        other => anyhow::bail!(
            "--sticks count|bar|tables|fast|double-count|double|double-join|double-cap|double-h642|double-months|double-days|double-days-months|double-dump, got {other}"
        ),
    }
}

#[cfg(test)]
mod tests;
