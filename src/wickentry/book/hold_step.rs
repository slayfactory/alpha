//! `book hold --by-step` (TK-1125, H-590): beside every cell a `step-` book, live's lots on the fine price step and the cell's on the
//! coarse one, on one deposit; the coarse set alone; the lots that found no room, and the coins and coin-hours behind each difference.

use std::collections::BTreeMap;

use super::super::{
    blocks_of, drawdown_of, float, grant, mean, minus, num, Lot, Table, DAY_MS, DEPOSIT, GRIDS,
    R_USD,
};
use super::{a_grid, band, coin_days, Args};

/// A step book's id is the cell's and this.
pub const STEP: u32 = 200_000;
/// How many coins and coin-hours are named for a book, at each end.
const TOP: usize = 5;
const HOUR_MS: i64 = 3_600_000;
/// The evening left out: 23 October 19:55 to 24 October 01:30 UTC, ms.
const EVENING: (i64, i64) = (20_749 * DAY_MS + 71_700_000, 20_750 * DAY_MS + 5_400_000);
/// How many of a book's coins the cut `best3` takes away.
const BEST: usize = 3;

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

pub fn cuts_table() -> Table {
    Table::new(
        "hold-cuts.tsv",
        "set kind cell cut usd pct dd_usd live_usd live_dd diff cd_lo cd_hi coins",
    )
}

fn drawdown(v: &[&Lot]) -> f64 {
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for l in v {
        by.entry(l.phase).or_default().push((l.t_out, l.usd()));
    }
    mean(
        &by.values_mut()
            .map(|x| drawdown_of(x).0)
            .collect::<Vec<_>>(),
    )
}

/// The `BEST` coins of the lots `taken` by $.
fn best_coins(taken: &[&Lot]) -> Vec<String> {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for l in taken {
        *by.entry(&l.coin).or_insert(0.0) += l.usd();
    }
    let mut all: Vec<(&str, f64)> = by.into_iter().collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.into_iter()
        .take(BEST)
        .map(|x| x.0.to_string())
        .collect()
}

/// A book without the evening and without its own three best coins, beside live cut the same way; the deposit is given out anew.
pub fn cuts(
    t: &mut Table,
    set: &str,
    kind: &str,
    cell: u32,
    all: &[&Lot],
    live: &[&Lot],
    args: &Args,
) {
    let coins = best_coins(&grant(all));
    let evening = |l: &Lot| l.t_in >= EVENING.0 && l.t_in < EVENING.1;
    for cut in ["evening", "best3"] {
        let stays = |l: &&&Lot| match cut {
            "evening" => !evening(l),
            _ => !coins.contains(&l.coin),
        };
        let v = grant(&all.iter().filter(stays).copied().collect::<Vec<_>>());
        let was = grant(&live.iter().filter(stays).copied().collect::<Vec<_>>());
        let (lo, hi) = band(&coin_days(&v, &was), args.draws, args.seed);
        t.push(&[
            set.into(),
            kind.into(),
            cell.to_string(),
            cut.into(),
            num(usd(&v)),
            num(usd(&v) / DEPOSIT * 100.0),
            num(drawdown(&v)),
            num(usd(&was)),
            num(drawdown(&was)),
            num(usd(&v) - usd(&was)),
            num(lo),
            num(hi),
            if cut == "best3" {
                coins.join(",")
            } else {
                "-".into()
            },
        ]);
    }
}

pub fn against_fine_table() -> Table {
    Table::new(
        "hold-against-fine.tsv",
        "kind cell usd pct dd_usd live_fine_usd live_fine_pct live_fine_dd diff cd_lo cd_hi d_lo d_hi",
    )
}

/// A book on every contract against live on the fine step alone, each on its own deposit: what a robot that trades live's step today
/// would get by taking the book.
pub fn against_fine(
    t: &mut Table,
    kind: &str,
    cell: u32,
    v: &[&Lot],
    live_fine: &[&Lot],
    args: &Args,
) {
    let (lo, hi) = band(&coin_days(v, live_fine), args.draws, args.seed);
    let blocks = minus(
        &blocks_of(v.iter().copied(), Lot::usd),
        &blocks_of(live_fine.iter().copied(), Lot::usd),
    );
    let (d_lo, d_hi) = band(&blocks, args.draws, args.seed);
    t.push(&[
        kind.into(),
        cell.to_string(),
        num(usd(v)),
        num(usd(v) / DEPOSIT * 100.0),
        num(drawdown(v)),
        num(usd(live_fine)),
        num(usd(live_fine) / DEPOSIT * 100.0),
        num(drawdown(live_fine)),
        num(usd(v) - usd(live_fine)),
        num(lo),
        num(hi),
        num(d_lo),
        num(d_hi),
    ]);
}

pub fn parts_table() -> Table {
    Table::new(
        "hold-parts.tsv",
        "kind cell step when lots usd r model_usd usd_a_lot model_usd_a_lot",
    )
}

/// Which lots a part takes.
type Part = (&'static str, fn(&Lot) -> bool);

/// The two price steps of one book's granted lots (one deposit for both), by month and side: the money of the walk and of the tape.
pub fn parts(t: &mut Table, kind: &str, cell: u32, v: &[&Lot]) {
    let whens: [Part; 6] = [
        ("all", |_| true),
        ("Oct", |l| l.month() == 0),
        ("Nov", |l| l.month() == 1),
        ("Dec", |l| l.month() == 2),
        ("long", |l| l.sd > 0),
        ("short", |l| l.sd < 0),
    ];
    for (step, fine) in [("fine", true), ("coarse", false)] {
        for (when, of) in whens {
            let x: Vec<&Lot> = v
                .iter()
                .copied()
                .filter(|l| l.fine() == fine && of(l))
                .collect();
            let model = x.iter().map(|l| l.model_bps * l.size * 1e-4).sum::<f64>() / GRIDS;
            let lots = float(x.len()) / GRIDS;
            t.push(&[
                kind.into(),
                cell.to_string(),
                step.into(),
                when.into(),
                num(lots),
                num(usd(&x)),
                num(usd(&x) / R_USD),
                num(model),
                num(usd(&x) / lots),
                num(model / lots),
            ]);
        }
    }
}
