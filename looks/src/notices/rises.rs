//! Item 4: the largest rises of the 79 days - a coin's day from a low to a later high - and the notices beside them.

use super::{utc, Notice};
use crate::nextwall::{DAY_MS, LAST_DAY};
use alpha::wickentry::tape::CoinTape;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// rows of the table; a coin's day on the list by name is shown beside them
const TOP: usize = 10;
const NAMED: (&str, &str) = ("POWERUSDT", "2026-12-07");

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rise {
    /// % from the low to the later high
    pub pct: f64,
    pub low: i64,
    pub high: i64,
}

/// The largest rise from a print to a later one.
pub fn run_up(t: &[i64], p: &[i64]) -> Rise {
    let mut best = Rise::default();
    let mut low: Option<(i64, i64)> = None;
    for (&t, &p) in t.iter().zip(p).filter(|(_, &p)| p > 0) {
        match low {
            Some((at, floor)) if p >= floor => {
                #[allow(clippy::cast_precision_loss)]
                let pct = (p as f64 / floor as f64 - 1.0) * 100.0;
                if pct > best.pct {
                    best = Rise {
                        pct,
                        low: at,
                        high: t,
                    };
                }
            }
            _ => low = Some((t, p)),
        }
    }
    best
}

fn days_of(tape: &mut CoinTape, days: &BTreeSet<i64>) -> Vec<Rise> {
    days.iter()
        .map(|&d| {
            let from = d * DAY_MS;
            let s = tape.slice(from, from + DAY_MS, from);
            run_up(&s.t, &s.pe8)
        })
        .collect()
}

/// Every coin-day's largest rise, the largest first.
fn all(days: &BTreeMap<String, BTreeSet<i64>>, root: &Path, threads: usize) -> Vec<(String, Rise)> {
    let coins: Vec<(&String, &BTreeSet<i64>)> = days.iter().collect();
    let step = threads.max(1);
    let mut out: Vec<(String, Rise)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..step)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut out = Vec::new();
                    for (coin, have) in coins.iter().skip(w).step_by(step) {
                        let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
                        out.extend(
                            days_of(&mut tape, have)
                                .into_iter()
                                .map(|r| ((*coin).clone(), r)),
                        );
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
    out.sort_by(|a, b| b.1.pct.total_cmp(&a.1.pct).then_with(|| a.0.cmp(&b.0)));
    out
}

/// The notice naming the coin stamped last before the low, and the first one between the low and the high.
fn beside(notices: &[Notice], coin: &str, r: Rise) -> [String; 4] {
    let before = notices
        .iter()
        .rev()
        .find(|n| n.release <= r.low && n.named.contains(coin));
    let during = notices
        .iter()
        .find(|n| n.release > r.low && n.release <= r.high && n.named.contains(coin));
    let show = |n: Option<&Notice>| {
        n.map_or_else(
            || [String::from("-"), String::from("-")],
            |n| {
                [
                    (r.low - n.release).to_string(),
                    format!("{}: {}", n.kind, n.title),
                ]
            },
        )
    };
    let [before_ms, before_title] = show(before);
    let [during_ms, during_title] = show(during);
    [before_ms, before_title, during_ms, during_title]
}

pub fn table(
    notices: &[Notice],
    days: &BTreeMap<String, BTreeSet<i64>>,
    root: &Path,
    threads: usize,
) -> String {
    let ranked = all(days, root, threads);
    let mut out = format!(
        "# {} coin-days; a rise = a day's low to a later high of the same day, prints\nrank\tcoin\tpct\tlow_utc\thigh_utc\tms_from_stamp_to_low\tlast_notice_before_the_low\tms_from_stamp_to_low_of_one_during\tnotice_during_the_rise\n",
        ranked.len()
    );
    for (i, (coin, r)) in ranked.iter().enumerate() {
        let named = coin == NAMED.0 && utc(r.low).starts_with(NAMED.1);
        if i >= TOP && !named {
            continue;
        }
        let _ = writeln!(
            out,
            "{}\t{coin}\t{:+.1}\t{}\t{}\t{}",
            i + 1,
            r.pct,
            utc(r.low),
            utc(r.high),
            beside(notices, coin, *r).join("\t")
        );
    }
    out
}
