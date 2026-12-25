//! What the pierced-order count asks the books about: the episodes with no print beside them (all of them at D 1 %, 300 drawn at 0.5 %) and the good fills at 1 %; all from the tapes, no book read here.

use super::books::{Key, HOUR_MS};
use super::engine::f;
use super::pierce::{self, Episode, Fill, Found, D};
use super::Contract;
use crate::behind::below;
use anyhow::{anyhow, bail, Result};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Episodes of D 0.5 % drawn, seed 1.
const DRAWN: usize = 300;

pub struct Asked {
    /// per threshold of `D`: every episode, with and without a print
    pub episodes: [Vec<Episode>; 2],
    /// the episodes without a print: all at 1 %, the drawn ones at 0.5 %
    pub books: [Vec<Episode>; 2],
    /// the fills at 1 % with 500 $ and more that had not gone half of D: (coin, fill)
    pub good: Vec<(String, Fill)>,
    pub fills: [usize; 2],
    /// fills at 1 % with 500 $ and more that had gone half of D
    pub gone: usize,
}

fn found(tape: &Path, store: &Path, coins: &[&Contract]) -> Result<Vec<[Found; 2]>> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<[Found; 2]>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(c) = coins.get(i) else { break };
                let got = pierce::coin(tape, store, c);
                if let Ok(mut d) = done.lock() {
                    d.push((i, got));
                }
            });
        }
    });
    let mut done = done.into_inner().map_err(|_| anyhow!("a thread failed"))?;
    done.sort_by_key(|x| x.0);
    if done.len() != coins.len() {
        bail!("{} of {} coins came back", done.len(), coins.len());
    }
    done.into_iter().map(|x| x.1).collect()
}

/// Everything the books are asked about, the coins in the order of their names.
pub fn asked(tape: &Path, store: &Path, contracts: &[Contract]) -> Result<Asked> {
    let coins: Vec<&Contract> = contracts
        .iter()
        .filter(|c| c.cause == "ok" && !c.major())
        .collect();
    let mut out = Asked {
        episodes: Default::default(),
        books: Default::default(),
        good: Vec::new(),
        fills: [0; 2],
        gone: 0,
    };
    for (c, per_d) in coins.iter().zip(found(tape, store, &coins)?) {
        for ((list, n), got) in out
            .episodes
            .iter_mut()
            .zip(out.fills.iter_mut())
            .zip(&per_d)
        {
            list.extend(pierce::episodes(&c.usdc, got));
            *n += got.fills.iter().filter(|x| x.deep_age <= 1_000).count();
        }
        let big = D.first().copied().unwrap_or(0.0);
        for x in per_d.first().map_or(&[][..], |g| &g.fills) {
            if x.deep_age <= 1_000 && x.usd >= 500.0 {
                if x.a8 <= -big / 2.0 {
                    out.gone += 1;
                } else {
                    out.good.push((c.usdc.clone(), *x));
                }
            }
        }
    }
    let [one, half] = &out.episodes;
    out.books[0] = one.iter().filter(|e| !e.printed).cloned().collect();
    let mut rest: Vec<Episode> = half.iter().filter(|e| !e.printed).cloned().collect();
    let mut state = 1u64;
    let mut drawn = Vec::new();
    while drawn.len() < DRAWN && !rest.is_empty() {
        let i = below(&mut state, rest.len());
        drawn.push(rest.swap_remove(i));
    }
    out.books[1] = drawn;
    Ok(out)
}

/// The coin-hours a list of moments needs: the moment's hour, the one before it in its first minute, the one after it in its last.
pub fn hours_of(moments: impl Iterator<Item = (String, i64)>) -> Vec<Key> {
    let mut out: Vec<Key> = Vec::new();
    for (coin, t) in moments {
        let h = t.div_euclid(HOUR_MS);
        let into = t - h * HOUR_MS;
        out.push((coin.clone(), h));
        if into < 1_000 {
            out.push((coin.clone(), h - 1));
        }
        if into >= HOUR_MS - 100 {
            out.push((coin, h + 1));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The blind counts of the episodes, beside the critic's own.
pub fn counts(a: &Asked) -> String {
    let mut s = String::from("## The critic's episodes again (open half, 38 contracts, 4 ms)\n\n| D % | episodes | with a print within 1 s | without | print fills (deep not silent) | coins / coin-days of those without | the critic's |\n|---|---|---|---|---|---|---|\n");
    for (i, d) in D.iter().enumerate() {
        let all = a.episodes.get(i).map_or(&[][..], Vec::as_slice);
        let no: Vec<&Episode> = all.iter().filter(|e| !e.printed).collect();
        let mut coins: Vec<&str> = no.iter().map(|e| e.coin.as_str()).collect();
        coins.dedup();
        let mut days: Vec<(&str, i64)> = no
            .iter()
            .map(|e| (e.coin.as_str(), e.first.t.div_euclid(pierce::DAY_MS)))
            .collect();
        days.sort_unstable();
        days.dedup();
        let his = if i == 0 {
            "269 / 61 / 208, 232 fills"
        } else {
            "1 604 / 583 / 1 021, 1 970 fills"
        };
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} / {} | {his} |",
            d * 100.0,
            all.len(),
            all.len() - no.len(),
            no.len(),
            a.fills.get(i).copied().unwrap_or(0),
            coins.len(),
            days.len()
        );
    }
    let depth = |i: usize| {
        let v: Vec<f64> = a
            .books
            .get(i)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|e| e.first.depth)
            .collect();
        100.0 * v.iter().sum::<f64>() / f(i64::try_from(v.len().max(1)).unwrap_or(1))
    };
    let _ = writeln!(s, "\n- Good fills at D 1 % (500 $+, not gone half of D): {} (the critic's 114); gone half of D and more: {} (his 25).", a.good.len(), a.gone);
    let _ = writeln!(s, "- Books asked: {} episodes at D 1 %, {} drawn at D 0.5 % (seed 1); mean depth past our price at the first cross: {:.3} % and {:.3} %.", a.books[0].len(), a.books[1].len(), depth(0), depth(1));
    let late = a.books[0]
        .iter()
        .filter(|e| e.first.arrives < e.first.pass + 4)
        .count();
    let apart = a.books[0]
        .iter()
        .filter(|e| e.first.t > e.first.pass)
        .count();
    let _ = writeln!(s, "- At D 1 %: an earlier move was already on its way (arrives in under 4 ms) in {late}; the fair passed our price before it was 0.1 % through in {apart}.");
    s
}
