//! A, the wall's own step (H-547). A blow is one vote; the old wall (or line) is the one of the mark row in force at the first print of
//! the stick's own aggressors within 0.1 % of it. Kinds by what comes first within 10 s: 1 = 0.5 % past the old line, 2 = a turn of
//! 2 % from the furthest print since the touch, 3 = neither.

use super::draws::{boot, Item};
use super::{
    by_key, clusters, marks, n, quantile, row_at, write, Args, Mark, DAY_MS, DROPPED, LAST_DAY,
};
use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

/// The wall and the two lines that are no wall: how far inside the bound, as a part of the price.
pub(crate) const INSIDE: [f64; 3] = [0.0, 0.02, 0.03];
const NAMES: [&str; 3] = ["wall", "line-2", "line-3"];
/// the touch is looked for from the blow to its full extreme, this long at least (the window of `wall-beyond.tsv`)
const WINDOW_MS: i64 = 1_000;
const AFTER_MS: i64 = 10_000;
const STALE_MS: i64 = 1_500;
/// % of the price
const NEAR: f64 = -0.1;
const PAST_KIND: f64 = 0.5;
const TURN: f64 = 2.0;
const PAST_FLAT: f64 = 0.02;
const MOVED: f64 = 0.1;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Print {
    pub t: i64,
    pub p: f64,
    /// the buyer was the maker: a sell
    pub bm: bool,
}

/// When the first print past the old line came, against the row that let it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clock {
    /// no print past it within 10 s
    NoPass,
    /// before the next row: an error of our line, out of the clock
    BeforeRow,
    /// after a row, but no row up to the print allows it: the same error
    NoRow,
    /// ms after the stamp of the row that let it
    After(i64),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Hit {
    pub touch: i64,
    pub touch_price: f64,
    pub old: f64,
    /// 1, 2 or 3 at 0.5 %
    pub kind: u8,
    /// turned first and went 0.5 % past later
    pub after_turn: bool,
    /// the critic's gate: past 0.02 % before a turn, or a turn first, or neither (1, 2, 3)
    pub gate: u8,
    pub clock: Clock,
    /// for a line: the first pass after a row that moved it 0.1 % on (`None`: no such row; `Some(None)`: passed before the row or
    /// not at all)
    pub after_moved: Option<Option<i64>>,
    pub max_past: f64,
    pub max_turn: f64,
    /// how far past the old line the touching print itself stood, % (a jump through the line)
    pub touch_over: f64,
    /// did a row within 10 s move the line 0.5 % on
    pub moved_half: bool,
    /// ms from the touch to the first turn of 2 %
    pub turn_ms: Option<i64>,
}

/// What one blow did at one line; `inside` = 0 is the wall. `up` is the stick's way, `step` the price step.
pub(crate) fn walk(
    tape: &[Print],
    rows: &[Mark],
    sd: i8,
    (t0, until): (i64, i64),
    bound: f64,
    step: f64,
) -> Option<Hit> {
    let up = -f64::from(sd);
    let own: Vec<Print> = tape.iter().copied().filter(|q| q.bm == (sd > 0)).collect();
    let line = |k: usize| {
        rows.get(k)
            .map_or(f64::NAN, |r| r.mark * (1.0 + up * bound))
    };
    let past = |p: f64, w: f64| up * (p / w - 1.0) * 100.0;
    let (at, k) = own
        .iter()
        .enumerate()
        .skip_while(|(_, q)| q.t < t0)
        .take_while(|(_, q)| q.t <= until)
        .find_map(|(i, q)| {
            let k = row_at(rows, q.t)?;
            (q.t - rows.get(k)?.t <= STALE_MS && past(q.p, line(k)) > NEAR).then_some((i, k))
        })?;
    let touch = *own.get(at)?;
    let old = line(k);
    let thr = PAST_FLAT.max(100.0 * step / old);
    let window: Vec<Print> = own
        .iter()
        .skip(at)
        .take_while(|q| q.t <= touch.t + AFTER_MS)
        .copied()
        .collect();
    let (mut furthest, mut max_past, mut max_turn) = (touch.p, f64::NEG_INFINITY, 0.0_f64);
    let (mut turn, mut pass, mut flat, mut counted) = (None, None, None, None);
    for (i, q) in window.iter().enumerate() {
        if up * (q.p - furthest) > 0.0 {
            furthest = q.p;
        }
        let back = -up * (q.p / furthest - 1.0) * 100.0;
        let over = past(q.p, old);
        max_past = max_past.max(over);
        max_turn = max_turn.max(back);
        if turn.is_none() && back >= TURN {
            turn = Some(i);
        }
        if pass.is_none() && over >= PAST_KIND {
            pass = Some(i);
        }
        if flat.is_none() && over >= PAST_FLAT {
            flat = Some(i);
        }
        if counted.is_none() && over >= thr {
            counted = Some(*q);
        }
    }
    let first = |pass: Option<usize>| match (pass, turn) {
        (Some(a), Some(b)) if a < b => 1,
        (Some(_), None) => 1,
        (_, Some(_)) => 2,
        (None, None) => 3,
    };
    let clock = match counted {
        None => Clock::NoPass,
        Some(q) if rows.get(k + 1).is_none_or(|r| q.t < r.t) => Clock::BeforeRow,
        Some(q) => rows
            .iter()
            .enumerate()
            .skip(k + 1)
            .take_while(|(_, r)| r.t <= q.t)
            .find(|(j, _)| past(q.p, line(*j)) <= thr)
            .map_or(Clock::NoRow, |(_, r)| Clock::After(q.t - r.t)),
    };
    let after_moved = rows
        .iter()
        .enumerate()
        .skip(k + 1)
        .take_while(|(_, r)| r.t <= touch.t + AFTER_MS)
        .find(|(j, _)| past(line(*j), old) >= MOVED)
        .map(|(_, r)| {
            let before = window.iter().any(|q| q.t < r.t && past(q.p, old) >= thr);
            if before {
                return None;
            }
            window
                .iter()
                .find(|q| q.t >= r.t && past(q.p, old) >= thr)
                .map(|q| q.t - r.t)
        });
    Some(Hit {
        touch: touch.t,
        touch_price: touch.p,
        old,
        kind: first(pass),
        after_turn: matches!((pass, turn), (Some(a), Some(b)) if b < a),
        gate: first(flat),
        clock,
        after_moved,
        max_past,
        max_turn,
        turn_ms: turn.and_then(|i| window.get(i)).map(|q| q.t - touch.t),
        touch_over: past(touch.p, old),
        moved_half: rows
            .iter()
            .enumerate()
            .skip(k + 1)
            .take_while(|(_, r)| r.t <= touch.t + AFTER_MS)
            .any(|(j, _)| past(line(j), old) >= PAST_KIND),
    })
}

#[derive(Clone, Debug)]
struct Blow {
    coin: String,
    sd: i8,
    t0: i64,
    /// the last ms of the touch: the full extreme, 1 s after the blow at least
    until: i64,
    bound: f64,
    /// came within 0.1 % of the wall of stamp + 0 by `wall-beyond.tsv`
    at_wall: bool,
}

struct Row {
    blow: Blow,
    line: usize,
    hit: Hit,
}

fn blows(a: &Args) -> Result<BTreeMap<String, Vec<Blow>>> {
    let (head, lines) = tsv::open(&a.ends)?;
    let at = tsv::places(&head, ["coin", "sd", "t0", "t_e"])?;
    let mut extreme: HashMap<(String, i8, i64), i64> = HashMap::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t0, t] = tsv::fields(&line, &at)?;
        if let Ok(t) = t.parse() {
            extreme.insert((coin.to_string(), tsv::parse(sd)?, tsv::parse(t0)?), t);
        }
    }
    let (head, lines) = tsv::open(&a.beyond)?;
    let at = tsv::places(&head, ["sym", "sd", "t_blow", "bound", "max_d_0"])?;
    let mut out: BTreeMap<String, Vec<Blow>> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [sym, sd, t0, bound, over] = tsv::fields(&line, &at)?;
        if sym == DROPPED {
            continue;
        }
        let sd: i8 = tsv::parse(sd)?;
        let t0: i64 = tsv::parse(t0)?;
        let end = extreme
            .get(&(sym.to_string(), sd, t0))
            .with_context(|| format!("no full extreme for {sym} {sd} {t0}"))?;
        out.entry(sym.to_string()).or_default().push(Blow {
            coin: sym.to_string(),
            sd,
            t0,
            until: (*end).max(t0 + WINDOW_MS),
            bound: tsv::parse(bound)?,
            at_wall: over.parse::<f64>().is_ok_and(|x| x > NEAR),
        });
    }
    Ok(out)
}

fn read(a: &Args, coin: &str, list: &[Blow]) -> (Vec<Row>, usize, usize) {
    let rows = marks(&a.marks, coin);
    let mut tape = CoinTape::with_last_day(a.tape.clone(), coin, LAST_DAY);
    let mut out = Vec::new();
    let (mut lost, mut unread) = (0, 0);
    for b in list {
        let step = tape.day_tick(b.t0.div_euclid(DAY_MS)).unwrap_or(0.0);
        let (s, _, bm) = tape.slice_usd_bm(b.t0, b.until + AFTER_MS + 1, b.t0);
        unread += usize::from(!s.ok);
        let prints: Vec<Print> =
            s.t.iter()
                .zip(&s.pe8)
                .zip(&bm)
                .map(|((&t, &p), &bm)| Print {
                    t,
                    p: super::f(p) / 1e8,
                    bm,
                })
                .collect();
        for (line, inside) in INSIDE.iter().enumerate() {
            if line == 0 && !b.at_wall {
                continue;
            }
            match walk(
                &prints,
                &rows,
                b.sd,
                (b.t0, b.until),
                b.bound - inside,
                step,
            ) {
                Some(hit) => out.push(Row {
                    blow: b.clone(),
                    line,
                    hit,
                }),
                None => lost += usize::from(line == 0),
            }
        }
    }
    (out, lost, unread)
}

/// Shares of kind 1: the wall, the two lines, and the wall less each line. Sums: (blows, kind 1) a line.
fn shares(s: &[f64]) -> Vec<f64> {
    let share: Vec<f64> = s
        .chunks_exact(2)
        .map(|c| match c {
            [all, one] => 100.0 * one / all,
            _ => f64::NAN,
        })
        .collect();
    let wall = share.first().copied().unwrap_or(f64::NAN);
    let mut out = share.clone();
    out.extend(share.iter().skip(1).map(|x| wall - x));
    out
}

fn items(rows: &[&Row]) -> Vec<Item> {
    rows.iter()
        .map(|r| {
            let (day, block) = clusters(&r.blow.coin, r.blow.t0);
            let mut sums = vec![0.0; 2 * INSIDE.len()];
            if let Some([all, one]) = sums.get_mut(2 * r.line..2 * r.line + 2) {
                *all = 1.0;
                *one = f64::from(r.hit.kind == 1);
            }
            Item { day, block, sums }
        })
        .collect()
}

/// ms bins: 0 - 50, 50 - 250, 250 - 1 000, a later row
fn bin(ms: i64) -> usize {
    [50, 250, 1_000].iter().filter(|&&x| ms >= x).count()
}

/// The page's word from the two differences (wall less line, points).
pub(crate) fn word(diff: &[(f64, f64)]) -> &'static str {
    if diff.iter().all(|&(_, hi)| hi < 0.0) {
        "the wall ends the stick"
    } else if diff.iter().all(|&(lo, _)| lo > -20.0) {
        "held, not over"
    } else {
        "not decidable"
    }
}

fn counts(out: &mut String, name: &str, rows: &[&Row]) {
    let k = |x: u8| rows.iter().filter(|r| r.hit.kind == x).count();
    let days: BTreeMap<String, (usize, usize)> = rows.iter().fold(BTreeMap::new(), |mut m, r| {
        let e = m.entry(clusters(&r.blow.coin, r.blow.t0).0).or_default();
        e.0 += 1;
        e.1 += usize::from(r.hit.kind == 1);
        m
    });
    let vote = 100.0 * days.values().map(|&(a, b)| n(b) / n(a)).sum::<f64>() / n(days.len());
    let coins: BTreeSet<&str> = rows.iter().map(|r| r.blow.coin.as_str()).collect();
    let past: Vec<f64> = rows.iter().map(|r| r.hit.max_past).collect();
    let back: Vec<f64> = rows.iter().map(|r| r.hit.max_turn).collect();
    let _ = writeln!(
        out,
        "{name}\tblows {}\tcoins {}\tcoin-days {}\tkind 1/2/3 {}/{}/{}\tkind 1 of 100 {:.1}\tone vote a coin-day {vote:.1}\tturned then past {}\tpast old line 10/50/90 {:.2}/{:.2}/{:.2}\tturn 10/50/90 {:.2}/{:.2}/{:.2}",
        rows.len(),
        coins.len(),
        days.len(),
        k(1),
        k(2),
        k(3),
        100.0 * n(k(1)) / n(rows.len()),
        rows.iter().filter(|r| r.hit.after_turn).count(),
        quantile(&past, 0.1),
        quantile(&past, 0.5),
        quantile(&past, 0.9),
        quantile(&back, 0.1),
        quantile(&back, 0.5),
        quantile(&back, 0.9),
    );
}

fn clock(out: &mut String, rows: &[Row]) {
    for (line, name) in NAMES.iter().enumerate() {
        let v: Vec<&Row> = rows.iter().filter(|r| r.line == line).collect();
        let c = |x: Clock| v.iter().filter(|r| r.hit.clock == x).count();
        if line == 0 {
            let mut bins = [0usize; 4];
            for r in &v {
                if let Clock::After(ms) = r.hit.clock {
                    if let Some(b) = bins.get_mut(bin(ms)) {
                        *b += 1;
                    }
                }
            }
            let _ = writeln!(
                out,
                "clock {name}: passes after a row that let it, ms 0-50 / 50-250 / 250-1000 / later: {bins:?}; before the next row {}; no row allows it {}; no pass in 10 s {}",
                c(Clock::BeforeRow),
                c(Clock::NoRow),
                c(Clock::NoPass)
            );
        }
        let moved: Vec<Option<i64>> = v.iter().filter_map(|r| r.hit.after_moved).collect();
        let mut bins = [0usize; 4];
        for ms in moved.iter().flatten() {
            if let Some(b) = bins.get_mut(bin(*ms)) {
                *b += 1;
            }
        }
        let _ = writeln!(
            out,
            "after a row that moved {name} 0.1 % on: blows with such a row {}; first pass after it, the same bins {bins:?}; passed before it or never {}",
            moved.len(),
            moved.iter().filter(|x| x.is_none()).count()
        );
    }
}

/// The word without the coin and without the day that hold the most blows at the wall.
fn without(out: &mut String, rows: &[Row]) {
    type Key = fn(&Row) -> String;
    let keys: [(&str, Key); 2] = [
        ("coin", |r| r.blow.coin.clone()),
        ("day", |r| r.blow.t0.div_euclid(DAY_MS).to_string()),
    ];
    for (what, key) in keys {
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for r in rows.iter().filter(|r| r.line == 0) {
            *count.entry(key(r)).or_default() += 1;
        }
        let Some((top, k)) = count.into_iter().max_by_key(|x| x.1) else {
            continue;
        };
        let rest: Vec<&Row> = rows.iter().filter(|r| key(r) != top).collect();
        let e = boot(&items(&rest), shares);
        let _ = writeln!(
            out,
            "without the largest {what} ({top}, {k} blows at the wall): shares {:.1} / {:.1} / {:.1}; wall less line-2 {}, less line-3 {}",
            e.first().map_or(f64::NAN, |x| x.point),
            e.get(1).map_or(f64::NAN, |x| x.point),
            e.get(2).map_or(f64::NAN, |x| x.point),
            e.get(3).map_or_else(String::new, super::draws::Est::text),
            e.get(4).map_or_else(String::new, super::draws::Est::text),
        );
    }
}

/// Attacks on the word: jumps through a line, the lines without the blows that also came to the wall, and the wall where the rows did
/// make room.
fn attacks(out: &mut String, rows: &[Row]) {
    let at_wall: BTreeSet<(&str, i64)> = rows
        .iter()
        .filter(|r| r.line == 0)
        .map(|r| (r.blow.coin.as_str(), r.blow.t0))
        .collect();
    type Keep<'a> = Box<dyn Fn(&Row) -> bool + 'a>;
    let keeps: [(&str, Keep); 2] = [
        (
            "without touches that jumped over 0.1 % past the line",
            Box::new(|r| r.hit.touch_over <= -NEAR),
        ),
        (
            "lines without the blows that also came to the wall (chosen by what came later)",
            Box::new(|r| r.line == 0 || !at_wall.contains(&(r.blow.coin.as_str(), r.blow.t0))),
        ),
    ];
    for (name, keep) in keeps {
        let v: Vec<&Row> = rows.iter().filter(|r| keep(r)).collect();
        let e = boot(&items(&v), shares);
        let count = |l: usize| v.iter().filter(|r| r.line == l).count();
        let share = |i: usize| e.get(i).map_or(f64::NAN, |x| x.point);
        let _ = writeln!(
            out,
            "{name}: blows {}/{}/{}; shares {:.1} / {:.1} / {:.1}; wall less line-2 {}, less line-3 {}",
            count(0),
            count(1),
            count(2),
            share(0),
            share(1),
            share(2),
            e.get(3).map_or_else(String::new, super::draws::Est::text),
            e.get(4).map_or_else(String::new, super::draws::Est::text),
        );
    }
    for (line, name) in NAMES.iter().enumerate() {
        let v: Vec<&Row> = rows.iter().filter(|r| r.line == line).collect();
        let ms: Vec<f64> = v
            .iter()
            .filter_map(|r| r.hit.turn_ms)
            .map(super::f)
            .collect();
        let ever = v
            .iter()
            .filter(|r| r.hit.kind == 1 || r.hit.after_turn)
            .count();
        let _ = writeln!(
            out,
            "{name}: ms from the touch to the turn of 2 %, 10/50/90: {:.0}/{:.0}/{:.0} on {} blows, under 100 ms {}; 0.5 % past within 10 s whatever turned first {ever} of {}",
            quantile(&ms, 0.1),
            quantile(&ms, 0.5),
            quantile(&ms, 0.9),
            ms.len(),
            ms.iter().filter(|x| **x < 100.0).count(),
            v.len()
        );
    }
    for (line, name) in NAMES.iter().enumerate() {
        for (what, moved) in [
            ("a row moved it 0.5 % on in 10 s", true),
            ("no such row", false),
        ] {
            let v: Vec<&Row> = rows
                .iter()
                .filter(|r| r.line == line && r.hit.moved_half == moved)
                .collect();
            let k = v.iter().filter(|r| r.hit.kind == 1).count();
            let _ = writeln!(out, "{name}, {what}: kind 1 {k} of {}", v.len());
        }
    }
}

fn table(rows: &[Row]) -> String {
    let mut t = String::from(
        "sym\tsd\tt_blow\tbound\tline\tt_touch\ttouch_price\told_line\tkind\tafter_turn\tgate_002\tclock\tmax_past_pct\tmax_turn_pct\ttouch_over_pct\trow_moved_half\tturn_ms\n",
    );
    for r in rows {
        let h = &r.hit;
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.10}\t{}\t{}\t{}\t{:?}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}",
            r.blow.coin,
            r.blow.sd,
            r.blow.t0,
            r.blow.bound,
            NAMES.get(r.line).copied().unwrap_or("?"),
            h.touch,
            h.touch_price,
            h.old,
            h.kind,
            u8::from(h.after_turn),
            h.gate,
            h.clock,
            h.max_past,
            h.max_turn,
            h.touch_over,
            u8::from(h.moved_half),
            h.turn_ms.map_or_else(|| "-".into(), |x| x.to_string()),
        );
    }
    t
}

pub(super) fn run(a: &Args) -> Result<String> {
    let jobs: Vec<(String, Vec<Blow>)> = blows(a)?.into_iter().collect();
    let all: usize = jobs.iter().map(|j| j.1.len()).sum();
    let read = by_key(&jobs, a.threads, |coin, list| read(a, coin, list));
    let lost: usize = read.iter().map(|x| x.1).sum();
    let unread: usize = read.iter().map(|x| x.2).sum();
    let rows: Vec<Row> = read.into_iter().flat_map(|x| x.0).collect();
    let wall: Vec<&Row> = rows.iter().filter(|r| r.line == 0).collect();
    let gate = |x: u8| wall.iter().filter(|r| r.hit.gate == x).count();
    ensure!(
        wall.len() == 75 && lost == 0 && (gate(1), gate(2), gate(3)) == (23, 51, 1),
        "the gate of A: {} blows at the wall, {lost} not found, at 0.02 % {}/{}/{} against 75, 23/51/1",
        wall.len(),
        gate(1),
        gate(2),
        gate(3)
    );
    let mut out = format!(
        "A. blows of 8 % and more {all}; tapes not whole {unread}; gate: 75 at the wall, at 0.02 % straight on / turned first / neither 23/51/1\n"
    );
    for (line, name) in NAMES.iter().enumerate() {
        let v: Vec<&Row> = rows.iter().filter(|r| r.line == line).collect();
        counts(&mut out, name, &v);
        for (side, sd) in [("falls", 1i8), ("rises", -1)] {
            let s: Vec<&Row> = v.iter().copied().filter(|r| r.blow.sd == sd).collect();
            counts(&mut out, &format!("{name} {side}"), &s);
        }
    }
    let every: Vec<&Row> = rows.iter().collect();
    let e = boot(&items(&every), shares);
    let diff: Vec<(f64, f64)> = e.iter().skip(3).map(|x| x.band(0.05)).collect();
    for (name, x) in NAMES.iter().skip(1).zip(e.iter().skip(3)) {
        let _ = writeln!(
            out,
            "share of kind 1, wall less {name}, points: {}; sees {:.1} (2.8 se)",
            x.text(),
            2.8 * x.se()
        );
    }
    let _ = writeln!(out, "WORD A: {}", word(&diff));
    without(&mut out, &rows);
    attacks(&mut out, &rows);
    clock(&mut out, &rows);
    write(&a.out, "a-blows.tsv", &table(&rows))?;
    Ok(out)
}
