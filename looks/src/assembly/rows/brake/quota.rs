//! Version 4's stored sends against the exchange's quantitative rules for futures (`kb/task/TK-1125/launch.md`): per symbol and
//! fixed 10-minute cycle, the orders, the fills and the cancels of the entry limit (the take and the exits come only with a fill
//! and are not added: they would lower the cancel and unfilled ratios of a symbol that filled).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha::wickentry::book::tsv;
use anyhow::Result;

use super::super::super::Span;
use crate::riskset::money::GRIDS;

/// The rules' cycle, ms; fixed windows from 00:00 UTC.
const CYCLE: i64 = 600_000;
/// A cancel of a GTX order sooner than this is an invalid one.
const INVALID_MS: i64 = 5_000;
/// The orders in a cycle from which the cancel ratio is recorded, one symbol with resting orders.
const RECORDED: f64 = 5_000.0;

/// One symbol in one cycle.
#[derive(Clone, Copy, Default)]
struct Cell {
    orders: usize,
    fills: usize,
}

/// A cycle: its symbols, and the (symbol, side) pairs that had an order.
type Cycle = (BTreeMap<String, Cell>, BTreeSet<(String, i8)>);

/// One range, one grid.
#[derive(Default)]
struct Count {
    orders: usize,
    fills: usize,
    cancels: usize,
    soon: usize,
    symbol_most: usize,
    cycle_most: usize,
    /// sides of symbols with an order in the cycle, the most
    sides_most: usize,
    /// symbol-cycles with no fill: every order of theirs cancelled, taken as within 5 s (the robot takes a list coin's order
    /// off after 1 s)
    bare: usize,
    /// of them over the threshold if every side with an order in the cycle counted in N (the text's answer 3 says it does not)
    strict: usize,
    cycles: usize,
}

fn count_grid(span: &Span, cell: u32, grid: u32) -> Result<Count> {
    let (head, lines) = tsv::open(&span.work.join(format!("sn/p{grid}/blow-orders.tsv")))?;
    let at = tsv::places(
        &head,
        ["cell", "coin", "sd", "t_order_ms", "t_gone_ms", "gone"],
    )?;
    let mut cycles: BTreeMap<i64, Cycle> = BTreeMap::new();
    let mut out = Count::default();
    for line in lines {
        let line = line?;
        let [id, coin, sd, t, gone_at, gone] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(id)? != cell || gone == "not sent" {
            continue;
        }
        let (t, gone_at) = (tsv::parse::<i64>(t)?, tsv::parse::<i64>(gone_at)?);
        let filled = gone == "filled";
        let soon = !filled && gone_at - t < INVALID_MS;
        let (symbols, sides) = cycles.entry(t.div_euclid(CYCLE)).or_default();
        sides.insert((coin.to_string(), tsv::parse::<i8>(sd)?.signum()));
        let s = symbols.entry(coin.to_string()).or_default();
        s.orders += 1;
        s.fills += usize::from(filled);
        out.orders += 1;
        out.fills += usize::from(filled);
        out.cancels += usize::from(!filled);
        out.soon += usize::from(soon);
    }
    out.cycles = cycles.len();
    for (symbols, sides) in cycles.values() {
        out.cycle_most = out.cycle_most.max(symbols.values().map(|s| s.orders).sum());
        out.sides_most = out.sides_most.max(sides.len());
        // 1.2 ^ (N - 1)
        let shrink = (1..sides.len()).fold(1.0_f64, |x, _| x * 1.2);
        for s in symbols.values() {
            out.symbol_most = out.symbol_most.max(s.orders);
            if s.fills == 0 {
                out.bare += 1;
                out.strict += usize::from(super::count(s.orders) >= RECORDED / shrink);
            }
        }
    }
    Ok(out)
}

/// `road-quota.tsv`: a range and a grid each, the cell's sends.
pub(super) fn table(spans: &[Span], names: &[String], cell: u32) -> Result<String> {
    let mut out = String::from(
        "range\tgrid\torders\tfills\tcancels\tcancels_under_5s\tcycles\torders_a_cycle_most\tsymbol_orders_a_cycle_most\tsides_a_cycle_most\tsymbol_cycles_no_fill\tover_threshold_if_every_side_counts\n",
    );
    for (span, name) in spans.iter().zip(names) {
        for g in GRIDS {
            let c = count_grid(span, cell, g)?;
            let _ = writeln!(
                out,
                "{name}\t{g}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                c.orders,
                c.fills,
                c.cancels,
                c.soon,
                c.cycles,
                c.cycle_most,
                c.symbol_most,
                c.sides_most,
                c.bare,
                c.strict
            );
        }
    }
    Ok(out)
}
