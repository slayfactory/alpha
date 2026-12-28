//! H-635, the form for the launch as a row (`kb/task/TK-1125/brake.md`): version 4, the page's a1 as it was counted (the state at
//! the fill's turn), a1 and the launch form with the state at each lot's send; 4 and 8 ms, the bad case with the brake replayed.

use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};
use chrono::Datelike;
use sitecount::brake::{Form, Mark, LAUNCH};

use super::super::super::read::Range;
use super::super::super::{Args, Span};
use super::sim::{Dealt, Rule, FULL};
use super::{
    blocks_of, book, count, on_threads, over, real, replay, row_line, total, trades, Draw, DRAWS,
};

/// The page's a1 in the shared function: half from 4 % until under 2 %, no quarter.
const A1: Form = Form {
    half: Mark {
        on: 0.04,
        off: 0.02,
    },
    quarter: None,
};

const ROWS: [(&str, Rule<'static>); 4] = [
    ("version 4", Rule::Flat(FULL)),
    (
        "a1 as the page counted it",
        Rule::Half {
            on: 20.0,
            off: 10.0,
        },
    ),
    ("a1, size at the send", Rule::At(A1)),
    ("launch form", Rule::At(LAUNCH)),
];

/// Version 4's $ a grid, by the flight and the range's first month (`post-only.md`).
fn asked(flight: i64, month: u32) -> Result<(f64, f64)> {
    Ok(match (flight, month) {
        (4, 2) => (4_607.77, 0.02),
        (4, 10) => (1_476.59, 0.02),
        (8, 2) => (2_802.0, 1.0),
        (8, 10) => (830.0, 1.0),
        _ => anyhow::bail!("no gate for {flight} ms from month {month}"),
    })
}

pub(super) fn run(
    a: &Args,
    spans: &[Span],
    ranges: &[Range],
    slow_spans: &[Span],
    slow: &[Range],
) -> Result<()> {
    let mut rows = String::from(
        "range\trow\tside\tfall_pct\trr\tusd\tbad_usd\tusd_per_bad\twon\tworst\tlosing_run\ttrades\n",
    );
    let mut said = String::from("range\trow\tpaired_over_pct\thalved\tquartered\n");
    for (flight, spans, ranges) in [(4, spans, ranges), (8, slow_spans, slow)] {
        for (span, r) in spans.iter().zip(ranges) {
            let mut b = book(span, r, flight, &[1.0, 0.5, 0.25])?;
            b.name = format!("{} {flight} ms", b.name);
            let mut base: Vec<Draw> = Vec::new();
            for (name, rule) in ROWS {
                let dealt: Vec<Dealt> = b.grids.iter().map(|g| real(g, &rule)).collect();
                if base.is_empty() {
                    let (usd, near) = asked(flight, span.from.month())?;
                    let made = total(&dealt);
                    ensure!(
                        (made - usd).abs() < near,
                        "{}: version 4 makes {made:.2} $, the page's {usd}",
                        b.name
                    );
                    println!("gate\t{}\t{made:.2}\tholds", b.name);
                }
                let draws = on_threads(a.threads, DRAWS, |d| {
                    replay(&b.grids, &blocks_of(&b, d), &[rule; 4])
                })?;
                row_line(&mut rows, &b, name, &trades(&b, &b.grids, &dealt), &draws);
                if base.is_empty() {
                    base = draws;
                    continue;
                }
                let paired = draws
                    .iter()
                    .zip(&base)
                    .filter(|(x, y)| over(x[0].0, x[0].1) > over(y[0].0, y[0].1))
                    .count();
                let grid = |of: fn(&Dealt) -> usize| {
                    count(dealt.iter().map(of).sum::<usize>()) / count(dealt.len().max(1))
                };
                let _ = writeln!(
                    said,
                    "{}\t{name}\t{:.1}\t{:.2}\t{:.2}",
                    b.name,
                    100.0 * count(paired) / count(draws.len()),
                    grid(|d| d.halved),
                    grid(|d| d.quartered),
                );
            }
        }
    }
    for (file, body) in [("launch-rows.tsv", &rows), ("launch-reading.tsv", &said)] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    Ok(())
}
