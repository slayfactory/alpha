//! TK-1125 `clean-2025.md`: how wide each mark is on a range of 167 days - February - July's stored lots dealt by each set, then
//! their 3-day blocks drawn again, the same draw for every set. Seen days only.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

use super::{by_eye, fall_pct, range_from, risk_reward, Part1, Set, Window, DEPOSIT_USD};
use crate::assembly::read::Range;
use crate::assembly::rows::{dealt, losing_run};
use crate::assembly::Args;
use crate::fastturn::money::stats;
use crate::riskset::lots::{DAY_MS, HOUR_MS};
use crate::riskset::money::{Trade, GRIDS};

/// 167 days in blocks of three.
const BLOCKS: usize = 56;
const DRAWS: usize = 4_000;
/// February - July as the pages hold each set, $ / fall $ / risk-reward: other lots stop the run.
const PAGES: [(&str, [f64; 3]); 5] = [
    ("live", [2_118.0, 69.4, 1.52]),
    ("v4", [4_608.0, 50.6, 1.96]),
    ("v4 limit 0.25", [4_687.0, 47.7, 1.91]),
    ("autumn", [3_853.0, 61.5, 1.63]),
    ("v4 third 1.5R", [4_630.0, 46.3, 2.01]),
];
const DIFFS: [(&str, &str); 6] = [
    ("v4", "live"),
    ("v4 limit 0.25", "v4"),
    ("v4 third 1.5R", "v4"),
    ("v4", "v4 no still"),
    ("autumn", "live"),
    ("v4", "autumn"),
];

/// The five frozen sets of the plan, and version 4 without the still coin (mark B).
pub(super) fn sets() -> Vec<(&'static str, Set)> {
    let v4 = by_eye()[3].1;
    let part = |place, share| Some(Part1 { place, share });
    vec![
        ("live", Set::default()),
        ("v4", v4),
        // the limit 0.25 % better, 100 ms
        (
            "v4 limit 0.25",
            Set {
                stop: Some(3),
                ..v4
            },
        ),
        // still 8 h under 15 %, the limit 1 % better, the short whole at 1.5 R
        (
            "autumn",
            Set {
                still: Some((3, 0.15)),
                stop: Some(5),
                short: part(5, 1.0),
                ..Set::default()
            },
        ),
        (
            "v4 third 1.5R",
            Set {
                long: part(5, 1.0 / 3.0),
                short: part(5, 1.0 / 3.0),
                ..v4
            },
        ),
        ("v4 no still", Set { still: None, ..v4 }),
    ]
}

/// One 3-day block of a set's book, a grid each: the exits by time and the lots' signs by their last exit.
#[derive(Default)]
pub(super) struct Block {
    exits: [Vec<(i64, f64)>; 4],
    lots: [Vec<(i64, bool)>; 4],
    usd: f64,
    plus: f64,
    minus: f64,
    won: u32,
    lost: u32,
}

pub(super) fn blocks(v: &[Trade<'_>]) -> BTreeMap<i64, Block> {
    let mut out: BTreeMap<i64, Block> = BTreeMap::new();
    for t in v {
        let day = (t.l.t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
        let b = out.entry(day.div_euclid(3)).or_default();
        let Some(grid) = GRIDS.iter().position(|&g| g == t.l.grid) else {
            continue;
        };
        if let Some(x) = b.exits.get_mut(grid) {
            x.extend(t.pieces.iter().map(|p| (p.t, p.pnl)));
        }
        let last = t.pieces.iter().map(|p| p.t).max().unwrap_or(t.l.t_out);
        if let Some(x) = b.lots.get_mut(grid) {
            x.push((last, t.pnl > 0.0));
        }
        b.usd += t.pnl / 4.0;
        if t.pnl > 0.0 {
            b.plus += t.pnl;
            b.won += 1;
        } else {
            b.minus += t.pnl;
            b.lost += 1;
        }
    }
    for b in out.values_mut() {
        for x in &mut b.exits {
            x.sort_by_key(|e| e.0);
        }
        for x in &mut b.lots {
            x.sort_by_key(|e| e.0);
        }
    }
    out
}

/// $, the fall in % of the deposit, risk / reward and the longest losing run of the drawn blocks one after another.
pub(super) fn drawn(book: &BTreeMap<i64, Block>, pick: &[i64]) -> [f64; 4] {
    let (mut usd, mut plus, mut minus, mut fall) = (0.0, 0.0, 0.0, 0.0);
    let (mut won, mut lost, mut longest) = (0_u32, 0_u32, 0_u32);
    let picked: Vec<&Block> = pick.iter().filter_map(|k| book.get(k)).collect();
    for b in &picked {
        usd += b.usd;
        plus += b.plus;
        minus += b.minus;
        won += b.won;
        lost += b.lost;
    }
    for grid in 0..GRIDS.len() {
        let (mut sum, mut top, mut deep, mut run) = (0.0_f64, 0.0_f64, 0.0_f64, 0_u32);
        for b in &picked {
            for &(_, pnl) in b.exits.get(grid).into_iter().flatten() {
                sum += pnl;
                top = top.max(sum);
                deep = deep.max(top - sum);
            }
            for &(_, plus) in b.lots.get(grid).into_iter().flatten() {
                run = if plus { 0 } else { run + 1 };
                longest = longest.max(run);
            }
        }
        fall += deep / 4.0;
    }
    let rr = (plus / f64::from(won)) / (-minus / f64::from(lost));
    [usd, 100.0 * fall / DEPOSIT_USD, rr, f64::from(longest)]
}

/// The value at this share of the sorted draws, per mille.
fn at(sorted: &[f64], per_mille: usize) -> f64 {
    let i = (sorted.len() * per_mille / 1_000).min(sorted.len().saturating_sub(1));
    sorted.get(i).copied().unwrap_or(f64::NAN)
}

/// 2.5 / 50 / 97.5 % of a column of the draws.
fn said(rows: &[[f64; 4]], column: usize, digits: usize, sign: bool) -> String {
    let mut x: Vec<f64> = rows.iter().filter_map(|r| r.get(column).copied()).collect();
    x.sort_by(f64::total_cmp);
    [25, 500, 975]
        .map(|p| {
            let v = at(&x, p);
            if sign {
                format!("{v:+.digits$}")
            } else {
                format!("{v:.digits$}")
            }
        })
        .join(" / ")
}

fn share(rows: &[[f64; 4]], holds: impl Fn(&[f64; 4]) -> bool) -> f64 {
    let n = rows.iter().filter(|r| holds(r)).count();
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
        / f64::from(u32::try_from(rows.len()).unwrap_or(u32::MAX))
}

/// The delay the widths are drawn at, the first of `--flights`, and whether the pages' rows, which are of 4 ms, can be met there.
fn delay(flights: &[i64]) -> Result<(i64, bool)> {
    let flight = flights.first().copied().context("--flights")?;
    Ok((flight, flight == 4))
}

/// Each range's numbers as is (fall, risk / reward, $), then February - July's draws.
pub fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    let (flight, pages) = delay(&a.flights)?;
    let g = range_from(ranges, "2026-02")?;
    let sets = sets();
    let mut out = format!("delay {flight} ms\n");
    let mut books = BTreeMap::new();
    for r in ranges {
        let w = Window::of(r, flight);
        let c = w.cases()?;
        for (name, set) in &sets {
            let prep = w.preps(set)?;
            let v = dealt(&prep, 1.0);
            let s = stats(c, &v);
            let _ = writeln!(
                out,
                "{}\t{name}\tfall {:.1} $ ({:.1} %)\trr {:.2}\t{:.1} $\tlosing run {}",
                r.name,
                s.fall,
                fall_pct(&s),
                risk_reward(&s),
                s.usd,
                losing_run(&v)
            );
            if r.name != g.name {
                continue;
            }
            let page = PAGES.iter().find(|p| pages && p.0 == *name);
            if let Some(&(_, [usd, fall, rr])) = page {
                ensure!(
                    (s.usd - usd).abs() < 1.5
                        && (s.fall - fall).abs() < 1.0
                        && (risk_reward(&s) - rr).abs() < 0.015,
                    "{name}: not the page's row ({usd} $ / fall {fall} / {rr})"
                );
            }
            books.insert(*name, blocks(&v));
        }
    }
    let keys: Vec<i64> = books
        .values()
        .flat_map(|b| b.keys().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let n = u64::try_from(keys.len()).context("blocks")?;
    ensure!(n > 0, "no block");
    let _ = writeln!(out, "blocks of February - July {n}");
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut got: BTreeMap<&str, Vec<[f64; 4]>> = BTreeMap::new();
    for _ in 0..DRAWS {
        let pick: Vec<i64> = (0..BLOCKS)
            .filter_map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                keys.get(usize::try_from(x % n).unwrap_or(0)).copied()
            })
            .collect();
        for (&name, book) in &books {
            got.entry(name).or_default().push(drawn(book, &pick));
        }
    }
    out.push_str("\nset (2.5 / 50 / 97.5 % of draws)\tfall % of 500\trisk/reward\t$\tlongest losing run\tfall under 20 %\trr 1.6 and over\n");
    for (name, _) in &sets {
        let rows = got.get(name).context("a set's draws")?;
        let _ = writeln!(
            out,
            "{name}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}",
            said(rows, 1, 1, false),
            said(rows, 2, 2, false),
            said(rows, 0, 0, false),
            said(rows, 3, 0, false),
            share(rows, |r| r[1] < 20.0),
            share(rows, |r| r[2] >= 1.6)
        );
    }
    out.push_str("\ndifference\tfall, points of 500 $\trisk/reward\t$\thalf-width of $\tshare of draws with $ <= 0\n");
    for (a_name, b_name) in DIFFS {
        let (one, two) = (
            got.get(a_name).context("a set's draws")?,
            got.get(b_name).context("a set's draws")?,
        );
        let d: Vec<[f64; 4]> = one
            .iter()
            .zip(two)
            .map(|(p, q)| [p[0] - q[0], p[1] - q[1], p[2] - q[2], p[3] - q[3]])
            .collect();
        let mut usd: Vec<f64> = d.iter().map(|r| r[0]).collect();
        usd.sort_by(f64::total_cmp);
        let _ = writeln!(
            out,
            "{a_name} - {b_name}\t{}\t{}\t{}\t{:.0}\t{:.3}",
            said(&d, 1, 1, true),
            said(&d, 2, 2, true),
            said(&d, 0, 0, true),
            (at(&usd, 975) - at(&usd, 25)) / 2.0,
            share(&d, |r| r[0] <= 0.0)
        );
    }
    print!("{out}");
    std::fs::write(a.out.join("widths.txt"), out)?;
    // G's mark: the brake beside version 4 (`clean.rs`)
    super::clean::brake_widths(a, ranges)
}

#[cfg(test)]
mod tests {
    use super::delay;

    #[test]
    fn the_widths_are_drawn_at_the_delay_asked_and_the_pages_are_met_at_4_alone() {
        assert_eq!(delay(&[7]).unwrap(), (7, false));
        assert_eq!(delay(&[8, 4]).unwrap(), (8, false));
        assert_eq!(delay(&[4]).unwrap(), (4, true));
        assert!(delay(&[]).is_err());
    }
}
