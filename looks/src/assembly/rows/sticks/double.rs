//! H-639 (`kb/task/TK-1125/double-set.md`): version 4, the set with the 3 - 5 % sticks, the coin's own brake, sticks on still
//! coins outside the list and a room of 1 000 $, all under the launch brake; beside every row version 4 with every order times k
//! at the row's bad case. Owner: «выясни как удвоить прибыль без просадки или с малой просадкой».

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};
use sitecount::brake::LAUNCH;

use super::super::super::read::Cell;
use super::super::super::site::counter_lots;
use super::super::super::{Args, Span};
use super::super::brake::gas::deal::Item;
use super::super::brake::sim::{deal_in, Dealt, Lot1, Pieces, Room, Rule, BIG};
use super::super::brake::tail::{hash, lateness, uniform, way, NEWS};
use super::super::versions::third;
use super::super::{losing_run, prepare, Prep, Row, CAP};
use super::{
    bad_case, count as n_of, day_of, paired, reward, sieved, ten_out, Blocks, Pair, Rng, DEPOSIT,
    LIFE, OUTER, UNDER as UNDER_BLOW,
};
use crate::fastturn::money::stats;
use crate::riskset::lots::HOUR_MS;
use crate::riskset::money::{taking, Piece, Trade, GRIDS};

const DRAWS: usize = 4_000;
const INNER: usize = 250;
const FOUR_HOURS: i64 = 4 * HOUR_MS;
const COIN_USD: f64 = -8.0;
const WIDE: f64 = 1_000.0;
/// The floor of c's lots a grid on February - July.
const FLOOR: f64 = 60.0;
const LIFE_DRAWS: usize = 60;
const HALF_DRAWS: usize = 200;
const WAYS: [(&str, f64); 2] = [("as in life, way 0.6", 0.6), ("as in life, way 1.5", 1.5)];
/// Sends of this many coins in one second are late to this many ms.
const CROWD: usize = 4;
const CROWD_MS: f64 = 16.0;
/// An S order this late or later does not fill.
const S_LATE: f64 = 12.0;
/// A fill this many ms after the arrival or less is in the first ms, and a fast one.
const FIRST_MS: i64 = 1;
const FAST_MS: i64 = 4;
const BLOCK: i64 = 3;
const K_MAX: f64 = 8.0;
/// No ceiling on a stick's order.
const NO_CAPS: (f64, f64) = (f64::INFINITY, f64::INFINITY);
/// The longest life of a stick's order read here (H-642's label).
const LIFE_MAX: i64 = 60;
/// The largest multiple the walked twin is looked for at (`gas/deal.rs` prices up to it).
const WALKED_MAX: f64 = 4.0;
/// The larger order goes while the fall is under this share of the deposit.
pub(super) const UNDER: f64 = 0.01;
/// Version 4 with the brake at 4 ms, $, by the range's first month.
const GATE: [(&str, f64); 2] = [("2026-02", 4_362.0), ("2026-10", 1_366.0)];
const EVENINGS: [&str; 2] = ["TACUSDT", "POWERUSDT"];

/// The lots of one flight's two cells.
struct Streams<'a> {
    flight: i64,
    v4: Vec<Prep>,
    s: Vec<Prep>,
    c: Vec<Prep>,
    /// H-642: the sticks filled after 20 ms and within [`LIFE_MAX`], and every stick's ms to the fill by its place in the cell
    s_long: Vec<Prep>,
    c_long: Vec<Prep>,
    waits: HashMap<usize, i64>,
    cell: &'a Cell,
    /// the sticks' cell
    sticks: &'a Cell,
}

mod days;
mod dump;
mod h642;
mod item6;
mod months;
mod sends;
pub(super) use days::read as on_new_days;
pub(super) use dump::write as dump;
pub(super) use h642::long_life;
pub(super) use months::read as by_month;
pub(super) use sends::write as sent_orders;

#[derive(Clone, Copy)]
struct Spec {
    name: &'static str,
    s: bool,
    c: bool,
    brake: bool,
    cap: f64,
    /// item 7: version 4's lots sent at (times, most $ of an order) under [`UNDER`]
    big: Option<(f64, f64)>,
    /// item 9: the most $ of an order of the sticks: (S, the still ones c)
    caps: (f64, f64),
    /// H-642: a stick is kept if it filled this many ms after the arrival or less
    life: i64,
    /// the plain larger order stands beside the row
    twins: bool,
}

impl Spec {
    fn room(self) -> Room {
        Room {
            cap: self.cap,
            coin_brake: self.brake.then_some((FOUR_HOURS, COIN_USD)),
            big_under: self.big.map(|_| UNDER),
        }
    }
}

const V4: Spec = Spec {
    name: "version 4",
    s: false,
    c: false,
    brake: false,
    cap: DEPOSIT,
    big: None,
    caps: NO_CAPS,
    life: LIFE,
    twins: true,
};

fn specs(with_c: bool) -> Vec<Spec> {
    let a = Spec {
        name: "a SET",
        s: true,
        ..V4
    };
    let b = Spec {
        name: "b SET + coin brake",
        brake: true,
        ..a
    };
    let c = Spec {
        name: "c b + still S",
        c: true,
        ..b
    };
    let db = Spec {
        name: "d b, room 1000",
        cap: WIDE,
        ..b
    };
    let dc = Spec {
        name: "d c, room 1000",
        cap: WIDE,
        ..c
    };
    let vb = Spec {
        name: "version 4 + coin brake",
        brake: true,
        ..V4
    };
    let mut out = vec![V4, vb, a, b, c, db, dc];
    out.retain(|x| with_c || !x.c);
    out
}

/// The sticks of the cell filled after 20 ms, within [`LIFE_MAX`]: S's by `row` = the list's, c's by the line's longs.
fn long_lots(cell: &Cell, row: &Row, still: bool) -> Result<Vec<Prep>> {
    let mut out = Vec::new();
    for mut p in prepare(cell, row, false) {
        let m = cell.study.cases.meta.get(p.at).context("meta")?;
        let kind = !still || (p.line && p.lot.sd > 0);
        if kind && m.blow_pct < UNDER_BLOW && m.wait > LIFE && m.wait <= LIFE_MAX {
            p.stick = true;
            out.push(p);
        }
    }
    Ok(out)
}

/// `stop` = the limit at the stop as the page has it; false = every stopped lot sold at the market at once.
fn streams<'a>(p: &Pair<'a>, stop: bool) -> Result<Streams<'a>> {
    let own = Row { stop, ..third() };
    let list = Row {
        still: false,
        ..own
    };
    let sieve = |row: &Row, still: bool| -> Result<Vec<Prep>> {
        let mut out = Vec::new();
        for mut x in prepare(p.s, row, false) {
            if (!still || (x.line && x.lot.sd > 0)) && sieved(p.s, x.at)? {
                x.stick = true;
                out.push(x);
            }
        }
        Ok(out)
    };
    let s = sieve(&list, false)?;
    let c = sieve(&own, true)?;
    let s_long = long_lots(p.s, &list, false)?;
    let c_long = long_lots(p.s, &own, true)?;
    let mut waits = HashMap::new();
    for x in s.iter().chain(&c).chain(&s_long).chain(&c_long) {
        let m = p.s.study.cases.meta.get(x.at).context("meta")?;
        waits.insert(x.at, m.wait);
    }
    Ok(Streams {
        flight: p.flight,
        v4: prepare(p.v4, &own, false),
        s,
        c,
        s_long,
        c_long,
        waits,
        cell: p.v4,
        sticks: p.s,
    })
}

impl Streams<'_> {
    /// The row's candidates, version 4 first.
    fn of(&self, spec: Spec) -> Vec<&Prep> {
        let mut out: Vec<&Prep> = self.v4.iter().collect();
        let lives = |p: &&Prep| self.waits.get(&p.at).is_some_and(|&w| w <= spec.life);
        if spec.s {
            out.extend(&self.s);
            out.extend(self.s_long.iter().filter(lives));
        }
        if spec.c {
            out.extend(&self.c);
            out.extend(self.c_long.iter().filter(lives));
        }
        out
    }
}

struct Ground<'a> {
    name: String,
    first: i64,
    days: usize,
    flights: Vec<Streams<'a>>,
    coins: HashMap<String, u32>,
}

impl<'a> Ground<'a> {
    fn at(&self, flight: i64) -> Result<&Streams<'a>> {
        self.flights
            .iter()
            .find(|f| f.flight == flight)
            .with_context(|| format!("{}: no {flight} ms", self.name))
    }

    fn cell(&self) -> Result<&'a Cell> {
        Ok(self.at(4)?.cell)
    }
}

fn grounds<'a>(pairs: &[Pair<'a>]) -> Result<Vec<Ground<'a>>> {
    grounds_of(pairs, true)
}

fn grounds_of<'a>(pairs: &[Pair<'a>], stop: bool) -> Result<Vec<Ground<'a>>> {
    let mut out: Vec<Ground<'a>> = Vec::new();
    for p in pairs {
        if out.iter().all(|g| g.name != p.range) {
            out.push(Ground {
                name: p.range.to_owned(),
                first: p.first,
                days: p.days,
                flights: Vec::new(),
                coins: HashMap::new(),
            });
        }
        let got = streams(p, stop)?;
        let g = out
            .iter_mut()
            .find(|g| g.name == p.range)
            .context("a range")?;
        for x in got
            .v4
            .iter()
            .chain(&got.s)
            .chain(&got.c)
            .chain(&got.s_long)
            .chain(&got.c_long)
        {
            let next = u32::try_from(g.coins.len() + 1)?;
            g.coins.entry(x.lot.coin.clone()).or_insert(next);
        }
        g.flights.push(got);
    }
    Ok(out)
}

struct Grid {
    at: Vec<usize>,
    lots: Vec<Lot1>,
    blocks: Vec<Vec<usize>>,
    /// ms a lot's time stands past its day of the redraws: a second block's gap (`double/days.rs`); empty = none
    shift: Vec<i64>,
}

/// One set of candidates as the replays take it, every order times `k`.
struct Book<'p> {
    prep: Vec<&'p Prep>,
    k: f64,
    grids: Vec<Grid>,
    blocks: usize,
}

/// The lot sent at `factor` of its size times `k`, an order never over 500 $.
fn traded(p: &Prep, k: f64, factor: f64) -> Trade<'_> {
    let size = (p.size * k).min(CAP) * factor;
    match &p.take {
        Some((price, share, quals)) => taking(&p.lot, size, *price, *share, quals.iter().copied()),
        None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
    }
}

/// Version 4's lots with their books, by (flight, place in the cell's lots).
type Items<'p> = HashMap<(i64, usize), Item<'p>>;

/// The larger order of version 4's lots in a book: (their books, times, the most $ of an order).
#[derive(Clone, Copy)]
struct Big<'i, 'p> {
    items: &'i Items<'p>,
    k: f64,
    cap: f64,
}

impl Big<'_, '_> {
    fn of(self, p: &Prep) -> Option<(f64, Pieces)> {
        if p.stick {
            return None;
        }
        let item = self.items.get(&(p.lot.flight, p.at))?;
        let priced = item.priced_under(self.k, self.cap)?;
        Some((priced.size, priced.pieces.clone()))
    }
}

fn book<'p>(g: &Ground<'_>, prep: Vec<&'p Prep>, k: f64, big: Option<Big<'_, '_>>) -> Book<'p> {
    book_under(g, prep, k, big, NO_CAPS)
}

/// [`book`] with the sticks' orders at most `caps` $ (S, c): the brake's share of the lot, then cut.
fn book_under<'p>(
    g: &Ground<'_>,
    prep: Vec<&'p Prep>,
    k: f64,
    big: Option<Big<'_, '_>>,
    caps: (f64, f64),
) -> Book<'p> {
    let blocks = g.days.div_ceil(3).max(1);
    let grids = GRIDS
        .iter()
        .map(|&grid| {
            let mut at: Vec<usize> = (0..prep.len())
                .filter(|&i| prep.get(i).is_some_and(|p| p.lot.grid == grid))
                .collect();
            at.sort_by(|&a, &b| {
                let key = |i: usize| prep.get(i).map(|p| (p.lot.t_in, p.lot.coin.as_str()));
                key(a).cmp(&key(b))
            });
            let lots: Vec<Lot1> = at
                .iter()
                .filter_map(|&i| prep.get(i))
                .map(|p| {
                    let coin = g.coins.get(&p.lot.coin).copied().unwrap_or(0);
                    Lot1 {
                        send: p.lot.send(),
                        t_in: p.lot.t_in,
                        long: p.lot.sd > 0,
                        key: coin * 2 + u32::from(p.lot.sd > 0),
                        coin,
                        stick: p.stick,
                        big: big.and_then(|b| b.of(p)),
                        size: (p.size * k).min(CAP),
                        at: [1.0, 0.5, 0.25]
                            .iter()
                            .map(|&f| {
                                // the share of the lot's full size the order is, after the ceiling
                                let order = (p.size * k).min(CAP);
                                let cap = if p.line { caps.1 } else { caps.0 };
                                let f = if p.stick && order * f > cap {
                                    cap / order
                                } else {
                                    f
                                };
                                let t = traded(p, k, f);
                                (f, t.pieces.iter().map(|x| (x.t, x.freed, x.pnl)).collect())
                            })
                            .collect(),
                    }
                })
                .collect();
            let mut by = vec![Vec::new(); blocks];
            for (i, l) in lots.iter().enumerate() {
                let day = day_of(l.send, g.first, g.days);
                let b = (day / usize::try_from(BLOCK).unwrap_or(1)).min(blocks - 1);
                if let Some(v) = by.get_mut(b) {
                    v.push(i);
                }
            }
            Grid {
                at,
                lots,
                blocks: by,
                shift: Vec::new(),
            }
        })
        .collect();
    Book {
        prep,
        k,
        grids,
        blocks,
    }
}

/// The real path of each grid.
fn real(b: &Book<'_>, room: Room) -> Vec<Dealt> {
    b.grids
        .iter()
        .map(|g| {
            let order = (0..g.lots.len()).map(|i| (i, 0));
            deal_in(&room, &g.lots, order, &Rule::At(LAUNCH), true)
        })
        .collect()
}

fn trades<'p>(b: &Book<'p>, dealt: &[Dealt]) -> Vec<Trade<'p>> {
    let mut out = Vec::new();
    for (g, d) in b.grids.iter().zip(dealt) {
        for &(i, size) in &d.took {
            if let Some(t) = trade_of(b, g, i, size) {
                out.push(t);
            }
        }
    }
    out
}

/// The lot at place `i` of the grid as it was taken at `size`.
fn trade_of<'p>(b: &Book<'p>, g: &Grid, i: usize, size: usize) -> Option<Trade<'p>> {
    let p = g.at.get(i).and_then(|&j| b.prep.get(j))?;
    let lot = g.lots.get(i)?;
    if size == BIG {
        let (usd, pieces) = lot.big.as_ref()?;
        let mut t = traded(p, 1.0, 1.0);
        let like = *t.pieces.first()?;
        t.size = *usd;
        t.pnl = pieces.iter().map(|x| x.2).sum();
        t.pieces = pieces
            .iter()
            .map(|&(at, freed, pnl)| {
                let mut x: Piece = like;
                x.t = at;
                x.freed = freed;
                x.pnl = pnl;
                x
            })
            .collect();
        return Some(t);
    }
    let factor = lot.at.get(size).map_or(1.0, |x| x.0);
    Some(traded(p, b.k, factor))
}

/// One redraw of the days under the brake: the largest fall of all, long, short, the mean of the grids.
fn redraw(b: &Book<'_>, room: Room, draw: usize) -> [f64; 3] {
    let mut rng = Rng::new(0x5eed_b10c + u64::try_from(draw).unwrap_or(0));
    let seq: Vec<usize> = (0..b.blocks).map(|_| rng.below(b.blocks)).collect();
    let mut out = [0.0; 3];
    for g in &b.grids {
        let order = seq.iter().enumerate().flat_map(|(place, &from)| {
            let moved = (i64::try_from(place).unwrap_or(0) - i64::try_from(from).unwrap_or(0))
                * BLOCK
                * alpha::wickentry::tape::DAY_MS;
            g.blocks
                .get(from)
                .into_iter()
                .flatten()
                .map(move |&i| (i, moved - g.shift.get(i).copied().unwrap_or(0)))
        });
        let d = deal_in(&room, &g.lots, order, &Rule::At(LAUNCH), false);
        for (o, side) in out.iter_mut().zip(&d.sides) {
            *o += side.fall / n_of(b.grids.len());
        }
    }
    out
}

fn on_threads<T: Send>(threads: usize, n: usize, f: impl Fn(usize) -> T + Sync) -> Result<Vec<T>> {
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

/// The bad case of each side over the books' redraws together, $.
fn bad(books: &[Book<'_>], room: Room, threads: usize) -> Result<[f64; 3]> {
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
        *o = v.get(v.len() * 95 / 100).copied().unwrap_or(f64::NAN);
    }
    Ok(out)
}

/// The money out at a time: the most, the share of the range and of the time with anything out that is over 500 $, and the
/// share of the lots sent over it.
#[derive(Clone, Copy, Default)]
struct Out500 {
    most: f64,
    range: f64,
    open: f64,
    lots: f64,
}

fn out_of(v: &[Trade<'_>], days: usize) -> Out500 {
    let mut all = Out500::default();
    let span = n_of(days) * 86_400_000.0;
    for grid in GRIDS {
        // (ms, a lot's entry, the money)
        let mut at: Vec<(i64, bool, f64)> = Vec::new();
        for t in v.iter().filter(|t| t.l.grid == grid) {
            at.push((t.l.t_in, true, t.size));
            at.extend(t.pieces.iter().map(|p| (p.t, false, -p.freed)));
        }
        at.sort_by_key(|x| (x.0, x.1));
        let (mut held, mut last) = (0.0_f64, 0_i64);
        let (mut over, mut open, mut lots, mut sent) = (0_i64, 0_i64, 0_usize, 0_usize);
        for (t, entry, money) in at {
            if held > 1e-6 {
                open += t - last;
            }
            if held > DEPOSIT + 1e-6 {
                over += t - last;
            }
            held += money;
            last = t;
            if entry {
                sent += 1;
                lots += usize::from(held > DEPOSIT + 1e-6);
                all.most = all.most.max(held);
            }
        }
        let ms = |x: i64| alpha::wickwalk::num::f64_from_i64(x);
        all.range += 100.0 * ms(over) / span / 4.0;
        all.open += 100.0 * ms(over) / ms(open).max(1.0) / 4.0;
        all.lots += 100.0 * n_of(lots) / n_of(sent.max(1)) / 4.0;
    }
    all
}

#[derive(Clone, Copy, Default)]
struct Side {
    fall: f64,
    reward: f64,
    usd: f64,
    bad: f64,
    won: f64,
    trades: f64,
    worst: f64,
    losing: u32,
    no_ten: f64,
    no_coin: f64,
    braked: f64,
}

#[derive(Default)]
struct Measure {
    sides: [Side; 3],
    months: [BTreeMap<u32, months::Month>; 3],
    out: Out500,
}

fn without_best_coin(v: &[Trade<'_>]) -> f64 {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for t in v {
        *by.entry(t.l.coin.as_str()).or_default() += t.pnl;
    }
    let best = by.values().copied().fold(0.0, f64::max);
    (by.values().sum::<f64>() - best) / 4.0
}

/// A row's measures: the mean of the books' own, the bad case over all their redraws.
fn measure(g: &Ground<'_>, books: &[Book<'_>], room: Room, threads: usize) -> Result<Measure> {
    let cases = &g.cell()?.study.cases;
    let mut m = Measure::default();
    let n = n_of(books.len().max(1));
    for b in books {
        let dealt = real(b, room);
        let v = trades(b, &dealt);
        for ((side, months), sd) in m.sides.iter_mut().zip(&mut m.months).zip([0_i8, 1, -1]) {
            let part: Vec<Trade<'_>> = v
                .iter()
                .filter(|t| sd == 0 || t.l.sd == sd)
                .cloned()
                .collect();
            let s = stats(cases, &part);
            side.fall += 100.0 * s.fall / DEPOSIT / n;
            side.reward += reward(&part) / n;
            side.usd += s.usd / n;
            side.won += s.won / n;
            side.trades += s.trades / n;
            side.worst = side.worst.min(s.worst);
            side.losing = side.losing.max(losing_run(&part));
            side.no_ten += ten_out(&part).iter().map(|t| t.pnl).sum::<f64>() / 4.0 / n;
            side.no_coin += without_best_coin(&part) / n;
            months::add(months, cases, &part, n);
            if sd == 0 {
                side.braked += n_of(dealt.iter().map(|d| d.coin_braked).sum::<usize>()) / 4.0 / n;
            }
        }
        let out = out_of(&v, g.days);
        m.out.most = m.out.most.max(out.most);
        m.out.range += out.range / n;
        m.out.open += out.open / n;
        m.out.lots += out.lots / n;
    }
    let bad = bad(books, room, threads)?;
    for (side, b) in m.sides.iter_mut().zip(bad) {
        side.bad = b;
    }
    Ok(m)
}

/// The k at which version 4's bad case equals `target`, and whether it is reached. `walked` = the lots sent at full size are
/// walked on the book (their books, the most $ of an order); else every order is times k at the stored price.
fn larger(
    g: &Ground<'_>,
    own: &[Vec<&Prep>],
    walked: Option<(&Items<'_>, f64)>,
    room: Room,
    target: f64,
    threads: usize,
) -> Result<(f64, bool)> {
    let at = |k: f64| -> Result<f64> { Ok(bad(&twin(g, own, walked, k), room, threads)?[0]) };
    let (mut low, mut high) = match walked {
        Some(_) => (0.5_f64, WALKED_MAX),
        None => (0.1_f64, K_MAX),
    };
    if at(high)? < target {
        return Ok((high, false));
    }
    for _ in 0..10 {
        let k = f64::midpoint(low, high);
        if at(k)? < target {
            low = k;
        } else {
            high = k;
        }
    }
    Ok((f64::midpoint(low, high), true))
}

/// Version 4's books of a larger order times `k`.
fn twin<'p>(
    g: &Ground<'_>,
    own: &[Vec<&'p Prep>],
    walked: Option<(&Items<'_>, f64)>,
    k: f64,
) -> Vec<Book<'p>> {
    own.iter()
        .map(|p| match walked {
            Some((items, cap)) => book(g, p.clone(), 1.0, Some(Big { items, k, cap })),
            None => book(g, p.clone(), k, None),
        })
        .collect()
}

/// The share of paired redraws of the days in which the row's $ per $ of bad case is above the larger order's.
fn share(g: &Ground<'_>, base: &[Book<'_>], base_room: Room, set: &[Book<'_>], room: Room) -> f64 {
    let n = set.len().max(1);
    let outer = (OUTER / n).max(1);
    let mut sum = 0.0;
    for (a, b) in base.iter().zip(set) {
        let (x, y) = (real(a, base_room), real(b, room));
        sum += paired(
            &Blocks::new(&trades(a, &x), g.first, g.days),
            &Blocks::new(&trades(b, &y), g.first, g.days),
            g.days,
            outer,
            INNER,
        );
    }
    sum / n_of(n)
}

const HEAD: &str = "range\troad\trow\tk\tside\tfall_pct\trisk_reward\tusd\tbad_case_pct\tusd_per_bad\twon\ttrades\tworst\tlosing_run\twithout_ten_sticks_usd\twithout_best_coin_usd\tmost_out\tover500_range_pct\tover500_open_pct\tlots_over500_pct\tcoin_braked\tpaired_over_larger_pct\tmonths (m:usd:fall_usd:risk_reward:lots:won_pct, by the entry)\n";

struct Line<'a> {
    range: &'a str,
    road: &'a str,
    row: &'a str,
    k: f64,
    paired: Option<f64>,
}

fn put(out: &mut String, l: &Line<'_>, m: &Measure) {
    let done = out.len();
    for ((s, side), by_month) in m.sides.iter().zip(["all", "long", "short"]).zip(&m.months) {
        let months: Vec<String> = by_month
            .iter()
            .map(|(key, m)| {
                format!(
                    "{}:{:.0}:{:.1}:{:.2}:{:.0}:{:.1}",
                    key % 100,
                    m.usd,
                    m.fall,
                    m.reward,
                    m.lots,
                    m.won
                )
            })
            .collect();
        let paired = l
            .paired
            .filter(|_| side == "all")
            .map_or_else(|| "-".to_owned(), |x| format!("{:.1}", 100.0 * x));
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{:.3}\t{side}\t{:.2}\t{:.2}\t{:.0}\t{:.2}\t{:.1}\t{:.1}\t{:.0}\t{:.1}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.4}\t{:.2}\t{:.2}\t{:.1}\t{paired}\t{}",
            l.range,
            l.road,
            l.row,
            l.k,
            s.fall,
            s.reward,
            s.usd,
            100.0 * s.bad / DEPOSIT,
            s.usd / s.bad.max(1e-9),
            s.won,
            s.trades,
            s.worst,
            s.losing,
            s.no_ten,
            s.no_coin,
            m.out.most,
            m.out.range,
            m.out.open,
            m.out.lots,
            s.braked,
            months.join(" ")
        );
    }
    // also to the log at once: a run that dies later has said its rows
    print!(
        "row\t{}",
        out.get(done..)
            .and_then(|x| x.split_inclusive('\n').next())
            .unwrap_or("")
    );
}

/// One row on one road, then the larger orders at its bad case. `set` and `own` hold the row's and version 4's candidates, a
/// list a draw; `items` = version 4's books, for a row with a larger order of its own.
#[allow(clippy::too_many_arguments)]
fn pair_of(
    out: &mut String,
    g: &Ground<'_>,
    road: &str,
    spec: Spec,
    set: &[Vec<&Prep>],
    own: &[Vec<&Prep>],
    items: Option<&Items<'_>>,
    threads: usize,
) -> Result<()> {
    let room = spec.room();
    let big = match (spec.big, items) {
        (Some((k, cap)), Some(items)) => Some(Big { items, k, cap }),
        (Some(_), None) => anyhow::bail!("{}: no books for the larger order", spec.name),
        (None, _) => None,
    };
    let books: Vec<Book<'_>> = set
        .iter()
        .map(|p| book_under(g, p.clone(), 1.0, big, spec.caps))
        .collect();
    let m = measure(g, &books, room, threads)?;
    let target = m.sides[0].bad;
    if spec.name == V4.name || !spec.twins {
        put(
            out,
            &Line {
                range: &g.name,
                road,
                row: spec.name,
                k: spec.big.map_or(1.0, |x| x.0),
                paired: None,
            },
            &m,
        );
        return Ok(());
    }
    // the plain larger order has the row's room and no coin brake; beside a row with a larger order of its own, also the one
    // walked on the book; d of the first tables also against 500 $ of room
    let stored = |cap| Room {
        cap,
        coin_brake: None,
        big_under: None,
    };
    let mut twins = vec![("", stored(spec.cap), None)];
    if let Some(big) = big {
        let walked = Room {
            big_under: Some(f64::INFINITY),
            ..stored(spec.cap)
        };
        twins.push((", walked", walked, Some((big.items, big.cap))));
    } else if spec.cap > DEPOSIT && items.is_none() {
        twins.push((", room 500", stored(DEPOSIT), None));
    }
    let mut shares = Vec::new();
    for (tag, plain, walked) in twins {
        let (k, reached) = larger(g, own, walked, plain, target, threads)?;
        let base = twin(g, own, walked, k);
        ensure!(
            base.len() == books.len(),
            "{}: the draws of the two do not pair",
            g.name
        );
        let sh = share(g, &base, plain, &books, room);
        shares.push(sh);
        let name = format!(
            "{}: larger order{tag}{}",
            spec.name,
            if reached {
                ""
            } else {
                " (bad case not reached)"
            }
        );
        let bm = measure(g, &base, plain, threads)?;
        put(
            out,
            &Line {
                range: &g.name,
                road,
                row: &name,
                k,
                // the row's share over this larger order
                paired: Some(sh),
            },
            &bm,
        );
    }
    // a row with a larger order of its own is read against the walked one
    let paired = if big.is_some() {
        shares.last()
    } else {
        shares.first()
    };
    put(
        out,
        &Line {
            range: &g.name,
            road,
            row: spec.name,
            k: spec.big.map_or(1.0, |x| x.0),
            paired: paired.copied(),
        },
        &m,
    );
    Ok(())
}

/// The delay of the second of sending in one draw of «as in life», ms.
fn delay(g: &Ground<'_>, draw: usize, second: i64, way_ms: f64, crowded: bool) -> Result<f64> {
    if crowded {
        return Ok(CROWD_MS);
    }
    let table = if g.name.starts_with("2026-02") {
        NEWS[1].1
    } else {
        NEWS[0].1
    };
    let at = |salt: u64| -> f64 {
        uniform(&[
            u64::try_from(draw).unwrap_or(0),
            u64::try_from(second).unwrap_or(0),
            hash(&g.name),
            salt,
        ])
    };
    Ok(lateness(&table, at(1)) + way(way_ms, at(2), at(3)))
}

/// The engine's cell a delay is served by.
fn cell_of(delay: f64, chance: f64) -> i64 {
    let ms = delay.floor();
    if ms < 4.0 {
        3
    } else if ms < 5.0 {
        4
    } else if ms < 6.0 {
        if chance < 0.5 {
            4
        } else {
            6
        }
    } else if ms < 7.0 {
        6
    } else if ms < 8.0 {
        if chance < 0.5 {
            6
        } else {
            8
        }
    } else {
        8
    }
}

/// The seconds in which sends on four coins and more were made (by the 4 ms lots of every stream).
fn crowded(g: &Ground<'_>) -> Result<HashSet<i64>> {
    let f = g.at(4)?;
    let mut by: HashMap<i64, HashSet<&str>> = HashMap::new();
    for p in f.v4.iter().chain(&f.s).chain(&f.c) {
        by.entry(p.lot.send().div_euclid(1_000))
            .or_default()
            .insert(p.lot.coin.as_str());
    }
    Ok(by
        .into_iter()
        .filter(|x| x.1.len() >= CROWD)
        .map(|x| x.0)
        .collect())
}

/// The row's candidates in one draw of «as in life».
fn life<'g>(
    g: &'g Ground<'_>,
    spec: Spec,
    draw: usize,
    way_ms: f64,
    crowd: &HashSet<i64>,
) -> Result<Vec<&'g Prep>> {
    let mut out = Vec::new();
    for flight in [3_i64, 4, 6, 8] {
        for p in g.at(flight)?.of(spec) {
            let second = p.lot.send().div_euclid(1_000);
            let d = delay(g, draw, second, way_ms, crowd.contains(&second))?;
            if p.stick && d >= S_LATE {
                continue;
            }
            let chance = uniform(&[
                u64::try_from(draw).unwrap_or(0),
                u64::try_from(second).unwrap_or(0),
                hash(&g.name),
                4,
            ]);
            if cell_of(d, chance) == flight {
                out.push(p);
            }
        }
    }
    Ok(out)
}

fn without_first(prep: Vec<&Prep>) -> Vec<&Prep> {
    prep.into_iter()
        .filter(|p| p.lot.t_in - p.lot.t_arrive > FIRST_MS)
        .collect()
}

/// The candidates with half of each grid's fast winners missed, drawn at random.
fn half_missed<'p>(prep: &[&'p Prep], draw: usize) -> Vec<&'p Prep> {
    let mut rng = Rng::new(0x5eed_0000 + u64::try_from(draw).unwrap_or(0));
    let mut gone = vec![false; prep.len()];
    for grid in GRIDS {
        let mut left: Vec<usize> = (0..prep.len())
            .filter(|&i| {
                prep.get(i).is_some_and(|p| {
                    p.lot.grid == grid
                        && p.lot.t_in - p.lot.t_arrive <= FAST_MS
                        && traded(p, 1.0, 1.0).pnl > 0.0
                })
            })
            .collect();
        for _ in 0..left.len().div_ceil(2) {
            let i = left.swap_remove(rng.below(left.len()));
            if let Some(x) = gone.get_mut(i) {
                *x = true;
            }
        }
    }
    prep.iter()
        .zip(gone)
        .filter(|x| !x.1)
        .map(|x| *x.0)
        .collect()
}

fn gate(g: &Ground<'_>, threads: usize) -> Result<()> {
    let books = vec![book(g, g.at(4)?.of(V4), 1.0, None)];
    let m = measure(g, &books, V4.room(), threads)?;
    // a range with no written $ (the days of В-402) is gated by its lots instead: `double-days.md`
    let Some(&(_, asked)) = GATE.iter().find(|x| g.name.starts_with(x.0)) else {
        println!("gate\t{}\tno asked $ for this range", g.name);
        return Ok(());
    };
    let made = m.sides[0].usd;
    println!(
        "gate\t{}\tversion 4 {made:.0} $ (asked {asked}), bad case {:.2} %",
        g.name,
        100.0 * m.sides[0].bad / DEPOSIT
    );
    ensure!(
        (made - asked).abs() < 1.0,
        "{}: version 4 makes {made:.2} $, asked {asked}",
        g.name
    );
    Ok(())
}

/// c's lots a grid on the range's 4 ms, the figure the floor is read on.
fn c_count(g: &Ground<'_>) -> Result<f64> {
    Ok(n_of(g.at(4)?.c.len()) / 4.0)
}

/// The counts of c before any $: lots a grid by month and side, and on a coin and minute where SET has a lot.
pub(super) fn count(pairs: &[Pair<'_>]) -> Result<String> {
    let mut out = String::from("range\tclass\tname\tlots_a_grid\n");
    for g in grounds(pairs)? {
        let f = g.at(4)?;
        let taken: HashSet<(u32, &str, i64)> =
            f.v4.iter()
                .chain(&f.s)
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
        for x in &f.c {
            let l = &x.lot;
            add("all", "c".into());
            let month = chrono::DateTime::from_timestamp_millis(l.t_in + 4 * HOUR_MS)
                .context("time")?
                .format("%m")
                .to_string();
            add("month", month);
            add("side", if l.sd > 0 { "long" } else { "short" }.into());
            add("coin", l.coin.clone());
            if taken.contains(&(l.grid, l.coin.as_str(), l.t_in.div_euclid(60_000))) {
                add("within", "on a coin and minute of SET".into());
            }
        }
        for ((class, name), n) in by {
            let _ = writeln!(out, "{}\t{class}\t{name}\t{:.2}", g.name, n_of(n) / 4.0);
        }
        let _ = writeln!(
            out,
            "{}\tall\tSET: version 4\t{:.2}",
            g.name,
            n_of(f.v4.len()) / 4.0
        );
        let _ = writeln!(out, "{}\tall\tSET: S\t{:.2}", g.name, n_of(f.s.len()) / 4.0);
    }
    Ok(out)
}

fn fixed(
    out: &mut String,
    g: &Ground<'_>,
    flight: i64,
    specs: &[Spec],
    items: Option<&Items<'_>>,
    threads: usize,
) -> Result<()> {
    let road = format!("{flight} ms");
    let f = g.at(flight)?;
    let own = vec![f.of(V4)];
    for &spec in specs {
        pair_of(out, g, &road, spec, &[f.of(spec)], &own, items, threads)?;
        println!("done\t{}\t{road}\t{}", g.name, spec.name);
    }
    Ok(())
}

fn lived(
    out: &mut String,
    g: &Ground<'_>,
    specs: &[Spec],
    items: Option<&Items<'_>>,
    ways: &[(&str, f64)],
    threads: usize,
) -> Result<()> {
    let crowd = crowded(g)?;
    for &(road, way_ms) in ways {
        let own = (0..LIFE_DRAWS)
            .map(|d| life(g, V4, d, way_ms, &crowd))
            .collect::<Result<Vec<_>>>()?;
        for &spec in specs {
            let set = (0..LIFE_DRAWS)
                .map(|d| life(g, spec, d, way_ms, &crowd))
                .collect::<Result<Vec<_>>>()?;
            pair_of(out, g, road, spec, &set, &own, items, threads)?;
            println!("done\t{}\t{road}\t{}", g.name, spec.name);
        }
    }
    Ok(())
}

/// The two stresses of the fast fills at 4 ms; no larger order beside.
fn stressed(
    out: &mut String,
    g: &Ground<'_>,
    specs: &[Spec],
    items: Option<&Items<'_>>,
    threads: usize,
) -> Result<()> {
    let f = g.at(4)?;
    for &spec in specs {
        let all = f.of(spec);
        for (road, sets) in [
            (
                "4 ms, fills of the first ms missed",
                vec![without_first(all.clone())],
            ),
            (
                "4 ms, half of the fast winners missed",
                (0..HALF_DRAWS).map(|d| half_missed(&all, d)).collect(),
            ),
        ] {
            let big = spec
                .big
                .zip(items)
                .map(|((k, cap), items)| Big { items, k, cap });
            let books: Vec<Book<'_>> = sets
                .into_iter()
                .map(|p| book_under(g, p, 1.0, big, spec.caps))
                .collect();
            let m = measure(g, &books, spec.room(), threads)?;
            put(
                out,
                &Line {
                    range: &g.name,
                    road,
                    row: spec.name,
                    k: 1.0,
                    paired: None,
                },
                &m,
            );
        }
        println!("done\t{}\tstress\t{}", g.name, spec.name);
    }
    Ok(())
}

/// b's two evenings taken out, and the bad case beside as `sticks` counted it (no brake redrawn), for the record.
fn evenings(out: &mut String, g: &Ground<'_>, specs: &[Spec], threads: usize) -> Result<()> {
    let f = g.at(4)?;
    for &spec in specs.iter().filter(|x| !x.c && x.cap <= DEPOSIT) {
        let mut prep = f.of(spec);
        prep.retain(|p| !EVENINGS.contains(&p.lot.coin.as_str()));
        let books = vec![book(g, prep, 1.0, None)];
        let m = measure(g, &books, spec.room(), threads)?;
        put(
            out,
            &Line {
                range: &g.name,
                road: "4 ms, without TACUSDT and POWERUSDT",
                row: spec.name,
                k: 1.0,
                paired: None,
            },
            &m,
        );
        if let Some(b) = books.first() {
            let v = trades(b, &real(b, spec.room()));
            println!(
                "frozen\t{}\t{}\tbad case with the brake's decisions held {:.2} %",
                g.name,
                spec.name,
                100.0 * bad_case(&v, g.first, g.days) / DEPOSIT
            );
        }
    }
    Ok(())
}

pub(super) fn run(pairs: &[Pair<'_>], threads: usize) -> Result<Vec<(&'static str, String)>> {
    let grounds = grounds(pairs)?;
    // October - December run alone takes c: it was counted over the floor on February - July before any $
    let with_c = grounds
        .iter()
        .find(|g| g.name.starts_with("2026-02"))
        .map(c_count)
        .transpose()?
        .is_none_or(|n| n >= FLOOR);
    println!(
        "c\t{}",
        if with_c {
            "kept"
        } else {
            "under the floor, left out"
        }
    );
    let specs = specs(with_c);
    for g in &grounds {
        gate(g, threads)?;
    }
    // with the 4 ms cells alone (the stored lots): the rows and the stresses; with the 3, 6 and 8 ms cells: the other roads
    if grounds.iter().all(|g| g.at(3).is_ok()) {
        let mut roads = HEAD.to_owned();
        for g in &grounds {
            fixed(&mut roads, g, 3, &specs, None, threads)?;
            lived(&mut roads, g, &specs, None, &WAYS, threads)?;
        }
        return Ok(vec![("double-roads.tsv", roads)]);
    }
    let mut rows = HEAD.to_owned();
    for g in &grounds {
        fixed(&mut rows, g, 4, &specs, None, threads)?;
    }
    let mut stress = HEAD.to_owned();
    for g in &grounds {
        stressed(&mut stress, g, &specs, None, threads)?;
        evenings(&mut stress, g, &specs, threads)?;
    }
    Ok(vec![
        ("double-rows.tsv", rows),
        ("double-stress.tsv", stress),
    ])
}

/// Items 6 - 8: the rows of the joined cell (`double-set.md`, item 7).
fn joined() -> Vec<Spec> {
    let dc = Spec {
        name: "d c, room 1000",
        s: true,
        c: true,
        brake: true,
        cap: WIDE,
        big: None,
        caps: NO_CAPS,
        life: LIFE,
        twins: true,
    };
    let free = Spec {
        name: "d c no coin brake, room 1000",
        brake: false,
        ..dc
    };
    let own = |name, cap| Spec {
        name,
        cap: WIDE,
        big: Some((2.0, cap)),
        ..V4
    };
    let e = Spec {
        name: "e d c + k 2",
        big: Some((2.0, CAP)),
        ..dc
    };
    vec![
        V4,
        own("version 4 + k 2", CAP),
        own("version 4 + k 2, no ceiling", f64::INFINITY),
        dc,
        free,
        e,
        Spec {
            name: "f d c no coin brake + k 2",
            brake: false,
            ..e
        },
        Spec {
            name: "g d c + k 1.5",
            big: Some((1.5, CAP)),
            ..e
        },
        Spec {
            name: "h d c no coin brake + k 1.5",
            brake: false,
            big: Some((1.5, CAP)),
            ..e
        },
        Spec {
            name: "e, no ceiling",
            big: Some((2.0, f64::INFINITY)),
            ..e
        },
    ]
}

type Books4 = HashMap<(u32, String, i8, i64), sitecount::count::Lot>;

/// Version 4's books of every flight of a range.
fn books_of(
    g: &Ground<'_>,
    a: &Args,
    span: &Span,
    quotes: &std::path::Path,
) -> Result<Vec<(i64, Books4)>> {
    let mut out = Vec::new();
    for f in &g.flights {
        let (coins, orders) = counter_lots(a, span, f.cell, &third(), quotes, f.cell.id)?;
        let books: Books4 = orders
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
            .collect();
        out.push((f.flight, books));
    }
    Ok(out)
}

fn items_of<'p>(g: &'p Ground<'_>, books: &[(i64, Books4)]) -> Result<Items<'p>> {
    let mut out = Items::new();
    for f in &g.flights {
        let of = books
            .iter()
            .find(|x| x.0 == f.flight)
            .with_context(|| format!("{}: no books of {} ms", g.name, f.flight))?;
        let mut blind = 0_usize;
        for p in &f.v4 {
            ensure!(
                p.lot.flight == f.flight,
                "{}: a lot of another flight",
                g.name
            );
            let found =
                of.1.get(&(p.lot.grid, p.lot.coin.clone(), p.lot.sd, p.lot.t_in))
                    .cloned();
            blind += usize::from(
                found
                    .as_ref()
                    .and_then(|b| b.body.as_ref())
                    .is_none_or(|b| b.exit.is_none()),
            );
            out.insert((f.flight, p.at), Item::new(p, found));
        }
        println!(
            "books\t{}\t{} ms\t{} lots of version 4, {blind} with no book picture",
            g.name,
            f.flight,
            f.v4.len()
        );
    }
    Ok(out)
}

/// The join (items 6 - 8): the rows of item 7 on every road, one range a run, and what item 6 asks of the sticks' lots.
pub(super) fn join(
    pairs: &[Pair<'_>],
    a: &Args,
    spans: &[Span],
    ranges: &[String],
) -> Result<Vec<(&'static str, String)>> {
    let threads = a.threads;
    let grounds = grounds(pairs)?;
    let specs = joined();
    for g in &grounds {
        gate(g, threads)?;
    }
    let mut rows = HEAD.to_owned();
    let mut stress = HEAD.to_owned();
    let mut roads = HEAD.to_owned();
    let mut labels = HEAD.to_owned();
    let mut six = String::from("range\tclass\troad\trow\tfields\n");
    for g in &grounds {
        let at = ranges
            .iter()
            .position(|r| *r == g.name)
            .with_context(|| format!("{}: no range", g.name))?;
        let span = spans.get(at).context("a span")?;
        let quotes = a.quotes.get(at).context("--quotes: one to each --range")?;
        let books = books_of(g, a, span, quotes)?;
        let items = items_of(g, &books)?;
        item6::read(&mut six, &mut labels, g, threads)?;
        let save = |name: &str, text: &str| {
            std::fs::write(a.out.join(name), text).with_context(|| name.to_owned())
        };
        save("item6.tsv", &six)?;
        save("item6-rows.tsv", &labels)?;
        fixed(&mut rows, g, 4, &specs, Some(&items), threads)?;
        save("join-rows.tsv", &rows)?;
        stressed(&mut stress, g, &specs, Some(&items), threads)?;
        save("join-stress.tsv", &stress)?;
        fixed(&mut roads, g, 3, &specs, Some(&items), threads)?;
        save("join-roads.tsv", &roads)?;
        lived(&mut roads, g, &specs, Some(&items), &WAYS, threads)?;
        save("join-roads.tsv", &roads)?;
    }
    Ok(vec![
        ("join-rows.tsv", rows),
        ("join-stress.tsv", stress),
        ("join-roads.tsv", roads),
        ("item6.tsv", six),
        ("item6-rows.tsv", labels),
    ])
}

/// Item 9: f with a ceiling on the sticks' orders, one range a run; beside them the five worst lots of version 4, f and both.
pub(super) fn ceiling(
    pairs: &[Pair<'_>],
    a: &Args,
    spans: &[Span],
    ranges: &[String],
) -> Result<Vec<(&'static str, String)>> {
    let threads = a.threads;
    let grounds = grounds(pairs)?;
    let f = joined()
        .into_iter()
        .find(|x| x.name.starts_with("f "))
        .context("row f")?;
    let capped = [
        Spec {
            name: "f, sticks at most 300 $",
            caps: (300.0, 300.0),
            ..f
        },
        Spec {
            name: "f, sticks at most 250 $",
            caps: (250.0, 250.0),
            ..f
        },
    ];
    for g in &grounds {
        gate(g, threads)?;
    }
    let mut rows = HEAD.to_owned();
    let mut stress = HEAD.to_owned();
    let mut roads = HEAD.to_owned();
    let mut worst = String::from("range\troad\trow\tplace\tfields\n");
    for g in &grounds {
        let at = ranges
            .iter()
            .position(|r| *r == g.name)
            .with_context(|| format!("{}: no range", g.name))?;
        let span = spans.get(at).context("a span")?;
        let quotes = a.quotes.get(at).context("--quotes: one to each --range")?;
        let books = books_of(g, a, span, quotes)?;
        let items = items_of(g, &books)?;
        let save = |name: &str, text: &str| {
            std::fs::write(a.out.join(name), text).with_context(|| name.to_owned())
        };
        item6::worst(&mut worst, g, &[V4, f, capped[0], capped[1]], &items)?;
        save("cap-worst.tsv", &worst)?;
        fixed(&mut rows, g, 4, &capped, Some(&items), threads)?;
        save("cap-rows.tsv", &rows)?;
        stressed(&mut stress, g, &capped, Some(&items), threads)?;
        save("cap-stress.tsv", &stress)?;
        fixed(&mut roads, g, 3, &capped, Some(&items), threads)?;
        save("cap-roads.tsv", &roads)?;
        lived(&mut roads, g, &capped, Some(&items), &WAYS, threads)?;
        save("cap-roads.tsv", &roads)?;
    }
    Ok(vec![
        ("cap-rows.tsv", rows),
        ("cap-stress.tsv", stress),
        ("cap-roads.tsv", roads),
        ("cap-worst.tsv", worst),
    ])
}

#[cfg(test)]
mod tests;
