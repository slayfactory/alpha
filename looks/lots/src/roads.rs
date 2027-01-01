//! Which lots of a range are a row's candidates: its streams and life, the road's flights and the stresses.

use std::collections::{BTreeMap, HashMap, HashSet};

use std::sync::Arc;

use anyhow::{ensure, Context, Result};

use crate::blows::Blows;
use crate::spec::{Busy, Spec};
use crate::table::{Lot, Sends, Stream, Table};

pub const HOUR_MS: i64 = 3_600_000;
const MINUTE_MS: i64 = 60_000;
pub const DAY_MS: i64 = 86_400_000;
pub const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// The draws of «as in life» and of «a share of the fast winners missed».
pub const LIFE_DRAWS: usize = 60;
pub const HALF_DRAWS: usize = 200;
/// The life of a stick's order of the run, ms: longer ones come after these in the candidates.
const LIFE: i64 = 20;
/// Sends of this many coins in one second are late to this many ms.
const CROWD: usize = 4;
const CROWD_MS: f64 = 16.0;
/// A stick's order this late or later does not fill.
const S_LATE: f64 = 12.0;
/// A fill this many ms after the arrival or less is a fast one.
const FAST_MS: i64 = 4;
/// The news' lateness, ms, at these shares of the sends: autumn, February - July.
const SHARES: [f64; 8] = [0.0, 0.05, 0.25, 0.5, 0.75, 0.9, 0.99, 1.0];
const AUTUMN: [f64; 8] = [2.0, 2.4, 3.0, 3.3, 4.0, 7.2, 11.0, 14.0];
const FEB_JUL: [f64; 8] = [1.8, 2.4, 2.9, 3.7, 4.6, 6.0, 27.2, 40.0];
/// The normal's 90th percentile: a way's one in ten over twice the middle.
const Z90: f64 = 1.281_551_565_5;

pub struct Rng(u64);

impl Rng {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// A number of `[0, 1)` fixed by its parts.
fn uniform(parts: &[u64]) -> f64 {
    let h = parts.iter().fold(0, |h, &p| mix(h ^ p));
    f64::from(u32::try_from(h >> 34).unwrap_or(0)) / f64::from(1_u32 << 30)
}

fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The value at share `u`, straight between the table's own points.
fn lateness(table: &[f64; 8], u: f64) -> f64 {
    for (s, v) in SHARES.windows(2).zip(table.windows(2)) {
        if let ([a, b], [x, y]) = (s, v) {
            if u <= *b {
                return x + (y - x) * (u - a) / (b - a);
            }
        }
    }
    table.last().copied().unwrap_or(0.0)
}

fn way(middle: f64, u: f64, v: f64) -> f64 {
    if middle <= 0.0 {
        return 0.0;
    }
    let z = (-2.0 * (1.0 - u).ln()).sqrt() * (std::f64::consts::TAU * v).cos();
    middle * (std::f64::consts::LN_2 / Z90 * z).exp()
}

/// The engine's flight a delay is served by.
fn flight_of(delay: f64, chance: f64) -> i64 {
    let ms = delay.floor();
    let low = chance < 0.5;
    match ms {
        x if x < 4.0 => 3,
        x if x < 5.0 => 4,
        x if x < 6.0 => {
            if low {
                4
            } else {
                6
            }
        }
        x if x < 7.0 || (x < 8.0 && low) => 6,
        _ => 8,
    }
}

/// One range's place inside a ground.
#[derive(Clone, Debug)]
pub struct Part {
    pub first: i64,
    pub days: usize,
    pub name: String,
}

/// One range with its tables by flight, or several ranges joined on one deposit.
pub struct Ground {
    pub name: String,
    pub first: i64,
    pub days: usize,
    pub flights: BTreeMap<i64, Table>,
    /// the coins' numbers
    pub coins: HashMap<String, u32>,
    /// the ranges inside, in the order of their days
    pub parts: Vec<Part>,
    /// every order sent, by flight, each as a lot that ends flat ([`crate::table::Sent::as_lot`]); empty without `sends-` tables
    pub sent: BTreeMap<i64, Vec<Lot>>,
    /// whether each order of `sent` filled, by the same places
    pub filled: BTreeMap<i64, Vec<bool>>,
    /// the orders' blows, for the rows with `beside=`; empty where no order list was read
    pub blows: Arc<Blows>,
}

impl Ground {
    /// The tables grouped by range, the ranges in the order of their first day.
    pub fn of(tables: Vec<Table>) -> Result<Vec<Ground>> {
        let mut out: Vec<Ground> = Vec::new();
        for t in tables {
            let at = out.iter().position(|g| g.name == t.ground);
            let at = if let Some(at) = at {
                at
            } else {
                out.push(Ground {
                    name: t.ground.clone(),
                    first: t.first,
                    days: t.days,
                    flights: BTreeMap::new(),
                    coins: HashMap::new(),
                    sent: BTreeMap::new(),
                    filled: BTreeMap::new(),
                    blows: Arc::default(),
                    parts: vec![Part {
                        first: t.first,
                        days: t.days,
                        name: t.ground.clone(),
                    }],
                });
                out.len() - 1
            };
            let g = out.get_mut(at).context("a range")?;
            anyhow::ensure!(
                (g.first, g.days) == (t.first, t.days),
                "{}: tables of other days",
                g.name
            );
            for l in &t.lots {
                let next = u32::try_from(g.coins.len() + 1)?;
                g.coins.entry(l.coin.clone()).or_insert(next);
            }
            anyhow::ensure!(
                g.flights.insert(t.flight, t).is_none(),
                "{}: a flight twice",
                g.name
            );
        }
        out.sort_by_key(|g| g.first);
        Ok(out)
    }

    /// The tables of sent orders, each to its range.
    pub fn with_sends(grounds: &mut [Ground], sends: Vec<Sends>) -> Result<()> {
        for s in sends {
            let g = grounds
                .iter_mut()
                .find(|g| g.name == s.ground)
                .with_context(|| {
                    format!("{}: sent orders of a range without its lots", s.ground)
                })?;
            anyhow::ensure!(
                g.flights.contains_key(&s.flight),
                "{}: sent orders of {} ms without its lots",
                g.name,
                s.flight
            );
            for o in &s.orders {
                let next = u32::try_from(g.coins.len() + 1)?;
                g.coins.entry(o.coin.clone()).or_insert(next);
            }
            let lots = s.orders.iter().map(crate::table::Sent::as_lot).collect();
            g.filled
                .insert(s.flight, s.orders.iter().map(|o| o.filled).collect());
            anyhow::ensure!(
                g.sent.insert(s.flight, lots).is_none(),
                "{}: sent orders of a flight twice",
                g.name
            );
        }
        Ok(())
    }

    /// The orders of a row that hold the deposit without ever being lots of it: every order sent by its streams that is not one
    /// of `taken`, its candidates. What the row leaves out (`cut=`, `blind=drop`) takes its order with it: a lot gone by either
    /// is no unfilled order instead, and `cut=` takes the orders sent on its days too. A never-filled order carries no mark of
    /// the book and stays.
    pub fn unfilled<'g>(&'g self, spec: &Spec, taken: &[&Lot]) -> Result<Vec<&'g Lot>> {
        let crate::spec::Road::Ms(flight) = spec.road else {
            anyhow::bail!("resting=on on a flight only");
        };
        let sent = self.sent.get(&flight).with_context(|| {
            format!(
                "{}: resting=on and no sends- table of {flight} ms",
                self.name
            )
        })?;
        let key = |l: &Lot| (l.stream, l.grid, l.arrive, l.sd);
        let mut filled: HashMap<_, Vec<&str>> = HashMap::new();
        for l in taken {
            filled.entry(key(l)).or_default().push(l.coin.as_str());
        }
        let cut = |t: i64| spec.cut.contains(&t.div_euclid(DAY_MS));
        if !spec.cut.is_empty() || spec.blind {
            let lots = self.at(flight)?.lots.iter();
            for l in lots.filter(|l| cut(l.fill) || (spec.blind && !l.book)) {
                filled.entry(key(l)).or_default().push(l.coin.as_str());
            }
        }
        Ok(sent
            .iter()
            .filter(|l| match l.stream {
                Stream::V4 => true,
                Stream::S => spec.s,
                Stream::C => spec.c,
            })
            .filter(|l| !spec.drop.contains(&l.coin) && !cut(l.send))
            .filter(|l| {
                !filled
                    .get(&key(l))
                    .is_some_and(|coins| coins.contains(&l.coin.as_str()))
            })
            .collect())
    }

    /// The ranges as one: their lots in one list a flight, so that a row has one deposit and one brake over all of them. Days
    /// between two ranges are not counted, and each lot keeps the lateness and the draws of its own range.
    pub fn join(grounds: Vec<Ground>) -> Result<Ground> {
        let mut rest = grounds.into_iter();
        let mut out = rest.next().context("no ranges")?;
        for g in rest {
            let end = out
                .parts
                .last()
                .map(|p| p.first + i64::try_from(p.days).unwrap_or(0));
            anyhow::ensure!(
                end.is_some_and(|end| g.first >= end),
                "{}: begins before the range ahead of it ends",
                g.name
            );
            anyhow::ensure!(
                g.flights.keys().eq(out.flights.keys()),
                "{}: other flights",
                g.name
            );
            for (flight, t) in g.flights {
                let into = out.flights.get_mut(&flight).context("a flight")?;
                into.books &= t.books;
                into.lots.extend(t.lots);
            }
            anyhow::ensure!(
                g.sent.keys().eq(out.sent.keys()),
                "{}: sent orders of other flights",
                g.name
            );
            for (flight, filled) in g.filled {
                out.filled.entry(flight).or_default().extend(filled);
            }
            for (flight, lots) in g.sent {
                out.sent.entry(flight).or_default().extend(lots);
            }
            out.days += g.days;
            out.parts.extend(g.parts);
        }
        for t in out.flights.values() {
            for l in &t.lots {
                let next = u32::try_from(out.coins.len() + 1)?;
                out.coins.entry(l.coin.clone()).or_insert(next);
            }
        }
        let from = out.parts.first().and_then(|p| p.name.split('_').next());
        let to = out.parts.last().and_then(|p| p.name.rsplit('_').next());
        out.name = format!("{}_{} one deposit", from.unwrap_or(""), to.unwrap_or(""));
        Ok(out)
    }

    /// The range a moment belongs to (ranges are cut by UTC days) and the days of the ranges ahead of it.
    fn part(&self, t: i64) -> (Option<&Part>, i64) {
        let day = t.div_euclid(DAY_MS);
        let (mut found, mut ahead, mut days) = (self.parts.first(), 0, 0);
        for p in &self.parts {
            if p.first <= day {
                (found, ahead) = (Some(p), days);
            }
            days += i64::try_from(p.days).unwrap_or(0);
        }
        (found, ahead)
    }

    /// The days of the calendar not in the ground before a moment's range, ms.
    #[must_use]
    pub fn gap(&self, t: i64) -> i64 {
        let (part, ahead) = self.part(t);
        part.map_or(0, |p| (p.first - self.first - ahead) * DAY_MS)
    }

    /// The place of a moment's day (GMT+4) among the ground's days.
    #[must_use]
    pub fn day(&self, t: i64) -> usize {
        let day = (t + 4 * HOUR_MS - self.gap(t)).div_euclid(DAY_MS) - self.first;
        usize::try_from(day.max(0))
            .unwrap_or(0)
            .min(self.days.saturating_sub(1))
    }

    fn at(&self, flight: i64) -> Result<&Table> {
        self.flights
            .get(&flight)
            .with_context(|| format!("{}: no table of {flight} ms", self.name))
    }

    /// The minutes in which sends on `coins` coins and more were made (by the 4 ms lots of every stream).
    fn busy(&self, coins: usize) -> Result<HashSet<i64>> {
        let mut by: HashMap<i64, HashSet<&str>> = HashMap::new();
        for l in &self.at(4)?.lots {
            if l.stream == Stream::V4 || l.wait() <= LIFE {
                by.entry(l.send.div_euclid(MINUTE_MS))
                    .or_default()
                    .insert(l.coin.as_str());
            }
        }
        Ok(by
            .into_iter()
            .filter(|x| x.1.len() >= coins)
            .map(|x| x.0)
            .collect())
    }

    /// The seconds in which sends on four coins and more were made (by the 4 ms lots of every stream).
    fn crowded(&self) -> Result<HashSet<i64>> {
        let mut by: HashMap<i64, HashSet<&str>> = HashMap::new();
        for l in &self.at(4)?.lots {
            if l.stream == Stream::V4 || l.wait() <= LIFE {
                by.entry(l.send.div_euclid(1_000))
                    .or_default()
                    .insert(l.coin.as_str());
            }
        }
        Ok(by
            .into_iter()
            .filter(|x| x.1.len() >= CROWD)
            .map(|x| x.0)
            .collect())
    }

    /// The delay of the second of sending in one draw of «as in life», ms.
    fn delay(range: &str, draw: u64, second: u64, way_ms: f64, crowded: bool) -> f64 {
        if crowded {
            return CROWD_MS;
        }
        let table = if range.starts_with("2026-02") {
            FEB_JUL
        } else {
            AUTUMN
        };
        let at = |salt: u64| uniform(&[draw, second, hash(range), salt]);
        lateness(&table, at(1)) + way(way_ms, at(2), at(3))
    }

    /// The row's candidates in one draw of «as in life».
    fn life<'g>(
        &'g self,
        spec: &Spec,
        draw: usize,
        way_ms: f64,
        crowd: &HashSet<i64>,
    ) -> Result<Vec<&'g Lot>> {
        let draw = u64::try_from(draw)?;
        let mut out = Vec::new();
        for flight in [3_i64, 4, 6, 8] {
            for l in of(self.at(flight)?, spec) {
                let second = l.send.div_euclid(1_000);
                let word = u64::try_from(second).unwrap_or(0);
                let range = self.part(l.send).0.map_or("", |p| p.name.as_str());
                let d = Self::delay(range, draw, word, way_ms, crowd.contains(&second));
                if l.stream != Stream::V4 && d >= S_LATE {
                    continue;
                }
                let chance = uniform(&[draw, word, hash(range), 4]);
                if flight_of(d, chance) == flight {
                    out.push(l);
                }
            }
        }
        Ok(out)
    }

    /// The candidate lists of a row: one on a flight, a list a draw as in life or with fast winners missed.
    pub fn candidates(&self, spec: &Spec) -> Result<Vec<Vec<&Lot>>> {
        ensure!(
            !spec.blind || self.flights.values().all(|t| t.books),
            "{}: the tables do not mark the sends that had no picture of the book",
            self.name
        );
        let mut sets = match spec.road {
            crate::spec::Road::Ms(flight) => vec![of(self.at(flight)?, spec)],
            crate::spec::Road::Life(way_ms) => {
                let crowd = self.crowded()?;
                (0..LIFE_DRAWS)
                    .map(|d| self.life(spec, d, way_ms, &crowd))
                    .collect::<Result<Vec<_>>>()?
            }
        };
        if let Some((coins, what)) = spec.busy {
            let minutes = self.busy(coins)?;
            let busy = |l: &&Lot| minutes.contains(&l.send.div_euclid(MINUTE_MS));
            for set in &mut sets {
                match what {
                    Busy::Won => set.retain(|l| {
                        !busy(l)
                            || l.pieces(l.base(), spec.market)
                                .iter()
                                .map(|p| p.pnl)
                                .sum::<f64>()
                                <= 0.0
                    }),
                    Busy::Ms(flight) => {
                        set.retain(|l| !busy(l));
                        set.extend(of(self.at(flight)?, spec).into_iter().filter(busy));
                    }
                }
            }
        }
        if let Some(ms) = spec.first {
            for set in &mut sets {
                set.retain(|l| l.wait() > ms);
            }
        }
        if let Some(share) = spec.missed {
            anyhow::ensure!(sets.len() == 1, "missed= on a flight only");
            let all = sets.pop().context("a set")?;
            sets = (0..HALF_DRAWS)
                .map(|d| missed(&all, share, d, spec.market))
                .collect();
        }
        Ok(sets)
    }
}

/// Every coin a row drops must be a coin some table holds: a misspelt one would give the row without it.
pub fn known(grounds: &[Ground], spec: &Spec) -> Result<()> {
    for coin in &spec.drop {
        anyhow::ensure!(
            grounds.iter().any(|g| g.coins.contains_key(coin)),
            "{}: drop={coin}: no table holds this coin (drop=COIN[,COIN])",
            spec.name
        );
    }
    Ok(())
}

/// A row's candidates of one table: version 4, then S and the still sticks, those of 20 ms first.
#[must_use]
pub fn of<'t>(table: &'t Table, spec: &Spec) -> Vec<&'t Lot> {
    let kept = |l: &&Lot| {
        !spec.drop.contains(&l.coin)
            && !spec.cut.contains(&l.fill.div_euclid(DAY_MS))
            && (l.book || !spec.blind)
    };
    let mut out: Vec<&Lot> = table
        .lots
        .iter()
        .filter(|l| l.stream == Stream::V4)
        .filter(kept)
        .collect();
    for (on, stream) in [(spec.s, Stream::S), (spec.c, Stream::C)] {
        if !on {
            continue;
        }
        for long in [false, true] {
            out.extend(
                table
                    .lots
                    .iter()
                    .filter(|l| {
                        l.stream == stream && l.wait() <= spec.life && (l.wait() > LIFE) == long
                    })
                    .filter(kept),
            );
        }
    }
    out
}

/// The candidates with `share` of each grid's fast winners (at the stored size) missed.
fn missed<'t>(all: &[&'t Lot], share: f64, draw: usize, market: bool) -> Vec<&'t Lot> {
    let mut rng = Rng::new(0x5eed_0000 + u64::try_from(draw).unwrap_or(0));
    let mut gone = vec![false; all.len()];
    for grid in GRIDS {
        let mut left: Vec<usize> = (0..all.len())
            .filter(|&i| {
                all.get(i).is_some_and(|l| {
                    l.grid == grid
                        && l.wait() <= FAST_MS
                        && l.pieces(l.base(), market)
                            .iter()
                            .map(|p| p.pnl)
                            .sum::<f64>()
                            > 0.0
                })
            })
            .collect();
        let pool = f64::from(u32::try_from(left.len()).unwrap_or(u32::MAX));
        let take = (share * pool).ceil();
        let mut taken = 0.0;
        while taken < take && !left.is_empty() {
            let i = left.swap_remove(rng.below(left.len()));
            if let Some(x) = gone.get_mut(i) {
                *x = true;
            }
            taken += 1.0;
        }
    }
    all.iter()
        .zip(gone)
        .filter(|x| !x.1)
        .map(|x| *x.0)
        .collect()
}
