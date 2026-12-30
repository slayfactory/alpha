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
/// Prints kept before an order's first send, ms.
const BACK: i64 = 10_000;

#[cfg(test)]
mod tests;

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

impl Judged {}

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
