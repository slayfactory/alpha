//! TK-1125, the site's countings of its numbered books (`1`, `2`, `3`, `4`; `kb/task/TK-1125/site-sets.md`): all months in one
//! 500 $ deposit and each month from its own, the deposit fixed or following, leverage 1.0 to 2.0 by 0.1.
//!
//! The counting itself is `sitecount::count::deal` (`looks/sitecount`, В-393): the page runs the same code as wasm on the feed this
//! writes (`feed.tsv.gz`, a book's orders of grid 0) and counts any money setting there. Here: the orders of the books from the
//! pass, the stored countings for the check and the union of the lots the exporter draws.

mod size;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use alpha::wickentry::book::tsv;
use alpha::wickentry::book::walk::MAX_AGE_MS;
use alpha::wickentry::fillcap::{e8, matching_usd, CapBook, FillView, LIFE_MS};
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};
use flate2::write::GzEncoder;
use flate2::Compression;
use sitecount::count::{
    count, deal, falls, largest, net, past_book, reward, Body, Counting, How, Lot as Order, Money,
    Quote, Stop, Take, Taken, WEEK,
};
use sitecount::feed;

use super::read::{Cell, Range, Read};
use super::rows::{self, Row};
use super::{Args, Span};
use crate::exit_ahead::orders::{DEPOSIT, MAKER, TAKER};
use crate::fastturn::load::{day_of, Meta};
use crate::fastturn::money::month;
use crate::riskset::lots::Lot;
use crate::riskset::money::{scale, GRIDS};

/// The leverages: 1.0 to 2.0 by 0.1.
const STEPS: u32 = 11;
/// The months of the study; `0` = all of them in one deposit.
const PERIODS: [u32; 12] = [0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// The month of a fill on the page, GMT+4, going on over the turn of the year: 2 = February 2026, 13 = January 2027.
fn month_no(t_in: i64) -> u32 {
    let m = month(t_in);
    (m / 100).saturating_sub(2026) * 12 + m % 100
}

/// [`PERIODS`] and the months of 2027 the book has lots in.
fn periods(orders: &[Order]) -> impl Iterator<Item = u32> {
    let last = orders
        .iter()
        .filter_map(|o| o.body.as_ref().map(|b| b.month))
        .max();
    PERIODS.into_iter().chain(13..=last.unwrap_or(0))
}

/// (grid, coin, side, fill ms)
type Key = (u32, String, i8, i64);

#[derive(Default)]
struct Quotes {
    exit: HashMap<Key, Quote>,
    /// the sales at the trigger + the flight, and after the limit's wait
    early: HashMap<Key, Quote>,
    late: HashMap<Key, (i64, Quote)>,
}

fn bands(text: &str) -> Result<[f64; 14]> {
    let mut out = [0.0; 14];
    let mut n = 0;
    for (slot, v) in out.iter_mut().zip(text.split(',')) {
        *slot = tsv::parse(v)?;
        n += 1;
    }
    ensure!(n == 14, "a side of {n} bands");
    Ok(out)
}

fn maybe(text: &str) -> Result<Option<f64>> {
    (!text.is_empty()).then(|| tsv::parse(text)).transpose()
}

fn quotes(path: &Path, cell: u32, flight: i64) -> Result<Quotes> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "kind",
            "cell",
            "phase",
            "coin",
            "sd",
            "t_in_ms",
            "moment",
            "age",
            "top",
            "depth",
            "cap",
            "own",
            "after_top",
            "after_depth",
        ],
    )?;
    let (early, late) = (format!("s{flight}"), format!("s{}", 100 + 2 * flight));
    let mut out = Quotes::default();
    for line in lines {
        let line = line?;
        let [kind, c, phase, coin, sd, t_in, moment, age, top, depth, cap, own, after_top, after_depth] =
            tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? != cell {
            continue;
        }
        let key: Key = (
            tsv::parse(phase)?,
            coin.to_string(),
            tsv::parse::<i8>(sd)?.signum(),
            tsv::parse(t_in)?,
        );
        if tsv::parse::<i64>(age)? > MAX_AGE_MS {
            continue;
        }
        let q = Quote {
            top: tsv::parse(top)?,
            depth: bands(depth)?,
            cap: maybe(cap)?,
            own: maybe(own)?,
            after: maybe(after_top)?
                .map(|t| bands(after_depth).map(|d| (t, d)))
                .transpose()?,
        };
        if kind == "exit" {
            out.exit.insert(key, q);
        } else if kind == early {
            out.early.insert(key, q);
        } else if kind == late {
            out.late.insert(key, (tsv::parse(moment)?, q));
        }
    }
    ensure!(
        !out.exit.is_empty(),
        "no quote of cell {cell} in {}",
        path.display()
    );
    Ok(out)
}

/// What the dump says of a lot: its id in the engine's run and the engine's exit.
#[derive(Clone)]
struct Ident {
    job: String,
    pos: String,
    lot: String,
    p_out: f64,
    how: String,
}

/// The refused sends of a filled order, by (grid, coin, side, arrival).
type Refused = HashMap<Key, String>;

fn idents(work: &Path, cell: u32) -> Result<(HashMap<Key, Ident>, Refused)> {
    let (mut out, mut rejected) = (HashMap::new(), Refused::new());
    for grid in GRIDS {
        let run = work.join(format!("sn/p{grid}"));
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            ["cell", "coin", "sd", "t_order_ms", "gone", "rejected"],
        )?;
        for line in lines {
            let line = line?;
            let [c, coin, sd, t_order, gone, n] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? == cell && gone == "filled" {
                let sd = tsv::parse::<i8>(sd)?.signum();
                rejected.insert(
                    (grid, coin.to_string(), sd, tsv::parse(t_order)?),
                    n.to_string(),
                );
            }
        }
        let (head, lines) = tsv::open(&run.join("fills.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell", "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "p_out", "how",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [c, phase, job, coin, pos, lot, sd, t_in, p_out, how] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            let sd = tsv::parse::<i8>(sd)?.signum();
            out.insert(
                (tsv::parse(phase)?, coin.to_string(), sd, tsv::parse(t_in)?),
                Ident {
                    job: job.to_string(),
                    pos: pos.to_string(),
                    lot: lot.to_string(),
                    p_out: tsv::parse(p_out)?,
                    how: how.to_string(),
                },
            );
        }
    }
    Ok((out, rejected))
}

/// The share of the market an order may take: at most this part of the $ printed strictly beyond its price within `NEAR_MS` of its
/// fill, and of each print its take waits for. The letter of a set's name ("" = the page's default, 10 %); `None` = the engine's fill
/// cap alone (all that traded against it in its second), the upper edge. The upper edge comes first: the union's lots take their
/// stored values from it.
type Market = (&'static str, Option<f64>);
const MARKET: [Market; 3] = [("-100", None), ("-25", Some(0.25)), ("", Some(0.10))];
const NEAR_MS: i64 = 100;

/// Where the deposit follows: every order is sized by the risk rule from the grown deposit from the first trade on. «Частичный
/// компаунд» (В-390, the page's default, no letter): no order above 1 000 $; «полный компаунд»: no limit. Uncapped first, as with
/// the market.
type Limit = (&'static str, Option<f64>);
const LIMITS: [Limit; 2] = [("-pn", None), ("", Some(1000.0))];
const FIXED: [Limit; 1] = [("", None)];

/// The $ that traded against every lot's order: in its second, and strictly beyond its price within `NEAR_MS`.
fn matching(lots: &[Lot], root: &Path, last: i64, threads: usize) -> Result<Vec<(f64, f64)>> {
    let mut by: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    for list in by.values_mut() {
        list.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(root, coin, last);
                        for &i in list {
                            let Some(l) = lots.get(i) else { continue };
                            let (s, v, bm) = tape.slice_usd_bm(
                                l.t_in - 1_000,
                                l.t_in + LIFE_MS + 1,
                                l.t_in - 1_000,
                            );
                            let p: Vec<f64> =
                                s.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
                            let view = FillView {
                                v: &v,
                                bm: &bm,
                                cap: 1.0,
                                lot_usd: DEPOSIT,
                            };
                            let usd = matching_usd(
                                &view,
                                &s.t,
                                &p,
                                l.t_in,
                                LIFE_MS,
                                l.sd > 0,
                                true,
                                l.p_in,
                            );
                            let at = e8(l.p_in);
                            let past: f64 =
                                s.t.iter()
                                    .zip(&p)
                                    .zip(v.iter().zip(&bm))
                                    .filter(|((&t, &p), (_, &bm))| {
                                        (l.t_in..l.t_in + NEAR_MS).contains(&t)
                                            && bm == (l.sd > 0)
                                            && if l.sd > 0 { e8(p) < at } else { e8(p) > at }
                                    })
                                    .map(|(_, (&v, _))| v)
                                    .sum();
                            got.push((i, (usd, past)));
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![(0.0, 0.0); lots.len()];
    for (i, usd) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = usd;
        }
    }
    Ok(out)
}

/// One lot of the cell, taken by the row or not: an order of the engine's either way.
struct Item<'a> {
    l: &'a Lot,
    m: &'a Meta,
    r: &'a Read,
    ident: Ident,
    rejected: String,
    /// `Some(the risk set's levers hold)` when the row takes it
    member: Option<bool>,
    /// the list's own lot; else the still line's
    listed: bool,
    usd: f64,
    /// the $ printed strictly beyond its price within `NEAR_MS` of the fill
    past: f64,
    exit: Option<Quote>,
    early: Option<Quote>,
    late: Option<(i64, Quote)>,
    /// the coins of the other lots of its position leaving at its moment: one order with it
    others: f64,
    /// the directory of its range's pass: its book store
    work: std::path::PathBuf,
}

fn items<'a>(
    span: &Span,
    cell: &'a Cell,
    row: &Row,
    path: &Path,
    id: u32,
    usd: &[(f64, f64)],
    note: &str,
) -> Result<Vec<Item<'a>>> {
    let c = &cell.study.cases;
    let (ids, refused) = idents(&span.work, id)?;
    let q = quotes(path, id, cell.flight)?;
    let member = rows::members(cell, row, note);
    let listed = rows::listed(cell, row);
    let mut out = Vec::with_capacity(c.lots.len());
    for (((((l, m), r), (usd, past)), member), listed) in c
        .lots
        .iter()
        .zip(&c.meta)
        .zip(&cell.reads)
        .zip(usd.iter().copied())
        .zip(member)
        .zip(listed)
    {
        let key = (l.grid, l.coin.clone(), l.sd, l.t_in);
        let ident = ids
            .get(&key)
            .with_context(|| format!("{} at {}: not a lot of the dump", l.coin, l.t_in))?
            .clone();
        let rejected = refused
            .get(&(l.grid, l.coin.clone(), l.sd, l.t_arrive))
            .map_or_else(|| "0".to_string(), Clone::clone);
        out.push(Item {
            l,
            m,
            r,
            ident,
            rejected,
            member,
            listed,
            usd,
            past,
            exit: q.exit.get(&key).copied(),
            early: q.early.get(&key).copied(),
            late: q.late.get(&key).copied(),
            others: 0.0,
            work: span.work.clone(),
        });
    }
    let mut groups: HashMap<(u32, String, String, String, i64), f64> = HashMap::new();
    let group = |x: &Item| {
        (
            x.l.grid,
            x.ident.job.clone(),
            x.l.coin.clone(),
            x.ident.pos.clone(),
            x.l.t_out,
        )
    };
    for x in &out {
        *groups.entry(group(x)).or_default() += x.l.size / x.l.p_in;
    }
    for x in &mut out {
        let all = groups.get(&group(x)).copied().unwrap_or(0.0);
        x.others = (all - x.l.size / x.l.p_in).max(0.0);
    }
    out.sort_by(|a, b| (a.l.grid, a.l.t_in, &a.l.coin).cmp(&(b.l.grid, b.l.t_in, &b.l.coin)));
    Ok(out)
}

/// The orders as the counter reads them, and the coins' names.
fn orders(all: &[Item], row: &Row) -> Result<(Vec<String>, Vec<Order>)> {
    let mut ids: HashMap<&str, u32> = HashMap::new();
    let mut coins = Vec::new();
    let mut out = Vec::with_capacity(all.len());
    for x in all {
        let l = x.l;
        let coin = match ids.get(l.coin.as_str()) {
            Some(&i) => i,
            None => {
                let i = u32::try_from(coins.len())?;
                ids.insert(l.coin.as_str(), i);
                coins.push(l.coin.clone());
                i
            }
        };
        let body = x.member.map(|ruled| {
            let take = if !ruled {
                None
            } else if row.takes_half() {
                // the risk set's: a share of the lot waits at 2.5 %, its prints stop at the engine's exit
                Some(Take {
                    price: l.lim,
                    share: None,
                    quals: l.quals.clone(),
                })
            } else if row.splits() {
                x.r.split.as_ref().map(|t| Take {
                    price: t.price,
                    share: Some(if l.sd > 0 { 0.5 } else { 2.0 / 3.0 }),
                    quals: t.quals.clone(),
                })
            } else {
                None
            };
            let stop = x.r.rested.as_ref().filter(|_| row.stop).map(|r| Stop {
                t: r.t,
                net: r.net,
                may: r.may.clone(),
                at_once: r.at_once,
            });
            Box::new(Body {
                month: month_no(l.t_in),
                ruled,
                listed: x.listed,
                how4: x.m.how == 4,
                scale: if ruled && row.sizes() { scale(l) } else { 1.0 },
                others: x.others,
                mfe: x.m.mfe,
                mae: x.m.mae,
                tape: x.m.tape,
                exit: x.exit,
                early: x.early,
                late: x.late,
                stop,
                take,
            })
        });
        out.push(Order {
            grid: l.grid,
            coin,
            sd: l.sd,
            t_in: l.t_in,
            t_out: l.t_out,
            p_in: l.p_in,
            stop_px: l.stop_px,
            net: l.net,
            size: l.size,
            usd: x.usd,
            past: x.past,
            body,
        });
    }
    let unsold = all
        .iter()
        .filter(|x| row.stop && x.member.is_some())
        .filter(|x| x.r.rested.as_ref().is_some_and(|r| !r.walked))
        .count();
    if unsold > 0 {
        println!("rest: {unsold} lots with a limit and no later sale of the walk, sold at the worse of the stored exit and its print");
    }
    Ok((coins, out))
}

/// The counter's lots of one cell of one range and their coins' names, as `--site` builds them (`rows/brake/gas.rs` reads the
/// book and the tape's $ of each).
pub(super) fn counter_lots(
    a: &Args,
    span: &Span,
    cell: &Cell,
    row: &Row,
    quotes: &Path,
    id: u32,
) -> Result<(Vec<String>, Vec<Order>)> {
    let usd = matching(
        &cell.study.cases.lots,
        &a.tape,
        day_of(span.to) + 1,
        a.threads,
    )?;
    orders(
        &items(span, cell, row, quotes, id, &usd, "still-short")?,
        row,
    )
}

/// The three ranges as periods of their own, for the check against the rows' table.
const RANGES: [(u32, &str); 3] = [(100, "Feb-Jul"), (102, "Aug-Sep"), (101, "Oct-25 Dec")];

/// The December rows of the check: the whole month, and the days from 19.12 00:00 UTC (opened by В-380).
const DECEMBER: [(u32, &str); 2] = [(12, "Dec"), (WEEK, "19-25 Dec")];

/// The lots of one book in the columns the site's exporter reads.
const LOTS: &str = "cell\tphase\tjob\tcoin\tpos\tlot\tsd\tt_in_ms\tt_out_ms\thow\tp_in\tp_out_model\tp_out\texit_known\tsize_usd\tnet_model\tnet_real\tusd_model\tusd_real\tmfe_bps\tmae_bps\tstop_px\tt_arrive_ms\torder_px\trejected\told_ext\tmax1s_pct\tplanned_usd\tdep_usd\n";

/// The cell the exporter's layer knows: live's.
const SHOWN: u32 = 3404;

fn lot_line(out: &mut String, x: &Item, t: &Taken) -> Result<()> {
    let l = x.l;
    let model = x.m.tape / l.size;
    writeln!(
        out,
        "{SHOWN}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{model}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t0\t{}\t{DEPOSIT}",
        l.grid,
        x.ident.job,
        l.coin,
        x.ident.pos,
        x.ident.lot,
        l.sd,
        l.t_in,
        l.t_out,
        x.ident.how,
        l.p_in,
        x.ident.p_out,
        t.px,
        u8::from(x.exit.is_some()),
        t.size,
        t.pnl / t.size,
        t.size * model,
        t.pnl,
        x.m.mfe * 100.0,
        x.m.mae * 100.0,
        l.stop_px,
        l.t_arrive,
        l.p_in,
        x.rejected,
        t.size,
    )?;
    Ok(())
}

/// A take setting of a book: its letter in a set's name, the share, whether the page has it (the others are the check's alone).
type Share = (&'static str, f64, bool);

const HALF: [Share; 1] = [("", 0.5, true)];
// a third first: the page's default, and the one the union's lots take their stored values from
const SHARES: [Share; 4] = [
    ("t", 1.0 / 3.0, true),
    ("n", 0.0, true),
    ("h", 0.5, true),
    ("w", 2.0 / 3.0, false),
];

/// The page's number of a book, its row and its take settings.
const BOOKS: [(&str, &str, &[Share]); 4] = [
    ("1", "0 live", &HALF),
    ("2", "1 near limit", &HALF),
    ("3", "S2 live + still line + near limit", &HALF),
    ("4", "A3 + near limit", &SHARES),
];

/// The ranges one writing reads, with their days and walk's quotes; `size` = the size plan's files in place of the countings.
struct Part<'a> {
    spans: Vec<&'a Span>,
    ranges: Vec<&'a Range>,
    quotes: &'a [PathBuf],
    out: &'a Path,
    size: bool,
}

/// `again` = the reading of range `--size-from` without the one before it, for `--size-out`.
pub fn write(a: &Args, spans: &[Span], ranges: &[Range], again: Option<&Range>) -> Result<()> {
    ensure!(a.quotes.len() == spans.len(), "a quotes file a range");
    let mut parts = vec![Part {
        spans: spans.iter().collect(),
        ranges: ranges.iter().collect(),
        quotes: &a.quotes,
        out: &a.out,
        size: a.size,
    }];
    if let (Some(out), Some(first)) = (&a.size_out, again) {
        parts.push(Part {
            spans: spans.iter().skip(a.size_from).collect(),
            ranges: std::iter::once(first)
                .chain(ranges.iter().skip(a.size_from + 1))
                .collect(),
            quotes: a.quotes.get(a.size_from..).context("--size-from")?,
            out,
            size: true,
        });
    }
    // a part's books one after another when the part is alone (their lines in the books' order); the size plan's beside them,
    // or after them under `--one-by-one`
    if a.one_by_one {
        return parts.iter().try_for_each(|p| books(a, p));
    }
    std::thread::scope(|scope| {
        let running: Vec<_> = parts
            .iter()
            .map(|p| scope.spawn(move || books(a, p)))
            .collect();
        running
            .into_iter()
            .try_for_each(|j| j.join().map_err(|_| anyhow!("a book's writer failed"))?)
    })
}

fn books(a: &Args, p: &Part<'_>) -> Result<()> {
    // the $ against each lot's order, read once a range and cell
    let mut against: HashMap<(usize, bool), Vec<(f64, f64)>> = HashMap::new();
    for name in &a.site {
        let &(_, row, shares) = BOOKS
            .iter()
            .find(|b| b.0 == name.as_str())
            .with_context(|| format!("no book {name}"))?;
        let row = rows::named(row)?;
        let flight = if p.size { a.size_flight } else { a.site_flight };
        let (_, live, near) = super::cells_at(flight);
        let id = if row.near() { near } else { live };
        let mut all: Vec<Item> = Vec::new();
        for (at, ((span, range), path)) in p.spans.iter().zip(&p.ranges).zip(p.quotes).enumerate() {
            let cell = range
                .cell(flight, row.near(), false)
                .with_context(|| format!("no cell at {flight} ms"))?;
            let usd = match against.entry((at, row.near())) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => e.insert(matching(
                    &cell.study.cases.lots,
                    &a.tape,
                    day_of(span.to) + 1,
                    a.threads,
                )?),
            };
            let note = if p.size && a.size_out.is_some() {
                "still-short-size"
            } else {
                "still-short"
            };
            all.extend(items(span, cell, &row, path, id, usd, note)?);
        }
        all.sort_by(|a, b| (a.l.grid, a.l.t_in, &a.l.coin).cmp(&(b.l.grid, b.l.t_in, &b.l.coin)));
        let (coins, lots) = orders(&all, &row)?;
        if p.size {
            let last = p
                .spans
                .iter()
                .map(|s| day_of(s.to))
                .max()
                .context("no range")?
                + 1;
            size::write(
                &p.out.join(name),
                &p.spans,
                id,
                &all,
                (&coins, &lots),
                row.sizes(),
                &a.tape,
                last,
                a.threads,
            )?;
            continue;
        }
        gates(&all, &row);
        check(name, &lots, shares);
        hand(&p.out.join(name), a, &all, &lots, shares)?;
        book_of(&p.out.join(name), name, &all, (&coins, &lots), shares)?;
    }
    Ok(())
}

/// The mean of the four grids of a number.
fn mean4(grids: &[Counting], of: fn(&Counting) -> f64) -> f64 {
    grids.iter().map(of).sum::<f64>() / 4.0
}

fn earned(c: &Counting) -> f64 {
    c.taken.iter().map(|t| t.pnl).sum()
}

fn fallen(c: &Counting) -> f64 {
    falls(&c.pieces, DEPOSIT, false).0
}

fn lots_of(c: &Counting) -> f64 {
    count(c.taken.len())
}

/// The share of winning lots, %.
fn won(c: &Counting) -> f64 {
    let wins = c.taken.iter().filter(|t| t.pnl > 0.0).count();
    100.0 * count(wins) / count(c.taken.len().max(1))
}

/// The worst lot, $.
fn worst(c: &Counting) -> f64 {
    c.taken.iter().map(|t| t.pnl).fold(0.0, f64::min)
}

/// Each range and December alone at 1x with a fixed deposit, the mean of four grids and the grid the site shows (0).
fn check(name: &str, lots: &[Order], shares: &[Share]) {
    for &(letter, half, _) in shares {
        limited(name, letter, lots, half);
        for (period, range) in RANGES.into_iter().chain(DECEMBER) {
            let how = How {
                period,
                lev: 1.0,
                money: Money::Fixed,
                start: DEPOSIT,
                half,
                market: None,
            };
            let grids: Vec<Counting> = GRIDS.iter().map(|&g| deal(lots, &how, g)).collect();
            println!(
                "check {name}{letter} {range}: risk/reward {:.2}, fall {:.1} %, {:.0} $, {:.2} lots, won {:.0} %, worst {:.1} $",
                mean4(&grids, reward),
                mean4(&grids, fallen) / DEPOSIT * 100.0,
                mean4(&grids, earned),
                mean4(&grids, lots_of),
                mean4(&grids, won),
                mean4(&grids, worst),
            );
            let capped = How {
                market: Some(0.10),
                ..how
            };
            let held: Vec<Counting> = GRIDS.iter().map(|&g| deal(lots, &capped, g)).collect();
            println!(
                "share10 {name}{letter} {range}: fixed 500 $ 1x {:.0} $ against {:.0} $ by the engine's rule",
                mean4(&held, earned),
                mean4(&grids, earned),
            );
            if let Some(c) = grids.first() {
                println!(
                    "grid0 {name}{letter} {range}: risk/reward {:.2}, fall {:.1} %, {:.0} $, {} lots, won {:.0} %, worst {:.1} $",
                    reward(c),
                    fallen(c) / DEPOSIT * 100.0,
                    earned(c),
                    c.taken.len(),
                    won(c),
                    worst(c),
                );
            }
        }
    }
}

/// The page's default counting (all months, the deposit followed, no order above 1 000 $, 1x) at 10 and 25 % of the market, for a
/// check by hand.
fn limited(name: &str, letter: &str, lots: &[Order], half: f64) {
    for share in [0.10, 0.25] {
        let how = How {
            period: 0,
            lev: 1.0,
            money: Money::Partial { cap: 1000.0 },
            start: DEPOSIT,
            half,
            market: Some(share),
        };
        let grids: Vec<Counting> = GRIDS.iter().map(|&g| deal(lots, &how, g)).collect();
        let Some(c) = grids.first() else { return };
        let mut months: BTreeMap<u32, f64> = BTreeMap::new();
        for t in &c.taken {
            if let Some(x) = lots.get(t.at) {
                *months.entry(month_no(x.t_in)).or_default() += t.pnl;
            }
        }
        println!(
            "limit1000 {name}{letter} share {share}: grid 0 {:.0} $ (mean of four {:.0}), fall {:.0} $, risk/reward {:.2}, won {:.0} %, worst {:.0} $, months {}",
            earned(c),
            mean4(&grids, earned),
            fallen(c),
            reward(c),
            won(c),
            worst(c),
            months
                .iter()
                .map(|(m, v)| format!("{m}:{v:.0}"))
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
}

/// Ten trades to be checked by eye against the tape (`hand.tsv`): at 1x, all months, fixed, the first take setting - the four
/// largest wins, the four largest losses and the first two of March not among them. For each: the limit, the arrival, the fill, the
/// first print strictly beyond the limit since the arrival, the prints of the fill's millisecond, the exit.
fn hand(out: &Path, a: &Args, all: &[Item], lots: &[Order], shares: &[Share]) -> Result<()> {
    let how = How {
        period: 0,
        lev: 1.0,
        money: Money::Fixed,
        start: DEPOSIT,
        half: shares.first().map_or(0.5, |s| s.1),
        market: None,
    };
    let mut v = deal(lots, &how, 0).taken;
    v.sort_by(|a, b| b.pnl.total_cmp(&a.pnl));
    let mut ten: Vec<Taken> = v.iter().take(4).copied().collect();
    ten.extend(v.iter().rev().take(4).copied());
    let mut march: Vec<Taken> = v
        .iter()
        .filter(|t| all.get(t.at).is_some_and(|x| month_no(x.l.t_in) == 3))
        .filter(|t| !ten.iter().any(|y| y.at == t.at))
        .copied()
        .collect();
    march.sort_by_key(|t| all.get(t.at).map_or(0, |x| x.l.t_in));
    ten.extend(march.into_iter().take(2));
    let mut text = String::from(
        "coin\tsd\tlimit\tt_arrive_ms\tt_fill_ms\tbeyond_ms\tbeyond_px\tprints_at_fill\tt_out_ms\tafter_fill_ms\texit_px\ttake_ms\ttake_px\tpnl\tsize\tlisted\twhy\n",
    );
    for t in &ten {
        let x = all.get(t.at).context("no lot")?;
        let l = x.l;
        let mut tape = CoinTape::with_last_day(&a.tape, &l.coin, day_of_ms(l.t_in) + 1);
        let (s, _, _) = tape.slice_usd_bm(l.t_arrive, l.t_in + 1, l.t_arrive);
        let prints: Vec<(i64, f64)> =
            s.t.iter()
                .zip(&s.pe8)
                .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8))
                .collect();
        let past = prints
            .iter()
            .find(|p| l.sign() * (l.p_in - p.1) > l.p_in * 1e-9);
        let at_fill: Vec<String> = prints
            .iter()
            .filter(|p| p.0 == l.t_in)
            .take(6)
            .map(|p| p.1.to_string())
            .collect();
        let _ = writeln!(
            text,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.2}\t{}\t{}",
            l.coin,
            l.sd,
            l.p_in,
            l.t_arrive,
            l.t_in,
            past.map_or(-1, |p| p.0),
            past.map_or(f64::NAN, |p| p.1),
            at_fill.join(","),
            t.t_out,
            t.t_out - l.t_in,
            t.px,
            t.take.map_or(-1, |k| k.1),
            t.take.map_or(f64::NAN, |k| k.2),
            t.pnl,
            t.size,
            u8::from(x.listed),
            t.why,
        );
    }
    std::fs::create_dir_all(out).with_context(|| out.display().to_string())?;
    std::fs::write(out.join("hand.tsv"), text)?;
    Ok(())
}

/// The day of a ms since 1970.
fn day_of_ms(t: i64) -> i64 {
    t.div_euclid(86_400_000)
}

/// The feed on disk, gzipped: the page reads it as it reads the tick files.
fn packed(file: &Path, text: &str) -> Result<()> {
    let mut to = GzEncoder::new(Vec::new(), Compression::default());
    to.write_all(text.as_bytes())?;
    std::fs::write(file, to.finish()?).with_context(|| file.display().to_string())
}

/// A book's feed for the page, the summary of its stored countings and the union of its lots.
fn book_of(
    out: &Path,
    name: &str,
    all: &[Item],
    (coins, orders): (&[String], &[Order]),
    shares: &[Share],
) -> Result<()> {
    std::fs::create_dir_all(out).with_context(|| out.display().to_string())?;
    packed(&out.join("feed.tsv.gz"), &feed::write(coins, orders, 0))?;
    let mut summary = String::from(
        "period\tkind\tlev\ttake\tmarket\tlimit\tusd\tfall\ttrades\twins\tmax_order\tbeyond\tdead\tusd_mean4\tfall_mean4\ttrades_mean4\trr\trr_mean4\n",
    );
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut first: Vec<Taken> = Vec::new();
    let mut counted = 0;
    for &(letter, half, _) in shares.iter().filter(|s| s.2) {
        for period in periods(orders) {
            for (kind, follows) in [("f", false), ("r", true)] {
                let limits: &[Limit] = if follows { &LIMITS } else { &FIXED };
                for ((tenths, &(edge, market)), &(tier, limit)) in (10..10 + STEPS)
                    .flat_map(|tenths| MARKET.iter().map(move |e| (tenths, e)))
                    .flat_map(|x| limits.iter().map(move |k| (x, k)))
                {
                    let how = How {
                        period,
                        lev: f64::from(tenths) / 10.0,
                        money: match (follows, limit) {
                            (false, _) => Money::Fixed,
                            (true, Some(cap)) => Money::Partial { cap },
                            (true, None) => Money::Full { reinvest: 1.0 },
                        },
                        start: DEPOSIT,
                        half,
                        market,
                    };
                    let grids: Vec<Counting> =
                        GRIDS.iter().map(|&g| deal(orders, &how, g)).collect();
                    let Some(shown) = GRIDS
                        .iter()
                        .position(|&g| g == 0)
                        .and_then(|k| grids.get(k))
                    else {
                        anyhow::bail!("no grid 0");
                    };
                    let most = largest(shown);
                    let beyond = past_book(shown);
                    let _ = writeln!(
                        summary,
                        "{period}\t{kind}\t{:.1}\t{letter}\t{edge}\t{tier}\t{:.4}\t{:.4}\t{}\t{}\t{most:.2}\t{beyond}\t{}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{:.4}",
                        how.lev,
                        earned(shown),
                        fallen(shown),
                        shown.taken.len(),
                        shown.taken.iter().filter(|t| t.pnl > 0.0).count(),
                        u8::from(shown.dead.is_some()),
                        mean4(&grids, earned),
                        mean4(&grids, fallen),
                        mean4(&grids, lots_of),
                        reward(shown),
                        mean4(&grids, reward),
                    );
                    counted += 1;
                    for t in &shown.taken {
                        if used.insert(t.at) {
                            first.push(*t);
                        }
                    }
                }
            }
        }
    }
    // the page counts any setting: every lot some deposit could take is drawn, so one counting that turns none away
    for &(_, half, _) in shares.iter().filter(|s| s.2) {
        let how = How {
            period: 0,
            lev: 1.0,
            money: Money::Fixed,
            start: 1e12,
            half,
            market: None,
        };
        for t in deal(orders, &how, 0).taken {
            if used.insert(t.at) {
                first.push(t);
            }
        }
    }
    let (mut lots, mut takes) = (
        String::from(LOTS),
        String::from("coin\tsd\tt_in_ms\ttake_ms\ttake_px\ttake_usd\trest_px\tbehind_usd\tscale\n"),
    );
    for t in &first {
        let x = all.get(t.at).context("no lot")?;
        lot_line(&mut lots, x, t)?;
        if let Some((usd, at, px, rest)) = t.take {
            let l = x.l;
            let _ = writeln!(
                takes,
                "{}\t{}\t{}\t{at}\t{px}\t{usd}\t{rest}\t{}\t{}",
                l.coin,
                l.sd,
                l.t_in,
                l.behind.unwrap_or(f64::NAN),
                scale(l),
            );
        }
    }
    std::fs::write(out.join("summary.tsv"), summary)?;
    std::fs::write(out.join("lots.tsv"), lots)?;
    std::fs::write(out.join("take.tsv"), takes)?;
    println!(
        "{name}: {} lots in the union of {counted} countings",
        first.len()
    );
    Ok(())
}

/// What the counting at 1x with a fixed deposit must reproduce: the engine's size of every lot and the walk's net of every exit.
fn gates(all: &[Item], row: &Row) {
    let (mut lots, mut sizes, mut walked, mut nets, mut worst_size, mut worst_net) =
        (0, 0, 0, 0, 0.0_f64, 0.0_f64);
    for grid in GRIDS {
        let mut ledger: HashMap<&str, CapBook> = HashMap::new();
        for x in all.iter().filter(|x| x.l.grid == grid) {
            let l = x.l;
            let want = (DEPOSIT * 0.01 / (l.stop_share() + MAKER + TAKER)).min(DEPOSIT);
            let cap = ledger.entry(l.coin.as_str()).or_default();
            cap.prune(l.t_in);
            let got = cap.grant(l.t_in, e8(l.p_in), l.sd > 0, true, want, x.usd);
            lots += 1;
            if (got - l.size).abs() > 0.01 {
                sizes += 1;
                worst_size = worst_size.max((got - l.size).abs());
            }
            if let Some(q) = &x.exit {
                walked += 1;
                let (px, _) = q.own_px(l.sd, x.others + l.size / l.p_in);
                let d = (net(l.sd, l.p_in, px) - l.net).abs();
                if d > 1e-9 {
                    nets += 1;
                    worst_net = worst_net.max(d);
                }
            }
        }
    }
    println!(
        "gate {}: {lots} lots, {sizes} sizes differ from the engine's (largest by {worst_size:.2} $); {walked} exits with a book, {nets} nets differ from the walk's (largest {:.3} bps)",
        row.name(),
        worst_net * 1e4
    );
}
