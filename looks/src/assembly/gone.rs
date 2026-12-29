//! H-622 (`kb/task/TK-1125/exits-v4.md`): the stop that does not wait - a stopped lot whose price already stands beyond its stop
//! by X of the stop's distance is sold at the market at once, else the limit at the stop as version 4 has it. Beside: the same
//! number of lots sent to the market at random among those under the limit. And the three picks together.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use anyhow::{Context, Result};
use chrono::DateTime;

use super::exits::{
    cells, measure, pick, played, row_lines, side, Exit, M, MEASURES, OWN, SIDES, SIREN,
};
use super::falls;
use super::levers::{among, cut, facts, median_risk, shares, Lever, Rng};
use super::read::{Cell, Range, GONE};
use super::rows::{dealt, prepare, Prep, Row};
use super::Args;
use crate::fastturn::money::stats;
use crate::riskset::money::{Trade, GRIDS};

const DRAWS: usize = 2_000;
/// X, shares of the stop's distance.
const BEYOND: [f64; 4] = [0.1, 0.25, 0.5, 1.0];
/// The touched lots are listed one by one.
const LOTS_HEAD: &str = "range\tflight\trow\tgrid\tcoin\tside\tt_in_utc\tpast\tusd_v4\tusd_rule\n";

/// The reading (an index into [`GONE`]) and X.
#[derive(Clone, Copy)]
struct Rule {
    reading: usize,
    beyond: f64,
}

impl Rule {
    fn name(self) -> String {
        format!(
            "beyond {} of the stop ({})",
            self.beyond,
            GONE.get(self.reading).copied().unwrap_or("?")
        )
    }

    fn all() -> Vec<Self> {
        (0..GONE.len())
            .flat_map(|reading| BEYOND.map(|beyond| Self { reading, beyond }))
            .collect()
    }
}

fn copy(p: &Prep) -> Prep {
    Prep {
        at: p.at,
        line: p.line,
        stick: p.stick,
        lot: p.lot.clone(),
        size: p.size,
        take: p.take.clone(),
    }
}

/// The market sale of a lot under the limit at the stop: (ms, net share). Sent at the send it is the stored exit.
fn market(cell: &Cell, p: &Prep, reading: usize) -> Option<(i64, f64)> {
    let g = cell.reads.get(p.at)?.gone?;
    if reading % 2 == 1 {
        return Some(g.late);
    }
    cell.study.cases.lots.get(p.at).map(|l| (l.t_out, l.net))
}

/// The version's lots with those of `sold` at the market.
fn switched(cell: &Cell, prep: &[Prep], reading: usize, sold: &[bool]) -> Vec<Prep> {
    prep.iter()
        .zip(sold)
        .map(|(p, &sold)| {
            let mut out = copy(p);
            if let Some((t, net)) = market(cell, p, reading).filter(|_| sold) {
                out.lot.t_out = t;
                out.lot.net = net;
            }
            out
        })
        .collect()
}

fn marked(cell: &Cell, prep: &[Prep], rule: Rule) -> Vec<bool> {
    prep.iter()
        .map(|p| {
            cell.reads.get(p.at).and_then(|r| r.gone).is_some_and(|g| {
                g.past
                    .get(rule.reading)
                    .is_some_and(|&x| x >= rule.beyond - 1e-9)
            })
        })
        .collect()
}

/// The same number a grid, at random among the lots under the limit.
fn mixed(cell: &Cell, prep: &[Prep], sold: &[bool], rng: &mut Rng) -> Vec<bool> {
    let mut out = vec![false; prep.len()];
    for grid in GRIDS {
        let mut under: Vec<usize> = prep
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.lot.grid == grid && cell.reads.get(p.at).is_some_and(|r| r.gone.is_some())
            })
            .map(|(i, _)| i)
            .collect();
        let n = prep
            .iter()
            .zip(sold)
            .filter(|(p, &s)| s && p.lot.grid == grid)
            .count();
        for k in 0..n.min(under.len()) {
            let j = k + rng.below(under.len() - k);
            under.swap(k, j);
            if let Some(x) = under.get(k).and_then(|&i| out.get_mut(i)) {
                *x = true;
            }
        }
    }
    out
}

fn draws(
    cell: &Cell,
    prep: &[Prep],
    reading: usize,
    sold: &[bool],
    threads: usize,
) -> Result<Vec<M>> {
    let threads = threads.max(1);
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    (w..DRAWS)
                        .step_by(threads)
                        .map(|d| {
                            let seed = u64::try_from(d).unwrap_or(0) + 1;
                            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                            let s = mixed(cell, prep, sold, &mut rng);
                            let v = switched(cell, prep, reading, &s);
                            measure(cell, &dealt(&v, 1.0))
                        })
                        .collect::<Vec<M>>()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow::anyhow!("a draw failed")))
            .collect::<Result<Vec<_>>>()
            .map(|v| v.concat())
    })
}

fn utc(t: i64) -> String {
    DateTime::from_timestamp_millis(t)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d %H:%M:%S").to_string())
}

type Id<'a> = (u32, &'a str, i8, i64);

fn by_lot<'a>(v: &[Trade<'a>]) -> HashMap<Id<'a>, f64> {
    v.iter()
        .map(|t| ((t.l.grid, t.l.coin.as_str(), t.l.sd, t.l.t_in), t.pnl))
        .collect()
}

/// The touched lots the deposit took, one by one.
fn listed(
    out: &mut String,
    head: &str,
    cell: &Cell,
    prep: &[Prep],
    rule: Rule,
    sold: &[bool],
    versions: (&[Trade<'_>], &[Trade<'_>]),
) {
    let (was, now) = (by_lot(versions.0), by_lot(versions.1));
    for (p, _) in prep.iter().zip(sold).filter(|(_, &s)| s) {
        let id = (p.lot.grid, p.lot.coin.as_str(), p.lot.sd, p.lot.t_in);
        let (Some(a), Some(b)) = (was.get(&id), now.get(&id)) else {
            continue;
        };
        let past = cell
            .reads
            .get(p.at)
            .and_then(|r| r.gone)
            .and_then(|g| g.past.get(rule.reading).copied())
            .unwrap_or(f64::NAN);
        let _ = writeln!(
            out,
            "{head}\t{}\t{}\t{}\t{}\t{past:.2}\t{a:.2}\t{b:.2}",
            p.lot.grid,
            p.lot.coin,
            p.lot.sd,
            utc(p.lot.t_in)
        );
    }
}

fn months(out: &mut String, head: &str, cell: &Cell, v: &[Trade<'_>]) {
    for (sd, name) in SIDES {
        for (month, usd) in stats(&cell.study.cases, &side(v, sd)).months {
            let _ = writeln!(out, "{head}\t{name}\t{month}\t{usd:.2}");
        }
    }
}

/// The rows of the stop rule, their random control and their pick; back: the rule picked on each range.
fn rule_rows(a: &Args, ranges: &[Range], version: &Row) -> Result<Vec<Rule>> {
    let list = Rule::all();
    let first = a.flights.first().copied().context("--flights")?;
    let mut tsv = format!(
        "range\tflight\trow\tside\t{MEASURES}\tsiren_usd\tsiren_fall_pct\tunder_limit\ttouched\tdraw_fall_under\tdraw_usd_over\tdraw_rr_over\tdraw_fall_mid\tdraw_usd_mid\tdraw_rr_mid\n"
    );
    let mut lots = String::from(LOTS_HEAD);
    let mut said = String::new();
    let mut reads: Vec<(M, Vec<M>)> = Vec::new();
    for &flight in &a.flights {
        for r in ranges {
            let cell = r
                .cell(flight, version.near, false)
                .with_context(|| format!("{}: no cell at {flight} ms", r.name))?;
            let prep = prepare(cell, version, false);
            let base = dealt(&prep, 1.0);
            let own = measure(cell, &base);
            let under = prep
                .iter()
                .filter(|p| cell.reads.get(p.at).is_some_and(|x| x.gone.is_some()))
                .count();
            let under = f64::from(u32::try_from(under).unwrap_or(0)) / 4.0;
            let mut rows_m = Vec::new();
            for &rule in &list {
                let sold = marked(cell, &prep, rule);
                let v = switched(cell, &prep, rule.reading, &sold);
                let trades = dealt(&v, 1.0);
                let m = measure(cell, &trades);
                let touched = sold.iter().filter(|&&x| x).count();
                let touched = f64::from(u32::try_from(touched).unwrap_or(0)) / 4.0;
                let place = if flight == first {
                    let d = draws(cell, &prep, rule.reading, &sold, a.threads)?;
                    Some(among(&m, &d))
                } else {
                    None
                };
                let siren: Vec<_> = trades
                    .iter()
                    .filter(|t| t.l.coin == SIREN)
                    .cloned()
                    .collect();
                let sm = measure(cell, &siren);
                for (sd, side_name) in SIDES {
                    let _ = write!(
                        tsv,
                        "{}\t{flight}\t{}\t{side_name}\t{}\t{:.2}\t{:.2}\t{under:.1}\t{touched:.1}",
                        r.name,
                        rule.name(),
                        cells(&measure(cell, &side(&trades, sd))),
                        sm.usd,
                        sm.fall
                    );
                    if let Some(p) = place.as_ref().filter(|_| sd == 0) {
                        let _ = write!(
                            tsv,
                            "\t{:.3}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.3}",
                            p.fall_under, p.usd_over, p.rr_over, p.fall_mid, p.usd_mid, p.rr_mid
                        );
                    }
                    tsv.push('\n');
                }
                listed(
                    &mut lots,
                    &format!("{}\t{flight}\t{}", r.name, rule.name()),
                    cell,
                    &prep,
                    rule,
                    &sold,
                    (&base, &trades),
                );
                rows_m.push(m);
            }
            if flight == first {
                reads.push((own, rows_m));
            }
        }
    }
    let mut picked = Vec::new();
    for (r, (own, rows_m)) in ranges.iter().zip(&reads) {
        let best = pick(own, rows_m);
        let rule = *list.get(best).context("row")?;
        picked.push(rule);
        let _ = writeln!(said, "picked on {}: `{}`", r.name, rule.name());
        for (other, (own, rows_m)) in ranges.iter().zip(&reads) {
            let _ = writeln!(
                said,
                "  {}: version 4 {}\n    the rule {}",
                other.name,
                cells(own),
                cells(rows_m.get(best).context("row")?)
            );
        }
    }
    std::fs::write(a.out.join("gone.tsv"), tsv)?;
    std::fs::write(a.out.join("gone-lots.tsv"), lots)?;
    std::fs::write(a.out.join("gone-picks.txt"), said)?;
    Ok(picked)
}

/// Version 4, each pick alone and the three together, picked on one range and read on all: measures, months, falls.
pub(super) fn write(
    a: &Args,
    ranges: &[Range],
    version: &Row,
    exits: &[(Exit, Exit)],
    levers: &[(String, Lever)],
) -> Result<()> {
    let rules = rule_rows(a, ranges, version)?;
    let mut said =
        format!("range\tflight\tpicked_on\trow\tside\t{MEASURES}\tsiren_usd\tsiren_fall_pct\n");
    let mut by_month = String::from("range\tflight\tpicked_on\trow\tside\tmonth\tusd\n");
    let mut fallen = String::from(falls::HEAD);
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for (k, from) in ranges.iter().enumerate() {
        let &(long, short) = exits.get(k).context("exit pick")?;
        let (lever_name, lever) = levers.get(k).context("lever pick")?;
        let rule = *rules.get(k).context("rule pick")?;
        names.insert(
            from.name.clone(),
            format!(
                "long `{}`; short `{}`; lever `{lever_name}`; stop `{}`",
                long.name(),
                short.name(),
                rule.name()
            ),
        );
        for &flight in &a.flights {
            for r in ranges {
                let cell = r
                    .cell(flight, version.near, false)
                    .with_context(|| format!("{}: no cell at {flight} ms", r.name))?;
                let prep = prepare(cell, version, false);
                let gapped = switched(cell, &prep, rule.reading, &marked(cell, &prep, rule));
                let levered = |p: &[Prep]| {
                    let f = facts(cell, p);
                    cut(p, &shares(&f, *lever, median_risk(&f)))
                };
                let only_lever = levered(&prep);
                let all = levered(&gapped);
                for (row, p, l, s) in [
                    ("version 4", &prep, &OWN, &OWN),
                    ("exit", &prep, &long, &short),
                    ("lever", &only_lever, &OWN, &OWN),
                    ("stop", &gapped, &OWN, &OWN),
                    ("all together", &all, &long, &short),
                ] {
                    let v = played(cell, p, l, s);
                    let head = format!("{}\t{flight}\t{}\t{row}", r.name, from.name);
                    row_lines(&mut said, &head, cell, &v);
                    months(&mut by_month, &head, cell, &v);
                    if row == "all together" && flight == a.flights.first().copied().unwrap_or(4) {
                        falls::write(
                            &mut fallen,
                            &r.name,
                            &format!("all together, picked on {}", from.name),
                            &v,
                        );
                    }
                }
            }
        }
    }
    for (k, v) in &names {
        let _ = writeln!(said, "# picked on {k}: {v}");
    }
    std::fs::write(a.out.join("together.tsv"), said)?;
    std::fs::write(a.out.join("months.tsv"), by_month)?;
    std::fs::write(a.out.join("falls-together.tsv"), fallen)?;
    Ok(())
}
