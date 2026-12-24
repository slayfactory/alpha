//! The three texts: `open` (the critic's numbers and lots), `blind` (counts of the closed half, no price of it), `full` (the two
//! words and every row of the page's «Rows without a word», both halves side by side).

pub(super) mod rows;
pub(super) mod table;

use super::lots::{lot, one, rule1, rule2, twins, val, zero, Fill, Twins, FEE};
use super::rec::Rec;
use super::stats::{self, Band, Val};
use super::{half, spread, Args, Counts, Read};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;

pub const HOLD1: i64 = 10_000;
pub const HOLD2: i64 = 5_000;
pub const THE_RULE: Fill = Fill::Big(250, 10_000);

/// The lots of a half and their twins.
pub struct Set {
    pub rows: Vec<usize>,
    pub twins: Twins,
}

impl Set {
    fn new(data: &Read, which: usize, push: bool, hold: i64, threads: usize) -> Set {
        let pass = if push { rule1 } else { rule2 };
        let rows = one(&data.recs, which, pass, hold);
        let twins = twins(&data.recs, &rows, which, push, threads);
        Set { rows, twins }
    }

    /// (record, lot before fees, mean of its twins' lots before fees)
    pub fn values(&self, recs: &[Rec], fill: Fill) -> Vec<(usize, f64, f64)> {
        self.rows
            .iter()
            .zip(&self.twins)
            .filter_map(|(&i, t)| {
                let r = recs.get(i)?;
                let w = super::rec::way(r.moved);
                Some((i, lot(r, fill, w), zero(recs, t, fill)))
            })
            .collect()
    }
}

pub fn vals(recs: &[Rec], v: impl Iterator<Item = (usize, f64)>) -> Vec<Val> {
    v.filter_map(|(i, x)| recs.get(i).map(|r| val(r, x)))
        .collect()
}

pub fn band_of(recs: &[Rec], v: impl Iterator<Item = (usize, f64)>) -> Band {
    stats::band(&vals(recs, v))
}

fn line(out: &mut String, recs: &[Rec], name: &str, v: &[(usize, f64)]) {
    let finite = v.iter().filter(|x| x.1.is_finite()).count();
    let band = band_of(recs, v.iter().copied());
    let _ = writeln!(
        out,
        "{name} | n {finite} of {} | {} | seen {:.3}",
        v.len(),
        band.text(),
        band.seen()
    );
}

fn counts_text(out: &mut String, name: &str, c: &Counts) {
    let _ = writeln!(out, "## {name}: the store\nmark rows {} in {} coin-hours (hours without mark rows are not seen: every number here is of these hours)\nrows reset: {} by a gap over 1.5 s, {} by a mark over 15 % off the index; rows of 1 % and more {}; in the last half hour before a delisting {}; coin-days with rows and no tape {}; rows of 1 % and more with no print in the second before or in the day's first 11 s {}", c.rows, c.hours, c.gap, c.far, c.big, c.closing, c.no_tape, c.no_print);
}

/// The open half as the critic printed it: by the first print, by 500 $ at his + 254 / + 10 004, the quiet seconds, the lot less them.
fn critic_text(out: &mut String, data: &Read, set1: &Set, set2: &Set) {
    let recs = &data.recs;
    let f = set1.values(recs, Fill::First(250, 10_000));
    let b = set1.values(recs, Fill::Big(254, 10_004));
    let page = set1.values(recs, THE_RULE);
    let after = |v: &[(usize, f64, f64)]| v.iter().map(|x| (x.0, x.1 - FEE)).collect::<Vec<_>>();
    let less = |v: &[(usize, f64, f64)]| v.iter().map(|x| (x.0, x.1 - x.2)).collect::<Vec<_>>();
    let quiet = |v: &[(usize, f64, f64)]| v.iter().map(|x| (x.0, x.2 - FEE)).collect::<Vec<_>>();
    let (c, cd, blk) = spread(set1.rows.iter().filter_map(|&i| recs.get(i)));
    let _ = writeln!(
        out,
        "rule 1: {} lots, {c} coins, {cd} coin-days, {blk} blocks",
        set1.rows.len()
    );
    line(
        out,
        recs,
        "first print, after 0.07 (critic +0.350 [+0.272; +0.452], 3 774)",
        &after(&f),
    );
    line(
        out,
        recs,
        "500 $ at + 254 / + 10 004, the critic's run (critic +0.348 [+0.264; +0.453], 3 760)",
        &after(&b),
    );
    line(
        out,
        recs,
        "500 $ at + 250 / + 10 000, the page's words",
        &after(&page),
    );
    line(
        out,
        recs,
        "quiet seconds, first print, after 0.07 (critic -0.170 [-0.215; -0.117])",
        &quiet(&f),
    );
    line(
        out,
        recs,
        "lot less quiet, first print (critic +0.520 [+0.440; +0.629])",
        &less(&f),
    );
    line(out, recs, "lot less quiet, 500 $ at + 250", &less(&page));
    let two = set2.values(recs, Fill::First(250, 5_000));
    let _ = writeln!(out, "rule 2: {} lots", set2.rows.len());
    line(
        out,
        recs,
        "rule 2, lot less quiet, no fee (critic +0.220 [+0.185; +0.262])",
        &less(&two),
    );
    let mut one_vote: HashMap<i64, (f64, f64)> = HashMap::new();
    for x in vals(recs, after(&f).into_iter()) {
        if x.0.is_finite() {
            let e = one_vote.entry(x.1).or_default();
            e.0 += x.0;
            e.1 += 1.0;
        }
    }
    let _ = writeln!(
        out,
        "one vote a coin-day, first print {:+.3} (critic +0.425)",
        stats::mean(one_vote.values().map(|x| x.0 / x.1))
    );
    for (name, keep) in table::MONTHS {
        let v: Vec<(usize, f64)> = after(&f)
            .into_iter()
            .filter(|x| recs.get(x.0).is_some_and(keep))
            .collect();
        line(out, recs, &format!("{name}, first print"), &v);
    }
}

/// Lot by lot against the critic's dump: (lots compared, lines of what differs).
fn compare(path: &std::path::Path, data: &Read, set1: &Set, set2: &Set) -> Result<String> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut theirs: HashMap<(u8, String, i64), (f64, f64)> = HashMap::new();
    for l in text.lines() {
        let cell: Vec<&str> = l.split('\t').collect();
        let get = |i: usize| {
            cell.get(i)
                .copied()
                .context("a short line of the reference")
        };
        theirs.insert(
            (get(0)?.parse()?, get(1)?.to_string(), get(2)?.parse()?),
            (get(3)?.parse()?, get(4)?.parse()?),
        );
    }
    let recs = &data.recs;
    let mut mine: HashMap<(u8, String, i64), (f64, f64)> = HashMap::new();
    for (kind, set, first, big) in [
        (6u8, set1, Fill::First(250, 10_000), Fill::Big(254, 10_004)),
        (1u8, set2, Fill::First(250, 5_000), Fill::Big(254, 5_004)),
    ] {
        for (a, b) in set.values(recs, first).iter().zip(set.values(recs, big)) {
            if let Some(r) = recs.get(a.0) {
                mine.insert((kind, data.name(r.coin).to_string(), r.s), (a.1, b.1));
            }
        }
    }
    let same = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || (a - b).abs() < 1e-6;
    let mut bad: Vec<String> = Vec::new();
    let mut equal = [0usize; 2];
    for (k, v) in &theirs {
        match mine.get(k) {
            None => bad.push(format!("only the critic: {k:?} {v:?}")),
            Some(m) if same(m.0, v.0) && same(m.1, v.1) => {
                if let Some(e) = equal.get_mut(usize::from(k.0 == 1)) {
                    *e += 1;
                }
            }
            Some(m) => bad.push(format!("differs: {k:?} critic {v:?} mine {m:?}")),
        }
    }
    for (k, v) in &mine {
        if !theirs.contains_key(k) {
            bad.push(format!("only mine: {k:?} {v:?}"));
        }
    }
    bad.sort();
    let mut out = format!(
        "## Lot by lot against the critic's `against`\nrule 1: {} equal of {} his, {} mine (first print and 500 $); rule 2: {} equal\ndifferent or one-sided: {}\n",
        equal[0],
        theirs.keys().filter(|k| k.0 == 6).count(),
        set1.rows.len(),
        equal[1],
        bad.len()
    );
    for l in bad.iter().take(30) {
        let _ = writeln!(out, "{l}");
    }
    Ok(out)
}

pub fn open(a: &Args, data: &Read) -> Result<String> {
    let set1 = Set::new(data, 0, true, HOLD1, a.threads);
    let set2 = Set::new(data, 0, false, HOLD2, a.threads);
    let mut out = String::new();
    if let Some(c) = data.counts.first() {
        counts_text(&mut out, "open half", c);
    }
    critic_text(&mut out, data, &set1, &set2);
    out.push_str(&compare(&a.reference, data, &set1, &set2)?);
    Ok(out)
}

/// Counts of the closed half and the smallest mean it can see: no price move of it is in this text.
pub fn blind(threads: usize, data: &Read) -> String {
    let recs = &data.recs;
    let mut out = String::new();
    if let Some(c) = data.counts.get(1) {
        counts_text(&mut out, "closed half", c);
    }
    for (name, push, hold, fill) in [
        ("rule 1", true, HOLD1, THE_RULE),
        ("rule 2", false, HOLD2, Fill::First(250, HOLD2)),
    ] {
        let pass = if push { rule1 } else { rule2 };
        let open = Set::new(data, 0, push, hold, threads);
        let closed = Set::new(data, 1, push, hold, threads);
        let rows = recs
            .iter()
            .filter(|r| half(super::lots::day_of(r)) == 1 && pass(r))
            .count();
        let (c, cd, blk) = spread(closed.rows.iter().filter_map(|&i| recs.get(i)));
        let (_, open_cd, open_blk) = spread(open.rows.iter().filter_map(|&i| recs.get(i)));
        let no_fill = closed
            .rows
            .iter()
            .filter_map(|&i| recs.get(i))
            .filter(|r| !lot(r, fill, super::rec::way(r.moved)).is_finite())
            .count();
        let without = closed.twins.iter().filter(|t| t.len() < 5).count();
        // the spread of the open half alone, scaled by the clusters of the closed one
        let v: Vec<(usize, f64)> = open
            .values(recs, fill)
            .into_iter()
            .map(|x| (x.0, if push { x.1 - FEE } else { x.1 - x.2 }))
            .collect();
        let seen = band_of(recs, v.into_iter()).seen();
        let by_days = seen * (super::super::n(open_cd) / super::super::n(cd)).sqrt();
        let by_blocks = seen * (super::super::n(open_blk) / super::super::n(blk)).sqrt();
        let _ = writeln!(out, "## {name}\nrows that pass {rows}; lots {}, coins {c}, coin-days {cd}, blocks {blk}; lots without {} {no_fill}; lots with fewer than five twins {without}\nsmallest mean seen (model from the open half's spread): {:.3} %", closed.rows.len(), if push { "500 $ in or out" } else { "a print of our side in or out" }, by_days.max(by_blocks));
    }
    out
}

pub fn full(a: &Args, data: &Read) -> Result<String> {
    let set1 = [
        Set::new(data, 0, true, HOLD1, a.threads),
        Set::new(data, 1, true, HOLD1, a.threads),
    ];
    let set2 = [
        Set::new(data, 0, false, HOLD2, a.threads),
        Set::new(data, 1, false, HOLD2, a.threads),
    ];
    let mut out = String::new();
    for (name, c) in ["open half", "closed half"].iter().zip(&data.counts) {
        counts_text(&mut out, name, c);
    }
    rows::words(&mut out, data, &set1, &set2);
    table::rows(&mut out, a, data, &set1)?;
    table::beside(&mut out, data, &set1);
    rows::hand(&mut out, data, &set1);
    rows::dump(a, data, &set1, &set2)?;
    Ok(out)
}
