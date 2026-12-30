//! H-639 item 6: what makes the largest fall of c on a range, what c and d c are without the worst stick (a label), how many
//! stick lots a grid lose more than 5 % of the deposit and what was known of them before the send. A list, no rule.

use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::{
    book, book_under, crowded, joined, life, put, real, trade_of, Big, Book, Dealt, Ground, Items,
    Line, Spec, Trade, LIFE_DRAWS, WAYS,
};
use crate::riskset::lots::HOUR_MS;

/// A loss over this, $: 5 % of the deposit.
const HEAVY: f64 = 25.0;
/// Fills this far apart are one stick.
const STICK_MS: i64 = 60_000;

pub(super) fn when(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms + 4 * HOUR_MS)
        .map_or_else(String::new, |t| t.format("%m-%d %H:%M:%S").to_string())
}

fn stream(p: &super::Prep) -> &'static str {
    match (p.stick, p.line) {
        (false, false) => "version 4",
        (false, true) => "version 4 still",
        (true, false) => "S",
        (true, true) => "c",
    }
}

/// Stop's distance %, $ in the book behind the stop, the stop in price steps.
fn marks(p: &super::Prep) -> (f64, Option<f64>, f64) {
    let l = &p.lot;
    (
        100.0 * l.stop_share(),
        l.behind,
        (l.stop_px - l.p_in).abs() / l.step,
    )
}

fn known(p: &super::Prep, usd: f64) -> String {
    let l = &p.lot;
    let (stop, behind, steps) = marks(p);
    format!(
        "{}\t{}\t{}\t{}\t{:.0}\t{stop:.3}\t{}\t{steps:.0}\t{}\t{}\t{:.3}\t{}\t{usd:.1}",
        stream(p),
        l.coin,
        l.sd,
        when(l.t_in),
        usd_size(p),
        l.stop_px,
        l.p_out,
        // the sale past the stop, % of the entry: below zero = worse than the stop
        100.0 * f64::from(l.sd) * (l.p_out - l.stop_px) / l.p_in,
        l.how,
        behind.map_or_else(|| "no book".to_owned(), |x| format!("{x:.0}")),
    )
}

fn usd_size(p: &super::Prep) -> f64 {
    p.size.min(super::CAP)
}

/// The grid's largest fall of the closed path: ($, the top's time, the bottom's time).
fn fall_of(d: &Dealt) -> (f64, i64, i64) {
    let (mut sum, mut top, mut top_t) = (0.0_f64, 0.0_f64, i64::MIN);
    let mut worst = (0.0_f64, i64::MIN, i64::MIN);
    for &(t, pnl) in &d.closed {
        sum += pnl;
        if sum > top {
            top = sum;
            top_t = t;
        }
        if top - sum > worst.0 {
            worst = (top - sum, top_t, t);
        }
    }
    worst
}

/// Every lot the deposit took on the grid with its trade.
pub(super) fn taken<'p>(b: &Book<'p>, grid: usize, d: &Dealt) -> Vec<(&'p super::Prep, Trade<'p>)> {
    let Some(g) = b.grids.get(grid) else {
        return Vec::new();
    };
    d.took
        .iter()
        .filter_map(|&(i, size)| {
            let p = g.at.get(i).and_then(|&j| b.prep.get(j))?;
            Some((*p, trade_of(b, g, i, size)?))
        })
        .collect()
}

fn percentile(v: &mut [f64], q: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) * q / 100)
        .copied()
        .unwrap_or(f64::NAN)
}

fn spec_of(name: &str) -> Result<Spec> {
    let found = if name == "c" {
        // c of the first tables: b + still S in the page's room
        let dc = joined()
            .into_iter()
            .find(|x| x.name == "d c, room 1000")
            .context("d c")?;
        Spec {
            name: "c b + still S",
            cap: super::DEPOSIT,
            ..dc
        }
    } else {
        joined()
            .into_iter()
            .find(|x| x.name == name)
            .with_context(|| format!("no row {name}"))?
    };
    Ok(found)
}

pub(super) fn read(
    six: &mut String,
    labels: &mut String,
    g: &Ground<'_>,
    threads: usize,
) -> Result<()> {
    let c = spec_of("c")?;
    let dc = spec_of("d c, room 1000")?;
    let f = g.at(4)?;
    let mut worst: Option<(f64, String, i8, i64)> = None;
    for spec in [c, dc] {
        let b = book(g, f.of(spec), 1.0, None);
        let dealt = real(&b, spec.room());
        let mut marked: Vec<(&super::Prep, f64)> = Vec::new();
        for (grid, d) in dealt.iter().enumerate() {
            let lots = taken(&b, grid, d);
            let (fall, top, bottom) = fall_of(d);
            let _ = writeln!(
                six,
                "{}\tfall of a grid\t4 ms\t{}\tgrid {grid}: {fall:.1} $ from {} to {}",
                g.name,
                spec.name,
                when(top),
                when(bottom)
            );
            let (mut won, mut small, mut small_n) = (0.0, 0.0, 0_usize);
            for (p, t) in &lots {
                if p.stick {
                    marked.push((p, t.pnl));
                    if spec.name == c.name && worst.as_ref().is_none_or(|w| t.pnl < w.0) {
                        worst = Some((t.pnl, p.lot.coin.clone(), p.lot.sd, p.lot.t_in));
                    }
                }
                let inside: f64 = t
                    .pieces
                    .iter()
                    .filter(|x| x.t > top && x.t <= bottom)
                    .map(|x| x.pnl)
                    .sum();
                if inside > 0.0 {
                    won += inside;
                } else if inside < -5.0 {
                    let _ = writeln!(
                        six,
                        "{}\tlot of the fall\t4 ms\t{}\tgrid {grid}\t{}\tin the fall {inside:.1}",
                        g.name,
                        spec.name,
                        known(p, t.pnl)
                    );
                } else if inside < 0.0 {
                    small += inside;
                    small_n += 1;
                }
            }
            let _ = writeln!(
                six,
                "{}\trest of the fall\t4 ms\t{}\tgrid {grid}: {small_n} lots under 5 $ lose {small:.1} $, the winners give {won:.1} $",
                g.name, spec.name
            );
        }
        for (name, q) in [("10th", 10), ("median", 50), ("90th", 90)] {
            for (class, heavy) in [("all stick lots", false), ("lose over 25 $", true)] {
                let part: Vec<&super::Prep> = marked
                    .iter()
                    .filter(|x| !heavy || x.1 < -HEAVY)
                    .map(|x| x.0)
                    .collect();
                let mut stop: Vec<f64> = part.iter().map(|p| marks(p).0).collect();
                let mut behind: Vec<f64> = part.iter().filter_map(|p| marks(p).1).collect();
                let mut steps: Vec<f64> = part.iter().map(|p| marks(p).2).collect();
                let mut size: Vec<f64> = part.iter().map(|p| usd_size(p)).collect();
                let _ = writeln!(
                    six,
                    "{}\tmarks, {name}\t4 ms\t{}\t{class}: {} lots of 4 grids, stop {:.2} %, behind {:.0} $, stop {:.0} steps, order {:.0} $",
                    g.name,
                    spec.name,
                    part.len(),
                    percentile(&mut stop, q),
                    percentile(&mut behind, q),
                    percentile(&mut steps, q),
                    percentile(&mut size, q),
                );
            }
        }
        for (p, pnl) in marked.iter().filter(|x| x.1 < -HEAVY) {
            let _ = writeln!(
                six,
                "{}\tstick lot over 25 $\t4 ms\t{}\tgrid {}\t{}",
                g.name,
                spec.name,
                p.lot.grid,
                known(p, *pnl)
            );
        }
    }
    // without the worst stick of c: a label
    if let Some((pnl, coin, sd, t)) = worst {
        let _ = writeln!(
            six,
            "{}\tworst stick\t4 ms\t{}\t{coin} {sd} {} {pnl:.1} $",
            g.name,
            c.name,
            when(t)
        );
        for spec in [c, dc] {
            let mut prep = f.of(spec);
            prep.retain(|p| {
                !(p.stick
                    && p.lot.coin == coin
                    && p.lot.sd == sd
                    && (p.lot.t_in - t).abs() <= STICK_MS)
            });
            let books = vec![book(g, prep, 1.0, None)];
            let m = super::measure(g, &books, spec.room(), threads)?;
            put(
                labels,
                &Line {
                    range: &g.name,
                    road: "4 ms without the worst stick",
                    row: spec.name,
                    k: 1.0,
                    paired: None,
                },
                &m,
            );
        }
    }
    counts(six, g, &[c, dc])
}

/// The five worst lots of each row's real path at 4 and 3 ms, a lot once over the four grids.
pub(super) fn worst(
    out: &mut String,
    g: &Ground<'_>,
    specs: &[Spec],
    items: &Items<'_>,
) -> Result<()> {
    for flight in [4, 3] {
        for &spec in specs {
            let big = spec.big.map(|(k, cap)| Big { items, k, cap });
            let b = book_under(g, g.at(flight)?.of(spec), 1.0, big, spec.caps);
            let mut lots: Vec<(f64, f64, &super::Prep)> = Vec::new();
            for (grid, d) in real(&b, spec.room()).iter().enumerate() {
                lots.extend(taken(&b, grid, d).iter().map(|(p, t)| (t.pnl, t.size, *p)));
            }
            lots.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut seen: Vec<(&str, i8, i64)> = Vec::new();
            for (pnl, size, p) in lots {
                let l = &p.lot;
                if seen
                    .iter()
                    .any(|x| x.0 == l.coin && x.1 == l.sd && (x.2 - l.t_in).abs() <= STICK_MS)
                {
                    continue;
                }
                seen.push((&l.coin, l.sd, l.t_in));
                let _ = writeln!(
                    out,
                    "{}\t{flight} ms\t{}\t{}\t{}\t{}\t{}\t{}\torder {size:.0} $\tstop {:.3} %\t{pnl:.1} $",
                    g.name,
                    spec.name,
                    seen.len(),
                    stream(p),
                    l.coin,
                    l.sd,
                    when(l.t_in),
                    100.0 * l.stop_share(),
                );
                if seen.len() == 5 {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Stick lots a grid taken and losing over 25 $, on each road (as in life: the mean of the draws).
fn counts(six: &mut String, g: &Ground<'_>, specs: &[Spec]) -> Result<()> {
    let crowd = crowded(g)?;
    for &spec in specs {
        let mut roads: Vec<(&str, Vec<Vec<&super::Prep>>)> = vec![
            ("3 ms", vec![g.at(3)?.of(spec)]),
            ("4 ms", vec![g.at(4)?.of(spec)]),
        ];
        for (road, way_ms) in WAYS {
            let sets = (0..LIFE_DRAWS)
                .map(|d| life(g, spec, d, way_ms, &crowd))
                .collect::<Result<Vec<_>>>()?;
            roads.push((road, sets));
        }
        for (road, sets) in roads {
            let (mut all, mut heavy, mut lost) = (0.0, 0.0, 0.0);
            let n = super::n_of(sets.len().max(1)) * 4.0;
            for set in sets {
                let b = book(g, set, 1.0, None);
                for (grid, d) in real(&b, spec.room()).iter().enumerate() {
                    for (p, t) in taken(&b, grid, d) {
                        if p.stick {
                            all += 1.0 / n;
                            if t.pnl < -HEAVY {
                                heavy += 1.0 / n;
                                lost += t.pnl / n;
                            }
                        }
                    }
                }
            }
            let _ = writeln!(
                six,
                "{}\tcount\t{road}\t{}\t{all:.0} stick lots a grid, {heavy:.2} lose over 25 $ ({lost:.0} $ together)",
                g.name, spec.name
            );
        }
    }
    Ok(())
}
