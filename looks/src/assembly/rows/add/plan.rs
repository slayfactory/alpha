//! What one lot becomes with an added part (`kb/task/TK-1125/double-add.md`): the add's order, the stop of the whole, the take,
//! and the closed pieces of both parts.

use std::collections::BTreeMap;

use alpha::wickentry::tape::{CoinTape, DAY_MS};
use anyhow::{anyhow, Context, Result};

use super::super::super::levers::Rng;
use super::super::super::read::{Cell, Range};
use super::super::super::Args;
use super::super::{Prep, CAP};
use super::count::{way_out, Gap, POINTS};
use super::tape::{slip, walked, Books, Prints};
use crate::exit_ahead::orders::{MAKER, TAKER};

/// The brake's shares of a lot's size.
pub(super) const FACTORS: [f64; 3] = [1.0, 0.5, 0.25];
/// The chosen point (`POINTS[0]` = +0.5 stops) and its neighbour +1 stop, printed beside and not chosen from.
pub(super) const AT: [usize; 2] = [0, 1];
/// Random moments a control row is the mean of.
pub(super) const DRAWN: u8 = 4;
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Closed pieces: (ms, $ freed, $ result).
pub(super) type Pieces = Vec<(i64, f64, f64)>;

/// One cell of item 3.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Var {
    /// the point's place in `POINTS`
    pub at: usize,
    /// the add against the first order
    pub part: f64,
    /// a post-only limit at the point; else a market order
    pub post: bool,
    /// the whole's stop at the first part's entry; else where the worst of both is the lot's first risk
    pub at_entry: bool,
    /// the lot's own stop stands: nothing moves, one stored exit for both parts
    pub left: bool,
    /// the third at +2.5 % is not sold once a part is added
    pub keep: bool,
    /// the market legs priced by the engine's walk of the stored book (the hard side); else the print and the book's own depth
    pub engine: bool,
    /// the control: the same add at a random moment of the lot
    pub drawn: Option<u8>,
}

impl Var {
    pub fn name(&self) -> String {
        format!(
            "{}+{} {} | {} | stop {} | third {}{}",
            if self.drawn.is_some() { "control " } else { "" },
            POINTS.get(self.at).copied().unwrap_or(0.0),
            if self.part < 0.75 { "half" } else { "whole" },
            if self.post { "post-only" } else { "market" },
            match (self.left, self.at_entry) {
                (true, _) => "left",
                (false, true) => "at entry",
                (false, false) => "at risk",
            },
            if self.keep { "kept" } else { "sold" },
            if self.engine { " | engine book" } else { "" },
        )
    }
}

/// The 16 cells at each point; beside them the market cells of the chosen point at the engine's book, and its controls.
pub(super) fn variants() -> Vec<Var> {
    let mut out = Vec::new();
    let mut cells = Vec::new();
    for at in AT {
        for part in [0.5, 1.0] {
            for post in [false, true] {
                for at_entry in [false, true] {
                    for keep in [false, true] {
                        cells.push(Var {
                            at,
                            part,
                            post,
                            at_entry,
                            left: false,
                            keep,
                            engine: false,
                            drawn: None,
                        });
                    }
                }
            }
        }
    }
    out.extend(cells.iter().copied());
    let chosen = || cells.iter().copied().filter(|v| v.at == AT[0]);
    out.extend(
        chosen()
            .filter(|v| !v.post)
            .map(|v| Var { engine: true, ..v }),
    );
    for d in 0..DRAWN {
        out.extend(chosen().map(|v| Var {
            drawn: Some(d),
            ..v
        }));
    }
    out
}

/// Item 6: post-only at the chosen point with the lot's stop left, half and whole, and their controls; beside them the two rows
/// of item 3 whose knock-on is split.
pub(super) fn left_variants() -> Vec<Var> {
    let one = |part, at_entry, left| Var {
        at: AT[0],
        part,
        post: true,
        at_entry,
        left,
        keep: false,
        engine: false,
        drawn: None,
    };
    let cells = [one(0.5, false, true), one(1.0, false, true)];
    let mut out = cells.to_vec();
    out.extend([one(0.5, false, false), one(0.5, true, false)]);
    for d in 0..DRAWN {
        out.extend(cells.iter().map(|v| Var {
            drawn: Some(d),
            ..*v
        }));
    }
    out
}

/// A lot's added part and what it makes of the first part.
pub(super) struct Plan {
    /// the moment the add's $ are held from and the lot stops being the stored one
    pub at: i64,
    pub usd: f64,
    /// the first part's pieces, all of them
    pub first: Pieces,
    pub add: Pieces,
}

/// One lot's plans: by variant, by brake share.
pub(super) type Plans = Vec<[Option<Plan>; 3]>;

struct Lot<'a> {
    x: &'a Prints,
    books: &'a mut Books,
    cell: &'a Cell,
    p: &'a Prep,
    gap: Gap,
    /// the first ms the lot's own stop cancels a resting add, at most its exit
    cut: i64,
}

impl Lot<'_> {
    /// A taker's price of `coins` at `t`.
    fn price(&mut self, t: i64, buy: bool, coins: f64, engine: bool) -> Result<f64> {
        let print = self.x.side_at(t, buy).context("no print for a price")?;
        let dir = if buy { 1.0 } else { -1.0 };
        let book = self.books.at(t)?;
        Ok(if engine {
            book.map_or_else(
                || (print + dir * 2.0 * self.p.lot.step) * (1.0 + dir * self.gap.engine),
                |b| walked(&b, buy, coins, print),
            )
        } else {
            let s = book.map_or(self.gap.slip, |b| slip(&b, buy, coins));
            print * (1.0 + dir * s)
        })
    }

    /// The variant at brake share `f`, the point reached (or drawn) at `t` with the price `level`.
    fn plan(&mut self, v: &Var, f: f64, t: i64, level: f64) -> Result<Option<Plan>> {
        let p = self.p;
        let l = &p.lot;
        let sd = f64::from(l.sd);
        let buys = l.sd > 0;
        let size = p.size.min(CAP) * f;
        let coins = size / l.p_in;
        let d = t + l.flight;
        let arrive = d + l.flight;
        if arrive >= l.t_out {
            return Ok(None);
        }
        let want = v.part * size / level;
        let mut fills = Vec::new();
        // (the switch, the take's last ms when kept, the moved stop's first ms, price, coins, fee)
        let (at, tc, active, q, mut c2, fee_in) = if v.post {
            fills = self
                .x
                .post(sd, level, l.step, (arrive, l.flight, self.cut), want);
            let Some(&(first, _)) = fills.first() else {
                return Ok(None);
            };
            (
                first,
                first + l.flight,
                first + l.flight,
                level,
                want,
                MAKER,
            )
        } else {
            if arrive >= self.cut {
                return Ok(None);
            }
            let print = self
                .x
                .side_at(arrive, buys)
                .context("no print at the arrival")?;
            let c2 = v.part * size / print;
            let q = self.price(arrive, buys, c2, v.engine)?;
            (d, d, arrive, q, c2, TAKER)
        };
        let sold_before = |upto: i64| -> f64 {
            p.take.as_ref().map_or(0.0, |(_, share, quals)| {
                quals
                    .iter()
                    .take_while(|x| x.0 < upto)
                    .map(|x| x.1)
                    .sum::<f64>()
                    .min(coins * share)
            })
        };
        let c1 = coins - sold_before(tc);
        let dist = (l.p_in - l.stop_px).abs() / l.p_in;
        let stop = if v.left {
            l.stop_px
        } else if v.at_entry {
            l.p_in
        } else {
            let risk = size * (dist + MAKER + TAKER);
            let money = c1 * l.p_in * (1.0 + sd * MAKER) + c2 * q * (1.0 + sd * fee_in) - sd * risk;
            money / ((c1 + c2) * (1.0 - sd * TAKER))
        };
        // never looser than the lot's own stop; where it is not tighter the stored exit stands
        let moved = if sd * (stop - l.stop_px) > 1e-9 * l.p_in {
            let past = self.x.last(active).is_some_and(|x| sd * (x - stop) <= 0.0);
            let hit = if past {
                Some(active)
            } else {
                self.x.first(active, l.t_out, stop, -sd)
            };
            hit.map(|u| u + 2 * l.flight).filter(|&u| u < l.t_out)
        } else {
            None
        };
        let x = moved.unwrap_or(l.t_out);
        if v.post {
            c2 = fills.iter().filter(|u| u.0 < x).map(|u| u.1).sum();
            if c2 <= 0.0 {
                return Ok(None);
            }
        }
        // the take: its own prints until the whole leaves, or until the robot takes it off at the news of the add
        let upto = if v.keep { tc.min(x) } else { x };
        let mut first = Pieces::new();
        let mut sold = 0.0;
        if let Some((lim, share, quals)) = &p.take {
            let mut left = coins * share;
            for &(u, c) in quals.iter().take_while(|u| u.0 < upto) {
                if left <= 0.0 {
                    break;
                }
                let got = c.min(left);
                left -= got;
                sold += got;
                first.push((
                    u,
                    got * l.p_in,
                    got * sd * (lim - l.p_in) - got * (lim + l.p_in) * MAKER,
                ));
            }
        }
        let c1r = coins - sold;
        let rest = c1r * l.p_in;
        let add = if moved.is_some() {
            let out = self.price(x, !buys, c1r + c2, v.engine)?;
            first.push((
                x,
                rest,
                sd * c1r * (out - l.p_in) - rest * MAKER - c1r * out * TAKER,
            ));
            (
                x,
                c2 * q,
                sd * c2 * (out - q) - c2 * q * fee_in - c2 * out * TAKER,
            )
        } else {
            first.push((l.t_out, rest, rest * l.net));
            let (exit, fee_out) = way_out(self.cell, p);
            let print = self
                .x
                .side_at(l.t_out, !buys)
                .context("no print at the exit")?;
            let delta = self.books.at(l.t_out)?.map_or(-sd * self.gap.exit, |b| {
                let one = walked(&b, !buys, c1r, print);
                let two = walked(&b, !buys, c1r + c2, print);
                let marginal = (two * (c1r + c2) - one * c1r) / c2;
                (marginal - one) / one
            });
            let out = exit * (1.0 + delta);
            (
                l.t_out,
                c2 * q,
                sd * c2 * (out - q) - c2 * q * fee_in - c2 * out * fee_out,
            )
        };
        Ok(Some(Plan {
            at,
            usd: c2 * q,
            first,
            add: vec![add],
        }))
    }
}

/// A random moment of the lot's life with the price ahead of the entry, and that price.
fn drawn(x: &Prints, p: &Prep, rng: &mut Rng) -> Option<(i64, f64)> {
    let l = &p.lot;
    let sd = f64::from(l.sd);
    let span = usize::try_from(l.t_out - 2 * l.flight - l.t_in).ok()?;
    if span == 0 {
        return None;
    }
    (0..40).find_map(|_| {
        let u = l.t_in + 1 + i64::try_from(rng.below(span)).ok()?;
        let price = x.last(u)?;
        (sd * (price - l.p_in) > 0.0).then_some((u, price))
    })
}

#[allow(clippy::too_many_arguments)]
fn lot(
    x: &Prints,
    books: &mut Books,
    cell: &Cell,
    p: &Prep,
    gap: Gap,
    vars: &[Var],
    seed: usize,
) -> Result<Plans> {
    let l = &p.lot;
    let sd = f64::from(l.sd);
    let dist = (l.p_in - l.stop_px).abs();
    let cut = x
        .first(l.t_in, l.t_out, l.stop_px, -sd)
        .map_or(l.t_out, |u| (u + 2 * l.flight).min(l.t_out));
    let mut one = Lot {
        x,
        books,
        cell,
        p,
        gap,
        cut,
    };
    // the moment each point is first reached
    let touched: Vec<Option<(i64, f64)>> = POINTS
        .iter()
        .map(|k| {
            let level = l.p_in + sd * k * dist;
            x.first(l.t_in, l.t_out, level, sd).map(|t| (t, level))
        })
        .collect();
    let seed = u64::try_from(seed + 1).unwrap_or(1);
    let draws: Vec<Option<(i64, f64)>> = (0..DRAWN)
        .map(|d| {
            let mut rng = Rng((seed * 64 + u64::from(d)).wrapping_mul(SEED) | 1);
            drawn(x, p, &mut rng)
        })
        .collect();
    let mut out: Plans = Vec::with_capacity(vars.len());
    for v in vars {
        let mut three: [Option<Plan>; 3] = [None, None, None];
        let Some(Some((t, level))) = touched.get(v.at).copied() else {
            out.push(three);
            continue;
        };
        // a control adds only to the lots its cell added to
        let moment = match v.drawn {
            None => Some((t, level)),
            Some(d) => {
                let true_cell = one.plan(&Var { drawn: None, ..*v }, 1.0, t, level)?;
                true_cell
                    .is_some()
                    .then(|| draws.get(usize::from(d)).copied().flatten())
                    .flatten()
            }
        };
        if let Some((t, level)) = moment {
            for (slot, f) in three.iter_mut().zip(FACTORS) {
                *slot = one.plan(v, f, t, level)?;
            }
        }
        out.push(three);
    }
    Ok(out)
}

/// The plans of every lot of `preps` in its order.
pub(super) fn read(
    a: &Args,
    r: &Range,
    cell: &Cell,
    preps: &[Prep],
    gap: Gap,
    vars: &[Var],
) -> Result<Vec<Plans>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, p) in preps.iter().enumerate() {
        by.entry(p.lot.coin.as_str()).or_default().push(i);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let end = (r.last + 1) * DAY_MS;
    let store = r.work.join("store");
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, store) = (&coins, &store);
                scope.spawn(move || -> Result<Vec<(usize, Plans)>> {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, r.last);
                        let mut books = Books::new(store, coin);
                        let mut list = list.clone();
                        list.sort_by_key(|&i| preps.get(i).map_or(0, |p| p.lot.t_in));
                        for i in list {
                            let Some(p) = preps.get(i) else { continue };
                            let l = &p.lot;
                            x.read(&mut tape, l.t_in - 1_000, (l.t_out + 1).min(end));
                            got.push((i, lot(&x, &mut books, cell, p, gap, vars, i)?));
                        }
                    }
                    Ok(got)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out: Vec<Plans> = (0..preps.len()).map(|_| Plans::new()).collect();
    for (i, m) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = m;
        }
    }
    Ok(out)
}
