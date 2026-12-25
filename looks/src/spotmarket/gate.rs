//! The gate of the note (`kb/task/TK-1125/spot-market.md`) and the readings of it beside: a row a way of counting the own falls.

use super::classes::{self, Blow, Fut};
use super::report::{by_key, share};
use anyhow::Result;
use std::fmt::Write as _;

/// The gate: falls, coins, the largest coin's share.
pub const GATE_FALLS: usize = 100;
pub const GATE_COINS: usize = 20;
pub const GATE_SHARE: f64 = 0.25;

/// Falls of one coin within 60 s of the first of them are one event.
pub fn events(blows: &[&Blow]) -> usize {
    let mut v: Vec<(&str, i8, i64)> = blows.iter().map(|b| (b.coin.as_str(), b.sd, b.t)).collect();
    v.sort_unstable();
    let mut n = 0;
    let mut head: Option<(&str, i8, i64)> = None;
    for x in v {
        if head.is_none_or(|h| h.0 != x.0 || h.1 != x.1 || x.2 - h.2 > 60_000) {
            head = Some(x);
            n += 1;
        }
    }
    n
}

fn row(out: &mut String, name: &str, v: &[&Blow]) -> Result<()> {
    let coins = by_key(v, |b| b.coin.clone());
    let biggest = coins.values().max().copied().unwrap_or(0);
    #[allow(clippy::cast_precision_loss)]
    let pass = v.len() >= GATE_FALLS
        && coins.len() >= GATE_COINS
        && (biggest as f64) <= GATE_SHARE * v.len() as f64;
    writeln!(
        out,
        "| {name} | {} | {} | {} | {} | {} |",
        v.len(),
        events(v),
        coins.len(),
        share(biggest, v.len()),
        if pass { "pass" } else { "below" }
    )?;
    Ok(())
}

/// The gate table and the price step of the own falls.
pub fn table(o: &mut String, five: &[&Blow]) -> Result<()> {
    let falls: Vec<&Blow> = five.iter().copied().filter(|b| b.sd > 0).collect();
    let pick = |f: &dyn Fn(&Blow) -> bool| -> Vec<&Blow> {
        falls.iter().copied().filter(|b| f(b)).collect()
    };
    let fine = |b: &Blow| b.fine() && b.own() && b.usual();
    let rows: [(&str, Vec<&Blow>); 10] = [
        (
            "**fine step, without listing hours and stale reference (the gate)**",
            pick(&|b| fine(b)),
        ),
        ("fine step, with them", pick(&|b| b.fine() && b.own())),
        (
            "fine step, contract read and silent (no coin without a contract)",
            pick(&|b| fine(b) && b.fut == Fut::Own),
        ),
        (
            "fine step, no contract blow of 3 % either (not a shadow)",
            pick(&|b| fine(b) && !b.shadow3),
        ),
        (
            "fine by the exchange's tick of today",
            pick(&|b| b.tick.is_some_and(|t| t < classes::FINE) && b.own() && b.usual()),
        ),
        ("coarse step", pick(&|b| !b.fine() && b.own() && b.usual())),
        ("any step", pick(&|b| b.own() && b.usual())),
        (
            "any step, turnover of the day before 1 M$ or more",
            pick(&|b| b.own() && b.usual() && b.usd.is_some_and(|u| u >= 1e6)),
        ),
        (
            "any step, turnover of the day before 10 M$ or more",
            pick(&|b| b.own() && b.usual() && b.usd.is_some_and(|u| u >= 1e7)),
        ),
        (
            "any step, 500 $ at or beyond the extreme after the bounce",
            pick(&|b| b.own() && b.usual() && b.at >= 500.0),
        ),
    ];
    o.push_str("\n## The gate\n\n| own falls of 5 % | pair-falls | coin-events | coins | largest coin | 100 / 20 / 25 % |\n|---|---|---|---|---|---|\n");
    for (name, v) in &rows {
        row(o, name, v)?;
    }
    o.push_str(
        "\nPrice step of the day before over the price, own falls without listing and stale:",
    );
    let own = pick(&|b| b.own() && b.usual());
    for (name, lo, hi) in [
        ("under 0.01 %", 0.0, 1e-4),
        ("0.01 - 0.03 %", 1e-4, 3e-4),
        ("0.03 - 0.1 %", 3e-4, 1e-3),
        ("0.1 - 1 %", 1e-3, 1e-2),
        ("1 % and more", 1e-2, f64::INFINITY),
    ] {
        let n = own
            .iter()
            .filter(|b| b.step.is_some_and(|s| s >= lo && s < hi))
            .count();
        write!(o, " {name}: {n};")?;
    }
    writeln!(
        o,
        " unknown: {}.",
        own.iter().filter(|b| b.step.is_none()).count()
    )?;
    Ok(())
}
