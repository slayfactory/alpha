//! The rate a trader can work out at T - 1 s: the exchange's formula on the 1-minute premium index of the public files, minutes that
//! closed by T - 60 s (TK-976 PRED). One-hour periods weigh the minutes equally, longer ones by their number.

use alpha::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

pub const MIN_MS: i64 = 60_000;
pub const HOUR_MS: i64 = 3_600_000;
const INTEREST: f64 = 0.0001;

/// The closes of one coin's premium index, by the minute they open.
#[derive(Default)]
pub struct Premium {
    by_minute: BTreeMap<i64, f64>,
}

impl Premium {
    /// Every row of the zip files whose open time is inside one of `want` (ms, half open).
    pub fn read(&mut self, zip: &Path, want: &[(i64, i64)]) -> Result<()> {
        let mut child = Command::new("unzip")
            .arg("-p")
            .arg(zip)
            .stdout(Stdio::piped())
            .spawn()
            .context("unzip")?;
        let r = BufReader::with_capacity(1 << 16, child.stdout.take().context("stdout")?);
        for line in r.lines() {
            let line = line?;
            let Some((t, close)) = Premium::parse(&line) else {
                continue;
            };
            if want.iter().any(|&(a, b)| t >= a && t < b) {
                self.by_minute.insert(t, close);
            }
        }
        anyhow::ensure!(child.wait()?.success(), "unzip {}", zip.display());
        Ok(())
    }

    /// (open time, close) of one row of a premium file; `None` for the head
    pub fn parse(line: &str) -> Option<(i64, f64)> {
        let mut col = line.split(',');
        let (t, close) = (col.next()?, col.nth(3)?);
        Some((t.parse().ok()?, close.parse().ok()?))
    }

    pub fn insert(&mut self, t: i64, close: f64) {
        self.by_minute.insert(t, close);
    }

    /// The rate (a fraction) of the stamp `t` of a period of `hours`; `None` under 90 % of the period's minutes.
    pub fn rate(&self, t: i64, hours: i64) -> Option<f64> {
        let (from, to) = (t - hours * HOUR_MS, t - MIN_MS);
        let (mut sum, mut weights, mut n, mut w) = (0.0, 0.0, 0_i64, 0.0);
        for (_, &p) in self.by_minute.range(from..to) {
            w += 1.0;
            let weight = if hours == 1 { 1.0 } else { w };
            sum += weight * p;
            weights += weight;
            n += 1;
        }
        let full = hours * 60 - 1;
        if f64_from_i64(n) < 0.9 * f64_from_i64(full) {
            return None;
        }
        let avg = sum / weights;
        Some(formula(avg, hours))
    }
}

pub fn formula(avg: f64, hours: i64) -> f64 {
    (avg + (INTEREST - avg).clamp(-0.0005, 0.0005)) * f64_from_i64(hours) / 8.0
}

/// The period that ends at `t`: the distance to the coin's stamp before it (to the next one for its first), as 1, 2, 4 or 8 hours.
pub fn period_hours(stamps: &[i64], t: i64) -> i64 {
    let i = stamps.partition_point(|&x| x < t);
    let before = i.checked_sub(1).and_then(|j| stamps.get(j));
    let gap = match (before, stamps.get(i + 1)) {
        (Some(&b), _) => t - b,
        (None, Some(&next)) => next - t,
        (None, None) => 8 * HOUR_MS,
    };
    match i64_from_f64((f64_from_i64(gap) / f64_from_i64(HOUR_MS)).round()) {
        h if h <= 1 => 1,
        2 => 2,
        3..=5 => 4,
        _ => 8,
    }
}

/// the cap of every coin from 1 October to 18 December 2026
pub const CAP_2026: f64 = 0.02;
/// so many stamps of a coin's month on its largest paid rate, and it is read as that month's cap
const ON_CAP: usize = 3;
/// no cap under this is read
const CAP_FLOOR: f64 = 0.003;

/// `rate` cut by a symmetric cap.
pub fn under(rate: f64, cap: Option<f64>) -> f64 {
    cap.map_or(rate, |c| rate.clamp(-c, c))
}

/// Does a paid rate stand on the cap.
pub fn at_cap(paid: f64, cap: Option<f64>) -> bool {
    cap.is_some_and(|c| paid.abs() >= c - 1e-9)
}

pub fn month_of(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t)
        .map_or_else(String::new, |d| d.format("%Y-%m").to_string())
}

/// The caps of 2025 by month, from the paid rates of one coin and nothing else: the largest paid size of the month when `ON_CAP`
/// stamps or more stand exactly on it.
pub fn month_caps(paid: &BTreeMap<i64, f64>) -> BTreeMap<String, f64> {
    let mut by: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (&t, &r) in paid {
        by.entry(month_of(t)).or_default().push(r.abs());
    }
    by.into_iter()
        .filter_map(|(month, rates)| {
            let top = rates.iter().copied().fold(0.0, f64::max);
            let on = rates.iter().filter(|&&r| top - r < 1e-9).count();
            (top >= CAP_FLOOR && on >= ON_CAP).then_some((month, top))
        })
        .collect()
}
