//! `book quiet` (TK-1125, В-361): the state in place of the 60 s quiet minute. Cell 1504 (the live rule) against its copy with `bh=1`: our own
//! order or lot, not a clock, keeps a coin's side from the next blow. Without `--walk` the blind part: counts of orders and lots, no $. With
//! `--walk`: both cells on one 500 $ deposit (the formulas of the re-check map, `recheck.rs`), the difference with its band, the lots kept,
//! new and lost, and the new lots by the time since the blow before.
//!
//! Owner: «таймер мне совсем не нравится» · «да если был новый импульс мы пока такое рассматриваем».

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::delay::{read_lots, read_orders, Order};
use super::{
    blocks_of, float, grant, load_based, matched, minus, num, read_days, step_before, Lot, Read,
    Table, DEPOSIT, GRIDS, R_USD, SETS,
};

pub const BASE: u32 = 1504;
/// 1504 with `bh=1`.
pub const STATE: u32 = 1951;
/// The rows of the new lots: no blow before, then by the time from it.
const ROWS: [&str; 4] = ["first", "under_15s", "15_to_60s", "over_60s"];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub days: PathBuf,
    /// none = the blind part
    pub walk: Option<PathBuf>,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
}

/// The blows of each (grid, coin, side) that either cell sent an order for or gave up.
type Blows = HashMap<(u32, String, i8), BTreeSet<i64>>;

fn blows_of(orders: &[Order]) -> Blows {
    let mut out: Blows = HashMap::new();
    for o in orders {
        out.entry((o.phase, o.coin.clone(), o.sd))
            .or_default()
            .insert(o.t_blow);
    }
    out
}

/// The row of `ROWS` for a lot: the time from the blow before its own of the same grid, coin and side.
fn since(blows: &Blows, l: &Lot) -> &'static str {
    let before = blows
        .get(&(l.phase, l.coin.clone(), l.sd))
        .and_then(|s| s.range(..l.t_blow).next_back());
    match before.map(|&t| l.t_blow - t) {
        None => "first",
        Some(d) if d < 15_000 => "under_15s",
        Some(d) if d <= 60_000 => "15_to_60s",
        Some(_) => "over_60s",
    }
}

/// The lots of `cell` with a partner in `base` (kept) and without one (new), the lots of `base` without one (lost) and the partners of the kept.
fn split<'a>(base: &[&'a Lot], cell: &[&'a Lot]) -> [Vec<&'a Lot>; 4] {
    let pairs = matched(base, cell);
    let in_b: BTreeSet<usize> = pairs.iter().map(|p| p.0).collect();
    let in_c: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
    let of = |v: &[&'a Lot], keep: &BTreeSet<usize>, yes: bool| -> Vec<&'a Lot> {
        v.iter()
            .enumerate()
            .filter(|(i, _)| keep.contains(i) == yes)
            .map(|(_, &l)| l)
            .collect()
    };
    [
        of(cell, &in_c, true),
        of(cell, &in_c, false),
        of(base, &in_b, false),
        of(base, &in_b, true),
    ]
}

fn count(n: usize) -> String {
    num(float(n) / GRIDS)
}

fn sum_r(v: &[&Lot]) -> f64 {
    v.iter().map(|l| l.usd() / R_USD).sum::<f64>() / GRIDS
}

fn ours(c: u32) -> bool {
    c == BASE || c == STATE
}

fn blind(args: &Args) -> Result<()> {
    let days = read_days(&args.days)?;
    let orders = read_orders(&args.runs, ours)?;
    let held = read_lots(&args.runs, &orders, &days, ours)?;
    let blows = blows_of(&orders);
    let steps: Vec<Option<f64>> = orders
        .iter()
        .map(|o| {
            step_before(
                &Lot {
                    coin: o.coin.clone(),
                    t_blow: o.t_blow,
                    p_in: o.price,
                    ..Lot::default()
                },
                &days,
            )
        })
        .collect();
    let mut o_t = Table::new(
        "quiet-blind-orders.tsv",
        "set cell blows sent never_sent filled sent_not_filled refused rejected_sends",
    );
    let mut l_t = Table::new(
        "quiet-blind-lots.tsv",
        "set cell lots taken no_room kept new lost",
    );
    let mut n_t = Table::new("quiet-blind-new.tsv", "set since new_lots");
    for (set, s) in SETS {
        let of_cell = |cell: u32| -> Vec<&Lot> {
            held.iter()
                .map(|h| &h.lot)
                .filter(|l| l.cell == cell && l.in_set(s))
                .collect()
        };
        let base = grant(&of_cell(BASE));
        for cell in [BASE, STATE] {
            let of: Vec<&Order> = orders
                .iter()
                .zip(&steps)
                .filter(|(o, &step)| {
                    let l = Lot {
                        step,
                        ..Lot::default()
                    };
                    o.cell == cell && l.in_set(s)
                })
                .map(|(o, _)| o)
                .collect();
            let n = |f: &dyn Fn(&Order) -> bool| of.iter().filter(|o| f(o)).count();
            o_t.push(&[
                set.into(),
                cell.to_string(),
                count(of.len()),
                count(n(&|o| o.t_order > 0)),
                count(n(&|o| o.t_order == 0)),
                count(n(&|o| o.filled)),
                count(n(&|o| o.t_order > 0 && !o.filled)),
                count(n(&|o| o.gone == "refused")),
                count(
                    of.iter()
                        .map(|o| usize::try_from(o.rejected).unwrap_or(0))
                        .sum(),
                ),
            ]);
            let all = of_cell(cell);
            let v = grant(&all);
            let [kept, new, lost, _] = split(&base, &v);
            l_t.push(&[
                set.into(),
                cell.to_string(),
                count(all.len()),
                count(v.len()),
                count(all.len() - v.len()),
                count(kept.len()),
                count(new.len()),
                count(lost.len()),
            ]);
            if cell == STATE {
                for row in ROWS {
                    n_t.push(&[
                        set.into(),
                        row.into(),
                        count(new.iter().filter(|l| since(&blows, l) == row).count()),
                    ]);
                }
            }
        }
    }
    for t in [&o_t, &l_t, &n_t] {
        t.write(&args.out)?;
    }
    Ok(())
}

fn money(args: &Args, walk: &Path) -> Result<()> {
    let (names, days, mut lots) = load_based(&args.runs, walk, &args.days, BASE)?;
    // the step of the day before, as `short.rs` cuts the fine step
    for l in &mut lots {
        l.step = step_before(l, &days);
    }
    let blows = blows_of(&read_orders(&args.runs, ours)?);
    let mut cells: BTreeMap<u32, Vec<&Lot>> = BTreeMap::new();
    for l in &lots {
        cells.entry(l.cell).or_default().push(l);
    }
    for v in cells.values_mut() {
        v.sort_by(|a, b| (a.phase, a.t_in, &a.coin, a.sd).cmp(&(b.phase, b.t_in, &b.coin, b.sd)));
    }
    let read = Read {
        names: &names,
        cells,
        base: BASE,
        only: vec![BASE, STATE],
        draws: args.draws,
        seed: args.seed,
    };
    let mut r_t = Table::new(
        "quiet-rows.tsv",
        "set cell usd pct usd_lo usd_hi d_vs_1504 d_lo d_hi taken kept new lost kept_r kept_r_at_1504 new_r lost_r",
    );
    let mut n_t = Table::new("quiet-new.tsv", "set since lots sum_r mean_r");
    for (set, s) in SETS {
        let held = |cell: u32| -> Vec<&Lot> {
            let v: Vec<&Lot> = read
                .lots(cell)
                .iter()
                .copied()
                .filter(|l| l.in_set(s))
                .collect();
            grant(&v)
        };
        let base = held(BASE);
        let at_base = blocks_of(base.iter().copied(), Lot::usd);
        for cell in [BASE, STATE] {
            let v = held(cell);
            let blocks = blocks_of(v.iter().copied(), Lot::usd);
            let total: f64 = blocks.iter().sum();
            let (_, lo, hi, _, _) = read.band(&blocks);
            let (d, d_lo, d_hi, _, _) = read.band(&minus(&blocks, &at_base));
            let [kept, new, lost, was] = split(&base, &v);
            r_t.push(&[
                set.into(),
                cell.to_string(),
                num(total),
                num(total / DEPOSIT * 100.0),
                num(lo),
                num(hi),
                num(d),
                num(d_lo),
                num(d_hi),
                count(v.len()),
                count(kept.len()),
                count(new.len()),
                count(lost.len()),
                num(sum_r(&kept)),
                num(sum_r(&was)),
                num(sum_r(&new)),
                num(sum_r(&lost)),
            ]);
            if cell == STATE {
                for row in ROWS {
                    let of: Vec<&Lot> = new
                        .iter()
                        .copied()
                        .filter(|l| since(&blows, l) == row)
                        .collect();
                    let sum = sum_r(&of);
                    n_t.push(&[
                        set.into(),
                        row.into(),
                        count(of.len()),
                        num(sum),
                        num(sum * GRIDS / float(of.len())),
                    ]);
                }
            }
        }
    }
    for t in [&r_t, &read.books(), &n_t] {
        t.write(&args.out)?;
    }
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    match &args.walk {
        None => blind(args),
        Some(walk) => money(args, walk),
    }
}

#[cfg(test)]
#[path = "quiet_tests.rs"]
mod tests;
