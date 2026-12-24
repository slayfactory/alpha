//! The stick of a lot from raw prints, the critic's rows of it, and the hand check.

use super::{f, grid, Id, Lot, BIG, DROPPED, SMALL};
use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The last day the tape is read: 18 December 2026.
const LAST_DAY: i64 = 20_805;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stick {
    /// the last print that stood under a tenth of the threshold (or 1 s before the blow print)
    pub t_quiet: i64,
    /// the first and last print of the stick's side up to the send; 0 without one
    pub t_first: i64,
    pub t_last: i64,
    pub prints: usize,
    pub usd: f64,
    /// the farthest way beyond the reference up to the send, a share
    pub way: f64,
}

struct Prints {
    t: Vec<i64>,
    p: Vec<f64>,
    usd: Vec<f64>,
    bm: Vec<bool>,
}

fn prints(tape: &mut CoinTape, a: i64, b: i64) -> Prints {
    let (s, usd, bm) = tape.slice_usd_bm(a, b, a);
    Prints {
        p: s.pe8.iter().map(|&p| f(p) / 1e8).collect(),
        t: s.t,
        usd,
        bm,
    }
}

fn stick_of(tape: &mut CoinTape, l: &Lot) -> Option<Stick> {
    let (o, send, sd) = (&l.order, l.send(), l.id.3);
    let threshold = if l.id.0 == SMALL { 0.03 } else { 0.05 };
    let up = -f64::from(sd);
    let way = |p: f64| up * (p - o.reference) / o.reference;
    let s = prints(tape, o.t_blow - 2_000, send.max(o.t_blow + 1_000) + 1);
    // the blow print: the first beyond the threshold
    let from = s.t.partition_point(|&t| t < o.t_blow);
    let reach = (from..s.t.len()).find(|&k| {
        s.p.get(k).is_some_and(|&p| way(p) >= threshold - 1e-9)
            && s.t.get(k).is_some_and(|&t| t <= o.t_blow + 1_000)
    })?;
    let quiet = (0..reach)
        .rev()
        .find(|&k| s.p.get(k).is_some_and(|&p| way(p) < 0.1 * threshold));
    let (start, t_quiet) = match quiet {
        Some(k) => (k + 1, *s.t.get(k)?),
        None => (
            s.t.partition_point(|&t| t < o.t_blow - 1_000),
            o.t_blow - 1_000,
        ),
    };
    let end = s.t.partition_point(|&t| t <= send).max(start);
    let mut out = Stick {
        t_quiet,
        t_first: 0,
        t_last: 0,
        prints: 0,
        usd: 0.0,
        way: 0.0,
    };
    for k in start..end {
        let (Some(&t), Some(&p), Some(&usd), Some(&bm)) =
            (s.t.get(k), s.p.get(k), s.usd.get(k), s.bm.get(k))
        else {
            continue;
        };
        out.way = out.way.max(way(p));
        // the taker goes the stick's way: a fall is sold into a resting buyer (`bm`)
        if bm != (sd > 0) {
            continue;
        }
        if out.prints == 0 {
            out.t_first = t;
        }
        out.t_last = t;
        out.prints += 1;
        out.usd += usd;
    }
    Some(out)
}

/// Every lot's stick, coins shared among the threads.
pub(super) fn all(tape: &Path, lots: &[Lot], threads: usize) -> Result<Vec<Option<Stick>>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(l.coin()).or_default().push(i);
    }
    let coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let threads = threads.max(1);
    let mut out = vec![None; lots.len()];
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (coin, ix) in coins.iter().skip(w).step_by(threads) {
                        let mut t = CoinTape::with_last_day(tape, coin, LAST_DAY);
                        let mut ix = ix.clone();
                        ix.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.send()));
                        for i in ix {
                            if let Some(l) = lots.get(i) {
                                got.push((i, stick_of(&mut t, l)));
                            }
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    for (i, s) in parts.into_iter().flatten() {
        if let Some(o) = out.get_mut(i) {
            *o = s;
        }
    }
    Ok(out)
}

/// The critic's rows (`tape.tsv`).
pub(super) fn read_rows(path: &Path) -> Result<HashMap<Id, Stick>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell", "grid", "coin", "sd", "send", "t_quiet", "t_first", "t_last", "prints", "usd",
            "way",
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, send, t_quiet, t_first, t_last, prints, usd, way] =
            tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if !(cell == SMALL || cell == BIG) || coin == DROPPED {
            continue;
        }
        out.insert(
            (
                cell,
                grid(phase)?,
                coin.to_string(),
                tsv::parse(sd)?,
                tsv::parse(send)?,
            ),
            Stick {
                t_quiet: tsv::parse(t_quiet)?,
                t_first: tsv::parse(t_first)?,
                t_last: tsv::parse(t_last)?,
                prints: tsv::parse(prints)?,
                usd: tsv::parse(usd)?,
                way: tsv::parse::<f64>(way)? / 100.0,
            },
        );
    }
    Ok(out)
}

/// (cell, grid, coin, side, fill) -> the stop's width, %
pub(super) fn stop_widths(runs: &[PathBuf]) -> Result<HashMap<Id, f64>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "r_pct"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_in, r_pct] = tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if cell == SMALL || cell == BIG {
                out.insert(
                    (
                        cell,
                        grid(phase)?,
                        coin.to_string(),
                        tsv::parse(sd)?,
                        tsv::parse(t_in)?,
                    ),
                    tsv::parse(r_pct)?,
                );
            }
        }
    }
    Ok(out)
}

/// One lot by hand: the stick, its ten largest milliseconds, the stop and the first print beyond it within 1 s of the fill.
pub(super) fn hand(out: &mut String, root: &Path, l: &Lot, r_pct: f64) {
    let mut tape = CoinTape::with_last_day(root, l.coin(), LAST_DAY);
    let (sd, t_fill) = (l.id.3, l.order.t_fill);
    let Some(s) = l.stick else { return };
    let q = prints(&mut tape, s.t_quiet, t_fill + 1_001);
    let fill_at = q.t.partition_point(|&t| t < t_fill);
    let stop = l.p_in * (1.0 - f64::from(sd) * r_pct / 100.0);
    let beyond = (fill_at..q.t.len()).find(|&k| {
        q.p.get(k)
            .is_some_and(|&p| f64::from(sd) * (p - stop) <= 0.0)
    });
    let crossed = beyond
        .and_then(|k| q.t.get(k).zip(q.p.get(k)))
        .filter(|(&t, _)| t - t_fill <= 1_000);
    let _ = writeln!(
        out,
        "## {} sd={} cell={} grid={} send={}\nstart: last quiet print {} ms before the send, first of the stick {} ms, last {} ms; {} prints of the stick's side, $ {:.0}\nreference {} | blow {:.3} % | fill {} ms after the send, entry {} | stop {stop:.8} ({r_pct} %)\nstop within 1 s: walk {} | prints {}",
        l.coin(),
        sd,
        l.id.0,
        l.id.1,
        l.send(),
        l.send() - s.t_quiet,
        l.send() - s.t_first,
        l.send() - s.t_last,
        s.prints,
        s.usd,
        l.order.reference,
        l.order.blow,
        t_fill - l.send(),
        l.p_in,
        if l.stopped(1_000) { "yes" } else { "no" },
        crossed.map_or_else(
            || "no print beyond the stop".to_string(),
            |(t, p)| format!("first beyond the stop {} ms after the fill at {p}", t - t_fill)
        ),
    );
    // the last quiet print, counted again: the stick is what comes after it, its own millisecond included
    let threshold = if l.id.0 == SMALL { 0.03 } else { 0.05 };
    let way = |p: f64| -f64::from(sd) * (p - l.order.reference) / l.order.reference;
    let quiet = (0..q.t.len()).rev().find(|&k| {
        q.t.get(k).is_some_and(|&t| t == s.t_quiet)
            && q.p.get(k).is_some_and(|&p| way(p) < 0.1 * threshold)
    });
    if let Some((k, &p)) = quiet.and_then(|k| q.p.get(k).map(|p| (k, p))) {
        let _ =
            writeln!(
            out,
            "quiet print {p}: {:.3} % of the way (threshold {:.0} %), {} prints of its ms after it",
            100.0 * way(p),
            100.0 * threshold,
            q.t.iter().skip(k + 1).take_while(|&&t| t == s.t_quiet).count()
        );
    }
    let mine: Vec<usize> = (quiet.map_or(0, |k| k + 1)..q.t.len())
        .filter(|&k| {
            q.t.get(k).is_some_and(|&t| t <= l.send())
                && q.bm.get(k).is_some_and(|&b| b == (sd > 0))
        })
        .collect();
    let shown: Vec<usize> = if mine.len() <= 8 {
        mine.clone()
    } else {
        mine.iter()
            .take(4)
            .chain(mine.iter().skip(mine.len() - 4))
            .copied()
            .collect()
    };
    out.push_str("  ms before the send, price, $\n");
    for k in shown {
        if let (Some(&t), Some(&p), Some(&usd)) = (q.t.get(k), q.p.get(k), q.usd.get(k)) {
            let _ = writeln!(out, "  {:>6} {p} {usd:.0}", l.send() - t);
        }
    }
    let _ = writeln!(
        out,
        "  sum of the {} prints between: $ {:.0}",
        mine.len(),
        mine.iter().filter_map(|&k| q.usd.get(k)).sum::<f64>()
    );
}
