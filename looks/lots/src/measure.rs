//! A row's numbers on a range: the books of its candidate lists, the real path, the redraws of the days under the brake.

use std::borrow::Cow;
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use sitecount::DEPOSIT;

use crate::deal::{deal, Card, Path, Room, Taken, FACTORS};
use crate::roads::{Ground, Rng, DAY_MS, GRIDS, HOUR_MS};
use crate::spec::Spec;
use crate::table::{Lot, Piece, Stream, CAP};

pub const DRAWS: usize = 4_000;
/// The redraws' block, days.
const BLOCK: usize = 3;
/// Lots of one coin and side filled at most this far apart are one stick in the worst lots.
const STICK_MS: i64 = 60_000;

struct Grid<'t> {
    cards: Vec<Card<'t>>,
    blocks: Vec<Vec<usize>>,
}

/// One candidate list as the replays take it.
pub struct Book<'t> {
    grids: Vec<Grid<'t>>,
    blocks: usize,
}

#[must_use]
pub fn room(spec: &Spec) -> Room {
    Room {
        cap: spec.room,
        coin_brake: spec.coin,
        big_under: spec.under,
        brake: spec.brake,
        at_fill: spec.at_fill,
        apart: spec.apart,
        fired: spec.fired,
        part: spec.part,
    }
}

fn day_of(t: i64, first: i64, days: usize) -> usize {
    let day = (t + 4 * HOUR_MS).div_euclid(DAY_MS) - first;
    usize::try_from(day.max(0))
        .unwrap_or(0)
        .min(days.saturating_sub(1))
}

fn card<'t>(g: &Ground, spec: &Spec, l: &'t Lot) -> Card<'t> {
    let stick = l.stream != Stream::V4;
    let size = l.base();
    let cap = match l.stream {
        Stream::C => spec.caps.1,
        _ => spec.caps.0,
    };
    let at = FACTORS.map(|f| {
        // the share of the lot's full size the order is, after the ceiling
        let f = if stick && size * f > cap {
            cap / size
        } else {
            f
        };
        (f, l.pieces(size.min(CAP) * f, spec.market))
    });
    Card {
        send: l.send,
        t_in: l.fill,
        sd: l.sd,
        coin: &l.coin,
        id: g.coins.get(&l.coin).copied().unwrap_or(0),
        stick,
        size,
        at,
        big: spec
            .big
            .filter(|_| !stick)
            .map(|k| l.larger(k, spec.big_max, spec.market)),
        fired: l.stop_fired(),
        lot: l,
        market: spec.market,
    }
}

#[must_use]
pub fn book<'t>(g: &Ground, spec: &Spec, set: &[&'t Lot]) -> Book<'t> {
    let blocks = g.days.div_ceil(BLOCK).max(1);
    let grids = GRIDS
        .iter()
        .map(|&grid| {
            let mut lots: Vec<&Lot> = set.iter().copied().filter(|l| l.grid == grid).collect();
            if spec.at_fill {
                lots.sort_by(|a, b| (a.fill, &a.coin).cmp(&(b.fill, &b.coin)));
            } else {
                lots.sort_by(|a, b| {
                    (a.send, a.stream, &a.coin, a.fill).cmp(&(b.send, b.stream, &b.coin, b.fill))
                });
            }
            let cards: Vec<Card<'t>> = lots.into_iter().map(|l| card(g, spec, l)).collect();
            let mut by = vec![Vec::new(); blocks];
            for (i, c) in cards.iter().enumerate() {
                let b = (day_of(c.send, g.first, g.days) / BLOCK).min(blocks - 1);
                if let Some(v) = by.get_mut(b) {
                    v.push(i);
                }
            }
            Grid { cards, blocks: by }
        })
        .collect();
    Book { grids, blocks }
}

/// One lot the deposit took on the real path.
#[derive(Clone)]
pub struct Trade<'b> {
    pub grid: u32,
    pub coin: &'b str,
    pub sd: i8,
    pub send: i64,
    pub t_in: i64,
    pub stick: bool,
    pub size: f64,
    pub pnl: f64,
    pub pieces: Cow<'b, [Piece]>,
}

/// The real path of each grid.
#[must_use]
pub fn trades<'b>(b: &'b Book<'_>, room: &Room) -> Vec<Trade<'b>> {
    let mut out = Vec::new();
    for (g, grid) in b.grids.iter().zip(GRIDS) {
        let order = (0..g.cards.len()).map(|i| (i, 0));
        for (i, taken) in deal(room, &g.cards, order, true).took {
            let Some(c) = g.cards.get(i) else { continue };
            let (usd, pieces): (f64, Cow<'b, [Piece]>) = match taken {
                Taken::Big => {
                    let Some(big) = &c.big else { continue };
                    (big.0, Cow::Borrowed(&big.1))
                }
                Taken::At(size) => {
                    let Some(at) = c.at.get(size) else { continue };
                    (c.size * at.0, Cow::Borrowed(&at.1))
                }
                Taken::Part(usd, pieces) => (usd, Cow::Owned(pieces)),
            };
            out.push(Trade {
                grid,
                coin: c.coin,
                sd: c.sd,
                send: c.send,
                t_in: c.t_in,
                stick: c.stick,
                size: usd,
                pnl: pieces.iter().map(|p| p.pnl).sum(),
                pieces,
            });
        }
    }
    out
}

/// One redraw of the days under the brake: the largest fall of all, long, short, the mean of the grids, $.
fn redraw(b: &Book<'_>, room: &Room, draw: usize) -> [f64; 3] {
    let mut rng = Rng::new(0x5eed_b10c + u64::try_from(draw).unwrap_or(0));
    let seq: Vec<usize> = (0..b.blocks).map(|_| rng.below(b.blocks)).collect();
    let mut out = [0.0; 3];
    for g in &b.grids {
        let order = seq.iter().enumerate().flat_map(|(place, &from)| {
            let moved = (i64::try_from(place).unwrap_or(0) - i64::try_from(from).unwrap_or(0))
                * i64::try_from(BLOCK).unwrap_or(0)
                * DAY_MS;
            g.blocks
                .get(from)
                .into_iter()
                .flatten()
                .map(move |&i| (i, moved))
        });
        let d = deal(room, &g.cards, order, false);
        for (o, side) in out.iter_mut().zip(&d.sides) {
            *o += side.fall / 4.0;
        }
    }
    out
}

/// `f(0) .. f(n - 1)` on `threads`, in order.
pub fn on_threads<T: Send>(
    threads: usize,
    n: usize,
    f: impl Fn(usize) -> T + Sync,
) -> Result<Vec<T>> {
    let threads = threads.max(1);
    let f = &f;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    (w..n)
                        .step_by(threads)
                        .map(|k| (k, f(k)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow::anyhow!("a replay failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut all: Vec<(usize, T)> = parts.into_iter().flatten().collect();
    all.sort_by_key(|x| x.0);
    Ok(all.into_iter().map(|x| x.1).collect())
}

/// The bad case of each side over the books' redraws together, $: the fall one in twenty redraws exceeds.
pub fn bad(books: &[Book<'_>], room: &Room, threads: usize) -> Result<[f64; 3]> {
    let each = (DRAWS / books.len().max(1)).max(1);
    let got = on_threads(threads, each * books.len(), |d| {
        books.get(d / each).map(|b| redraw(b, room, d))
    })?;
    let mut out = [0.0; 3];
    for (side, o) in out.iter_mut().enumerate() {
        let mut v: Vec<f64> = got
            .iter()
            .flatten()
            .filter_map(|x| x.get(side).copied())
            .collect();
        v.sort_by(f64::total_cmp);
        *o = v.get(v.len() * 95 / 100).copied().context("no redraws")?;
    }
    Ok(out)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The numbers of a set of lots: a grid is one deposit, $ = the four grids / 4, the fall = the mean of the grids'.
#[derive(Clone, Copy, Default, Debug)]
pub struct Figures {
    pub usd: f64,
    pub fall: f64,
    /// the mean winning lot over the mean losing one
    pub reward: f64,
    pub lots: f64,
    pub won: f64,
}

#[must_use]
pub fn figures(v: &[Trade<'_>]) -> Figures {
    let mut out = Figures::default();
    for grid in GRIDS {
        let mut exits: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.grid == grid)
            .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
            .collect();
        exits.sort_by_key(|x| x.0);
        let mut path = Path::default();
        for (_, pnl) in exits {
            path.add(pnl);
        }
        out.fall += path.fall / 4.0;
    }
    let mean = |v: Vec<f64>| v.iter().sum::<f64>() / count(v.len().max(1));
    let win = mean(v.iter().map(|t| t.pnl).filter(|&x| x > 0.0).collect());
    let loss = mean(v.iter().map(|t| -t.pnl).filter(|&x| x > 0.0).collect());
    out.reward = win / loss.max(1e-12);
    out.usd = v.iter().map(|t| t.pnl).sum::<f64>() / 4.0;
    out.lots = count(v.len()) / 4.0;
    out.won = 100.0 * count(v.iter().filter(|t| t.pnl > 0.0).count()) / count(v.len().max(1));
    out
}

/// The year and month (`202602`) of a moment, GMT+4.
#[must_use]
pub fn month(t: i64) -> i64 {
    let (y, m, _) = civil((t + 4 * HOUR_MS).div_euclid(DAY_MS));
    y * 100 + m
}

/// (year, month, day) of a day since 1970.
#[must_use]
pub fn civil(day: i64) -> (i64, i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// One of the worst lots: a lot a stick.
#[derive(Clone, Debug)]
pub struct Worst {
    pub coin: String,
    pub sd: i8,
    pub t_in: i64,
    pub size: f64,
    pub pnl: f64,
}

#[must_use]
pub fn worst(v: &[Trade<'_>], n: usize) -> Vec<Worst> {
    let mut order: Vec<&Trade<'_>> = v.iter().collect();
    order.sort_by(|a, b| a.pnl.total_cmp(&b.pnl));
    let mut out: Vec<Worst> = Vec::new();
    for t in order {
        if out
            .iter()
            .any(|x| x.coin == t.coin && x.sd == t.sd && (x.t_in - t.t_in).abs() <= STICK_MS)
        {
            continue;
        }
        out.push(Worst {
            coin: t.coin.to_owned(),
            sd: t.sd,
            t_in: t.t_in,
            size: t.size,
            pnl: t.pnl,
        });
        if out.len() == n {
            break;
        }
    }
    out
}

/// A row's measures: the mean of the books' own. A side: all, long, short.
#[derive(Default)]
pub struct Measure {
    pub sides: [Figures; 3],
    pub months: [BTreeMap<i64, Figures>; 3],
    /// the worst five lots of the first list
    pub worst: Vec<Worst>,
}

fn add(into: &mut Figures, x: Figures, n: f64) {
    into.usd += x.usd / n;
    into.fall += x.fall / n;
    into.reward += x.reward / n;
    into.lots += x.lots / n;
    into.won += x.won / n;
}

/// The measures over lists of trades, one a book.
#[must_use]
pub fn measure(books: &[Vec<Trade<'_>>]) -> Measure {
    let mut m = Measure::default();
    let n = count(books.len().max(1));
    for (at, v) in books.iter().enumerate() {
        for ((side, months), sd) in m.sides.iter_mut().zip(&mut m.months).zip([0_i8, 1, -1]) {
            let part: Vec<Trade<'_>> = v
                .iter()
                .filter(|t| sd == 0 || t.sd == sd)
                .cloned()
                .collect();
            add(side, figures(&part), n);
            let mut by: BTreeMap<i64, Vec<Trade<'_>>> = BTreeMap::new();
            for t in part {
                by.entry(month(t.t_in)).or_default().push(t);
            }
            for (key, v) in by {
                add(months.entry(key).or_default(), figures(&v), n);
            }
        }
        if at == 0 {
            m.worst = worst(v, 5);
        }
    }
    m
}

/// What the reader prints beside a row, all sides (`rows.rs::losing_run`, `sticks.rs::ten_out`, `double.rs::without_best_coin`),
/// the money really out and the moves in which a stick and version 4 both lose.
#[derive(Default, Debug, PartialEq)]
pub struct Extra {
    /// the longest run of lots that did not win, the worst grid's, by the last exit
    pub losing_run: u32,
    /// $ without the ten best sticks: a coin and side, fills at most 60 s apart
    pub without_ten_sticks: f64,
    pub without_best_coin: f64,
    /// the most $ out at once, from the send (`judge=fill`: from the fill)
    pub most_out: f64,
    /// ms with more than the room out: a grid's sum, and the longest stretch
    pub over_ms: f64,
    pub longest_ms: i64,
    /// version 4's lots that lost beside a stick of their coin and side that lost, sent within 60 s after its fill: a grid,
    /// and the $ of both
    pub both_lose: f64,
    pub both_usd: f64,
}

/// (the most out, ms over `room`, the longest stretch over it) of one grid: a lot holds its $ from `from` to each exit.
fn money_out(v: &[&Trade<'_>], at_fill: bool, room: f64) -> (f64, i64, i64) {
    let mut moves: Vec<(i64, f64)> = Vec::new();
    for t in v {
        moves.push((if at_fill { t.t_in } else { t.send }, t.size));
        moves.extend(t.pieces.iter().map(|p| (p.t, -p.freed)));
    }
    // at one ms what leaves goes before what is sent
    moves.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut out, mut most, mut over, mut longest) = (0.0_f64, 0.0_f64, 0, 0);
    let mut since: Option<i64> = None;
    for (t, usd) in moves {
        out += usd;
        most = most.max(out);
        match since {
            None if out > room + 1e-6 => since = Some(t),
            Some(s) if out <= room + 1e-6 => {
                over += t - s;
                longest = longest.max(t - s);
                since = None;
            }
            _ => {}
        }
    }
    (most, over, longest)
}

/// (pairs, their $) of one grid.
fn both_lose(v: &[&Trade<'_>]) -> (usize, f64) {
    let mut sticks: Vec<&Trade<'_>> = v
        .iter()
        .copied()
        .filter(|t| t.stick && t.pnl < 0.0)
        .collect();
    sticks.sort_by_key(|t| t.t_in);
    let (mut pairs, mut usd) = (0, 0.0);
    for own in v.iter().filter(|t| !t.stick && t.pnl < 0.0) {
        let found = sticks.iter().position(|s| {
            s.coin == own.coin
                && s.sd == own.sd
                && own.send >= s.t_in
                && own.send - s.t_in <= STICK_MS
        });
        if let Some(at) = found {
            pairs += 1;
            usd += own.pnl + sticks.remove(at).pnl;
        }
    }
    (pairs, usd)
}

fn losing_run(v: &[Trade<'_>]) -> u32 {
    let mut longest = 0;
    for grid in GRIDS {
        let mut at: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.grid == grid)
            .map(|t| {
                let out = t.pieces.iter().map(|p| p.t).max().unwrap_or(t.t_in);
                (out, t.pnl)
            })
            .collect();
        at.sort_by_key(|x| x.0);
        let mut run = 0;
        for (_, pnl) in at {
            run = if pnl > 0.0 { 0 } else { run + 1 };
            longest = longest.max(run);
        }
    }
    longest
}

fn without_ten_sticks(v: &[Trade<'_>]) -> f64 {
    let mut order: Vec<&Trade<'_>> = v.iter().collect();
    order.sort_by(|a, b| (a.coin, a.sd, a.t_in).cmp(&(b.coin, b.sd, b.t_in)));
    let mut sticks: Vec<f64> = Vec::new();
    let mut before: Option<(&str, i8, i64)> = None;
    for t in order {
        if before.is_none_or(|(c, sd, at)| c != t.coin || sd != t.sd || t.t_in - at > STICK_MS) {
            sticks.push(0.0);
        }
        before = Some((t.coin, t.sd, t.t_in));
        if let Some(s) = sticks.last_mut() {
            *s += t.pnl;
        }
    }
    sticks.sort_by(|a, b| b.total_cmp(a));
    sticks.iter().skip(10).sum::<f64>() / 4.0
}

fn without_best_coin(v: &[Trade<'_>]) -> f64 {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for t in v {
        *by.entry(t.coin).or_default() += t.pnl;
    }
    let best = by.values().copied().fold(0.0, f64::max);
    (by.values().sum::<f64>() - best) / 4.0
}

/// The extra measures over the books of a row: the $, the ms and the pairs the mean of the books', the run, the most out and
/// the longest stretch the largest.
#[must_use]
pub fn extra(books: &[Book<'_>], room: &Room) -> Extra {
    let mut x = Extra::default();
    let n = count(books.len().max(1));
    for b in books {
        let v = trades(b, room);
        x.losing_run = x.losing_run.max(losing_run(&v));
        x.without_ten_sticks += without_ten_sticks(&v) / n;
        x.without_best_coin += without_best_coin(&v) / n;
        for grid in GRIDS {
            let part: Vec<&Trade<'_>> = v.iter().filter(|t| t.grid == grid).collect();
            let (most, over, longest) = money_out(&part, room.at_fill, room.cap);
            x.most_out = x.most_out.max(most);
            x.over_ms += f64::from(u32::try_from(over).unwrap_or(u32::MAX)) / (4.0 * n);
            x.longest_ms = x.longest_ms.max(longest);
            let (pairs, usd) = both_lose(&part);
            x.both_lose += count(pairs) / (4.0 * n);
            x.both_usd += usd / (4.0 * n);
        }
    }
    x
}

/// $ as a share of the deposit, %.
#[must_use]
pub fn pct(usd: f64) -> f64 {
    100.0 * usd / DEPOSIT
}
