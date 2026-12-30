//! A row month by month (GMT+4 by the entry): the largest fall inside the month, its top started anew at the month's first
//! lot, risk-reward, $, lots, won %. Four grids / 4; the brake's state runs through the whole range. Owner: «а что с
//! просадкой» · «а по месяцам мне запрещено смотреть? или че».

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::super::{reward, Pair, DEPOSIT};
use super::{
    book, books_of, gate, grounds, items_of, joined, real, specs, trades, Big, Spec, Trade, V4,
};
use crate::assembly::{Args, Span};
use crate::fastturn::load::Cases;
use crate::fastturn::money::{month, stats};

/// One month of one side: the mean of the books'.
#[derive(Clone, Copy, Default)]
pub(super) struct Month {
    pub(super) usd: f64,
    pub(super) fall: f64,
    pub(super) reward: f64,
    pub(super) lots: f64,
    pub(super) won: f64,
}

/// Adds one book's trades of one side, `n` = the books the mean is over.
pub(super) fn add(into: &mut BTreeMap<u32, Month>, cases: &Cases, part: &[Trade<'_>], n: f64) {
    let mut by: BTreeMap<u32, Vec<Trade<'_>>> = BTreeMap::new();
    for t in part {
        // `month` shifts to GMT+4 itself
        by.entry(month(t.l.t_in)).or_default().push(t.clone());
    }
    for (key, v) in by {
        let s = stats(cases, &v);
        let m = into.entry(key).or_default();
        m.usd += s.usd / n;
        m.fall += s.fall / n;
        m.reward += reward(&v) / n;
        m.lots += s.trades / n;
        m.won += s.won / n;
    }
}

/// The five rows' months at 4 ms, without redraws or twins; one range a run.
pub(in crate::assembly::rows::sticks) fn read(
    pairs: &[Pair<'_>],
    a: &Args,
    spans: &[Span],
    ranges: &[String],
) -> Result<Vec<(&'static str, String)>> {
    let grounds = grounds(pairs)?;
    let find = |v: Vec<Spec>, start: &str| -> Result<Spec> {
        v.into_iter()
            .find(|x| x.name.starts_with(start))
            .with_context(|| format!("no row {start}"))
    };
    let d4 = Spec {
        name: "D4",
        ..find(joined(), "d c no coin brake")?
    };
    let rows = [
        V4,
        Spec {
            name: "a SET without the coin brake",
            ..find(specs(true), "a SET")?
        },
        d4,
        Spec {
            name: "f",
            ..find(joined(), "f d c no coin brake")?
        },
        Spec {
            name: "D4, life 40 ms",
            life: 40,
            ..d4
        },
    ];
    let mut out = String::from(
        "range\trow\tside\tmonth\tlots\twon_pct\tusd\tusd_pct\tfall_usd\tfall_pct\trisk_reward\n",
    );
    for g in &grounds {
        gate(g, a.threads)?;
        let at = ranges
            .iter()
            .position(|r| *r == g.name)
            .with_context(|| format!("{}: no range", g.name))?;
        let span = spans.get(at).context("a span")?;
        let quotes = a.quotes.get(at).context("--quotes: one to each --range")?;
        let books = books_of(g, a, span, quotes)?;
        let items = items_of(g, &books)?;
        let cases = &g.cell()?.study.cases;
        for spec in rows {
            let big = spec.big.map(|(k, cap)| Big {
                items: &items,
                k,
                cap,
            });
            let b = book(g, g.at(4)?.of(spec), 1.0, big);
            let v = trades(&b, &real(&b, spec.room()));
            for (sd, side) in [(0_i8, "all"), (1, "long"), (-1, "short")] {
                let part: Vec<Trade<'_>> = v
                    .iter()
                    .filter(|t| sd == 0 || t.l.sd == sd)
                    .cloned()
                    .collect();
                let mut months = BTreeMap::new();
                add(&mut months, cases, &part, 1.0);
                for (key, m) in months {
                    let _ = writeln!(
                        out,
                        "{}\t{}\t{side}\t{key}\t{:.1}\t{:.1}\t{:.0}\t{:.1}\t{:.1}\t{:.2}\t{:.2}",
                        g.name,
                        spec.name,
                        m.lots,
                        m.won,
                        m.usd,
                        100.0 * m.usd / DEPOSIT,
                        m.fall,
                        100.0 * m.fall / DEPOSIT,
                        m.reward,
                    );
                }
            }
        }
        // the whole range's $ beside, the check against the tables
        for spec in rows {
            let big = spec.big.map(|(k, cap)| Big {
                items: &items,
                k,
                cap,
            });
            let b = book(g, g.at(4)?.of(spec), 1.0, big);
            let v = trades(&b, &real(&b, spec.room()));
            let s = stats(cases, &v);
            println!(
                "whole\t{}\t{}\t{:.0} $\tfall {:.2} %",
                g.name,
                spec.name,
                s.usd,
                100.0 * s.fall / DEPOSIT
            );
        }
    }
    Ok(vec![("months-4ms.tsv", out)])
}
