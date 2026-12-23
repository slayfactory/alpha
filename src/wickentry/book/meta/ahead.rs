//! `book meta ahead`: what looks past the send, no money read. The overshoot after our 2 % bounce (PS-1499, measured from the price 2 % off the extreme, PS-1501) beside random turns of 2 % of the same coins
//! and days, the second bar of PS-1502 (the same turn after a smaller blow of 2.5 - 4 % within 1 s of the same coins), and the label «a blow of the same coin and side at least 1.25 times larger within 60 s» (PS-1498).

use super::features::{last_at, marks, price, Signal, View, BOUNCE, DAY_MS, WIN_MS};
use super::gate::{median, month_of, Row};
use super::{read_table, stored, LAST_DAY};
use crate::wickentry::retune::natr::Rng;
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

const SEED: u64 = 7311;

/// A cut of the events: its name and whether it takes the row.
type Cut = (&'static str, fn(&Row) -> bool);

/// A side and its smaller blows: `(month, (overshoot, the turn was seen))`.
type Bar = (i8, Vec<(usize, (f64, bool))>);

/// How far the price goes on in the direction `d` from `level` before it turns back by 2 % from its furthest, in shares of 2 %; `false` = the prints ran out before the turn.
#[must_use]
pub fn overshoot(p: &[i64], level: f64, d: f64) -> (f64, bool) {
    let mut best = level;
    let mut ended = false;
    for &x in p {
        let x = f64_from_i64(x);
        if d * (x - best) > 0.0 {
            best = x;
        } else if d * (x / best - 1.0) <= -BOUNCE {
            ended = true;
            break;
        }
    }
    (d * (best / level - 1.0) / BOUNCE, ended)
}

/// The turns of 2 % into the direction `d`: the print that confirms each and the level 2 % off the extreme before it.
#[must_use]
pub fn turns(p: &[i64], d: f64) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    let Some(&first) = p.first() else { return out };
    let (mut hi, mut lo) = (f64_from_i64(first), f64_from_i64(first));
    // +1 the price is in a rise, -1 in a fall, 0 no turn yet
    let mut way = 0i8;
    for (k, &x) in p.iter().enumerate() {
        let x = f64_from_i64(x);
        hi = hi.max(x);
        lo = lo.min(x);
        if way >= 0 && x <= hi * (1.0 - BOUNCE) {
            if d < 0.0 {
                out.push((k, hi * (1.0 - BOUNCE)));
            }
            (way, lo) = (-1, x);
        } else if way <= 0 && x >= lo * (1.0 + BOUNCE) {
            if d > 0.0 {
                out.push((k, lo * (1.0 + BOUNCE)));
            }
            (way, hi) = (1, x);
        }
    }
    out
}

/// Whether a 1-s move with the blow at least 1.25 times `size` % is printed within 60 s after the blow.
fn larger(t: &[i64], p: &[i64], t_blow: i64, b: f64, size: f64) -> bool {
    let from = t.partition_point(|&x| x <= t_blow);
    (from..t.len())
        .take_while(|&k| t.get(k).is_some_and(|&x| x <= t_blow + 60_000))
        .any(|k| {
            let q = t.get(k).and_then(|&x| last_at(t, x - WIN_MS));
            q.is_some_and(|q| b * (price(p, k) / price(p, q) - 1.0) * 100.0 >= 1.25 * size)
        })
}

/// The turn of 2 % after the blow printed at `t_blow`, for an order on side `d`: the overshoot from the line 2 % off the extreme, when the largest 1-s move of the blow up to the turn is 2.5 - 4 %.
#[must_use]
pub fn small_turn(t: &[i64], p: &[i64], t_blow: i64, d: f64) -> Option<(f64, bool)> {
    let from = t.partition_point(|&x| x < t_blow);
    let start = last_at(t, t_blow - WIN_MS)?;
    let b = -d;
    let mut ext = price(p, from);
    let turn = (from..p.len()).find(|&k| {
        let x = price(p, k);
        if b * (x - ext) > 0.0 {
            ext = x;
        }
        d * (x / ext - 1.0) >= BOUNCE
    })?;
    let size = (start..=turn)
        .filter_map(|k| {
            let q = t.get(k).and_then(|&x| last_at(t, x - WIN_MS))?;
            Some(b * (price(p, k) / price(p, q) - 1.0) * 100.0)
        })
        .fold(0.0f64, f64::max);
    (2.5..4.0)
        .contains(&size)
        .then(|| overshoot(p.get(turn..).unwrap_or(&[]), ext * (1.0 + d * BOUNCE), d))
}

/// The overshoot of our own event, counted from its bounce print like the bars from the print of their turn; an order sent at no bounce print
/// starts at the millisecond of the send.
#[must_use]
pub fn own_overshoot(t: &[i64], p: &[i64], s: Signal) -> (f64, bool) {
    let w = View {
        t,
        p,
        v: &[],
        maker: &[],
    };
    let from = marks(w, s)
        .filter(|m| !m.no_bounce)
        .map_or_else(|| t.partition_point(|&x| x < s.t_send), |m| m.ks);
    // our way is against the blow: the side of our order; the level is 2 % off the extreme the order was sent at
    let d = f64::from(s.sd);
    let level = f64_from_i64(s.ext) * (1.0 + d * BOUNCE);
    overshoot(p.get(from..).unwrap_or(&[]), level, d)
}

/// Turns after smaller blows of the events' coins, as many as the events of the side, drawn with a fixed seed: `(month, overshoot)`.
fn smaller(rows: &[Row], blows: &Path, root: &Path, sd: i8) -> Result<Vec<(usize, (f64, bool))>> {
    let coins: BTreeSet<&str> = rows.iter().map(|r| r.coin.as_str()).collect();
    let need = rows.iter().filter(|r| r.sd == sd).count();
    let mut seen = BTreeSet::new();
    let mut pool: Vec<(String, i64)> = stored(blows, 1_000)?
        .into_iter()
        .filter(|x| x.sd == sd && coins.contains(x.coin.as_str()))
        .filter(|x| seen.insert((x.coin.clone(), x.t.div_euclid(1_000))))
        .map(|x| (x.coin, x.t))
        .collect();
    let mut rng = Rng(SEED + u64::from(sd > 0));
    for k in (1..pool.len()).rev() {
        pool.swap(k, rng.below(k + 1));
    }
    let mut out = Vec::with_capacity(need);
    let mut tapes: BTreeMap<&str, CoinTape> = BTreeMap::new();
    let mut next = 0;
    while out.len() < need && next < pool.len() {
        let end = pool.len().min(next + 2 * (need - out.len()));
        // read coin by coin in time, keep in the order of the draw
        let mut order: Vec<usize> = (next..end).collect();
        order.sort_by(|&a, &b| pool.get(a).cmp(&pool.get(b)));
        let mut got = BTreeMap::new();
        for k in order {
            let Some((coin, at)) = pool.get(k) else {
                continue;
            };
            let tape = tapes
                .entry(coin.as_str())
                .or_insert_with(|| CoinTape::with_last_day(root, coin, LAST_DAY));
            let day = at.div_euclid(DAY_MS);
            let s = tape.slice(at - 2 * WIN_MS, (day + 3) * DAY_MS, *at);
            if let Some(over) = small_turn(&s.t, &s.pe8, *at, f64::from(sd)) {
                got.insert(k, (month_of(*at), over));
            }
        }
        out.extend(got.into_values().take(need - out.len()));
        next = end;
    }
    println!(
        "smaller blows, side {sd}: need {need}, got {}, tried {next} of {}",
        out.len(),
        pool.len()
    );
    Ok(out)
}

/// The overshoot of one event and of its random turn: `(shares of 2 %, the turn was seen)`.
struct Over {
    event: (f64, bool),
    /// the same from the first print of the millisecond of the send, the count before the repair
    first_of_ms: (f64, bool),
    random: Option<(f64, bool)>,
}

pub fn run(features: &Path, blows: Option<&Path>, root: &Path, out: &Path) -> Result<()> {
    let rows = read_table(features)?;
    let mut table = String::from("coin\tsd\tt_blow_ms\tlarger_60s\n");
    let mut over = Vec::with_capacity(rows.len());
    let mut tape: Option<(String, CoinTape)> = None;
    for (k, r) in rows.iter().enumerate() {
        if tape.as_ref().is_none_or(|x| x.0 != r.coin) {
            tape = Some((
                r.coin.clone(),
                CoinTape::with_last_day(root, &r.coin, LAST_DAY),
            ));
        }
        let Some((_, coin)) = tape.as_mut() else {
            continue;
        };
        let day = r.t_send.div_euclid(DAY_MS);
        let s = coin.slice(day * DAY_MS - 3_600_000, (day + 3) * DAY_MS, r.t_send);
        let size = r.f[0].unwrap_or(f64::NAN);
        // our way is against the blow: the side of our order
        let d = f64::from(r.sd);
        let _ = writeln!(
            table,
            "{}\t{}\t{}\t{}",
            r.coin,
            r.sd,
            r.t_blow,
            u8::from(larger(&s.t, &s.pe8, r.t_blow, -d, size))
        );
        let signal = Signal {
            sd: r.sd,
            t_blow: r.t_blow,
            t_send: r.t_send,
            ext: r.ext,
        };
        let event = own_overshoot(&s.t, &s.pe8, signal);
        let from = s.t.partition_point(|&x| x < r.t_send);
        let level = f64_from_i64(r.ext) * (1.0 + d * BOUNCE);
        let first_of_ms = overshoot(s.pe8.get(from..).unwrap_or(&[]), level, d);
        let lo = s.t.partition_point(|&x| x < day * DAY_MS);
        let hi = s.t.partition_point(|&x| x < (day + 1) * DAY_MS);
        let all = turns(s.pe8.get(lo..hi).unwrap_or(&[]), d);
        let mut rng = Rng(SEED ^ (f64_from_usize(k).to_bits()));
        let random = (!all.is_empty())
            .then(|| all.get(rng.below(all.len())))
            .flatten()
            .map(|&(at, level)| overshoot(s.pe8.get(lo + at..).unwrap_or(&[]), level, d));
        over.push(Over {
            event,
            first_of_ms,
            random,
        });
    }
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("ahead.tsv"), table)?;
    let mut bar = Vec::new();
    if let Some(blows) = blows {
        for sd in [-1i8, 1] {
            bar.push((sd, smaller(&rows, blows, root, sd)?));
        }
    }
    let summary = summary(&rows, &over, &bar);
    print!("{summary}");
    std::fs::write(out.join("meta-overshoot.tsv"), summary)?;
    std::fs::write(out.join("meta-overshoot-start.tsv"), starts(&rows, &over))?;
    Ok(())
}

/// The events whose count changes with its start: from the bounce print against from the first print of the millisecond of the send.
fn starts(rows: &[Row], over: &[Over]) -> String {
    let mut out = String::from(
        "side\tevents\tchanged\tof_them_extreme_in_the_ms_of_the_send\tof_them_higher_now\tmean_first_of_ms\tmean_bounce_print\n",
    );
    for (sd, side) in [(-1i8, "rise"), (1, "fall")] {
        let set: Vec<(&Row, &Over)> = rows.iter().zip(over).filter(|(r, _)| r.sd == sd).collect();
        let changed: Vec<&(&Row, &Over)> = set
            .iter()
            .filter(|(_, o)| (o.event.0 - o.first_of_ms.0).abs() > 1e-12)
            .collect();
        let mean = |of: fn(&Over) -> f64| {
            set.iter().map(|x| of(x.1)).sum::<f64>() / f64_from_usize(set.len().max(1))
        };
        let _ = writeln!(
            out,
            "{side}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}",
            set.len(),
            changed.len(),
            changed.iter().filter(|(r, _)| r.ms_ext == 0).count(),
            changed
                .iter()
                .filter(|(_, o)| o.event.0 > o.first_of_ms.0)
                .count(),
            mean(|o| o.first_of_ms.0),
            mean(|o| o.event.0)
        );
    }
    out
}

fn summary(rows: &[Row], over: &[Over], bar: &[Bar]) -> String {
    let mut out = format!(
        "side\tcut\twhich\tn\tmean\tmedian\tshare_over_1\tshare_over_2\tnot_turned\nboth\tpure_random_walk\ttheory\t-\t1.00\t0.69\t0.37\t0.14\t-\nseed\t{SEED}\n"
    );
    let cuts: [Cut; 7] = [
        ("all", |_| true),
        ("size_4-5", |r| r.bin() == 0),
        ("size_5-7", |r| r.bin() == 1),
        ("size_7+", |r| r.bin() == 2),
        ("2026-10", |r| r.month() == 0),
        ("2026-11", |r| r.month() == 1),
        ("2026-12", |r| r.month() == 2),
    ];
    for (sd, side) in [(-1i8, "rise"), (1, "fall")] {
        for (cut, keep) in &cuts {
            for which in ["event", "random_turn"] {
                let v: Vec<(f64, bool)> = rows
                    .iter()
                    .zip(over)
                    .filter(|(r, _)| r.sd == sd && keep(r))
                    .filter_map(|(_, o)| {
                        if which == "event" {
                            Some(o.event)
                        } else {
                            o.random
                        }
                    })
                    .collect();
                line(&mut out, side, cut, which, &v);
            }
        }
        for (_, v) in bar.iter().filter(|x| x.0 == sd) {
            let all: Vec<(f64, bool)> = v.iter().map(|x| x.1).collect();
            line(&mut out, side, "all", "smaller_blow_turn", &all);
            for (month, name) in ["2026-10", "2026-11", "2026-12"].iter().enumerate() {
                let one: Vec<(f64, bool)> =
                    v.iter().filter(|x| x.0 == month).map(|x| x.1).collect();
                line(&mut out, side, name, "smaller_blow_turn", &one);
            }
        }
    }
    out
}

fn line(out: &mut String, side: &str, cut: &str, which: &str, v: &[(f64, bool)]) {
    let n = f64_from_usize(v.len().max(1));
    let share = |x: f64| f64_from_usize(v.iter().filter(|o| o.0 > x).count()) / n;
    let mut values: Vec<f64> = v.iter().map(|o| o.0).collect();
    let _ = writeln!(
        out,
        "{side}\t{cut}\t{which}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}",
        v.len(),
        values.iter().sum::<f64>() / n,
        median(&mut values),
        share(1.0),
        share(2.0),
        v.iter().filter(|o| !o.1).count()
    );
}
