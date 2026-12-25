//! Item 5 and the stamp: the first print away from the price a notice found. Prints only, no order and no money.

use super::{trading, utc, Notice};
use crate::nextwall::DAY_MS;
use alpha::wickentry::tape::CoinTape;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

const SEC: i64 = 1_000;
/// how far after the stamp the move is looked for
const REACH_MS: i64 = 600 * SEC;
/// the stamp check looks this far on both sides
const BOTH_MS: i64 = 120 * SEC;
/// the order sent so long after the stamp
const ORDERS_MS: [i64; 3] = [4, 100, 1_000];
/// notices whose coins already traded and whose words are plain: the stamp is checked on them
const CLEAR: &[&str] = &["list_spot", "delist_spot", "delist_futures", "tag"];

pub struct Out {
    pub speed: String,
    pub stamp: String,
    pub summary: String,
}

/// The first print of `[from, to)` `pct` % away from the last print before `base` (no older than 120 s).
pub(crate) fn first_away(t: &[i64], p: &[i64], base: i64, to: i64, pct: i64) -> Option<i64> {
    let k = t.partition_point(|&x| x < base);
    let at = k.checked_sub(1)?;
    let (&t0, &p0) = (t.get(at)?, p.get(at)?);
    if base - t0 > BOTH_MS || p0 <= 0 {
        return None;
    }
    t.iter()
        .zip(p)
        .skip(k)
        .take_while(|(&x, _)| x < to)
        .find(|(_, &q)| (q - p0).abs() * 100 >= p0 * pct)
        .map(|(&x, _)| x)
}

#[derive(Clone, Copy)]
struct Pair {
    notice: usize,
    /// ms from the stamp to 1 % away, within 600 s
    after: Option<i64>,
    /// the same minutes a day before or after
    other: [Option<Option<i64>>; 2],
    /// from the stamp, searched from 120 s before it: 1 % and 3 %
    around: [Option<i64>; 2],
}

fn coin_pairs(tape: &mut CoinTape, days: &BTreeSet<i64>, release: i64, notice: usize) -> Pair {
    let read = |tape: &mut CoinTape, at: i64| {
        let from = at - 2 * BOTH_MS;
        tape.slice(from, at + REACH_MS, from)
    };
    let s = read(tape, release);
    let after = first_away(&s.t, &s.pe8, release, release + REACH_MS, 1).map(|t| t - release);
    let around = [1, 3].map(|pct| {
        first_away(&s.t, &s.pe8, release - BOTH_MS, release + BOTH_MS, pct).map(|t| t - release)
    });
    let other = [-1, 1].map(|d| {
        let at = release + d * DAY_MS;
        days.contains(&at.div_euclid(DAY_MS)).then(|| {
            let s = read(tape, at);
            first_away(&s.t, &s.pe8, at, at + REACH_MS, 1).map(|t| t - at)
        })
    });
    Pair {
        notice,
        after,
        other,
        around,
    }
}

/// The value at `permille` of the sorted list.
fn quantile(v: &[i64], permille: usize) -> String {
    v.get(v.len().saturating_sub(1) * permille / 1000)
        .map_or_else(|| "-".into(), ToString::to_string)
}

/// One row: the kind's notices, each by its fastest coin.
fn row(out: &mut String, kind: &str, within: i64, fastest: &BTreeMap<usize, Option<i64>>) {
    let mut reached: Vec<i64> = fastest
        .values()
        .filter_map(|x| x.filter(|&ms| ms < within))
        .collect();
    reached.sort_unstable();
    let ahead = ORDERS_MS.map(|o| reached.iter().filter(|&&ms| ms > o).count());
    let _ = writeln!(
        out,
        "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        within / SEC,
        fastest.len(),
        reached.len(),
        quantile(&reached, 500),
        quantile(&reached, 100),
        ahead[0],
        ahead[1],
        ahead[2]
    );
}

pub fn run(
    notices: &[Notice],
    days: &BTreeMap<String, BTreeSet<i64>>,
    root: &Path,
    threads: usize,
) -> Out {
    let mut jobs: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, n) in notices.iter().enumerate() {
        for coin in n.named.iter().filter(|c| trading(days, c, n.release)) {
            jobs.entry(coin).or_default().push(i);
        }
    }
    let jobs: Vec<(&str, Vec<usize>)> = jobs.into_iter().collect();
    let step = threads.max(1);
    let read: Vec<(&str, Pair)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..step)
            .map(|w| {
                let jobs = &jobs;
                scope.spawn(move || {
                    let mut out = Vec::new();
                    for (coin, list) in jobs.iter().skip(w).step_by(step) {
                        let mut tape =
                            CoinTape::with_last_day(root, coin, crate::nextwall::LAST_DAY);
                        let have = days.get(*coin).cloned().unwrap_or_default();
                        for &i in list {
                            let Some(n) = notices.get(i) else { continue };
                            out.push((*coin, coin_pairs(&mut tape, &have, n.release, i)));
                        }
                    }
                    out
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    tables(notices, &read)
}

fn faster(a: &mut Option<i64>, b: Option<i64>) {
    *a = match (*a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    };
}

fn tables(notices: &[Notice], read: &[(&str, Pair)]) -> Out {
    let mut speed = String::from("kind\twithin_s\tnotices\treached_1pct\tmedian_ms\tfastest_tenth_ms\tahead_of_order_4ms\tahead_100ms\tahead_1s\n");
    let kinds: BTreeSet<&str> = notices.iter().map(|n| n.kind).collect();
    for (cut, title_only) in [("named", false), ("title", true)] {
        for kind in std::iter::once(None).chain(kinds.iter().copied().map(Some)) {
            let mut fastest: BTreeMap<usize, Option<i64>> = BTreeMap::new();
            let mut other: BTreeMap<usize, Option<i64>> = BTreeMap::new();
            for (coin, p) in read {
                let Some(n) = notices.get(p.notice) else {
                    continue;
                };
                if kind.is_some_and(|k| k != n.kind) || title_only && !n.in_title.contains(*coin) {
                    continue;
                }
                faster(fastest.entry(p.notice).or_default(), p.after);
                for (day, got) in p.other.iter().enumerate() {
                    if let Some(got) = got {
                        faster(other.entry(2 * p.notice + day).or_default(), *got);
                    }
                }
            }
            if fastest.is_empty() {
                continue;
            }
            let k = kind.unwrap_or("all");
            for within in [60 * SEC, REACH_MS] {
                row(&mut speed, &format!("{cut}:{k}"), within, &fastest);
                row(&mut speed, &format!("{cut}:{k}:other_days"), within, &other);
            }
        }
    }
    let mut stamp =
        String::from("release_utc\tms\tcoin\tkind\tfirst_1pct_ms\tfirst_3pct_ms\ttitle\n");
    let mut offsets: [Vec<i64>; 2] = [Vec::new(), Vec::new()];
    let mut compared = 0;
    for (coin, p) in read {
        let Some(n) = notices.get(p.notice) else {
            continue;
        };
        if !CLEAR.contains(&n.kind) || !n.in_title.contains(*coin) {
            continue;
        }
        compared += 1;
        let show = |x: Option<i64>| x.map_or_else(|| "-".into(), |x| x.to_string());
        let _ = writeln!(
            stamp,
            "{}\t{}\t{coin}\t{}\t{}\t{}\t{}",
            utc(n.release),
            n.release % SEC,
            n.kind,
            show(p.around[0]),
            show(p.around[1]),
            n.title
        );
        for (all, got) in offsets.iter_mut().zip(p.around) {
            all.extend(got);
        }
    }
    let mut summary = format!("clearest pairs compared (spot listing / delisting / tag, coin in the title): {compared}; first print away from the price of stamp - 120 s, within +-120 s\n");
    for (pct, v) in [1, 3].into_iter().zip(&mut offsets) {
        v.sort_unstable();
        let before = v.iter().filter(|&&ms| ms < 0).count();
        let _ = writeln!(
            summary,
            "{pct} %: moved {}, before the stamp {before}, at or after {}; ms p10 {} median {} p90 {}",
            v.len(),
            v.len() - before,
            quantile(v, 100),
            quantile(v, 500),
            quantile(v, 900)
        );
    }
    Out {
        speed,
        stamp,
        summary,
    }
}
