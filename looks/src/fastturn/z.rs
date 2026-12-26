//! Item 8, rule Z: a bounce within `border` ms of the 5 % print - the order lives as live's does; later - it is taken back `life` ms
//! after the send (a fill up to `life` + the flight after the send stays).
//!
//! Owner: «а как это убрать чтобы не заруинить стратежку?»

use std::fmt::Write as _;

use anyhow::{anyhow, Result};

use super::attack::{dropped, on_part, Rng};
use super::load::Cases;
use super::money::{self, count, in_set, Pick, Stats, SETS};
use super::{label, CUT};
use crate::riskset::money::{Trade, GRIDS};

/// The borders of the turn and the lives of the order after its send, ms.
const STEPS: [i64; 4] = [5, 10, 20, 50];
/// Rule Z as written: border 10 ms, life 10 ms.
pub const Z: (i64, i64) = (10, 10);
const BOOT: usize = 4_000;

pub fn z(border: i64, life: i64) -> Pick {
    Pick {
        z: Some((border, life)),
        ..Pick::LIVE
    }
}

fn pairs() -> Vec<(String, Pick)> {
    STEPS
        .iter()
        .flat_map(|&b| {
            STEPS
                .iter()
                .map(move |&l| (format!("border{b}_life{l}"), z(b, l)))
        })
        .collect()
}

/// Live, the hard cut and Z, at the book's price and at the worst of the three.
pub fn rows(c: &Cases) -> String {
    let picks = [
        ("live".to_string(), Pick::LIVE),
        ("Z".to_string(), z(Z.0, Z.1)),
        (
            "hard_cut_10".to_string(),
            Pick {
                x: Some(CUT),
                ..Pick::LIVE
            },
        ),
    ];
    let mut out = money::table(c, &picks, true);
    let worst = c.at_worst_price();
    let named: Vec<(String, Pick)> = picks
        .iter()
        .map(|(n, p)| (format!("{n}_worst_price"), *p))
        .collect();
    for line in money::table(&worst, &named, true).lines().skip(1) {
        let _ = writeln!(out, "{line}");
    }
    out
}

/// 8a: the pair (border) x (life).
pub fn grid(c: &Cases) -> String {
    let mut all = vec![("live".to_string(), Pick::LIVE)];
    all.extend(pairs());
    money::table(c, &all, false)
}

/// 8d: Z with the take of half and the size by the book, each and both, beside live with the same.
pub fn levers(c: &Cases) -> String {
    let mut all = Vec::new();
    for (base, name) in [(Pick::LIVE, "live"), (z(Z.0, Z.1), "Z")] {
        for (size, take, with) in [
            (false, false, ""),
            (true, false, "+S"),
            (false, true, "+T"),
            (true, true, "+ST"),
        ] {
            all.push((format!("{name}{with}"), Pick { size, take, ..base }));
        }
    }
    money::table(c, &all, false)
}

/// 8b: the pair chosen on the even (or odd) 3-day blocks, read on the other half; `all` = chosen on the whole range (to be read
/// in the other range's `z-grid.tsv`).
pub fn picks(c: &Cases) -> String {
    let mut out = String::from(
        "set\tby\tchosen_on\tpair\tusd\tfall\tminus\ttrades\tnone_usd\tnone_fall\tnone_minus\n",
    );
    for (set, name) in SETS {
        let lots: Vec<usize> = (0..c.lots.len()).filter(|&i| in_set(c, i, set)).collect();
        let (even, odd): (Vec<usize>, Vec<usize>) = lots
            .iter()
            .partition(|&&i| super::attack::block(c, i) % 2 == 0);
        for (on, train, test) in [
            ("all", &lots, &lots),
            ("even", &even, &odd),
            ("odd", &odd, &even),
        ] {
            let measures: [(&str, fn(&Stats) -> f64); 2] =
                [("usd_over_fall", |s| s.usd / s.fall), ("usd", |s| s.usd)];
            for (by, f) in measures {
                let best = pairs()
                    .into_iter()
                    .map(|(n, p)| (f(&on_part(c, train, &p)), n, p))
                    .max_by(|a, b| a.0.total_cmp(&b.0));
                let Some((_, pair, pick)) = best else {
                    continue;
                };
                let (s, n) = (on_part(c, test, &pick), on_part(c, test, &Pick::LIVE));
                let _ = writeln!(
                    out,
                    "{name}\t{by}\t{on}\t{pair}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}",
                    s.usd, s.fall, s.minus, s.trades, n.usd, n.fall, n.minus,
                );
            }
        }
    }
    out
}

/// Of a block of days, one grid: (the $, its highest running sum, its lowest, the largest fall inside it, the minuses).
#[derive(Clone, Copy, Default)]
struct Run {
    total: f64,
    high: f64,
    low: f64,
    fall: f64,
    minus: f64,
}

fn blocks(c: &Cases, v: &[Trade<'_>]) -> Vec<[Run; 4]> {
    let span = money::span(c);
    let n = c.days.div_ceil(3);
    let mut out = vec![[Run::default(); 4]; n];
    for (g, grid) in GRIDS.iter().enumerate() {
        let mut exits: Vec<Vec<(i64, f64)>> = vec![Vec::new(); n];
        let mut minus = vec![0.0f64; n];
        for t in v.iter().filter(|t| t.l.grid == *grid) {
            let k = span.day(t.l.t_in) / 3;
            if let Some(e) = exits.get_mut(k) {
                e.extend(t.pieces.iter().map(|p| (p.t, p.pnl)));
            }
            if let Some(m) = minus.get_mut(k) {
                *m += t.pnl.min(0.0);
            }
        }
        for ((block, mine), minus) in out.iter_mut().zip(&mut exits).zip(minus) {
            mine.sort_by_key(|e| e.0);
            let mut r = Run {
                minus,
                ..Run::default()
            };
            for &(_, pnl) in mine.iter() {
                r.total += pnl;
                r.high = r.high.max(r.total);
                r.low = r.low.min(r.total);
                r.fall = r.fall.max(r.high - r.total);
            }
            if let Some(x) = block.get_mut(g) {
                *x = r;
            }
        }
    }
    out
}

/// ($, fall, minuses) of the blocks in the order drawn, the mean of the grids.
fn joined(blocks: &[[Run; 4]], order: &[usize]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for g in 0..GRIDS.len() {
        let mut a = Run::default();
        for b in order
            .iter()
            .filter_map(|&k| blocks.get(k).and_then(|b| b.get(g)))
        {
            a.fall = a.fall.max(b.fall).max(a.high - (a.total + b.low));
            a.high = a.high.max(a.total + b.high);
            a.total += b.total;
            a.minus += b.minus;
        }
        out[0] += a.total / 4.0;
        out[1] += a.fall / 4.0;
        out[2] += a.minus / 4.0;
    }
    out
}

/// 8c: Z less live for $, the fall and the sum of the minuses, 3-day blocks drawn again, the same for both.
pub fn bands(c: &Cases) -> String {
    let mut out = String::from("set\tmeasure\tlive\tz\tdiff\tdiff2_5\tdiff50\tdiff97_5\n");
    for (set, name) in SETS {
        let live = blocks(c, &money::book(c, &Pick::LIVE, set));
        let cut = blocks(c, &money::book(c, &z(Z.0, Z.1), set));
        let order: Vec<usize> = (0..live.len()).collect();
        let (was, is) = (joined(&live, &order), joined(&cut, &order));
        let mut rng = Rng::new(1);
        let mut drawn: [Vec<f64>; 3] = Default::default();
        for _ in 0..BOOT {
            let order: Vec<usize> = (0..live.len()).map(|_| rng.below(live.len())).collect();
            let (a, b) = (joined(&live, &order), joined(&cut, &order));
            for (d, (x, y)) in drawn.iter_mut().zip(b.iter().zip(a)) {
                d.push(x - y);
            }
        }
        for (k, measure) in ["usd", "fall", "minus"].iter().enumerate() {
            let Some(d) = drawn.get_mut(k) else { continue };
            d.sort_by(f64::total_cmp);
            let q = |pm: usize| {
                d.get(d.len().saturating_sub(1) * pm / 1000)
                    .copied()
                    .unwrap_or(f64::NAN)
            };
            let (a, b) = (
                was.get(k).copied().unwrap_or(f64::NAN),
                is.get(k).copied().unwrap_or(f64::NAN),
            );
            let _ = writeln!(
                out,
                "{name}\t{measure}\t{a:.1}\t{b:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
                b - a,
                q(25),
                q(500),
                q(975),
            );
        }
    }
    out
}

/// 8c: Z against draws that drop as many of the late lots by chance (one by one, or whole sticks).
pub fn chance(c: &Cases, n: usize, threads: usize) -> Result<String> {
    let mut out = String::from("set\tmode\tmeasure\treal\tp5\tp50\tp95\tbelow_real_pct\n");
    let threads = threads.max(1);
    let pick = z(Z.0, Z.1);
    for (set, name) in SETS {
        let lots: Vec<usize> = (0..c.lots.len()).filter(|&i| in_set(c, i, set)).collect();
        let (late, early): (Vec<usize>, Vec<usize>) = lots
            .iter()
            .partition(|&&i| c.meta.get(i).is_some_and(|m| m.delay > Z.0));
        let drop = late
            .iter()
            .filter(|&&i| c.meta.get(i).is_some_and(|m| !pick.keeps(m)))
            .count();
        let judge = |keep: Vec<usize>| {
            let s = money::stats(c, &money::deal(c, &Pick::LIVE, keep.into_iter()));
            [s.usd, s.fall, s.minus]
        };
        let real = judge(
            lots.iter()
                .copied()
                .filter(|&i| c.meta.get(i).is_some_and(|m| pick.keeps(m)))
                .collect(),
        );
        for (mode, sticks) in [("lots", false), ("sticks", true)] {
            let parts = std::thread::scope(|scope| {
                let running: Vec<_> = (0..threads)
                    .map(|w| {
                        let (late, early, judge) = (&late, &early, &judge);
                        scope.spawn(move || {
                            (w..n)
                                .step_by(threads)
                                .map(|k| {
                                    let mut rng = Rng::new(u64::try_from(k).unwrap_or(0));
                                    let mut keep = dropped(c, late, drop, sticks, &mut rng);
                                    keep.extend_from_slice(early);
                                    keep.sort_unstable();
                                    judge(keep)
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                running
                    .into_iter()
                    .map(|j| j.join().map_err(|_| anyhow!("a drawer failed")))
                    .collect::<Result<Vec<_>>>()
            })?;
            let all: Vec<[f64; 3]> = parts.into_iter().flatten().collect();
            for (k, measure) in ["usd", "fall", "minus"].iter().enumerate() {
                let at = real.get(k).copied().unwrap_or(f64::NAN);
                let mut v: Vec<f64> = all.iter().filter_map(|d| d.get(k).copied()).collect();
                v.sort_by(f64::total_cmp);
                let q = |p: usize| {
                    v.get(v.len().saturating_sub(1) * p / 100)
                        .copied()
                        .unwrap_or(f64::NAN)
                };
                let below =
                    100.0 * count(v.iter().filter(|&&d| d < at).count()) / count(v.len().max(1));
                let _ = writeln!(
                    out,
                    "{name}\t{mode}\t{measure}\t{at:.1}\t{:.1}\t{:.1}\t{:.1}\t{below:.1}",
                    q(5),
                    q(50),
                    q(95),
                );
            }
        }
    }
    Ok(out)
}

/// 8e: live, Z and the hard cut on a slower line's own runs.
pub fn slower(flights: &[(i64, Cases)]) -> String {
    let mut out = String::new();
    for (flight, c) in flights {
        let picks = [
            ("live".to_string(), Pick::LIVE),
            ("Z".to_string(), z(Z.0, Z.1)),
            (
                format!("hard_cut_{}", label(Some(CUT))),
                Pick {
                    x: Some(CUT),
                    ..Pick::LIVE
                },
            ),
        ];
        let table = money::table(c, &picks, false);
        let mut lines = table.lines();
        let head = lines.next().unwrap_or("");
        if out.is_empty() {
            let _ = writeln!(out, "flight_ms\t{head}");
        }
        for line in lines {
            let _ = writeln!(out, "{flight}\t{line}");
        }
    }
    out
}

/// The set of a gate: the fine step with the broken lot still in, as the stored rows have it.
pub fn gate(c: &Cases) -> Stats {
    let keep = (0..c.lots.len()).filter(|&i| c.lots.get(i).is_some_and(|l| l.fine));
    money::stats(c, &money::deal(c, &Pick::LIVE, keep))
}
