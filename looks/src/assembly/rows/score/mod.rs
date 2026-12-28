//! H-634 (`kb/task/TK-1125/one-score.md`): one score of all signs known at the send sizes version 4's orders.
//! Owner: «ну давай ещзе поищешь взлом для сокращения риска» · «меня интересует всегда просадка и риск ревард».

mod model;
mod signs;

use std::collections::BTreeMap;
use std::fmt::Write as _;

use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};
use chrono::{DateTime, Datelike};

use self::model::{against_shuffles, shuffle, spearman, Ridge, Sample, Trees};
use self::signs::{Signs, N, NAMES};
use super::super::read::{Cell, Range};
use super::super::{Args, Span, SCORE_CELL};
use super::second::{bad_case, draws};
use super::versions::{reward, third};
use super::{dealt, losing_run, prepare, Prep};
use crate::assembly::levers::{cut, Rng};
use crate::fastturn::money::stats;
use crate::riskset::money::Trade;

const DEPOSIT: f64 = 500.0;
/// The clip of a lot's R.
const CLIP: f64 = 3.0;
/// Shares by the thirds of the score, the lowest first.
const SHARES: [f64; 3] = [1.0 / 3.0, 2.0 / 3.0, 1.0];
const SHUFFLES: usize = 2_000;
const DEALS: usize = 2_000;
const EYE_DRAWS: usize = 200;
const EYE_DEALS: usize = 200;
const SIDES: [(i8, &str); 3] = [(0, "all"), (1, "long"), (-1, "short")];

fn count(n: usize) -> f64 {
    f64_from_i64(i64::try_from(n).unwrap_or(0))
}

/// A stick of one range: its sample, side, send and the lots (places in `prep`).
struct Stick {
    sample: Sample,
    sd: i8,
    lots: Vec<usize>,
}

/// One range: its cell, version 4's lots and their sticks.
struct Book<'a> {
    name: String,
    cell: &'a Cell,
    prep: Vec<Prep>,
    /// R of every lot, clipped
    r: Vec<f64>,
    sticks: Vec<Stick>,
}

fn month(t: i64) -> u32 {
    DateTime::from_timestamp_millis(t).map_or(0, |d| d.month())
}

fn version4<'a>(r: &'a Range) -> Result<(&'a Cell, Vec<Prep>)> {
    let row = third();
    let cell = r
        .cell(4, row.near, false)
        .with_context(|| format!("{}: no cell {SCORE_CELL}", r.name))?;
    Ok((cell, prepare(cell, &row, false)))
}

/// The gate before any score: version 4 with a third makes 4 608 $ on February - July and 1 477 $ on October - December.
fn gate(spans: &[Span], ranges: &[Range]) -> Result<()> {
    for (span, r) in spans.iter().zip(ranges) {
        let (cell, prep) = version4(r)?;
        let usd = stats(&cell.study.cases, &dealt(&prep, 1.0)).usd;
        let asked = match span.from.month() {
            2 => 4_608.0,
            10 => 1_477.0,
            _ => anyhow::bail!("{}: no gate for this range", r.name),
        };
        ensure!(
            (usd - asked).abs() < 0.6,
            "{}: version 4 makes {usd:.2} $, the page's {asked}",
            r.name
        );
        println!("gate\t{}\t{usd:.2}\tholds", r.name);
    }
    Ok(())
}

/// The sticks of a range's version-4 lots beside their signs.
fn book<'a>(r: &'a Range, stored: &signs::Stored) -> Result<Book<'a>> {
    let (cell, prep) = version4(r)?;
    let c = &cell.study.cases;
    let lot_r: Vec<f64> = prep
        .iter()
        .map(|p| {
            let one = dealt(std::slice::from_ref(p), 1.0);
            let net = one.first().map_or(p.lot.net, |t| t.pnl / t.size);
            (net / p.lot.stop_share()).clamp(-CLIP, CLIP)
        })
        .collect();
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, p) in prep.iter().enumerate() {
        by.entry(c.meta.get(p.at).context("meta")?.stick)
            .or_default()
            .push(i);
    }
    let mut sticks = Vec::with_capacity(by.len());
    for lots in by.into_values() {
        let mut first: Option<(i64, Signs, i8)> = None;
        for &i in &lots {
            let l = &prep.get(i).context("lot")?.lot;
            let key = (
                r.name.clone(),
                l.grid,
                l.coin.clone(),
                l.sd.signum(),
                l.t_in,
            );
            let &(send, x) = stored
                .get(&key)
                .with_context(|| format!("no signs for {key:?}"))?;
            if first.is_none_or(|f| send < f.0) {
                first = Some((send, x, l.sd.signum()));
            }
        }
        let (send, x, sd) = first.context("a stick without a lot")?;
        let r = lots.iter().filter_map(|&i| lot_r.get(i)).sum::<f64>() / count(lots.len());
        sticks.push(Stick {
            sample: Sample {
                x,
                r,
                month: month(send),
            },
            sd,
            lots,
        });
    }
    Ok(Book {
        name: r.name.clone(),
        cell,
        prep,
        r: lot_r,
        sticks,
    })
}

/// The lots' shares from the sticks'.
fn lot_shares(b: &Book<'_>, sticks: &[f64]) -> Vec<f64> {
    let mut out = vec![1.0; b.prep.len()];
    for (s, &share) in b.sticks.iter().zip(sticks) {
        for &i in &s.lots {
            if let Some(x) = out.get_mut(i) {
                *x = share;
            }
        }
    }
    out
}

fn dealt_at(prep: &[Prep], shares: &[f64]) -> Vec<Prep> {
    cut(prep, shares)
}

#[derive(Clone, Copy, Default)]
struct M {
    fall_pct: f64,
    rr: f64,
    usd: f64,
    bad: f64,
    per_bad: f64,
    won: f64,
    worst: f64,
    run: u32,
    trades: f64,
}

fn measure(cell: &Cell, v: &[Trade<'_>]) -> M {
    let c = &cell.study.cases;
    let s = stats(c, v);
    let bad = bad_case(v, c.first, c.days);
    M {
        fall_pct: 100.0 * s.fall / DEPOSIT,
        rr: reward(&v.iter().collect::<Vec<_>>()),
        usd: s.usd,
        bad,
        per_bad: s.usd / bad,
        won: s.won,
        worst: s.worst,
        run: losing_run(v),
        trades: s.trades,
    }
}

const COLUMNS: &str =
    "fall_pct\trr\tusd\tbad_usd\tbad_pct\tusd_per_bad\twon\tworst\tlosing_run\ttrades";

fn line(m: &M) -> String {
    format!(
        "{:.2}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.3}\t{:.1}\t{:.2}\t{}\t{:.2}",
        m.fall_pct,
        m.rr,
        m.usd,
        m.bad,
        100.0 * m.bad / DEPOSIT,
        m.per_bad,
        m.won,
        m.worst,
        m.run,
        m.trades
    )
}

/// The share of the paired redraws where `row`'s $ per $ of the largest fall is above `base`'s.
fn paired(cell: &Cell, row: &[Trade<'_>], base: &[Trade<'_>]) -> f64 {
    let c = &cell.study.cases;
    let (a, b) = (draws(row, c.first, c.days), draws(base, c.first, c.days));
    let ratio = |d: &(f64, f64)| {
        if d.1 > 0.0 {
            d.0 / d.1
        } else {
            f64::INFINITY
        }
    };
    let over = a
        .iter()
        .zip(&b)
        .filter(|(a, b)| ratio(a) > ratio(b))
        .count();
    count(over) / count(a.len()).max(1.0)
}

/// The sticks' shares permuted within each side.
fn mixed(b: &Book<'_>, shares: &[f64], rng: &mut Rng) -> Vec<f64> {
    let mut out = shares.to_vec();
    for side in [1_i8, -1] {
        let at: Vec<usize> = b
            .sticks
            .iter()
            .enumerate()
            .filter(|(_, s)| s.sd == side)
            .map(|(i, _)| i)
            .collect();
        let mut v: Vec<f64> = at.iter().filter_map(|&i| shares.get(i).copied()).collect();
        shuffle(&mut v, rng);
        for (&i, &x) in at.iter().zip(&v) {
            if let Some(o) = out.get_mut(i) {
                *o = x;
            }
        }
    }
    out
}

/// `$ per $ of bad case` of `n` random deals of the sticks' shares, beside each the whole row's measures.
fn deals(
    b: &Book<'_>,
    prep: &[Prep],
    shares: &[f64],
    n: usize,
    threads: usize,
    seed: u64,
) -> Vec<M> {
    let threads = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for k in (w..n).step_by(threads) {
                        let mut rng = Rng(seed
                            .wrapping_add(u64::try_from(k).unwrap_or(0))
                            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                            | 1);
                        let v = mixed(b, shares, &mut rng);
                        let cut = dealt_at(prep, &lot_shares(b, &v));
                        got.push(measure(b.cell, &dealt(&cut, 1.0)));
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .filter_map(|j| j.join().ok())
            .collect::<Vec<_>>()
    });
    parts.into_iter().flatten().collect()
}

fn share_under(all: &[M], value: f64) -> f64 {
    count(all.iter().filter(|m| m.per_bad < value).count()) / count(all.len()).max(1.0)
}

fn middle(mut v: Vec<f64>, at: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    let k = v.len() * at / 100;
    v.get(k.min(v.len().saturating_sub(1)))
        .copied()
        .unwrap_or(f64::NAN)
}

/// The medians of the random deals, and in `p95` the 95th percentile of their $ per $ of bad case.
fn medians(all: &[M]) -> (M, f64) {
    let of = |f: fn(&M) -> f64, at: usize| middle(all.iter().map(f).collect(), at);
    (
        M {
            fall_pct: of(|m| m.fall_pct, 50),
            rr: of(|m| m.rr, 50),
            usd: of(|m| m.usd, 50),
            bad: of(|m| m.bad, 50),
            per_bad: of(|m| m.per_bad, 50),
            won: of(|m| m.won, 50),
            worst: of(|m| m.worst, 50),
            run: all.first().map_or(0, |m| m.run),
            trades: all.first().map_or(0.0, |m| m.trades),
        },
        of(|m| m.per_bad, 95),
    )
}

// --- the check of the eye

/// How often of `EYE_DRAWS` planted worlds the stop rule and the size rule see the edge.
fn eye(books: &[Book<'_>], a: &Args) -> Result<String> {
    let mut out =
        String::from("range\tedge_r\tdraws\tstop_rule_sees\tsize_rule_sees\tmedian_rho\n");
    let mut kept_both = Vec::new();
    for edge in [0.2, 0.4] {
        let mut kept_per_range = Vec::new();
        for (bi, b) in books.iter().enumerate() {
            let results: Vec<(bool, bool, f64)> = {
                let threads = a.threads.max(1);
                let parts = std::thread::scope(|scope| {
                    let running: Vec<_> = (0..threads)
                        .map(|w| {
                            scope.spawn(move || {
                                let mut got = Vec::new();
                                for d in (w..EYE_DRAWS).step_by(threads) {
                                    got.push((d, planted(b, edge, d, bi)));
                                }
                                got
                            })
                        })
                        .collect();
                    running
                        .into_iter()
                        .filter_map(|j| j.join().ok())
                        .collect::<Vec<_>>()
                });
                let mut all: Vec<_> = parts.into_iter().flatten().collect();
                all.sort_by_key(|x| x.0);
                all.into_iter().map(|x| x.1).collect()
            };
            ensure!(results.len() == EYE_DRAWS, "a planted draw failed");
            let stop = results.iter().filter(|r| r.0).count();
            let size = results.iter().filter(|r| r.1).count();
            let rho = middle(results.iter().map(|r| r.2).collect(), 50);
            let _ = writeln!(
                out,
                "{}\t{edge}\t{EYE_DRAWS}\t{stop}\t{size}\t{rho:.4}",
                b.name
            );
            kept_per_range.push(results.iter().map(|r| r.1).collect::<Vec<_>>());
        }
        if let [x, y] = kept_per_range.as_slice() {
            let both = x.iter().zip(y).filter(|(a, b)| **a && **b).count();
            kept_both.push((edge, both));
        }
    }
    for (edge, both) in kept_both {
        let _ = writeln!(out, "both ranges\t{edge}\t{EYE_DRAWS}\t\t{both}\t");
    }
    Ok(out)
}

/// One planted world: random thirds of the sticks, the top +edge/2 R, the bottom -edge/2 R.
fn planted(b: &Book<'_>, edge: f64, d: usize, range: usize) -> (bool, bool, f64) {
    let mut rng = Rng((u64::try_from(d * 7 + range * 3 + 1).unwrap_or(1))
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        | 1);
    let n = b.sticks.len();
    let mut third_of = vec![0_usize; n];
    for side in [1_i8, -1] {
        let mut at: Vec<usize> = (0..n)
            .filter(|&i| b.sticks.get(i).is_some_and(|s| s.sd == side))
            .collect();
        shuffle(&mut at, &mut rng);
        let len = at.len().max(1);
        for (k, &i) in at.iter().enumerate() {
            if let Some(t) = third_of.get_mut(i) {
                *t = k * 3 / len;
            }
        }
    }
    let delta: Vec<f64> = third_of
        .iter()
        .map(|&t| edge / 2.0 * (f64_from_i64(i64::try_from(t).unwrap_or(1)) - 1.0))
        .collect();
    let mut prep: Vec<Prep> = cut(&b.prep, &vec![1.0; b.prep.len()]);
    for (s, &dr) in b.sticks.iter().zip(&delta) {
        for &i in &s.lots {
            if let Some(p) = prep.get_mut(i) {
                p.lot.net += dr * p.lot.stop_share();
            }
        }
    }
    // the stop rule: a score that orders the sticks by their thirds, random inside
    let score: Vec<f64> = third_of
        .iter()
        .map(|&t| f64_from_i64(i64::try_from(t).unwrap_or(0)) + count(rng.below(1_000_000)) / 1e6)
        .collect();
    let r: Vec<f64> = b
        .sticks
        .iter()
        .zip(&delta)
        .map(|(s, &d)| s.sample.r + d)
        .collect();
    let side: Vec<i8> = b.sticks.iter().map(|s| s.sd).collect();
    let (rho, pct) = against_shuffles(
        &score,
        &r,
        &side,
        SHUFFLES,
        7 + u64::try_from(d).unwrap_or(0),
    );
    // the size rule, with fewer random deals
    let shares: Vec<f64> = third_of
        .iter()
        .map(|&t| SHARES.get(t).copied().unwrap_or(1.0))
        .collect();
    let base = dealt(&prep, 1.0);
    let cut_prep = dealt_at(&prep, &lot_shares(b, &shares));
    let row = dealt(&cut_prep, 1.0);
    let (bm, m) = (measure(b.cell, &base), measure(b.cell, &row));
    let kept = m.rr >= bm.rr
        && paired(b.cell, &row, &base) >= 0.8
        && share_under(
            &deals(
                b,
                &prep,
                &shares,
                EYE_DEALS,
                1,
                991 + u64::try_from(d).unwrap_or(0),
            ),
            m.per_bad,
        ) >= 0.95;
    (pct >= 0.9, kept, rho)
}

// --- the score

struct Scored {
    /// the score of each reading stick
    score: Vec<f64>,
    share: Vec<f64>,
    /// third of the score (0 = lowest)
    third: Vec<usize>,
}

fn border(sorted: &[f64], k: usize) -> f64 {
    sorted
        .get(sorted.len() * k / 3)
        .copied()
        .unwrap_or(f64::INFINITY)
}

enum Kind {
    Ridge(Option<usize>),
    Trees,
}

/// Fit on `train`, a side its own, and the reading sticks' scores and shares by the training borders.
fn scored(
    train: &Book<'_>,
    test: &Book<'_>,
    kind: &Kind,
    weights: &mut String,
    head: &str,
) -> Scored {
    let n = test.sticks.len();
    let mut out = Scored {
        score: vec![0.0; n],
        share: vec![1.0; n],
        third: vec![2; n],
    };
    for side in [1_i8, -1] {
        let mine: Vec<&Sample> = train
            .sticks
            .iter()
            .filter(|s| s.sd == side)
            .map(|s| &s.sample)
            .collect();
        if mine.is_empty() {
            continue;
        }
        let score: Box<dyn Fn(&Signs) -> f64> = match kind {
            Kind::Ridge(drop) => {
                let m = Ridge::fit(&mine, *drop);
                if drop.is_none() {
                    let _ = write!(weights, "{head}\t{side}\t{}\t{:.5}", m.penalty, m.mean);
                    for w in m.w {
                        let _ = write!(weights, "\t{w:.5}");
                    }
                    weights.push('\n');
                }
                let d = *drop;
                Box::new(move |x| {
                    let mut x = *x;
                    if let Some(v) = d.and_then(|d| x.get_mut(d)) {
                        *v = None;
                    }
                    m.score(&x)
                })
            }
            Kind::Trees => {
                let m = Trees::fit(&mine);
                Box::new(move |x| m.score(x))
            }
        };
        let mut own: Vec<f64> = mine.iter().map(|s| score(&s.x)).collect();
        own.sort_by(f64::total_cmp);
        let (q1, q2) = (border(&own, 1), border(&own, 2));
        for (i, s) in test.sticks.iter().enumerate().filter(|(_, s)| s.sd == side) {
            let v = score(&s.sample.x);
            let third = if v <= q1 {
                0
            } else if v <= q2 {
                1
            } else {
                2
            };
            if let Some(x) = out.score.get_mut(i) {
                *x = v;
            }
            if let Some(x) = out.third.get_mut(i) {
                *x = third;
            }
            if let Some(x) = out.share.get_mut(i) {
                *x = SHARES.get(third).copied().unwrap_or(1.0);
            }
        }
    }
    out
}

/// Rank correlation of the score with R, all and a side, and its place among the shuffles.
fn correlation(out: &mut String, head: &str, b: &Book<'_>, s: &Scored) -> f64 {
    let r: Vec<f64> = b.sticks.iter().map(|x| x.sample.r).collect();
    let side: Vec<i8> = b.sticks.iter().map(|x| x.sd).collect();
    let (rho, pct) = against_shuffles(&s.score, &r, &side, SHUFFLES, 4_925);
    let _ = write!(
        out,
        "{head}\tall\t{}\t{rho:.4}\t{:.1}",
        b.sticks.len(),
        100.0 * pct
    );
    out.push('\n');
    for (sd, word) in [(1_i8, "long"), (-1, "short")] {
        let at: Vec<usize> = (0..b.sticks.len())
            .filter(|&i| side.get(i) == Some(&sd))
            .collect();
        let sc: Vec<f64> = at.iter().filter_map(|&i| s.score.get(i).copied()).collect();
        let rr: Vec<f64> = at.iter().filter_map(|&i| r.get(i).copied()).collect();
        let (rho, p) = against_shuffles(&sc, &rr, &vec![sd; at.len()], SHUFFLES, 4_925);
        let _ = writeln!(
            out,
            "{head}\t{word}\t{}\t{rho:.4}\t{:.1}",
            at.len(),
            100.0 * p
        );
    }
    pct
}

/// The rows of one reading range: version 4, the score, the flat share and the random deals, all, long and short.
struct Rows<'s> {
    table: &'s mut String,
    months: &'s mut String,
    verdict: &'s mut String,
}

fn side_of<'a>(v: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
    v.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

fn rows(o: &mut Rows<'_>, b: &Book<'_>, s: &Scored, label: &str, a: &Args) -> Result<()> {
    let base = dealt(&b.prep, 1.0);
    let lots = lot_shares(b, &s.share);
    let scored_prep = dealt_at(&b.prep, &lots);
    let row = dealt(&scored_prep, 1.0);
    let (mut sum, mut all) = (0.0, 0.0);
    for (p, &x) in b.prep.iter().zip(&lots) {
        sum += p.size.min(crate::assembly::rows::CAP) * x;
        all += p.size.min(crate::assembly::rows::CAP);
    }
    let flat_share = sum / all;
    let flat_prep = dealt_at(&b.prep, &vec![flat_share; b.prep.len()]);
    let flat = dealt(&flat_prep, 1.0);
    for (sd, side) in SIDES {
        for (name, v) in [
            ("version 4", &base),
            (label, &row),
            ("flat mean share", &flat),
        ] {
            let m = measure(b.cell, &side_of(v, sd));
            let _ = writeln!(o.table, "{}\t{name}\t{side}\t{}", b.name, line(&m));
        }
    }
    for (name, v) in [
        ("version 4", &base),
        (label, &row),
        ("flat mean share", &flat),
    ] {
        for (month, usd) in &stats(&b.cell.study.cases, v).months {
            let _ = writeln!(o.months, "{}\t{name}\t{}\t{usd:.2}", b.name, month % 100);
        }
    }
    let random = deals(b, &b.prep, &s.share, DEALS, a.threads, 1_125);
    ensure!(random.len() == DEALS, "a random deal failed");
    let (mid, p95) = medians(&random);
    let _ = writeln!(
        o.table,
        "{}\trandom deal, median\tall\t{}",
        b.name,
        line(&mid)
    );
    let (bm, m) = (measure(b.cell, &base), measure(b.cell, &row));
    let beats = paired(b.cell, &row, &base);
    let over = share_under(&random, m.per_bad);
    let _ = writeln!(
        o.verdict,
        "{}\t{label}\t{:.3}\t{:.3}\t{:.1}\t{:.1}\t{p95:.3}\t{:.3}\t{:.3}\t{:.3}\t{}",
        b.name,
        m.per_bad,
        bm.per_bad,
        100.0 * beats,
        100.0 * over,
        m.rr,
        bm.rr,
        flat_share,
        if beats >= 0.8 && over >= 0.95 && m.rr >= bm.rr {
            "passes"
        } else {
            "does not pass"
        }
    );
    Ok(())
}

/// The sticks by third of the score: how many, mean R, the share lost, and the median of every sign.
fn thirds(out: &mut String, b: &Book<'_>, s: &Scored, label: &str) {
    for (side, word) in SIDES {
        for t in 0..3 {
            let at: Vec<&Stick> = b
                .sticks
                .iter()
                .zip(&s.third)
                .filter(|(x, &y)| y == t && (side == 0 || x.sd == side))
                .map(|(x, _)| x)
                .collect();
            let n = count(at.len()).max(1.0);
            let r = at.iter().map(|x| x.sample.r).sum::<f64>() / n;
            let lost = count(at.iter().filter(|x| x.sample.r < 0.0).count()) / n;
            let _ = write!(
                out,
                "{}\t{label}\t{word}\t{}\t{}\t{r:.3}\t{:.1}",
                b.name,
                ["low", "mid", "top"].get(t).copied().unwrap_or(""),
                at.len(),
                100.0 * lost
            );
            for k in 0..N {
                let v: Vec<f64> = at
                    .iter()
                    .filter_map(|x| x.sample.x.get(k).copied().flatten())
                    .collect();
                if v.is_empty() {
                    out.push('\t');
                } else {
                    let _ = write!(out, "\t{:.4}", middle(v, 50));
                }
            }
            out.push('\n');
        }
    }
}

fn counts(books: &[Book<'_>]) -> String {
    let mut out = String::from("range\tside\tlots\tsticks\n");
    for b in books {
        for (sd, side) in SIDES {
            let s: Vec<&Stick> = b.sticks.iter().filter(|x| sd == 0 || x.sd == sd).collect();
            let lots: usize = s.iter().map(|x| x.lots.len()).sum();
            let _ = writeln!(out, "{}\t{side}\t{lots}\t{}", b.name, s.len());
        }
    }
    let _ = write!(out, "\nrange\tsign\tcovered_sticks_pct\n");
    for b in books {
        for (k, name) in NAMES.iter().enumerate() {
            let n = b
                .sticks
                .iter()
                .filter(|s| s.sample.x.get(k).copied().flatten().is_some())
                .count();
            let _ = writeln!(
                out,
                "{}\t{name}\t{:.1}",
                b.name,
                100.0 * count(n) / count(b.sticks.len()).max(1.0)
            );
        }
    }
    let _ = write!(out, "\nrange\trank correlation of the signs");
    for n in NAMES {
        let _ = write!(out, "\t{n}");
    }
    out.push('\n');
    for b in books {
        for (i, name) in NAMES.iter().enumerate() {
            let _ = write!(out, "{}\t{name}", b.name);
            for j in 0..N {
                let (x, y): (Vec<f64>, Vec<f64>) = b
                    .sticks
                    .iter()
                    .filter_map(|s| {
                        Some((
                            s.sample.x.get(i).copied().flatten()?,
                            s.sample.x.get(j).copied().flatten()?,
                        ))
                    })
                    .unzip();
                let _ = write!(out, "\t{:.2}", spearman(&x, &y));
            }
            out.push('\n');
        }
    }
    out
}

fn write(a: &Args, name: &str, head: &str, body: &str) -> Result<()> {
    let path = a.out.join(name);
    std::fs::write(&path, format!("{head}{body}")).with_context(|| path.display().to_string())
}

pub(in crate::assembly) fn run(
    a: &Args,
    stage: &str,
    spans: &[Span],
    ranges: &[Range],
) -> Result<()> {
    ensure!(
        ranges.len() == 2,
        "--score: February - July, then October - December"
    );
    let path = a.signs_file.as_ref().context("--signs-file")?;
    if stage == "signs" {
        let mut all = Vec::new();
        for (span, r) in spans.iter().zip(ranges) {
            let (cell, prep) = version4(r)?;
            let got = signs::compute(a, span, r, cell, &prep)?;
            println!("signs\t{}\tlots {} of {}", r.name, got.len(), prep.len());
            ensure!(got.len() == prep.len(), "a lot without signs");
            all.extend(got);
        }
        signs::write(path, &all)?;
    }
    let stored = signs::read(path)?;
    let books = ranges
        .iter()
        .map(|r| book(r, &stored))
        .collect::<Result<Vec<_>>>()?;
    match stage {
        "signs" => write(a, "count.tsv", "", &counts(&books)),
        "eye" => {
            gate(spans, ranges)?;
            let out = eye(&books, a)?;
            print!("{out}");
            write(a, "eye.tsv", "", &out)
        }
        _ => {
            gate(spans, ranges)?;
            read_score(a, &books)
        }
    }
}

fn read_score(a: &Args, books: &[Book<'_>]) -> Result<()> {
    let [first, second] = books else {
        anyhow::bail!("two ranges");
    };
    // (train, read)
    let ways = [(first, second), (second, first)];
    let mut corr = String::new();
    let mut weights = String::new();
    let mut pct = Vec::new();
    let mut ridge = Vec::new();
    for (train, test) in ways {
        let head = format!("ridge\ttrain {}\t{}", train.name, test.name);
        let s = scored(
            train,
            test,
            &Kind::Ridge(None),
            &mut weights,
            &format!("{}", test.name),
        );
        pct.push(correlation(&mut corr, &head, test, &s));
        ridge.push(s);
    }
    let stop = pct.iter().all(|&p| p < 0.9);
    let mut picks = format!(
        "stop rule: the score's rank correlation with R at {:.1} and {:.1} of 100 shuffles on the unread range (October - December, February - July): {}\n",
        100.0 * pct.first().copied().unwrap_or(0.0),
        100.0 * pct.get(1).copied().unwrap_or(0.0),
        if stop { "STOP, no $ rows" } else { "goes on" }
    );
    print!("{picks}");
    write(
        a,
        "corr.tsv",
        "model\ttrain\tread\tside\tsticks\trho\tshuffles_under_pct\n",
        &corr,
    )?;
    let mut head = String::from("read\tside\tpenalty\tmean_r");
    for n in NAMES {
        let _ = write!(head, "\t{n}");
    }
    head.push('\n');
    write(a, "weights.tsv", &head, &weights)?;
    if stop {
        return write(a, "picks.txt", "", &picks);
    }

    let (mut table, mut months, mut verdict, mut third) =
        (String::new(), String::new(), String::new(), String::new());
    let mut o = Rows {
        table: &mut table,
        months: &mut months,
        verdict: &mut verdict,
    };
    let mut tree_corr = String::new();
    let mut tree_w = String::new();
    for ((train, test), s) in ways.into_iter().zip(&ridge) {
        rows(&mut o, test, s, "score (ridge)", a)?;
        thirds(&mut third, test, s, "ridge");
        let t = scored(train, test, &Kind::Trees, &mut tree_w, "");
        let head = format!("trees\ttrain {}\t{}", train.name, test.name);
        correlation(&mut tree_corr, &head, test, &t);
        rows(&mut o, test, &t, "score (trees)", a)?;
        thirds(&mut third, test, &t, "trees");
    }
    write(
        a,
        "rows.tsv",
        &format!("range\trow\tside\t{COLUMNS}\n"),
        &table,
    )?;
    write(a, "months.tsv", "range\trow\tmonth\tusd\n", &months)?;
    write(
        a,
        "verdict.tsv",
        "range\trow\tusd_per_bad\tversion4_usd_per_bad\tpaired_over_pct\trandom_under_pct\trandom_p95\trr\tversion4_rr\tflat_share\tresult\n",
        &verdict,
    )?;
    write(
        a,
        "corr-trees.tsv",
        "model\ttrain\tread\tside\tsticks\trho\tshuffles_under_pct\n",
        &tree_corr,
    )?;
    let mut t_head = String::from("range\tmodel\tside\tthird\tsticks\tmean_r\tlost_pct");
    for n in NAMES {
        let _ = write!(t_head, "\tmedian_{n}");
    }
    t_head.push('\n');
    write(a, "thirds.tsv", &t_head, &third)?;

    // leave one sign out
    let mut loo = String::new();
    for k in 0..N {
        for (train, test) in ways {
            let mut none = String::new();
            let s = scored(train, test, &Kind::Ridge(Some(k)), &mut none, "");
            let r: Vec<f64> = test.sticks.iter().map(|x| x.sample.r).collect();
            let prep = dealt_at(&test.prep, &lot_shares(test, &s.share));
            let m = measure(test.cell, &dealt(&prep, 1.0));
            let _ = writeln!(
                loo,
                "{}\t{}\t{:.4}\t{}",
                NAMES.get(k).copied().unwrap_or(""),
                test.name,
                spearman(&s.score, &r),
                line(&m)
            );
        }
    }
    write(
        a,
        "loo.tsv",
        &format!("without\trange\trho\t{COLUMNS}\n"),
        &loo,
    )?;
    picks.push_str(&verdict);
    write(a, "picks.txt", "", &picks)
}
