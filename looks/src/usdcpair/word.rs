//! The two stages of the pierced-order count: `blind` (episodes, books fetched, what the books are like; no quote is compared with our price) and `word` (the hit).

use super::books::{self, Book, Key, HOUR_MS};
use super::engine::{f, Print};
use super::episodes::{self, Asked};
use super::feed::{thin_day, thin_path};
use super::pierce::{Episode, Fill, D, DAY_MS};
use super::wordtables::{attack_tables, blind_books, hit_tables, shape_tables};
use super::Contract;
use alpha::breakout::xgrid::xcols::date_of_day;
use anyhow::{anyhow, bail, Result};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub(super) const WINDOWS: [i64; 4] = [4, 8, 20, 100];
/// A book state older than this is no book.
pub(super) const BOOK_MS: i64 = 1_000;
/// The book's stamp is tried this far from the print's, ms (the book of T - 1 + lag).
pub(super) const LAGS: [i64; 9] = [-200, -100, -20, -4, 0, 4, 20, 100, 200];

/// The book standing at a moment.
#[derive(Clone, Copy)]
pub(super) struct State {
    pub(super) age: i64,
    pub(super) bid: Option<f64>,
    pub(super) ask: Option<f64>,
    /// $ on the opposite side at our price or better
    pub(super) usd: f64,
}

#[derive(Clone, Default)]
pub(super) struct Seen {
    pub(super) standing: Option<State>,
    /// (ms after `pass`, the state) for every state stamped in (pass, pass + 100]
    pub(super) later: Vec<(i64, State)>,
    /// a print of the taker that hits our side inside (pass - 1, pass + 4] and (pass - 1, pass + 100], and one at our very price inside 1 s
    pub(super) takers: [bool; 2],
    pub(super) at_price: bool,
}

/// Our price against the opposite side: a buy of ours is hit by an ask at it or under.
pub(super) fn reaches(buy: bool, px: f64, s: &State) -> bool {
    if buy {
        s.ask.is_some_and(|a| a <= px * (1.0 + 1e-9))
    } else {
        s.bid.is_some_and(|b| b >= px * (1.0 - 1e-9))
    }
}

fn state(book: &Book, at: i64, buy: bool, px: f64) -> State {
    let usd = if buy {
        book.usd(false, |p| p <= px * (1.0 + 1e-9))
    } else {
        book.usd(true, |p| p >= px * (1.0 - 1e-9))
    };
    State {
        age: at - book.t,
        bid: book.best(true),
        ask: book.best(false),
        usd,
    }
}

/// Whether a state may be told as the first after a sweep: stamped after its ms (not before it, not inside it), no later state of the same ms to come, within `BOOK_MS`.
pub(super) fn first_after(stamp: i64, next: i64, sweep: i64) -> bool {
    stamp > sweep && next > stamp && stamp - sweep <= BOOK_MS
}

/// The quotes and $ of the side we leave to, beside a good fill's sweep.
#[derive(Clone, Copy)]
pub(super) struct After {
    /// the state is stamped after the sweep's ms; else it is the book from before the sweep, or inside its ms
    pub(super) stamped_after: bool,
    pub(super) bid: f64,
    pub(super) ask: f64,
    pub(super) usd: [f64; 3],
}

#[derive(Default)]
pub(super) struct Sampled {
    pub(super) spread_bps: Vec<f64>,
    pub(super) usd01: Vec<f64>,
    pub(super) usd03: Vec<f64>,
    pub(super) age_ms: Vec<f64>,
    pub(super) crossed: usize,
    pub(super) states: usize,
    /// per lag: (prints, at the best quote, inside the spread, past it)
    pub(super) lag: [[usize; 4]; 9],
}

/// What one coin-hour answers.
#[derive(Default)]
pub(super) struct Answer {
    pub(super) seen: Vec<(usize, usize, Seen)>,
    pub(super) after: Vec<(usize, usize, After)>,
    pub(super) sampled: Sampled,
    pub(super) hour: books::Hour,
    pub(super) gaps: Vec<i64>,
}

pub(super) struct Question<'a> {
    pub(super) asked: &'a Asked,
    pub(super) dir: &'a Path,
    pub(super) tape: &'a Path,
}

/// The state as a good fill sees it: a lot bought is left by selling into the bids.
fn after(book: &Book, fill: &Fill) -> Option<After> {
    let side = fill.buy;
    let (bid, ask, best) = (book.best(true)?, book.best(false)?, book.best(side)?);
    let at_best = book.usd(side, |p| (p - best).abs() < best * 1e-9);
    Some(After {
        stamped_after: book.t > fill.t,
        bid,
        ask,
        usd: [at_best, book.within(side, 0.001), book.within(side, 0.003)],
    })
}

enum Point {
    Standing(usize, usize),
    After(usize, usize),
    Second,
    Print(usize, Print),
}

impl Question<'_> {
    /// The episodes of this coin whose moment lies in the hour: (threshold, index, episode).
    fn here<'a>(&'a self, key: &'a Key) -> impl Iterator<Item = (usize, usize, &'a Episode)> {
        self.asked
            .books
            .iter()
            .enumerate()
            .flat_map(move |(d, list)| {
                list.iter()
                    .enumerate()
                    .filter(move |(_, e)| {
                        e.coin == key.0 && e.first.pass.div_euclid(HOUR_MS) == key.1
                    })
                    .map(move |(i, e)| (d, i, e))
            })
    }

    fn goods<'a>(&'a self, key: &'a Key) -> impl Iterator<Item = (usize, &'a Fill)> {
        self.asked
            .good
            .iter()
            .enumerate()
            .filter(move |(_, g)| g.0 == key.0 && g.1.t.div_euclid(HOUR_MS) == key.1)
            .map(|(i, g)| (i, &g.1))
    }

    /// `word`: compare quotes with our price too; without it only the books' own shape is read.
    fn hour(&self, key: &Key, word: bool) -> Result<Answer> {
        let mut out = Answer::default();
        let mine: Vec<(usize, usize, Episode)> =
            self.here(key).map(|(d, i, e)| (d, i, e.clone())).collect();
        let good: Vec<(usize, Fill)> = self.goods(key).map(|(i, g)| (i, *g)).collect();
        if mine.is_empty() && good.is_empty() {
            return Ok(out);
        }
        let start = key.1 * HOUR_MS;
        let mut points: Vec<(i64, Point)> = mine
            .iter()
            .map(|(d, i, e)| (e.first.pass, Point::Standing(*d, *i)))
            .collect();
        for (i, g) in &good {
            points.extend(
                WINDOWS
                    .iter()
                    .enumerate()
                    .map(|(w, &h)| (g.t + h, Point::After(*i, w))),
            );
        }
        // the hours of the episodes at D 1 % are the ones the books' own shape is read from
        let shape = mine.iter().any(|x| x.0 == 0);
        if shape {
            points.extend((0..3_600).map(|s| (start + s * 1_000 + 999, Point::Second)));
            let zip = thin_path(self.tape, &key.0, start.div_euclid(DAY_MS));
            if zip.exists() {
                let prints = thin_day(&zip)?;
                let mut before = None;
                for x in prints.iter().filter(|x| x.t.div_euclid(HOUR_MS) == key.1) {
                    // the first print of a taker's millisecond: the one that meets the best quote
                    if before != Some((x.t, x.maker)) {
                        points.extend(
                            LAGS.iter()
                                .enumerate()
                                .map(|(k, &lag)| (x.t - 1 + lag, Point::Print(k, *x))),
                        );
                    }
                    before = Some((x.t, x.maker));
                }
            }
        }
        points.sort_by_key(|p| p.0);
        let mut seen: Vec<Seen> = vec![Seen::default(); mine.len()];
        let mut next_point = 0usize;
        let mut firsts = vec![false; good.len()];
        let mut see = |book: &Book, next: i64, out: &mut Answer| {
            let sample = &mut out.sampled;
            if shape && book.t >= start {
                sample.states += 1;
                if book
                    .best(true)
                    .zip(book.best(false))
                    .is_some_and(|(b, a)| b >= a)
                {
                    sample.crossed += 1;
                }
            }
            if word {
                for ((_, _, e), s) in mine.iter().zip(seen.iter_mut()) {
                    if book.t > e.first.pass && book.t <= e.first.pass + 100 {
                        s.later.push((
                            book.t - e.first.pass,
                            state(book, book.t, e.first.buy, e.first.px),
                        ));
                    }
                }
            }
            // row `WINDOWS.len()` of the good fills: the first state after the sweep
            for ((i, g), done) in good.iter().zip(firsts.iter_mut()) {
                if !*done && first_after(book.t, next, g.t) {
                    *done = true;
                    out.after
                        .extend(after(book, g).map(|a| (*i, WINDOWS.len(), a)));
                }
            }
            while points.get(next_point).is_some_and(|p| p.0 < next) {
                let Some((at, point)) = points.get(next_point) else {
                    break;
                };
                next_point += 1;
                let at = *at;
                if at < book.t {
                    // before the first snapshot: unanswered
                    continue;
                }
                match point {
                    Point::Standing(d, i) => {
                        let k = mine.iter().position(|x| (x.0, x.1) == (*d, *i));
                        if let Some((m, s)) = k.and_then(|k| mine.get(k).zip(seen.get_mut(k))) {
                            s.standing = Some(state(book, at, m.2.first.buy, m.2.first.px));
                        }
                    }
                    Point::After(i, w) => {
                        let Some((_, g)) = good.iter().find(|x| x.0 == *i) else {
                            continue;
                        };
                        if at - book.t > BOOK_MS {
                            continue;
                        }
                        out.after.extend(after(book, g).map(|a| (*i, *w, a)));
                    }
                    Point::Second => {
                        let (Some(b), Some(a)) = (book.best(true), book.best(false)) else {
                            continue;
                        };
                        sample.spread_bps.push((a / b - 1.0) * 1e4);
                        for (side, since) in [true, false].into_iter().zip(book.since) {
                            sample.usd01.push(book.within(side, 0.001));
                            sample.usd03.push(book.within(side, 0.003));
                            sample.age_ms.push(f(at - since));
                        }
                    }
                    Point::Print(k, x) => {
                        // the taker sold into the bids, or bought from the asks
                        let Some(best) = book.best(x.maker) else {
                            continue;
                        };
                        let off = x.p / best - 1.0;
                        let inside = if x.maker { off > 1e-9 } else { off < -1e-9 };
                        if let Some(c) = sample.lag.get_mut(*k) {
                            c[0] += 1;
                            let slot = if off.abs() <= 1e-9 {
                                1
                            } else if inside {
                                2
                            } else {
                                3
                            };
                            if let Some(v) = c.get_mut(slot) {
                                *v += 1;
                            }
                        }
                    }
                }
            }
        };
        // the neighbouring hour runs into this one only where a moment lies at its edge (`hours_of`)
        let moments = mine
            .iter()
            .map(|m| (key.0.clone(), m.2.first.pass))
            .chain(good.iter().map(|g| (key.0.clone(), g.1.t)));
        let chain: Vec<i64> = episodes::hours_of(moments)
            .into_iter()
            .map(|k| k.1)
            .collect();
        let mut gaps = Vec::new();
        let got = books::replay(self.dir, key, &chain, &mut gaps, |book, next| {
            see(book, next, &mut out)
        })?;
        out.hour = got;
        out.gaps = gaps;
        if word {
            let zip = thin_path(self.tape, &key.0, start.div_euclid(DAY_MS));
            let prints = if zip.exists() {
                thin_day(&zip)?
            } else {
                Vec::new()
            };
            for ((_, _, e), s) in mine.iter().zip(seen.iter_mut()) {
                let x = e.first;
                // a taker who sold hits a buy of ours
                let hitting = |p: &&Print| p.maker == x.buy && p.t >= x.pass;
                for (got, h) in s.takers.iter_mut().zip([4, 100]) {
                    *got = prints.iter().filter(hitting).any(|p| p.t <= x.pass + h);
                }
                s.at_price = prints
                    .iter()
                    .filter(hitting)
                    .any(|p| p.t <= x.pass + 1_000 && (p.p / x.px - 1.0).abs() <= 1e-9);
            }
        }
        out.seen = mine.iter().zip(seen).map(|(m, s)| (m.0, m.1, s)).collect();
        Ok(out)
    }

    fn all(&self, word: bool) -> Result<Vec<(Key, Answer)>> {
        let hours = self.hours();
        let next = AtomicUsize::new(0);
        let done: Mutex<Vec<(usize, Result<Answer>)>> = Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(key) = hours.get(i) else { break };
                    let got = self.hour(key, word);
                    if let Ok(mut d) = done.lock() {
                        d.push((i, got));
                    }
                });
            }
        });
        let mut done = done.into_inner().map_err(|_| anyhow!("a thread failed"))?;
        done.sort_by_key(|x| x.0);
        if done.len() != hours.len() {
            bail!("{} of {} hours came back", done.len(), hours.len());
        }
        hours
            .into_iter()
            .zip(done)
            .map(|(k, x)| Ok((k, x.1?)))
            .collect()
    }

    fn moments(&self) -> impl Iterator<Item = (String, i64)> + '_ {
        let episodes = self
            .asked
            .books
            .iter()
            .flatten()
            .map(|e| (e.coin.clone(), e.first.pass));
        episodes.chain(self.asked.good.iter().map(|g| (g.0.clone(), g.1.t)))
    }

    /// The hours that hold a moment asked about.
    fn hours(&self) -> Vec<Key> {
        let mut out: Vec<Key> = self
            .moments()
            .map(|(c, t)| (c, t.div_euclid(HOUR_MS)))
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

fn rows(a: &Asked) -> String {
    let mut s =
        String::from("d_pct\tcoin\tpass_ms\tdate\tside\tpx\tdepth_pct\tarrives_ms\tprinted\n");
    for (d, list) in a.episodes.iter().enumerate() {
        for e in list {
            let x = e.first;
            let _ = writeln!(
                s,
                "{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}",
                D.get(d).copied().unwrap_or(0.0) * 100.0,
                e.coin,
                x.pass,
                date_of_day(x.pass.div_euclid(DAY_MS)),
                if x.buy { "buy" } else { "sell" },
                x.px,
                x.depth * 100.0,
                x.arrives - x.pass,
                u8::from(e.printed)
            );
        }
    }
    s
}

/// `stage`: `blind` fetches the books and tells what is there; `word` compares them with our prices.
pub fn run(
    stage: &str,
    tape: &Path,
    store: &Path,
    contracts: &[Contract],
    dir: &Path,
    out: &Path,
) -> Result<String> {
    let word = match stage {
        "blind" => false,
        "word" => true,
        _ => bail!("--pierce blind|word"),
    };
    let asked = episodes::asked(tape, store, contracts)?;
    let question = Question {
        asked: &asked,
        dir,
        tape,
    };
    let hours = question.hours();
    let files = episodes::hours_of(question.moments());
    let (need, absent, bytes) = books::download(dir, &files)?;
    let answers = question.all(word)?;
    let mut s = String::from("# TK-1125 H-564: the pierced order\n\n");
    s.push_str(&episodes::counts(&asked));
    let coins: BTreeSet<&str> = hours.iter().map(|h| h.0.as_str()).collect();
    let _ = writeln!(s, "- Books: {need} coin-hour files of {} contracts, {absent} absent at the vendor, {:.0} MB held in `{}`.", coins.len(), f(i64::try_from(bytes).unwrap_or(0)) / 1e6, dir.display());
    blind_books(&mut s, &question, &answers);
    if word {
        hit_tables(&mut s, &question, &answers);
        shape_tables(&mut s, &question, &answers);
        attack_tables(&mut s, &answers);
    }
    std::fs::write(out.join(format!("pierce_{stage}.md")), &s)?;
    std::fs::write(out.join("pierce_episodes.tsv"), rows(&asked))?;
    Ok(s)
}
