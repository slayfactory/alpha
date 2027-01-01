//! A row's numbers on a range: the books of its candidate lists, the real path, the redraws of the days under the brake.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result};
use sitecount::DEPOSIT;

use crate::blows;
use crate::deal::{
    deal, Added, Beside, Card, Dealt, Path, Room, Why, BIG, CANCEL_MS, CUT, FACTORS,
};
use crate::roads::{Ground, Rng, DAY_MS, GRIDS, HOUR_MS};
use crate::spec::Spec;
use crate::table::{Lot, Piece, Stream, CAP};

pub const DRAWS: usize = 4_000;
/// The redraws' block, days.
const BLOCK: usize = 3;
/// Lots of one coin and side filled at most this far apart are one stick in the worst lots.
pub const STICK_MS: i64 = 60_000;

struct Grid<'t> {
    cards: Vec<Card<'t>>,
    blocks: Vec<Vec<usize>>,
    /// a card's days of the calendar not in the ground before it, ms
    gaps: Vec<i64>,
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
        cancel: spec.cancel,
        beside: spec.beside,
        market: spec.market,
    }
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
        lot: l,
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
        unfilled: false,
        until: l.fill,
        stop: if spec.beside == Beside::Off {
            0.0
        } else {
            g.blows.get(&blows::key(l)).map_or(0.0, |&b| blows::stop(b))
        },
    }
}

/// An order that never fills: its $ held until it is gone (a stick: its life; version 4: 1 s on a list coin, the end of its wave
/// on a still one; each and the cancel's way), no money and no lot.
fn unfilled<'t>(g: &Ground, spec: &Spec, l: &'t Lot) -> Card<'t> {
    let mut out = card(g, spec, l);
    let until = CANCEL_MS
        + match (out.stick, l.line) {
            (true, _) => l.arrive + spec.life,
            (false, false) => l.arrive + 1_000,
            (false, true) => l.fill,
        };
    for (factor, pieces) in &mut out.at {
        *pieces = vec![Piece {
            t: until,
            freed: out.size * *factor,
            pnl: 0.0,
        }];
    }
    out.big = None;
    out.unfilled = true;
    out.until = until;
    out
}

/// `rest` = the orders sent and never filled ([`Ground::unfilled`]), none unless the row is `resting=on`.
#[must_use]
pub fn book<'t>(g: &'t Ground, spec: &Spec, set: &[&'t Lot], rest: &[&'t Lot]) -> Book<'t> {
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
            let mut cards: Vec<Card<'t>> = lots.into_iter().map(|l| card(g, spec, l)).collect();
            if !rest.is_empty() {
                cards.extend(
                    rest.iter()
                        .filter(|l| l.grid == grid)
                        .map(|l| unfilled(g, spec, l)),
                );
                // stable: the lots keep their order among themselves
                cards.sort_by(|a, b| {
                    (a.send, a.lot.stream, a.coin).cmp(&(b.send, b.lot.stream, b.coin))
                });
            }
            let mut by = vec![Vec::new(); blocks];
            for (i, c) in cards.iter().enumerate() {
                let b = (g.day(c.send) / BLOCK).min(blocks - 1);
                if let Some(v) = by.get_mut(b) {
                    v.push(i);
                }
            }
            let gaps = cards.iter().map(|c| g.gap(c.send)).collect();
            Grid {
                cards,
                blocks: by,
                gaps,
            }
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
    pub t_in: i64,
    pub size: f64,
    pub pnl: f64,
    pub pieces: Cow<'b, [Piece]>,
    /// taken beside a stick
    pub beside: Option<Added>,
    /// a stick's lot: what was known at its send, and whether version 4 signalled beside it
    pub stick: Option<Sent5>,
}

/// A stick at its send, and what came after.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sent5 {
    /// its stop, %, a quarter of the blow
    pub stop: f64,
    /// of a still coin, else of the list
    pub still: bool,
    /// the blow ran on: version 4 signalled beside it
    pub ran_on: bool,
}

/// What the orders met under `resting=on`, a grid: version 4 signals with a stick resting on their coin and side, orders refused
/// (no room: filled, unfilled; the coin and side: filled, unfilled), sticks cancelled.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Rests {
    pub meets: f64,
    pub full: [f64; 2],
    pub coin: [f64; 2],
    pub cancelled: f64,
}

#[must_use]
pub fn rests(b: &Book<'_>, room: &Room) -> Rests {
    let mut out = Rests::default();
    for g in &b.grids {
        let order = (0..g.cards.len()).map(|i| (i, 0));
        let d = deal(room, &g.cards, order, true);
        out.meets += f64::from(d.meets) / 4.0;
        out.cancelled += f64::from(d.cancelled) / 4.0;
        for (i, why) in d.missed {
            let Some(c) = g.cards.get(i) else { continue };
            let by = match why {
                Why::Full => &mut out.full,
                Why::Coin => &mut out.coin,
            };
            let [filled, unfilled] = by;
            *if c.unfilled { unfilled } else { filled } += 0.25;
        }
    }
    out
}

/// The real path of each grid.
#[must_use]
pub fn trades<'b>(b: &'b Book<'_>, room: &Room) -> Vec<Trade<'b>> {
    let mut out = Vec::new();
    for (g, grid) in b.grids.iter().zip(GRIDS) {
        let order = (0..g.cards.len()).map(|i| (i, 0));
        let d = deal(room, &g.cards, order, true);
        for &(i, size) in &d.took {
            let Some(c) = g.cards.get(i) else { continue };
            let beside = d.added.get(&i).copied();
            let (usd, pieces) = if size == BIG {
                let Some(big) = &c.big else { continue };
                (big.0, Cow::from(&big.1[..]))
            } else if size == CUT {
                let Some(a) = beside else { continue };
                (a.usd, Cow::from(c.lot.pieces(a.usd, room.market)))
            } else {
                let Some(at) = c.at.get(size) else { continue };
                (c.size * at.0, Cow::from(&at.1[..]))
            };
            out.push(Trade {
                grid,
                coin: c.coin,
                sd: c.sd,
                t_in: c.t_in,
                size: usd,
                pnl: pieces.iter().map(|p| p.pnl).sum(),
                pieces,
                beside,
                stick: c.stick.then(|| Sent5 {
                    stop: c.stop,
                    still: c.lot.stream == Stream::C,
                    ran_on: d.ran_on.contains(&i),
                }),
            });
        }
    }
    out
}

/// A month of a row beside the base row's version 4 lots, $ of one deposit (the four grids / 4). The row's $ are
/// `base - coin - full + resized + gained + sticks`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Against {
    pub base: f64,
    pub row: f64,
    pub sticks: f64,
    /// the base's lots the row did not hold, their coin and side held: how many and what they made in the base
    pub coin_lots: f64,
    pub coin: f64,
    /// the same, no room
    pub full_lots: f64,
    pub full: f64,
    /// the base's lots the row held at another size (the brake): the row's $ less the base's
    pub resized: f64,
    /// version 4 lots the row held and the base did not
    pub gained: f64,
}

impl Against {
    pub fn add(&mut self, x: &Against) {
        self.base += x.base;
        self.row += x.row;
        self.sticks += x.sticks;
        self.coin_lots += x.coin_lots;
        self.coin += x.coin;
        self.full_lots += x.full_lots;
        self.full += x.full;
        self.resized += x.resized;
        self.gained += x.gained;
    }
}

/// What a row's book takes and leaves of the base's lots, by the month of the fill. Only a book of the same ground.
#[must_use]
pub fn against(
    base: &Book<'_>,
    base_room: &Room,
    row: &Book<'_>,
    room: &Room,
) -> BTreeMap<i64, Against> {
    let mut out: BTreeMap<i64, Against> = BTreeMap::new();
    for (a, b) in base.grids.iter().zip(&row.grids) {
        let order = |n: usize| (0..n).map(|i| (i, 0));
        let was = deal(base_room, &a.cards, order(a.cards.len()), true);
        let now = deal(room, &b.cards, order(b.cards.len()), true);
        let usd = |d: &Dealt, c: &Card<'_>, i: usize, size: usize| -> f64 {
            let cut;
            let pieces = if size == BIG {
                c.big.as_ref().map(|x| &x.1)
            } else if size == CUT {
                cut = d.added.get(&i).map(|a| c.lot.pieces(a.usd, room.market));
                cut.as_ref()
            } else {
                c.at.get(size).map(|x| &x.1)
            };
            pieces.map_or(0.0, |p| p.iter().map(|p| p.pnl).sum::<f64>() / 4.0)
        };
        let mut held: HashMap<*const Lot, f64> = HashMap::new();
        for &(i, size) in &now.took {
            let Some(c) = b.cards.get(i) else { continue };
            let m = out.entry(month(c.t_in)).or_default();
            let made = usd(&now, c, i, size);
            m.row += made;
            if c.stick {
                m.sticks += made;
            } else {
                held.insert(std::ptr::from_ref(c.lot), made);
            }
        }
        let why: HashMap<*const Lot, Why> = now
            .missed
            .iter()
            .filter_map(|&(i, why)| {
                b.cards
                    .get(i)
                    .map(|c| (std::ptr::from_ref::<Lot>(c.lot), why))
            })
            .collect();
        for &(i, size) in &was.took {
            let Some(c) = a.cards.get(i) else { continue };
            let made = usd(&was, c, i, size);
            let m = out.entry(month(c.t_in)).or_default();
            m.base += made;
            let key = std::ptr::from_ref::<Lot>(c.lot);
            if let Some(new) = held.remove(&key) {
                m.resized += new - made;
            } else if why.get(&key) == Some(&Why::Full) {
                m.full += made;
                m.full_lots += 0.25;
            } else {
                m.coin += made;
                m.coin_lots += 0.25;
            }
        }
        for &(i, _) in &now.took {
            let Some(c) = b.cards.get(i) else { continue };
            if let Some(made) = held.remove(&std::ptr::from_ref::<Lot>(c.lot)) {
                out.entry(month(c.t_in)).or_default().gained += made;
            }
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
                .map(move |&i| (i, moved - g.gaps.get(i).copied().unwrap_or(0)))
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

/// What the reader prints beside a row, all sides: `rows.rs::losing_run`, `sticks.rs::ten_out`, `double.rs::without_best_coin`.
#[derive(Default, Debug, PartialEq)]
pub struct Extra {
    /// the longest run of lots that did not win, the worst grid's, by the last exit
    pub losing_run: u32,
    /// $ without the ten best sticks: a coin and side, fills at most 60 s apart
    pub without_ten_sticks: f64,
    pub without_best_coin: f64,
    /// the most $ held at once
    pub most_out: f64,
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

#[must_use]
pub fn without_ten_sticks(v: &[Trade<'_>]) -> f64 {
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

/// The extra measures over the books of a row: the $ the mean of the books', the run and the most out the largest.
#[must_use]
pub fn extra(books: &[Book<'_>], room: &Room) -> Extra {
    let mut x = Extra::default();
    let n = count(books.len().max(1));
    for b in books {
        let v = trades(b, room);
        x.losing_run = x.losing_run.max(losing_run(&v));
        x.without_ten_sticks += without_ten_sticks(&v) / n;
        x.without_best_coin += without_best_coin(&v) / n;
        for g in &b.grids {
            let order = (0..g.cards.len()).map(|i| (i, 0));
            x.most_out = x.most_out.max(deal(room, &g.cards, order, false).most_out);
        }
    }
    x
}

/// $ as a share of the deposit, %.
#[must_use]
pub fn pct(usd: f64) -> f64 {
    100.0 * usd / DEPOSIT
}
