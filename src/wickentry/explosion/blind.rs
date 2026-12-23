//! Point 1 of the page: the counts, nothing of an outcome. The only number read from a result column is the standard error of the mean R; the mean itself is not printed.

use super::read::{self, Ev, Lot, Own, FIRST_DAY, LAST_DAY};
use super::stats::band;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

#[derive(clap::Args, Debug)]
pub struct BlindArgs {
    /// the directory of `events.tsv` and `lots.tsv`
    #[arg(long)]
    pub run: PathBuf,
    /// `lots.tsv` of cell 1504 with mended exits
    #[arg(long)]
    pub own: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

fn quant(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    let k = usize_from_f64((q * f64_from_usize(v.len().saturating_sub(1))).round());
    v.get(k).copied().unwrap_or(f64::NAN)
}

fn pct(k: usize, n: usize) -> f64 {
    100.0 * f64_from_usize(k) / f64_from_usize(n.max(1))
}

/// The three coins with the most lots of a set.
pub fn three_largest<'a>(syms: impl Iterator<Item = &'a str>) -> Vec<(&'a str, usize)> {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for s in syms {
        *by.entry(s).or_default() += 1;
    }
    let mut v: Vec<(&str, usize)> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v.truncate(3);
    v
}

fn counts(out: &mut String, events: &[Ev]) {
    out.push_str("book\tdepth\tside\tmonth\tevents\tfilled\tfilled_pct\trefused_events\trefused_sends\tblow_events\tblow_pct\tleg_med\tleg_p90\tfill_min_med\tfill_min_p90\tjump_med_stops\tjump_over_quarter_pct\n");
    let mut groups: BTreeMap<(String, String, i64, String), Vec<&Ev>> = BTreeMap::new();
    for e in events {
        for m in [e.month.clone(), "all".to_string()] {
            groups
                .entry((e.book.clone(), e.depth.clone(), e.d, m))
                .or_default()
                .push(e);
        }
    }
    for ((book, depth, d, month), v) in &groups {
        let n = v.len();
        let filled: Vec<&&Ev> = v.iter().filter(|e| e.filled).collect();
        let mins: Vec<f64> = filled
            .iter()
            .map(|e| f64_from_i64(e.t_fill - e.t_ev) / 60_000.0)
            .collect();
        let jumps: Vec<f64> = filled.iter().filter_map(|e| e.jump).collect();
        let legs: Vec<f64> = v.iter().map(|e| e.leg).collect();
        let side = if *d > 0 { "rise" } else { "fall" };
        let _ = writeln!(
            out,
            "{book}\t{depth}\t{side}\t{month}\t{n}\t{}\t{:.1}\t{}\t{}\t{}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.3}\t{:.1}",
            filled.len(),
            pct(filled.len(), n),
            v.iter().filter(|e| e.refused > 0).count(),
            v.iter().map(|e| e.refused).sum::<i64>(),
            v.iter().filter(|e| e.blow).count(),
            pct(v.iter().filter(|e| e.blow).count(), n),
            quant(legs.clone(), 0.5),
            quant(legs, 0.9),
            quant(mins.clone(), 0.5),
            quant(mins, 0.9),
            quant(jumps.clone(), 0.5),
            pct(jumps.iter().filter(|&&x| x > 0.25).count(), jumps.len()),
        );
    }
}

fn coins(out: &mut String, events: &[Ev], lots: &[Lot]) {
    out.push_str("\nbook\tdepth\tcoins\tcoin_days\tlots\tlots_a_coin_day\tmax_lots_a_coin_day\tthree_largest_coins\n");
    let mut keys: BTreeSet<(&str, &str)> = BTreeSet::new();
    keys.extend(events.iter().map(|e| (e.book.as_str(), e.depth.as_str())));
    for (book, depth) in keys {
        let v: Vec<&Lot> = lots
            .iter()
            .filter(|l| l.book == book && l.depth == depth)
            .collect();
        let mut days: BTreeMap<String, usize> = BTreeMap::new();
        for l in &v {
            *days.entry(l.coin_day()).or_default() += 1;
        }
        let names: BTreeSet<&str> = v.iter().map(|l| l.sym.as_str()).collect();
        let big: Vec<String> = three_largest(v.iter().map(|l| l.sym.as_str()))
            .into_iter()
            .map(|(s, n)| format!("{s}:{n}"))
            .collect();
        let _ = writeln!(
            out,
            "{book}\t{depth}\t{}\t{}\t{}\t{:.2}\t{}\t{}",
            names.len(),
            days.len(),
            v.len(),
            f64_from_usize(v.len()) / f64_from_usize(days.len().max(1)),
            days.values().copied().max().unwrap_or(0),
            big.join(",")
        );
    }
}

fn own_lots(out: &mut String, events: &[Ev], own: &[Own]) {
    out.push_str("\nown lots of cell 1504 (grid mean), 1 Oct - 18 Dec\ngroup\tlots\n");
    let mut n = [0usize; 3];
    let mut grids = BTreeSet::new();
    for o in own {
        let day = o.t_in.div_euclid(crate::wickentry::newhighs::event::DAY_MS);
        if !(FIRST_DAY..=LAST_DAY).contains(&day) {
            continue;
        }
        grids.insert(o.grid);
        let k = match read::inside(events, &o.sym, o.t_in) {
            None => 0,
            Some(e) if e.d == o.s => 1,
            Some(_) => 2,
        };
        if let Some(slot) = n.get_mut(k) {
            *slot += 1;
        }
    }
    let g = f64_from_usize(grids.len().max(1));
    for (name, v) in [
        "outside",
        "inside, the event's side",
        "inside, against the event",
    ]
    .iter()
    .zip(n)
    {
        let _ = writeln!(out, "{name}\t{:.1}", f64_from_usize(v) / g);
    }
}

/// The standard errors: 3.1 of them is what a mean must reach to be told from zero.
fn errors(out: &mut String, lots: &[Lot]) {
    out.push_str("\nstandard error of the mean net R (the mean is not shown)\nbook\tdepth\tset\tside\tlots\tse_3day\tse3day_x3.1\tse_coinday\tsecoinday_x3.1\n");
    let keys: BTreeSet<(&str, &str)> = lots
        .iter()
        .map(|l| (l.book.as_str(), l.depth.as_str()))
        .collect();
    for (book, depth) in keys {
        for (set, no_blow) in [("all", false), ("no_blow", true)] {
            for side in [None, Some(1i64), Some(-1)] {
                let v: Vec<&Lot> = lots
                    .iter()
                    .filter(|l| l.book == book && l.depth == depth)
                    .filter(|l| side.is_none_or(|d| l.d == d) && !(no_blow && l.blow))
                    .collect();
                let blocks = band(
                    &v.iter()
                        .map(|l| (l.block(), l.tgt().net))
                        .collect::<Vec<_>>(),
                );
                let days = band(
                    &v.iter()
                        .map(|l| (l.coin_day(), l.tgt().net))
                        .collect::<Vec<_>>(),
                );
                let name = match side {
                    None => "both",
                    Some(1) => "rise",
                    _ => "fall",
                };
                let _ = writeln!(
                    out,
                    "{book}\t{depth}\t{set}\t{name}\t{}\t{:.4}\t{:.3}\t{:.4}\t{:.3}",
                    v.len(),
                    blocks.se,
                    3.1 * blocks.se,
                    days.se,
                    3.1 * days.se
                );
            }
        }
    }
}

pub fn run(a: &BlindArgs) -> Result<()> {
    let events = read::events(&a.run.join("events.tsv"))?;
    let lots = read::lots(&a.run.join("lots.tsv"))?;
    let own = read::own(&a.own)?;
    let mut out = String::new();
    counts(&mut out, &events);
    coins(&mut out, &events, &lots);
    own_lots(&mut out, &events, &own);
    errors(&mut out, &lots);
    std::fs::write(&a.out, &out)?;
    println!("{out}");
    Ok(())
}
