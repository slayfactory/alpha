//! `book flight --border`: the trades of each cell split by the size of the blow at the send (PS-1487), one 500 $ deposit a grid
//! within each class, and the line with its border at 4 % and at 5 %. Tables and counts, no verdict. Owner: «Почему именно 4% за одну
//! секунду?» · «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят».
//!
//! The size = the order's `max1s`: the largest 1 s move up to the bounce print of the order sent. `$ a trade` = the sum over the
//! trades the deposit took; its band draws 3-day blocks, the sum and the number of trades of a drawn block together; the difference
//! of two classes draws the same blocks for both.
//!
//! The gate: a cell whose `base` is a cell of `--base-run` (the others name 0) is compared with it lot by lot at 5 % and more; a lot of the base cell
//! the source lacks is explained by an earlier blow of the same coin and side within the quiet minute before it.
//!
//! A child of `flight`.

use super::*;
use crate::wickentry::book::read::{quantile, resample};

/// `(name, from, below)`, % of the blow
const CLASSES: [(&str, f64, f64); 8] = [
    ("2.5+", 2.5, f64::INFINITY),
    ("2.5-3", 2.5, 3.0),
    ("3-4", 3.0, 4.0),
    ("4-5", 4.0, 5.0),
    ("5-7", 5.0, 7.0),
    ("7+", 7.0, f64::INFINITY),
    ("4+", 4.0, f64::INFINITY),
    ("5+", 5.0, f64::INFINITY),
];
/// the classes whose `$ a trade` is set against `5+`
const AGAINST: [&str; 2] = ["4-5", "3-4"];
const QUIET_MS: i64 = 60_000;

/// What `flight` has read for every table.
pub(super) struct Read<'a> {
    pub ctx: &'a Ctx,
    pub cells: &'a [Cell],
    pub lots: &'a [Lot],
    pub orders: &'a [Order],
    pub gaps: &'a BTreeMap<usize, f64>,
    pub any: f64,
    pub booked: bool,
}

fn within(max1s: f64, from: f64, below: f64) -> bool {
    max1s >= from && max1s < below
}

/// The `$ a trade` of every draw of blocks, from the sums and the trade numbers of the blocks.
fn ratios(usd: &[f64], n: &[f64], draws: usize, seed: u64) -> Vec<f64> {
    resample(usd, draws, seed)
        .into_iter()
        .zip(resample(n, draws, seed))
        .map(|(u, n)| u / n)
        .collect()
}

/// (2.5 %, 97.5 %) of the draws that hold a number.
fn ends(mut v: Vec<f64>) -> (f64, f64) {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    (quantile(&v, 25), quantile(&v, 975))
}

/// The sum without the two coins that earned the most, and their names.
fn without_two(by_coin: &BTreeMap<&str, f64>) -> (f64, Vec<String>) {
    let mut v: Vec<(&str, f64)> = by_coin.iter().map(|(c, u)| (*c, *u)).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    let rest = v.iter().skip(2).map(|x| x.1).sum();
    let best = v.iter().take(2).map(|x| x.0.to_string()).collect();
    (rest, best)
}

/// The draws of one (cell, price, class, side) and its `$ a trade`.
struct Each {
    per_trade: f64,
    draws: Vec<f64>,
}

fn class_line(ctx: &Ctx, trades: &[Trade], sd: i8) -> (Line, Each) {
    let t = taken(trades, sd);
    let usd = blocks_of(ctx, &t);
    let n = ctx.by_block(t.iter().map(|x| (x.t_in, 1.0)));
    let per_trade = usd.iter().sum::<f64>() / n.iter().sum::<f64>();
    let draws = ratios(&usd, &n, ctx.draws, ctx.seed);
    let (lo, hi) = ends(draws.clone());
    let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
    for x in &t {
        *by_coin.entry(x.coin.as_str()).or_default() += usd_of(x) / ctx.grids;
    }
    let (rest, best) = without_two(&by_coin);
    let mut l = Line::new();
    num(&mut l, "per_trade", per_trade);
    num(&mut l, "per_trade_lo", lo);
    num(&mut l, "per_trade_hi", hi);
    num(&mut l, "usd_without_two_coins", rest);
    put(&mut l, "two_best_coins", join_or_dash(&best));
    l.extend(row(ctx, trades, None, None, sd));
    (l, Each { per_trade, draws })
}

/// The lots of a cell inside a class of the blow.
fn class_of<'a>(read: &Read<'a>, cell: u32, from: f64, below: f64) -> Vec<&'a Lot> {
    read.lots
        .iter()
        .filter(|l| l.cell == cell && within(l.order.max1s, from, below))
        .collect()
}

/// A lot as two sources of the same blows hold it in common.
type Same = (String, String, i8, i64);

fn same(l: &Lot) -> Same {
    (
        l.trade.phase.clone(),
        l.trade.coin.clone(),
        l.trade.sd,
        l.trade.t_in,
    )
}

/// Why the source lacks, at 5 % and more, a lot the base cell has.
fn why(read: &Read, cell: u32, lot: &Lot) -> &'static str {
    let near: Vec<&Order> = read
        .orders
        .iter()
        .filter(|o| {
            o.key.0 == cell
                && o.key.1 == lot.trade.phase
                && o.key.3 == lot.trade.coin
                && o.key.4 == lot.trade.sd
        })
        .collect();
    if let Some(o) = near.iter().find(|o| o.t_order == lot.order.t_order) {
        return if o.max1s < 5.0 {
            "same order, blow under 5 % at its send"
        } else if o.filled {
            "same order, another fill"
        } else {
            "same order, not filled"
        };
    }
    if near.iter().any(|o| {
        o.t_blow < lot.order.t_blow && lot.order.t_blow - o.t_blow <= QUIET_MS && o.max1s < 5.0
    }) {
        "an earlier blow under 5 % within the quiet minute"
    } else if near
        .iter()
        .any(|o| (o.t_blow - lot.order.t_blow).abs() <= QUIET_MS)
    {
        "another order within a minute"
    } else {
        "no order of the source within a minute"
    }
}

fn gate(read: &Read, c: &Cell, prices: &[Price]) -> Vec<Line> {
    let mine = class_of(read, c.id, 5.0, f64::INFINITY);
    let base: Vec<&Lot> = read.lots.iter().filter(|l| l.cell == c.base).collect();
    let held: BTreeSet<Same> = mine.iter().map(|l| same(l)).collect();
    let theirs: BTreeSet<Same> = base.iter().map(|l| same(l)).collect();
    let mut out = Vec::new();
    for &price in prices {
        let mut counts: Vec<(String, usize, f64)> = Vec::new();
        let mut add = |what: &str, lots: &[&Lot]| {
            let usd = priced(lots, price, read.gaps, read.any)
                .iter()
                .filter(|t| t.taken && t.closed())
                .map(usd_of)
                .sum::<f64>();
            counts.push((what.into(), lots.len(), usd));
        };
        add("source 5+", &mine);
        add("base cell", &base);
        let both: Vec<&Lot> = mine
            .iter()
            .copied()
            .filter(|l| theirs.contains(&same(l)))
            .collect();
        add("source lots the base has", &both);
        let only: Vec<&Lot> = mine
            .iter()
            .copied()
            .filter(|l| !theirs.contains(&same(l)))
            .collect();
        add("source only", &only);
        let mut reasons: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
        for l in base.iter().copied().filter(|l| !held.contains(&same(l))) {
            reasons.entry(why(read, c.id, l)).or_default().push(l);
        }
        for (reason, lots) in &reasons {
            add(&format!("base only: {reason}"), lots);
        }
        for (what, n, usd) in counts {
            let mut l = Line::new();
            put(&mut l, "cell", c.id);
            put(&mut l, "label", &c.label);
            put(&mut l, "base", c.base);
            put(&mut l, "price", price.word());
            put(&mut l, "what", what);
            num(&mut l, "lots", read.ctx.per_grid(n));
            // the deposit is granted over the lots of the row alone
            num(&mut l, "usd", usd / read.ctx.grids);
            out.push(l);
        }
    }
    out
}

/// `border.tsv`, `border-diff.tsv`, `border-gate.tsv`, `border-coarse.tsv`; the cells of the source are those no other cell names as its `base`.
pub(super) fn write(read: &Read, steps: &joint::Steps, out: &Path) -> Result<()> {
    let prices: &[Price] = if read.booked {
        &[Price::Model, Price::Real, Price::Own, Price::After]
    } else {
        &[Price::Model]
    };
    let (mut table_lines, mut diff_lines, mut gate_lines) = (Vec::new(), Vec::new(), Vec::new());
    let mut coarse_lines = Vec::new();
    let bases: BTreeSet<u32> = read.cells.iter().map(|c| c.base).collect();
    for c in read.cells.iter().filter(|c| !bases.contains(&c.id)) {
        if !read.lots.iter().any(|l| l.cell == c.id) {
            continue;
        }
        let under = class_of(read, c.id, f64::NEG_INFINITY, 2.5);
        for &price in prices {
            let mut by: BTreeMap<&str, Each> = BTreeMap::new();
            let below = (!under.is_empty()).then_some(("under 2.5", f64::NEG_INFINITY, 2.5));
            for (name, from, to) in CLASSES.into_iter().chain(below) {
                let lots = class_of(read, c.id, from, to);
                let trades = priced(&lots, price, read.gaps, read.any);
                let mut line = Line::new();
                put(&mut line, "cell", c.id);
                put(&mut line, "label", &c.label);
                put(&mut line, "price", price.word());
                put(&mut line, "blow", name);
                line.extend(steps.columns(read.ctx, &trades));
                coarse_lines.push(line);
                for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                    let mut line = Line::new();
                    put(&mut line, "cell", c.id);
                    put(&mut line, "label", &c.label);
                    put(&mut line, "price", price.word());
                    put(&mut line, "blow", name);
                    put(&mut line, "side", side);
                    num(
                        &mut line,
                        "lots_before_deposit",
                        read.ctx
                            .per_grid(lots.iter().filter(|l| sd == 0 || l.trade.sd == sd).count()),
                    );
                    let (cols, each) = class_line(read.ctx, &trades, sd);
                    line.extend(cols);
                    table_lines.push(line);
                    if sd == 0 {
                        by.insert(name, each);
                    }
                }
            }
            for a in AGAINST {
                let (Some(x), Some(y)) = (by.get(a), by.get("5+")) else {
                    continue;
                };
                let (lo, hi) = ends(x.draws.iter().zip(&y.draws).map(|(x, y)| x - y).collect());
                let mut line = Line::new();
                put(&mut line, "cell", c.id);
                put(&mut line, "label", &c.label);
                put(&mut line, "price", price.word());
                put(&mut line, "a", a);
                put(&mut line, "b", "5+");
                num(&mut line, "per_trade_a", x.per_trade);
                num(&mut line, "per_trade_b", y.per_trade);
                num(&mut line, "diff", x.per_trade - y.per_trade);
                num(&mut line, "diff_lo", lo);
                num(&mut line, "diff_hi", hi);
                diff_lines.push(line);
            }
        }
        if read.lots.iter().any(|l| l.cell == c.base) {
            gate_lines.extend(gate(read, c, prices));
        }
    }
    std::fs::create_dir_all(out).with_context(|| format!("create {}", out.display()))?;
    for (name, lines) in [
        ("border.tsv", &table_lines),
        ("border-diff.tsv", &diff_lines),
        ("border-gate.tsv", &gate_lines),
        ("border-coarse.tsv", &coarse_lines),
    ] {
        let p = out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "border_tests.rs"]
mod tests;
