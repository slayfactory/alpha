//! The sale with the move as an account (`--sale`): by month, rate band and send time, never and always charged, without the best day
//! and coin, and the ms at which the bulk of a stamp's fall starts. No order is placed and no word comes from it.

use super::cells::BANDS;
use super::pred::month_of;
use super::side::{Jump, Sale};
use super::DAY_MS;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use std::collections::BTreeMap;

/// the rate from which a coin's fall counts into its stamp's curve, a fraction
const BORDER: f64 = 0.003;
/// ms after the stamp the curve covers, and the width of its steepest part
const END_MS: i64 = 1_000;
const WINDOW_MS: i64 = 10;
/// a curve that is under this at 1 s has no fall to date
const LEAST: f64 = 0.3;
/// ms from our send to the book
const FLIGHT: i64 = 4;

/// The start of the steepest `WINDOW_MS` of the stamp's mean move over rate (each coin clipped to 0 .. 1.5), ms after T.
pub fn bulk_start(coins: &[&Jump]) -> Option<i64> {
    let len = usize::try_from(END_MS + WINDOW_MS + 1).ok()?;
    let mut curve = vec![0.0_f64; len];
    let share = 1.0 / f64_from_usize(coins.len().max(1));
    for j in coins {
        // the price the move is measured from: the last print by T - 10 ms
        let (_, from) = j.tape.last_le(j.t - 10)?;
        let mut prints = j.tape.from(j.tape.at_or_after(j.t)).peekable();
        let mut moved = 0.0;
        for (ms, y) in (0_i64..).zip(curve.iter_mut()) {
            while let Some(&(t, p, _)) = prints.peek() {
                if t > j.t + ms {
                    break;
                }
                let m = f64_from_i64(j.dir) * (f64_from_i64(p) / f64_from_i64(from) - 1.0);
                moved = (m / j.rate.abs()).clamp(0.0, 1.5);
                prints.next();
            }
            *y += moved * share;
        }
    }
    let end = usize::try_from(END_MS).ok()?;
    let width = usize::try_from(WINDOW_MS).ok()?;
    if *curve.get(end)? < LEAST {
        return None;
    }
    let mut best = (0_usize, 0.0);
    for i in 0..end {
        let rise = curve.get(i + width)? - curve.get(i)?;
        if rise > best.1 {
            best = (i, rise);
        }
    }
    i64::try_from(best.0).ok()
}

/// stamp -> the ms its bulk starts
fn bulks(jumps: &[Jump]) -> BTreeMap<i64, i64> {
    let mut by: BTreeMap<i64, Vec<&Jump>> = BTreeMap::new();
    for j in jumps.iter().filter(|j| j.rate.abs() >= BORDER) {
        by.entry(j.t).or_default().push(j);
    }
    by.into_iter()
        .filter_map(|(t, coins)| Some((t, bulk_start(&coins)?)))
        .collect()
}

/// The sum without the largest sum of one key (a day, a coin).
fn without_best<K: Ord>(rows: impl Iterator<Item = (K, f64)>) -> f64 {
    let mut by: BTreeMap<K, f64> = BTreeMap::new();
    let mut sum = 0.0;
    for (k, x) in rows {
        *by.entry(k).or_default() += x;
        sum += x;
    }
    sum - by.into_values().fold(0.0, f64::max)
}

pub const HEAD: &str = "group\trate_band_pct\tsent_after_ms\tn\tnever_mean\tnever_won\tnever_sum\tnever_no_best_day\tnever_no_best_coin\talways_mean\talways_won\talways_sum\talways_no_best_day\talways_no_best_coin\tentered_before_bulk_pct\tcharged_if_before_bulk_mean";

fn row(v: &[&Sale], send: usize, sent: i64, bulk: &BTreeMap<i64, i64>) -> String {
    let n = f64_from_usize(v.len());
    let never = |s: &Sale| s.never.get(send).copied().unwrap_or(0.0);
    let always = |s: &Sale| never(s) - s.charge;
    // a stamp without a dated bulk is counted as entered before it
    let early = |s: &Sale| bulk.get(&s.t).map_or(true, |&b| sent + FLIGHT < b);
    let part = |f: &dyn Fn(&Sale) -> f64| {
        let sum: f64 = v.iter().map(|s| f(s)).sum();
        let won = v.iter().filter(|s| f(s) > 0.0).count();
        format!(
            "{:.3}\t{:.0}\t{sum:.2}\t{:.2}\t{:.2}",
            sum / n,
            100.0 * f64_from_usize(won) / n,
            without_best(v.iter().map(|s| (s.t.div_euclid(DAY_MS), f(s)))),
            without_best(v.iter().map(|s| (s.coin, f(s))))
        )
    };
    let before = v.iter().filter(|s| early(s)).count();
    let mixed: f64 = v
        .iter()
        .map(|s| if early(s) { always(s) } else { never(s) })
        .sum();
    format!(
        "{}\t{}\t{}\t{:.0}\t{:.3}",
        v.len(),
        part(&never),
        part(&always),
        100.0 * f64_from_usize(before) / n,
        mixed / n
    )
}

/// `sale-account.tsv`
pub fn account(sales: &[Sale], jumps: &[Jump]) -> String {
    let bulk = bulks(jumps);
    let mut groups: BTreeMap<String, Vec<&Sale>> = BTreeMap::new();
    for s in sales {
        groups.entry("all".into()).or_default().push(s);
        groups.entry(month_of(s.t)).or_default().push(s);
    }
    let mut out = format!("{HEAD}\n");
    for (group, rows) in &groups {
        for (band, lo, hi) in BANDS {
            let v: Vec<&Sale> = rows
                .iter()
                .copied()
                .filter(|s| s.rate * 100.0 >= lo && s.rate * 100.0 < hi)
                .collect();
            if v.is_empty() {
                continue;
            }
            for (send, sent) in [4, 100].into_iter().enumerate() {
                out += &format!("{group}\t{band}\t{sent}\t{}\n", row(&v, send, sent, &bulk));
            }
        }
    }
    out
}

/// `sale-bulk.tsv`: the ms of the bulk over the stamps of a group.
pub fn starts(jumps: &[Jump]) -> String {
    let mut groups: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for (t, b) in bulks(jumps) {
        groups.entry("all".into()).or_default().push(b);
        groups.entry(month_of(t)).or_default().push(b);
    }
    let mut out = String::from("group\tstamps\tp10_ms\tp25_ms\tmedian_ms\tp75_ms\tp90_ms\n");
    for (group, mut v) in groups {
        v.sort_unstable();
        let last = f64_from_usize(v.len().saturating_sub(1));
        let at = |q: f64| {
            v.get(usize_from_f64((last * q).round()))
                .copied()
                .unwrap_or(i64_from_f64(0.0))
        };
        out += &format!(
            "{group}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            v.len(),
            at(0.1),
            at(0.25),
            at(0.5),
            at(0.75),
            at(0.9)
        );
    }
    out
}
