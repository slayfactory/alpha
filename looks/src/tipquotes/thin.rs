//! H-594, `thin-book.md`: is the span (extreme to live's stop) thin against the coin's own spans of the day before. Days 1 Oct - 18 Dec
//! 2026; the book is the vendor's 100 ms file, read into memory, only the span's $ kept. `thin-marks` sees nothing after a send;
//! `thin-same` compares with the Tardis book of 1 - 10 November; `thin-read` adds the outcomes and live's lots.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickentry::book::{hour, tsv};
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{anyhow, Context, Result};
use parquet::column::reader::ColumnReader;
use parquet::file::reader::{FileReader, SerializedFileReader};

pub(super) mod hold;

use super::data::{self, Stick, DAY_MS};
use super::flight;
use super::fresh;
use super::live::{self, Order};
use super::marks;
use super::stats::{self, Cell};

/// The first day whose sticks feed the history (7 days before 1 October).
pub const HISTORY_FIRST: i64 = 20_720;
/// 1 October .. 18 December 2026: the days with outcomes, less the seen 1 - 10 November.
pub const FIRST: i64 = 20_727;
pub const LAST: i64 = 20_805;
const HOUR_MS: i64 = 3_600_000;
/// The lateness of the last print of the send's ms to Tokyo, microseconds (`feed-lateness.md`, the middle).
const LATE_US: i64 = 3_300;
/// A book older than this against the send is no book, ms.
const STALE: i64 = 2_000;
/// $ of risk of a lot, live's R.
const RISK: f64 = 5.0;
const DEPOSIT: f64 = 500.0;
/// 23.10 19:55 - 24.10 01:30 UTC (as `exit_ahead`).
const EVENING: (i64, i64) = (20_749 * DAY_MS + 71_700_000, 20_750 * DAY_MS + 5_400_000);
/// The clocks of the book: the vendor's own received time (named), the exchange's event time plus the lateness (beside).
const CLOCKS: [&str; 2] = ["received", "exchange"];

pub fn days_of_history(day: i64) -> bool {
    (HISTORY_FIRST..=LAST).contains(&day)
}

fn seen(day: i64) -> bool {
    fresh::day_in(day)
}

fn read_day(day: i64) -> bool {
    (FIRST..=LAST).contains(&day) && !seen(day)
}

/// One moment, or one of live's orders.
#[derive(Clone, Debug)]
struct Want {
    coin: String,
    d: i64,
    kind: u8,
    t0: i64,
    ts: i64,
    ref_p: i64,
    ext: i64,
    way: f64,
    step: f64,
    stop: f64,
    dayvol: f64,
    lot: Option<usize>,
}

/// The span's $ and the age of the book by the two clocks; NaN = no book.
#[derive(Clone, Copy, Debug)]
struct Money {
    usd: [f64; 2],
    age: [f64; 2],
    inside: [bool; 2],
}

const NO_BOOK: Money = Money {
    usd: [f64::NAN; 2],
    age: [f64::NAN; 2],
    inside: [false; 2],
};

/// Run `f` on each part of `jobs` on `threads` threads, results in job order.
pub(super) fn spread<J: Sync, R: Send>(
    jobs: &[J],
    threads: usize,
    f: impl Fn(&J) -> Result<R> + Sync,
) -> Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads.max(1))
            .map(|_| {
                scope.spawn(|| -> Result<()> {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(job) = jobs.get(i) else {
                            return Ok(());
                        };
                        let got = f(job)?;
                        out.lock().map_err(|_| anyhow!("poisoned"))?.push((i, got));
                    }
                })
            })
            .collect();
        running
            .into_iter()
            .try_for_each(|h| h.join().map_err(|_| anyhow!("a reader failed"))?)
    })?;
    let mut out = out.into_inner().map_err(|_| anyhow!("poisoned"))?;
    out.sort_by_key(|x| x.0);
    Ok(out.into_iter().map(|x| x.1).collect())
}

/// Every moment of the coin's sticks, with the $ of the 24 hours before it (whole hours).
fn coin_sends(ticks: &Path, coin: &str, sticks: &[Stick]) -> Result<Vec<Want>> {
    let mut tape = CoinTape::new(ticks, coin);
    let mut hours: HashMap<i64, f64> = HashMap::new();
    let mut days_done: BTreeMap<i64, ()> = BTreeMap::new();
    let mut sticks: Vec<&Stick> = sticks.iter().collect();
    sticks.sort_by_key(|s| s.t0);
    let mut out = Vec::new();
    for s in sticks {
        let day = data::day_of(s.t0);
        for d in [day - 1, day] {
            if days_done.insert(d, ()).is_none() {
                let from = d * DAY_MS;
                let (slice, usd, _) = tape.slice_usd_bm(from, from + DAY_MS, from);
                for (t, u) in slice.t.iter().zip(&usd) {
                    *hours.entry(t.div_euclid(HOUR_MS)).or_default() += u;
                }
            }
        }
        let prints = data::tape(&mut tape, s.t0 - data::WING, s.t0 + 2 * data::WING + 1);
        for m in marks::moments(&prints, s) {
            let h = m.ts.div_euclid(HOUR_MS);
            out.push(Want {
                coin: coin.to_string(),
                d: s.d,
                kind: m.kind,
                t0: s.t0,
                ts: m.ts,
                ref_p: s.ref_p,
                ext: m.ext,
                way: f64_from_i64(s.d * (m.ext - s.ref_p)) / f64_from_i64(s.ref_p),
                step: s.step_pct,
                stop: fresh::stop_frac(s.ref_p, m.ext),
                dayvol: (h - 24..h).filter_map(|h| hours.get(&h)).sum(),
                lot: None,
            });
        }
    }
    Ok(out)
}

/// One Int64 column of a row group, nulls kept.
fn column(
    file: &SerializedFileReader<bytes::Bytes>,
    group: usize,
    col: usize,
) -> Result<Vec<Option<i64>>> {
    let max_def = file
        .metadata()
        .file_metadata()
        .schema_descr()
        .column(col)
        .max_def_level();
    let rg = file.get_row_group(group)?;
    let rows = usize::try_from(rg.metadata().num_rows())?;
    let ColumnReader::Int64ColumnReader(mut r) = rg.get_column_reader(col)? else {
        return Err(anyhow!("column {col} is not Int64"));
    };
    let (mut defs, mut vals) = (Vec::with_capacity(rows), Vec::with_capacity(rows));
    let mut done = 0;
    while done < rows {
        let (n, _, _) = r.read_records(
            rows - done,
            (max_def > 0).then_some(&mut defs),
            None,
            &mut vals,
        )?;
        if n == 0 {
            break;
        }
        done += n;
    }
    if max_def == 0 {
        return Ok(vals.into_iter().map(Some).collect());
    }
    let mut next = vals.into_iter();
    Ok(defs
        .iter()
        .map(|&d| if d == max_def { next.next() } else { None })
        .collect())
}

/// Per distinct message time `T`, ascending: (`T` ms, the running latest event time ms, the running latest received time µs).
pub(super) fn times(raw: &[u8]) -> Result<Vec<(i64, i64, i64)>> {
    let plain = if raw.starts_with(b"PAR1") {
        bytes::Bytes::copy_from_slice(raw)
    } else {
        bytes::Bytes::from(zstd::stream::decode_all(raw).context("zstd")?)
    };
    let file = SerializedFileReader::new(plain).context("parquet")?;
    let col = |name: &str| {
        file.metadata()
            .file_metadata()
            .schema_descr()
            .columns()
            .iter()
            .position(|c| c.name() == name)
            .with_context(|| format!("no column {name}"))
    };
    let (trans, event, received) = (
        col("transaction_time")?,
        col("event_time")?,
        col("received_time")?,
    );
    let mut msgs: Vec<(i64, i64, i64)> = Vec::new();
    for g in 0..file.num_row_groups() {
        let (t, e, r) = (
            column(&file, g, trans)?,
            column(&file, g, event)?,
            column(&file, g, received)?,
        );
        for ((t, e), r) in t.into_iter().zip(e).zip(r) {
            let Some(t) = t.or(e) else { continue };
            let e = e.unwrap_or(t);
            let r = r.map_or(i64::MAX, |r| r.div_euclid(1_000));
            match msgs.last_mut() {
                Some(m) if m.0 == t => {
                    m.1 = m.1.max(e);
                    m.2 = m.2.max(r);
                }
                _ => msgs.push((t, e, r)),
            }
        }
    }
    msgs.sort_by_key(|m| m.0);
    msgs.dedup_by(|b, a| {
        if a.0 != b.0 {
            return false;
        }
        a.1 = a.1.max(b.1);
        a.2 = a.2.max(b.2);
        true
    });
    let (mut e, mut r) = (i64::MIN, i64::MIN);
    for m in &mut msgs {
        e = e.max(m.1);
        r = r.max(m.2);
        m.1 = e;
        m.2 = r;
    }
    Ok(msgs)
}

/// The stamp of the last message known at a send of `ts`, by clock `c`.
pub(super) fn known(msgs: &[(i64, i64, i64)], ts: i64, c: usize) -> Option<i64> {
    let at = ts * 1_000 + LATE_US;
    let n = if c == 0 {
        msgs.partition_point(|m| m.2 <= at)
    } else {
        msgs.partition_point(|m| m.1.saturating_mul(1_000).saturating_add(LATE_US) <= at)
    };
    n.checked_sub(1).and_then(|i| msgs.get(i)).map(|m| m.0)
}

/// The span's $ of every send of one coin-hour.
fn hour_money(stored: &Stored, msgs: &[(i64, i64, i64)], sends: &[&Want]) -> Result<Vec<Money>> {
    let mut out = vec![NO_BOOK; sends.len()];
    // (ask, send, clock, +1 the far price / -1 the extreme itself)
    let mut asks: Vec<(LevelAsk, usize, usize, f64)> = Vec::new();
    for (i, s) in sends.iter().enumerate() {
        let (lo, hi) = fresh::span(s.d, s.ext, s.stop);
        let bid = s.d < 0;
        let far = if bid { lo } else { hi };
        let near = f64_from_i64(s.ext) / 1e8 * (1.0 - f64_from_i64(s.d) * 1e-9);
        for c in 0..2 {
            let Some(t) = known(msgs, s.ts, c) else {
                continue;
            };
            if s.ts - t > STALE {
                continue;
            }
            if let Some(m) = out.get_mut(i) {
                if let (Some(a), Some(n)) = (m.age.get_mut(c), m.inside.get_mut(c)) {
                    *a = f64_from_i64(s.ts - t);
                    *n = t >= s.t0;
                }
            }
            let ask = |price| LevelAsk { t, price, bid };
            asks.push((ask(f64_from_i64(far) / 1e8), i, c, 1.0));
            asks.push((ask(near), i, c, -1.0));
        }
    }
    asks.sort_by_key(|a| a.0.t);
    let got = stored.bound_usd(&asks.iter().map(|a| a.0).collect::<Vec<_>>())?;
    let mut sum: HashMap<(usize, usize), f64> = HashMap::new();
    for ((_, i, c, sign), usd) in asks.iter().zip(got) {
        let Some(usd) = usd else { continue };
        *sum.entry((*i, *c)).or_default() += sign * usd;
    }
    for ((i, c), usd) in sum {
        if let Some(slot) = out.get_mut(i).and_then(|m| m.usd.get_mut(c)) {
            *slot = usd.max(0.0);
        }
    }
    Ok(out)
}

/// One coin-hour of the work: the hour, the coin, its sends.
struct Hour {
    hour: i64,
    coin: String,
    ix: Vec<usize>,
}

struct Got {
    money: Vec<(usize, Money)>,
    bytes: usize,
    absent: bool,
}

/// The rows of moments and of live's orders with the span's $, nothing after a send read (the tape feeds only the moments).
pub fn run_marks(
    sticks: &[Stick],
    orders: &Path,
    ticks: Option<&Path>,
    book_store: &Path,
    out: &Path,
    threads: usize,
) -> Result<()> {
    let started = std::time::Instant::now();
    extend_last_day_to_month((LAST + 1) * DAY_MS);
    let root = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut by: BTreeMap<String, Vec<Stick>> = BTreeMap::new();
    for s in sticks {
        by.entry(s.coin.clone()).or_default().push(s.clone());
    }
    let coins: Vec<(String, Vec<Stick>)> = by.into_iter().collect();
    let mut sends: Vec<Want> = spread(&coins, threads, |(c, s)| coin_sends(&root, c, s))?
        .into_iter()
        .flatten()
        .collect();
    let moments = sends.len();
    let lots = live::orders(orders, read_day)?;
    let outs = exits(orders)?;
    for (i, o) in lots.iter().enumerate().filter(|(_, o)| o.filled) {
        sends.push(Want {
            coin: o.coin.clone(),
            d: o.d,
            kind: 9,
            t0: o.t_send,
            ts: o.t_send,
            ref_p: o.price,
            ext: o.price,
            way: 0.0,
            step: 0.0,
            stop: o.stop,
            dayvol: 0.0,
            lot: Some(i),
        });
    }
    let mut hours: BTreeMap<(i64, String), Vec<usize>> = BTreeMap::new();
    for (i, s) in sends.iter().enumerate() {
        hours
            .entry((s.ts.div_euclid(HOUR_MS), s.coin.clone()))
            .or_default()
            .push(i);
    }
    // ordered by the hour: October is read first
    let jobs: Vec<Hour> = hours
        .into_iter()
        .map(|((hour, coin), ix)| Hour { hour, coin, ix })
        .collect();
    let stored = jobs
        .iter()
        .filter(|j| store::path(book_store, &j.coin, j.hour).is_ok_and(|p| p.exists()))
        .count();
    eprintln!(
        "thin-marks: {moments} moments, {} lots, {} coin-hours ({stored} in the book store, which keeps no received time), {:.0} s",
        lots.iter().filter(|o| o.filled).count(),
        jobs.len(),
        started.elapsed().as_secs_f64()
    );
    let vendor = Client::from_env()?;
    let done = AtomicUsize::new(0);
    let bytes_all = AtomicUsize::new(0);
    let october = jobs
        .iter()
        .filter(|j| j.hour * HOUR_MS / DAY_MS < 20_758)
        .count();
    let got = spread(&jobs, threads, |j| {
        let mine: Vec<&Want> = j.ix.iter().filter_map(|&i| sends.get(i)).collect();
        let g = match crate::behind::fetch_hour(&vendor, &j.coin, j.hour)? {
            Fetched::Missing => Got {
                money: Vec::new(),
                bytes: 0,
                absent: true,
            },
            Fetched::File(raw) => {
                let msgs = times(&raw)?;
                let file = store::encode(&hour::rows(&raw)?, raw.len(), &store::ALL)?;
                let stored = Stored::from_bytes(file)?;
                Got {
                    money: j
                        .ix
                        .iter()
                        .copied()
                        .zip(hour_money(&stored, &msgs, &mine)?)
                        .collect(),
                    bytes: raw.len(),
                    absent: false,
                }
            }
        };
        let b = bytes_all.fetch_add(g.bytes, Ordering::Relaxed) + g.bytes;
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        if n.is_multiple_of(250) || n == october {
            eprintln!(
                "thin-marks: {n} of {} hours, {:.1} GB, {:.0} s",
                jobs.len(),
                f64_from_usize(b) / 1e9,
                started.elapsed().as_secs_f64()
            );
        }
        Ok(g)
    })?;
    let mut money = vec![NO_BOOK; sends.len()];
    let (mut absent, mut bytes) = (0, 0);
    for g in got {
        absent += usize::from(g.absent);
        bytes += g.bytes;
        for (i, m) in g.money {
            if let Some(slot) = money.get_mut(i) {
                *slot = m;
            }
        }
    }
    let mut rows = String::from("day\tcoin\td\tkind\tt0\tts\tref\text\tway\tstep\tdayvol\tusd_r\tusd_e\tage_r\tage_e\tin_r\tin_e\n");
    let mut lot_rows = String::from(
        "grid\tcoin\td\tt_send\tt_gone\tfine\tusd\tnet\tprice\tstop\tusd_r\tusd_e\tt_out\n",
    );
    for (s, m) in sends.iter().zip(&money) {
        if let Some(o) = s.lot.and_then(|i| lots.get(i)) {
            writeln!(
                lot_rows,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                o.grid,
                o.coin,
                o.d,
                o.t_send,
                o.t_gone,
                u8::from(o.fine),
                o.usd,
                o.net,
                o.price,
                o.stop,
                m.usd[0],
                m.usd[1],
                outs.get(&(o.grid.clone(), o.coin.clone(), o.d, o.t_send))
                    .copied()
                    .unwrap_or(o.t_gone)
            )?;
        } else {
            writeln!(
                rows,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                data::day_of(s.t0),
                s.coin,
                s.d,
                s.kind,
                s.t0,
                s.ts,
                s.ref_p,
                s.ext,
                s.way,
                s.step,
                s.dayvol,
                m.usd[0],
                m.usd[1],
                m.age[0],
                m.age[1],
                u8::from(m.inside[0]),
                u8::from(m.inside[1])
            )?;
        }
    }
    std::fs::write(out.join("thin-rows.tsv"), rows)?;
    std::fs::write(out.join("thin-lots.tsv"), lot_rows)?;
    let said = format!(
        "coin-hours {}, in the store {stored}, absent at the vendor {absent}, fetched {:.1} GB, moments {moments}, wall {:.0} s\n",
        jobs.len(),
        f64_from_usize(bytes) / 1e9,
        started.elapsed().as_secs_f64()
    );
    std::fs::write(out.join("thin-cost.txt"), &said)?;
    eprint!("{said}");
    Ok(())
}

#[derive(Clone, Debug)]
pub struct Row {
    day: i64,
    coin: String,
    d: i64,
    kind: u8,
    ts: i64,
    ref_p: i64,
    ext: i64,
    way: f64,
    step: f64,
    dayvol: f64,
    usd: [f64; 2],
    age: [f64; 2],
    inside: [bool; 2],
}

pub fn read_rows(path: &Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "day", "coin", "d", "kind", "t0", "ts", "ref", "ext", "way", "step", "dayvol", "usd_r",
            "usd_e", "age_r", "age_e", "in_r", "in_e",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let f: [&str; 17] = tsv::fields(&line, &at)?;
        let [day, coin, d, kind, _t0, ts, ref_p, ext, way, step, dayvol, ur, ue, ar, ae, ir, ie] =
            f;
        out.push(Row {
            day: day.parse()?,
            coin: coin.to_string(),
            d: d.parse()?,
            kind: kind.parse()?,
            ts: ts.parse()?,
            ref_p: ref_p.parse()?,
            ext: ext.parse()?,
            way: way.parse()?,
            step: step.parse()?,
            dayvol: dayvol.parse()?,
            usd: [ur.parse()?, ue.parse()?],
            age: [ar.parse()?, ae.parse()?],
            inside: [ir == "1", ie == "1"],
        });
    }
    Ok(out)
}

fn fine(step: f64) -> bool {
    step < 0.01
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let at = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
    if n % 2 == 1 {
        at(n / 2)
    } else {
        (at(n / 2) + at((n / 2).saturating_sub(1))) / 2.0
    }
}

/// The coin's earlier moments of one kind, by time: (ts, the span's $).
pub(super) struct History(HashMap<(String, u8), Vec<(i64, f64)>>);

impl History {
    fn new<'a>(it: impl Iterator<Item = (&'a str, u8, i64, f64)>) -> History {
        let mut by: HashMap<(String, u8), Vec<(i64, f64)>> = HashMap::new();
        for (coin, kind, ts, usd) in it {
            if usd.is_finite() {
                by.entry((coin.to_string(), kind))
                    .or_default()
                    .push((ts, usd));
            }
        }
        for v in by.values_mut() {
            v.sort_by_key(|x| x.0);
        }
        History(by)
    }

    pub(super) fn of_rows(rows: &[Row], c: usize) -> History {
        History::new(rows.iter().map(|r| {
            (
                r.coin.as_str(),
                r.kind,
                r.ts,
                r.usd.get(c).copied().unwrap_or(f64::NAN),
            )
        }))
    }

    /// The earlier moments of `[ts - window, ts)`: their count and their median.
    pub(super) fn before(&self, coin: &str, kind: u8, ts: i64, window: i64) -> (usize, f64) {
        let Some(v) = self.0.get(&(coin.to_string(), kind)) else {
            return (0, f64::NAN);
        };
        let a = v.partition_point(|x| x.0 < ts - window);
        let b = v.partition_point(|x| x.0 < ts);
        let got: Vec<f64> = v.get(a..b).unwrap_or(&[]).iter().map(|x| x.1).collect();
        (got.len(), median(got))
    }
}

/// How the mark is formed: the clock, the history's window and least count.
#[derive(Clone, Copy)]
struct Form {
    clock: usize,
    window: i64,
    least: usize,
}

const NAMED: Form = Form {
    clock: 0,
    window: DAY_MS,
    least: 3,
};

/// The borders of the named mark from the seen days.
pub(super) fn named_borders(rows: &[Row]) -> Borders {
    let h = History::of_rows(rows, NAMED.clock);
    borders(rows, &marks_of(rows, &h, NAMED))
}

/// Whether a mark is under its lower third border.
pub(super) fn is_low(x: f64, fine: bool, b: &Borders) -> bool {
    x.is_finite() && b.get(&(2, fine)).is_some_and(|&(lo, _)| x <= lo)
}

/// The mark of every row: span $ over the median of the coin's own; NaN = none.
fn marks_of(rows: &[Row], h: &History, f: Form) -> Vec<f64> {
    rows.iter()
        .map(|r| {
            let (n, m) = h.before(&r.coin, r.kind, r.ts, f.window);
            let u = r.usd.get(f.clock).copied().unwrap_or(f64::NAN);
            if n >= f.least && m > 0.0 {
                u / m
            } else {
                f64::NAN
            }
        })
        .collect()
}

/// (kind, fine) -> the third borders of the mark over the seen days.
pub(super) type Borders = HashMap<(u8, bool), (f64, f64)>;

fn borders(rows: &[Row], x: &[f64]) -> Borders {
    let mut by: HashMap<(u8, bool), Vec<f64>> = HashMap::new();
    for (r, v) in rows.iter().zip(x) {
        if seen(r.day) && v.is_finite() {
            by.entry((r.kind, fine(r.step))).or_default().push(*v);
        }
    }
    by.into_iter()
        .map(|(k, v)| {
            let v = stats::finite_sorted(v.into_iter());
            (
                k,
                (
                    stats::quantile(&v, 1.0 / 3.0),
                    stats::quantile(&v, 2.0 / 3.0),
                ),
            )
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct After {
    /// the limit fills and is not refused
    a_in: bool,
    filled: bool,
    refused: bool,
    a: bool,
    /// a quarter back came first
    back: bool,
    /// as `a` within 1 s of the fill
    fast: bool,
    b: bool,
    /// as `a`, the quarter of the way held at 1 % for every stick
    fixed: bool,
}

fn outcomes(
    rows: &[Row],
    ticks: Option<&Path>,
    keep: impl Fn(&Row) -> bool,
    threads: usize,
) -> Result<Vec<Option<After>>> {
    extend_last_day_to_month((LAST + 1) * DAY_MS);
    let root = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if keep(r) {
            by.entry(&r.coin).or_default().push(i);
        }
    }
    let jobs: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let got = spread(&jobs, threads, |(coin, ix)| {
        let mut ix = ix.clone();
        ix.sort_by_key(|&i| rows.get(i).map_or(0, |r| r.ts));
        let mut tape = CoinTape::new(&root, coin);
        Ok(ix
            .into_iter()
            .filter_map(|i| {
                let r = rows.get(i)?;
                let p = data::tape(&mut tape, r.ts - data::WING, r.ts + data::WING + 1);
                let o = flight::outcome(&p, r.d, r.ref_p, r.ext, r.ts);
                // a reference 4 % back from the extreme: the quarter of the way is 1 %
                let ref_1 = r.ext - r.d * (r.ext / 25);
                let refused = flight::refused(&p, r.d, r.ext, r.ts);
                Some((
                    i,
                    After {
                        a_in: o.filled && !refused,
                        filled: o.filled,
                        refused,
                        a: o.fly,
                        back: o.back,
                        fast: o.fast,
                        b: flight::beyond(&p, r.d, r.ref_p, r.ext, r.ts, 1_000),
                        fixed: flight::outcome(&p, r.d, ref_1, r.ext, r.ts).fly,
                    },
                ))
            })
            .collect::<Vec<_>>())
    })?;
    let mut out = vec![None; rows.len()];
    for (i, a) in got.into_iter().flatten() {
        if let Some(slot) = out.get_mut(i) {
            *slot = Some(a);
        }
    }
    Ok(out)
}

/// One table line: the share of the low side and of the rest, and their ratio with its band by coin-days.
fn line(
    rows: &[Row],
    outs: &[Option<After>],
    outcome: u8,
    pick: impl Fn(usize, &Row) -> Option<bool>,
) -> Option<String> {
    let mut clusters: BTreeMap<String, Cell> = BTreeMap::new();
    for (i, (r, o)) in rows.iter().zip(outs).enumerate() {
        let Some(o) = o else { continue };
        if outcome != 1 && !o.a_in {
            continue;
        }
        let Some(low) = pick(i, r) else { continue };
        let went = match outcome {
            1 => o.b,
            2 => o.fixed,
            _ => o.a,
        };
        let c = clusters.entry(format!("{}|{}", r.coin, r.day)).or_default();
        if let Some(c) = c.get_mut(usize::from(!low)) {
            c.0 += 1.0;
            c.1 += f64::from(u8::from(went));
        }
    }
    if clusters.is_empty() {
        return None;
    }
    let t = stats::thirds(&clusters, Some(0));
    let [low, rest, _] = t.n;
    Some(format!(
        "{low:.0}, {:.1} | {rest:.0}, {:.1} | {:.2} [{:.2} .. {:.2}] | {:.3} | {}",
        100.0 * t.share.first().copied().unwrap_or(f64::NAN),
        100.0 * t.rest,
        t.ratio,
        t.ratio_band.0,
        t.ratio_band.1,
        t.p,
        clusters.len()
    ))
}

const TABLE: &str = "| set | split | outcome | low: n, of 100 | rest: n, of 100 | low / rest [95 %] | p | coin-days |\n|---|---|---|---|---|---|---|---|\n";

/// The low side of the mark: under the lower third border of its kind and step class, or under 1.
fn low_of(x: &[f64], b: &Borders, third: bool, i: usize, r: &Row) -> Option<bool> {
    let v = x.get(i).copied().filter(|v| v.is_finite())?;
    if third {
        let &(lo, _) = b.get(&(r.kind, fine(r.step)))?;
        Some(v <= lo)
    } else {
        Some(v < 1.0)
    }
}

/// The same-thing check on 1 - 10 November: the vendor's span $ against the Tardis one, the mark's side, and the ratio by the vendor's.
pub fn run_same(
    rows_tsv: &Path,
    fresh_tsv: &Path,
    ticks: Option<&Path>,
    out: &Path,
    threads: usize,
) -> Result<()> {
    let rows = read_rows(rows_tsv)?;
    let tardis = fresh::read_rows(fresh_tsv)?;
    let theirs: HashMap<(String, u8, i64), f64> = tardis
        .iter()
        .map(|r| ((r.coin.clone(), r.kind, r.ts), r.m.money))
        .collect();
    let mut t = String::from("# H-594 same-thing check, 1 - 10 November: the vendor's book against the Tardis one\n\nNo outcome of any other day is read here.\n");
    for (c, clock) in CLOCKS.iter().enumerate() {
        // the matched rows only, the history inside them: both books see the same moments
        let both: Vec<&Row> = rows
            .iter()
            .filter(|r| theirs.contains_key(&(r.coin.clone(), r.kind, r.ts)))
            .collect();
        let their = |r: &Row| {
            theirs
                .get(&(r.coin.clone(), r.kind, r.ts))
                .copied()
                .unwrap_or(f64::NAN)
        };
        let ours_h = History::new(both.iter().map(|r| {
            (
                r.coin.as_str(),
                r.kind,
                r.ts,
                r.usd.get(c).copied().unwrap_or(f64::NAN),
            )
        }));
        let their_h = History::new(
            both.iter()
                .map(|r| (r.coin.as_str(), r.kind, r.ts, their(r))),
        );
        writeln!(t, "\n## Book by the {clock} clock\n\n| moments | matched | both with $ | rank corr. $ | rank corr. mark | same side of 1.0, of 100 (n) | same low third, of 100 (n) | age ms, half |\n|---|---|---|---|---|---|---|---|")?;
        for kind in [3_u8, 2] {
            let of: Vec<&&Row> = both.iter().filter(|r| r.kind == kind).collect();
            let ours: Vec<f64> = of
                .iter()
                .map(|r| r.usd.get(c).copied().unwrap_or(f64::NAN))
                .collect();
            let th: Vec<f64> = of.iter().map(|r| their(r)).collect();
            let x = |h: &History, u: &[f64]| -> Vec<f64> {
                of.iter()
                    .zip(u)
                    .map(|(r, u)| {
                        let (n, m) = h.before(&r.coin, kind, r.ts, DAY_MS);
                        if n >= 3 && m > 0.0 {
                            u / m
                        } else {
                            f64::NAN
                        }
                    })
                    .collect()
            };
            let (xo, xt) = (x(&ours_h, &ours), x(&their_h, &th));
            let lo = |x: &[f64]| {
                let v = stats::finite_sorted(x.iter().copied());
                stats::quantile(&v, 1.0 / 3.0)
            };
            let (lo_o, lo_t) = (lo(&xo), lo(&xt));
            let agree = |f: &dyn Fn(f64, f64) -> bool| {
                let (n, k) = xo
                    .iter()
                    .zip(&xt)
                    .filter(|(a, b)| a.is_finite() && b.is_finite())
                    .fold((0.0, 0.0), |(n, k), (a, b)| {
                        (n + 1.0, k + f64::from(u8::from(f(*a, *b))))
                    });
                format!("{:.1} ({n:.0})", 100.0 * k / n)
            };
            let ages =
                stats::finite_sorted(of.iter().map(|r| r.age.get(c).copied().unwrap_or(f64::NAN)));
            writeln!(
                t,
                "| {} | {} | {} | {:.3} | {:.3} | {} | {} | {:.0} |",
                if kind == 3 {
                    "third of the way"
                } else {
                    "live's"
                },
                of.len(),
                ours.iter()
                    .zip(&th)
                    .filter(|(a, b)| a.is_finite() && b.is_finite())
                    .count(),
                stats::spearman(&ours, &th),
                stats::spearman(&xo, &xt),
                agree(&|a, b| (a < 1.0) == (b < 1.0)),
                agree(&|a, b| (a <= lo_o) == (b <= lo_t)),
                stats::quantile(&ages, 0.5)
            )?;
        }
    }
    // the ratio by the vendor's book (these days are seen for this mark)
    let outs = outcomes(&rows, ticks, |r| seen(r.day), threads)?;
    let tardis_rows: Vec<Row> = rows
        .iter()
        .filter_map(|r| {
            let u = theirs.get(&(r.coin.clone(), r.kind, r.ts))?;
            Some(Row {
                usd: [*u, *u],
                ..r.clone()
            })
        })
        .collect();
    let tardis_outs = outcomes(&tardis_rows, ticks, |r| seen(r.day), threads)?;
    t.push_str("\n## Outcome ratio on 1 - 10 November (third of the way, the history of the same moments of these days)\n\n");
    t.push_str(TABLE);
    let only_seen: Vec<Row> = rows.iter().filter(|r| seen(r.day)).cloned().collect();
    let only_outs: Vec<Option<After>> = rows
        .iter()
        .zip(&outs)
        .filter(|(r, _)| seen(r.day))
        .map(|(_, o)| *o)
        .collect();
    for (name, rs, os, c) in [
        ("vendor, received", &only_seen, &only_outs, 0),
        ("vendor, exchange", &only_seen, &only_outs, 1),
        ("Tardis", &tardis_rows, &tardis_outs, 0),
    ] {
        // the history inside 1 - 10 November, as the Tardis file has no earlier day
        let h = History::of_rows(rs, c);
        let x = marks_of(rs, &h, Form { clock: c, ..NAMED });
        let b = borders(rs, &x);
        for (split, third) in [("low third", true), ("under 1.0", false)] {
            for (outcome, bb) in [("A", false), ("B", true)] {
                if let Some(l) = line(rs, os, u8::from(bb), |i, r| {
                    (r.kind == 3).then(|| low_of(&x, &b, third, i, r)).flatten()
                }) {
                    writeln!(t, "| {name} | {split} | {outcome} | {l} |")?;
                }
            }
        }
    }
    std::fs::write(out.join("thin-same.md"), t)?;
    Ok(())
}

/// The borders the seen days give by the vendor's book, the history reaching back before 1 November.
pub fn run_borders(rows_tsv: &Path, out: &Path) -> Result<()> {
    let rows = read_rows(rows_tsv)?;
    let mut t = String::from("# H-594: the borders of the mark from 1 - 10 November by the vendor's book (no outcome)\n\n| clock | history | least | moments | step | n | lower | upper | under 1.0, of 100 |\n|---|---|---|---|---|---|---|---|---|\n");
    for (c, clock) in CLOCKS.iter().enumerate() {
        let h = History::of_rows(&rows, c);
        for (window, least) in [(DAY_MS, 3), (DAY_MS, 2), (DAY_MS, 5), (7 * DAY_MS, 3)] {
            let x = marks_of(
                &rows,
                &h,
                Form {
                    clock: c,
                    window,
                    least,
                },
            );
            let b = borders(&rows, &x);
            for kind in [3_u8, 2] {
                for class in [true, false] {
                    let v: Vec<f64> = rows
                        .iter()
                        .zip(&x)
                        .filter(|(r, v)| {
                            seen(r.day) && r.kind == kind && fine(r.step) == class && v.is_finite()
                        })
                        .map(|(_, v)| *v)
                        .collect();
                    let under = f64_from_usize(v.iter().filter(|v| **v < 1.0).count())
                        / f64_from_usize(v.len())
                        * 100.0;
                    let (lo, hi) = b
                        .get(&(kind, class))
                        .copied()
                        .unwrap_or((f64::NAN, f64::NAN));
                    writeln!(
                        t,
                        "| {clock} | {} d | {least} | {} | {} | {} | {lo:.3} | {hi:.3} | {under:.0} |",
                        window / DAY_MS,
                        if kind == 3 { "third of the way" } else { "live's" },
                        if class { "fine" } else { "coarse" },
                        v.len()
                    )?;
                }
            }
        }
    }
    // counts on the days to be read, still blind
    let h = History::of_rows(&rows, 0);
    let x = marks_of(&rows, &h, NAMED);
    let b = borders(&rows, &x);
    t.push_str("\n## Days to be read (1 October - 18 December less 1 - 10 November), named form, no outcome\n\n| moments | all | with a book | with 3 and more earlier | low third | under 1.0 | book inside the stick |\n|---|---|---|---|---|---|---|\n");
    for kind in [3_u8, 2] {
        let of: Vec<(usize, &Row)> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| read_day(r.day) && r.kind == kind)
            .collect();
        let count = |f: &dyn Fn(usize, &Row) -> bool| of.iter().filter(|(i, r)| f(*i, r)).count();
        writeln!(
            t,
            "| {} | {} | {} | {} | {} | {} | {} |",
            if kind == 3 {
                "third of the way"
            } else {
                "live's"
            },
            of.len(),
            count(&|_, r| r.usd[0].is_finite()),
            count(&|i, _| x.get(i).is_some_and(|v| v.is_finite())),
            count(&|i, r| low_of(&x, &b, true, i, r) == Some(true)),
            count(&|i, r| low_of(&x, &b, false, i, r) == Some(true)),
            count(&|_, r| r.inside[0])
        )?;
    }
    std::fs::write(out.join("thin-borders.md"), t)?;
    Ok(())
}

/// The attack on the moments: the way, the day's volume and the book's density against the coin's usual; the clusters.
fn attack(rows: &[Row], outs: &[Option<After>], x: &[f64], b: &Borders) -> String {
    // each value over the coin's own median of its moments of the same kind in the 24 h before
    let usual = |v: &[f64]| -> Vec<f64> {
        let h = History::new(
            rows.iter()
                .zip(v)
                .map(|(r, v)| (r.coin.as_str(), r.kind, r.ts, *v)),
        );
        rows.iter()
            .zip(v)
            .map(|(r, v)| {
                let (n, m) = h.before(&r.coin, r.kind, r.ts, DAY_MS);
                if n >= 3 && m > 0.0 {
                    v / m
                } else {
                    f64::NAN
                }
            })
            .collect()
    };
    let stop: Vec<f64> = rows
        .iter()
        .map(|r| fresh::stop_frac(r.ref_p, r.ext))
        .collect();
    let wide = usual(&stop);
    let dense = usual(
        &rows
            .iter()
            .zip(&stop)
            .map(|(r, s)| r.usd[0] / s)
            .collect::<Vec<_>>(),
    );
    let volume = usual(&rows.iter().map(|r| r.dayvol).collect::<Vec<_>>());
    let ours = |i: usize| x.get(i).copied().filter(|v| v.is_finite());
    let mut t = String::from("# H-594 attack (third of the way, days read)\n\n## Rank correlation of the mark with what else is the coin's unusual\n\n| the way against its usual | $ per 1 % of the span | the 24 h $ against its usual |\n|---|---|---|\n");
    let col = |v: &[f64]| -> Vec<f64> {
        rows.iter()
            .enumerate()
            .filter(|(_, r)| read_day(r.day) && r.kind == 3)
            .map(|(i, _)| v.get(i).copied().unwrap_or(f64::NAN))
            .collect()
    };
    let mine = col(x);
    let _ = writeln!(
        t,
        "| {:.2} | {:.2} | {:.2} |",
        stats::spearman(&mine, &col(&wide)),
        stats::spearman(&mine, &col(&dense)),
        stats::spearman(&mine, &col(&volume))
    );
    t.push_str("\n## Other things in the mark's place (low third cut on these days; same rows as have a mark)\n\n");
    t.push_str(TABLE);
    for (name, v) in [
        ("the mark (borders of these days)", x),
        ("the way alone against its usual, no book", wide.as_slice()),
        ("$ per 1 % of the span against its usual", dense.as_slice()),
        ("the 24 h $ against its usual, no book", volume.as_slice()),
    ] {
        let sorted = stats::finite_sorted(
            rows.iter()
                .enumerate()
                .filter(|(i, r)| read_day(r.day) && r.kind == 3 && ours(*i).is_some())
                .map(|(i, _)| v.get(i).copied().unwrap_or(f64::NAN)),
        );
        let lo = stats::quantile(&sorted, 1.0 / 3.0);
        for (outcome, o) in [("A", 0), ("A, 1 % threshold", 2)] {
            if let Some(l) = line(rows, outs, o, |i, r| {
                (r.kind == 3 && ours(i).is_some())
                    .then(|| v.get(i).filter(|v| v.is_finite()).map(|v| *v <= lo))
                    .flatten()
            }) {
                let _ = writeln!(t, "| {name} | low third | {outcome} | {l} |");
            }
        }
    }
    t.push_str("\n## The named split (frozen borders), the threshold at 1 % for every stick\n\n");
    t.push_str(TABLE);
    for (name, third) in [("low third", true), ("under 1.0", false)] {
        if let Some(l) = line(rows, outs, 2, |i, r| {
            (r.kind == 3).then(|| low_of(x, b, third, i, r)).flatten()
        }) {
            let _ = writeln!(t, "| the mark | {name} | A, 1 % threshold | {l} |");
        }
    }
    t.push_str(
        "\n## The named split inside thirds of the way against its usual, and of $ density\n\n",
    );
    t.push_str(TABLE);
    for (by, v) in [("way", &wide), ("density", &dense)] {
        let sorted = stats::finite_sorted(
            rows.iter()
                .enumerate()
                .filter(|(i, r)| read_day(r.day) && r.kind == 3 && ours(*i).is_some())
                .map(|(i, _)| v.get(i).copied().unwrap_or(f64::NAN)),
        );
        let cuts = (
            stats::quantile(&sorted, 1.0 / 3.0),
            stats::quantile(&sorted, 2.0 / 3.0),
        );
        for i_third in 1..=3 {
            for (name, third) in [("low third", true), ("under 1.0", false)] {
                if let Some(l) = line(rows, outs, 0, |i, r| {
                    let v = v.get(i).copied().filter(|v| v.is_finite())?;
                    (r.kind == 3 && third_of(v, cuts) == i_third)
                        .then(|| low_of(x, b, third, i, r))
                        .flatten()
                }) {
                    let _ = writeln!(t, "| {by} third {i_third} | {name} | A | {l} |");
                }
            }
        }
    }
    t.push_str("\n## The bar with other clusters (low / rest on A)\n\n| clusters | ratio [95 %] |\n|---|---|\n");
    for (name, days) in [("coin-days (the bar)", 0), ("days", 1), ("3-day blocks", 3)] {
        let mut cl: BTreeMap<String, Cell> = BTreeMap::new();
        for (i, (r, o)) in rows.iter().zip(outs).enumerate() {
            let Some(o) = o else { continue };
            if r.kind != 3 || !o.a_in {
                continue;
            }
            let Some(low) = low_of(x, b, true, i, r) else {
                continue;
            };
            let key = if days == 0 {
                format!("{}|{}", r.coin, r.day)
            } else {
                format!("{}", (r.day - FIRST).div_euclid(days))
            };
            if let Some(c) = cl.entry(key).or_default().get_mut(usize::from(!low)) {
                c.0 += 1.0;
                c.1 += f64::from(u8::from(o.a));
            }
        }
        let th = stats::thirds(&cl, Some(0));
        let _ = writeln!(
            t,
            "| {name} ({}) | {:.2} [{:.2} .. {:.2}] |",
            cl.len(),
            th.ratio,
            th.ratio_band.0,
            th.ratio_band.1
        );
    }
    t
}

/// A mark and its borders.
struct Split<'a> {
    x: &'a [f64],
    b: &'a Borders,
}

/// The two lines of one set: the low third, and under 1.0.
fn put(
    t: &mut String,
    (rows, outs): (&[Row], &[Option<After>]),
    name: &str,
    outcome: &str,
    s: &Split<'_>,
    kind: u8,
    keep: &dyn Fn(usize, &Row) -> bool,
) -> Result<()> {
    for (split, third) in [("low third", true), ("under 1.0", false)] {
        if let Some(l) = line(rows, outs, u8::from(outcome == "B"), |i, r| {
            (r.kind == kind && keep(i, r))
                .then(|| low_of(s.x, s.b, third, i, r))
                .flatten()
        }) {
            writeln!(t, "| {name} | {split} | {outcome} | {l} |")?;
        }
    }
    Ok(())
}

fn third_of(v: f64, b: (f64, f64)) -> usize {
    1 + usize::from(v > b.0) + usize::from(v > b.1)
}

/// The reading: the bar, the rows beside it and live's lots.
pub fn run_read(
    rows_tsv: &Path,
    lots_tsv: &Path,
    ticks: Option<&Path>,
    out: &Path,
    threads: usize,
) -> Result<()> {
    let rows = read_rows(rows_tsv)?;
    let outs = outcomes(&rows, ticks, |r| read_day(r.day), threads)?;
    let h = [History::of_rows(&rows, 0), History::of_rows(&rows, 1)];
    let form = |f: Form| {
        let x = marks_of(&rows, h.get(f.clock).unwrap_or(&h[0]), f);
        let b = borders(&rows, &x);
        (x, b)
    };
    let (x, b) = form(NAMED);
    let mut t = String::from("# H-594 reading: days 1 October - 18 December 2026 without 1 - 10 November; bands by coin-days\n\nThe mark: the span's $ over the median of the coin's own of the 24 h before (3 and more moments of the same kind). Low third by the borders of 1 - 10 November (kind and step class); under 1.0 beside. A: in flight after a fill (fills, not refused). B: a quarter on within 1 s.\n\n## The bar and the named rows\n\n");
    t.push_str(TABLE);
    let top = {
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for r in rows.iter().filter(|r| read_day(r.day) && r.kind == 3) {
            *n.entry(&r.coin).or_default() += 1;
        }
        n.into_iter()
            .max_by_key(|x| x.1)
            .map(|x| x.0.to_string())
            .unwrap_or_default()
    };
    // thirds of the $ and way over the days read
    let cut = |f: &dyn Fn(&Row) -> f64| {
        let v = stats::finite_sorted(
            rows.iter()
                .filter(|r| read_day(r.day) && r.kind == 3)
                .map(f),
        );
        (
            stats::quantile(&v, 1.0 / 3.0),
            stats::quantile(&v, 2.0 / 3.0),
        )
    };
    let (vol, way) = (cut(&|r| r.dayvol), cut(&|r| r.way));
    let count: Vec<usize> = rows
        .iter()
        .map(|r| h[0].before(&r.coin, r.kind, r.ts, DAY_MS).0)
        .collect();
    type Set<'a> = (String, u8, Box<dyn Fn(usize, &Row) -> bool + 'a>);
    let mut sets: Vec<Set<'_>> = vec![
        (
            "third of the way, all (the bar)".into(),
            3,
            Box::new(|_, _: &Row| true),
        ),
        ("live's moments, all".into(), 2, Box::new(|_, _: &Row| true)),
    ];
    for kind in [3_u8, 2] {
        let k = if kind == 3 { "3rd" } else { "live's" };
        macro_rules! add {
            ($n:expr, $f:expr) => {
                sets.push((format!("{k}: {}", $n), kind, Box::new($f)))
            };
        }
        add!("fine step", |_, r: &Row| fine(r.step));
        add!("coarse step", |_, r: &Row| !fine(r.step));
        add!("long", |_, r: &Row| r.d < 0);
        add!("short", |_, r: &Row| r.d > 0);
        add!("October", |_, r: &Row| r.day < 20_758);
        add!("11 - 30 November", |_, r: &Row| (20_768..20_788)
            .contains(&r.day));
        add!("December", |_, r: &Row| r.day >= 20_788);
        if kind == 3 {
            add!(format!("without the top coin {top}"), |_, r: &Row| r.coin
                != top);
            add!("without the evening of 23.10", |_, r: &Row| r.ts
                < EVENING.0
                || r.ts > EVENING.1);
            add!("book inside the stick", |_, r: &Row| r.inside[0]);
            add!("book from before the stick", |_, r: &Row| !r.inside[0]);
            for i in 1..=3 {
                add!(
                    format!("day $ third {i} (coin's 24 h)"),
                    move |_, r: &Row| third_of(r.dayvol, vol) == i
                );
                add!(format!("way third {i}"), move |_, r: &Row| third_of(
                    r.way, way
                ) == i);
            }
            for (n, lo, hi) in [
                ("00-06", 0, 6),
                ("06-12", 6, 12),
                ("12-18", 12, 18),
                ("18-24", 18, 24),
            ] {
                add!(format!("hours {n} UTC"), move |_, r: &Row| {
                    let h = r.ts.div_euclid(HOUR_MS).rem_euclid(24);
                    h >= lo && h < hi
                });
            }
            for (n, lo, hi) in [
                ("3 - 4", 3, 5),
                ("5 - 9", 5, 10),
                ("10 and more", 10, usize::MAX),
            ] {
                let count = &count;
                add!(format!("earlier moments {n}"), move |i: usize, _: &Row| {
                    count.get(i).is_some_and(|c| *c >= lo && *c < hi)
                });
            }
        }
    }
    let ctx = (rows.as_slice(), outs.as_slice());
    let named = Split { x: &x, b: &b };
    for (name, kind, keep) in sets.iter().take(2) {
        for outcome in ["A", "B"] {
            put(&mut t, ctx, name, outcome, &named, *kind, keep)?;
        }
    }
    t.push_str("\n## Strata\n\n");
    t.push_str(TABLE);
    for (name, kind, keep) in sets.iter().skip(2) {
        put(&mut t, ctx, name, "A", &named, *kind, keep)?;
    }
    t.push_str("\n## Other forms of the mark (all moments of the kind)\n\n");
    t.push_str(TABLE);
    for (n, f) in [
        ("history of 2 and more", Form { least: 2, ..NAMED }),
        ("history of 5 and more", Form { least: 5, ..NAMED }),
        (
            "history of 7 days",
            Form {
                window: 7 * DAY_MS,
                ..NAMED
            },
        ),
        ("book by the exchange's clock", Form { clock: 1, ..NAMED }),
    ] {
        let (x2, b2) = form(f);
        let split = Split { x: &x2, b: &b2 };
        for kind in [3_u8, 2] {
            let name = format!(
                "{n}, {}",
                if kind == 3 {
                    "third of the way"
                } else {
                    "live's"
                }
            );
            for outcome in ["A", "B"] {
                put(&mut t, ctx, &name, outcome, &split, kind, &|_, _| true)?;
            }
        }
    }
    // controls: the span's $ alone, and the coin's usual alone
    let alone: Vec<f64> = rows.iter().map(|r| r.usd[0]).collect();
    let usual: Vec<f64> = rows
        .iter()
        .map(|r| h[0].before(&r.coin, r.kind, r.ts, DAY_MS))
        .map(|(n, m)| if n >= 3 { m } else { f64::NAN })
        .collect();
    let over_day: Vec<f64> = rows.iter().map(|r| r.usd[0] / r.dayvol).collect();
    t.push_str("\n## Controls (A, third of the way; low third cut on these days themselves)\n\n");
    t.push_str(TABLE);
    for (n, v) in [
        ("the span's $ alone", &alone),
        ("the coin's usual span $ alone", &usual),
        ("the span's $ over the coin's 24 h $", &over_day),
        ("the mark itself, borders of these days", &x),
    ] {
        let s = stats::finite_sorted(
            rows.iter()
                .zip(v)
                .filter(|(r, _)| read_day(r.day) && r.kind == 3)
                .map(|(_, v)| *v),
        );
        let lo = stats::quantile(&s, 1.0 / 3.0);
        if let Some(l) = line(&rows, &outs, 0, |i, r| {
            (r.kind == 3)
                .then(|| v.get(i).filter(|v| v.is_finite()).map(|v| *v <= lo))
                .flatten()
        }) {
            writeln!(t, "| {n} | low third | A | {l} |")?;
        }
    }
    // inside one coin-day: the one that flew has the smaller mark
    let mut by: BTreeMap<String, Vec<(f64, bool)>> = BTreeMap::new();
    for (i, (r, o)) in rows.iter().zip(&outs).enumerate() {
        let Some(o) = o else { continue };
        if r.kind == 3 && o.a_in && x.get(i).is_some_and(|v| v.is_finite()) {
            by.entry(format!("{}|{}", r.coin, r.day))
                .or_default()
                .push((x.get(i).copied().unwrap_or(f64::NAN), o.a));
        }
    }
    let (mut won, mut pairs) = (0.0, 0.0);
    for v in by.values() {
        for (a, fly) in v {
            for (b, other) in v {
                if *fly && !*other {
                    pairs += 1.0;
                    won += if a < b {
                        1.0
                    } else if a > b {
                        0.0
                    } else {
                        0.5
                    };
                }
            }
        }
    }
    writeln!(t, "\nInside one coin-day, of 100 pairs the one that flew has the smaller mark: {:.1} ({pairs:.0} pairs).", 100.0 * won / pairs)?;
    let none = rows
        .iter()
        .zip(&x)
        .filter(|(r, x)| read_day(r.day) && r.kind == 3 && !x.is_finite())
        .count();
    let nohist = rows
        .iter()
        .zip(&count)
        .filter(|(r, c)| read_day(r.day) && r.kind == 3 && **c == 0)
        .count();
    let under3 = rows
        .iter()
        .zip(&count)
        .filter(|(r, c)| read_day(r.day) && r.kind == 3 && **c < 3)
        .count();
    let total = rows
        .iter()
        .filter(|r| read_day(r.day) && r.kind == 3)
        .count();
    writeln!(t, "Third-of-way moments {total}: {none} without a mark ({under3} with fewer than 3 earlier, {nohist} with none).")?;
    t.push_str(&on_lots(lots_tsv, &rows, ticks, &b, threads)?);
    std::fs::write(out.join("thin-attack.md"), attack(&rows, &outs, &x, &b))?;
    std::fs::write(out.join("thin-read.md"), t)?;
    Ok(())
}

#[derive(Clone)]
struct Lot {
    grid: String,
    coin: String,
    month: String,
    fine: bool,
    /// the stop over the median of the coin's own live moments' stops
    wide: f64,
    t_fill: i64,
    t_out: i64,
    usd: f64,
    net: f64,
    dead100: bool,
    dead1s: bool,
    /// the mark against the coin's live moments; NaN = none
    x: f64,
    x_e: f64,
}

/// `$` of a grid's lots taken in the order of the fills while they fit one 500 $ deposit, and the deepest fall by the exits.
fn account(lots: &[&Lot], size: &dyn Fn(&Lot) -> f64) -> (usize, f64, f64) {
    let mut order: Vec<&&Lot> = lots.iter().collect();
    order.sort_by_key(|l| l.t_fill);
    let mut open: Vec<(i64, f64)> = Vec::new();
    let mut taken: Vec<(i64, f64)> = Vec::new();
    for l in order {
        let usd = l.usd * size(l);
        if usd <= 0.0 {
            continue;
        }
        open.retain(|o| o.0 > l.t_fill);
        if open.iter().map(|o| o.1).sum::<f64>() + usd > DEPOSIT + 1e-9 {
            continue;
        }
        open.push((l.t_out, usd));
        taken.push((l.t_out, usd * l.net));
    }
    taken.sort_by_key(|x| x.0);
    let (mut sum, mut peak, mut fall) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (_, v) in &taken {
        sum += v;
        peak = peak.max(sum);
        fall = fall.max(peak - sum);
    }
    (taken.len(), sum, fall)
}

fn on_lots(
    lots_tsv: &Path,
    rows: &[Row],
    ticks: Option<&Path>,
    b: &Borders,
    threads: usize,
) -> Result<String> {
    let (head, lines) = tsv::open(lots_tsv)?;
    let at = tsv::places(
        &head,
        [
            "grid", "coin", "d", "t_send", "t_gone", "fine", "usd", "net", "price", "stop",
            "usd_r", "usd_e", "t_out",
        ],
    )?;
    let mut raw = Vec::new();
    for line in lines {
        let line = line?;
        let f: [&str; 13] = tsv::fields(&line, &at)?;
        let [grid, coin, d, t_send, t_gone, fine, usd, net, price, stop, ur, ue, t_out] = f;
        raw.push((
            Order {
                grid: grid.to_string(),
                month: String::new(),
                coin: coin.to_string(),
                d: d.parse()?,
                t_send: t_send.parse()?,
                t_gone: t_gone.parse()?,
                price: price.parse()?,
                fine: fine == "1",
                filled: true,
                usd: usd.parse()?,
                stop: stop.parse()?,
                net: net.parse()?,
            },
            [ur.parse::<f64>()?, ue.parse::<f64>()?],
            t_out.parse::<i64>()?,
        ));
    }
    let root = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, (o, _, _)) in raw.iter().enumerate() {
        by.entry(&o.coin).or_default().push(i);
    }
    let jobs: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let dead = spread(&jobs, threads, |(coin, ix)| {
        let mut ix = ix.clone();
        ix.sort_by_key(|&i| raw.get(i).map_or(0, |r| r.0.t_send));
        let mut tape = CoinTape::new(&root, coin);
        Ok(ix
            .into_iter()
            .filter_map(|i| {
                let (o, _, _) = raw.get(i)?;
                let p = data::tape(
                    &mut tape,
                    o.t_send - 1_000,
                    o.t_gone.max(o.t_send + 5_004) + 1_001,
                );
                let (_, a, b) = live::fill_and_dead(o, &p);
                Some((i, (a, b)))
            })
            .collect::<Vec<_>>())
    })?;
    let dead: HashMap<usize, (bool, bool)> = dead.into_iter().flatten().collect();
    let live_h = [History::of_rows(rows, 0), History::of_rows(rows, 1)];
    let stops = History::new(rows.iter().map(|r| {
        (
            r.coin.as_str(),
            r.kind,
            r.ts,
            fresh::stop_frac(r.ref_p, r.ext),
        )
    }));
    let lots: Vec<Lot> = raw
        .iter()
        .enumerate()
        .map(|(i, (o, usd, t_out))| {
            let x = |c: usize| {
                let (n, m) = live_h
                    .get(c)
                    .map_or((0, f64::NAN), |h| h.before(&o.coin, 2, o.t_send, DAY_MS));
                let u = usd.get(c).copied().unwrap_or(f64::NAN);
                if n >= 3 && m > 0.0 {
                    u / m
                } else {
                    f64::NAN
                }
            };
            let (dead100, dead1s) = dead.get(&i).copied().unwrap_or((false, false));
            Lot {
                grid: o.grid.clone(),
                coin: o.coin.clone(),
                month: month_of(o.t_gone),
                fine: o.fine,
                wide: {
                    let (n, m) = stops.before(&o.coin, 2, o.t_send, DAY_MS);
                    if n >= 3 && m > 0.0 {
                        o.stop / m
                    } else {
                        f64::NAN
                    }
                },
                t_fill: o.t_gone,
                t_out: *t_out,
                usd: o.usd,
                net: o.net,
                dead100,
                dead1s,
                x: x(0),
                x_e: x(1),
            }
        })
        .collect();
    let thin = |l: &Lot, third: bool, clock: usize| -> Option<bool> {
        let v = if clock == 0 { l.x } else { l.x_e };
        if !v.is_finite() {
            return None;
        }
        if third {
            let &(lo, _) = b.get(&(2, l.fine))?;
            Some(v <= lo)
        } else {
            Some(v < 1.0)
        }
    };
    let mut t = String::from("\n## Live's own filled lots on these days (cell 1504; a grid = four / 4; R = $ / 5; borders of live's moments of 1 - 10 November)\n\n| lots | split | side | lots a grid | R a lot | $ a grid | stopped within 0.1 s, of 100 | within 1 s, of 100 |\n|---|---|---|---|---|---|---|---|\n");
    let sets: [(&str, bool); 2] = [
        ("fine step (live's filter)", true),
        ("every contract", false),
    ];
    let splits: [(&str, bool, usize); 3] = [
        ("low third", true, 0),
        ("under 1.0", false, 0),
        ("under 1.0, exchange clock", false, 1),
    ];
    for (sn, only_fine) in sets {
        for (pn, third, clock) in splits {
            for (side, want) in [
                ("thin", Some(true)),
                ("rest", Some(false)),
                ("no mark", None),
            ] {
                let v: Vec<&Lot> = lots
                    .iter()
                    .filter(|l| (!only_fine || l.fine) && thin(l, third, clock) == want)
                    .collect();
                if v.is_empty() {
                    continue;
                }
                let n = f64_from_usize(v.len());
                let usd: f64 = v.iter().map(|l| l.usd * l.net).sum();
                writeln!(
                    t,
                    "| {sn} | {pn} | {side} | {:.1} | {:+.3} | {:+.1} | {:.0} | {:.0} |",
                    n / 4.0,
                    usd / RISK / n,
                    usd / 4.0,
                    100.0 * f64_from_usize(v.iter().filter(|l| l.dead100).count()) / n,
                    100.0 * f64_from_usize(v.iter().filter(|l| l.dead1s).count()) / n
                )?;
            }
        }
    }
    t.push_str("\n## One 500 $ deposit (a grid = mean of four; a fill that does not fit is not taken; fall = the deepest by the exits)\n\n| lots | split | rule | taken a grid | $ a grid | % of 500 | fall $ | fall % |\n|---|---|---|---|---|---|---|---|\n");
    let mut grids: Vec<&str> = lots.iter().map(|l| l.grid.as_str()).collect();
    grids.sort_unstable();
    grids.dedup();
    for (sn, only_fine) in sets {
        for (ev, without) in [("", false), (" without the 23.10 evening", true)] {
            for (pn, third, clock) in splits {
                for (rule, thin_size) in [
                    ("live", 1.0),
                    ("half on the thin side", 0.5),
                    ("skip the thin side", 0.0),
                ] {
                    let (mut n, mut usd, mut fall) = (0, 0.0, 0.0);
                    for g in &grids {
                        let v: Vec<&Lot> = lots
                            .iter()
                            .filter(|l| {
                                l.grid == *g
                                    && (!only_fine || l.fine)
                                    && !(without && l.t_fill >= EVENING.0 && l.t_fill <= EVENING.1)
                            })
                            .collect();
                        let size = |l: &Lot| {
                            if thin(l, third, clock) == Some(true) {
                                thin_size
                            } else {
                                1.0
                            }
                        };
                        let (k, u, f) = account(&v, &size);
                        n += k;
                        usd += u;
                        fall += f;
                    }
                    let g = f64_from_usize(grids.len());
                    writeln!(
                        t,
                        "| {sn}{ev} | {pn} | {rule} | {:.1} | {:+.0} | {:+.0} | {:.0} | {:.1} |",
                        f64_from_usize(n) / g,
                        usd / g,
                        usd / g / DEPOSIT * 100.0,
                        fall / g,
                        fall / g / DEPOSIT * 100.0
                    )?;
                }
            }
        }
    }
    t.push_str(&lots_attack(&lots, &thin));
    Ok(t)
}

fn month_of(t: i64) -> String {
    let d = t.div_euclid(DAY_MS);
    if d < 20_758 {
        "October"
    } else if d < 20_788 {
        "November"
    } else {
        "December"
    }
    .to_string()
}

/// R a lot of the thin side less the rest's, with its 95 % band by coin-days.
fn r_difference(v: &[(&Lot, bool)]) -> (f64, f64, f64) {
    let mut by: BTreeMap<(&str, i64), [f64; 4]> = BTreeMap::new();
    for (l, thin) in v {
        let [n_thin, n_rest, r_thin, r_rest] = by
            .entry((l.coin.as_str(), l.t_fill.div_euclid(DAY_MS)))
            .or_default();
        let (n, r) = if *thin {
            (n_thin, r_thin)
        } else {
            (n_rest, r_rest)
        };
        *n += 1.0;
        *r += l.usd * l.net / RISK;
    }
    let cells: Vec<[f64; 4]> = by.into_values().collect();
    let diff = |s: [f64; 4]| s[2] / s[0] - s[3] / s[1];
    let sum = |it: &mut dyn Iterator<Item = [f64; 4]>| {
        it.fold([0.0; 4], |mut a, c| {
            for (a, c) in a.iter_mut().zip(c) {
                *a += c;
            }
            a
        })
    };
    let point = diff(sum(&mut cells.iter().copied()));
    let mut draws = stats::Draws::new();
    let got = stats::finite_sorted((0..2_000).map(|_| {
        diff(sum(&mut (0..cells.len()).filter_map(|_| {
            cells.get(draws.below(cells.len())).copied()
        })))
    }));
    (
        point,
        stats::quantile(&got, 0.025),
        stats::quantile(&got, 0.975),
    )
}

fn lots_attack(lots: &[Lot], thin: &dyn Fn(&Lot, bool, usize) -> Option<bool>) -> String {
    let mut t = String::from("\n## The lots' split attacked (R a lot, thin less rest, with a mark only; bands by coin-days)\n\n| lots | split | set | thin: lots a grid, R a lot | rest: lots a grid, R a lot | difference [95 %] |\n|---|---|---|---|---|---|\n");
    let top = |v: &[(&Lot, bool)]| {
        let mut n: BTreeMap<&str, f64> = BTreeMap::new();
        for (l, _) in v {
            *n.entry(l.coin.as_str()).or_default() += 1.0;
        }
        n.into_iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0.to_string())
            .unwrap_or_default()
    };
    for (sn, only_fine) in [("fine step", true), ("every contract", false)] {
        for (pn, third) in [("low third", true), ("under 1.0", false)] {
            let all: Vec<(&Lot, bool)> = lots
                .iter()
                .filter(|l| !only_fine || l.fine)
                .filter_map(|l| thin(l, third, 0).map(|x| (l, x)))
                .collect();
            let coin = top(&all);
            type Keep<'a> = (String, Box<dyn Fn(&Lot) -> bool + 'a>);
            let sets: Vec<Keep<'_>> = vec![
                ("all".into(), Box::new(|_: &Lot| true)),
                (
                    format!("without the top coin {coin}"),
                    Box::new(|l: &Lot| l.coin != coin),
                ),
                (
                    "without the 23.10 evening".into(),
                    Box::new(|l: &Lot| l.t_fill < EVENING.0 || l.t_fill > EVENING.1),
                ),
                ("October".into(), Box::new(|l: &Lot| l.month == "October")),
                ("November".into(), Box::new(|l: &Lot| l.month == "November")),
                ("December".into(), Box::new(|l: &Lot| l.month == "December")),
                (
                    "way under the coin's usual".into(),
                    Box::new(|l: &Lot| l.wide < 1.0),
                ),
                (
                    "way at or over the coin's usual".into(),
                    Box::new(|l: &Lot| l.wide >= 1.0),
                ),
            ];
            for (name, keep) in &sets {
                let v: Vec<(&Lot, bool)> = all.iter().filter(|x| keep(x.0)).copied().collect();
                let side = |want: bool| {
                    let s: Vec<&Lot> = v.iter().filter(|x| x.1 == want).map(|x| x.0).collect();
                    let n = f64_from_usize(s.len());
                    format!(
                        "{:.1}, {:+.3}",
                        n / 4.0,
                        s.iter().map(|l| l.usd * l.net / RISK).sum::<f64>() / n
                    )
                };
                let (d, lo, hi) = r_difference(&v);
                let _ = writeln!(
                    t,
                    "| {sn} | {pn} | {name} | {} | {} | {d:+.3} [{lo:+.3} .. {hi:+.3}] |",
                    side(true),
                    side(false)
                );
            }
        }
    }
    // the way alone, no book: smaller than the coin's usual against the rest
    t.push_str("\n## The lots by the way alone (no book: the stop under the coin's usual)\n\n| lots | side | lots a grid | R a lot | stopped within 1 s, of 100 |\n|---|---|---|---|---|\n");
    for (sn, only_fine) in [("fine step", true), ("every contract", false)] {
        for (side, want) in [("under usual", true), ("at or over", false)] {
            let v: Vec<&Lot> = lots
                .iter()
                .filter(|l| (!only_fine || l.fine) && l.wide.is_finite() && (l.wide < 1.0) == want)
                .collect();
            let n = f64_from_usize(v.len());
            let _ = writeln!(
                t,
                "| {sn} | {side} | {:.1} | {:+.3} | {:.0} |",
                n / 4.0,
                v.iter().map(|l| l.usd * l.net / RISK).sum::<f64>() / n,
                100.0 * f64_from_usize(v.iter().filter(|l| l.dead1s).count()) / n
            );
        }
    }
    t
}

/// The exit ms of the live orders (the orders file's own column).
fn exits(orders: &Path) -> Result<HashMap<(String, String, i64, i64), i64>> {
    let (head, lines) = tsv::open(orders)?;
    let at = tsv::places(&head, ["grid", "coin", "sd", "t_send", "t_out"])?;
    let mut out = HashMap::new();
    for l in lines {
        let l = l?;
        let [grid, coin, sd, t_send, t_out] = tsv::fields(&l, &at)?;
        out.insert(
            (
                grid.to_string(),
                coin.to_string(),
                -sd.parse::<i64>()?,
                t_send.parse()?,
            ),
            t_out.parse()?,
        );
    }
    Ok(out)
}
