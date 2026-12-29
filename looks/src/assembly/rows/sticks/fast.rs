//! H-633, «Are the fast fills real?» (`kb/task/TK-1125/small-sticks.md`): the stored lots with the fills of the first ms after
//! the arrival missed. A missed order is gone: it leaves the candidates and the deposit is dealt again, so its money, its coin and
//! side are free for what comes next. A stress of the entry: no threshold, life or coin is chosen from it.
//! Owner: «кажется что входы внутри этих 4мс это фейки» · «меня интересует всегда просадка и риск ревард».

use std::collections::HashMap;
use std::fmt::Write as _;

use anyhow::{ensure, Result};
use sitecount::brake::{Replay, LAUNCH};

use super::super::super::read::Cell;
use super::super::versions::third;
use super::super::{prepare, Prep, CAP};
use super::{bad_case, count, deal, orders, reward, s_lots, trades, Pair, Rng, DEPOSIT};
use crate::fastturn::money::stats;
use crate::riskset::money::{taking, Trade, GRIDS};

/// A fill this many ms after the arrival or less is a fast one.
const FAST: i64 = 4;
/// The draws of «every second fast winner missed», and of one point of the break-even.
const DRAWS_HALF: usize = 1_000;
const DRAWS_EVEN: usize = 200;
/// The break-even walks the share of missed fast winners in steps of 1 / `STEPS`.
const STEPS: usize = 20;
/// The sizes a lot can be sent at under the brake.
const SIZES: [f64; 3] = [1.0, 0.5, 0.25];

/// One order's lot at each size it can be sent at, and what the stress reads of it.
struct Cand<'a> {
    stick: bool,
    wait: i64,
    win: bool,
    at: [Trade<'a>; 3],
}

fn traded(p: &Prep, factor: f64) -> Trade<'_> {
    let size = p.size.min(CAP) * factor;
    match &p.take {
        Some((price, share, quals)) => taking(&p.lot, size, *price, *share, quals.iter().copied()),
        None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
    }
}

/// The candidates of a row in the order the deposit sees them: by grid, fill and coin, version 4 first on a tie.
fn cands<'a>(v4: &'a [Prep], sticks: &'a [Prep]) -> Vec<Cand<'a>> {
    let one = |p: &'a Prep, stick: bool| {
        let at = SIZES.map(|f| traded(p, f));
        Cand {
            stick,
            wait: p.lot.t_in - p.lot.t_arrive,
            win: at.first().is_some_and(|t| t.pnl > 0.0),
            at,
        }
    };
    let mut out: Vec<Cand<'a>> = v4
        .iter()
        .map(|p| one(p, false))
        .chain(sticks.iter().map(|p| one(p, true)))
        .collect();
    out.sort_by(|a, b| {
        let (a, b) = (a.at[0].l, b.at[0].l);
        (a.grid, a.t_in, &a.coin).cmp(&(b.grid, b.t_in, &b.coin))
    });
    out
}

/// `sticks::deal` over the candidates that are not missed, the launch brake replayed on the lots taken where asked: the size of
/// an order is set by what had closed at its own send.
fn dealt<'a>(cands: &[Cand<'a>], missed: &[bool], brake: bool) -> Vec<Trade<'a>> {
    let mut out = Vec::with_capacity(cands.len());
    let mut held: Vec<(i64, f64)> = Vec::new();
    // (coin, side) -> (the end of the open S lot, of the open lot of version 4)
    let mut open: HashMap<(&str, i8), (i64, i64)> = HashMap::new();
    let mut replay = Replay::new(LAUNCH);
    let mut grid = None;
    for (c, &gone) in cands.iter().zip(missed) {
        if gone {
            continue;
        }
        let l = c.at[0].l;
        if grid != Some(l.grid) {
            held.clear();
            open.clear();
            replay = Replay::new(LAUNCH);
            grid = Some(l.grid);
        }
        let share = if brake { replay.size(l.send()) } else { 1.0 };
        let [full, half, quarter] = &c.at;
        let trade = if share < 0.3 {
            quarter
        } else if share < 0.6 {
            half
        } else {
            full
        };
        held.retain(|h| h.0 > l.t_in);
        let (s_end, v_end) = open
            .get(&(l.coin.as_str(), l.sd))
            .copied()
            .unwrap_or((i64::MIN, i64::MIN));
        if s_end > l.t_in || (c.stick && v_end > l.t_in) {
            continue;
        }
        if held.iter().map(|h| h.1).sum::<f64>() + trade.size > DEPOSIT + 1e-9 {
            continue;
        }
        let end = trade.pieces.iter().map(|p| p.t).max().unwrap_or(l.t_out);
        let e = open
            .entry((l.coin.as_str(), l.sd))
            .or_insert((i64::MIN, i64::MIN));
        if c.stick {
            e.0 = e.0.max(end);
        } else {
            e.1 = e.1.max(end);
        }
        for p in &trade.pieces {
            held.push((p.t, p.freed));
            if brake {
                replay.piece(p.t, p.pnl, DEPOSIT);
            }
        }
        out.push(trade.clone());
    }
    out
}

/// The figures of one deal.
#[derive(Clone, Copy)]
struct Fig {
    fall: f64,
    reward: f64,
    usd: f64,
    lots: f64,
    per_bad: f64,
    bad: f64,
}

fn fig(p: &Pair<'_>, v: &[Trade<'_>]) -> Fig {
    let s = stats(&p.v4.study.cases, v);
    let bad = bad_case(v, p.first, p.days);
    Fig {
        fall: 100.0 * s.fall / DEPOSIT,
        reward: reward(v),
        usd: s.usd,
        lots: s.trades,
        per_bad: s.usd / bad.max(1e-9),
        bad: 100.0 * bad / DEPOSIT,
    }
}

/// The places of the fast winners, grid by grid.
fn fast_winners(cands: &[Cand<'_>]) -> [Vec<usize>; 4] {
    let mut out: [Vec<usize>; 4] = Default::default();
    for (i, c) in cands.iter().enumerate() {
        if c.wait <= FAST && c.win {
            if let Some(v) = GRIDS
                .iter()
                .position(|&g| g == c.at[0].l.grid)
                .and_then(|g| out.get_mut(g))
            {
                v.push(i);
            }
        }
    }
    out
}

/// `share` of each grid's fast winners, drawn at random: the missed candidates.
fn drawn(n: usize, winners: &[Vec<usize>; 4], share: f64, draw: usize) -> Vec<bool> {
    let mut rng = Rng::new(0x5eed_0000 + u64::try_from(draw).unwrap_or(0));
    let mut missed = vec![false; n];
    for grid in winners {
        let mut left = grid.clone();
        let take = (share * count(left.len())).round();
        let mut taken = 0.0;
        while taken < take && !left.is_empty() {
            let i = left.swap_remove(rng.below(left.len()));
            if let Some(m) = missed.get_mut(i) {
                *m = true;
            }
            taken += 1.0;
        }
    }
    missed
}

fn on_threads<T: Send>(threads: usize, n: usize, f: impl Fn(usize) -> T + Sync) -> Result<Vec<T>> {
    let threads = threads.max(1);
    let got: Vec<T> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let f = &f;
                scope.spawn(move || (w..n).step_by(threads).map(f).collect::<Vec<_>>())
            })
            .collect();
        running
            .into_iter()
            .flat_map(|j| j.join().unwrap_or_default())
            .collect()
    });
    ensure!(got.len() == n, "a draw failed");
    Ok(got)
}

/// The value at `q` of the sorted values of one figure.
fn at(figs: &[Fig], of: fn(&Fig) -> f64, q: usize) -> f64 {
    let mut v: Vec<f64> = figs.iter().map(of).collect();
    v.sort_by(f64::total_cmp);
    v.get((v.len() * q / 100).min(v.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0.0)
}

/// Each figure's value on its own at the middle, or at the bad one in twenty (a high fall and bad case, a low of the rest).
fn spread(figs: &[Fig], bad: bool) -> Fig {
    let (high, low) = if bad { (95, 5) } else { (50, 50) };
    Fig {
        fall: at(figs, |f| f.fall, high),
        reward: at(figs, |f| f.reward, low),
        usd: at(figs, |f| f.usd, low),
        lots: at(figs, |f| f.lots, 50),
        per_bad: at(figs, |f| f.per_bad, low),
        bad: at(figs, |f| f.bad, high),
    }
}

/// The share at which `left` (by step) first goes to `right` or under, between the steps by a straight line.
fn crossing(left: &[f64], right: &[f64]) -> String {
    let gap: Vec<f64> = left.iter().zip(right).map(|(a, b)| a - b).collect();
    match gap.iter().position(|&g| g <= 0.0) {
        None => "none".into(),
        Some(0) => "0".into(),
        Some(k) => {
            let (before, here) = (gap.get(k - 1).copied(), gap.get(k).copied());
            let (before, here) = (before.unwrap_or(0.0), here.unwrap_or(0.0));
            let step = count(k - 1) + before / (before - here).max(1e-12);
            format!("{:.0}", 100.0 * step / count(STEPS))
        }
    }
}

/// The lots of a deal by the ms of their fill: how many, how often they win and what they earn.
fn share_line(out: &mut String, p: &Pair<'_>, name: &str, v: &[Trade<'_>]) {
    for (label, low, high) in [
        ("1 ms", i64::MIN, 1),
        ("2-4 ms", 2, FAST),
        ("5 ms and more", FAST + 1, i64::MAX),
    ] {
        let part: Vec<Trade<'_>> = v
            .iter()
            .filter(|t| (low..=high).contains(&(t.l.t_in - t.l.t_arrive)))
            .cloned()
            .collect();
        let s = stats(&p.v4.study.cases, &part);
        let _ = writeln!(
            out,
            "{}\t{}\t{name}\t{label}\t{:.2}\t{:.1}\t{:.2}\t{:.3}",
            p.range,
            p.flight,
            s.trades,
            s.won,
            s.usd,
            s.usd / s.trades.max(1e-9)
        );
    }
}

struct Row<'a, 'c> {
    name: &'static str,
    cands: &'c [Cand<'a>],
}

fn line(out: &mut String, p: &Pair<'_>, row: &str, brake: bool, stress: &str, draw: &str, f: Fig) {
    let _ = writeln!(
        out,
        "{}\t{}\t{row}\t{}\t{stress}\t{draw}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
        p.range,
        p.flight,
        if brake { "brake" } else { "no brake" },
        f.fall,
        f.reward,
        f.usd,
        f.lots,
        f.bad,
        f.per_bad
    );
}

/// The stresses of one row, with or without the brake.
fn stresses(
    out: &mut String,
    p: &Pair<'_>,
    row: &Row<'_, '_>,
    brake: bool,
    threads: usize,
) -> Result<()> {
    let n = row.cands.len();
    let all = dealt(row.cands, &vec![false; n], brake);
    let mut put = |stress: &str, draw: &str, f: Fig| line(out, p, row.name, brake, stress, draw, f);
    put("a all fills", "-", fig(p, &all));
    for (stress, deleted, limit) in [
        ("b 1 ms missed", "b deleted, not dealt again", 1),
        ("c 4 ms missed", "c deleted, not dealt again", FAST),
    ] {
        let missed: Vec<bool> = row.cands.iter().map(|c| c.wait <= limit).collect();
        put(stress, "-", fig(p, &dealt(row.cands, &missed, brake)));
        let kept: Vec<Trade<'_>> = all
            .iter()
            .filter(|t| t.l.t_in - t.l.t_arrive > limit)
            .cloned()
            .collect();
        put(deleted, "-", fig(p, &kept));
    }
    let winners = fast_winners(row.cands);
    let figs = on_threads(threads, DRAWS_HALF, |d| {
        let missed = drawn(n, &winners, 0.5, d);
        fig(p, &dealt(row.cands, &missed, brake))
    })?;
    put(
        "d half of fast winners missed",
        "middle",
        spread(&figs, false),
    );
    put(
        "d half of fast winners missed",
        "bad 1 in 20",
        spread(&figs, true),
    );
    let mut flat = all.clone();
    for t in &mut flat {
        if t.l.t_in - t.l.t_arrive <= FAST && t.pnl > 0.0 {
            t.pnl *= 0.5;
            for piece in &mut t.pieces {
                piece.pnl *= 0.5;
            }
        }
    }
    put("d flat half, not dealt again", "-", fig(p, &flat));
    Ok(())
}

/// The middle $ and $ per $ of bad case of a row by the share of its fast winners missed, step by step.
fn curve(p: &Pair<'_>, row: &Row<'_, '_>, brake: bool, threads: usize) -> Result<Vec<Fig>> {
    let n = row.cands.len();
    let winners = fast_winners(row.cands);
    (0..=STEPS)
        .map(|k| {
            let share = count(k) / count(STEPS);
            let figs = on_threads(threads, DRAWS_EVEN, |d| {
                let missed = drawn(n, &winners, share, d);
                fig(p, &dealt(row.cands, &missed, brake))
            })?;
            Ok(spread(&figs, false))
        })
        .collect()
}

/// (`fast.tsv`, `fast-even.tsv`, `fast-share.tsv`, `fast-curve.tsv`)
pub(super) fn run(pairs: &[Pair<'_>], threads: usize) -> Result<[String; 4]> {
    let mut rows = String::from(
        "range\tflight\trow\tbrake\tstress\tdraw\tfall_pct\trisk_reward\tusd\tlots\tbad_case_pct\tper_bad\n",
    );
    let mut even = String::from(
        "range\tflight\tbrake\tset_usd_not_above_v4\tset_per_bad_not_above_v4\tset_usd_zero\tv4_usd_zero\n",
    );
    let mut shares = String::from("range\tflight\trow\tfilled_after\tlots\twon\tusd\tusd_a_lot\n");
    let mut curves = String::from(
        "range\tflight\trow\tbrake\tmissed_pct\tfall_pct\trisk_reward\tusd\tlots\tbad_case_pct\tper_bad\n",
    );
    for p in pairs {
        let own = prepare(p.v4, &third(), false);
        let s = s_lots(p.s)?;
        for (cell, prep) in [(p.v4, &own), (p.s, &s)] {
            waits(cell, prep)?;
        }
        let v4 = cands(&own, &[]);
        let set = cands(&own, &s);
        // the deal here is the page's deal
        for (c, stick) in [(&v4, Vec::new()), (&set, orders(&s, 1.0, true))] {
            let mine: f64 = dealt(c, &vec![false; c.len()], false)
                .iter()
                .map(|t| t.pnl)
                .sum();
            let page: f64 = trades(&deal(orders(&own, 1.0, false), stick), None)
                .iter()
                .map(|t| t.pnl)
                .sum();
            ensure!((mine - page).abs() < 1e-6, "not the page's deal");
        }
        let both = [
            Row {
                name: "v4",
                cands: &v4,
            },
            Row {
                name: "SET",
                cands: &set,
            },
        ];
        for row in &both {
            let all = dealt(row.cands, &vec![false; row.cands.len()], false);
            share_line(&mut shares, p, row.name, &all);
        }
        for brake in [false, true] {
            let mut by = Vec::new();
            for row in &both {
                stresses(&mut rows, p, row, brake, threads)?;
                let c = curve(p, row, brake, threads)?;
                for (k, f) in c.iter().enumerate() {
                    let _ = writeln!(
                        curves,
                        "{}\t{}\t{}\t{}\t{:.0}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                        p.range,
                        p.flight,
                        row.name,
                        if brake { "brake" } else { "no brake" },
                        100.0 * count(k) / count(STEPS),
                        f.fall,
                        f.reward,
                        f.usd,
                        f.lots,
                        f.bad,
                        f.per_bad
                    );
                }
                by.push(c);
            }
            let [v4, set] = by.as_slice() else {
                anyhow::bail!("two rows");
            };
            let of = |c: &[Fig], f: fn(&Fig) -> f64| c.iter().map(f).collect::<Vec<_>>();
            let zero = vec![0.0; STEPS + 1];
            let _ = writeln!(
                even,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                p.range,
                p.flight,
                if brake { "brake" } else { "no brake" },
                crossing(&of(set, |f| f.usd), &of(v4, |f| f.usd)),
                crossing(&of(set, |f| f.per_bad), &of(v4, |f| f.per_bad)),
                crossing(&of(set, |f| f.usd), &zero),
                crossing(&of(v4, |f| f.usd), &zero)
            );
        }
    }
    Ok([rows, even, shares, curves])
}

/// The wait the sieve reads is the lot's fill less its arrival.
fn waits(cell: &Cell, prep: &[Prep]) -> Result<()> {
    for p in prep {
        let (_, wait) = super::marks(cell, p)?;
        ensure!(
            wait == p.lot.t_in - p.lot.t_arrive,
            "{}: a lot's wait is not its fill less its arrival",
            p.lot.coin
        );
    }
    Ok(())
}
