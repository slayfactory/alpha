//! Item 6: the named rows under bands by 3-day blocks and by coins, without the three coins that carry them, and without the two
//! episodes; the clean stick's $ a trade against the others'.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::books::{at_fall, book, Spec, Take, SIDES};
use super::tables::{levers, live_falls, take_spec, turns, Mark};
use super::turns::{clean, MAIN};
use super::Read;
use crate::fastturn::attack::Rng;
use crate::fastturn::load::Cases;
use crate::fastturn::money::{self, count, Pick, SETS};
use crate::riskset::money::{Span, Trade};

const DRAWS: usize = 4_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

/// The sticks of 23.10 19:55 - 24.10 01:30 and of 5 December, GMT+4, as UTC ms.
pub fn episodes(t: i64) -> bool {
    // days since 1970: 23.10.2026 = 20 749, 4.12.2026 = 20 791
    let at = |day: i64, ms: i64| day * DAY + ms;
    let evening = at(20_749, 15 * HOUR + 55 * 60_000)..at(20_749, 21 * HOUR + 30 * 60_000);
    let december = at(20_791, 20 * HOUR)..at(20_792, 20 * HOUR);
    evening.contains(&t) || december.contains(&t)
}

fn span(c: &Cases) -> Span {
    money::span(c)
}

/// (2.5 %, 97.5 %) of `f` over the keys drawn again with replacement.
pub fn drawn<const N: usize>(sums: &[[f64; N]], f: impl Fn(&[f64; N]) -> f64) -> (f64, f64) {
    let mut rng = Rng::new(7);
    let mut v: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let mut total = [0.0; N];
            for _ in 0..sums.len() {
                if let Some(one) = sums.get(rng.below(sums.len())) {
                    for (t, x) in total.iter_mut().zip(one) {
                        *t += x;
                    }
                }
            }
            f(&total)
        })
        .filter(|x| x.is_finite())
        .collect();
    v.sort_by(f64::total_cmp);
    let q = |pm: usize| {
        v.get(v.len().saturating_sub(1) * pm / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (q(25), q(975))
}

fn key_of(c: &Cases, t: &Trade<'_>, by_coin: bool) -> String {
    if by_coin {
        t.l.coin.clone()
    } else {
        (span(c).day(t.l.t_in) / 3).to_string()
    }
}

/// $ of the row less the base by block or coin.
pub fn diffs(c: &Cases, row: &[Trade<'_>], base: &[Trade<'_>], by_coin: bool) -> Vec<[f64; 1]> {
    let mut out: BTreeMap<String, [f64; 1]> = BTreeMap::new();
    for (v, sign) in [(row, 1.0), (base, -1.0)] {
        for t in v {
            out.entry(key_of(c, t, by_coin)).or_default()[0] += sign * t.pnl / 4.0;
        }
    }
    out.into_values().collect()
}

/// The three coins that carry the most of (row - base).
pub fn carriers(row: &[Trade<'_>], base: &[Trade<'_>]) -> BTreeSet<String> {
    let mut by: BTreeMap<String, f64> = BTreeMap::new();
    for (v, sign) in [(row, 1.0), (base, -1.0)] {
        for t in v {
            *by.entry(t.l.coin.clone()).or_default() += sign * t.pnl / 4.0;
        }
    }
    let mut v: Vec<(String, f64)> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(3).map(|x| x.0).collect()
}

/// The named rows: the two levers and the two takes.
/// A test of a lot or a trade that takes it out of a row.
type Gone<'a, T> = Box<dyn Fn(T) -> bool + 'a>;

fn named(c: &Cases, read: &[Read], mark: Mark) -> Vec<(String, Spec)> {
    let mut out: Vec<(String, Spec)> = levers(c, read, mark)
        .into_iter()
        .filter(|(n, _)| {
            n == "clean2x_saw0.5x" || n == "clean2x" || n == "saw0.5x" || n == "clean_only"
        })
        .collect();
    for (name, level) in [("take_sawed_edge", 0), ("take_sawed_half_way", 1)] {
        let take = Take {
            level,
            stand: super::PAGE,
            share: 1.0,
        };
        out.push((name.to_string(), take_spec(c, read, take, 0)));
    }
    out
}

fn without(spec: &Spec, n: usize, gone: impl Fn(usize) -> bool) -> Spec {
    let mut out = spec.clone();
    out.keep = (0..n)
        .map(|i| spec.keep.get(i) == Some(&true) && !gone(i))
        .collect();
    out
}

pub fn table(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(
        "set\trow\tat\tcut\tdiff_usd\tblock_lo\tblock_hi\tcoin_lo\tcoin_hi\tdiff_fall\tcoins_out\n",
    );
    let n = c.lots.len();
    let falls = live_falls(c);
    let live_spec = Spec::live(n);
    let coin = |i: usize| c.lots.get(i).map_or("", |l| l.coin.as_str()).to_string();
    for (k, &(set, set_name)) in SETS.iter().enumerate() {
        let target = falls.get(&k).copied().unwrap_or(f64::NAN);
        for (name, spec) in named(c, read, MAIN) {
            for scaled in [false, true] {
                let factor = if scaled {
                    at_fall(c, read, set, &spec, target).0
                } else {
                    1.0
                };
                let live = book(c, read, set, &live_spec, 1.0);
                let row = book(c, read, set, &spec, factor);
                let three = carriers(&row, &live);
                let cuts: [(&str, Gone<'_, usize>); 3] = [
                    ("whole", Box::new(|_| false)),
                    ("without_3_coins", Box::new(|i| three.contains(&coin(i)))),
                    (
                        "without_2_episodes",
                        Box::new(|i| c.lots.get(i).is_some_and(|l| episodes(l.t_in))),
                    ),
                ];
                for (cut, gone) in cuts {
                    let live = book(c, read, set, &without(&live_spec, n, &gone), 1.0);
                    let row = book(c, read, set, &without(&spec, n, &gone), factor);
                    let (a, b) = (money::stats(c, &row), money::stats(c, &live));
                    let blocks = drawn(&diffs(c, &row, &live, false), |t| t[0]);
                    let coins = drawn(&diffs(c, &row, &live, true), |t| t[0]);
                    let _ = writeln!(
                        out,
                        "{set_name}\t{name}\t{}\t{cut}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}",
                        if scaled { "live_fall" } else { "as_is" },
                        a.usd - b.usd,
                        blocks.0,
                        blocks.1,
                        coins.0,
                        coins.1,
                        a.fall - b.fall,
                        if cut == "without_3_coins" {
                            three.iter().cloned().collect::<Vec<_>>().join(",")
                        } else {
                            String::new()
                        }
                    );
                }
            }
        }
    }
    out
}

/// The clean stick's $ a trade less the others', in the live book: bands, and without its three best coins and the episodes.
pub fn marks(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(
        "set\tside\tcut\tclean_trades\tclean_usd_a_trade\trest_usd_a_trade\tdiff\tblock_lo\tblock_hi\tcoin_lo\tcoin_hi\n",
    );
    let is_clean = |t: &Trade<'_>| c.of(t.l).is_some_and(|i| clean(turns(read, i, MAIN)));
    for &(set, set_name) in &SETS {
        let live = money::book(c, &Pick::LIVE, set);
        for (sd, side_name) in SIDES {
            let mine = super::books::side(&live, sd);
            let mut best: BTreeMap<&str, f64> = BTreeMap::new();
            for t in mine.iter().filter(|t| is_clean(t)) {
                *best.entry(t.l.coin.as_str()).or_default() += t.pnl;
            }
            let mut best: Vec<(&str, f64)> = best.into_iter().collect();
            best.sort_by(|a, b| b.1.total_cmp(&a.1));
            let three: BTreeSet<&str> = best.iter().take(3).map(|x| x.0).collect();
            let cuts: [(&str, Gone<'_, &Trade<'_>>); 3] = [
                ("whole", Box::new(|_| false)),
                (
                    "without_3_coins",
                    Box::new(|t| three.contains(t.l.coin.as_str())),
                ),
                ("without_2_episodes", Box::new(|t| episodes(t.l.t_in))),
            ];
            for (cut, gone) in cuts {
                let kept: Vec<&Trade<'_>> = mine.iter().filter(|t| !gone(t)).collect();
                let sums = |by_coin: bool| -> Vec<[f64; 4]> {
                    let mut by: BTreeMap<String, [f64; 4]> = BTreeMap::new();
                    for t in &kept {
                        let at = if is_clean(t) { 0 } else { 2 };
                        let cell = by.entry(key_of(c, t, by_coin)).or_default();
                        if let Some(x) = cell.get_mut(at) {
                            *x += t.pnl;
                        }
                        if let Some(x) = cell.get_mut(at + 1) {
                            *x += 1.0;
                        }
                    }
                    by.into_values().collect()
                };
                let diff = |t: &[f64; 4]| t[0] / t[1] - t[2] / t[3];
                let mut all = [0.0; 4];
                for one in sums(false) {
                    for (a, x) in all.iter_mut().zip(one) {
                        *a += x;
                    }
                }
                let blocks = drawn(&sums(false), diff);
                let coins = drawn(&sums(true), diff);
                let _ = writeln!(
                    out,
                    "{set_name}\t{side_name}\t{cut}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                    all[1] / count(4),
                    all[0] / all[1],
                    all[2] / all[3],
                    diff(&all),
                    blocks.0,
                    blocks.1,
                    coins.0,
                    coins.1
                );
            }
        }
    }
    out
}
