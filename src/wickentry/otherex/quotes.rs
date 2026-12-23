//! `other quotes` (H-509, first step; the rules: `kb/task/TK-1125/bybit-quotes-draft.md`): do Bybit's quotes wait when Binance has its blow.
//! Amendment 1: Bybit stood 33 ms from Binance until 12 November 08:20 UTC and 1 ms after, so the main set L5 is the blows after that moment
//! whose Bybit half comes 5 ms and more after Binance's, read at 5 ms; C5 = 100 of the others after it, a check of the reader. The first page's
//! late blows (44 ms) stay as rows without a word, split at that moment. Beside: who takes the old price on Bybit between the two halves (prints).
//! Counts only: no $ made and no R. Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте».
//! The vendor's book file has the columns of the Binance one, so the Binance hour decoder reads it; its time is Bybit's `transaction_time`
//! (`event_time` on a snapshot). The book is the top levels of each side, kept by snapshot and delta (quantity 0 removes a level).

use super::marks::Series;
use super::names::{to_bybit, unit, Names};
use super::table::{get, text, write, Table};
use crate::wickentry::book::fetch::{get_url, push_name, Client, Fetched};
use crate::wickentry::book::hour::{self, Table as Rows};
use crate::wickentry::book::HOUR_MS;
use crate::wickentry::bybit::reader::vendor_rows;
use crate::wickentry::bybit::vendor;
use crate::wickentry::retune::natr::Rng;
use crate::wickentry::tape::{CoinTape, ROOT};
use crate::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Semaphore;

const BASE: &str = "https://api.cryptohftdata.com/v1/download?file=bybit";
const STREAMS: usize = 16;
const LAST_DAY: i64 = 20_805;
/// Bybit's matching moved next to Binance's: 12 November 2026 08:20 UTC.
pub const MOVED: i64 = 20_769 * 86_400_000 + (8 * 60 + 20) * 60_000;
/// L5 = the half this long after Binance's, after `MOVED`; the first page's late blows are `OLD_LATE_MS` after.
pub const LATE_MS: i64 = 5;
const OLD_LATE_MS: i64 = 44;
const CONTROL: usize = 100;
/// 20 a month over the 36 days after `MOVED`.
const WORD_BLOWS: usize = 24;
const TAKE_USD: f64 = 500.0;
const LEFT_PCT: f64 = 1.0;
const AHEAD_PCT: f64 = 0.1;
/// A book renewed this slowly (median) cannot tell `LATE_MS`: no word.
const GAP_MS: i64 = 20;
/// The updates of the gate: this far either side of Binance's half.
const GATE_MS: i64 = 500;
const N: usize = 15;
/// (name, counted from our send and not from Binance's half, ms after). The first 7 are read for L5 and C5, the last 7 for the first page's set.
const MOMENTS: [(&str, bool, i64); N] = [
    ("A5", false, 5),
    ("A3", false, 3),
    ("A10", false, 10),
    ("A20", false, 20),
    ("B5", true, 5),
    ("B3", true, 3),
    ("B10", true, 10),
    ("A44", false, 44),
    ("A70", false, 70),
    ("A36", false, 36),
    ("A40", false, 40),
    ("A50", false, 50),
    ("B44", true, 44),
    ("B70", true, 70),
    // the reader's check: the read at `ref`, before the blow, where nothing should be left to take (`after` is not used)
    ("REF", false, 0),
];
const REF: usize = 14;
const A5: usize = 0;
const B5: usize = 4;
const NEW: std::ops::Range<usize> = 0..7;
const OLD: std::ops::Range<usize> = 7..REF;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `events.tsv` of `other events`
    #[arg(long)]
    pub events: PathBuf,
    /// `marks.tsv` of `other mark`
    #[arg(long)]
    pub marks: PathBuf,
    /// `bybit \t binance` names
    #[arg(long)]
    pub names: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub tick_root: PathBuf,
}

/// One blow of the sets.
#[derive(Clone, Debug)]
struct Blow {
    l5: bool,
    c5: bool,
    l44: bool,
    event: usize,
    coin: String,
    sym: String,
    /// +1 rise, -1 fall
    dir: f64,
    t_ref: i64,
    t_send: i64,
    half: i64,
    half_by: i64,
    extreme: f64,
    /// Binance's units of one Bybit price unit, the standing difference in it; `None` = no standing difference
    factor: Option<f64>,
}

impl Blow {
    fn moments(&self) -> [i64; N] {
        let mut out =
            MOMENTS.map(|(_, send, after)| if send { self.t_send } else { self.half } + after);
        if let Some(x) = out.get_mut(REF) {
            *x = self.t_ref;
        }
        out
    }
}

/// The side a taker of the blow's side reads: levels best first as (price, quantity) in Bybit's units.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub levels: Vec<(f64, f64)>,
    /// the moment less the time of the last update applied
    pub age: i64,
    /// an update id was skipped and no snapshot came since
    pub broken: bool,
}

/// What the file says at one moment.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    /// the vendor has no such hour
    NoFile,
    /// no snapshot at or before the moment in the hour's file
    NoBook,
    Look(Look),
}

#[derive(Default)]
struct Book {
    bids: BTreeMap<u64, f64>,
    asks: BTreeMap<u64, f64>,
    /// time of the last update applied
    at: Option<i64>,
    u: i64,
    broken: bool,
}

/// A price or quantity in 1e-8 units.
fn e8(m: u64, dp: u8) -> Result<u64> {
    ensure!(dp <= 8, "more than 8 decimals");
    m.checked_mul(10_u64.pow(u32::from(8 - dp)))
        .context("number too long")
}

fn units(x: u64) -> f64 {
    x as f64 / 1e8
}

/// The book at each `(moment, the ask side?)` of one hour's rows: the state after the last update at or before the moment.
pub fn replay(rows: Option<&Rows>, asks: &[(i64, bool)]) -> Result<Vec<Read>> {
    let Some(rows) = rows else {
        return Ok(vec![Read::NoFile; asks.len()]);
    };
    let mut order: Vec<usize> = (0..asks.len()).collect();
    order.sort_by_key(|&i| asks.get(i).map_or(0, |a| a.0));
    let mut out = vec![Read::NoBook; asks.len()];
    let mut book = Book::default();
    let (mut next, mut level) = (0, 0);
    for i in order {
        let Some(&(at, ask)) = asks.get(i) else {
            continue;
        };
        while let Some(m) = rows.messages.get(next).filter(|m| m.tx <= at) {
            let levels = rows
                .levels
                .get(level..m.end)
                .context("levels of a message")?;
            level = m.end;
            next += 1;
            if m.snap {
                book.bids.clear();
                book.asks.clear();
                book.broken = false;
            } else if book.at.is_none() {
                continue;
            } else if m.u != book.u + 1 {
                book.broken = true;
            }
            book.at = Some(m.tx);
            book.u = m.u;
            for l in levels {
                let side = if l.bid {
                    &mut book.bids
                } else {
                    &mut book.asks
                };
                let price = e8(l.price, l.price_dp)?;
                let qty = units(e8(l.qty, l.qty_dp)?);
                if qty > 0.0 {
                    side.insert(price, qty);
                } else {
                    side.remove(&price);
                }
            }
        }
        let Some(last) = book.at else {
            continue;
        };
        let level_of = |(&p, &q): (&u64, &f64)| (units(p), q);
        let levels = if ask {
            book.asks.iter().map(level_of).collect()
        } else {
            book.bids.iter().rev().map(level_of).collect()
        };
        if let Some(slot) = out.get_mut(i) {
            *slot = Read::Look(Look {
                levels,
                age: at - last,
                broken: book.broken,
            });
        }
    }
    Ok(out)
}

/// The gaps between two updates that both fall in `[from, to]`, ms.
#[must_use]
pub fn gaps(rows: &Rows, from: i64, to: i64) -> Vec<i64> {
    let inside: Vec<i64> = rows
        .messages
        .iter()
        .map(|m| m.tx)
        .filter(|&t| t >= from && t <= to)
        .collect();
    inside
        .iter()
        .zip(inside.iter().skip(1))
        .map(|(a, b)| b - a)
        .collect()
}

/// The columns of one read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    /// from the average price of 500 $ taken to Binance's last print, %, along the blow; `None` = the book holds less than 500 $
    pub left: Option<f64>,
    /// $ standing up to 1 % short of Binance's last print
    pub usd: f64,
    /// every level held stands short of the 1 % line and they sum to under 500 $: the book is too short to say
    pub cut: bool,
    /// how far the best quote is short of the blow's extreme, %; negative = beyond it
    pub ahead: Option<f64>,
}

/// `levels` best first in Bybit's units, `factor` turns a Bybit price into Binance's, `dir` +1 for a rise (the asks), -1 for a fall (the bids).
#[must_use]
pub fn measure(levels: &[(f64, f64)], factor: f64, dir: f64, bn: f64, extreme: f64) -> Measure {
    // how far a price is short of another on the blow's side, %
    let short = |of: f64, price: f64| dir * (of / (price * factor) - 1.0) * 100.0;
    let (mut taken, mut coins) = (0.0, 0.0);
    for &(p, q) in levels {
        let usd = (p * q).min(TAKE_USD - taken);
        taken += usd;
        coins += usd / p;
        if taken >= TAKE_USD {
            break;
        }
    }
    let near = levels
        .iter()
        .take_while(|&&(p, _)| short(bn, p) >= LEFT_PCT - 1e-9);
    let (count, usd) = near.fold((0, 0.0), |(n, s), &(p, q)| (n + 1, s + p * q));
    Measure {
        left: (taken >= TAKE_USD).then(|| short(bn, taken / coins)),
        usd,
        cut: count == levels.len() && usd < TAKE_USD,
        ahead: levels.first().map(|&(p, _)| short(extreme, p)),
    }
}

/// `.../bybit/<day>/<HH>/<SYM>_orderbook.parquet` of hour number `hour`.
pub fn url(sym: &str, hour: i64) -> Result<String> {
    let at =
        chrono::DateTime::from_timestamp_millis(hour * HOUR_MS).context("hour out of range")?;
    let mut s = format!("{BASE}/{}/", at.format("%Y-%m-%d/%H"));
    push_name(&mut s, sym)?;
    s.push_str("_orderbook.parquet");
    Ok(s)
}

/// What one hour's book file is asked for: (blow, moment) and, for the gate, the blows whose half is in it.
#[derive(Default, Clone)]
struct Job {
    asks: Vec<(usize, usize, i64, bool)>,
    gate: Vec<i64>,
}

struct Got {
    reads: Vec<(usize, usize, Read)>,
    gaps: Vec<i64>,
    missing: bool,
    bytes: usize,
}

fn answer(body: Option<Vec<u8>>, job: &Job) -> Result<Got> {
    let bytes = body.as_ref().map_or(0, Vec::len);
    let rows = body.map(|b| hour::rows(&b)).transpose()?;
    let asks: Vec<(i64, bool)> = job.asks.iter().map(|a| (a.2, a.3)).collect();
    let reads = replay(rows.as_ref(), &asks)?;
    Ok(Got {
        reads: job
            .asks
            .iter()
            .zip(reads)
            .map(|(a, r)| (a.0, a.1, r))
            .collect(),
        gaps: rows.as_ref().map_or_else(Vec::new, |rows| {
            job.gate
                .iter()
                .flat_map(|&t| gaps(rows, t - GATE_MS, t + GATE_MS))
                .collect()
        }),
        missing: rows.is_none(),
        bytes,
    })
}

/// A print of Bybit between the two halves: (time, the taker sold, price in Bybit's units, $).
type Print = (i64, bool, f64, f64);

/// What one hour's trade file is asked for: (blow, from, to).
type Spans = Vec<(usize, i64, i64)>;

struct Taken {
    prints: Vec<(usize, Vec<Print>)>,
    missing: Vec<usize>,
    bytes: usize,
}

fn prints_of(body: Option<Vec<u8>>, spans: &Spans) -> Result<Taken> {
    let bytes = body.as_ref().map_or(0, Vec::len);
    let Some(body) = body else {
        return Ok(Taken {
            prints: Vec::new(),
            missing: spans.iter().map(|x| x.0).collect(),
            bytes,
        });
    };
    let rows = vendor_rows(hour::trades(&body)?).0;
    let prints = spans
        .iter()
        .map(|&(blow, from, to)| {
            let a = rows.partition_point(|r| r.t < from);
            let inside = rows.iter().skip(a).take_while(|r| r.t < to);
            (
                blow,
                inside
                    .map(|r| {
                        let price = f64_from_i64(r.px) / 1e8;
                        let size = r.qty as f64 / 10_f64.powi(i32::from(r.dec));
                        (r.t, r.sell, price, price * size)
                    })
                    .collect(),
            )
        })
        .collect();
    Ok(Taken {
        prints,
        missing: Vec::new(),
        bytes,
    })
}

/// Every file of `jobs`, `STREAMS` at once, each decoded and answered in memory and dropped. The first 403 or 429 stops all.
pub(super) fn fetch<J, T>(
    jobs: Vec<(String, J)>,
    work: fn(Option<Vec<u8>>, &J) -> Result<T>,
) -> Result<Vec<T>>
where
    J: Send + 'static,
    T: Send + 'static,
{
    let client = Client::from_env()?;
    let handle = client.handle();
    let sem = Arc::new(Semaphore::new(STREAMS));
    let refused = Arc::new(AtomicBool::new(false));
    let mut tasks = Vec::new();
    for (url, job) in jobs {
        let (http, sem, refused) = (client.http(), sem.clone(), refused.clone());
        tasks.push(handle.spawn(async move {
            // held to the end of the decoding: at most `STREAMS` files are in memory
            let _permit = sem
                .acquire_owned()
                .await
                .map_err(|_| anyhow!("no permit"))?;
            let mut tries = 0;
            let body = loop {
                if refused.load(Ordering::Relaxed) {
                    bail!("stopped: the vendor refused (403 / 429)");
                }
                match get_url(&http, &url).await {
                    Ok(Fetched::File(f)) => break Some(f),
                    Ok(Fetched::Missing) => break None,
                    Err(e) => {
                        let why = format!("{e:#}");
                        if why == "HTTP 403" || why == "HTTP 429" {
                            refused.store(true, Ordering::Relaxed);
                            bail!("{url}: {why} - refused, the pass stops");
                        }
                        ensure!(tries < 2, "{url}: {why} after {} tries", tries + 1);
                        tries += 1;
                        tokio::time::sleep(std::time::Duration::from_secs(tries * 3)).await;
                    }
                }
            };
            tokio::task::spawn_blocking(move || work(body, &job).with_context(|| url.clone()))
                .await
                .map_err(|_| anyhow!("a decoding task died"))?
        }));
    }
    tasks
        .into_iter()
        .map(|t| {
            handle
                .block_on(t)
                .map_err(|_| anyhow!("a download task died"))?
        })
        .collect()
}

/// The sets, from the events with both halves known: L5 and C5 (100 of the others after `MOVED`, seed 1), and the first page's late blows.
fn set(a: &Args) -> Result<(Vec<Blow>, String)> {
    let t = Table::read(&a.events)?;
    let [ev, extreme] = t.places(["event", "extreme"])?;
    let mut extremes: HashMap<usize, f64> = HashMap::new();
    for r in &t.rows {
        extremes.insert(get(r, ev)?, get(r, extreme)?);
    }
    let names = Names::read(&a.names)?;
    let t = Table::read(&a.marks)?;
    let [ev, coin, sd, listed, no_file, send, hb, t_ref, hy, ratio] = t.places([
        "event",
        "coin",
        "sd",
        "listed",
        "no_file",
        "t_send_ms",
        "half_bn_ms",
        "t_ref_ms",
        "half_by_ms",
        "ratio_40",
    ])?;
    let mut all = Vec::new();
    for r in &t.rows {
        if text(r, listed)? != "1"
            || text(r, no_file)? != "0"
            || text(r, hb)? == "-"
            || text(r, hy)? == "-"
        {
            continue;
        }
        let coin = text(r, coin)?.to_string();
        let sym = to_bybit(&names, &coin).with_context(|| format!("no Bybit name of {coin}"))?;
        let event: usize = get(r, ev)?;
        let (half, half_by): (i64, i64) = (get(r, hb)?, get(r, hy)?);
        let factor = if text(r, ratio)? == "-" {
            None
        } else {
            Some(unit(&coin) / unit(&sym) * (1.0 + get::<f64>(r, ratio)? / 100.0))
        };
        // `sd` of the events: +1 = our order buys a fall
        let dir = -f64::from(get::<i8>(r, sd)?);
        all.push(Blow {
            l5: half >= MOVED && half_by - half >= LATE_MS,
            c5: false,
            l44: half_by - half >= OLD_LATE_MS,
            event,
            coin,
            sym,
            dir,
            t_ref: get(r, t_ref)?,
            t_send: get(r, send)?,
            half,
            half_by,
            extreme: *extremes.get(&event).context("an event without its row")?,
            factor,
        });
    }
    all.sort_by_key(|b| b.event);
    let mut others: Vec<usize> = (0..all.len())
        .filter(|&i| all.get(i).is_some_and(|b| b.half >= MOVED && !b.l5))
        .collect();
    let after = all.iter().filter(|b| b.half >= MOVED).count();
    let of_others = others.len();
    Rng(1).shuffle(&mut others);
    for &i in others.iter().take(CONTROL) {
        if let Some(b) = all.get_mut(i) {
            b.c5 = true;
        }
    }
    let n = |f: &dyn Fn(&Blow) -> bool| all.iter().filter(|b| f(b)).count();
    let counts = format!(
        "blows with both halves {}, after the move {after}: L5 {}, others {of_others}, drawn C5 {}; first page (44 ms) {}, of them before the move {}",
        all.len(),
        n(&|b| b.l5),
        n(&|b| b.c5),
        n(&|b| b.l44),
        n(&|b| b.l44 && b.half < MOVED)
    );
    all.retain(|b| b.l5 || b.c5 || b.l44);
    Ok((all, counts))
}

/// Binance's prints of each blow, from a minute before its half to the last moment or Bybit's half.
fn binance(a: &Args, blows: &[Blow]) -> Vec<Series> {
    let mut by_coin: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, b) in blows.iter().enumerate() {
        by_coin.entry(&b.coin).or_default().push(i);
    }
    let mut out: Vec<Series> = blows.iter().map(|_| Series::default()).collect();
    for (coin, of) in by_coin {
        let mut tape = CoinTape::with_last_day(&a.tick_root, coin, LAST_DAY);
        for i in of {
            let Some(b) = blows.get(i) else { continue };
            let to = b.moments().into_iter().fold(b.half_by, i64::max) + 1;
            let s = tape.slice(b.t_ref - 60_000, to, b.half - 1_000);
            if let Some(slot) = out.get_mut(i) {
                *slot = Series::new(
                    s.t.iter()
                        .zip(&s.pe8)
                        .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8)),
                );
            }
        }
    }
    out
}

/// One blow at one moment.
#[derive(Clone, Copy, Debug, Default)]
struct Row {
    status: &'static str,
    age: i64,
    broken: bool,
    m: Measure,
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get((q * v.len().saturating_sub(1) as f64).round() as usize)
        .copied()
        .unwrap_or(f64::NAN)
}

/// The summary line of the blows `of` at moment `k`.
fn line(name: &str, group: &str, k: usize, of: &[&[Row; N]]) -> String {
    let rows: Vec<&Row> = of.iter().filter_map(|r| r.get(k)).collect();
    let read: Vec<&&Row> = rows.iter().filter(|r| r.status == "ok").collect();
    let n = |f: &dyn Fn(&Row) -> bool| read.iter().filter(|r| f(r)).count();
    let col =
        |f: &dyn Fn(&Row) -> Option<f64>| read.iter().filter_map(|r| f(r)).collect::<Vec<_>>();
    let left = col(&|r| r.m.left);
    let usd = col(&|r| Some(r.m.usd));
    let age = col(&|r| Some(r.age as f64));
    format!(
        "{name}\t{}\t{group}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.0}\t{:.0}\t{:.0}\t{:.0}",
        MOMENTS.get(k).map_or("?", |m| m.0),
        rows.len(),
        read.len(),
        n(&|r| r.broken),
        n(&|r| r.m.left.is_some_and(|x| x >= LEFT_PCT - 1e-9)),
        n(&|r| r.m.usd >= TAKE_USD),
        n(&|r| r.m.cut),
        n(&|r| r.m.ahead.is_some_and(|x| x >= AHEAD_PCT - 1e-9)),
        quantile(left.clone(), 0.5),
        quantile(left, 0.9),
        quantile(usd.clone(), 0.5),
        quantile(usd, 0.9),
        quantile(age.clone(), 0.5),
        quantile(age, 0.9)
    )
}

const SUMMARY_HEAD: &str = "set\tmoment\tgroup\tblows\tread\tbroken_book\tleft_ge_1\ttake_usd_ge_500\tbook_too_short\tahead_ge_0.1\tleft_median\tleft_p90\tusd_median\tusd_p90\tage_median_ms\tage_p90_ms";

fn month(t: i64) -> u32 {
    super::data::month(t)
}

/// A set of blows by name, with the moments it is read at.
type Sets = [(&'static str, fn(&Blow) -> bool, std::ops::Range<usize>); 4];
const SETS: Sets = [
    ("L5", |b| b.l5, NEW),
    ("C5", |b| b.c5, NEW),
    ("L44_before_the_move", |b| b.l44 && b.half < MOVED, OLD),
    ("L44_after_the_move", |b| b.l44 && b.half >= MOVED, OLD),
];

fn summary(blows: &[Blow], rows: &[[Row; N]]) -> Vec<String> {
    let mut out = Vec::new();
    for (name, member, moments) in SETS {
        let of = |keep: &dyn Fn(&Blow) -> bool| -> Vec<&[Row; N]> {
            blows
                .iter()
                .zip(rows)
                .filter(|(b, _)| member(b) && keep(b))
                .map(|x| x.1)
                .collect()
        };
        let mut per_coin: BTreeMap<&str, usize> = BTreeMap::new();
        for b in blows.iter().filter(|b| member(b)) {
            *per_coin.entry(&b.coin).or_default() += 1;
        }
        let mut top: Vec<(&str, usize)> = per_coin.into_iter().collect();
        top.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
        for k in moments.chain([REF]) {
            out.push(line(name, "all", k, &of(&|_| true)));
            for m in [10, 11, 12] {
                out.push(line(
                    name,
                    &format!("month={m}"),
                    k,
                    &of(&|b| month(b.half) == m),
                ));
            }
            for &(coin, _) in top.iter().take(8) {
                out.push(line(
                    name,
                    &format!("coin={coin}"),
                    k,
                    &of(&|b| b.coin == coin),
                ));
            }
        }
    }
    out
}

/// The count of the blows of L that answer `f` at moment `k`: with the coins, the largest of them and the count without it.
#[derive(Debug, PartialEq, Eq)]
struct Count {
    n: usize,
    coins: usize,
    top: String,
    top_n: usize,
}

impl Count {
    fn of<'a>(coins: impl Iterator<Item = &'a str>) -> Count {
        let mut per: BTreeMap<&str, usize> = BTreeMap::new();
        for c in coins {
            *per.entry(c).or_default() += 1;
        }
        let top = per.iter().max_by_key(|x| (*x.1, std::cmp::Reverse(*x.0)));
        Count {
            n: per.values().sum(),
            coins: per.len(),
            top: top.map_or_else(|| "-".into(), |x| (*x.0).to_string()),
            top_n: top.map_or(0, |x| *x.1),
        }
    }

    fn cells(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}",
            self.n,
            self.coins,
            self.top,
            self.top_n,
            self.n - self.top_n
        )
    }
}

/// The words of amendment 1, by the count of distinct blows of L5; every count also without its largest coin.
fn words(blows: &[Blow], rows: &[[Row; N]], gap: f64) -> Vec<String> {
    let read = |member: fn(&Blow) -> bool, k: usize| {
        blows
            .iter()
            .zip(rows)
            .filter(move |(b, _)| member(b))
            .filter_map(move |(b, of)| Some((b, of.get(k)?)))
            .filter(|(_, r)| r.status == "ok")
    };
    let count = |member: fn(&Blow) -> bool, k: usize, f: &dyn Fn(&Row) -> bool| {
        Count::of(
            read(member, k)
                .filter(|(_, r)| f(r))
                .map(|(b, _)| b.coin.as_str()),
        )
    };
    let left = |r: &Row| r.m.left.is_some_and(|x| x >= LEFT_PCT - 1e-9);
    let take = |r: &Row| r.m.usd >= TAKE_USD;
    let ahead = |r: &Row| r.m.ahead.is_some_and(|x| x >= AHEAD_PCT - 1e-9);
    let share = |member: fn(&Blow) -> bool| {
        let (n, of) = (count(member, A5, &left).n, read(member, A5).count());
        (n, of, n as f64 / of.max(1) as f64)
    };
    let ((l, ln, share_l), (c, cn, share_c)) = (share(|b| b.l5), share(|b| b.c5));
    let held = if gap >= GAP_MS as f64 {
        Some("no word: the book is renewed too slowly to tell 5 ms")
    } else if share_c >= share_l {
        Some("no word: C5 shows left >= 1 % at A5 as often as L5")
    } else {
        None
    };
    let word = |n: usize, yes: &str| {
        held.map_or_else(
            || if n >= WORD_BLOWS { yes } else { "dropped" }.to_string(),
            String::from,
        )
    };
    let mut out = vec![format!(
        "check_C5_left_ge_1_at_A5: L5 {l}/{ln} = {share_l:.3}, C5 {c}/{cn} = {share_c:.3}\t-\t-\t-\t-\t-\t-\t-"
    )];
    for (name, k, f, yes) in [
        (
            "taking_the_old_price_usd_500_at_A5",
            A5,
            &take as &dyn Fn(&Row) -> bool,
            "the quotes wait",
        ),
        (
            "standing_order_ahead_0.1_at_B5",
            B5,
            &ahead,
            "the quotes wait: next step",
        ),
    ] {
        let x = count(|b| b.l5, k, f);
        out.push(format!(
            "{name} (24 needed)\t{}\t{}\t{}",
            x.cells(),
            word(x.n, yes),
            word(x.n - x.top_n, yes)
        ));
    }
    // the reader's check: before the blow nothing is left to take
    for (set, member, _) in SETS {
        let x = count(member, REF, &left);
        out.push(format!(
            "check_reader_left_ge_1_at_ref_{set}: {} of {}\t-\t-\t-\t-\t-\t-\t-",
            x.n,
            read(member, REF).count()
        ));
    }
    // rows beside, no word: the same counts at every moment of every set but the control
    for (set, member, moments) in SETS {
        if set == "C5" {
            continue;
        }
        for k in moments {
            let (moment, send, _) = MOMENTS.get(k).copied().unwrap_or(("?", false, 0));
            let (what, f): (&str, &dyn Fn(&Row) -> bool) = if send {
                ("ahead_0.1", &ahead)
            } else {
                ("usd_500", &take)
            };
            out.push(format!(
                "beside_{set}_{what}_at_{moment}\t{}\t-\t-",
                count(member, k, f).cells()
            ));
        }
    }
    out
}

/// What the taker on the blow's side got between the two halves: the prints, and those 1 % and more behind Binance's last at their ms.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Between {
    all: usize,
    all_usd: f64,
    behind: usize,
    behind_usd: f64,
}

fn between(prints: &[Print], bn: &Series, dir: f64, factor: f64) -> Between {
    let mut out = Between::default();
    // a taker of a rise buys, of a fall sells
    for &(t, _, price, usd) in prints.iter().filter(|p| p.1 == (dir < 0.0)) {
        out.all += 1;
        out.all_usd += usd;
        let behind = bn
            .last_at(t)
            .is_some_and(|(_, b)| dir * (b / (price * factor) - 1.0) * 100.0 >= LEFT_PCT - 1e-9);
        if behind {
            out.behind += 1;
            out.behind_usd += usd;
        }
    }
    out
}

/// The row of prints, per set: blows, blows with a print behind, prints and $ behind, coins, the largest.
fn prints_summary(blows: &[Blow], got: &[Option<Between>]) -> Vec<String> {
    let mut out = Vec::new();
    for (name, member, _) in SETS.into_iter().filter(|x| x.0 != "C5") {
        let of: Vec<(&Blow, Between)> = blows
            .iter()
            .zip(got)
            .filter(|(b, _)| member(b) && b.half_by > b.half)
            .filter_map(|(b, g)| Some((b, (*g)?)))
            .collect();
        let with: Vec<&(&Blow, Between)> = of.iter().filter(|x| x.1.behind > 0).collect();
        let count = Count::of(with.iter().map(|x| x.0.coin.as_str()));
        out.push(format!(
            "{name}\t{}\t{}\t{}\t{:.0}\t{}\t{:.0}\t{:.0}\t{}",
            of.len(),
            of.iter().map(|x| x.1.all).sum::<usize>(),
            of.iter().map(|x| x.1.behind).sum::<usize>(),
            of.iter().fold(0.0, |s, x| s + x.1.behind_usd),
            count.n,
            quantile(with.iter().map(|x| x.1.behind_usd).collect(), 0.5),
            with.iter().filter(|x| x.1.behind_usd >= TAKE_USD).count(),
            count.cells()
        ));
    }
    out
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let started = std::time::Instant::now();
    let (blows, counts) = set(a)?;
    println!("{counts}");
    let bn = binance(a, &blows);
    let mut books: BTreeMap<(String, i64), Job> = BTreeMap::new();
    let mut trades: BTreeMap<(String, i64), Spans> = BTreeMap::new();
    for (i, b) in blows.iter().enumerate() {
        for (k, at) in b.moments().into_iter().enumerate() {
            books
                .entry((b.sym.clone(), at.div_euclid(HOUR_MS)))
                .or_default()
                .asks
                .push((i, k, at, b.dir > 0.0));
        }
        // the gate is about the sets the words read
        if b.l5 || b.c5 {
            books
                .entry((b.sym.clone(), b.half.div_euclid(HOUR_MS)))
                .or_default()
                .gate
                .push(b.half);
        }
        if (b.l5 || b.l44) && b.half_by > b.half {
            for h in b.half.div_euclid(HOUR_MS)..=(b.half_by - 1).div_euclid(HOUR_MS) {
                trades
                    .entry((b.sym.clone(), h))
                    .or_default()
                    .push((i, b.half, b.half_by));
            }
        }
    }
    let (files, trade_files) = (books.len(), trades.len());
    println!("book hour files {files}, trade hour files {trade_files}");
    let books = books
        .into_iter()
        .map(|((sym, h), job)| Ok((url(&sym, h)?, job)))
        .collect::<Result<Vec<_>>>()?;
    let trades = trades
        .into_iter()
        .map(|((sym, h), job)| Ok((vendor::url(&sym, h)?, job)))
        .collect::<Result<Vec<_>>>()?;

    let mut rows = vec![[Row::default(); N]; blows.len()];
    let (mut all_gaps, mut missing, mut bytes) = (Vec::new(), 0, 0);
    for g in fetch(books, answer)? {
        all_gaps.extend(g.gaps.iter().map(|&x| x as f64));
        missing += usize::from(g.missing);
        bytes += g.bytes;
        for (i, k, read) in g.reads {
            let (Some(b), Some(prints)) = (blows.get(i), bn.get(i)) else {
                continue;
            };
            let at = b.moments().get(k).copied().unwrap_or(0);
            let row = match (read, prints.last_at(at), b.factor) {
                (Read::NoFile, _, _) => Row {
                    status: "no_file",
                    ..Row::default()
                },
                (Read::NoBook, _, _) => Row {
                    status: "no_book",
                    ..Row::default()
                },
                (_, None, _) => Row {
                    status: "no_binance",
                    ..Row::default()
                },
                (_, _, None) => Row {
                    status: "no_standing",
                    ..Row::default()
                },
                (Read::Look(look), Some((_, print)), Some(factor)) => Row {
                    status: "ok",
                    age: look.age,
                    broken: look.broken,
                    m: measure(&look.levels, factor, b.dir, print, b.extreme),
                },
            };
            if let Some(slot) = rows.get_mut(i).and_then(|r| r.get_mut(k)) {
                *slot = row;
            }
        }
    }

    let mut prints: Vec<Vec<Print>> = vec![Vec::new(); blows.len()];
    let mut no_trades: BTreeSet<usize> = BTreeSet::new();
    for t in fetch(trades, prints_of)? {
        bytes += t.bytes;
        no_trades.extend(t.missing);
        for (i, of) in t.prints {
            if let Some(slot) = prints.get_mut(i) {
                slot.extend(of);
            }
        }
    }
    let taken: Vec<Option<Between>> = blows
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if no_trades.contains(&i) {
                return None;
            }
            Some(between(prints.get(i)?, bn.get(i)?, b.dir, b.factor?))
        })
        .collect();

    let sets = |b: &Blow| {
        format!(
            "{}\t{}\t{}\t{}",
            u8::from(b.l5),
            u8::from(b.c5),
            u8::from(b.l44),
            u8::from(b.half >= MOVED)
        )
    };
    let kind = |b: &Blow| if b.dir > 0.0 { "rise" } else { "fall" };
    let lines: Vec<String> = blows
        .iter()
        .zip(&rows)
        .flat_map(|(b, of)| {
            of.iter().zip(MOMENTS).map(move |(r, moment)| {
                let opt = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.4}"));
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.0}\t{}\t{}\t{}",
                    b.event,
                    sets(b),
                    b.coin,
                    month(b.half),
                    kind(b),
                    b.half_by - b.half,
                    moment.0,
                    r.status,
                    r.age,
                    u8::from(r.broken),
                    opt(r.m.left),
                    r.m.usd,
                    u8::from(r.status == "ok" && r.m.usd >= TAKE_USD),
                    opt(r.m.ahead),
                    u8::from(r.m.cut)
                )
            })
        })
        .collect();
    write(
        &a.out.join("blows.tsv"),
        "event\tl5\tc5\tl44\tafter_move\tcoin\tmonth\tkind\tbybit_lag_ms\tmoment\tstatus\tage_ms\tbroken\tleft_pct\tusd_to_1pct\ttake\tahead_pct\tbook_too_short",
        &lines,
    )?;
    let lines: Vec<String> = blows
        .iter()
        .zip(&taken)
        .filter_map(|(b, t)| {
            let t = (*t)?;
            (b.half_by > b.half && (b.l5 || b.l44)).then(|| {
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{:.0}\t{}\t{:.0}",
                    b.event,
                    sets(b),
                    b.coin,
                    b.half_by - b.half,
                    t.all,
                    t.all_usd,
                    t.behind,
                    t.behind_usd,
                    kind(b)
                )
            })
        })
        .collect();
    write(
        &a.out.join("prints.tsv"),
        "event\tl5\tc5\tl44\tafter_move\tcoin\tbybit_lag_ms\ttaker_prints\ttaker_usd\tprints_behind\tusd_behind\tkind",
        &lines,
    )?;
    write(
        &a.out.join("prints-summary.tsv"),
        "set\tblows\ttaker_prints\tprints_behind\tusd_behind\tblows_with_behind\tusd_behind_median_a_blow\tblows_with_500_behind\tn\tcoins\tlargest_coin\tits_blows\twithout_it",
        &prints_summary(&blows, &taken),
    )?;
    let gap = quantile(all_gaps.clone(), 0.5);
    write(
        &a.out.join("gate.tsv"),
        "what\tvalue",
        &[
            "time_field\tBybit transaction_time (matching engine); event_time on a snapshot".into(),
            format!("gaps_within_500ms_of_binance_half\t{}", all_gaps.len()),
            format!("gap_median_ms\t{gap:.0}"),
            format!("gap_p90_ms\t{:.0}", quantile(all_gaps, 0.9)),
            format!("book_hour_files\t{files}"),
            format!("book_hour_files_missing\t{missing}"),
            format!("trade_hour_files\t{trade_files}"),
            format!("blows_without_their_trade_file\t{}", no_trades.len()),
        ],
    )?;
    write(
        &a.out.join("summary.tsv"),
        SUMMARY_HEAD,
        &summary(&blows, &rows),
    )?;
    write(
        &a.out.join("words.tsv"),
        "what\tblows\tcoins\tlargest_coin\tits_blows\twithout_it\tword\tword_without_it",
        &words(&blows, &rows, gap),
    )?;
    for f in ["gate", "words", "prints-summary"] {
        println!(
            "== {f}\n{}",
            std::fs::read_to_string(a.out.join(format!("{f}.tsv")))?
        );
    }
    println!(
        "quotes wall {:.0} s, {:.1} MB from the vendor",
        started.elapsed().as_secs_f64(),
        bytes as f64 / 1e6
    );
    Ok(())
}

#[cfg(test)]
#[path = "quotes_tests.rs"]
mod tests;
