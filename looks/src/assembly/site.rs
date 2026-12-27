//! TK-1125, the site's countings of its numbered books (`1`, `2`, `3`, `4`; `kb/task/TK-1125/site-sets.md`): all months in one
//! 500 $ deposit and each month from its own, the deposit fixed or following, leverage 1.0 to 2.0 by 0.1.
//!
//! An order of a counting: it risks 1 % of the deposit x the leverage at the stop and is at most the deposit x the leverage; it
//! fills by the engine's own fill cap (the ledger over the $ that traded against it in its second, `fillcap`). Its exit is priced by
//! the walk's own functions on the book of that moment at its own size, never under the engine's size (`book walk --quotes`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use alpha::wickentry::book::walk::{
    price, priced_beyond, through_tape, MAKER_BPS, MAX_AGE_MS, TAKER_BPS,
};
use alpha::wickentry::book::{tsv, Book};
use alpha::wickentry::fillcap::{e8, matching_usd, CapBook, FillView, LIFE_MS};
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};
use flate2::write::GzEncoder;
use flate2::Compression;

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
const PERIODS: [u32; 10] = [0, 2, 3, 4, 5, 6, 7, 10, 11, 12];

#[derive(Clone, Copy)]
struct Quote {
    top: f64,
    depth: [f64; 14],
    age: i64,
    /// the tape's last print, and our own side's
    cap: Option<f64>,
    own: Option<f64>,
    after: Option<(f64, [f64; 14])>,
}

/// A book whose two sides are the one side the order walks.
fn book(top: f64, depth: [f64; 14]) -> Book {
    Book {
        bid: top,
        ask: top,
        age: 0,
        sgap: -1,
        b: depth,
        a: depth,
    }
}

fn net(sd: i8, p_in: f64, px: f64) -> f64 {
    f64::from(sd) * (px - p_in) / p_in - (MAKER_BPS + TAKER_BPS) * 1e-4
}

impl Quote {
    /// The walk's price at our own side's cap for `coins`, and whether part of it lies past the last band.
    fn own_px(&self, sd: i8, coins: f64) -> (f64, bool) {
        let now = book(self.top, self.depth);
        let mut px = through_tape(&now, sd, coins, self.own, 0.0);
        let beyond = priced_beyond(&now, sd, coins, self.own);
        if let (true, Some((top, depth))) = (beyond, self.after) {
            px = price(&book(top, depth), sd, coins);
            if let Some(t) = self.own {
                px = if sd > 0 { px.min(t) } else { px.max(t) };
            }
        }
        (px, beyond)
    }

    /// The walk's price at the last print's cap (a later sale's).
    fn last_px(&self, sd: i8, coins: f64) -> f64 {
        through_tape(&book(self.top, self.depth), sd, coins, self.cap, 0.0)
    }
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
        let q = Quote {
            top: tsv::parse(top)?,
            depth: bands(depth)?,
            age: tsv::parse(age)?,
            cap: maybe(cap)?,
            own: maybe(own)?,
            after: maybe(after_top)?
                .map(|t| bands(after_depth).map(|d| (t, d)))
                .transpose()?,
        };
        if q.age > MAX_AGE_MS {
            continue;
        }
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

/// Where the deposit follows: the size grows with it up to this many $, every order after that is sized from them and the rest of the
/// profit is kept beside (В-390: 1 000 $, the page's default, no letter); `None` = no limit. Uncapped first, as with the market.
type Stage = (&'static str, Option<f64>);
const STAGES: [Stage; 5] = [
    ("-kn", None),
    ("-k2000", Some(2000.0)),
    ("-k5000", Some(5000.0)),
    ("-k10000", Some(10000.0)),
    ("", Some(1000.0)),
];
const FIXED: [Stage; 1] = [("", None)];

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
}

fn items<'a>(
    span: &Span,
    cell: &'a Cell,
    row: &Row,
    path: &Path,
    id: u32,
    usd: &[(f64, f64)],
) -> Result<Vec<Item<'a>>> {
    let c = &cell.study.cases;
    let (ids, refused) = idents(&span.work, id)?;
    let q = quotes(path, id, cell.flight)?;
    let member = rows::members(cell, row);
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

/// One lot as a counting took it.
#[derive(Clone, Copy)]
struct Taken {
    at: usize,
    size: f64,
    pnl: f64,
    px: f64,
    t_out: i64,
    dep: f64,
    /// the $ the take sold, its time, price and the rest's price
    take: Option<(f64, i64, f64, f64)>,
    beyond: bool,
    /// why the rest left: 0 the engine's exit, 1 the limit at the stop, 2 the limit in part and the market, 3 the market after the
    /// limit's wait, 4 a stop with no limit of ours resting
    why: u8,
}

/// (when, $ freed, $ result)
type Piece = (i64, f64, f64);

/// How a lot of `size` $ leaves: its pieces and what the page shows of it. `half` is the share of the risk set's take, `slice` the
/// part of each print the take may have.
fn leave(
    x: &Item,
    row: &Row,
    ruled: bool,
    size: f64,
    (half, slice): (f64, f64),
    pieces: &mut Vec<Piece>,
) -> Taken {
    let l = x.l;
    let sd = l.sign();
    let coins = x.others + size.max(l.size) / l.p_in;
    let (mut left_net, mut px, beyond) = match &x.exit {
        Some(q) => {
            let (px, beyond) = q.own_px(l.sd, coins);
            (net(l.sd, l.p_in, px), px, beyond)
        }
        None => (
            l.net,
            l.p_in * (1.0 + sd * (l.net + (MAKER_BPS + TAKER_BPS) * 1e-4)),
            false,
        ),
    };
    let mut t_out = l.t_out;
    let mut why = if x.m.how == 4 { 4 } else { 0 };
    if let (true, Some(may), Some((t, stored))) = (row.stop, &x.r.limit, x.r.stop) {
        let need = size / l.p_in;
        let (mut got, mut last) = (0.0, t);
        for &(at, c) in may {
            got += c;
            last = at;
            if got >= need {
                break;
            }
        }
        let filled = (got / need).min(1.0);
        why = if filled >= 1.0 {
            1
        } else if filled > 0.0 {
            2
        } else {
            3
        };
        let at_limit = sd * (l.stop_px / l.p_in - 1.0) - MAKER - MAKER * l.stop_px / l.p_in;
        let (mut all, mut when, mut shown) = (at_limit, last, l.stop_px);
        if filled < 1.0 {
            // the rest by the market order, sent after the wait; its walk at the whole lot's size
            let (market, at) = match (&x.early, &x.late) {
                (Some(e), Some((at, q))) => (
                    left_net + net(l.sd, l.p_in, q.last_px(l.sd, coins))
                        - net(l.sd, l.p_in, e.last_px(l.sd, coins)),
                    *at,
                ),
                _ => (stored, t),
            };
            all = filled * at_limit + (1.0 - filled) * market;
            when = at;
            shown = filled * l.stop_px
                + (1.0 - filled) * l.p_in * (1.0 + sd * (market + (MAKER_BPS + TAKER_BPS) * 1e-4));
        }
        (left_net, px, t_out) = (all, shown, when);
    }
    let mut taken = 0.0;
    let mut take = None;
    let part = if !ruled {
        None
    } else if row.takes_half() {
        // the risk set's: a share of the lot waits at 2.5 %, its prints stop at the engine's exit
        (half > 0.0).then_some((l.lim, half, &l.quals))
    } else if row.splits() {
        let share = if l.sd > 0 { 0.5 } else { 2.0 / 3.0 };
        x.r.split.as_ref().map(|t| (t.price, share, &t.quals))
    } else {
        None
    };
    if let Some((price, share, quals)) = part {
        let mut left = size * share / l.p_in;
        let mut first = None;
        for &(at, c) in quals {
            if left <= 0.0 {
                break;
            }
            let got = (c * slice).min(left);
            left -= got;
            taken += got;
            first.get_or_insert(at);
            pieces.push((
                at,
                got * l.p_in,
                got * sd * (price - l.p_in) - got * (price + l.p_in) * MAKER,
            ));
        }
        take = first.map(|at| (taken * l.p_in, at, price, px));
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push((t_out, rest, rest * left_net));
    if let Some((_, _, lim, rest_px)) = take {
        let qty = size / l.p_in;
        px = (taken * lim + (qty - taken) * rest_px) / qty;
    }
    Taken {
        at: 0,
        size,
        pnl: 0.0,
        px,
        t_out,
        dep: 0.0,
        take,
        beyond,
        why,
    }
}

struct Counting {
    taken: Vec<Taken>,
    /// every piece of every taken lot
    pieces: Vec<Piece>,
    dead: bool,
    /// the entry of the first lot sized from the stage
    reached: Option<i64>,
}

/// One counting: the period, the leverage, whether the deposit follows, the share of the take.
struct How {
    period: u32,
    lev: f64,
    follows: bool,
    half: f64,
    market: Option<f64>,
    stage: Option<f64>,
}

/// The two ranges as periods of their own, for the check against the rows' table.
const RANGES: [(u32, &str); 2] = [(100, "Feb-Jul"), (101, "Oct-18 Dec")];

/// The December rows of the check: the whole month, and the days from 19.12 00:00 UTC (opened by В-380).
const DECEMBER: [(u32, &str); 2] = [(12, "Dec"), (WEEK, "19-25 Dec")];
const WEEK: u32 = 1219;
const WEEK_FROM_MS: i64 = 1_797_638_400_000;

/// Whether a period takes the lot entered at `t`. The month is by the page's clock (GMT+4): the last hours of 31 July UTC are its
/// 1 August, a month the study has not - July's.
fn holds(period: u32, t: i64) -> bool {
    let m = month(t) % 100;
    let m = if m == 8 { 7 } else { m };
    match period {
        0 => true,
        100 => m <= 7,
        101 => m >= 10,
        WEEK => m == 12 && t >= WEEK_FROM_MS,
        p => m == p,
    }
}

/// One grid's deposit over the lots of a period.
fn deal(items: &[Item], row: &Row, how: &How, grid: u32) -> Counting {
    let &How {
        period,
        lev,
        follows,
        half,
        market,
        stage,
    } = how;
    let mut out = Counting {
        taken: Vec::new(),
        pieces: Vec::new(),
        dead: false,
        reached: None,
    };
    // the engine's fill-cap ledger, a coin
    let mut ledger: HashMap<&str, CapBook> = HashMap::new();
    let mut open: Vec<Piece> = Vec::new();
    let mut dep = DEPOSIT;
    for (at, x) in items.iter().enumerate().filter(|(_, x)| x.l.grid == grid) {
        let l = x.l;
        open.retain(|h| {
            let closed = h.0 <= l.t_in;
            if closed {
                dep += h.2;
            }
            !closed
        });
        out.dead |= dep <= 0.0;
        let d = if follows {
            stage.map_or(dep, |k| dep.min(k)).max(0.0)
        } else {
            DEPOSIT
        };
        if follows && out.reached.is_none() && stage.is_some_and(|k| dep >= k) {
            out.reached = Some(l.t_in);
        }
        let want = (lev * d * 0.01 / (l.stop_share() + MAKER + TAKER)).min(lev * d);
        let cap = ledger.entry(l.coin.as_str()).or_default();
        cap.prune(l.t_in);
        let got = cap.grant(l.t_in, e8(l.p_in), l.sd > 0, true, want, x.usd);
        let Some(ruled) = x.member else { continue };
        if out.dead || !holds(period, l.t_in) {
            continue;
        }
        let size = got * if ruled && row.sizes() { scale(l) } else { 1.0 };
        let size = market.map_or(size, |s| size.min(s * x.past));
        let held: f64 = open.iter().map(|h| h.1).sum();
        if size <= 1e-9 || held + size > lev * d + 1e-9 {
            continue;
        }
        let from = out.pieces.len();
        let slice = market.unwrap_or(1.0);
        let mut t = leave(x, row, ruled, size, (half, slice), &mut out.pieces);
        let mine = out.pieces.get(from..).unwrap_or_default();
        (t.at, t.dep, t.pnl) = (at, d, mine.iter().map(|p| p.2).sum());
        open.extend_from_slice(mine);
        out.taken.push(t);
    }
    out.dead |= dep + open.iter().map(|h| h.2).sum::<f64>() <= 0.0;
    out
}

/// Risk to reward: the mean $ of a winning lot over the mean $ of a losing one; 0 without both.
fn reward(c: &Counting) -> f64 {
    let (mut won, mut wins, mut lost, mut losses) = (0.0, 0, 0.0, 0);
    for t in &c.taken {
        if t.pnl > 0.0 {
            won += t.pnl;
            wins += 1;
        } else {
            lost -= t.pnl;
            losses += 1;
        }
    }
    if wins == 0 || losses == 0 || lost <= 0.0 {
        return 0.0;
    }
    (won / count(wins)) / (lost / count(losses))
}

/// The largest fall of the closed $.
fn fall(pieces: &[Piece]) -> f64 {
    let mut v: Vec<(i64, f64)> = pieces.iter().map(|p| (p.0, p.2)).collect();
    v.sort_by_key(|x| x.0);
    let (mut cum, mut top, mut dd) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (_, pnl) in v {
        cum += pnl;
        top = top.max(cum);
        dd = dd.max(top - cum);
    }
    dd
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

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

/// A row of a set's file: coin, entry ms, long, $ of the order, $ result, exit price, best and worst $, the deposit at the entry,
/// the $ at the tape's price, the exit ms, the take `[ms, price, $, the rest's price]` or null, the list's own (1) or the still
/// line's (0), and why the rest left (`Taken::why`).
fn set_row(out: &mut String, x: &Item, t: &Taken) -> Result<()> {
    let l = x.l;
    let fees = l.sign() * (t.px - l.p_in) / l.p_in * t.size - t.pnl;
    write!(
        out,
        "[\"{}\",{},{},{:.4},{:.6},{},{:.4},{:.4},{:.2},{:.4},{},",
        l.coin,
        l.t_in,
        u8::from(l.sd > 0),
        t.size,
        t.pnl,
        t.px,
        x.m.mfe / 100.0 * t.size - fees,
        x.m.mae / 100.0 * t.size - fees,
        t.dep,
        t.size * x.m.tape / l.size,
        t.t_out,
    )?;
    match t.take {
        Some((usd, at, px, rest)) => write!(out, "[{at},{px},{usd:.4},{rest}]")?,
        None => out.push_str("null"),
    }
    write!(out, ",{},{}]", u8::from(x.listed), t.why)?;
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

pub fn write(a: &Args, spans: &[Span], ranges: &[Range]) -> Result<()> {
    ensure!(a.quotes.len() == spans.len(), "a quotes file a range");
    // the $ against each lot's order, read once a range and cell
    let mut against: HashMap<(usize, bool), Vec<(f64, f64)>> = HashMap::new();
    for name in &a.site {
        let &(_, row, shares) = BOOKS
            .iter()
            .find(|b| b.0 == name.as_str())
            .with_context(|| format!("no book {name}"))?;
        let row = rows::named(row)?;
        let id = if row.near() {
            super::CELLS[0].2
        } else {
            super::CELLS[0].1
        };
        let mut all: Vec<Item> = Vec::new();
        for (at, ((span, range), path)) in spans.iter().zip(ranges).zip(&a.quotes).enumerate() {
            let cell = range
                .cell(4, row.near(), false)
                .context("no cell at 4 ms")?;
            let usd = match against.entry((at, row.near())) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => e.insert(matching(
                    &cell.study.cases.lots,
                    &a.tape,
                    day_of(span.to) + 1,
                    a.threads,
                )?),
            };
            all.extend(items(span, cell, &row, path, id, usd)?);
        }
        all.sort_by(|a, b| (a.l.grid, a.l.t_in, &a.l.coin).cmp(&(b.l.grid, b.l.t_in, &b.l.coin)));
        gates(&all, &row);
        check(name, &all, &row, shares);
        hand(&a.out.join(name), a, &all, &row, shares)?;
        book_of(&a.out.join(name), name, &all, &row, shares)?;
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
    fall(&c.pieces)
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
fn check(name: &str, all: &[Item], row: &Row, shares: &[Share]) {
    for &(letter, half, _) in shares {
        staged(name, letter, all, row, half);
        for (period, range) in RANGES.into_iter().chain(DECEMBER) {
            let how = How {
                period,
                lev: 1.0,
                follows: false,
                half,
                market: None,
                stage: None,
            };
            let grids: Vec<Counting> = GRIDS.iter().map(|&g| deal(all, row, &how, g)).collect();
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
            let held: Vec<Counting> = GRIDS.iter().map(|&g| deal(all, row, &capped, g)).collect();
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

/// The page's default counting (all months, the deposit followed up to 1 000 $, 10 % of the market, 1x), for a check by hand.
fn staged(name: &str, letter: &str, all: &[Item], row: &Row, half: f64) {
    let how = How {
        period: 0,
        lev: 1.0,
        follows: true,
        half,
        market: Some(0.10),
        stage: Some(1000.0),
    };
    let grids: Vec<Counting> = GRIDS.iter().map(|&g| deal(all, row, &how, g)).collect();
    let Some(c) = grids.first() else { return };
    let mut months: BTreeMap<u32, f64> = BTreeMap::new();
    for t in &c.taken {
        if let Some(x) = all.get(t.at) {
            *months.entry(month(x.l.t_in) % 100).or_default() += t.pnl;
        }
    }
    println!(
        "stage1000 {name}{letter}: grid 0 {:.0} $ (mean of four {:.0}), fall {:.0} $ = {:.1} % of the stage, risk/reward {:.2}, reached at {} ms, months {}",
        earned(c),
        mean4(&grids, earned),
        fallen(c),
        fallen(c) / 10.0,
        reward(c),
        c.reached.unwrap_or(0),
        months
            .iter()
            .map(|(m, v)| format!("{m}:{v:.0}"))
            .collect::<Vec<_>>()
            .join(" "),
    );
}

/// Ten trades to be checked by eye against the tape (`hand.tsv`): at 1x, all months, fixed, the first take setting - the four
/// largest wins, the four largest losses and the first two of March not among them. For each: the limit, the arrival, the fill, the
/// first print strictly beyond the limit since the arrival, the prints of the fill's millisecond, the exit.
fn hand(out: &Path, a: &Args, all: &[Item], row: &Row, shares: &[Share]) -> Result<()> {
    let how = How {
        period: 0,
        lev: 1.0,
        follows: false,
        half: shares.first().map_or(0.5, |s| s.1),
        market: None,
        stage: None,
    };
    let mut v = deal(all, row, &how, 0).taken;
    v.sort_by(|a, b| b.pnl.total_cmp(&a.pnl));
    let mut ten: Vec<Taken> = v.iter().take(4).copied().collect();
    ten.extend(v.iter().rev().take(4).copied());
    let mut march: Vec<Taken> = v
        .iter()
        .filter(|t| all.get(t.at).is_some_and(|x| month(x.l.t_in) % 100 == 3))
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

/// A set on disk, gzipped: the page reads it as it reads the tick files.
fn packed(file: &Path, text: &str) -> Result<()> {
    let mut to = GzEncoder::new(Vec::new(), Compression::default());
    to.write_all(text.as_bytes())?;
    std::fs::write(file, to.finish()?).with_context(|| file.display().to_string())
}

/// Every counting of one book, its summary and the union of its lots.
fn book_of(out: &Path, name: &str, all: &[Item], row: &Row, shares: &[Share]) -> Result<()> {
    let dir = out.join("sets");
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    let mut summary = String::from(
        "period\tkind\tlev\ttake\tmarket\tstage\tusd\tfall\ttrades\twins\tmax_order\tbeyond\tdead\tusd_mean4\tfall_mean4\ttrades_mean4\trr\trr_mean4\n",
    );
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut first: Vec<Taken> = Vec::new();
    let mut written = 0;
    for &(letter, half, shown_on_page) in shares.iter().filter(|s| s.2) {
        for period in PERIODS {
            for (kind, follows) in [("f", false), ("r", true)] {
                let stages: &[Stage] = if follows { &STAGES } else { &FIXED };
                for ((tenths, &(edge, market)), &(tier, stage)) in (10..10 + STEPS)
                    .flat_map(|tenths| MARKET.iter().map(move |e| (tenths, e)))
                    .flat_map(|x| stages.iter().map(move |k| (x, k)))
                {
                    let how = How {
                        period,
                        lev: f64::from(tenths) / 10.0,
                        follows,
                        half,
                        market,
                        stage,
                    };
                    let grids: Vec<Counting> =
                        GRIDS.iter().map(|&g| deal(all, row, &how, g)).collect();
                    let Some(shown) = GRIDS
                        .iter()
                        .position(|&g| g == 0)
                        .and_then(|k| grids.get(k))
                    else {
                        anyhow::bail!("no grid 0");
                    };
                    let most = shown.taken.iter().map(|t| t.size).fold(0.0, f64::max);
                    let beyond = shown.taken.iter().filter(|t| t.beyond).count();
                    let _ = writeln!(
                        summary,
                        "{period}\t{kind}\t{:.1}\t{letter}\t{edge}\t{tier}\t{:.4}\t{:.4}\t{}\t{}\t{most:.2}\t{beyond}\t{}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{:.4}",
                        how.lev,
                        earned(shown),
                        fallen(shown),
                        shown.taken.len(),
                        shown.taken.iter().filter(|t| t.pnl > 0.0).count(),
                        u8::from(shown.dead),
                        mean4(&grids, earned),
                        mean4(&grids, fallen),
                        mean4(&grids, lots_of),
                        reward(shown),
                        mean4(&grids, reward),
                    );
                    let mut json = format!(
                        "{{\"max_order\":{most:.2},\"beyond\":{beyond},\"dead\":{},\"rows\":[",
                        shown.dead
                    );
                    for (n, t) in shown.taken.iter().enumerate() {
                        let x = all.get(t.at).context("no lot")?;
                        if n > 0 {
                            json.push(',');
                        }
                        set_row(&mut json, x, t)?;
                        if used.insert(t.at) {
                            first.push(*t);
                        }
                    }
                    json.push_str("]}");
                    let file = dir.join(format!(
                        "{period}-{kind}{tenths}{letter}{edge}{tier}.json.gz"
                    ));
                    if shown_on_page {
                        packed(&file, &json)?;
                        written += 1;
                    }
                }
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
        "{name}: {} lots in the union of {written} countings",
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
