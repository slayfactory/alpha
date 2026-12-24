//! The tables of the step: the price of our money (§ 1), whether the news is in by then (§ 2), the splits (§ 3) and the own attack.

use super::super::lots::FEE;
use super::super::report::rows::without_largest_key;
use super::super::stats::{self, Band, Val};
use super::{Args, Lot, Source, AT_LATE, AT_OUT, BY, FLIGHT, IN};
use alpha::wickentry::book::walk::{price, priced_beyond};
use alpha::wickentry::book::Book;
use anyhow::{Context, Result};
use std::fmt::Write as _;

pub type Keep = fn(&Lot) -> bool;
pub const GROUPS: [(&str, Keep); 3] = [
    ("fine step", |l| l.fine),
    ("the rest", |l| !l.fine),
    ("all", |_| true),
];
const SETS: [&str; 3] = ["stored", "drawn", "whole"];
const SIZES: [f64; 4] = [100.0, 250.0, 500.0, 1_000.0];
const RULE: f64 = 500.0;
const OLD: i64 = 250;
/// Under this many of the drawn coin-hours held by the vendor no word is said.
const HELD: usize = 100;

/// A lot by the book.
#[derive(Clone, Copy)]
pub struct Walked {
    /// before fees, %
    pub lot: f64,
    /// lot by the prints less lot by the book: the way in and the way out apart
    pub cost_in: f64,
    pub cost_out: f64,
    /// the stored depth does not hold the size
    pub beyond_in: bool,
    pub beyond_out: bool,
    pub coins: f64,
    pub entry: f64,
    pub exit: f64,
}

fn book_at(l: &Lot, at: usize) -> Option<&Book> {
    l.got.get(at)?.as_ref()?.book.as_ref()
}

fn top(b: &Book, sd: i8) -> f64 {
    if sd > 0 {
        b.bid
    } else {
        b.ask
    }
}

/// `usd` in at the moment of place `at` and out at + 10 000 ms, one order each way.
pub fn walk(l: &Lot, usd: f64, at: usize) -> Option<Walked> {
    let (b_in, b_out) = (book_at(l, at)?, book_at(l, AT_OUT)?);
    let dir = if l.buy() { 1.0 } else { -1.0 };
    let sd_in: i8 = if l.buy() { -1 } else { 1 };
    let sd_out = -sd_in;
    let coins = usd / top(b_in, sd_in);
    let entry = price(b_in, sd_in, coins);
    let held = usd / entry;
    let exit = price(b_out, sd_out, held);
    let (pi, po) = (
        l.r * (1.0 + l.print_in / 100.0),
        l.r * (1.0 + l.print_out / 100.0),
    );
    let w = Walked {
        lot: dir * (exit / entry - 1.0) * 100.0,
        cost_in: dir * (po / pi - po / entry) * 100.0,
        cost_out: dir * (po - exit) / entry * 100.0,
        beyond_in: priced_beyond(b_in, sd_in, coins, None),
        beyond_out: priced_beyond(b_out, sd_out, held, None),
        coins: held,
        entry,
        exit,
    };
    w.lot.is_finite().then_some(w)
}

/// The lots of a set with their weights.
fn set<'a>(lots: &'a [Lot], which: usize, weight: f64, keep: Keep) -> Vec<(&'a Lot, f64)> {
    lots.iter()
        .filter(|l| keep(l))
        .filter_map(|l| match (l.src, which) {
            (Source::Stored, 0 | 2) => Some((l, 1.0)),
            (Source::Drawn, 1) => Some((l, 1.0)),
            (Source::Drawn, 2) => Some((l, weight)),
            _ => None,
        })
        .collect()
}

fn mean_w(v: &[(f64, f64)]) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for &(x, w) in v {
        if x.is_finite() {
            s += x * w;
            n += w;
        }
    }
    s / n
}

/// The values at these shares of the weighted sample.
fn quantiles(mut v: Vec<(f64, f64)>, qs: &[f64]) -> String {
    v.retain(|x| x.0.is_finite());
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let all: f64 = v.iter().map(|x| x.1).sum();
    qs.iter()
        .map(|q| {
            let mut sum = 0.0;
            let x = v
                .iter()
                .find(|x| {
                    sum += x.1;
                    sum >= q * all - 1e-9
                })
                .map_or(f64::NAN, |x| x.0);
            format!("{x:+.3}")
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn band(v: &[(&Lot, f64, f64)]) -> Band {
    let list: Vec<(Val, f64)> = v.iter().map(|(l, w, x)| (l.val(*x), *w)).collect();
    stats::band_w(&list)
}

fn share(v: &[(f64, f64)]) -> String {
    format!("{:.1} %", 100.0 * mean_w(v))
}

fn flag(x: bool) -> f64 {
    f64::from(u8::from(x))
}

/// The walked lots of a set at one size and way in.
fn walked<'a>(part: &[(&'a Lot, f64)], usd: f64, at: usize) -> Vec<(&'a Lot, f64, Walked)> {
    part.iter()
        .filter_map(|&(l, w)| walk(l, usd, at).map(|k| (l, w, k)))
        .collect()
}

fn after<'a>(v: &[(&'a Lot, f64, Walked)]) -> Vec<(&'a Lot, f64, f64)> {
    v.iter().map(|x| (x.0, x.1, x.2.lot - FEE)).collect()
}

fn col(v: &[(&Lot, f64, Walked)], f: impl Fn(&Walked) -> f64) -> Vec<(f64, f64)> {
    v.iter().map(|x| (f(&x.2), x.1)).collect()
}

/// The page's word of a mean; `held` = drawn coin-hours the vendor had a book for.
fn word(b: &Band, n: usize, held: usize) -> String {
    if held < HELD {
        format!("not decidable: the vendor held {held} of the drawn coin-hours, under {HELD}")
    } else if b.lo > 0.0 {
        "above 0 with its band: the traded form is written".to_string()
    } else if b.mean < 0.0 {
        "mean under 0: no trade on it".to_string()
    } else {
        let need = crate::markevent::n(n) * (b.seen() / b.mean).powi(2);
        format!(
            "not decidable, sees {:.3} %, about {:.0} lots would decide",
            b.seen(),
            need
        )
    }
}

fn line(out: &mut String, lots: &[Lot], weight: f64, held: usize) {
    let _ = writeln!(out, "\n## § 1. 500 $, in at + 250 ms, out at + 10 s, by the book (after 0.07 %; cost = prints less book, % of size)");
    for (g, keep) in GROUPS {
        for (which, name) in SETS.iter().enumerate() {
            let part = set(lots, which, weight, keep);
            let v = walked(&part, RULE, 0);
            let x = after(&v);
            let b = band(&x);
            let prints: Vec<_> = v.iter().map(|x| (x.0, x.1, x.0.print_lot - FEE)).collect();
            let cost: Vec<_> = v
                .iter()
                .map(|x| (x.0, x.1, x.2.cost_in + x.2.cost_out))
                .collect();
            let _ = writeln!(
                out,
                "\n{g}, {name}: lots {}, with a book {} | by book {} | by prints, same lots {}",
                part.len(),
                v.len(),
                b.text(),
                band(&prints).text()
            );
            let _ = writeln!(
                out,
                "  cost {} (in {:+.3}, out {:+.3}); cost 10/50/90/99: {}",
                band(&cost).text(),
                mean_w(&col(&v, |k| k.cost_in)),
                mean_w(&col(&v, |k| k.cost_out)),
                quantiles(
                    cost.iter().map(|x| (x.2, x.1)).collect(),
                    &[0.1, 0.5, 0.9, 0.99]
                )
            );
            let _ = writeln!(
                out,
                "  lot by book 10/50/90/99: {} | depth does not hold the size: in {}, out {}",
                quantiles(
                    x.iter().map(|x| (x.2, x.1)).collect(),
                    &[0.1, 0.5, 0.9, 0.99]
                ),
                share(&col(&v, |k| flag(k.beyond_in))),
                share(&col(&v, |k| flag(k.beyond_out)))
            );
            // one table carries the word: the whole, the fine step and the rest apart (the amendment before the read)
            if *name == "whole" && g != "all" {
                let _ = writeln!(out, "  WORD: {}", word(&b, v.len(), held));
            }
        }
    }
}

fn sizes_and_curve(out: &mut String, lots: &[Lot], weight: f64) {
    let _ = writeln!(out, "\n## § 1. Sizes (in at + 250 ms; cost against the 500 $ prints)\nset | group | size | n | by book after fee | cost mean | cost 10/50/90/99 | not held in / out");
    for (which, name) in SETS.iter().enumerate() {
        for (g, keep) in GROUPS {
            let part = set(lots, which, weight, keep);
            for usd in SIZES {
                let v = walked(&part, usd, 0);
                let cost: Vec<(f64, f64)> = col(&v, |k| k.cost_in + k.cost_out);
                let _ = writeln!(
                    out,
                    "{name} | {g} | {usd:.0} | {} | {} | {:+.3} | {} | {} / {}",
                    v.len(),
                    band(&after(&v)).text(),
                    mean_w(&cost),
                    quantiles(cost.clone(), &[0.1, 0.5, 0.9, 0.99]),
                    share(&col(&v, |k| flag(k.beyond_in))),
                    share(&col(&v, |k| flag(k.beyond_out)))
                );
            }
        }
    }
    let _ = writeln!(out, "\n## § 1. The curve of the way in (500 $, out at + 10 s, after fee; nothing is chosen from it)\nset | group | {}", IN.map(|h| format!("+{h}")).join(" | "));
    for (which, name) in SETS.iter().enumerate() {
        for (g, keep) in GROUPS {
            let part = set(lots, which, weight, keep);
            let cells: Vec<String> = (0..IN.len())
                .map(|at| {
                    let v = walked(&part, RULE, at);
                    format!("{} n {}", band(&after(&v)).text(), v.len())
                })
                .collect();
            let _ = writeln!(out, "{name} | {g} | {}", cells.join(" | "));
        }
    }
}

fn age_of(l: &Lot, at: usize) -> f64 {
    book_at(l, at).map_or(f64::NAN, |b| crate::markevent::f(b.age))
}

fn ages(out: &mut String, lots: &[Lot], weight: f64) {
    let _ = writeln!(out, "\n## § 1 and own attack. The book used (500 $)");
    for (which, name) in SETS.iter().enumerate() {
        for (g, keep) in GROUPS {
            let part = set(lots, which, weight, keep);
            let v = walked(&part, RULE, 0);
            let age = |at: usize| {
                quantiles(
                    v.iter().map(|x| (age_of(x.0, at), x.1)).collect(),
                    &[0.5, 0.9, 0.99],
                )
            };
            let cell = |old: bool| {
                let c: Vec<_> = after(&v)
                    .into_iter()
                    .filter(|x| (age_of(x.0, 0) > crate::markevent::f(OLD)) == old)
                    .collect();
                format!("n {} {}", c.len(), band(&c).text())
            };
            let count = |f: &dyn Fn(&Lot) -> bool| v.iter().filter(|x| f(x.0)).count();
            let crossed = |at: usize| count(&|l| book_at(l, at).is_some_and(|b| b.bid >= b.ask));
            let stale = |at: usize| count(&|l| age_of(l, at) > 1_000.0);
            let _ = writeln!(
                out,
                "{name} | {g}: age ms 50/90/99 in {}, out {} | book of before the stamp (older than 250 ms at the way in) {} | not older {} | crossed in {} out {} | older than 1 s in {} out {} | no book at the way in {}, at the way out {}",
                age(0),
                age(AT_OUT),
                cell(true),
                cell(false),
                crossed(0),
                crossed(AT_OUT),
                stale(0),
                stale(AT_OUT),
                part.iter().filter(|x| book_at(x.0, 0).is_none()).count(),
                part.iter().filter(|x| book_at(x.0, AT_OUT).is_none()).count()
            );
        }
    }
}

fn in_time(l: &Lot) -> f64 {
    if l.arr.known() {
        flag(l.arr.need() <= BY)
    } else {
        f64::NAN
    }
}

fn splits(out: &mut String, lots: &[Lot], weight: f64) {
    let _ = writeln!(out, "\n## § 3. Splits (500 $, + 250 ms)\nset | group | cut | lots with a book | by book after fee | cost mean | news in by + 246 ms");
    let cuts: [(&str, Keep); 6] = [
        ("all", |_| true),
        ("buy", |l| l.buy()),
        ("sell", |l| !l.buy()),
        ("a live lot open at our way in", |l| l.open),
        ("none open at our way in", |l| !l.open),
        ("a live lot comes later (hindsight)", |l| l.later),
    ];
    for (which, name) in SETS.iter().enumerate() {
        for (g, keep) in GROUPS {
            let part = set(lots, which, weight, keep);
            let v = walked(&part, RULE, 0);
            let row =
                |out: &mut String, cut: &str, v: &[(&Lot, f64, Walked)], part: &[(&Lot, f64)]| {
                    let _ = writeln!(
                        out,
                        "{name} | {g} | {cut} | {} | {} | {:+.3} | {}",
                        v.len(),
                        band(&after(v)).text(),
                        mean_w(&col(v, |k| k.cost_in + k.cost_out)),
                        share(&part.iter().map(|x| (in_time(x.0), x.1)).collect::<Vec<_>>())
                    );
                };
            for (cut, f) in cuts {
                let v: Vec<_> = v.iter().copied().filter(|x| f(x.0)).collect();
                let part: Vec<_> = part.iter().copied().filter(|x| f(x.0)).collect();
                row(out, cut, &v, &part);
            }
            let sums: Vec<(i64, i64, f64)> = v
                .iter()
                .map(|x| (x.0.id, x.0.day(), x.1 * (x.2.lot - FEE)))
                .collect();
            let coin = without_largest_key(sums.iter().map(|x| (x.0, x.2)));
            let day = without_largest_key(sums.iter().map(|x| (x.1, x.2)));
            let less_coin: Vec<_> = v.iter().copied().filter(|x| x.0.id != coin).collect();
            let less_day: Vec<_> = v.iter().copied().filter(|x| x.0.day() != day).collect();
            row(
                out,
                "without the largest coin",
                &less_coin,
                &part
                    .iter()
                    .copied()
                    .filter(|x| x.0.id != coin)
                    .collect::<Vec<_>>(),
            );
            row(
                out,
                "without the largest day",
                &less_day,
                &part
                    .iter()
                    .copied()
                    .filter(|x| x.0.day() != day)
                    .collect::<Vec<_>>(),
            );
        }
    }
}

fn arrivals(out: &mut String, lots: &[Lot], weight: f64) {
    let _ = writeln!(out, "\n## § 2. Is the news here by then (ms after the stamp; a model: the recorder's stamps less its own distance)");
    let q = [0.5, 0.9, 0.99];
    for (which, name) in SETS.iter().enumerate() {
        for (g, keep) in GROUPS {
            let part: Vec<_> = set(lots, which, weight, keep)
                .into_iter()
                .filter(|x| x.0.arr.known())
                .collect();
            let all = set(lots, which, weight, keep).len();
            let of =
                |f: &dyn Fn(&Lot) -> f64| part.iter().map(|x| (f(x.0), x.1)).collect::<Vec<_>>();
            let _ = writeln!(
                out,
                "\n{name} | {g}: lots {all}, with stamps {} | row raw {} | last print raw {} | distance {} | both in, less the distance {}",
                part.len(),
                quantiles(of(&|l| l.arr.row), &q),
                quantiles(of(&|l| l.arr.print), &q),
                quantiles(of(&|l| l.arr.dist), &q),
                quantiles(of(&|l| l.arr.need()), &q)
            );
            let _ = writeln!(
                out,
                "  in by + 246 ms: {} (the distance not taken off: {})",
                share(&of(&|l| flag(l.arr.need() <= BY))),
                share(&of(&|l| flag(l.arr.row.max(l.arr.print) <= BY)))
            );
            let late: Vec<_> = part
                .iter()
                .copied()
                .filter(|x| x.0.arr.need() > BY)
                .collect();
            let timely: Vec<_> = part
                .iter()
                .copied()
                .filter(|x| x.0.arr.need() <= BY)
                .collect();
            let from_late = walked(&late, RULE, AT_LATE);
            let at_250: Vec<_> = walked(&late, RULE, 0)
                .into_iter()
                .filter(|x| walk(x.0, RULE, AT_LATE).is_some())
                .collect();
            let _ = writeln!(
                out,
                "  late lots {}: the order at the exchange 50/90/99 {} | with a book then {} : from then {} | the same lots at + 250 {} | in-time lots at + 250: n {} {}",
                late.len(),
                quantiles(late.iter().map(|x| (x.0.arr.need().ceil() + crate::markevent::f(FLIGHT), x.1)).collect(), &q),
                from_late.len(),
                band(&after(&from_late)).text(),
                band(&after(&at_250)).text(),
                walked(&timely, RULE, 0).len(),
                band(&after(&walked(&timely, RULE, 0))).text()
            );
        }
    }
}

fn levels(b: &Book, sd: i8) -> String {
    let depth = if sd > 0 { &b.b } else { &b.a };
    depth
        .iter()
        .map(|x| format!("{x:.0}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Three lots with a book at 1/6, 1/2 and 5/6 of the result, for the check against the vendor's raw rows.
fn hand(out: &mut String, lots: &[Lot]) -> Result<()> {
    let mut v: Vec<(f64, &Lot)> = lots
        .iter()
        .filter_map(|l| walk(l, RULE, 0).map(|k| (k.lot, l)))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.s.cmp(&b.1.s)));
    let _ = writeln!(
        out,
        "\n## Own attack. Three lots to check against the raw rows"
    );
    for share in [1, 3, 5] {
        let (_, l) = v.get(v.len() * share / 6).context("no lot to check")?;
        let k = walk(l, RULE, 0).context("a lot without a walk")?;
        let sd_in: i8 = if l.buy() { -1 } else { 1 };
        let _ = writeln!(
            out,
            "hand\t{}\t{}\t{}\t{}\t{}\t{:.10}\t{:.10}\t{:.6}\t{:+.4}",
            l.coin,
            l.s,
            if l.buy() { "buy" } else { "sell" },
            l.r,
            format!("{:?}", l.src),
            k.entry,
            k.exit,
            k.coins,
            k.lot
        );
        for (at, sd) in [(0, sd_in), (AT_OUT, -sd_in)] {
            if let (Some(b), Some(t)) = (book_at(l, at), l.moment(at)) {
                let _ = writeln!(
                    out,
                    "  moment {t}: bid {} ask {} age {} ms; $ within the bands on our side: {}",
                    b.bid,
                    b.ask,
                    b.age,
                    levels(b, sd)
                );
            }
        }
    }
    Ok(())
}

fn dump(a: &Args, lots: &[Lot]) -> Result<()> {
    let mut out = String::from("coin\tstamp_ms\tbuy\tfine\tsource\tprint_lot\tbook_lot_500\tcost_in\tcost_out\tage_in\tage_out\trow_ms\tprint_ms\tdist_ms\tlate_lot_500\n");
    for l in lots {
        let k = walk(l, RULE, 0);
        let late = walk(l, RULE, AT_LATE).map_or(f64::NAN, |k| k.lot);
        let of = |f: fn(&Walked) -> f64| k.as_ref().map_or(f64::NAN, f);
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{:?}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.0}\t{:.0}\t{:.1}\t{:.1}\t{:.1}\t{:.4}",
            l.coin,
            l.s,
            u8::from(l.buy()),
            u8::from(l.fine),
            l.src,
            l.print_lot,
            of(|k| k.lot),
            of(|k| k.cost_in),
            of(|k| k.cost_out),
            age_of(l, 0),
            age_of(l, AT_OUT),
            l.arr.row,
            l.arr.print,
            l.arr.dist,
            late
        );
    }
    std::fs::write(a.fade.out.join("book.tsv"), out)?;
    Ok(())
}

pub fn all(a: &Args, lots: &[Lot], weight: f64, held: usize, notes: &str) -> Result<String> {
    let mut out = String::from(notes);
    let _ = writeln!(out, "weight of a drawn lot in the whole: {weight:.3}");
    line(&mut out, lots, weight, held);
    sizes_and_curve(&mut out, lots, weight);
    ages(&mut out, lots, weight);
    arrivals(&mut out, lots, weight);
    splits(&mut out, lots, weight);
    hand(&mut out, lots)?;
    dump(a, lots)?;
    Ok(out)
}
