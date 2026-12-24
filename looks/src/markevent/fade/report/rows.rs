//! The two words with their bands, the three lots to check by hand and the table of the lots.

use super::super::lots::{day_of, price, val, Fill, FEE};
use super::super::rec::{way, Rec};
use super::super::stats::{self, Band, Val};
use super::super::{half, Args, Read};
use super::{band_of, table, Set, THE_RULE};
use crate::markevent::{date, DAY_MS};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

/// The key (a coin, a day) with the largest sum of the values.
pub(in crate::markevent::fade) fn without_largest_key(v: impl Iterator<Item = (i64, f64)>) -> i64 {
    let mut sum: BTreeMap<i64, f64> = BTreeMap::new();
    for (key, x) in v {
        if x.is_finite() {
            *sum.entry(key).or_default() += x;
        }
    }
    sum.into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(i64::MIN, |x| x.0)
}

/// The records with the largest sum of the values taken out: by coin or by day.
fn without_largest(recs: &[Rec], v: &[(usize, f64)], coin: bool) -> Vec<usize> {
    let key = |r: &Rec| {
        if coin {
            i64::from(r.coin)
        } else {
            day_of(r)
        }
    };
    let top = without_largest_key(v.iter().filter_map(|&(i, x)| Some((key(recs.get(i)?), x))));
    v.iter()
        .filter(|x| recs.get(x.0).is_some_and(|r| key(r) != top))
        .map(|x| x.0)
        .collect()
}

struct Word {
    bands: Vec<(String, Band)>,
    /// the largest p of the quantities that must all be above 0
    p: f64,
    /// every lower edge above 0
    above: bool,
    /// the upper edge of the whole set under 0
    under: bool,
    seen: f64,
}

/// `parts`: (name, values that must be above 0). The first part also gives the leave-outs and the «under 0».
fn word(recs: &[Rec], parts: &[(&str, Vec<(usize, f64)>)]) -> Word {
    let Some((_, first)) = parts.first() else {
        return Word {
            bands: Vec::new(),
            p: f64::NAN,
            above: false,
            under: false,
            seen: f64::NAN,
        };
    };
    let cuts = [
        ("all", None),
        (
            "without the largest coin",
            Some(without_largest(recs, first, true)),
        ),
        (
            "without the largest day",
            Some(without_largest(recs, first, false)),
        ),
    ];
    let mut w = Word {
        bands: Vec::new(),
        p: 0.0,
        above: true,
        under: false,
        seen: f64::NAN,
    };
    for (cut, keep) in &cuts {
        for (name, v) in parts {
            let part: Vec<(usize, f64)> = v
                .iter()
                .copied()
                .filter(|x| keep.as_ref().is_none_or(|k| k.binary_search(&x.0).is_ok()))
                .collect();
            let vals: Vec<Val> = part
                .iter()
                .filter_map(|&(i, x)| recs.get(i).map(|r| val(r, x)))
                .collect();
            let b = stats::band(&vals);
            let p = stats::p_value(&vals);
            w.above &= b.lo > 0.0;
            w.p = w.p.max(p);
            w.bands.push((
                format!(
                    "{name}, {cut} (p {p:.4}, n {})",
                    vals.iter().filter(|x| x.0.is_finite()).count()
                ),
                b,
            ));
        }
    }
    let whole = band_of(recs, first.iter().copied());
    w.under = whole.hi < 0.0;
    w.seen = whole.seen();
    w
}

pub fn words(out: &mut String, data: &Read, set1: &[Set; 2], set2: &[Set; 2]) {
    let recs = &data.recs;
    let _ = writeln!(out, "\n## The two rules");
    for (which, hname) in ["open", "closed"].iter().enumerate() {
        let (Some(a), Some(b)) = (set1.get(which), set2.get(which)) else {
            continue;
        };
        let one = a.values(recs, THE_RULE);
        let mut rows: Vec<usize> = a.rows.clone();
        rows.sort_unstable();
        let after: Vec<(usize, f64)> = sorted(one.iter().map(|x| (x.0, x.1 - FEE)));
        let less: Vec<(usize, f64)> = sorted(one.iter().map(|x| (x.0, x.1 - x.2)));
        let w1 = word(recs, &[("after 0.07", after), ("less the zero", less)]);
        let two = b.values(recs, Fill::First(250, super::HOLD2));
        let w2 = word(
            recs,
            &[(
                "less the quiet seconds, no fee",
                sorted(two.iter().map(|x| (x.0, x.1 - x.2))),
            )],
        );
        // Holm over the two: the smaller p at 0.025, the other at 0.05
        let (first_one, first_two) = (w1.p <= w2.p, w2.p < w1.p);
        let small = w1.p.min(w2.p) <= 0.025;
        let pass1 = if first_one {
            w1.p <= 0.025
        } else {
            small && w1.p <= 0.05
        };
        let pass2 = if first_two {
            w2.p <= 0.025
        } else {
            small && w2.p <= 0.05
        };
        let says = |w: &Word, pass: bool, yes: &str| {
            if w.under {
                "no".to_string()
            } else if w.above && pass {
                yes.to_string()
            } else {
                format!("not decidable, sees {:.3} %", w.seen)
            }
        };
        let _ = writeln!(out, "### {hname} half");
        let unpriced = |v: &[(usize, f64, f64)]| v.iter().filter(|x| !x.1.is_finite()).count();
        let _ = writeln!(
            out,
            "lots without a price (left out of the mean): rule 1 {} of {}, rule 2 {} of {}",
            unpriced(&one),
            one.len(),
            unpriced(&two),
            two.len()
        );
        for (name, w, pass, yes) in [
            ("rule 1", &w1, pass1, "pays"),
            ("rule 2", &w2, pass2, "given back"),
        ] {
            let _ = writeln!(
                out,
                "{name}: **{}** (p {:.4}, Holm {})",
                says(w, pass, yes),
                w.p,
                if pass { "passed" } else { "not passed" }
            );
            for (label, band) in &w.bands {
                let _ = writeln!(out, "- {label}: {}", band.text());
            }
        }
        for (name, set, fill, fee) in [
            ("rule 1", a, THE_RULE, FEE),
            ("rule 2", b, Fill::First(250, super::HOLD2), 0.0),
        ] {
            for (group, keep) in [
                ("all", (|_: &Rec| true) as fn(&Rec) -> bool),
                ("buy", |r: &Rec| way(r.moved) < 0.0),
                ("sell", |r: &Rec| way(r.moved) > 0.0),
                ("step under 0.01 %", table::fine),
                ("the rest", |r: &Rec| !table::fine(r)),
            ] {
                let v: Vec<(usize, f64, f64)> = set
                    .values(recs, fill)
                    .into_iter()
                    .filter(|x| recs.get(x.0).is_some_and(keep))
                    .collect();
                let after = band_of(recs, v.iter().map(|x| (x.0, x.1 - fee)));
                let less = band_of(recs, v.iter().map(|x| (x.0, x.1 - x.2)));
                let _ = writeln!(
                    out,
                    "  {name}, {group}: n {} | {}{} | less the zero {}",
                    v.len(),
                    if fee > 0.0 { "after fees " } else { "gross " },
                    after.text(),
                    less.text()
                );
            }
        }
    }
}

fn sorted(v: impl Iterator<Item = (usize, f64)>) -> Vec<(usize, f64)> {
    let mut v: Vec<(usize, f64)> = v.collect();
    v.sort_by_key(|x| x.0);
    v
}

/// Three lots of the closed half at 1/6, 1/2, 5/6 of the result, to be checked on the tape.
pub fn hand(out: &mut String, data: &Read, sets: &[Set; 2]) {
    let recs = &data.recs;
    let mut v: Vec<(usize, f64)> = sets[1]
        .values(recs, THE_RULE)
        .into_iter()
        .filter(|x| x.1.is_finite())
        .map(|x| (x.0, x.1 - FEE))
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    let _ = writeln!(
        out,
        "\n## Three lots of the closed half, at 1/6, 1/2, 5/6 of the result"
    );
    for at in [v.len() / 6, v.len() / 2, v.len() * 5 / 6] {
        let Some(&(i, x)) = v.get(at) else { continue };
        let Some(r) = recs.get(i) else { continue };
        let w = way(r.moved);
        let abs = |pc: f64| r.r * (1.0 + pc / 100.0);
        let _ = writeln!(
            out,
            "{} {} stamp {} row {:+.3} % | last before {} | 10 s move {:+.3} % | last at + 200 {} | we {} | in {} out {} | after 0.07 {x:+.3} %",
            data.name(r.coin),
            date(day_of(r)),
            r.s,
            r.moved,
            r.r,
            r.mv10,
            abs(r.push),
            if w < 0.0 { "buy" } else { "sell" },
            abs(price(r, THE_RULE, w, false)),
            abs(price(r, THE_RULE, w, true)),
        );
    }
}

/// The lots of both rules, both halves, for whoever reads them next.
pub fn dump(a: &Args, data: &Read, set1: &[Set; 2], set2: &[Set; 2]) -> Result<()> {
    let recs = &data.recs;
    let mut out = String::from("rule\thalf\tcoin\tstamp_ms\trow_pct\tway_of_lot\tin_pct\tout_pct\tlot_pct\tzero_pct\tfine_step\tpush_pct\tbuy\n");
    let mut names: HashMap<u32, &str> = HashMap::new();
    for (rule, sets, fill) in [
        (1, set1, THE_RULE),
        (2, set2, Fill::First(250, super::HOLD2)),
    ] {
        for set in sets {
            for (i, x, z) in set.values(recs, fill) {
                let Some(r) = recs.get(i) else { continue };
                let w = way(r.moved);
                let name = *names.entry(r.coin).or_insert_with(|| data.name(r.coin));
                let _ = writeln!(
                    out,
                    "{rule}\t{}\t{name}\t{}\t{:.4}\t{}\t{:.4}\t{:.4}\t{x:.4}\t{z:.4}\t{}\t{:.4}\t{}",
                    half(r.s.div_euclid(DAY_MS)),
                    r.s,
                    r.moved,
                    -w,
                    price(r, fill, w, false),
                    price(r, fill, w, true),
                    u8::from(table::fine(r)),
                    w * r.push,
                    u8::from(w < 0.0),
                );
            }
        }
    }
    let path = a.out.join("lots.tsv");
    std::fs::write(&path, out).with_context(|| path.display().to_string())
}
