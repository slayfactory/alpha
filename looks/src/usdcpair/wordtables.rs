//! The tables of the pierced-order count: the books blind, the hit, the book's shape, the good fills' book after the sweep, the book against the prints.

use super::books::Key;
use super::engine::f;
use super::pierce::{Episode, Fill, D, DAY_MS};
use super::word::{
    reaches, After, Answer, Question, Sampled, Seen, State, BOOK_MS, LAGS, WINDOWS,
};
use crate::behind::below;
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub(super) fn n(x: usize) -> f64 {
    f(i64::try_from(x).unwrap_or(i64::MAX))
}

pub(super) fn pct(part: usize, all: usize) -> String {
    if all == 0 {
        "-".into()
    } else {
        format!("{:.1}", 100.0 * n(part) / n(all))
    }
}

fn q(mut v: Vec<f64>, at: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) * at / 100)
        .copied()
        .unwrap_or(f64::NAN)
}

/// The kind of an episode by the book standing when the fair passed our price.
fn booked(s: &Seen) -> Option<State> {
    s.standing.filter(|x| x.age <= BOOK_MS)
}

/// Hit within `h` ms: the opposite quote stands at our price or through it at `pass` or in a state stamped in the window.
fn hit(e: &Episode, s: &Seen, h: i64) -> Option<State> {
    let standing = booked(s)?;
    std::iter::once(standing)
        .chain(s.later.iter().filter(|x| x.0 <= h).map(|x| x.1))
        .find(|x| reaches(e.first.buy, e.first.px, x))
}

/// 2.5 and 97.5 percentiles of a share under 4 000 draws of the coin-days, seed 1.
fn band(clusters: &[(usize, usize)]) -> (f64, f64) {
    let mut state = 1u64;
    let mut v: Vec<f64> = (0..4_000)
        .map(|_| {
            let (mut hits, mut all) = (0, 0);
            for _ in 0..clusters.len() {
                if let Some(c) = clusters.get(below(&mut state, clusters.len())) {
                    hits += c.0;
                    all += c.1;
                }
            }
            n(hits) / n(all.max(1))
        })
        .collect();
    v.sort_by(f64::total_cmp);
    let at = |k: usize| v.get(k).copied().unwrap_or(f64::NAN) * 100.0;
    (at(99), at(3_899))
}

pub(super) fn blind_books(s: &mut String, q_: &Question, answers: &[(Key, Answer)]) {
    let present = answers.iter().filter(|a| a.1.hour.present).count();
    let _ = writeln!(s, "\n## The books, blind (no quote is compared with our price)\n\n- Coin-hours asked {}, held {present}, absent at the vendor {}.", answers.len(), answers.len() - present);
    let after: Vec<f64> = answers
        .iter()
        .filter_map(|a| a.1.hour.snapshot_after)
        .map(f)
        .collect();
    let _ = writeln!(s, "- First snapshot, ms after the hour's start: median {:.0}, worst {:.0}; hours without one: {}.", q(after.clone(), 50), q(after.clone(), 100), present - after.len());
    let gaps: Vec<f64> = answers
        .iter()
        .flat_map(|a| a.1.gaps.iter().map(|&g| f(g)))
        .collect();
    let _ = writeln!(s, "- Between two book messages, ms: 1st percentile {:.0}, 10th {:.0}, median {:.0}, 90th {:.0}, 99th {:.0}; chain breaks: {}.", q(gaps.clone(), 1), q(gaps.clone(), 10), q(gaps.clone(), 50), q(gaps.clone(), 90), q(gaps, 99), answers.iter().map(|a| u64::from(a.1.hour.breaks)).sum::<u64>());
    for (d, list) in q_.asked.books.iter().enumerate() {
        let mut ages = Vec::new();
        let (mut none, mut missing) = (0, 0);
        for a in answers {
            for (_, _, seen) in a.1.seen.iter().filter(|x| x.0 == d) {
                match seen.standing {
                    Some(st) if st.age <= BOOK_MS => ages.push(f(st.age)),
                    _ => {
                        none += 1;
                        missing += usize::from(!a.1.hour.present);
                    }
                }
            }
        }
        let _ = writeln!(s, "- D {} %: {} episodes; no book in the 1 s before: {none} ({missing} of them with no hour at the vendor); age of the book at the pass, ms: median {:.0}, 90th {:.0}.", D.get(d).copied().unwrap_or(0.0) * 100.0, list.len(), q(ages.clone(), 50), q(ages, 90));
    }
}

pub(super) fn hit_tables(s: &mut String, q_: &Question, answers: &[(Key, Answer)]) {
    let mut blind_side = String::from("\n### What the quote test cannot see\n\nA taker who would sell into our bid because it is there leaves no trace in a tape without it. It bears on the episodes where our price would have been first on its side.\n\n| D % | with a book | our price first on its side at the pass | of them a taker of that side printed within 4 ms | within 100 ms | a print at our very price within 1 s |\n|---|---|---|---|---|---|\n");
    let _ = writeln!(s, "\n## The pierced order\n\nHit = the best opposite quote stands at our price or through it between the ms the fair passed our price and our move's arrival.\n\n| D % | episodes | no book in 1 s | hit in 4 ms | share of all % (band over coin-days) | share of those with a book % | 8 ms | 20 ms | 100 ms | $ at our price or better when hit: median / 10th / 90th | gone again by 4 ms | hit only by a state after the pass | hit before the move already on its way |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut word = None;
    for (d, list) in q_.asked.books.iter().enumerate() {
        let mut seen: Vec<Seen> = vec![Seen::default(); list.len()];
        for a in answers {
            for (_, i, got) in a.1.seen.iter().filter(|x| x.0 == d) {
                if let Some(slot) = seen.get_mut(*i) {
                    slot.clone_from(got);
                }
            }
        }
        let mut days: BTreeMap<(&str, i64), (usize, usize)> = BTreeMap::new();
        let (mut hits, mut gone, mut late, mut early, mut usd, mut none) =
            ([0usize; 4], 0, 0, 0, Vec::new(), 0);
        for (e, got) in list.iter().zip(&seen) {
            let c = days
                .entry((&e.coin, e.first.pass.div_euclid(DAY_MS)))
                .or_default();
            c.1 += 1;
            let Some(standing) = booked(got) else {
                none += 1;
                continue;
            };
            for (k, &h) in WINDOWS.iter().enumerate() {
                if let Some(at) = hit(e, got, h) {
                    if let Some(v) = hits.get_mut(k) {
                        *v += 1;
                    }
                    if k == 0 {
                        c.0 += 1;
                        usd.push(at.usd);
                        late += usize::from(!reaches(e.first.buy, e.first.px, &standing));
                        let end = got
                            .later
                            .iter()
                            .take_while(|x| x.0 <= 4)
                            .last()
                            .map_or(standing, |x| x.1);
                        gone += usize::from(!reaches(e.first.buy, e.first.px, &end));
                    }
                }
            }
            early +=
                usize::from(hit(e, got, (e.first.arrives - e.first.pass - 1).max(0)).is_some());
        }
        let booked_ones: Vec<(&Episode, &Seen)> = list
            .iter()
            .zip(&seen)
            .filter(|x| booked(x.1).is_some())
            .collect();
        let first_on_side = |e: &Episode, s: &State| {
            if e.first.buy {
                s.bid.is_none_or(|b| b <= e.first.px * (1.0 + 1e-9))
            } else {
                s.ask.is_none_or(|a| a >= e.first.px * (1.0 - 1e-9))
            }
        };
        let top: Vec<&Seen> = booked_ones
            .iter()
            .filter(|x| booked(x.1).is_some_and(|st| first_on_side(x.0, &st)))
            .map(|x| x.1)
            .collect();
        let _ = writeln!(
            blind_side,
            "| {} | {} | {} | {} | {} | {} |",
            D.get(d).copied().unwrap_or(0.0) * 100.0,
            booked_ones.len(),
            top.len(),
            top.iter().filter(|x| x.takers[0]).count(),
            top.iter().filter(|x| x.takers[1]).count(),
            booked_ones.iter().filter(|x| x.1.at_price).count(),
        );
        let [h4, h8, h20, h100] = hits;
        let (low, high) = band(&days.values().copied().collect::<Vec<_>>());
        let _ = writeln!(
            s,
            "| {} | {} | {none} | {h4} | {} ({low:.1} … {high:.1}) | {} | {} | {} | {} | {:.0} / {:.0} / {:.0} | {gone} | {late} | {early} |",
            D.get(d).copied().unwrap_or(0.0) * 100.0,
            list.len(),
            pct(h4, list.len()),
            pct(h4, list.len() - none),
            pct(h8, list.len()),
            pct(h20, list.len()),
            pct(h100, list.len()),
            q(usd.clone(), 50),
            q(usd.clone(), 10),
            q(usd, 90),
        );
        if d == 0 {
            word = Some((h4, list.len(), low, high, none));
        }
    }
    if let Some((hit, all, low, high, none)) = word {
        let verdict = if 2 * hit > all {
            "The stale order is hit"
        } else {
            "The stale order is not hit (not more than half)"
        };
        s.push_str(&blind_side);
        let _ = writeln!(s, "\n**The word: {verdict}.** D 1 %, 4 ms: {hit} of {all} = {} % (band {low:.1} … {high:.1}); with every no-book episode counted as a hit it would be {} %.", pct(hit, all), pct(hit + none, all));
    }
}

pub(super) fn shape_tables(s: &mut String, q_: &Question, answers: &[(Key, Answer)]) {
    let all = |pick: &dyn Fn(&Sampled) -> &Vec<f64>| -> Vec<f64> {
        answers
            .iter()
            .flat_map(|a| pick(&a.1.sampled).iter().copied())
            .collect()
    };
    let (spread, u1, u3, age) = (
        all(&|x| &x.spread_bps),
        all(&|x| &x.usd01),
        all(&|x| &x.usd03),
        all(&|x| &x.age_ms),
    );
    let _ = writeln!(s, "\n## The USDC book in the hours of the D 1 % episodes (a look a second)\n\n| what | median | worst tenth |\n|---|---|---|");
    let _ = writeln!(
        s,
        "| spread, bps | {:.1} | {:.1} |",
        q(spread.clone(), 50),
        q(spread.clone(), 90)
    );
    let _ = writeln!(
        s,
        "| $ within 0.1 % of the best price, a side | {:.0} | {:.0} |",
        q(u1.clone(), 50),
        q(u1, 10)
    );
    let _ = writeln!(
        s,
        "| $ within 0.3 % of the best price, a side | {:.0} | {:.0} |",
        q(u3.clone(), 50),
        q(u3, 10)
    );
    let _ = writeln!(
        s,
        "| age of the best quote, ms | {:.0} | {:.0} |\n\nLooks: {}.",
        q(age.clone(), 50),
        q(age, 90),
        spread.len()
    );
    let _ = writeln!(s, "\n## The good fills of D 1 %, 4 ms: the book after the sweep\n\nBook states only. Quotes are told from the fair at the fill, our way positive (bps); the side we leave to: the bids for a buy. A state older than 1 s is no book; «stamped after the sweep» counts the states stamped after the ms of the print that filled, the rest are the book from before it or inside it.\n\n| ms after | fills with a book | stamped after the sweep | quote we leave to: median / worst tenth | other quote: median / worst tenth | $ at it: median / 10th | $ within 0.1 %: median / 10th | $ within 0.3 %: median / 10th |\n|---|---|---|---|---|---|---|---|");
    let marks = WINDOWS
        .iter()
        .map(|h| h.to_string())
        .chain(std::iter::once("the first state after".to_string()));
    for (w, mark) in marks.enumerate() {
        let rows: Vec<(Fill, After)> = answers
            .iter()
            .flat_map(|a| a.1.after.iter().filter(|x| x.1 == w))
            .filter_map(|x| Some((q_.asked.good.get(x.0)?.1, x.2)))
            .collect();
        let quote = |exit: bool| -> Vec<f64> {
            rows.iter()
                .map(|(g, a)| {
                    let sg = if g.buy { 1.0 } else { -1.0 };
                    let p = if g.buy == exit { a.bid } else { a.ask };
                    sg * (p / g.fair - 1.0) * 1e4
                })
                .collect()
        };
        let usd = |k: usize| -> Vec<f64> {
            rows.iter()
                .filter_map(|x| x.1.usd.get(k).copied())
                .collect()
        };
        let _ = writeln!(
            s,
            "| {mark} | {} of {} | {} | {:.1} / {:.1} | {:.1} / {:.1} | {:.0} / {:.0} | {:.0} / {:.0} | {:.0} / {:.0} |",
            rows.len(),
            q_.asked.good.len(),
            rows.iter().filter(|x| x.1.stamped_after).count(),
            q(quote(true), 50),
            q(quote(true), 10),
            q(quote(false), 50),
            q(quote(false), 90),
            q(usd(0), 50),
            q(usd(0), 10),
            q(usd(1), 50),
            q(usd(1), 10),
            q(usd(2), 50),
            q(usd(2), 10),
        );
    }
}

pub(super) fn attack_tables(s: &mut String, answers: &[(Key, Answer)]) {
    let crossed: usize = answers.iter().map(|a| a.1.sampled.crossed).sum();
    let states: usize = answers.iter().map(|a| a.1.sampled.states).sum();
    let _ = writeln!(s, "\n## The book against the prints (hours of the D 1 % episodes)\n\n- Crossed states (best bid at or over best ask): {crossed} of {states}.\n\nThe first print of each taker's millisecond against the best quote of the book standing at T - 1 + lag:\n\n| lag, ms | prints | at the best quote % | inside the spread % | past the best % |\n|---|---|---|---|---|");
    for (k, lag) in LAGS.iter().enumerate() {
        let mut sum = [0usize; 4];
        for a in answers {
            if let Some(c) = a.1.sampled.lag.get(k) {
                sum.iter_mut().zip(c).for_each(|(s, v)| *s += v);
            }
        }
        let [all, at, inside, past] = sum;
        let _ = writeln!(
            s,
            "| {lag:+} | {all} | {} | {} | {} |",
            pct(at, all),
            pct(inside, all),
            pct(past, all)
        );
    }
}
