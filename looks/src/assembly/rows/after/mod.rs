//! H-631 (`kb/task/TK-1125/after-fill.md`): the first 100 ms after our fill. Version 4 (a third taken) on its stored lots: what an
//! all-knowing eye would save with a limit on the bounce, and whether the tape of those ms says which lot is still flying.
//! Owner: «где купить в конце палки так чтобы ебало себе не сломать если что».

mod measure;
mod signs;

use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

use super::super::read::{Cell, Range};
use super::super::Args;
use super::versions::{reward, versions};
use super::{dealt, prepare, Prep, CAP};
use crate::exit_ahead::orders::{MAKER, TAKER};
use crate::fastturn::money::{stats, Stats};
use crate::riskset::money::{granted, parted, taking, Trade};
use measure::{measures, Measure};

/// The marks after the fill, ms.
pub(super) const MARKS: [i64; 4] = [5, 20, 50, 100];
/// The two exits: a limit at our fill price, and one half way from the furthest print back to it.
pub(super) const EXITS: [&str; 2] = ["at the fill", "half way back"];
/// How the new order fills: by prints strictly beyond it (all of a print, or the site's share of it), and beside them a plain limit
/// that takes at once, at its own price and the taker's fee, when the best already stands beyond it at the arrival.
#[derive(Clone, Copy)]
pub(super) struct Fill {
    name: &'static str,
    share: f64,
    takes: bool,
}
const FILLS: [Fill; 3] = [
    Fill {
        name: "all",
        share: 1.0,
        takes: false,
    },
    Fill {
        name: "10%",
        share: 0.1,
        takes: false,
    },
    Fill {
        name: "takes at arrival",
        share: 1.0,
        takes: true,
    },
];
const DEPOSIT: f64 = 500.0;
/// Version 4's $ and fall %, by the first day of the range: a reading that does not give them stops.
const GATE: [(&str, f64, f64); 2] = [("2026-02-01", 4_404.0, 10.3), ("2026-10-01", 1_377.0, 9.7)];

/// One lot dealt with the new limit of mark `w`, exit `x`, on what is left of it; `None` = closed before the limit arrives.
fn replaced<'a>(p: &'a Prep, m: &Measure, w: usize, x: usize, fill: Fill) -> Option<Trade<'a>> {
    let l = &p.lot;
    let at = l.t_in + *MARKS.get(w)? + 2 * l.flight;
    if l.t_out <= at {
        return None;
    }
    let size = p.size.min(CAP);
    let order = m.orders.get(w)?.get(x)?;
    let (price, part, before): (f64, f64, Vec<(i64, f64)>) = match &p.take {
        Some((price, part, quals)) => (
            *price,
            *part,
            quals.iter().copied().filter(|q| q.0 < at).collect(),
        ),
        None => (l.p_in, 0.0, Vec::new()),
    };
    let sold = before
        .iter()
        .map(|q| q.1)
        .sum::<f64>()
        .min(size * part / l.p_in);
    let rest = 1.0 - sold * l.p_in / size;
    let now = fill.takes && order.takes;
    let new: Vec<(i64, f64)> = if now {
        vec![(at, size / l.p_in)]
    } else {
        order
            .quals
            .iter()
            .map(|&(t, c)| (t, c * fill.share))
            .collect()
    };
    let mut out = parted(
        l,
        size,
        &[(price, part, &before), (order.price, rest, &new)],
        l.t_out,
        l.net,
    );
    if now {
        for piece in out.pieces.iter_mut().filter(|q| q.t == at) {
            piece.pnl -= piece.freed / l.p_in * order.price * (TAKER - MAKER);
        }
        out.pnl = out.pieces.iter().map(|q| q.pnl).sum();
    }
    Some(out)
}

fn stored<'a>(p: &'a Prep) -> Trade<'a> {
    let size = p.size.min(CAP);
    match &p.take {
        Some((price, part, quals)) => taking(&p.lot, size, *price, *part, quals.iter().copied()),
        None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
    }
}

/// The deposit dealt with the lots `marked` names under the new limit, the rest as stored.
pub(super) fn treated<'a>(
    preps: &'a [Prep],
    ms: &[Measure],
    marked: &dyn Fn(usize, &Measure) -> bool,
    (w, x, fill): (usize, usize, Fill),
) -> Vec<Trade<'a>> {
    let all = preps
        .iter()
        .zip(ms)
        .enumerate()
        .map(|(i, (p, m))| {
            marked(i, m)
                .then(|| replaced(p, m, w, x, fill))
                .flatten()
                .unwrap_or_else(|| stored(p))
        })
        .collect();
    granted(all)
}

/// `usd, fall, fall % of the deposit, risk / reward, won %, lots a grid`.
pub(super) fn numbers(cell: &Cell, v: &[Trade<'_>]) -> (Stats, f64) {
    let s = stats(&cell.study.cases, v);
    let rr = reward(&v.iter().collect::<Vec<_>>());
    (s, rr)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Flying lots among the dealt ones: their share, and their share of the minuses.
fn flying_shares(preps: &[Prep], ms: &[Measure], v: &[Trade<'_>]) -> (f64, f64) {
    let flying: std::collections::HashSet<usize> = preps
        .iter()
        .zip(ms)
        .filter(|(_, m)| m.flying)
        .map(|(p, _)| std::ptr::from_ref(&p.lot).addr())
        .collect();
    let of = |t: &Trade<'_>| flying.contains(&std::ptr::from_ref(t.l).addr());
    let n = count(v.iter().filter(|t| of(t)).count()) / count(v.len().max(1));
    let minus = |only: bool| -> f64 {
        v.iter()
            .filter(|t| t.pnl < 0.0 && (!only || of(t)))
            .map(|t| t.pnl)
            .sum()
    };
    (100.0 * n, 100.0 * minus(true) / minus(false).min(-1e-9))
}

/// Why the ceiling is what it is: of the dealt flying lots, how many still hold coins when the new order arrives, how much of
/// their minuses those are, and how long after the fill the stored exit comes.
fn reach(
    out: &mut String,
    r: &Range,
    flight: i64,
    preps: &[Prep],
    ms: &[Measure],
    dealt: &[Trade<'_>],
) {
    let flying: std::collections::HashSet<usize> = preps
        .iter()
        .zip(ms)
        .filter(|(_, m)| m.flying)
        .map(|(p, _)| std::ptr::from_ref(&p.lot).addr())
        .collect();
    let fly: Vec<&Trade<'_>> = dealt
        .iter()
        .filter(|t| flying.contains(&std::ptr::from_ref(t.l).addr()))
        .collect();
    let mut wait: Vec<i64> = fly.iter().map(|t| t.l.t_out - t.l.t_in).collect();
    wait.sort_unstable();
    let q = |k: usize| wait.get(wait.len() * k / 4).copied().unwrap_or(0);
    let minus = |v: &mut dyn Iterator<Item = &&Trade<'_>>| -> f64 {
        v.filter(|t| t.pnl < 0.0).map(|t| t.pnl).sum()
    };
    let all = minus(&mut fly.iter()).min(-1e-9);
    for mark in MARKS {
        let open = |t: &&&Trade<'_>| t.l.t_out > t.l.t_in + mark + 2 * t.l.flight;
        let held = minus(&mut fly.iter().filter(open));
        let _ = writeln!(
            out,
            "{}\t{flight}\t{mark}\t{:.2}\t{:.2}\t{:.1}\t{}\t{}\t{}",
            r.name,
            count(fly.len()) / 4.0,
            count(fly.iter().filter(open).count()) / 4.0,
            100.0 * held / all,
            q(1),
            q(2),
            q(3)
        );
    }
}

pub(in super::super) fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    let row = versions()[4];
    let mut ceiling = String::from(
        "range\tflight\tw_ms\texit\tshare\tmarked\topen_marked\tcrossing_at_arrival\tusd\tfall\tfall_pct\trisk_reward\twon\tlots\tless_v4_usd\tless_v4_fall\n",
    );
    let mut counts =
        String::from("range\tflight\tdealt_lots\tflying_pct\tflying_share_of_minuses_pct\n");
    let mut table = signs::Table::default();
    let mut gone = String::from(
        "range\tflight\tw_ms\tflying_dealt\topen_at_arrival\topen_share_of_flying_minuses_pct\tms_fill_to_exit_p25\tp50\tp75\n",
    );
    for r in ranges {
        for &flight in &a.flights {
            let cell = r.cell(flight, row.near, false).context("cell")?;
            let preps = prepare(cell, &row, false);
            let ms = measures(a, r, cell, &preps)?;
            let base = dealt(&preps, 1.0);
            let (b, brr) = numbers(cell, &base);
            let day = r.name.split('_').next().unwrap_or("");
            if flight == 4 {
                let &(_, usd, fall) = GATE.iter().find(|g| g.0 == day).context("no gate")?;
                ensure!(
                    (b.usd - usd).abs() < 0.6 && (100.0 * b.fall / DEPOSIT - fall).abs() < 0.06,
                    "{}: version 4 is {:.2} $ / {:.2} %, the gate asks {usd} / {fall}",
                    r.name,
                    b.usd,
                    100.0 * b.fall / DEPOSIT
                );
                println!(
                    "{}: gate holds, version 4 {:.1} $ / {:.2} %",
                    r.name,
                    b.usd,
                    100.0 * b.fall / DEPOSIT
                );
            }
            let _ = writeln!(
                ceiling,
                "{}\t{flight}\t-\tversion 4\t-\t0\t0\t0\t{:.2}\t{:.2}\t{:.2}\t{brr:.2}\t{:.1}\t{:.2}\t0.00\t0.00",
                r.name,
                b.usd,
                b.fall,
                100.0 * b.fall / DEPOSIT,
                b.won,
                b.trades
            );
            let (fly, share) = flying_shares(&preps, &ms, &base);
            let _ = writeln!(
                counts,
                "{}\t{flight}\t{:.2}\t{fly:.1}\t{share:.1}",
                r.name, b.trades
            );
            for (w, &mark) in MARKS.iter().enumerate() {
                for (x, exit) in EXITS.iter().enumerate() {
                    for fill in FILLS {
                        let label = fill.name;
                        let v = treated(&preps, &ms, &|_, m| m.flying, (w, x, fill));
                        let (s, rr) = numbers(cell, &v);
                        let marked = preps.iter().zip(&ms).filter(|(_, m)| m.flying);
                        let open = marked
                            .clone()
                            .filter(|(p, _)| p.lot.t_out > p.lot.t_in + mark + 2 * p.lot.flight);
                        let crossing = open
                            .clone()
                            .filter(|(_, m)| {
                                m.orders
                                    .get(w)
                                    .and_then(|o| o.get(x))
                                    .is_some_and(|o| o.crossing)
                            })
                            .count();
                        let _ = writeln!(
                            ceiling,
                            "{}\t{flight}\t{mark}\t{exit}\t{label}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{rr:.2}\t{:.1}\t{:.2}\t{:.2}\t{:.2}",
                            r.name,
                            count(marked.count()) / 4.0,
                            count(open.count()) / 4.0,
                            count(crossing) / 4.0,
                            s.usd,
                            s.fall,
                            100.0 * s.fall / DEPOSIT,
                            s.won,
                            s.trades,
                            s.usd - b.usd,
                            s.fall - b.fall
                        );
                    }
                }
            }
            reach(&mut gone, r, flight, &preps, &ms, &base);
            table.add(&r.name, flight, &preps, &ms, &base);
        }
    }
    let (signs, picks) = table.tables();
    for (name, text) in [
        ("ceiling.tsv", &ceiling),
        ("counts.tsv", &counts),
        ("reach.tsv", &gone),
        ("signs.tsv", &signs),
        ("picks.tsv", &picks),
    ] {
        std::fs::write(a.out.join(name), text).with_context(|| name)?;
        print!("== {name}\n{text}");
    }
    Ok(())
}
