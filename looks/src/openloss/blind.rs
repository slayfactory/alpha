//! What is open at once: counts from the times, sides and $ alone; no result is read.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::Result;

use super::rules::{self, Book, Chains, Grid, Rule, Set, DAY_MS};
use crate::exit_ahead::orders::DEPOSIT;

/// Time spent at each level while at least one lot is open: `(level, ms)`; the episodes at or above 3, 5 and 10.
struct Levels {
    spans: Vec<(f64, i64)>,
}

impl Levels {
    fn new(mut ev: Vec<(i64, f64)>) -> Levels {
        ev.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut spans = Vec::new();
        let (mut now, mut last) = (0.0_f64, 0_i64);
        for (t, d) in ev {
            if now > 1e-9 && t > last {
                spans.push((now, t - last));
            }
            now += d;
            last = t;
        }
        Levels { spans }
    }
    fn most(&self) -> f64 {
        self.spans.iter().map(|s| s.0).fold(0.0, f64::max)
    }
    /// The level not passed in `q` of the time with something open.
    fn at(&self, q: f64) -> f64 {
        let mut v = self.spans.clone();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: i64 = v.iter().map(|s| s.1).sum();
        let want = q * f64_from_i64(total);
        let mut run = 0.0;
        for (l, ms) in v {
            run += f64_from_i64(ms);
            if run >= want {
                return l;
            }
        }
        0.0
    }
}

fn events<'a>(g: &'a Grid, set: Set, pick: &'a dyn Fn(bool) -> bool, usd: bool) -> Vec<(i64, f64)> {
    g.lots
        .iter()
        .filter(|l| set.holds(l.fine) && pick(l.long()))
        .flat_map(|l| {
            let w = if usd { l.usd } else { 1.0 };
            [(l.t_in, w), (l.t_out, -w)]
        })
        .collect()
}

/// Episodes with at least `k` lots of one side: how many, on how many days.
fn episodes(ev: Vec<(i64, f64)>, k: f64) -> (usize, usize) {
    let mut ev = ev;
    ev.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut now, mut n, mut inside) = (0.0, 0, false);
    let mut days = BTreeSet::new();
    for (t, d) in ev {
        now += d;
        let up = now > k - 0.5;
        if up && !inside {
            n += 1;
            days.insert(t.div_euclid(DAY_MS));
        }
        inside = up;
    }
    (n, days.len())
}

pub fn bucket(n: usize) -> usize {
    match n {
        0 => 0,
        1 | 2 => 1,
        3..=5 => 2,
        _ => 3,
    }
}

pub const BUCKETS: [&str; 4] = ["0", "1 - 2", "3 - 5", "6+"];

/// Other lots of its side open at the lot's fill.
pub fn open_at_fill(g: &Grid, set: Set, taken: &[f64], i: usize) -> usize {
    let Some(me) = g.lots.get(i) else { return 0 };
    g.lots
        .iter()
        .zip(taken)
        .enumerate()
        .filter(|(j, (l, s))| {
            *j != i
                && **s > 0.0
                && set.holds(l.fine)
                && l.long() == me.long()
                && l.t_in <= me.t_in
                && me.t_in < l.t_out
        })
        .count()
}

pub fn run(book: &Book, out: &Path) -> Result<()> {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "orders.tsv: {} rows, {} of LYNUSDT left out\n",
        book.rows, book.left_out
    );
    for set in [Set::Fine, Set::All] {
        let _ = writeln!(s, "### {}\n", set.name());
        let _ = writeln!(s, "Stored lots, before any 500 $ rule. Most / 99 / 95 of 100 by the time with a lot open.\n");
        let _ = writeln!(
            s,
            "| grid | lots | long at once | short at once | together | $ standing / 500 |"
        );
        let _ = writeln!(s, "|---|---|---|---|---|---|");
        for (gr, g) in rules::GRIDS.iter().zip(&book.grids) {
            let tri = |l: &Levels, div: f64| {
                format!(
                    "{:.1} / {:.1} / {:.1}",
                    l.most() / div,
                    l.at(0.99) / div,
                    l.at(0.95) / div
                )
            };
            let n = g.lots.iter().filter(|l| set.holds(l.fine)).count();
            let _ = writeln!(
                s,
                "| {gr} | {n} | {} | {} | {} | {} |",
                tri(&Levels::new(events(g, set, &|l| l, false)), 1.0),
                tri(&Levels::new(events(g, set, &|l| !l, false)), 1.0),
                tri(&Levels::new(events(g, set, &|_| true, false)), 1.0),
                tri(&Levels::new(events(g, set, &|_| true, true)), DEPOSIT),
            );
        }
        let _ = writeln!(
            s,
            "\n| grid | windows with 3+ lots a side: falls / rises (days) | 5+ | 10+ |"
        );
        let _ = writeln!(s, "|---|---|---|---|");
        for (gr, g) in rules::GRIDS.iter().zip(&book.grids) {
            let cell = |k: f64| {
                let (a, da) = episodes(events(g, set, &|l| l, false), k);
                let (b, db) = episodes(events(g, set, &|l| !l, false), k);
                format!("{a} ({da}) / {b} ({db})")
            };
            let _ = writeln!(
                s,
                "| {gr} | {} | {} | {} |",
                cell(3.0),
                cell(5.0),
                cell(10.0)
            );
        }
        counts(&mut s, book, set);
    }
    taken_away(&mut s, book);
    std::fs::write(out.join("blind.md"), &s)?;
    print!("{s}");
    Ok(())
}

/// The sizes of the step-3 groups, what the named cap takes away, and what these counts can tell (model).
fn counts(s: &mut String, book: &Book, set: Set) {
    let chains = Chains::new(book, set);
    let mut by_open = [
        (0usize, BTreeSet::new()),
        Default::default(),
        Default::default(),
        Default::default(),
    ];
    let mut by_rest = by_open.clone();
    let mut all = 0usize;
    for g in &book.grids {
        let live = rules::take(g, set, Rule::Live, set == Set::All);
        for (i, l) in g.lots.iter().enumerate() {
            if live.get(i).is_none_or(|x| *x <= 0.0) {
                continue;
            }
            all += 1;
            let c = chains.of(l.t_in);
            for (table, n) in [
                (&mut by_open, open_at_fill(g, set, &live, i)),
                (&mut by_rest, rules::resting(g, set, l)),
            ] {
                if let Some(b) = table.get_mut(bucket(n)) {
                    b.0 += 1;
                    b.1.insert(c);
                }
            }
        }
    }
    let n_units = chains.len();
    let _ = writeln!(s, "\nLive (the 500 $ rule in), four grids together: {all} lots in {n_units} chains (gaps under 60 s).\n");
    let _ = writeln!(
        s,
        "| by | 0 | 1 - 2 | 3 - 5 | 6+ | R a lot seen against the group 0 at 80 % power (model) |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|---|");
    for (name, t) in [
        ("lots of its side open at the fill", &by_open),
        ("orders of its side resting at the send", &by_rest),
    ] {
        // a lot's R: SD 1.5 taken, not read; lots of one chain and the four grids' copies are one draw
        let mde: Vec<String> = t
            .iter()
            .skip(1)
            .map(|b| {
                let base = t.first().map_or(0, |b| b.1.len());
                if b.1.is_empty() {
                    return "-".into();
                }
                format!(
                    "{:.2}",
                    2.8 * 1.5
                        * (1.0 / f64_from_usize(base) + 1.0 / f64_from_usize(b.1.len())).sqrt()
                )
            })
            .collect();
        let cells: Vec<String> = t
            .iter()
            .map(|b| format!("{} ({})", b.0, b.1.len()))
            .collect();
        let _ = writeln!(
            s,
            "| {name}: lots (chains) | {} | {} |",
            cells.join(" | "),
            mde.join(" / ")
        );
    }
}

/// Per rule: the lots a grid it takes away from the stored ones and the smallest income difference that count can show.
fn taken_away(s: &mut String, book: &Book) {
    let _ = writeln!(s, "### Lots a grid each rule takes away from live's (chains), and the smallest income difference a grid seen at 80 % power (model: a lot's $ SD 7.5 taken, a chain's lots move together)\n");
    let _ = writeln!(
        s,
        "| rule | fine step | all contracts, one 500 $ deposit | all contracts, no 500 $ rule |"
    );
    let _ = writeln!(s, "|---|---|---|---|");
    let sets = [(Set::Fine, false), (Set::All, true), (Set::All, false)];
    let base: Vec<usize> = sets
        .iter()
        .map(|&(set, dep)| {
            book.grids
                .iter()
                .map(|g| {
                    rules::take(g, set, Rule::Live, dep)
                        .iter()
                        .filter(|x| **x > 0.0)
                        .count()
                })
                .sum()
        })
        .collect();
    let cells: Vec<String> = base
        .iter()
        .map(|n| format!("{:.0}", f64_from_usize(*n) / 4.0))
        .collect();
    let _ = writeln!(s, "| live: lots taken | {} |", cells.join(" | "));
    for rule in [
        Rule::Side(1),
        Rule::Side(2),
        Rule::Side(3),
        Rule::Side(5),
        Rule::Side(10),
        Rule::Both(3),
        Rule::Both(5),
    ] {
        let cells: Vec<String> = sets
            .iter()
            .map(|&(set, dep)| {
                let chains = Chains::new(book, set);
                let (mut n, mut units) = (0usize, BTreeSet::new());
                for g in &book.grids {
                    let live = rules::take(g, set, Rule::Live, dep);
                    let cap = rules::take(g, set, rule, dep);
                    for ((l, a), b) in g.lots.iter().zip(live).zip(cap) {
                        if a > 0.0 && b <= 0.0 {
                            n += 1;
                            units.insert(chains.of(l.t_in));
                        }
                    }
                }
                let a_grid = f64_from_usize(n) / 4.0;
                let together = (a_grid / f64_from_usize(units.len().max(1))).max(1.0);
                let mde = usize_from_f64((2.8 * 7.5 * (a_grid * together).sqrt()).round());
                format!("{a_grid:.0} ({}); {mde} $", units.len())
            })
            .collect();
        let _ = writeln!(s, "| {} | {} |", rule.name(), cells.join(" | "));
    }
}
