//! The near parts (`ms-saw.md`, «Written after the critic»): a part of the lot taken at half way or at the edge, the rest by the
//! base's exit; the same parts at a price without memory of the extreme; the table of the high share of won.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use anyhow::{anyhow, Result};

use super::attack::{diffs, drawn};
use super::books::{at_fall_of, side, LOT_CAP, SIDES};
use super::tables::{live_falls, turns};
use super::turns::{group_of, Prints, MAIN};
use super::{Read, PAGE};
use crate::fastturn::attack::Rng;
use crate::fastturn::load::Cases;
use crate::fastturn::money::{self, count, in_set, Set, Stats, SETS};
use crate::riskset::lots::Lot;
use crate::riskset::money::{granted, parted, scale, Trade};

const EDGE: usize = 0;
const HALF: usize = 1;
const THIRD: f64 = 1.0 / 3.0;

/// The parts of a row: (level, share of the lot).
type Parts = &'static [(usize, f64)];

const ROWS: [(&str, Parts); 5] = [
    ("P0_none", &[]),
    ("P1_third_half_way", &[(HALF, THIRD)]),
    (
        "P2_third_half_way_third_edge",
        &[(HALF, THIRD), (EDGE, THIRD)],
    ),
    ("P3_quarter_half_way", &[(HALF, 0.25)]),
    ("whole_half_way", &[(HALF, 1.0)]),
];
/// The rows with a control.
const CONTROLLED: [usize; 3] = [1, 2, 3];

/// What the rest of a lot does: live's exit with the order's life (`None` = as live's), or the risk set with the limit at the stop.
#[derive(Clone, Copy)]
enum Base {
    Live(Option<i64>),
    Risk,
}

const BASES: [(&str, Base); 6] = [
    ("live", Base::Live(None)),
    ("live_life1000", Base::Live(Some(1_000))),
    ("live_life250", Base::Live(Some(250))),
    ("live_life50", Base::Live(Some(50))),
    ("live_life10", Base::Live(Some(10))),
    ("riskset_limit", Base::Risk),
];
const CONTROL_BASES: [usize; 3] = [0, 1, 5];
/// The risk set's order life, ms, and the share it takes at 2.5 %.
const LIFE: i64 = 1_000;
const RISK_TAKE: f64 = 0.5;
/// All lots; the sticks of 20 turns and more.
const LOTS: [(&str, bool); 2] = [("all", false), ("turns20", true)];
const DRAWS: u64 = 200;

/// The prints of one lot that may fill a part at any price in our profit: (ms, price, coins), from `from` to the stored exit. A print
/// is left out when the kept ones at its price or better already hold `want` coins: no part can need it.
pub fn favorable(x: &Prints, l: &Lot, from: i64, want: f64) -> Vec<(i64, f64, f64)> {
    let sd = l.sign();
    let mut out: Vec<(i64, f64, f64)> = Vec::new();
    let start = x.t.partition_point(|&t| t < from);
    for i in start..x.t.len() {
        let (Some(&t), Some(&p), Some(&usd), Some(&bm)) =
            (x.t.get(i), x.p.get(i), x.usd.get(i), x.bm.get(i))
        else {
            break;
        };
        if t >= l.t_out {
            break;
        }
        if bm != (l.sd < 0) || sd * (p - l.p_in) < l.step * (1.0 - 1e-6) {
            continue;
        }
        let mut held = 0.0;
        let enough = out.iter().rev().filter(|q| sd * q.1 >= sd * p).any(|q| {
            held += q.2;
            held >= want
        });
        if !enough {
            out.push((t, p, usd / p));
        }
    }
    out
}

/// A part of one lot: its price and the prints that may fill it.
type Near = Option<(f64, Vec<(i64, f64)>)>;

/// The price at the distance `d` (a share) from the fill, on the price step and toward the profit.
fn price_at(l: &Lot, d: f64) -> Option<f64> {
    let way = l.sign();
    let steps = l.p_in * (1.0 + way * d) / l.step;
    let whole = if l.sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    let at = whole * l.step;
    (way * (at - l.p_in) >= l.step * (1.0 - 1e-6)).then_some(at)
}

/// The prints of `favorable` that fill a part at `price`, up to the coins wanted.
pub fn fills(prints: &[(i64, f64, f64)], l: &Lot, price: f64, want: f64) -> Vec<(i64, f64)> {
    let mut got = 0.0;
    let mut out = Vec::new();
    for &(t, p, coins) in prints {
        if got >= want {
            break;
        }
        if l.sign() * (p - price) >= l.step * (1.0 - 1e-6) {
            out.push((t, coins));
            got += coins;
        }
    }
    out
}

/// The parts of every lot at the levels of its own stick.
fn real(read: &[Read]) -> Vec<[Near; 2]> {
    read.iter()
        .map(|r| {
            [EDGE, HALF].map(|k| {
                let level = r.levels.get(k)?.as_ref()?;
                Some((level.price, level.quals.get(PAGE)?.clone()))
            })
        })
        .collect()
}

struct Ctx<'c, 'r> {
    c: &'c Cases,
    read: &'r [Read],
    late: &'r [Option<(i64, f64)>],
}

impl<'c> Ctx<'c, '_> {
    fn in_lots(&self, i: usize, only20: bool) -> bool {
        !only20 || group_of(turns(self.read, i, MAIN)) == 5
    }

    /// The deposit dealt over a row, every size times `by`.
    fn book(
        &self,
        near: &[[Near; 2]],
        set: Set,
        only20: bool,
        base: Base,
        parts: Parts,
        by: f64,
    ) -> Vec<Trade<'c>> {
        let c = self.c;
        let all = (0..c.lots.len())
            .filter(|&i| in_set(c, i, set) && self.in_lots(i, only20))
            .filter_map(|i| {
                let (l, m) = (c.lots.get(i)?, c.meta.get(i)?);
                let (life, size, sale) = match base {
                    Base::Live(life) => (life, l.size, None),
                    Base::Risk => (
                        Some(LIFE),
                        l.size * scale(l),
                        self.late.get(i).copied().flatten(),
                    ),
                };
                let size = (size * by).min(LOT_CAP);
                if size <= 0.0 || life.is_some_and(|y| m.wait > y) {
                    return None;
                }
                let (t_out, net) = sale.unwrap_or((l.t_out, l.net));
                let before = |q: &'_ [(i64, f64)]| q.partition_point(|x| x.0 < t_out);
                let mut takes: Vec<(f64, f64, &[(i64, f64)])> = Vec::new();
                let mut used = 0.0;
                for &(level, share) in parts {
                    if let Some((price, q)) = near.get(i).and_then(|x| x.get(level)?.as_ref()) {
                        takes.push((*price, share, q.get(..before(q)).unwrap_or_default()));
                        used += share;
                    }
                }
                if let Base::Risk = base {
                    let share = RISK_TAKE.min(1.0 - used);
                    if share > 1e-9 {
                        let q = l.quals.get(..before(&l.quals)).unwrap_or_default();
                        takes.push((l.lim, share, q));
                    }
                }
                Some(parted(l, size, &takes, t_out, net))
            })
            .collect();
        granted(all)
    }

    /// The share of the trades whose stick printed beyond a part's price.
    fn filled(&self, near: &[[Near; 2]], v: &[Trade<'_>], parts: Parts) -> f64 {
        let touched = v
            .iter()
            .filter(|t| {
                self.c.of(t.l).is_some_and(|i| {
                    parts.iter().any(|&(level, _)| {
                        near.get(i)
                            .and_then(|x| x.get(level)?.as_ref())
                            .is_some_and(|x| !x.1.is_empty())
                    })
                })
            })
            .count();
        100.0 * count(touched) / count(v.len().max(1))
    }
}

/// Mean win, mean loss, the longest run of losing sticks in a grid.
fn shape(v: &[Trade<'_>]) -> (f64, f64, usize) {
    let (mut win, mut wins, mut loss, mut losses) = (0.0, 0, 0.0, 0);
    let (mut run, mut longest, mut grid) = (0, 0, None);
    for t in v {
        if grid != Some(t.l.grid) {
            grid = Some(t.l.grid);
            run = 0;
        }
        if t.pnl > 0.0 {
            win += t.pnl;
            wins += 1;
            run = 0;
        } else {
            loss -= t.pnl;
            losses += 1;
            run += 1;
            longest = longest.max(run);
        }
    }
    (
        win / count(wins.max(1)),
        loss / count(losses.max(1)),
        longest,
    )
}

/// $ of a row without the three coins that made it the most.
fn without_three(v: &[Trade<'_>]) -> f64 {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for t in v {
        *by.entry(t.l.coin.as_str()).or_default() += t.pnl / 4.0;
    }
    let mut best: Vec<(&str, f64)> = by.into_iter().collect();
    best.sort_by(|a, b| b.1.total_cmp(&a.1));
    let three: BTreeSet<&str> = best.iter().take(3).map(|x| x.0).collect();
    best.iter()
        .filter(|x| !three.contains(x.0))
        .map(|x| x.1)
        .sum()
}

const HEAD: &str = "set\tside\tlots\tbase\trow\tusd\tfall\ttrades\twon\twin_usd\tloss_usd\tneed_pct\tworst\tlosing_run\ttouched_pct\tusd_wo_3_coins\tdiff_usd\tblock_lo\tblock_hi\tcoin_lo\tcoin_hi\tfall_factor\tusd_at_fall\tfall_got\tmonths\n";

fn rows(x: &Ctx<'_, '_>) -> String {
    let c = x.c;
    let near = real(x.read);
    let falls = live_falls(c);
    let mut out = String::from(HEAD);
    for (k, &(set, set_name)) in SETS.iter().enumerate() {
        let target = falls.get(&k).copied().unwrap_or(f64::NAN);
        for (lots, only20) in LOTS {
            for (base_name, base) in BASES {
                let ruler = x.book(&near, set, only20, base, &[], 1.0);
                for (name, parts) in ROWS {
                    let v = x.book(&near, set, only20, base, parts, 1.0);
                    let (factor, at) =
                        at_fall_of(c, target, |by| x.book(&near, set, only20, base, parts, by));
                    for (sd, side_name) in SIDES {
                        let mine = side(&v, sd);
                        let was = side(&ruler, sd);
                        let s: Stats = money::stats(c, &mine);
                        let (win, loss, run) = shape(&mine);
                        let blocks = drawn(&diffs(c, &mine, &was, false), |t| t[0]);
                        let coins = drawn(&diffs(c, &mine, &was, true), |t| t[0]);
                        let months: Vec<String> = s
                            .months
                            .iter()
                            .map(|(m, v)| format!("{}-{:02}:{v:.1}", m / 100, m % 100))
                            .collect();
                        let scaled = if sd == 0 {
                            format!("{factor:.3}\t{:.1}\t{:.1}", at.usd, at.fall)
                        } else {
                            "\t\t".to_string()
                        };
                        let _ = writeln!(
                            out,
                            "{set_name}\t{side_name}\t{lots}\t{base_name}\t{name}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{win:.2}\t{loss:.2}\t{:.1}\t{:.1}\t{run}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{scaled}\t{}",
                            s.usd,
                            s.fall,
                            s.trades,
                            s.won,
                            100.0 * loss / (win + loss),
                            s.worst,
                            x.filled(&near, &mine, parts),
                            without_three(&mine),
                            s.usd - money::stats(c, &was).usd,
                            blocks.0,
                            blocks.1,
                            coins.0,
                            coins.1,
                            months.join(",")
                        );
                    }
                }
            }
        }
    }
    out
}

/// (set, lots, base, row) of a control row -> ($, won, fall, touched) of each draw.
type Draws = BTreeMap<(usize, usize, usize, usize), Vec<[f64; 4]>>;

fn numbers(x: &Ctx<'_, '_>, near: &[[Near; 2]], key: (usize, usize, usize, usize)) -> [f64; 4] {
    let (set, lots, base, row) = key;
    let (Some(&(set, _)), Some(&(_, only20)), Some(&(_, base)), Some(&(_, parts))) = (
        SETS.get(set),
        LOTS.get(lots),
        BASES.get(base),
        ROWS.get(row),
    ) else {
        return [f64::NAN; 4];
    };
    let v = x.book(near, set, only20, base, parts, 1.0);
    let s = money::stats(x.c, &v);
    [s.usd, s.won, s.fall, x.filled(near, &v, parts)]
}

fn keys(lots: usize) -> Vec<(usize, usize, usize, usize)> {
    let mut out = Vec::new();
    for set in 0..SETS.len() {
        for base in CONTROL_BASES {
            for row in CONTROLLED {
                out.push((set, lots, base, row));
            }
        }
    }
    out
}

/// One draw: each lot's distances from its fill to its levels swapped for another lot's of the same lot set.
fn draw(x: &Ctx<'_, '_>, seed: u64, got: &mut Draws) {
    let n = x.c.lots.len();
    let distance: Vec<[Option<f64>; 2]> =
        x.c.lots
            .iter()
            .zip(x.read)
            .map(|(l, r)| {
                [EDGE, HALF].map(|k| {
                    let level = r.levels.get(k)?.as_ref()?;
                    Some((level.price / l.p_in - 1.0).abs())
                })
            })
            .collect();
    let mut rng = Rng::new(seed);
    for (lots, &(_, only20)) in LOTS.iter().enumerate() {
        let pool: Vec<usize> = (0..n)
            .filter(|&i| x.in_lots(i, only20))
            .filter(|&i| {
                distance
                    .get(i)
                    .is_some_and(|d| d.iter().any(Option::is_some))
            })
            .collect();
        let mut donors = pool.clone();
        for i in (1..donors.len()).rev() {
            donors.swap(i, rng.below(i + 1));
        }
        let mut near: Vec<[Near; 2]> = (0..n).map(|_| [None, None]).collect();
        for (&i, &from) in pool.iter().zip(&donors) {
            let (Some(l), Some(r), Some(d), Some(slot)) = (
                x.c.lots.get(i),
                x.read.get(i),
                distance.get(from),
                near.get_mut(i),
            ) else {
                continue;
            };
            *slot = d.map(|d| {
                let price = price_at(l, d?)?;
                Some((price, fills(&r.prints, l, price, super::WANT_USD / l.p_in)))
            });
        }
        for key in keys(lots) {
            got.entry(key).or_default().push(numbers(x, &near, key));
        }
    }
}

fn control(x: &Ctx<'_, '_>, threads: usize) -> Result<String> {
    let threads = u64::try_from(threads.max(1)).unwrap_or(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    let mut got = Draws::new();
                    let step = usize::try_from(threads).unwrap_or(1);
                    for seed in (w..DRAWS).step_by(step) {
                        draw(x, seed, &mut got);
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a drawing thread failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut all = Draws::new();
    for (key, v) in parts.into_iter().flatten() {
        all.entry(key).or_default().extend(v);
    }
    let near = real(x.read);
    let mut out = String::from(
        "set\tlots\tbase\trow\tdraws\tusd\tusd_5\tusd_95\twon\twon_5\twon_95\tfall\ttouched_pct\treal_usd\treal_won\treal_fall\treal_touched\n",
    );
    for (key, v) in all {
        let column = |k: usize| {
            let mut c: Vec<f64> = v.iter().filter_map(|x| x.get(k).copied()).collect();
            c.sort_by(f64::total_cmp);
            let mean = c.iter().sum::<f64>() / count(c.len().max(1));
            let at = |q: usize| {
                c.get(c.len().saturating_sub(1) * q / 100)
                    .copied()
                    .unwrap_or(f64::NAN)
            };
            (mean, at(5), at(95))
        };
        let (usd, won, fall, touched) = (column(0), column(1), column(2), column(3));
        let was = numbers(x, &near, key);
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
            SETS.get(key.0).map_or("", |s| s.1),
            LOTS.get(key.1).map_or("", |s| s.0),
            BASES.get(key.2).map_or("", |s| s.0),
            ROWS.get(key.3).map_or("", |s| s.0),
            v.len(),
            usd.0,
            usd.1,
            usd.2,
            won.0,
            won.1,
            won.2,
            fall.0,
            touched.0,
            was[0],
            was[1],
            was[2],
            was[3]
        );
    }
    Ok(out)
}

/// (`parts.tsv`, `parts-control.tsv`).
pub fn tables(
    c: &Cases,
    read: &[Read],
    late: &[Option<(i64, f64)>],
    threads: usize,
) -> Result<(String, String)> {
    let x = Ctx { c, read, late };
    Ok((rows(&x), control(&x, threads)?))
}
