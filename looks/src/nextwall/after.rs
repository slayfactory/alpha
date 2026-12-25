//! The tables of the second moment: an event votes once, by its first moment that says `x` and more; moments 1, 2, 3 apart; the twin
//! is the moments whose row was not capped.

use super::report::{band, coin_day, quantile, share, word};
use super::second::{Moment, ALIVE_MS};
use super::{Args, Event, REACT_MS};
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::fmt::Write as _;

const SIZES: [f64; 4] = [0.3, 0.5, 1.0, 2.0];
const FLIGHT: i64 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Signal {
    Cap,
    Index,
    Futures,
    Spot,
    /// the row was not capped: nothing is known
    Twin,
    Every,
}

const SIGNALS: [(&str, Signal); 6] = [
    ("a cap", Signal::Cap),
    ("b index 5", Signal::Index),
    ("c futures", Signal::Futures),
    ("d spot", Signal::Spot),
    ("twin not capped", Signal::Twin),
    ("every moment", Signal::Every),
];

/// The size the signal says at a moment, %; `None`: it does not speak. A signal without a size says 0.
pub(crate) fn says(s: Signal, m: &Moment) -> Option<f64> {
    match s {
        Signal::Cap => m.known.a.map(|a| a.0),
        Signal::Index => m.known.b.then_some(0.0),
        Signal::Futures => m.c.filter(|x| *x > 0.0),
        Signal::Spot => m.d.filter(|x| *x > 0.0),
        Signal::Twin => (!m.known.capped).then_some(0.0),
        Signal::Every => Some(0.0),
    }
}

fn sized(s: Signal) -> bool {
    matches!(s, Signal::Cap | Signal::Futures | Signal::Spot)
}

#[derive(Clone, Copy)]
pub(crate) enum Group {
    All,
    Five,
    AtWall,
    /// beside the brief's rule: every received row of the 10 s, turned or not
    Ten,
}

const GROUPS: [(&str, Group); 4] = [
    ("all", Group::All),
    ("5 % already", Group::Five),
    ("at the wall", Group::AtWall),
    ("10 s turn or not", Group::Ten),
];

/// The one moment an event votes by: moment `k`, or (`k = 0`) the first that the signal says `x` and more at. The twin's first is the
/// first moment of an event where the cap never said 0.5 %.
pub(crate) fn vote<'a>(
    e: &'a Event,
    s: Signal,
    x: f64,
    k: usize,
    group: Group,
) -> Option<&'a Moment> {
    let fits = |m: &Moment| match group {
        Group::All => m.alive,
        Group::Five => m.alive && m.five,
        Group::AtWall => m.alive && e.at_wall,
        Group::Ten => true,
    };
    let speaks = |m: &Moment| says(s, m).is_some_and(|v| !sized(s) || v >= x);
    if k > 0 {
        return e.moments.iter().find(|m| m.k == k && fits(m) && speaks(m));
    }
    if s == Signal::Twin
        && e.moments
            .iter()
            .any(|m| says(Signal::Cap, m).is_some_and(|v| v >= 0.5))
    {
        return None;
    }
    e.moments.iter().find(|m| fits(m) && speaks(m))
}

type Picked<'a> = Vec<(&'a Event, &'a Moment)>;

fn pick(events: &[Event], s: Signal, x: f64, k: usize, group: Group) -> Picked<'_> {
    events
        .iter()
        .filter(|e| !e.same_stick)
        .filter_map(|e| Some((e, vote(e, s, x, k, group)?)))
        .collect()
}

fn day(e: &Event) -> String {
    coin_day(&e.blow.coin, e.blow.t0)
}

fn days(v: &Picked) -> usize {
    v.iter().map(|x| day(x.0)).collect::<BTreeSet<_>>().len()
}

fn in_time(m: &Moment) -> bool {
    m.known.left.is_some_and(|x| x >= FLIGHT)
}

fn timely<'a>(v: &Picked<'a>) -> Picked<'a> {
    v.iter().copied().filter(|x| in_time(x.1)).collect()
}

fn spread(v: &[f64]) -> String {
    format!(
        "{:.2}/{:.2}/{:.2}",
        quantile(v, 0.1),
        quantile(v, 0.5),
        quantile(v, 0.9)
    )
}

fn moves(v: &[f64], x: f64) -> String {
    format!(
        "{:.0}\t{:.0}\t{}",
        share(v.iter().filter(|m| **m > 0.0).count(), v.len()),
        share(v.iter().filter(|m| **m >= x - 0.001).count(), v.len()),
        spread(v)
    )
}

fn came_line(out: &mut String, head: &str, s: Signal, x: f64, v: &Picked) {
    let one: Vec<f64> = v.iter().filter_map(|x| x.1.came.0).collect();
    let two: Vec<f64> = v.iter().filter_map(|x| x.1.came.1).collect();
    let least = v
        .iter()
        .filter(|(_, m)| {
            m.came
                .0
                .zip(says(s, m).filter(|_| sized(s)))
                .is_some_and(|(c, least)| c >= least - 0.001)
        })
        .count();
    let ms: Vec<f64> = v
        .iter()
        .filter_map(|x| x.1.known.left)
        .map(super::f)
        .collect();
    let coins: BTreeSet<&str> = v.iter().map(|x| x.0.blow.coin.as_str()).collect();
    let soon = timely(v);
    let _ = writeln!(
        out,
        "{head}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.0}/{:.0}/{:.0}\t{}\t{}",
        v.len(),
        coins.len(),
        days(v),
        soon.len(),
        days(&soon),
        moves(&one, x),
        if sized(s) {
            format!("{:.0}", share(least, one.len()))
        } else {
            "-".into()
        },
        moves(&two, x),
        quantile(&ms, 0.1),
        quantile(&ms, 0.5),
        quantile(&ms, 0.9),
        ms.iter().filter(|x| **x < super::f(FLIGHT)).count(),
        v.len() - one.len(),
    );
}

/// «reached | 0.5 % past | 2 % past», each a share with its band.
fn reach(v: &Picked, of: fn(&Moment) -> Option<f64>) -> String {
    [0.0, 0.5, 2.0]
        .iter()
        .map(|&bar| {
            let items: Vec<(String, bool)> = v
                .iter()
                .filter_map(|(e, m)| Some((day(e), of(m)? >= bar - 1e-9)))
                .collect();
            band(&items)
        })
        .collect::<Vec<_>>()
        .join("\t")
}

fn reach_line(out: &mut String, head: &str, v: &Picked) {
    let at: Vec<f64> = v.iter().map(|x| x.1.at_wall).collect();
    let known: Vec<f64> = v.iter().filter_map(|x| x.1.at_known).collect();
    let _ = writeln!(
        out,
        "{head}\t{}\t{}\t{}\t{}\t{}\t{}",
        v.len(),
        days(v),
        spread(&at),
        if known.is_empty() {
            "-".into()
        } else {
            spread(&known)
        },
        reach(v, |m| m.past_next),
        reach(v, |m| m.past_known),
    );
}

fn tables_of(events: &[Event]) -> (String, String) {
    let mut came_t = String::from(
        "signal\tgroup\tmoment\tsize\tevents\tcoins\tcoin_days\tevents_10ms\tcoin_days_10ms\trow_way\trow_size\trow_10_50_90\trow_least\ttwo_way\ttwo_size\ttwo_10_50_90\tms_left_10_50_90\tunder_10ms\tno_next_row\n",
    );
    let mut reach_t = String::from(
        "signal\tgroup\tmoment\tsize\tevents\tcoin_days\tprice_vs_wall_10_50_90\tprice_vs_known_10_50_90\tnext_reached\tnext_past_0.5\tnext_past_2\tknown_reached\tknown_past_0.5\tknown_past_2\n",
    );
    for (name, s) in SIGNALS {
        for (gname, group) in GROUPS {
            for k in 0..=3 {
                let moment = if k == 0 {
                    "first".to_string()
                } else {
                    k.to_string()
                };
                for x in SIZES {
                    let v = pick(events, s, x, k, group);
                    let head = format!("{name}\t{gname}\t{moment}\t{x}");
                    came_line(&mut came_t, &head, s, x, &v);
                    // the reach does not depend on `x` for a signal without a size: one row of it
                    if sized(s) || x == SIZES[0] {
                        let size = if sized(s) { x.to_string() } else { "-".into() };
                        reach_line(
                            &mut reach_t,
                            &format!("{name}\t{gname}\t{moment}\t{size}"),
                            &v,
                        );
                    }
                }
            }
        }
    }
    (came_t, reach_t)
}

/// The bar of the first count, on the first moment where the cap says 0.5 % and more.
fn verdict(events: &[Event], group: Group, name: &str) -> String {
    let v = timely(&pick(events, Signal::Cap, 0.5, 0, group));
    let came: Vec<(String, bool)> = v
        .iter()
        .filter_map(|(e, m)| Some((day(e), m.came.0? >= 0.5 - 0.001)))
        .collect();
    let least: Vec<(String, bool)> = v
        .iter()
        .filter_map(|(e, m)| Some((day(e), m.came.0? >= m.known.a?.0 - 0.001)))
        .collect();
    let comes = share(came.iter().filter(|x| x.1).count(), came.len());
    format!(
        "second moment, {name}: known step 0.5 %+ with 10 ms+ left: events {}, coin-days {}; the next row moved 0.5 %+ that way {}; at least the known size {}\nWORD ({name}): {}\n",
        v.len(),
        days(&v),
        band(&came),
        band(&least),
        word(days(&v), comes)
    )
}

fn rows_of(events: &[Event]) -> String {
    let mut t = String::from(
        "coin\tsd\tt0\ttouch_dec\tend\tsame_stick\tk\tt_mom\talive\tcapped\ta_one\tb\tc\td\tleft_ms\tcame_one\tcame_two\tfive\tat_wall\tat_known\tpast_next\tpast_known\n",
    );
    let opt = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.6}"));
    for e in events {
        for m in &e.moments {
            let _ = writeln!(
                t,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{}\t{}",
                e.blow.coin,
                e.blow.sd,
                e.blow.t0,
                e.t,
                e.end,
                u8::from(e.same_stick),
                m.k,
                m.t,
                u8::from(m.alive),
                u8::from(m.known.capped),
                opt(m.known.a.map(|a| a.0)),
                u8::from(m.known.b),
                opt(m.c),
                opt(m.d),
                m.known.left.map_or_else(|| "-".into(), |x| x.to_string()),
                opt(m.came.0),
                opt(m.came.1),
                u8::from(m.five),
                m.at_wall,
                opt(m.at_known),
                opt(m.past_next),
                opt(m.past_known),
            );
        }
    }
    t
}

pub(crate) fn tables(a: &Args, events: &[Event]) -> Result<String> {
    let (came_t, reach_t) = tables_of(events);
    std::fs::write(a.out.join("second-came.tsv"), came_t).context("second-came.tsv")?;
    std::fs::write(a.out.join("second-reach.tsv"), reach_t).context("second-reach.tsv")?;
    std::fs::write(a.out.join("moments.tsv"), rows_of(events)).context("moments.tsv")?;
    let sticks: Vec<&Event> = events.iter().filter(|e| !e.same_stick).collect();
    let ten: usize = sticks.iter().map(|e| e.moments.len()).sum();
    let moments: Vec<&Moment> = sticks
        .iter()
        .flat_map(|e| &e.moments)
        .filter(|m| m.alive)
        .collect();
    // ms from the touch's print to the 2 % turn; no turn: none
    let turns: Vec<i64> = sticks
        .iter()
        .map(|e| e.end + 1 - (e.t - REACT_MS))
        .filter(|ms| *ms <= ALIVE_MS)
        .collect();
    let under = |x: i64| turns.iter().filter(|ms| **ms <= x).count();
    let alive: Vec<f64> = sticks.iter().map(|e| super::f(e.end - e.t)).collect();
    let per: Vec<f64> = sticks
        .iter()
        .map(|e| super::n(e.moments.iter().filter(|m| m.alive).count()))
        .collect();
    let count = |s: Signal| moments.iter().filter(|m| says(s, m).is_some()).count();
    Ok(format!(
        "\nSECOND MOMENT: events {}, of them inside an earlier stick {}; sticks with a received row while alive {}; moments {} (in the 10 s, turned or not, {ten}); the 2 % turn after the touch print: within 1 ms {}, 100 ms {}, 1 s {}, 10 s {} of {}\nms alive from the decision 10/50/90 {:.0}/{:.0}/{:.0}; moments a stick 10/50/90 {:.0}/{:.0}/{:.0}\nmoments: capped {}, (a) speaks {}, (b) {}, (c) above 0 {}, (d) above 0 {} (with spot tapes {}); 5 % already {}; 5 % already at the first touch: events {}\n{}{}",
        events.len(),
        events.len() - sticks.len(),
        sticks
            .iter()
            .filter(|e| e.moments.iter().any(|m| m.alive))
            .count(),
        moments.len(),
        under(1),
        under(100),
        under(1_000),
        turns.len(),
        sticks.len(),
        quantile(&alive, 0.1),
        quantile(&alive, 0.5),
        quantile(&alive, 0.9),
        quantile(&per, 0.1),
        quantile(&per, 0.5),
        quantile(&per, 0.9),
        moments.iter().filter(|m| m.known.capped).count(),
        count(Signal::Cap),
        count(Signal::Index),
        count(Signal::Futures),
        count(Signal::Spot),
        moments.iter().filter(|m| m.d.is_some()).count(),
        moments.iter().filter(|m| m.five).count(),
        sticks.iter().filter(|e| e.five_at_touch).count(),
        verdict(events, Group::All, "all"),
        verdict(events, Group::Five, "5 % already"),
    ) + &verdict(events, Group::Ten, "10 s turn or not, NOT the brief's rule"))
}
