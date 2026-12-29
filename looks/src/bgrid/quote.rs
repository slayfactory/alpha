//! The quote at the arrival (`bounce-grid.md`): the engine refuses a post-only send when the last print before it is beyond the
//! order's price, the exchange when the other side's best quote crosses or equals it. Every stored send of live's and of the near
//! limit's order is judged by the stored book (the prints since the picture clear the levels they went beyond), the engine's resend
//! is replayed where none passes, and the rows are dealt again. A moved fill keeps the stored lot's exit: no engine runs.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::store::{self, Stored};
use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Context, Result};

use super::load::{self, day_of, fine, ticks, Book, Cell, Part, DAY_MS};
use super::near::{orders, Order};
use super::rows::{band, coin_days, deal, lot_of, stats};
use super::touch::{self, by_blow, count, median, moved, Lots, SIDES};
use super::Args;
use crate::riskset::lots::Lot;

const HOUR_MS: i64 = 3_600_000;
/// The engine's `bb`: a send again after a new extreme waits for this bounce.
const BOUNCE: f64 = 0.02;
/// The distance of the derived near limit no lot is stored for.
const FAR_OFF: f64 = 0.001;
/// Prints kept before an order's first send, ms.
const BACK: i64 = 10_000;

#[cfg(test)]
mod tests;

/// (grid, coin, side, blow).
type Key = (u32, String, i8, i64);
/// An order of the send table: fine step, side, its judged sends, its forgotten refusals.
type Of<'a> = (bool, i8, &'a Vec<Judged>, u32);
/// A row of the money table: the rule, live's lots, the near limit's.
type Rule<'a> = (&'a str, &'a [Part], &'a [Part]);

/// One send of an order: when it reached the exchange, its price, the extreme it was sent for.
#[derive(Clone, Copy)]
pub(super) struct Send {
    pub arrive: i64,
    pub price: f64,
    pub ext: f64,
}

/// The stored sends of an order: the dropped ones (`n;r,sent,arrive,gone,price,ext;...`), then the one that stayed.
pub(super) fn sends(o: &Order) -> Result<Vec<Send>> {
    let dropped = o
        .dropped
        .as_deref()
        .context("blow-orders.tsv has no `dropped` column: the refused sends are not known")?;
    let piece = |d: &str| {
        let mut f = d.split(',').skip(2);
        let arrive = f.next()?.parse().ok()?;
        let price = f.nth(1)?.parse().ok()?;
        let ext = f.next()?.parse().ok()?;
        Some(Send { arrive, price, ext })
    };
    let mut out = dropped
        .split(';')
        .skip(1)
        .map(|d| piece(d).ok_or_else(|| anyhow!("{}: a dropped send does not parse: {d}", o.coin)))
        .collect::<Result<Vec<Send>>>()?;
    if o.gone != "not sent" && o.t_order > 0 && out.iter().all(|s| s.arrive != o.t_order) {
        out.push(Send {
            arrive: o.t_order,
            price: o.price,
            ext: o.extreme,
        });
    }
    Ok(out)
}

/// Refusals the engine counted and did not keep (it keeps an order's last `DROPS_KEPT`): no rule here judges them.
fn forgotten(o: &Order) -> u32 {
    let kept = o.dropped.as_deref().map_or(0, |d| {
        d.split(';').skip(1).filter(|x| x.starts_with("r,")).count()
    });
    u32::try_from(o.rejected)
        .unwrap_or(0)
        .saturating_sub(u32::try_from(kept).unwrap_or(u32::MAX))
}

/// The price `off` short of the extreme on the tick of the extreme's side, as the engine rounds it; 0 = the extreme.
pub(super) fn short_of(ext: f64, sd: i8, step: f64, off: f64) -> f64 {
    if off <= 0.0 {
        return ext;
    }
    let x = ext * (1.0 + f64::from(sd) * off) / step;
    step * if sd < 0 {
        (x - 1e-6).ceil()
    } else {
        (x + 1e-6).floor()
    }
}

/// `x` is strictly beyond the order's price: under our long's bid, over our short's offer.
fn beyond(price: f64, x: f64, sd: i8, step: f64) -> bool {
    f64::from(sd) * (price - x) > 0.5 * step
}

/// The other side's best price at the arrival, from the picture and the prints since it, crosses or equals ours.
pub(super) fn crosses(
    picture: (f64, f64, i64),
    since: &[(i64, f64)],
    sd: i8,
    price: f64,
    step: f64,
) -> bool {
    let (bid, ask, _) = picture;
    // a print under a bid, or over an offer, has cleared it
    let best = if sd < 0 {
        since.iter().map(|p| p.1).fold(bid, f64::min)
    } else {
        since.iter().map(|p| p.1).fold(ask, f64::max)
    };
    f64::from(sd) * (price - best) > -0.5 * step
}

/// The prints in `(after, upto]` of a sorted slice.
fn between(prints: &[(i64, f64)], after: i64, upto: i64) -> &[(i64, f64)] {
    let a = prints.partition_point(|p| p.0 <= after);
    let b = prints.partition_point(|p| p.0 <= upto);
    prints.get(a..b.max(a)).unwrap_or(&[])
}

/// One judged send.
#[derive(Clone, Copy)]
struct Judged {
    print: bool,
    /// the picture with the levels the prints went beyond cleared; `None` = no picture of the book at the arrival
    quote: Option<bool>,
    /// the same, a later print whose taker hit the other side setting its best (a level that was there after the picture)
    seen: Option<bool>,
    /// the last print before the arrival hit the other side
    hit: bool,
    age: i64,
}

impl Judged {
    /// The exchange's answer by the rule `w`: the print where no picture says.
    fn refused(self, w: Rule2) -> bool {
        match w {
            Rule2::Quote => self.quote,
            Rule2::Seen => self.seen,
        }
        .unwrap_or(self.print)
    }
}

/// Which correction of the picture decides.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Rule2 {
    Quote,
    Seen,
}

/// (bid, ask, age) at the moments asked, by (coin, ms).
pub(crate) type Pictures = HashMap<(String, i64), (f64, f64, i64)>;

pub(crate) fn pictures(books: &Path, asks: &BTreeMap<String, Vec<i64>>) -> Result<Pictures> {
    let mut out = HashMap::new();
    for (coin, list) in asks {
        let mut list = list.clone();
        list.sort_unstable();
        list.dedup();
        for hour in list.chunk_by(|a, b| a.div_euclid(HOUR_MS) == b.div_euclid(HOUR_MS)) {
            let Some(&first) = hour.first() else {
                continue;
            };
            let path = store::path(books, coin, first.div_euclid(HOUR_MS))?;
            if !path.exists() {
                continue;
            }
            let file = Stored::open(&path)?;
            let asked: Vec<i64> = hour
                .iter()
                .copied()
                .filter(|&t| store::covered(&file.cover, t))
                .collect();
            for (t, x) in asked.iter().zip(file.answer(&asked)?) {
                if let Some(b) = x.book {
                    out.insert((coin.clone(), *t), (b.bid, b.ask, b.age));
                }
            }
        }
    }
    Ok(out)
}

/// An order with its stored sends and, where it filled, its stored lot.
struct Case {
    o: Order,
    sends: Vec<Send>,
    step: f64,
    fine: bool,
    part: Option<Part>,
    /// no price step for the coin's day or the one before: a millionth of the price stands for it
    stepless: bool,
    /// the prints read while it is judged: from a little before the first send to the lot's exit (or the order's end)
    from: i64,
    to: i64,
}

/// One order's prints, held only while it is judged.
struct Prints {
    p: Vec<(i64, f64)>,
    /// for each print: its taker hit the side our order would cross (our sell: a taker sold into the bids)
    hit: Vec<bool>,
}

fn prints(tape: &mut CoinTape, c: &Case) -> Prints {
    let (s, _, bm) = tape.slice_usd_bm(c.from, c.to + 1, c.from - 1_000);
    Prints {
        p: s.t
            .iter()
            .zip(&s.pe8)
            .map(|(&t, &pe8)| (t, f64_from_i64(pe8) / 1e8))
            .collect(),
        // the buyer was the maker = a taker sold
        hit: bm.iter().map(|&m| m == (c.o.sd < 0)).collect(),
    }
}

fn cases(
    a: &Args,
    cell: u32,
    steps: &HashMap<(String, i64), f64>,
    lots: &Lots<'_>,
) -> Result<Vec<Case>> {
    let mut by: BTreeMap<String, Vec<(Order, Vec<Send>)>> = BTreeMap::new();
    for o in orders(a, &[cell])? {
        let s = sends(&o)?;
        if !s.is_empty() {
            by.entry(o.coin.clone()).or_default().push((o, s));
        }
    }
    let mut out = Vec::new();
    for (coin, mut list) in by {
        list.sort_by_key(|x| x.1.first().map(|s| s.arrive));
        for (o, sends) in list {
            let day = o.t_blow.div_euclid(DAY_MS);
            let known = steps
                .get(&(coin.clone(), day))
                .or_else(|| steps.get(&(coin.clone(), day - 1)))
                .copied();
            let step = known.unwrap_or(o.price * 1e-6);
            let part = lots
                .get(&(o.grid, o.coin.as_str(), o.sd, o.t_blow))
                .map(|p| (*p).clone());
            let from = sends.first().map_or(o.t_blow, |s| s.arrive) - BACK;
            let to = part
                .as_ref()
                .map_or(o.t_gone, |p| p.t_out)
                .max(o.t_gone)
                .max(sends.last().map_or(0, |s| s.arrive));
            out.push(Case {
                fine: fine(steps, &coin, o.t_blow, o.price),
                o,
                sends,
                step,
                part,
                stepless: known.is_none(),
                from,
                to,
            });
        }
    }
    Ok(out)
}

fn judge(c: &Case, pr: &Prints, s: Send, price: f64, pics: &Pictures) -> Judged {
    let last = pr.p.partition_point(|p| p.0 <= s.arrive);
    let print = last
        .checked_sub(1)
        .and_then(|k| pr.p.get(k))
        .is_some_and(|p| beyond(price, p.1, c.o.sd, c.step));
    let picture = pics.get(&(c.o.coin.clone(), s.arrive)).copied();
    let judged = picture.map(|pic| {
        let after = s.arrive - pic.2;
        let since = between(&pr.p, after, s.arrive);
        let quote = crosses(pic, since, c.o.sd, price, c.step);
        let from = pr.p.partition_point(|p| p.0 <= after);
        let shown = (from..last).rev().find(|&k| pr.hit.get(k) == Some(&true));
        let seen = shown.and_then(|k| {
            let best = pr.p.get(k)?.1;
            let rest = pr.p.get(k + 1..last)?;
            Some(crosses((best, best, pic.2), rest, c.o.sd, price, c.step))
        });
        (quote, seen.unwrap_or(quote))
    });
    Judged {
        print,
        quote: judged.map(|j| j.0),
        seen: judged.map(|j| j.1),
        hit: last.checked_sub(1).and_then(|k| pr.hit.get(k)) == Some(&true),
        age: picture.map_or(0, |p| p.2),
    }
}

/// The first print beyond `price` after `after` and before `until`.
fn filled(c: &Case, pr: &Prints, price: f64, after: i64, until: i64) -> Option<i64> {
    between(&pr.p, after, until - 1)
        .iter()
        .find(|p| beyond(price, p.1, c.o.sd, c.step))
        .map(|p| p.0)
}

/// The engine's resend after the last stored send was refused: the robot learns it `flight` later, sends at once if the bounce
/// still stands (a new extreme takes it back until the next bounce), and the send is judged as the others. Returns (arrival,
/// price, fill) before `until`; the arrivals no picture answers are kept for the warm-up.
struct Replay<'a> {
    case: &'a Case,
    prints: &'a Prints,
    off: f64,
    flight: i64,
    pics: &'a Pictures,
    rule: Rule2,
}

impl Replay<'_> {
    fn run(&self, until: i64, asked: &mut Vec<(String, i64)>) -> Option<(i64, f64, i64)> {
        let (c, pr) = (self.case, self.prints);
        let last = *c.sends.last()?;
        let (sd, step) = (c.o.sd, c.step);
        let (mut ext, mut bounced) = (last.ext, true);
        let mut known = last.arrive + self.flight;
        // the send in flight or resting: (arrival, price, judged and accepted)
        let mut out: Option<(i64, f64, bool)> = None;
        let start = pr.p.partition_point(|p| p.0 <= last.arrive - self.flight);
        for &(t, p) in pr.p.iter().skip(start) {
            if t >= until {
                return None;
            }
            if out.is_none() && bounced && t > known {
                out = Some(self.send(known, ext));
            }
            if let Some((arrive, price, false)) = out {
                if t > arrive {
                    let s = Send { arrive, price, ext };
                    let j = judge(c, pr, s, price, self.pics);
                    if j.quote.is_none() {
                        asked.push((c.o.coin.clone(), arrive));
                    }
                    if j.refused(self.rule) {
                        (out, known) = (None, arrive + self.flight);
                    } else {
                        out = Some((arrive, price, true));
                    }
                }
            }
            if let Some((arrive, price, true)) = out {
                if beyond(price, p, sd, step) {
                    return Some((arrive, price, t));
                }
            }
            if beyond(ext, p, sd, step) {
                (ext, bounced) = (p, false);
            } else if f64::from(sd) * (p / ext - 1.0) >= BOUNCE {
                if !bounced && out.is_none() && t > known {
                    out = Some(self.send(t, ext));
                }
                bounced = true;
            }
        }
        None
    }

    fn send(&self, at: i64, ext: f64) -> (i64, f64, bool) {
        (
            at + self.flight,
            short_of(ext, self.case.o.sd, self.case.step, self.off),
            false,
        )
    }
}

/// What the quote does to an order's stored lot.
enum Fate {
    Same,
    Moved(Part),
    Lost,
}

fn fate(c: &Case, judged: &[Judged], replay: &Replay<'_>, asked: &mut Vec<(String, i64)>) -> Fate {
    let Some(part) = &c.part else {
        return Fate::Same;
    };
    let accepted = judged.iter().position(|j| !j.refused(replay.rule));
    if accepted.is_some_and(|i| i + 1 == judged.len()) {
        return Fate::Same;
    }
    let found = match accepted.and_then(|i| c.sends.get(i)) {
        // an earlier send rests: the print said it crossed, the quote says it did not
        Some(s) => filled(c, replay.prints, s.price, s.arrive, part.t_out)
            .map(|fill| (s.arrive, s.price, fill)),
        None => replay.run(part.t_out, asked),
    };
    found.map_or(Fate::Lost, |(arrive, price, fill)| {
        Fate::Moved(Part {
            t_order: arrive,
            t_in: fill,
            p_in: price,
            net: moved(part.net, part.sd, part.p_in, price),
            ..part.clone()
        })
    })
}

/// One cell under one correction: the judged sends and the lots the rule leaves.
struct Cellq<'a> {
    cases: &'a [Case],
    judged: Vec<Vec<Judged>>,
    lots: Vec<Part>,
    /// (grid, coin, side, blow) of the stored lots that are gone / moved
    lost: HashSet<Key>,
    moved: HashSet<Key>,
    /// orders with no stored lot that now fill: with the other limit's exit on the blow / with none anywhere (left out)
    borrowed: usize,
    left: usize,
}

fn key(o: &Order) -> Key {
    (o.grid, o.coin.clone(), o.sd, o.t_blow)
}

/// The first earlier send the rule passes and a print then fills, on an order with no stored lot: (arrival, price, fill).
fn early(c: &Case, pr: &Prints, judged: &[Judged], rule: Rule2) -> Option<(i64, f64, i64)> {
    let i = judged.iter().position(|j| !j.refused(rule))?;
    if c.part.is_some() || i + 1 >= judged.len() {
        return None;
    }
    let s = c.sends.get(i)?;
    filled(c, pr, s.price, s.arrive, c.o.t_gone).map(|fill| (s.arrive, s.price, fill))
}

/// What judging one cell takes.
struct Ask<'a> {
    tape: &'a Path,
    last_day: i64,
    other: Lots<'a>,
    stored: &'a [Part],
    pics: &'a Pictures,
    off: f64,
    flight: i64,
}

/// A cell under both corrections, and its sends re-priced at `FAR_OFF` (fine step, side, judged).
struct Both<'a> {
    quote: Cellq<'a>,
    seen: Cellq<'a>,
    far: Vec<(bool, i8, Vec<Judged>)>,
}

/// The stored lots with the changed ones replaced or gone, and the new ones.
fn left_lots(stored: &[Part], changed: &HashMap<Key, Option<Part>>, new: Vec<Part>) -> Vec<Part> {
    stored
        .iter()
        .filter_map(
            |p| match changed.get(&(p.grid, p.coin.clone(), p.sd, p.t_blow)) {
                Some(x) => x.clone(),
                None => Some(p.clone()),
            },
        )
        .chain(new)
        .collect()
}

/// What one rule of the picture did to the stored lots: the ones replaced (`None` = lost) and the borrowed ones.
type Changed = (HashMap<Key, Option<Part>>, Vec<Part>);

fn judged_cell<'a>(cases: &'a [Case], ask: &Ask<'_>, asked: &mut Vec<(String, i64)>) -> Both<'a> {
    let empty = || Cellq {
        cases,
        judged: Vec::with_capacity(cases.len()),
        lots: Vec::new(),
        lost: HashSet::new(),
        moved: HashSet::new(),
        borrowed: 0,
        left: 0,
    };
    let mut worlds = [(Rule2::Quote, empty()), (Rule2::Seen, empty())];
    let mut changed: [Changed; 2] = Default::default();
    let mut far = Vec::with_capacity(cases.len());
    for coin in cases.chunk_by(|a, b| a.o.coin == b.o.coin) {
        let Some(first) = coin.first() else {
            continue;
        };
        let mut tape = CoinTape::with_last_day(ask.tape, &first.o.coin, ask.last_day);
        for c in coin {
            let pr = prints(&mut tape, c);
            let judged: Vec<Judged> = c
                .sends
                .iter()
                .map(|&s| judge(c, &pr, s, s.price, ask.pics))
                .collect();
            for (s, j) in c.sends.iter().zip(&judged) {
                if j.quote.is_none() {
                    asked.push((c.o.coin.clone(), s.arrive));
                }
            }
            let at_far = c
                .sends
                .iter()
                .map(|&s| {
                    let price = short_of(s.ext, c.o.sd, c.step, FAR_OFF);
                    judge(c, &pr, s, price, ask.pics)
                })
                .collect();
            far.push((c.fine, c.o.sd, at_far));
            for ((rule, out), (changed, new)) in worlds.iter_mut().zip(&mut changed) {
                let replay = Replay {
                    case: c,
                    prints: &pr,
                    off: ask.off,
                    flight: ask.flight,
                    pics: ask.pics,
                    rule: *rule,
                };
                match fate(c, &judged, &replay, asked) {
                    Fate::Same => {}
                    Fate::Moved(p) => {
                        out.moved.insert(key(&c.o));
                        changed.insert(key(&c.o), Some(p));
                    }
                    Fate::Lost => {
                        out.lost.insert(key(&c.o));
                        changed.insert(key(&c.o), None);
                    }
                }
                if let Some((arrive, price, fill)) = early(c, &pr, &judged, *rule) {
                    let lot = ask
                        .other
                        .get(&(c.o.grid, c.o.coin.as_str(), c.o.sd, c.o.t_blow))
                        .filter(|x| fill < x.t_out);
                    match lot {
                        Some(x) => {
                            out.borrowed += 1;
                            new.push(Part {
                                t_order: arrive,
                                t_in: fill,
                                p_in: price,
                                net: moved(x.net, x.sd, x.p_in, price),
                                ..(*x).clone()
                            });
                        }
                        None => out.left += 1,
                    }
                }
                out.judged.push(judged.clone());
            }
        }
    }
    let [(_, mut quote), (_, mut seen)] = worlds;
    let [(c1, n1), (c2, n2)] = changed;
    quote.lots = left_lots(ask.stored, &c1, n1);
    seen.lots = left_lots(ask.stored, &c2, n2);
    Both { quote, seen, far }
}

fn percentile(mut v: Vec<f64>, q: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() * q / 100).copied().unwrap_or(f64::NAN)
}

/// Sends and refusals a grid (the four grids / 4). `far` = the near orders' own sends at `FAR_OFF`, no lots.
fn send_table(rows: &[(&str, &Cellq<'_>)], far: &[(bool, i8, Vec<Judged>)]) -> String {
    let mut out = String::from(
        "cell\tset\tside\torders\tsends\tby_print\tby_quote\tby_either\tprint_only\tquote_only\tno_picture\tfinal_by_quote\tfinal_by_print\tforgotten\torders_cut\n",
    );
    let mut all: Vec<(&str, Vec<Of<'_>>)> = rows
        .iter()
        .map(|(name, cell)| {
            let v = cell
                .cases
                .iter()
                .zip(&cell.judged)
                .map(|(c, j)| (c.fine, c.o.sd, j, forgotten(&c.o)))
                .collect();
            (*name, v)
        })
        .collect();
    all.push((
        "0.1 % (derived)",
        // the far rows are the near orders' own sends: their forgotten refusals are the near row's
        far.iter().map(|(f, s, j)| (*f, *s, j, 0)).collect(),
    ));
    for (name, cases) in all {
        for (set, only_fine) in [("fine", true), ("every", false)] {
            for (sd, side) in SIDES {
                let these = || {
                    cases
                        .iter()
                        .filter(|c| (!only_fine || c.0) && (sd == 0 || c.1 == sd))
                };
                let of: Vec<&Vec<Judged>> = these().map(|c| c.2).collect();
                let unkept: u32 = these().map(|c| c.3).sum();
                let cut = these().filter(|c| c.3 > 0).count();
                let each = || of.iter().flat_map(|v| v.iter());
                let n = |f: &dyn Fn(&Judged) -> bool| count(each().filter(|j| f(j)).count()) / 4.0;
                let last = |f: &dyn Fn(&Judged) -> bool| {
                    count(of.iter().filter(|v| v.last().is_some_and(f)).count()) / 4.0
                };
                let _ = writeln!(
                    out,
                    "{name}\t{set}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                    count(of.len()) / 4.0,
                    n(&|_| true),
                    n(&|j| j.print),
                    n(&|j| j.quote == Some(true)),
                    n(&|j| j.print || j.quote == Some(true)),
                    n(&|j| j.print && j.quote == Some(false)),
                    n(&|j| !j.print && j.quote == Some(true)),
                    n(&|j| j.quote.is_none()),
                    last(&|j| j.quote == Some(true)),
                    last(&|j| j.print),
                    f64::from(unkept) / 4.0,
                    count(cut) / 4.0,
                );
            }
        }
    }
    out
}

fn pick(parts: &[Part], sd: i8, only_fine: bool) -> Vec<(Lot, bool)> {
    parts
        .iter()
        .filter(|p| (sd == 0 || p.sd == sd) && (!only_fine || p.fine))
        .map(|p| (lot_of(p, 1.0), false))
        .collect()
}

/// The judged sends by the picture's age: how many the print refuses and passes, and what each correction says of them.
fn age_table(rows: &[(&str, &Cellq<'_>)]) -> String {
    let mut out = String::from(
        "cell\tage_ms\tprint\tsends\tquote_refuses\tseen_refuses\tlast_print_hit_other_side\n",
    );
    for (name, cell) in rows {
        for (label, lo, hi) in [
            ("0-2", 0, 2),
            ("3-5", 3, 5),
            ("6-20", 6, 20),
            ("21+", 21, i64::MAX),
        ] {
            for (print, said) in [(true, "refused"), (false, "passed")] {
                let of: Vec<&Judged> = cell
                    .judged
                    .iter()
                    .flatten()
                    .filter(|j| j.quote.is_some() && j.print == print && j.age >= lo && j.age <= hi)
                    .collect();
                let n =
                    |f: &dyn Fn(&Judged) -> bool| count(of.iter().filter(|j| f(j)).count()) / 4.0;
                let _ = writeln!(
                    out,
                    "{name}\t{label}\t{said}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                    count(of.len()) / 4.0,
                    n(&|j| j.quote == Some(true)),
                    n(&|j| j.seen == Some(true)),
                    n(&|j| j.hit),
                );
            }
        }
    }
    out
}

/// Live and the near limit under the print's rule and the quote's, strict and behind the queue.
fn money(a: &Args, b: &Book, rows: &[Rule<'_>]) -> String {
    let mut out = String::from(
        "set\tside\trule\tlive_usd\tlive_fall\tlive_won\tlive_trades\tnear_usd\tnear_fall\tnear_won\tnear_trades\tnear_less_live\tlo\thi\n",
    );
    for (set, only_fine) in [("fine", true), ("every", false)] {
        for (sd, side) in SIDES {
            for &(rule, live, near) in rows {
                let l = deal(&pick(live, sd, only_fine));
                let n = deal(&pick(near, sd, only_fine));
                let (ls, ns) = (stats(b, &l), stats(b, &n));
                let diffs = coin_days(&n, &l);
                let (lo, hi) = band(&diffs, a.draws);
                let _ = writeln!(
                    out,
                    "{set}\t{side}\t{rule}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.3}\t{lo:.3}\t{hi:.3}",
                    ls.usd,
                    ls.fall,
                    ls.won,
                    ls.trades,
                    ns.usd,
                    ns.fall,
                    ns.won,
                    ns.trades,
                    diffs.iter().sum::<f64>()
                );
            }
        }
    }
    out
}

/// The near limit's new blows and its fills that would have been a taker's.
fn near_table(live: &[Part], stored: &[Part], near: &Cellq<'_>) -> String {
    let old: HashSet<(u32, &str, i8, i64)> = live
        .iter()
        .map(|p| (p.grid, p.coin.as_str(), p.sd, p.t_blow))
        .collect();
    let taker: HashSet<Key> = near
        .cases
        .iter()
        .zip(&near.judged)
        .filter(|(c, j)| c.part.is_some() && j.last().is_some_and(|j| j.quote == Some(true)))
        .map(|(c, _)| key(&c.o))
        .collect();
    let mut out = String::from(
        "set\tside\tlots\tnew_lots\tnew_usd\tnew_lost\tnew_lost_usd\tnew_moved\tlost\tmoved\ttaker_at_arrival\ttaker_usd\n",
    );
    for (set, only_fine) in [("fine", true), ("every", false)] {
        for (sd, side) in SIDES {
            let t: Vec<&Part> = stored
                .iter()
                .filter(|p| (sd == 0 || p.sd == sd) && (!only_fine || p.fine))
                .collect();
            let k = |p: &Part| (p.grid, p.coin.clone(), p.sd, p.t_blow);
            let new: Vec<&&Part> = t
                .iter()
                .filter(|p| !old.contains(&(p.grid, p.coin.as_str(), p.sd, p.t_blow)))
                .collect();
            let gone: Vec<&&&Part> = new.iter().filter(|p| near.lost.contains(&k(p))).collect();
            let crossed: Vec<&&Part> = t.iter().filter(|p| taker.contains(&k(p))).collect();
            // of the empty sum, plus zero
            let usd = |x: f64| x / 4.0 + 0.0;
            let _ = writeln!(
                out,
                "{set}\t{side}\t{:.2}\t{:.2}\t{:.3}\t{:.2}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.3}",
                count(t.len()) / 4.0,
                count(new.len()) / 4.0,
                usd(new.iter().map(|p| p.size * p.net).sum()),
                count(gone.len()) / 4.0,
                usd(gone.iter().map(|p| p.size * p.net).sum()),
                count(new.iter().filter(|p| near.moved.contains(&k(p))).count()) / 4.0,
                count(t.iter().filter(|p| near.lost.contains(&k(p))).count()) / 4.0,
                count(t.iter().filter(|p| near.moved.contains(&k(p))).count()) / 4.0,
                count(crossed.len()) / 4.0,
                usd(crossed.iter().map(|p| p.size * p.net).sum()),
            );
        }
    }
    out
}

pub fn run(a: &Args, cells: &[Cell]) -> Result<()> {
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let near_id = a.near.context("--near")?;
    let off = |id: u32| {
        cells
            .iter()
            .find(|c| c.id == id)
            .map_or(0.0, |c| -c.off / 100.0)
    };
    let steps = ticks(&a.dir)?;
    let book = load::read(a, cells)?;
    let live = book.lots.get(&a.order_cell).context("live's lots")?;
    let near = book.lots.get(&near_id).context("the near limit's lots")?;
    let live_cases = cases(a, a.order_cell, &steps, &by_blow(live))?;
    let near_cases = cases(a, near_id, &steps, &by_blow(near))?;
    let mut asks: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    let mut moments = String::from("coin\tms\n");
    for c in live_cases.iter().chain(&near_cases) {
        for s in &c.sends {
            asks.entry(c.o.coin.clone()).or_default().push(s.arrive);
            let _ = writeln!(moments, "{}\t{}", c.o.coin, s.arrive);
        }
    }
    save("moments.tsv", &moments)?;
    let Some(books) = &a.books else {
        return Ok(());
    };
    // a first pass finds the replayed arrivals no picture answers, the second deals with them
    let flight = a.flight;
    let mut pics = pictures(books, &asks)?;
    let last_day = day_of(a.to) + 1;
    let (by_live, by_near) = (by_blow(live), by_blow(near));
    let pass = |pics: &Pictures, asked: &mut Vec<(String, i64)>| {
        let l = judged_cell(
            &live_cases,
            &Ask {
                tape: &a.tape,
                last_day,
                other: by_near.clone(),
                stored: live,
                pics,
                off: off(a.order_cell),
                flight,
            },
            asked,
        );
        let n = judged_cell(
            &near_cases,
            &Ask {
                tape: &a.tape,
                last_day,
                other: by_live.clone(),
                stored: near,
                pics,
                off: off(near_id),
                flight,
            },
            asked,
        );
        (l, n)
    };
    let mut missing = Vec::new();
    let _ = pass(&pics, &mut missing);
    for (coin, t) in &missing {
        asks.entry(coin.clone()).or_default().push(*t);
    }
    pics = pictures(books, &asks)?;
    let mut asked = Vec::new();
    let (lb, nb) = pass(&pics, &mut asked);
    // the touch fills of live's queue rule, where the rule lets the order stand
    let touched = touch::queued(a, books, &steps, &by_blow(near))?;
    let mut live_queue = live.clone();
    live_queue.extend(touched.iter().cloned());

    let mut said = String::new();
    let mut queues = Vec::new();
    for (rule, name, l, n) in [
        (Rule2::Quote, "quote", &lb.quote, &nb.quote),
        (Rule2::Seen, "seen", &lb.seen, &nb.seen),
    ] {
        let stood: HashSet<Key> = l
            .cases
            .iter()
            .zip(&l.judged)
            .filter(|(_, j)| j.last().is_some_and(|j| !j.refused(rule)))
            .map(|(c, _)| key(&c.o))
            .collect();
        let mut queue = l.lots.clone();
        let kept: Vec<Part> = touched
            .iter()
            .filter(|p| stood.contains(&(p.grid, p.coin.clone(), p.sd, p.t_blow)))
            .cloned()
            .collect();
        let _ = writeln!(
            said,
            "{name}: touch fills behind the queue a grid {:.2}, of them on a send the rule refuses {:.2}; orders with no stored lot that an earlier send now fills, a grid: live {:.2} with the other limit's exit and {:.2} left out, near {:.2} and {:.2}",
            count(touched.len()) / 4.0,
            count(touched.len() - kept.len()) / 4.0,
            count(l.borrowed) / 4.0,
            count(l.left) / 4.0,
            count(n.borrowed) / 4.0,
            count(n.left) / 4.0
        );
        queue.extend(kept);
        queues.push(queue);
    }
    let [q, qs] = queues.as_slice() else {
        anyhow::bail!("two worlds");
    };
    let (l, n, ls, ns) = (&lb.quote, &nb.quote, &lb.seen, &nb.seen);
    asked.sort();
    asked.dedup();
    let mut text = String::from("coin\tms\n");
    for (coin, t) in &asked {
        let _ = writeln!(text, "{coin}\t{t}");
    }
    save("missing.tsv", &text)?;
    let ages: Vec<f64> = l
        .judged
        .iter()
        .chain(&n.judged)
        .flatten()
        .filter(|j| j.quote.is_some())
        .map(|j| f64::from(u32::try_from(j.age).unwrap_or(u32::MAX)))
        .collect();
    let _ = writeln!(
        said,
        "sends judged by a picture {}, its age ms: half {:.0}, 90 % {:.0}; moments without one {}",
        ages.len(),
        median(ages.clone()),
        percentile(ages, 90),
        asked.len()
    );
    let elsewhere = n
        .cases
        .iter()
        .flat_map(|c| c.sends.iter().map(move |s| (c, s)))
        .filter(|(c, s)| {
            (short_of(s.ext, c.o.sd, c.step, off(near_id)) - s.price).abs() > 0.5 * c.step
        })
        .count();
    let _ = writeln!(
        said,
        "near sends whose stored price is not the extreme less {:.4}: {elsewhere} of {}",
        off(near_id),
        n.judged.iter().map(Vec::len).sum::<usize>()
    );
    for (name, cell) in [("live", l), ("near", n)] {
        let counted: i64 = cell.cases.iter().map(|c| c.o.rejected).sum();
        let unkept: u32 = cell.cases.iter().map(|c| forgotten(&c.o)).sum();
        let orders = cell.cases.iter().filter(|c| forgotten(&c.o) > 0).count();
        let _ = writeln!(
            said,
            "{name}: refusals the engine counted {:.2} a grid, not kept and judged by no rule {:.2}, on {:.2} orders; orders without a price step {}",
            f64::from(u32::try_from(counted).unwrap_or(u32::MAX)) / 4.0,
            f64::from(unkept) / 4.0,
            count(orders) / 4.0,
            cell.cases.iter().filter(|c| c.stepless).count()
        );
    }
    print!("{said}");
    save("said.txt", &said)?;
    let both = [("live", l), ("near", n)];
    save("sends.tsv", &send_table(&both, &nb.far))?;
    save("age.tsv", &age_table(&both))?;
    save("near-quote.tsv", &near_table(live, near, n))?;
    save("near-seen.tsv", &near_table(live, near, ns))?;
    let money_text = money(
        a,
        &book,
        &[
            ("print strict", live, near),
            ("print queue", &live_queue, near),
            ("quote strict", &l.lots, &n.lots),
            ("quote queue", q, &n.lots),
            ("seen strict", &ls.lots, &ns.lots),
            ("seen queue", qs, &ns.lots),
        ],
    );
    print!("{money_text}");
    save("money.tsv", &money_text)
}

/// How long after the arrival the second look at the book is, ms.
const LATER: i64 = 20;

/// Does the send go on the crossed list: the corrected picture crosses, or a later taker's print on the other side stood at or past our
/// price (the critic's `seen`, `reviews/tk1125-critic-2026-12-27-true-to-life.md` A.1).
pub(super) fn listed(quote: Option<bool>, seen: Option<bool>) -> bool {
    quote == Some(true) || seen == Some(true)
}

/// Stage `crossed` (`post-only.md`): every send of the cells of `--cell` that the best quote crosses at its arrival, as the engine's
/// `--crossed-file` reads it (`bx=4`). Without `--books` it writes the arrivals to warm and stops.
pub fn crossed_list(a: &Args, cells: &[Cell]) -> Result<()> {
    let steps = ticks(&a.dir)?;
    let none = Lots::new();
    let ids: Vec<u32> = cells.iter().map(|c| c.id).collect();
    let mut by_cell = Vec::with_capacity(ids.len());
    let mut asks: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    let mut moments = String::from("coin\tms\n");
    let within = a
        .sends_within
        .iter()
        .map(|w| {
            let (cell, ms) = w
                .split_once(':')
                .with_context(|| format!("--sends-within {w}: cell:ms"))?;
            Ok((cell.parse::<u32>()?, ms.parse::<i64>()?))
        })
        .collect::<Result<Vec<_>>>()?;
    for &id in &ids {
        let mut list = cases(a, id, &steps, &none)?;
        if let Some(&(_, ms)) = within.iter().find(|w| w.0 == id) {
            sends_within(a, &mut list, ms);
        }
        for c in &list {
            for s in &c.sends {
                for at in [s.arrive, s.arrive + LATER] {
                    asks.entry(c.o.coin.clone()).or_default().push(at);
                    let _ = writeln!(moments, "{}\t{at}", c.o.coin);
                }
            }
        }
        by_cell.push((id, list));
    }
    std::fs::write(a.out.join("moments.tsv"), moments)?;
    let Some(books) = &a.books else {
        return Ok(());
    };
    let pics = pictures(books, &asks)?;
    let last_day = day_of(a.to) + 1;
    let mut counts = String::from("cell\tsends\tprint_beyond\tpicture\tcrossed\tbeyond_no_picture\tbeyond_seen_crossed\tbeyond_later_crossed\tbeyond_old_picture\n");
    let mut out: BTreeSet<(String, i64, i8, u64)> = BTreeSet::new();
    // (month of the arrival, cell) -> sends and those with a picture of the book
    let mut by_month: BTreeMap<(u32, u32), (usize, usize)> = BTreeMap::new();
    for (id, list) in &by_cell {
        let mut n = [0usize; 8];
        for coin in list.chunk_by(|x, y| x.o.coin == y.o.coin) {
            let Some(first) = coin.first() else {
                continue;
            };
            let mut tape = CoinTape::with_last_day(&a.tape, &first.o.coin, last_day);
            for c in coin {
                let pr = prints(&mut tape, c);
                for &s in &c.sends {
                    let j = judge(c, &pr, s, s.price, &pics);
                    let [sends, print, picture, crossed, blind, seen, later, old] = &mut n;
                    if j.print {
                        *blind += usize::from(j.quote.is_none());
                        *seen += usize::from(j.seen == Some(true));
                        *old += usize::from(j.quote.is_some() && j.age > LATER);
                        // the picture a little after the arrival, taken as it is: what the book showed once it caught up
                        *later += usize::from(
                            pics.get(&(c.o.coin.clone(), s.arrive + LATER))
                                .is_some_and(|&pic| crosses(pic, &[], c.o.sd, s.price, c.step)),
                        );
                    }
                    *sends += 1;
                    *print += usize::from(j.print);
                    *picture += usize::from(j.quote.is_some());
                    let m = by_month
                        .entry((crate::fastturn::money::month(s.arrive), *id))
                        .or_default();
                    m.0 += 1;
                    m.1 += usize::from(j.quote.is_some());
                    if listed(j.quote, j.seen) {
                        *crossed += 1;
                        out.insert((c.o.coin.clone(), s.arrive, c.o.sd, s.price.to_bits()));
                    }
                }
            }
        }
        let [sends, print, picture, crossed, blind, seen, later, old] = n;
        let _ = writeln!(
            counts,
            "{id}\t{sends}\t{print}\t{picture}\t{crossed}\t{blind}\t{seen}\t{later}\t{old}"
        );
    }
    // the engine takes the list only with the days and the flights it was judged at
    let sent: Vec<(u32, bool)> = by_cell
        .iter()
        .map(|(id, list)| (*id, list.iter().any(|c| !c.sends.is_empty())))
        .collect();
    let flights = flights_of(a.runs.first().context("--runs")?, &sent)?;
    let mut text = header(&a.from.to_string(), &a.to.to_string(), &flights);
    for (coin, arrive, sd, price) in out {
        let _ = writeln!(text, "{coin}\t{arrive}\t{sd}\t{}", f64::from_bits(price));
    }
    std::fs::write(a.out.join("crossed.tsv"), text)?;
    std::fs::write(a.out.join("counts.tsv"), &counts)?;
    let mut months = String::from("month\tcell\tsends\tpicture\n");
    for ((month, cell), (sends, picture)) in by_month {
        let _ = writeln!(months, "{month}\t{cell}\t{sends}\t{picture}");
    }
    std::fs::write(a.out.join("counts-month.tsv"), &months)?;
    print!("{counts}{months}");
    Ok(())
}

/// Keeps of every order only the sends a print goes beyond within `ms` of their arrival.
fn sends_within(a: &Args, list: &mut [Case], ms: i64) {
    let last_day = day_of(a.to) + 1;
    for coin in list.chunk_by_mut(|x, y| x.o.coin == y.o.coin) {
        let Some(first) = coin.first() else {
            continue;
        };
        let mut tape = CoinTape::with_last_day(&a.tape, &first.o.coin, last_day);
        for c in coin {
            c.to =
                c.to.max(c.sends.iter().map(|s| s.arrive + ms).max().unwrap_or(c.to));
            let pr = prints(&mut tape, c);
            let kept: Vec<Send> = c
                .sends
                .iter()
                .copied()
                .filter(|s| filled(c, &pr, s.price, s.arrive, s.arrive + ms + 1).is_some())
                .collect();
            c.sends = kept;
        }
    }
}

/// The header lines of a crossed list (`src/wickentry/crossed.rs`).
pub(super) fn header(from: &str, to: &str, flights: &BTreeSet<i64>) -> String {
    let mut text = String::new();
    for f in flights {
        let _ = writeln!(text, "#\t{from}\t{to}\t{f}");
    }
    text
}

/// The flights of the cells that have sends (`(cell, has sends)`): `--cell` also carries live's 3404, which a run need not hold.
pub(super) fn flights_of(run: &Path, cells: &[(u32, bool)]) -> Result<BTreeSet<i64>> {
    cells
        .iter()
        .filter(|c| c.1)
        .map(|c| flight_of(run, c.0))
        .collect()
}

/// The flight of a cell of a run, ms: the key `bf` of its row of `cells.tsv`.
fn flight_of(run: &Path, id: u32) -> Result<i64> {
    let (head, lines) = tsv::open(&run.join("cells.tsv"))?;
    let at = tsv::places(&head, ["cell", "base"])?;
    for line in lines {
        let line = line?;
        let [c, key] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? == id {
            let bf = key
                .split(';')
                .find_map(|x| x.strip_prefix("bf="))
                .with_context(|| format!("cell {id}: no `bf` in its key"))?;
            return tsv::parse(bf);
        }
    }
    anyhow::bail!("{}: no cell {id}", run.join("cells.tsv").display())
}

/// The moments of the book shown around an arrival, ms from it.
const AROUND: [i64; 8] = [-100, -20, -4, -1, 0, 1, 4, 20];

/// Stage `refused` (`post-only.md`, the check by hand): `HAND` of the sends the engine's print rule refused (the dropped ones of the
/// first cell of `--cell`), evenly spread over the list, each with the best bid and offer around the arrival and the prints ms by ms.
/// Without `--books` it writes the moments to warm and stops.
pub fn refused_by_hand(a: &Args, cells: &[Cell]) -> Result<()> {
    const HAND: usize = 5;
    let id = cells.last().context("--cell")?.id;
    let mut all = Vec::new();
    for o in orders(a, &[id])? {
        // a refused send is a dropped one: under `bx=2` nothing else drops
        let kept = o.t_order;
        for s in sends(&o)? {
            if s.arrive != kept {
                all.push((o.coin.clone(), o.sd, o.grid, s));
            }
        }
    }
    all.sort_by_key(|x| (x.3.arrive, x.0.clone()));
    all.dedup_by_key(|x| (x.3.arrive, x.0.clone()));
    let step = (all.len() / HAND).max(1);
    let picked: Vec<_> = all.iter().skip(step / 2).step_by(step).take(HAND).collect();
    let mut asks: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    let mut moments = String::from("coin\tms\n");
    for (coin, _, _, s) in &picked {
        for d in AROUND {
            asks.entry(coin.clone()).or_default().push(s.arrive + d);
            let _ = writeln!(moments, "{coin}\t{}", s.arrive + d);
        }
    }
    std::fs::write(a.out.join("moments.tsv"), moments)?;
    let Some(books) = &a.books else {
        return Ok(());
    };
    let pics = pictures(books, &asks)?;
    let last_day = day_of(a.to) + 1;
    let mut out = format!(
        "refused sends of cell {id}: {} in all, {} shown\n",
        all.len(),
        picked.len()
    );
    for (coin, sd, grid, s) in &picked {
        let side = if *sd > 0 { "our buy" } else { "our sell" };
        let _ = writeln!(
            out,
            "\n{coin} grid {grid} {side} at {} | sent {} arrives {} (ms UTC)",
            s.price,
            s.arrive - a.flight,
            s.arrive
        );
        for d in AROUND {
            match pics.get(&(coin.clone(), s.arrive + d)) {
                Some(&(bid, ask, age)) => {
                    let _ = writeln!(
                        out,
                        "  book {d:+} ms: bid {bid} ask {ask} (picture {age} ms old)"
                    );
                }
                None => {
                    let _ = writeln!(out, "  book {d:+} ms: no picture");
                }
            }
        }
        let mut tape = CoinTape::with_last_day(&a.tape, coin, last_day);
        let (t, _, bm) = tape.slice_usd_bm(s.arrive - 20, s.arrive + 21, s.arrive - 1_000);
        for ((&at, &pe8), maker) in t.t.iter().zip(&t.pe8).zip(bm) {
            let _ = writeln!(
                out,
                "  print {:+} ms: {} ({})",
                at - s.arrive,
                f64_from_i64(pe8) / 1e8,
                if maker {
                    "a seller hit a bid"
                } else {
                    "a buyer lifted an offer"
                }
            );
        }
    }
    std::fs::write(a.out.join("hand.txt"), &out)?;
    print!("{out}");
    Ok(())
}
