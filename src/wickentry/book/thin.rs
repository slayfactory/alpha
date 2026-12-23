//! The thin book (TK-1125, PS-1510 A): does a lot pay more when the book held few $ for its day's volume before the blow? `book recheck
//! --thin-moments` lists the moments, `book quotes` answers them, `book recheck --thin-books` reads S and writes `thin.tsv`.
//!
//! S = log10 of the $ within 2 % of the best on the side the blow eats (asks on a rise, bids on a fall), in the last book at least 1 s
//! before the print of the blow, less log10 of the $ of the day before. A book older than the walk's limit is unknown.
//!
//! Owner: «пока продолжай покать перекапывать» · «возможно, это работает алгос и нужно что то поискать в стакане».

use anyhow::{ensure, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use super::{
    drawdown_of, float, fresh_3_4, grant, mean, msd, msd_diff, num, slope, step_before, tsv, Days,
    Lot, Obs, Read, Table, AHEAD, BASE, FINE, FRESH,
};
use crate::wickentry::retune::natr::Rng;

/// The book asked this long before the print of the blow: the test's and the attack's, ms.
const LAGS: [i64; 2] = [1_000, 5_000];
/// Over this share of lots without a book the test is not read.
const MAX_UNKNOWN: f64 = 0.15;
const SHUFFLES: usize = 4_000;
/// The $ within 2 % from which a book is called deep (the critic's label: chosen on the seen days).
const DEEP: f64 = 1e5;
/// The borders of the $ in the book for the rows by size.
const BY_USD: [(&str, f64, f64); 6] = [
    ("under 3 k$", 0.0, 3e3),
    ("3 - 10 k$", 3e3, 1e4),
    ("10 - 30 k$", 1e4, 3e4),
    ("30 - 100 k$", 3e4, 1e5),
    ("100 - 300 k$", 1e5, 3e5),
    ("300 k$ and more", 3e5, f64::INFINITY),
];

/// (bids, asks, the whole side ends within 2 %: bids, asks) of a known book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Depth {
    pub bids: f64,
    pub asks: f64,
    pub short: (bool, bool),
}

/// (coin, moment) -> the $ within 2 % of the best; absent = unknown.
pub type Books = HashMap<(String, i64), Depth>;

/// The moment whose book is read: `lag` before the print of the blow (not before the bounce).
pub fn moment(l: &Lot, lag: i64) -> i64 {
    l.t_blow - lag
}

/// S of one book; `None` = nothing stands on the side or no volume.
pub fn s_of(sd: i8, d: Depth, vol: f64) -> Option<f64> {
    let eaten = if sd < 0 { d.asks } else { d.bids };
    (eaten > 0.0 && vol > 0.0).then(|| eaten.log10() - vol.log10())
}

/// The answers of `book quotes`.
pub fn read_books(path: &Path) -> Result<Books> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["T", "age", "b2", "a2", "b10", "a10", "coin"])?;
    let mut out = Books::new();
    let limit = crate::wickwalk::num::f64_from_i64(crate::wickentry::book::walk::MAX_AGE_MS);
    for line in lines {
        let line = line?;
        let [t, age, b2, a2, b10, a10, coin] = tsv::fields(&line, &at)?;
        let (age, bids, asks): (f64, f64, f64) =
            (tsv::parse(age)?, tsv::parse(b2)?, tsv::parse(a2)?);
        let (far_b, far_a): (f64, f64) = (tsv::parse(b10)?, tsv::parse(a10)?);
        if age.is_finite() && age <= limit {
            let short = (far_b <= bids, far_a <= asks);
            out.insert(
                (coin.to_string(), tsv::parse(t)?),
                Depth { bids, asks, short },
            );
        }
    }
    Ok(out)
}

fn sets<'a>(read: &Read<'a>) -> [(&'static str, Vec<&'a Lot>); 3] {
    [
        (FRESH, fresh_3_4(read, true)),
        (AHEAD, fresh_3_4(read, false)),
        ("base", read.lots(BASE).to_vec()),
    ]
}

/// The list of `book quotes`: every (coin, moment) once.
pub fn write_moments(read: &Read<'_>, path: &Path) -> Result<()> {
    let mut all: BTreeSet<(&str, i64)> = BTreeSet::new();
    for (_, lots) in sets(read) {
        for l in lots {
            for lag in LAGS {
                all.insert((&l.coin, moment(l, lag)));
            }
        }
    }
    let rows: Vec<String> = all.iter().map(|(c, t)| format!("{c}\t{t}")).collect();
    std::fs::write(path, format!("coin\tms\n{}\n", rows.join("\n")))?;
    println!("book recheck: {} moments to ask", rows.len());
    Ok(())
}

/// One lot with its book and what stands beside S, each as log10.
#[derive(Clone)]
struct Row<'a> {
    lot: &'a Lot,
    s: f64,
    depth: f64,
    vol: f64,
    step: f64,
    price: f64,
    age: f64,
}

/// Slope of the first of `x` (the constant is added) over the rows kept: (point, lo, hi, 2.8 SE, rows a grid).
fn fit(
    read: &Read<'_>,
    rows: &[Row<'_>],
    keep: impl Fn(&Row<'_>) -> bool,
    x: impl Fn(&Row<'_>) -> Vec<f64>,
) -> (f64, f64, f64, f64, f64) {
    fit_y(read, rows, keep, x, |r| r.lot.r())
}

fn fit_y(
    read: &Read<'_>,
    rows: &[Row<'_>],
    keep: impl Fn(&Row<'_>) -> bool,
    x: impl Fn(&Row<'_>) -> Vec<f64>,
    y: impl Fn(&Row<'_>) -> f64,
) -> (f64, f64, f64, f64, f64) {
    let obs: Vec<Obs> = rows
        .iter()
        .filter(|r| keep(r))
        .map(|r| {
            let mut v = vec![1.0];
            v.extend(x(r));
            (r.lot.block(), v, y(r))
        })
        .collect();
    if obs.is_empty() {
        return (f64::NAN, f64::NAN, f64::NAN, f64::NAN, 0.0);
    }
    let (point, lo, hi, se28, _) = slope(&obs, read.draws, read.seed);
    (point, lo, hi, se28, float(obs.len()) / super::GRIDS)
}

/// The values of `s` moved among the units (one blow) of the same day.
pub fn shuffled(day_of_unit: &[i64], s: &[f64], rng: &mut Rng) -> Vec<f64> {
    let mut by: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, d) in day_of_unit.iter().enumerate() {
        by.entry(*d).or_default().push(i);
    }
    let mut out = s.to_vec();
    for units in by.values() {
        let mut from = units.clone();
        for i in (1..from.len()).rev() {
            from.swap(i, rng.below(i + 1));
        }
        for (&to, &f) in units.iter().zip(&from) {
            if let (Some(x), Some(v)) = (out.get_mut(to), s.get(f)) {
                *x = *v;
            }
        }
    }
    out
}

/// (mean, 2.5 %, 97.5 %, share at or below the real slope) of the slope on S shuffled within the day.
fn shuffle(read: &Read<'_>, rows: &[Row<'_>], real: f64) -> (f64, f64, f64, f64) {
    let mut unit: BTreeMap<(&str, i64), usize> = BTreeMap::new();
    let mut day = Vec::new();
    let mut s = Vec::new();
    let of: Vec<usize> = rows
        .iter()
        .map(|r| {
            *unit.entry((&r.lot.coin, r.lot.t_blow)).or_insert_with(|| {
                day.push(r.lot.t_blow.div_euclid(super::DAY_MS));
                s.push(r.s);
                s.len() - 1
            })
        })
        .collect();
    let mut rng = Rng(read.seed);
    let mut obs: Vec<Obs> = rows
        .iter()
        .map(|r| (r.lot.block(), vec![1.0, r.s, r.vol], r.lot.r()))
        .collect();
    let weight = [1.0; super::BLOCKS];
    let mut got: Vec<f64> = (0..SHUFFLES)
        .filter_map(|_| {
            let new = shuffled(&day, &s, &mut rng);
            for (o, &u) in obs.iter_mut().zip(&of) {
                if let (Some(x), Some(v)) = (o.1.get_mut(1), new.get(u)) {
                    *x = *v;
                }
            }
            super::ols(&obs, &weight).and_then(|b| b.get(1).copied())
        })
        .collect();
    got.sort_by(f64::total_cmp);
    let low = got.partition_point(|&v| v <= real);
    (
        mean(&got),
        super::quantile(&got, 25),
        super::quantile(&got, 975),
        float(low) / float(got.len()),
    )
}

fn put(t: &mut Table, part: &str, f: (f64, f64, f64, f64, f64), note: &str) {
    t.push(&[
        part.into(),
        num(f.4),
        num(f.0),
        num(f.1),
        num(f.2),
        num(f.3),
        note.into(),
    ]);
}

/// The rows of a set's lots whose book at `lag` is known, and (share without a book, share of books that end within 2 %).
fn rows_of<'a>(
    lots: &[&'a Lot],
    books: &Books,
    days: &Days,
    ages: &HashMap<String, i64>,
    lag: i64,
) -> (Vec<Row<'a>>, f64, f64) {
    let (mut out, mut unknown, mut short) = (Vec::new(), 0usize, 0usize);
    for &l in lots {
        let Some(&d) = books.get(&(l.coin.clone(), moment(l, lag))) else {
            unknown += 1;
            continue;
        };
        short += usize::from(if l.sd < 0 { d.short.1 } else { d.short.0 });
        let (Some(vol), Some(step), Some(&on)) = (l.vol, step_before(l, days), ages.get(&l.coin))
        else {
            unknown += 1;
            continue;
        };
        let Some(s) = s_of(l.sd, d, vol) else {
            unknown += 1;
            continue;
        };
        let old = i32::try_from((l.t_blow - on) / super::DAY_MS).unwrap_or(0);
        out.push(Row {
            lot: l,
            s,
            depth: s + vol.log10(),
            vol: vol.log10(),
            step: step.log10(),
            price: l.p_in.log10(),
            age: f64::from(old.max(1)).log10(),
        });
    }
    let n = float(lots.len());
    (out, float(unknown) / n, float(short) / n)
}

/// `thin.tsv`: the share of unknown books, MAIN with its 2.8 SE, the point on the base, then the labels and the attacks.
pub fn table(
    read: &Read<'_>,
    books: &Books,
    days: &Days,
    ages: &HashMap<String, i64>,
    out: &Path,
) -> Result<()> {
    let mut t = Table::new("thin.tsv", "part lots value lo hi se28 note");
    let mut main = Vec::new();
    for (who, lots) in sets(read) {
        ensure!(!lots.is_empty(), "no lots of {who}");
        let (rows, unknown, short) = rows_of(&lots, books, days, ages, LAGS[0]);
        let every = float(lots.len()) / super::GRIDS;
        let flat = |v: f64| (v, f64::NAN, f64::NAN, f64::NAN, every);
        put(
            &mut t,
            &format!("{who}: share without a book"),
            flat(unknown),
            "-",
        );
        put(
            &mut t,
            &format!("{who}: share of books that end within 2 %"),
            flat(short),
            "-",
        );
        let all = |_: &Row<'_>| true;
        let s = |r: &Row<'_>| vec![r.s, r.vol];
        let m = fit(read, &rows, all, s);
        let ss: Vec<f64> = rows.iter().map(|r| r.s).collect();
        let at = mean(&ss);
        let sd = (ss.iter().map(|v| (v - at) * (v - at)).sum::<f64>() / float(ss.len())).sqrt();
        let vs: Vec<f64> = rows.iter().map(|r| r.vol).collect();
        let ds: Vec<f64> = rows.iter().map(|r| r.depth).collect();
        let (with_vol, with_depth) = (correlation(&ss, &vs), correlation(&ss, &ds));
        let same = sd * (1.0 - with_vol * with_vol).sqrt();
        put(
            &mut t,
            &format!("{who}: MAIN slope of R on S beside the volume"),
            m,
            &format!(
                "SD of S {sd:.4}, at the same volume {same:.4}: {:.4} R, 2.8 SE {:.4}; correlation of S with the volume {with_vol:.4}, with the $ {with_depth:.4}",
                m.0 * same,
                m.3 * same
            ),
        );
        main.push((who, m, unknown));
        // labels
        for (name, f) in [
            (
                "beside the step of the day before",
                fit(read, &rows, all, |r| vec![r.s, r.vol, r.step]),
            ),
            (
                "beside the price",
                fit(read, &rows, all, |r| vec![r.s, r.vol, r.price]),
            ),
            (
                "beside the age",
                fit(read, &rows, all, |r| vec![r.s, r.vol, r.age]),
            ),
            ("long", fit(read, &rows, |r| r.lot.sd > 0, s)),
            ("short", fit(read, &rows, |r| r.lot.sd < 0, s)),
            (
                "the fine step only (day before)",
                fit(read, &rows, |r| r.step < FINE.log10(), s),
            ),
            (
                "S without the volume anywhere: the $ alone",
                fit(read, &rows, all, |r| vec![r.depth]),
            ),
            ("S alone", fit(read, &rows, all, |r| vec![r.s])),
            (
                "the volume beside the $ in the book",
                fit(read, &rows, all, |r| vec![r.vol, r.depth]),
            ),
            ("the volume alone", fit(read, &rows, all, |r| vec![r.vol])),
            (
                "MAIN at the model price",
                fit_y(read, &rows, all, s, |r| {
                    r.lot.model_bps * r.lot.size * 1e-4 / super::R_USD
                }),
            ),
        ] {
            put(&mut t, &format!("{who}: {name}"), f, "label");
        }
        let step = fit(read, &rows, all, |r| vec![r.step, r.vol]);
        let with = fit(read, &rows, all, |r| vec![r.step, r.vol, r.s]);
        put(
            &mut t,
            &format!("{who}: the step's slope (day before) beside the volume"),
            step,
            "label",
        );
        put(
            &mut t,
            &format!("{who}: the step's slope with S beside it"),
            with,
            &format!("share taken by the point {:.4}", 1.0 - with.0 / step.0),
        );
        // without the coin whose removal takes the slope furthest towards zero
        let coins: BTreeSet<&str> = rows.iter().map(|r| r.lot.coin.as_str()).collect();
        let weight = [1.0; super::BLOCKS];
        let without = coins
            .iter()
            .filter_map(|&c| {
                let obs: Vec<Obs> = rows
                    .iter()
                    .filter(|r| r.lot.coin != c)
                    .map(|r| (r.lot.block(), vec![1.0, r.s, r.vol], r.lot.r()))
                    .collect();
                let b = super::ols(&obs, &weight)?.get(1).copied()?;
                Some((c, b))
            })
            .max_by(|a, b| (a.1 * -m.0.signum()).total_cmp(&(b.1 * -m.0.signum())));
        if let Some((coin, _)) = without {
            let f = fit(read, &rows, |r| r.lot.coin != coin, s);
            put(
                &mut t,
                &format!("{who}: without the coin that adds most"),
                f,
                coin,
            );
        }
        for (name, lo, hi) in BY_USD {
            let v: Vec<&Lot> = rows
                .iter()
                .filter(|r| r.depth >= lo.log10() && r.depth < hi.log10())
                .map(|r| r.lot)
                .collect();
            let n = float(v.len()) / super::GRIDS;
            let (sum, a, b, se, _) = read.band(&super::blocks_of(v.iter().copied(), Lot::r));
            put(
                &mut t,
                &format!("{who}: mean R, $ in the book {name}"),
                (sum / n, a / n, b / n, se / n, n),
                "label",
            );
        }
        // attacks: an older book, S moved within the day
        let (older, unknown5, _) = rows_of(&lots, books, days, ages, LAGS[1]);
        put(
            &mut t,
            &format!("{who}: attack, the book 5 s before"),
            fit(read, &older, all, s),
            &format!("share without a book {unknown5:.4}"),
        );
        let z = shuffle(read, &rows, m.0);
        put(
            &mut t,
            &format!("{who}: attack, S shuffled within the day"),
            (z.0, z.1, z.2, f64::NAN, m.4),
            &format!("share of shuffles at or below the real slope {:.4}", z.3),
        );
    }
    let [(FRESH, fresh, unknown), _, ("base", base, _)] = main[..] else {
        anyhow::bail!("three sets expected");
    };
    let word = if unknown > MAX_UNKNOWN {
        "not read: too many books unknown".to_string()
    } else if fresh.2 < 0.0 && base.0 < 0.0 {
        "a thin book pays".to_string()
    } else if fresh.0 >= 0.0 && base.0 >= 0.0 {
        "refuted".to_string()
    } else {
        format!("not told apart (sees from {:.2} R a tenfold)", fresh.3)
    };
    println!("book recheck: thin book: {word}");
    put(&mut t, "word", fresh, &word);
    t.write(out)?;
    levels(read, books, days).write(out)
}

pub fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let (x, y) = (mean(a), mean(b));
    let ab: f64 = a.iter().zip(b).map(|(a, b)| (a - x) * (b - y)).sum();
    let aa: f64 = a.iter().map(|a| (a - x) * (a - x)).sum();
    let bb: f64 = b.iter().map(|b| (b - y) * (b - y)).sum();
    ab / (aa * bb).sqrt()
}

/// The level of a set on one 500 $ deposit: every lot, the fine step (day before), each with a deep book and under it.
fn levels(read: &Read<'_>, books: &Books, days: &Days) -> Table {
    let mut t = Table::new(
        "thin-books.tsv",
        "set kind lots mean_r mean_lo mean_hi usd dd_usd mean_over_sd less_fine less_lo less_hi",
    );
    let [(_, new), (_, old), (_, base)] = sets(read);
    let both: Vec<&Lot> = base.iter().chain(&new).copied().collect();
    let eaten = |l: &Lot| {
        books
            .get(&(l.coin.clone(), moment(l, LAGS[0])))
            .map(|d| if l.sd < 0 { d.asks } else { d.bids })
    };
    let fine = |l: &Lot| step_before(l, days).is_some_and(|x| x < FINE);
    let daily = |v: &[&Lot]| {
        let mut d = vec![0.0; super::DAYS];
        for l in v {
            if let Some(x) = d.get_mut(l.day()) {
                *x += l.usd() / super::GRIDS;
            }
        }
        d
    };
    for (set, lots) in [
        (FRESH, &new),
        (AHEAD, &old),
        ("base", &base),
        ("base and fresh_3_4", &both),
    ] {
        let fine_all: Vec<&Lot> = lots.iter().copied().filter(|l| fine(l)).collect();
        let reference = daily(&grant(&fine_all));
        let deep = |l: &Lot| eaten(l).is_some_and(|x| x >= DEEP);
        let under = |l: &Lot| eaten(l).is_some_and(|x| x < DEEP);
        for (kind, keep) in [
            ("every", &(|_: &Lot| true) as &dyn Fn(&Lot) -> bool),
            ("every, deep", &deep),
            ("every, under", &under),
            ("fine", &fine),
            ("fine, deep", &(|l: &Lot| fine(l) && deep(l))),
            ("fine, under", &(|l: &Lot| fine(l) && under(l))),
        ] {
            let v: Vec<&Lot> = lots.iter().copied().filter(|l| keep(l)).collect();
            let n = float(v.len()) / super::GRIDS;
            let (sum, lo, hi, _, _) = read.band(&super::blocks_of(v.iter().copied(), Lot::r));
            let held = grant(&v);
            let d = daily(&held);
            let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
            for l in &held {
                by.entry(l.phase).or_default().push((l.t_out, l.usd()));
            }
            let dd = mean(
                &by.values_mut()
                    .map(|x| drawdown_of(x).0)
                    .collect::<Vec<_>>(),
            );
            let less = msd_diff(&d, &reference, read.draws, read.seed);
            t.push(&[
                set.into(),
                kind.into(),
                num(n),
                num(sum / n),
                num(lo / n),
                num(hi / n),
                num(d.iter().sum()),
                num(dd),
                num(msd(&d)),
                num(less.0),
                num(less.1),
                num(less.2),
            ]);
        }
    }
    t
}

#[cfg(test)]
#[path = "thin_tests.rs"]
mod tests;
