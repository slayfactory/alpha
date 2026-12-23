//! The gate table of the events, written before any money is joined: counts, missing data, medians and rank correlations. No result column is read.

use super::features::{Stored, DAY_MS};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use crate::wickwalk::tape::DAY0;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// One event of the table: a coin, a side and the second of its blow.
#[derive(Clone, Debug)]
pub struct Row {
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_send: i64,
    /// `grid:t_in` of every fill of the event, for the money later
    pub fills: Vec<(u32, i64)>,
    pub f: [Option<f64>; 11],
    /// the engine's `max1s_pct` of the order
    pub max1s: f64,
    pub resend: bool,
    /// ms from the print of the extreme to the send
    pub ms_ext: i64,
    pub no_bounce: bool,
    /// the extreme the order was sent at, 1e-8
    pub ext: i64,
    /// the grids disagree on the order's times or extreme
    pub differs: bool,
}

impl Row {
    #[must_use]
    pub fn month(&self) -> usize {
        month_of(self.t_blow)
    }

    /// The size bin of feature 1: 0 below 5 %, 1 below 7 %, 2 above.
    #[must_use]
    pub fn bin(&self) -> usize {
        bin_of(self.f[0].unwrap_or(0.0))
    }
}

/// 0 October, 1 November, 2 December 2026 (UTC).
#[must_use]
pub fn month_of(t: i64) -> usize {
    // 2026-11-01 and 2026-12-01 as days since 1970
    match t.div_euclid(DAY_MS) {
        d if d < 20_758 => 0,
        d if d < 20_788 => 1,
        _ => 2,
    }
}

#[must_use]
pub fn bin_of(size: f64) -> usize {
    if size < 5.0 {
        0
    } else {
        usize::from(size >= 7.0) + 1
    }
}

const SIDES: [(i8, &str); 2] = [(-1, "rise (short)"), (1, "fall (long)")];
const MONTHS: [&str; 3] = ["2026-10", "2026-11", "2026-12"];
const BINS: [&str; 3] = ["4-5", "5-7", "7+"];

/// The middle value; `NaN` of none.
#[must_use]
pub fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    let at = |k: usize| values.get(k).copied().unwrap_or(f64::NAN);
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        at(n / 2)
    } else {
        (at(n / 2 - 1) + at(n / 2)) / 2.0
    }
}

/// Midranks.
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..v.len()).collect();
    let at = |k: usize| v.get(k).copied().unwrap_or(f64::NAN);
    order.sort_by(|&a, &b| at(a).total_cmp(&at(b)));
    let mut out = vec![0.0; v.len()];
    let mut lo = 0;
    while lo < order.len() {
        let x = order.get(lo).map_or(f64::NAN, |&k| at(k));
        let n = order
            .iter()
            .skip(lo)
            .take_while(|&&k| at(k).total_cmp(&x).is_eq())
            .count()
            .max(1);
        let r = f64_from_usize(2 * lo + n + 1) / 2.0;
        for &k in order.iter().skip(lo).take(n) {
            if let Some(slot) = out.get_mut(k) {
                *slot = r;
            }
        }
        lo += n;
    }
    out
}

/// Pearson's correlation of the midranks over the pairs both have.
#[must_use]
pub fn spearman(pairs: &[(f64, f64)]) -> f64 {
    let a = ranks(&pairs.iter().map(|x| x.0).collect::<Vec<_>>());
    let b = ranks(&pairs.iter().map(|x| x.1).collect::<Vec<_>>());
    let mean = f64_from_usize(pairs.len() + 1) / 2.0;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(&b) {
        ab += (x - mean) * (y - mean);
        aa += (x - mean) * (x - mean);
        bb += (y - mean) * (y - mean);
    }
    ab / f64::sqrt(aa * bb)
}

/// The gate tables: (file name, text).
#[must_use]
pub fn tables(rows: &[Row], stored: &[Stored]) -> Vec<(&'static str, String)> {
    vec![
        ("gate-counts.tsv", counts(rows, stored)),
        ("gate-features.tsv", feature_table(rows)),
        ("gate-corr.tsv", corr(rows)),
        ("gate-feature1.tsv", feature1(rows)),
    ]
}

fn counts(rows: &[Row], stored: &[Stored]) -> String {
    let mut out = String::from("cut\tkey\tevents\trise\tfall\n");
    let mut put = |cut: &str, key: &str, keep: &dyn Fn(&Row) -> bool| {
        let n = |sd: i8| rows.iter().filter(|r| r.sd == sd && keep(r)).count();
        let _ = writeln!(out, "{cut}\t{key}\t{}\t{}\t{}", n(-1) + n(1), n(-1), n(1));
    };
    put("all", "-", &|_| true);
    for (k, m) in MONTHS.iter().enumerate() {
        put("month", m, &|r| r.month() == k);
    }
    for (k, name) in BINS.iter().enumerate() {
        put("size_bin", name, &|r| r.bin() == k);
    }
    for grids in 1..=4 {
        put("grids", &grids.to_string(), &|r| {
            let mut g: Vec<u32> = r.fills.iter().map(|x| x.0).collect();
            g.sort_unstable();
            g.dedup();
            g.len() == grids
        });
    }
    put("flag", "resend", &|r| r.resend);
    put("flag", "grids_differ", &|r| r.differs);
    put("flag", "no_bounce_print", &|r| r.no_bounce);
    put("ms_extreme_to_send", "0", &|r| r.ms_ext == 0);
    put("ms_extreme_to_send", "1-4", &|r| {
        (1..=4).contains(&r.ms_ext)
    });
    put("ms_extreme_to_send", "5+", &|r| r.ms_ext > 4);
    let coins: BTreeMap<&str, usize> = rows.iter().fold(BTreeMap::new(), |mut m, r| {
        *m.entry(r.coin.as_str()).or_insert(0) += 1;
        m
    });
    put("coins", &coins.len().to_string(), &|_| true);
    for coin in coins.keys() {
        put("coin", coin, &|r| r.coin == *coin);
    }
    let _ = writeln!(out, "stored_blows\tall\t{}\t-\t-", stored.len());
    let first = stored.first().map_or(0, |x| x.t.div_euclid(DAY_MS) - DAY0);
    let _ = writeln!(out, "stored_blows\tfirst_day_of_store\t{first}\t-\t-");
    out
}

fn values(rows: &[Row], sd: Option<i8>, k: usize) -> Vec<f64> {
    rows.iter()
        .filter(|r| sd.is_none_or(|s| r.sd == s))
        .filter_map(|r| r.f.get(k).copied().flatten())
        .collect()
}

fn feature_table(rows: &[Row]) -> String {
    let mut out = String::from("feature\tside\tevents\tmissing\tmissing_share\tmedian\n");
    for k in 0..11 {
        for (sd, name) in [(None, "both")]
            .into_iter()
            .chain(SIDES.iter().map(|&(s, n)| (Some(s), n)))
        {
            let total = rows.iter().filter(|r| sd.is_none_or(|s| r.sd == s)).count();
            let mut v = values(rows, sd, k);
            let missing = total - v.len();
            let _ = writeln!(
                out,
                "{}\t{name}\t{total}\t{missing}\t{:.4}\t{:.5}",
                k + 1,
                f64_from_usize(missing) / f64_from_usize(total.max(1)),
                median(&mut v)
            );
        }
    }
    out
}

fn corr(rows: &[Row]) -> String {
    let mut out = String::from("side\tfeature");
    for k in 1..=11 {
        let _ = write!(out, "\tf{k}");
    }
    out.push('\n');
    for (sd, name) in SIDES {
        for a in 0..11 {
            let _ = write!(out, "{name}\tf{}", a + 1);
            for b in 0..11 {
                let pairs: Vec<(f64, f64)> = rows
                    .iter()
                    .filter(|r| r.sd == sd)
                    .filter_map(|r| {
                        Some((
                            r.f.get(a).copied().flatten()?,
                            r.f.get(b).copied().flatten()?,
                        ))
                    })
                    .collect();
                let _ = write!(out, "\t{:.3}", spearman(&pairs));
            }
            out.push('\n');
        }
    }
    out
}

/// Feature 1 against the engine's `max1s_pct` (printed to 0.001 %).
fn feature1(rows: &[Row]) -> String {
    let diff: Vec<f64> = rows
        .iter()
        .filter_map(|r| r.f[0].map(|x| x - r.max1s))
        .collect();
    let over = |x: f64| diff.iter().filter(|d| d.abs() > x).count();
    let mut out = String::from("what\tvalue\n");
    let _ = writeln!(out, "events\t{}", rows.len());
    let _ = writeln!(out, "compared\t{}", diff.len());
    for (name, x) in [
        ("over_0.0006", 0.0006),
        ("over_0.05", 0.05),
        ("over_0.5", 0.5),
    ] {
        let _ = writeln!(out, "{name}\t{}", over(x));
    }
    let worst = diff.iter().fold(0.0f64, |a, d| a.max(d.abs()));
    let _ = writeln!(out, "largest_abs\t{worst:.4}");
    let sends = rows.iter().map(|r| f64_from_i64(r.t_send - r.t_blow));
    let mut sends: Vec<f64> = sends.collect();
    let _ = writeln!(out, "median_ms_blow_to_send\t{}", median(&mut sends));
    out
}

/// The values of the second reader's table (the critic's `mfeat.tsv`) against these rows: matched events and, a feature at a time, the differences.
pub fn compare(rows: &[Row], path: &std::path::Path) -> anyhow::Result<String> {
    use crate::wickentry::book::tsv;
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "coin", "sd", "t_blow", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10",
            "f11",
        ],
    )?;
    let mut theirs: BTreeMap<(String, i8, i64), [f64; 11]> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let c = tsv::fields(&line, &at)?;
        let mut f = [f64::NAN; 11];
        for (slot, s) in f.iter_mut().zip(c.iter().skip(3)) {
            *slot = s.parse().unwrap_or(f64::NAN);
        }
        let t: i64 = tsv::parse(c[2])?;
        theirs.insert(
            (c[0].to_string(), tsv::parse(c[1])?, t.div_euclid(1_000)),
            f,
        );
    }
    let pairs: Vec<(&Row, &[f64; 11])> = rows
        .iter()
        .filter_map(|r| {
            let key = (r.coin.clone(), r.sd, r.t_blow.div_euclid(1_000));
            Some((r, theirs.get(&key)?))
        })
        .collect();
    let mut out = format!(
        "events\tmine {}\ttheirs {}\tmatched {}\nfeature\tboth\tdiffer\tdiffer_not_resent\tonly_mine\tonly_theirs\n",
        rows.len(),
        theirs.len(),
        pairs.len()
    );
    for k in 0..11 {
        let (mut both, mut differ, mut plain, mut mine, mut other) = (0, 0, 0, 0, 0);
        for (r, f) in &pairs {
            let b = f.get(k).copied().unwrap_or(f64::NAN);
            match (r.f.get(k).copied().flatten(), b.is_finite()) {
                (Some(a), true) => {
                    both += 1;
                    // theirs is written with six decimals
                    if (a - b).abs() > 2e-6 + 1e-9 * a.abs() {
                        differ += 1;
                        plain += usize::from(!r.resend);
                    }
                }
                (Some(_), false) => mine += 1,
                (None, true) => other += 1,
                (None, false) => {}
            }
        }
        let _ = writeln!(
            out,
            "f{}\t{both}\t{differ}\t{plain}\t{mine}\t{other}",
            k + 1
        );
    }
    Ok(out)
}
