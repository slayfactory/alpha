//! Stage `count`: the hour of the change beside the same hour 1 and 7 days before and 1 day after, for the rows outside the closed
//! half. No price of a closed day is read: a comparison day or a day of history that is closed is left out and counted.

use super::{Args, DAY_MS, HOUR, SHUT_DAY};
use crate::notices::{columns, utc};
use crate::upbitpast::fetch::{self, date, e8};
use crate::upbitpast::stat::{median, Rng};
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const MIN: i64 = 60_000;
const BASE: &str = "https://data.binance.vision/data/futures/um";
/// days beside the day of T: the day itself first
const OFFSETS: [i64; 4] = [0, -1, -7, 1];
/// a minute, or a second, of this range is a stick, %
const STICK_PCT: f64 = 5.0;
const WAYS_MIN: [i64; 4] = [5, 15, 60, 180];
const WHEN: [(i64, i64, &str); 5] = [
    (-60, 0, "T-60..T"),
    (0, 5, "T..T+5"),
    (5, 15, "T+5..15"),
    (15, 60, "T+15..60"),
    (60, 180, "T+60..180"),
];
const SIGNS: [&str; 6] = [
    "funding",
    "top traders positions l/s",
    "top traders accounts l/s",
    "all accounts l/s",
    "way of 24 h before",
    "open interest $ over new tier",
];
const DRAWS: usize = 4_000;

struct Event {
    half: String,
    id: String,
    symbol: String,
    t: i64,
    class: String,
    affected: String,
    lead_h: f64,
    cap_new: f64,
}

#[derive(Clone, Copy)]
struct Bar {
    t: i64,
    o: i64,
    h: i64,
    l: i64,
    c: i64,
}

#[derive(Default)]
struct Look {
    off: i64,
    /// a stick in [T, T+60) and in [T-60, T+180), by 1-minute candles
    hour: bool,
    win: bool,
    /// the same for a move within one second, by prints
    sec_hour: bool,
    sec_win: bool,
    /// minutes from T of the sticks
    minutes: Vec<i64>,
    /// the widest minute of the hour, % and whether it closed up
    top: f64,
    up: bool,
    ways: [Option<f64>; 4],
    /// open interest at T+60 and T+180 against the last reading before T, %
    oi: [Option<f64>; 2],
}

struct Seen {
    event: Event,
    looks: Vec<Look>,
    /// range of the 24 h before T, %
    storm: Option<f64>,
    signs: [Option<f64>; 6],
    left_out: Vec<String>,
}

fn pct(from: i64, to: i64) -> f64 {
    (f64_from_i64(to) / f64_from_i64(from.max(1)) - 1.0) * 100.0
}

/// The candles of one day file.
fn bars(text: &str) -> Result<Vec<Bar>> {
    let mut out = Vec::new();
    for line in text.lines() {
        if !line.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let mut col = line.split(',');
        let mut next = || col.next().context("short kline line");
        out.push(Bar {
            t: next()?.parse()?,
            o: e8(next()?)?,
            h: e8(next()?)?,
            l: e8(next()?)?,
            c: e8(next()?)?,
        });
    }
    Ok(out)
}

fn days_of(from: i64, to: i64) -> std::ops::RangeInclusive<i64> {
    from.div_euclid(DAY_MS)..=(to - 1).div_euclid(DAY_MS)
}

struct Cache<'a> {
    dir: &'a Path,
    closed: &'a BTreeSet<i64>,
    /// seen and own rows of 2026 may read their days
    past: bool,
}

impl Cache<'_> {
    fn readable(&self, from: i64, to: i64) -> bool {
        days_of(from, to).all(|d| !(self.closed.contains(&d) || self.past && d >= SHUT_DAY))
    }

    /// The candles of `[from, to)`; `None`: a day without a file.
    fn candles(&self, symbol: &str, from: i64, to: i64) -> Result<Option<Vec<Bar>>> {
        let mut out = Vec::new();
        for day in days_of(from, to) {
            let name = format!("{symbol}-1m-{}.zip", date(day)?);
            let url = format!("{BASE}/daily/klines/{symbol}/1m");
            let Some(text) = fetch::archive(self.dir, &url, &name)? else {
                return Ok(None);
            };
            out.extend(bars(&text)?.into_iter().filter(|b| b.t >= from && b.t < to));
        }
        Ok(Some(out))
    }

    /// `(stamp, open interest in coins, in dollars, the three long/short ratios)` of the days of `[from, to)`.
    fn metrics(&self, symbol: &str, from: i64, to: i64) -> Result<Vec<(i64, [Option<f64>; 5])>> {
        let mut out = Vec::new();
        for day in days_of(from, to) {
            let name = format!("{symbol}-metrics-{}.zip", date(day)?);
            let url = format!("{BASE}/daily/metrics/{symbol}");
            let Some(text) = fetch::archive(self.dir, &url, &name)? else {
                continue;
            };
            for line in text.lines() {
                let col: Vec<&str> = line.split(',').collect();
                let Some(Ok(t)) = col
                    .first()
                    .map(|s| chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S"))
                else {
                    continue;
                };
                let num = |i: usize| col.get(i).and_then(|s| s.parse::<f64>().ok());
                out.push((
                    t.and_utc().timestamp_millis(),
                    [num(2), num(3), num(4), num(5), num(6)],
                ));
            }
        }
        out.sort_by_key(|r| r.0);
        Ok(out)
    }

    /// The last funding rate settled at or before `t`, %.
    fn funding(&self, symbol: &str, t: i64) -> Result<Option<f64>> {
        for back in [0, 1] {
            let at = t - back * 27 * DAY_MS;
            let month = date(at.div_euclid(DAY_MS))?;
            let month = month.get(..7).context("month")?;
            let name = format!("{symbol}-fundingRate-{month}.zip");
            let url = format!("{BASE}/monthly/fundingRate/{symbol}");
            let Some(text) = fetch::archive(self.dir, &url, &name)? else {
                continue;
            };
            let last = text
                .lines()
                .filter_map(|l| {
                    let mut col = l.split(',');
                    let at: i64 = col.next()?.parse().ok()?;
                    let rate: f64 = col.nth(1)?.parse().ok()?;
                    (at <= t).then_some(rate * 100.0)
                })
                .next_back();
            if last.is_some() {
                return Ok(last);
            }
        }
        Ok(None)
    }
}

/// Whether the prices of some second span `STICK_PCT`: `(t, price)` in time order.
pub(super) fn second_stick(t: &[i64], p: &[i64]) -> Vec<i64> {
    use std::collections::VecDeque;
    let ratio = 1.0 + STICK_PCT / 100.0;
    let mut out: Vec<i64> = Vec::new();
    // `(t, price)` of one second, in order of price
    type Window = VecDeque<(i64, i64)>;
    let (mut max, mut min) = (Window::new(), Window::new());
    for (&t, &p) in t.iter().zip(p) {
        while max.back().is_some_and(|x| x.1 <= p) {
            max.pop_back();
        }
        while min.back().is_some_and(|x| x.1 >= p) {
            min.pop_back();
        }
        max.push_back((t, p));
        min.push_back((t, p));
        while max.front().is_some_and(|x| t - x.0 > 1_000) {
            max.pop_front();
        }
        while min.front().is_some_and(|x| t - x.0 > 1_000) {
            min.pop_front();
        }
        let (Some(hi), Some(lo)) = (max.front(), min.front()) else {
            continue;
        };
        // a rise from the low of the second, or a fall from its high, that ends at this print
        let rise = f64_from_i64(p) >= f64_from_i64(lo.1) * ratio;
        let fall = f64_from_i64(p) <= f64_from_i64(hi.1) * (2.0 - ratio);
        if rise || fall {
            out.push(t);
        }
    }
    out
}

/// One hour beside its neighbours; `None`: the contract has no candles there.
fn look(cache: &Cache, symbol: &str, t: i64, off: i64) -> Result<Option<Look>> {
    let (from, to) = (t - HOUR, t + 3 * HOUR);
    let Some(candles) = cache.candles(symbol, from, to)? else {
        return Ok(None);
    };
    let minute = t - t.rem_euclid(MIN);
    let Some(base) = candles.iter().find(|b| b.t == minute).map(|b| b.o) else {
        return Ok(None);
    };
    let mut l = Look {
        off,
        ..Look::default()
    };
    for b in &candles {
        let at = (b.t - minute).div_euclid(MIN);
        let range = pct(b.l, b.h);
        if (0..60).contains(&at) && range > l.top {
            l.top = range;
            l.up = b.c >= b.o;
        }
        if range >= STICK_PCT {
            l.minutes.push(at);
            l.win = true;
            l.hour |= (0..60).contains(&at);
        }
    }
    for (way, min) in l.ways.iter_mut().zip(WAYS_MIN) {
        let last = minute + (min - 1) * MIN;
        *way = candles.iter().find(|b| b.t == last).map(|b| pct(base, b.c));
    }
    if l.win {
        // a second of 5 % lies inside a minute of 5 %, or across two: the prints are read only here
        let mut missing = Vec::new();
        let tape = fetch::cut(cache.dir, symbol, from, to, None, &mut missing)?;
        for at in second_stick(&tape.t, &tape.p) {
            l.sec_win = true;
            l.sec_hour |= (t..t + HOUR).contains(&at);
        }
    }
    let oi = cache.metrics(symbol, from, to)?;
    let at = |when: i64| {
        oi.iter()
            .rev()
            .find(|r| r.0 <= when && r.0 > when - HOUR)
            .and_then(|r| r.1[0])
    };
    if let Some(before) = at(t - 5 * MIN).filter(|&x| x > 0.0) {
        for (slot, min) in l.oi.iter_mut().zip([60, 180]) {
            *slot = at(t + min * MIN).map(|a| (a / before - 1.0) * 100.0);
        }
    }
    Ok(Some(l))
}

fn one(dir: &Path, closed: &BTreeSet<i64>, e: Event) -> Result<Seen> {
    let past = e.half != "seen";
    let cache = Cache { dir, closed, past };
    let mut s = Seen {
        looks: Vec::new(),
        storm: None,
        signs: [None; 6],
        left_out: Vec::new(),
        event: e,
    };
    let (symbol, t) = (s.event.symbol.clone(), s.event.t);
    for off in OFFSETS {
        let at = t + off * DAY_MS;
        if !cache.readable(at - HOUR, at + 3 * HOUR) {
            s.left_out.push(format!("day {off}: closed or shut"));
            continue;
        }
        match look(&cache, &symbol, at, off)? {
            Some(l) => s.looks.push(l),
            None => s.left_out.push(format!("day {off}: no candles")),
        }
    }
    if !s.looks.iter().any(|l| l.off == 0) {
        return Ok(s);
    }
    if cache.readable(t - DAY_MS, t) {
        if let Some(c) = cache.candles(&symbol, t - DAY_MS, t)? {
            let hi = c.iter().map(|b| b.h).max();
            let lo = c.iter().map(|b| b.l).min();
            s.storm = lo.zip(hi).map(|(l, h)| pct(l, h));
            s.signs[4] = c.first().zip(c.last()).map(|(a, b)| pct(a.o, b.c));
        }
    } else {
        s.left_out.push("24 h before: closed or shut".into());
    }
    if cache.readable(t - HOUR, t) {
        s.signs[0] = cache.funding(&symbol, t)?;
        let m = cache.metrics(&symbol, t - HOUR, t)?;
        if let Some(r) = m.iter().rev().find(|r| r.0 <= t - 5 * MIN) {
            s.signs[1] = r.1[3];
            s.signs[2] = r.1[2];
            s.signs[3] = r.1[4];
            s.signs[5] = r.1[1]
                .filter(|_| s.event.cap_new > 0.0)
                .map(|v| v / s.event.cap_new);
        }
    }
    Ok(s)
}

fn events(path: &Path) -> Result<(Vec<Event>, BTreeSet<i64>)> {
    let names = [
        "half", "id", "symbol", "t_ms", "class", "affected", "lead_h", "cap_new",
    ];
    let mut out = Vec::new();
    let mut closed = BTreeSet::new();
    for row in columns(path, &names)? {
        let mut f = row.into_iter();
        let mut next = || f.next().context("short row");
        let e = Event {
            half: next()?,
            id: next()?,
            symbol: next()?,
            t: next()?.parse()?,
            class: next()?,
            affected: next()?,
            lead_h: next()?.parse()?,
            cap_new: next()?.parse()?,
        };
        if e.half == "closed" {
            closed.insert(e.t.div_euclid(DAY_MS));
        } else {
            out.push(e);
        }
    }
    Ok((out, closed))
}

/// What is asked of one look.
type Flag = fn(&Look) -> bool;

const FLAGS: [(&str, Flag); 4] = [
    ("minute, hour", |l| l.hour),
    ("minute, T-60..T+180", |l| l.win),
    ("second, hour", |l| l.sec_hour),
    ("second, T-60..T+180", |l| l.sec_win),
];

/// `(hits, looks)` on the day of T and on the other days.
fn tally<'a>(group: impl Iterator<Item = &'a &'a Seen>, flag: Flag) -> [(usize, usize); 2] {
    let mut out = [(0, 0); 2];
    for s in group {
        for l in &s.looks {
            let [day, other] = &mut out;
            let slot = if l.off == 0 { day } else { other };
            slot.0 += usize::from(flag(l));
            slot.1 += 1;
        }
    }
    out
}

fn share((hit, n): (usize, usize)) -> f64 {
    f64_from_usize(hit) / f64_from_usize(n.max(1)) * 100.0
}

/// The 95 % band of (day share - other share), posts drawn with replacement.
fn band(group: &[&Seen], flag: Flag) -> (f64, f64) {
    let mut posts: BTreeMap<&str, Vec<&Seen>> = BTreeMap::new();
    for s in group {
        posts.entry(&s.event.id).or_default().push(s);
    }
    let posts: Vec<Vec<&Seen>> = posts.into_values().collect();
    let mut rng = Rng(1);
    let mut out: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let drawn: Vec<&Seen> = (0..posts.len())
                .filter_map(|_| posts.get(rng.below(posts.len())))
                .flatten()
                .copied()
                .collect();
            let [a, b] = tally(drawn.iter(), flag);
            share(a) - share(b)
        })
        .collect();
    out.sort_by(f64::total_cmp);
    let at = |i: usize| out.get(i).copied().unwrap_or(0.0);
    (at(DRAWS / 40), at(DRAWS - DRAWS / 40 - 1))
}

fn group_lines(out: &mut String, name: &str, group: &[&Seen]) -> Result<()> {
    let posts: BTreeSet<&str> = group.iter().map(|s| s.event.id.as_str()).collect();
    for (label, flag) in FLAGS {
        let [a, b] = tally(group.iter(), flag);
        let (lo, hi) = band(group, flag);
        writeln!(
            out,
            "{name}\t{}\t{}\t{label}\t{}\t{}\t{:.1}\t{}\t{}\t{:.1}\t{lo:.1}\t{hi:.1}",
            group.len(),
            posts.len(),
            a.0,
            a.1,
            share(a),
            b.0,
            b.1,
            share(b),
        )?;
    }
    Ok(())
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / f64_from_usize(v.len().max(1))
}

/// `n, mean, median, share above zero`.
fn spread(v: Vec<f64>) -> String {
    let n = v.len();
    let up = v.iter().filter(|&&x| x > 0.0).count();
    let m = mean(&v);
    format!("{n}\t{m:.2}\t{:.2}\t{:.0}", median(v), share((up, n)))
}

fn course(out: &mut String, group: &[&Seen]) -> Result<()> {
    let looks = |day: bool| {
        group
            .iter()
            .flat_map(|s| &s.looks)
            .filter(move |l| (l.off == 0) == day)
    };
    writeln!(
        out,
        "\nwhen: sticky minutes a 100 looks\tday of T\tother days"
    )?;
    for (from, to, name) in WHEN {
        let rate = |day: bool| {
            let n = looks(day).count();
            let hits = looks(day)
                .flat_map(|l| &l.minutes)
                .filter(|&&m| (from..to).contains(&m))
                .count();
            f64_from_usize(hits) / f64_from_usize(n.max(1)) * 100.0
        };
        writeln!(out, "{name}\t{:.2}\t{:.2}", rate(true), rate(false))?;
    }
    writeln!(
        out,
        "\nwidest minute of a sticky hour\tn\tup\tdown\tmedian %"
    )?;
    for (day, name) in [(true, "day of T"), (false, "other days")] {
        let hit: Vec<&Look> = looks(day).filter(|l| l.hour).collect();
        let up = hit.iter().filter(|l| l.up).count();
        writeln!(
            out,
            "{name}\t{}\t{up}\t{}\t{:.1}",
            hit.len(),
            hit.len() - up,
            median(hit.iter().map(|l| l.top).collect())
        )?;
    }
    writeln!(out, "\nway from T, %\tdays\tn\tmean\tmedian\tshare up %")?;
    for (i, min) in WAYS_MIN.iter().enumerate() {
        for (day, name) in [(true, "day of T"), (false, "other")] {
            let v = looks(day)
                .filter_map(|l| l.ways.get(i).copied().flatten())
                .collect();
            writeln!(out, "+{min} min\t{name}\t{}", spread(v))?;
        }
    }
    writeln!(
        out,
        "\nopen interest from T-5, %\tdays\tn\tmean\tmedian\tshare up %"
    )?;
    for (i, min) in [60, 180].iter().enumerate() {
        for (day, name) in [(true, "day of T"), (false, "other")] {
            let v = looks(day)
                .filter_map(|l| l.oi.get(i).copied().flatten())
                .collect();
            writeln!(out, "+{min} min\t{name}\t{}", spread(v))?;
        }
    }
    Ok(())
}

/// The way at 60 minutes on the day of T, by each sign known before T: below and above the middle of the open rows.
fn sides(out: &mut String, group: &[&Seen]) -> Result<()> {
    writeln!(
        out,
        "\nsign\trows\tside\tn\tmean way 60 %\tmedian\tshare up %"
    )?;
    for (i, name) in SIGNS.iter().enumerate() {
        let cut = median(
            group
                .iter()
                .filter_map(|s| s.signs.get(i).copied().flatten())
                .collect(),
        );
        for (rows, sticky) in [("all", false), ("sticky hour", true)] {
            for above in [false, true] {
                let v = group
                    .iter()
                    .filter(|s| {
                        s.signs
                            .get(i)
                            .copied()
                            .flatten()
                            .is_some_and(|x| (x > cut) == above)
                    })
                    .filter_map(|s| s.looks.iter().find(|l| l.off == 0))
                    .filter(|l| !sticky || l.hour)
                    .filter_map(|l| l.ways[2])
                    .collect();
                let side = if above { "above" } else { "at or below" };
                writeln!(out, "{name}\t{rows}\t{side} {cut:.4}\t{}", spread(v))?;
            }
        }
    }
    Ok(())
}

fn word(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.4}")).unwrap_or_default()
}

fn rows_table(seen: &[Seen]) -> Result<String> {
    let mut out = String::from(
        "half\tid\tsymbol\tt_utc\tclass\taffected\tlead_h\toff\thour\twin\tsec_hour\tsec_win\ttop_pct\tway5\tway15\tway60\tway180\t\
         oi60\toi180\tsticky_minutes\tstorm24\tfunding\ttop_pos\ttop_acc\tall_acc\tway24\toi_over_cap\n",
    );
    for s in seen {
        let e = &s.event;
        for l in &s.looks {
            let ways: Vec<String> = l.ways.iter().chain(&l.oi).map(|&w| word(w)).collect();
            let minutes: Vec<String> = l.minutes.iter().map(ToString::to_string).collect();
            let signs: Vec<String> = s.signs.iter().map(|&w| word(w)).collect();
            writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}",
                e.half,
                e.id,
                e.symbol,
                utc(e.t),
                e.class,
                e.affected,
                e.lead_h,
                l.off,
                u8::from(l.hour),
                u8::from(l.win),
                u8::from(l.sec_hour),
                u8::from(l.sec_win),
                l.top,
                ways.join("\t"),
                minutes.join(","),
                word(s.storm),
                signs.join("\t"),
            )?;
        }
    }
    Ok(out)
}

fn tables(seen: &[Seen]) -> Result<String> {
    let measured: Vec<&Seen> = seen
        .iter()
        .filter(|s| s.looks.iter().any(|l| l.off == 0))
        .collect();
    let open: Vec<&Seen> = measured
        .iter()
        .copied()
        .filter(|s| s.event.half == "open")
        .collect();
    let pick = |f: &dyn Fn(&Seen) -> bool| -> Vec<&Seen> {
        open.iter().copied().filter(|s| f(s)).collect()
    };
    let mut out = String::from(
        "group\trows\tposts\tmeasure\tday hits\tday looks\tday %\tother hits\tother looks\tother %\tdiff lo\tdiff hi\n",
    );
    group_lines(&mut out, "open", &open)?;
    for class in ["tighter", "looser", "mixed", "same", "unknown"] {
        group_lines(&mut out, class, &pick(&|s| s.event.class == class))?;
    }
    for word in ["yes", "no", "unsaid"] {
        let g = pick(&|s| s.event.affected == word);
        group_lines(&mut out, &format!("open positions affected: {word}"), &g)?;
    }
    for (name, lo, hi) in [
        ("lead under 2 h", f64::MIN, 2.0),
        ("lead 2 - 24 h", 2.0, 24.0),
        ("lead a day or more", 24.0, f64::MAX),
    ] {
        let g = pick(&|s| (lo..hi).contains(&s.event.lead_h));
        group_lines(&mut out, name, &g)?;
    }
    let storm = median(open.iter().filter_map(|s| s.storm).collect());
    let calm = pick(&|s| s.storm.is_some_and(|x| x <= storm));
    group_lines(&mut out, &format!("24 h range <= {storm:.1} %"), &calm)?;
    let wild = pick(&|s| s.storm.is_some_and(|x| x > storm));
    group_lines(&mut out, &format!("24 h range > {storm:.1} %"), &wild)?;
    for half in ["seen", "april"] {
        let g: Vec<&Seen> = measured
            .iter()
            .copied()
            .filter(|s| s.event.half == half)
            .collect();
        group_lines(&mut out, &format!("own rows: {half}"), &g)?;
    }
    course(&mut out, &open)?;
    sides(&mut out, &open)?;
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for s in seen {
        for why in &s.left_out {
            *left.entry(format!("{}: {why}", s.event.half)).or_default() += 1;
        }
    }
    writeln!(out, "\nleft out\tn")?;
    for (why, n) in left {
        writeln!(out, "{why}\t{n}")?;
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<String> {
    let (events, closed) = events(a.rows.as_ref().context("--rows")?)?;
    let total = events.len();
    let queue: Vec<Mutex<Option<Event>>> =
        events.into_iter().map(|e| Mutex::new(Some(e))).collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<Seen>)>> = Mutex::new(Vec::with_capacity(total));
    std::thread::scope(|scope| {
        for job in 0..a.jobs.max(1) {
            let (queue, next, done, closed) = (&queue, &next, &done, &closed);
            let dir = a.dir.join(job.to_string());
            scope.spawn(move || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(slot) = queue.get(i) else {
                    break;
                };
                let Some(e) = slot.lock().ok().and_then(|mut s| s.take()) else {
                    continue;
                };
                let what = format!("{} {}", e.symbol, utc(e.t));
                let r = one(&dir, closed, e).with_context(|| what);
                if let Ok(mut d) = done.lock() {
                    d.push((i, r));
                }
            });
        }
    });
    let mut done = done.into_inner().ok().context("poisoned")?;
    done.sort_by_key(|d| d.0);
    let seen = done.into_iter().map(|d| d.1).collect::<Result<Vec<_>>>()?;
    std::fs::write(a.out.join("looks.tsv"), rows_table(&seen)?)?;
    let out = tables(&seen)?;
    std::fs::write(a.out.join("counts.tsv"), &out)?;
    Ok(format!("rows {total}, written {}\n{out}", seen.len()))
}
