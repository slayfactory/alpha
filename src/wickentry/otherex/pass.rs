//! `other mark`: for every event the two print series and its marks. Binance from the tick store, Bybit from the vendor's hour files (the reader of the
//! `bybit` pass), each hour fetched and decoded once and only the events' windows kept; each minute of a window is held against Bybit's one-minute candle
//! (PS-1516). Nothing of the money is opened here.

use super::marks::{marks, Event, Marks, Series, STANDING_MS};
use super::names::{to_bybit, unit, Names};
use super::table::{get, text, write, Table};
use crate::wickentry::book::hour::{trades, TradeRow};
use crate::wickentry::book::HOUR_MS;
use crate::wickentry::bybit::candles::{self, Candles, MINUTE_MS, PAGE};
use crate::wickentry::bybit::hours::{holed, HourStat, Minute};
use crate::wickentry::bybit::reader::vendor_rows;
use crate::wickentry::bybit::vendor::Vendor;
use crate::wickentry::tape::{CoinTape, DAY_MS, ROOT};
use crate::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The reference print of a blow stands a second before the blow print.
const WINDOW_MS: i64 = 1_000;
/// The last day of the tick store that is opened (18.12.2026): the days after are not.
const LAST_DAY: i64 = 20_805;
/// Minutes before the blow held against their candles (PS-1516).
const LEAD_MIN: i64 = 5;
/// A window that reaches the last seconds of an hour reads the next hour's file too.
const TAIL_MS: i64 = 5_000;
/// Hour files asked at once: the vendor's other reader runs beside us.
const AT_ONCE: usize = 8;
/// Bybit's candles: at most 3 requests a second are allowed; we take 2, the server's address is shared with the other reader.
const CANDLE_GAP: Duration = Duration::from_millis(500);
/// «Too many visits» (retCode 10006, the venue asks to slow down) and its own «svc error» (10016): wait, ask again, give up after a few in a row.
const RATE_WAIT: Duration = Duration::from_secs(15);
const RATE_TRIES: u32 = 4;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `events.tsv` of `other events`
    #[arg(long)]
    pub events: PathBuf,
    /// PS-1513's name table: `bybit \t binance`
    #[arg(long)]
    pub names: PathBuf,
    /// the cache of Bybit's one-minute candles
    #[arg(long)]
    pub candles: PathBuf,
    /// another pass's cache of the same pages, read only: a minute it holds is not asked again
    #[arg(long)]
    pub candles_read: Option<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub tick_root: PathBuf,
    /// only these coins (Binance names)
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
    /// events whose two series are written out, for a check by hand
    #[arg(long, value_delimiter = ',')]
    pub dump: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub event: usize,
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_send: i64,
    pub ref_price: f64,
    pub extreme: f64,
    pub end: i64,
}

fn events(path: &Path) -> Result<Vec<Row>> {
    let t = Table::read(path)?;
    let [event, coin, sd, t_blow, t_send, ref_price, extreme, end] = t.places([
        "event",
        "coin",
        "sd",
        "t_blow_ms",
        "t_send_ms",
        "ref_price",
        "extreme",
        "end_ms",
    ])?;
    t.rows
        .iter()
        .map(|r| {
            Ok(Row {
                event: get(r, event)?,
                coin: text(r, coin)?.into(),
                sd: get(r, sd)?,
                t_blow: get(r, t_blow)?,
                t_send: get(r, t_send)?,
                ref_price: get(r, ref_price)?,
                extreme: get(r, extreme)?,
                end: get(r, end)?,
            })
        })
        .collect()
}

/// What the Binance tape says of one event: the reference print, the print of the extreme, the series.
struct Ours {
    ev: Event,
    bn: Series,
    /// no print at or before the reference instant, or its price is not the engine's
    bad_ref: bool,
    bad_day: bool,
}

fn binance(tape: &mut CoinTape, r: &Row) -> Option<Ours> {
    let ref_at = r.t_blow - WINDOW_MS;
    let from = ref_at - STANDING_MS - 120_000;
    let to = r.end.max(r.t_send + 2_000) + 1;
    let s = tape.slice(from, to, ref_at);
    let bn = Series::new(
        s.t.iter()
            .zip(&s.pe8)
            .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8)),
    );
    let (t_ref, price) = bn.last_at(ref_at)?;
    let t_e =
        bn.t.iter()
            .zip(&bn.p)
            .find(|(&t, &p)| t > t_ref && t <= r.t_send && same(p, r.extreme))
            .map(|(&t, _)| t)?;
    Some(Ours {
        ev: Event {
            t_ref,
            ref_price: r.ref_price,
            extreme: r.extreme,
            t_e,
            t_send: r.t_send,
            end: r.end,
        },
        bad_ref: !same(price, r.ref_price),
        bad_day: !s.ok,
        bn,
    })
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= b.abs() * 1e-9
}

/// The stretch of Bybit an event needs, whole minutes: from before the 10 minutes of the standing difference to the minute after the end.
fn stretch(r: &Row) -> (i64, i64) {
    let from = r.t_blow - WINDOW_MS - STANDING_MS - 2 * MINUTE_MS;
    let to = r.end.max(r.t_send + 2_000);
    (
        from.div_euclid(MINUTE_MS) * MINUTE_MS,
        (to.div_euclid(MINUTE_MS) + 2) * MINUTE_MS - 1,
    )
}

fn hours_of(spans: &[(i64, i64)]) -> BTreeSet<i64> {
    let mut out = BTreeSet::new();
    for &(a, b) in spans {
        out.extend(a.div_euclid(HOUR_MS)..=b.div_euclid(HOUR_MS));
        if b.rem_euclid(HOUR_MS) >= HOUR_MS - TAIL_MS {
            out.insert(b.div_euclid(HOUR_MS) + 1);
        }
    }
    out
}

fn merged(mut spans: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    spans.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn inside(spans: &[(i64, i64)], t: i64) -> bool {
    let i = spans.partition_point(|s| s.0 <= t);
    i.checked_sub(1)
        .and_then(|i| spans.get(i))
        .is_some_and(|s| t <= s.1)
}

/// The kept rows of one contract, the hours without a file, and what was asked.
struct Tape {
    rows: Vec<TradeRow>,
    no_file: BTreeSet<i64>,
    asked: u64,
}

fn bybit(vendor: &Vendor, sym: &str, spans: &[(i64, i64)]) -> Result<Tape> {
    let hours: Vec<i64> = hours_of(spans).into_iter().collect();
    let mut t = Tape {
        rows: Vec::new(),
        no_file: BTreeSet::new(),
        asked: 0,
    };
    for chunk in hours.chunks(AT_ONCE) {
        for (h, body) in vendor.files(sym, chunk)? {
            t.asked += 1;
            let Some(body) = body else {
                t.no_file.insert(h);
                continue;
            };
            let rows = trades(&body).with_context(|| format!("{sym} hour {h}"))?;
            t.rows
                .extend(rows.into_iter().filter(|r| inside(spans, r.t)));
        }
    }
    t.rows = vendor_rows(t.rows).0;
    Ok(t)
}

/// The minutes of the read stretches, by minute number.
fn minutes_of(rows: &[TradeRow]) -> BTreeMap<i64, Minute> {
    let mut out = BTreeMap::new();
    let mut at = 0;
    while let Some(first) = rows.get(at) {
        let hour = first.t.div_euclid(HOUR_MS);
        let end = at
            + rows.get(at..).map_or(0, |v| {
                v.partition_point(|r| r.t.div_euclid(HOUR_MS) == hour)
            });
        let stat = HourStat::of(rows.get(at..end).unwrap_or(&[]), &[]);
        for (i, m) in (0_i64..).zip(&stat.minutes) {
            if let Some(m) = m {
                out.insert(hour * 60 + i, *m);
            }
        }
        at = end.max(at + 1);
    }
    out
}

fn venue_busy(e: &anyhow::Error) -> bool {
    let text = format!("{e:#}");
    text.contains(r#""retCode":10006"#) || text.contains(r#""retCode":10016"#)
}

/// The first minutes of the pages another cache holds, by contract.
fn held_pages(dir: &Path) -> Result<BTreeMap<String, BTreeSet<i64>>> {
    let mut out: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for e in std::fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
        let name = e?.file_name();
        let Some((sym, at)) = name
            .to_str()
            .and_then(|n| n.strip_suffix(".tsv"))
            .and_then(|n| n.rsplit_once("-m"))
        else {
            continue;
        };
        if let Ok(at) = at.parse() {
            out.entry(sym.to_string()).or_default().insert(at);
        }
    }
    Ok(out)
}

/// Bybit's candles of the asked minutes: from the other cache where it holds them, else by pages of a fixed grid so that our own cache is met again.
struct Venue<'a> {
    dir: &'a Path,
    tmp: &'a Path,
    other: Option<(&'a Path, &'a BTreeMap<String, BTreeSet<i64>>)>,
    pages: BTreeMap<(bool, i64), Candles>,
    asked: u64,
}

impl Venue<'_> {
    fn load(&mut self, sym: &str, held: bool, start: i64) -> Result<()> {
        if self.pages.contains_key(&(held, start)) {
            return Ok(());
        }
        let dir = match self.other {
            Some((dir, _)) if held => dir,
            _ => self.dir,
        };
        let fresh = !dir.join(format!("{sym}-m{start}.tsv")).exists();
        let mut tries = 0;
        let page = loop {
            if fresh {
                std::thread::sleep(CANDLE_GAP);
                self.asked += 1;
            }
            match candles::minutes(sym, dir, start, self.tmp) {
                Err(e) if tries < RATE_TRIES && venue_busy(&e) => {
                    tries += 1;
                    println!("{sym}: {e:#}; waiting ({tries})");
                    std::thread::sleep(RATE_WAIT);
                }
                other => break other?,
            }
        };
        self.pages.insert((held, start), page);
        Ok(())
    }

    fn minute(&mut self, sym: &str, m: i64) -> Result<(Option<candles::Candle>, Option<i64>)> {
        // a page of the other cache that holds the minute and the one before it
        let held = self
            .other
            .and_then(|(_, pages)| pages.get(sym))
            .and_then(|s| s.range(..m).next_back().copied())
            .filter(|&at| m < at + PAGE);
        let step = PAGE - 1;
        let start = held.unwrap_or_else(|| (m - 1).div_euclid(step) * step);
        let key = (held.is_some(), start);
        self.load(sym, key.0, key.1)?;
        let page = self.pages.get(&key);
        Ok((
            page.and_then(|p| p.get(&m).copied()),
            page.and_then(|p| p.get(&(m - 1)).map(|c| c.close)),
        ))
    }
}

/// The holed minutes of `[first, last]`, and how many were held.
fn holes(
    venue: &mut Venue,
    sym: &str,
    tape: &Tape,
    minutes: &BTreeMap<i64, Minute>,
    (first, last): (i64, i64),
) -> Result<(u32, u32)> {
    let (mut bad, mut n) = (0, 0);
    for m in first..=last {
        let (candle, before) = venue.minute(sym, m)?;
        let seen = minutes.get(&m);
        let no_file = tape.no_file.contains(&m.div_euclid(60));
        n += 1;
        bad += u32::from(match candle {
            Some(c) => holed(seen, &c, before, no_file),
            None => seen.is_some(),
        });
    }
    Ok((bad, n))
}

fn opt<T: std::fmt::Display>(x: Option<T>) -> String {
    x.map_or_else(|| "-".into(), |v| v.to_string())
}

pub const HEAD: &str = "event\tcoin\tsd\tlisted\tt_ref_ms\tt_e_ms\tt_send_ms\tend_ms\tblow\tbad_ref\tbad_day\tno_file\tholed\tminutes\tholed_blow\tsilent\tage_ms\tboth\tboth_known_40\tboth_known_70\town_move\tgap_0\tgap_40\tgap_70\tstanding_0\tstanding_40\tstanding_70\tratio_40\tknown_px\thalf_bn_ms\thalf_by_ms\tu_ms";

struct Extra {
    listed: u8,
    bad_ref: bool,
    bad_day: bool,
    no_file: bool,
    holed: u32,
    minutes: u32,
    holed_blow: u8,
}

fn line(r: &Row, e: &Event, x: &Extra, m: &Marks) -> String {
    let [g0, g1, g2] = m.gap;
    let [s0, s1, s2] = m.standing;
    let [k40, k70] = m.both_known;
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        r.event,
        r.coin,
        r.sd,
        x.listed,
        e.t_ref,
        e.t_e,
        e.t_send,
        e.end,
        e.blow(),
        u8::from(x.bad_ref),
        u8::from(x.bad_day),
        u8::from(x.no_file),
        x.holed,
        x.minutes,
        x.holed_blow,
        u8::from(m.silent),
        opt(m.age_ms),
        opt(m.both),
        opt(k40),
        opt(k70),
        opt(m.own_move),
        opt(g0),
        opt(g1),
        opt(g2),
        opt(s0),
        opt(s1),
        opt(s2),
        opt(m.ratio_40),
        opt(m.known_px),
        opt(m.half_bn),
        opt(m.half_by),
        opt(m.u),
    )
}

fn dump(dir: &Path, id: usize, name: &str, s: &Series, (from, to): (i64, i64)) -> Result<()> {
    let lines: Vec<String> =
        s.t.iter()
            .zip(&s.p)
            .filter(|(&t, _)| t >= from && t <= to)
            .map(|(t, p)| format!("{t}\t{p}"))
            .collect();
    write(&dir.join(format!("{id}-{name}.tsv")), "t_ms\tprice", &lines)
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    std::fs::create_dir_all(&a.candles)?;
    // curl's scratch file, not a directory
    let tmp = a.out.join("curl.part");
    let names = Names::read(&a.names)?;
    let mut by_coin: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for r in events(&a.events)? {
        if a.only.is_empty() || a.only.contains(&r.coin) {
            by_coin.entry(r.coin.clone()).or_default().push(r);
        }
    }
    let vendor = Vendor::from_env(None)?;
    let held = match &a.candles_read {
        Some(d) => held_pages(d)?,
        None => BTreeMap::new(),
    };
    let mut candle_requests = 0;
    let mut lines: Vec<(usize, String)> = Vec::new();
    let (mut hours, mut missing, mut lost) = (0, 0, Vec::new());
    let coins = by_coin.len();
    for (k, (coin, rows)) in by_coin.iter().enumerate() {
        let by_name = to_bybit(&names, coin);
        let mut tape_bn = CoinTape::with_last_day(&a.tick_root, coin, LAST_DAY);
        let spans = merged(rows.iter().map(stretch).collect());
        let by = match &by_name {
            Some(sym) => Some(bybit(&vendor, sym, &spans)?),
            None => None,
        };
        let minutes = by.as_ref().map(|t| minutes_of(&t.rows));
        let factor = by_name.as_deref().map_or(1.0, |s| unit(coin) / unit(s));
        let series = by.as_ref().map(|t| {
            Series::new(
                t.rows
                    .iter()
                    .map(|r| (r.t, f64_from_i64(r.px) / 1e8 * factor)),
            )
        });
        hours += by.as_ref().map_or(0, |t| t.asked);
        missing += by.as_ref().map_or(0, |t| t.no_file.len());
        let mut venue = Venue {
            dir: &a.candles,
            tmp: &tmp,
            other: a.candles_read.as_deref().map(|d| (d, &held)),
            pages: BTreeMap::new(),
            asked: 0,
        };
        for r in rows {
            let Some(ours) = binance(&mut tape_bn, r) else {
                lost.push(r.event);
                continue;
            };
            let (from, to) = stretch(r);
            let empty = Series::default();
            let other = &series.as_ref().unwrap_or(&empty).window(from, to);
            let first = (ours.ev.t_ref.div_euclid(MINUTE_MS)) - LEAD_MIN;
            let last = r.end.div_euclid(MINUTE_MS) + 1;
            let (bad, n) = match (&by_name, &by, &minutes) {
                (Some(sym), Some(t), Some(m)) => holes(&mut venue, sym, t, m, (first, last))?,
                _ => (0, 0),
            };
            let no_file = by.as_ref().is_some_and(|t| {
                (first.div_euclid(60)..=last.div_euclid(60)).any(|h| t.no_file.contains(&h))
            });
            let holed_blow = match (&by_name, &by, &minutes) {
                (Some(sym), Some(t), Some(m)) => {
                    let span = (
                        ours.ev.t_ref.div_euclid(MINUTE_MS),
                        ours.ev.t_e.div_euclid(MINUTE_MS),
                    );
                    u8::from(holes(&mut venue, sym, t, m, span)?.0 > 0)
                }
                _ => 0,
            };
            let x = Extra {
                listed: u8::from(by_name.is_some()),
                bad_ref: ours.bad_ref,
                bad_day: ours.bad_day,
                no_file,
                holed: bad,
                minutes: n,
                holed_blow,
            };
            // the standing difference may reach back before the stretch: a price older than the stretch is not known
            let m = marks(&ours.bn, other, &ours.ev);
            lines.push((r.event, line(r, &ours.ev, &x, &m)));
            if a.dump.contains(&r.event) {
                dump(&a.out, r.event, "bn", &ours.bn, (from, to))?;
                dump(&a.out, r.event, "by", other, (from, to))?;
            }
        }
        candle_requests += venue.asked;
        if (k + 1) % 20 == 0 || k + 1 == coins {
            let v = vendor.totals();
            println!(
                "{}/{coins} coins, {hours} hours ({missing} without a file), vendor asked {} retried {} {:.1} MB, candle requests {candle_requests}",
                k + 1,
                v.asked,
                v.retried,
                v.bytes as f64 / 1e6
            );
        }
    }
    lines.sort_by_key(|x| x.0);
    let out: Vec<String> = lines.into_iter().map(|x| x.1).collect();
    write(&a.out.join("marks.tsv"), HEAD, &out)?;
    println!(
        "marks {} rows; events without their reference or extreme on the tape {}: {:?}",
        out.len(),
        lost.len(),
        lost.iter().take(20).collect::<Vec<_>>()
    );
    Ok(())
}

/// Days since 1970 of a ms.
#[must_use]
pub fn day_of(t: i64) -> i64 {
    t.div_euclid(DAY_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_hour_is_read_only_at_the_last_five_seconds() {
        let h = HOUR_MS;
        assert_eq!(hours_of(&[(h + 1, 2 * h - 6_000)]), BTreeSet::from([1]));
        assert_eq!(hours_of(&[(h + 1, 2 * h - 5_000)]), BTreeSet::from([1, 2]));
        assert_eq!(hours_of(&[(h - 1, h + 1)]), BTreeSet::from([0, 1]));
    }

    #[test]
    fn stretches_join_and_hold_their_ends() {
        let m = merged(vec![(10, 20), (0, 9), (30, 40), (35, 50)]);
        assert_eq!(m, vec![(0, 20), (30, 50)]);
        assert!(inside(&m, 20) && inside(&m, 30) && !inside(&m, 25) && !inside(&m, 51));
    }
}
