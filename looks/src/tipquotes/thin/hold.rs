//! H-596: does a book thinner than the coin's usual say that the extreme does not hold when the price comes back to it. The object is
//! H-594's marked fills of the third-of-way moments; the outcomes are the first second after the FILL and the three classes of 60 s.
//! `hold-blind` reads no outcome; `hold-read` stores every moment's outcomes in `thin-outcomes.tsv`.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};

use super::super::data::DAY_MS;
use super::super::stats::{self, Cell, Draws};
use super::{
    borders, fine, marks_of, outcomes, read_day, read_rows, third_of, After, Borders, History, Row,
    EVENING, HOUR_MS, NAMED,
};

const DRAWS: usize = 2_000;
/// How much the coin-day clustering widens a standard error: H-594's band of 1.23 over the naive one, squared.
const DESIGN: f64 = 1.06;
/// The bins of the time since the coin's previous moment, ms.
const SINCE: [(&str, i64); 4] = [
    ("under 1 min", 60_000),
    ("1 - 10 min", 600_000),
    ("10 - 60 min", 3_600_000),
    ("over 60 min", i64::MAX),
];

/// The three marks of one row, `NaN` where the coin has no usual: the ratio, the plain $ of the span, the coin's usual.
struct Marks {
    named: [(&'static str, Vec<f64>, Borders); 3],
}

impl Marks {
    fn new(rows: &[Row]) -> Marks {
        let h = History::of_rows(rows, 0);
        let ratio = marks_of(rows, &h, NAMED);
        let plain: Vec<f64> = rows
            .iter()
            .zip(&ratio)
            .map(|(r, x)| if x.is_finite() { r.usd[0] } else { f64::NAN })
            .collect();
        let usual: Vec<f64> = plain.iter().zip(&ratio).map(|(p, x)| p / x).collect();
        let named = [("ratio", ratio), ("plain $", plain), ("usual $", usual)].map(|(n, x)| {
            let b = borders(rows, &x);
            (n, x, b)
        });
        Marks { named }
    }

    fn value(&self, m: usize, i: usize) -> Option<f64> {
        self.named
            .get(m)
            .and_then(|(_, x, _)| x.get(i))
            .copied()
            .filter(|v| v.is_finite())
    }

    /// In the lower third by the borders of 1 - 10 November.
    fn low(&self, m: usize, i: usize, r: &Row) -> Option<bool> {
        let v = self.value(m, i)?;
        let (_, _, b) = self.named.get(m)?;
        Some(v <= b.get(&(r.kind, fine(r.step)))?.0)
    }
}

/// Every row's previous moment of the same coin and kind: the time since it, ms, and whether it went the same way.
fn previous(rows: &[Row]) -> Vec<Option<(i64, bool)>> {
    let mut by: HashMap<(&str, u8), Vec<(i64, i64)>> = HashMap::new();
    for r in rows {
        by.entry((&r.coin, r.kind)).or_default().push((r.ts, r.d));
    }
    for v in by.values_mut() {
        v.sort_unstable();
    }
    rows.iter()
        .map(|r| {
            let v = by.get(&(r.coin.as_str(), r.kind))?;
            let a = v.partition_point(|x| x.0 < r.ts);
            let (ts, d) = *v.get(a.checked_sub(1)?)?;
            Some((r.ts - ts, d == r.d))
        })
        .collect()
}

fn bin(dt: i64) -> usize {
    SINCE.iter().position(|b| dt < b.1).unwrap_or(0)
}

fn marked<'a>(rows: &'a [Row], m: &'a Marks, kind: u8) -> impl Iterator<Item = (usize, &'a Row)> {
    rows.iter()
        .enumerate()
        .filter(move |(i, r)| read_day(r.day) && r.kind == kind && m.value(0, *i).is_some())
}

fn way_cut(rows: &[Row], kind: u8) -> (f64, f64) {
    let v = stats::finite_sorted(
        rows.iter()
            .filter(|r| read_day(r.day) && r.kind == kind)
            .map(|r| r.way),
    );
    (
        stats::quantile(&v, 1.0 / 3.0),
        stats::quantile(&v, 2.0 / 3.0),
    )
}

fn percent(k: usize, n: usize) -> f64 {
    100.0 * f64_from_usize(k) / f64_from_usize(n)
}

fn median_of(v: Vec<f64>) -> f64 {
    let v = stats::finite_sorted(v.into_iter());
    stats::quantile(&v, 0.5)
}

/// One moment by the time since the previous one: thin, way third, the span $ over the usual, the same side.
type Since = (bool, usize, f64, bool);

/// Item 3 of the brief, no outcome: the thin share and the span's $ against the usual by the time since the coin's last stick.
fn mechanism(rows: &[Row], m: &Marks) -> String {
    let prev = previous(rows);
    let ways = way_cut(rows, 3);
    let mut t = String::from("## The time since the coin's previous moment (third of the way, marked, days read)\n\n| since | n | thin, of 100 | way third 1 | way third 2 | way third 3 | span $ over usual, median | previous on the same side: n, thin | on the other side: n, thin |\n|---|---|---|---|---|---|---|---|---|\n");
    for (k, (name, _)) in SINCE.iter().enumerate() {
        let got: Vec<Since> = marked(rows, m, 3)
            .filter_map(|(i, r)| {
                let (dt, same) = prev.get(i).copied().flatten()?;
                (bin(dt) == k)
                    .then(|| Some((m.low(0, i, r)?, third_of(r.way, ways), m.value(0, i)?, same)))?
            })
            .collect();
        let share = |keep: &dyn Fn(&Since) -> bool| {
            let n = got.iter().filter(|x| keep(x)).count();
            let low = got.iter().filter(|x| keep(x) && x.0).count();
            (n, percent(low, n))
        };
        let (n, all) = share(&|_| true);
        let [w1, w2, w3] = [1, 2, 3].map(|w| share(&|x| x.1 == w).1);
        let (ns, same) = share(&|x| x.3);
        let (no, other) = share(&|x| !x.3);
        let _ = writeln!(
            t,
            "| {name} | {n} | {all:.1} | {w1:.1} | {w2:.1} | {w3:.1} | {:.2} | {ns}, {same:.1} | {no}, {other:.1} |",
            median_of(got.iter().map(|x| x.2).collect())
        );
    }
    let none = marked(rows, m, 3)
        .filter(|(i, _)| prev.get(*i).copied().flatten().is_none())
        .count();
    let _ = writeln!(t, "\nMarked moments with no previous one: {none}.");
    t
}

fn pearson(v: &[(f64, f64)]) -> f64 {
    let n = f64_from_usize(v.len());
    let (mx, my) = (
        v.iter().map(|x| x.0).sum::<f64>() / n,
        v.iter().map(|x| x.1).sum::<f64>() / n,
    );
    let (mut s, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for (x, y) in v {
        s += (x - mx) * (y - my);
        sx += (x - mx) * (x - mx);
        sy += (y - my) * (y - my);
    }
    s / (sx * sy).sqrt()
}

/// Model: what the two bars can show at the fill counts H-594 read (1 587 thin, 3 034 the rest).
fn power(rho: f64) -> String {
    let (low, rest) = (1_587.0_f64, 3_034.0_f64);
    let mut t = String::from("## Power (model, clustering from H-594's own band)\n\n| rest goes through in 1 s, of 100 | true ratio met with chance 0.8 (point 1.2 and band over 1) | the usual's weight seen with chance 0.8, log odds a standard deviation |\n|---|---|---|\n");
    for p in [0.1_f64, 0.2, 0.3] {
        let se = (DESIGN * ((1.0 - 1.2 * p) / (1.2 * p * low) + (1.0 - p) / (p * rest))).sqrt();
        let ratio = (1.2_f64.ln() + 0.84 * se).exp();
        let weight = 2.8 * (DESIGN / ((low + rest) * p * (1.0 - p) * (1.0 - rho * rho))).sqrt();
        let _ = writeln!(t, "| {:.0} | {ratio:.2} | {weight:.2} |", 100.0 * p);
    }
    t
}

pub fn run_blind(rows_tsv: &Path, out: &Path) -> Result<()> {
    let rows = read_rows(rows_tsv)?;
    let m = Marks::new(&rows);
    let mut t = String::from("# H-596 blind: no outcome read\n\n## Borders (lower third of 1 - 10 November) and the thin share of the marked moments of the days read\n\n| moments | step | mark | border | n | thin, of 100 |\n|---|---|---|---|---|---|\n");
    for kind in [3_u8, 2] {
        for step_fine in [true, false] {
            for (k, (name, _, b)) in m.named.iter().enumerate() {
                let got: Vec<bool> = marked(&rows, &m, kind)
                    .filter(|(_, r)| fine(r.step) == step_fine)
                    .filter_map(|(i, r)| m.low(k, i, r))
                    .collect();
                let _ = writeln!(
                    t,
                    "| {} | {} | {name} | {:.3} | {} | {:.1} |",
                    if kind == 3 {
                        "third of the way"
                    } else {
                        "live's"
                    },
                    if step_fine { "fine" } else { "coarse" },
                    b.get(&(kind, step_fine)).map_or(f64::NAN, |x| x.0),
                    got.len(),
                    percent(got.iter().filter(|x| **x).count(), got.len())
                );
            }
        }
    }
    let logs: Vec<(f64, f64)> = marked(&rows, &m, 3)
        .filter_map(|(i, _)| Some((m.value(1, i)?.ln(), m.value(2, i)?.ln())))
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .collect();
    let rho = pearson(&logs);
    let _ = writeln!(
        t,
        "\nCorrelation of the log plain $ and the log usual $ (third of the way, marked moments): {rho:.2}.\n"
    );
    t.push_str(&power(rho));
    t.push('\n');
    t.push_str(&mechanism(&rows, &m));
    std::fs::write(out.join("hold-blind.md"), t).context("hold-blind.md")?;
    Ok(())
}

/// One marked fill: its cluster (coin-day), row, and outcome.
#[derive(Clone, Copy)]
struct Fill<'a> {
    i: usize,
    r: &'a Row,
    o: After,
}

fn neither(o: &After) -> bool {
    !o.a && !o.back
}

type Pick = fn(&After) -> bool;

const OUTCOMES: [(&str, Pick); 4] = [
    ("(i) through within 1 s of the fill", |o| o.fast),
    ("(ii) a quarter beyond in 60 s", |o| o.a),
    ("(ii) a quarter back", |o| o.back),
    ("(ii) neither", neither),
];

fn cluster(r: &Row) -> String {
    format!("{}|{}", r.coin, r.day)
}

/// The share of the thin side and of the rest, and their ratio with its band by coin-days.
fn ratio(
    fills: &[Fill<'_>],
    low: &dyn Fn(&Fill<'_>) -> Option<bool>,
    went: Pick,
) -> Option<String> {
    let mut by: BTreeMap<String, Cell> = BTreeMap::new();
    for f in fills {
        let Some(l) = low(f) else { continue };
        let c = by.entry(cluster(f.r)).or_default();
        if let Some(c) = c.get_mut(usize::from(!l)) {
            c.0 += 1.0;
            c.1 += f64::from(u8::from(went(&f.o)));
        }
    }
    if by.is_empty() {
        return None;
    }
    let t = stats::thirds(&by, Some(0));
    let [n, rest, _] = t.n;
    let [a, b, _] = t.share;
    Some(format!(
        "{n:.0}, {:.1} | {rest:.0}, {:.1} | {:.2} [{:.2} .. {:.2}] | {}",
        100.0 * a,
        100.0 * b,
        t.ratio,
        t.ratio_band.0,
        t.ratio_band.1,
        by.len()
    ))
}

const HEAD: &str = "| set | mark | outcome | thin: n, of 100 | rest: n, of 100 | thin / rest [95 %] | coin-days |\n|---|---|---|---|---|---|---|\n";

fn table(
    t: &mut String,
    set: &str,
    fills: &[Fill<'_>],
    m: &Marks,
    marks: &[usize],
    outcomes: &[(&str, Pick)],
) {
    for &k in marks {
        let name = m.named.get(k).map_or("", |x| x.0);
        for (outcome, went) in outcomes {
            if let Some(l) = ratio(fills, &|f| m.low(k, f.i, f.r), *went) {
                let _ = writeln!(t, "| {set} | {name} | {outcome} | {l} |");
            }
        }
    }
}

fn band(mut v: Vec<f64>) -> (f64, f64) {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    (stats::quantile(&v, 0.025), stats::quantile(&v, 0.975))
}

/// The fills of each coin-day, by index.
fn clusters(fills: &[Fill<'_>]) -> Vec<Vec<usize>> {
    let mut by: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (k, f) in fills.iter().enumerate() {
        by.entry(cluster(f.r)).or_default().push(k);
    }
    by.into_values().collect()
}

fn drawn(by: &[Vec<usize>], d: &mut Draws) -> Vec<usize> {
    let mut v = Vec::new();
    for _ in 0..by.len() {
        if let Some(c) = by.get(d.below(by.len())) {
            v.extend_from_slice(c);
        }
    }
    v
}

/// The thin / rest ratio of mark `k` over the fills named by `ix`.
fn over(fills: &[Fill<'_>], ix: &[usize], m: &Marks, k: usize, went: Pick) -> f64 {
    let (mut low, mut rest) = ((0.0, 0.0), (0.0, 0.0));
    for f in ix.iter().filter_map(|&j| fills.get(j)) {
        let Some(l) = m.low(k, f.i, f.r) else {
            continue;
        };
        let side = if l { &mut low } else { &mut rest };
        side.0 += 1.0;
        side.1 += f64::from(u8::from(went(&f.o)));
    }
    (low.1 / low.0) / (rest.1 / rest.0)
}

/// Gaussian elimination with pivoting; `None` on a singular matrix.
fn solve(mut a: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = a.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| {
            let v = |i: usize| a.get(i).and_then(|r| r.get(c)).map_or(0.0, |x| x.abs());
            v(i).total_cmp(&v(j))
        })?;
        a.swap(c, p);
        let pivot = a.get(c)?.clone();
        let lead = *pivot.get(c)?;
        if lead.abs() < 1e-12 {
            return None;
        }
        for (i, row) in a.iter_mut().enumerate() {
            if i == c {
                continue;
            }
            let f = row.get(c).copied().unwrap_or(0.0) / lead;
            for (x, y) in row.iter_mut().zip(&pivot) {
                *x -= f * y;
            }
        }
    }
    a.iter()
        .enumerate()
        .map(|(i, r)| Some(r.last()? / r.get(i)?))
        .collect()
}

/// Weights of a logistic fit by Newton steps; `x` carries the constant.
fn logit(x: &[[f64; 4]], y: &[bool], ix: &[usize]) -> Option<Vec<f64>> {
    let mut w = vec![0.0_f64; 4];
    for _ in 0..25 {
        let mut a = vec![vec![0.0_f64; 5]; 4];
        for &i in ix {
            let (Some(xi), Some(&yi)) = (x.get(i), y.get(i)) else {
                continue;
            };
            let z: f64 = xi.iter().zip(&w).map(|(a, b)| a * b).sum();
            let p = 1.0 / (1.0 + (-z).exp());
            let v = p * (1.0 - p);
            let e = f64::from(u8::from(yi)) - p;
            for (row, xj) in a.iter_mut().zip(xi) {
                for (cell, xk) in row.iter_mut().zip(xi) {
                    *cell += v * xj * xk;
                }
                if let Some(last) = row.last_mut() {
                    *last += e * xj;
                }
            }
        }
        let step = solve(a)?;
        for (w, s) in w.iter_mut().zip(&step) {
            *w += s;
        }
        if step.iter().all(|s| s.abs() < 1e-8) {
            return Some(w);
        }
    }
    None
}

/// `v` less its mean over its standard deviation.
fn standard(v: &[f64]) -> Vec<f64> {
    let n = f64_from_usize(v.len());
    let mean = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n).sqrt();
    v.iter().map(|x| (x - mean) / sd).collect()
}

/// Bar 2: the span's $ and the coin's usual in one fit, with the coarse step as a constant of its own.
fn fit(all_fills: &[Fill<'_>], m: &Marks, went: Pick) -> String {
    // a span with no dollars has no logarithm
    let kept: Vec<Fill<'_>> = all_fills
        .iter()
        .copied()
        .filter(|f| {
            [1, 2]
                .iter()
                .all(|&k| m.value(k, f.i).is_some_and(|v| v > 0.0))
        })
        .collect();
    let fills = kept.as_slice();
    let left = all_fills.len() - kept.len();
    let logs = |k: usize| {
        standard(
            &fills
                .iter()
                .map(|f| m.value(k, f.i).map_or(0.0, f64::ln))
                .collect::<Vec<_>>(),
        )
    };
    let x: Vec<[f64; 4]> = fills
        .iter()
        .zip(logs(1))
        .zip(logs(2))
        .map(|((f, plain), usual)| [1.0, plain, usual, f64::from(u8::from(!fine(f.r.step)))])
        .collect();
    let y: Vec<bool> = fills.iter().map(|f| went(&f.o)).collect();
    let all: Vec<usize> = (0..fills.len()).collect();
    let Some(w) = logit(&x, &y, &all) else {
        return "| no fit | | |\n".into();
    };
    let by = clusters(fills);
    let mut d = Draws::new();
    let draws: Vec<Vec<f64>> = (0..DRAWS)
        .filter_map(|_| logit(&x, &y, &drawn(&by, &mut d)))
        .collect();
    let mut t = format!(
        "| fills in the fit (left out: no dollars in the span) | {} ({left}) | |\n",
        kept.len()
    );
    for (k, name) in [(1, "span $"), (2, "usual $"), (3, "coarse step")] {
        let (lo, hi) = band(draws.iter().filter_map(|v| v.get(k).copied()).collect());
        let _ = writeln!(
            t,
            "| {name} | {:+.2} | [{lo:+.2} .. {hi:+.2}] |",
            w.get(k).copied().unwrap_or(f64::NAN)
        );
    }
    t
}

fn ratio_less_plain(fills: &[Fill<'_>], m: &Marks, went: Pick) -> String {
    let all: Vec<usize> = (0..fills.len()).collect();
    let by = clusters(fills);
    let mut d = Draws::new();
    let diff = |ix: &[usize]| over(fills, ix, m, 0, went) - over(fills, ix, m, 1, went);
    let (lo, hi) = band((0..DRAWS).map(|_| diff(&drawn(&by, &mut d))).collect());
    format!("{:+.2} [{lo:+.2} .. {hi:+.2}]", diff(&all))
}

/// Thirds of the fills themselves, step classes apart: equal groups for all three marks.
fn equal(fills: &[Fill<'_>], m: &Marks) -> String {
    let mut t = String::from(HEAD);
    for k in 0..3 {
        let mut b: HashMap<bool, f64> = HashMap::new();
        for class in [true, false] {
            let v = stats::finite_sorted(
                fills
                    .iter()
                    .filter(|f| fine(f.r.step) == class)
                    .filter_map(|f| m.value(k, f.i)),
            );
            b.insert(class, stats::quantile(&v, 1.0 / 3.0));
        }
        let name = m.named.get(k).map_or("", |x| x.0);
        for (outcome, went) in OUTCOMES.iter().take(2) {
            let low = |f: &Fill<'_>| Some(m.value(k, f.i)? <= *b.get(&fine(f.r.step))?);
            if let Some(l) = ratio(fills, &low, *went) {
                let _ = writeln!(t, "| equal thirds | {name} | {outcome} | {l} |");
            }
        }
    }
    t
}

/// The sets of the brief's item 4 and of the attack.
fn sets<'a>(rows: &'a [Row], fills: &[Fill<'a>]) -> Vec<(String, Vec<Fill<'a>>)> {
    let h = History::of_rows(rows, 0);
    let prev = previous(rows);
    let ways = way_cut(rows, 3);
    let count = |f: &Fill<'_>| h.before(&f.r.coin, f.r.kind, f.r.ts, DAY_MS).0;
    let since = |f: &Fill<'_>| prev.get(f.i).copied().flatten();
    let mut out: Vec<(String, Vec<Fill<'a>>)> = Vec::new();
    let mut add = |name: String, keep: &dyn Fn(&Fill<'a>) -> bool| {
        out.push((name, fills.iter().copied().filter(|f| keep(f)).collect()));
    };
    add("fine step".into(), &|f| fine(f.r.step));
    add("coarse step".into(), &|f| !fine(f.r.step));
    add("long".into(), &|f| f.r.d < 0);
    add("short".into(), &|f| f.r.d > 0);
    add("October".into(), &|f| f.r.day < 20_758);
    add("11 - 30 November".into(), &|f| {
        (20_768..20_788).contains(&f.r.day)
    });
    add("December".into(), &|f| f.r.day >= 20_788);
    add("without the evening of 23.10".into(), &|f| {
        f.r.ts < EVENING.0 || f.r.ts > EVENING.1
    });
    for (name, lo, hi) in [
        ("3 - 4", 3, 5),
        ("5 - 9", 5, 10),
        ("10 and more", 10, usize::MAX),
    ] {
        add(format!("earlier moments {name}"), &|f| {
            let c = count(f);
            c >= lo && c < hi
        });
    }
    for w in 1..=3 {
        add(format!("way third {w}"), &move |f| {
            third_of(f.r.way, ways) == w
        });
    }
    for (k, (name, _)) in SINCE.iter().enumerate() {
        add(format!("previous moment {name} before"), &|f| {
            since(f).is_some_and(|(dt, _)| bin(dt) == k)
        });
    }
    add("previous on the same side".into(), &|f| {
        since(f).is_some_and(|x| x.1)
    });
    add("previous on the other side".into(), &|f| {
        since(f).is_some_and(|x| !x.1)
    });
    for (name, lo, hi) in [
        ("00-06", 0, 6),
        ("06-12", 6, 12),
        ("12-18", 12, 18),
        ("18-24", 18, 24),
    ] {
        add(format!("hours {name} UTC"), &|f| {
            let h = f.r.ts.div_euclid(HOUR_MS).rem_euclid(24);
            h >= lo && h < hi
        });
    }
    let top = {
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for f in fills {
            *n.entry(&f.r.coin).or_default() += 1;
        }
        n.into_iter()
            .max_by_key(|x| x.1)
            .map(|x| x.0.to_string())
            .unwrap_or_default()
    };
    add(format!("without the top coin {top}"), &|f| f.r.coin != top);
    out
}

fn store(rows: &[Row], outs: &[Option<After>], m: &Marks, path: &Path) -> Result<()> {
    let mut t = String::from("day\tcoin\td\tkind\tts\tstep\tway\tratio\tplain\tusual\tfilled\trefused\ta_in\tfast\tbeyond\tback\tb1s\n");
    for (i, (r, o)) in rows.iter().zip(outs).enumerate() {
        let Some(o) = o else { continue };
        let v = |k: usize| m.value(k, i).unwrap_or(f64::NAN);
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.day,
            r.coin,
            r.d,
            r.kind,
            r.ts,
            r.step,
            r.way,
            v(0),
            v(1),
            v(2),
            u8::from(o.filled),
            u8::from(o.refused),
            u8::from(o.a_in),
            u8::from(o.fast),
            u8::from(o.a),
            u8::from(o.back),
            u8::from(o.b),
        );
    }
    std::fs::write(path, t).with_context(|| format!("{}", path.display()))
}

pub fn run_read(rows_tsv: &Path, ticks: Option<&Path>, out: &Path, threads: usize) -> Result<()> {
    let rows = read_rows(rows_tsv)?;
    let outs = outcomes(&rows, ticks, |r| read_day(r.day), threads)?;
    let m = Marks::new(&rows);
    store(&rows, &outs, &m, &out.join("thin-outcomes.tsv"))?;
    let of = |kind: u8, keep: &dyn Fn(&After) -> bool| -> Vec<Fill<'_>> {
        marked(&rows, &m, kind)
            .filter_map(|(i, r)| {
                let o = outs.get(i).copied().flatten()?;
                keep(&o).then_some(Fill { i, r, o })
            })
            .collect()
    };
    let fills = of(3, &|o| o.a_in);
    let lives = of(2, &|o| o.a_in);
    let first = OUTCOMES.first().map_or(neither as Pick, |x| x.1);
    let fly = OUTCOMES.get(1).map_or(neither as Pick, |x| x.1);
    let mut t = format!("# H-596 reading: {} marked fills of the third-of-way moments, {} of live's, days of H-594; bands by coin-days\n\n## The two bars and the three marks on the same fills (borders of 1 - 10 November)\n\n{HEAD}", fills.len(), lives.len());
    table(
        &mut t,
        "third of the way",
        &fills,
        &m,
        &[0, 1, 2],
        &OUTCOMES,
    );
    table(&mut t, "live's moments", &lives, &m, &[0, 1, 2], &OUTCOMES);
    for (name, went) in [("(i), named", first), ("A, beside", fly)] {
        let _ = write!(
            t,
            "\n## One fit, outcome {name}: log odds a standard deviation of the log\n\n| term | weight | 95 % by coin-days |\n|---|---|---|\n{}\nThe ratio's thin / rest less the plain $'s: {}.\n",
            fit(&fills, &m, went),
            ratio_less_plain(&fills, &m, went)
        );
    }
    let _ = write!(
        t,
        "\n## Equal thirds of the fills themselves\n\n{}",
        equal(&fills, &m)
    );
    let _ = write!(
        t,
        "\n## Rows (the ratio and the plain $; third of the way)\n\n{HEAD}"
    );
    for (name, set) in sets(&rows, &fills) {
        table(&mut t, &name, &set, &m, &[0, 1], &OUTCOMES);
    }
    let touched = of(3, &|o| o.filled);
    let _ = write!(t, "\n## Attack: the refused limits counted in (every limit the price reaches within its life)\n\n{HEAD}");
    table(
        &mut t,
        "filled, refused or not",
        &touched,
        &m,
        &[0, 1],
        &OUTCOMES,
    );
    let every = of(3, &|_| true);
    let _ = write!(
        t,
        "\n## Attack: of all marked moments, filled or not\n\n{HEAD}"
    );
    table(
        &mut t,
        "all moments",
        &every,
        &m,
        &[0],
        &[
            ("filled", |o| o.a_in),
            ("filled and through in 1 s", |o| o.a_in && o.fast),
            ("filled and not through in 1 s", |o| o.a_in && !o.fast),
            ("refused", |o| o.refused),
        ],
    );
    std::fs::write(out.join("hold-read.md"), t).context("hold-read.md")?;
    Ok(())
}
