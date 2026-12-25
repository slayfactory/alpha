//! The tables of the events (items 3, 4 and 6 of the brief).

use super::{n, Args, Event, DAY_MS, FIRST_DAY, LAST_DAY};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

const SIZES: [f64; 4] = [0.3, 0.5, 1.0, 2.0];
/// ms of the flight under which a known step is of no use
const FLIGHT: i64 = 10;
const DRAWS: usize = 4_000;
/// the word's bar
const COIN_DAYS: usize = 40;
const COMES: f64 = 90.0;

/// The quantile `p` of `v` (nearest rank).
pub(crate) fn quantile(v: &[f64], p: f64) -> f64 {
    let mut a: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    a.sort_by(f64::total_cmp);
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let at = (a.len().saturating_sub(1) as f64 * p).round() as usize;
    a.get(at).copied().unwrap_or(f64::NAN)
}

pub(crate) fn share(part: usize, all: usize) -> f64 {
    100.0 * n(part) / n(all)
}

/// The share of `true` in % with its 95 % band by coin-days (whole coin-days dealt with return, seed 1).
pub(crate) fn band(items: &[(String, bool)]) -> String {
    let mut days: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (day, hit) in items {
        let e = days.entry(day).or_default();
        e.0 += 1;
        e.1 += usize::from(*hit);
    }
    let days: Vec<(usize, usize)> = days.into_values().collect();
    let hit = items.iter().filter(|x| x.1).count();
    if days.is_empty() {
        return "- (0 of 0)".to_string();
    }
    let mut state = 1u64;
    let mut draws = Vec::with_capacity(DRAWS);
    let count = u64::try_from(days.len()).unwrap_or(1);
    for _ in 0..DRAWS {
        let (mut all, mut ones) = (0, 0);
        for _ in 0..days.len() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let k = usize::try_from(state % count).unwrap_or(0);
            if let Some(&(a, b)) = days.get(k) {
                all += a;
                ones += b;
            }
        }
        draws.push(share(ones, all));
    }
    format!(
        "{:.0} [{:.0}; {:.0}] ({hit} of {}, {} coin-days)",
        share(hit, items.len()),
        quantile(&draws, 0.025),
        quantile(&draws, 0.975),
        items.len(),
        days.len()
    )
}

pub(crate) fn coin_day(coin: &str, t: i64) -> String {
    format!("{coin}/{}", t.div_euclid(DAY_MS))
}

fn day_of(e: &Event) -> String {
    coin_day(&e.blow.coin, e.blow.t0)
}

fn days(v: &[&Event]) -> usize {
    v.iter().map(|e| day_of(e)).collect::<BTreeSet<_>>().len()
}

/// «went that way % | x and more % | median | 10 / 90» of the rows that came.
fn moves(v: &[f64], x: f64) -> String {
    format!(
        "{:.0}\t{:.0}\t{:.2}\t{:.2}\t{:.2}",
        share(v.iter().filter(|m| **m > 0.0).count(), v.len()),
        share(v.iter().filter(|m| **m >= x - 0.001).count(), v.len()),
        quantile(v, 0.5),
        quantile(v, 0.1),
        quantile(v, 0.9),
    )
}

fn left(v: &[&Event]) -> String {
    let ms: Vec<f64> = v
        .iter()
        .filter_map(|e| e.known.and_then(|k| k.left))
        .map(super::f)
        .collect();
    format!(
        "{:.0}/{:.0}/{:.0}\t{}",
        quantile(&ms, 0.1),
        quantile(&ms, 0.5),
        quantile(&ms, 0.9),
        ms.iter().filter(|x| **x < super::f(FLIGHT)).count()
    )
}

fn in_time(e: &Event) -> bool {
    e.known.and_then(|k| k.left).is_some_and(|x| x >= FLIGHT)
}

/// The size a signal says of the next row, %, and of the next two.
type Says = fn(&Event) -> Option<(f64, f64)>;
type Keep = fn(&Event) -> bool;

fn a_says(e: &Event) -> Option<(f64, f64)> {
    e.known.and_then(|k| k.a)
}

fn c_says(e: &Event) -> Option<(f64, f64)> {
    e.expect.filter(|x| *x > 0.0).map(|x| (x, x))
}

fn line(out: &mut String, name: &str, group: &str, x: f64, v: &[&Event], says: Says) {
    let one: Vec<f64> = v.iter().filter_map(|e| e.came.0).collect();
    let two: Vec<f64> = v.iter().filter_map(|e| e.came.1).collect();
    let timely: Vec<&Event> = v.iter().copied().filter(|e| in_time(e)).collect();
    let least = v
        .iter()
        .filter(|e| e.came.0.zip(says(e)).is_some_and(|(m, s)| m >= s.0 - 0.001))
        .count();
    let coins: BTreeSet<&str> = v.iter().map(|e| e.blow.coin.as_str()).collect();
    let _ = writeln!(
        out,
        "{name}\t{group}\t{x}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.0}\t{}\t{}\t{}",
        v.len(),
        coins.len(),
        days(v),
        timely.len(),
        days(&timely),
        moves(&one, x),
        share(least, one.len()),
        moves(&two, x),
        left(v),
        v.len() - one.len(),
    );
}

fn table(events: &[Event]) -> String {
    let mut out = String::from(
        "signal\tgroup\tsize\tevents\tcoins\tcoin_days\tevents_10ms\tcoin_days_10ms\trow_way\trow_size\trow_med\trow_p10\trow_p90\trow_least\ttwo_way\ttwo_size\ttwo_med\ttwo_p10\ttwo_p90\tms_left_10_50_90\tunder_10ms\tno_next_row\n",
    );
    let groups: [(&str, Keep); 2] = [("all", |_| true), ("at the wall", |e| e.at_wall)];
    for (group, keep) in groups {
        let kept: Vec<&Event> = events.iter().filter(|e| keep(e)).collect();
        for (name, says) in [("a cap", a_says as Says), ("c futures", c_says as Says)] {
            for x in SIZES {
                // within 2 s the known size of (a) is larger, but never under `x` when the one row's is not: the thresholds are under 3
                let v: Vec<&Event> = kept
                    .iter()
                    .copied()
                    .filter(|e| says(e).is_some_and(|s| s.0 >= x))
                    .collect();
                line(&mut out, name, group, x, &v, says);
            }
        }
        let b: Vec<&Event> = kept
            .iter()
            .copied()
            .filter(|e| e.known.is_some_and(|k| k.b))
            .collect();
        let alone: Vec<&Event> = b
            .iter()
            .copied()
            .filter(|e| e.known.is_some_and(|k| k.a.is_none()))
            .collect();
        for x in SIZES {
            // the base rate: every event, whatever was known
            line(&mut out, "every event", group, x, &kept, |_| None);
            line(&mut out, "b index 5", group, x, &b, |_| None);
            line(&mut out, "b not told by a", group, x, &alone, |_| None);
        }
    }
    out
}

/// Item 4: what came to the new wall, and past the present one.
fn came_there(events: &[Event]) -> String {
    let mut out = String::new();
    let known = |e: &&Event| e.known.is_some() && e.past_half.is_some();
    let step = |e: &Event| e.known.and_then(|k| k.a).is_some_and(|a| a.0 >= 0.5);
    let pick = |v: &[&Event], new: bool| -> Vec<(String, bool)> {
        v.iter()
            .filter_map(|e| {
                let hit = if new { e.new_wall } else { e.past_half }?;
                Some((day_of(e), hit))
            })
            .collect()
    };
    let groups: [(&str, Keep); 3] = [
        ("all", |_| true),
        ("10 ms and more left", in_time),
        ("at the wall", |e| e.at_wall),
    ];
    for (group, keep) in groups {
        let kept: Vec<&Event> = events.iter().filter(known).filter(|e| keep(e)).collect();
        let with: Vec<&Event> = kept.iter().copied().filter(|e| step(e)).collect();
        let without: Vec<&Event> = kept.iter().copied().filter(|e| !step(e)).collect();
        let _ = writeln!(
            out,
            "4, {group}: known step 0.5 %+: reached the new wall in 10 s {}; went 0.5 % past the present wall {}; no known step: went 0.5 % past the present wall {}",
            band(&pick(&with, true)),
            band(&pick(&with, false)),
            band(&pick(&without, false)),
        );
    }
    out
}

/// Item 6, the bar set before the run.
pub(crate) fn word(coin_days: usize, comes: f64) -> String {
    let months = super::f(LAST_DAY - FIRST_DAY + 1) / 30.44;
    if coin_days == 0 {
        format!("too rare: 0 coin-days; from none in {months:.1} months no number of months gives {COIN_DAYS}")
    } else if coin_days < COIN_DAYS {
        let need = months * n(COIN_DAYS) / n(coin_days);
        format!("too rare: {coin_days} coin-days; {need:.1} months would give {COIN_DAYS}")
    } else if comes >= COMES {
        format!("worth a page: {coin_days} coin-days, comes in {comes:.0} of 100")
    } else {
        format!("does not come often enough: {coin_days} coin-days, comes in {comes:.0} of 100")
    }
}

fn verdict(events: &[Event]) -> String {
    let v: Vec<&Event> = events
        .iter()
        .filter(|e| a_says(e).is_some_and(|a| a.0 >= 0.5) && in_time(e))
        .collect();
    let came: Vec<(String, bool)> = v
        .iter()
        .filter_map(|e| Some((day_of(e), e.came.0? >= 0.5 - 0.001)))
        .collect();
    let comes = share(came.iter().filter(|x| x.1).count(), came.len());
    format!(
        "6. known step 0.5 %+ with 10 ms+ left: events {}, coin-days {}; the next row moved 0.5 %+ that way {}\nWORD: {}\n",
        v.len(),
        days(&v),
        band(&came),
        word(days(&v), comes)
    )
}

fn rows_of(events: &[Event]) -> String {
    let mut t = String::from(
        "coin\tsd\tt0\tt_dec\tbound\tknown\tr_capped\ta_one\ta_two\tb\tleft_ms\tcame_one\tcame_two\tc_expect\twall\tnew_wall\tpast_half\tat_wall\n",
    );
    let opt = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.6}"));
    let flag = |x: Option<bool>| x.map_or("-", |x| if x { "1" } else { "0" });
    for e in events {
        let k = e.known;
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.10}\t{}\t{}\t{}",
            e.blow.coin,
            e.blow.sd,
            e.blow.t0,
            e.t,
            e.blow.bound,
            u8::from(k.is_some()),
            flag(k.map(|k| k.capped)),
            opt(k.and_then(|k| k.a).map(|a| a.0)),
            opt(k.and_then(|k| k.a).map(|a| a.1)),
            flag(k.map(|k| k.b)),
            k.and_then(|k| k.left)
                .map_or_else(|| "-".into(), |x| x.to_string()),
            opt(e.came.0),
            opt(e.came.1),
            opt(e.expect),
            e.wall,
            flag(e.new_wall),
            flag(e.past_half),
            u8::from(e.at_wall),
        );
    }
    t
}

pub(crate) fn tables(a: &Args, events: &[Event]) -> Result<String> {
    let all: Vec<&Event> = events.iter().collect();
    let known = all.iter().filter(|e| e.known.is_some()).count();
    let cap = all
        .iter()
        .filter(|e| e.known.is_some_and(|k| k.capped))
        .count();
    let three = table(events);
    let age: Vec<f64> = events.iter().map(|e| super::f(e.t - e.blow.t0)).collect();
    std::fs::write(a.out.join("events.tsv"), rows_of(events)).context("events.tsv")?;
    std::fs::write(a.out.join("table3.tsv"), &three).context("table3.tsv")?;
    Ok(format!(
        "ms from the blow to the decision 10/50/90 {:.0}/{:.0}/{:.0}\ncoins {}, coin-days {}; a fresh received row at the decision {known}; of them the mark held at 3 % the stick's way {cap}; all events, ms to the next stamp 10/50/90 and under {FLIGHT} ms: {}\n\n{three}\n{}{}\n",
        quantile(&age, 0.1),
        quantile(&age, 0.5),
        quantile(&age, 0.9),
        all.iter()
            .map(|e| e.blow.coin.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
        days(&all),
        left(&all),
        came_there(events),
        verdict(events),
    ))
}
