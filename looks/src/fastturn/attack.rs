//! The attack on the cut (item 4) and the reading of why (item 5). «Slow» = the bounce later than `CUT` ms after the 5 % print.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use anyhow::{anyhow, Result};

use super::load::{Cases, Meta};
use super::money::{self, count, in_set, Pick, Set, Stats, R_USD, SETS};
use super::{label, CUT, XS};

const DAY_MS: i64 = 86_400_000;
const BOOT: usize = 4_000;

/// A generator of the draws, fixed by its seed (xorshift).
#[derive(Clone, Copy)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    /// A number under `n` (0 when `n` is 0).
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let n = u64::try_from(n.max(1)).unwrap_or(1);
        usize::try_from(self.0 % n).unwrap_or(0)
    }
}

/// $ of a lot as stored (before the deposit), in R.
fn r_of(c: &Cases, i: usize) -> f64 {
    c.lots.get(i).map_or(0.0, |l| l.size * l.net / R_USD)
}

fn lots_of(c: &Cases, set: Set) -> Vec<usize> {
    (0..c.lots.len()).filter(|&i| in_set(c, i, set)).collect()
}

/// The 3-day block of a lot's fill, from the first day, days from 20:00 UTC.
pub fn block(c: &Cases, i: usize) -> usize {
    let d = c.lots.get(i).map_or(0, |l| money::span(c).day(l.t_in));
    d / 3
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / count(v.len())
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// Lots and mean R by the delay of the bounce, the deposit not yet dealt.
pub fn delays(c: &Cases) -> String {
    let mut out = String::from("set\tfrom_ms\tto_ms\tlots\tr\tusd\n");
    let edges = [0, 2, 5, 10, 20, 50, 100, 300, i64::MAX];
    for (set, name) in SETS {
        for w in edges.windows(2) {
            let [a, z] = [w.first().copied(), w.get(1).copied()].map(Option::unwrap_or_default);
            let v: Vec<f64> = lots_of(c, set)
                .into_iter()
                .filter(|&i| c.meta.get(i).is_some_and(|m| m.delay >= a && m.delay < z))
                .map(|i| r_of(c, i))
                .collect();
            let _ = writeln!(
                out,
                "{name}\t{a}\t{}\t{:.2}\t{:.3}\t{:.1}",
                if z == i64::MAX { -1 } else { z },
                count(v.len()) / 4.0,
                mean(&v),
                v.iter().sum::<f64>() * R_USD / 4.0,
            );
        }
    }
    out
}

/// (sum of R slow, lots slow, sum of R fast, lots fast) of one stratum.
type Cell = [f64; 4];

/// Slow less fast inside the strata that hold both, weighted by n_s n_f / (n_s + n_f); beside it each side's mean at those
/// weights: (diff, slow, fast, strata, lots).
pub fn within<'a>(cells: impl Iterator<Item = &'a Cell>) -> (f64, f64, f64, usize, f64) {
    let (mut w_all, mut slow, mut fast, mut strata, mut lots) = (0.0, 0.0, 0.0, 0, 0.0);
    for &[rs, ns, rf, nf] in cells {
        if ns <= 0.0 || nf <= 0.0 {
            continue;
        }
        let w = ns * nf / (ns + nf);
        w_all += w;
        slow += w * rs / ns;
        fast += w * rf / nf;
        strata += 1;
        lots += ns + nf;
    }
    (
        (slow - fast) / w_all,
        slow / w_all,
        fast / w_all,
        strata,
        lots,
    )
}

pub(super) fn size_bin(pct: f64) -> &'static str {
    if pct < 5.5 {
        "5-5.5"
    } else if pct < 6.5 {
        "5.5-6.5"
    } else if pct < 8.0 {
        "6.5-8"
    } else {
        "8+"
    }
}

fn volume_bin(v: Option<f64>) -> &'static str {
    match v {
        None => "unknown",
        Some(v) if v < 5e6 => "under 5 M",
        Some(v) if v < 20e6 => "5-20 M",
        Some(v) if v < 70e6 => "20-70 M",
        Some(v) if v < 850e6 => "70-850 M",
        Some(_) => "850 M+",
    }
}

fn pre_bin(ms: i64) -> &'static str {
    if ms < 30 {
        "under 30 ms"
    } else if ms < 100 {
        "30-100 ms"
    } else if ms < 300 {
        "100-300 ms"
    } else {
        "300 ms+"
    }
}

fn group(c: &Cases, i: usize, by: &str) -> String {
    let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
        return String::new();
    };
    let day = m.t_blow.div_euclid(DAY_MS);
    match by {
        "coin" => l.coin.clone(),
        "day" => day.to_string(),
        "coin_day" => format!("{} {day}", l.coin),
        "stick_size" => size_bin(m.blow_pct).to_string(),
        "day_volume" => volume_bin(m.vol).to_string(),
        "first_or_repeated" => m.repeated.to_string(),
        "move_before_5" => pre_bin(m.pre).to_string(),
        "side" => l.sd.to_string(),
        _ => String::new(),
    }
}

/// Item 4a: slow less fast inside each grouping, the band by 3-day blocks drawn again.
pub fn strata(c: &Cases) -> String {
    let mut out =
        String::from("set\tinside\tstrata\tlots\tr_slow\tr_fast\tdiff\tdiff2_5\tdiff97_5\n");
    for (set, name) in SETS {
        let lots = lots_of(c, set);
        for by in [
            "nothing",
            "coin",
            "day",
            "coin_day",
            "stick_size",
            "day_volume",
            "first_or_repeated",
            "move_before_5",
            "side",
        ] {
            // block -> stratum -> the cell
            let mut blocks: BTreeMap<usize, BTreeMap<String, Cell>> = BTreeMap::new();
            for &i in &lots {
                let cell = blocks
                    .entry(block(c, i))
                    .or_default()
                    .entry(group(c, i, by))
                    .or_default();
                let slow = c.meta.get(i).is_some_and(|m| m.delay > CUT);
                let [rs, ns, rf, nf] = cell;
                if slow {
                    *rs += r_of(c, i);
                    *ns += 1.0;
                } else {
                    *rf += r_of(c, i);
                    *nf += 1.0;
                }
            }
            let blocks: Vec<BTreeMap<String, Cell>> = blocks.into_values().collect();
            let sum = |order: &[usize]| {
                let mut all: BTreeMap<&str, Cell> = BTreeMap::new();
                for b in order.iter().filter_map(|&k| blocks.get(k)) {
                    for (s, cell) in b {
                        for (a, x) in all.entry(s.as_str()).or_default().iter_mut().zip(cell) {
                            *a += x;
                        }
                    }
                }
                within(all.values())
            };
            let order: Vec<usize> = (0..blocks.len()).collect();
            let (diff, slow, fast, strata, used) = sum(&order);
            let mut rng = Rng::new(1);
            let mut drawn: Vec<f64> = (0..BOOT)
                .map(|_| {
                    let order: Vec<usize> =
                        (0..blocks.len()).map(|_| rng.below(blocks.len())).collect();
                    sum(&order).0
                })
                .filter(|x| x.is_finite())
                .collect();
            drawn.sort_by(f64::total_cmp);
            let q = |pm: usize| {
                drawn
                    .get(drawn.len().saturating_sub(1) * pm / 1000)
                    .copied()
                    .unwrap_or(f64::NAN)
            };
            let _ = writeln!(
                out,
                "{name}\t{by}\t{strata}\t{:.2}\t{slow:.3}\t{fast:.3}\t{diff:.3}\t{:.3}\t{:.3}",
                used / 4.0,
                q(25),
                q(975),
            );
        }
    }
    out
}

/// The delay of the bounce beside the move before the 5 %: lots and mean R.
pub fn cross(c: &Cases) -> String {
    let mut out = String::from("set\tmove_before_5\tbounce\tlots\tr\n");
    for (set, name) in SETS {
        let mut by: BTreeMap<(usize, &str, bool), Vec<f64>> = BTreeMap::new();
        for i in lots_of(c, set) {
            let Some(m) = c.meta.get(i) else { continue };
            let order = [30, 100, 300].iter().filter(|&&e| m.pre >= e).count();
            by.entry((order, pre_bin(m.pre), m.delay > CUT))
                .or_default()
                .push(r_of(c, i));
        }
        for ((_, pre, slow), v) in by {
            let _ = writeln!(
                out,
                "{name}\t{pre}\t{}\t{:.2}\t{:.3}",
                if slow { "slow" } else { "fast" },
                count(v.len()) / 4.0,
                mean(&v),
            );
        }
    }
    out
}

fn sides(c: &Cases, set: Set) -> [(&'static str, Vec<usize>); 2] {
    let (slow, fast): (Vec<usize>, Vec<usize>) = lots_of(c, set)
        .into_iter()
        .partition(|&i| c.meta.get(i).is_some_and(|m| m.delay > CUT));
    [("fast", fast), ("slow", slow)]
}

fn metas<'a>(c: &'a Cases, v: &[usize]) -> Vec<&'a Meta> {
    v.iter().filter_map(|&i| c.meta.get(i)).collect()
}

fn share(v: &[&Meta], f: impl Fn(&Meta) -> bool) -> f64 {
    100.0 * count(v.iter().filter(|m| f(m)).count()) / count(v.len().max(1))
}

/// Item 5: what a lot does after its fill.
pub fn after(c: &Cases) -> String {
    let mut out = String::from("set\tbounce\tlots\tr\tbest_median\tbest_mean\tworst_median\tworst_mean\tpast_stop_1s\tpast_stop_10s\n");
    for (set, name) in SETS {
        for (side, v) in sides(c, set) {
            let m = metas(c, &v);
            let best: Vec<f64> = m.iter().map(|m| m.mfe).collect();
            // the runs store the worst excursion with its sign against us
            let worst: Vec<f64> = m.iter().map(|m| m.mae).collect();
            let r: Vec<f64> = v.iter().map(|&i| r_of(c, i)).collect();
            let _ = writeln!(
                out,
                "{name}\t{side}\t{:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{:.1}",
                count(v.len()) / 4.0,
                mean(&r),
                median(best.clone()),
                mean(&best),
                median(worst.clone()),
                mean(&worst),
                share(&m, |m| m.past1),
                share(&m, |m| m.past10),
            );
        }
    }
    out
}

/// Item 4d: how the exits come — at once or slowly.
pub fn exits(c: &Cases) -> String {
    let mut out = String::from("set\tbounce\tlots\tstop\tmacd\tother\tstop_held_median_ms\tstop_10ms\tstop_100ms\tstop_1s\tstop_10s\tr_stopped\tr_not\n");
    for (set, name) in SETS {
        for (side, v) in sides(c, set) {
            let m = metas(c, &v);
            let held = |i: usize| c.lots.get(i).map_or(0, |l| l.t_out - l.t_in);
            let stopped: Vec<usize> = v
                .iter()
                .copied()
                .filter(|&i| c.meta.get(i).is_some_and(|m| m.how == 4))
                .collect();
            let rest: Vec<f64> = v
                .iter()
                .filter(|&&i| c.meta.get(i).is_some_and(|m| m.how != 4))
                .map(|&i| r_of(c, i))
                .collect();
            let within = |ms: i64| {
                100.0 * count(stopped.iter().filter(|&&i| held(i) <= ms).count())
                    / count(v.len().max(1))
            };
            let at = median(
                stopped
                    .iter()
                    .map(|&i| f64::from(u32::try_from(held(i)).unwrap_or(u32::MAX)))
                    .collect(),
            );
            let lost: Vec<f64> = stopped.iter().map(|&i| r_of(c, i)).collect();
            let _ = writeln!(
                out,
                "{name}\t{side}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{at:.0}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.3}\t{:.3}",
                count(v.len()) / 4.0,
                share(&m, |m| m.how == 4),
                share(&m, |m| m.how == 30),
                share(&m, |m| m.how != 4 && m.how != 30),
                within(10),
                within(100),
                within(1_000),
                within(10_000),
                mean(&lost),
                mean(&rest),
            );
        }
    }
    out
}

/// A measure a cut is chosen by.
pub type Measure = (&'static str, fn(&Stats) -> f64);

fn per_fall(s: &Stats) -> f64 {
    s.usd / s.fall
}

/// The book of a cut on a part of the lots, the deposit dealt over that part alone.
pub fn on_part(c: &Cases, part: &[usize], pick: &Pick) -> Stats {
    let keep = part
        .iter()
        .copied()
        .filter(|&i| c.meta.get(i).is_some_and(|m| pick.keeps(m)));
    money::stats(c, &money::deal(c, pick, keep))
}

/// Item 4c: the cut chosen on the even (or odd) 3-day blocks, read on the other half.
pub fn halves(c: &Cases) -> String {
    let mut out = String::from("set\tby\tchosen_on\tx\tusd\tfall\tminus\ttrades\tr\tnone_usd\tnone_fall\tnone_minus\tnone_r\n");
    for (set, name) in SETS {
        let (even, odd): (Vec<usize>, Vec<usize>) = lots_of(c, set)
            .into_iter()
            .partition(|&i| block(c, i).is_multiple_of(2));
        for (on, train, test) in [("even", &even, &odd), ("odd", &odd, &even)] {
            let measures: [Measure; 2] = [("usd_over_fall", per_fall), ("usd", |s| s.usd)];
            for (by, f) in measures {
                let cut = |x| Pick { x, ..Pick::LIVE };
                let x = XS
                    .iter()
                    .map(|&x| (x, f(&on_part(c, train, &cut(x)))))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .and_then(|(x, _)| x);
                let (s, n) = (on_part(c, test, &cut(x)), on_part(c, test, &Pick::LIVE));
                let _ = writeln!(
                    out,
                    "{name}\t{by}\t{on}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.3}\t{:.1}\t{:.1}\t{:.1}\t{:.3}",
                    label(x),
                    s.usd,
                    s.fall,
                    s.minus,
                    s.trades,
                    s.r(),
                    n.usd,
                    n.fall,
                    n.minus,
                    n.r(),
                );
            }
        }
    }
    out
}

/// What a draw is judged by: $, the fall, $ over the fall, the minuses, R a trade.
fn judged(s: &Stats) -> [f64; 5] {
    [s.usd, s.fall, per_fall(s), s.minus, s.r()]
}

const JUDGED: [&str; 5] = ["usd", "fall", "usd_over_fall", "minus", "r"];

/// The lots a draw leaves: `drop` of them by chance, one by one or whole sticks.
pub fn dropped(c: &Cases, lots: &[usize], drop: usize, sticks: bool, rng: &mut Rng) -> Vec<usize> {
    if sticks {
        let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for &i in lots {
            by.entry(c.meta.get(i).map_or(0, |m| m.stick))
                .or_default()
                .push(i);
        }
        let mut all: Vec<Vec<usize>> = by.into_values().collect();
        let mut gone = BTreeSet::new();
        while gone.len() < drop && !all.is_empty() {
            let stick = all.swap_remove(rng.below(all.len()));
            // the last stick goes only if that leaves the count nearer
            if gone.len() + stick.len() > drop
                && gone.len() + stick.len() - drop > drop - gone.len()
            {
                break;
            }
            gone.extend(stick);
        }
        lots.iter().copied().filter(|i| !gone.contains(i)).collect()
    } else {
        let mut v = lots.to_vec();
        for k in 0..drop.min(v.len()) {
            let j = k + rng.below(v.len() - k);
            v.swap(k, j);
        }
        let mut left: Vec<usize> = v.into_iter().skip(drop).collect();
        left.sort_unstable();
        left
    }
}

/// Item 4b: where the real cut stands among draws that drop as many lots by chance.
pub fn draws(c: &Cases, n: usize, threads: usize) -> Result<String> {
    let mut out = String::from("set\tx\tmode\tmeasure\treal\tp5\tp50\tp95\tbelow_real_pct\n");
    let threads = threads.max(1);
    for (set, name) in SETS {
        let lots = lots_of(c, set);
        for x in XS.iter().copied().flatten() {
            let keep: Vec<usize> = lots
                .iter()
                .copied()
                .filter(|&i| c.meta.get(i).is_some_and(|m| m.delay <= x))
                .collect();
            let drop = lots.len() - keep.len();
            let real = judged(&money::stats(
                c,
                &money::deal(c, &Pick::LIVE, keep.into_iter()),
            ));
            for (mode, sticks) in [("lots", false), ("sticks", true)] {
                let parts = std::thread::scope(|scope| {
                    let running: Vec<_> = (0..threads)
                        .map(|w| {
                            let lots = &lots;
                            scope.spawn(move || {
                                (w..n)
                                    .step_by(threads)
                                    .map(|k| {
                                        let mut rng = Rng::new(u64::try_from(k).unwrap_or(0));
                                        let left = dropped(c, lots, drop, sticks, &mut rng);
                                        let dealt = money::deal(c, &Pick::LIVE, left.into_iter());
                                        judged(&money::stats(c, &dealt))
                                    })
                                    .collect::<Vec<_>>()
                            })
                        })
                        .collect();
                    running
                        .into_iter()
                        .map(|j| j.join().map_err(|_| anyhow!("a drawer failed")))
                        .collect::<Result<Vec<_>>>()
                })?;
                let all: Vec<[f64; 5]> = parts.into_iter().flatten().collect();
                for (k, measure) in JUDGED.iter().enumerate() {
                    let at = real.get(k).copied().unwrap_or(f64::NAN);
                    let mut v: Vec<f64> = all.iter().filter_map(|d| d.get(k).copied()).collect();
                    v.sort_by(f64::total_cmp);
                    let q = |p: usize| {
                        v.get(v.len().saturating_sub(1) * p / 100)
                            .copied()
                            .unwrap_or(f64::NAN)
                    };
                    let below = 100.0 * count(v.iter().filter(|&&d| d < at).count())
                        / count(v.len().max(1));
                    let _ = writeln!(
                        out,
                        "{name}\t{x}\t{mode}\t{measure}\t{at:.3}\t{:.3}\t{:.3}\t{:.3}\t{below:.1}",
                        q(5),
                        q(50),
                        q(95),
                    );
                }
            }
        }
    }
    Ok(out)
}
