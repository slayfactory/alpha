//! The two printouts: `blind` (counts, where the turned rows stand, the power — no share of any group) and `word` (the word with its
//! conditions, the rows beside it, the whole object, the live strategy's sticks and the attack).

use super::super::held::stats::fifths;
use super::inputs::{Inputs, Send};
use super::object::Obs;
use super::stats::{self, Item, Shares};
use crate::markevent::{n, DAY_MS, FIRST_DAY};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

/// Turned = S under this, %.
const BORDER: f64 = 0.3;
/// A send has a row within this.
const NEAR_MS: i64 = 5_000;
/// 23 and 24 October.
const NIGHTS: [i64; 2] = [FIRST_DAY + 22, FIRST_DAY + 23];
/// The number seen at 80 of 100: (1.96 + 0.84) spreads, x 1.4 for the kindness of dealt signs.
const SEEN: f64 = 2.8 * 1.4;

type Sign = fn(&Obs) -> Option<bool>;
type Outcome = fn(&Obs) -> bool;
/// A part of the object by name.
type Keep = fn(&Obs) -> bool;
/// The number whose fifths the groups are compared inside; `None` = no cells.
type By = Option<fn(&Obs) -> f64>;

fn under(x: Option<f64>, border: f64) -> Option<bool> {
    x.map(|s| s < border)
}

fn turned(o: &Obs) -> Option<bool> {
    under(o.lags[1], BORDER)
}

fn ended(o: &Obs) -> bool {
    !o.after.passed[0]
}

fn gap(o: &Obs) -> f64 {
    o.gap
}

fn way60(o: &Obs) -> f64 {
    o.f60
}

fn month(o: &Obs) -> usize {
    match o.s.div_euclid(DAY_MS) - FIRST_DAY {
        d if d < 31 => 0,
        d if d < 61 => 1,
        _ => 2,
    }
}

/// The word's object: the rows of rule 1, not held, with prints in (- 1 250; + 200].
fn object(obs: &[Obs]) -> Vec<&Obs> {
    obs.iter()
        .filter(|o| o.stored && o.lags[1].is_some())
        .collect()
}

/// The rows as the statistic sees them; a row without a sign is left out.
fn items(rows: &[&Obs], sign: Sign, outcome: Outcome, by: By) -> Vec<Item> {
    let kept: Vec<(&Obs, bool)> = rows
        .iter()
        .filter_map(|o| sign(o).map(|t| (*o, t)))
        .collect();
    let cells = by.map_or_else(
        || vec![0; kept.len()],
        |f| fifths(&kept.iter().map(|k| f(k.0)).collect::<Vec<_>>()),
    );
    kept.iter()
        .zip(cells)
        .map(|(&(o, t), cell)| {
            let mut i = Item::new(o, outcome(o), t, o.lags[1].unwrap_or(f64::NAN));
            i.cell = cell;
            i
        })
        .collect()
}

fn line(out: &mut String, name: &str, items: &[Item]) -> Shares {
    let s = stats::shares(items);
    let (lo, hi) = stats::band(items, &|x| stats::shares(x).diff);
    let _ = writeln!(
        out,
        "{name:<44} turned {:5.1} ({:4})  others {:5.1} ({:4})  diff {:+6.1} [{:+6.1}; {:+6.1}]",
        s.turned * 100.0,
        s.n_turned,
        s.others * 100.0,
        s.n_others,
        s.diff * 100.0,
        lo * 100.0,
        hi * 100.0
    );
    s
}

fn count<T: std::hash::Hash + Eq>(rows: &[&Obs], key: impl Fn(&Obs) -> T) -> usize {
    rows.iter()
        .map(|o| key(o))
        .collect::<std::collections::HashSet<T>>()
        .len()
}

fn counts(out: &mut String, obs: &[Obs]) {
    let stored: Vec<&Obs> = obs.iter().filter(|o| o.stored).collect();
    let rows = object(obs);
    let left = stored.len() - rows.len();
    let _ = writeln!(
        out,
        "stored rows not held {} ; without prints in (-1250;+200] left out {left} ; fine by this reader {}",
        stored.len(),
        stored.iter().filter(|o| o.fine).count()
    );
    for (name, want) in [("turned", true), ("others", false)] {
        let g: Vec<&Obs> = rows
            .iter()
            .filter(|o| turned(o) == Some(want))
            .copied()
            .collect();
        let months: Vec<usize> = (0..3)
            .map(|m| g.iter().filter(|o| month(o) == m).count())
            .collect();
        let nights = g
            .iter()
            .filter(|o| NIGHTS.contains(&o.s.div_euclid(DAY_MS)))
            .count();
        let _ = writeln!(
            out,
            "{name}: rows {} coins {} coin-days {} Oct/Nov/Dec {}/{}/{} on 23-24 Oct {nights} window cut at a closed day {}",
            g.len(),
            count(&g, |o| o.coin.clone()),
            count(&g, |o| (o.coin.clone(), o.s.div_euclid(DAY_MS))),
            months[0],
            months[1],
            months[2],
            g.iter().filter(|o| o.cut).count()
        );
    }
}

/// Where the turned rows stand: their count by fifth of `by`.
fn stand(out: &mut String, obs: &[Obs], name: &str, by: fn(&Obs) -> f64) {
    let rows = object(obs);
    let all = items(&rows, turned, ended, Some(by));
    let _ = write!(out, "fifths of {name}: turned / all =");
    for q in 0..5 {
        let part: Vec<&Item> = all.iter().filter(|i| i.cell == q).collect();
        let _ = write!(
            out,
            " {}/{}",
            part.iter().filter(|i| i.turned).count(),
            part.len()
        );
    }
    out.push('\n');
}

fn power(out: &mut String, obs: &[Obs]) {
    let rows = object(obs);
    let sd = stats::dealt_sd(&items(&rows, turned, ended, Some(gap)));
    let _ = writeln!(
        out,
        "signs dealt inside the fifths of distance: spread {:.2} points; seen at 80 of 100 x 1.4 = {:.1} points of 100",
        sd * 100.0,
        sd * 100.0 * SEEN
    );
}

pub fn blind(obs: &[Obs]) -> String {
    let mut out = String::from(
        "H-561, BLIND: counts, where the turned rows stand, the power. No share of a group.\n\n",
    );
    counts(&mut out, obs);
    stand(&mut out, obs, "distance", gap);
    stand(&mut out, obs, "the 60 s way", way60);
    power(&mut out, obs);
    out
}

/// The coin with the most turned rows, and the day with the most.
fn busiest<T: Ord + Clone>(rows: &[&Obs], key: impl Fn(&Obs) -> T) -> Option<(T, usize)> {
    let mut by: BTreeMap<T, usize> = BTreeMap::new();
    for o in rows.iter().filter(|o| turned(o) == Some(true)) {
        *by.entry(key(o)).or_default() += 1;
    }
    by.into_iter().max_by_key(|x| x.1)
}

/// The word and its conditions, a line each.
fn word_lines(out: &mut String, obs: &[Obs]) {
    let rows = object(obs);
    let all = items(&rows, turned, ended, Some(gap));
    let _ = writeln!(out, "THE WORD: ended = no print of (+346; +60 s] passes the furthest known at +200; inside fifths of the distance");
    let s = line(out, "word", &all);
    let (lo, _) = stats::band(&all, &|x| stats::shares(x).diff);
    let mut yes = s.diff > 0.0 && lo > 0.0;
    let _ = writeln!(out, "  condition 1, above 0 with its band: {}", mark(yes));
    let coin = busiest(&rows, |o| o.coin.clone()).map_or_else(String::new, |x| x.0);
    let without_nights: Vec<&Obs> = rows
        .iter()
        .filter(|o| !NIGHTS.contains(&o.s.div_euclid(DAY_MS)))
        .copied()
        .collect();
    let without_coin: Vec<&Obs> = rows.iter().filter(|o| o.coin != coin).copied().collect();
    let tries = [
        (
            "2, without 23-24 October",
            items(&without_nights, turned, ended, Some(gap)),
        ),
        (
            "3, without the coin with most turned rows",
            items(&without_coin, turned, ended, Some(gap)),
        ),
        (
            "4, inside fifths of the 60 s way",
            items(&rows, turned, ended, Some(way60)),
        ),
    ];
    for (name, part) in tries {
        let p = line(out, name, &part);
        let keeps = p.diff > 0.0 && p.diff >= s.diff / 2.0;
        let _ = writeln!(
            out,
            "  condition {name}: keeps sign and half: {}",
            mark(keeps)
        );
        yes &= keeps;
    }
    let _ = writeln!(out, "  the coin of condition 3: {coin}");
    let _ = writeln!(
        out,
        "WORD: {}",
        if yes {
            "a run that had turned is over"
        } else {
            "not decidable"
        }
    );
    crossed(out, &rows);
}

/// Beside condition 4: distance and 60 s way together, 25 cells.
fn crossed(out: &mut String, rows: &[&Obs]) {
    let mut all = items(rows, turned, ended, Some(gap));
    let other = items(rows, turned, ended, Some(way60));
    for (i, o) in all.iter_mut().zip(&other) {
        i.cell = i.cell * 5 + o.cell;
    }
    line(out, "  beside 4: distance x 60 s way, 25 cells", &all);
}

fn mark(x: bool) -> &'static str {
    if x {
        "met"
    } else {
        "NOT met"
    }
}

fn outcomes(out: &mut String, rows: &[&Obs]) {
    let all: [(&str, Outcome); 4] = [
        ("not passed for 10 s", |o| !o.after.passed[1]),
        ("not passed for 30 s", |o| !o.after.passed[2]),
        ("not passed by more than one push, 60 s", |o| {
            !o.after.by_push
        }),
        ("not passed by more than 0.5 %, 60 s", |o| !o.after.by_half),
    ];
    for (name, f) in all {
        line(out, name, &items(rows, turned, f, Some(gap)));
    }
}

fn signs(out: &mut String, rows: &[&Obs]) {
    let all: [(&str, Sign); 5] = [
        ("border 0 %", |o| under(o.lags[1], 0.0)),
        ("border 0.5 %", |o| under(o.lags[1], 0.5)),
        ("age of the index 750 ms", |o| under(o.lags[0], BORDER)),
        ("age of the index 1750 ms", |o| under(o.lags[2], BORDER)),
        ("by the spot's own tapes", |o| under(o.spot, BORDER)),
    ];
    for (name, f) in all {
        line(out, name, &items(rows, f, ended, Some(gap)));
    }
    let tape: Vec<&Obs> = rows.iter().filter(|o| o.spot.is_some()).copied().collect();
    line(
        out,
        "  our futures' sign on the rows with a tape",
        &items(&tape, turned, ended, Some(gap)),
    );
}

fn parts(out: &mut String, rows: &[&Obs]) {
    let all: [(&str, Keep); 5] = [
        ("rises", |o| o.w > 0.0),
        ("falls", |o| o.w < 0.0),
        ("October", |o| month(o) == 0),
        ("November", |o| month(o) == 1),
        ("December", |o| month(o) == 2),
    ];
    for (name, keep) in all {
        let part: Vec<&Obs> = rows.iter().filter(|o| keep(o)).copied().collect();
        line(out, name, &items(&part, turned, ended, Some(gap)));
    }
}

fn slope(out: &mut String, rows: &[&Obs]) {
    let all = items(rows, turned, ended, Some(gap));
    let (lo, hi) = stats::band(&all, &stats::slope);
    let _ = writeln!(
        out,
        "slope of the ended share over S, inside the fifths of distance: {:+.2} points per 1 % of S [{:+.2}; {:+.2}]",
        stats::slope(&all) * 100.0,
        lo * 100.0,
        hi * 100.0
    );
}

fn at_share(v: &[f64], q: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    super::super::super::stats::quantile(&v, q)
}

/// How far the price still goes beyond the furthest print, and when.
fn beyond(out: &mut String, rows: &[&Obs]) {
    for (name, want) in [("turned", true), ("others", false)] {
        let g: Vec<&&Obs> = rows.iter().filter(|o| turned(o) == Some(want)).collect();
        let far: Vec<f64> = g.iter().map(|o| o.after.beyond).collect();
        let secs: Vec<f64> = g
            .iter()
            .filter(|o| o.after.passed[0])
            .map(|o| o.after.secs)
            .collect();
        let _ = writeln!(
            out,
            "{name}: beyond the furthest print in 60 s, all rows: median {:.2} % worst tenth {:.2} %; seconds to that print, the passed rows: median {:.1} worst tenth {:.1}",
            at_share(&far, 0.5),
            at_share(&far, 0.9),
            at_share(&secs, 0.5),
            at_share(&secs, 0.9)
        );
    }
}

/// The whole object: every row of 1 % and more on the fine step.
fn whole(out: &mut String, obs: &[Obs]) {
    let fine: Vec<&Obs> = obs
        .iter()
        .filter(|o| o.fine && o.lags[1].is_some())
        .collect();
    let _ = writeln!(
        out,
        "\nTHE WHOLE OBJECT: every mark row of 1 % and more, fine step, pushing or not: {} rows, {} coins, {} coin-days (without prints {})",
        fine.len(),
        count(&fine, |o| o.coin.clone()),
        count(&fine, |o| (o.coin.clone(), o.s.div_euclid(DAY_MS))),
        obs.iter().filter(|o| o.fine && o.lags[1].is_none()).count()
    );
    let free: Vec<&Obs> = fine.iter().filter(|o| !o.held).copied().collect();
    let held: Vec<&Obs> = fine.iter().filter(|o| o.held).copied().collect();
    let outside: Vec<&Obs> = free.iter().filter(|o| !o.stored).copied().collect();
    for (name, rows) in [
        ("whole, all", &fine),
        ("whole, not held", &free),
        ("whole, not held, not of rule 1", &outside),
        ("whole, held", &held),
    ] {
        line(out, name, &items(rows, turned, ended, Some(gap)));
    }
    line(
        out,
        "whole, all, fifths of the 60 s way",
        &items(&fine, turned, ended, Some(way60)),
    );
    line(
        out,
        "whole, all, 10 s",
        &items(&fine, turned, |o| !o.after.passed[1], Some(gap)),
    );
    let any: Vec<&Obs> = obs
        .iter()
        .filter(|o| !o.fine && o.lags[1].is_some())
        .collect();
    line(
        out,
        "rows of 1 % NOT on the fine step",
        &items(&any, turned, ended, Some(gap)),
    );
}

/// Rows cut into `parts` equal groups by the distance, for cells finer than the fifths.
fn finer(rows: &[&Obs], parts: usize) -> Vec<Item> {
    let mut all = items(rows, turned, ended, None);
    let kept: Vec<f64> = rows
        .iter()
        .filter(|o| turned(o).is_some())
        .map(|o| o.gap)
        .collect();
    let mut order: Vec<usize> = (0..kept.len()).collect();
    order.sort_by(|&a, &b| kept[a].total_cmp(&kept[b]));
    for (rank, &i) in order.iter().enumerate() {
        all[i].cell = rank * parts / kept.len();
    }
    all
}

/// The same attack on the whole object, added after its share was seen: no word.
fn whole_attack(out: &mut String, obs: &[Obs]) {
    let fine: Vec<&Obs> = obs
        .iter()
        .filter(|o| o.fine && o.lags[1].is_some())
        .collect();
    out.push_str("\nATTACK ON THE WHOLE OBJECT (added after its share was seen)\n");
    for parts in [20, 50] {
        line(
            out,
            &format!("whole, {parts} cells of the distance"),
            &finer(&fine, parts),
        );
    }
    line(
        out,
        "rule-1 rows, 20 cells of the distance",
        &finer(&object(obs), 20),
    );
    crossed(out, &fine);
    let nights: Vec<&Obs> = fine
        .iter()
        .filter(|o| !NIGHTS.contains(&o.s.div_euclid(DAY_MS)))
        .copied()
        .collect();
    line(
        out,
        "whole, without 23-24 October",
        &items(&nights, turned, ended, Some(gap)),
    );
    if let Some((coin, k)) = busiest(&fine, |o| o.coin.clone()) {
        let part: Vec<&Obs> = fine.iter().filter(|o| o.coin != coin).copied().collect();
        line(
            out,
            &format!("whole, without {coin} ({k} turned)"),
            &items(&part, turned, ended, Some(gap)),
        );
    }
    for (name, m) in [("October", 0), ("November", 1), ("December", 2)] {
        let part: Vec<&Obs> = fine.iter().filter(|o| month(o) == m).copied().collect();
        line(
            out,
            &format!("whole, {name}"),
            &items(&part, turned, ended, Some(gap)),
        );
    }
    line(
        out,
        "whole, by one push",
        &items(&fine, turned, |o| !o.after.by_push, Some(gap)),
    );
    without_one(out, "coin (whole)", &fine, |o| o.coin.clone());
    without_one(out, "day (whole)", &fine, |o| o.s.div_euclid(DAY_MS));
}

/// The nearest row of the run's way within 5 s of a send.
fn row_of<'a>(
    by: &HashMap<&str, Vec<&'a Obs>>,
    x: &Send,
    keep: fn(&Obs) -> bool,
) -> Option<&'a Obs> {
    by.get(x.coin.as_str())?
        .iter()
        .filter(|o| keep(o) && (o.w - x.way).abs() < 0.5 && (o.s - x.at).abs() <= NEAR_MS)
        .min_by_key(|o| (o.s - x.at).abs())
        .copied()
}

/// How many of the live strategy's sticks have a row, and how they ended by S at that row.
fn live_of(out: &mut String, name: &str, sends: &[Send], by: &HashMap<&str, Vec<&Obs>>) {
    let fine = sends
        .iter()
        .filter(|x| row_of(by, x, |o| o.fine).is_some())
        .count();
    let rule = sends
        .iter()
        .filter(|x| row_of(by, x, |o| o.stored).is_some())
        .count();
    let found: Vec<(&Send, &Obs)> = sends
        .iter()
        .filter_map(|x| row_of(by, x, |o| o.lags[1].is_some()).map(|o| (x, o)))
        .collect();
    let before = found.iter().filter(|(x, o)| o.s <= x.at).count();
    let coins: BTreeSet<&str> = sends.iter().map(|x| x.coin.as_str()).collect();
    let _ = writeln!(
        out,
        "\nlive {name}: {} on {} coins; with a mark row of 1 % within 5 s the run's way {} (row before the send {before}), on the fine step {fine}, a rule-1 row {rule}",
        sends.len(),
        coins.len(),
        found.len()
    );
    let rows: Vec<&Obs> = found.iter().map(|f| f.1).collect();
    line(
        out,
        &format!("  {name}: at its row, inside distance"),
        &items(&rows, turned, ended, Some(gap)),
    );
    line(
        out,
        &format!("  {name}: at its row, raw"),
        &items(&rows, turned, ended, None),
    );
    let early: Vec<&Obs> = found
        .iter()
        .filter(|(x, o)| o.s <= x.at)
        .map(|f| f.1)
        .collect();
    line(
        out,
        &format!("  {name}: the row before the send, raw"),
        &items(&early, turned, ended, None),
    );
    line(
        out,
        &format!("  {name}: at its row, 10 s, raw"),
        &items(&rows, turned, |o| !o.after.passed[1], None),
    );
}

fn live(out: &mut String, obs: &[Obs], inputs: &Inputs) {
    let mut by: HashMap<&str, Vec<&Obs>> = HashMap::new();
    for o in obs {
        by.entry(o.coin.as_str()).or_default().push(o);
    }
    let _ = writeln!(
        out,
        "\nTHE LIVE STRATEGY'S STICKS (no $ read); of closed days, left unread: {}",
        inputs.shut
    );
    live_of(out, "blows", &inputs.blows, &by);
    live_of(out, "sends", &inputs.sends, &by);
}

/// Raw shares by fifth of distance: what the distance alone does.
fn by_distance(out: &mut String, rows: &[&Obs]) {
    let all = items(rows, turned, ended, Some(gap));
    for q in 0..5 {
        let part: Vec<Item> = all.iter().filter(|i| i.cell == q).copied().collect();
        let mine: Vec<f64> = rows
            .iter()
            .filter(|o| turned(o).is_some())
            .map(|o| o.gap)
            .zip(&all)
            .filter(|(_, i)| i.cell == q)
            .map(|x| x.0)
            .collect();
        line(
            out,
            &format!(
                "  distance fifth {} (median {:.2} %)",
                q + 1,
                at_share(&mine, 0.5)
            ),
            &part,
        );
    }
    line(out, "  no cells at all", &items(rows, turned, ended, None));
}

/// The lowest and the highest difference with one key left out at a time.
fn without_one<T: Ord + Clone>(
    out: &mut String,
    name: &str,
    rows: &[&Obs],
    key: impl Fn(&Obs) -> T,
) {
    let keys: BTreeSet<T> = rows.iter().map(|o| key(o)).collect();
    let diffs: Vec<f64> = keys
        .iter()
        .map(|k| {
            let part: Vec<&Obs> = rows.iter().filter(|o| key(o) != *k).copied().collect();
            stats::shares(&items(&part, turned, ended, Some(gap))).diff * 100.0
        })
        .collect();
    let lo = diffs.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = diffs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let _ = writeln!(
        out,
        "without one {name} at a time ({}): diff from {lo:+.1} to {hi:+.1}",
        keys.len()
    );
}

fn attack(out: &mut String, rows: &[&Obs]) {
    let _ = writeln!(out, "\nATTACK");
    by_distance(out, rows);
    for (name, want) in [("turned", true), ("others", false)] {
        let g: Vec<&&Obs> = rows.iter().filter(|o| turned(o) == Some(want)).collect();
        let pick = |f: fn(&Obs) -> f64| at_share(&g.iter().map(|o| f(o)).collect::<Vec<_>>(), 0.5);
        let _ = writeln!(
            out,
            "{name}: medians: distance {:.2} %, way of 60 s {:.2} %, run's age {:.1} s, seconds of the window without a print {:.0}; rows with 30 and more such seconds {}",
            pick(gap),
            pick(way60),
            pick(|o| o.age),
            pick(|o| f64::from(o.empty)),
            g.iter().filter(|o| o.empty >= 30).count()
        );
    }
    line(
        out,
        "inside fifths of the run's age",
        &items(rows, turned, ended, Some(|o| o.age)),
    );
    let alive: Vec<&Obs> = rows.iter().filter(|o| o.empty < 30).copied().collect();
    line(
        out,
        "rows with fewer than 30 empty seconds",
        &items(&alive, turned, ended, Some(gap)),
    );
    let whole: Vec<&Obs> = rows.iter().filter(|o| !o.cut).copied().collect();
    line(
        out,
        "rows whose window is not cut",
        &items(&whole, turned, ended, Some(gap)),
    );
    if let Some((day, k)) = busiest(rows, |o| o.s.div_euclid(DAY_MS)) {
        let part: Vec<&Obs> = rows
            .iter()
            .filter(|o| o.s.div_euclid(DAY_MS) != day)
            .copied()
            .collect();
        line(
            out,
            &format!("without the busiest day {day} ({k} turned)"),
            &items(&part, turned, ended, Some(gap)),
        );
    }
    without_one(out, "coin", rows, |o| o.coin.clone());
    without_one(out, "day", rows, |o| o.s.div_euclid(DAY_MS));
    without_one(out, "block", rows, |o| {
        (o.s.div_euclid(DAY_MS) - FIRST_DAY).div_euclid(3)
    });
    let _ = writeln!(
        out,
        "turned rows: {:.1} % of the object",
        n(rows.iter().filter(|o| turned(o) == Some(true)).count()) / n(rows.len()) * 100.0
    );
}

pub fn word(obs: &[Obs], inputs: &Inputs) -> String {
    let mut out = String::from("H-561: where the stick ends. Shares of ENDED rows, points of 100; bands 95 %, the wider of coin-days and 3-day blocks.\n\n");
    counts(&mut out, obs);
    power(&mut out, obs);
    out.push('\n');
    word_lines(&mut out, obs);
    let rows = object(obs);
    out.push_str("\nBESIDE, no word (inside fifths of distance)\n");
    outcomes(&mut out, &rows);
    signs(&mut out, &rows);
    parts(&mut out, &rows);
    slope(&mut out, &rows);
    beyond(&mut out, &rows);
    whole(&mut out, obs);
    live(&mut out, obs, inputs);
    attack(&mut out, &rows);
    whole_attack(&mut out, obs);
    out
}
