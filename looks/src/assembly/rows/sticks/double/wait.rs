//! H-643 (`kb/task/TK-1125/stick-wait.md`): the sticks' lots under a shorter wait of the limit at the stop, for the tables of
//! `alpha-rows`; version 4's lots keep 100 ms. Owner: «ну давай ещзе поищешь взлом для сокращения риска».

use std::collections::BTreeMap;

use anyhow::{Context, Result};

use super::{grounds, n_of, Ground, Pair, Prep};
use crate::assembly::read::Cell;

/// The moments the count reads the limit's fill by, ms from its arrival.
const BY: [i64; 6] = [0, 5, 10, 20, 50, 100];

fn stopped(cell: &Cell, p: &Prep) -> bool {
    cell.study.cases.meta.get(p.at).is_some_and(|m| m.how == 4)
}

/// A stick's lot under the wait at place `k` of the list: a stopped lot's exit is the stored one (a wait of 0, or a limit
/// that took at its arrival) or the limit's under that wait.
fn swapped(cell: &Cell, p: &mut Prep, k: usize, wait: i64) {
    let Some(own) = cell.study.cases.lots.get(p.at) else {
        return;
    };
    if !stopped(cell, p) {
        return;
    }
    let got = cell.reads.get(p.at).and_then(|r| r.wait.as_ref());
    let (t, net) = got
        .filter(|_| wait > 0)
        .and_then(|w| w.exits.get(k).copied().flatten())
        .unwrap_or((own.t_out, own.net));
    p.lot.t_out = t;
    p.lot.net = net;
}

/// The grounds with every stick's lot under the wait at place `k`.
pub(super) fn under<'a>(pairs: &[Pair<'a>], k: usize, wait: i64) -> Result<Vec<Ground<'a>>> {
    let mut out = grounds(pairs)?;
    for g in &mut out {
        for f in &mut g.flights {
            let cell = cell_of(pairs, &g.name, f.flight)?;
            for p in
                f.s.iter_mut()
                    .chain(f.c.iter_mut())
                    .chain(f.s_long.iter_mut())
                    .chain(f.c_long.iter_mut())
            {
                swapped(cell, p, k, wait);
            }
        }
    }
    Ok(out)
}

fn cell_of<'a>(pairs: &[Pair<'a>], range: &str, flight: i64) -> Result<&'a Cell> {
    Ok(pairs
        .iter()
        .find(|p| p.range == range && p.flight == flight)
        .with_context(|| format!("{range}: no pair at {flight} ms"))?
        .s)
}

/// No $: the sticks' lots a grid (the table's, of any life) by the ms by which their limit at the stop filled, and those
/// with no sale of the walk.
pub(super) fn count(pairs: &[Pair<'_>], g: &Ground<'_>) -> Result<()> {
    for f in &g.flights {
        let cell = cell_of(pairs, &g.name, f.flight)?;
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for p in f.s.iter().chain(&f.c).chain(&f.s_long).chain(&f.c_long) {
            *by.entry("all".to_owned()).or_default() += 1;
            if !stopped(cell, p) {
                continue;
            }
            *by.entry("stopped".to_owned()).or_default() += 1;
            let name = match cell.reads.get(p.at).and_then(|r| r.wait.as_ref()) {
                None => "no crossing or no walk".to_owned(),
                Some(w) if w.at_once => "took at arrival".to_owned(),
                Some(w) => {
                    if w.unwalked {
                        *by.entry("a later sale not walked".to_owned()).or_default() += 1;
                    }
                    w.filled_ms
                        .and_then(|ms| BY.iter().find(|&&x| ms <= x))
                        .map_or_else(
                            || "not within 100 ms".to_owned(),
                            |x| format!("filled by {x:03} ms"),
                        )
                }
            };
            *by.entry(name).or_default() += 1;
        }
        for (name, n) in by {
            println!(
                "wait-count\t{}\t{} ms\t{name}\t{:.2}",
                g.name,
                f.flight,
                n_of(n) / 4.0
            );
        }
    }
    Ok(())
}
