//! TK-1125 / H-544, H-545, part A: the mark's printed row as an event (`alpha-look markevent`; page `kb/task/TK-1125/mark-event-draft.md`).
//! One pass a coin: the foretold rows of `told.rs`, one record a row (every printed or foretold move of 0.3 % and more, the empty clock
//! 500 ms later, the zero's seconds), the tape read once a coin-day. Printed without `--results`: counts, the gate, the $ on the tape, the
//! spread of the zero and three rows by hand — no price move of any group.

// a study reader, as `lagtake`: indexes come from column lookups, partition points and loops over the same vectors
#![allow(clippy::indexing_slicing)]

pub mod anatomy;
mod blind;
pub mod fade;
mod lots;
mod record;
mod results;
pub mod rows;
mod stats;

use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, Context, Result};
use record::{col, names, Around, Blow, Day, EMPTY, FORETOLD, NO_NEXT, PRINTED, ZERO};
use rows::{Mark, Told, BIG};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};

pub const DAY_MS: i64 = 86_400_000;
pub const HOUR_MS: i64 = 3_600_000;
/// 1 October 2026
pub const FIRST_DAY: i64 = 20_727;
/// 18 December 2026: no later day of the tape is read.
pub const LAST_DAY: i64 = 20_805;
const DROPPED: &str = "LYNUSDT";
/// A contract that left was settled at 09:00 UTC (`beforewall/held.rs`).
const SETTLE_MS: i64 = 9 * HOUR_MS;
const SETTLE_SLACK_MS: i64 = 300_000;
const CLOSING_MS: i64 = 1_800_000;

#[allow(clippy::cast_precision_loss)]
pub fn f(x: i64) -> f64 {
    x as f64
}

#[allow(clippy::cast_precision_loss)]
pub fn n(x: usize) -> f64 {
    x as f64
}

pub fn date(d: i64) -> String {
    chrono::DateTime::from_timestamp_millis(d * DAY_MS)
        .map_or_else(String::new, |t| t.format("%Y-%m-%d").to_string())
}

pub struct Args {
    pub marks: PathBuf,
    pub tape: PathBuf,
    pub blows: PathBuf,
    pub store: PathBuf,
    /// the directory with `p0` … `p750` of the stored lots of cell 3404 (`rr-lots.tsv`)
    pub lots: PathBuf,
    /// the lots of the fine step alone (`lots.tsv` of the site's reader)
    pub fine: PathBuf,
    pub out: PathBuf,
    /// where the event table goes
    pub table: PathBuf,
    /// only these days (UTC), empty = all
    pub days: Vec<String>,
    pub results: bool,
    pub threads: usize,
}

/// One record of the table.
pub struct Row {
    pub coin: u16,
    pub flags: u16,
    pub s: i64,
    pub pt: i64,
    pub v: Vec<f32>,
}

impl Row {
    pub fn get(&self, c: usize) -> f64 {
        self.v.get(c).copied().map_or(f64::NAN, f64::from)
    }
    pub fn day(&self) -> i64 {
        self.s.div_euclid(DAY_MS)
    }
}

/// The gate's counts of one coin: the foretold rows before any cut.
#[derive(Clone, Copy)]
pub struct Gated {
    pub foretold: f64,
    pub moved: f64,
    pub first: bool,
    pub day: i64,
    /// foretold the way of the row before, the capped one (`back.rs`)
    pub on: bool,
}

#[derive(Default)]
struct Got {
    rows: Vec<Row>,
    gate: Vec<(u16, Gated)>,
    lost_far: usize,
    /// rows of `BIG` and more cut before a delisting
    closing: usize,
    gone: Vec<(u16, i64)>,
    lots: Vec<lots::Lot>,
}

/// The moment a contract left, by the end of its tape at 09:00 UTC.
fn gone(tape_dir: &Path, coin: &str) -> Option<i64> {
    let dir = tape_dir.join(coin);
    let mut days = BTreeSet::new();
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let name = e.file_name().into_string().ok()?;
        if let Some(d) = name
            .strip_suffix(".tk")
            .and_then(|x| x.get(x.len().checked_sub(10)?..))
        {
            days.insert(d.to_string());
        }
    }
    let last = days.iter().next_back()?.clone();
    if last > date(LAST_DAY) {
        return None;
    }
    let d = chrono::NaiveDate::parse_from_str(&last, "%Y-%m-%d")
        .ok()?
        .and_hms_opt(0, 0, 0)?
        .and_utc()
        .timestamp_millis()
        / DAY_MS;
    let mut tape = CoinTape::with_last_day(tape_dir, coin, LAST_DAY);
    let sl = tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
    let t = *sl.t.last()?;
    ((t - d * DAY_MS - SETTLE_MS).abs() <= SETTLE_SLACK_MS).then_some(d * DAY_MS + SETTLE_MS)
}

struct Ctx<'a> {
    a: &'a Args,
    days: HashSet<i64>,
    blows: HashMap<String, Vec<(f64, i64, f64, f64)>>,
    lots: HashMap<String, Vec<lots::Raw>>,
    names: Vec<String>,
}

impl Ctx<'_> {
    fn open(&self, d: i64) -> bool {
        (FIRST_DAY..=LAST_DAY).contains(&d) && (self.days.is_empty() || self.days.contains(&d))
    }
}

/// The rows `j - 2 .. j + 1` of the store around row `j`.
fn around(v: &[Mark], told: &[Told], j: usize) -> Option<Around> {
    let (p, x) = (*v.get(j.checked_sub(1)?)?, *v.get(j)?);
    Some(Around {
        before: j.checked_sub(2).and_then(|i| v.get(i)).copied(),
        p,
        x,
        told: *told.get(j)?,
        next: v.get(j + 1).copied().zip(told.get(j + 1).copied()),
    })
}

fn coin_pass(c: &Ctx<'_>, index: u16, coin: &str) -> Result<Got> {
    let v = rows::load(&c.a.marks, coin)?;
    let told = rows::told(&v);
    let mut got = Got::default();
    if let Some(raw) = c.lots.get(coin) {
        got.lots = lots::mark(raw, &v, &told);
    }
    let left = gone(&c.a.tape, coin);
    if let Some(t) = left {
        got.gone.push((index, t));
    }
    let mut want: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    let mut prev_run = 0;
    for (j, t) in told.iter().enumerate() {
        let Some(m) = v.get(j) else { break };
        if t.lost_far {
            got.lost_far += 1;
        }
        if t.reset {
            prev_run = 0;
            continue;
        }
        let fore = t.foretold.abs() >= BIG;
        // the critic's own count: every day of the store, no cut
        if fore {
            got.gate.push((
                index,
                Gated {
                    foretold: t.foretold,
                    moved: t.moved,
                    first: prev_run == 0,
                    day: m.t.div_euclid(DAY_MS),
                    on: j
                        .checked_sub(1)
                        .and_then(|i| told.get(i))
                        .is_some_and(|b| b.moved * t.foretold > 0.0),
                },
            ));
        }
        prev_run = t.run;
        if !(fore || t.moved.abs() >= BIG) || !c.open(m.t.div_euclid(DAY_MS)) {
            continue;
        }
        if left.is_some_and(|g| (g - CLOSING_MS..=g + SETTLE_SLACK_MS).contains(&m.t)) {
            got.closing += 1;
            continue;
        }
        want.entry(m.t.div_euclid(DAY_MS)).or_default().push(j);
    }
    let list = c.blows.get(coin).map_or(&[][..], Vec::as_slice);
    let mut tape = CoinTape::with_last_day(&c.a.tape, coin, LAST_DAY);
    let n_cols = c.names.len();
    for (&d, js) in &want {
        let Some(day) = Day::load(&mut tape, d, LAST_DAY) else {
            continue;
        };
        let blows: Vec<Blow> = list
            .iter()
            .filter(|b| (d * DAY_MS - 200_000..(d + 1) * DAY_MS).contains(&b.1))
            .map(|&(sd, t0, reference, ext)| {
                let (one, five) = day.blow_marks(t0, -sd);
                Blow {
                    sd,
                    t0,
                    pct: (ext / reference - 1.0).abs() * 100.0,
                    one,
                    five,
                }
            })
            .collect();
        // the zero: the seconds of the blows' minutes that hold a foretold row, the same side
        let mut zero: BTreeSet<(usize, i8)> = BTreeSet::new();
        for &j in js {
            let Some(a) = around(&v, &told, j) else {
                continue;
            };
            let fore = a.told.foretold.abs() >= BIG;
            let dir = if fore { a.told.foretold } else { a.told.moved }.signum();
            let mut flags = 0;
            if fore {
                flags |= FORETOLD;
            }
            if a.told.moved.abs() >= BIG {
                flags |= PRINTED;
            }
            if a.next.is_none_or(|(_, t)| t.reset) {
                flags |= NO_NEXT;
            }
            for (shift, clock) in [(0, 0), (500, EMPTY)] {
                got.rows.push(Row {
                    coin: index,
                    flags: flags | clock,
                    s: a.x.t + shift,
                    pt: a.p.t + shift,
                    v: record::record(&day, &a, &blows, dir, shift, n_cols),
                });
            }
            if !fore {
                continue;
            }
            for b in blows
                .iter()
                .filter(|b| (b.t0..=b.t0 + 60_000).contains(&a.x.t))
            {
                let lo = v.partition_point(|m| m.t < b.t0);
                let hi = v.partition_point(|m| m.t <= b.t0 + 60_000);
                for k in lo..hi {
                    if told
                        .get(k)
                        .is_some_and(|t| !t.reset && t.foretold.abs() < BIG)
                    {
                        zero.insert((k, if dir > 0.0 { 1 } else { -1 }));
                    }
                }
            }
        }
        for (k, side) in zero {
            let Some(a) = around(&v, &told, k) else {
                continue;
            };
            if a.x.t.div_euclid(DAY_MS) != d
                || left.is_some_and(|g| (g - CLOSING_MS..=g + SETTLE_SLACK_MS).contains(&a.x.t))
            {
                continue;
            }
            got.rows.push(Row {
                coin: index,
                flags: ZERO,
                s: a.x.t,
                pt: a.p.t,
                v: record::record(&day, &a, &blows, f64::from(side), 0, n_cols),
            });
        }
    }
    book(c, coin, &mut got.rows)?;
    Ok(got)
}

/// The best levels where the stored books hold the moment: at our arrival on a foretold row, and at the arrival of test 2.
fn book(c: &Ctx<'_>, coin: &str, rows: &mut [Row]) -> Result<()> {
    if !c.a.store.join(coin).is_dir() {
        return Ok(());
    }
    let at = |name: &str| col(&c.names, name);
    let five = at("in_blow5");
    let mut asks: BTreeMap<i64, Vec<(i64, usize, usize)>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if r.flags & (ZERO | EMPTY) != 0 {
            continue;
        }
        let mut ask = |t: i64, first: usize| {
            asks.entry(t.div_euclid(HOUR_MS))
                .or_default()
                .push((t, i, first));
        };
        if r.flags & FORETOLD != 0 {
            ask(r.pt + record::KNOWN_MS + record::FLIGHT_MS, at("ask_usd"));
        }
        if r.flags & PRINTED != 0 && r.get(five) > 0.0 {
            ask(
                r.s + record::AFTER_MS + record::FLIGHT_MS,
                at("after_ask_usd"),
            );
        }
    }
    for (hour, mut list) in asks {
        let path = store::path(&c.a.store, coin, hour)?;
        if !path.is_file() {
            continue;
        }
        let file = Stored::open(&path)?;
        list.retain(|x| store::covered(&file.cover, x.0));
        list.sort_unstable();
        let times: Vec<i64> = list.iter().map(|x| x.0).collect();
        if times.is_empty() {
            continue;
        }
        let answers = file.answer(&times)?;
        let levels: Vec<LevelAsk> = answers
            .iter()
            .flat_map(|a| {
                let (bid, ask) = a.book.map_or((0.0, 0.0), |b| (b.bid, b.ask));
                [
                    LevelAsk {
                        t: a.t,
                        price: ask,
                        bid: false,
                    },
                    LevelAsk {
                        t: a.t,
                        price: bid,
                        bid: true,
                    },
                ]
            })
            .collect();
        let usd = file.level_usd(&levels)?;
        for ((x, a), pair) in list.iter().zip(&answers).zip(usd.chunks_exact(2)) {
            let Some(b) = a.book else { continue };
            let values = [
                pair[0].unwrap_or(f64::NAN),
                pair[1].unwrap_or(f64::NAN),
                b.a[0],
                b.b[0],
            ];
            if let Some(row) = rows.get_mut(x.1) {
                for (k, value) in values.into_iter().enumerate() {
                    if let Some(slot) = row.v.get_mut(x.2 + k) {
                        #[allow(clippy::cast_possible_truncation)]
                        let small = value as f32;
                        *slot = small;
                    }
                }
            }
        }
    }
    Ok(())
}

/// coin → (our side, t0, reference, extreme)
type Blows = HashMap<String, Vec<(f64, i64, f64, f64)>>;

/// The blows of the list.
fn read_blows(path: &Path) -> Result<Blows> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out: Blows = HashMap::new();
    for line in text.lines().skip(1) {
        let p: Vec<&str> = line.split('\t').collect();
        let [coin, sd, t0, reference, ext, status, ..] = p[..] else {
            continue;
        };
        if status != "ok" {
            continue;
        }
        out.entry(coin.into()).or_default().push((
            sd.parse()?,
            t0.parse()?,
            reference.parse()?,
            ext.parse()?,
        ));
    }
    for v in out.values_mut() {
        v.sort_by_key(|x| x.1);
        v.dedup_by(|a, b| a.1 == b.1 && (a.0 - b.0).abs() < 0.5);
    }
    Ok(out)
}

fn write_table(dir: &Path, names: &[String], coins: &[String], rows: &[Row]) -> Result<u64> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(
        dir.join("columns.txt"),
        format!(
            "record: u16 coin, u16 flags (1 empty clock, 2 zero, 4 foretold, 8 printed, 16 no next row), i64 S, i64 p.t, {} x f32; little endian, zstd\n{}\n",
            names.len(),
            names.join("\n")
        ),
    )?;
    std::fs::write(dir.join("coins.txt"), coins.join("\n") + "\n")?;
    let path = dir.join("events.bin.zst");
    let mut z = zstd::Encoder::new(std::fs::File::create(&path)?, 3)?;
    for r in rows {
        let mut b = Vec::with_capacity(20 + 4 * r.v.len());
        b.extend_from_slice(&r.coin.to_le_bytes());
        b.extend_from_slice(&r.flags.to_le_bytes());
        b.extend_from_slice(&r.s.to_le_bytes());
        b.extend_from_slice(&r.pt.to_le_bytes());
        for x in &r.v {
            b.extend_from_slice(&x.to_le_bytes());
        }
        z.write_all(&b)?;
    }
    z.finish()?;
    Ok(std::fs::metadata(path)?.len())
}

pub fn run(a: &Args) -> Result<String> {
    let mut days = HashSet::new();
    for d in &a.days {
        let day = chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d")?
            .and_hms_opt(0, 0, 0)
            .context("midnight")?
            .and_utc()
            .timestamp_millis()
            / DAY_MS;
        days.insert(day);
    }
    let mut coins: Vec<String> = std::fs::read_dir(&a.marks)?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|x| x.strip_suffix(".mk").map(str::to_string))
        .filter(|x| x != DROPPED)
        .collect();
    coins.sort();
    let c = Ctx {
        a,
        days,
        blows: read_blows(&a.blows)?,
        lots: lots::read(&a.lots, &a.fine)?,
        names: names(),
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: std::sync::Mutex<Vec<(usize, Result<Got>)>> = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..a.threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let (Some(coin), Ok(index)) = (coins.get(i), u16::try_from(i)) else {
                    break;
                };
                let got = coin_pass(&c, index, coin).with_context(|| coin.clone());
                if let Ok(mut list) = done.lock() {
                    list.push((i, got));
                }
            });
        }
    });
    let mut done = done.into_inner().map_err(|_| anyhow!("a worker died"))?;
    done.sort_by_key(|x| x.0);
    anyhow::ensure!(done.len() == coins.len(), "a coin was not read");
    let mut all = Got::default();
    for (_, got) in done {
        let got = got?;
        all.rows.extend(got.rows);
        all.gate.extend(got.gate);
        all.lost_far += got.lost_far;
        all.closing += got.closing;
        all.gone.extend(got.gone);
        all.lots.extend(got.lots);
    }
    std::fs::create_dir_all(&a.out)?;
    let size = write_table(&a.table, &c.names, &coins, &all.rows)?;
    let mut text = blind::gate(&all.gate, all.lost_far);
    text += &blind::cuts(&coins, &all.gone, all.closing);
    text += &blind::counts(&c.names, &all.rows);
    text += &lots::counts(&all.lots);
    text += &blind::usd(&c.names, &all.rows);
    text += &blind::spread(&c.names, &all.rows);
    text += &blind::hand(&c.names, &coins, &all.rows, a)?;
    std::fs::write(a.out.join("blind.txt"), &text)?;
    if a.results {
        let out = results::tables(&c.names, &coins, &all.rows) + &lots::results(&all.lots);
        std::fs::write(a.out.join("results.txt"), out)?;
    }
    Ok(format!(
        "{text}table: {} rows of {} columns, {size} bytes in {}\n",
        all.rows.len(),
        c.names.len(),
        a.table.display()
    ))
}
