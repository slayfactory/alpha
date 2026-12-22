//! The gates of § 3 and the counts of touches that `book touch` prints: no D, no fifth, no rule.

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use super::super::tsv;
use super::super::walk::{Lot, Walked};
use super::count::{first_against, BookState, Item, Row, Set, CLOCKS, MAIN_LEVEL};
use super::marks;
use super::world::{Asked, World};

/// Lots named in a gate's list at most.
const NAMED: usize = 12;

fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map_or_else(String::new, |d| d.format("%m-%d %H:%M:%S%.3f").to_string())
}

fn count_of(n: usize) -> f64 {
    crate::wickwalk::num::f64_from_usize(n)
}

/// Gate (a): the walk made here against the stored rows, lot by lot: the same status and the same $.
pub fn stored(set: &str, path: &Path, lots: &[Lot], walked: &[Walked]) -> Result<String> {
    let cells: BTreeSet<u32> = lots.iter().map(|l| l.cell).collect();
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "pos",
            "lot",
            "t_out_ms",
            "status",
            "real_net_usd",
        ],
    )?;
    let mut rows = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, lot, t_out, status, usd] = tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if cells.contains(&cell) {
            let key = (
                cell,
                phase.to_string(),
                job.to_string(),
                coin.to_string(),
                pos.to_string(),
                lot.to_string(),
                tsv::parse::<i64>(t_out)?,
            );
            let usd = (!usd.is_empty())
                .then(|| tsv::parse::<f64>(usd))
                .transpose()?;
            rows.insert(key, (status.to_string(), usd));
        }
    }
    let (mut equal, mut differ, mut absent) = (0, 0, 0);
    let mut named = String::new();
    for (l, w) in lots.iter().zip(walked) {
        let key = (
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.lot.clone(),
            l.t_out,
        );
        let mine = w.real.map(|r| r.2);
        let same = match rows.get(&key) {
            None => {
                absent += 1;
                false
            }
            Some((status, usd)) => {
                let same = status == w.status.name()
                    && match (usd, mine) {
                        (Some(a), Some(b)) => (a - b).abs() < 1e-6,
                        (None, None) => true,
                        _ => false,
                    };
                if same {
                    equal += 1;
                } else {
                    differ += 1;
                }
                same
            }
        };
        if !same && differ + absent <= NAMED {
            let _ = writeln!(
                named,
                "  cell {} grid {} {} fill {}: here {} {:?}, stored {:?}",
                l.cell,
                l.phase,
                l.coin,
                utc(l.t_in),
                w.status.name(),
                mine,
                rows.get(&key)
            );
        }
    }
    Ok(format!(
        "gate (a) {set}: lots {} | equal to the stored walk {equal} | differ {differ} | not in the stored table {absent}\n{named}",
        lots.len()
    ))
}

/// How a lot of set B and its twin of the stop cell join at the touch.
fn class_of(l: &Lot, stop: &Lot, touch: Option<(i64, Option<i64>)>, clock: i64) -> String {
    let stopped = stop.how == 4;
    // the lot of set B an opposite fill closed: at its own fill millisecond no print is left to look at
    let netted = match l.how {
        21 if l.t_out <= l.t_in + clock => ", set B's lot netted at its fill",
        21 => ", set B's lot netted",
        _ => "",
    };
    match touch {
        Some((_, next)) if stopped && next == Some(stop.t_out) => "both, the same print".into(),
        Some(_) if stopped => format!("both, another print{netted}"),
        Some(_) => format!("touch here, the stop cell left by how {}", stop.how),
        None if stopped => format!("the stop cell only{netted}"),
        None => "neither".into(),
    }
}

/// Gate (b): B's first touches of -1 % against the stop cell, on each clock, and Y∞ against the difference of the two cells.
pub fn against_the_stop_cell(items: &[Item], rows: &[Row], stops: &[(Lot, f64)]) -> String {
    let by: HashMap<_, &(Lot, f64)> = stops
        .iter()
        .map(|s| ((s.0.phase.as_str(), s.0.coin.as_str(), s.0.sd, s.0.t_in), s))
        .collect();
    let mine = || {
        rows.iter()
            .filter(|r| r.look == 0 && r.level.total_cmp(&MAIN_LEVEL).is_eq())
            .filter_map(|r| items.get(r.item).map(|i| (i, r)))
            .filter(|(i, _)| i.set == Set::B)
    };
    let mut out = String::new();
    for (c, clock) in CLOCKS.iter().enumerate() {
        let mut n: BTreeMap<String, usize> = BTreeMap::new();
        let mut named = String::new();
        let mut shown: HashMap<String, usize> = HashMap::new();
        for (item, r) in mine() {
            let l = &item.lot;
            let touch = r.clocks.get(c).copied().flatten();
            let Some(found) = by.get(&(l.phase.as_str(), l.coin.as_str(), l.sd, l.t_in)) else {
                *n.entry("not joined".into()).or_default() += 1;
                continue;
            };
            let stop = &found.0;
            let class = class_of(l, stop, touch, *clock);
            let seen = shown.entry(class.clone()).or_default();
            if class != "neither" && !class.starts_with("both, the same") && *seen < NAMED / 2 {
                *seen += 1;
                let _ = writeln!(
                    named,
                    "  {class}: grid {} {} sd {} fill {} touch {} stop cell out +{} ms",
                    l.phase,
                    l.coin,
                    l.sd,
                    utc(l.t_in),
                    touch.map_or_else(|| "-".into(), |t| format!("+{} ms", t.0 - l.t_in)),
                    stop.t_out - l.t_in
                );
            }
            *n.entry(class).or_default() += 1;
        }
        let _ = writeln!(out, "gate (b) clock {clock} ms: {n:?}");
        out.push_str(&named);
    }
    let (mut y, mut diff, mut touched, mut joined, mut netted, mut unknown) =
        (0.0, 0.0, 0, 0, 0, 0);
    // lots, Y∞ of the priced ones, the stored difference, lots with no sale price
    let mut parts: BTreeMap<String, (usize, f64, f64, usize)> = BTreeMap::new();
    for (item, r) in mine() {
        let l = &item.lot;
        let Some(s) = by.get(&(l.phase.as_str(), l.coin.as_str(), l.sd, l.t_in)) else {
            continue;
        };
        joined += 1;
        netted += usize::from(l.how == 21 || s.0.how == 21);
        let stored = item.held_usd - s.1 * l.notional() / s.0.notional();
        diff += stored;
        let touch = r.clocks.first().copied().flatten();
        let part = parts
            .entry(class_of(l, &s.0, touch, CLOCKS[0]))
            .or_default();
        part.0 += 1;
        part.2 += stored;
        match (r.seen, r.y_inf(item.held_usd)) {
            (Some(_), Some(v)) => part.1 += v,
            (Some(_), None) => part.3 += 1,
            _ => {}
        }
        match (r.seen, r.y_inf(item.held_usd)) {
            (Some(_), Some(v)) => {
                touched += 1;
                y += v;
            }
            (Some(_), None) => unknown += 1,
            _ => {}
        }
    }
    let _ = writeln!(
        out,
        "gate (b) sums, four grids: Y∞ of the {touched} touched lots {y:.2} $ | stored {joined} joined lots, held minus the stop cell at the same size {diff:.2} $ | netted lots among them {netted} | touches with no sale price {unknown}"
    );
    for (class, (n, y, stored, unpriced)) in parts {
        let _ = writeln!(
            out,
            "gate (b) by class, clock {} ms: {class}: lots {n} | Y∞ {y:.2} $ | stored difference {stored:.2} $ | no sale price {unpriced}",
            CLOCKS[0]
        );
    }
    out
}

/// The counts of touches, the unknown books (gate (c)) and the unknown marks.
pub fn counts(items: &[Item], rows: &[Row]) -> String {
    let mut out = String::from("counts: set level look side | touches a grid | per grid | out before the look | reach -3 % | no sale price | pre book unknown (miss, no book, frozen) | book row older than the fill | Y3 unknown\n");
    type Key = (Set, u64, i64, i8);
    let mut by: BTreeMap<Key, Vec<(&Item, &Row)>> = BTreeMap::new();
    let mut grids: BTreeSet<&str> = BTreeSet::new();
    for r in rows {
        let Some(item) = items.get(r.item) else {
            continue;
        };
        grids.insert(&item.lot.phase);
        by.entry((item.set, r.level.to_bits(), r.look, item.lot.sd))
            .or_default()
            .push((item, r));
    }
    let n_grids = count_of(grids.len().max(1));
    for ((set, level, look, sd), list) in &by {
        let touched: Vec<_> = list.iter().filter(|(_, r)| r.seen.is_some()).collect();
        let per: Vec<usize> = grids
            .iter()
            .map(|g| touched.iter().filter(|(i, _)| i.lot.phase == **g).count())
            .collect();
        let of = |f: &dyn Fn(&Item, &Row) -> bool| touched.iter().filter(|(i, r)| f(i, r)).count();
        let pre = |s: BookState| of(&|_, r| r.seen.is_some_and(|x| x.pre == s));
        let _ = writeln!(
            out,
            "  {} {}% +{look}ms {} | {:.1} | {per:?} | {} | {} | {} | {}, {}, {} | {} | {}",
            set.name(),
            f64::from_bits(*level),
            if *sd > 0 { "long" } else { "short" },
            count_of(touched.len()) / n_grids,
            list.iter().filter(|(_, r)| r.out).count(),
            of(&|_, r| r.seen.is_some_and(|x| x.stop.is_some())),
            of(&|_, r| r.seen.is_some_and(|x| x.sell.usd.is_none())),
            pre(BookState::Miss),
            pre(BookState::NoBook),
            pre(BookState::Frozen),
            of(&|_, r| r.seen.is_some_and(|x| x.book_old)),
            of(&|i, r| r.y3(i.held_usd).is_none()),
        );
    }
    out.push_str("unknown marks at the touch of -1 % (of the touches), set: mark count\n");
    for set in [Set::A, Set::B] {
        let seen: Vec<_> = rows
            .iter()
            .filter(|r| r.look == 0 && r.level.total_cmp(&MAIN_LEVEL).is_eq())
            .filter(|r| items.get(r.item).is_some_and(|i| i.set == set))
            .filter_map(|r| r.seen)
            .collect();
        let list: Vec<String> = marks::MARKS
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let unknown = seen
                    .iter()
                    .filter(|s| s.marks.get(i).copied().flatten().is_none())
                    .count();
                format!("{} {unknown}", m.id)
            })
            .collect();
        let _ = writeln!(
            out,
            "  {} (touches {}): {}",
            set.name(),
            seen.len(),
            list.join(", ")
        );
    }
    let lost = rows
        .iter()
        .filter(|r| r.no_tape && r.look == 0 && r.level.total_cmp(&MAIN_LEVEL).is_eq())
        .count();
    let old = rows.iter().filter(|r| r.no_tape).count();
    let _ = writeln!(out, "lots without their tape: {lost} (rows {old})");
    out
}

/// Gate (e): the first `n` touched lots of each set with the rows of the tape and of the book.
pub fn by_hand(items: &[Item], rows: &[Row], world: &dyn World, n: usize) -> Result<String> {
    let mut out = String::new();
    for set in [Set::A, Set::B] {
        let chosen = rows
            .iter()
            .filter(|r| r.look == 0 && r.level.total_cmp(&MAIN_LEVEL).is_eq())
            .filter(|r| r.seen.is_some_and(|s| s.sell.usd.is_some()))
            .filter_map(|r| items.get(r.item).map(|i| (i, r)))
            .filter(|(i, _)| i.set == set)
            .take(n);
        for (item, r) in chosen {
            let (l, Some(s)) = (&item.lot, r.seen) else {
                continue;
            };
            let _ = writeln!(
                out,
                "\n== set {} grid {} {} sd {} fill {} ({} ms) at {} | touch {} ({} ms) | stored exit {} how {} | held {:.4} $",
                set.name(),
                l.phase,
                l.coin,
                l.sd,
                utc(l.t_in),
                l.t_in,
                l.p_in,
                utc(s.ms),
                s.ms,
                utc(l.t_out),
                l.how,
                item.held_usd
            );
            let tape = world.tape(&l.coin).slice(l.t_in, s.ms + 250);
            let total = tape.t.len();
            let touch = first_against(&tape, s.ms, l.t_out, l.p_in, l.sd, MAIN_LEVEL);
            // the first prints, those around the touch print and the last ones
            let shown = |k: usize| {
                k < 12 || k + 8 >= total || touch.is_some_and(|i| k + 8 >= i && k <= i + 8)
            };
            let mut skipped = 0;
            out.push_str("ms after the fill | price | % against the entry | $ | aggressor\n");
            for (k, ((&t, &p), (&usd, &bm))) in tape
                .t
                .iter()
                .zip(&tape.p)
                .zip(tape.usd.iter().zip(&tape.bm))
                .enumerate()
            {
                if !shown(k) {
                    skipped += 1;
                    continue;
                }
                if skipped > 0 {
                    let _ = writeln!(out, "... {skipped} prints");
                    skipped = 0;
                }
                let _ = writeln!(
                    out,
                    "{} | {p} | {:.3} | {usd:.0} | {}{}",
                    t - l.t_in,
                    -f64::from(l.sd) * (p - l.p_in) / l.p_in * 100.0,
                    if bm { "sell" } else { "buy" },
                    if touch == Some(k) { " | the touch" } else { "" }
                );
            }
            let moments = [
                ("before the touch", s.now - 1),
                ("the sale", s.now + super::count::WAIT_MS),
            ];
            for (name, q) in moments {
                let got = world.books(&l.coin, q.div_euclid(super::super::HOUR_MS), &[q])?;
                match got.first() {
                    Some(Asked::Book(b)) => {
                        let _ = writeln!(
                            out,
                            "book {name} (+{} ms): bid {} ask {} age {} ms\n  bids within %: {}\n  asks within %: {}",
                            q - l.t_in,
                            b.bid,
                            b.ask,
                            b.age,
                            bands(&b.b),
                            bands(&b.a)
                        );
                    }
                    other => {
                        let _ = writeln!(out, "book {name}: {other:?}");
                    }
                }
            }
            let _ = writeln!(
                out,
                "sale at {:?} = {:.4} $ | marks: {}",
                s.sell.px,
                s.sell.usd.unwrap_or(f64::NAN),
                marks::MARKS
                    .iter()
                    .zip(s.marks)
                    .map(|(m, v)| format!(
                        "{} {}",
                        m.id,
                        v.map_or_else(|| "-".into(), |v| format!("{v:.5}"))
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    Ok(out)
}

fn bands(depth: &[f64; 14]) -> String {
    super::super::BANDS_PCT
        .iter()
        .zip(depth)
        .map(|(pct, usd)| format!("{pct}: {usd:.0}"))
        .collect::<Vec<_>>()
        .join(", ")
}
