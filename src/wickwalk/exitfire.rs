//! TK-1125 exit depth stop, after the critic's AMEND (`docs/research/reviews/tk1125-critic-2026-12-20-exit-depth-stop-spec.md`, items 2, 3, 9): the DESCRIPTIVE count of the fires of a depth stop on T1's carried legs,
//! read on the raw tape in the same pass as `exittape` (`alpha-wick exittape --depths`). No money, no stop fill, no verdict: only when the adverse move from the average entry first reaches each depth, and whether
//! the leg later fills at the floor («back»).
//!
//! A depth `d` FIRES at the first raw print from `t_close` with `adverse >= d` that comes BEFORE the leg's floor fill; the order check (the resting order `max(live centre, floor)`) comes first at every print, exactly
//! as `exitcarry::walk_tapes` fills, so the leg that fills at a print never fires at it. The first carried print is the base close (the walker closes the leg at the window's last print and the tape starts at that
//! `t_close`): a fire on it (`idx == 0`) is «at the close» (the leg is already `d` under water when T1 takes over: the stop would only put it back to the base close), a fire on a later print (`idx >= 1`) is «after
//! the close» (the adverse move happens during the carry, the only fires a stop can act on). Depths are ascending, one sweep serves all of them.

use super::exitcarry::{order_at, Tape};
use super::exitdepth::GATE_LEGS;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The first print that reaches a depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    /// index in the carried prints (0 = the first print at or after `t_close`)
    pub idx: usize,
    pub t: i64,
    pub p: f64,
}

/// What one sweep of a carried leg found.
#[derive(Clone, Debug, PartialEq)]
pub struct Scan {
    /// prints read (up to the fill, or all prints of the month)
    pub n_prints: usize,
    /// adverse move at the first carried print, % of the average entry (the base-close mark)
    pub adv0: f64,
    /// worst adverse move before the fill (or before the month end), %
    pub worst: f64,
    /// the first print through the resting order: (index, ms)
    pub fill: Option<(usize, i64)>,
    /// per depth (ascending, as given): the first print that reaches it before the fill
    pub fires: Vec<Option<Fire>>,
}

/// The adverse move of price `p` from the average entry `avg`, % of `avg` (long: below; short: above).
pub fn adverse_pct(sd: f64, avg: f64, p: f64) -> f64 {
    -sd * (p - avg) / avg * 100.0
}

/// One sweep over the carried prints `t` / `p` (from `t_close`, ascending) with the live centre grid `c` (`w0` its first second): the floor fill by the rule of the cache walk and the first print at each depth of
/// `depths` (ascending). `None` when there is no print.
pub fn scan(
    sd: f64,
    avg: f64,
    tick: f64,
    floor: f64,
    t: &[i64],
    p: &[f64],
    c: &[f64],
    w0: i64,
    depths: &[f64],
) -> Option<Scan> {
    t.first()?;
    let tp = Tape { t, p, c, w0 };
    let half = 0.5 * tick;
    let mut fires: Vec<Option<Fire>> = vec![None; depths.len()];
    let mut next = 0usize;
    let mut s = Scan {
        n_prints: 0,
        adv0: f64::NAN,
        worst: f64::NEG_INFINITY,
        fill: None,
        fires: Vec::new(),
    };
    for (i, (&tt, &pp)) in t.iter().zip(p).enumerate() {
        s.n_prints = i + 1;
        let a = adverse_pct(sd, avg, pp);
        if i == 0 {
            s.adv0 = a;
        }
        let e = order_at(sd, Some(floor), &tp, tt, tick);
        if sd * (pp - e) > half {
            s.fill = Some((i, tt));
            break;
        }
        s.worst = s.worst.max(a);
        while let Some(&d) = depths.get(next) {
            if a < d {
                break;
            }
            if let Some(slot) = fires.get_mut(next) {
                *slot = Some(Fire {
                    idx: i,
                    t: tt,
                    p: pp,
                });
            }
            next += 1;
        }
    }
    s.fires = fires;
    Some(s)
}

/// One carried leg of one part and margin, as the count reads it.
#[derive(Clone, Debug)]
pub struct FireRow {
    /// `A-r0-ph0`
    pub part: String,
    pub m: i64,
    /// month, coin, side, `t_close`, average entry, lots: the position of the «161 unique» rule
    pub key: String,
    pub short: bool,
    pub sc: Scan,
}

impl FireRow {
    fn month(&self) -> &str {
        self.part.split('-').next().unwrap_or("")
    }
    fn choice(&self) -> &str {
        self.part.split_once('-').map_or("", |x| x.1)
    }
    fn back(&self) -> bool {
        self.sc.fill.is_some()
    }
}

/// One row of the count.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Count {
    /// `unique` (one leg per key) or `rows` (every row of the 8 parts of the month)
    pub universe: String,
    pub month: String,
    pub m: i64,
    pub depth: f64,
    pub n: usize,
    /// fired on the first carried print: already `depth` under water at the base close
    pub at_close: usize,
    /// fired on a later print: the adverse move happens during the carry
    pub after: usize,
    /// of the legs that fire after the close: they later fill at the floor / are open at the month end
    pub after_back: usize,
    pub after_not_back: usize,
    pub after_shorts: usize,
    pub after_longs: usize,
    /// rows only: the parts of the month, min / max of the legs that fire after the close per part, and the parts with at least `GATE_LEGS`
    pub n_parts: usize,
    pub part_after: (usize, usize),
    pub parts_ge_gate: usize,
}

fn cell(universe: &str, month: &str, m: i64, depth: f64, di: usize, rows: &[&FireRow]) -> Count {
    let at = |r: &&FireRow| r.sc.fires.get(di).copied().flatten();
    let after: Vec<&&FireRow> = rows
        .iter()
        .filter(|r| at(r).is_some_and(|f| f.idx >= 1))
        .collect();
    let parts: BTreeSet<&str> = rows.iter().map(|r| r.part.as_str()).collect();
    let per_part: Vec<usize> = if universe == "rows" {
        parts
            .iter()
            .map(|p| after.iter().filter(|r| r.part == *p).count())
            .collect()
    } else {
        Vec::new()
    };
    let back = after.iter().filter(|r| r.back()).count();
    let shorts = after.iter().filter(|r| r.short).count();
    Count {
        universe: universe.to_string(),
        month: month.to_string(),
        m,
        depth,
        n: rows.len(),
        at_close: rows
            .iter()
            .filter(|r| at(r).is_some_and(|f| f.idx == 0))
            .count(),
        after: after.len(),
        after_back: back,
        after_not_back: after.len() - back,
        after_shorts: shorts,
        after_longs: after.len() - shorts,
        n_parts: per_part.len(),
        part_after: (
            per_part.iter().copied().min().unwrap_or(0),
            per_part.iter().copied().max().unwrap_or(0),
        ),
        parts_ge_gate: per_part.iter().filter(|&&n| n >= GATE_LEGS).count(),
    }
}

/// The count per month, margin and depth, for the unique legs and for the rows of the parts.
pub fn count(rows: &[FireRow], depths: &[f64]) -> Vec<Count> {
    let months: BTreeSet<&str> = rows.iter().map(FireRow::month).collect();
    let ms: BTreeSet<i64> = rows.iter().map(|r| r.m).collect();
    let mut out = Vec::new();
    for &mo in &months {
        for &m in &ms {
            let sel: Vec<&FireRow> = rows
                .iter()
                .filter(|r| r.month() == mo && r.m == m)
                .collect();
            if sel.is_empty() {
                continue;
            }
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            let uniq: Vec<&FireRow> = sel
                .iter()
                .copied()
                .filter(|r| seen.insert(r.key.as_str()))
                .collect();
            for (di, &d) in depths.iter().enumerate() {
                out.push(cell("unique", mo, m, d, di, &uniq));
                out.push(cell("rows", mo, m, d, di, &sel));
            }
        }
    }
    out
}

/// How many choices have at least `GATE_LEGS` legs that fire AFTER the close in EVERY month (rows of the parts), per margin and depth.
#[derive(Clone, Debug, PartialEq)]
pub struct Readable {
    pub m: i64,
    pub depth: f64,
    pub choices: usize,
    pub both_months: usize,
}

pub fn readable(rows: &[FireRow], depths: &[f64]) -> Vec<Readable> {
    let months: BTreeSet<&str> = rows.iter().map(FireRow::month).collect();
    let ms: BTreeSet<i64> = rows.iter().map(|r| r.m).collect();
    let choices: BTreeSet<&str> = rows.iter().map(FireRow::choice).collect();
    let mut n: BTreeMap<(i64, usize, &str, &str), usize> = BTreeMap::new();
    for r in rows {
        for (di, f) in r.sc.fires.iter().enumerate() {
            if f.is_some_and(|f| f.idx >= 1) {
                *n.entry((r.m, di, r.month(), r.choice())).or_default() += 1;
            }
        }
    }
    let mut out = Vec::new();
    for &m in &ms {
        for (di, &d) in depths.iter().enumerate() {
            let both = choices
                .iter()
                .filter(|c| {
                    months
                        .iter()
                        .all(|mo| n.get(&(m, di, *mo, **c)).copied().unwrap_or(0) >= GATE_LEGS)
                })
                .count();
            out.push(Readable {
                m,
                depth: d,
                choices: choices.len(),
                both_months: both,
            });
        }
    }
    out
}

const COUNT_HEAD: &str = "universe\tmonth\tm\tdepth_pct\tn\tat_close\tafter_close\tafter_back\tafter_not_back\tafter_shorts\tafter_longs\tn_parts\tpart_after_min\tpart_after_max\tparts_ge_gate\n";

/// The tab-separated count.
pub fn count_tsv(cells: &[Count]) -> String {
    let mut s = String::from(COUNT_HEAD);
    for c in cells {
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.universe,
            c.month,
            c.m,
            c.depth,
            c.n,
            c.at_close,
            c.after,
            c.after_back,
            c.after_not_back,
            c.after_shorts,
            c.after_longs,
            c.n_parts,
            c.part_after.0,
            c.part_after.1,
            c.parts_ge_gate
        );
    }
    s
}

/// The markdown note: margin 0 unique and rows, the readable choices of all margins.
pub fn count_md(cells: &[Count], read: &[Readable]) -> String {
    let mut s = String::from(
        "# TK-1125 exit depth stop: fires of a depth stop on T1's carried legs, at the base close and after it (`alpha-wick exittape --depths`, descriptive, not registered, no money)\n\n\
Depth = the adverse move from the average entry, % of the average entry price. «At the close» = the first carried print (the base close) is already that deep; «after the close» = a later print reaches it before the leg's floor fill (the only fires a stop can act on); «back» = the leg later fills at the floor, «not back» = open at the month end. Readable = at least 7 legs that fire after the close in the part-month.\n\n",
    );
    for (u, m, title) in [
        ("unique", 0, "Unique carried legs, margin 0"),
        (
            "rows",
            0,
            "Rows of the 8 parts (choices) of each month, margin 0",
        ),
    ] {
        let rows: Vec<&Count> = cells
            .iter()
            .filter(|c| c.universe == u && c.m == m)
            .collect();
        if rows.is_empty() {
            continue;
        }
        let _ = writeln!(s, "## {title}\n");
        s.push_str("| month | depth % | legs | at the close | after the close | after: back / not back | after: shorts / longs | per part: after the close | parts readable |\n|---|---|---|---|---|---|---|---|---|\n");
        for c in rows {
            let (per, ok) = if c.n_parts > 0 {
                (
                    format!("{} – {}", c.part_after.0, c.part_after.1),
                    format!("{} of {}", c.parts_ge_gate, c.n_parts),
                )
            } else {
                ("n/a".to_string(), "n/a".to_string())
            };
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} / {} | {} / {} | {per} | {ok} |",
                c.month,
                c.depth,
                c.n,
                c.at_close,
                c.after,
                c.after_back,
                c.after_not_back,
                c.after_shorts,
                c.after_longs
            );
        }
        s.push('\n');
    }
    if !read.is_empty() {
        s.push_str("## Choices with at least 7 legs that fire after the close in BOTH months\n\n| margin | depth % | choices | readable in both months |\n|---|---|---|---|\n");
        for r in read {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} |",
                r.m, r.depth, r.choices, r.both_months
            );
        }
        s.push('\n');
    }
    s
}

pub const LEGS_HEAD: &str =
    "part\tm\tsym\tside\tlots\tt_close\tprints\tadv_close_pct\tworst_adv_pct\tfill_t\tback\n";
pub const FIRES_HEAD: &str =
    "part\tm\tsym\tside\tlots\tt_close\tdepth_pct\tfire_idx\tfire_t\tfire_p\tdt_s\tat_close\tback\n";
