//! H-591, `fresh-book.md`: two marks of the whole book at the send. **reach** = the $ between the extreme and live's stop in the last
//! book that had arrived in Tokyo before the send, over the stick's takers' $ of the 100 ms to the send; **pulled** = the same $ in that
//! book over those in the last book arrived before the stick's start. `marks` sees nothing after the send; `read` adds the outcomes.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::book::{self, Book, Rec, Window};
use super::data::{self, Arrival, Print, Stick};
use super::flight;
use super::live::{self, Order};
use super::marks::{self, Moment};
use super::speed;
use super::stats::{self, Cell};

/// 1 .. 10 November 2026: the only days read.
pub const FIRST: i64 = 20_758;
pub const LAST: i64 = 20_767;
/// The book is kept from this before `t0` to this after the last moment, ms.
const BEFORE: i64 = 5_000;
pub const AFTER: i64 = 10_000;
/// A book older than this is no book, ms.
const STALE: i64 = 2_000;

pub fn day_in(day: i64) -> bool {
    (FIRST..=LAST).contains(&day)
}

/// Live's stop from the price: a quarter of the blow, held between 0.3 and 5 %.
pub fn stop_frac(ref_p: i64, ext: i64) -> f64 {
    (0.25 * (f64_from_i64(ext) / f64_from_i64(ref_p) - 1.0).abs()).clamp(0.003, 0.05)
}

/// The prices between the extreme and the stop, low first (x1e8).
pub fn span(d: i64, ext: i64, stop: f64) -> (i64, i64) {
    let e = f64_from_i64(ext);
    let lvl = i64_from_f64((e * (1.0 + f64_from_i64(d) * stop)).round());
    (ext.min(lvl), ext.max(lvl))
}

/// The sticks of one coin-day and their moments.
pub(super) fn moments_of(tape: &mut CoinTape, sticks: &[Stick]) -> Vec<(Stick, Vec<Moment>)> {
    sticks
        .iter()
        .map(|s| {
            let prints = data::tape(tape, s.t0 - data::WING, s.t0 + 2 * data::WING + 1);
            (s.clone(), marks::moments(&prints, s))
        })
        .collect()
}

/// The windows of one coin-day (a stick with no moment needs none), kept `after` ms past its last moment.
pub fn windows(of: &[(Stick, Vec<Moment>)], after: i64) -> Vec<Window> {
    let w = of
        .iter()
        .filter_map(|(s, m)| {
            let last = m.iter().map(|m| m.ts).max()?;
            Some(Window {
                a: s.t0 - BEFORE,
                b: last + after,
                lo_ref: s.ref_p,
                hi_ref: s.ref_p,
            })
        })
        .collect();
    book::merge(w)
}

/// Rebuild one coin-day's book from the CSV on stdin; `quotes` = the cut of the same day's best quotes, for the gate.
pub fn cut(
    sticks: &[Stick],
    coin: &str,
    day: i64,
    ticks: Option<&Path>,
    quotes: &Path,
    out: &Path,
    after: i64,
    input: impl std::io::BufRead,
) -> Result<()> {
    anyhow::ensure!(day_in(day), "day {day} is not one of 1 .. 10 November");
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let mine: Vec<Stick> = sticks
        .iter()
        .filter(|s| s.coin == coin && data::day_of(s.t0) == day)
        .cloned()
        .collect();
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut tape = CoinTape::new(&ticks, coin);
    let windows = windows(&moments_of(&mut tape, &mine), after);
    let date = data::date_of(day)?;
    let q = data::read_quotes(&quotes.join(format!("{coin}-{date}.q")))?;
    let file = std::fs::File::create(out.join(format!("{coin}-{date}.bk")))?;
    let mut z = zstd::Encoder::new(std::io::BufWriter::new(file), 3)?.auto_finish();
    let gate = book::rebuild(&windows, &q, input, &mut z)?;
    drop(z);
    std::fs::write(
        out.join(format!("{coin}-{date}.gate")),
        book::gate_line(coin, day, windows.len(), &gate)?,
    )?;
    Ok(())
}

/// The book's state read at one time of one clock.
#[derive(Clone, Copy, Default, Debug)]
pub struct Seen {
    pub money: f64,
    /// the exchange's time of the last applied record, µs
    pub t: i64,
    pub loc: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct Query {
    /// µs: of the arrival in Tokyo or of the exchange, as `tokyo`
    pub at: i64,
    pub bids: bool,
    pub lo: i64,
    pub hi: i64,
}

/// One sweep over the records: each query is answered with the book of the records at or before it. `None`: no book, or too old.
pub fn sweep(recs: &[Rec], queries: &[Query], tokyo: bool) -> Vec<Option<Seen>> {
    let mut order: Vec<usize> = (0..queries.len()).collect();
    order.sort_by_key(|&i| queries.get(i).map_or(0, |q| q.at));
    let mut out = vec![None; queries.len()];
    let mut book = Book::default();
    let (mut next, mut last) = (0, None);
    for i in order {
        let Some(q) = queries.get(i) else { continue };
        while let Some(r) = recs
            .get(next)
            .filter(|r| (if tokyo { r.loc } else { r.t }) <= q.at)
        {
            if r.state {
                book.clear();
            }
            for &(p, a) in &r.levels {
                book.set(p, a);
            }
            last = Some((r.t, r.loc));
            next += 1;
        }
        let Some((t, loc)) = last else { continue };
        if q.at - if tokyo { loc } else { t } > STALE * 1_000 {
            continue;
        }
        if let Some(slot) = out.get_mut(i) {
            *slot = Some(Seen {
                money: book.money(q.bids, q.lo, q.hi),
                t,
                loc,
            });
        }
    }
    out
}

/// The arrival in Tokyo of the print that called the moment (`marks::in_tokyo`'s definition), µs.
pub(super) fn arrival(arrivals: &[Arrival], d: i64, ts: i64, p: Option<i64>) -> Option<i64> {
    let ms = arrivals
        .iter()
        .skip(arrivals.partition_point(|a| a.t < ts))
        .take_while(|a| a.t == ts);
    let Some(p) = p else {
        return ms.map(|a| a.loc).max();
    };
    let sale = d < 0;
    ms.clone()
        .find(|a| a.p == p && a.bm == sale)
        .or_else(|| ms.clone().find(|a| a.p == p))
        .map(|a| a.loc)
}

/// A send to mark: a moment of a stick, or a live order.
struct Send {
    d: i64,
    t0: i64,
    ext: i64,
    ts: i64,
    /// the print that called it (a moment); a live order has its ms alone
    p: Option<i64>,
    stop: f64,
}

/// Everything known at the send.
#[derive(Clone, Copy, Debug)]
pub struct Marked {
    pub reach: f64,
    pub pulled: f64,
    pub money: f64,
    pub taker: f64,
    pub before: f64,
    /// age of the last book at the send, ms: by Tokyo's arrival and by the exchange
    pub age_tokyo: f64,
    pub age_exchange: f64,
    /// the book that had arrived is stamped at or after `t0`
    pub inside: bool,
}

const NONE: Marked = Marked {
    reach: f64::NAN,
    pulled: f64::NAN,
    money: f64::NAN,
    taker: f64::NAN,
    before: f64::NAN,
    age_tokyo: f64::NAN,
    age_exchange: f64::NAN,
    inside: false,
};

/// `num / den`: nothing over nothing is no mark, something over nothing is without end.
pub fn over(num: f64, den: f64) -> f64 {
    if den > 0.0 {
        num / den
    } else if num > 0.0 {
        f64::INFINITY
    } else {
        f64::NAN
    }
}

/// The takers' $ in the stick's direction of `(ts - 100, ts]`.
fn takers(t: &[i64], usd: &[f64], bm: &[bool], d: i64, ts: i64) -> f64 {
    t.iter()
        .zip(usd)
        .zip(bm)
        .filter(|((&t, _), &bm)| t > ts - 100 && t <= ts && bm == (d < 0))
        .map(|((_, u), _)| u)
        .sum()
}

fn mark_sends(
    tape: &mut CoinTape,
    recs: &[Rec],
    arrivals: &[Arrival],
    sends: &[Send],
) -> Vec<Marked> {
    let mut tokyo = Vec::new();
    let mut exchange = Vec::new();
    let mut arrived = Vec::with_capacity(sends.len());
    for s in sends {
        let (lo, hi) = span(s.d, s.ext, s.stop);
        let q = |at| Query {
            at,
            bids: s.d < 0,
            lo,
            hi,
        };
        let a = arrival(arrivals, s.d, s.ts, s.p);
        arrived.push(a);
        tokyo.push(q(a.unwrap_or(i64::MIN)));
        tokyo.push(q((s.t0 - 1_000) * 1_000));
        // the exchange's time of a ms holds all its updates
        exchange.push(q(s.ts * 1_000 + 999));
    }
    let tokyo = sweep(recs, &tokyo, true);
    let exchange = sweep(recs, &exchange, false);
    sends
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (Some(a), Some(Some(now))) = (arrived.get(i).copied().flatten(), tokyo.get(2 * i))
            else {
                return NONE;
            };
            let before = tokyo.get(2 * i + 1).copied().flatten();
            let (slice, usd, bm) = tape.slice_usd_bm(s.ts - 100, s.ts + 1, s.ts - 100);
            let taker = takers(&slice.t, &usd, &bm, s.d, s.ts);
            let age_exchange = exchange.get(i).copied().flatten().map_or(f64::NAN, |e| {
                f64_from_i64(s.ts * 1_000 - e.t).max(0.0) / 1_000.0
            });
            Marked {
                reach: over(now.money, taker),
                pulled: before.map_or(f64::NAN, |b| over(now.money, b.money)),
                money: now.money,
                taker,
                before: before.map_or(f64::NAN, |b| b.money),
                age_tokyo: f64_from_i64(a - now.loc) / 1_000.0,
                age_exchange,
                inside: now.t >= s.t0 * 1_000,
            }
        })
        .collect()
}

const COLS: [&str; 19] = [
    "day",
    "coin",
    "d",
    "kind",
    "t0",
    "ts",
    "ref",
    "ext",
    "way",
    "step",
    "dayvol",
    "reach",
    "pulled",
    "money",
    "taker",
    "before",
    "age_tokyo",
    "age_ex",
    "inside",
];

/// One row of `fresh.tsv`.
#[derive(Clone, Debug)]
pub struct Row {
    pub day: i64,
    pub coin: String,
    pub d: i64,
    pub kind: u8,
    pub t0: i64,
    pub ts: i64,
    pub ref_p: i64,
    pub ext: i64,
    pub way: f64,
    pub step: f64,
    pub dayvol: f64,
    pub m: Marked,
}

fn row_line(r: &Row) -> String {
    let m = r.m;
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        r.day,
        r.coin,
        r.d,
        r.kind,
        r.t0,
        r.ts,
        r.ref_p,
        r.ext,
        r.way,
        r.step,
        r.dayvol,
        m.reach,
        m.pulled,
        m.money,
        m.taker,
        m.before,
        m.age_tokyo,
        m.age_exchange,
        u8::from(m.inside)
    )
}

pub fn read_rows(path: &Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, COLS)?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let f: [&str; 19] = tsv::fields(&line, &at)?;
        let [day, coin, d, kind, t0, ts, ref_p, ext, way, step, dayvol, reach, pulled, money, taker, before, age_tokyo, age_ex, inside] =
            f;
        out.push(Row {
            day: day.parse()?,
            coin: coin.to_string(),
            d: d.parse()?,
            kind: kind.parse()?,
            t0: t0.parse()?,
            ts: ts.parse()?,
            ref_p: ref_p.parse()?,
            ext: ext.parse()?,
            way: way.parse()?,
            step: step.parse()?,
            dayvol: dayvol.parse()?,
            m: Marked {
                reach: reach.parse()?,
                pulled: pulled.parse()?,
                money: money.parse()?,
                taker: taker.parse()?,
                before: before.parse()?,
                age_tokyo: age_tokyo.parse()?,
                age_exchange: age_ex.parse()?,
                inside: inside == "1",
            },
        });
    }
    Ok(out)
}

/// Where the cut files of the days are.
pub struct Inputs<'a> {
    pub book: &'a Path,
    pub quotes: &'a Path,
    pub ticks: Option<&'a Path>,
    pub orders: &'a Path,
    pub runs: &'a Path,
}

/// The rows of one coin-day: the moments of its sticks, and live's orders of it.
fn coin_day(
    input: &Inputs,
    coin: &str,
    day: i64,
    sticks: &[Stick],
    orders: &[(Order, speed::Blow)],
) -> Result<(Vec<Row>, Vec<String>)> {
    let ticks = input.ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut tape = CoinTape::new(&ticks, coin);
    let date = data::date_of(day)?;
    let recs = book::read_store(&input.book.join(format!("{coin}-{date}.bk")))?;
    let arrivals = data::read_arrivals(&input.quotes.join(format!("{coin}-{date}.tr")))?;
    let of = moments_of(&mut tape, sticks);
    let day_start = day * data::DAY_MS;
    let (_, usd, _) = tape.slice_usd_bm(day_start, day_start + data::DAY_MS, day_start);
    let dayvol: f64 = usd.iter().sum();
    let mut meta = Vec::new();
    let mut sends = Vec::new();
    for (s, ms) in &of {
        for m in ms {
            meta.push((s, *m));
            sends.push(Send {
                d: s.d,
                t0: s.t0,
                ext: m.ext,
                ts: m.ts,
                p: Some(m.p),
                stop: stop_frac(s.ref_p, m.ext),
            });
        }
    }
    let rows = meta
        .iter()
        .zip(mark_sends(&mut tape, &recs, &arrivals, &sends))
        .map(|((s, m), marked)| Row {
            day,
            coin: coin.to_string(),
            d: s.d,
            kind: m.kind,
            t0: s.t0,
            ts: m.ts,
            ref_p: s.ref_p,
            ext: m.ext,
            way: f64_from_i64(s.d * (m.ext - s.ref_p)) / f64_from_i64(s.ref_p),
            step: s.step_pct,
            dayvol,
            m: marked,
        })
        .collect();
    let sends: Vec<Send> = orders
        .iter()
        .map(|(o, b)| Send {
            d: o.d,
            t0: b.t0,
            ext: o.price,
            ts: o.t_send,
            p: None,
            stop: o.stop,
        })
        .collect();
    let lots = orders
        .iter()
        .zip(mark_sends(&mut tape, &recs, &arrivals, &sends))
        .map(|((o, _), m)| {
            let (dead100, dead1s) = if o.filled {
                let prints = data::tape(&mut tape, o.t_send - 1_000, o.t_gone + 1_001);
                live::dead_after(o, &prints, o.t_gone)
            } else {
                (false, false)
            };
            format!(
                "{}\t{coin}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                o.grid,
                o.d,
                o.t_send,
                u8::from(o.fine),
                u8::from(o.filled),
                if o.filled { o.usd * o.net / 5.0 } else { 0.0 },
                u8::from(dead100),
                u8::from(dead1s),
                m.reach,
                m.pulled
            )
        })
        .collect();
    Ok((rows, lots))
}

/// Blind: the marks of every moment and of live's orders of 1 .. 10 November. Nothing after a send is read but, for live's lots,
/// their stored money and stop (seen since H-587).
pub fn run_marks(sticks: &[Stick], input: &Inputs, out: &Path, threads: usize) -> Result<()> {
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let own = speed::blows(input.runs)?;
    let mut orders: BTreeMap<(i64, String), Vec<(Order, speed::Blow)>> = BTreeMap::new();
    let mut unmatched = 0;
    for o in live::orders(input.orders, day_in)? {
        let key = (o.grid.clone(), o.coin.clone(), o.d, o.t_send);
        match own.get(&key) {
            Some(b) => orders
                .entry((data::day_of(o.t_send), o.coin.clone()))
                .or_default()
                .push((o, *b)),
            None => unmatched += 1,
        }
    }
    let jobs: Vec<((i64, String), Vec<Stick>)> = data::by_coin_day(sticks).into_iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new((Vec::new(), Vec::new(), Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(((day, coin), mine)) = jobs.get(i) else {
                    break;
                };
                let none = Vec::new();
                let orders = orders.get(&(*day, coin.clone())).unwrap_or(&none);
                let got = coin_day(input, coin, *day, mine, orders);
                if let Ok(mut done) = done.lock() {
                    match got {
                        Ok((rows, lots)) => {
                            done.0.extend(rows);
                            done.1.extend(lots);
                        }
                        Err(e) => done.2.push(format!("{coin} {day}: {e:#}")),
                    }
                }
            });
        }
    });
    let (mut rows, mut lots, failed) = done.into_inner().ok().context("a thread died")?;
    rows.sort_by(|a, b| (a.ts, &a.coin, a.kind).cmp(&(b.ts, &b.coin, b.kind)));
    lots.sort();
    let mut t = COLS.join("\t") + "\n";
    for r in &rows {
        writeln!(t, "{}", row_line(r))?;
    }
    std::fs::write(out.join("fresh.tsv"), t)?;
    let head = "grid\tcoin\td\tt_send\tfine\tfilled\tr\tdead100\tdead1s\treach\tpulled\n";
    std::fs::write(
        out.join("fresh-lots.tsv"),
        format!("{head}{}\n", lots.join("\n")),
    )?;
    std::fs::write(
        out.join("fresh-failed.txt"),
        format!(
            "coin-days {}, failed {}; live's orders with no own blow {unmatched}\n{}\n",
            jobs.len(),
            failed.len(),
            failed.join("\n")
        ),
    )?;
    std::fs::write(out.join("fresh-blind.md"), blind(&rows)?)?;
    Ok(())
}

pub const MARKS: [&str; 2] = ["reach", "pulled"];
/// The named set of moments comes first: a third of the way (the only one with power for the bar), live's beside.
const KINDS: [(u8, &str); 2] = [(3, "third of the way"), (2, "live's moments")];

/// The parts of `reach`, read after it as an attack (not named marks): the takers' $ alone, the book's $
/// alone, and `reach` on the book from before the stick. A low third = the same prediction as `reach`'s.
const PARTS: [&str; 3] = [
    "takers alone (day $ over takers' $)",
    "book alone (span $ over day $)",
    "reach on the book before the stick",
];

fn value(r: &Row, mark: &str) -> f64 {
    let [takers_alone, book_alone, old_book] = PARTS;
    match mark {
        "reach" => r.m.reach,
        "pulled" => r.m.pulled,
        m if m == takers_alone => over(r.dayvol, r.m.taker),
        m if m == book_alone => over(r.m.money, r.dayvol),
        m if m == old_book => over(r.m.before, r.m.taker),
        _ => f64::NAN,
    }
}

fn fine(r: &Row) -> bool {
    r.step < 0.01
}

/// The borders of the thirds, by (kind, fine step, mark), from the marks of every row.
pub fn borders(rows: &[Row]) -> HashMap<(u8, bool, &'static str), (f64, f64)> {
    let mut out = HashMap::new();
    for (kind, _) in KINDS {
        for class in [true, false] {
            for mark in MARKS.into_iter().chain(PARTS) {
                let mut v: Vec<f64> = rows
                    .iter()
                    .filter(|r| r.kind == kind && fine(r) == class)
                    .map(|r| value(r, mark))
                    .filter(|x| !x.is_nan())
                    .collect();
                v.sort_by(f64::total_cmp);
                out.insert(
                    (kind, class, mark),
                    (
                        stats::quantile(&v, 1.0 / 3.0),
                        stats::quantile(&v, 2.0 / 3.0),
                    ),
                );
            }
        }
    }
    out
}

fn third(
    b: &HashMap<(u8, bool, &'static str), (f64, f64)>,
    r: &Row,
    mark: &'static str,
) -> Option<usize> {
    let v = value(r, mark);
    let &(lo, hi) = b.get(&(r.kind, fine(r), mark))?;
    (!v.is_nan()).then(|| usize::from(v > lo) + usize::from(v > hi))
}

fn halves(v: &[f64], x: [f64; 3]) -> String {
    let v = stats::finite_sorted(v.iter().copied());
    x.map(|q| format!("{:.1}", stats::quantile(&v, q)))
        .join(" / ")
}

fn blind(rows: &[Row]) -> Result<String> {
    let b = borders(rows);
    let mut t = String::from("# H-591 blind: the marks at the send, no outcome read\n\n## Moments and borders\n\n| moments | step | n | with reach | with pulled | a book from inside the stick | reach: third borders | pulled: third borders | reach without end (no takers' $) |\n|---|---|---|---|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        for (class, step) in [(true, "fine"), (false, "coarse")] {
            let of: Vec<&Row> = rows
                .iter()
                .filter(|r| r.kind == kind && fine(r) == class)
                .collect();
            let count = |f: &dyn Fn(&Row) -> bool| of.iter().filter(|r| f(r)).count();
            let show = |mark| {
                b.get(&(kind, class, mark))
                    .map_or_else(String::new, |(lo, hi)| format!("{lo:.3} / {hi:.3}"))
            };
            writeln!(
                t,
                "| {name} | {step} | {} | {} | {} | {} | {} | {} | {} |",
                of.len(),
                count(&|r| !r.m.reach.is_nan()),
                count(&|r| !r.m.pulled.is_nan()),
                count(&|r| r.m.inside),
                show("reach"),
                show("pulled"),
                count(&|r| r.m.reach.is_infinite())
            )?;
        }
    }
    t.push_str("\n## Age of the last whole book at the send, ms (half / 90 % / 99 %)\n\n| moments | arrived in Tokyo, before the print's arrival | by the exchange's clock |\n|---|---|---|\n");
    for (kind, name) in KINDS {
        let of: Vec<&Row> = rows.iter().filter(|r| r.kind == kind).collect();
        let v = |f: fn(&Row) -> f64| of.iter().map(|r| f(r)).collect::<Vec<_>>();
        writeln!(
            t,
            "| {name} | {} | {} |",
            halves(&v(|r| r.m.age_tokyo), [0.5, 0.9, 0.99]),
            halves(&v(|r| r.m.age_exchange), [0.5, 0.9, 0.99])
        )?;
    }
    t.push_str("\n## What the marks move with (rank correlation)\n\n| moments | mark | way | price step | day $ | the other mark |\n|---|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        let of: Vec<&Row> = rows.iter().filter(|r| r.kind == kind).collect();
        let col = |f: &dyn Fn(&Row) -> f64| of.iter().map(|r| f(r)).collect::<Vec<f64>>();
        for (mark, other) in [("reach", "pulled"), ("pulled", "reach")] {
            let m = col(&|r| value(r, mark));
            let rho = |x: Vec<f64>| stats::spearman(&m, &x);
            writeln!(
                t,
                "| {name} | {mark} | {:.2} | {:.2} | {:.2} | {:.2} |",
                rho(col(&|r| r.way)),
                rho(col(&|r| r.step)),
                rho(col(&|r| r.dayvol)),
                rho(col(&|r| value(r, other)))
            )?;
        }
    }
    t.push_str("\n## Power (model)\n\nThe smallest low / rest that 80 % of draws would show at 5 %, the rest's share 0.45 on A (would fill taken as half the moments) and 0.16 on B; clustering x 1 / x 1.5.\n\n| moments | A: n low / rest | A: detectable | B: n low / rest | B: detectable |\n|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        let n = f64_from_usize(rows.iter().filter(|r| r.kind == kind).count());
        let power = |low: f64, rest: f64, p: f64| {
            format!(
                "{:.2} / {:.2}",
                speed::detectable(low, rest, p, 1.0),
                speed::detectable(low, rest, p, 1.5)
            )
        };
        writeln!(
            t,
            "| {name} | {:.0} / {:.0} | {} | {:.0} / {:.0} | {} |",
            n / 6.0,
            n / 3.0,
            power(n / 6.0, n / 3.0, 0.45),
            n / 3.0,
            2.0 * n / 3.0,
            power(n / 3.0, 2.0 * n / 3.0, 0.16)
        )?;
    }
    Ok(t)
}

/// What followed a moment.
#[derive(Clone, Copy, Debug)]
struct After {
    /// the limit fills and is not refused
    a_in: bool,
    a: bool,
    b: bool,
}

fn after(prints: &[Print], r: &Row) -> After {
    let o = flight::outcome(prints, r.d, r.ref_p, r.ext, r.ts);
    After {
        a_in: o.filled && !flight::refused(prints, r.d, r.ext, r.ts),
        a: o.fly,
        b: flight::beyond(prints, r.d, r.ref_p, r.ext, r.ts, 1_000),
    }
}

/// The strata of one row. `top` = the coin and the hour with the most moments.
fn strata(r: &Row, vol: (f64, f64), way: (f64, f64), top: &(String, i64)) -> Vec<String> {
    let mut v = vec![
        "all".to_string(),
        if fine(r) { "fine step" } else { "coarse step" }.to_string(),
        if r.d < 0 { "long" } else { "short" }.to_string(),
        if r.way >= 0.05 {
            "way 5 % +"
        } else {
            "way under 5 %"
        }
        .to_string(),
        if r.day < FIRST + 5 {
            "days 1-5"
        } else {
            "days 6-10"
        }
        .to_string(),
        format!(
            "day $ third {}",
            1 + usize::from(r.dayvol > vol.0) + usize::from(r.dayvol > vol.1)
        ),
        format!(
            "way third {}",
            1 + usize::from(r.way > way.0) + usize::from(r.way > way.1)
        ),
        if r.m.inside {
            "book from inside the stick"
        } else {
            "book from before the stick"
        }
        .to_string(),
        if r.m.age_tokyo <= 50.0 {
            "book 50 ms old or less"
        } else {
            "book older than 50 ms"
        }
        .to_string(),
        if r.m.taker > 0.0 {
            "takers traded in the 100 ms"
        } else {
            "no takers in the 100 ms"
        }
        .to_string(),
    ];
    if r.coin != top.0 {
        v.push("without the top coin".to_string());
    }
    if r.ts.div_euclid(3_600_000) != top.1 {
        v.push("without the top hour".to_string());
    }
    v
}

fn most<K: Ord + Clone>(keys: impl Iterator<Item = K>) -> Option<K> {
    let mut n: BTreeMap<K, usize> = BTreeMap::new();
    for k in keys {
        *n.entry(k).or_default() += 1;
    }
    n.into_iter().max_by_key(|x| x.1).map(|x| x.0)
}

/// The last columns of one line of a table of thirds.
fn cells(th: &stats::Thirds) -> String {
    let at = |i: usize| {
        format!(
            "{:.0}, {:.1}",
            th.n.get(i).copied().unwrap_or(0.0),
            100.0 * th.share.get(i).copied().unwrap_or(f64::NAN)
        )
    };
    format!(
        "{} | {} | {} | {:.2} [{:.2} .. {:.2}] | {:.3} |",
        at(0),
        at(1),
        at(2),
        th.ratio,
        th.ratio_band.0,
        th.ratio_band.1,
        th.p
    )
}

/// What the tables of the reading are counted from.
struct Read<'a> {
    rows: &'a [Row],
    outs: &'a [After],
    b: &'a HashMap<(u8, bool, &'static str), (f64, f64)>,
    vol: (f64, f64),
    way: (f64, f64),
    top: &'a (String, i64),
}

impl Read<'_> {
    /// stratum -> coin-day -> its thirds of `mark`
    fn clusters(
        &self,
        kind: u8,
        outcome: &str,
        mark: &'static str,
    ) -> BTreeMap<String, BTreeMap<String, Cell>> {
        let mut out: BTreeMap<String, BTreeMap<String, Cell>> = BTreeMap::new();
        for (r, o) in self.rows.iter().zip(self.outs) {
            if r.kind != kind || (outcome == "A" && !o.a_in) {
                continue;
            }
            let Some(i) = third(self.b, r, mark) else {
                continue;
            };
            let went = if outcome == "A" { o.a } else { o.b };
            for s in strata(r, self.vol, self.way, self.top) {
                let c = out
                    .entry(s)
                    .or_default()
                    .entry(format!("{}|{}", r.coin, r.day))
                    .or_default();
                if let Some(c) = c.get_mut(i) {
                    c.0 += 1.0;
                    c.1 += f64::from(u8::from(went));
                }
            }
        }
        out
    }
}

/// The reading: outcomes A and B by thirds of the two marks.
pub fn run_read(rows_tsv: &Path, lots_tsv: &Path, ticks: Option<&Path>, out: &Path) -> Result<()> {
    extend_last_day_to_month((LAST + 1) * data::DAY_MS);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let rows = read_rows(rows_tsv)?;
    let mut tapes: HashMap<String, CoinTape> = HashMap::new();
    let outs: Vec<After> = rows
        .iter()
        .map(|r| {
            let tape = tapes
                .entry(r.coin.clone())
                .or_insert_with(|| CoinTape::new(&ticks, &r.coin));
            after(
                &data::tape(tape, r.ts - data::WING, r.ts + data::WING + 1),
                r,
            )
        })
        .collect();
    let b = borders(&rows);
    let vols = stats::finite_sorted(rows.iter().map(|r| r.dayvol));
    let vol = (
        stats::quantile(&vols, 1.0 / 3.0),
        stats::quantile(&vols, 2.0 / 3.0),
    );
    let ways = stats::finite_sorted(rows.iter().map(|r| r.way));
    let way = (
        stats::quantile(&ways, 1.0 / 3.0),
        stats::quantile(&ways, 2.0 / 3.0),
    );
    let top = (
        most(rows.iter().map(|r| r.coin.clone())).context("no rows")?,
        most(rows.iter().map(|r| r.ts.div_euclid(3_600_000))).context("no rows")?,
    );
    let mut t = format!("# H-591 reading\n\nTop coin {}, top hour {}.\n\n| moments | outcome | mark | stratum | low: n, of 100 | middle | high | low / rest [95 %] | p |\n|---|---|---|---|---|---|---|---|---|\n", top.0, top.1);
    let read = Read {
        rows: &rows,
        outs: &outs,
        b: &b,
        vol,
        way,
        top: &top,
    };
    let mut named = Vec::new();
    for (kind, name) in KINDS {
        for outcome in ["A", "B"] {
            for mark in MARKS {
                for (stratum, clusters) in &read.clusters(kind, outcome, mark) {
                    let th = stats::thirds(clusters, Some(0));
                    if kind == 3 && outcome == "A" && stratum == "all" {
                        named.push((mark, th.ratio, th.ratio_band, th.p));
                    }
                    writeln!(
                        t,
                        "| {name} | {outcome} | {mark} | {stratum} | {}",
                        cells(&th)
                    )?;
                }
            }
        }
    }
    // Holm over the two named marks
    named.sort_by(|a, b| a.3.total_cmp(&b.3));
    t.push_str("\n## The bar (third of the way, A, all): low / rest >= 1.3, the band above 1.0, Holm over the two marks\n\n| mark | low / rest [95 %] | p | Holm's level | met |\n|---|---|---|---|---|\n");
    let mut open = true;
    for (i, (mark, ratio, band, p)) in named.iter().enumerate() {
        let level = if i == 0 { 0.025 } else { 0.05 };
        open = open && *p <= level;
        let met = open && *ratio >= 1.3 && band.0 > 1.0;
        writeln!(
            t,
            "| {mark} | {ratio:.2} [{:.2} .. {:.2}] | {p:.3} | {level} | {} |",
            band.0,
            band.1,
            if met { "yes" } else { "no" }
        )?;
    }
    t.push_str("\n## Attack: what in `reach` does the work (after the reading; not named marks, no bar)\n\n| moments | outcome | part | low: n, of 100 | middle | high | low / rest [95 %] | p |\n|---|---|---|---|---|---|---|---|\n");
    for (kind, name) in KINDS {
        for outcome in ["A", "B"] {
            for mark in PARTS {
                if let Some(clusters) = read.clusters(kind, outcome, mark).get("all") {
                    let th = stats::thirds(clusters, Some(0));
                    writeln!(t, "| {name} | {outcome} | {mark} | {}", cells(&th))?;
                }
            }
        }
    }
    t.push_str("\n## Attack: `book alone` on A at the third-of-way moments, by stratum\n\n| stratum | low: n, of 100 | middle | high | low / rest [95 %] | p |\n|---|---|---|---|---|---|\n");
    let [_, book_alone, _] = PARTS;
    for (stratum, clusters) in &read.clusters(3, "A", book_alone) {
        let th = stats::thirds(clusters, Some(0));
        writeln!(t, "| {stratum} | {}", cells(&th))?;
    }
    t.push_str(&on_lots(lots_tsv, &rows)?);
    std::fs::write(out.join("fresh-read.md"), t)?;
    let mut dump =
        "day\tcoin\td\tkind\tts\tway\tstep\treach\tpulled\tfills\tfly\tbeyond1s\n".to_string();
    for (r, o) in rows.iter().zip(&outs) {
        writeln!(
            dump,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.day,
            r.coin,
            r.d,
            r.kind,
            r.ts,
            r.way,
            r.step,
            r.m.reach,
            r.m.pulled,
            u8::from(o.a_in),
            u8::from(o.a),
            u8::from(o.b)
        )?;
    }
    std::fs::write(out.join("fresh-rows.tsv"), dump)?;
    Ok(())
}

/// Live's own lots of these days by the borders of live's moments: a description.
fn on_lots(lots_tsv: &Path, rows: &[Row]) -> Result<String> {
    let b = borders(rows);
    let (head, lines) = tsv::open(lots_tsv)?;
    let at = tsv::places(&head, ["fine", "filled", "r", "dead1s", "reach", "pulled"])?;
    // (mark, third) -> filled, stopped, R, in lots of the four grids
    let mut sum: BTreeMap<(&str, usize), (f64, f64, f64)> = BTreeMap::new();
    for line in lines {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let [class, filled, r, dead, reach, pulled] = tsv::fields(&line, &at)?;
        if filled != "1" {
            continue;
        }
        for (mark, v) in [("reach", reach), ("pulled", pulled)] {
            let v: f64 = v.parse()?;
            let Some(&(lo, hi)) = b.get(&(2, class == "1", mark)) else {
                continue;
            };
            if v.is_nan() {
                continue;
            }
            let s = sum
                .entry((mark, usize::from(v > lo) + usize::from(v > hi)))
                .or_default();
            s.0 += 0.25;
            s.1 += 0.25 * f64::from(u8::from(dead == "1"));
            s.2 += 0.25 * r.parse::<f64>()?;
        }
    }
    let mut t = String::from("\n## Live's own filled lots of these days by the mark (borders of live's moments; a grid; a description)\n\n| mark | third | lots | stopped <= 1 s | of 100 | R |\n|---|---|---|---|---|---|\n");
    for ((mark, i), (n, dead, r)) in &sum {
        let name = ["low", "middle", "high"].get(*i).copied().unwrap_or("?");
        writeln!(
            t,
            "| {mark} | {name} | {n:.1} | {dead:.1} | {:.0} | {r:+.1} |",
            100.0 * dead / n
        )?;
    }
    Ok(t)
}
