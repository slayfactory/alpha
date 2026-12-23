//! `book quiet` (TK-1125, В-361): the state in place of the 60 s quiet minute. Cell 1504 (the live rule) against its copy with `bh=1`: our own
//! order or lot, not a clock, keeps a coin's side from the next blow. Without `--walk` the blind part: counts of orders and lots, no $. With
//! `--walk`: both cells on one 500 $ deposit (the formulas of the re-check map, `recheck.rs`), the difference with its band, the lots kept,
//! new and lost, the new lots by the time since the blow before, the new blows and lots by where they stand and what ended the side before,
//! the chains of one fall and the three numbers of the page's rule. The blind part also checks the state cell's own log (PS-1521).
//!
//! Owner: «таймер мне совсем не нравится» · «да если был новый импульс мы пока такое рассматриваем».

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::delay::{read_lots, read_orders, Held, Order};
use super::{
    blocks_of, float, grant, load_based, matched, minus, num, read_days, step_before, Lot, Read,
    Table, DEPOSIT, GRIDS, R_USD, SETS,
};
use crate::wickentry::book::read::drawdown_of;

pub const BASE: u32 = 1504;
/// 1504 with `bh=1`.
pub const STATE: u32 = 1951;
/// The robot learns of a lot's exit this long after it (the cell's `bf`).
pub(super) const LEARN_MS: i64 = 4;
/// A blow sooner than this after the side's last end is in the same chain.
pub(super) const CHAIN_MS: i64 = 60_000;
/// Our bar for one chain's loss, R.
const CHAIN_BAR_R: f64 = -5.0;
/// Where a new blow stands against the extreme of the side's order before it.
const WHERE: [&str; 3] = ["first", "beyond", "within"];
/// What ended the side before a new blow.
const AFTER: [&str; 4] = ["nothing", "stop", "exit", "given_up"];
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
pub(super) fn split<'a>(base: &[&'a Lot], cell: &[&'a Lot]) -> [Vec<&'a Lot>; 4] {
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

/// (grid, coin, side, the blow's time): one order of a cell.
pub(super) type Key = (u32, String, i8, i64);

pub(super) fn key(o: &Order) -> Key {
    (o.phase, o.coin.clone(), o.sd, o.t_blow)
}

pub(super) fn key_of(l: &Lot) -> Key {
    (l.phase, l.coin.clone(), l.sd, l.t_blow)
}

/// How one cell's lot left: its exit kind and time.
pub(super) type Left = HashMap<Key, (String, i64)>;

pub(super) fn left_of(held: &[Held], cell: u32) -> Left {
    held.iter()
        .filter(|h| h.lot.cell == cell)
        .map(|h| (key_of(&h.lot), (h.end.clone(), h.lot.t_out)))
        .collect()
}

/// The end of the side after the order: the engine's own (`bh=1`), else the lot's exit and `LEARN_MS`, else the time the order was given up.
pub(super) fn end_of(o: &Order, left: &Left) -> i64 {
    if o.t_end > 0 {
        return o.t_end;
    }
    match left.get(&key(o)) {
        Some(&(_, t_out)) if o.filled => t_out.saturating_add(LEARN_MS),
        _ => o.t_gone,
    }
}

/// The orders of one cell by (block, grid, coin, side), in the order of the blow.
pub(super) fn sides(orders: &[Order], cell: u32) -> BTreeMap<(&str, u32, &str, i8), Vec<&Order>> {
    let mut out: BTreeMap<_, Vec<&Order>> = BTreeMap::new();
    for o in orders.iter().filter(|o| o.cell == cell) {
        out.entry((o.job.as_str(), o.phase, o.coin.as_str(), o.sd))
            .or_default()
            .push(o);
    }
    for v in out.values_mut() {
        v.sort_by_key(|o| o.t_blow);
    }
    out
}

/// The orders of the state cell whose blow the base cell has no order for, each with (`WHERE`, `AFTER`).
fn new_blows<'a>(orders: &'a [Order], left: &Left) -> Vec<(&'a Order, &'static str, &'static str)> {
    let base: BTreeSet<Key> = orders.iter().filter(|o| o.cell == BASE).map(key).collect();
    let mut out = Vec::new();
    for v in sides(orders, STATE).values() {
        let mut before: Option<&Order> = None;
        for &o in v {
            if !base.contains(&key(o)) {
                let (place, after) = before.map_or(("first", "nothing"), |b| {
                    let beyond = f64::from(o.sd) * (o.extreme - b.extreme) < 0.0;
                    let after = match left.get(&key(b)) {
                        Some((end, _)) if b.filled && end == "stop" => "stop",
                        Some(_) if b.filled => "exit",
                        _ => "given_up",
                    };
                    (if beyond { "beyond" } else { "within" }, after)
                });
                out.push((o, place, after));
            }
            before = Some(o);
        }
    }
    out
}

/// The chains of one cell: per chain the R of its lots that are in `r`, in the order of the blow; only chains with two lots and more.
fn chains(orders: &[Order], cell: u32, left: &Left, r: &HashMap<Key, f64>) -> Vec<Vec<f64>> {
    let mut out = Vec::new();
    for v in sides(orders, cell).values() {
        let (mut chain, mut end): (Vec<f64>, Option<i64>) = (Vec::new(), None);
        for &o in v {
            if end.is_none_or(|e| o.t_blow.saturating_sub(e) >= CHAIN_MS) {
                out.push(std::mem::take(&mut chain));
            }
            if o.filled {
                chain.extend(r.get(&key(o)).copied());
            }
            end = Some(end_of(o, left));
        }
        out.push(chain);
    }
    out.retain(|c| c.len() >= 2);
    out
}

/// (chains, lots in them per grid; the longest; the worst sum, R; chains under `CHAIN_BAR_R` per grid)
fn chain_row(c: &[Vec<f64>]) -> (f64, f64, usize, f64, f64) {
    let sums: Vec<f64> = c.iter().map(|x| x.iter().sum()).collect();
    (
        float(c.len()) / GRIDS,
        float(c.iter().map(Vec::len).sum()) / GRIDS,
        c.iter().map(Vec::len).max().unwrap_or(0),
        sums.iter().copied().fold(f64::NAN, f64::min),
        float(sums.iter().filter(|&&x| x < CHAIN_BAR_R).count()) / GRIDS,
    )
}

/// The state cell's own log against the page's gate, counts over all four grids: blows before the last end of their side, moves measured from before it, lots of one grid, coin and side open at once, lots whose end is not
/// the exit and `LEARN_MS`, orders whose wave never ends, lots of the base whose blow has no order here, orders the fill rules refused.
fn checks(orders: &[Order], held: &[Held]) -> [usize; 7] {
    let left = left_of(held, STATE);
    let (mut early, mut old, mut off) = (0, 0, 0);
    for v in sides(orders, STATE).values() {
        let mut end = i64::MIN;
        for &o in v {
            early += usize::from(o.t_blow < end);
            old += usize::from(o.t_ref < end);
            off += usize::from(
                o.filled
                    && left
                        .get(&key(o))
                        .is_some_and(|x| o.t_end != x.1.saturating_add(LEARN_MS)),
            );
            end = end_of(o, &left);
        }
    }
    let mut lots: Vec<&Lot> = held
        .iter()
        .map(|h| &h.lot)
        .filter(|l| l.cell == STATE)
        .collect();
    lots.sort_by(|a, b| (a.phase, &a.coin, a.sd, a.t_in).cmp(&(b.phase, &b.coin, b.sd, b.t_in)));
    let open = lots
        .windows(2)
        .filter(|w| {
            matches!(w, [a, b] if (a.phase, &a.coin, a.sd) == (b.phase, &b.coin, b.sd) && b.t_in < a.t_out)
        })
        .count();
    let of = |cell: u32| orders.iter().filter(move |o| o.cell == cell);
    let mine: BTreeSet<Key> = of(STATE).map(key).collect();
    let missed = held
        .iter()
        .filter(|h| h.lot.cell == BASE && !mine.contains(&key_of(&h.lot)))
        .count();
    [
        early,
        old,
        open,
        off,
        of(STATE).filter(|o| o.t_gone == i64::MAX).count(),
        missed,
        of(STATE).filter(|o| o.gone == "refused").count(),
    ]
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
        "set cell blows sent never_sent filled sent_not_filled refused rejected_sends new_blows",
    );
    let mut l_t = Table::new(
        "quiet-blind-lots.tsv",
        "set cell lots taken no_room kept new lost",
    );
    let mut n_t = Table::new("quiet-blind-new.tsv", "set since new_lots");
    let mut k_t = Table::new(
        "quiet-blind-kinds.tsv",
        "set where after new_blows new_lots",
    );
    let mut h_t = Table::new("quiet-blind-chains.tsv", "set cell chains lots longest");
    let mut c_t = Table::new(
        "quiet-blind-checks.tsv",
        "cell blows_before_the_last_end moves_from_before_the_end lots_open_at_once end_not_exit_plus_4 never_ends base_lots_without_an_order refused",
    );
    let found = checks(&orders, &held);
    let mut line = vec![STATE.to_string()];
    line.extend(found.iter().map(ToString::to_string));
    c_t.push(&line);
    let news = new_blows(&orders, &left_of(&held, STATE));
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
                count(if cell == STATE {
                    let mine: BTreeSet<Key> = of.iter().map(|o| key(o)).collect();
                    news.iter().filter(|x| mine.contains(&key(x.0))).count()
                } else {
                    0
                }),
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
            let r: HashMap<Key, f64> = v.iter().map(|l| (key_of(l), 0.0)).collect();
            let (n, lots_in, longest, _, _) =
                chain_row(&chains(&orders, cell, &left_of(&held, cell), &r));
            h_t.push(&[
                set.into(),
                cell.to_string(),
                num(n),
                num(lots_in),
                longest.to_string(),
            ]);
            if cell == STATE {
                for row in ROWS {
                    n_t.push(&[
                        set.into(),
                        row.into(),
                        count(new.iter().filter(|l| since(&blows, l) == row).count()),
                    ]);
                }
                let of_set: BTreeSet<Key> = of.iter().map(|o| key(o)).collect();
                let lots_new: BTreeSet<Key> = new.iter().map(|l| key_of(l)).collect();
                for place in WHERE {
                    for after in AFTER {
                        let of_kind: Vec<Key> = news
                            .iter()
                            .filter(|x| x.1 == place && x.2 == after)
                            .map(|x| key(x.0))
                            .collect();
                        k_t.push(&[
                            set.into(),
                            place.into(),
                            after.into(),
                            count(of_kind.iter().filter(|k| of_set.contains(k)).count()),
                            count(of_kind.iter().filter(|k| lots_new.contains(k)).count()),
                        ]);
                    }
                }
            }
        }
    }
    for t in [&o_t, &l_t, &n_t, &k_t, &h_t, &c_t] {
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
    let orders = read_orders(&args.runs, ours)?;
    let blows = blows_of(&orders);
    let out = read_lots(&args.runs, &orders, &days, ours)?;
    let news = new_blows(&orders, &left_of(&out, STATE));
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
    let mut k_t = Table::new("quiet-kinds.tsv", "set where after new_lots sum_r");
    let mut h_t = Table::new(
        "quiet-chains.tsv",
        "set cell chains lots longest worst_sum_r chains_under_minus_5r",
    );
    let mut u_t = Table::new(
        "quiet-rule.tsv",
        "set sum_less_1504_pct_of_1504 new_lots_r new_lots_r_lo new_lots_r_hi dd_usd_1504 dd_usd dd_over_1504 worst_chain_r",
    );
    // the mean over the grids of each grid's drawdown, $
    let dd = |v: &[&Lot]| {
        let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
        for l in v {
            by.entry(l.phase).or_default().push((l.t_out, l.usd()));
        }
        by.values_mut().map(|x| drawdown_of(x).0).sum::<f64>() / float(by.len())
    };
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
            let r: HashMap<Key, f64> = v.iter().map(|l| (key_of(l), l.usd() / R_USD)).collect();
            let (n, lots_in, longest, worst, under) =
                chain_row(&chains(&orders, cell, &left_of(&out, cell), &r));
            h_t.push(&[
                set.into(),
                cell.to_string(),
                num(n),
                num(lots_in),
                longest.to_string(),
                num(worst),
                num(under),
            ]);
            if cell == STATE {
                let new_r = blocks_of(new.iter().copied(), |l| l.usd() / R_USD);
                let (_, r_lo, r_hi, _, _) = read.band(&new_r);
                let at: f64 = at_base.iter().sum();
                u_t.push(&[
                    set.into(),
                    num((total - at) / at.abs() * 100.0),
                    num(sum_r(&new)),
                    num(r_lo),
                    num(r_hi),
                    num(dd(&base)),
                    num(dd(&v)),
                    num(dd(&v) / dd(&base)),
                    num(worst),
                ]);
                let lots_new: HashMap<Key, f64> =
                    new.iter().map(|l| (key_of(l), l.usd() / R_USD)).collect();
                for place in WHERE {
                    for after in AFTER {
                        let of_kind: Vec<f64> = news
                            .iter()
                            .filter(|x| x.1 == place && x.2 == after)
                            .filter_map(|x| lots_new.get(&key(x.0)).copied())
                            .collect();
                        k_t.push(&[
                            set.into(),
                            place.into(),
                            after.into(),
                            count(of_kind.len()),
                            num(of_kind.iter().sum::<f64>() / GRIDS),
                        ]);
                    }
                }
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
    for t in [&r_t, &read.books(), &n_t, &k_t, &h_t, &u_t] {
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
