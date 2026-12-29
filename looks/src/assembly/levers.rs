//! H-620 part 3: levers on version 4 that are known before the send, each beside the same cuts dealt to lots at random.
//! A lever gives each lot a share of its size; the draws permute those shares among a grid's lots. The history a lot is judged by is
//! the coin's lots the list admits, closed before its order, whether the deposit or the lever took them or not.

use std::collections::HashMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::exits::{cells, measure, pick, side, M, MEASURES, SIDES, SIREN};
use super::extras::Extra;
use super::read::{Cell, Range};
use super::rows::{dealt, prepare, Prep, Row, CAP};
use super::Args;
use crate::riskset::money::GRIDS;

const DRAWS: usize = 2_000;
/// The share a cut lot keeps.
const KEEPS: [(f64, &str); 3] = [(0.5, "half"), (0.25, "quarter"), (0.0, "none")];

#[derive(Clone, Copy)]
pub(super) enum Lever {
    /// after `n` stops with no win between, on the coin (and side), until a win (`bigger`: or a larger stick)
    Stops {
        n: u32,
        by_side: bool,
        bigger: bool,
        keep: f64,
    },
    /// the coin's last `n` closed lots summing below zero
    Last { n: usize, keep: f64 },
    /// the coin's open risk not above `times` the median lot's
    Open { times: f64, fit: bool },
}

fn levers() -> Vec<(String, Lever)> {
    let mut out = Vec::new();
    for bigger in [true, false] {
        for by_side in [true, false] {
            for n in [2, 3] {
                for (keep, word) in KEEPS {
                    let key = if by_side { "coin+side" } else { "coin" };
                    let until = if bigger { "win or bigger stick" } else { "win" };
                    out.push((
                        format!("after {n} stops on {key}: {word} until {until}"),
                        Lever::Stops {
                            n,
                            by_side,
                            bigger,
                            keep,
                        },
                    ));
                }
            }
        }
    }
    for n in [5, 10] {
        for (keep, word) in KEEPS {
            out.push((
                format!("coin's last {n} below zero: {word}"),
                Lever::Last { n, keep },
            ));
        }
    }
    for times in [1.0, 2.0, 3.0] {
        for (fit, word) in [(false, "drop"), (true, "cut to fit")] {
            out.push((
                format!("open risk a coin to {times} lots: {word}"),
                Lever::Open { times, fit },
            ));
        }
    }
    out
}

/// What the levers ask of one lot.
pub(super) struct Fact {
    grid: u32,
    coin: String,
    sd: i8,
    send: i64,
    t_in: i64,
    t_out: i64,
    stopped: bool,
    /// its result as a share of its size
    net: f64,
    stick: f64,
    /// $ lost at the stop
    risk: f64,
}

pub(super) fn facts(cell: &Cell, prep: &[Prep]) -> Vec<Fact> {
    prep.iter()
        .map(|p| {
            let one = dealt(std::slice::from_ref(p), 1.0);
            let net = one.first().map_or(p.lot.net, |t| t.pnl / t.size);
            Fact {
                grid: p.lot.grid,
                coin: p.lot.coin.clone(),
                sd: p.lot.sd,
                send: p.lot.t_arrive,
                t_in: p.lot.t_in,
                t_out: p.lot.t_out,
                stopped: cell.study.cases.meta.get(p.at).is_some_and(|m| m.how == 4),
                net,
                stick: cell.extras.get(p.at).map_or(0.0, |x: &Extra| x.stick),
                risk: p.size.min(CAP) * p.lot.stop_share(),
            }
        })
        .collect()
}

#[derive(Default)]
struct Past {
    /// stops with no win between, and the last one's stick
    stops: u32,
    stick: f64,
    /// the closed lots' results, shares
    nets: Vec<f64>,
    /// (the exit's time, $ at risk) of lots the lever let through
    open: Vec<(i64, f64)>,
}

/// The share of its size each lot keeps.
pub(super) fn shares(facts: &[Fact], lever: Lever, median: f64) -> Vec<f64> {
    let mut out = vec![1.0; facts.len()];
    for grid in GRIDS {
        let mut order: Vec<usize> = (0..facts.len())
            .filter(|&i| facts.get(i).is_some_and(|f| f.grid == grid))
            .collect();
        order.sort_by_key(|&i| facts.get(i).map_or((0, 0), |f| (f.send, f.t_in)));
        let by_side = !matches!(
            lever,
            Lever::Stops { by_side: false, .. } | Lever::Last { .. } | Lever::Open { .. }
        );
        let mut past: HashMap<(&str, i8), Past> = HashMap::new();
        // sent and not yet closed: (the exit's time, the lot)
        let mut waiting: Vec<(i64, usize)> = Vec::new();
        for &i in &order {
            let Some(f) = facts.get(i) else {
                continue;
            };
            waiting.sort_unstable();
            let closed = waiting.partition_point(|w| w.0 <= f.send);
            for (_, j) in waiting.drain(..closed) {
                let Some(g) = facts.get(j) else {
                    continue;
                };
                let key = (g.coin.as_str(), if by_side { g.sd } else { 0 });
                let p = past.entry(key).or_default();
                if g.stopped {
                    p.stops += 1;
                    p.stick = g.stick;
                } else if g.net > 0.0 {
                    p.stops = 0;
                }
                p.nets.push(g.net);
            }
            let p = past
                .entry((f.coin.as_str(), if by_side { f.sd } else { 0 }))
                .or_default();
            let share = match lever {
                Lever::Stops {
                    n, bigger, keep, ..
                } => {
                    if bigger && p.stops >= n && f.stick > p.stick {
                        p.stops = 0;
                    }
                    if p.stops >= n {
                        keep
                    } else {
                        1.0
                    }
                }
                Lever::Last { n, keep } => {
                    let from = p.nets.len().saturating_sub(n);
                    let last = p.nets.get(from..).unwrap_or_default();
                    if last.len() >= 3 && last.iter().sum::<f64>() < 0.0 {
                        keep
                    } else {
                        1.0
                    }
                }
                Lever::Open { times, fit } => {
                    p.open.retain(|o| o.0 > f.t_in);
                    let held: f64 = p.open.iter().map(|o| o.1).sum();
                    let room = times * median - held;
                    let share = if f.risk <= room + 1e-9 {
                        1.0
                    } else if fit && room > 0.0 {
                        room / f.risk
                    } else {
                        0.0
                    };
                    if share > 0.0 {
                        p.open.push((f.t_out, f.risk * share));
                    }
                    share
                }
            };
            if let Some(x) = out.get_mut(i) {
                *x = share;
            }
            waiting.push((f.t_out, i));
        }
    }
    out
}

/// The version's lots at their shares, a lot of none left out.
pub(super) fn cut(prep: &[Prep], shares: &[f64]) -> Vec<Prep> {
    prep.iter()
        .zip(shares)
        .filter(|(_, &s)| s > 0.0)
        .map(|(p, &s)| Prep {
            at: p.at,
            line: p.line,
            stick: p.stick,
            lot: p.lot.clone(),
            size: p.size.min(CAP) * s,
            take: p.take.clone(),
        })
        .collect()
}

pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn below(&mut self, n: usize) -> usize {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33;
        usize::try_from(x).unwrap_or(0) % n.max(1)
    }
}

/// The shares permuted among each grid's lots.
fn mixed(facts: &[Fact], shares: &[f64], rng: &mut Rng) -> Vec<f64> {
    let mut out = shares.to_vec();
    for grid in GRIDS {
        let at: Vec<usize> = (0..facts.len())
            .filter(|&i| facts.get(i).is_some_and(|f| f.grid == grid))
            .collect();
        for k in (1..at.len()).rev() {
            if let (Some(&a), Some(&b)) = (at.get(k), at.get(rng.below(k + 1))) {
                out.swap(a, b);
            }
        }
    }
    out
}

/// Where the row stands among the draws: the share of draws with a fall not above the row's, $ and risk/reward not under it,
/// and the draws' medians.
pub(super) struct Among {
    pub(super) fall_under: f64,
    pub(super) usd_over: f64,
    pub(super) rr_over: f64,
    pub(super) fall_mid: f64,
    pub(super) usd_mid: f64,
    pub(super) rr_mid: f64,
}

pub(super) fn among(row: &M, draws: &[M]) -> Among {
    let n = f64::from(u32::try_from(draws.len().max(1)).unwrap_or(1));
    let share = |f: &dyn Fn(&M) -> bool| {
        f64::from(u32::try_from(draws.iter().filter(|x| f(x)).count()).unwrap_or(0)) / n
    };
    let mid = |f: fn(&M) -> f64| {
        let mut v: Vec<f64> = draws.iter().map(f).collect();
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
    };
    Among {
        fall_under: share(&|x| x.fall <= row.fall),
        usd_over: share(&|x| x.usd >= row.usd),
        rr_over: share(&|x| x.rr >= row.rr),
        fall_mid: mid(|x| x.fall),
        usd_mid: mid(|x| x.usd),
        rr_mid: mid(|x| x.rr),
    }
}

fn draws(
    cell: &Cell,
    prep: &[Prep],
    facts: &[Fact],
    own: &[f64],
    threads: usize,
    count: usize,
) -> Result<Vec<M>> {
    let threads = threads.max(1);
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    (w..count)
                        .step_by(threads)
                        .map(|d| {
                            let seed = u64::try_from(d).unwrap_or(0) + 1;
                            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                            let v = cut(prep, &mixed(facts, own, &mut rng));
                            measure(cell, &dealt(&v, 1.0))
                        })
                        .collect::<Vec<M>>()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow::anyhow!("a draw failed")))
            .collect::<Result<Vec<_>>>()
            .map(|v| v.concat())
    })
}

pub(super) fn median_risk(facts: &[Fact]) -> f64 {
    let mut v: Vec<f64> = facts.iter().map(|f| f.risk).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// The levers' tables; back: the lever picked on each range, with its name.
pub(super) fn write(a: &Args, ranges: &[Range], version: &Row) -> Result<Vec<(String, Lever)>> {
    let list = levers();
    let mut tsv = format!(
        "range\tflight\trow\tside\t{MEASURES}\tsiren_usd\tsiren_fall_pct\tcut_lots\tdraw_fall_under\tdraw_usd_over\tdraw_rr_over\tdraw_fall_mid\tdraw_usd_mid\tdraw_rr_mid\n"
    );
    let mut said = String::new();
    // (range, the version's own, every lever's, its place among the draws)
    let mut reads: Vec<(M, Vec<M>, Vec<Among>)> = Vec::new();
    let first = a.flights.first().copied().unwrap_or(4);
    for &flight in &a.flights {
        for r in ranges {
            let cell = r
                .cell(flight, version.near, false)
                .with_context(|| format!("{}: no cell at {flight} ms", r.name))?;
            let prep = prepare(cell, version, false);
            let facts = facts(cell, &prep);
            let median = median_risk(&facts);
            let own = measure(cell, &dealt(&prep, 1.0));
            println!(
                "{} {flight} ms: {} lots of the version, median risk {median:.2} $",
                r.name,
                prep.len()
            );
            let (mut rows_m, mut places) = (Vec::new(), Vec::new());
            for (name, lever) in &list {
                let s = shares(&facts, *lever, median);
                let v = cut(&prep, &s);
                let trades = dealt(&v, 1.0);
                let m = measure(cell, &trades);
                let siren: Vec<_> = trades
                    .iter()
                    .filter(|t| t.l.coin == SIREN)
                    .cloned()
                    .collect();
                let sm = measure(cell, &siren);
                let count =
                    f64::from(u32::try_from(s.iter().filter(|&&x| x < 1.0).count()).unwrap_or(0))
                        / 4.0;
                // the draws are read at the first flight alone
                let place = if flight == first {
                    let count = if a.few_lever_draws { 2 } else { DRAWS };
                    Some(among(
                        &m,
                        &draws(cell, &prep, &facts, &s, a.threads, count)?,
                    ))
                } else {
                    None
                };
                for (sd, side_name) in SIDES {
                    let _ = write!(
                        tsv,
                        "{}\t{flight}\t{name}\t{side_name}\t{}\t{:.2}\t{:.2}\t{count:.1}",
                        r.name,
                        cells(&measure(cell, &side(&trades, sd))),
                        sm.usd,
                        sm.fall
                    );
                    if let Some(p) = place.as_ref().filter(|_| sd == 0) {
                        let _ = write!(
                            tsv,
                            "\t{:.3}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.3}",
                            p.fall_under, p.usd_over, p.rr_over, p.fall_mid, p.usd_mid, p.rr_mid
                        );
                    }
                    tsv.push('\n');
                }
                rows_m.push(m);
                places.extend(place);
            }
            if flight == first {
                reads.push((own, rows_m, places));
            }
        }
    }
    let mut picked = Vec::new();
    for (i, (r, (own, rows_m, _))) in ranges.iter().zip(&reads).enumerate() {
        let best = pick(own, rows_m);
        let name = list.get(best).map_or("", |x| x.0.as_str());
        let _ = writeln!(said, "picked on {}: `{name}`", r.name);
        picked.extend(list.get(best).cloned());
        for (j, (other, (own, rows_m, places))) in ranges.iter().zip(&reads).enumerate() {
            let (m, p) = (
                rows_m.get(best).context("row")?,
                places.get(best).context("place")?,
            );
            let how = if i == j { "picked here" } else { "read" };
            let _ = writeln!(
                said,
                "  {} ({how}): version 4 {}\n    the lever {}\n    draws: fall not above the row's {:.3}, $ over it {:.3}; medians fall {:.2} $ {:.2} rr {:.3}",
                other.name,
                cells(own),
                cells(m),
                p.fall_under,
                p.usd_over,
                p.fall_mid,
                p.usd_mid,
                p.rr_mid
            );
        }
    }
    std::fs::write(a.out.join("levers.tsv"), tsv)?;
    std::fs::write(a.out.join("lever-picks.txt"), said)?;
    Ok(picked)
}
