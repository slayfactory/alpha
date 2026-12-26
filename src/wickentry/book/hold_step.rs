//! `book hold --by-step` (TK-1125, H-590): beside every cell a `step-` book, live's lots on the fine price step and the cell's on the
//! coarse one, on one deposit; the coarse set alone; the lots that found no room, and the coins and coin-hours behind each difference.

use std::collections::BTreeMap;

use super::super::{num, Lot, Table, GRIDS};
use super::a_grid;

/// A step book's id is the cell's and this.
pub const STEP: u32 = 200_000;
/// How many coins and coin-hours are named for a book, at each end.
const TOP: usize = 5;
const HOUR_MS: i64 = 3_600_000;

/// Does lot `l` belong to the step book of `cell`: live on the fine step, the cell on the coarse one.
pub fn in_step(l: &Lot, cell: u32, base: u32) -> bool {
    if l.fine() {
        l.cell == base
    } else {
        l.cell == cell
    }
}

fn usd(v: &[&Lot]) -> f64 {
    v.iter().map(|l| l.usd()).sum::<f64>() / GRIDS
}

pub fn refused_table() -> Table {
    Table::new(
        "hold-refused.tsv",
        "set kind cell lots granted refused usd_granted usd_refused",
    )
}

/// One book of one set: every lot of its cells against the lots the deposit took.
pub fn refused(t: &mut Table, set: &str, kind: &str, cell: u32, all: &[&Lot], granted: &[&Lot]) {
    t.push(&[
        set.into(),
        kind.into(),
        cell.to_string(),
        a_grid(all.len()),
        a_grid(granted.len()),
        a_grid(all.len().saturating_sub(granted.len())),
        num(usd(granted)),
        num(usd(all) - usd(granted)),
    ]);
}

pub fn attack_table() -> Table {
    Table::new("hold-attack.tsv", "set kind cell by rank what usd_diff")
}

/// The coins and the coin-hours (UTC) with the largest and the smallest $ of `v` less `was`, a grid.
pub fn attack(t: &mut Table, set: &str, kind: &str, cell: u32, v: &[&Lot], was: &[&Lot]) {
    let mut coins: BTreeMap<String, f64> = BTreeMap::new();
    let mut hours: BTreeMap<String, f64> = BTreeMap::new();
    for (lots, sign) in [(v, 1.0), (was, -1.0)] {
        for l in lots {
            let d = sign * l.usd() / GRIDS;
            *coins.entry(l.coin.clone()).or_insert(0.0) += d;
            let h = l.t_in.div_euclid(HOUR_MS);
            let at = format!(
                "{} day {} {:02}h",
                l.coin,
                h.div_euclid(24),
                h.rem_euclid(24)
            );
            *hours.entry(at).or_insert(0.0) += d;
        }
    }
    for (by, map) in [("coin", coins), ("coin-hour", hours)] {
        let mut all: Vec<(String, f64)> = map.into_iter().filter(|x| x.1 != 0.0).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let low = all.len().saturating_sub(TOP).max(TOP);
        for (rank, (what, d)) in all.iter().enumerate() {
            if rank < TOP || rank >= low {
                t.push(&[
                    set.into(),
                    kind.into(),
                    cell.to_string(),
                    by.into(),
                    rank.to_string(),
                    what.clone(),
                    num(*d),
                ]);
            }
        }
    }
}
